use app::models::User;
use app::two_factor;
use laravel::model::update;
use laravel::testing::prelude::*;

fn confirmed() -> serde_json::Value {
    json!({ "auth": { "password_confirmed_at": laravel::now().timestamp().as_second() } })
}

/// A user with two-factor authentication on, and their secret.
async fn two_factor_user() -> laravel::Result<(User, String)> {
    let mut user = User::factory().create().await?;
    two_factor::enable(&mut user).await?;
    update!(user {
        two_factor_confirmed_at: laravel::now()
    })
    .await?;
    let secret = two_factor::secret(&user)?.expect("a secret");
    Ok((user, secret))
}

#[laravel::test]
async fn the_challenge_needs_a_password_first(app: Application) {
    app.get("/two-factor-challenge").await.assert_redirect_to("/login");
    app.post("/two-factor-challenge")
        .form([("code", "123456")])
        .await
        .assert_redirect_to("/login");
}

#[laravel::test]
async fn signing_in_with_two_factor_asks_for_a_code(app: Application) -> laravel::Result<()> {
    let (user, _) = two_factor_user().await?;

    let response = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    response
        .assert_redirect_to("/two-factor-challenge")
        .assert_guest()
        .assert_session_has("login.id", user.id);

    app.get("/two-factor-challenge")
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .component("auth/two-factor-challenge");
    Ok(())
}

#[laravel::test]
async fn a_right_code_completes_the_sign_in(app: Application) -> laravel::Result<()> {
    let (user, secret) = two_factor_user().await?;
    let challenged = json!({ "login": { "id": user.id, "remember": false } });

    app.post("/two-factor-challenge")
        .from("/two-factor-challenge")
        .with_session(challenged.clone())
        .form([("code", "000000")])
        .await
        .assert_redirect_back_with_errors(&["code"])
        .assert_guest();

    app.post("/two-factor-challenge")
        .with_session(challenged)
        .form([("code", two_factor::current_code(&secret).as_str())])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user)
        .assert_session_missing("login.id");
    Ok(())
}

#[laravel::test]
async fn a_recovery_code_works_once(app: Application) -> laravel::Result<()> {
    let (user, _) = two_factor_user().await?;
    let code = two_factor::recovery_codes(&user)?.remove(0);
    let challenged = json!({ "login": { "id": user.id } });

    app.post("/two-factor-challenge")
        .with_session(challenged.clone())
        .form([("recovery_code", code.as_str())])
        .await
        .assert_authenticated_as(&user);

    app.post("/two-factor-challenge")
        .from("/two-factor-challenge")
        .with_session(challenged)
        .form([("recovery_code", code.as_str())])
        .await
        .assert_redirect_back_with_errors(&["recovery_code"])
        .assert_guest();

    let left = two_factor::recovery_codes(&User::find_or_fail(user.id).await?)?;
    assert_eq!(left.len(), 8);
    assert!(!left.contains(&code));
    Ok(())
}

#[laravel::test]
async fn two_factor_settings_need_the_password_again(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/security")
        .acting_as(&user)
        .await
        .assert_redirect_to("/user/confirm-password");
    app.post("/user/two-factor-authentication")
        .acting_as(&user)
        .header("accept", "application/json")
        .await
        .assert_status(423);
    app.get("/user/confirmed-password-status")
        .acting_as(&user)
        .await
        .assert_json_path("confirmed", false);
    Ok(())
}

#[laravel::test]
async fn the_password_is_confirmed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/user/confirm-password").await.assert_redirect_to("/login");
    app.get("/user/confirm-password")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("auth/confirm-password");
    app.post("/user/confirm-password")
        .from("/user/confirm-password")
        .acting_as(&user)
        .form([("password", "wrong")])
        .await
        .assert_redirect_back_with_errors(&["password"]);

    let response = app
        .post("/user/confirm-password")
        .acting_as(&user)
        .with_session(json!({ "url": { "intended": "/settings/security" } }))
        .form([("password", "password")])
        .await;
    response
        .assert_redirect_to("/settings/security")
        .assert_session_present("auth.password_confirmed_at");
    app.get("/user/confirmed-password-status")
        .acting_as(&user)
        .with_cookies_from(&response)
        .await
        .assert_json_path("confirmed", true);
    Ok(())
}

#[laravel::test]
async fn two_factor_is_set_up_confirmed_and_turned_off(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/user/two-factor-authentication")
        .acting_as(&user)
        .with_session(confirmed())
        .await
        .assert_redirect();
    let user = User::find_or_fail(user.id).await?;
    let secret = two_factor::secret(&user)?.expect("a secret");
    assert!(!user.two_factor_enabled(), "not on until a code confirms it");

    app.get("/user/two-factor-qr-code")
        .acting_as(&user)
        .with_session(confirmed())
        .await
        .assert_ok()
        .assert_json_path_where("svg", |svg: String| svg.starts_with("<svg"));
    app.get("/user/two-factor-secret-key")
        .acting_as(&user)
        .with_session(confirmed())
        .await
        .assert_json_path("secretKey", secret.as_str());
    app.get("/user/two-factor-recovery-codes")
        .acting_as(&user)
        .with_session(confirmed())
        .await
        .assert_json_count(8);

    app.post("/user/confirmed-two-factor-authentication")
        .acting_as(&user)
        .with_session(confirmed())
        .form([("code", "000000")])
        .await
        .assert_session_present("errors.confirmTwoFactorAuthentication.code");
    app.post("/user/confirmed-two-factor-authentication")
        .acting_as(&user)
        .with_session(confirmed())
        .form([("code", two_factor::current_code(&secret).as_str())])
        .await
        .assert_redirect();
    let user = User::find_or_fail(user.id).await?;
    assert!(user.two_factor_enabled());

    let codes = two_factor::recovery_codes(&user)?;
    app.post("/user/two-factor-recovery-codes")
        .acting_as(&user)
        .with_session(confirmed())
        .await
        .assert_redirect();
    let user = User::find_or_fail(user.id).await?;
    assert!(!two_factor::recovery_codes(&user)?.contains(&codes[0]));

    app.delete("/user/two-factor-authentication")
        .acting_as(&user)
        .with_session(confirmed())
        .await
        .assert_redirect();
    let user = User::find_or_fail(user.id).await?;
    assert!(!user.two_factor_enabled() && user.two_factor_secret.is_none());
    Ok(())
}

#[laravel::test]
async fn an_unconfirmed_setup_is_dropped_when_the_security_page_is_revisited(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    two_factor::enable(&mut user).await?;

    let now = laravel::now().timestamp().as_second();
    let session = json!({
        "auth": { "password_confirmed_at": now },
        "two_factor_empty_at": now - 60,
        "two_factor_confirming_at": now - 60,
    });

    // Fortify keeps the secret only in the second the setup began; coming back later drops it.
    app.get("/settings/security")
        .acting_as(&user)
        .with_session(session)
        .await
        .assert_inertia()
        .component("settings/security")
        .equals("canManageTwoFactor", true)
        .equals("twoFactorEnabled", false)
        .equals("requiresConfirmation", true)
        .equals("passwordRules", "minlength: 8;");

    assert!(User::find_or_fail(user.id).await?.two_factor_secret.is_none());
    Ok(())
}
