mod support;

use app::clock;
use app::models::{Lead, PersonalAccessToken, SupportCase, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::json;
use sha2::{Digest, Sha256};

/// A Sanctum token for the user, as Settings → API tokens issues it.
async fn token(user: &User, abilities: &[&str]) -> laravel::Result<String> {
    let secret = "s".repeat(40);
    let token = create!(PersonalAccessToken {
        tokenable_type: PersonalAccessToken::USER_TYPE,
        tokenable_id: user.id,
        name: "test",
        token: hex::encode(Sha256::digest(&secret)),
        abilities: serde_json::to_string(abilities)?,
    })
    .await?;
    Ok(format!("{}|{secret}", token.id))
}

fn on_the_eighth(app: &Application) {
    app.travel_to(clock::parse_local("2026-10-08 10:00").expect("a valid local time"));
}

#[laravel::test]
async fn listing_is_scoped_to_what_the_token_user_sees_and_filters(app: Application) -> laravel::Result<()> {
    on_the_eighth(&app);
    let crew = support::crew().await?;
    let mut old = support::lead(&crew.rep, "Aina", "new").await?;
    update!(old {
        updated_at: clock::parse_local("2026-10-01 09:00")
    })
    .quietly()
    .await?;
    let new = support::lead(&crew.rep, "Bala", "new").await?;
    let hidden = support::lead(&crew.outsider, "Hidden", "new").await?;
    let read = token(&crew.rep, &["read"]).await?;

    app.get("/api/v1/leads")
        .token(&read)
        .await
        .assert_ok()
        .assert_json_path("meta.total", 2)
        .assert_json_path("data.0.type", "lead")
        .assert_json_path("data.0.id", old.id)
        .assert_json_path("data.0.url", format!("http://localhost/leads/{}", old.id).as_str());
    app.get("/api/v1/leads?search=bala")
        .token(&read)
        .await
        .assert_json_path("meta.total", 1);
    app.get("/api/v1/leads?updated_since=2026-10-05")
        .token(&read)
        .await
        .assert_json_path("meta.total", 1)
        .assert_json_path("data.0.id", new.id);
    app.get(format!("/api/v1/leads/{}", hidden.id))
        .token(&read)
        .await
        .assert_not_found();
    app.get("/api/v1/me")
        .token(&read)
        .await
        .assert_exact_json(json!({ "id": crew.rep.id, "name": crew.rep.name, "email": crew.rep.email }));
    app.get("/api/v1/leads").json(json!({})).await.assert_unauthorized();
    app.get("/api/v1/leads").token("1|wrong").await.assert_unauthorized();
    Ok(())
}

#[laravel::test]
async fn a_read_token_cannot_write(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    app.post("/api/v1/leads")
        .token(token(&crew.rep, &["read"]).await?)
        .json(json!({ "first_name": "A", "last_name": "B", "status": "new" }))
        .await
        .assert_forbidden();
    assert_eq!(Lead::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn create_validates_like_the_app_and_defaults_the_owner(app: Application) -> laravel::Result<()> {
    on_the_eighth(&app);
    let crew = support::crew().await?;
    let write = token(&crew.rep, &["read", "write"]).await?;

    app.post("/api/v1/leads")
        .token(&write)
        .json(json!({ "first_name": "Aina", "status": "new" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["last_name"]);
    app.post("/api/v1/leads")
        .token(&write)
        .json(json!({ "first_name": "Aina", "last_name": "Rahman", "status": "converted" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["status"]);

    app.post("/api/v1/leads")
        .token(&write)
        .json(json!({ "first_name": "Aina", "last_name": "Rahman", "status": "new", "email": "aina@example.com" }))
        .await
        .assert_created()
        .assert_json_path("data.owner_id", crew.rep.id)
        .assert_json_path("data.full_name", "Aina Rahman");

    let account = support::account(&crew.rep, "Teraju").await?;
    app.post("/api/v1/cases")
        .token(&write)
        .json(json!({ "subject": "Tracker offline", "account_id": account.id, "priority": "urgent", "status": "open" }))
        .await
        .assert_created()
        .assert_json_path("data.number", "C-2026-0001")
        .assert_json_path("data.priority", "urgent");
    Ok(())
}

#[laravel::test]
async fn patch_changes_only_what_is_sent_and_delete_removes(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let lead = support::lead(&crew.rep, "Rahman", "new").await?;
    let write = token(&crew.rep, &["read", "write"]).await?;

    app.patch(format!("/api/v1/leads/{}", lead.id))
        .token(&write)
        .json(json!({ "status": "qualified" }))
        .await
        .assert_ok()
        .assert_json_path("data.status", "qualified")
        .assert_json_path("data.last_name", "Rahman");

    app.delete(format!("/api/v1/leads/{}", lead.id))
        .token(&write)
        .json(json!({}))
        .await
        .assert_no_content();
    assert!(Lead::find_or_fail(lead.id).await?.deleted_at.is_some());

    let case = create!(SupportCase {
        number: "C-2026-0009",
        subject: "Theirs",
        owner_id: crew.outsider.id,
    })
    .await?;
    app.patch(format!("/api/v1/cases/{}", case.id))
        .token(&write)
        .json(json!({ "status": "closed" }))
        .await
        .assert_not_found();
    Ok(())
}
