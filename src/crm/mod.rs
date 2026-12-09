//! Behaviour shared by the CRM record types (PHP `CrmRecords`, `CrmRecord`, `Owned`, `ListsRecords`).

pub mod activities;

use std::collections::HashMap;

use laravel::db::{self, col};
use serde::{Deserialize, Serialize};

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
}
