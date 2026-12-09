//! Group-and-total reports over any record type, on screen or as CSV. Visibility applies, so each person reports on
//! what they can see.

use laravel::db::{self, AssertSqlSafe, col};
use laravel::http::Download;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde_json::{Value, json};

use crate::clock;
use crate::crm::csv;
use crate::crm::list::ListQuery;
use crate::crm::reports::{self, MODULES};
use crate::i18n::t;
use crate::models::User;

const ROW_LIMIT: u64 = 100;

pub async fn index(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Response> {
    let query = ListQuery::from_request(&request);
    let module = reports::module(query.get("module")).unwrap_or(&MODULES[1]);
    let group = module
        .groups
        .iter()
        .find(|group| group.0 == query.get("group"))
        .unwrap_or(&module.groups[0]);
    // The first money measure, else the count.
    let measure = module
        .measures
        .iter()
        .find(|measure| measure.0 == query.get("measure"))
        .or(module.measures.get(1))
        .unwrap_or(&module.measures[0]);
    let from = date(query.get("from"));
    let to = date(query.get("to"));

    let rows: Vec<(Option<String>, f64)> = db::table(module.table)
        .select((
            db::raw!(AssertSqlSafe(format!("cast({} as char)", reports::group_sql(group.2)))).alias("k"),
            db::raw!(AssertSqlSafe(format!("cast({} as double)", measure.2))).alias("v"),
        ))
        .filter(col("deleted_at").is_null())
        .when_some(user.visible_owner_ids().await?, |query, ids| {
            query.filter(col("owner_id").is_in(ids))
        })
        .when_some(from, |query, from| {
            query.filter(col("created_at").ge(clock::start_of(from)))
        })
        .when_some(to.and_then(|to| to.tomorrow().ok()), |query, end| {
            query.filter(col("created_at").lt(clock::start_of(end)))
        })
        .group_by(["k"])
        .order_by(col("v").desc())
        .limit(ROW_LIMIT)
        .get()
        .await?;

    let keys: Vec<Option<String>> = rows.iter().map(|(key, _)| key.clone()).collect();
    let labels = reports::labels(group.0, &keys).await?;
    let mut rows: Vec<(String, f64)> = rows
        .into_iter()
        .map(|(key, value)| {
            let label = key
                .and_then(|key| labels.get(&key).cloned())
                .unwrap_or_else(|| t("None"));
            (label, value)
        })
        .collect();
    if matches!(group.0, "month" | "close_month") {
        rows.sort_by(|a, b| a.0.cmp(&b.0));
    }

    if query.get("format") == "csv" {
        let mut body = csv::line([t(group.1), t(measure.1)]);
        for (label, value) in &rows {
            body.push_str(&csv::line([label.clone(), value.to_string()]));
        }
        return Ok(Download::new(format!("report-{}-{}.csv", module.key, group.0), body).into_response());
    }

    let modules: Vec<Value> = MODULES
        .iter()
        .map(|module| {
            json!({
                "value": module.key,
                "label": t(module.label),
                "groups": module.groups.iter().map(|(key, label, _)| json!({ "value": key, "label": t(label) })).collect::<Vec<_>>(),
                "measures": module.measures.iter().map(|(key, label, _)| json!({ "value": key, "label": t(label), "money": *key != "count" })).collect::<Vec<_>>(),
            })
        })
        .collect();
    let total: f64 = rows.iter().map(|(_, value)| value).sum();

    Ok(inertia::render(
        "reports/index",
        props! {
            modules => modules,
            filters => json!({
                "module": module.key, "group": group.0, "measure": measure.0,
                "from": from.map(|date| date.to_string()).unwrap_or_default(),
                "to": to.map(|date| date.to_string()).unwrap_or_default(),
            }),
            rows => rows.iter().map(|(label, value)| json!({ "label": label, "value": value })).collect::<Vec<_>>(),
            total => total,
        },
    )
    .into_response())
}

/// A `YYYY-MM-DD` date, or nothing.
fn date(value: &str) -> Option<Date> {
    (value.len() == 10).then(|| value.parse().ok()).flatten()
}
