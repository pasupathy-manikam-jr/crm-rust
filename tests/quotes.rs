mod support;

use app::clock;
use app::models::{Quote, QuoteItem, User};
use app::notifications::QuoteApproval;
use laravel::model::{create, update};
use laravel::notification;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn on_the_eighth(app: &Application) {
    app.travel_to(clock::parse_local("2026-10-08 10:00").expect("a valid local time"));
}

fn input(owner: &User, items: Value) -> Value {
    json!({ "owner_id": owner.id.to_string(), "account_id": "none", "contact_id": "none", "deal_id": "none", "items": items })
}

fn two_lines() -> Value {
    json!([
        { "description": "GPS tracker", "quantity": "3", "unit_price": "450.00", "discount_percent": "10", "tax_rate": "8" },
        { "description": "Installation", "quantity": "1", "unit_price": "199.99", "discount_percent": "0", "tax_rate": "0" },
    ])
}

fn one_line(discount: &str) -> Value {
    json!([{ "description": "Tracker", "quantity": "1", "unit_price": "1000", "discount_percent": discount, "tax_rate": "0" }])
}

async fn latest() -> laravel::Result<Quote> {
    Quote::query().order_by(Quote::id.desc()).first_or_fail().await
}

async fn quote(owner: &User, status: &str) -> laravel::Result<Quote> {
    create!(Quote {
        status,
        owner_id: owner.id
    })
    .await
}

#[laravel::test]
async fn a_quote_is_numbered_and_its_totals_computed_from_the_lines(app: Application) -> laravel::Result<()> {
    on_the_eighth(&app);
    let crew = support::crew().await?;

    app.post("/quotes")
        .acting_as(&crew.rep)
        .json(input(&crew.rep, two_lines()))
        .await
        .assert_redirect();

    let quote = latest().await?;
    // Lines: 3 × 450 = 1350 − 10% = 1215 (+8% tax 97.20); 199.99, no tax.
    assert_eq!(quote.number, "Q-2026-0001");
    assert_eq!(
        [&quote.subtotal, &quote.discount_total, &quote.tax_total, &quote.total].map(ToString::to_string),
        ["1549.99", "135.00", "97.20", "1512.19"]
    );
    let lines: Vec<String> = QuoteItem::query()
        .filter(QuoteItem::quote_id.eq(quote.id))
        .order_by(QuoteItem::position)
        .pluck(QuoteItem::line_total)
        .await?
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(lines, ["1215.00", "199.99"]);
    assert_eq!(quote.status, "draft");

    app.post("/quotes")
        .acting_as(&crew.rep)
        .json(input(&crew.rep, two_lines()))
        .await
        .assert_redirect();
    assert_eq!(latest().await?.number, "Q-2026-0002");
    Ok(())
}

#[laravel::test]
async fn editing_replaces_the_lines_and_recomputes(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    app.post("/quotes")
        .acting_as(&crew.rep)
        .json(input(&crew.rep, two_lines()))
        .await
        .assert_redirect();
    let quote = latest().await?;

    app.put(format!("/quotes/{}", quote.id))
        .acting_as(&crew.rep)
        .json(input(
            &crew.rep,
            // The edit form sends back the loaded lines' other columns too.
            json!([{ "id": 1, "quote_id": quote.id, "product_id": null, "position": 1, "description": "Support plan", "quantity": "2", "unit_price": "1000", "tax_rate": "6", "line_total": "1.00" }]),
        ))
        .await
        .assert_redirect_to(format!("/quotes/{}", quote.id));

    let quote = latest().await?;
    let lines = QuoteItem::query()
        .filter(QuoteItem::quote_id.eq(quote.id))
        .count()
        .await?;
    assert_eq!(lines, 1);
    assert_eq!(quote.total.to_string(), "2120.00");
    Ok(())
}

