//! After the sale: support cases with SLA due times, and contracts with renewals.

use laravel::db::Condition;
use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde_json::Value;

use crate::models::{Account, Contact, Deal, Quote, User};

#[model]
pub struct SupportCase {
    pub id: u64,
    pub number: String,
    pub subject: String,
    pub description: Option<String>,
    pub account_id: Option<u64>,
    pub contact_id: Option<u64>,
    #[default]
    pub priority: String,
    #[default]
    pub status: String,
    pub sla_due_at: Timestamp,
    pub resolved_at: Option<Timestamp>,
    pub escalated_at: Option<Timestamp>,
    pub owner_id: u64,
    pub custom_fields: Option<Value>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub account: BelongsTo<Option<Account>>,
    #[belongs_to]
    pub contact: BelongsTo<Option<Contact>>,
    #[belongs_to]
    pub owner: BelongsTo<User>,
}

impl SupportCase {
    /// Still open and past its SLA due time.
    pub fn breached() -> Condition {
        SupportCase::deleted_at.is_null()
            & SupportCase::resolved_at.is_null()
            & SupportCase::sla_due_at.lt(laravel::now().timestamp())
    }
}

#[model]
pub struct Contract {
    pub id: u64,
    pub name: String,
    pub account_id: u64,
    pub contact_id: Option<u64>,
    pub quote_id: Option<u64>,
    #[default]
    pub status: String,
    pub start_date: Date,
    pub end_date: Date,
    #[default]
    pub value: Decimal,
    pub renewal_terms: Option<String>,
    #[default]
    pub notice_days: u16,
    pub reminded_at: Option<Timestamp>,
    pub renewal_deal_id: Option<u64>,
    pub owner_id: u64,
    pub custom_fields: Option<Value>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub account: BelongsTo<Account>,
    #[belongs_to]
    pub contact: BelongsTo<Option<Contact>>,
    #[belongs_to]
    pub quote: BelongsTo<Option<Quote>>,
    #[belongs_to(foreign_key = "renewal_deal_id")]
    pub renewal_deal: BelongsTo<Option<Deal>>,
    #[belongs_to]
    pub owner: BelongsTo<User>,
}
