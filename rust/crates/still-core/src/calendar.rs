//! Dates shown by the optional calendar.
use crate::{Culture, Preferences};
use chrono::{Datelike, Days, NaiveDate, Weekday};

pub fn first_day(p: &Preferences, c: &Culture) -> Weekday {
    match p.week_start.as_str() {
        "Monday" => Weekday::Mon,
        "Sunday" => Weekday::Sun,
        "Saturday" => Weekday::Sat,
        _ => c.first_day,
    }
}

fn run(start: NaiveDate, count: u64) -> Vec<NaiveDate> {
    (0..count).filter_map(|i| start.checked_add_days(Days::new(i))).collect()
}

fn start_of_week(day: NaiveDate, first: Weekday) -> NaiveDate {
    day.week(first).first_day()
}

/// Six full weeks (42 days) covering the month, so the calendar never changes height.
pub fn month_grid(today: NaiveDate, first: Weekday) -> Vec<NaiveDate> {
    run(start_of_week(today.with_day(1).unwrap_or(today), first), 42)
}

pub fn week(today: NaiveDate, first: Weekday) -> Vec<NaiveDate> {
    run(start_of_week(today, first), 7)
}

pub fn month_days(today: NaiveDate) -> Vec<NaiveDate> {
    (1..=31).filter_map(|d| today.with_day(d)).collect()
}

pub fn week_number(day: NaiveDate) -> u32 {
    day.iso_week().week()
}

/// The first letters of a day name ("Mon" to "Mo").
pub fn initial(name: &str, letters: usize) -> String {
    name.trim_end_matches('.').chars().take(letters).collect()
}

/// Two-letter weekday names starting on `first`.
pub fn day_initials(first: Weekday, c: &Culture) -> Vec<String> {
    let start = first.num_days_from_sunday() as usize;
    (0..7).map(|i| initial(c.short_days[(start + i) % 7], 2)).collect()
}

pub fn is_weekend(day: NaiveDate) -> bool {
    matches!(day.weekday(), Weekday::Sat | Weekday::Sun)
}
