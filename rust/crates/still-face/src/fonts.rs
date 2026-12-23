//! Bundled fonts, their stand-ins for the Windows fonts presets name, and installed fonts.
//!
//! Installed fonts are found by asking fontconfig, so the clock never holds a font list in memory,
//! and font files are mapped rather than read.
use std::{cell::RefCell, collections::HashMap, ops::Deref, process::Command, rc::Rc};
use tiny_skia::{Path, PathBuilder};
use ttf_parser::{Face, GlyphId, OutlineBuilder, Tag};

pub const SANS: &str = "Inter";
pub const DIN: &str = "Barlow";
pub const SCRIPT: &str = "Kaushan Script";
pub const MONO: &str = "Share Tech Mono";
pub const ROUND: &str = "Quicksand";
pub const WIDE: &str = "Michroma";
pub const BUNDLED: [&str; 6] = [SANS, DIN, SCRIPT, MONO, ROUND, WIDE];

macro_rules! bundled { ($($family:expr, $weight:expr, $file:expr;)*) => {
    static FILES: &[(&str, u16, &[u8])] = &[$(($family, $weight, include_bytes!(concat!("../../../assets/fonts/", $file, ".ttf")))),*];
} }
bundled! {
    SANS, 100, "Inter-Thin"; SANS, 300, "Inter-Light"; SANS, 400, "Inter-Regular"; SANS, 500, "Inter-Medium"; SANS, 600, "Inter-SemiBold"; SANS, 700, "Inter-Bold";
    DIN, 100, "Barlow-Thin"; DIN, 300, "Barlow-Light"; DIN, 400, "Barlow-Regular"; DIN, 600, "Barlow-SemiBold"; DIN, 700, "Barlow-Bold";
    ROUND, 400, "Quicksand-Regular"; ROUND, 500, "Quicksand-Medium"; ROUND, 700, "Quicksand-Bold";
    SCRIPT, 400, "KaushanScript-Regular"; MONO, 400, "ShareTechMono-Regular"; WIDE, 400, "Michroma-Regular";
}

/// The bundled equivalent of a font Still cannot ship.
fn substitute(font: &str) -> Option<&'static str> {
    Some(match font.to_ascii_lowercase().as_str() {
        "segoe ui variable display" | "segoe ui variable text" | "segoe ui" | "segoe ui light" => SANS,
        "bahnschrift" => DIN,
        "anurati" => WIDE,
        "segoe script" | "ink free" | "segoe print" | "gabriola" | "lucida handwriting" | "brush script mt" | "mistral" => SCRIPT,
        "cascadia mono" | "cascadia code" | "consolas" => MONO,
        _ => return None,
    })
}

pub fn weight(name: &str) -> u16 {
    match name { "Thin" => 100, "Regular" => 400, "Medium" => 500, "SemiBold" => 600, "Bold" => 700, _ => 300 }
}

enum Data {
    Bundled(&'static [u8]),
    Mapped(memmap2::Mmap),
}
impl Deref for Data {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        match self { Data::Bundled(d) => d, Data::Mapped(m) => m }
    }
}

/// One font file at one weight. Measurements are fractions of the text size.
pub struct Font {
    data: Data,
    index: u32,
    weight: u16,
    /// Thicken a regular font that was asked to be bold.
    embolden: bool,
    pub ascent: f64,
    pub height: f64,
    advances: RefCell<HashMap<char, Option<(u16, f32)>>>,
}

impl Font {
    fn new(data: Data, index: u32, weight: u16, embolden: bool) -> Option<Self> {
        let mut font = Font { data, index, weight, embolden, ascent: 0.0, height: 0.0, advances: RefCell::default() };
        let face = font.face()?;
        let em = face.units_per_em() as f64;
        let (up, down, gap) = (face.ascender() as f64 / em, face.descender() as f64 / em, face.line_gap() as f64 / em);
        font.ascent = up;
        font.height = up - down + gap;
        Some(font)
    }

    fn face(&self) -> Option<Face<'_>> {
        let mut face = Face::parse(&self.data, self.index).ok()?;
        if face.is_variable() {
            face.set_variation(Tag::from_bytes(b"wght"), self.weight as f32);
        }
        Some(face)
    }

    /// The glyph for a character and its width; `None` when the font lacks it.
    fn glyph(&self, c: char) -> Option<(u16, f64)> {
        let mut cache = self.advances.borrow_mut();
        let found = *cache.entry(c).or_insert_with(|| {
            let face = self.face()?;
            let id = face.glyph_index(c)?;
            Some((id.0, face.glyph_hor_advance(id).unwrap_or(0) as f32 / face.units_per_em() as f32))
        });
        found.map(|(id, w)| (id, w as f64))
    }

    /// Outlines of positioned glyphs, with `x`,`y` on the baseline.
    fn outline(&self, glyphs: &[(u16, f64, f64)], size: f64) -> Option<Path> {
        let face = self.face()?;
        let mut pen = Outline { path: PathBuilder::new(), x: 0.0, y: 0.0, scale: (size / face.units_per_em() as f64) as f32 };
        for &(id, x, y) in glyphs {
            (pen.x, pen.y) = (x as f32, y as f32);
            face.outline_glyph(GlyphId(id), &mut pen);
        }
        pen.path.finish()
    }

    /// Extra outline width for simulated bold, following Skia's rule.
    fn extra(&self, size: f64) -> f64 {
        if !self.embolden { return 0.0; }
        size * (1.0 / 24.0 + (size.clamp(9.0, 36.0) - 9.0) / 27.0 * (1.0 / 32.0 - 1.0 / 24.0))
    }
}

