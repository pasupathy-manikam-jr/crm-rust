//! Downloading a list as CSV, with the same search, owner, status and custom field filters the list page uses.

use std::collections::{HashMap, HashSet};

use laravel::db::{Builder, col};
use laravel::http::Download;
use laravel::model::Model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::{Value, json};

use crate::clock;
use crate::crm::csv::{self, Column};
use crate::crm::list::{ListQuery, Listing, visible};
use crate::crm::{ListType, RecordType};
use crate::i18n::t;
use crate::models::{Account, Contact, Lead, User};

// ponytail: builds the file in memory; stream it with `Download::try_stream` if exports outgrow a few MB.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params(list): Params<ListType>,
    request: Request,
) -> laravel::Result<Download> {
    let kind = list.kind();
    let query = ListQuery::from_request(&request);
    let listing = Listing {
        kind: Some(kind),
        searchable: csv::searchable(kind),
        sortable: &[],
        default_sort: "id",
        default_direction: "asc",
    };
    let status = (kind == RecordType::Lead)
        .then(|| query.get("status"))
        .filter(|status| !status.is_empty());
    let records = match kind {
        RecordType::Account => records(Account::query(), &listing, &query, status, &user).await?,
        RecordType::Contact => records(Contact::query(), &listing, &query, status, &user).await?,
        _ => records(Lead::query(), &listing, &query, status, &user).await?,
    };

    let columns = csv::columns(kind).await?;
    let owners = names("users", &records, "owner_id").await?;
    let accounts = names("accounts", &records, "account_id").await?;
    let mut body = csv::line(
        columns
            .iter()
            .map(|column| t(&column.label))
            .chain([t("Owner"), t("Added")]),
    );
    for record in &records {
        let added = record["created_at"]
            .as_str()
            .and_then(|at| at.parse::<Timestamp>().ok())
            .map(|at| clock::local_date(at).to_string())
            .unwrap_or_default();
        let owner = record["owner_id"]
            .as_u64()
            .and_then(|id| owners.get(&id))
            .cloned()
            .unwrap_or_default();
        body.push_str(&csv::line(
            columns
                .iter()
                .map(|column| value(column, record, &accounts))
                .chain([owner, added]),
        ));
    }

    Ok(Download::new(format!("{}-{}.csv", kind.path(), clock::today()), body))
}

async fn records<M: Model + Serialize>(
    builder: Builder<M>,
    listing: &Listing,
    query: &ListQuery,
    status: Option<&str>,
    user: &User,
) -> laravel::Result<Vec<Value>> {
    let rows = listing
        .filter(query, visible(builder, user).await?)
        .await?
        .when_some(status, |builder, status| builder.filter(col("status").eq(status)))
        .order_by(col("id"))
        .get()
        .await?;
    Ok(rows.iter().map(|row| json!(row)).collect())
}

fn value(column: &Column, record: &Value, accounts: &HashMap<u64, String>) -> String {
    match column.field.strip_prefix("custom:") {
        Some(key) => csv::cell(&record["custom_fields"][key]),
        None if column.field == "account" => record["account_id"]
            .as_u64()
            .and_then(|id| accounts.get(&id))
            .cloned()
            .unwrap_or_default(),
        None => csv::cell(&record[column.field.as_str()]),
    }
}

/// Names from `table` for the ids the records hold in `column`.
async fn names(table: &str, records: &[Value], column: &str) -> laravel::Result<HashMap<u64, String>> {
    let ids: HashSet<u64> = records.iter().filter_map(|record| record[column].as_u64()).collect();
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let ids: Vec<u64> = ids.into_iter().collect();
    Ok(laravel::db::table(table)
        .filter(col("id").is_in(ids))
        .select(["id", "name"])
        .get::<(u64, String)>()
        .await?
        .into_iter()
        .collect())
}
