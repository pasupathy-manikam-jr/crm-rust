//! Moving a deal to another stage, from the board or the deal's page. The `Deal` hooks set its probability and
//! open or close it.

use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;
use serde_json::json;

use crate::crm::{self, RecordType, audit, rules};
use crate::i18n::tr;
use crate::models::{Deal, Stage, User};

#[laravel::input]
pub struct StageMove {
    #[validate(required, exists(Stage::id))]
    pub stage_id: u64,
}

impl ValidatesRequest for StageMove {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        rules::authorize_record(request, RecordType::Deal).await
    }
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut deal: Deal,
    Valid(input): Valid<StageMove>,
) -> laravel::Result<Redirect> {
    let stage = Stage::find_or_fail(input.stage_id).await?;
    let before = json!(deal);
    update!(deal { stage_id: stage.id }).await?;
    audit::updated(RecordType::Deal, &before, &deal, Some(user.id)).await?;

    let name = deal.name.as_str();
    let message = match stage.kind.as_str() {
        "won" => tr(":name won.", &[("name", name)]),
        "lost" => tr(":name marked lost.", &[("name", name)]),
        _ => tr(":name moved to :stage.", &[("name", name), ("stage", &stage.name)]),
    };
    crm::toast("success", message)?;

    Ok(Redirect::back())
}
