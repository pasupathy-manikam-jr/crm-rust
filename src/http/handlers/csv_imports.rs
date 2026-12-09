//! Importing records from a CSV, using the column chosen for each field. Invalid rows are skipped and reported;
//! valid ones are created, owned by the importer.

use std::collections::HashMap;

use laravel::db;
use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Map, Value};

use crate::crm::csv::{self, Check, Column};
use crate::crm::{self, ListType, RecordType, audit, custom_fields, options};
use crate::i18n::{t, tr};
use crate::models::{Account, Contact, Lead, User};

const MAX_ROWS: usize = 5000;
const SKIPPED_SHOWN: usize = 20;

#[laravel::input]
#[validate(authenticated)]
pub struct CsvImport {
    #[validate(
        required,
        extensions("csv", "txt").message("Choose a .csv file."),
        max_kilobytes(10240)
    )]
    pub file: UploadedFile,
    #[validate(required)]
    pub map: HashMap<String, Option<String>>,
}

type Row<'a> = Vec<(&'a Column, Option<String>)>;

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(list): Params<ListType>,
    Valid(input): Valid<CsvImport>,
) -> laravel::Result<Redirect> {
    let kind = list.kind();
    let columns = csv::columns(kind).await?;
    // A field set to "don't import" or left out isn't imported.
    let map: Vec<(&Column, usize)> = columns
        .iter()
        .filter_map(|column| {
            let index = input.map.get(&column.field)?.as_deref()?.trim().parse().ok()?;
            Some((column, index))
        })
        .collect();
    let missing: Vec<String> = columns
        .iter()
        .filter(|column| column.required && !map.iter().any(|(mapped, _)| mapped.field == column.field))
        .map(|column| t(&column.label))
        .collect();
    if !missing.is_empty() {
        invalid!(map => tr("Choose a column for: :fields.", &[("fields", &missing.join(", "))]));
    }

    let bytes = input.file.bytes().await?;
    let rows = csv::rows(&String::from_utf8_lossy(&bytes));
    let accounts: HashMap<String, u64> = match kind {
        RecordType::Contact => options::accounts(&user)
            .await?
            .into_iter()
            .filter_map(|account| {
                let id = account["value"].as_str()?.parse().ok()?;
                Some((account["label"].as_str()?.to_lowercase(), id))
            })
            .collect(),
        _ => HashMap::new(),
    };

    let (created, skipped) = db::transaction(async |_| {
        let mut created = 0;
        let mut skipped = Vec::new();
        // The header row is line 1.
        for (index, cells) in rows.iter().enumerate().skip(1) {
            if index > MAX_ROWS {
                skipped.push(tr(
                    "Stopped after :max rows; split the file to import the rest.",
                    &[("max", &MAX_ROWS.to_string())],
                ));
                break;
            }
            if cells.iter().all(|cell| cell.trim().is_empty()) {
                continue;
            }
            let row: Row = map
                .iter()
                .map(|(column, at)| (*column, cell(column, cells.get(*at))))
                .collect();
            if let Some(error) = row.iter().find_map(|(column, value)| column.problem(value.as_deref())) {
                let line = (index + 1).to_string();
                skipped.push(tr("Row :line: :error", &[("line", &line), ("error", &error)]));
                continue;
            }
            store_row(kind, &row, &accounts, &user).await?;
            created += 1;
        }
        Ok((created, skipped))
    })
    .await?;

    let created = created.to_string();
    if skipped.is_empty() {
        crm::toast("success", tr(":created imported.", &[("created", &created)]))?;
    } else {
        let count = skipped.len().to_string();
        crm::toast(
            "warning",
            tr(
                ":created imported, :skipped skipped.",
                &[("created", &created), ("skipped", &count)],
            ),
        )?;
    }
    inertia::flash("importSkipped", &skipped[..skipped.len().min(SKIPPED_SHOWN)])?;

    Ok(Redirect::back())
}

/// A cell as imported: trimmed, blank as none, source and status lowercased, yes/no as `1`/`0` for yes/no fields
/// (so a file exported from here imports again).
fn cell(column: &Column, cell: Option<&String>) -> Option<String> {
    let value = cell.map(|cell| cell.trim()).filter(|cell| !cell.is_empty())?;
    Some(match &column.check {
        _ if matches!(column.field.as_str(), "source" | "status") => value.to_lowercase(),
        Check::Custom(field) if field.kind == "checkbox" => match value.to_lowercase().as_str() {
            "yes" | "y" | "true" => "1".to_owned(),
            "no" | "n" | "false" => "0".to_owned(),
            _ => value.to_owned(),
        },
        _ => value.to_owned(),
    })
}

async fn store_row(
    kind: RecordType,
    row: &Row<'_>,
    accounts: &HashMap<String, u64>,
    user: &User,
) -> laravel::Result<()> {
    let get = |field: &str| {
        row.iter()
            .find(|(column, _)| column.field == field)
            .and_then(|(_, value)| value.clone())
    };
    let custom: Map<String, Value> = row
        .iter()
        .filter_map(|(column, value)| match &column.check {
            Check::Custom(field) => Some((
                field.key.clone(),
                custom_fields::normalize(&field.kind, &Value::from(value.clone())),
            )),
            _ => None,
        })
        .collect();
    let custom_fields = (!custom.is_empty()).then_some(Value::Object(custom));

    match kind {
        RecordType::Account => {
            let account = create!(Account {
                name: get("name").unwrap_or_default(),
                industry: get("industry"),
                website: get("website"),
                phone: get("phone"),
                email: get("email"),
                billing_address: get("billing_address"),
                shipping_address: get("shipping_address"),
                owner_id: user.id,
                custom_fields,
            })
            .await?;
            audit::created(kind, &account, Some(user.id)).await
        }
        RecordType::Contact => {
            let account_id = get("account").and_then(|name| accounts.get(&name.to_lowercase()).copied());
            let contact = create!(Contact {
                first_name: get("first_name").unwrap_or_default(),
                last_name: get("last_name").unwrap_or_default(),
                job_title: get("job_title"),
                email: get("email"),
                phone: get("phone"),
                account_id,
                owner_id: user.id,
                custom_fields,
            })
            .await?;
            audit::created(kind, &contact, Some(user.id)).await
        }
        _ => {
            let lead = create!(Lead {
                first_name: get("first_name").unwrap_or_default(),
                last_name: get("last_name").unwrap_or_default(),
                company: get("company"),
                job_title: get("job_title"),
                email: get("email"),
                phone: get("phone"),
                source: get("source"),
                status: get("status").unwrap_or_else(|| "new".to_owned()),
                owner_id: user.id,
                custom_fields,
            })
            .await?;
            audit::created(kind, &lead, Some(user.id)).await
        }
    }
}
