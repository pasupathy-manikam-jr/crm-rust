//! The core CRM records: accounts, contacts, leads, deals and their pipeline stages.

use laravel::model::{BelongsTo, Changes, Draft, HasMany, Hooks, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde_json::Value;

use crate::models::User;

#[model]
pub struct Account {
    pub id: u64,
    pub name: String,
    pub industry: Option<String>,
    pub website: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub billing_address: Option<String>,
    pub shipping_address: Option<String>,
    pub owner_id: u64,
    pub custom_fields: Option<Value>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub owner: BelongsTo<User>,
    #[has_many]
    pub contacts: HasMany<Contact>,
    #[has_many]
    pub deals: HasMany<Deal>,
}

#[model]
pub struct Contact {
    pub id: u64,
    pub first_name: String,
    pub last_name: String,
    #[default]
    pub full_name: String,
    pub job_title: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub account_id: Option<u64>,
    pub owner_id: u64,
    pub custom_fields: Option<Value>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub account: BelongsTo<Option<Account>>,
    #[belongs_to]
    pub owner: BelongsTo<User>,
    #[has_many]
    pub deals: HasMany<Deal>,
}

#[model]
pub struct Stage {
    pub id: u64,
    pub name: String,
    pub position: u16,
    pub probability: u8,
    /// `open`, `won` or `lost`.
    #[default]
    pub kind: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl Stage {
    pub fn is_closed(&self) -> bool {
        self.kind != "open"
    }
}

#[model(hooks)]
pub struct Deal {
    pub id: u64,
    pub name: String,
    pub account_id: Option<u64>,
    pub contact_id: Option<u64>,
    pub stage_id: u64,
    #[default]
    pub amount: Decimal,
    pub probability: u8,
    pub expected_close_date: Option<Date>,
    pub closed_at: Option<Timestamp>,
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
    pub stage: BelongsTo<Stage>,
    #[belongs_to]
    pub owner: BelongsTo<User>,
}

/// Entering a stage takes its probability unless one was given; won/lost stages close the deal, open ones reopen it.
impl Hooks for Deal {
    async fn creating(deal: &mut Draft<Self>) -> laravel::Result<()> {
        let Some(stage_id) = deal.get(Deal::stage_id).copied() else {
            return Ok(());
        };
        let stage = Stage::find_or_fail(stage_id).await?;
        if deal.get(Deal::probability).is_none() {
            deal.set(Deal::probability, stage.probability);
        }
        let closed_at = deal.get(Deal::closed_at).copied().flatten();
        deal.set(
            Deal::closed_at,
            stage
                .is_closed()
                .then(|| closed_at.unwrap_or_else(|| laravel::now().timestamp())),
        );
        Ok(())
    }

    async fn updating(&mut self, changes: &Changes<Self>) -> laravel::Result<()> {
        if !changes.has(Deal::stage_id) {
            return Ok(());
        }
        let stage = Stage::find_or_fail(self.stage_id).await?;
        if !changes.has(Deal::probability) {
            self.probability = stage.probability;
        }
        self.closed_at = stage
            .is_closed()
            .then(|| self.closed_at.unwrap_or_else(|| laravel::now().timestamp()));
        Ok(())
    }
}

#[model]
pub struct Lead {
    pub id: u64,
    pub first_name: String,
    pub last_name: String,
    #[default]
    pub full_name: String,
    pub company: Option<String>,
    pub job_title: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub source: Option<String>,
    #[default]
    pub status: String,
    pub converted_at: Option<Timestamp>,
    pub converted_account_id: Option<u64>,
    pub converted_contact_id: Option<u64>,
    pub converted_deal_id: Option<u64>,
    pub owner_id: u64,
    pub custom_fields: Option<Value>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub owner: BelongsTo<User>,
    #[belongs_to(foreign_key = "converted_account_id")]
    pub converted_account: BelongsTo<Option<Account>>,
    #[belongs_to(foreign_key = "converted_contact_id")]
    pub converted_contact: BelongsTo<Option<Contact>>,
    #[belongs_to(foreign_key = "converted_deal_id")]
    pub converted_deal: BelongsTo<Option<Deal>>,
}

impl Lead {
    pub fn is_converted(&self) -> bool {
        self.converted_at.is_some()
    }
}
