//! The Settings process: Settings and About, talking to the clock over standard input and output.
mod pages;

slint::include_modules!();

use crate::{ipc::{self, State, ToClock, ToSettings}, net, platform::{self, Desktop}};
use chrono::Local;
use pages::{Context, PAGES};
use slint::{ComponentHandle, Global, Image, Model, ModelRc, Rgba8Pixel, SharedPixelBuffer, SharedString, Timer, VecModel};
use std::{cell::{Cell, RefCell}, collections::HashMap, io::{stdin, stdout}, rc::Rc, time::Duration};
use still_core::{format, links, palette::{UiPalette, STAGE}, prefs, update, weather::Place, Culture, Preferences};
use still_face::{fonts, Fonts, Forecast, Scene};

/// How long a finished message such as "Theme copied" may wait for the clipboard to settle.
const NO_CLIPBOARD_TEXT: &str = "The clipboard has no text. Copy a theme first.";

thread_local! { static UI: RefCell<Option<Rc<Ui>>> = const { RefCell::new(None) }; }

struct Ui {
    settings: RefCell<Option<SettingsWindow>>,
    about: RefCell<Option<AboutWindow>>,
    faces: Rc<Fonts>,
    culture: Culture,
    state: RefCell<State>,
    context: RefCell<Context>,
    page: Cell<usize>,
    /// Number of the last change sent. Older answers from the clock must not undo newer choices.
    sent: Cell<u64>,
    shown: RefCell<Vec<pages::Row>>,
    model: Rc<VecModel<Row>>,
    pictures: RefCell<HashMap<String, Image>>,
    tick: Timer,
    light: Cell<bool>,
    release: RefCell<Option<String>>,
    search: Cell<u64>,
}

/// `still --settings-ui`
pub fn run() -> i32 {
    match start() {
        Ok(()) => 0,
        Err(e) => { eprintln!("Settings could not open: {e}"); 1 }
    }
}

fn start() -> Result<(), slint::PlatformError> {
    slint::BackendSelector::new().backend_name("winit".into()).renderer_name("software".into()).select()?;
    slint::set_xdg_app_id("still")?;
    let mut collection = slint::fontique_012::shared_collection();
    for file in fonts::files() {
        collection.register_fonts(slint::fontique_012::fontique::Blob::new(std::sync::Arc::new(file)), None);
    }
    let ui = Rc::new(Ui {
        settings: RefCell::default(), about: RefCell::default(), faces: Rc::new(Fonts::new()), culture: Culture::system(),
        state: RefCell::default(), context: RefCell::new(Context { fonts: fonts::choices(&[]), ..Context::default() }),
        page: Cell::new(0), sent: Cell::new(0), shown: RefCell::default(), model: Rc::new(VecModel::default()), pictures: RefCell::default(),
        tick: Timer::default(), light: Cell::new(false), release: RefCell::default(), search: Cell::new(0),
    });
    UI.with(|u| *u.borrow_mut() = Some(ui));
    crate::small_thread("clock", || {
        ipc::receive(stdin().lock(), |m| { let _ = slint::invoke_from_event_loop(move || with(|ui| ui.receive(m))); });
        // The clock has gone, or asked this process to finish.
        let _ = slint::quit_event_loop();
    }).map_err(|e| slint::PlatformError::Other(e.to_string()))?;
    slint::run_event_loop_until_quit()
}

fn with(f: impl FnOnce(&Rc<Ui>)) {
    if let Some(ui) = UI.with(|u| u.borrow().clone()) { f(&ui); }
}

