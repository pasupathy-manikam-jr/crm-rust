use std::collections::HashSet;

use laravel::config::Section;
use laravel::time::ToSpan;
use laravel::time::civil::{Date, DateTime, Time};

/// The working week case SLAs count (PHP `config('app.business_hours')`).
#[derive(Debug, Clone, Section)]
pub struct BusinessHours {
    #[env("CRM_SLA_BUSINESS_HOURS", default = true)]
    pub enabled: bool,
    /// ISO weekdays, 1 = Monday.
    #[env("CRM_WORK_DAYS", default = "1,2,3,4,5")]
    pub days: String,
    #[env("CRM_WORK_START", default = "09:00")]
    pub start: String,
    #[env("CRM_WORK_END", default = "18:00")]
    pub end: String,
}

/// An amount of working time (PHP `BusinessHours::add`'s `$amount, $unit`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Working {
    Hours(i64),
    /// One day's working hours each.
    Days(i64),
}

impl BusinessHours {
    pub fn work_days(&self) -> Vec<u8> {
        self.days.split(',').filter_map(|day| day.trim().parse().ok()).collect()
    }

    /// The local wall-clock time `amount` of working time after `from`, skipping days off and `holidays`. Only for
    /// enabled business hours: otherwise every hour counts, which the caller adds to the instant.
    pub fn add(&self, from: DateTime, amount: Working, holidays: &HashSet<Date>) -> DateTime {
        let (Ok(open), Ok(close)) = (self.start.parse::<Time>(), self.end.parse::<Time>()) else {
            return from;
        };
        let days = self.work_days();
        let day_minutes = open.duration_until(close).as_mins();
        let mut remaining = match amount {
            Working::Hours(hours) => hours * 60,
            Working::Days(count) => count * day_minutes,
        };
        let mut at = from;

        // ponytail: walks day by day; fine for SLAs of days or weeks, not for years.
        for _ in 0..3660 {
            let (start, end) = (at.date().to_datetime(open), at.date().to_datetime(close));
            let weekday = u8::try_from(at.date().weekday().to_monday_one_offset()).unwrap_or_default();
            if days.contains(&weekday) && !holidays.contains(&at.date()) && at < end {
                at = at.max(start);
                let available = at.duration_until(end).as_mins();
                if remaining <= available {
                    return at.checked_add(remaining.minutes()).unwrap_or(at);
                }
                remaining -= available;
            }
            let Ok(next) = at.date().tomorrow() else {
                return at;
            };
            at = next.to_datetime(open);
        }
        at
    }
}

pub fn business_hours() -> BusinessHours {
    laravel::config().section::<BusinessHours>().clone()
}
