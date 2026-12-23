//! The eight clock layouts. Each reserves room for its widest text, so the clock keeps its size all year.
use crate::{canvas::{rotate, stretch, Canvas, Pen, Rgba}, face::{Ctx, Draw}, fonts, text::{put, Type}};
use chrono::{Datelike, NaiveDate, Timelike};
use still_core::format;
use tiny_skia::{LineCap, Transform};

pub(crate) struct Part {
    pub width: f64,
    pub bottom: f64,
    pub draw: Draw,
}

pub(crate) fn layout(ctx: &Ctx, y: f64) -> Part {
    if ctx.p.advanced { return custom(ctx, y); }
    match ctx.p.layout.as_str() {
        "Poster" => poster(ctx, y),
        "Script" => script(ctx, y),
        "Overlay" => overlay(ctx, y),
        "Arc" => arc(ctx, y),
        "Split" => split(ctx, y),
        "Spaced" => spaced(ctx, y),
        "Flip" => flip(ctx, y),
        _ => classic(ctx, y),
    }
}

/// Where a line starts for the chosen alignment.
fn align(alignment: &str, padding: f64, clock: f64, width: f64) -> f64 {
    padding + match alignment { "Center" => (clock - width) / 2.0, "Right" => clock - width, _ => 0.0 }
}

struct Line { kind: Type, text: String, y: f64, color: Rgba, dim: Option<Rgba> }

/// The user's own words: the first line large, the rest small in the accent colour.
fn custom(ctx: &Ctx, y: f64) -> Part {
    let words = format::format(&ctx.p.template, ctx.now, ctx.p, ctx.culture).unwrap_or_default();
    let mut lines: Vec<Line> = Vec::new();
    let (mut y, mut bar) = (y, None);
    for (i, line) in words.split('\n').enumerate() {
        let size = if i == 0 { ctx.main } else { ctx.main * 0.28 };
        lines.push(Line { kind: ctx.kind(size, 0.0), text: line.trim_end_matches('\r').into(), y, color: if i == 0 { ctx.text } else { ctx.accent }, dim: ctx.dim.filter(|_| i == 0) });
        y += size * 1.35;
        if i == 0 {
            y -= size * 0.15;
            if ctx.has_indicator() { bar = Some(y); y += 14.0 * ctx.p.scale; }
        }
    }
    let width = lines.iter().map(|l| l.kind.width(&l.text)).fold(ctx.main * 5.0, f64::max);
    let (indicator, alignment, padding) = (ctx.indicator(), ctx.p.alignment.clone(), ctx.padding);
    Part { width, bottom: y, draw: Box::new(move |c, e| {
        for l in &lines { l.kind.draw(c, &l.text, align(&alignment, padding, e.clock, l.kind.width(&l.text)), l.y, l.color, l.dim); }
        if let Some(y) = bar { indicator.draw(c, padding, e.clock, y); }
    }) }
}

