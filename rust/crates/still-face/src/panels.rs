//! The optional calendar and weather panels, below the clock or to its right.
use crate::{canvas::{Canvas, Rgba}, face::{Ctx, Draw, Forecast}};
use chrono::{Datelike, NaiveDateTime};
use still_core::{calendar as dates, weather};
use tiny_skia::Pixmap;

type Panel = Box<dyn Fn(&mut Canvas)>;

/// The clock with panels being added around it.
pub(crate) struct Stack {
    pub clock: f64,
    pub width: f64,
    pub shift: f64,
    pub bottom: f64,
    /// Each panel with its left edge, which moves if a wider one is added below.
    pub panels: Vec<(f64, Panel)>,
}

impl Stack {
    /// Finds a panel's top left corner and grows the whole to include it.
    fn place(&mut self, right: bool, pad: f64, w: f64, h: f64, gap: f64) -> (f64, f64) {
        if right {
            let x = pad + self.width + gap;
            let y = pad + ((self.bottom - pad - h) / 2.0).max(0.0);
            self.width += gap + w;
            self.bottom = self.bottom.max(y + h);
            return (x, y);
        }
        let total = self.width.max(w);
        let shift = (total - self.width) / 2.0;
        self.shift += shift;
        for panel in &mut self.panels { panel.0 += shift; }
        self.width = total;
        let y = self.bottom + gap * 0.5;
        self.bottom = y + h;
        (pad + (total - w) / 2.0, y)
    }

    pub fn finish(self) -> Vec<Draw> {
        self.panels.into_iter().map(|(x, draw)| -> Draw {
            Box::new(move |c, _| c.with(tiny_skia::Transform::from_translate(x as f32, 0.0), |c| draw(c)))
        }).collect()
    }
}

/// A month grid, one week, or every day of the month in a row, with today marked.
pub(crate) fn calendar(ctx: &Ctx, stack: &mut Stack) {
    let (p, today) = (ctx.p, ctx.today());
    let first = dates::first_day(p, ctx.culture);
    let size = (ctx.main * 0.17).max(9.0);
    let row_h = size * 1.85;
    let month = format!("{} {}", ctx.culture.month(today), ctx.culture.year(today));
    let strip = p.calendar_style == "Strip";
    let (days, columns, rows, cell, heads, title) = match p.calendar_style.as_str() {
        "Week" => {
            let word = if ctx.culture.is_english() { "Week " } else { "" };
            (dates::week(today, first), 7, 1, size * 2.2, dates::day_initials(first, ctx.culture), format!("{word}{}  ·  {month}", dates::week_number(today)))
        }
        "Strip" => {
            let days = dates::month_days(today);
            let heads = days.iter().map(|&d| dates::initial(ctx.culture.short_day(d), 1)).collect();
            (days, 31, 1, size * 2.05, heads, month)
        }
        _ => (dates::month_grid(today, first), 7, 6, size * 2.2, dates::day_initials(first, ctx.culture), month),
    };
    let title = ctx.case(&title);
    let heads: Vec<String> = heads.iter().map(|h| ctx.case(h)).collect();
    let week_col = if p.week_numbers && !strip { cell } else { 0.0 };
    let width = week_col + cell * columns as f64;
    let head = ctx.kind(size * 1.05, 0.0);
    let (head_top, head_h) = head.ink('8');
    let height = head_h + size * 0.9 + row_h * (rows + 1) as f64;
    let (x, y) = stack.place(p.calendar_placement == "Right", ctx.padding, width, height, ctx.main * 0.32);

    let (body, initials, weeks) = (ctx.kind(size, 0.0), ctx.kind(size * 0.82, 0.0), ctx.kind(size * 0.8, 0.0));
    let (top, ink_h) = body.ink('8');
    let (text, accent) = (ctx.text, ctx.accent);
    let (dim_weekends, others) = (p.dim_weekends, p.other_month_days);
    // Today's number: dark on a light accent, white on a dark or saturated one.
    let luminance = (0.2126 * accent.0 as f64 + 0.7152 * accent.1 as f64 + 0.0722 * accent.2 as f64) / 255.0;
    let on_accent = if luminance > 0.55 { Rgba(5, 8, 15, 255) } else { Rgba::WHITE };
    stack.panels.push((x, Box::new(move |c| {
        head.draw(c, &title, (width - head.width(&title)) / 2.0, y - head_top, accent, None);
        let text_y = |row_top: f64| row_top + (row_h - ink_h) / 2.0 - top;
        let head_y = y + head_h + size * 0.9;
        let grid_y = head_y + row_h;
        let faint = text.alpha(0.2);
        for (i, h) in heads.iter().enumerate() {
            let color = if dates::is_weekend(days[i]) && dim_weekends { faint } else { text.alpha(0.45) };
            initials.draw(c, h, week_col + i as f64 * cell + (cell - initials.width(h)) / 2.0, text_y(head_y), color, None);
        }
        for (i, &day) in days.iter().enumerate() {
            let other = day.month() != today.month();
            if other && !others { continue; }
            let label = day.day().to_string();
            let cx = week_col + (i % columns) as f64 * cell + cell / 2.0;
            let row_top = grid_y + (i / columns) as f64 * row_h;
            let mut color = if other { faint } else if dates::is_weekend(day) && dim_weekends { text.alpha(0.55) } else { text };
            if day == today {
                c.circle(cx, row_top + row_h / 2.0, cell.min(row_h) * 0.46, accent);
                color = on_accent;
            }
            body.draw(c, &label, cx - body.width(&label) / 2.0, text_y(row_top), color, None);
        }
        if week_col > 0.0 {
            for row in 0..rows {
                let number = dates::week_number(days[row * columns + 3]).to_string();
                weeks.draw(c, &number, (week_col - weeks.width(&number)) / 2.0, text_y(grid_y + row as f64 * row_h) + size * 0.1, accent.alpha(0.65), None);
            }
        }
    })));
}

