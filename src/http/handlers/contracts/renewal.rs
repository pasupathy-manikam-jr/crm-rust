//! Renewing a contract: a deal for the next term (same account, contact and value, closing on the end date, in the
//! first open stage), and the contract marked renewed.

use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::crm::{self, RecordType, audit};
use crate::http::handlers::deals;
use crate::i18n::{t, tr};
use crate::models::{Contract, Deal, Stage, User};

pub async fn store(Authenticated(user): Authenticated<User>, contract: Contract) -> laravel::Result<Redirect> {
    crm::ensure_visible(&user, contract.owner_id, contract.deleted_at).await?;

    let deal = db::transaction(async |_| {
        let mut contract = Contract::query()
            .filter(Contract::id.eq(contract.id))
            .lock_for_update()
            .first_or_fail()
            .await?;
        if contract.renewal_deal_id.is_some() {
            laravel::abort!(409, "{}", t("This contract already has a renewal deal."));
        }
        let stage = Stage::query()
            .filter(Stage::kind.eq("open"))
            .order_by(Stage::position)
            .first_or_fail()
            .await?;
        let deal = create!(Deal {
            name: format!("Renewal: {}", contract.name),
            account_id: Some(contract.account_id),
            contact_id: contract.contact_id,
            amount: contract.value.clone(),
            stage_id: stage.id,
            expected_close_date: Some(contract.end_date),
            owner_id: contract.owner_id,
        })
        .await?;
        audit::created(RecordType::Deal, &deal, Some(user.id)).await?;

        let before = json!(contract);
        update!(contract {
            status: "renewed",
            renewal_deal_id: deal.id,
        })
        .await?;
        audit::updated(RecordType::Contract, &before, &contract, Some(user.id)).await?;
        Ok(deal)
    })
    .await?;
    crm::toast(
        "success",
        tr("Renewal deal opened for :name.", &[("name", &contract.name)]),
    )?;

    Ok(redirect!(deals::show, &deal))
}
