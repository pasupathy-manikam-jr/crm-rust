mod support;

use app::models::{Account, AuditLog, Contact, User};
use laravel::testing::prelude::*;
use serde_json::json;

async fn listed_names(app: &Application, viewer: &User) -> Vec<String> {
    let mut names = Vec::new();
    app.get("/accounts")
        .acting_as(viewer)
        .await
        .assert_inertia()
        .component("accounts/index")
        .satisfies("accounts.data", |rows: Vec<serde_json::Value>| {
            names = rows
                .iter()
                .map(|row| row["name"].as_str().unwrap_or_default().to_owned())
                .collect();
            true
        });
    names.sort();
    names
}

#[laravel::test]
async fn each_role_lists_only_the_records_it_may_see(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    support::account(&crew.manager, "Manager Co").await?;
    support::account(&crew.rep, "Rep Co").await?;
    support::account(&crew.outsider, "Outsider Co").await?;

    assert_eq!(
        listed_names(&app, &crew.admin).await,
        ["Manager Co", "Outsider Co", "Rep Co"]
    );
    assert_eq!(listed_names(&app, &crew.manager).await, ["Manager Co", "Rep Co"]);
    assert_eq!(listed_names(&app, &crew.rep).await, ["Rep Co"]);
    Ok(())
}

#[laravel::test]
async fn records_outside_a_users_view_are_not_found(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let account = support::account(&crew.outsider, "Hidden").await?;
    let url = format!("/accounts/{}", account.id);

    app.get(&url).acting_as(&crew.rep).await.assert_not_found();
    app.put(&url)
        .acting_as(&crew.rep)
        .form([("name", "X")])
        .await
        .assert_not_found();
    app.delete(&url).acting_as(&crew.rep).await.assert_not_found();
    assert!(Account::find_or_fail(account.id).await?.deleted_at.is_none());
    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_login(app: Application) {
    app.get("/accounts").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn adding_an_account_saves_it_logs_it_and_opens_its_page(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let owner = crew.rep.id.to_string();

    let response = app
        .post("/accounts")
        .acting_as(&crew.rep)
        .form([
            ("name", "Teraju Logistics Sdn Bhd"),
            ("website", "https://teraju.example"),
            ("owner_id", &owner),
        ])
        .await;

    let account = Account::query()
        .filter(Account::name.eq("Teraju Logistics Sdn Bhd"))
        .first_or_fail()
        .await?;
    response.assert_redirect_to(format!("/accounts/{}", account.id));
    assert_eq!(account.owner_id, crew.rep.id);
    let log = AuditLog::query()
        .filter(AuditLog::auditable_id.eq(account.id))
        .first_or_fail()
        .await?;
    assert_eq!(log.event, "created");
    assert_eq!(
        log.changes.as_ref().and_then(|changes| changes.get("name")),
        Some(&json!([null, "Teraju Logistics Sdn Bhd"]))
    );
    Ok(())
}

#[laravel::test]
async fn a_likely_duplicate_is_flagged_when_added(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    support::account(&crew.rep, "Teraju Logistics").await?;
    let owner = crew.rep.id.to_string();

    app.post("/accounts")
        .acting_as(&crew.rep)
        .form([("name", "Teraju Logistics Sdn Bhd"), ("owner_id", &owner)])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast.type", "warning");
    Ok(())
}

#[laravel::test]
async fn required_fields_and_foreign_owners_are_rejected(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;

    app.post("/accounts")
        .acting_as(&crew.rep)
        .await
        .assert_invalid_messages(&[
            ("name", "The name field is required."),
            ("owner_id", "The owner id field is required."),
        ]);

    let outsider = crew.outsider.id.to_string();
    app.post("/accounts")
        .acting_as(&crew.rep)
        .form([("name", "Acme"), ("owner_id", &outsider)])
        .await
        .assert_invalid_messages(&[("owner_id", "The selected owner id is invalid.")]);
    Ok(())
}

#[laravel::test]
async fn updating_an_account_logs_what_changed(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let account = support::account(&crew.rep, "Acme").await?;
    let owner = crew.rep.id.to_string();

    app.put(format!("/accounts/{}", account.id))
        .acting_as(&crew.rep)
        .from(&format!("/accounts/{}", account.id))
        .form([("name", "Acme Sdn Bhd"), ("owner_id", &owner)])
        .await
        .assert_redirect_back_without_errors();

    let log = AuditLog::query()
        .filter(AuditLog::auditable_id.eq(account.id) & AuditLog::event.eq("updated"))
        .first_or_fail()
        .await?;
    assert_eq!(log.changes, Some(json!({ "name": ["Acme", "Acme Sdn Bhd"] })));
    Ok(())
}

#[laravel::test]
async fn deleting_an_account_keeps_its_contacts_without_an_account(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let account = support::account(&crew.rep, "Acme").await?;
    let contact = support::contact(&crew.rep, "Zakaria", Some(account.id)).await?;

    app.delete(format!("/accounts/{}", account.id))
        .acting_as(&crew.rep)
        .await
        .assert_redirect_to("/accounts");

    assert!(Account::find_or_fail(account.id).await?.deleted_at.is_some());
    assert_eq!(Contact::find_or_fail(contact.id).await?.account_id, None);
    Ok(())
}

#[laravel::test]
async fn the_account_page_shows_its_contacts_and_tabs(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let account = support::account(&crew.rep, "Acme").await?;
    support::contact(&crew.rep, "Zakaria", Some(account.id)).await?;

    app.get(format!("/accounts/{}", account.id))
        .acting_as(&crew.admin)
        .await
        .assert_inertia()
        .component("accounts/show")
        .equals("account.name", "Acme")
        .equals("account.owner.name", crew.rep.name.as_str())
        .has_count("account.contacts", 1)
        .has("activities")
        .has("notes")
        .has("attachments")
        .has("history");
    Ok(())
}

#[laravel::test]
async fn the_inertia_form_posts_json_with_ids_as_text(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;

    app.post("/accounts")
        .acting_as(&crew.rep)
        .json(json!({ "name": "Acme", "email": "", "owner_id": crew.rep.id.to_string(), "custom_fields": {} }))
        .await
        .assert_redirect();

    let account = Account::query()
        .filter(Account::name.eq("Acme"))
        .first_or_fail()
        .await?;
    assert_eq!(account.email, None);
    Ok(())
}
