//! One-click Resolve / Reopen from the case page. The `SupportCase` hooks stamp or clear `resolved_at`.

use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest};
use serde_json::json;

use crate::crm::options::label;
use crate::crm::{self, RecordType, audit, rules};
use crate::i18n::tr;
use crate::models::{SupportCase, User};

#[laravel::input]
pub struct StatusChange {
    #[validate(required)]
    pub status: String,
}

impl ValidatesRequest for StatusChange {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        rules::authorize_record(request, RecordType::Case).await
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(rules.field("status", [Rule::one_of(SupportCase::STATUSES)]))
    }
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(input): Valid<StatusChange>,
) -> laravel::Result<Redirect> {
    let mut case = super::find(&user, id).await?;
    let before = json!(case);
    update!(case { status: input.status }).await?;
    audit::updated(RecordType::Case, &before, &case, Some(user.id)).await?;
    crm::toast(
        "success",
        tr(
            ":number marked :status.",
            &[
                ("number", &case.number),
                ("status", &label(&case.status).to_lowercase()),
            ],
        ),
    )?;

    Ok(Redirect::back())
}
