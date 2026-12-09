//! Marking a quote sent, accepted, declined or back to draft. Only a workflow approval rule sets "pending approval",
//! and a quote waiting for approval can't be moved.

use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;

use crate::crm;
use crate::i18n::{t, tr};
use crate::models::{Quote, User};

#[laravel::input]
pub struct StatusChange {
    #[validate(required, one_of("draft", "sent", "accepted", "declined"))]
    pub status: String,
}

impl ValidatesRequest for StatusChange {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        if !super::authorize_quote(request).await? {
            return Ok(false);
        }
        let quote: Quote = request.model("quote").await?;
        if quote.is_locked() {
            return Err(laravel::abort_with(403, t("This quote is waiting for approval.")));
        }
        Ok(true)
    }
}

pub async fn update(
    Authenticated(_user): Authenticated<User>,
    mut quote: Quote,
    Valid(input): Valid<StatusChange>,
) -> laravel::Result<Redirect> {
    update!(quote {
        status: input.status.as_str()
    })
    .await?;
    let status = super::status_label(&quote.status).to_lowercase();
    crm::toast(
        "success",
        tr(
            ":number marked :status.",
            &[("number", &quote.number), ("status", &status)],
        ),
    )?;

    Ok(Redirect::back())
}
