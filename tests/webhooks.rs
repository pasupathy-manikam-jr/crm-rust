mod support;

use app::crm::webhooks;
use app::models::Webhook;
use laravel::http::client;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::json;

fn receivers_anywhere() -> Application {
    app::testing::configure()
        .with_env("WEBHOOKS_ALLOW_PRIVATE", "true")
        .create()
}

async fn webhook(events: &[&str]) -> laravel::Result<Webhook> {
    create!(Webhook {
        url: "https://hooks.test/crm",
        events: json!(events),
        secret: "s3cret".to_owned(),
        active: true,
    })
    .await
}

#[laravel::test(app = receivers_anywhere)]
async fn subscribed_events_are_posted_signed_and_others_are_not(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with("hooks.test/*", "ok");
    let hook = webhook(&["lead.created", "lead.deleted"]).await?;
    let crew = support::crew().await?;

    let mut lead = support::lead(&crew.rep, "Rahman", "new").await?;
    update!(lead { first_name: "Aina R" }).await?;
    update!(lead {
        deleted_at: laravel::now()
    })
    .await?;

    http.assert_sent_count(2);
    http.assert_sent(|request| {
        let body = std::str::from_utf8(request.body()).unwrap_or_default();
        let signature = format!("sha256={}", webhooks::sign(body, "s3cret"));
        request.data()["event"] == "lead.created"
            && request.data()["data"]["id"] == lead.id
            && request.data()["data"]["first_name"] == "Hafiz"
            && request.has_header("X-OricCRM-Signature", &signature)
    });
    http.assert_sent(|request| request.data()["event"] == "lead.deleted");
    assert_eq!(Webhook::find_or_fail(hook.id).await?.last_status, Some(200));
    Ok(())
}

#[laravel::test(app = receivers_anywhere)]
async fn a_failing_receiver_is_recorded(_app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("hooks.test/*", client::response().status(500).body("nope"));
    let hook = webhook(&["lead.created"]).await?;
    let crew = support::crew().await?;

    support::lead(&crew.rep, "Rahman", "new").await?;

    let hook = Webhook::find_or_fail(hook.id).await?;
    assert_eq!(
        (hook.last_status, hook.last_error.as_deref()),
        (Some(500), Some("HTTP 500"))
    );
    Ok(())
}

#[laravel::test]
async fn private_and_local_addresses_are_refused(app: Application) -> laravel::Result<()> {
    for url in [
        "http://127.0.0.1/hook",
        "http://10.1.2.3/hook",
        "http://169.254.169.254/latest",
        "ftp://93.184.216.34/",
    ] {
        assert!(!webhooks::is_allowed_url(url).await, "{url}");
    }
    assert!(webhooks::is_allowed_url("https://93.184.216.34/hook").await);

    let crew = support::crew().await?;
    app.post("/webhooks")
        .acting_as(&crew.admin)
        .json(json!({ "url": "http://127.0.0.1:8000/x", "events": ["lead.created"] }))
        .await
        .assert_invalid(&["url"]);
    Ok(())
}

#[laravel::test(app = receivers_anywhere)]
async fn only_admins_manage_webhooks_and_the_test_button_pings(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("hooks.test/*", "ok");
    let crew = support::crew().await?;

    app.get("/webhooks").acting_as(&crew.rep).await.assert_forbidden();
    app.post("/webhooks")
        .acting_as(&crew.admin)
        .json(json!({ "url": "https://hooks.test/a", "events": ["deal.updated", "nope.created"] }))
        .await
        .assert_invalid(&["events.1"]);
    app.post("/webhooks")
        .from("/webhooks")
        .acting_as(&crew.admin)
        .json(json!({ "url": "https://hooks.test/a", "events": ["deal.updated"] }))
        .await
        .assert_redirect_back_without_errors();
    let hook = Webhook::query().first_or_fail().await?;
    assert_eq!(hook.secret.len(), 48);
    assert!(hook.active);

    app.post(format!("/webhooks/{}/test", hook.id))
        .from("/webhooks")
        .acting_as(&crew.admin)
        .await
        .assert_redirect_back();
    http.assert_sent(|request| request.data()["event"] == "ping");
    assert_eq!(Webhook::find_or_fail(hook.id).await?.last_status, Some(200));

    app.get("/webhooks")
        .acting_as(&crew.admin)
        .await
        .assert_inertia()
        .has_count("webhooks", 1)
        .equals("webhooks.0.secret", hook.secret.as_str());

    app.put(format!("/webhooks/{}", hook.id))
        .from("/webhooks")
        .acting_as(&crew.admin)
        .json(json!({ "url": "https://hooks.test/b", "events": ["lead.created"], "active": "0" }))
        .await
        .assert_redirect_back_without_errors();
    let saved = Webhook::find_or_fail(hook.id).await?;
    assert_eq!((saved.url.as_str(), saved.active), ("https://hooks.test/b", false));
    app.delete(format!("/webhooks/{}", hook.id))
        .from("/webhooks")
        .acting_as(&crew.admin)
        .await
        .assert_redirect_back();
    assert_eq!(Webhook::query().count().await?, 0);
    Ok(())
}