fn shade(hex: &str) -> slint::Color {
    let v = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0);
    slint::Color::from_rgb_u8((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

fn picture(pixels: &still_face::Pixmap) -> Image {
    Image::from_rgba8_premultiplied(SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(pixels.data(), pixels.width(), pixels.height()))
}

fn paint_theme<'a>(theme: Theme<'a>, p: &UiPalette, pixels: f32) {
    let brush = |hex: &str| slint::Brush::from(shade(hex));
    theme.set_window(brush(p.window));
    theme.set_sidebar(brush(p.sidebar));
    theme.set_control(brush(p.control));
    theme.set_hover(brush(p.hover));
    theme.set_border(brush(p.border));
    theme.set_line(brush(p.line));
    theme.set_ink(brush(p.ink));
    theme.set_muted(brush(p.muted));
    theme.set_accent(brush(p.accent));
    theme.set_on_accent(brush(p.on_accent));
    theme.set_warning(brush(p.warning));
    theme.set_selected(brush(p.selected));
    theme.set_track(brush(p.track));
    theme.set_stage(brush(STAGE));
    theme.set_pixels(pixels);
    theme.set_mono(fonts::MONO.into());
}

/// Shows a window centred on the main display, in front, with the keyboard.
fn present<W: ComponentHandle + 'static>(window: &W, size: Option<(f32, f32)>) {
    if let Some((w, h)) = size { window.window().set_size(slint::LogicalSize::new(w, h)); }
    if window.show().is_err() { return; }
    let weak = window.as_weak();
    // The native window exists once the event loop has run.
    let front = move || {
        if let Some(w) = weak.upgrade() { Desktop::connect().activate(&w.window().window_handle()); }
    };
    Timer::single_shot(Duration::from_millis(60), front);
}

impl Ui {
    fn send(&self, message: &ToClock) { ipc::send(&mut stdout().lock(), message); }

    fn receive(self: &Rc<Self>, message: ToSettings) {
        match message {
            ToSettings::State(new) => self.update(*new),
            ToSettings::OpenSettings => self.open_settings(),
            ToSettings::OpenAbout { check } => self.open_about(check),
        }
    }

    fn update(self: &Rc<Self>, mut new: State) {
        let mut old = self.state.borrow_mut();
        if new.seen < self.sent.get() { new.prefs = old.prefs.clone(); }
        let theme_changed = new.prefs.ui_theme != old.prefs.ui_theme;
        if theme_changed && new.prefs.ui_theme == "System" { self.light.set(platform::prefers_light()); }
        *old = new;
        drop(old);
        if theme_changed { self.repaint_theme(); }
        self.refresh();
    }

    fn prefs(&self) -> Preferences { self.state.borrow().prefs.clone() }

    /// Changes the preferences here at once and tells the clock.
    fn change(self: &Rc<Self>, f: impl FnOnce(&mut Preferences) -> bool) {
        let mut state = self.state.borrow_mut();
        if !f(&mut state.prefs) { return; }
        state.prefs.normalize();
        self.sent.set(self.sent.get() + 1);
        let message = ToClock::Change { number: self.sent.get(), prefs: Box::new(state.prefs.clone()) };
        drop(state);
        self.send(&message);
        self.refresh();
    }

    fn close_if_idle(&self) {
        if self.settings.borrow().is_none() && self.about.borrow().is_none() { let _ = slint::quit_event_loop(); }
    }

    // ---- Settings ----

