//! Fortify's forgot / reset password pages, on the framework's reset tokens and `ResetPasswordEmail`.
use laravel::auth::Passwords;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::session;
use crate::i18n;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[validate(required, email)]
    email: String,
}

pub async fn create(session: Session) -> Page {
    inertia::render(
        "auth/forgot-password",
        props! { status => session.get::<String>("status") },
    )
}

/// The same answer whether or not the email has an account, so the form can't be used to find accounts.
pub async fn store(passwords: Passwords<User>, Valid(form): Valid<ForgotPassword>) -> laravel::Result<Redirect> {
    passwords.send_reset_link(&form.email).await?;
    Ok(Redirect::back().with("status", i18n::t("We have emailed your password reset link.")))
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required)]
    token: String,
    #[validate(required, email)]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

#[laravel::auth::page(reset_password)]
pub async fn edit(Params(token): Params<String>, Query(ResetLink { email }): Query<ResetLink>) -> Page {
    inertia::render(
        "auth/reset-password",
        props! { email => email, token => token, passwordRules => crate::password_rules_hint() },
    )
}

pub async fn update(passwords: Passwords<User>, Valid(form): Valid<ResetPassword>) -> laravel::Result<Redirect> {
    passwords.reset(&form.email, &form.token, &form.password).await?;
    Ok(Redirect::route(session::create, ()).with("status", i18n::t("Your password has been reset.")))
}
