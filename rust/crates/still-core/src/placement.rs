//! Where the clock sits. Display origins are physical pixels; saved offsets and window sizes are scaled units.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct SavedPosition {
    pub display: String,
    pub offset_x: f64,
    pub offset_y: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DisplayArea {
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub scale: f64,
    pub primary: bool,
}

/// The display a position belongs to: the saved one, else the primary, else the first.
pub fn target<'a>(saved: Option<&SavedPosition>, displays: &'a [DisplayArea]) -> Option<&'a DisplayArea> {
    displays
        .iter()
        .find(|d| saved.is_some_and(|s| s.display == d.name))
        .or_else(|| displays.iter().find(|d| d.primary))
        .or_else(|| displays.first())
}

/// The top-left pixel for a window of this size, kept fully on its display.
pub fn restore(saved: Option<&SavedPosition>, displays: &[DisplayArea], width: f64, height: f64) -> Option<(f64, f64)> {
    let d = target(saved, displays)?;
    let axis = |origin: f64, extent: f64, offset: Option<f64>, size: f64| {
        let v = origin + offset.unwrap_or(64.0) * d.scale;
        let v = if v.is_finite() { v } else { origin + 64.0 };
        v.clamp(origin, origin.max(origin + extent - size * d.scale))
    };
    Some((
        axis(d.x, d.width, saved.map(|s| s.offset_x), width),
        axis(d.y, d.height, saved.map(|s| s.offset_y), height),
    ))
}

pub fn capture(d: &DisplayArea, x: f64, y: f64) -> SavedPosition {
    SavedPosition { display: d.name.clone(), offset_x: (x - d.x) / d.scale, offset_y: (y - d.y) / d.scale }
}

/// The display holding most of a window, which also works with negative display origins.
pub fn containing(displays: &[DisplayArea], x: f64, y: f64, w: f64, h: f64) -> Option<&DisplayArea> {
    let area = |d: &DisplayArea| {
        ((x + w).min(d.x + d.width) - x.max(d.x)).max(0.0) * ((y + h).min(d.y + d.height) - y.max(d.y)).max(0.0)
    };
    displays.iter().rev().max_by(|a, b| area(a).total_cmp(&area(b)))
}
