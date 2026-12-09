use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::guards::{ApiTokens, can_read, can_write};
use crate::http::handlers::api::{self, default_owner, keep_unsent};

/// REST API v1: Sanctum personal access tokens (Settings → API tokens). "read" tokens may GET; "write" tokens may
/// also create, update and delete.
pub fn routes(route: &mut Router) {
    route
        .prefix("/v1")
        .middleware(Authenticate::via::<ApiTokens>())
        .middleware(Throttle::per_minute(120).bucket("api"))
        .group(|route| {
            route.get("/me", api::me).middleware(can_read);
            records!(route, "leads", "lead", api::leads);
            records!(route, "contacts", "contact", api::contacts);
            records!(route, "accounts", "account", api::accounts);
            records!(route, "deals", "deal", api::deals);
            records!(route, "cases", "case", api::cases);
            records!(route, "contracts", "contract", api::contracts);
        });
}

macro_rules! records {
    ($route:ident, $path:literal, $param:literal, $($module:ident)::+) => {
        let one = concat!("/", $path, "/{", $param, "}");
        $route.get(concat!("/", $path), $($module)::+::index).middleware(can_read);
        $route.get(one, $($module)::+::show).middleware(can_read);
        $route
            .post(concat!("/", $path), $($module)::+::store)
            .middleware(can_write)
            .middleware(default_owner);
        $route.put(one, $($module)::+::update).middleware(can_write).middleware(keep_unsent);
        $route.patch(one, $($module)::+::update).middleware(can_write).middleware(keep_unsent);
        $route.delete(one, $($module)::+::destroy).middleware(can_write);
    };
}
use records;
