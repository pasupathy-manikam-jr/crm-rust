//! A record's audit log as people read it (PHP `RecordHistory`): newest first, field names as labels, and linked
//! ids (owner, stage, account, ...) shown by name.

use std::collections::{HashMap, HashSet};

use laravel::db::{self, col};
use serde_json::{Value, json};

use super::RecordType;
use crate::i18n::t;
use crate::models::{AuditLog, FieldDefinition};

const LIMIT: u64 = 100;

/// Id columns shown by the linked record's name: table, and the column holding the name. Deleted records still
/// name themselves (PHP read them without scopes).
fn link(field: &str) -> Option<(&'static str, &'static str)> {
    Some(match field {
        "owner_id" => ("users", "name"),
        "stage_id" => ("stages", "name"),
        "account_id" | "converted_account_id" => ("accounts", "name"),
        "contact_id" | "converted_contact_id" => ("contacts", "last_name"),
        "converted_deal_id" | "renewal_deal_id" => ("deals", "name"),
        "quote_id" => ("quotes", "number"),
        _ => return None,
    })
}

pub async fn for_record(kind: RecordType, id: u64) -> laravel::Result<Vec<Value>> {
    let logs = AuditLog::query()
        .with(AuditLog::user)
        .filter(AuditLog::auditable_type.eq(kind.alias()) & AuditLog::auditable_id.eq(id))
        .order_by(AuditLog::id.desc())
        .limit(LIMIT)
        .get()
        .await?;

    let names = names(&logs).await?;
    let labels: HashMap<String, String> = FieldDefinition::query()
        .filter(FieldDefinition::entity.eq(kind.alias()))
        .get()
        .await?
        .into_iter()
        .map(|field| (field.key, field.label))
        .collect();

    Ok(logs
        .iter()
        .map(|log| {
            let changes: Vec<Value> = match log.event.as_str() {
                "updated" | "merged" => pairs(log)
                    .map(|(field, from, to)| {
                        json!({
                            "field": label(field, &labels),
                            "from": display(field, from, &names),
                            "to": display(field, to, &names),
                        })
                    })
                    .collect(),
                _ => Vec::new(),
            };
            json!({
                "id": log.id,
                "event": log.event,
                "at": log.created_at,
                "user": log.user.try_loaded().and_then(Option::as_ref).map(|user| &user.name),
                "changes": changes,
            })
        })
        .collect())
}

fn pairs(log: &AuditLog) -> impl Iterator<Item = (&str, &Value, &Value)> {
    log.changes
        .as_ref()
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter_map(|(field, pair)| Some((field.as_str(), pair.get(0)?, pair.get(1)?)))
}

fn label(field: &str, custom: &HashMap<String, String>) -> String {
    match field.strip_prefix("custom:") {
        Some(key) => custom.get(key).cloned().unwrap_or_else(|| headline(key)),
        None => t(&headline(field.strip_suffix("_id").unwrap_or(field))),
    }
}

/// Laravel's `Str::headline` for snake_case: `billing_address` → `Billing Address`.
fn headline(field: &str) -> String {
    field
        .split('_')
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            chars
                .next()
                .map(|first| first.to_uppercase().chain(chars).collect::<String>())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// One query per linked table for every id the logs mention.
async fn names(logs: &[AuditLog]) -> laravel::Result<HashMap<(&'static str, u64), String>> {
    let mut ids: HashMap<(&'static str, &'static str), HashSet<u64>> = HashMap::new();
    for log in logs {
        for (field, from, to) in pairs(log) {
            if let Some(link) = link(field) {
                ids.entry(link)
                    .or_default()
                    .extend([from, to].into_iter().filter_map(Value::as_u64));
            }
        }
    }
    let mut names = HashMap::new();
    for ((table, column), ids) in ids {
        let rows: Vec<(u64, String)> = db::table(table)
            .filter(col("id").is_in(ids.into_iter().collect::<Vec<_>>()))
            .select(["id", column])
            .get::<(u64, String)>()
            .await?;
        names.extend(rows.into_iter().map(|(id, name)| ((table, id), name)));
    }
    Ok(names)
}

fn display(field: &str, value: &Value, names: &HashMap<(&'static str, u64), String>) -> Value {
    match (link(field), value.as_u64()) {
        (Some((table, _)), Some(id)) => json!(names.get(&(table, id)).cloned().unwrap_or_else(|| format!("#{id}"))),
        _ => value.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::headline;

    #[test]
    fn field_names_read_as_headlines() {
        assert_eq!(headline("billing_address"), "Billing Address");
        assert_eq!(headline("name"), "Name");
    }
}
