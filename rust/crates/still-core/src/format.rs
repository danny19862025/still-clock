//! Clock wording. Plain text substitution, never a markup or expression evaluator.
use crate::{Culture, Preferences};
use chrono::{Datelike, Local, NaiveDate, NaiveDateTime, Offset, TimeZone, Timelike};
use std::time::Duration;

pub const TOKENS: [&str; 10] = ["time", "hour", "minute", "second", "ampm", "weekday", "day", "month", "year", "date"];

/// Why a custom text cannot be used, or `None` when it is fine.
pub fn validate(template: &str) -> Option<String> {
    if template.trim().is_empty() {
        return Some("Add some text or a placeholder, such as {time}.".into());
    }
    if template.encode_utf16().count() > 240 {
        return Some("Use at most 240 characters.".into());
    }
    if template.split('\n').count() > 3 {
        return Some("Use at most three lines.".into());
    }
    let mut rest = template;
    while let Some(i) = rest.find(['{', '}']) {
        if rest[i..].starts_with('}') {
            return Some("A closing brace needs an opening brace.".into());
        }
        let Some(len) = rest[i + 1..].find('}') else { return Some("Close each placeholder with }.".into()) };
        let token = &rest[i + 1..i + 1 + len];
        if !TOKENS.contains(&token) {
            return Some(format!("Unknown placeholder {{{token}}}. Try {{time}} or {{weekday}}."));
        }
        rest = &rest[i + len + 2..];
    }
    None
}

pub fn format(template: &str, time: NaiveDateTime, p: &Preferences, c: &Culture) -> Result<String, String> {
    if let Some(error) = validate(template) {
        return Err(error);
    }
    let mut out = String::new();
    let mut rest = template;
    while let Some(i) = rest.find('{') {
        let end = i + rest[i..].find('}').unwrap_or(0);
        out.push_str(&rest[..i]);
        out.push_str(&value(&rest[i + 1..end], time, p, c));
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

fn value(token: &str, t: NaiveDateTime, p: &Preferences, c: &Culture) -> String {
    match token {
        "time" => hour_minute(t, p) + &if p.seconds { format!(":{:02}", t.second()) } else { String::new() },
        "hour" => hour(t, p),
        "minute" => format!("{:02}", t.minute()),
        "second" => format!("{:02}", t.second()),
        "ampm" if !p.hour24 => c.ampm(t).to_string(),
        "weekday" => c.day(t.date()).to_string(),
        "day" => format!("{:02}", c.day_number(t.date())),
        "month" => c.month(t.date()).to_string(),
        "year" => c.year(t.date()),
        "date" => long_date(t.date(), c),
        _ => String::new(),
    }
}

/// Two-digit hour in the chosen 12 or 24-hour style.
pub fn hour(t: NaiveDateTime, p: &Preferences) -> String {
    format!("{:02}", if p.hour24 { t.hour() } else { t.hour12().1 })
}

pub fn hour_minute(t: NaiveDateTime, p: &Preferences) -> String {
    format!("{}:{:02}", hour(t, p), t.minute())
}

/// "12 November 2026"
pub fn long_date(d: NaiveDate, c: &Culture) -> String {
    format!("{} {} {}", c.day_number(d), c.dated_month(d), c.year(d))
}

pub fn needs_seconds(p: &Preferences) -> bool {
    p.seconds_indicator != "None"
        || p.blink_separator
        || if p.advanced { p.template.contains("{second}") || (p.template.contains("{time}") && p.seconds) } else { p.seconds }
}

/// Weekday and date parts of the preset date line; either may be empty.
pub fn date_parts(d: NaiveDate, p: &Preferences, c: &Culture) -> (String, String) {
    let weekday = match p.weekday_style.as_str() {
        _ if !p.weekday => "",
        "Line" => "",
        "Short" => c.short_day(d),
        _ => c.day(d),
    };
    let date = match p.date_style.as_str() {
        _ if !p.date => String::new(),
        "Short" => format!("{} {}", c.day_number(d), c.dated_short_month(d)),
        "ISO" => d.format("%Y-%m-%d").to_string(),
        "Numeric" => c.numeric_date(d),
        _ => long_date(d, c),
    };
    if p.uppercase { (weekday.to_uppercase(), date.to_uppercase()) } else { (weekday.to_string(), date) }
}

/// Single-line time such as "8:30 PM" or "20:30:05".
pub fn compact_time(t: NaiveDateTime, p: &Preferences, c: &Culture) -> String {
    let mut text = if p.hour24 { hour_minute(t, p) } else { format!("{}:{:02}", t.hour12().1, t.minute()) };
    if p.seconds {
        text += &format!(":{:02}", t.second());
    }
    if !p.hour24 && p.am_pm {
        text += " ";
        text += &c.ampm(t).to_uppercase();
    }
    text
}

/// Hour and minute lines for the stacked Arc layout.
pub fn stacked_time(t: NaiveDateTime, p: &Preferences, c: &Culture) -> (String, String) {
    let mut h = hour(t, p);
    if !p.hour24 && p.am_pm {
        h += " ";
        h += &c.ampm(t).to_uppercase();
    }
    let seconds = if p.seconds { format!(":{:02}", t.second()) } else { String::new() };
    (h, format!("{:02}{seconds}", t.minute()))
}

/// "September 28, 2026" where the region writes the month first; "28 September 2026" elsewhere.
pub fn full_date(d: NaiveDate, c: &Culture) -> String {
    if c.month_first { format!("{} {}, {}", c.dated_month(d), c.day_number(d), c.year(d)) } else { long_date(d, c) }
}

/// "27th February 2026" in English; "27 Februar 2026" in other languages.
pub fn ordinal_date(d: NaiveDate, c: &Culture) -> String {
    if !c.is_english() {
        return long_date(d, c);
    }
    let suffix = match (d.day() % 100, d.day() % 10) {
        (11..=13, _) => "th",
        (_, 1) => "st",
        (_, 2) => "nd",
        (_, 3) => "rd",
        _ => "th",
    };
    format!("{}{suffix} {} {}", d.day(), c.month(d), c.year(d))
}

/// A compact UTC offset such as "UTC+11:00".
pub fn zone_tag(t: NaiveDateTime) -> String {
    let seconds = Local.offset_from_local_datetime(&t).earliest().map_or(0, |o| o.fix().local_minus_utc());
    let minutes = seconds.abs() / 60;
    format!("UTC{}{:02}:{:02}", if seconds < 0 { '−' } else { '+' }, minutes / 60, minutes % 60)
}

/// Time until the display next changes, landing 15 ms after the boundary.
pub fn next_update(now: NaiveDateTime, p: &Preferences) -> Duration {
    let unit: u64 = if needs_seconds(p) { 1_000_000_000 } else { 60_000_000_000 };
    let since_midnight = now.num_seconds_from_midnight() as u64 * 1_000_000_000 + now.nanosecond() as u64;
    Duration::from_nanos(unit - since_midnight % unit + 15_000_000)
}
