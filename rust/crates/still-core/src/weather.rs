//! Weather from Open-Meteo (free, no account). Only used while the weather panel is on.
use chrono::{NaiveDateTime, Timelike};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

pub const PROVIDER: &str = "Open-Meteo";

/// Times are local to the forecast location.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WeatherReport {
    pub temperature: f64,
    pub code: i32,
    pub is_day: bool,
    pub sunrise: Option<NaiveDateTime>,
    pub sunset: Option<NaiveDateTime>,
    pub tonight_code: i32,
    pub tonight_low: Option<f64>,
    pub tonight_wind: Option<f64>,
    pub tonight_wind_from: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub label: String,
    pub latitude: f64,
    pub longitude: f64,
}

const COMPASS: [&str; 16] = ["N", "NNE", "NE", "ENE", "E", "ESE", "SE", "SSE", "S", "SSW", "SW", "WSW", "W", "WNW", "NW", "NNW"];

/// Plain-language condition for a WMO weather code; code 0 reads "Sunny" by day.
pub fn condition(code: i32, is_day: bool) -> &'static str {
    match code {
        0 if is_day => "Sunny",
        0 => "Clear",
        1 => "Mainly Clear",
        2 => "Partly Cloudy",
        3 => "Cloudy",
        45 => "Fog",
        48 => "Freezing Fog",
        51 => "Light Drizzle",
        53 => "Drizzle",
        55 => "Heavy Drizzle",
        56 | 57 => "Freezing Drizzle",
        61 => "Light Rain",
        63 => "Rain",
        65 => "Heavy Rain",
        66 | 67 => "Freezing Rain",
        71 => "Light Snow",
        73 => "Snow",
        75 => "Heavy Snow",
        77 => "Snow Grains",
        80 => "Light Showers",
        81 => "Showers",
        82 => "Heavy Showers",
        85 => "Snow Showers",
        86 => "Heavy Snow Showers",
        95 => "Thunderstorm",
        96 | 99 => "Thunderstorm with Hail",
        _ => "Unknown",
    }
}

/// The line icon for a WMO weather code.
pub fn icon(code: i32, is_day: bool) -> &'static str {
    match (code, is_day) {
        (..=1, true) => "clear-day",
        (..=1, false) => "clear-night",
        (2, true) => "partly-day",
        (2, false) => "partly-night",
        (45 | 48, _) => "fog",
        (51..=57, _) => "drizzle",
        (61..=67 | 80..=82, _) => "rain",
        (71..=77 | 85 | 86, _) => "snow",
        (95.., _) => "storm",
        _ => "cloudy",
    }
}

/// "Sydney, New South Wales, Australia" to "Sydney".
pub fn short_place(place: &str) -> &str {
    place.split(',').next().unwrap_or("").trim()
}

pub fn compass_point(degrees: f64) -> &'static str {
    COMPASS[(degrees.rem_euclid(360.0) / 22.5).round_ties_even() as usize % 16]
}

/// Up to four decimals without trailing zeros, about 10 metres.
pub fn coordinate(v: f64) -> String {
    let s = format!("{v:.4}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

pub fn forecast_url(latitude: f64, longitude: f64) -> String {
    format!(
        "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current=temperature_2m,weather_code,is_day\
         &hourly=temperature_2m,weather_code,wind_speed_10m,wind_direction_10m&daily=sunrise,sunset&timezone=auto&forecast_days=2&wind_speed_unit=kmh",
        coordinate(latitude), coordinate(longitude))
}

pub fn search_url(name: &str) -> String {
    let mut url = String::from("https://geocoding-api.open-meteo.com/v1/search?count=6&language=en&format=json&name=");
    for b in name.trim().bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => url.push(b as char),
            _ => url += &format!("%{b:02X}"),
        }
    }
    url
}

fn moment(v: &Value) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(v.as_str()?, "%Y-%m-%dT%H:%M").ok()
}

/// Reads a forecast. "Tonight" runs 6 pm to 6 am, or the rest of the night when it is already evening or
/// early morning: its low, average wind and most common condition. Rain, snow or storms win if they last
/// two hours or more.
pub fn parse(json: &str) -> Result<WeatherReport, String> {
    let unexpected = || "Unexpected weather data.".to_string();
    let root: Value = serde_json::from_str(json).map_err(|_| unexpected())?;
    let (current, hourly, daily) = (&root["current"], &root["hourly"], &root["daily"]);
    if !current.is_object() || !hourly.is_object() || !daily.is_object() {
        return Err(root["reason"].as_str().map_or_else(unexpected, String::from));
    }
    let temperature = current["temperature_2m"].as_f64().ok_or_else(unexpected)?;
    let code = current["weather_code"].as_i64().ok_or_else(unexpected)? as i32;
    let is_day = current["is_day"].as_i64().ok_or_else(unexpected)? == 1;
    let hour = moment(&current["time"]).map_or(12, |t| t.hour() as usize);

    // Hourly arrays start at 00:00 today, so hour h is index h.
    let (first, last) = if hour < 6 { (hour, 6) } else if hour < 18 { (18, 30) } else { (hour, 30) };
    let at = |key: &str, i: usize| hourly[key][i].as_f64();
    let mut low: Option<f64> = None;
    let mut counts: BTreeMap<i32, u32> = BTreeMap::new();
    let (mut speed, mut east, mut north, mut n) = (0.0, 0.0, 0.0, 0);
    for i in first..=last {
        if let Some(t) = at("temperature_2m", i) {
            low = Some(low.map_or(t, |l| l.min(t)));
        }
        if let Some(c) = at("weather_code", i) {
            *counts.entry(c as i32).or_default() += 1;
        }
        if let (Some(s), Some(d)) = (at("wind_speed_10m", i), at("wind_direction_10m", i)) {
            speed += s;
            n += 1;
            east += d.to_radians().sin();
            north += d.to_radians().cos();
        }
    }
    let wet = counts.iter().filter(|(&c, &hours)| c >= 51 && hours >= 2).map(|(&c, _)| c).max();
    let common = counts.iter().max_by_key(|(&c, &hours)| (hours, c)).map(|(&c, _)| c);
    Ok(WeatherReport {
        temperature,
        code,
        is_day,
        sunrise: moment(&daily["sunrise"][0]),
        sunset: moment(&daily["sunset"][0]),
        tonight_code: wet.or(common).unwrap_or(code),
        tonight_low: low,
        tonight_wind: (n > 0).then(|| speed / n as f64),
        tonight_wind_from: if n > 0 { compass_point(east.atan2(north).to_degrees()).into() } else { String::new() },
    })
}

pub fn parse_places(json: &str) -> Result<Vec<Place>, String> {
    let root: Value = serde_json::from_str(json).map_err(|_| "Unexpected place data.")?;
    let results = root["results"].as_array().map(Vec::as_slice).unwrap_or_default();
    Ok(results
        .iter()
        .filter_map(|r| {
            let mut parts: Vec<&str> = Vec::new();
            for key in ["name", "admin1", "country"] {
                let part = r[key].as_str().unwrap_or("").trim();
                if !part.is_empty() && !parts.contains(&part) {
                    parts.push(part);
                }
            }
            Some(Place { label: parts.join(", "), latitude: r["latitude"].as_f64()?, longitude: r["longitude"].as_f64()? })
        })
        .collect())
}
