//! PHP `InboundMailTest`. IMAP is the `ImapInbox::fake` service and Claude a faked HTTP client: nothing here reaches
//! a real mail server or the Anthropic API.

mod support;

use app::clock;
use app::models::{
    Account, Activity, Attachment, Contact, InboundEmail, Lead, Mailbox, Note, Product, Quote, QuoteItem, SupportCase,
    User,
};
use app::services::imap::{ImapInbox, IncomingAttachment, IncomingMessage};
use laravel::crypt;
use laravel::db::{self, col};
use laravel::http::client;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn with_claude() -> Application {
    app::testing::configure()
        .with_env("ANTHROPIC_API_KEY", "test-key")
        .create()
}

struct Setup {
    rep: User,
    contact: Contact,
}

/// 8 October 2026, a rep with an account and its contact aina@acme.test (PHP `setUp`).
async fn setup(app: &Application) -> laravel::Result<Setup> {
    app.travel_to(clock::parse_local("2026-10-08 10:00").expect("a local time"));
    let crew = support::crew().await?;
    let account = support::account(&crew.rep, "Acme").await?;
    let mut contact = support::contact(&crew.rep, "Rahman", Some(account.id)).await?;
    update!(contact {
        email: "aina@acme.test"
    })
    .await?;
    Ok(Setup { rep: crew.rep, contact })
}

async fn mailbox(create_cases: bool, draft_quotes: bool, blocked: Option<&str>) -> laravel::Result<Mailbox> {
    let owner = User::factory().manager().create().await?;
    create!(Mailbox {
        name: "Support",
        host: "imap.test",
        port: 993_u16,
        encryption: "ssl",
        username: "support@us.test",
        password: "secret",
        folder: "INBOX",
        create_cases,
        draft_quotes,
        blocked_domains: blocked.map(str::to_owned),
        owner_id: owner.id,
        active: true,
    })
    .await
}

fn message(uid: u32) -> IncomingMessage {
    IncomingMessage {
        uid,
        message_id: format!("m{uid}@acme.test"),
        in_reply_to: None,
        references: None,
        from_email: "aina@acme.test".to_owned(),
        from_name: Some("Aina".to_owned()),
        subject: Some("Tracker offline".to_owned()),
        body: "Unit 14 stopped reporting.".to_owned(),
        received_at: laravel::now().timestamp(),
        attachments: Vec::new(),
    }
}

fn claude_says(input: Value, input_tokens: u64, output_tokens: u64) -> Value {
    json!({
        "content": [{ "type": "tool_use", "name": "record_quote_request", "input": input }],
        "usage": { "input_tokens": input_tokens, "output_tokens": output_tokens },
    })
}

#[laravel::test]
async fn an_email_opens_a_case_and_replies_join_it_once(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let setup = setup(&app).await?;
    let mailbox = mailbox(true, false, None).await?;
    let mut first = message(5);
    first.attachments.push(IncomingAttachment {
        name: "photo.jpg".to_owned(),
        mime: Some("image/jpeg".to_owned()),
        content: b"jpeg-bytes".to_vec(),
    });
    let mut reply = message(6);
    reply.in_reply_to = Some("m5@acme.test".to_owned());
    reply.subject = Some("Re: Tracker offline".to_owned());
    reply.body = "Still down.".to_owned();
    app.swap(ImapInbox::fake([Ok(vec![first.clone()]), Ok(vec![first, reply])]));

    app.command("mail:sync").await.assert_successful();
    let mut case = SupportCase::query().first_or_fail().await?;
    assert_eq!(
        (case.contact_id, case.account_id, case.owner_id),
        (Some(setup.contact.id), setup.contact.account_id, setup.rep.id)
    );
    let attachment = Attachment::query().first_or_fail().await?;
    assert_eq!(
        (attachment.name.as_str(), attachment.attachable_id),
        ("photo.jpg", case.id)
    );
    disk.assert_exists(&attachment.path).await;
    update!(case { status: "resolved" }).await?;

    // Second run: the first message again (already imported) plus the reply.
    app.command("mail:sync").await.assert_successful();
    assert_eq!(SupportCase::query().count().await?, 1);
    assert_eq!(InboundEmail::query().count().await?, 2);
    assert!(Note::query().first_or_fail().await?.body.contains("Still down."));
    assert_eq!(SupportCase::find_or_fail(case.id).await?.status, "open");
    assert_eq!(
        Activity::query()
            .filter(Activity::regarding_type.eq("case") & Activity::regarding_id.eq(case.id))
            .count()
            .await?,
        2
    );
    assert_eq!(Mailbox::find_or_fail(mailbox.id).await?.last_uid, Some(6));
    Ok(())
}