fn icon(name: &str) -> Option<Pixmap> {
    macro_rules! icons { ($($n:literal)*) => { match name { $($n => Some(&include_bytes!(concat!("../../../assets/weather/", $n, ".png"))[..]),)* _ => None } } }
    let data = icons!("clear-day" "clear-night" "cloudy" "drizzle" "fog" "partly-day" "partly-night" "rain" "snow" "storm" "sunrise" "sunset" "wind");
    Pixmap::decode_png(data?).ok()
}

/// Conditions now, sunrise and sunset, and a summary of tonight.
pub(crate) fn weather(ctx: &Ctx, stack: &mut Stack, forecast: Forecast) {
    let (p, s, pad) = (ctx.p, ctx.main, ctx.padding);
    let right = p.weather_placement == "Right";
    let small = ctx.kind(s * 0.16, 0.0);
    let (small_top, small_h) = small.ink('8');
    let (text, soft, accent) = (ctx.text, ctx.text.alpha(0.82), ctx.accent);
    let Some(report) = forecast.report else {
        // No forecast yet: one quiet line instead of the panel.
        let note = if forecast.status.is_empty() { "Loading weather…" } else { forecast.status }.to_string();
        let (x, y) = stack.place(right, pad, small.width(&note), small_h, s * 0.32);
        stack.panels.push((x, Box::new(move |c| small.draw(c, &note, 0.0, y - small_top, soft, None))));
        return;
    };

    let degrees = |t: f64| format!("{:.0}°C", t.round_ties_even() + 0.0);
    let clock = |t: Option<NaiveDateTime>| t.map_or("--".to_string(), |t| {
        if p.hour24 { t.format("%H:%M").to_string() } else { format!("{} {}", t.format("%-I:%M"), ctx.culture.ampm(t)).to_uppercase() }
    });
    let icon_size = s * 0.62;
    let mark = small.size * 1.5;
    let beside = mark + small.size * 0.6;
    let (big, words) = (ctx.kind(s * 0.46, 0.0), ctx.kind(s * 0.19, 0.0));
    let label = s * 0.13;
    let (place_kind, tonight_kind) = (ctx.kind(label, label * 0.12), ctx.kind(label, label * 0.1));
    let ((big_top, big_h), (words_top, words_h), (label_top, label_h)) = (big.ink('8'), words.ink('8'), tonight_kind.ink('8'));
    let place = if p.weather_show_place { weather::short_place(&p.weather_place).to_uppercase() } else { String::new() };
    let temperature = degrees(report.temperature);
    let condition = weather::condition(report.code, report.is_day);

    let head = if place.is_empty() { 0.0 } else { label_h + s * 0.18 };
    let text_x = icon_size + s * 0.14;
    let block = big_h + words_h + s * 0.14;
    let row = icon_size.max(block);
    let temperature_cap = head + (row - block) / 2.0;
    let words_cap = temperature_cap + big_h + s * 0.14;
    let mut width = (text_x + big.width(&temperature).max(words.width(condition))).max(place_kind.width(&place));
    let mut y = head + row + s * 0.2;

    let sun = p.weather_sun.then(|| {
        let (rise, set) = (clock(report.sunrise), clock(report.sunset));
        let set_x = beside + small.width(&rise) + s * 0.3;
        width = width.max(set_x + beside + small.width(&set));
        let at = y;
        y += mark + s * 0.16;
        (at, rise, set, set_x, icon("sunrise"), icon("sunset"))
    });
    let tonight = p.weather_tonight.then(|| {
        let low = report.tonight_low.map_or(String::new(), |t| format!("  ·  Low {}", degrees(t)));
        let summary = format!("{}{low}", weather::condition(report.tonight_code, false));
        let wind = report.tonight_wind.map(|w| format!("{} {:.0} km/h", report.tonight_wind_from, w.round_ties_even()));
        let label_y = y - label_top;
        y += label_h + s * 0.1;
        let summary_y = y - small_top;
        width = width.max(ctx.kind(label, 0.0).width("TONIGHT") + label).max(small.width(&summary));
        y += small_h + s * 0.14;
        let wind_y = y;
        if let Some(w) = &wind {
            width = width.max(beside + small.width(w));
            y += mark;
        }
        (label_y, summary, summary_y, wind, wind_y, icon("wind"))
    });

    let (x, top) = stack.place(right, pad, width, y, s * 0.32);
    let now_icon = icon(weather::icon(report.code, report.is_day));
    stack.panels.push((x, Box::new(move |c| {
        let marked = |c: &mut Canvas, image: &Option<Pixmap>, words: &str, x: f64, y: f64| {
            if let Some(i) = image { c.tinted(i, soft, x, y, mark); }
            small.draw(c, words, x + beside, y + (mark - small_h) / 2.0 - small_top, soft, None);
        };
        place_kind.draw(c, &place, 0.0, top - label_top, accent, None);
        if let Some(i) = &now_icon { c.tinted(i, text, 0.0, top + head, icon_size); }
        big.draw(c, &temperature, text_x, top + temperature_cap - big_top, text, None);
        words.draw(c, condition, text_x, top + words_cap - words_top, soft, None);
        if let Some((y, rise, set, set_x, rise_icon, set_icon)) = &sun {
            marked(c, rise_icon, rise, 0.0, top + y);
            marked(c, set_icon, set, *set_x, top + y);
        }
        if let Some((label_y, summary, summary_y, wind, wind_y, wind_icon)) = &tonight {
            tonight_kind.draw(c, "TONIGHT", 0.0, top + label_y, accent, None);
            small.draw(c, summary, 0.0, top + summary_y, text, None);
            if let Some(w) = wind { marked(c, wind_icon, w, 0.0, top + wind_y); }
        }
    })));
}
