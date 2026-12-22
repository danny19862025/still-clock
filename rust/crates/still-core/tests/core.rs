//! The C# core tests (tests/Still.Tests), ported with the same expected values.
use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, Weekday};
use still_core::{calendar, format, palette, placement, prefs::*, update, weather, Culture, DisplayArea, Preferences, SavedPosition, SettingsStore, UiPalette};

fn day(y: i32, m: u32, d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, d).unwrap() }
fn at(y: i32, mo: u32, d: u32, h: u32, m: u32, s: u32) -> NaiveDateTime { day(y, mo, d).and_hms_opt(h, m, s).unwrap() }
fn midnight() -> NaiveDateTime { at(2026, 11, 12, 0, 4, 9) }
fn en() -> Culture { Culture::named("en-AU") }
fn de() -> Culture { Culture::named("de-DE") }
fn p() -> Preferences { Preferences::default() }
fn with(f: impl FnOnce(&mut Preferences)) -> Preferences { let mut p = p(); f(&mut p); p }
fn normal(f: impl FnOnce(&mut Preferences)) -> Preferences { let mut p = with(f); p.normalize(); p }
fn fmt(t: &str, time: NaiveDateTime, p: &Preferences) -> String { format::format(t, time, p, &en()).unwrap() }

#[test] fn times_in_both_styles() {
    assert_eq!(fmt("{time}", midnight(), &p()), "00:04");
    let twelve = with(|p| p.hour24 = false);
    assert_eq!(fmt("{time} {ampm}", midnight(), &twelve), "12:04 am");
    assert_eq!(fmt("{time} {ampm}", midnight() + Duration::hours(12), &twelve), "12:04 pm");
}
#[test] fn seconds_and_date_rollover() {
    let s = with(|p| p.seconds = true);
    assert_eq!(fmt("{time}", at(2026, 12, 31, 23, 59, 59), &s), "23:59:59");
    assert_eq!(fmt("{day} {month} {year}", at(2027, 1, 1, 0, 0, 0), &s), "01 January 2027");
}
#[test] fn all_tokens_and_regional_names() {
    assert_eq!(fmt("{weekday} · {date} · {hour}:{minute}:{second} · {ampm}", midnight(), &p()), "Thursday · 12 November 2026 · 00:04:09 · ");
    assert_eq!(format::format("{weekday}", midnight(), &p(), &de()).unwrap(), "Donnerstag");
}
#[test] fn bad_templates_are_rejected() {
    let long = "x".repeat(241);
    for bad in ["", "{Time}", "{time", "time}", "{{time}}", "{random|a|b}", "a\nb\nc\nd", &long] { assert!(format::validate(bad).is_some(), "{bad}"); }
}
#[test] fn markup_stays_literal() { assert_eq!(fmt("<script>alert(1)</script> {time}", midnight(), &p()), "<script>alert(1)</script> 00:04"); }
#[test] fn update_scheduling() {
    let ms = |t, p: &Preferences| format::next_update(t, p).as_millis();
    assert_eq!(ms(midnight(), &p()), 51015);
    let mut s = with(|p| { p.advanced = true; p.template = "{second}".into() });
    assert!(format::needs_seconds(&s)); assert_eq!(ms(midnight(), &s), 1015);
    s.template = "{date}".into(); s.seconds = true; assert!(!format::needs_seconds(&s));
    assert_eq!(ms(midnight() - Duration::milliseconds(250), &with(|p| p.seconds = true)), 265);
    assert!(format::needs_seconds(&with(|p| p.seconds_indicator = "Bar".into())));
    assert!(format::needs_seconds(&with(|p| p.blink_separator = true)));
    assert_eq!(ms(midnight(), &with(|p| p.seconds_indicator = "Dots".into())), 1015);
}

