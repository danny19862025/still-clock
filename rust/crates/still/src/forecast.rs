//! Keeps the forecast fresh while the weather panel is on: at once, then every 15 minutes
//! (every 2 minutes after a failure). Nothing is downloaded while it is off.
use std::{process::{Command, Stdio}, time::{Duration, Instant}};
use still_core::{weather::coordinate, Preferences, WeatherReport};

const REFRESH: Duration = Duration::from_secs(15 * 60);
const RETRY: Duration = Duration::from_secs(2 * 60);

pub struct Service {
    pub report: Option<WeatherReport>,
    /// A short status for Settings, such as "Updated 18:05 for Sydney."
    pub status: String,
    location: String,
    /// Marks each download, so an answer for an earlier place or after switching off is ignored.
    generation: u64,
    pub next: Option<Instant>,
    download: Box<dyn Fn(u64, f64, f64)>,
}

impl Service {
    pub fn new(download: impl Fn(u64, f64, f64) + 'static) -> Self {
        Service { report: None, status: "Weather is off.".into(), location: String::new(), generation: 0, next: None, download: Box::new(download) }
    }

    /// Starts, stops or re-targets downloads. True when what is shown changed.
    pub fn sync(&mut self, p: &Preferences) -> bool {
        let wanted = if p.show_weather { format!("{},{}", coordinate(p.weather_latitude), coordinate(p.weather_longitude)) } else { String::new() };
        if wanted == self.location { return false; }
        self.location = wanted;
        self.report = None;
        self.generation += 1;
        self.next = None;
        if p.show_weather {
            self.status = format!("Loading weather for {}…", p.weather_place);
            self.refresh(p);
        } else {
            self.status = "Weather is off.".into();
        }
        true
    }

    pub fn refresh(&mut self, p: &Preferences) {
        if !p.show_weather { return; }
        self.generation += 1;
        // If the download process vanishes without an answer, try again anyway.
        self.next = Some(Instant::now() + RETRY);
        (self.download)(self.generation, p.weather_latitude, p.weather_longitude);
    }

    /// Takes a finished download. True when it was still wanted.
    pub fn finished(&mut self, generation: u64, result: Option<WeatherReport>, time: &str, p: &Preferences) -> bool {
        if generation != self.generation || !p.show_weather { return false; }
        self.next = Some(Instant::now() + if result.is_some() { REFRESH } else { RETRY });
        match result {
            Some(report) => {
                self.report = Some(report);
                self.status = format!("Updated {time} for {}.", p.weather_place);
            }
            // Keep showing the last forecast, if any.
            None if self.report.is_none() => self.status = "Couldn't reach Open-Meteo. Trying again in 2 minutes.".into(),
            None => self.status = "Couldn't refresh the weather; showing the last update. Trying again in 2 minutes.".into(),
        }
        true
    }
}

/// Runs one download in its own process, so networking never adds to the clock's memory.
pub fn download(latitude: f64, longitude: f64) -> Option<WeatherReport> {
    let out = Command::new(crate::platform::executable()).arg("--fetch-weather").arg(coordinate(latitude)).arg(coordinate(longitude))
        .stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    if out.status.success() { serde_json::from_slice(&out.stdout).ok() } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::RefCell, rc::Rc};

    fn report() -> WeatherReport {
        serde_json::from_str(r#"{"temperature":20.0,"code":1,"is_day":true,"sunrise":null,"sunset":null,"tonight_code":1,"tonight_low":null,"tonight_wind":null,"tonight_wind_from":""}"#).unwrap()
    }

    #[test]
    fn only_wanted_answers_are_shown() {
        let asked = Rc::new(RefCell::new(Vec::new()));
        let log = asked.clone();
        let mut s = Service::new(move |n, a, _| log.borrow_mut().push((n, a)));
        let mut p = Preferences::default();
        assert!(!s.sync(&p) && asked.borrow().is_empty() && s.next.is_none());

        p.show_weather = true;
        assert!(s.sync(&p) && !s.sync(&p));
        let first = asked.borrow()[0].0;
        p.weather_latitude = 10.0;
        p.weather_place = "Elsewhere".into();
        assert!(s.sync(&p));
        assert!(!s.finished(first, Some(report()), "09:00", &p), "answer for the old place");
        let second = asked.borrow()[1].0;
        assert!(s.finished(second, None, "", &p) && s.status.starts_with("Couldn't reach"));
        assert!(s.finished(second, Some(report()), "09:01", &p));
        assert_eq!(s.status, "Updated 09:01 for Elsewhere.");
        assert!(s.finished(second, None, "", &p) && s.report.is_some());

        p.show_weather = false;
        assert!(s.sync(&p) && s.report.is_none() && s.next.is_none());
        assert!(!s.finished(second, Some(report()), "09:02", &p), "answer after switching off");
        assert_eq!(s.status, "Weather is off.");
    }
}
