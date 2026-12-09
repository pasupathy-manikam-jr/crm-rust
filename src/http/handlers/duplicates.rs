//! Find duplicates: visible records that share an email, phone number or name, grouped for merging.

pub mod merges;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Map, Value, json};

use crate::crm::{ListType, RecordType, duplicates, options};
use crate::models::User;

pub async fn index(Authenticated(user): Authenticated<User>, Params(list): Params<ListType>) -> laravel::Result<Page> {
    let kind = list.kind();
    let fields = duplicates::mergeable(kind);
    let groups: Vec<Vec<Value>> = duplicates::groups(kind, &user)
        .await?
        .into_iter()
        .map(|group| group.iter().map(|record| row(record, fields)).collect())
        .collect();
    let accounts = match kind {
        RecordType::Contact => Value::Object(
            options::accounts(&user)
                .await?
                .into_iter()
                .filter_map(|account| Some((account["value"].as_str()?.to_owned(), account["label"].clone())))
                .collect(),
        ),
        _ => json!([]),
    };

    Ok(inertia::render(
        "duplicates/index",
        props! {
            "type" => kind.path(),
            groups => groups,
            fields => fields,
            accounts => accounts,
        },
    ))
}

/// The record's id, its mergeable fields, owner and when it was added.
fn row(record: &Value, fields: &[&str]) -> Value {
    let mut row = Map::new();
    for field in ["id"].iter().chain(fields).chain(&["owner", "created_at"]) {
        row.insert((*field).to_owned(), record[*field].clone());
    }
    Value::Object(row)
}