fn primary() -> DisplayArea { DisplayArea { name: "primary".into(), x: 0., y: 0., width: 1920., height: 1040., scale: 1., primary: true } }
fn left() -> DisplayArea { DisplayArea { name: "left".into(), x: -2560., y: -200., width: 2560., height: 1400., scale: 1.5, primary: false } }
fn saved(d: &str, x: f64, y: f64) -> SavedPosition { SavedPosition { display: d.into(), offset_x: x, offset_y: y } }
#[test] fn placement_across_displays() {
    let r = |s: Option<&SavedPosition>, d: &[DisplayArea], w, h| placement::restore(s, d, w, h).unwrap();
    assert_eq!(r(None, &[left(), primary()], 400., 200.), (64., 64.));
    let c = placement::capture(&left(), -2400., -80.);
    assert_eq!(r(Some(&c), &[primary(), left()], 400., 200.), (-2400., -80.));
    assert_eq!(r(Some(&saved("removed", 99999., 99999.)), &[primary()], 400., 200.), (1520., 840.));
    assert_eq!(r(Some(&saved("primary", 800., 800.)), &[primary()], 4000., 3000.), (0., 0.));
    assert_eq!(r(Some(&saved("primary", 50., 60.)), &[DisplayArea { scale: 2., ..primary() }], 400., 200.), (100., 120.));
    assert_eq!(r(Some(&saved("primary", f64::NAN, f64::INFINITY)), &[primary()], 400., 200.), (64., 64.));
    assert_eq!(placement::restore(None, &[], 1., 1.), None);
    assert_eq!(placement::containing(&[primary(), left()], -300., 10., 400., 100.).unwrap().name, "left");
}

