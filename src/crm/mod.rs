//! Behaviour shared by the CRM record types (PHP `CrmRecords`, `CrmRecord`, `Owned`, `ListsRecords`).

pub mod activities;
pub mod audit;
pub mod csv;
pub mod custom_fields;
pub mod duplicates;
pub mod history;
pub mod list;
pub mod merge;
pub mod options;
pub mod reports;
pub mod rules;
pub mod tabs;
pub mod webhooks;
pub mod workflows;

use std::collections::HashMap;

use laravel::db::{self, col};
use laravel::inertia;
use laravel::prelude::route;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::models::User;

/// 404 unless the user may see the record: PHP's visibility scope and soft deletes made such a record "not found".
pub async fn ensure_visible(user: &User, owner_id: u64, deleted_at: Option<Timestamp>) -> laravel::Result<()> {
    laravel::abort_if(deleted_at.is_some() || !user.can_see_owner(owner_id).await?, 404)
}

/// A toast on the next page (`success`, `warning` or `error`).
pub fn toast(kind: &str, message: impl Into<String>) -> laravel::Result<()> {
    inertia::flash("toast", json!({ "type": kind, "message": message.into() }))
}

/// A model as its page reads it, with loaded relationships replaced by the slim shapes PHP eager-loaded
/// (`owner:id,name`, ...).
pub fn to_json(record: &impl Serialize, relations: impl IntoIterator<Item = (&'static str, Value)>) -> Value {
    let mut value = json!(record);
    if let Some(object) = value.as_object_mut() {
        object.extend(relations.into_iter().map(|(key, related)| (key.to_owned(), related)));
    }
    value
}

/// The record types activities, notes, files and history attach to, by their short `*_type` alias.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecordType {
    Account,
    Contact,
    Lead,
    Deal,
    Case,
    Contract,
}

impl RecordType {
    pub const ALL: [RecordType; 6] = [
        Self::Account,
        Self::Contact,
        Self::Lead,
        Self::Deal,
        Self::Case,
        Self::Contract,
    ];

    pub fn alias(self) -> &'static str {
        match self {
            Self::Account => "account",
            Self::Contact => "contact",
            Self::Lead => "lead",
            Self::Deal => "deal",
            Self::Case => "case",
            Self::Contract => "contract",
        }
    }

    pub fn parse(alias: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.alias() == alias)
    }

    pub fn table(self) -> &'static str {
        match self {
            Self::Account => "accounts",
            Self::Contact => "contacts",
            Self::Lead => "leads",
            Self::Deal => "deals",
            Self::Case => "support_cases",
            Self::Contract => "contracts",
        }
    }

    /// The column a record is called by in lists of mixed records.
    pub fn name_column(self) -> &'static str {
        match self {
            Self::Contact | Self::Lead => "full_name",
            Self::Case => "subject",
            _ => "name",
        }
    }

    /// The URL path segment of the record's pages (`/cases/1`).
    pub fn path(self) -> &'static str {
        match self {
            Self::Case => "cases",
            other => other.table(),
        }
    }

    /// The record's page.
    pub fn url(self, id: u64) -> laravel::Result<String> {
        use crate::http::handlers::{accounts, cases, contacts, contracts, deals, leads};
        match self {
            Self::Account => route!(accounts::show, id),
            Self::Contact => route!(contacts::show, id),
            Self::Lead => route!(leads::show, id),
            Self::Deal => route!(deals::show, id),
            Self::Case => route!(cases::show, id),
            Self::Contract => route!(contracts::show, id),
        }
    }

    /// A record over the API and in webhook payloads (PHP `RecordResource`): its type, its columns without
    /// `deleted_at`, and its page.
    pub fn resource(self, record: &impl Serialize) -> laravel::Result<Value> {
        let mut fields = match serde_json::to_value(record)? {
            Value::Object(fields) => fields,
            _ => Map::new(),
        };
        fields.remove("deleted_at");
        // The generated column is stale on a model just written...
        if let (Some(Value::String(first)), Some(Value::String(last))) =
            (fields.get("first_name"), fields.get("last_name"))
        {
            let full_name = format!("{first} {last}").trim().to_owned();
            fields.insert("full_name".to_owned(), Value::String(full_name));
        }
        let id = fields.get("id").and_then(Value::as_u64).unwrap_or_default();
        let mut resource = Map::new();
        resource.insert("type".to_owned(), json!(self.alias()));
        resource.extend(fields);
        resource.insert("url".to_owned(), json!(self.url(id)?));
        Ok(Value::Object(resource))
    }

    /// Names of the live records among `ids`, by id; deleted and missing records are left out.
    pub async fn names(self, ids: &[u64]) -> laravel::Result<HashMap<u64, String>> {
        if ids.is_empty() {
            return Ok(HashMap::new());
        }
        let rows: Vec<(u64, String)> = db::table(self.table())
            .filter(col("id").is_in(ids) & col("deleted_at").is_null())
            .select(["id", self.name_column()])
            .get::<(u64, String)>()
            .await?;
        Ok(rows.into_iter().collect())
    }

    /// The owner of a live record, to check the current user may see it.
    pub async fn owner_id(self, id: u64) -> laravel::Result<Option<u64>> {
        db::table(self.table())
            .filter(col("id").eq(id) & col("deleted_at").is_null())
            .value::<u64>("owner_id")
            .await
    }

    /// Whether the record exists, isn't deleted, and is within the user's visibility.
    pub async fn is_visible_to(self, id: u64, user: &User) -> laravel::Result<bool> {
        match self.owner_id(id).await? {
            Some(owner) => user.can_see_owner(owner).await,
            None => Ok(false),
        }
    }
}

/// The record types with Find duplicates and CSV import/export, as their `{type}` route segment (`accounts`); any
/// other segment is a 404 before the request is read.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ListType {
    Accounts,
    Contacts,
    Leads,
}

impl ListType {
    pub fn kind(self) -> RecordType {
        match self {
            Self::Accounts => RecordType::Account,
            Self::Contacts => RecordType::Contact,
            Self::Leads => RecordType::Lead,
        }
    }
}
