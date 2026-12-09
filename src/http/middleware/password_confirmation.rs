use laravel::http::{Next, Request, Response, middleware};
use laravel::prelude::*;

use crate::http::handlers::confirm_password;

/// PHP `auth.password_timeout`: a confirmed password is trusted for three hours.
pub const PASSWORD_TIMEOUT: i64 = 10_800;
pub const CONFIRMED_AT: &str = "auth.password_confirmed_at";

pub fn password_recently_confirmed(session: &Session) -> bool {
    let confirmed_at: i64 = session.get(CONFIRMED_AT).unwrap_or(0);
    laravel::now().timestamp().as_second() - confirmed_at < PASSWORD_TIMEOUT
}

/// Laravel's `RequirePassword` (`password.confirm`): sensitive settings ask for the password again after a while.
#[middleware]
pub async fn require_password(request: Request, next: Next) -> laravel::Result<Response> {
    let session = request.session()?.clone();
    if password_recently_confirmed(&session) {
        return Ok(next.run(request).await);
    }
    if request.wants_json() {
        return Err(laravel::abort_with(423, "Password confirmation required."));
    }
    if *request.method() == laravel::http::Method::GET {
        session.put("url.intended", request.full_url());
    }
    Ok(Redirect::route(confirm_password::show, ()).into_response())
}
