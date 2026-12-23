//! Everything in Still that needs no window: settings, wording, dates, placement and weather data.
pub mod calendar;
pub mod format;
pub mod locale;
pub mod palette;
pub mod placement;
pub mod prefs;
pub mod store;
pub mod update;
pub mod weather;

pub use locale::Culture;
pub use palette::UiPalette;
pub use placement::{DisplayArea, SavedPosition};
pub use prefs::Preferences;
pub use store::SettingsStore;
pub use weather::WeatherReport;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Project links. Nothing here is opened unless the user asks.
pub mod links {
    pub const AUTHOR: &str = "Danny Rudd";
    pub const REPOSITORY: &str = "https://github.com/danny19862025/still-clock";
    pub const RELEASES: &str = "https://github.com/danny19862025/still-clock/releases/latest";
    pub const ISSUES: &str = "https://github.com/danny19862025/still-clock/issues";
    pub const COFFEE: &str = "https://buymeacoffee.com/danny1986";
}
