//! PHP `InboxController` (`can:manage-catalog`): emails read from mailboxes, for admins and sales managers. Unknown
//! senders (one click makes them a lead), quote drafts to review, cases opened, and AI failures to retry.

pub mod leads;
pub mod retries;

use laravel::db::Condition;
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::clock;
use crate::crm::options::brief;
use crate::i18n::t;
use crate::models::{InboundEmail, User};

const TABS: [(&str, &str); 5] = [
    ("unmatched", "Unknown senders"),
    ("quotes", "Quote drafts"),
    ("cases", "Cases"),
    ("failed", "AI failed"),
    ("all", "All"),
];

#[laravel::query]
pub struct InboxQuery {
    tab: Option<String>,
}

pub async fn index(Authenticated(user): Authenticated<User>, Query(query): Query<InboxQuery>) -> laravel::Result<Page> {
    let tab = query
        .tab
        .as_deref()
        .filter(|tab| TABS.iter().any(|(value, _)| value == tab))
        .unwrap_or("unmatched");
    let visible = user.visible_owner_ids().await?;
    let can_see = |owner_id: u64| visible.as_ref().is_none_or(|ids| ids.contains(&owner_id));

    let emails = InboundEmail::query()
        .filter(in_tab(tab))
        .with(InboundEmail::mailbox)
        .with(InboundEmail::contact)
        .with(InboundEmail::lead)
        .with(InboundEmail::support_case)
        .with(InboundEmail::quote)
        .order_by(InboundEmail::received_at.desc())
        .order_by(InboundEmail::id.desc())
        .paginate(25)
        .await?
        .with_query_string()
        .map(|email| {
            let contact = email
                .contact
                .try_loaded()
                .and_then(Option::as_ref)
                .filter(|contact| contact.deleted_at.is_none() && can_see(contact.owner_id))
                .map_or(Value::Null, |contact| {
                    brief(contact.id, &format!("{} {}", contact.first_name, contact.last_name))
                });
            let lead = email
                .lead
                .try_loaded()
                .and_then(Option::as_ref)
                .filter(|lead| lead.deleted_at.is_none() && can_see(lead.owner_id))
                .map_or(Value::Null, |lead| {
                    brief(lead.id, &format!("{} {}", lead.first_name, lead.last_name))
                });
            let case = email
                .support_case
                .try_loaded()
                .and_then(Option::as_ref)
                .filter(|case| case.deleted_at.is_none() && can_see(case.owner_id))
                .map_or(Value::Null, |case| json!({ "id": case.id, "number": case.number }));
            let quote = email
                .quote
                .try_loaded()
                .and_then(Option::as_ref)
                .filter(|quote| quote.deleted_at.is_none() && can_see(quote.owner_id))
                .map_or(Value::Null, |quote| json!({ "id": quote.id, "number": quote.number }));
            json!({
                "id": email.id,
                "from_email": email.from_email,
                "from_name": email.from_name,
                "subject": email.subject,
                "received_at": email.received_at,
                "status": email.status,
                "ai_status": email.ai_status,
                "ai_confidence": email.ai_confidence,
                "ai_cost": email.ai_cost,
                "ai_error": email.ai_error,
                "contact_id": email.contact_id,
                "lead_id": email.lead_id,
                "support_case_id": email.support_case_id,
                "quote_id": email.quote_id,
                "body": email.body.as_deref().unwrap_or_default().limit_with(5000, "…"),
                "mailbox": email.mailbox.try_loaded().map(|mailbox| mailbox.name.clone()),
                "contact": contact,
                "lead": lead,
                "case": case,
                "quote": quote,
            })
        });

    let mut tabs = Vec::new();
    for (value, label) in TABS {
        let count = InboundEmail::query().filter(in_tab(value)).count().await?;
        tabs.push(json!({ "value": value, "label": t(label), "count": count }));
    }

    Ok(inertia::render(
        "inbox/index",
        props! {
            emails => emails,
            tab => tab,
            tabs => tabs,
            usage => usage().await?,
        },
    ))
}

fn in_tab(tab: &str) -> Option<Condition> {
    match tab {
        "unmatched" => Some(InboundEmail::status.eq("unmatched") & InboundEmail::lead_id.is_null()),
        "quotes" => Some(InboundEmail::quote_id.is_not_null()),
        "cases" => Some(InboundEmail::support_case_id.is_not_null()),
        "failed" => Some(InboundEmail::ai_status.is_in(["failed", "skipped"])),
        _ => None,
    }
}

/// This month's (business time zone) AI usage.
async fn usage() -> laravel::Result<Value> {
    let today = clock::today();
    let month = InboundEmail::created_at.ge(clock::start_of(today.first_of_month()));
    let read = || InboundEmail::query().filter(month.clone());
    let input: Option<Decimal> = read().sum(InboundEmail::ai_input_tokens).await?;
    let output: Option<Decimal> = read().sum(InboundEmail::ai_output_tokens).await?;
    let cost: Option<Decimal> = read().sum(InboundEmail::ai_cost).await?;

    Ok(json!({
        "emails": read().filter(InboundEmail::ai_input_tokens.is_not_null()).count().await?,
        "tokens": (input.unwrap_or_default() + output.unwrap_or_default()).to_i64().unwrap_or(0),
        "cost": cost.and_then(|cost| cost.to_f64()).unwrap_or(0.0),
    }))
}
