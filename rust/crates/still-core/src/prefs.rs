//! The user's choices, saved as JSON that the C# editions also read and write.
use crate::{format, SavedPosition};
use serde::{Deserialize, Deserializer, Serialize};

pub const PRESETS: &[&str] = &["Flip", "Flip Light", "Minimal", "Typography", "Split", "Poster", "Signature", "Midnight", "Arc", "Spaced", "Glass", "Neon", "Neon Poster", "HUD", "Holo", "Terminal"];
pub const LAYOUTS: &[&str] = &["Classic", "Poster", "Script", "Overlay", "Arc", "Split", "Spaced", "Flip"];
pub const WEIGHTS: &[&str] = &["Thin", "Light", "Regular", "SemiBold", "Bold"];
pub const FRAMES: &[&str] = &["None", "Brackets", "Outline"];
pub const INDICATORS: &[&str] = &["None", "Bar", "Segments", "Dots"];
pub const DATE_STYLES: &[&str] = &["Long", "Short", "ISO", "Numeric"];
pub const WEEKDAY_STYLES: &[&str] = &["Full", "Short", "Line"];
pub const CALENDAR_STYLES: &[&str] = &["Month", "Week", "Strip"];
pub const CALENDAR_PLACEMENTS: &[&str] = &["Below", "Right"];
pub const WEEK_STARTS: &[&str] = &["Regional", "Monday", "Sunday", "Saturday"];
pub const UI_THEMES: &[&str] = &["Dark", "Light", "System"];
pub const BACKGROUNDS: &[&str] = &["Transparent", "Card", "Solid"];
pub const ALIGNMENTS: &[&str] = &["Left", "Center", "Right"];

/// Name, text colour and accent colour offered as one-click palettes.
pub const PALETTES: &[(&str, &str, &str)] = &[
        ("White", "#FFFFFF", "#FFFFFF"), ("Black", "#1C1C1B", "#1C1C1B"), ("Amber", "#F2EFE7", "#E8A92C"),
        ("Sage", "#F5F3ED", "#B6CDBD"), ("Sky", "#FFFFFF", "#8CC4E8"), ("Rose", "#FFFFFF", "#F09AAE"),
        ("Lilac", "#FFFFFF", "#BBA7E0"), ("Red", "#FFFFFF", "#F0645A"),
    ];

const TEMPLATE: &str = "{time}\n{weekday} · {date}";
const THEME_PREFIX: &str = "still-theme:";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct Preferences {
    pub version: i32,
    #[serde(deserialize_with = "text")]
    pub preset: String,
    #[serde(deserialize_with = "text")]
    pub layout: String,
    #[serde(deserialize_with = "text")]
    pub script_font: String,
    #[serde(deserialize_with = "text")]
    pub detail_font: String,
    pub condense: f64,
    #[serde(deserialize_with = "text")]
    pub font: String,
    #[serde(deserialize_with = "text")]
    pub font_weight: String,
    pub font_size: f64,
    pub letter_spacing: f64,
    #[serde(deserialize_with = "text")]
    pub text_color: String,
    #[serde(deserialize_with = "text")]
    pub accent_color: String,
    pub use_accent: bool,
    #[serde(deserialize_with = "text")]
    pub background: String,
    #[serde(deserialize_with = "text")]
    pub surface_color: String,
    pub background_opacity: f64,
    pub corner_radius: f64,
    pub opacity: f64,
    pub hour24: bool,
    pub seconds: bool,
    pub am_pm: bool,
    pub weekday: bool,
    #[serde(deserialize_with = "text")]
    pub weekday_style: String,
    pub date: bool,
    #[serde(deserialize_with = "text")]
    pub date_style: String,
    pub uppercase: bool,
    #[serde(deserialize_with = "text")]
    pub alignment: String,
    pub scale: f64,
    pub glow: bool,
    pub glow_strength: f64,
    pub scanlines: bool,
    #[serde(deserialize_with = "text")]
    pub frame: String,
    #[serde(deserialize_with = "text")]
    pub seconds_indicator: String,
    pub blink_separator: bool,
    pub show_zone: bool,
    #[serde(deserialize_with = "text")]
    pub caption: String,
    pub locked: bool,
    pub click_through: bool,
    pub topmost: bool,
    pub launch_at_login: bool,
    pub advanced: bool,
    #[serde(deserialize_with = "text")]
    pub template: String,
    pub position: Option<SavedPosition>,
    #[serde(deserialize_with = "text")]
    pub ui_theme: String,
    pub show_calendar: bool,
    #[serde(deserialize_with = "text")]
    pub calendar_style: String,
    #[serde(deserialize_with = "text")]
    pub calendar_placement: String,
    #[serde(deserialize_with = "text")]
    pub week_start: String,
    pub week_numbers: bool,
    pub dim_weekends: bool,
    pub other_month_days: bool,
    pub show_weather: bool,
    #[serde(deserialize_with = "text")]
    pub weather_placement: String,
    #[serde(deserialize_with = "text")]
    pub weather_place: String,
    pub weather_latitude: f64,
    pub weather_longitude: f64,
    pub weather_tonight: bool,
    pub weather_sun: bool,
    pub weather_show_place: bool,
}