#[laravel::test]
async fn a_quote_needs_lines_with_a_description_and_positive_quantity(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;

    app.post("/quotes")
        .acting_as(&crew.rep)
        .json(input(&crew.rep, json!([])))
        .await
        .assert_invalid_messages(&[("items", "Add at least one line.")]);

    app.post("/quotes")
        .acting_as(&crew.rep)
        .json(input(
            &crew.rep,
            json!([{ "description": "", "quantity": "0", "unit_price": "5" }]),
        ))
        .await
        .assert_invalid_messages(&[
            ("items.0.description", "Describe this line."),
            ("items.0.quantity", "Quantity must be more than 0."),
        ]);
    app.assert_database_count("quotes", 0).await;
    Ok(())
}

#[laravel::test]
async fn quotes_follow_visibility_and_only_link_visible_records(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let hidden = support::account(&crew.outsider, "Hidden").await?;
    let mut body = input(&crew.rep, two_lines());
    body["account_id"] = json!(hidden.id.to_string());

    app.post("/quotes")
        .acting_as(&crew.rep)
        .json(body)
        .await
        .assert_invalid_messages(&[("account_id", "Choose one of your accounts.")]);

    let theirs = quote(&crew.outsider, "draft").await?;
    app.get(format!("/quotes/{}", theirs.id))
        .acting_as(&crew.rep)
        .await
        .assert_not_found();
    app.put(format!("/quotes/{}", theirs.id))
        .acting_as(&crew.rep)
        .json(input(&crew.rep, two_lines()))
        .await
        .assert_not_found();
    app.get(format!("/quotes/{}", theirs.id))
        .acting_as(&crew.admin)
        .await
        .assert_ok();

    app.get("/quotes")
        .acting_as(&crew.rep)
        .await
        .assert_inertia()
        .component("quotes/index")
        .equals("quotes.total", 0)
        .has_count("statuses", 5);
    Ok(())
}

#[laravel::test]
async fn starting_from_a_deal_prefills_its_account_and_contact(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let account = support::account(&crew.rep, "Acme").await?;
    let stage = support::stage("Proposal", 1, 50, "open").await?;
    let mut deal = support::deal(&crew.rep, &stage, "Racking").await?;
    update!(deal { account_id: account.id }).await?;

    app.get(format!("/quotes/create?deal={}", deal.id))
        .acting_as(&crew.rep)
        .await
        .assert_inertia()
        .component("quotes/form")
        .equals("prefill.deal_id", deal.id)
        .equals("prefill.account_id", account.id)
        .has_count("deals", 1);
    Ok(())
}

#[laravel::test]
async fn the_quote_page_shows_its_lines_and_related_records(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let mut body = input(&crew.rep, two_lines());
    body["account_id"] = json!(support::account(&crew.rep, "Acme").await?.id.to_string());
    app.post("/quotes")
        .acting_as(&crew.rep)
        .json(body)
        .await
        .assert_redirect();
    let quote = latest().await?;

    app.get(format!("/quotes/{}", quote.id))
        .acting_as(&crew.rep)
        .await
        .assert_inertia()
        .component("quotes/show")
        .has_count("quote.items", 2)
        .equals("quote.items.0.line_total", "1215.00")
        .equals("quote.account.name", "Acme")
        .equals("quote.owner.id", crew.rep.id)
        .equals("canApprove", false);
    app.get(format!("/quotes/{}/edit", quote.id))
        .acting_as(&crew.rep)
        .await
        .assert_inertia()
        .component("quotes/form")
        .has_count("quote.items", 2);
    Ok(())
}

#[laravel::test]
async fn status_changes_and_deleting(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let quote = quote(&crew.rep, "draft").await?;
    let url = format!("/quotes/{}/status", quote.id);

    app.patch(&url)
        .acting_as(&crew.rep)
        .form([("status", "accepted")])
        .await
        .assert_redirect();
    assert_eq!(Quote::find_or_fail(quote.id).await?.status, "accepted");
    app.patch(&url)
        .acting_as(&crew.rep)
        .form([("status", "pending_approval")])
        .await
        .assert_invalid(&["status"]);

    app.delete(format!("/quotes/{}", quote.id))
        .acting_as(&crew.rep)
        .await
        .assert_redirect_to("/quotes");
    assert!(Quote::find_or_fail(quote.id).await?.deleted_at.is_some());
    app.get(format!("/quotes/{}", quote.id))
        .acting_as(&crew.rep)
        .await
        .assert_not_found();
    Ok(())
}

