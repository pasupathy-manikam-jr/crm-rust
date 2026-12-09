//! PHP `Settings\ApiTokenController`: the user's Sanctum personal access tokens.
use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::Valid;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::config::crm::crm;
use crate::i18n;
use crate::models::{PersonalAccessToken, User};

/// The record types the REST API serves (PHP `RecordController::TYPES`).
const API_TYPES: [&str; 6] = ["leads", "contacts", "accounts", "deals", "cases", "contracts"];

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let tokens: Vec<Value> = PersonalAccessToken::query()
        .filter(PersonalAccessToken::owned_by(&user))
        .order_by(PersonalAccessToken::id.desc())
        .get()
        .await?
        .into_iter()
        .map(|token| {
            json!({
                "id": token.id,
                "name": token.name,
                "abilities": token.ability_list(),
                "last_used_at": token.last_used_at,
                "created_at": token.created_at,
            })
        })
        .collect();
    Ok(inertia::render(
        "settings/api-tokens",
        props! {
            tokens => tokens,
            apiBase => laravel::url::to(&format!("{}/api/v1", crm().base_path())),
            types => API_TYPES,
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewToken {
    #[validate(required, max_length(100))]
    name: String,
    #[validate(required, one_of("read", "write"))]
    access: String,
}

/// Sanctum's `createToken`: the plain text (`{id}|{secret}`) is flashed once as `newToken` and never stored.
pub async fn store(user: Authenticated<User>, Valid(form): Valid<NewToken>) -> laravel::Result<Redirect> {
    let abilities: &[&str] = if form.access == "write" {
        &["read", "write"]
    } else {
        &["read"]
    };
    let secret = laravel::str::random(40);
    let token = create!(PersonalAccessToken {
        tokenable_type: PersonalAccessToken::USER_TYPE,
        tokenable_id: user.id,
        name: form.name,
        token: hex::encode(Sha256::digest(&secret)),
        abilities: serde_json::to_string(abilities)?,
    })
    .await?;
    inertia::flash("newToken", format!("{}|{secret}", token.id))?;
    Ok(Redirect::back())
}

pub async fn destroy(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    let token = PersonalAccessToken::query()
        .filter(PersonalAccessToken::owned_by(&user) & PersonalAccessToken::id.eq(id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let message = i18n::tr("Token “:name” revoked.", &[("name", &token.name)]);
    token.delete().await?;
    inertia::flash("toast", json!({ "type": "success", "message": message }))?;
    Ok(Redirect::back())
}
