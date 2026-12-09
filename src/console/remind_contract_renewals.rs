use laravel::console::{Console, command};
use laravel::mail::{self, Message};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::ToSpan;
use serde_json::json;

use crate::clock;
use crate::crm::{RecordType, audit};
use crate::http::handlers::contracts;
use crate::i18n::{self, t, tr};
use crate::models::{Activity, Contract, User};

/// Remind owners of contracts entering their renewal notice window, and expire ended ones.
#[command("contracts:remind")]
pub async fn remind_contract_renewals(console: &mut Console) -> laravel::Result<()> {
    let today = clock::today();
    let due = Contract::query()
        .filter(Contract::due_for_renewal(today) & Contract::reminded_at.is_null())
        .with(Contract::owner)
        .with(Contract::account)
        .get()
        .await?;
    let mut reminded = 0;

    for mut contract in due {
        let task_day = contract.end_date.checked_sub(7.days())?.max(today);
        create!(Activity {
            kind: "task",
            subject: format!("Renew {}", contract.name),
            due_at: clock::at(task_day.at(9, 0, 0, 0)),
            owner_id: contract.owner_id,
            regarding_type: RecordType::Contract.alias(),
            regarding_id: contract.id,
        })
        .await?;
        if let Some(owner) = contract.owner.try_loaded() {
            notify(&contract, owner).await?;
        }
        let before = json!(contract);
        update!(contract {
            reminded_at: laravel::now()
        })
        .await?;
        audit::updated(RecordType::Contract, &before, &contract, None).await?;
        reminded += 1;
    }

    let ended = Contract::query()
        .filter(Contract::deleted_at.is_null() & Contract::status.eq("active") & Contract::end_date.lt(today))
        .get()
        .await?;
    let expired = ended.len();
    for mut contract in ended {
        let before = json!(contract);
        update!(contract { status: "expired" }).await?;
        audit::updated(RecordType::Contract, &before, &contract, None).await?;
    }

    console.info(format!("Reminded {reminded}, expired {expired} contract(s)."));
    Ok(())
}

/// PHP `ContractRenewalDue`, in the owner's language.
async fn notify(contract: &Contract, owner: &User) -> laravel::Result<()> {
    let previous = i18n::current();
    i18n::set_current(
        owner
            .locale
            .as_deref()
            .filter(|locale| i18n::is_supported(locale))
            .unwrap_or("en"),
    );
    let account = contract
        .account
        .try_loaded()
        .map(|account| account.name.as_str())
        .unwrap_or_default();
    let message = Message::new()
        .subject(tr("Renewal due: :name", &[("name", &contract.name)]))
        .text(format!(
            "{}\n\n{}\n\n{}: {}",
            tr(
                ":name with :account ends on :date.",
                &[
                    ("name", &contract.name),
                    ("account", account),
                    ("date", &contract.end_date.strftime("%-d %b %Y").to_string()),
                ],
            ),
            t("Renew it into a new deal from the contract page, or update its status."),
            t("Open the contract"),
            route!(contracts::show, contract)?,
        ));
    i18n::set_current(&previous);

    mail::to(owner).send(message).await?;
    Ok(())
}
