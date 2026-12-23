//! A small drawing surface over tiny-skia, in the clock's own units.
use tiny_skia::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba(pub u8, pub u8, pub u8, pub u8);

impl Rgba {
    pub const BLACK: Rgba = Rgba(0, 0, 0, 255);
    pub const WHITE: Rgba = Rgba(255, 255, 255, 255);

    /// Reads a normalized "#RRGGBB"; anything else is black.
    pub fn hex(s: &str) -> Self {
        let v = s.get(1..7).and_then(|h| u32::from_str_radix(h, 16).ok()).unwrap_or(0);
        Rgba((v >> 16) as u8, (v >> 8) as u8, v as u8, 255)
    }
    pub fn alpha(self, a: f64) -> Self {
        Rgba(self.0, self.1, self.2, (a * 255.0).clamp(0.0, 255.0) as u8)
    }
    pub fn mix(self, to: Rgba, t: f64) -> Self {
        let m = |a: u8, b: u8| (a as f64 + (b as f64 - a as f64) * t) as u8;
        Rgba(m(self.0, to.0), m(self.1, to.1), m(self.2, to.2), 255)
    }
    fn paint(self) -> Paint<'static> {
        let mut p = Paint::default();
        p.set_color_rgba8(self.0, self.1, self.2, self.3);
        p
    }
}

#[derive(Clone, Copy)]
pub struct Pen {
    pub color: Rgba,
    pub width: f64,
    pub cap: LineCap,
}

impl Pen {
    pub fn new(color: Rgba, width: f64) -> Self {
        Pen { color, width, cap: LineCap::Butt }
    }
    pub fn cap(self, cap: LineCap) -> Self {
        Pen { cap, ..self }
    }
}

pub struct Canvas {
    pub pixels: Pixmap,
    transform: Transform,
}

impl Canvas {
    /// `None` when the size is zero or absurdly large.
    pub fn new(width: f64, height: f64, scale: f32) -> Option<Self> {
        let px = |v: f64| (v * scale as f64 - 1e-4).ceil().max(1.0) as u32;
        Some(Canvas { pixels: Pixmap::new(px(width), px(height))?, transform: Transform::from_scale(scale, scale) })
    }

    /// Draws `f` with `t` applied inside the current transform.
    pub fn with(&mut self, t: Transform, f: impl FnOnce(&mut Self)) {
        let outer = self.transform;
        self.transform = outer.pre_concat(t);
        f(self);
        self.transform = outer;
    }

    pub fn fill(&mut self, path: &Path, color: Rgba) {
        self.pixels.fill_path(path, &color.paint(), FillRule::Winding, self.transform, None);
    }

