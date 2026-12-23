//! Turns preferences and a moment into a painted clock.
use crate::{canvas::{Canvas, Pen, Rgba}, fonts::{self, Font, Fonts}, layouts, panels, text::Type};
use chrono::{NaiveDate, NaiveDateTime, Timelike};
use std::rc::Rc;
use still_core::{format, Culture, Preferences, WeatherReport};
use tiny_skia::{LineCap, Pixmap, Transform};

/// What the weather panel shows: the latest report, or a short status while there is none.
#[derive(Clone, Copy, Default)]
pub struct Forecast<'a> {
    pub report: Option<&'a WeatherReport>,
    pub status: &'a str,
}

/// The finished size of the clock, known only after every part has been laid out.
pub(crate) struct Extent {
    pub width: f64,
    pub height: f64,
    /// Width of the clock itself, without a calendar or weather beside it.
    pub clock: f64,
}

pub(crate) type Draw = Box<dyn Fn(&mut Canvas, &Extent)>;

/// Everything the layouts share.
pub(crate) struct Ctx<'a> {
    pub p: &'a Preferences,
    pub now: NaiveDateTime,
    pub culture: &'a Culture,
    pub fonts: &'a Rc<Fonts>,
    pub font: Rc<Font>,
    /// Text size after scaling; every proportion in a layout is a fraction of it.
    pub main: f64,
    pub padding: f64,
    pub text: Rgba,
    pub accent: Rgba,
    /// The time separator's colour on the off beat of a blink.
    pub dim: Option<Rgba>,
}

impl Ctx<'_> {
    pub fn today(&self) -> NaiveDate { self.now.date() }

    /// Small uppercase lines get extra tracking for an instrument-panel feel.
    pub fn tracking(&self, size: f64) -> f64 {
        self.p.letter_spacing * size / 80.0 + if size < self.main * 0.5 && self.p.uppercase { size * 0.12 } else { 0.0 }
    }
    pub fn kind(&self, size: f64, extra: f64) -> Type { self.kind_in(&self.font, size, extra) }
    pub fn kind_in(&self, font: &Rc<Font>, size: f64, extra: f64) -> Type { Type::new(self.fonts, font, size, self.tracking(size), extra) }
    pub fn case(&self, s: &str) -> String { if self.p.uppercase { s.to_uppercase() } else { s.into() } }
    pub fn has_indicator(&self) -> bool { self.p.seconds_indicator != "None" }
    pub fn shows_ampm(&self) -> bool { !self.p.hour24 && self.p.am_pm }
    /// The wider of the regional AM and PM.
    pub fn wide_ampm(&self, t: &Type) -> &'static str {
        let (am, pm) = (self.culture.am, self.culture.pm);
        if t.width(am) > t.width(pm) { am } else { pm }
    }
    /// A time whose digits are all of the widest kind, for reserving space.
    pub fn sample_time(&self) -> NaiveDateTime { NaiveDate::from_ymd_opt(2026, 1, 1).and_then(|d| d.and_hms_opt(20, 58, 58)).unwrap_or(self.now) }
    /// A week from every month of a year: covers each weekday, month name and two-digit day.
    pub fn sample_dates(&self) -> impl Iterator<Item = NaiveDate> {
        (1..=12).flat_map(|m| (22..29).filter_map(move |d| NaiveDate::from_ymd_opt(2026, m, d)))
    }
    pub fn indicator(&self) -> Indicator {
        Indicator { style: self.p.seconds_indicator.clone(), second: self.now.second(), accent: self.accent, scale: self.p.scale }
    }
}

/// The optional bar, segments or dots that count the seconds.
pub(crate) struct Indicator { style: String, second: u32, accent: Rgba, scale: f64 }

impl Indicator {
    pub fn draw(&self, c: &mut Canvas, x: f64, w: f64, y: f64) {
        let (s, lit, dark) = (self.scale, self.accent, self.accent.alpha(0.18));
        let progress = (self.second + 1) as f64 / 60.0;
        match self.style.as_str() {
            "Bar" => {
                let h = 2.5 * s;
                c.round_rect(x, y, w, h, h / 2.0, dark);
                c.round_rect(x, y, w * progress, h, h / 2.0, lit);
                c.circle(x + w * progress, y + h / 2.0, 3.2 * s, lit);
            }
            "Segments" => {
                let (count, gap) = (30, 3.0 * s);
                let segment = (w - gap * (count - 1) as f64) / count as f64;
                for k in 0..count {
                    let on = (k as f64) < (progress * count as f64).ceil();
                    c.rect(x + k as f64 * (segment + gap), y, segment.max(1.0), 5.0 * s, if on { lit } else { dark });
                }
            }
            "Dots" => {
                for k in 0..60 {
                    let r = if k == self.second { 2.6 } else { 1.3 } * s;
                    c.circle(x + w * (k as f64 + 0.5) / 60.0, y + 3.0 * s, r, if k <= self.second { lit } else { dark });
                }
            }
            _ => {}
        }
    }
}

/// A laid-out clock, ready to paint at any scale.
pub struct Scene {
    extent: Extent,
    clock: Vec<Draw>,
    panels: Vec<Draw>,
    /// A wider calendar or weather panel below centres the clock above it.
    shift: f64,
    p: Preferences,
    accent: Rgba,
}

