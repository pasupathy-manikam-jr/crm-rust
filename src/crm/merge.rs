//! Merging duplicate records into one survivor (PHP `MergeRecords`): chosen field values are copied onto it,
//! everything linked to the others (activities, notes, files, contacts, deals, quotes, cases, contracts, conversion
//! links) moves to it, custom field values fill its gaps, then the others are deleted. One transaction, so a failure
//! changes nothing.

use std::collections::HashMap;

use laravel::db::{self, Values, col};
use serde_json::{Map, Value, json};

use super::{RecordType, audit, duplicates};
use crate::i18n::t;
use crate::listeners::records;
use crate::models::User;

/// Merges `ids` (survivor included; each must be visible) into `survivor_id`, taking each field in `values` from the
/// record it names. Returns the survivor's id, or why the merge was refused.
pub async fn run(
    kind: RecordType,
    survivor_id: u64,
    ids: &[u64],
    values: &HashMap<String, u64>,
    user: &User,
) -> laravel::Result<Result<u64, String>> {
    let merged = db::transaction(async |_| {
        db::table(kind.table())
            .filter(col("id").is_in(ids))
            .lock_for_update()
            .pluck::<u64>("id")
            .await?;
        let records = duplicates::records(kind, user, Some(ids)).await?;
        let mut unique = ids.to_vec();
        unique.sort_unstable();
        unique.dedup();
        let by_id: HashMap<u64, &Value> = records
            .iter()
            .map(|record| (record["id"].as_u64().unwrap_or_default(), record))
            .collect();

        if by_id.len() != unique.len() || by_id.len() < 2 || !by_id.contains_key(&survivor_id) {
            return Ok(Err(t(
                "Choose two or more records you can see, including the one to keep.",
            )));
        }
        if kind == RecordType::Lead && records.iter().any(|record| !record["converted_at"].is_null()) {
            return Ok(Err(t("Converted leads can’t be merged.")));
        }

        let survivor = by_id[&survivor_id];
        let others: Vec<&Value> = records.iter().filter(|record| record["id"] != survivor["id"]).collect();
        let other_ids: Vec<u64> = others.iter().filter_map(|record| record["id"].as_u64()).collect();

        let mut changes = Values::new();
        let mut changed = vec!["custom_fields".to_owned()];
        for (field, source) in values {
            if let (Some(field), Some(source)) = (
                duplicates::mergeable(kind).iter().find(|mergeable| *mergeable == field),
                by_id.get(source),
            ) {
                changed.push((*field).to_owned());
                changes = match &source[*field] {
                    Value::Number(number) => changes.set(field, number.as_u64()),
                    Value::String(text) => changes.set(field, Some(text.clone())),
                    _ => changes.set(field, None::<String>),
                };
            }
        }
        let mut custom: Map<String, Value> = survivor["custom_fields"].as_object().cloned().unwrap_or_default();
        for other in &others {
            for (key, value) in other["custom_fields"].as_object().into_iter().flatten() {
                if custom.get(key).is_none_or(Value::is_null) && !value.is_null() {
                    custom.insert(key.clone(), value.clone());
                }
            }
        }
        changes = changes
            .set("custom_fields", Value::Object(custom))
            .set("updated_at", laravel::now());
        db::table(kind.table())
            .filter(col("id").eq(survivor_id))
            .update(changes)
            .await?;

        move_links(kind, survivor_id, &other_ids).await?;
        db::table(kind.table())
            .filter(col("id").is_in(&other_ids))
            .update(Values::new().set("deleted_at", laravel::now()))
            .await?;

        let after = duplicates::records(kind, user, Some(&[survivor_id])).await?;
        if let Some(after) = after.first() {
            audit::updated(kind, survivor, after, Some(user.id)).await?;
        }
        for id in &other_ids {
            audit::deleted(kind, *id, Some(user.id)).await?;
        }
        let names: Vec<String> = others.iter().map(|record| label(kind, record)).collect();
        audit::write(
            kind,
            survivor_id,
            "merged",
            Some(json!({ "Merged in": [null, names.join(", ")] })),
            Some(user.id),
        )
        .await?;

        Ok(Ok((survivor_id, changed, other_ids)))
    })
    .await?;

    // The writes above are bulk queries, so the survivor's update and the others' deletes are told by hand, as PHP's
    // `save()` and `delete()` fired them.
    let Ok((survivor_id, changed, other_ids)) = merged else {
        return Ok(merged.map(|(id, ..)| id));
    };
    records::written(kind, survivor_id, "updated", &changed).await;
    for id in other_ids {
        records::written(kind, id, "deleted", &[]).await;
    }
    Ok(Ok(survivor_id))
}

/// Points everything linked to the merged-away records at the survivor, whoever owns it and deleted or not.
async fn move_links(kind: RecordType, survivor_id: u64, other_ids: &[u64]) -> laravel::Result<()> {
    for (table, type_column, id_column) in [
        ("activities", "regarding_type", "regarding_id"),
        ("notes", "notable_type", "notable_id"),
        ("attachments", "attachable_type", "attachable_id"),
    ] {
        db::table(table)
            .filter(col(type_column).eq(kind.alias()) & col(id_column).is_in(other_ids))
            .update(Values::new().set(id_column, survivor_id))
            .await?;
    }

    let (column, tables): (&str, &[&str]) = match kind {
        RecordType::Account => (
            "account_id",
            &["deals", "quotes", "support_cases", "contracts", "contacts"],
        ),
        RecordType::Contact => ("contact_id", &["deals", "quotes", "support_cases", "contracts"]),
        _ => return Ok(()),
    };
    for table in tables {
        db::table(*table)
            .filter(col(column).is_in(other_ids))
            .update(Values::new().set(column, survivor_id))
            .await?;
    }
    let converted = format!("converted_{column}");
    db::table("leads")
        .filter(col(&converted).is_in(other_ids))
        .update(Values::new().set(&converted, survivor_id))
        .await?;
    Ok(())
}

fn label(kind: RecordType, record: &Value) -> String {
    let text = |field: &str| record[field].as_str().unwrap_or_default().to_owned();
    match kind {
        RecordType::Account => text("name"),
        _ => format!("{} {}", text("first_name"), text("last_name"))
            .trim()
            .to_owned(),
    }
}
