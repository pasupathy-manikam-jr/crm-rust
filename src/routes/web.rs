use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{
    confirm_password, dashboard, locale, password_reset, session, settings, two_factor, welcome,
};
use crate::http::middleware::require_password;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", session::create);
        route.post("/login", session::store);
        route.get("/two-factor-challenge", two_factor::challenge::create);
        route.post("/two-factor-challenge", two_factor::challenge::store);
        route.get("/forgot-password", password_reset::create);
        route.post("/forgot-password", password_reset::store);
        route.get("/reset-password/{token}", password_reset::edit);
        route.post("/reset-password", password_reset::update);
    });

    route
        .post("/locale", locale::update)
        .middleware(Throttle::per_minute(20).bucket("locale"));

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", session::destroy);
        route.get("/dashboard", dashboard::show);

        route.get("/user/confirm-password", confirm_password::show);
        route.post("/user/confirm-password", confirm_password::store);
        route.get("/user/confirmed-password-status", confirm_password::status);

        route.get("/settings", async || Redirect::route(settings::profile::edit, ()));
        route.get("/settings/profile", settings::profile::edit);
        route.patch("/settings/profile", settings::profile::update);
        route
            .put("/settings/password", settings::security::update)
            .middleware(Throttle::per_minute(6).bucket("password"));
        route.inertia("/settings/appearance", "settings/appearance");
        route.inertia("/settings/user-guide", "settings/user-guide");
        route.get("/settings/api-tokens", settings::api_tokens::index);
        route
            .post("/settings/api-tokens", settings::api_tokens::store)
            .middleware(Throttle::per_minute(10).bucket("api-tokens"));
        route.delete("/settings/api-tokens/{token}", settings::api_tokens::destroy);

        route.middleware(require_password).group(|route| {
            route.get("/settings/security", settings::security::edit);
            route.post("/user/two-factor-authentication", two_factor::store);
            route.delete("/user/two-factor-authentication", two_factor::destroy);
            route.post(
                "/user/confirmed-two-factor-authentication",
                two_factor::confirmation::store,
            );
            route.get("/user/two-factor-qr-code", two_factor::qr_code::show);
            route.get("/user/two-factor-secret-key", two_factor::secret_key::show);
            route.get("/user/two-factor-recovery-codes", two_factor::recovery_codes::index);
            route.post("/user/two-factor-recovery-codes", two_factor::recovery_codes::store);
        });
    });

    route.fallback(async || laravel::abort(404));
}