/// Older files may hold null; an empty string is then replaced by `normalize`.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    Ok(Option::<String>::deserialize(d)?.unwrap_or_default())
}

impl Default for Preferences {
    fn default() -> Self {
        Preferences {
            version: 2,
            preset: "Minimal".into(),
            layout: "Classic".into(),
            script_font: "Segoe Script".into(),
            detail_font: "".into(),
            condense: 0.6,
            font: "Segoe UI Variable Display".into(),
            font_weight: "Light".into(),
            font_size: 80.0,
            letter_spacing: 0.0,
            text_color: "#F5F3ED".into(),
            accent_color: "#B6CDBD".into(),
            use_accent: true,
            background: "Transparent".into(),
            surface_color: "#111C24".into(),
            background_opacity: 0.64,
            corner_radius: 22.0,
            opacity: 1.0,
            hour24: true,
            seconds: false,
            am_pm: true,
            weekday: true,
            weekday_style: "Full".into(),
            date: true,
            date_style: "Long".into(),
            uppercase: true,
            alignment: "Left".into(),
            scale: 1.0,
            glow: false,
            glow_strength: 0.6,
            scanlines: false,
            frame: "None".into(),
            seconds_indicator: "None".into(),
            blink_separator: false,
            show_zone: false,
            caption: "".into(),
            locked: false,
            click_through: false,
            topmost: false,
            launch_at_login: false,
            advanced: false,
            template: "{time}\n{weekday} · {date}".into(),
            position: None,
            ui_theme: "Dark".into(),
            show_calendar: false,
            calendar_style: "Month".into(),
            calendar_placement: "Below".into(),
            week_start: "Regional".into(),
            week_numbers: false,
            dim_weekends: true,
            other_month_days: true,
            show_weather: false,
            weather_placement: "Below".into(),
            weather_place: "Sydney, New South Wales, Australia".into(),
            weather_latitude: -33.8688,
            weather_longitude: 151.2093,
            weather_tonight: true,
            weather_sun: true,
            weather_show_place: true,
        }
    }
}

/// One plain sentence about a layout, shown under the layout choice in Settings.
pub fn describe_layout(layout: &str) -> &'static str {
    match layout {
        "Poster" => "A huge day number with the month across it and the weekday up the side.",
        "Script" => "A tall day number with a handwritten weekday across it and the time below.",
        "Overlay" => "A large see-through time with a handwritten weekday across it and the date below.",
        "Arc" => "Hours over minutes above an arc and a small date. A seconds indicator sweeps the arc.",
        "Split" => "The hour in the accent colour, then minutes with small raised seconds and a compact date.",
        "Spaced" => "A wide, letter-spaced weekday with the full date and the time beneath.",
        "Flip" => "Split-flap tiles with the weekday and date across the top. The tiles follow the background colour.",
        _ => "The time with the weekday and date underneath.",
    }
}

impl Preferences {
    /// Fresh-install appearance.
    pub fn create_default() -> Self {
        let mut p = Self::default();
        p.apply_preset("Flip");
        p
    }

    pub fn preset(name: &str) -> Self {
        let mut p = Self::default();
        p.apply_preset(name);
        p
    }