/// The time over the weekday and date.
fn classic(ctx: &Ctx, y: f64) -> Part {
    let (p, main, today) = (ctx.p, ctx.main, ctx.today());
    let big = ctx.kind(main, 0.0);
    let small = ctx.kind(main * 0.28, 0.0);
    let time = format::hour_minute(ctx.now, p);
    let mut suffix = String::new();
    let mut field = String::new();
    if p.seconds { suffix += &format!(" {:02}", ctx.now.second()); field += " 88"; }
    if ctx.shows_ampm() {
        suffix += &format!(" {}", ctx.culture.ampm(ctx.now));
        field += &format!(" {}", ctx.wide_ampm(&small));
    }
    let suffix_width = small.width(&field);
    let mut width = big.width(&time) + suffix_width;
    let (top, mut y) = (y, y + main * 1.12);
    let mut bar = None;
    if ctx.has_indicator() { bar = Some(y); y += 14.0 * p.scale; }

    let mut lines: Vec<Line> = Vec::new();
    if p.weekday && p.weekday_style == "Line" {
        let kind = ctx.kind(main * 0.43, 0.0);
        width = width.max(kind.widest(&ctx.culture.days));
        let size = kind.size;
        lines.push(Line { kind, text: ctx.culture.day(today).into(), y, color: ctx.accent, dim: None });
        y += size * 1.4;
    }
    let date_line = |d: NaiveDate| {
        let (weekday, date) = format::date_parts(d, p, ctx.culture);
        if weekday.is_empty() || date.is_empty() { weekday + &date } else { format!("{weekday}  ·  {date}") }
    };
    let text = date_line(today);
    if !text.is_empty() {
        let kind = ctx.kind(main * 0.205, 0.0);
        width = width.max(kind.widest(ctx.sample_dates().map(date_line)));
        let size = kind.size;
        lines.push(Line { kind, text, y, color: if p.weekday_style != "Line" { ctx.accent } else { ctx.text }, dim: None });
        y += size * 1.6;
    }
    let (indicator, alignment, padding, ink, accent, dim) = (ctx.indicator(), p.alignment.clone(), ctx.padding, ctx.text, ctx.accent, ctx.dim);
    Part { width, bottom: y, draw: Box::new(move |c, e| {
        let time_width = big.width(&time);
        let x = align(&alignment, padding, e.clock, time_width + suffix_width);
        big.draw(c, &time, x, top, ink, dim);
        small.draw(c, &suffix, x + time_width, top + main * 0.61, accent, None);
        for l in &lines { l.kind.draw(c, &l.text, align(&alignment, padding, e.clock, l.kind.width(&l.text)), l.y, l.color, None); }
        if let Some(y) = bar { indicator.draw(c, padding, e.clock, y); }
    }) }
}

/// A tall condensed day number, the month up its side, a handwritten weekday across it and a bold time.
fn script(ctx: &Ctx, y: f64) -> Part {
    let (p, main, today, narrow) = (ctx.p, ctx.main, ctx.today(), ctx.p.condense);
    let hand = ctx.fonts.get(&p.script_font, 400);
    let bold = ctx.fonts.get(&p.font, 700);
    let number = ctx.kind(main * 2.7, -main * 2.7 * 0.02);
    let (number_top, number_h) = number.ink('8');
    let day = format!("{:02}", today.day());
    let number_w = number.width("88") * narrow;

    let small = ctx.kind(main * 0.21, main * 0.021);
    let month = if p.date { ctx.case(ctx.culture.month(today)) } else { String::new() };
    let month_length = small.width(&month) * narrow;
    let month_reserve = if p.date { small.widest(ctx.culture.months.iter().map(|m| ctx.case(m))) * narrow } else { 0.0 };
    let column = if p.date { small.line_height() + main * 0.1 } else { 0.0 };
    let (mut month_x, month_bottom, mut number_x) = (ctx.padding, y + month_length, ctx.padding + column);

    let hand_size = main * 0.64;
    let weekday = p.weekday.then(|| ctx.fonts.word(&hand, ctx.culture.day(today), hand_size));
    let hand_reserve = if p.weekday { ctx.culture.days.iter().map(|d| ctx.fonts.word(&hand, d, hand_size).width).fold(0.0, f64::max) } else { 0.0 };
    let mut hand_x = number_x + number_w * 0.12;
    let hand_base = y + number_h * 0.9;
    let hand_bottom = if p.weekday { hand_base + hand_size * 0.3 } else { y + number_h };

    let time_size = main * 0.42;
    let time_text = |t| format::compact_time(t, p, ctx.culture).replace(' ', "");
    let time = ctx.fonts.word(&bold, &time_text(ctx.now), time_size);
    let time_w = ctx.fonts.word(&bold, &time_text(ctx.sample_time()).replace('2', "8"), time_size).width;
    let (ink_top, ink_h) = ctx.fonts.ink(&bold, '8');
    let time_cap = (y + number_h).max(hand_bottom) + main * 0.16;
    let time_base = time_cap - ink_top * time_size + bold.ascent * time_size;
    let time_bottom = time_cap + ink_h * time_size;
    let mut center = number_x + number_w / 2.0;
    let bar = time_bottom + main * 0.16;

    // Keep everything inside the padding even with a long weekday or time.
    let left = hand_x.min(center - time_w / 2.0).min(month_x);
    let shift = (ctx.padding - left).max(0.0);
    for x in [&mut month_x, &mut number_x, &mut hand_x, &mut center] { *x += shift; }
    let right = (number_x + number_w).max(hand_x + hand_reserve).max(center + time_w / 2.0);
    let bottom = if ctx.has_indicator() { bar + 8.0 * p.scale } else { time_bottom };
    let (indicator, ink, accent) = (ctx.indicator(), ctx.text, ctx.accent);
    Part { width: right - ctx.padding, bottom: bottom.max(y + month_reserve), draw: Box::new(move |c, _| {
        c.with(stretch(narrow, number_x), |c| number.draw(c, &day, number_x, y - number_top, ink, None));
        c.with(rotate(-90.0, month_x, month_bottom).pre_concat(stretch(narrow, month_x)), |c| small.draw(c, &month, month_x, month_bottom, ink, None));
        if let Some(w) = &weekday { c.with(rotate(-8.0, hand_x, hand_base), |c| put(c, w, hand_x, hand_base, accent)); }
        put(c, &time, center - time.width / 2.0, time_base, ink);
        indicator.draw(c, center - time_w / 2.0, time_w, bar);
    }) }
}

