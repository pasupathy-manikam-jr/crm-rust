use app::models::User;
use laravel::auth::ResetPasswordEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_forgot_password_page_shows_the_status(app: Application) {
    app.get("/forgot-password")
        .with_session(json!({ "status": "We have emailed your password reset link." }))
        .await
        .assert_inertia()
        .component("auth/forgot-password")
        .equals("status", "We have emailed your password reset link.");
}

#[laravel::test]
async fn a_reset_link_is_mailed_and_resets_the_password(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .from("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect_to("/forgot-password")
        .assert_session_has("status", "We have emailed your password reset link.");

    let emails = mail.queued::<ResetPasswordEmail>();
    assert_eq!(emails.len(), 1);
    let token = emails[0].mailable().token.clone();

    app.get(format!("/reset-password/{token}?email={}", user.email))
        .await
        .assert_inertia()
        .component("auth/reset-password")
        .equals("token", token.as_str())
        .equals("email", user.email.as_str())
        .equals("passwordRules", "minlength: 8;");

    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_to("/login")
        .assert_session_has("status", "Your password has been reset.");

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password")])
        .await
        .assert_authenticated_as(&user);
    Ok(())
}

#[laravel::test]
async fn an_unknown_email_gets_the_same_answer_and_no_mail(app: Application) {
    let mail = mail::fake();

    app.post("/forgot-password")
        .from("/forgot-password")
        .form([("email", "nobody@example.com")])
        .await
        .assert_session_has("status", "We have emailed your password reset link.");

    mail.assert_nothing_sent();
}

#[laravel::test]
async fn an_invalid_token_is_refused(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/reset-password")
        .from("/reset-password/invalid-token")
        .form([
            ("token", "invalid-token"),
            ("email", user.email.as_str()),
            ("password", "newpassword123"),
            ("password_confirmation", "newpassword123"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email"]);
    Ok(())
}
