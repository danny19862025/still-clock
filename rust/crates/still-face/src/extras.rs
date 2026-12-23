//! Small pictures around the clock: the resize handle, right-click menu, app icon and documentation stage.
use crate::{canvas::{rounded, Canvas, Pen, Rgba}, fonts::{self, Fonts}, text::Type, Scene};
use std::rc::Rc;
use still_core::palette::{DARK, LIGHT};
use tiny_skia::{LineCap, PathBuilder, Pixmap, PixmapPaint, Transform};

/// Draws the corner triangle that resizes the clock, inside a square `side` pixels wide.
pub fn grip(pixels: &mut Pixmap, side: f64) {
    let (right, bottom) = (pixels.width() as f32 - 3.0, pixels.height() as f32 - 3.0);
    let length = side as f32 * 0.5;
    let mut b = PathBuilder::new();
    b.move_to(right, bottom - length);
    b.line_to(right, bottom);
    b.line_to(right - length, bottom);
    b.close();
    let mut paint = tiny_skia::Paint::default();
    paint.set_color_rgba8(232, 169, 44, 204);
    if let Some(path) = b.finish() { pixels.fill_path(&path, &paint, tiny_skia::FillRule::Winding, Transform::identity(), None); }
}

/// The app icon: clock hands in a plain ring on a flat tile.
pub fn app_icon(size: u32) -> Option<Pixmap> {
    let mut c = Canvas::new(64.0, 64.0, size as f32 / 64.0)?;
    let (tile, white, amber) = (Rgba::hex("#2A2A2A"), Rgba::hex("#F1F1F0"), Rgba::hex("#E8A92C"));
    c.round_rect(0.0, 0.0, 64.0, 64.0, 14.0, tile);
    if let Some(ring) = PathBuilder::from_circle(32.0, 32.0, 19.0) { c.stroke(&ring, Pen::new(white, 4.0)); }
    c.line(32.0, 32.0, 32.0, 20.0, Pen::new(white, 4.0).cap(LineCap::Round));
    c.line(32.0, 32.0, 41.0, 32.0, Pen::new(amber, 4.0).cap(LineCap::Round));
    Some(c.pixels)
}

/// The clock on a flat backdrop, standing in for a wallpaper.
pub fn on_stage(scene: &Scene, color: &str, margin: f64, scale: f32) -> Option<Pixmap> {
    let (w, h) = scene.size();
    let mut c = Canvas::new(w + margin * 2.0, h + margin * 2.0, scale)?;
    c.rect(0.0, 0.0, w + margin * 2.0, h + margin * 2.0, Rgba::hex(color));
    let at = (margin * scale as f64).round() as i32;
    c.pixels.draw_pixmap(at, at, scene.paint(scale)?.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    Some(c.pixels)
}

/// The clock's right-click menu.
pub struct Menu { kind: Type, items: Vec<String>, width: f64, scale: f64, light: bool }

const ROW: f64 = 32.0;
const EDGE: f64 = 5.0;

impl Menu {
    pub fn new(fonts: &Rc<Fonts>, items: &[&str], scale: f64, light: bool) -> Self {
        let kind = Type::new(fonts, &fonts.get(fonts::SANS, 400), 14.0, 0.0, 0.0);
        let width = kind.widest(items) + 44.0 + EDGE * 2.0;
        Menu { kind, items: items.iter().map(|s| s.to_string()).collect(), width, scale, light }
    }
    pub fn len(&self) -> usize { self.items.len() }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }
    fn height(&self) -> f64 { ROW * self.items.len() as f64 + EDGE * 2.0 }
    /// Size in display pixels.
    pub fn size(&self) -> (u32, u32) { ((self.width * self.scale).ceil() as u32, (self.height() * self.scale).ceil() as u32) }
    pub fn item_at(&self, x: f64, y: f64) -> Option<usize> {
        let row = (y / self.scale - EDGE) / ROW;
        (x >= 0.0 && x < self.width * self.scale && row >= 0.0 && row < self.items.len() as f64).then_some(row as usize)
    }
    pub fn paint(&self, hover: Option<usize>) -> Option<Pixmap> {
        let palette = if self.light { &LIGHT } else { &DARK };
        let mut c = Canvas::new(self.width, self.height(), self.scale as f32)?;
        c.round_rect(0.0, 0.0, self.width, self.height(), 6.0, Rgba::hex(palette.control));
        if let Some(edge) = rounded(0.5, 0.5, self.width - 1.0, self.height() - 1.0, 6.0) { c.stroke(&edge, Pen::new(Rgba::hex(palette.border), 1.0)); }
        for (i, item) in self.items.iter().enumerate() {
            let y = EDGE + ROW * i as f64;
            if hover == Some(i) { c.round_rect(EDGE, y, self.width - EDGE * 2.0, ROW, 4.0, Rgba::hex(palette.hover)); }
            self.kind.draw(&mut c, item, EDGE + 14.0, y + (ROW - self.kind.line_height()) / 2.0, Rgba::hex(palette.ink), None);
        }
        Some(c.pixels)
    }
}
