//! The only code that goes online. It runs in short-lived processes, never in the clock itself.
use std::time::Duration;
use still_core::{update::{self, ReleaseInfo}, weather::{self, Place}, WeatherReport};

fn get(url: &str, accept: &str, seconds: u64) -> Result<String, ureq::Error> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(seconds)))
        // A generic product name; no account, machine or personal details are sent.
        .user_agent("Still-Clock/1.0")
        .https_only(true)
        .build()
        .into();
    agent.get(url).header("Accept", accept).call()?.body_mut().with_config().limit(1024 * 1024).read_to_string()
}

pub fn forecast(latitude: f64, longitude: f64) -> Result<WeatherReport, String> {
    let json = get(&weather::forecast_url(latitude, longitude), "application/json", 20).map_err(|e| e.to_string())?;
    weather::parse(&json)
}

pub fn places(name: &str) -> Result<Vec<Place>, String> {
    let json = get(&weather::search_url(name), "application/json", 20).map_err(|e| e.to_string())?;
    weather::parse_places(&json)
}

/// The newest release, or a sentence about why it could not be read.
pub fn latest_release() -> Result<ReleaseInfo, String> {
    match get(update::LATEST_API, "application/vnd.github+json", 30) {
        Ok(json) => update::parse_latest(&json),
        Err(ureq::Error::StatusCode(403 | 429)) => Err("GitHub is limiting requests right now. Try again later.".into()),
        Err(_) => Err("Check your connection and try again, or open Releases.".into()),
    }
}

/// `still --fetch-weather <latitude> <longitude>`: prints one report as JSON.
pub fn fetch_weather(args: &[String]) -> i32 {
    let number = |i: usize| args.get(i).and_then(|a| a.parse::<f64>().ok());
    let (Some(latitude), Some(longitude)) = (number(0), number(1)) else { return 2 };
    match forecast(latitude, longitude).and_then(|r| serde_json::to_string(&r).map_err(|e| e.to_string())) {
        Ok(json) => { println!("{json}"); 0 }
        Err(e) => { eprintln!("{e}"); 1 }
    }
}