/// A big see-through condensed time, a handwritten weekday across it and a condensed date line.
fn overlay(ctx: &Ctx, y: f64) -> Part {
    let (p, main, today, narrow) = (ctx.p, ctx.main, ctx.today(), ctx.p.condense);
    let hand = ctx.fonts.get(&p.script_font, 700);
    let big = ctx.kind(main * 1.7, -main * 1.7 * 0.02);
    let (top, height) = big.ink('8');
    let time = format::compact_time(ctx.now, p, ctx.culture);
    let mut field = String::from(if p.seconds { "88:88:88" } else { "88:88" });
    if ctx.shows_ampm() { field += &format!(" {}", ctx.wide_ampm(&big).to_uppercase()); }
    let time_w = big.widest([&field, &time]) * narrow;

    let hand_size = main * 0.66;
    let weekday = p.weekday.then(|| ctx.fonts.word(&hand, ctx.culture.day(today), hand_size));
    let hand_reserve = if p.weekday { ctx.culture.days.iter().map(|d| ctx.fonts.word(&hand, d, hand_size).width).fold(0.0, f64::max) } else { 0.0 };
    let hand_base = y + height * 0.98;

    let small = ctx.kind(main * 0.34, main * 0.34 * 0.04);
    let words = |d| ctx.case(&format::ordinal_date(d, ctx.culture));
    let date = if p.date { words(today) } else { String::new() };
    let date_reserve = if p.date { small.widest((1..=12).filter_map(|m| NaiveDate::from_ymd_opt(2026, m, 28)).map(words)) * narrow } else { 0.0 };
    let (date_top, date_h) = small.ink('8');
    let date_cap = if p.weekday { hand_base + hand_size * 0.2 } else { y + height + main * 0.14 };
    let bottom = if p.date { date_cap + date_h } else if p.weekday { hand_base + hand_size * 0.3 } else { y + height };
    let bar = bottom + main * 0.16;

    let width = time_w.max(hand_reserve).max(date_reserve);
    let center = ctx.padding + width / 2.0;
    let x = center - time_w / 2.0;
    let (indicator, ink, accent, dim) = (ctx.indicator(), ctx.text, ctx.accent, ctx.dim);
    Part { width, bottom: if ctx.has_indicator() { bar + 8.0 * p.scale } else { bottom }, draw: Box::new(move |c, _| {
        let actual = big.width(&time) * narrow;
        c.with(stretch(narrow, x), |c| big.draw(c, &time, x + (time_w - actual) / 2.0 / narrow, y - top, ink.alpha(0.42), dim));
        if let Some(w) = &weekday { c.with(rotate(-7.0, center, hand_base), |c| put(c, w, center - w.width / 2.0, hand_base, accent)); }
        let date_x = center - small.width(&date) * narrow / 2.0;
        c.with(stretch(narrow, date_x), |c| small.draw(c, &date, date_x, date_cap - date_top, ink.alpha(0.82), None));
        indicator.draw(c, x, time_w, bar);
    }) }
}