    pub fn apply_preset(&mut self, preset: &str) {
        // Every appearance setting starts from a shared baseline; each preset states only what differs.
        // Desktop behaviour, the calendar, weather and the clock format are left as they are.
        let kept = std::mem::take(self);
        *self = Preferences {
            preset: preset.into(),
            accent_color: "#A0B1BD".into(),
            alignment: "Center".into(),
            hour24: kept.hour24, am_pm: kept.am_pm, template: kept.template,
            locked: kept.locked, click_through: kept.click_through, topmost: kept.topmost,
            launch_at_login: kept.launch_at_login, position: kept.position, ui_theme: kept.ui_theme,
            show_calendar: kept.show_calendar, calendar_style: kept.calendar_style, calendar_placement: kept.calendar_placement,
            week_start: kept.week_start, week_numbers: kept.week_numbers, dim_weekends: kept.dim_weekends, other_month_days: kept.other_month_days,
            show_weather: kept.show_weather, weather_placement: kept.weather_placement, weather_place: kept.weather_place,
            weather_latitude: kept.weather_latitude, weather_longitude: kept.weather_longitude,
            weather_tonight: kept.weather_tonight, weather_sun: kept.weather_sun, weather_show_place: kept.weather_show_place,
            ..Preferences::default()
        };
        let light = preset == "Flip Light";
        match preset {
            "Flip" | "Flip Light" => {
                // Split-flap tiles in a tray, with the weekday and date across the top.
                // The panel is the surface colour; tiles, tray and hinges are derived from it.
                self.layout = "Flip".into();
                self.font = "Bahnschrift".into();
                self.font_weight = "SemiBold".into();
                self.alignment = "Left".into();
                self.text_color = if light { "#161616" } else { "#F2EFE7" }.into();
                self.accent_color = if light { "#C3871A" } else { "#E8A92C" }.into();
                self.background = "Solid".into();
                self.surface_color = if light { "#F3F1EC" } else { "#19191B" }.into();
                self.background_opacity = 1.0;
                self.corner_radius = 20.0;
                self.weekday_style = "Full".into();
                self.date_style = "Short".into();
            }
            "Spaced" => {
                // A wide, letter-spaced weekday over the date and a dashed time line, all centred.
                // Anurati when installed (it is free for personal use, so it is not bundled); otherwise the bundled Michroma.
                self.layout = "Spaced".into();
                self.font = "Anurati".into();
                self.font_weight = "Regular".into();
                self.detail_font = "Quicksand".into();
                self.text_color = "#F6F2FF".into();
                self.accent_color = "#E9C3D2".into();
                self.seconds = true;
                self.alignment = "Center".into();
            }
            "Split" => {
                // A flat translucent panel: bold accent hour, white minutes with superscript seconds, 2026-NOV-18 beneath.
                self.layout = "Split".into();
                self.font_weight = "Regular".into();
                self.text_color = "#FFFFFF".into();
                self.accent_color = "#F0645A".into();
                self.background = "Solid".into();
                self.surface_color = "#0E1A22".into();
                self.background_opacity = 0.55;
                self.corner_radius = 3.0;
                self.seconds = true;
                self.weekday = false;
                self.alignment = "Center".into();
            }
            "Midnight" => {
                self.layout = "Overlay".into();
                self.font = "Bahnschrift".into();
                self.font_weight = "Regular".into();
                self.text_color = "#E6E6E6".into();
                self.accent_color = "#FFFFFF".into();
                self.condense = 0.62;
                self.alignment = "Center".into();
            }
            "Arc" => {
                self.layout = "Arc".into();
                self.font_weight = "Regular".into();
                self.font_size = 80.0;
                self.text_color = "#FFFFFF".into();
                self.accent_color = "#6FC3C3".into();
                self.alignment = "Center".into();
            }
            "Signature" => {
                self.layout = "Script".into();
                self.font = "Bahnschrift".into();
                self.font_weight = "Regular".into();
                self.text_color = "#FFFFFF".into();
                self.accent_color = "#4F7DF3".into();
                self.alignment = "Left".into();
            }
            "Poster" => {
                self.layout = "Poster".into();
                self.font = "Bahnschrift".into();
                self.font_weight = "Bold".into();
                self.text_color = "#FFFFFF".into();
                self.accent_color = "#8496A5".into();
                self.alignment = "Left".into();
            }
            "Neon Poster" => {
                self.layout = "Poster".into();
                self.font = "Bahnschrift".into();
                self.font_weight = "Bold".into();
                self.text_color = "#FFFFFF".into();
                self.accent_color = "#B84A78".into();
                self.alignment = "Left".into();
            }
            "Typography" => {
                self.font_size = 96.0;
                self.background = "Solid".into();
                self.background_opacity = 1.0;
                self.weekday_style = "Line".into();
            }
            "Glass" => {
                self.background = "Card".into();
                self.text_color = "#FFFFFF".into();
                self.weekday_style = "Short".into();
                self.date_style = "Short".into();
            }
            "Neon" => {
                self.text_color = "#FFFFFF".into();
                self.accent_color = "#6CC7D6".into();
                self.font_weight = "Thin".into();
                self.letter_spacing = 2.0;
                self.seconds = true;
                self.seconds_indicator = "Bar".into();
                self.blink_separator = true;
                self.weekday_style = "Short".into();
                self.date_style = "ISO".into();
            }
            "HUD" => {
                self.font = "Bahnschrift".into();
                self.text_color = "#F2F4F5".into();
                self.accent_color = "#6CC7D6".into();
                self.background = "Card".into();
                self.surface_color = "#1B2023".into();
                self.background_opacity = 0.85;
                self.corner_radius = 4.0;
                self.frame = "Brackets".into();
                self.seconds = true;
                self.seconds_indicator = "Segments".into();
                self.show_zone = true;
                self.weekday_style = "Short".into();
                self.date_style = "ISO".into();
                self.alignment = "Left".into();
            }
            "Holo" => {
                self.text_color = "#FFFFFF".into();
                self.accent_color = "#BBA7E0".into();
                self.font_weight = "Regular".into();
                self.background = "Card".into();
                self.surface_color = "#26232E".into();
                self.background_opacity = 0.85;
                self.corner_radius = 28.0;
                self.frame = "Outline".into();
                self.seconds_indicator = "Dots".into();
                self.weekday_style = "Short".into();
                self.date_style = "Short".into();
            }
            "Terminal" => {
                self.font = "Cascadia Mono".into();
                self.font_weight = "Regular".into();
                self.font_size = 72.0;
                self.text_color = "#CFE8D5".into();
                self.accent_color = "#6FBF86".into();
                self.background = "Solid".into();
                self.surface_color = "#141A16".into();
                self.background_opacity = 1.0;
                self.corner_radius = 6.0;
                self.seconds = true;
                self.blink_separator = true;
                self.weekday_style = "Short".into();
                self.date_style = "ISO".into();
                self.alignment = "Left".into();
            }
            _ => {}
        }
    }

