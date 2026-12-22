//! Colours for the Settings and About windows (not the clock itself).

#[derive(Debug, PartialEq)]
pub struct UiPalette {
    pub is_light: bool,
    pub window: &'static str,
    pub sidebar: &'static str,
    pub control: &'static str,
    pub hover: &'static str,
    pub border: &'static str,
    pub line: &'static str,
    pub ink: &'static str,
    pub muted: &'static str,
    pub accent: &'static str,
    pub on_accent: &'static str,
    pub warning: &'static str,
    pub selected: &'static str,
    pub track: &'static str,
}

/// The flat backdrop behind clock previews, in both modes. It stands in for a wallpaper.
pub const STAGE: &str = "#4A4E51";

pub static DARK: UiPalette = UiPalette {
    is_light: false,
    window: "#1B1B1B", sidebar: "#222222", control: "#2A2A2A", hover: "#353535", border: "#4A4A4A", line: "#303030",
    ink: "#F1F1F0", muted: "#A8A8A5", accent: "#E8A92C", on_accent: "#1B1B1B", warning: "#FF8F80",
    selected: "#353535", track: "#6E6E6E",
};

/// Accent is a deeper amber so text and focus rings keep at least 4.5:1 contrast on white.
pub static LIGHT: UiPalette = UiPalette {
    is_light: true,
    window: "#FAFAFA", sidebar: "#F0F0F0", control: "#FFFFFF", hover: "#E6E6E6", border: "#BDBDBD", line: "#DEDEDE",
    ink: "#1C1C1C", muted: "#5C5C5C", accent: "#8A5A00", on_accent: "#FFFFFF", warning: "#B3261E",
    selected: "#DEDEDE", track: "#8A8A8A",
};

impl UiPalette {
    /// Resolves the saved appearance; System follows the desktop.
    pub fn resolve(mode: &str, system_prefers_light: bool) -> &'static UiPalette {
        match mode {
            "Light" => &LIGHT,
            "System" if system_prefers_light => &LIGHT,
            _ => &DARK,
        }
    }
}
