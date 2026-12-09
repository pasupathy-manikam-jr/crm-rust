use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_login_page_offers_the_demo_logins_when_enabled(app: Application) {
    app.get("/login")
        .await
        .assert_inertia()
        .component("auth/login")
        .equals("canResetPassword", true)
        .has("demoLogins");
}

#[laravel::test]
async fn a_user_signs_in_and_lands_on_the_dashboard(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "rep@example.com", password: "Zx123456" }).await?;

    app.post("/login")
        .form([
            ("email", "rep@example.com"),
            ("password", "Zx123456"),
            ("remember", "on"),
        ])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);
    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "rep@example.com" }).await?;

    app.post("/login")
        .from("/login")
        .form([("email", "rep@example.com"), ("password", "wrong")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn signing_out_ends_the_session(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout").acting_as(&user).await.assert_guest();
    Ok(())
}

#[laravel::test]
async fn the_language_switch_sets_the_cookie_and_the_users_locale(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/locale")
        .acting_as(&user)
        .form([("locale", "ms")])
        .await
        .assert_cookie("locale", "ms");

    assert_eq!(User::find_or_fail(user.id).await?.locale.as_deref(), Some("ms"));
    Ok(())
}
