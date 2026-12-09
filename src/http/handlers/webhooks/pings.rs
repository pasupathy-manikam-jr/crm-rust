//! "Send test" (PHP `WebhookController::test`): a ping sent now, not queued, and how the receiver answered.

use laravel::prelude::*;

use crate::crm::{self, webhooks};
use crate::i18n::tr;
use crate::models::Webhook;

pub async fn store(webhook: Webhook) -> laravel::Result<Redirect> {
    // The outcome is recorded on the webhook either way...
    let _ = webhooks::ping(&webhook).await;
    let webhook = Webhook::find_or_fail(webhook.id).await?;

    match &webhook.last_error {
        None => {
            let status = webhook.last_status.map(|status| status.to_string()).unwrap_or_default();
            crm::toast("success", tr("Test delivered (HTTP :status).", &[("status", &status)]))?;
        }
        Some(error) => crm::toast("error", tr("Test failed: :error", &[("error", error)]))?,
    }

    Ok(Redirect::back())
}
