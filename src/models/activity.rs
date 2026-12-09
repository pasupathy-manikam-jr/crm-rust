//! What hangs off any record: activities (tasks, calls, meetings, emails), notes, files and the history log.

use laravel::db::Condition;
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;
use serde_json::Value;

use crate::models::User;

#[model]
pub struct Activity {
    pub id: u64,
    /// `task`, `call`, `meeting` or `email`.
    #[serde(rename = "type")]
    #[column("type")]
    pub kind: String,
    pub subject: String,
    pub notes: Option<String>,
    pub due_at: Option<Timestamp>,
    pub done_at: Option<Timestamp>,
    pub regarding_type: Option<String>,
    pub regarding_id: Option<u64>,
    pub owner_id: u64,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub owner: BelongsTo<User>,
}

impl Activity {
    pub fn not_deleted() -> Condition {
        Activity::deleted_at.is_null()
    }

    /// Open and due before tomorrow (business time zone): today's and overdue work.
    pub fn needs_attention() -> Condition {
        let tomorrow = crate::clock::start_of(crate::clock::today().tomorrow().unwrap_or(crate::clock::today()));
        Activity::not_deleted() & Activity::done_at.is_null() & Activity::due_at.lt(tomorrow)
    }

    /// Open and due before today.
    pub fn overdue() -> Condition {
        Activity::not_deleted()
            & Activity::done_at.is_null()
            & Activity::due_at.lt(crate::clock::start_of(crate::clock::today()))
    }
}

#[model]
pub struct Note {
    pub id: u64,
    pub notable_type: String,
    pub notable_id: u64,
    pub body: String,
    pub user_id: Option<u64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to(foreign_key = "user_id")]
    pub author: BelongsTo<Option<User>>,
}

#[model]
pub struct Attachment {
    pub id: u64,
    pub attachable_type: String,
    pub attachable_id: u64,
    pub name: String,
    #[serde(skip)]
    pub path: String,
    pub mime_type: Option<String>,
    pub size: u64,
    pub user_id: Option<u64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to(foreign_key = "user_id")]
    pub uploader: BelongsTo<Option<User>>,
}

#[model]
pub struct AuditLog {
    pub id: u64,
    pub auditable_type: String,
    pub auditable_id: u64,
    pub event: String,
    pub changes: Option<Value>,
    pub user_id: Option<u64>,
    pub created_at: Option<Timestamp>,

    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
}