struct Dir(std::path::PathBuf);
impl Dir { fn new(n: &str) -> Self { let d = std::env::temp_dir().join(format!("still-core-{n}-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); Dir(d) }
    fn load(&self, json: &str) -> (Preferences, SettingsStore) { let mut s = SettingsStore::new(&self.0); std::fs::write(s.path(), json).unwrap(); let p = s.load(); (p, s) } }
impl Drop for Dir { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

#[test] fn missing_settings_use_safe_defaults() {
    let d = SettingsStore::new(std::env::temp_dir().join("still-does-not-exist")).load();
    assert!(!d.locked && !d.click_through && !d.launch_at_login && !d.topmost && !d.glow); assert_eq!(d.preset, "Flip");
}
#[test] fn older_files_keep_their_look() {
    let (l, _) = Dir::new("older").load(r##"{"Version":1,"Preset":"Glass","Background":"Card","TextColor":"#FF8080","GradientText":true}"##);
    assert_eq!((l.preset.as_str(), l.text_color.as_str(), l.frame.as_str(), l.seconds_indicator.as_str(), l.opacity, l.layout.as_str()), ("Glass", "#FF8080", "None", "None", 1., "Classic"));
    assert!(!l.glow && !l.scanlines && !l.blink_separator);
}
#[test] fn settings_round_trip() {
    let dir = Dir::new("round"); let mut store = SettingsStore::new(&dir.0);
    let source = with(|p| { p.font = "Consolas".into(); p.scale = 1.3; p.background = "Card".into(); p.position = Some(saved("left", 54., 72.)); p.locked = true; p.click_through = true; p.advanced = true; p.template = "{time}\n{weekday}".into() });
    assert!(store.save(&source)); assert_eq!(store.load(), source); assert!(!dir.0.join("settings.json.tmp").exists());
}
#[test] fn damaged_settings_are_kept_and_defaults_recover() {
    let dir = Dir::new("damaged"); let (l, s) = dir.load("{ broken");
    assert_eq!(l.preset, "Flip"); assert!(s.notice.is_some());
    assert_eq!(std::fs::read_to_string(dir.0.join("settings.json.damaged")).unwrap(), "{ broken");
}
#[test] fn null_and_invalid_fields_normalize() {
    let dir = Dir::new("null");
    let (l, _) = dir.load(r#"{"Font":null,"TextColor":null,"Template":null,"Scale":-5,"FontSize":99999,"Preset":"nope","ClickThrough":true}"#);
    assert_eq!((l.scale, l.font_size, l.preset.as_str(), l.font.as_str()), (0.5, 160., "Minimal", "Segoe UI Variable Display"));
    assert!(is_color(&l.text_color) && !l.click_through && format::validate(&l.template).is_none());
    let (l, _) = dir.load(&format!(r#"{{"Frame":"Laser","SecondsIndicator":null,"FontWeight":"Heavy","SurfaceColor":"red","Opacity":0,"GlowStrength":9,"CornerRadius":-1,"DateStyle":"x","WeekdayStyle":null,"Caption":"{}"}}"#, "x".repeat(90)));
    assert_eq!((l.frame.as_str(), l.seconds_indicator.as_str(), l.font_weight.as_str(), l.date_style.as_str(), l.weekday_style.as_str()), ("None", "None", "Light", "Long", "Full"));
    assert_eq!((l.opacity, l.glow_strength, l.corner_radius, l.caption.len()), (0.2, 1., 0., 40)); assert!(is_color(&l.surface_color));
}
#[test] fn save_failure_is_not_fatal() {
    let dir = Dir::new("blocked"); let file = dir.0.join("file"); std::fs::write(&file, "x").unwrap();
    let mut s = SettingsStore::new(&file); assert!(!s.save(&p())); assert!(s.notice.is_some());
}
/// Every reference look was written by the C# app itself.
#[test] fn csharp_settings_load_unchanged() {
    let json = include_str!("csharp-settings.json"); let theirs: serde_json::Value = serde_json::from_str(json).unwrap();
    let (l, s) = Dir::new("csharp").load(json); assert!(s.notice.is_none());
    let ours = serde_json::to_value(&l).unwrap();
    for (k, v) in theirs.as_object().unwrap() { match (v.as_f64(), ours[k].as_f64()) { (Some(a), Some(b)) => assert_eq!(a, b, "{k}"), _ => assert_eq!(v, &ours[k], "{k}") } }
    assert_eq!(ours.as_object().unwrap().len(), theirs.as_object().unwrap().len());
}
#[test] fn presets_are_stable_and_keep_desktop_choices() {
    for name in PRESETS {
        let mut a = with(|p| { p.locked = true; p.topmost = true; p.show_calendar = true; p.calendar_style = "Week".into(); p.hour24 = false }); a.apply_preset(name);
        let before = a.clone(); a.normalize(); assert_eq!(a, before, "{name}");
        assert!(a.locked && a.topmost && a.show_calendar && !a.hour24 && a.calendar_style == "Week"); assert_eq!(&a.preset, name);
    }
    for (n, bg, o) in [("Minimal", "Transparent", 0.64), ("Typography", "Solid", 1.), ("Glass", "Card", 0.64)] { let x = Preferences::preset(n); assert_eq!((x.background.as_str(), x.background_opacity), (bg, o)); }
    for (n, l) in [("Poster", "Poster"), ("Neon", "Classic"), ("Signature", "Script"), ("Midnight", "Overlay"), ("Arc", "Arc"), ("Split", "Split"), ("Spaced", "Spaced"), ("Flip", "Flip"), ("Flip Light", "Flip")] { assert_eq!(Preferences::preset(n).layout, l); }
    let mut s = Preferences::preset("Split"); assert!(s.seconds && s.date && !s.weekday); assert_eq!(s.accent_color, "#F0645A"); s.apply_preset("Neon"); assert_eq!(s.layout, "Classic"); assert!(s.weekday);
    let sp = Preferences::preset("Spaced"); assert_eq!((sp.font.as_str(), sp.detail_font.as_str(), sp.seconds), ("Anurati", "Quicksand", true));
    assert_ne!(Preferences::preset("Flip").surface_color, Preferences::preset("Flip Light").surface_color);
}
#[test] fn odd_values_normalize() {
    assert_eq!(normal(|p| p.layout = "Spiral".into()).layout, "Classic");
    let s = normal(|p| { p.condense = 9.; p.script_font.clear() }); assert_eq!((s.condense, s.script_font.as_str()), (1., "Segoe Script"));
    assert_eq!(normal(|p| p.condense = f64::NAN).condense, 0.6);
    let c = normal(|p| { p.calendar_style = "Year".into(); p.calendar_placement = "Above".into(); p.week_start = "Friday".into() }); assert_eq!((c.calendar_style.as_str(), c.calendar_placement.as_str(), c.week_start.as_str()), ("Month", "Below", "Regional"));
    assert_eq!(normal(|p| p.detail_font = "x".repeat(200)).detail_font, ""); assert_eq!(normal(|p| p.detail_font = "  Quicksand ".into()).detail_font, "Quicksand");
    let w = normal(|p| { p.weather_latitude = 200.; p.weather_place.clear(); p.weather_placement = "Above".into() }); assert_eq!((w.weather_latitude, w.weather_placement.as_str()), (-33.8688, "Below")); assert!(!w.weather_place.is_empty());
    assert_eq!(normal(|p| p.ui_theme = "Neon".into()).ui_theme, "Dark");
}
#[test] fn date_wording() {
    for (d, s) in [(day(2026, 2, 27), "27th February 2026"), (day(2026, 3, 1), "1st March 2026"), (day(2026, 3, 2), "2nd March 2026"), (day(2026, 3, 3), "3rd March 2026"), (day(2026, 3, 11), "11th March 2026"), (day(2026, 3, 22), "22nd March 2026")] { assert_eq!(format::ordinal_date(d, &en()), s); }
    assert_eq!(format::ordinal_date(day(2026, 2, 27), &de()), "27 Februar 2026");
    let us = Culture::named("en_US.UTF-8"); let d = day(2026, 9, 28);
    assert_eq!(format::full_date(d, &us), "September 28, 2026"); assert_eq!(format::full_date(d, &en()), "28 September 2026"); assert_eq!(format::full_date(d, &de()), "28 September 2026");
    let mut x = with(|p| { p.weekday_style = "Short".into(); p.date_style = "ISO".into() }); let t = midnight().date();
    let parts = |x: &Preferences, c: &Culture| { let (a, b) = format::date_parts(t, x, c); format!("{a}|{b}") };
    assert_eq!(parts(&x, &en()), "THU|2026-11-12"); x.uppercase = false; x.date_style = "Short".into(); assert_eq!(parts(&x, &en()), "Thu|12 Nov");
    x.weekday_style = "Line".into(); x.date_style = "Long".into(); assert_eq!(parts(&x, &en()), "|12 November 2026");
    x.date_style = "Numeric".into(); assert_eq!(parts(&x, &us), "|11/12/2026"); assert_eq!(parts(&x, &de()), "|12.11.2026");
    x.weekday = false; x.date = false; assert_eq!(parts(&x, &en()), "|");
}
#[test] fn compact_and_stacked_times() {
    let t = at(2026, 11, 19, 20, 30, 45); let mut o = with(|p| { p.hour24 = false; p.seconds = true }); let c = en();
    let st = |o: &Preferences| { let (a, b) = format::stacked_time(t, o, &c); format!("{a}|{b}") };
    assert_eq!(format::compact_time(t, &o, &c), "8:30:45 PM"); assert_eq!(st(&o), "08 PM|30:45");
    o.hour24 = true; assert_eq!(format::compact_time(t, &o, &c), "20:30:45"); assert_eq!(st(&o), "20|30:45"); o.seconds = false; assert_eq!(st(&o), "20|30");
    o.hour24 = false; assert_eq!(format::compact_time(t, &o, &c), "8:30 PM"); o.am_pm = false; assert_eq!(format::compact_time(t, &o, &c), "8:30"); assert_eq!(st(&o), "08|30");
}
#[test] fn typed_colours() {
    for (a, b) in [("#ff2bd6", "#FF2BD6"), ("  FF2BD6 ", "#FF2BD6"), ("#f2d", "#FF22DD"), ("00e5ff", "#00E5FF")] { assert_eq!(parse_hex_color(a).unwrap(), b); }
    for bad in ["", "#", "#12345", "#1234567", "#GG0000", "red", "#12 34 56", "é1"] { assert_eq!(parse_hex_color(bad), None, "{bad}"); }
}
#[test] fn calendar_dates() {
    let d = day(2026, 11, 18); let g = calendar::month_grid(d, Weekday::Mon);
    assert_eq!((g.len(), g[0], g[0].weekday()), (42, day(2026, 10, 26), Weekday::Mon)); assert!(g.contains(&day(2026, 11, 1)) && g.contains(&day(2026, 11, 30)));
    assert_eq!(calendar::month_grid(d, Weekday::Sun)[0], day(2026, 11, 1));
    let w = calendar::week(d, Weekday::Mon); assert_eq!((w[0], w[6]), (day(2026, 11, 16), day(2026, 11, 22))); assert_eq!(calendar::week(d, Weekday::Sat)[0], day(2026, 11, 14));
    assert_eq!((calendar::month_days(d).len(), calendar::month_days(day(2028, 2, 3)).len()), (30, 29));
    assert_eq!((calendar::week_number(d), calendar::week_number(day(2026, 12, 31))), (47, 53));
    let i = calendar::day_initials(Weekday::Mon, &en()); assert_eq!((i[0].as_str(), i[6].as_str()), ("Mo", "Su")); assert_eq!(calendar::day_initials(Weekday::Mon, &de())[1], "Di");
    assert_eq!(calendar::first_day(&with(|p| p.week_start = "Sunday".into()), &en()), Weekday::Sun);
    for (n, f) in [("en_US", Weekday::Sun), ("de_DE", Weekday::Mon), ("fr_FR", Weekday::Mon), ("en_GB", Weekday::Mon), ("en_AU", Weekday::Mon)] { assert_eq!(calendar::first_day(&p(), &Culture::named(n)), f, "{n}"); }
}
#[test] fn themes_share_looks_only() {
    let mut s = Preferences::preset("HUD"); s.accent_color = "#FF2BD6".into(); s.caption = "BRIDGE".into(); s.position = Some(saved("left", 1., 2.)); s.locked = true; s.topmost = true; s.ui_theme = "Light".into();
    s.show_weather = true; s.weather_place = "Hobart, Tasmania, Australia".into(); s.weather_latitude = -42.88;
    let theme = s.export_theme(); for private in ["left", "Hobart", "-42.88"] { assert!(!theme.contains(private)); }
    let mut t = with(|p| { p.position = Some(saved("primary", 9., 9.)); p.weather_place = "Perth".into(); p.weather_latitude = -31.95 }); t.import_theme(&theme).unwrap();
    assert_eq!((t.preset.as_str(), t.accent_color.as_str(), t.caption.as_str(), t.frame.as_str(), t.ui_theme.as_str()), ("HUD", "#FF2BD6", "BRIDGE", "Brackets", "Dark"));
    assert_eq!(t.position, Some(saved("primary", 9., 9.))); assert!(!t.locked && !t.topmost && !t.show_weather); assert_eq!((t.weather_place.as_str(), t.weather_latitude), ("Perth", -31.95));
}
#[test] fn malformed_themes_change_nothing() {
    let mut t = p(); let big = format!("still-theme:{}", " ".repeat(17000));
    for bad in ["", "hello", "still-theme:{oops", "still-theme:null", &big] { assert!(t.import_theme(bad).is_err()); } assert_eq!(t, p());
    t.import_theme(r#"still-theme:{"Frame":"Laser","Preset":"Holo"}"#).unwrap(); assert_eq!((t.preset.as_str(), t.frame.as_str()), ("Holo", "None"));
}
#[test] fn window_palettes() { let l = |m, s| UiPalette::resolve(m, s).is_light; assert!(!l("Dark", true) && l("Light", false) && l("System", true) && !l("System", false)); assert_eq!(palette::STAGE, "#4A4E51"); }
#[test] fn release_checks() {
    assert_eq!(update::parse_version("v2.10.0"), Some((2, 10, 0))); assert_eq!(update::parse_version("3.1"), Some((3, 1, 0)));
    for bad in ["", "latest", "v2.4.0-rc1", "v2", "v1.2.3.4", "v-1.0.0", "v1.+2"] { assert_eq!(update::parse_version(bad), None); }
    let r = update::parse_latest(r#"{"tag_name":"v2.10.0","draft":false,"prerelease":false,"html_url":"https://evil.example/x"}"#).unwrap();
    assert_eq!(r.page_url, still_core::links::RELEASES); assert!(update::summary(&r, (2, 9, 0)).contains("2.10.0 is available")); assert!(update::summary(&r, (2, 10, 0)).contains("up to date"));
    for bad in [r#"{"tag_name":"v3.0.0","prerelease":true}"#, r#"{"message":"rate limit"}"#, "[]", "<html>"] { assert!(update::parse_latest(bad).is_err()); }
}

fn forecast(time: &str, code: i32, is_day: i32) -> String {
    let list = |f: &dyn Fn(i32) -> String| (0..48).map(f).collect::<Vec<_>>().join(",");
    let temps = list(&|h| (20. - ((14 - h % 24).abs() as f64) * 0.5 + if h == 27 { -4. } else { 0. }).to_string());
    let codes = list(&|h| if (22..=24).contains(&h) { "61" } else if (18..=30).contains(&h) { "1" } else { "3" }.into());
    format!(r#"{{"current":{{"time":"{time}","temperature_2m":25.5,"weather_code":{code},"is_day":{is_day}}},"hourly":{{"temperature_2m":[{temps}],"weather_code":[{codes}],"wind_speed_10m":[{}],"wind_direction_10m":[{}]}},"daily":{{"sunrise":["2026-12-12T05:37"],"sunset":["2026-12-12T19:59"]}}}}"#, list(&|_| "10".into()), list(&|_| "135".into()))
}
#[test] fn weather_reading() {
    let r = weather::parse(&forecast("2026-12-12T15:00", 3, 1)).unwrap();
    assert_eq!((r.temperature, r.code, r.is_day, r.tonight_code, r.tonight_wind_from.as_str()), (25.5, 3, true, 61, "SE"));
    assert_eq!((r.sunrise, r.sunset), (Some(at(2026, 12, 12, 5, 37, 0)), Some(at(2026, 12, 12, 19, 59, 0)))); assert!((r.tonight_wind.unwrap() - 10.).abs() < 1e-9 && r.tonight_low.unwrap() < 16.);
    let late = weather::parse(&forecast("2026-12-12T23:00", 61, 0)).unwrap(); assert_eq!((late.tonight_code, late.is_day), (61, false));
    assert_eq!(weather::parse(&forecast("2026-12-13T02:00", 3, 0)).unwrap().tonight_code, 3);
    assert!(weather::parse(r#"{"error":true,"reason":"Latitude must be in range"}"#).unwrap_err().contains("Latitude")); assert!(weather::parse("nope").is_err());
}
#[test] fn weather_words() {
    for (c, d, s) in [(0, true, "Sunny"), (0, false, "Clear"), (2, true, "Partly Cloudy"), (99, true, "Thunderstorm with Hail"), (42, true, "Unknown")] { assert_eq!(weather::condition(c, d), s); }
    for (c, d, s) in [(1, true, "clear-day"), (2, false, "partly-night"), (48, true, "fog"), (55, true, "drizzle"), (81, true, "rain"), (85, true, "snow"), (95, false, "storm")] { assert_eq!(weather::icon(c, d), s); }
    for (g, s) in [(0., "N"), (355., "N"), (135., "SE"), (250., "WSW"), (-45., "NW")] { assert_eq!(weather::compass_point(g), s); }
    let r = weather::parse_places(r#"{"results":[{"name":"Sydney","latitude":-33.86785,"longitude":151.20732,"country":"Australia","admin1":"New South Wales"},{"name":"Sydney","latitude":46.1351,"longitude":-60.1831,"country":"Canada","admin1":"Nova Scotia"}]}"#).unwrap();
    assert_eq!((r.len(), r[0].label.as_str()), (2, "Sydney, New South Wales, Australia")); assert!(weather::parse_places(r#"{"generationtime_ms":0.1}"#).unwrap().is_empty());
    assert!(weather::forecast_url(-33.8688, 151.2093).contains("latitude=-33.8688&longitude=151.2093&current")); assert!(weather::search_url(" São Paulo ").ends_with("name=S%C3%A3o%20Paulo"));
    assert_eq!((weather::short_place("Sydney, New South Wales"), weather::short_place("  Hobart ,Tasmania"), weather::short_place("")), ("Sydney", "Hobart", ""));
}
/// Answers recorded from .NET for every region: long date, short date, names, PM and numeric date.
#[test] fn regions_match_the_csharp_editions() {
    let t = at(2026, 1, 2, 20, 5, 6); let d = t.date(); let mut wrong = vec![];
    for line in include_str!("regions.txt").lines() {
        let name = line.split('|').next().unwrap(); let c = Culture::named(name);
        let ours = format!("{name}|{}|{} {}|{} {} {}|{}|{}", format::long_date(d, &c), c.day_number(d), c.dated_short_month(d), c.short_day(d), c.month(d), c.day(d), c.ampm(t), c.numeric_date(d));
        // .NET repeats an invisible right-to-left mark in Arabic numeric dates.
        let visible = |s: &str| s.replace('\u{200f}', "");
        if visible(&ours) != visible(line) { wrong.push(format!("{line}\n{ours}")); }
    }
    assert!(wrong.is_empty(), "{}\n{}", wrong.len(), wrong.join("\n"));
}
#[test] fn persian_new_years() {
    let fa = Culture::named("fa_IR");
    for (d, y) in [(day(2025, 3, 21), "1404"), (day(2026, 3, 21), "1405"), (day(2029, 3, 20), "1408"), (day(2030, 3, 21), "1409")] { assert_eq!((fa.day_number(d), fa.year(d).as_str(), fa.day_number(d.pred_opt().unwrap()) >= 29), (1, y, true), "{d}"); }
}