#[laravel::test]
async fn a_case_number_in_the_subject_threads_and_blocked_domains_are_ignored(app: Application) -> laravel::Result<()> {
    let setup = setup(&app).await?;
    mailbox(true, false, Some("spam.test\n")).await?;
    let case = create!(SupportCase {
        subject: "Earlier",
        owner_id: setup.rep.id
    })
    .await?;
    let mut numbered = message(1);
    numbered.subject = Some(format!("Re: [{}] update", case.number));
    let mut spam = message(2);
    spam.from_email = "x@spam.test".to_owned();
    let mut stranger = message(3);
    stranger.from_email = "new@other.test".to_owned();
    app.swap(ImapInbox::fake([Ok(vec![numbered, spam, stranger])]));

    app.command("mail:sync").await.assert_successful();

    assert_eq!(SupportCase::query().count().await?, 2);
    assert_eq!(Note::query().filter(Note::notable_id.eq(case.id)).count().await?, 1);
    let statuses: Vec<String> = InboundEmail::query()
        .order_by(InboundEmail::id)
        .pluck(InboundEmail::status)
        .await?;
    assert_eq!(statuses, ["matched", "ignored", "unmatched"]);
    Ok(())
}

#[laravel::test(app = with_claude)]
async fn a_quote_request_becomes_a_draft_quote_with_unmatched_items_flagged(app: Application) -> laravel::Result<()> {
    let setup = setup(&app).await?;
    let tracker = create!(Product {
        name: "GPS tracker",
        sku: "GPS-1",
        unit_price: "450.00".parse::<Decimal>()?,
        tax_rate: Decimal::from(8),
        active: true,
    })
    .await?;
    let http = client::fake()
        .with(
            "api.anthropic.com/*",
            claude_says(
                json!({
                    "is_quote_request": true, "confidence": 0.92, "requested_date": "2026-11-01",
                    "items": [
                        { "product_sku": "GPS-1", "description": "GPS trackers", "quantity": 10 },
                        { "product_sku": null, "description": "Custom bracket", "quantity": 10 },
                    ],
                }),
                1000,
                200,
            ),
        )
        .prevent_stray_requests();
    mailbox(false, true, None).await?;
    let mut request = message(1);
    request.subject = Some("Price for 10 trackers?".to_owned());
    app.swap(ImapInbox::fake([Ok(vec![request])]));

    app.command("mail:sync").await.assert_successful();

    let email = InboundEmail::query().first_or_fail().await?;
    let quote = Quote::query().first_or_fail().await?;
    assert_eq!(email.ai_status.as_deref(), Some("drafted"));
    assert_eq!(email.quote_id, Some(quote.id));
    assert_eq!(email.ai_cost.map(|cost| cost.to_string()).as_deref(), Some("0.006000"));
    assert_eq!(
        (quote.status.as_str(), quote.contact_id, quote.owner_id),
        ("draft", Some(setup.contact.id), setup.rep.id)
    );
    let items = QuoteItem::query()
        .filter(QuoteItem::quote_id.eq(quote.id))
        .order_by(QuoteItem::position)
        .get()
        .await?;
    let products: Vec<Option<u64>> = items.iter().map(|item| item.product_id).collect();
    let prices: Vec<String> = items.iter().map(|item| item.unit_price.to_string()).collect();
    assert_eq!(products, [Some(tracker.id), None]);
    assert_eq!(prices, ["450.00", "0.00"]);
    let notes = quote.notes.clone().unwrap_or_default();
    assert!(
        notes.contains("Not matched to a product (priced at 0): 10 × Custom bracket"),
        "{notes}"
    );
    assert!(notes.contains("Requested date: 2026-11-01"), "{notes}");
    // Logged on the contact's timeline too (no case mailbox).
    assert_eq!(
        Activity::query()
            .filter(Activity::regarding_type.eq("contact") & Activity::regarding_id.eq(setup.contact.id))
            .count()
            .await?,
        1
    );
    http.assert_sent(|request| {
        request.has_header("x-api-key", "test-key")
            && request.data()["tool_choice"]["name"] == "record_quote_request"
            && request.data()["model"] == "claude-sonnet-5-5"
    });

    // The quote page names the email it was drafted from.
    app.get(format!("/quotes/{}", quote.id))
        .acting_as(&setup.rep)
        .await
        .assert_inertia()
        .equals("sourceEmail.from_email", "aina@acme.test")
        .equals("sourceEmail.subject", "Price for 10 trackers?");
    Ok(())
}