    fn open_settings(self: &Rc<Self>) {
        if let Some(w) = &*self.settings.borrow() { return present(w, None); }
        let Ok(w) = SettingsWindow::new() else { return };
        w.set_pages(ModelRc::new(VecModel::from_iter(PAGES.iter().map(|p| SharedString::from(*p)))));
        w.set_rows(ModelRc::from(self.model.clone()));
        if let Some(icon) = still_face::app_icon(64) { w.set_badge(picture(&icon)); }
        w.on_go(|i| with(|ui| ui.go(i as usize)));
        w.on_picked(|id, v| with(|ui| ui.picked(&id, &v)));
        w.on_toggled(|id, on| with(|ui| if id == "launch_at_login" { ui.send(&ToClock::Login { enabled: on }) } else { ui.change(|p| pages::set_toggle(p, &id, on)) }));
        w.on_slid(|id, v| with(|ui| ui.change(|p| pages::set_slider(p, &id, v as f64))));
        w.on_edited(|id, text| with(|ui| ui.edited(&id, &text)));
        w.on_shaded(|id, c| with(|ui| ui.edited(&id, &format!("#{:02X}{:02X}{:02X}", c.red(), c.green(), c.blue()))));
        w.on_pressed(|id, item| with(|ui| ui.pressed(&id, &item)));
        w.on_splice(|text, a, b, token| {
            let next = pages::splice(&text, a.max(0) as usize, b.max(0) as usize, &token);
            if next == text.as_str() { with(|ui| { ui.context.borrow_mut().draft = Some((text.to_string(), "Custom text is limited to 240 characters.".into())); ui.refresh(); }); }
            next.into()
        });
        w.on_show_clock(|| with(|ui| ui.send(&ToClock::Unlock)));
        w.on_about(|| with(|ui| ui.open_about(false)));
        w.on_coffee(|| platform::open_link(links::COFFEE));
        w.on_dismiss(|| { let _ = slint::invoke_from_event_loop(|| with(|ui| ui.close_settings())); });
        w.on_resized(|| with(|ui| ui.preview()));
        w.window().on_close_requested(|| { let _ = slint::invoke_from_event_loop(|| with(|ui| ui.close_settings())); slint::CloseRequestResponse::HideWindow });
        let (width, height) = self.state.borrow().displays.iter().find(|d| d.primary).map_or((900.0, 780.0), |d| (d.width / d.scale - 32.0, d.height / d.scale - 48.0));
        *self.settings.borrow_mut() = Some(w.clone_strong());
        self.repaint_theme();
        self.go(self.page.get());
        present(&w, Some((width.min(900.0) as f32, height.min(780.0) as f32)));
    }

    fn close_settings(&self) {
        if let Some(w) = self.settings.borrow_mut().take() { let _ = w.hide(); }
        self.tick.stop();
        self.close_if_idle();
    }

    fn go(self: &Rc<Self>, page: usize) {
        if page != self.page.replace(page) {
            let mut c = self.context.borrow_mut();
            (c.share, c.search, c.draft, c.bad_color) = (None, None, None, None);
            c.places.clear();
        }
        let Some(w) = self.settings.borrow().as_ref().map(|w| w.clone_strong()) else { return };
        w.set_page(page as i32);
        w.invoke_rest_focus();
        // A different page starts at its top with fresh controls.
        self.shown.borrow_mut().clear();
        self.model.set_vec(Vec::new());
        w.invoke_scroll_top();
        self.refresh();
    }

    fn repaint_theme(&self) {
        let palette = UiPalette::resolve(&self.state.borrow().prefs.ui_theme, self.light.get());
        if let Some(w) = &*self.settings.borrow() { paint_theme(Theme::get(w), palette, w.window().scale_factor()); }
        if let Some(w) = &*self.about.borrow() { paint_theme(Theme::get(w), palette, w.window().scale_factor()); }
    }

    /// Brings the open page in line with the preferences, touching only what changed so controls keep focus.
    fn refresh(self: &Rc<Self>) {
        let Some(w) = self.settings.borrow().as_ref().map(|w| w.clone_strong()) else { return };
        let prefs = self.prefs();
        {
            let state = self.state.borrow();
            let mut context = self.context.borrow_mut();
            context.displays.clone_from(&state.displays);
            context.weather_status.clone_from(&state.weather_status);
            w.set_status(state.notice.as_deref().unwrap_or("Changes save automatically.").into());
        }
        let next = pages::rows(self.page.get(), &prefs, &self.faces, &self.context.borrow());
        let mut shown = self.shown.borrow_mut();
        // Keep the rows before and after the first structural difference; replace the ones between.
        let alike = |a: &pages::Row, b: &pages::Row| a.kind == b.kind && a.id == b.id && (!a.id.is_empty() || a.label == b.label);
        let head = shown.iter().zip(&next).take_while(|(a, b)| alike(a, b)).count();
        let tail = shown[head..].iter().rev().zip(next[head..].iter().rev()).take_while(|(a, b)| alike(a, b)).count();
        let (old_end, new_end) = (shown.len() - tail, next.len() - tail);
        for _ in head..old_end { self.model.remove(head); }
        for (i, row) in next.iter().enumerate().take(new_end).skip(head) { self.model.insert(i, self.row(row, &prefs)); }
        for i in (0..head).chain(new_end..next.len()) {
            let before = if i < head { i } else { i + old_end - new_end };
            // Calendar cards show the current look, so they follow every change.
            if shown[before] != next[i] || next[i].id == "calendar_style" { self.model.set_row_data(i, self.row(&next[i], &prefs)); }
        }
        *shown = next;
        drop(shown);
        self.preview();
    }

