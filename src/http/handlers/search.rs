//! One box, every record type: names, emails, companies, phone numbers (matched on digits only), case numbers and
//! subjects, and contract names. Visibility applies, so people only find what they may open.

use laravel::db::{self, Condition, col};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::crm::list::{ListQuery, visible};
use crate::http::handlers::{accounts, cases, contacts, contracts, deals, leads};
use crate::models::{Account, Contact, Contract, Deal, Lead, SupportCase, User};

const PER_TYPE: u64 = 5;

// ponytail: LIKE scans; add FULLTEXT indexes once tables reach tens of thousands of rows.
pub async fn index(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Json<Value>> {
    let q = ListQuery::from_request(&request).get("q").to_owned();
    if q.chars().count() < 2 {
        return Ok(Json(json!({ "results": [] })));
    }
    let matching = |columns: &[&str]| -> Condition {
        let mut conditions: Vec<Condition> = columns.iter().map(|column| col(column).contains(&q)).collect();
        let digits: String = q.chars().filter(char::is_ascii_digit).collect();
        if columns.contains(&"phone") && digits.len() >= 4 {
            let pattern = format!("%{digits}%");
            conditions.push(db::raw!("regexp_replace(phone, '[^0-9]', '') like {pattern}").into());
        }
        db::any(conditions)
    };
    let mut results = Vec::new();

    for lead in visible(Lead::query(), &user)
        .await?
        .filter(matching(&["full_name", "company", "email", "phone"]))
        .limit(PER_TYPE)
        .get()
        .await?
    {
        results.push(json!({
            "type": "lead", "id": lead.id, "title": lead.full_name,
            "subtitle": lead.company.as_ref().or(lead.email.as_ref()), "url": route!(leads::show, &lead)?,
        }));
    }

    for contact in visible(Contact::query(), &user)
        .await?
        .with(Contact::account)
        .filter(matching(&["full_name", "email", "phone"]))
        .limit(PER_TYPE)
        .get()
        .await?
    {
        let account = account_name(contact.account.try_loaded().and_then(Option::as_ref));
        results.push(json!({
            "type": "contact", "id": contact.id, "title": contact.full_name,
            "subtitle": account.or(contact.email.clone()), "url": route!(contacts::show, &contact)?,
        }));
    }

    for account in visible(Account::query(), &user)
        .await?
        .filter(matching(&["name", "email", "phone"]))
        .limit(PER_TYPE)
        .get()
        .await?
    {
        results.push(json!({
            "type": "account", "id": account.id, "title": account.name,
            "subtitle": account.industry.as_ref().or(account.email.as_ref()), "url": route!(accounts::show, &account)?,
        }));
    }

    for deal in visible(Deal::query(), &user)
        .await?
        .with(Deal::account)
        .filter(matching(&["name"]))
        .limit(PER_TYPE)
        .get()
        .await?
    {
        results.push(json!({
            "type": "deal", "id": deal.id, "title": deal.name,
            "subtitle": account_name(deal.account.try_loaded().and_then(Option::as_ref)), "url": route!(deals::show, &deal)?,
        }));
    }

    for case in visible(SupportCase::query(), &user)
        .await?
        .with(SupportCase::account)
        .filter(matching(&["number", "subject"]))
        .limit(PER_TYPE)
        .get()
        .await?
    {
        results.push(json!({
            "type": "case", "id": case.id, "title": format!("{} {}", case.number, case.subject),
            "subtitle": account_name(case.account.try_loaded().and_then(Option::as_ref)), "url": route!(cases::show, case.id)?,
        }));
    }

    for contract in visible(Contract::query(), &user)
        .await?
        .with(Contract::account)
        .filter(matching(&["name"]))
        .limit(PER_TYPE)
        .get()
        .await?
    {
        results.push(json!({
            "type": "contract", "id": contract.id, "title": contract.name,
            "subtitle": account_name(contract.account.try_loaded()), "url": route!(contracts::show, &contract)?,
        }));
    }

    Ok(Json(json!({ "results": results })))
}

/// A deleted account's name stays hidden, as PHP's soft-delete scope did on the eager load.
fn account_name(account: Option<&Account>) -> Option<String> {
    account
        .filter(|account| account.deleted_at.is_none())
        .map(|account| account.name.clone())
}
