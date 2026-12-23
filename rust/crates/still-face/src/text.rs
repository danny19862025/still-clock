//! Clock text: every digit takes the same width, so the display never shifts as it ticks.
use crate::{canvas::{Canvas, Rgba}, fonts::{Font, Fonts, Shape}};
use std::rc::Rc;
use tiny_skia::Transform;

/// A font at a size with its spacing. `extra` is the layout's own letter spacing on top of the user's.
#[derive(Clone)]
pub struct Type {
    pub fonts: Rc<Fonts>,
    pub font: Rc<Font>,
    pub size: f64,
    pub tracking: f64,
    pub extra: f64,
    digit: f64,
}

impl Type {
    pub fn new(fonts: &Rc<Fonts>, font: &Rc<Font>, size: f64, tracking: f64, extra: f64) -> Self {
        Type { fonts: fonts.clone(), font: font.clone(), size, tracking, extra, digit: fonts.digit(font) }
    }
    pub fn advance(&self, c: char) -> f64 {
        let unit = if c.is_ascii_digit() { self.digit } else { self.fonts.advance(&self.font, c) };
        unit * self.size + self.tracking + self.extra
    }
    pub fn width(&self, s: &str) -> f64 {
        if s.is_empty() { 0.0 } else { s.chars().map(|c| self.advance(c)).sum::<f64>() - self.tracking - self.extra }
    }
    pub fn widest<S: AsRef<str>>(&self, all: impl IntoIterator<Item = S>) -> f64 {
        all.into_iter().map(|s| self.width(s.as_ref())).fold(0.0, f64::max)
    }
    /// Top offset and height of the visible part of a sample character.
    pub fn ink(&self, sample: char) -> (f64, f64) {
        let (top, height) = self.fonts.ink(&self.font, sample);
        (top * self.size, height * self.size)
    }
    pub fn line_height(&self) -> f64 { self.font.height * self.size }

    /// Draws with the line box's top left at `x`,`y`. A blinking colon uses `dim`.
    pub fn draw(&self, c: &mut Canvas, s: &str, x: f64, y: f64, color: Rgba, dim: Option<Rgba>) {
        let mut x = x;
        for ch in s.chars() {
            let advance = self.advance(ch);
            let glyph = self.fonts.glyph(&self.font, ch, self.size);
            let at = x + (advance - self.tracking - self.extra - glyph.width) / 2.0;
            put(c, &glyph, at, y + self.font.ascent * self.size, if ch == ':' { dim.unwrap_or(color) } else { color });
            x += advance;
        }
    }
}

/// Draws a shape with its baseline starting at `x`,`y`.
pub fn put(c: &mut Canvas, shape: &Shape, x: f64, y: f64, color: Rgba) {
    let Some(path) = &shape.path else { return };
    c.with(Transform::from_translate(x as f32, y as f32), |c| c.text(path, shape.embolden, color));
}