/// Hours over minutes above an arc and a small date. A seconds indicator sweeps the arc.
fn arc(ctx: &Ctx, y: f64) -> Part {
    const SPAN: f64 = 2.45; // radians of ellipse drawn, centred on the top
    let (p, main, s) = (ctx.p, ctx.main, ctx.p.scale);
    let big = ctx.kind(main * 1.9, 0.0);
    let (top, height) = big.ink('8');
    let (hour, minute) = format::stacked_time(ctx.now, p, ctx.culture);
    let mut field = String::from("88");
    if ctx.shows_ampm() { field += &format!(" {}", ctx.wide_ampm(&big).to_uppercase()); }
    let w = big.widest([field.as_str(), if p.seconds { "88:88" } else { "88" }]);
    let minute_y = y + height + main * 0.32;

    let (rx, ry) = (w * 0.66, height * 0.62);
    let apex = minute_y + height + main * 0.2;
    let cy = apex + ry;
    let end_y = cy - ry * (SPAN / 2.0).cos();
    let half = rx * (SPAN / 2.0).sin();

    let small = ctx.kind(main * 0.25, 0.0);
    let words = |d: NaiveDate| if p.weekday { format!("{} {} {}", ctx.culture.day_number(d), ctx.culture.short_day(d), ctx.culture.dated_short_month(d)) } else { format!("{} {}", ctx.culture.day_number(d), ctx.culture.dated_short_month(d)) };
    let date = if p.date { words(ctx.today()) } else { String::new() };
    let reserve = if p.date { small.widest(ctx.sample_dates().map(words)) } else { 0.0 };
    let (date_top, date_h) = small.ink('8');
    let date_cap = apex + main * 0.2;

    let halo = 8.0 * s;
    let width = w.max(half * 2.0 + halo * 2.0).max(reserve);
    let cx = ctx.padding + width / 2.0;
    let progress = if ctx.has_indicator() { (ctx.now.second() + 1) as f64 / 60.0 } else { 1.0 };
    let (track, ink, accent) = (ctx.has_indicator(), ctx.text, ctx.accent);
    let sweep = move |to: f64| -> Vec<(f64, f64)> {
        let steps = ((64.0 * to) as usize).max(2);
        (0..=steps).map(|i| { let a = -SPAN / 2.0 + SPAN * to * i as f64 / steps as f64; (cx + rx * a.sin(), cy - ry * a.cos()) }).collect()
    };
    Part { width, bottom: (minute_y + height).max(end_y + halo).max(if p.date { date_cap + date_h } else { 0.0 }), draw: Box::new(move |c, _| {
        big.draw(c, &hour, cx - big.width(&hour) / 2.0, y - top, ink, None);
        big.draw(c, &minute, cx - big.width(&minute) / 2.0, minute_y - top, ink, None);
        if track { c.polyline(&sweep(1.0), Pen::new(accent.alpha(0.16), 3.0 * s).cap(LineCap::Round)); }
        c.polyline(&sweep(progress), Pen::new(accent, 3.0 * s).cap(LineCap::Round));
        small.draw(c, &date, cx - small.width(&date) / 2.0, date_cap - date_top, accent, None);
    }) }
}

