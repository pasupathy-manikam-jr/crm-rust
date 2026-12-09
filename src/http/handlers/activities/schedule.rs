//! Moving an activity to another day from the calendar, keeping its time (9:00 if it had none).

use laravel::model::update;
use laravel::prelude::*;
use laravel::time::civil::{Date, Time};

use crate::clock;
use crate::crm;
use crate::i18n::tr;
use crate::models::{Activity, User};

const DEFAULT_HOUR: i8 = 9;

#[laravel::input]
#[validate(authenticated)]
pub struct Reschedule {
    #[validate(required, date_format("%Y-%m-%d"))]
    pub date: String,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut activity: Activity,
    Valid(input): Valid<Reschedule>,
) -> laravel::Result<Redirect> {
    crm::ensure_visible(&user, activity.owner_id, activity.deleted_at).await?;
    let date: Date = input.date.parse()?;
    let time = match activity.due_at {
        Some(due) => due.in_tz(&clock::tz())?.time(),
        None => Time::new(DEFAULT_HOUR, 0, 0, 0)?,
    };
    update!(activity {
        due_at: clock::at(date.to_datetime(time))
    })
    .await?;

    let day = date.strftime("%-d %b").to_string();
    crm::toast(
        "success",
        tr(
            ":subject moved to :date.",
            &[("subject", &activity.subject), ("date", &day)],
        ),
    )?;

    Ok(Redirect::back())
}
