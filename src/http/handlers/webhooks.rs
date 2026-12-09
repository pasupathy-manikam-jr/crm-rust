//! PHP `WebhookController` + `WebhookRequest` (`can:manage-users`): URLs told about record changes
//! (`crm::webhooks` sends them). `webhooks::pings` is the "Send test" button.

pub mod pings;

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Field, Rule, RuleError, Rules, ValidationRule};
use serde_json::{Map, Value, json};

use crate::crm::{self, webhooks};
use crate::i18n::t;
use crate::models::Webhook;

pub async fn index() -> laravel::Result<Page> {
    // The secret is shown to admins so they can configure the receiver...
    let list: Vec<Value> = Webhook::query()
        .order_by(Webhook::id)
        .get()
        .await?
        .into_iter()
        .map(|webhook| crm::to_json(&webhook, [("secret", json!(webhook.secret.as_str()))]))
        .collect();

    Ok(inertia::render(
        "webhooks/index",
        props! {
            webhooks => list,
            events => webhooks::events(),
        },
    ))
}

pub async fn store(request: Request) -> laravel::Result<Redirect> {
    let (url, events, active) = validated(&request).await?;
    let mut secret = [0u8; 24];
    getrandom::fill(&mut secret).expect("the operating system provides random bytes");
    create!(Webhook {
        url,
        events,
        active,
        secret: hex::encode(secret),
    })
    .await?;
    crm::toast("success", t("Webhook added. Use Send test to check the receiver."))?;

    Ok(Redirect::back())
}

pub async fn update(mut webhook: Webhook, request: Request) -> laravel::Result<Redirect> {
    let (url, events, active) = validated(&request).await?;
    update!(webhook { url, events, active }).await?;
    crm::toast("success", t("Webhook saved."))?;

    Ok(Redirect::back())
}

pub async fn destroy(webhook: Webhook) -> laravel::Result<Redirect> {
    webhook.delete().await?;
    crm::toast("success", t("Webhook deleted."))?;

    Ok(Redirect::back())
}

/// The URL, the chosen events and whether it's on (on unless the form says `0`).
async fn validated(request: &Request) -> laravel::Result<(String, Value, bool)> {
    let input: Map<String, Value> = request.parse()?;
    Rules::new()
        .field(
            "url",
            (
                Rule::required(),
                Rule::url(["http", "https"]),
                Rule::max_length(2048),
                Rule::custom(PublicUrl),
            ),
        )
        .field(
            "events",
            [
                Rule::required().message(t("Pick at least one event.")),
                Rule::min_items(1),
            ],
        )
        .each_value("events", [Rule::required(), Rule::one_of(webhooks::events())])
        .validate(&input)
        .await?;

    let url = input["url"].as_str().unwrap_or_default().to_owned();
    let events = input.get("events").cloned().unwrap_or_default();
    let active = match input.get("active") {
        None => true,
        Some(Value::Bool(active)) => *active,
        Some(value) => value.as_str() == Some("1") || value.as_i64() == Some(1),
    };
    Ok((url, events, active))
}

struct PublicUrl;

impl ValidationRule for PublicUrl {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()) {
            Some(url) if !webhooks::is_allowed_url(url).await => Err(RuleError::invalid(t(
                "Use a public http(s) address; private and local network addresses are not allowed.",
            ))),
            _ => Ok(()),
        }
    }
}