#[laravel::test]
async fn extraction_is_skipped_without_a_key(app: Application) -> laravel::Result<()> {
    setup(&app).await?;
    mailbox(false, true, None).await?;
    app.swap(ImapInbox::fake([Ok(vec![message(1)])]));
    let http = client::fake();

    app.command("mail:sync").await.assert_successful();

    let email = InboundEmail::query().first_or_fail().await?;
    assert_eq!(email.ai_status.as_deref(), Some("skipped"));
    assert_eq!(email.ai_error.as_deref(), Some("No ANTHROPIC_API_KEY set."));
    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test(app = with_claude)]
async fn a_low_confidence_reading_drafts_nothing(app: Application) -> laravel::Result<()> {
    setup(&app).await?;
    mailbox(false, true, None).await?;
    app.swap(ImapInbox::fake([Ok(vec![message(2)])]));
    let _http = client::fake().with(
        "api.anthropic.com/*",
        claude_says(
            json!({ "is_quote_request": true, "confidence": 0.3, "items": [] }),
            10,
            5,
        ),
    );

    app.command("mail:sync").await.assert_successful();

    let email = InboundEmail::query().first_or_fail().await?;
    assert_eq!(email.ai_status.as_deref(), Some("not_quote"));
    assert_eq!((email.ai_input_tokens, email.ai_output_tokens), (Some(10), Some(5)));
    assert_eq!(Quote::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn a_connection_failure_is_kept_on_the_mailbox(app: Application) -> laravel::Result<()> {
    let mailbox = mailbox(false, false, None).await?;
    app.swap(ImapInbox::fake([Err("AUTHENTICATIONFAILED".to_owned())]));

    app.command("mail:sync")
        .await
        .assert_successful()
        .assert_output_contains("Support: 0 new (error: AUTHENTICATIONFAILED)");

    let mailbox = Mailbox::find_or_fail(mailbox.id).await?;
    assert_eq!(mailbox.last_error.as_deref(), Some("AUTHENTICATIONFAILED"));
    assert!(mailbox.last_synced_at.is_some());
    Ok(())
}

#[laravel::test]
async fn admins_manage_mailboxes_and_a_blank_password_keeps_the_saved_one(app: Application) -> laravel::Result<()> {
    let setup = setup(&app).await?;
    let admin = User::factory().admin().create().await?;
    let owner = setup.rep.id.to_string();
    let input = |host: &'static str, password: &'static str, name: &'static str| {
        vec![
            ("name", name.to_owned()),
            ("host", host.to_owned()),
            ("port", "993".to_owned()),
            ("encryption", "ssl".to_owned()),
            ("username", "sales@us.test".to_owned()),
            ("password", password.to_owned()),
            ("folder", "INBOX".to_owned()),
            ("owner_id", owner.clone()),
            ("draft_quotes", "1".to_owned()),
            ("active", "0".to_owned()),
        ]
    };

    app.post("/mailboxes")
        .acting_as(&setup.rep)
        .form(input("imap.gmail.com", "app-pass", "Sales"))
        .await
        .assert_forbidden();
    app.post("/mailboxes")
        .acting_as(&admin)
        .form(input("imap.test/../x", "app-pass", "Sales"))
        .await
        .assert_invalid(&["host"]);
    app.post("/mailboxes")
        .acting_as(&admin)
        .form(input("imap.gmail.com", "", "Sales"))
        .await
        .assert_invalid(&["password"]);
    app.post("/mailboxes")
        .acting_as(&admin)
        .form(input("imap.gmail.com", "app-pass", "Sales"))
        .await
        .assert_redirect();

    let mailbox = Mailbox::query().first_or_fail().await?;
    assert_eq!(
        (mailbox.password.as_str(), mailbox.draft_quotes, mailbox.active),
        ("app-pass", true, false)
    );
    // Stored as PHP's `encrypted` cast stores it, and never sent to the page.
    let stored: String = db::table("mailboxes")
        .filter(col("id").eq(mailbox.id))
        .value("password")
        .await?
        .expect("a password");
    assert_eq!(crypt::decrypt_string(&stored)?, "app-pass");
    app.get("/mailboxes")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("mailboxes/index")
        .equals("mailboxes.0.name", "Sales")
        .equals("mailboxes.0.emails_count", 0)
        .missing("mailboxes.0.password")
        .equals("aiReady", false);

    app.put(format!("/mailboxes/{}", mailbox.id))
        .acting_as(&admin)
        .form(input("imap.gmail.com", "", "Sales desk"))
        .await
        .assert_redirect();
    let mailbox = Mailbox::find_or_fail(mailbox.id).await?;
    assert_eq!(
        (mailbox.name.as_str(), mailbox.password.as_str()),
        ("Sales desk", "app-pass")
    );
    Ok(())
}

#[laravel::test]
async fn admins_sync_a_mailbox_now_and_test_its_connection(app: Application) -> laravel::Result<()> {
    setup(&app).await?;
    let admin = User::factory().admin().create().await?;
    let mailbox = mailbox(false, false, None).await?;
    app.swap(ImapInbox::fake([Ok(vec![message(1)])]));

    app.post(format!("/mailboxes/{}/test", mailbox.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.post(format!("/mailboxes/{}/sync", mailbox.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    assert_eq!(InboundEmail::query().count().await?, 1);
    assert_eq!(Mailbox::find_or_fail(mailbox.id).await?.last_uid, Some(1));
    Ok(())
}

#[laravel::test]
async fn an_unknown_sender_becomes_a_lead_from_the_inbox(app: Application) -> laravel::Result<()> {
    let setup = setup(&app).await?;
    let manager = User::factory().manager().create().await?;
    let mailbox = mailbox(false, false, None).await?;
    let email = create!(InboundEmail {
        mailbox_id: mailbox.id,
        message_id: "x@new.test",
        from_email: "siti@new.test",
        from_name: "Siti Nur Aisyah",
        subject: "Hello",
        body: "Interested in trackers",
        received_at: laravel::now(),
        status: "unmatched",
    })
    .await?;

    app.get("/inbox").acting_as(&setup.rep).await.assert_forbidden();
    app.get("/inbox")
        .acting_as(&manager)
        .await
        .assert_inertia()
        .component("inbox/index")
        .equals("tab", "unmatched")
        .has_count("emails.data", 1)
        .equals("emails.data.0.from_email", "siti@new.test")
        .equals("emails.data.0.mailbox", "Support")
        .equals("tabs.0.count", 1)
        .equals("usage.emails", 0);
    let url = format!("/inbox/{}/lead", email.id);
    app.post(&url).acting_as(&manager).await.assert_redirect();

    let lead = Lead::query().first_or_fail().await?;
    assert_eq!(
        (
            lead.first_name.as_str(),
            lead.last_name.as_str(),
            lead.email.as_deref(),
            lead.source.as_deref(),
            lead.owner_id
        ),
        (
            "Siti",
            "Nur Aisyah",
            Some("siti@new.test"),
            Some("email"),
            mailbox.owner_id
        )
    );
    let email = InboundEmail::find_or_fail(email.id).await?;
    assert_eq!((email.lead_id, email.status.as_str()), (Some(lead.id), "matched"));
    app.post(&url).acting_as(&manager).await.assert_status(409);
    Ok(())
}

#[laravel::test(app = with_claude)]
async fn a_failed_extraction_can_be_retried(app: Application) -> laravel::Result<()> {
    setup(&app).await?;
    let manager = User::factory().manager().create().await?;
    let mailbox = mailbox(false, true, None).await?;
    let account = Account::query().first_or_fail().await?;
    let contact = Contact::query().first_or_fail().await?;
    let email = create!(InboundEmail {
        mailbox_id: mailbox.id,
        message_id: "y@acme.test",
        from_email: "aina@acme.test",
        subject: "Prices",
        body: "Hi",
        received_at: laravel::now(),
        status: "matched",
        contact_id: contact.id,
        account_id: account.id,
        ai_status: "failed",
        ai_error: "overloaded",
    })
    .await?;
    let _http = client::fake().with(
        "api.anthropic.com/*",
        claude_says(
            json!({ "is_quote_request": false, "confidence": 0.9, "items": [] }),
            10,
            5,
        ),
    );
    let url = format!("/inbox/{}/retry", email.id);

    app.post(&url).acting_as(&manager).await.assert_redirect();

    let email = InboundEmail::find_or_fail(email.id).await?;
    assert_eq!((email.ai_status.as_deref(), email.ai_error), (Some("not_quote"), None));
    app.post(&url).acting_as(&manager).await.assert_status(409);
    Ok(())
}
