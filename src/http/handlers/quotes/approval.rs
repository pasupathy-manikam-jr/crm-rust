//! PHP `QuoteApprovalController`: approve or reject a quote waiting for approval. Either way it returns to draft
//! with the decision recorded; a rejection needs a reason. The owner is told.

use laravel::model::update;
use laravel::notification;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::crm;
use crate::i18n::{t, tr};
use crate::models::{Quote, User};
use crate::notifications::QuoteApproval;

#[laravel::input]
pub struct Decision {
    #[validate(required, one_of("approved", "rejected"))]
    pub decision: String,
    #[validate(max_length(2000))]
    pub note: Option<String>,
}

impl ValidatesRequest for Decision {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        if !super::authorize_quote(request).await? {
            return Ok(false);
        }
        let user = crate::crm::rules::user(request).await?;
        let quote: Quote = request.model("quote").await?;
        Ok(quote.is_locked() && quote.can_be_approved_by(&user).await?)
    }
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut quote: Quote,
    Valid(input): Valid<Decision>,
) -> laravel::Result<Redirect> {
    let approved = input.decision == "approved";
    if !approved && input.note.is_none() {
        invalid!(note => t("Give a reason for rejecting."));
    }

    update!(quote {
        status: "draft",
        approval_decision: input.decision.as_str(),
        approval_note: input.note.clone(),
        approval_by: user.id,
        approval_at: laravel::now(),
    })
    .await?;

    let number = quote.number.as_str();
    let replace = [("name", user.name.as_str()), ("number", number)];
    let (subject, line, toast) = if approved {
        (
            tr(":number approved", &replace),
            tr(":name approved :number.", &replace),
            tr(":number approved.", &replace),
        )
    } else {
        (
            tr(":number rejected", &replace),
            tr(":name rejected :number.", &replace),
            tr(":number rejected.", &replace),
        )
    };
    let line = match &input.note {
        Some(note) => format!("{line} {}", tr("Reason: :note", &[("note", note)])),
        None => line,
    };
    if let Some(owner) = User::find(quote.owner_id).await? {
        notification::to(&owner)
            .send(QuoteApproval {
                quote_id: quote.id,
                subject,
                line,
            })
            .await?;
    }
    crm::toast("success", toast)?;

    Ok(Redirect::back())
}
