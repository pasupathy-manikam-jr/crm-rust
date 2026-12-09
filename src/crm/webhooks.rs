//! PHP `Webhook::dispatchFor` and `SendWebhook`: each record event a webhook subscribes to
//! (`<type>.<created|updated|deleted>`) is POSTed to it as signed JSON from the queue.

use std::net::IpAddr;

use hmac::{Hmac, KeyInit, Mac};
use laravel::http::client::{self, reqwest};
use laravel::model::update;
use laravel::prelude::*;
use laravel::queue::{Queueable, job};
use serde_json::{Value, json};
use sha2::Sha256;

use super::RecordType;
use crate::clock;
use crate::config::crm::crm;
use crate::models::Webhook;

pub const ACTIONS: [&str; 3] = ["created", "updated", "deleted"];

/// Every event a webhook can subscribe to.
pub fn events() -> Vec<String> {
    RecordType::ALL
        .iter()
        .flat_map(|kind| ACTIONS.map(|action| format!("{}.{action}", kind.alias())))
        .collect()
}

/// Queue a delivery to every active webhook subscribed to this record event. The payload is taken now, so it shows
/// the record as it was saved. A delivery that can't be queued is reported, never failing the save.
pub async fn dispatch_for(kind: RecordType, record: &impl serde::Serialize, action: &str) -> laravel::Result<()> {
    let event = format!("{}.{action}", kind.alias());
    let webhooks = Webhook::query()
        .filter(Webhook::active.eq(true) & Webhook::events.json_contains(event.as_str()))
        .get()
        .await?;
    if webhooks.is_empty() {
        return Ok(());
    }

    let payload = json!({
        "event": event,
        "occurred_at": occurred_at(),
        "data": kind.resource(record)?,
    });
    for webhook in webhooks {
        let delivery = SendWebhook {
            webhook_id: webhook.id,
            payload: payload.clone(),
        };
        if let Err(error) = delivery.dispatch().await {
            laravel::report(error);
        }
    }
    Ok(())
}

/// The "Send test" ping, sent now rather than queued; the outcome is recorded on the webhook either way.
pub async fn ping(webhook: &Webhook) -> laravel::Result<()> {
    SendWebhook {
        webhook_id: webhook.id,
        payload: json!({ "event": "ping", "occurred_at": occurred_at(), "data": null }),
    }
    .dispatch_sync()
    .await
}

/// An http(s) URL whose host resolves only to public addresses, so a webhook can't be aimed at the server itself or
/// the private network. `WEBHOOKS_ALLOW_PRIVATE=true` lifts this for local testing.
// ponytail: checked when saved and before each send, not pinned to the connection; a DNS rebind between check and
// send is possible. Pin the IP if webhooks open to non-admins.
pub async fn is_allowed_url(url: &str) -> bool {
    let Ok(parsed) = reqwest::Url::parse(url) else {
        return false;
    };
    let Some(host) = parsed.host_str().filter(|host| !host.is_empty()) else {
        return false;
    };
    if !matches!(parsed.scheme(), "http" | "https") {
        return false;
    }
    if crm().webhooks_allow_private {
        return true;
    }

    let host = host.trim_start_matches('[').trim_end_matches(']');
    let ips: Vec<IpAddr> = match host.parse::<IpAddr>() {
        Ok(ip) => vec![ip],
        Err(_) => match tokio::net::lookup_host((host, 0)).await {
            Ok(addresses) => addresses.map(|address| address.ip()).collect(),
            Err(_) => Vec::new(),
        },
    };
    !ips.is_empty() && ips.into_iter().all(is_public)
}

/// PHP's `FILTER_FLAG_NO_PRIV_RANGE | FILTER_FLAG_NO_RES_RANGE`.
fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => {
            let [first, second, ..] = ip.octets();
            !(ip.is_private()
                || ip.is_loopback()
                || ip.is_link_local()
                || ip.is_unspecified()
                || ip.is_broadcast()
                || first == 0
                || first >= 240
                || (first == 100 && (64..128).contains(&second)))
        }
        IpAddr::V6(ip) => match ip.to_ipv4_mapped() {
            Some(v4) => is_public(IpAddr::V4(v4)),
            None => !(ip.is_loopback() || ip.is_unspecified() || ip.is_unique_local() || ip.is_unicast_link_local()),
        },
    }
}

/// The time an event happened, ISO 8601 in the business time zone (PHP `now()->toIso8601String()`).
fn occurred_at() -> String {
    clock::now().strftime("%Y-%m-%dT%H:%M:%S%:z").to_string()
}

/// POST one event to one webhook: JSON body, `X-OricCRM-Event`, and `X-OricCRM-Signature` ("sha256=" + HMAC-SHA256
/// of the body with the webhook's secret). Non-2xx answers retry twice (after 1 and 5 minutes); the outcome is kept
/// on the webhook.
#[derive(Queueable)]
pub struct SendWebhook {
    pub webhook_id: u64,
    pub payload: Value,
}

#[job(tries = 3, backoff = [1.minutes(), 5.minutes()])]
impl SendWebhook {
    async fn handle(self) -> laravel::Result<()> {
        let Some(mut webhook) = Webhook::find(self.webhook_id).await? else {
            return Ok(());
        };
        if !is_allowed_url(&webhook.url).await {
            let error = "The URL points at a private or local address, so it was not called.";
            return record(&mut webhook, None, Some(error.to_owned())).await;
        }

        let body = serde_json::to_string(&self.payload)?;
        let event = self.payload["event"].as_str().unwrap_or_default().to_owned();
        let response = client::post(&webhook.url)
            .timeout(10.seconds())
            .headers([
                ("X-OricCRM-Event", event),
                (
                    "X-OricCRM-Signature",
                    format!("sha256={}", sign(&body, &webhook.secret)),
                ),
                ("User-Agent", "OricCRM-Webhook/1".to_owned()),
            ])
            .body(body, "application/json")
            .configure_transport(|transport| transport.redirect(reqwest::redirect::Policy::none()))
            .await;
        let response = match response {
            Ok(response) => response,
            Err(error) => {
                record(&mut webhook, None, Some(error.to_string())).await?;
                return Err(error.into());
            }
        };

        let status = response.status().as_u16();
        if response.successful() {
            return record(&mut webhook, Some(status), None).await;
        }
        record(&mut webhook, Some(status), Some(format!("HTTP {status}"))).await?;
        Err(laravel::Error::msg(format!(
            "Webhook {} answered HTTP {status}.",
            webhook.id
        )))
    }
}

/// `sha256=` signature: HMAC-SHA256 of the body, hex.
pub fn sign(body: &str, secret: &str) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("HMAC takes any key");
    mac.update(body.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

async fn record(webhook: &mut Webhook, status: Option<u16>, error: Option<String>) -> laravel::Result<()> {
    let error = error.map(|error| error.chars().take(500).collect::<String>());
    update!(webhook {
        last_status: status,
        last_error: error,
        last_sent_at: laravel::now(),
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_and_reserved_addresses_are_not_public() {
        for ip in [
            "127.0.0.1",
            "10.1.2.3",
            "172.16.0.1",
            "192.168.1.1",
            "169.254.169.254",
            "0.0.0.0",
            "::1",
            "fd00::1",
        ] {
            assert!(!is_public(ip.parse().unwrap()), "{ip}");
        }
        assert!(is_public("93.184.216.34".parse().unwrap()));
    }
}