/// A huge day number with the month across it, the time beneath and the weekday up the side.
fn poster(ctx: &Ctx, y: f64) -> Part {
    let (p, main, s, today, pad) = (ctx.p, ctx.main, ctx.p.scale, ctx.today(), ctx.padding);
    let number = ctx.kind(main * 3.2, -main * 3.2 * 0.03);
    let (number_top, number_h) = number.ink('8');
    let day = today.day().to_string();
    let number_w = number.width("88");

    let side = ctx.kind(main * 0.16, main * 0.16 * 0.85);
    let weekday = if p.weekday { ctx.case(ctx.culture.day(today)) } else { String::new() };
    let side_length = if p.weekday { side.widest(ctx.culture.days.iter().map(|d| ctx.case(d))) } else { 0.0 };
    let column = if p.weekday { side.line_height() + main * 0.22 } else { 0.0 };
    // Digits sit centred in a fixed cell, so a narrow "1" leaves room: tuck the number towards the weekday.
    let number_x = pad + column - if p.weekday { number_w * 0.06 } else { 0.0 };

    let title = ctx.kind(main * 0.72, 0.0);
    let month = ctx.case(ctx.culture.month(today));
    let month_w = title.widest(ctx.culture.months.iter().map(|m| ctx.case(m)));
    let (month_top, month_h) = title.ink('M');
    let month_x = number_x + number_w * 0.24;
    let month_cap = y + number_h * 0.4;

    let small = ctx.kind(main * 0.21, 0.0);
    let time = format::compact_time(ctx.now, p, ctx.culture);
    let (time_top, time_h) = small.ink('8');
    let time_cap = month_cap + month_h + main * 0.3;
    let time_w = small.width(&format::compact_time(ctx.sample_time(), p, ctx.culture));
    let rule_y = time_cap + time_h + main * 0.2;
    let mut rule_w = (main * 1.1).max(time_w * 0.9);
    if ctx.has_indicator() { rule_w = rule_w.max(month_w * 0.6); }

    let side_bottom = y + number_h.max(side_length);
    let right = (number_x + number_w).max(month_x + month_w.max(time_w).max(rule_w));
    let (bar, indicator, ink, accent, dim) = (ctx.has_indicator(), ctx.indicator(), ctx.text, ctx.accent, ctx.dim);
    Part { width: right - pad, bottom: (y + number_h).max(side_bottom).max(rule_y + 8.0 * s), draw: Box::new(move |c, _| {
        number.draw(c, &day, number_x, y - number_top, accent, None);
        c.with(rotate(-90.0, pad, side_bottom), |c| side.draw(c, &weekday, pad, side_bottom, ink.alpha(0.9), None));
        title.draw(c, &month, month_x, month_cap - month_top, ink, None);
        small.draw(c, &time, month_x, time_cap - time_top, ink, dim);
        if bar { indicator.draw(c, month_x, rule_w, rule_y); } else { c.rect(month_x, rule_y, rule_w, (1.6 * s).max(1.0), ink.alpha(0.85)); }
    }) }
}

/// A bold accent hour, a dim colon, minutes with raised seconds and a compact date.
fn split(ctx: &Ctx, y: f64) -> Part {
    let (p, main, today) = (ctx.p, ctx.main, ctx.today());
    let y = y + main * 0.1;
    let digits = ctx.kind(main * 0.66, 0.0);
    let size = digits.size;
    let bold = ctx.fonts.get(&p.font, 700);
    let (top, height) = digits.ink('8');
    let bold_top = ctx.fonts.ink(&bold, '8').0 * size;
    let hour = format::hour(ctx.now, p);
    let minute = format!("{:02}", ctx.now.minute());
    let cell = ctx.fonts.digit(&bold) * size;
    let colon_w = ctx.kind(size * 0.7, 0.0).advance(':') + size * 0.16;
    let minute_w = digits.width("88");

    let small = ctx.kind(main * 0.25, 0.0);
    let seconds = if p.seconds { format!("{:02}", ctx.now.second()) } else { String::new() };
    let ampm = if ctx.shows_ampm() { ctx.culture.ampm(ctx.now).to_uppercase() } else { String::new() };
    let suffix_w = (if p.seconds { small.width("88") } else { 0.0 })
        .max(if ampm.is_empty() { 0.0 } else { small.widest([ctx.culture.am.to_uppercase(), ctx.culture.pm.to_uppercase()]) });
    let gap = if suffix_w > 0.0 { size * 0.02 } else { 0.0 };
    let time_w = cell * 2.0 + colon_w + minute_w + gap + suffix_w;

    let date_size = main * 0.3;
    let extra = if p.uppercase { -ctx.tracking(date_size) + p.letter_spacing * date_size / 80.0 } else { 0.0 };
    let line = ctx.kind(date_size, extra);
    let words = |d: NaiveDate| {
        let weekday = if p.weekday { format!("{}  ", ctx.culture.short_day(d)) } else { String::new() };
        ctx.case(&format!("{weekday}{}-{}-{:02}", ctx.culture.year(d), ctx.culture.dated_short_month(d), ctx.culture.day_number(d)))
    };
    let date = if p.date { words(today) } else { String::new() };
    let reserve = if p.date { line.widest(ctx.sample_dates().map(words)) } else { 0.0 };
    let (date_top, date_h) = line.ink('8');
    let date_cap = y + height + main * 0.26;
    let bottom = if p.date { date_cap + date_h } else { y + height } + main * 0.16;

    // Generous side margins give the wide, quiet panel this look is known for.
    let width = time_w.max(reserve) + main * 1.9;
    let center = ctx.padding + width / 2.0;
    let x = center - time_w / 2.0;
    let minute_x = x + cell * 2.0 + colon_w;
    let suffix_x = minute_x + minute_w + gap;
    let (small_top, small_h) = small.ink('8');
    let colon = ctx.kind(size * 0.7, 0.0);
    let (colon_top, colon_h) = colon.ink(':');
    let fonts = ctx.fonts.clone();
    let (indicator, ink, accent, dim) = (ctx.indicator(), ctx.text, ctx.accent, ctx.dim);
    Part { width, bottom: if ctx.has_indicator() { bottom + 8.0 * p.scale } else { bottom }, draw: Box::new(move |c, _| {
        let mut hx = x;
        for ch in hour.chars() {
            let glyph = fonts.glyph(&bold, ch, size);
            put(c, &glyph, hx + (cell - glyph.width) / 2.0, y - bold_top + bold.ascent * size, accent);
            hx += cell;
        }
        // A smaller, dim colon centred on the digits.
        let glyph = fonts.glyph(&colon.font, ':', colon.size);
        let colon_y = y + height / 2.0 - colon_h / 2.0 - colon_top + height * 0.08;
        put(c, &glyph, hx + (colon_w - glyph.width) / 2.0, colon_y + colon.font.ascent * colon.size, dim.unwrap_or(ink.alpha(0.45)));
        digits.draw(c, &minute, minute_x, y - top, ink, None);
        small.draw(c, &seconds, suffix_x, y - small_top - size * 0.05, ink.alpha(0.9), None);
        small.draw(c, &ampm, suffix_x, y + height - small_h - small_top, accent, None);
        line.draw(c, &date, center - line.width(&date) / 2.0, date_cap - date_top, ink.alpha(0.94), None);
        indicator.draw(c, x, time_w, bottom);
    }) }
}