struct Outline { path: PathBuilder, x: f32, y: f32, scale: f32 }
impl OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) { self.path.move_to(self.x + x * self.scale, self.y - y * self.scale) }
    fn line_to(&mut self, x: f32, y: f32) { self.path.line_to(self.x + x * self.scale, self.y - y * self.scale) }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        let s = self.scale;
        self.path.quad_to(self.x + a * s, self.y - b * s, self.x + x * s, self.y - y * s)
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        let s = self.scale;
        self.path.cubic_to(self.x + a * s, self.y - b * s, self.x + c * s, self.y - d * s, self.x + x * s, self.y - y * s)
    }
    fn close(&mut self) { self.path.close() }
}

/// Text ready to draw: an outline positioned at the origin of its baseline.
pub struct Shape {
    pub path: Option<Path>,
    pub width: f64,
    pub embolden: f64,
}

type Fallbacks = HashMap<(char, u16), Option<Rc<Font>>>;

/// Finds fonts and remembers the few in use.
#[derive(Default)]
pub struct Fonts {
    loaded: RefCell<HashMap<(String, u16), Rc<Font>>>,
    installed: RefCell<HashMap<String, bool>>,
    fallbacks: RefCell<Fallbacks>,
}

impl Fonts {
    pub fn new() -> Self { Self::default() }

    /// Forgets fonts that are no longer used after a change of look.
    pub fn clear(&self) {
        self.loaded.borrow_mut().clear();
        self.fallbacks.borrow_mut().clear();
    }

    fn is_installed(&self, font: &str) -> bool {
        *self.installed.borrow_mut().entry(font.to_lowercase()).or_insert_with(|| {
            query("fc-list", &["-f", "%{family}\n", &format!(":family={}", escape(font))])
                .lines().flat_map(|l| l.split(',')).any(|f| f.trim().eq_ignore_ascii_case(font))
        })
    }

    /// The font a saved name is drawn with, as shown in Settings: Bahnschrift becomes Barlow.
    pub fn display_name(&self, font: &str) -> String {
        match substitute(font) {
            Some(s) if !self.is_installed(font) => s.into(),
            _ => font.into(),
        }
    }

    pub fn get(&self, family: &str, weight: u16) -> Rc<Font> {
        let key = (family.to_string(), weight);
        if let Some(font) = self.loaded.borrow().get(&key) {
            return font.clone();
        }
        let name = self.display_name(family);
        let font = bundled(&name, weight)
            .or_else(|| if self.is_installed(&name) { system(&format!("{}:weight={}", escape(&name), fc_weight(weight)), weight) } else { None })
            .or_else(|| bundled(SANS, weight))
            .map(Rc::new)
            .expect("the bundled Inter font is valid");
        self.loaded.borrow_mut().insert(key, font.clone());
        font
    }

    /// Any installed font with this character, for languages the chosen font does not cover.
    fn fallback(&self, c: char, weight: u16) -> Option<Rc<Font>> {
        if c.is_control() || c.is_whitespace() { return None; }
        self.fallbacks.borrow_mut().entry((c, weight)).or_insert_with(|| {
            system(&format!(":charset={:x}:weight={}", c as u32, fc_weight(weight)), weight).filter(|f| f.glyph(c).is_some()).map(Rc::new)
        }).clone()
    }

    fn resolve(&self, font: &Rc<Font>, c: char) -> (Rc<Font>, u16, f64) {
        if let Some((id, w)) = font.glyph(c) {
            return (font.clone(), id, w);
        }
        match self.fallback(c, font.weight) {
            Some(other) => { let (id, w) = other.glyph(c).unwrap_or((0, 0.0)); (other, id, w) }
            None => (font.clone(), 0, if c.is_control() { 0.0 } else { 0.5 }),
        }
    }

    pub fn advance(&self, font: &Rc<Font>, c: char) -> f64 {
        self.resolve(font, c).2
    }

    /// Widest digit, so changing numbers never move their neighbours.
    pub fn digit(&self, font: &Rc<Font>) -> f64 {
        ('0'..='9').map(|c| self.advance(font, c)).fold(0.0, f64::max)
    }

    pub fn glyph(&self, font: &Rc<Font>, c: char, size: f64) -> Shape {
        let (font, id, w) = self.resolve(font, c);
        let missing = id == 0 && (c.is_whitespace() || c.is_control());
        Shape { path: if missing { None } else { font.outline(&[(id, 0.0, 0.0)], size) }, width: w * size, embolden: font.extra(size) }
    }

