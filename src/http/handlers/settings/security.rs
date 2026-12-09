//! PHP `Settings\SecurityController`: the password and two-factor authentication.
use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::Valid;
use serde_json::json;

use crate::http::handlers::two_factor::{CONFIRMING_AT, EMPTY_AT, confirmation};
use crate::models::User;
use crate::{i18n, two_factor};

pub async fn edit(Authenticated(mut user): Authenticated<User>, session: Session) -> laravel::Result<Page> {
    ensure_two_factor_state_is_valid(&mut user, &session).await?;
    Ok(inertia::render(
        "settings/security",
        props! {
            canManageTwoFactor => true,
            passwordRules => crate::password_rules_hint(),
            twoFactorEnabled => user.two_factor_enabled(),
            requiresConfirmation => true,
        },
    ))
}

/// Fortify `ensureStateIsValid`: a secret that was enabled but never confirmed is dropped once the user leaves the
/// confirmation step, so a half-finished setup never guards their sign-in.
async fn ensure_two_factor_state_is_valid(user: &mut User, session: &Session) -> laravel::Result<()> {
    let now = laravel::now().timestamp().as_second();
    if !user.two_factor_enabled() {
        session.put(EMPTY_AT, now);
    }
    let unconfirmed = user.two_factor_confirmed_at.is_none();
    if unconfirmed
        && user.two_factor_secret.is_some()
        && session.has(EMPTY_AT)
        && session.get::<i64>(CONFIRMING_AT).is_none()
    {
        session.put(CONFIRMING_AT, now);
    }
    let attempted = session.get::<bool>(confirmation::ATTEMPTED).unwrap_or(false);
    if !attempted && unconfirmed && session.get::<i64>(CONFIRMING_AT).unwrap_or(0) != now {
        two_factor::disable(user).await?;
        session.put(EMPTY_AT, now);
        session.forget(CONFIRMING_AT);
    }
    Ok(())
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

/// `PUT /settings/password`; other sessions of the user are signed out.
pub async fn update(auth: Auth<User>, Valid(form): Valid<UpdatePassword>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;
    inertia::flash(
        "toast",
        json!({ "type": "success", "message": i18n::t("Password updated.") }),
    )?;
    Ok(Redirect::back())
}