/// Split-flap tiles in a recessed tray, the weekday and date across the top.
fn flip(ctx: &Ctx, y: f64) -> Part {
    let (p, main, s, pad, today) = (ctx.p, ctx.main, ctx.p.scale, ctx.padding, ctx.today());
    let head = ctx.kind(main * 0.2, main * 0.02);
    let weekday = if p.weekday { ctx.culture.day(today).to_uppercase() } else { String::new() };
    let date = if p.date { format::date_parts(today, p, ctx.culture).1.to_uppercase() } else { String::new() };
    let ampm = if ctx.shows_ampm() { ctx.culture.ampm(ctx.now).to_uppercase() } else { String::new() };
    let (head_top, head_h) = head.ink('8');
    let has_head = !weekday.is_empty() || !date.is_empty() || !ampm.is_empty() || p.topmost;

    let size = main * 1.1;
    let (digit_top, digit_h) = { let (t, h) = ctx.fonts.ink(&ctx.font, '8'); (t * size, h * size) };
    let tile_h = digit_h * 1.62;
    let tile_w = (ctx.fonts.digit(&ctx.font) * size * 1.2).max(tile_h * 0.7);
    let (colon_w, gap, inset) = (tile_w * 0.34, main * 0.085, main * 0.065);
    let mut time = format::hour_minute(ctx.now, p);
    if p.seconds { time += &format!(":{:02}", ctx.now.second()); }
    let tiles = time.chars().map(|c| if c == ':' { colon_w } else { tile_w }).sum::<f64>() + gap * (time.len() - 1) as f64;
    let (tray_w, tray_h) = (tiles + inset * 2.0, tile_h + inset * 2.0);
    // The tray sits closer to the panel's edge than the header text, like a bezel.
    let tray_x = pad * 0.45;
    let tray_y = if has_head { y + head_h + main * 0.2 } else { y };
    let tail = if ampm.is_empty() { date.clone() } else { format!("{date}  {ampm}") };
    let head_w = head.width(&weekday) + head.size * 1.2 + head.width(&tail) + if p.topmost { head.size * 2.5 } else { 0.0 };
    let bar = tray_y + tray_h + main * 0.14;
    // Keep the bottom margin equal to the tray's side margin, unless a calendar follows below:
    // then keep the full spacing so its title does not sit on the tray.
    let end = if ctx.has_indicator() { bar + 8.0 * s } else { tray_y + tray_h };
    let bottom = if p.show_calendar && p.calendar_placement != "Right" { end + main * 0.1 } else { end + tray_x - pad };

    let surface = Rgba::hex(&p.surface_color);
    let light = (surface.0 as f64 * 0.299 + surface.1 as f64 * 0.587 + surface.2 as f64 * 0.114) / 255.0 > 0.5;
    let tray = surface.mix(Rgba::BLACK, if light { 0.5 } else { 0.45 });
    let edge = surface.mix(Rgba::BLACK, if light { 0.62 } else { 0.75 });
    let tile = surface.mix(Rgba::WHITE, if light { 0.7 } else { 0.08 });
    let hinge = if light { surface.mix(Rgba::BLACK, 0.2) } else { surface.mix(Rgba::WHITE, 0.2) };
    let date_line = if date.is_empty() { ampm } else { tail };
    let (fonts, font) = (ctx.fonts.clone(), ctx.font.clone());
    let (pinned, indicator, ink, accent) = (p.topmost, ctx.indicator(), ctx.text, ctx.accent);
    Part { width: head_w.max(tray_w + tray_x * 2.0 - pad * 2.0), bottom, draw: Box::new(move |c, e| {
        let head_y = y - head_top;
        let mut hx = pad;
        if !weekday.is_empty() {
            head.draw(c, &weekday, hx, head_y, accent, None);
            hx += head.width(&weekday) + head.size * 1.2;
        }
        head.draw(c, &date_line, hx, head_y, ink.alpha(if light { 0.72 } else { 0.7 }), None);
        if pinned { pin(c, head.size * 1.1 / 16.0, e.width - pad, y + head_h / 2.0, accent); }

        let radius = main * 0.1;
        c.round_rect(tray_x, tray_y, tray_w, tray_h, radius, tray);
        if let Some(path) = crate::canvas::rounded(tray_x, tray_y, tray_w, tray_h, radius) { c.stroke(&path, Pen::new(edge, (1.5 * s).max(1.0))); }

        // Each digit on its own card with a split line and hinge tabs; the colon on a narrow card.
        let (top, mid) = (tray_y + inset, tray_y + inset + tile_h / 2.0);
        let crease = Pen::new(Rgba(0, 0, 0, if light { 90 } else { 200 }), (1.6 * s).max(1.0));
        let (hw, hh) = (main * 0.06, main * 0.16);
        let mut x = tray_x + inset;
        for ch in time.chars() {
            let w = if ch == ':' { colon_w } else { tile_w };
            c.round_rect(x, top, w, tile_h, main * 0.055, tile);
            if ch == ':' {
                let dot = main * 0.1;
                for dy in [-tile_h * 0.16, tile_h * 0.16] { c.round_rect(x + (w - dot) / 2.0, mid + dy - dot / 2.0, dot, dot, dot * 0.2, ink); }
            } else {
                let glyph = fonts.glyph(&font, ch, size);
                put(c, &glyph, x + (w - glyph.width) / 2.0, top + (tile_h - digit_h) / 2.0 - digit_top + font.ascent * size, ink);
                c.line(x, mid, x + w, mid, crease);
                for hx in [x - hw / 2.0, x + w - hw / 2.0] { c.round_rect(hx, mid - hh / 2.0, hw, hh, hw * 0.3, hinge); }
            }
            x += w + gap;
        }
        indicator.draw(c, tray_x + inset, tray_w - inset * 2.0, bar);
    }) }
}

