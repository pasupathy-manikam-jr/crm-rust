mod escalate_cases;
mod inspire;
mod remind_contract_renewals;
mod sync_mailboxes;

use laravel::schedule::{self, Schedule};

use crate::clock;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule
        .command("cases:escalate")
        .every_fifteen_minutes()
        .without_overlapping();
    // 07:10 in the business time zone (the scheduler runs in UTC).
    schedule
        .command("contracts:remind")
        .hourly_at(10)
        .when(async || clock::now().hour() == 7);
    schedule.command("mail:sync").every_five_minutes().without_overlapping();
}
