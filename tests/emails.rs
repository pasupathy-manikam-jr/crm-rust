mod support;

use app::models::{Activity, Contact};
use laravel::mail::{self, Message};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn sending_mails_from_the_users_name_and_logs_a_done_email_activity(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let crew = support::crew().await?;
    let contact = create!(Contact {
        first_name: "Aina",
        last_name: "Zakaria",
        email: "aina@teraju.example",
        owner_id: crew.rep.id,
    })
    .await?;

    app.post("/emails")
        .acting_as(&crew.rep)
        .from(&format!("/contacts/{}", contact.id))
        .form([
            ("regarding_type", "contact"),
            ("regarding_id", contact.id.to_string().as_str()),
            ("to", "aina@teraju.example"),
            ("cc", "ops@teraju.example"),
            ("subject", "Your quotation"),
            ("body", "Hi Aina, attached as discussed."),
        ])
        .await
        .assert_redirect_back_without_errors();

    let rep = crew.rep.clone();
    mail.assert_sent_where::<Message>(|sent| {
        sent.has_to("aina@teraju.example")
            && sent.has_cc("ops@teraju.example")
            && sent.reply_to().iter().any(|address| address.email() == rep.email)
            && sent.subject() == "Your quotation"
            && sent
                .text()
                .is_some_and(|text| text.ends_with(&format!("--\n{}\n{}", rep.name, rep.email)))
    });

    let activity = Activity::query()
        .filter(Activity::regarding_type.eq("contact") & Activity::regarding_id.eq(contact.id))
        .first_or_fail()
        .await?;
    assert_eq!(
        (activity.kind.as_str(), activity.subject.as_str()),
        ("email", "Your quotation")
    );
    assert!(activity.done_at.is_some());
    assert!(activity.notes.unwrap_or_default().contains("Hi Aina"));
    Ok(())
}

#[laravel::test]
async fn it_validates_and_only_emails_from_visible_records(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let crew = support::crew().await?;
    let hidden = support::contact(&crew.outsider, "Lim", None).await?;
    let id = hidden.id.to_string();

    app.post("/emails")
        .acting_as(&crew.rep)
        .form([
            ("regarding_type", "contact"),
            ("regarding_id", id.as_str()),
            ("to", "bad"),
            ("subject", ""),
            ("body", ""),
        ])
        .await
        .assert_invalid_messages(&[
            ("to", "The recipient field must be a valid email address."),
            ("subject", "The subject field is required."),
            ("body", "The message field is required."),
        ]);

    app.post("/emails")
        .acting_as(&crew.rep)
        .form([
            ("regarding_type", "contact"),
            ("regarding_id", id.as_str()),
            ("to", "lim@example.com"),
            ("subject", "Hello"),
            ("body", "Hi"),
        ])
        .await
        .assert_invalid_messages(&[("regarding_id", "Choose a record you can see.")]);
    mail.assert_nothing_sent();
    Ok(())
}
