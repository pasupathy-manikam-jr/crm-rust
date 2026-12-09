mod support;

use app::models::{Lead, Note, WebForm};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

async fn form(owner_id: u64) -> laravel::Result<WebForm> {
    create!(WebForm {
        name: "Contact us",
        token: "a-secret-token-for-the-contact-us-form-x",
        owner_id,
        active: true
    })
    .await
}

#[laravel::test]
async fn a_submission_without_login_or_csrf_creates_a_lead_owned_by_the_forms_owner(
    app: Application,
) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let form = form(crew.rep.id).await?;

    app.post(format!("/f/{}", form.token))
        .form([
            ("first_name", "Aina"),
            ("last_name", "Zakaria"),
            ("email", "aina@teraju.example"),
            ("company", "Teraju"),
            ("message", "Need 40 trackers."),
        ])
        .await
        .assert_ok()
        .assert_see("Thank you");

    let lead = Lead::query().first_or_fail().await?;
    assert_eq!(
        (lead.owner_id, lead.source.as_deref(), lead.status.as_str()),
        (crew.rep.id, Some("website"), "new")
    );
    let note = Note::query().first_or_fail().await?;
    assert_eq!((note.notable_type.as_str(), note.notable_id), ("lead", lead.id));
    assert!(note.body.contains("Need 40 trackers."));
    assert_eq!(WebForm::find_or_fail(form.id).await?.submissions, 1);
    app.assert_database_has(
        "audit_logs",
        json!({ "auditable_type": "lead", "auditable_id": lead.id, "event": "created" }),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn it_redirects_when_a_thank_you_page_is_set_and_validates_names(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let mut form = form(crew.rep.id).await?;
    update!(form {
        redirect_url: "https://example.com/thanks"
    })
    .await?;
    let url = format!("/f/{}", form.token);

    app.post(&url)
        .form([("first_name", "A"), ("last_name", "B")])
        .await
        .assert_redirect_to("https://example.com/thanks");
    app.post(&url)
        .form([("first_name", "")])
        .await
        .assert_invalid(&["first_name", "last_name"]);
    app.post(&url)
        .header("accept", "application/json")
        .form([("first_name", "A"), ("last_name", "B")])
        .await
        .assert_json_path("ok", true);
    Ok(())
}

#[laravel::test]
async fn bots_filling_the_honeypot_get_thanked_but_create_nothing(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let form = form(crew.rep.id).await?;

    app.post(format!("/f/{}", form.token))
        .form([
            ("first_name", "Spam"),
            ("last_name", "Bot"),
            ("website_url", "http://spam.example"),
        ])
        .await
        .assert_ok();

    app.assert_database_count("leads", 0).await;
    Ok(())
}

#[laravel::test]
async fn unknown_or_inactive_forms_are_not_found_and_submissions_are_rate_limited(
    app: Application,
) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let mut form = form(crew.rep.id).await?;
    let url = format!("/f/{}", form.token);
    let names = [("first_name", "A"), ("last_name", "B")];

    app.post("/f/not-a-real-token").form(names).await.assert_not_found();
    update!(form { active: false }).await?;
    app.post(&url).form(names).await.assert_not_found();

    update!(form { active: true }).await?;
    for _ in 0..8 {
        app.post(&url).form(names).await.assert_ok();
    }
    app.post(&url).form(names).await.assert_too_many_requests();
    Ok(())
}

#[laravel::test]
async fn only_admins_and_managers_manage_forms(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let form = form(crew.rep.id).await?;

    app.get("/web-forms").acting_as(&crew.rep).await.assert_forbidden();
    app.get("/web-forms")
        .acting_as(&crew.manager)
        .await
        .assert_inertia()
        .component("web-forms/index")
        .equals("forms.0.owner.id", crew.rep.id)
        .equals("forms.0.submit_url", format!("http://localhost/f/{}", form.token))
        .missing("forms.0.token");

    let owner = crew.manager.id.to_string();
    app.post("/web-forms")
        .acting_as(&crew.manager)
        .form([
            ("name", "Demo request"),
            ("owner_id", owner.as_str()),
            ("redirect_url", "ftp://x"),
        ])
        .await
        .assert_invalid(&["redirect_url"]);
    app.post("/web-forms")
        .from("/web-forms")
        .acting_as(&crew.manager)
        .form([("name", "Demo request"), ("owner_id", owner.as_str())])
        .await
        .assert_redirect_back_without_errors();
    let created = WebForm::query()
        .filter(WebForm::name.eq("Demo request"))
        .first_or_fail()
        .await?;
    assert_eq!((created.token.len(), created.active), (40, true));

    app.put(format!("/web-forms/{}", created.id))
        .from("/web-forms")
        .acting_as(&crew.manager)
        .form([("name", "Demo"), ("owner_id", owner.as_str()), ("active", "inactive")])
        .await
        .assert_redirect_back_without_errors();
    assert!(!WebForm::find_or_fail(created.id).await?.active);
    app.delete(format!("/web-forms/{}", created.id))
        .acting_as(&crew.manager)
        .await
        .assert_redirect();
    assert!(WebForm::find(created.id).await?.is_none());
    Ok(())
}
