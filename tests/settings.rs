use app::models::{PersonalAccessToken, User};
use laravel::hash;
use laravel::testing::prelude::*;
use sha2::{Digest, Sha256};

#[laravel::test]
async fn settings_open_on_the_profile(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings").await.assert_redirect_to("/login");
    app.get("/settings")
        .acting_as(&user)
        .await
        .assert_redirect_to("/settings/profile");
    app.get("/settings/profile")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("settings/profile")
        .equals("mustVerifyEmail", false);
    for (url, page) in [
        ("/settings/appearance", "settings/appearance"),
        ("/settings/user-guide", "settings/user-guide"),
    ] {
        app.get(url).acting_as(&user).await.assert_inertia().component(page);
    }
    Ok(())
}

#[laravel::test]
async fn the_profile_is_updated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Test User"), ("email", "test@example.com")])
        .await
        .assert_redirect_to("/settings/profile");

    let user = User::find_or_fail(user.id).await?;
    assert_eq!(
        (user.name.as_str(), user.email.as_str()),
        ("Test User", "test@example.com")
    );
    assert!(user.email_verified_at.is_none());
    Ok(())
}

#[laravel::test]
async fn keeping_the_email_keeps_it_verified(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Test User"), ("email", user.email.as_str())])
        .await
        .assert_redirect_to("/settings/profile");

    assert!(User::find_or_fail(user.id).await?.email_verified_at.is_some());
    Ok(())
}

#[laravel::test]
async fn another_users_email_is_refused(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.patch("/settings/profile")
        .from("/settings/profile")
        .acting_as(&user)
        .form([("name", "Test User"), ("email", other.email.as_str())])
        .await
        .assert_redirect_back_with_errors(&["email"]);
    Ok(())
}

#[laravel::test]
async fn users_cannot_delete_their_own_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.delete("/settings/profile")
        .acting_as(&user)
        .await
        .assert_status(405);
    app.assert_model_exists(&user).await;
    Ok(())
}

#[laravel::test]
async fn the_password_is_updated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/password")
        .from("/settings/security")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_back_without_errors();

    let user = User::find_or_fail(user.id).await?;
    assert!(hash::check("new-password", &user.password).await);
    Ok(())
}

#[laravel::test]
async fn the_current_password_must_be_right(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/password")
        .from("/settings/security")
        .acting_as(&user)
        .form([
            ("current_password", "wrong-password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["current_password"]);
    Ok(())
}

#[laravel::test]
async fn tokens_are_created_listed_and_revoked_by_their_owner(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    let response = app
        .post("/settings/api-tokens")
        .from("/settings/api-tokens")
        .acting_as(&user)
        .form([("name", "Sync"), ("access", "write")])
        .await;
    response.assert_redirect_to("/settings/api-tokens");

    let token = PersonalAccessToken::query()
        .filter(PersonalAccessToken::owned_by(&user))
        .first()
        .await?
        .expect("a token");
    assert_eq!(token.tokenable_type, "App\\Models\\User");
    assert_eq!(token.ability_list(), ["read", "write"]);

    app.get("/settings/api-tokens")
        .acting_as(&user)
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .component("settings/api-tokens")
        .has_flash("newToken")
        .has_count("tokens", 1)
        .equals("tokens.0.name", "Sync")
        .equals("apiBase", "http://localhost/api/v1")
        .has_count("types", 6);

    app.delete(format!("/settings/api-tokens/{}", token.id))
        .acting_as(&other)
        .await
        .assert_not_found();
    app.delete(format!("/settings/api-tokens/{}", token.id))
        .from("/settings/api-tokens")
        .acting_as(&user)
        .await
        .assert_redirect_to("/settings/api-tokens");
    app.assert_model_missing(&token).await;
    Ok(())
}

#[laravel::test]
async fn the_plain_token_is_its_id_and_the_secret_of_the_stored_hash(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app
        .post("/settings/api-tokens")
        .acting_as(&user)
        .form([("name", "Reports"), ("access", "read")])
        .follow_redirects()
        .await;

    let token = PersonalAccessToken::query()
        .filter(PersonalAccessToken::owned_by(&user))
        .first()
        .await?
        .expect("a token");
    assert_eq!(token.ability_list(), ["read"]);
    let page = response.assert_inertia();
    let plain = page.page().flash["newToken"].as_str().expect("the new token");
    let (id, secret) = plain.split_once('|').expect("{id}|{secret}");
    assert_eq!(id, token.id.to_string());
    assert_eq!(secret.len(), 40);
    assert_eq!(hex::encode(Sha256::digest(secret)), token.token);
    Ok(())
}

#[laravel::test]
async fn a_token_needs_a_name_and_a_known_access(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/settings/api-tokens")
        .from("/settings/api-tokens")
        .acting_as(&user)
        .form([("name", ""), ("access", "admin")])
        .await
        .assert_redirect_back_with_errors(&["name", "access"]);
    Ok(())
}
