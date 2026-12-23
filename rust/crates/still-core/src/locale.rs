//! Regional names and date order, from the desktop's language setting.
//!
//! `data/cultures.tsv` was exported from .NET (Unicode CLDR data), so wording matches the C# editions.
//! Each line: name, days, short days, months, short months, months beside a day number, short months
//! beside a day number, AM, PM, numeric date pattern, month first, first weekday (0 = Sunday), year offset.
use chrono::{Datelike, NaiveDate, NaiveDateTime, Timelike, Weekday};

static TABLE: &str = include_str!("../data/cultures.tsv");

#[derive(Clone, Debug, PartialEq)]
pub struct Culture {
    pub name: &'static str,
    /// Sunday first.
    pub days: Vec<&'static str>,
    pub short_days: Vec<&'static str>,
    pub months: Vec<&'static str>,
    short_months: Vec<&'static str>,
    /// Many languages inflect a month after a day number: "2 stycznia", but "styczeń 2026".
    dated_months: Vec<&'static str>,
    dated_short_months: Vec<&'static str>,
    pub am: &'static str,
    pub pm: &'static str,
    numeric: &'static str,
    /// The region writes the month before the day in long dates.
    pub month_first: bool,
    pub first_day: Weekday,
    year_offset: i32,
}

/// Bisects the sorted table by byte position, so only a few lines are ever read.
fn find(name: &str) -> Option<&'static str> {
    let (mut low, mut high) = (0, TABLE.len());
    while low < high {
        let mut middle = (low + high) / 2;
        while !TABLE.is_char_boundary(middle) {
            middle -= 1;
        }
        let start = TABLE[..middle].rfind('\n').map_or(0, |i| i + 1);
        let end = TABLE[start..].find('\n').map_or(TABLE.len(), |i| start + i);
        let line = &TABLE[start..end];
        match line.split('\t').next().unwrap_or("").cmp(name) {
            std::cmp::Ordering::Equal => return Some(line),
            std::cmp::Ordering::Less => low = end + 1,
            std::cmp::Ordering::Greater => high = start,
        }
    }
    None
}

impl Culture {
    /// The desktop's language: LC_ALL, then LC_MESSAGES, then LANG, as the C# editions read it.
    pub fn system() -> Self {
        let value = ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()));
        Self::named(&value.unwrap_or_default())
    }

    /// Accepts "en_AU", "en-AU" or "en_AU.UTF-8". Unknown names read as en_US.
    pub fn named(name: &str) -> Self {
        let wanted = name.split(['.', '@']).next().unwrap_or("").replace('-', "_");
        let line = find(&wanted).or_else(|| find("en_US")).unwrap_or_default();
        let fields: Vec<&'static str> = line.split('\t').collect();
        let list = |i: usize| fields[i].split('|').collect();
        Culture {
            name: fields[0],
            days: list(1), short_days: list(2), months: list(3), short_months: list(4),
            dated_months: list(5), dated_short_months: list(6),
            am: fields[7], pm: fields[8], numeric: fields[9],
            month_first: fields[10] == "1",
            first_day: weekday(fields[11].parse().unwrap_or(0)),
            year_offset: fields[12].parse().unwrap_or(0),
        }
    }

    pub fn day(&self, d: NaiveDate) -> &'static str { self.days[d.weekday().num_days_from_sunday() as usize] }
    pub fn short_day(&self, d: NaiveDate) -> &'static str { self.short_days[d.weekday().num_days_from_sunday() as usize] }
    pub fn month(&self, d: NaiveDate) -> &'static str { self.months[self.parts(d).1 as usize - 1] }
    pub fn short_month(&self, d: NaiveDate) -> &'static str { self.short_months[self.parts(d).1 as usize - 1] }
    pub fn dated_month(&self, d: NaiveDate) -> &'static str { self.dated_months[self.parts(d).1 as usize - 1] }
    pub fn dated_short_month(&self, d: NaiveDate) -> &'static str { self.dated_short_months[self.parts(d).1 as usize - 1] }
    pub fn year(&self, d: NaiveDate) -> String { format!("{:04}", self.parts(d).0) }
    /// Day of the month in the region's own calendar.
    pub fn day_number(&self, d: NaiveDate) -> u32 { self.parts(d).2 }

    /// Year, month and day in the region's calendar.
    fn parts(&self, d: NaiveDate) -> (i32, u32, u32) {
        if matches!(self.name, "fa_IR" | "fa_AF" | "ps_AF" | "uz_AF" | "ckb_IR" | "lrc_IR" | "mzn_IR") { persian(d) } else { (d.year() + self.year_offset, d.month(), d.day()) }
    }
    pub fn ampm(&self, t: NaiveDateTime) -> &'static str { if t.hour() < 12 { self.am } else { self.pm } }
    pub fn is_english(&self) -> bool { self.name.starts_with("en_") }

    /// The regional all-number date, such as 11/12/2026 or 12.11.2026.
    pub fn numeric_date(&self, d: NaiveDate) -> String {
        let (year, month, day) = self.parts(d);
        let mut out = String::new();
        let mut chars = self.numeric.chars().peekable();
        while let Some(c) = chars.next() {
            let mut run = 1;
            while matches!(c, 'd' | 'M' | 'y') && chars.next_if_eq(&c).is_some() {
                run += 1;
            }
            match (c, run) {
                ('d', 1) => out += &day.to_string(),
                ('d', _) => out += &format!("{day:02}"),
                ('M', 1) => out += &month.to_string(),
                ('M', 2) => out += &format!("{month:02}"),
                ('M', _) => out += self.dated_short_month(d),
                ('y', 1 | 2) => out += &format!("{:02}", year % 100),
                ('y', _) => out += &self.year(d),
                ('\'', _) => out.extend(chars.by_ref().take_while(|&q| q != '\'')),
                ('g', _) => out += if self.year_offset > 0 { "พ.ศ." } else if year < 1900 { "AP" } else { "" },
                _ => out.push(c),
            }
        }
        out
    }
}

fn weekday(from_sunday: usize) -> Weekday {
    [Weekday::Sun, Weekday::Mon, Weekday::Tue, Weekday::Wed, Weekday::Thu, Weekday::Fri, Weekday::Sat][from_sunday % 7]
}

/// The Solar Hijri date, used in Iran and Afghanistan (33-year leap cycle, valid for this era).
fn persian(d: NaiveDate) -> (i32, u32, u32) {
    // Days since 1 Farvardin 1399 (20 March 2020); 1399 opens a run of leap years 1399, 1403, 1408, 1412...
    let epoch = NaiveDate::from_ymd_opt(2020, 3, 20).unwrap_or_default();
    let mut days = (d - epoch).num_days();
    let mut year = 1399;
    let length = |y: i32| if matches!(y.rem_euclid(33), 1 | 5 | 9 | 13 | 17 | 22 | 26 | 30) { 366 } else { 365 };
    while days < 0 { year -= 1; days += length(year); }
    while days >= length(year) { days -= length(year); year += 1; }
    let days = days as u32;
    if days < 186 { (year, days / 31 + 1, days % 31 + 1) } else { (year, (days - 186) / 30 + 7, (days - 186) % 30 + 1) }
}
