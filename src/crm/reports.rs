//! What the report builder may group and measure, per record type (PHP `ReportDefinitions`). Every SQL fragment is
//! a fixed string chosen from these lists, never built from user input.

use std::collections::HashMap;

use laravel::db::{self, col};

use super::options;
use crate::i18n::t;

pub struct Module {
    pub key: &'static str,
    pub label: &'static str,
    pub table: &'static str,
    /// `(key, label, SQL)`; `{month}` stands for a timestamp column's month in business time.
    pub groups: &'static [(&'static str, &'static str, &'static str)],
    /// `(key, label, SQL)`; every measure but `count` is money.
    pub measures: &'static [(&'static str, &'static str, &'static str)],
}

const MONTH_ADDED: (&str, &str, &str) = ("month", "Month added", "{month:created_at}");

pub const MODULES: [Module; 6] = [
    Module {
        key: "leads",
        label: "Leads",
        table: "leads",
        groups: &[
            ("owner", "Owner", "owner_id"),
            ("status", "Status", "status"),
            ("source", "Source", "source"),
            MONTH_ADDED,
        ],
        measures: &[("count", "Number of leads", "count(*)")],
    },
    Module {
        key: "deals",
        label: "Deals",
        table: "deals",
        groups: &[
            ("stage", "Stage", "stage_id"),
            ("owner", "Owner", "owner_id"),
            ("account", "Account", "account_id"),
            (
                "close_month",
                "Expected close month",
                "date_format(expected_close_date, '%Y-%m')",
            ),
            MONTH_ADDED,
        ],
        measures: &[
            ("count", "Number of deals", "count(*)"),
            ("amount", "Total amount", "coalesce(sum(amount), 0)"),
            (
                "weighted",
                "Weighted amount",
                "coalesce(sum(amount * probability / 100), 0)",
            ),
        ],
    },
    Module {
        key: "quotes",
        label: "Quotes",
        table: "quotes",
        groups: &[
            ("status", "Status", "status"),
            ("owner", "Owner", "owner_id"),
            ("account", "Account", "account_id"),
            ("month", "Month created", "{month:created_at}"),
        ],
        measures: &[
            ("count", "Number of quotes", "count(*)"),
            ("total", "Total value", "coalesce(sum(total), 0)"),
        ],
    },
    Module {
        key: "accounts",
        label: "Accounts",
        table: "accounts",
        groups: &[
            ("industry", "Industry", "industry"),
            ("owner", "Owner", "owner_id"),
            MONTH_ADDED,
        ],
        measures: &[("count", "Number of accounts", "count(*)")],
    },
    Module {
        key: "contacts",
        label: "Contacts",
        table: "contacts",
        groups: &[
            ("account", "Account", "account_id"),
            ("owner", "Owner", "owner_id"),
            MONTH_ADDED,
        ],
        measures: &[("count", "Number of contacts", "count(*)")],
    },
    Module {
        key: "activities",
        label: "Activities",
        table: "activities",
        groups: &[
            ("type", "Type", "type"),
            ("owner", "Assigned to", "owner_id"),
            ("done", "Open or done", "if(done_at is null, 'Open', 'Done')"),
            ("month", "Month created", "{month:created_at}"),
        ],
        measures: &[("count", "Number of activities", "count(*)")],
    },
];

pub fn module(key: &str) -> Option<&'static Module> {
    MODULES.iter().find(|module| module.key == key)
}

/// A group's SQL with `{month:<column>}` as that column's `YYYY-MM` in business time (stored instants are UTC).
// ponytail: today's UTC offset (fine for Asia/Kuala_Lumpur, no DST); a DST zone needs MySQL's named-zone tables.
pub fn group_sql(sql: &str) -> String {
    let Some(column) = sql.strip_prefix("{month:").and_then(|rest| rest.strip_suffix('}')) else {
        return sql.to_owned();
    };
    let seconds = crate::clock::now().offset().seconds();
    let sign = if seconds < 0 { '-' } else { '+' };
    let offset = format!("{sign}{:02}:{:02}", seconds.abs() / 3600, seconds.abs() % 3600 / 60);
    format!("date_format(convert_tz({column}, '+00:00', '{offset}'), '%Y-%m')")
}

/// Grouped keys as people read them: users, stages and accounts by name, enum values capitalised, empty as "None".
pub async fn labels(group: &str, keys: &[Option<String>]) -> laravel::Result<HashMap<String, String>> {
    let ids: Vec<u64> = keys.iter().flatten().filter_map(|key| key.parse().ok()).collect();
    let table = match group {
        "owner" => Some("users"),
        "stage" => Some("stages"),
        "account" => Some("accounts"),
        _ => None,
    };
    let names: HashMap<String, String> = match table {
        Some(table) if !ids.is_empty() => db::table(table)
            .filter(col("id").is_in(ids))
            .select(["id", "name"])
            .get::<(u64, String)>()
            .await?
            .into_iter()
            .map(|(id, name)| (id.to_string(), name))
            .collect(),
        _ => HashMap::new(),
    };

    Ok(keys
        .iter()
        .flatten()
        .map(|key| {
            let label = match names.get(key) {
                _ if key.is_empty() => t("None"),
                Some(name) => name.clone(),
                None if matches!(group, "status" | "source" | "type" | "done") => options::label(key),
                None => key.clone(),
            };
            (key.clone(), label)
        })
        .collect())
}