    fn row(&self, r: &pages::Row, p: &Preferences) -> Row {
        let items: Vec<Item> = r.items.iter().map(|i| {
            let (first, second) = i.colors.as_ref().map_or_else(Default::default, |(a, b)| (shade(a), shade(b)));
            let picture = if r.kind == Kind::Cards { self.card(r.id, &i.id, r.height, p) } else { Image::default() };
            Item { id: i.id.as_str().into(), label: i.label.as_str().into(), first, second, picture, active: i.active, enabled: true }
        }).collect();
        Row {
            kind: r.kind, id: r.id.into(), label: r.label.as_str().into(), text: r.text.as_str().into(),
            index: r.options.iter().position(|o| *o == r.text).map_or(-1, |i| i as i32),
            options: ModelRc::new(VecModel::from_iter(r.options.iter().map(|o| SharedString::from(o.as_str())))),
            value: r.value as f32, min: r.min as f32, max: r.max as f32, step: r.step as f32,
            on: r.on, enabled: r.enabled, warn: r.warn, height: r.height,
            shade: if r.kind == Kind::Color { shade(&r.text) } else { Default::default() },
            items: ModelRc::new(VecModel::from(items)),
        }
    }

    /// A small clock for a card. Presets never change while Settings is open, so they are drawn once.
    fn card(&self, group: &str, name: &str, height: f32, p: &Preferences) -> Image {
        let look = if group == "preset" {
            Preferences { hour24: p.hour24, ..Preferences::preset(name) }
        } else {
            let mut look = Preferences::default();
            let _ = look.import_theme(&p.export_theme());
            Preferences { show_calendar: true, calendar_style: name.into(), calendar_placement: "Below".into(), ..look }
        };
        let key = format!("{group}{name}{}", look.export_theme());
        if let Some(image) = self.pictures.borrow().get(&key) { return image.clone(); }
        let image = self.draw(&look, 180.0, height as f64 - 24.0, Forecast::default());
        let mut pictures = self.pictures.borrow_mut();
        if group != "preset" { pictures.retain(|k, _| k.starts_with("preset") || !k.starts_with(&format!("{group}{name}"))); }
        pictures.insert(key, image.clone());
        image
    }

    /// Draws a clock at its natural size, or smaller to fit a space given in window units.
    fn draw(&self, p: &Preferences, width: f64, height: f64, forecast: Forecast) -> Image {
        let pixels = self.settings.borrow().as_ref().map_or(1.0, |w| w.window().scale_factor()) as f64;
        let scene = Scene::new(&self.faces, p, Local::now().naive_local(), &self.culture, forecast);
        let (w, h) = scene.size();
        let fit = (width / w).min(height / h).min(1.0);
        scene.paint((fit * pixels) as f32).map_or_else(Image::default, |p| picture(&p))
    }

    /// The large clock at the top of Settings, redrawn whenever the real one would be.
    fn preview(self: &Rc<Self>) {
        let Some(w) = self.settings.borrow().as_ref().map(|w| w.clone_strong()) else { return };
        let scale = w.window().scale_factor();
        if Theme::get(&w).get_pixels() != scale {
            // Moved to a display with another scale: redraw every picture sharply.
            self.pictures.borrow_mut().clear();
            self.shown.borrow_mut().clear();
            self.model.set_vec(Vec::new());
            self.repaint_theme();
            return self.refresh();
        }
        let state = self.state.borrow();
        let forecast = Forecast { report: state.report.as_ref(), status: &state.weather_status };
        w.set_preview(self.draw(&state.prefs, (w.get_preview_room() as f64).max(100.0), 180.0, forecast));
        let wait = format::next_update(Local::now().naive_local(), &state.prefs).min(Duration::from_secs(10));
        self.tick.start(slint::TimerMode::SingleShot, wait, || with(|ui| ui.preview()));
    }

