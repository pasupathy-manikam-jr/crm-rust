use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{
    accounts, activities, attachments, contacts, dashboard, deals, emails, leads, locale, notes, session, welcome,
};
use crate::http::middleware::null_none_selections;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", session::create);
        route.post("/login", session::store);
    });

    route
        .post("/locale", locale::update)
        .middleware(Throttle::per_minute(20).bucket("locale"));

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", session::destroy);
        route.get("/dashboard", dashboard::show);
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

    route.get("/activities/calendar", activities::calendar::index);
    resource!(activities);
    route.patch("/activities/{activity}/done", activities::completion::update);
    route.patch("/activities/{activity}/reschedule", activities::schedule::update);
    resource!(notes);
    resource!(attachments);
    route
        .post("/emails", emails::store)
        .middleware(Throttle::per_minute(30).bucket("emails"));
}
