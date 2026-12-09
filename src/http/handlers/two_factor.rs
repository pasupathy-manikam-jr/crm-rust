//! Fortify's two-factor settings (behind password confirmation) and the sign-in challenge.
use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::validation::{InvalidInput, ValidRequest};
use serde_json::{Value, json};

use crate::i18n;
use crate::models::User;
use crate::two_factor;

/// Fortify's session markers for a setup in progress (`InteractsWithTwoFactorState`).
pub const EMPTY_AT: &str = "two_factor_empty_at";
pub const CONFIRMING_AT: &str = "two_factor_confirming_at";

/// `POST /user/two-factor-authentication`: a new secret, waiting for a code to confirm it.
pub async fn store(Authenticated(mut user): Authenticated<User>, session: Session) -> laravel::Result<Redirect> {
    two_factor::enable(&mut user).await?;
    if user.two_factor_confirmed_at.is_none() {
        session.forget(CONFIRMING_AT);
    }
    Ok(Redirect::back().with("status", "two-factor-authentication-enabled"))
}

/// `DELETE /user/two-factor-authentication`.
pub async fn destroy(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    two_factor::disable(&mut user).await?;
    Ok(Redirect::back().with("status", "two-factor-authentication-disabled"))
}

pub mod confirmation {
    use super::*;

    #[laravel::input]
    #[validate(authenticated)]
    pub struct Confirm {
        #[serde(default)]
        code: String,
    }

    /// The marker that a confirmation was tried, so the security page keeps the unconfirmed secret.
    pub const ATTEMPTED: &str = "two_factor_confirm_attempted";

    /// `POST /user/confirmed-two-factor-authentication`. Errors go in Fortify's `confirmTwoFactorAuthentication`
    /// bag, where the setup modal reads them.
    pub async fn store(
        Authenticated(mut user): Authenticated<User>,
        session: Session,
        form: ValidRequest<Confirm>,
    ) -> laravel::Result<Redirect> {
        if !two_factor::confirm(&mut user, &form.code).await? {
            session.flash(ATTEMPTED, true);
            return Err(InvalidInput::new()
                .with(
                    "code",
                    i18n::t("The provided two factor authentication code was invalid."),
                )
                .for_form("confirmTwoFactorAuthentication")
                .into());
        }
        Ok(Redirect::back().with("status", "two-factor-authentication-confirmed"))
    }
}

pub mod qr_code {
    use super::*;

    /// `GET /user/two-factor-qr-code`.
    pub async fn show(user: Authenticated<User>) -> laravel::Result<Json<Value>> {
        let Some(secret) = two_factor::secret(&user)? else {
            return Ok(Json(json!([])));
        };
        let url = two_factor::qr_url(&user.email, &secret);
        Ok(Json(json!({ "svg": two_factor::qr_svg(&url)?, "url": url })))
    }
}

pub mod secret_key {
    use super::*;

    /// `GET /user/two-factor-secret-key`.
    pub async fn show(user: Authenticated<User>) -> laravel::Result<Json<Value>> {
        let secret = two_factor::secret(&user)?
            .ok_or_else(|| laravel::abort_with(404, "Two factor authentication has not been enabled."))?;
        Ok(Json(json!({ "secretKey": secret })))
    }
}

pub mod recovery_codes {
    use super::*;

    /// `GET /user/two-factor-recovery-codes`.
    pub async fn index(user: Authenticated<User>) -> laravel::Result<Json<Vec<String>>> {
        Ok(Json(two_factor::recovery_codes(&user)?))
    }

    /// `POST /user/two-factor-recovery-codes`.
    pub async fn store(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
        two_factor::regenerate_recovery_codes(&mut user).await?;
        Ok(Redirect::back().with("status", "recovery-codes-generated"))
    }
}

/// The second step of signing in, for users with two-factor authentication on.
pub mod challenge {
    use laravel::auth::Auth;
    use laravel::inertia::{self, props};
    use laravel::rate_limit::{self, Limit};

    use super::*;
    use crate::http::handlers::{dashboard, session as login};

    pub const LOGIN_ID: &str = "login.id";
    pub const LOGIN_REMEMBER: &str = "login.remember";

    async fn challenged(session: &Session) -> laravel::Result<Option<User>> {
        let Some(id) = session.get::<u64>(LOGIN_ID) else {
            return Ok(None);
        };
        User::query().filter(User::id.eq(id)).first().await
    }

    /// `GET /two-factor-challenge`.
    pub async fn create(session: Session) -> laravel::Result<Response> {
        Ok(match challenged(&session).await? {
            Some(_) => inertia::render("auth/two-factor-challenge", props! {}).into_response(),
            None => Redirect::route(login::create, ()).into_response(),
        })
    }

    #[laravel::input]
    #[validate(anyone)]
    pub struct Answer {
        code: Option<String>,
        recovery_code: Option<String>,
    }

    fn failed(recovery: bool) -> laravel::Error {
        let (field, message) = if recovery {
            ("recovery_code", "The provided two factor recovery code was invalid.")
        } else {
            ("code", "The provided two factor authentication code was invalid.")
        };
        InvalidInput::new().with(field, i18n::t(message)).into()
    }

    /// `POST /two-factor-challenge`: a code from the app, or one of the recovery codes. Throttled to 5 a minute per
    /// challenged user, as the PHP `two-factor` limiter.
    pub async fn store(auth: Auth<User>, session: Session, answer: ValidRequest<Answer>) -> laravel::Result<Redirect> {
        let Some(mut user) = challenged(&session).await? else {
            return Ok(Redirect::route(login::create, ()));
        };
        rate_limit::attempt(&format!("two-factor:{}", user.id), Limit::per_minute(5)).await??;

        let recovery = answer.recovery_code.as_deref().filter(|code| !code.is_empty());
        let code = answer.code.as_deref().filter(|code| !code.is_empty());
        let passed = match (recovery, code) {
            (Some(recovery), _) if two_factor::use_recovery_code(&mut user, recovery).await? => true,
            (_, Some(code)) => match two_factor::secret(&user)? {
                Some(secret) => two_factor::verify(&user, &secret, code).await?,
                None => false,
            },
            _ => false,
        };
        if !passed {
            return Err(failed(recovery.is_some()));
        }

        session.forget(LOGIN_ID);
        let remember = session.pull::<bool>(LOGIN_REMEMBER).unwrap_or(false);
        auth.login(&user).remember(remember).await?;
        Ok(Redirect::intended(dashboard::show, ()))
    }
}
