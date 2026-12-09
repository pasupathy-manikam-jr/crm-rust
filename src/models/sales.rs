//! Products and quotes (with line items and manager approval).

use laravel::model::{BelongsTo, HasMany, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::{Account, Contact, Deal, User};

#[model]
pub struct Product {
    pub id: u64,
    pub name: String,
    pub sku: Option<String>,
    pub description: Option<String>,
    #[default]
    pub unit_price: Decimal,
    #[default]
    pub tax_rate: Decimal,
    #[default]
    pub active: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

#[model]
pub struct Quote {
    pub id: u64,
    pub number: String,
    pub account_id: Option<u64>,
    pub contact_id: Option<u64>,
    pub deal_id: Option<u64>,
    #[default]
    pub status: String,
    pub approval_decision: Option<String>,
    pub approval_note: Option<String>,
    pub approval_by: Option<u64>,
    pub approval_at: Option<Timestamp>,
    pub valid_until: Option<Date>,
    pub notes: Option<String>,
    #[default]
    pub subtotal: Decimal,
    #[default]
    pub discount_total: Decimal,
    #[default]
    pub tax_total: Decimal,
    #[default]
    pub total: Decimal,
    pub owner_id: u64,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub account: BelongsTo<Option<Account>>,
    #[belongs_to]
    pub contact: BelongsTo<Option<Contact>>,
    #[belongs_to]
    pub deal: BelongsTo<Option<Deal>>,
    #[belongs_to]
    pub owner: BelongsTo<User>,
    #[belongs_to(foreign_key = "approval_by")]
    pub approver: BelongsTo<Option<User>>,
    #[has_many]
    pub items: HasMany<QuoteItem>,
}

#[model]
pub struct QuoteItem {
    pub id: u64,
    pub quote_id: u64,
    pub product_id: Option<u64>,
    pub position: u16,
    pub description: String,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    #[default]
    pub discount_percent: Decimal,
    #[default]
    pub tax_rate: Decimal,
    pub line_total: Decimal,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub product: BelongsTo<Option<Product>>,
}