    /// Puts every value back in range, so nothing in a damaged or newer file can break the clock.
    pub fn normalize(&mut self) {
        self.version = 2;
        pick(&mut self.preset, PRESETS, "Minimal");
        pick(&mut self.layout, LAYOUTS, "Classic");
        if self.script_font.trim().is_empty() || length(&self.script_font) > 150 { self.script_font = "Segoe Script".into(); }
        self.detail_font = self.detail_font.trim().into();
        if length(&self.detail_font) > 150 { self.detail_font.clear(); }
        if self.font.trim().is_empty() || length(&self.font) > 150 { self.font = "Segoe UI Variable Display".into(); }
        pick(&mut self.font_weight, WEIGHTS, "Light");
        limit(&mut self.condense, 0.35, 1.0, 0.6);
        limit(&mut self.font_size, 32.0, 160.0, 80.0);
        limit(&mut self.letter_spacing, -4.0, 24.0, 0.0);
        limit(&mut self.scale, 0.5, 2.0, 1.0);
        limit(&mut self.background_opacity, 0.1, 1.0, 0.64);
        limit(&mut self.corner_radius, 0.0, 48.0, 22.0);
        limit(&mut self.opacity, 0.2, 1.0, 1.0);
        limit(&mut self.glow_strength, 0.1, 1.0, 0.6);
        if !is_color(&self.text_color) { self.text_color = "#F5F3ED".into(); }
        if !is_color(&self.accent_color) { self.accent_color = "#A0B1BD".into(); }
        if !is_color(&self.surface_color) { self.surface_color = "#111C24".into(); }
        pick(&mut self.background, BACKGROUNDS, "Transparent");
        pick(&mut self.alignment, ALIGNMENTS, "Left");
        pick(&mut self.frame, FRAMES, "None");
        pick(&mut self.seconds_indicator, INDICATORS, "None");
        pick(&mut self.date_style, DATE_STYLES, "Long");
        pick(&mut self.weekday_style, WEEKDAY_STYLES, "Full");
        pick(&mut self.calendar_style, CALENDAR_STYLES, "Month");
        pick(&mut self.calendar_placement, CALENDAR_PLACEMENTS, "Below");
        pick(&mut self.week_start, WEEK_STARTS, "Regional");
        pick(&mut self.weather_placement, CALENDAR_PLACEMENTS, "Below");
        pick(&mut self.ui_theme, UI_THEMES, "Dark");
        self.caption = self.caption.replace('\r', "").replace('\n', " ").chars().take(40).collect();
        if format::validate(&self.template).is_some() { self.template = TEMPLATE.into(); }
        if self.position.as_ref().is_some_and(|p| !p.offset_x.is_finite() || !p.offset_y.is_finite()) { self.position = None; }
        let (lat, lon) = (self.weather_latitude, self.weather_longitude);
        if !lat.is_finite() || !lon.is_finite() || lat.abs() > 90.0 || lon.abs() > 180.0 {
            let fresh = Preferences::default();
            self.weather_latitude = fresh.weather_latitude;
            self.weather_longitude = fresh.weather_longitude;
            self.weather_place = fresh.weather_place;
        }
        self.weather_place = self.weather_place.replace('\r', "").replace('\n', " ").trim().chars().take(80).collect();
        if self.weather_place.is_empty() { self.weather_place = "Your location".into(); }
        if !self.locked { self.click_through = false; }
    }