/// The always-on-top pin, its right edge at `right`, on a 16-unit grid.
fn pin(c: &mut Canvas, unit: f64, right: f64, middle: f64, color: Rgba) {
    let place = Transform::from_row(unit as f32, 0.0, 0.0, unit as f32, (right - 16.0 * unit) as f32, (middle - 8.0 * unit) as f32);
    let mut b = tiny_skia::PathBuilder::new();
    for shape in [&[(4.0, 0.0), (12.0, 0.0), (12.0, 1.6), (10.4, 3.0), (10.4, 7.0), (13.5, 10.2), (13.5, 11.6), (2.5, 11.6), (2.5, 10.2), (5.6, 7.0), (5.6, 3.0), (4.0, 1.6)][..], &[(7.3, 11.6), (8.7, 11.6), (8.7, 16.0), (7.3, 16.0)][..]] {
        b.move_to(shape[0].0, shape[0].1);
        for &(x, y) in &shape[1..] { b.line_to(x, y); }
        b.close();
    }
    if let Some(path) = b.finish() { c.with(place, |c| c.fill(&path, color)); }
}

/// A wide letter-spaced weekday, the full date, and the time between two short rules.
fn spaced(ctx: &Ctx, y: f64) -> Part {
    let (p, main, today) = (ctx.p, ctx.main, ctx.today());
    // Narrow faces are widened for an extended, display-face look.
    let wide = if matches!(ctx.fonts.display_name(&p.font).as_str(), "Bahnschrift" | fonts::DIN) { 1.18 } else { 1.0 };
    let detail = if p.detail_font.is_empty() { ctx.font.clone() } else { ctx.fonts.get(&p.detail_font, 500) };
    let size = main * 0.62;
    let title = ctx.kind(size, size * if wide > 1.0 { 0.2 } else { 0.14 });
    let (day_top, day_h) = title.ink('M');
    let day = if p.weekday { ctx.case(ctx.culture.day(today)) } else { String::new() };
    let day_reserve = if p.weekday { title.widest(ctx.culture.days.iter().map(|d| ctx.case(d))) * wide } else { 0.0 };

    let line = ctx.kind_in(&detail, main * 0.2, main * 0.2 * 0.18);
    let words = |d| ctx.case(&format::full_date(d, ctx.culture));
    let date = if p.date { words(today) } else { String::new() };
    let date_reserve = if p.date { line.widest((1..=12).filter_map(|m| NaiveDate::from_ymd_opt(2026, m, 28)).map(words)) } else { 0.0 };
    let (date_top, date_h) = line.ink('8');
    let date_cap = if p.weekday { y + day_h } else { y } + main * 0.2;

    let small = ctx.kind_in(&detail, main * 0.17, main * 0.17 * 0.16);
    let clock = |t| format::compact_time(t, p, ctx.culture).to_uppercase();
    let time = clock(ctx.now);
    let time_reserve = small.width(&clock(ctx.sample_time()).replace('2', "8"));
    let dash = small.size * 1.1;
    let (time_top, time_h) = small.ink('8');
    let time_cap = if p.date { date_cap + date_h } else { date_cap } + main * 0.17;
    let (middle, bottom) = (time_cap + time_h / 2.0, time_cap + time_h);
    let bar = bottom + main * 0.14;

    let width = day_reserve.max(date_reserve).max(time_reserve + dash * 2.0 + small.size * 1.6);
    let center = ctx.padding + width / 2.0;
    let (indicator, ink, accent, dim, s) = (ctx.indicator(), ctx.text, ctx.accent, ctx.dim, p.scale);
    Part { width, bottom: if ctx.has_indicator() { bar + 8.0 * s } else { bottom }, draw: Box::new(move |c, _| {
        let x = center - title.width(&day) * wide / 2.0;
        c.with(stretch(wide, x), |c| title.draw(c, &day, x, y - day_top, ink, None));
        line.draw(c, &date, center - line.width(&date) / 2.0, date_cap - date_top, ink.alpha(0.9), None);
        let w = small.width(&time);
        let (x, gap) = (center - w / 2.0, small.size * 0.8);
        small.draw(c, &time, x, time_cap - time_top, ink.alpha(0.78), dim);
        let rule = Pen::new(accent.alpha(0.75), (1.2 * s).max(1.0));
        c.line(x - gap - dash, middle, x - gap, middle, rule);
        c.line(x + w + gap, middle, x + w + gap + dash, middle, rule);
        indicator.draw(c, center - width * 0.35, width * 0.7, bar);
    }) }
}
