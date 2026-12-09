use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::quotes;
use crate::http::handlers::{
    accounts, activities, attachments, confirm_password, contacts, dashboard, deals, emails, leads, locale, notes,
    password_reset, session, settings, two_factor, welcome,
};
use crate::http::handlers::{cases, contracts};
use crate::http::handlers::{csv_exports, csv_imports, duplicates, reports, saved_views, search};
use crate::http::handlers::{custom_fields, holidays, products, teams, users, web_form_submissions, web_forms};
use crate::http::handlers::{inbox, mailboxes};
use crate::http::middleware::{can_manage_catalog, can_manage_users};
use crate::http::middleware::{null_none_selections, require_password};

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

    // Website lead forms post here: no login, no CSRF token (excluded in `src/app.rs`).
    route
        .post("/f/{token}", web_form_submissions::store)
        .middleware(Throttle::per_minute(10).bucket("web-forms"));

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

    route
        .middleware(Authenticate)
        .middleware(null_none_selections)
        .group(crm);

    route.fallback(async || laravel::abort(404));
}

/// Accounts, contacts, leads, deals and the tabs on their pages.
fn crm(route: &mut Router) {
    resource!(accounts);
    resource!(contacts);
    resource!(leads);
    route.post("/leads/{lead}/convert", leads::conversion::store);
    resource!(deals);
    route.patch("/deals/{deal}/stage", deals::stage::update);
    resource!(cases);
    route.patch("/cases/{case}/status", cases::status::update);
    resource!(contracts);
    route.post("/contracts/{contract}/renew", contracts::renewal::store);
    resource!(quotes);
    route.patch("/quotes/{quote}/status", quotes::status::update);
    route.post("/quotes/{quote}/approval", quotes::approval::store);

    route.get("/activities/calendar", activities::calendar::index);
    resource!(activities);
    route.patch("/activities/{activity}/done", activities::completion::update);
    route.patch("/activities/{activity}/reschedule", activities::schedule::update);
    resource!(notes);
    resource!(attachments);
    route
        .post("/emails", emails::store)
        .middleware(Throttle::per_minute(30).bucket("emails"));

    route.get("/search", search::index);
    route.get("/reports", reports::index);
    route.get("/duplicates/{type}", duplicates::index);
    route.post("/duplicates/{type}/merge", duplicates::merges::store);
    route.post("/saved-views", saved_views::store);
    route.delete("/saved-views/{view}", saved_views::destroy);
    route.get("/export/{type}", csv_exports::show);
    route.post("/import/{type}", csv_imports::store);

    route.middleware(can_manage_catalog).group(admin_catalog);
    route.middleware(can_manage_users).group(admin_users);
}

/// Products and website forms: admins and sales managers.
fn admin_catalog(route: &mut Router) {
    resource!(products);
    resource!(web_forms);
    route.get("/inbox", inbox::index);
    route.post("/inbox/{email}/lead", inbox::leads::store);
    route.post("/inbox/{email}/retry", inbox::retries::store);
}

/// Users, teams, holidays and custom fields: admins only.
fn admin_users(route: &mut Router) {
    resource!(users);
    resource!(teams);
    resource!(holidays);
    route.get("/custom-fields", custom_fields::index);
    route.post("/custom-fields", custom_fields::store);
    route.put("/custom-fields/{field_definition}", custom_fields::update);
    route.patch("/custom-fields/{field_definition}", custom_fields::update);
    route.delete("/custom-fields/{field_definition}", custom_fields::destroy);
    admin_integrations(route);
}

/// Workflow rules and webhooks: admins only.
fn admin_integrations(route: &mut Router) {
    use crate::http::handlers::{webhooks, workflows};

    route.get("/workflows", workflows::index);
    route.post("/workflows", workflows::store);
    route.put("/workflows/{workflow_rule}", workflows::update);
    route.patch("/workflows/{workflow_rule}", workflows::update);
    route.delete("/workflows/{workflow_rule}", workflows::destroy);
    resource!(webhooks::{index, store, update, destroy});
    route.post("/webhooks/{webhook}/test", webhooks::pings::store);
    resource!(mailboxes);
    route
        .post("/mailboxes/{mailbox}/test", mailboxes::connection::store)
        .middleware(Throttle::per_minute(10).bucket("mailboxes"));
    route
        .post("/mailboxes/{mailbox}/sync", mailboxes::sync::store)
        .middleware(Throttle::per_minute(10).bucket("mailboxes"));
}
