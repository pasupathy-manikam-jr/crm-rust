//! Settings an admin or manager maintains: custom fields, saved list views, web forms, workflow rules, webhooks,
//! holidays.

use laravel::crypt::Encrypted;
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde_json::Value;

use crate::models::User;

#[model]
pub struct FieldDefinition {
    pub id: u64,
    pub entity: String,
    pub key: String,
    pub label: String,
    /// `text`, `number`, `date`, `select` or `checkbox`.
    #[serde(rename = "type")]
    #[column("type")]
    pub kind: String,
    pub options: Option<Value>,
    #[default]
    pub required: bool,
    #[default]
    pub position: u16,
    #[default]
    pub active: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

#[model]
pub struct SavedView {
    pub id: u64,
    pub user_id: u64,
    pub list: String,
    pub name: String,
    #[column("query")]
    #[serde(rename = "query")]
    pub filters: Value,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

#[model]
pub struct WebForm {
    pub id: u64,
    pub name: String,
    pub token: String,
    pub owner_id: u64,
    pub redirect_url: Option<String>,
    #[default]
    pub active: bool,
    #[default]
    pub submissions: u32,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub owner: BelongsTo<User>,
}

#[model]
pub struct WorkflowRule {
    pub id: u64,
    pub name: String,
    pub module: String,
    pub event: String,
    pub conditions: Value,
    pub actions: Value,
    #[default]
    pub active: bool,
    #[default]
    pub runs_count: u32,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// A URL told about record changes (`crm::webhooks`): `events` is a JSON list of `<type>.<created|updated|deleted>`,
/// `secret` signs each delivery and is stored encrypted, as PHP's `encrypted` cast stored it.
#[model]
pub struct Webhook {
    pub id: u64,
    pub url: String,
    pub events: Value,
    #[serde(skip)]
    pub secret: Encrypted<String>,
    #[default]
    pub active: bool,
    pub last_status: Option<u16>,
    pub last_error: Option<String>,
    pub last_sent_at: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

#[model]
pub struct Holiday {
    pub id: u64,
    pub date: Date,
    pub name: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
