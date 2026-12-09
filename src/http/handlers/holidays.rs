//! PHP `HolidayController` (`can:manage-users`): days off the case SLA clock skips.

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::{Rule, Rules, ValidatesRequest};
use serde_json::{Value, json};

use crate::config::business_hours::business_hours;
use crate::crm;
use crate::i18n::{t, tr};
use crate::models::Holiday;

#[laravel::input]
pub struct HolidayForm {
    #[validate(required)]
    date: Date,
    #[validate(required, max_length(255))]
    name: String,
}

impl ValidatesRequest for HolidayForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let editing: Option<u64> = request.route("holiday").and_then(|id| id.parse().ok());
        Ok(rules.field(
            "date",
            [Rule::unique(Holiday::date)
                .ignore(editing)
                .message(t("That day is already a holiday."))],
        ))
    }
}

pub async fn index() -> laravel::Result<Page> {
    let holidays: Vec<Value> = Holiday::query()
        .order_by(Holiday::date.desc())
        .get()
        .await?
        .iter()
        .map(|holiday| json!({ "id": holiday.id, "date": holiday.date, "name": holiday.name }))
        .collect();
    let hours = business_hours();
    let days = hours.work_days();

    Ok(inertia::render(
        "holidays/index",
        props! {
            holidays => holidays,
            businessHours => json!({
                "enabled": hours.enabled,
                "days": days,
                "start": hours.start,
                "end": hours.end,
            }),
        },
    ))
}

pub async fn store(Valid(input): Valid<HolidayForm>) -> laravel::Result<Redirect> {
    let holiday = create!(Holiday {
        date: input.date,
        name: input.name
    })
    .await?;
    crm::toast("success", tr(":name added.", &[("name", &holiday.name)]))?;

    Ok(Redirect::back())
}

pub async fn update(mut holiday: Holiday, Valid(input): Valid<HolidayForm>) -> laravel::Result<Redirect> {
    update!(holiday {
        date: input.date,
        name: input.name
    })
    .await?;
    crm::toast("success", tr(":name updated.", &[("name", &holiday.name)]))?;

    Ok(Redirect::back())
}

pub async fn destroy(holiday: Holiday) -> laravel::Result<Redirect> {
    let name = holiday.name.clone();
    holiday.delete().await?;
    crm::toast("success", tr(":name deleted.", &[("name", &name)]))?;

    Ok(Redirect::back())
}
