//! Sanctum's personal access tokens as a request guard for the REST API (`Authorization: Bearer {id}|{secret}`).

use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::context;
use laravel::http::{Next, Request, Response, middleware};
use laravel::model::update;
use sha2::{Digest, Sha256};

use crate::models::{PersonalAccessToken, User};

const ABILITIES: &str = "api.abilities";

#[singleton]
pub struct ApiTokens;

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some(mut token) = find(request.bearer_token().unwrap_or_default()).await? else {
            return Ok(None);
        };
        let Some(user) = User::find(token.tokenable_id).await? else {
            return Ok(None);
        };
        context::add_hidden(ABILITIES, token.ability_list());
        update!(token {
            last_used_at: laravel::now()
        })
        .await?;
        Ok(Some(user))
    }
}

/// Sanctum `findToken`: `{id}|{secret}` is checked against that token's hash; a bare secret is looked up by its
/// hash. An expired token, or one that isn't a user's, doesn't count.
async fn find(bearer: &str) -> laravel::Result<Option<PersonalAccessToken>> {
    if bearer.is_empty() {
        return Ok(None);
    }
    let token = match bearer.split_once('|') {
        Some((id, secret)) => {
            let Ok(id) = id.parse::<u64>() else {
                return Ok(None);
            };
            PersonalAccessToken::find(id)
                .await?
                .filter(|token| constant_time_eq(&token.token, &hash(secret)))
        }
        None => PersonalAccessToken::first_where(PersonalAccessToken::token.eq(hash(bearer))).await?,
    };
    Ok(token.filter(|token| {
        token.tokenable_type == PersonalAccessToken::USER_TYPE
            && token
                .expires_at
                .is_none_or(|expires| expires > laravel::now().timestamp())
    }))
}

fn hash(secret: &str) -> String {
    hex::encode(Sha256::digest(secret))
}

fn constant_time_eq(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |diff, (x, y)| diff | (x ^ y)) == 0
}

/// Sanctum's `abilities:read`: the token may read.
#[middleware]
pub async fn can_read(request: Request, next: Next) -> laravel::Result<Response> {
    ensure_ability("read")?;
    Ok(next.run(request).await)
}

/// Sanctum's `abilities:write`: the token may create, change and delete.
#[middleware]
pub async fn can_write(request: Request, next: Next) -> laravel::Result<Response> {
    ensure_ability("write")?;
    Ok(next.run(request).await)
}

fn ensure_ability(ability: &str) -> laravel::Result<()> {
    let abilities: Vec<String> = context::get_hidden(ABILITIES).unwrap_or_default();
    laravel::abort_unless(abilities.iter().any(|held| held == ability || held == "*"), 403)
}
