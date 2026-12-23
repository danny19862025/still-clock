//! What each Settings page contains, as plain data. The window only draws it.
use still_core::{format, prefs::*, update, weather::{self, Place}, DisplayArea, Preferences};
use still_face::{fonts, Fonts};

pub use super::Kind;

pub const PAGES: [&str; 6] = ["Theme", "Style", "Effects", "Calendar", "Weather", "Advanced"];
const SAME_FONT: &str = "Same as main font";
const EDITOR_READY: &str = "Changes show and save as you type.";
pub const TEMPLATE_LIMIT: usize = 240;

/// One control or piece of text.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub kind: Kind,
    pub id: &'static str,
    pub label: String,
    pub text: String,
    pub options: Vec<String>,
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub on: bool,
    pub enabled: bool,
    pub warn: bool,
    pub height: f32,
    pub items: Vec<Item>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Item {
    pub id: String,
    pub label: String,
    pub colors: Option<(String, String)>,
    pub active: bool,
}

/// What the pages show besides the preferences.
#[derive(Default)]
pub struct Context {
    pub fonts: Vec<String>,
    pub displays: Vec<DisplayArea>,
    pub weather_status: String,
    pub places: Vec<Place>,
    /// Feedback under Share, the place search and the custom text box; true marks a problem.
    pub share: Option<(String, bool)>,
    pub search: Option<(String, bool)>,
    /// Text being typed that cannot be used yet, and what is wrong with it.
    pub draft: Option<(String, String)>,
    /// The colour whose typed code is not valid yet.
    pub bad_color: Option<&'static str>,
}

struct Page(Vec<Row>);

