use laravel::cookie::EncryptCookies;
use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::PreventRequestForgery;
use laravel::validation::PasswordRule;
use laravel::{Application, inertia, model};

use crate::config::crm::Crm;
use crate::http::middleware::HandleInertiaRequests;
use crate::models::User;
use crate::{i18n, routes};

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, config| {
            // Staging serves the app from a subfolder (APP_PATH_PREFIX=crm-rust): Apache proxies the full path, so
            // every route lives under it and route-generated URLs carry it.
            let base = config.section::<Crm>().base_path();
            routing
                .web(move |route| {
                    if base.is_empty() {
                        routes::web::routes(route);
                    } else {
                        route.prefix(&base).group(routes::web::routes);
                    }
                })
                .api_prefix(&format!("{}/api", config.section::<Crm>().base_path()))
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_events(|events, _| crate::listeners::register_record_listeners(events))
        .with_views(|views, config| {
            views.share("base", config.section::<Crm>().base_path());
        })
        .with_services(|app| {
            if app.config().app.env.is_production() {
                app.instance(strict_passwords());
            }
        })
        .with_middleware(|middleware, config| {
            // Apache on the same host proxies to the app.
            middleware.trust_proxies(["127.0.0.1/32", "::1/128"]);
            // Read by the browser (appearance script, sidebar), same exclusions as the PHP app.
            middleware.replace(EncryptCookies::except(["appearance", "sidebar_state", "locale"]));
            // Website lead forms post from other sites, with no token.
            middleware
                .replace(PreventRequestForgery::new().except([format!("{}/f/*", config.section::<Crm>().base_path())]));
            middleware.web(|web| {
                web.append(i18n::set_locale)
                    .append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

/// The PHP app's `Password::defaults()` in production; elsewhere Laravel's 8 characters. The breach check
/// (`uncompromised`) has no counterpart here.
pub fn strict_passwords() -> PasswordRule {
    PasswordRule::min(12).mixed_case().letters().numbers().symbols()
}

/// The browser's `passwordrules` hint for the rule in force (PHP `Password::defaults()->toPasswordRulesString()`).
pub fn password_rules_hint() -> &'static str {
    if laravel::config().app.env.is_production() {
        "minlength: 12; required: lower; required: upper; required: digit; required: special;"
    } else {
        "minlength: 8;"
    }
}

pub fn create() -> Application {
    configure().create()
}
