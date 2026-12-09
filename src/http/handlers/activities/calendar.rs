//! A month of scheduled activities in whole weeks, Monday first. The owner filter works as on My tasks.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::Date;

use super::own_or;
use crate::clock;
use crate::crm::activities;
use crate::crm::list::{ListQuery, visible};
use crate::crm::options::{self, ACTIVITY_TYPES, choices};
use crate::models::{Activity, User};

pub async fn index(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Page> {
    let query = ListQuery::from_request(&request).with_default("owner", user.id.to_string());
    let month = month(query.get("month")).unwrap_or_else(|| clock::today().first_of_month());
    let first = month.first_of_month();
    let last = month.last_of_month();
    let from = first.checked_sub(i64::from(first.weekday().to_monday_zero_offset()).days())?;
    let to = last.checked_add(i64::from(6 - last.weekday().to_monday_zero_offset()).days())?;
    let until = to.tomorrow()?;

    let found = visible(Activity::query(), &user)
        .await?
        .with(Activity::owner)
        .filter(Activity::due_at.ge(clock::start_of(from)) & Activity::due_at.lt(clock::start_of(until)))
        .when_some(query.owner_id(), |builder, owner| {
            builder.filter(Activity::owner_id.eq(owner))
        })
        .order_by(Activity::due_at)
        .get()
        .await?;

    Ok(inertia::render(
        "activities/calendar",
        props! {
            month => month.strftime("%Y-%m").to_string(),
            activities => activities::present(found).await?,
            filters => serde_json::json!({ "owner": own_or(query.get("owner"), &user) }),
            owners => options::owners(&user).await?,
            types => choices(&ACTIVITY_TYPES),
        },
    ))
}

/// The first day of a `YYYY-MM` month, or `None` for anything else.
fn month(requested: &str) -> Option<Date> {
    let (year, month) = requested.split_once('-')?;
    if year.len() != 4 || month.len() != 2 {
        return None;
    }
    Date::new(year.parse().ok()?, month.parse().ok()?, 1).ok()
}

#[cfg(test)]
mod tests {
    use super::month;

    #[test]
    fn only_well_formed_months_are_read() {
        assert_eq!(
            month("2026-02").map(|date| date.to_string()),
            Some("2026-02-01".to_owned())
        );
        for bad in ["2026-13", "2026-2", "26-02", "2026-02-01", ""] {
            assert_eq!(month(bad), None, "{bad}");
        }
    }
}