impl Page {
    fn add(&mut self, kind: Kind, id: &'static str, label: &str) -> &mut Row {
        self.0.push(Row {
            kind, id, label: label.into(), text: String::new(), options: Vec::new(), value: 0.0, min: 0.0, max: 1.0, step: 1.0,
            on: false, enabled: true, warn: false, height: 0.0, items: Vec::new(),
        });
        let last = self.0.len() - 1;
        &mut self.0[last]
    }
    fn section(&mut self, title: &str, text: &str) { self.add(Kind::Section, "", title).text = text.into(); }
    fn note(&mut self, id: &'static str, text: &str) -> &mut Row { let r = self.add(Kind::Note, id, ""); r.text = text.into(); r }
    fn choice<S: AsRef<str>>(&mut self, id: &'static str, label: &str, options: &[S], value: &str) {
        let r = self.add(Kind::Choice, id, label);
        r.options = options.iter().map(|o| o.as_ref().to_string()).collect();
        r.text = value.into();
    }
    fn toggle(&mut self, id: &'static str, label: &str, on: bool) -> &mut Row { let r = self.add(Kind::Toggle, id, label); r.on = on; r }
    fn slider(&mut self, id: &'static str, label: &str, (min, max, step): (f64, f64, f64), value: f64, text: String) {
        let r = self.add(Kind::Slider, id, label);
        (r.min, r.max, r.step, r.value, r.text) = (min, max, step, value, text);
    }
    fn color(&mut self, id: &'static str, label: &str, value: &str, context: &Context) {
        let r = self.add(Kind::Color, id, label);
        r.text = value.into();
        r.warn = context.bad_color == Some(id);
    }
    fn items(&mut self, kind: Kind, id: &'static str, items: Vec<Item>) -> &mut Row { let r = self.add(kind, id, ""); r.items = items; r }
}

fn item(id: &str, label: &str, active: bool) -> Item { Item { id: id.into(), label: label.into(), colors: None, active } }
fn percent(v: f64) -> String { format!("{:.0}%", v * 100.0) }
fn same(a: &str, b: &str) -> bool { a.eq_ignore_ascii_case(b) }

/// The saved font under the name shown to the user, listed even if it is not installed.
fn font_options(list: &[String], first: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = first.iter().map(|s| s.to_string()).collect();
    out.dedup();
    for f in list { if !out.contains(f) { out.push(f.clone()); } }
    out
}

pub fn rows(page: usize, p: &Preferences, faces: &Fonts, context: &Context) -> Vec<Row> {
    let mut out = Page(Vec::new());
    match page {
        0 => theme(&mut out, p, context),
        1 => style(&mut out, p, faces, context),
        2 => effects(&mut out, p, context),
        3 => calendar(&mut out, p),
        4 => weather_page(&mut out, p, context),
        _ => advanced(&mut out, p, context),
    }
    out.0
}

fn theme(o: &mut Page, p: &Preferences, context: &Context) {
    o.section("Presets", "");
    o.items(Kind::Cards, "preset", PRESETS.iter().map(|n| item(n, n, p.preset == *n)).collect()).height = 104.0;
    o.section("Colours", "Sets the text and accent colours together. Pick your own on the Style page.");
    o.items(Kind::Chips, "palette", PALETTES.iter().map(|(name, text, accent)| Item {
        colors: Some((text.to_string(), accent.to_string())),
        ..item(name, name, p.use_accent && same(&p.text_color, text) && same(&p.accent_color, accent))
    }).collect());
    o.section("This window", "");
    o.choice("ui_theme", "Appearance", &["Dark", "Light", "Match system"], if p.ui_theme == "System" { "Match system" } else { &p.ui_theme });
    o.section("Share", "Copy your look as text to back it up or send to someone. Themes work on Windows, Linux and macOS. Position and desktop behaviour stay on this computer.");
    o.items(Kind::Buttons, "share", vec![item("copy", "Copy theme", false), item("paste", "Paste theme", false), item("reset", "Reset to defaults", false)]);
    let (text, warn) = context.share.clone().unwrap_or_default();
    let note = o.note("share_note", &text);
    (note.warn, note.on) = (warn, !warn);
}

fn style(o: &mut Page, p: &Preferences, faces: &Fonts, context: &Context) {
    o.section("Layout", "");
    o.choice("layout", "Layout", LAYOUTS, &p.layout);
    o.note("layout_note", describe_layout(&p.layout));
    if matches!(p.layout.as_str(), "Script" | "Overlay") {
        let script = faces.display_name(&p.script_font);
        o.choice("script_font", "Handwriting font", &font_options(&context.fonts, &[&script, fonts::SCRIPT]), &script);
        o.slider("condense", "Number width", (0.35, 1.0, 0.05), p.condense, percent(p.condense));
    }
    if p.layout == "Classic" { o.choice("alignment", "Alignment", ALIGNMENTS, &p.alignment); }

    o.section("Size", "");
    o.slider("scale", "Overall scale", (0.5, 2.0, 0.05), p.scale, format!("{:.2}×", p.scale));
    o.slider("font_size", "Text size", (32.0, 160.0, 1.0), p.font_size, format!("{:.0}", p.font_size));
    o.slider("opacity", "Opacity", (0.2, 1.0, 0.05), p.opacity, percent(p.opacity));
    o.note("size_note", "You can also drag the clock’s lower-right corner while it is unlocked.");

    o.section("Type", "");
    let font = faces.display_name(&p.font);
    o.choice("font", "Font", &font_options(&context.fonts, &[&font]), &font);
    o.note("font_note", "Presets made for Windows fonts use the built-in equivalents.");
    if p.layout == "Spaced" {
        let detail = if p.detail_font.is_empty() { SAME_FONT.to_string() } else { faces.display_name(&p.detail_font) };
        let mut first = vec![SAME_FONT, fonts::ROUND];
        if !first.contains(&detail.as_str()) { first.insert(1, &detail); }
        o.choice("detail_font", "Small text font", &font_options(&context.fonts, &first), &detail);
    }
    o.choice("font_weight", "Weight", WEIGHTS, &p.font_weight);
    o.slider("letter_spacing", "Letter spacing", (-4.0, 24.0, 0.5), p.letter_spacing, format!("{:.1}", p.letter_spacing));

    o.section("Colour", "");
    o.color("text_color", "Text colour", &p.text_color, context);
    o.color("accent_color", "Accent colour", &p.accent_color, context);
    o.toggle("use_accent", "Use the accent for secondary text and indicators", p.use_accent);

    o.section("Time", if p.advanced { "Custom text is on, so it controls the wording. Turn it off in Advanced to use these options." } else { "" });
    o.choice("hour24", "Time format", &["24-hour", "12-hour"], if p.hour24 { "24-hour" } else { "12-hour" });
    o.toggle("seconds", "Show seconds", p.seconds);
    o.toggle("am_pm", "Show AM/PM in 12-hour time", p.am_pm);

    o.section("Date", "");
    o.toggle("weekday", "Show weekday", p.weekday);
    o.toggle("date", "Show date", p.date);
    if p.layout == "Classic" {
        o.choice("weekday_style", "Weekday style", WEEKDAY_STYLES, &p.weekday_style);
        o.choice("date_style", "Date format", DATE_STYLES, &p.date_style);
        o.note("date_note", "Long: 12 November 2026. Short: 12 Nov. ISO: 2026-11-12. Numeric: your regional short date. The Line weekday style gives the weekday a large line of its own.");
    }
    o.toggle("uppercase", "Uppercase", p.uppercase);
}

fn effects(o: &mut Page, p: &Preferences, context: &Context) {
    o.section("Seconds", "");
    o.choice("seconds_indicator", "Seconds indicator", INDICATORS, &p.seconds_indicator);
    o.note("indicator_note", "Bar fills across each minute. Segments fill every two seconds. Dots mark every second.");
    o.toggle("blink_separator", "Blink the time separator", p.blink_separator);

    o.section("Background", "");
    o.choice("background", "Background", BACKGROUNDS, &p.background);
    if p.background != "Transparent" {
        o.note("background_note", "Card has a thin outline. Solid has none.");
        o.color("surface_color", "Background colour", &p.surface_color, context);
        o.slider("background_opacity", "Background opacity", (0.1, 1.0, 0.01), p.background_opacity, percent(p.background_opacity));
        o.slider("corner_radius", "Corner radius", (0.0, 48.0, 1.0), p.corner_radius, format!("{:.0}", p.corner_radius));
        o.toggle("scanlines", "Scanlines", p.scanlines);
    }

    o.section("Frame and header", "");
    o.choice("frame", "Frame", FRAMES, &p.frame);
    let caption = o.add(Kind::Text, "caption", "Header text");
    caption.text = p.caption.clone();
    caption.max = 40.0;
    o.toggle("show_zone", "Show time zone", p.show_zone);

    o.section("Glow", "");
    o.toggle("glow", "Glow around the text", p.glow);
    if p.glow { o.slider("glow_strength", "Glow strength", (0.1, 1.0, 0.05), p.glow_strength, percent(p.glow_strength)); }
}

fn calendar(o: &mut Page, p: &Preferences) {
    o.section("Calendar", "");
    o.toggle("show_calendar", "Show calendar", p.show_calendar);
    o.items(Kind::Cards, "calendar_style", CALENDAR_STYLES.iter().map(|s| item(s, s, p.show_calendar && p.calendar_style == *s)).collect()).height = 150.0;
    o.note("strip_note", "Strip shows every day of the month in one row.");
    o.section("Options", "");
    o.choice("calendar_placement", "Placement", CALENDAR_PLACEMENTS, &p.calendar_placement);
    o.choice("week_start", "Week starts on", WEEK_STARTS, &p.week_start);
    o.toggle("week_numbers", "Show week numbers", p.week_numbers);
    o.toggle("dim_weekends", "Dim weekends", p.dim_weekends);
    o.toggle("other_month_days", "Show days from other months", p.other_month_days);
    o.note("calendar_note", "The calendar uses the clock’s font and colours, and stays when you switch presets. Regional follows your system region.");
}

fn weather_page(o: &mut Page, p: &Preferences, context: &Context) {
    o.section("Weather", "");
    o.toggle("show_weather", "Show weather", p.show_weather);
    o.note("weather_note", &format!("While this is on, Still gets a forecast from {} every 15 minutes. It is free and needs no account. Only the location below is sent.", weather::PROVIDER));
    if p.show_weather {
        o.note("weather_status", &context.weather_status);
        o.items(Kind::Buttons, "weather", vec![item("refresh", "Refresh now", false)]);
    }
    o.section("Location", &p.weather_place);
    o.add(Kind::Search, "search", "Change location");
    let (text, warn) = context.search.clone().unwrap_or_default();
    o.note("search_note", &text).warn = warn;
    o.items(Kind::List, "place", context.places.iter().enumerate().map(|(i, place)| {
        let short = |v: f64| { let s = format!("{v:.2}"); s.trim_end_matches('0').trim_end_matches('.').to_string() };
        item(&i.to_string(), &format!("{} ({}, {})", place.label, short(place.latitude), short(place.longitude)), false)
    }).collect());
    o.section("Show", "");
    o.toggle("weather_show_place", "Location name", p.weather_show_place);
    o.toggle("weather_sun", "Sunrise and sunset", p.weather_sun);
    o.toggle("weather_tonight", "Tonight’s conditions, low and wind", p.weather_tonight);
    o.choice("weather_placement", "Placement", CALENDAR_PLACEMENTS, &p.weather_placement);
    o.note("credit", &format!("Weather data by {} (open-meteo.com), licensed CC BY 4.0.", weather::PROVIDER));
}

fn advanced(o: &mut Page, p: &Preferences, context: &Context) {
    o.section("Position", "");
    o.toggle("locked", "Lock position", p.locked);
    o.toggle("click_through", "Click through to the windows behind", p.click_through).enabled = p.locked;
    o.note("lock_note", "Needs a locked position. To get control back, use Show clock here, “Unlock and restore interaction” in the tray menu, or open Still again.");
    o.toggle("topmost", "Always on top", p.topmost);
    o.note("top_note", "When this is off, Show Desktop may hide the clock. Show clock brings it back.");
    o.section("Startup", "");
    o.toggle("launch_at_login", "Open Still when I log in", p.launch_at_login);
    o.note("login_note", "Adds an entry to ~/.config/autostart that points at this copy of Still.");
    o.section("Displays", "Still remembers which display it was on, and moves to the primary one if that display is unplugged.");
    o.items(Kind::Buttons, "display", context.displays.iter().map(|d| item(&d.name, &format!("Move to {} ({})", if d.primary { "primary display" } else { &d.name }, percent(d.scale)), false)).collect());
    o.section("Custom text", "Write your own clock text, up to three lines and 240 characters. The first line is large.");
    o.toggle("advanced", "Use custom text", p.advanced);
    let editor = o.add(Kind::Editor, "template", context.draft.as_ref().map_or(EDITOR_READY, |d| &d.1));
    editor.text = p.template.clone();
    editor.warn = context.draft.is_some();
    editor.items = format::TOKENS.iter().map(|t| item(t, &format!("{{{t}}}"), false)).collect();
    o.note("token_note", "{time} follows your 12/24-hour and seconds settings. {date} is the day, month and year. {ampm} is empty in 24-hour time. Placeholders are case-sensitive, and anything else is shown as typed.");
}

// ---- Changes ----

pub fn set_choice(p: &mut Preferences, id: &str, v: &str) -> bool {
    let v = v.to_string();
    match id {
        "ui_theme" => p.ui_theme = if v == "Match system" { "System".into() } else { v },
        "layout" => p.layout = v,
        "script_font" => p.script_font = v,
        "alignment" => p.alignment = v,
        "font" => p.font = v,
        "detail_font" => p.detail_font = if v == SAME_FONT { String::new() } else { v },
        "font_weight" => p.font_weight = v,
        "hour24" => p.hour24 = v == "24-hour",
        "weekday_style" => p.weekday_style = v,
        "date_style" => p.date_style = v,
        "seconds_indicator" => p.seconds_indicator = v,
        "background" => p.background = v,
        "frame" => p.frame = v,
        "calendar_placement" => p.calendar_placement = v,
        "week_start" => p.week_start = v,
        "weather_placement" => p.weather_placement = v,
        _ => return false,
    }
    true
}

pub fn set_toggle(p: &mut Preferences, id: &str, on: bool) -> bool {
    let field = match id {
        "use_accent" => &mut p.use_accent,
        "seconds" => &mut p.seconds,
        "am_pm" => &mut p.am_pm,
        "weekday" => &mut p.weekday,
        "date" => &mut p.date,
        "uppercase" => &mut p.uppercase,
        "blink_separator" => &mut p.blink_separator,
        "scanlines" => &mut p.scanlines,
        "show_zone" => &mut p.show_zone,
        "glow" => &mut p.glow,
        "show_calendar" => &mut p.show_calendar,
        "week_numbers" => &mut p.week_numbers,
        "dim_weekends" => &mut p.dim_weekends,
        "other_month_days" => &mut p.other_month_days,
        "show_weather" => &mut p.show_weather,
        "weather_show_place" => &mut p.weather_show_place,
        "weather_sun" => &mut p.weather_sun,
        "weather_tonight" => &mut p.weather_tonight,
        "click_through" => &mut p.click_through,
        "topmost" => &mut p.topmost,
        "advanced" => &mut p.advanced,
        "locked" => { if !on { p.click_through = false; } &mut p.locked }
        _ => return false,
    };
    *field = on;
    true
}

pub fn set_slider(p: &mut Preferences, id: &str, v: f64) -> bool {
    let field = match id {
        "condense" => &mut p.condense,
        "scale" => &mut p.scale,
        "font_size" => &mut p.font_size,
        "opacity" => &mut p.opacity,
        "letter_spacing" => &mut p.letter_spacing,
        "background_opacity" => &mut p.background_opacity,
        "corner_radius" => &mut p.corner_radius,
        "glow_strength" => &mut p.glow_strength,
        _ => return false,
    };
    // The window works in single precision; every step is a multiple of 0.01.
    *field = (v * 100.0).round() / 100.0;
    true
}

/// The preference behind a colour row.
pub fn color<'a>(p: &'a mut Preferences, id: &str) -> Option<(&'static str, &'a mut String)> {
    match id {
        "text_color" => Some(("text_color", &mut p.text_color)),
        "accent_color" => Some(("accent_color", &mut p.accent_color)),
        "surface_color" => Some(("surface_color", &mut p.surface_color)),
        _ => None,
    }
}

/// `text` with the selection replaced by a token, or unchanged if that would be too long.
pub fn splice(text: &str, a: usize, b: usize, token: &str) -> String {
    let edge = |mut i: usize| { i = i.min(text.len()); while !text.is_char_boundary(i) { i -= 1; } i };
    let (start, end) = (edge(a.min(b)), edge(a.max(b)));
    let next = format!("{}{token}{}", &text[..start], &text[end..]);
    if next.encode_utf16().count() > TEMPLATE_LIMIT { text.into() } else { next }
}

/// What About says after a check that found a newer release.
pub fn update_advice(summary: &str) -> String { format!("{summary} Download {}, extract it and run ./install.sh to update.", update::LINUX_ARCHIVE) }

#[cfg(test)]
mod tests {
    use super::*;

    fn context() -> Context {
        Context {
            fonts: vec!["Inter".into(), "Barlow".into(), "Noto Sans".into()],
            displays: vec![DisplayArea { name: "DP-1".into(), x: 0.0, y: 0.0, width: 1920.0, height: 1080.0, scale: 1.25, primary: false }],
            places: vec![Place { label: "Ghent".into(), latitude: 51.05, longitude: 3.7 }],
            ..Context::default()
        }
    }
    fn ids(page: usize, p: &Preferences) -> Vec<&'static str> { rows(page, p, &Fonts::new(), &context()).iter().map(|r| r.id).collect() }

    /// Every control on every page works at its limits, in every layout.
    #[test]
    fn every_control_changes_something_and_leaves_valid_settings() {
        let faces = Fonts::new();
        for layout in LAYOUTS { for page in 0..PAGES.len() {
            let mut start = Preferences { layout: layout.to_string(), background: "Card".into(), glow: true, locked: true, show_weather: true, ..Preferences::default() };
            start.normalize();
            for row in rows(page, &start, &faces, &context()) {
                let valid = |p: &Preferences| { let mut q = p.clone(); q.normalize(); assert_eq!(&q, p, "{layout} {}", row.id); };
                match row.kind {
                    Kind::Choice => {
                        assert!(row.options.contains(&row.text), "{layout} {}: {} is not offered", row.id, row.text);
                        for o in &row.options {
                            let mut p = start.clone();
                            assert!(set_choice(&mut p, row.id, o), "{}", row.id);
                            valid(&p);
                            let after = rows(page, &p, &faces, &context());
                            assert_eq!(&after.iter().find(|r| r.id == row.id).unwrap().text, o, "{}", row.id);
                        }
                    }
                    Kind::Toggle if row.id != "launch_at_login" => {
                        let mut p = start.clone();
                        assert!(set_toggle(&mut p, row.id, !row.on), "{}", row.id);
                        valid(&p);
                        assert_eq!(rows(page, &p, &faces, &context()).iter().find(|r| r.id == row.id).unwrap().on, !row.on, "{}", row.id);
                    }
                    Kind::Slider => for v in [row.min, row.max, row.min + row.step] {
                        let mut p = start.clone();
                        assert!(set_slider(&mut p, row.id, v as f32 as f64), "{}", row.id);
                        valid(&p);
                        let got = rows(page, &p, &faces, &context()).iter().find(|r| r.id == row.id).unwrap().value;
                        assert!((got - v).abs() < 1e-6, "{} {got} {v}", row.id);
                    },
                    Kind::Color => assert!(color(&mut start.clone(), row.id).is_some()),
                    _ => {}
                }
            }
        } }
    }

    #[test]
    fn options_appear_only_where_they_apply() {
        for layout in LAYOUTS {
            let p = Preferences { layout: layout.to_string(), ..Preferences::default() };
            let ids = ids(1, &p);
            assert_eq!(ids.contains(&"condense"), matches!(*layout, "Script" | "Overlay"), "{layout}");
            assert_eq!(ids.contains(&"alignment"), *layout == "Classic");
            assert_eq!(ids.contains(&"date_style"), *layout == "Classic");
            assert_eq!(ids.contains(&"detail_font"), *layout == "Spaced");
        }
        let mut p = Preferences::default();
        assert!(!ids(2, &p).contains(&"surface_color") && !ids(2, &p).contains(&"glow_strength") && !ids(4, &p).contains(&"weather_status"));
        (p.background, p.glow, p.show_weather) = ("Solid".into(), true, true);
        assert!(ids(2, &p).contains(&"surface_color") && ids(2, &p).contains(&"glow_strength") && ids(4, &p).contains(&"weather_status"));
    }

    #[test]
    fn unlocking_turns_off_click_through() {
        let mut p = Preferences { locked: true, click_through: true, ..Preferences::default() };
        set_toggle(&mut p, "locked", false);
        assert!(!p.click_through);
        assert!(!rows(5, &p, &Fonts::new(), &context()).iter().find(|r| r.id == "click_through").unwrap().enabled);
    }

    #[test]
    fn a_font_that_is_not_installed_is_still_listed() {
        let p = Preferences { font: "Missing Font".into(), ..Preferences::default() };
        let r = rows(1, &p, &Fonts::new(), &context()).into_iter().find(|r| r.id == "font").unwrap();
        assert!(r.options.contains(&r.text));
    }

    #[test]
    fn tokens_replace_the_selection_and_respect_the_limit() {
        assert_eq!(splice("abc", 1, 2, "{day}"), "a{day}c");
        assert_eq!(splice("abc", 3, 1, "{day}"), "a{day}");
        assert_eq!(splice("é", 1, 1, "{day}"), "{day}é", "never splits a character");
        assert_eq!(splice("abc", 99, 99, "{day}"), "abc{day}");
        let full = "x".repeat(238);
        assert_eq!(splice(&full, 0, 0, "{day}"), full);
        assert_eq!(splice(&full, 0, 10, "{day}").len(), 233);
    }

    #[test]
    fn labels_read_well() {
        let r = rows(5, &Preferences::default(), &Fonts::new(), &context());
        assert_eq!(r.iter().find(|r| r.id == "display").unwrap().items[0].label, "Move to DP-1 (125%)");
        let r = rows(4, &Preferences::default(), &Fonts::new(), &context());
        assert_eq!(r.iter().find(|r| r.id == "place").unwrap().items[0].label, "Ghent (51.05, 3.7)");
    }
}