/// PHP `WorkflowsTest::test_a_discounted_quote_waits_for_a_team_manager_who_approves_or_rejects_it`, from the point
/// the (not yet ported) workflow rule has locked the quote.
#[laravel::test]
async fn a_locked_quote_waits_for_a_team_manager_who_approves_or_rejects_it(app: Application) -> laravel::Result<()> {
    let notifications = notification::fake();
    let crew = support::crew().await?;
    let other_team = create!(app::models::Team { name: "East" }).await?;
    let mut other_manager = User::factory().manager().create().await?;
    update!(other_manager { team_id: other_team.id }).await?;
    app.post("/quotes")
        .acting_as(&crew.rep)
        .json(input(&crew.rep, one_line("20")))
        .await
        .assert_redirect();
    let mut quote = latest().await?;
    update!(quote {
        status: "pending_approval"
    })
    .await?;
    let approval = format!("/quotes/{}/approval", quote.id);

    // Locked: the owner can't edit or send it, and can't approve their own.
    app.put(format!("/quotes/{}", quote.id))
        .acting_as(&crew.rep)
        .json(input(&crew.rep, one_line("20")))
        .await
        .assert_forbidden();
    app.get(format!("/quotes/{}/edit", quote.id))
        .acting_as(&crew.rep)
        .await
        .assert_forbidden();
    app.patch(format!("/quotes/{}/status", quote.id))
        .acting_as(&crew.rep)
        .form([("status", "sent")])
        .await
        .assert_forbidden();
    app.post(&approval)
        .acting_as(&crew.rep)
        .form([("decision", "approved")])
        .await
        .assert_forbidden();
    app.post(&approval)
        .acting_as(&other_manager)
        .form([("decision", "approved")])
        .await
        .assert_not_found();

    app.get(format!("/quotes/{}", quote.id))
        .acting_as(&crew.manager)
        .await
        .assert_inertia()
        .equals("canApprove", true);
    app.post(&approval)
        .acting_as(&crew.manager)
        .form([("decision", "rejected")])
        .await
        .assert_invalid_messages(&[("note", "Give a reason for rejecting.")]);
    app.post(&approval)
        .acting_as(&crew.manager)
        .form([("decision", "rejected"), ("note", "Max 15%")])
        .await
        .assert_redirect();
    let rejected = Quote::find_or_fail(quote.id).await?;
    assert_eq!(
        (
            rejected.status.as_str(),
            rejected.approval_decision.as_deref(),
            rejected.approval_note.as_deref(),
            rejected.approval_by
        ),
        ("draft", Some("rejected"), Some("Max 15%"), Some(crew.manager.id))
    );
    notifications.assert_sent_to_where::<QuoteApproval>(&crew.rep, |sent| {
        sent.mail()
            .is_some_and(|mail| mail.subject() == format!("{} rejected", quote.number))
    });

    // Editing clears the decision so approval rules look at it again.
    app.put(format!("/quotes/{}", quote.id))
        .acting_as(&crew.rep)
        .json(input(&crew.rep, one_line("18")))
        .await
        .assert_redirect();
    let mut quote = Quote::find_or_fail(quote.id).await?;
    assert_eq!(quote.approval_decision, None);

    update!(quote {
        status: "pending_approval"
    })
    .await?;
    app.post(&approval)
        .acting_as(&crew.admin)
        .form([("decision", "approved")])
        .await
        .assert_redirect();
    app.patch(format!("/quotes/{}/status", quote.id))
        .acting_as(&crew.rep)
        .form([("status", "sent")])
        .await
        .assert_redirect();
    let sent = Quote::find_or_fail(quote.id).await?;
    assert_eq!(
        (sent.status.as_str(), sent.approval_decision.as_deref()),
        ("sent", Some("approved"))
    );
    Ok(())
}
