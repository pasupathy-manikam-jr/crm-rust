//! After the sale: support cases with SLA due times, and contracts with renewals.

use std::collections::HashSet;

use laravel::db::{self, Condition};
use laravel::model::{BelongsTo, Changes, Draft, Hooks, model};
use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use laravel::time::{Timestamp, ToSpan};
use serde_json::Value;

use crate::clock;
use crate::config::business_hours::{Working, business_hours};
use crate::models::{Account, Contact, Deal, Holiday, Quote, User};

/// A customer support case, numbered C-<year>-<sequence>. Its priority sets the SLA: the time by which it must be
/// resolved, in working time from when it was opened.
#[model(hooks)]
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
    /// PHP `CaseStatus`; pending (waiting on the customer) still runs the SLA clock.
    pub const STATUSES: [&str; 4] = ["open", "pending", "resolved", "closed"];
    /// PHP `CasePriority`.
    pub const PRIORITIES: [&str; 4] = ["low", "normal", "high", "urgent"];

    /// Still open and past its SLA due time.
    pub fn breached() -> Condition {
        SupportCase::deleted_at.is_null()
            & SupportCase::resolved_at.is_null()
            & SupportCase::sla_due_at.lt(laravel::now().timestamp())
    }

    pub fn is_done(status: &str) -> bool {
        matches!(status, "resolved" | "closed")
    }

    /// C-2026-0001, C-2026-0002, ... restarting each (local) year; deleted cases keep their numbers.
    pub async fn next_number() -> laravel::Result<String> {
        let prefix = format!("C-{}-", clock::now().year());
        let last: Option<String> = SupportCase::query()
            .filter(SupportCase::number.starts_with(&prefix))
            .max(SupportCase::number)
            .await?;
        let sequence: u32 = last
            .and_then(|number| number.strip_prefix(&prefix)?.parse().ok())
            .unwrap_or(0);
        Ok(format!("{prefix}{:04}", sequence + 1))
    }

    /// When a case of this priority opened at `opened` must be resolved.
    pub async fn sla_due(priority: &str, opened: Timestamp) -> laravel::Result<Timestamp> {
        let target = match priority {
            "low" => Working::Days(5),
            "high" => Working::Days(1),
            "urgent" => Working::Hours(4),
            _ => Working::Days(3),
        };
        let hours = business_hours();
        if !hours.enabled {
            let span = match target {
                Working::Hours(count) => count.hours(),
                Working::Days(count) => (count * 24).hours(),
            };
            return Ok(opened.checked_add(span)?);
        }
        let holidays: HashSet<Date> = Holiday::query().pluck(Holiday::date).await?.into_iter().collect();
        let local = opened.in_tz(&clock::tz())?.datetime();
        Ok(clock::at(hours.add(local, target, &holidays)))
    }
}

/// The SLA runs from opening: a new priority moves the due time, and one back in the future may be escalated again.
/// Resolving or closing stamps `resolved_at`; reopening clears it.
impl Hooks for SupportCase {
    async fn creating(case: &mut Draft<Self>) -> laravel::Result<()> {
        if case.get(SupportCase::number).is_none() {
            case.set(SupportCase::number, SupportCase::next_number().await?);
        }
        let now = laravel::now().timestamp();
        let opened = case.get(SupportCase::created_at).copied().flatten().unwrap_or(now);
        let priority = case
            .get(SupportCase::priority)
            .cloned()
            .unwrap_or_else(|| "normal".to_owned());
        let due = SupportCase::sla_due(&priority, opened).await?;
        case.set(SupportCase::sla_due_at, due);
        if due > now {
            case.set(SupportCase::escalated_at, None);
        }
        if case
            .get(SupportCase::status)
            .is_some_and(|status| SupportCase::is_done(status))
        {
            let resolved = case.get(SupportCase::resolved_at).copied().flatten().unwrap_or(now);
            case.set(SupportCase::resolved_at, Some(resolved));
        }
        Ok(())
    }

    async fn updating(&mut self, changes: &Changes<Self>) -> laravel::Result<()> {
        let now = laravel::now().timestamp();
        if changes.has(SupportCase::priority) {
            self.sla_due_at = SupportCase::sla_due(&self.priority, self.created_at.unwrap_or(now)).await?;
            if self.sla_due_at > now {
                self.escalated_at = None;
            }
        }
        if changes.has(SupportCase::status) {
            self.resolved_at = SupportCase::is_done(&self.status).then(|| self.resolved_at.unwrap_or(now));
        }
        Ok(())
    }
}

/// An agreement with an account for a period and value. A reminder goes out `notice_days` before `end_date`, and it
/// can be renewed into a new deal.
#[model(hooks)]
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

impl Contract {
    /// PHP `ContractStatus`; `expired` is set by `contracts:remind`, `renewed` by opening a renewal deal.
    pub const STATUSES: [&str; 5] = ["draft", "active", "expired", "cancelled", "renewed"];

    /// Active and inside its notice window (or past its end), as of the business day `today`.
    pub fn due_for_renewal(today: Date) -> Condition {
        let today = today.to_string();
        Contract::deleted_at.is_null()
            & Contract::status.eq("active")
            & Condition::from(db::raw!("date_sub(end_date, interval notice_days day) <= {today}"))
    }
}

/// A new end date or notice period means a new reminder.
impl Hooks for Contract {
    async fn updating(&mut self, changes: &Changes<Self>) -> laravel::Result<()> {
        if changes.has(Contract::end_date) || changes.has(Contract::notice_days) {
            self.reminded_at = None;
        }
        Ok(())
    }
}