    fn picked(self: &Rc<Self>, id: &str, value: &str) {
        if id == "ui_theme" && value == "Match system" { self.light.set(platform::prefers_light()); }
        self.change(|p| pages::set_choice(p, id, value));
        if id == "ui_theme" { self.repaint_theme(); }
    }

    fn edited(self: &Rc<Self>, id: &str, text: &str) {
        match id {
            "caption" => self.change(|p| { p.caption = text.into(); true }),
            "template" => {
                let text = text.replace("\r\n", "\n");
                let error = format::validate(&text);
                let valid = error.is_none();
                self.context.borrow_mut().draft = error.map(|e| (text.clone(), e));
                // The last valid text stays active and saved.
                if valid { self.change(|p| { p.template = text; true }) } else { self.refresh() }
            }
            _ => {
                let parsed = prefs::parse_hex_color(text);
                let mut current = self.prefs();
                let Some((name, now)) = pages::color(&mut current, id) else { return };
                self.context.borrow_mut().bad_color = (parsed.is_none() && !text.trim().is_empty()).then_some(name);
                match parsed {
                    Some(c) if !c.eq_ignore_ascii_case(now) => self.change(|p| { if let Some((_, v)) = pages::color(p, id) { *v = c; } true }),
                    _ => self.refresh(),
                }
            }
        }
    }

    fn pressed(self: &Rc<Self>, id: &str, item: &str) {
        match (id, item) {
            ("preset", name) => self.change(|p| { p.apply_preset(name); true }),
            ("palette", name) => self.change(|p| {
                let Some((_, text, accent)) = prefs::PALETTES.iter().find(|c| c.0 == name) else { return false };
                (p.text_color, p.accent_color, p.use_accent) = (text.to_string(), accent.to_string(), true);
                true
            }),
            ("calendar_style", name) => self.change(|p| { p.calendar_style = name.into(); p.show_calendar = true; true }),
            ("share", "copy") => {
                if let Some(w) = &*self.settings.borrow() { w.invoke_copy_text(self.prefs().export_theme().into()); }
                self.say("Theme copied to the clipboard.", false);
            }
            ("share", "paste") => {
                let text = self.settings.borrow().as_ref().map(|w| w.invoke_paste_text()).unwrap_or_default();
                if text.trim().is_empty() { return self.say(NO_CLIPBOARD_TEXT, true); }
                let mut next = self.prefs();
                match next.import_theme(&text) {
                    Ok(()) => { self.context.borrow_mut().share = Some(("Theme applied.".into(), false)); self.change(|p| { *p = next; true }); }
                    Err(e) => self.say(&e, true),
                }
            }
            ("share", _) => {
                self.sent.set(self.sent.get() + 1);
                self.context.borrow_mut().share = Some(("Settings reset.".into(), false));
                self.send(&ToClock::Reset { number: self.sent.get() });
            }
            ("weather", _) => self.send(&ToClock::RefreshWeather),
            ("display", name) => self.send(&ToClock::MoveTo { display: name.into() }),
            ("search", query) => self.find(query.trim()),
            ("place", index) => {
                let place = index.parse::<usize>().ok().and_then(|i| self.context.borrow().places.get(i).cloned());
                let Some(Place { label, latitude, longitude }) = place else { return };
                { let mut c = self.context.borrow_mut(); c.places.clear(); c.search = None; }
                self.change(|p| { (p.weather_place, p.weather_latitude, p.weather_longitude) = (label, latitude, longitude); true });
            }
            _ => {}
        }
    }

    fn say(self: &Rc<Self>, text: &str, problem: bool) {
        self.context.borrow_mut().share = Some((text.into(), problem));
        self.refresh();
    }

