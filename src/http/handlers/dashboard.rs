use laravel::db::{self, Condition, col};
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::ToSpan;
use serde_json::json;

use crate::clock;
use crate::crm::activities;
use crate::models::{Activity, Deal, Lead, Stage, User};

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let visible = user.visible_owner_ids().await?;
    let owned = || match &visible {
        Some(ids) => col("deals.owner_id").is_in(ids.clone()) & col("deals.deleted_at").is_null(),
        None => col("deals.deleted_at").is_null(),
    };
    let open = || owned() & col("deals.closed_at").is_null();

    let month_start = clock::start_of(clock::today().first_of_month());
    let month_end = clock::start_of(clock::today().first_of_month().checked_add(1.month())?);
    let closed = |kind: &str| {
        owned()
            & col("deals.closed_at").ge(month_start)
            & col("deals.closed_at").lt(month_end)
            & col("stages.kind").eq(kind.to_owned())
    };
    let closed_deals = |condition: Condition| {
        db::table("deals")
            .join("stages", col("stages.id").eq(col("deals.stage_id")))
            .filter(condition)
    };

    let won_count = closed_deals(closed("won")).count().await?;
    let lost_count = closed_deals(closed("lost")).count().await?;
    let won_amount = money(closed_deals(closed("won")).sum::<Decimal>("deals.amount").await?);

    let mut by_stage = Vec::new();
    for stage in Stage::query()
        .filter(Stage::kind.eq("open"))
        .order_by(Stage::position.asc())
        .get()
        .await?
    {
        let deals = || db::table("deals").filter(open() & col("deals.stage_id").eq(stage.id));
        by_stage.push(json!({
            "id": stage.id,
            "name": stage.name,
            "count": deals().count().await?,
            "amount": money(deals().sum::<Decimal>("deals.amount").await?),
        }));
    }

    let weighted: Option<Decimal> = db::table("deals")
        .filter(open())
        .value::<Decimal>(db::raw!("coalesce(sum(amount * probability / 100), 0)"))
        .await?;

    let tasks = Activity::query()
        .with(Activity::owner)
        .filter(Activity::needs_attention() & Activity::owner_id.eq(user.id))
        .order_by(Activity::due_at.asc())
        .limit(6)
        .get()
        .await?;

    let today = clock::today();
    let closing_soon = Deal::query()
        .with(Deal::account)
        .filter(Deal::deleted_at.is_null() & Deal::closed_at.is_null())
        .filter(Deal::expected_close_date.ge(today) & Deal::expected_close_date.le(today.checked_add(30.days())?))
        .when_some(visible.clone(), |query, ids| query.filter(Deal::owner_id.is_in(ids)))
        .order_by(Deal::expected_close_date.asc())
        .limit(6)
        .get()
        .await?;

    let new_leads = Lead::query()
        .filter(Lead::deleted_at.is_null() & Lead::created_at.ge(month_start) & Lead::created_at.lt(month_end))
        .when_some(visible.clone(), |query, ids| query.filter(Lead::owner_id.is_in(ids)))
        .count()
        .await?;

    Ok(inertia::render(
        "dashboard",
        props! {
            stats => json!({
                "openAmount": money(db::table("deals").filter(open()).sum::<Decimal>("deals.amount").await?),
                "openCount": db::table("deals").filter(open()).count().await?,
                "weightedAmount": money(weighted),
                "wonAmount": won_amount,
                "wonCount": won_count,
                "winRate": (won_count + lost_count > 0).then(|| (won_count as f64 / (won_count + lost_count) as f64 * 100.0).round()),
                "newLeads": new_leads,
            }),
            byStage => by_stage,
            tasks => activities::present(tasks).await?,
            closingSoon => closing_soon.iter().map(|deal| json!({
                "id": deal.id,
                "name": deal.name,
                "account_id": deal.account_id,
                "amount": deal.amount,
                "probability": deal.probability,
                "expected_close_date": deal.expected_close_date,
                "account": deal.account.try_loaded().and_then(Option::as_ref).map(|account| json!({ "id": account.id, "name": account.name })),
            })).collect::<Vec<_>>(),
        },
    ))
}

/// Amounts as the PHP `(float)` cast sent them.
fn money(amount: Option<Decimal>) -> f64 {
    amount.and_then(|amount| amount.to_string().parse().ok()).unwrap_or(0.0)
}
