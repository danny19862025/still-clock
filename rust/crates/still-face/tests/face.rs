use chrono::{Duration, NaiveDate, NaiveDateTime};
use std::rc::Rc;
use still_core::{prefs::*, Culture, Preferences, WeatherReport};
use still_face::{Fonts, Forecast, Scene};

fn now() -> NaiveDateTime { NaiveDate::from_ymd_opt(2026, 11, 12).unwrap().and_hms_opt(9, 41, 28).unwrap() }
fn scene(p: &Preferences, t: NaiveDateTime, c: &Culture) -> Scene { Scene::new(&Rc::new(Fonts::new()), p, t, c, Forecast::default()) }
/// How much of the clock is visibly painted.
fn ink(p: &Preferences, c: &Culture) -> usize { scene(p, now(), c).paint(1.0).unwrap().pixels().iter().filter(|px| px.alpha() > 40).count() }
fn en() -> Culture { Culture::named("en_US") }

#[test] fn every_preset_paints_at_every_scale() {
    for name in PRESETS {
        let p = Preferences::preset(name); let s = scene(&p, now(), &en()); let (w, h) = s.size();
        assert!(w > 50.0 && h > 30.0 && w < 1200.0 && h < 800.0, "{name} {w}x{h}"); assert!(ink(&p, &en()) > 500, "{name}");
        for k in [0.1, 1.5, 2.0] { let px = s.paint(k).unwrap(); assert!(px.width() as f64 - w * k as f64 <= 1.0 && px.width() as f64 >= w * k as f64 - 0.1); }
    }
}
/// A clock that changed size overnight would creep across the desktop.
#[test] fn size_never_changes_through_the_year() {
    std::thread::scope(|threads| for layout in LAYOUTS { for (hour24, seconds) in [(true, false), (false, true)] { threads.spawn(move || {
        let fonts = Rc::new(Fonts::new());
        let mut p = Preferences { layout: layout.to_string(), hour24, seconds, show_calendar: true, ..Preferences::default() }; p.normalize();
        // The Flip header has never reserved room for long day names, so only its height is fixed.
        let size = |t| { let (w, h) = Scene::new(&fonts, &p, t, &en(), Forecast::default()).size(); if *layout == "Flip" { (0.0, h) } else { (w, h) } };
        let first = size(now());
        for d in 0..365 { let t = now() + Duration::days(d) + Duration::minutes(d * 47); assert_eq!(size(t), first, "{layout} {t}"); }
    }); } });
}
#[test] fn extreme_settings_stay_finite() {
    for layout in LAYOUTS { for (size, scale, spacing, condense) in [(32., 0.5, -4., 0.35), (160., 2., 24., 1.)] { for indicator in INDICATORS { for frame in FRAMES {
        let mut p = Preferences { layout: layout.to_string(), ..Preferences::default() }; p.font_size = size; p.scale = scale; p.letter_spacing = spacing; p.condense = condense; p.seconds_indicator = indicator.to_string(); p.frame = frame.to_string(); p.topmost = true; p.show_zone = true; p.caption = "Bridge".into(); p.weekday = false; p.date = false;
        let (w, h) = scene(&p, now(), &en()).size(); assert!(w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0, "{layout}");
    } } } }
}
#[test] fn missing_fonts_fall_back() {
    let mut p = Preferences::preset("Minimal"); let normal = ink(&p, &en());
    p.font = "No Such Font: Bold, 12\\".into(); assert!(ink(&p, &en()) > normal / 2);
}
/// Inter has no Japanese or Arabic glyphs; an installed font or a box must stand in without a panic.
#[test] fn other_scripts_do_not_break_layouts() {
    for name in ["ja_JP", "ar_EG", "hi_IN", "ru_RU", "th_TH"] { for layout in LAYOUTS { let p = Preferences { layout: layout.to_string(), show_calendar: true, ..Preferences::default() }; assert!(ink(&p, &Culture::named(name)) > 300, "{name} {layout}"); } }
}
#[test] fn custom_text_and_weather() {
    let mut p = Preferences::preset("Terminal"); p.advanced = true; p.template = "é\n{weekday}\n🎉".into(); assert!(ink(&p, &en()) > 500);
    let mut w = Preferences::preset("Minimal"); let plain = scene(&w, now(), &en()).size(); w.show_weather = true; let waiting = scene(&w, now(), &en()).size(); assert!(waiting.1 > plain.1);
    let r = WeatherReport { temperature: -0.4, code: 95, is_day: false, sunrise: None, sunset: None, tonight_code: 0, tonight_low: None, tonight_wind: None, tonight_wind_from: String::new() };
    let full = Scene::new(&Rc::new(Fonts::new()), &w, now(), &en(), Forecast { report: Some(&r), status: "" }); assert!(full.size().1 > waiting.1); full.paint(1.0).unwrap();
}
#[test] fn opacity_fades_everything() {
    let mut p = Preferences::preset("Flip"); p.opacity = 0.2; let max = scene(&p, now(), &en()).paint(1.0).unwrap().pixels().iter().map(|x| x.alpha()).max().unwrap(); assert!((50..=52).contains(&max));
}
