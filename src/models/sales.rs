//! Products and quotes (with line items and manager approval).

use laravel::db::Condition;
use laravel::model::{BelongsTo, Draft, HasMany, Hooks, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::{Account, Contact, Deal, Role, User};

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

/// A priced offer to an account, numbered Q-<year>-<sequence>.
#[model(hooks)]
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

impl Quote {
    /// PHP `QuoteStatus`; only a workflow approval rule sets `pending_approval`.
    pub const STATUSES: [&str; 5] = ["draft", "pending_approval", "sent", "accepted", "declined"];

    pub fn is_locked(&self) -> bool {
        self.status == "pending_approval"
    }

    /// Who may approve it: admins, and sales managers of the owner's team; never its owner.
    pub async fn approvers(&self) -> laravel::Result<Vec<User>> {
        User::query()
            .filter(self.approver_condition().await?)
            .order_by(User::id)
            .get()
            .await
    }

    pub async fn can_be_approved_by(&self, user: &User) -> laravel::Result<bool> {
        User::query()
            .filter(self.approver_condition().await? & User::id.eq(user.id))
            .exists()
            .await
    }

    async fn approver_condition(&self) -> laravel::Result<Condition> {
        let team = User::find(self.owner_id).await?.and_then(|owner| owner.team_id);
        let mut approvers = User::role.eq(Role::Admin.value());
        if let Some(team) = team {
            approvers |= User::role.eq(Role::SalesManager.value()) & User::team_id.eq(team);
        }
        Ok(User::id.ne(self.owner_id) & approvers)
    }

    /// Q-2026-0001, Q-2026-0002, … restarting each year (business time zone). Deleted quotes keep their numbers; the
    /// unique index on `number` rejects a rare concurrent duplicate.
    pub async fn next_number() -> laravel::Result<String> {
        let prefix = format!("Q-{}-", crate::clock::today().year());
        let last = Quote::query()
            .filter(Quote::number.starts_with(&prefix))
            .order_by(Quote::number.desc())
            .lock_for_update()
            .value(Quote::number)
            .await?;
        let sequence: u32 = last.and_then(|number| number[prefix.len()..].parse().ok()).unwrap_or(0);
        Ok(format!("{prefix}{:04}", sequence + 1))
    }
}

impl Hooks for Quote {
    async fn creating(quote: &mut Draft<Self>) -> laravel::Result<()> {
        if quote.get(Quote::number).is_none() {
            quote.set(Quote::number, Quote::next_number().await?);
        }
        Ok(())
    }
}

/// One line of a quote. `line_total` is the net amount (after discount, before tax).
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
