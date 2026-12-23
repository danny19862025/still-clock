//! Messages between the clock and its Settings window: one JSON value per line over the child's pipes.
use serde::{Deserialize, Serialize};
use std::io::{BufRead, Write};
use still_core::{DisplayArea, Preferences, WeatherReport};

/// Everything Settings shows. The clock sends a fresh copy whenever any of it changes.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct State {
    pub prefs: Preferences,
    /// The last change from Settings already included in `prefs`.
    pub seen: u64,
    pub displays: Vec<DisplayArea>,
    pub report: Option<WeatherReport>,
    pub weather_status: String,
    pub notice: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ToSettings {
    State(Box<State>),
    OpenSettings,
    OpenAbout { check: bool },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ToClock {
    Change { number: u64, prefs: Box<Preferences> },
    MoveTo { display: String },
    Login { enabled: bool },
    Reset { number: u64 },
    Unlock,
    RefreshWeather,
}

/// Writes one message. False when the other side has gone.
pub fn send<T: Serialize>(out: &mut impl Write, message: &T) -> bool {
    let Ok(mut line) = serde_json::to_vec(message) else { return false };
    line.push(b'\n');
    out.write_all(&line).and_then(|_| out.flush()).is_ok()
}

/// Calls `f` for each message until the other side closes. Lines that cannot be read are skipped.
pub fn receive<T: for<'de> Deserialize<'de>>(input: impl BufRead, mut f: impl FnMut(T)) {
    for line in input.lines() {
        let Ok(line) = line else { return };
        if let Ok(message) = serde_json::from_str(&line) {
            f(message);
        }
    }
}