    /// Fills text. Edges are lifted slightly, as desktop text renderers do, so thin strokes stay legible.
    pub fn text(&mut self, path: &Path, embolden: f64, color: Rgba) {
        let mut t = self.transform;
        let luminance = (0.2126 * color.0 as f32 + 0.7152 * color.1 as f32 + 0.0722 * color.2 as f32) / 255.0;
        let gamma = 1.0 - 0.38 * luminance;
        // Upright text sits on whole pixels, which keeps its horizontal strokes sharp.
        if t.kx == 0.0 && t.ky == 0.0 { t.ty = t.ty.round(); }
        let Some(bounds) = path.clone().transform(t).map(|p| p.bounds()) else { return };
        let edge = (embolden as f32 * t.sx.abs().max(t.sy.abs())).ceil() + 1.0;
        let (x0, y0) = ((bounds.left() - edge).floor().max(0.0), (bounds.top() - edge).floor().max(0.0));
        let x1 = (bounds.right() + edge).ceil().min(self.pixels.width() as f32);
        let y1 = (bounds.bottom() + edge).ceil().min(self.pixels.height() as f32);
        if x1 <= x0 || y1 <= y0 { return; }
        let Some(mut glyph) = Pixmap::new((x1 - x0) as u32, (y1 - y0) as u32) else { return };
        let local = t.post_translate(-x0, -y0);
        glyph.fill_path(path, &Rgba::WHITE.paint(), FillRule::Winding, local, None);
        if embolden > 0.0 {
            glyph.stroke_path(path, &Rgba::WHITE.paint(), &Stroke { width: embolden as f32, ..Stroke::default() }, local, None);
        }
        for px in glyph.pixels_mut() {
            let a = px.alpha();
            if a > 0 {
                let lifted = (a as f32 / 255.0).powf(gamma) * color.3 as f32;
                *px = ColorU8::from_rgba(color.0, color.1, color.2, lifted.round() as u8).premultiply();
            }
        }
        self.pixels.draw_pixmap(x0 as i32, y0 as i32, glyph.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    }

    pub fn stroke(&mut self, path: &Path, pen: Pen) {
        let stroke = Stroke { width: pen.width as f32, line_cap: pen.cap, line_join: if pen.cap == LineCap::Round { LineJoin::Round } else { LineJoin::Miter }, ..Stroke::default() };
        self.pixels.stroke_path(path, &pen.color.paint(), &stroke, self.transform, None);
    }

    pub fn rect(&mut self, x: f64, y: f64, w: f64, h: f64, color: Rgba) {
        self.round_rect(x, y, w, h, 0.0, color);
    }

    pub fn round_rect(&mut self, x: f64, y: f64, w: f64, h: f64, r: f64, color: Rgba) {
        if let Some(path) = rounded(x, y, w, h, r) {
            self.fill(&path, color);
        }
    }

    pub fn line(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, pen: Pen) {
        self.polyline(&[(x0, y0), (x1, y1)], pen);
    }

    pub fn polyline(&mut self, points: &[(f64, f64)], pen: Pen) {
        let mut b = PathBuilder::new();
        for (i, &(x, y)) in points.iter().enumerate() {
            if i == 0 { b.move_to(x as f32, y as f32) } else { b.line_to(x as f32, y as f32) }
        }
        if let Some(path) = b.finish() {
            self.stroke(&path, pen);
        }
    }

    pub fn circle(&mut self, x: f64, y: f64, r: f64, color: Rgba) {
        if let Some(path) = PathBuilder::from_circle(x as f32, y as f32, r as f32) {
            self.fill(&path, color);
        }
    }

    /// Draws an image's alpha channel in one colour, area-averaged so large icons shrink cleanly.
    pub fn tinted(&mut self, icon: &Pixmap, color: Rgba, x: f64, y: f64, size: f64) {
        let (sx, sy) = (self.transform.sx as f64, self.transform.sy as f64);
        let side = (size * sx).round().max(1.0) as u32;
        let Some(mut small) = Pixmap::new(side, side) else { return };
        let (w, h) = (icon.width() as f64, icon.height() as f64);
        let source = icon.pixels();
        for (i, out) in small.pixels_mut().iter_mut().enumerate() {
            let (px, py) = ((i as u32 % side) as f64, (i as u32 / side) as f64);
            let (x0, x1) = (px * w / side as f64, (px + 1.0) * w / side as f64);
            let (y0, y1) = (py * h / side as f64, (py + 1.0) * h / side as f64);
            let mut sum = 0.0;
            for yy in y0 as usize..(y1.ceil() as usize).min(h as usize) {
                let wy = (y1.min(yy as f64 + 1.0) - y0.max(yy as f64)).max(0.0);
                for xx in x0 as usize..(x1.ceil() as usize).min(w as usize) {
                    let wx = (x1.min(xx as f64 + 1.0) - x0.max(xx as f64)).max(0.0);
                    sum += source[yy * w as usize + xx].alpha() as f64 * wx * wy;
                }
            }
            let a = sum / ((x1 - x0) * (y1 - y0)) / 255.0 * color.3 as f64;
            *out = ColorU8::from_rgba(color.0, color.1, color.2, a.round().clamp(0.0, 255.0) as u8).premultiply();
        }
        let at = Transform::from_translate((x * sx) as f32 + self.transform.tx, (y * sy) as f32 + self.transform.ty);
        let paint = PixmapPaint { quality: FilterQuality::Bilinear, ..PixmapPaint::default() };
        self.pixels.draw_pixmap(0, 0, small.as_ref(), &paint, at, None);
    }

    /// Horizontal dark lines clipped to a rounded card.
    pub fn scanlines(&mut self, card: (f64, f64, f64, f64), r: f64, width: f64, height: f64, step: f64, pen: Pen) {
        let Some(mut mask) = Mask::new(self.pixels.width(), self.pixels.height()) else { return };
        let Some(clip) = rounded(card.0, card.1, card.2, card.3, r) else { return };
        mask.fill_path(&clip, FillRule::Winding, true, self.transform);
        let stroke = Stroke { width: pen.width as f32, ..Stroke::default() };
        let mut y = 1.0;
        while y < height {
            let mut b = PathBuilder::new();
            b.move_to(0.0, y as f32);
            b.line_to(width as f32, y as f32);
            if let Some(path) = b.finish() {
                self.pixels.stroke_path(&path, &pen.color.paint(), &stroke, self.transform, Some(&mask));
            }
            y += step;
        }
    }

    /// Lays `ink` over this canvas with a soft coloured halo behind it.
    pub fn compose(&mut self, ink: &Canvas, glow: Option<(Rgba, f64)>) {
        if let Some((color, radius)) = glow {
            let sigma = 0.288675 * radius * self.transform.sx as f64 + 0.5;
            if let Some(halo) = halo(&ink.pixels, color, sigma) {
                self.pixels.draw_pixmap(0, 0, halo.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
            }
        }
        self.pixels.draw_pixmap(0, 0, ink.pixels.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    }

    pub fn fade(&mut self, opacity: f64) {
        if opacity < 1.0 {
            for byte in self.pixels.data_mut() {
                *byte = (*byte as f64 * opacity).round() as u8;
            }
        }
    }
}

/// The alpha of `ink`, blurred by three box passes (close to a Gaussian) and coloured.
fn halo(ink: &Pixmap, color: Rgba, sigma: f64) -> Option<Pixmap> {
    let (w, h) = (ink.width() as usize, ink.height() as usize);
    let mut a: Vec<f32> = ink.pixels().iter().map(|p| p.alpha() as f32).collect();
    let mut b = vec![0.0; a.len()];
    let r = (((sigma * sigma * 4.0 + 1.0).sqrt() - 1.0) / 2.0).round().max(1.0) as usize;
    for _ in 0..3 {
        for y in 0..h {
            blur(&a[y * w..], &mut b[y * w..], w, 1, r);
        }
        for x in 0..w {
            blur(&b[x..], &mut a[x..], h, w, r);
        }
    }
    let mut out = Pixmap::new(w as u32, h as u32)?;
    for (p, v) in out.pixels_mut().iter_mut().zip(&a) {
        *p = ColorU8::from_rgba(color.0, color.1, color.2, (v * color.3 as f32 / 255.0).round() as u8).premultiply();
    }
    Some(out)
}

/// One box pass over `n` values spaced `step` apart; outside is empty.
fn blur(from: &[f32], to: &mut [f32], n: usize, step: usize, r: usize) {
    let mut sum: f32 = (0..r.min(n)).map(|i| from[i * step]).sum();
    for i in 0..n {
        if i + r < n { sum += from[(i + r) * step]; }
        if i > r { sum -= from[(i - r - 1) * step]; }
        to[i * step] = sum.max(0.0) / (2 * r + 1) as f32;
    }
}

pub fn rounded(x: f64, y: f64, w: f64, h: f64, r: f64) -> Option<Path> {
    let (x, y, w, h) = (x as f32, y as f32, w as f32, h as f32);
    let r = (r as f32).min(w / 2.0).min(h / 2.0);
    if r <= 0.0 {
        return Some(PathBuilder::from_rect(Rect::from_xywh(x, y, w, h)?));
    }
    let k = r * 0.447_715_24;
    let (right, bottom) = (x + w, y + h);
    let mut b = PathBuilder::new();
    b.move_to(x + r, y);
    b.line_to(right - r, y);
    b.cubic_to(right - k, y, right, y + k, right, y + r);
    b.line_to(right, bottom - r);
    b.cubic_to(right, bottom - k, right - k, bottom, right - r, bottom);
    b.line_to(x + r, bottom);
    b.cubic_to(x + k, bottom, x, bottom - k, x, bottom - r);
    b.line_to(x, y + r);
    b.cubic_to(x, y + k, x + k, y, x + r, y);
    b.close();
    b.finish()
}

fn about(t: Transform, x: f64, y: f64) -> Transform {
    Transform::from_translate(x as f32, y as f32).pre_concat(t).pre_translate(-x as f32, -y as f32)
}
pub fn rotate(degrees: f64, x: f64, y: f64) -> Transform {
    about(Transform::from_rotate(degrees as f32), x, y)
}
pub fn stretch(sx: f64, x: f64) -> Transform {
    about(Transform::from_scale(sx as f32, 1.0), x, 0.0)
}
