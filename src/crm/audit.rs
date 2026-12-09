//! Each record's history (PHP `CrmRecord` audit hooks): who created, changed or deleted it, and what changed, as
//! `{field: [old, new]}` with custom fields per key as `custom:<key>`. Handlers call these after each write.

use laravel::model::create;
use serde::Serialize;
use serde_json::{Map, Value, json};

use super::RecordType;
use crate::models::AuditLog;

/// Columns never written to history (`full_name` is generated from the name columns, which are logged).
const UNAUDITED: [&str; 5] = ["id", "created_at", "updated_at", "deleted_at", "full_name"];

pub async fn created(kind: RecordType, record: &impl Serialize, user_id: Option<u64>) -> laravel::Result<()> {
    let record = serde_json::to_value(record)?;
    let changes: Map<String, Value> = columns(&record)
        .filter(|(_, value)| !value.is_null())
        .map(|(field, value)| (field.clone(), json!([null, value])))
        .collect();
    write(kind, id_of(&record), "created", Some(Value::Object(changes)), user_id).await
}

/// Logs what changed between the record as it was (`before`, serialized before the update) and as it is now.
pub async fn updated(
    kind: RecordType,
    before: &Value,
    after: &impl Serialize,
    user_id: Option<u64>,
) -> laravel::Result<()> {
    let after = serde_json::to_value(after)?;
    let changes = changes(before, &after);
    if changes.is_empty() {
        return Ok(());
    }
    write(kind, id_of(&after), "updated", Some(Value::Object(changes)), user_id).await
}

pub async fn deleted(kind: RecordType, id: u64, user_id: Option<u64>) -> laravel::Result<()> {
    write(kind, id, "deleted", None, user_id).await
}

/// The changed columns as `{field: [old, new]}`; one entry per changed custom field key.
pub fn changes(before: &Value, after: &Value) -> Map<String, Value> {
    let mut changes = Map::new();
    for (field, new) in columns(after) {
        let old = before.get(field).unwrap_or(&Value::Null);
        if field == "custom_fields" {
            let empty = Map::new();
            let (old, new) = (old.as_object().unwrap_or(&empty), new.as_object().unwrap_or(&empty));
            for key in old.keys().chain(new.keys().filter(|key| !old.contains_key(*key))) {
                let (from, to) = (
                    old.get(key).unwrap_or(&Value::Null),
                    new.get(key).unwrap_or(&Value::Null),
                );
                if from != to {
                    changes.insert(format!("custom:{key}"), json!([from, to]));
                }
            }
        } else if old != new {
            changes.insert(field.clone(), json!([old, new]));
        }
    }
    changes
}

/// The record's own columns: loaded relationships serialize as objects or lists and are left out, except the
/// `custom_fields` JSON column.
fn columns(record: &Value) -> impl Iterator<Item = (&String, &Value)> {
    record.as_object().into_iter().flatten().filter(|(field, value)| {
        !UNAUDITED.contains(&field.as_str())
            && (field.as_str() == "custom_fields" || !(value.is_object() || value.is_array()))
    })
}

fn id_of(record: &Value) -> u64 {
    record.get("id").and_then(Value::as_u64).unwrap_or_default()
}

pub async fn write(
    kind: RecordType,
    id: u64,
    event: &str,
    changes: Option<Value>,
    user_id: Option<u64>,
) -> laravel::Result<()> {
    create!(AuditLog {
        auditable_type: kind.alias(),
        auditable_id: id,
        event,
        changes,
        user_id,
        created_at: laravel::now(),
    })
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::changes;

    #[test]
    fn changes_list_columns_and_each_custom_field_key() {
        let before = json!({ "id": 1, "name": "Teraju", "owner_id": 2, "updated_at": "a", "custom_fields": { "tier": "Gold", "vip": true }, "owner": { "id": 2 } });
        let after = json!({ "id": 1, "name": "Teraju Logistics", "owner_id": 2, "updated_at": "b", "custom_fields": { "tier": "Silver", "vip": true, "size": 4 } });

        assert_eq!(
            serde_json::Value::Object(changes(&before, &after)),
            json!({ "name": ["Teraju", "Teraju Logistics"], "custom:tier": ["Gold", "Silver"], "custom:size": [null, 4] })
        );
    }
}
