//! `--capture`: pictures of every preset for documentation.
use chrono::NaiveDate;
use std::rc::Rc;
use still_core::{palette::STAGE, prefs::PRESETS, Culture, Preferences};
use still_face::{on_stage, Fonts, Forecast, Scene};

pub fn run() -> i32 {
    let dir = std::path::Path::new("screenshots");
    let Some(now) = NaiveDate::from_ymd_opt(2026, 11, 12).and_then(|d| d.and_hms_opt(9, 41, 28)) else { return 1 };
    if let Err(e) = std::fs::create_dir_all(dir) { eprintln!("{e}"); return 1; }
    let (fonts, culture) = (Rc::new(Fonts::new()), Culture::system());
    for name in PRESETS {
        let scene = Scene::new(&fonts, &Preferences::preset(name), now, &culture, Forecast::default());
        let file = dir.join(format!("preset-{}.png", name.to_lowercase().replace(' ', "-")));
        if let Some(Err(e)) = on_stage(&scene, STAGE, 48.0, 1.5).map(|p| p.save_png(&file)) { eprintln!("{}: {e}", file.display()); return 1; }
    }
    println!("Screenshots saved to {}", dir.display());
    0
}