impl Scene {
    pub fn new(fonts: &Rc<Fonts>, p: &Preferences, now: NaiveDateTime, culture: &Culture, forecast: Forecast) -> Scene {
        let main = p.font_size * p.scale;
        let text = Rgba::hex(&p.text_color);
        let accent = if p.use_accent { Rgba::hex(&p.accent_color) } else { text };
        let boxed = p.background != "Transparent" || p.frame != "None";
        let glow = if p.glow { glow_radius(p) * 0.7 } else { 0.0 };
        let padding = (if boxed { 30.0 } else { 12.0 } * p.scale).max(glow);
        let ctx = Ctx {
            p, now, culture, fonts, font: fonts.get(&p.font, fonts::weight(&p.font_weight)), main, padding, text, accent,
            dim: (p.blink_separator && now.second() % 2 == 1).then(|| text.alpha(0.22)),
        };

        let mut clock: Vec<Draw> = Vec::new();
        let (mut y, mut width) = (padding, 0.0f64);
        let zone = if p.show_zone { format::zone_tag(now) } else { String::new() };
        if !p.caption.is_empty() || !zone.is_empty() {
            let kind = ctx.kind(main * 0.15, 0.0);
            let caption = p.caption.to_uppercase();
            let between = if !caption.is_empty() && !zone.is_empty() { kind.size * 3.0 } else { 0.0 };
            width = kind.width(&caption) + kind.width(&zone) + between;
            let (top, size) = (y, kind.size);
            clock.push(Box::new(move |c, e| {
                kind.draw(c, &caption, padding, top, accent, None);
                kind.draw(c, &zone, padding + e.clock - kind.width(&zone), top, accent.alpha(0.7), None);
            }));
            y += size * 2.0;
        }

        let part = layouts::layout(&ctx, y);
        clock.push(part.draw);
        width = width.max(part.width);
        y = part.bottom;

        let mut stack = panels::Stack { clock: width, width, shift: 0.0, bottom: y, panels: Vec::new() };
        if p.show_calendar { panels::calendar(&ctx, &mut stack); }
        if p.show_weather { panels::weather(&ctx, &mut stack, forecast); }
        Scene {
            extent: Extent { width: (stack.width + padding * 2.0 - 0.02).ceil(), height: (stack.bottom + padding - 0.02).ceil(), clock: stack.clock },
            shift: stack.shift,
            panels: stack.finish(),
            clock,
            p: p.clone(),
            accent,
        }
    }

    /// Width and height in the clock's own units.
    pub fn size(&self) -> (f64, f64) { (self.extent.width, self.extent.height) }

    /// Paints with premultiplied alpha; `scale` is display pixels per unit.
    pub fn paint(&self, scale: f32) -> Option<Pixmap> {
        let (p, &Extent { width, height, .. }) = (&self.p, &self.extent);
        let mut out = Canvas::new(width, height, scale)?;
        let radius = (p.corner_radius * p.scale).min(width.min(height) / 2.0);
        let card = (0.5, 0.5, width - 1.0, height - 1.0);
        if p.background != "Transparent" {
            out.round_rect(card.0, card.1, card.2, card.3, radius, Rgba::hex(&p.surface_color).alpha(p.background_opacity));
            if p.background == "Card" && p.frame == "None" {
                if let Some(edge) = crate::canvas::rounded(card.0, card.1, card.2, card.3, radius) {
                    out.stroke(&edge, Pen::new(Rgba(235, 235, 235, 44), 1.0));
                }
            }
        }
        let paint_ink = |c: &mut Canvas| {
            self.frame(c, card, radius);
            c.with(Transform::from_translate(self.shift as f32, 0.0), |c| self.clock.iter().for_each(|d| d(c, &self.extent)));
            self.panels.iter().for_each(|d| d(c, &self.extent));
        };
        if p.glow {
            // Only a glow needs the text on a layer of its own.
            let mut ink = Canvas::new(width, height, scale)?;
            paint_ink(&mut ink);
            out.compose(&ink, Some((self.accent.alpha(0.45 + 0.55 * p.glow_strength), glow_radius(p))));
        } else {
            paint_ink(&mut out);
        }
        if p.scanlines && p.background != "Transparent" {
            let step = p.scale.max(1.0);
            out.scanlines(card, radius, width, height, 3.0 * step, Pen::new(Rgba(0, 0, 0, 46), step));
        }
        out.fade(p.opacity);
        Some(out.pixels)
    }

    fn frame(&self, c: &mut Canvas, card: (f64, f64, f64, f64), radius: f64) {
        let (s, w, h, accent) = (self.p.scale, self.extent.width, self.extent.height, self.accent);
        if self.p.frame == "Outline" {
            let d = 0.6 * s;
            if let Some(path) = crate::canvas::rounded(card.0 + d, card.1 + d, card.2 - 2.0 * d, card.3 - 2.0 * d, radius) {
                c.stroke(&path, Pen::new(accent.alpha(0.75), 1.2 * s));
            }
        } else if self.p.frame == "Brackets" {
            let length = (22.0 * s).min(w.min(h) / 3.0);
            let thick = 1.6 * s;
            let i = thick / 2.0 + 0.5;
            let pen = Pen::new(accent, thick).cap(LineCap::Square);
            for (x, y, dx, dy) in [(i, i, 1.0, 1.0), (w - i, i, -1.0, 1.0), (i, h - i, 1.0, -1.0), (w - i, h - i, -1.0, -1.0)] {
                c.polyline(&[(x + dx * length, y), (x, y), (x, y + dy * length)], pen);
            }
            // Fine tick marks along the top and bottom edges.
            let tick = Pen::new(accent.alpha(0.4), (0.8 * s).max(0.75));
            for k in 1..8 {
                let x = length * 1.6 + (w - length * 3.2) * k as f64 / 8.0;
                c.line(x, i, x, i + 4.0 * s, tick);
                c.line(x, h - i, x, h - i - 4.0 * s, tick);
            }
        }
    }
}

fn glow_radius(p: &Preferences) -> f64 { (6.0 + 34.0 * p.glow_strength) * p.scale }