    /// The look as shareable text. Never includes position, desktop behaviour or where the user lives.
    pub fn export_theme(&self) -> String {
        let fresh = Preferences::default();
        let copy = Preferences {
            position: None, locked: false, click_through: false, topmost: false, launch_at_login: false,
            weather_place: fresh.weather_place, weather_latitude: fresh.weather_latitude, weather_longitude: fresh.weather_longitude,
            ..self.clone()
        };
        format!("{THEME_PREFIX}{}", serde_json::to_string(&copy).unwrap_or_default())
    }

    /// Applies text from `export_theme`. Nothing changes when it is not a valid theme.
    pub fn import_theme(&mut self, text: &str) -> Result<(), String> {
        let text = text.trim();
        let Some(json) = text.strip_prefix(THEME_PREFIX) else { return Err("The clipboard does not contain a Still theme.".into()) };
        if length(text) > 16 * 1024 { return Err("That theme is too large.".into()); }
        let theme: Preferences = serde_json::from_str(json).map_err(|_| "That theme could not be read.")?;
        // Desktop behaviour, placement and the weather location always stay with this computer.
        let mine = self.clone();
        *self = Preferences {
            position: mine.position, locked: mine.locked, click_through: mine.click_through, topmost: mine.topmost,
            launch_at_login: mine.launch_at_login, ui_theme: mine.ui_theme, show_weather: mine.show_weather,
            weather_place: mine.weather_place, weather_latitude: mine.weather_latitude, weather_longitude: mine.weather_longitude,
            ..theme
        };
        self.normalize();
        Ok(())
    }
}

/// Lengths are counted the way the C# editions count them.
fn length(s: &str) -> usize {
    s.encode_utf16().count()
}

fn pick(value: &mut String, allowed: &[&str], fallback: &str) {
    if !allowed.contains(&value.as_str()) {
        *value = fallback.into();
    }
}

fn limit(value: &mut f64, min: f64, max: f64, fallback: f64) {
    *value = if value.is_finite() { value.clamp(min, max) } else { fallback };
}

/// Exactly "#RRGGBB".
pub fn is_color(value: &str) -> bool {
    value.len() == 7 && value.starts_with('#') && value[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

/// Reads a typed colour ("#FF2BD6", "ff2bd6", "#F2D" or "F2D") as "#RRGGBB".
pub fn parse_hex_color(text: &str) -> Option<String> {
    let value = text.trim().trim_start_matches('#');
    if !value.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let full = match value.len() {
        3 => value.chars().flat_map(|c| [c, c]).collect(),
        6 => value.to_string(),
        _ => return None,
    };
    Some(format!("#{}", full.to_uppercase()))
}