    /// A whole word with the font's own joins and kerning, as handwriting needs.
    pub fn word(&self, font: &Rc<Font>, text: &str, size: f64) -> Shape {
        let shaped = (|| {
            if text.chars().any(|c| font.glyph(c).is_none()) { return None; }
            let mut face = rustybuzz::Face::from_slice(&font.data, font.index)?;
            if face.is_variable() { face.set_variation(Tag::from_bytes(b"wght"), font.weight as f32); }
            let unit = size / face.units_per_em() as f64;
            let mut buffer = rustybuzz::UnicodeBuffer::new();
            buffer.push_str(text);
            let out = rustybuzz::shape(&face, &[], buffer);
            let mut x = 0.0;
            let glyphs: Vec<_> = out.glyph_infos().iter().zip(out.glyph_positions()).map(|(g, p)| {
                let at = (g.glyph_id as u16, x + p.x_offset as f64 * unit, -(p.y_offset as f64) * unit);
                x += p.x_advance as f64 * unit;
                at
            }).collect();
            Some(Shape { path: font.outline(&glyphs, size), width: x, embolden: font.extra(size) })
        })();
        shaped.unwrap_or_else(|| {
            // Mixed or missing glyphs: draw character by character with fallback fonts.
            let mut path = PathBuilder::new();
            let mut x = 0.0;
            for c in text.chars() {
                let g = self.glyph(font, c, size);
                if let Some(p) = g.path.and_then(|p| p.transform(tiny_skia::Transform::from_translate(x as f32, 0.0))) { path.push_path(&p); }
                x += g.width;
            }
            Shape { path: path.finish(), width: x, embolden: font.extra(size) }
        })
    }

    /// Distance from the top of the line box to visible ink, and the ink's height, as fractions of size.
    pub fn ink(&self, font: &Rc<Font>, sample: char) -> (f64, f64) {
        match self.glyph(font, sample, 1000.0).path {
            Some(p) => (font.ascent + p.bounds().top() as f64 / 1000.0, p.bounds().height() as f64 / 1000.0),
            None => (0.0, 0.7),
        }
    }
}

/// Every font to offer: `first`, the bundled ones, then installed families in order.
pub fn choices(first: &[&str]) -> Vec<String> {
    let mut installed: Vec<String> = query("fc-list", &["-f", "%{family[0]}\n"]).lines().map(|l| l.trim().replace('\\', "")).filter(|l| !l.is_empty() && !l.starts_with('.')).collect();
    installed.sort_by_key(|f| f.to_lowercase());
    let mut out: Vec<String> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for name in first.iter().chain(&BUNDLED).map(|s| s.to_string()).chain(installed) {
        if seen.insert(name.to_lowercase()) { out.push(name); }
    }
    out
}

fn bundled(family: &str, wanted: u16) -> Option<Font> {
    // The nearest weight; on a tie, the lighter for light text and the heavier for bold.
    let (_, actual, data) = FILES.iter().filter(|f| f.0.eq_ignore_ascii_case(family))
        .min_by_key(|f| (f.1.abs_diff(wanted), if wanted >= 500 { 1000 - f.1 } else { f.1 }))?;
    Font::new(Data::Bundled(data), 0, *actual, wanted >= 600 && *actual < 600)
}

fn system(pattern: &str, wanted: u16) -> Option<Font> {
    let answer = query("fc-match", &["-f", "%{file}\t%{index}\t%{weight}", pattern]);
    let mut fields = answer.split('\t');
    let file = std::fs::File::open(fields.next()?).ok()?;
    let index = fields.next()?.parse::<i64>().ok()? as u32 & 0xffff;
    let actual: f64 = fields.next().and_then(|w| w.parse().ok()).unwrap_or(80.0);
    // SAFETY: font files are replaced, not rewritten in place, by package managers and font tools.
    let map = unsafe { memmap2::Mmap::map(&file) }.ok()?;
    let variable = Face::parse(&map, index).ok()?.is_variable();
    Font::new(Data::Mapped(map), index, wanted, !variable && wanted >= 600 && actual < 180.0)
}

fn fc_weight(css: u16) -> u16 {
    match css { ..=100 => 0, 101..=300 => 50, 301..=400 => 80, 401..=500 => 100, 501..=600 => 180, _ => 200 }
}

/// Font names may contain characters fontconfig treats as syntax.
fn escape(name: &str) -> String {
    name.chars().flat_map(|c| if matches!(c, '\\' | '-' | ':' | ',') { vec!['\\', c] } else { vec![c] }).collect()
}

fn query(program: &str, args: &[&str]) -> String {
    Command::new(program).args(args).stderr(std::process::Stdio::null()).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()
}

/// The font files built into Still, for windows that draw their own text.
pub fn files() -> impl Iterator<Item = &'static [u8]> { FILES.iter().map(|f| f.2) }
