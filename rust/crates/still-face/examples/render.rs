//! Renders every settings file in a directory: render <in-dir> <out-dir>. Used to compare with the C# clock.
use still_core::{Culture, Preferences, WeatherReport};
use still_face::{Fonts, Forecast, Scene};
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let day = |h, m, s| chrono::NaiveDate::from_ymd_opt(2026, 11, 12).unwrap().and_hms_opt(h, m, s).unwrap();
    let report = WeatherReport { temperature: 25.5, code: 2, is_day: true, sunrise: Some(day(5, 47, 0)), sunset: Some(day(19, 38, 0)), tonight_code: 61, tonight_low: Some(15.6), tonight_wind: Some(12.4), tonight_wind_from: "SE".into() };
    let (fonts, culture) = (Fonts::new().into(), Culture::named("en_US"));
    let mut sizes = serde_json::Map::new();
    for file in std::fs::read_dir(&args[1]).unwrap().flatten().map(|f| f.path()).filter(|f| f.extension().is_some_and(|e| e == "json")) {
        let name = file.file_stem().unwrap().to_string_lossy().into_owned();
        if name == "sizes" { continue; }
        let p: Preferences = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        let forecast = if name == "weather-none" { Forecast { report: None, status: "Loading weather for Sydney…" } } else { Forecast { report: Some(&report), status: "" } };
        let scene = Scene::new(&fonts, &p, day(9, 41, 28), &culture, forecast);
        let (w, h) = scene.size();
        sizes.insert(name.clone(), serde_json::json!([w, h]));
        scene.paint(1.0).unwrap().save_png(format!("{}/{name}.png", args[2])).unwrap();
    }
    std::fs::write(format!("{}/sizes.json", args[2]), serde_json::to_string(&sizes).unwrap()).unwrap();
}
