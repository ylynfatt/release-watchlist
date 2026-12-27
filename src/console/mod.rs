pub mod releases;
mod user_create;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule
        .call(releases::notify_new_releases)
        .name("notify-new-releases")
        .every_fifteen_minutes()
        .without_overlapping();
}
