use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};
use serde_json::json;

use crate::config::crm::crm;
use crate::http::handlers::dashboard;
use crate::http::handlers::two_factor::challenge;
use crate::i18n;
use crate::models::User;
use crate::seeders::LOGINS;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    /// The Radix checkbox posts "on" when ticked.
    #[serde(default)]
    remember: Option<String>,
}

#[laravel::auth::page(login)]
pub async fn create(session: Session) -> Page {
    let demo_logins = if crm().demo_logins {
        LOGINS.iter().map(|(name, email, password, role)| json!({ "name": name, "email": email, "password": password, "role": role })).collect()
    } else {
        Vec::new()
    };
    inertia::render(
        "auth/login",
        props! {
            canResetPassword => true,
            status => session.get::<String>("status"),
            demoLogins => demo_logins,
        },
    )
}

/// Fortify's login with the PHP app's throttle (5 a minute per email and IP).
pub async fn store(auth: Auth<User>, session: Session, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", login.email.to_lowercase(), login.request().ip());
    rate_limit::check(&key, limit).await??;

    let Some(mut user) = auth.validate(&login.email, &login.password).await? else {
        rate_limit::hit(&key, limit).await?;
        invalid!(email => i18n::t("These credentials do not match our records."));
    };
    let remember = login
        .remember
        .as_deref()
        .is_some_and(|value| matches!(value, "on" | "1" | "true"));

    // A language picked on the sign-in page carries over to the account.
    if let Some(locale) = login
        .request()
        .cookie("locale")
        .filter(|locale| i18n::is_supported(locale))
        && user.locale.as_deref() != Some(locale.as_str())
    {
        update!(user { locale: Some(locale) }).await?;
    }

    // Fortify `RedirectIfTwoFactorAuthenticatable`: the password is right; the code is asked for next.
    if user.two_factor_enabled() {
        session.put(challenge::LOGIN_ID, user.id);
        session.put(challenge::LOGIN_REMEMBER, remember);
        return Ok(Redirect::route(challenge::create, ()));
    }

    rate_limit::clear(&key).await?;
    auth.login(&user).remember(remember).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();

    Ok(Redirect::route(crate::http::handlers::welcome::show, ()))
}