    fn find(self: &Rc<Self>, query: &str) {
        self.search.set(self.search.get() + 1);
        let (number, query) = (self.search.get(), query.to_string());
        let short = query.chars().count() < 2;
        {
            let mut c = self.context.borrow_mut();
            c.places.clear();
            c.search = Some((if short { "Type at least two letters of a city or town." } else { "Searching…" }.into(), false));
        }
        self.refresh();
        if short { return; }
        let _ = std::thread::Builder::new().name("search".into()).spawn(move || {
            let found = net::places(&query);
            let _ = slint::invoke_from_event_loop(move || with(|ui| ui.found(number, &query, found)));
        });
    }

    fn found(self: &Rc<Self>, number: u64, query: &str, found: Result<Vec<Place>, String>) {
        if number != self.search.get() || PAGES[self.page.get()] != "Weather" { return; }
        let mut c = self.context.borrow_mut();
        c.search = Some(match &found {
            Ok(places) if places.is_empty() => (format!("No places found for “{query}”. Try a nearby larger town."), false),
            Ok(_) => ("Choose your location:".into(), false),
            Err(_) => ("Couldn’t reach the place search. Check your connection and try again.".into(), true),
        });
        c.places = found.unwrap_or_default();
        drop(c);
        self.refresh();
    }

    // ---- About ----

    fn open_about(self: &Rc<Self>, check: bool) {
        let open = self.about.borrow().as_ref().map(|w| w.clone_strong());
        let w = match open {
            Some(w) => w,
            None => {
                let Ok(w) = AboutWindow::new() else { return };
                w.set_version(still_core::VERSION.into());
                w.set_author(links::AUTHOR.into());
                if let Some(icon) = still_face::app_icon((52.0 * w.window().scale_factor()).round() as u32) { w.set_badge(picture(&icon)); }
                w.on_check(|| with(|ui| ui.check()));
                w.on_open(|what| match what.as_str() {
                    "download" => with(|ui| if let Some(url) = &*ui.release.borrow() { platform::open_link(url); }),
                    "source" => platform::open_link(links::REPOSITORY),
                    "issues" => platform::open_link(links::ISSUES),
                    "coffee" => platform::open_link(links::COFFEE),
                    _ => platform::open_link(links::RELEASES),
                });
                w.on_dismiss(|| { let _ = slint::invoke_from_event_loop(|| with(|ui| ui.close_about())); });
                w.window().on_close_requested(|| { let _ = slint::invoke_from_event_loop(|| with(|ui| ui.close_about())); slint::CloseRequestResponse::HideWindow });
                *self.about.borrow_mut() = Some(w.clone_strong());
                self.repaint_theme();
                w.invoke_focus_check();
                w
            }
        };
        present(&w, None);
        if check { self.check(); }
    }

    fn close_about(&self) {
        if let Some(w) = self.about.borrow_mut().take() { let _ = w.hide(); }
        self.close_if_idle();
    }

    fn check(self: &Rc<Self>) {
        let Some(w) = self.about.borrow().as_ref().map(|w| w.clone_strong()) else { return };
        if w.get_busy() { return; }
        w.set_busy(true);
        w.set_download("".into());
        self.release.replace(None);
        self.about_status("Checking GitHub for the latest release…", false);
        let _ = std::thread::Builder::new().name("update".into()).spawn(|| {
            let found = net::latest_release();
            let _ = slint::invoke_from_event_loop(move || with(|ui| ui.checked(found)));
        });
    }

    fn checked(&self, found: Result<update::ReleaseInfo, String>) {
        let current = update::current();
        match found {
            Ok(r) if r.version > current => {
                self.about_status(&pages::update_advice(&update::summary(&r, current)), false);
                if let Some(w) = &*self.about.borrow() { w.set_download(format!("Get Still {}", update::text(r.version)).into()); }
                self.release.replace(Some(r.page_url));
            }
            Ok(r) => self.about_status(&update::summary(&r, current), false),
            Err(e) => self.about_status(&format!("Couldn't reach GitHub. {e}"), true),
        }
        if let Some(w) = &*self.about.borrow() { w.set_busy(false); }
    }

    fn about_status(&self, text: &str, problem: bool) {
        if let Some(w) = &*self.about.borrow() { w.set_status(text.into()); w.set_quiet(false); w.set_problem(problem); }
    }
}
