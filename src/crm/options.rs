//! Choices the record forms and filters offer (PHP enums' `options()` and the `ListsRecords` pickers).

use serde_json::{Value, json};

use super::{RecordType, custom_fields};
use crate::i18n::t;
use crate::models::{Account, Contact, Stage, User};

/// PHP `LeadStatus`; only conversion sets `converted`.
pub const LEAD_STATUSES: [&str; 5] = ["new", "contacted", "qualified", "lost", "converted"];
pub const LEAD_SOURCES: [&str; 6] = ["website", "referral", "email", "phone", "event", "other"];
/// PHP `ActivityType`; `email` is logged when an email is sent from a record.
pub const ACTIVITY_TYPES: [&str; 4] = ["call", "meeting", "task", "email"];

/// The `{value, label}` pairs for an enum's values, labelled as PHP did: `__(ucfirst($value))`.
pub fn choices(values: &[&str]) -> Vec<Value> {
    values
        .iter()
        .map(|value| json!({ "value": value, "label": label(value) }))
        .collect()
}

pub fn label(value: &str) -> String {
    let mut chars = value.chars();
    let word: String = chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default();
    t(&word)
}

/// Owner choices for the list filter and the record forms.
pub async fn owners(user: &User) -> laravel::Result<Vec<Value>> {
    Ok(user
        .assignable_owners()
        .await?
        .into_iter()
        .map(|owner| json!({ "value": owner.id.to_string(), "label": owner.name }))
        .collect())
}

/// Accounts the user can see, for account pickers.
// ponytail: loads every visible account; switch to a search-as-you-type picker past a few thousand.
pub async fn accounts(user: &User) -> laravel::Result<Vec<Value>> {
    Ok(Account::query()
        .filter(Account::deleted_at.is_null())
        .when_some(user.visible_owner_ids().await?, |query, ids| {
            query.filter(Account::owner_id.is_in(ids))
        })
        .order_by(Account::name)
        .get()
        .await?
        .into_iter()
        .map(|account| json!({ "value": account.id.to_string(), "label": account.name }))
        .collect())
}

/// Contacts the user can see, with their account so a picker can narrow to one account.
pub async fn contacts(user: &User) -> laravel::Result<Vec<Value>> {
    Ok(Contact::query()
        .filter(Contact::deleted_at.is_null())
        .when_some(user.visible_owner_ids().await?, |query, ids| query.filter(Contact::owner_id.is_in(ids)))
        .order_by(Contact::last_name)
        .get()
        .await?
        .into_iter()
        .map(|contact| json!({ "value": contact.id.to_string(), "label": contact.full_name, "account_id": contact.account_id }))
        .collect())
}

/// Open stages, in pipeline order, for the lead Convert dialog.
pub async fn open_stages() -> laravel::Result<Vec<Value>> {
    Ok(Stage::query()
        .filter(Stage::kind.eq("open"))
        .order_by(Stage::position)
        .get()
        .await?
        .into_iter()
        .map(|stage| json!({ "id": stage.id, "name": stage.name }))
        .collect())
}

/// A related user or record as `{id, name}`, the PHP `owner:id,name` eager loads.
pub fn brief(id: u64, name: &str) -> Value {
    json!({ "id": id, "name": name })
}

/// A related user as `{id, name}`, or null.
pub fn person(user: Option<&User>) -> Value {
    user.map_or(Value::Null, |user| brief(user.id, &user.name))
}

/// The columns the CSV import dialog maps (PHP `CsvSchema::fields`): `{value, label, required}`, then active custom
/// fields as `custom:<key>`.
pub async fn csv_fields(kind: RecordType) -> laravel::Result<Vec<Value>> {
    let builtin: &[(&str, &str, bool)] = match kind {
        RecordType::Account => &[
            ("name", "Company name", true),
            ("industry", "Industry", false),
            ("website", "Website", false),
            ("phone", "Phone", false),
            ("email", "Email", false),
            ("billing_address", "Billing address", false),
            ("shipping_address", "Shipping address", false),
        ],
        RecordType::Contact => &[
            ("first_name", "First name", true),
            ("last_name", "Last name", true),
            ("job_title", "Job title", false),
            ("email", "Email", false),
            ("phone", "Phone", false),
            ("account", "Account", false),
        ],
        _ => &[
            ("first_name", "First name", true),
            ("last_name", "Last name", true),
            ("company", "Company", false),
            ("job_title", "Job title", false),
            ("email", "Email", false),
            ("phone", "Phone", false),
            ("source", "Source", false),
            ("status", "Status", false),
        ],
    };
    let custom = custom_fields::active_for(kind).await?;
    Ok(builtin
        .iter()
        .map(|(value, label, required)| json!({ "value": value, "label": t(label), "required": required }))
        .chain(custom.into_iter().map(|field| {
            json!({ "value": format!("custom:{}", field.key), "label": t(&field.label), "required": field.required })
        }))
        .collect())
}
