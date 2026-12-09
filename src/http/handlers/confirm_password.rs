//! Fortify's password confirmation, which guards the security settings and the two-factor endpoints.
use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use serde_json::{Value, json};

use crate::http::handlers::dashboard;
use crate::http::middleware::{CONFIRMED_AT, password_recently_confirmed};
use crate::i18n;
use crate::models::User;

pub async fn show(_user: Authenticated<User>) -> Page {
    inertia::render("auth/confirm-password", props! {})
}

#[laravel::input]
#[validate(authenticated)]
pub struct Confirm {
    password: Option<Password>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    auth: Auth<User>,
    session: Session,
    form: ValidRequest<Confirm>,
) -> laravel::Result<Redirect> {
    let confirmed = match &form.password {
        Some(password) => auth.validate(&user.email, password).await?.is_some(),
        None => false,
    };
    if !confirmed {
        invalid!(password => i18n::t("The provided password is incorrect."));
    }
    session.put(CONFIRMED_AT, laravel::now().timestamp().as_second());
    Ok(Redirect::intended(dashboard::show, ()))
}

/// `GET /user/confirmed-password-status`.
pub async fn status(_user: Authenticated<User>, session: Session) -> Json<Value> {
    Json(json!({ "confirmed": password_recently_confirmed(&session) }))
}
