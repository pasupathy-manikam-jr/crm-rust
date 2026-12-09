//! `POST /inbox/{email}/retry`: queue a failed or skipped quote extraction again.

use laravel::model::update;
use laravel::prelude::*;

use crate::crm;
use crate::i18n::t;
use crate::jobs::ExtractQuoteFromEmail;
use crate::models::InboundEmail;

pub async fn store(Params(id): Params<u64>) -> laravel::Result<Redirect> {
    let mut email = InboundEmail::find_or_fail(id).await?;
    if !matches!(email.ai_status.as_deref(), Some("failed" | "skipped")) {
        laravel::abort!(409, "{}", t("Only failed or skipped emails can be retried."));
    }

    update!(email {
        ai_status: "pending",
        ai_error: None::<String>,
    })
    .await?;
    ExtractQuoteFromEmail { email }.dispatch().await?;
    crm::toast("success", t("Queued for another try."))?;

    Ok(Redirect::back())
}
