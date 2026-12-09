//! The business clock: PHP's `today()`/`now()` ran in APP_TIMEZONE (Asia/Kuala_Lumpur); Laravel for Rust's clock is
//! UTC, so "today" and wall-clock input go through here.

use laravel::time::civil::{Date, DateTime};
use laravel::time::{Timestamp, ZonedDateTime};

use crate::config::crm::crm;

pub fn tz() -> String {
    crm().timezone
}

pub fn now() -> ZonedDateTime {
    laravel::now().in_tz(&tz()).unwrap_or_else(|_| laravel::now())
}

pub fn today() -> Date {
    now().date()
}

/// The instant a local calendar date starts.
pub fn start_of(date: Date) -> Timestamp {
    at(date.to_datetime(laravel::time::civil::Time::midnight()))
}

/// A local wall-clock time as an instant.
pub fn at(datetime: DateTime) -> Timestamp {
    datetime
        .in_tz(&tz())
        .map(|zoned| zoned.timestamp())
        .unwrap_or_else(|_| laravel::now().timestamp())
}

/// The local date of an instant.
pub fn local_date(timestamp: Timestamp) -> Date {
    timestamp
        .in_tz(&tz())
        .or_else(|_| timestamp.in_tz("UTC"))
        .map(|zoned| zoned.date())
        .unwrap_or_default()
}

/// `2026-10-07T09:30` (datetime-local input) or a full RFC 3339 timestamp.
pub fn parse_local(input: &str) -> Option<Timestamp> {
    if let Ok(timestamp) = input.parse::<Timestamp>() {
        return Some(timestamp);
    }
    let input = input.trim().replace(' ', "T");
    let datetime = input.parse::<DateTime>().ok().or_else(|| {
        input
            .parse::<Date>()
            .ok()
            .map(|date| date.to_datetime(laravel::time::civil::Time::midnight()))
    })?;
    Some(at(datetime))
}

/// The local wall-clock form for a datetime-local input: `2026-10-07T09:30`.
pub fn local_input(timestamp: Timestamp) -> String {
    timestamp
        .in_tz(&tz())
        .map(|zoned| zoned.strftime("%Y-%m-%dT%H:%M").to_string())
        .unwrap_or_default()
}
