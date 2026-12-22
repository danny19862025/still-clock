//! The clock process: one window, its timers, and the commands that change it.
use crate::{forecast, instance::Instance, ipc::{State, ToClock, ToSettings}, platform::{self, Desktop}, settings::SettingsProcess, tray::TrayIcon};
use chrono::{Local, NaiveDateTime, Timelike};
use softbuffer::{Context, Surface};
use std::{num::NonZeroU32, rc::Rc, time::{Duration, Instant}};
use still_core::{format, links, placement, Culture, DisplayArea, Preferences, SavedPosition, SettingsStore, WeatherReport};
use still_face::{Fonts, Forecast, Menu, Scene};
use winit::{
    application::ApplicationHandler, dpi::{PhysicalPosition, PhysicalSize}, error::EventLoopError,
    event::{ElementState, KeyEvent, MouseButton, WindowEvent}, event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy},
    keyboard::{Key, ModifiersState, NamedKey}, platform::x11::{EventLoopBuilderExtX11, WindowAttributesExtX11, WindowType},
    window::{CursorIcon, Icon, Window, WindowId, WindowLevel},
};

/// Something asked of the clock by its menu, tray, Settings, another launch or a helper thread.
#[derive(Clone, Debug)]
pub enum Command {
    Settings,
    About { check: bool },
    Coffee,
    ToggleVisible,
    Lock,
    Unlock,
    Exit,
    FromSettings(ToClock),
    SettingsClosed(u32),
    Weather(u64, Option<WeatherReport>),
}

/// Delivers commands to the clock from any thread.
#[derive(Clone)]
pub struct Sender(EventLoopProxy<Command>);
impl Sender {
    pub fn send(&self, command: Command) { let _ = self.0.send_event(command); }
}

type Pixels = Surface<Rc<Window>, Rc<Window>>;
/// The resize handle's side, in the clock's units.
const GRIP: f64 = 22.0;
const DOUBLE_CLICK: Duration = Duration::from_millis(400);

struct Face {
    window: Rc<Window>,
    surface: Pixels,
    size: PhysicalSize<u32>,
}

struct Popup {
    window: Rc<Window>,
    surface: Pixels,
    menu: Menu,
    hover: Option<usize>,
    /// A new window reports "not focused" before it first gains focus; only a later loss closes the menu.
    focused: bool,
}

enum Press { None, Waiting(PhysicalPosition<f64>), Scaling { start: f64, scale: f64 } }

struct App {
    sender: Sender,
    desktop: Desktop,
    store: SettingsStore,
    prefs: Preferences,
    fonts: Rc<Fonts>,
    font_key: String,
    culture: Culture,
    face: Option<Face>,
    popup: Option<Popup>,
    tray: Option<TrayIcon>,
    settings: Option<SettingsProcess>,
    seen: u64,
    forecast: forecast::Service,
    visible: bool,
    open_settings: bool,
    startup_notice: Option<String>,
    interaction_notice: Option<String>,

    hovered: bool,
    pointer: PhysicalPosition<f64>,
    press: Press,
    last_click: Option<Instant>,
    modifiers: ModifiersState,

    // Timers: when each is due, if it is running.
    tick: Option<Instant>,
    save: Option<Instant>,
    moved: Option<Instant>,
    hints: Option<Instant>,
    /// The user dragged the clock since its place was last saved.
    dragged: bool,
    /// Moves reported before this time are our own, or the desktop rearranging windows.
    placing: Instant,
    /// The displays at the last look, to notice one being plugged in or removed.
    known: Vec<DisplayArea>,
}

pub fn run(instance: &Instance, open_settings: bool) -> Result<(), EventLoopError> {
    let events = EventLoop::<Command>::with_user_event().with_x11().build()?;
    let sender = Sender(events.create_proxy());
    let (second, stop, weather) = (sender.clone(), sender.clone(), sender.clone());
    instance.listen(move |m| if m == "show" { second.send(Command::Unlock); second.send(Command::Settings); });
    platform::on_terminate(move || stop.send(Command::Exit));

    let mut store = SettingsStore::new(platform::settings_dir());
    let first_run = !store.path().exists();
    let mut prefs = store.load();
    // Read the login entry rather than trusting a stale preference.
    prefs.launch_at_login = platform::login_enabled();
    let open_settings = open_settings || first_run || store.notice.is_some();
    let mut app = App {
        sender, desktop: Desktop::connect(), store, prefs, fonts: Rc::new(Fonts::new()), font_key: String::new(), culture: Culture::system(),
        face: None, popup: None, tray: None, settings: None, seen: 0,
        forecast: forecast::Service::new(move |generation, latitude, longitude| {
            let sender = weather.clone();
            let _ = crate::small_thread("weather", move || sender.send(Command::Weather(generation, forecast::download(latitude, longitude))));
        }),
        visible: false, open_settings, startup_notice: None, interaction_notice: None,
        hovered: false, pointer: PhysicalPosition::default(), press: Press::None, last_click: None, modifiers: ModifiersState::default(),
        tick: None, save: None, moved: None, hints: None, dragged: false, placing: Instant::now(), known: Vec::new(),
    };
    events.run_app(&mut app)
}

fn soon(ms: u64) -> Option<Instant> { Some(Instant::now() + Duration::from_millis(ms)) }
fn now() -> NaiveDateTime { Local::now().naive_local() }

fn icon() -> Option<Icon> {
    let image = still_face::app_icon(64)?;
    let rgba = image.pixels().iter().flat_map(|p| { let c = p.demultiply(); [c.red(), c.green(), c.blue(), c.alpha()] }).collect();
    Icon::from_rgba(rgba, image.width(), image.height()).ok()
}

/// Copies a premultiplied picture to a window.
fn present(window: &Window, surface: &mut Pixels, pixels: &still_face::Pixmap) {
    let (Some(w), Some(h)) = (NonZeroU32::new(pixels.width()), NonZeroU32::new(pixels.height())) else { return };
    if surface.resize(w, h).is_err() { return; }
    let Ok(mut buffer) = surface.buffer_mut() else { return };
    for (out, p) in buffer.iter_mut().zip(pixels.pixels()) {
        *out = u32::from_be_bytes([p.alpha(), p.red(), p.green(), p.blue()]);
    }
    window.pre_present_notify();
    let _ = buffer.present();
}

fn surface(window: &Rc<Window>) -> Option<Pixels> {
    Surface::new(&Context::new(window.clone()).ok()?, window.clone()).ok()
}

impl App {
    fn create(&mut self, events: &ActiveEventLoop) {
        let attributes = Window::default_attributes()
            .with_title("Still — desktop clock").with_name("still", "still").with_window_icon(icon())
            .with_decorations(false).with_transparent(true).with_resizable(false).with_visible(false).with_active(false);
        let Ok(window) = events.create_window(attributes).map(Rc::new) else { return events.exit() };
        let Some(surface) = surface(&window) else { return events.exit() };
        self.face = Some(Face { window, surface, size: PhysicalSize::new(0, 0) });
        self.apply();
        self.show();
        self.tray = Some(TrayIcon::start(self.sender.clone(), self.visible, self.prefs.locked));
        if self.open_settings { self.sender.send(Command::Settings); }
        platform::release_memory();
    }

    fn displays(&self) -> Vec<DisplayArea> {
        let Some(face) = &self.face else { return Vec::new() };
        self.desktop.displays(&face.window)
    }

    /// Draws the current moment, resizing the window when the look changed. Returns true if the size changed.
    fn draw(&mut self) -> bool {
        let displays = self.displays();
        let Some(face) = &mut self.face else { return false };
        // Drop fonts from the previous look instead of keeping every one ever tried.
        let p = &self.prefs;
        let key = format!("{}|{}|{}|{}", p.font, p.font_weight, p.script_font, p.detail_font);
        if key != self.font_key { self.font_key = key; self.fonts.clear(); }

        let forecast = Forecast { report: self.forecast.report.as_ref(), status: &self.forecast.status };
        let scene = Scene::new(&self.fonts, p, now(), &self.culture, forecast);
        let (w, h) = scene.size();
        let display = placement::target(p.position.as_ref(), &displays);
        let scale = display.map_or(1.0, |d| d.scale);
        // Shrink a clock that would not fit its display.
        let fit = display.map_or(1.0, |d| (d.width / (w * d.scale)).min(d.height / (h * d.scale)).min(1.0));
        let Some(mut pixels) = scene.paint((scale * fit) as f32) else { return false };
        if self.hovered && !p.locked { still_face::grip(&mut pixels, GRIP * scale); }
        let size = PhysicalSize::new(pixels.width(), pixels.height());
        let changed = size != face.size;
        if changed {
            face.size = size;
            let _ = face.window.request_inner_size(size);
        }
        present(&face.window, &mut face.surface, &pixels);
        changed
    }

    /// Redraws and sets the timer for the next change.
    fn refresh_time(&mut self) {
        self.tick = None;
        if !self.visible { return; }
        self.check_displays();
        if self.draw() { self.restore_position(); }
        // Timers pause while the computer sleeps, so never wait more than a few seconds:
        // the clock catches up promptly after waking or a time change.
        self.tick = Some(Instant::now() + format::next_update(now(), &self.prefs).min(Duration::from_secs(10)));
    }

    /// Makes the window match the preferences, and tells everything that shows them.
    fn apply(&mut self) {
        self.prefs.normalize();
        self.forecast.sync(&self.prefs);
        self.level();
        self.interaction();
        self.refresh_time();
        if !matches!(self.press, Press::Scaling { .. }) { self.restore_position(); }
        self.save = soon(450);
        self.publish();
    }

    fn level(&self) {
        let Some(face) = &self.face else { return };
        face.window.set_window_level(if self.prefs.topmost { WindowLevel::AlwaysOnTop } else { WindowLevel::Normal });
    }

    fn interaction(&mut self) {
        let Some(face) = &self.face else { return };
        let through = self.prefs.locked && self.prefs.click_through;
        let ok = face.window.set_cursor_hittest(!through).is_ok();
        self.interaction_notice = (through && !ok).then(|| "Click-through is not available in this desktop session.".into());
    }

    fn publish(&mut self) {
        if let Some(tray) = &mut self.tray { tray.update(self.visible, self.prefs.locked); }
        if self.settings.is_none() { return; }
        let state = State {
            prefs: self.prefs.clone(), seen: self.seen, displays: self.displays(),
            report: self.forecast.report.clone(), weather_status: self.forecast.status.clone(),
            notice: self.startup_notice.clone().or_else(|| self.interaction_notice.clone()).or_else(|| self.store.notice.clone()),
        };
        if let Some(settings) = &mut self.settings { settings.show(state); }
    }

    fn restore_position(&mut self) {
        let displays = self.displays();
        let Some(face) = &self.face else { return };
        let Some(display) = placement::target(self.prefs.position.as_ref(), &displays) else { return };
        let (w, h) = (face.size.width as f64 / display.scale, face.size.height as f64 / display.scale);
        if let Some((x, y)) = placement::restore(self.prefs.position.as_ref(), &displays, w, h) {
            self.placing = Instant::now() + Duration::from_millis(300);
            face.window.set_outer_position(PhysicalPosition::new(x.round() as i32, y.round() as i32));
        }
    }

    /// Notices a changed set of displays, and puts the clock where it belongs on the new one.
    fn check_displays(&mut self) -> bool {
        let displays = self.displays();
        if displays == self.known { return false; }
        self.known = displays;
        self.restore_position();
        self.placing = Instant::now() + Duration::from_secs(2);
        self.publish();
        true
    }

    fn capture_position(&mut self) {
        self.moved = None;
        let dragged = std::mem::take(&mut self.dragged);
        if self.check_displays() { return; }
        let displays = self.displays();
        // The desktop moves windows off a display that was unplugged. That is not the user's choice,
        // so keep the saved place and return to it when the display comes back.
        let away = self.prefs.position.as_ref().is_some_and(|p| !displays.iter().any(|d| d.name == p.display));
        if away && !dragged { return; }
        let Some(face) = &self.face else { return };
        if !self.visible { return; }
        let Ok(at) = face.window.outer_position() else { return };
        let (x, y) = (at.x as f64, at.y as f64);
        if let Some(d) = placement::containing(&displays, x, y, face.size.width as f64, face.size.height as f64) {
            self.prefs.position = Some(placement::capture(d, x, y));
            self.save = soon(450);
            self.publish();
        }
    }

    fn show(&mut self) {
        if self.visible { return; }
        self.visible = true;
        self.refresh_time();
        self.restore_position();
        if let Some(face) = &self.face {
            self.desktop.prepare(&face.window);
            face.window.set_visible(true);
            self.desktop.widget_hints(&face.window);
        }
        self.level();
        self.restore_position();
        self.interaction();
        // Window managers ignore requests for windows they are still setting up, so ask again shortly.
        self.hints = soon(600);
    }

    fn hide(&mut self) {
        self.capture_position();
        self.visible = false;
        self.tick = None;
        if let Some(face) = &self.face { face.window.set_visible(false); }
    }

    fn unlock(&mut self) {
        self.prefs.locked = false;
        self.prefs.click_through = false;
        self.show();
        self.apply();
        if let Some(face) = &self.face { self.desktop.raise(&face.window); }
    }

    fn save_now(&mut self) {
        self.save = None;
        self.store.save(&self.prefs);
        self.publish();
    }

    fn set_login(&mut self, enabled: bool) {
        self.startup_notice = platform::set_login(enabled).err()
            .map(|_| "The autostart entry could not be changed. Your previous startup choice is still active.".into());
        self.prefs.launch_at_login = platform::login_enabled();
        self.save = soon(450);
    }

    /// Opens a window in the Settings process, starting it if needed.
    fn open(&mut self, message: ToSettings) {
        if self.settings.is_none() { self.settings = SettingsProcess::start(self.sender.clone()); }
        self.publish();
        if self.settings.as_mut().is_some_and(|s| !s.send(&message)) {
            // It was just closing: start a fresh one.
            if let Some(old) = self.settings.take() { old.finish(); }
            self.settings = SettingsProcess::start(self.sender.clone());
            self.publish();
            if let Some(s) = &mut self.settings { s.send(&message); }
        }
    }

    fn command(&mut self, events: &ActiveEventLoop, command: Command) {
        match command {
            Command::Settings => self.open(ToSettings::OpenSettings),
            Command::About { check } => self.open(ToSettings::OpenAbout { check }),
            Command::Coffee => platform::open_link(links::COFFEE),
            Command::ToggleVisible => {
                if self.visible { self.hide(); } else {
                    self.show();
                    if let Some(face) = &self.face { self.desktop.raise(&face.window); }
                }
                self.publish();
            }
            Command::Lock => { self.prefs.locked = true; self.apply(); }
            Command::Unlock => self.unlock(),
            Command::Exit => {
                if self.moved.is_some() { self.capture_position(); }
                self.store.save(&self.prefs);
                if let Some(s) = self.settings.take() { s.finish(); }
                events.exit();
            }
            Command::SettingsClosed(id) => {
                if self.settings.as_ref().is_some_and(|s| s.id() == id) {
                    if let Some(s) = self.settings.take() { s.finish(); }
                }
            }
            Command::Weather(generation, report) => {
                let time = now();
                let words = if self.prefs.hour24 { format!("{:02}:{:02}", time.hour(), time.minute()) } else { format!("{}:{:02} {}", time.hour12().1, time.minute(), self.culture.ampm(time)) };
                if self.forecast.finished(generation, report, &words, &self.prefs) { self.refresh_time(); self.publish(); }
            }
            Command::FromSettings(message) => self.settings_message(message),
        }
    }

    fn settings_message(&mut self, message: ToClock) {
        match message {
            ToClock::Change { number, prefs } => {
                self.seen = number;
                // The clock itself owns where it is and what the login entry says.
                self.prefs = Preferences { position: self.prefs.position.take(), launch_at_login: self.prefs.launch_at_login, ..*prefs };
                self.apply();
            }
            ToClock::MoveTo { display } => {
                self.prefs.position = Some(SavedPosition { display, offset_x: 64.0, offset_y: 64.0 });
                self.apply();
            }
            ToClock::Login { enabled } => { self.set_login(enabled); self.publish(); }
            ToClock::Reset { number } => {
                self.seen = number;
                self.set_login(false);
                self.prefs = Preferences {
                    position: self.prefs.position.take(), launch_at_login: self.prefs.launch_at_login,
                    ui_theme: std::mem::take(&mut self.prefs.ui_theme), ..Preferences::create_default()
                };
                self.apply();
            }
            ToClock::Unlock => self.unlock(),
            ToClock::RefreshWeather => self.forecast.refresh(&self.prefs),
        }
    }

    fn on_grip(&self) -> bool {
        let Some(face) = &self.face else { return false };
        let side = GRIP * face.window.scale_factor();
        !self.prefs.locked && self.pointer.x >= face.size.width as f64 - side && self.pointer.y >= face.size.height as f64 - side
    }

    fn face_event(&mut self, event: WindowEvent) {
        match event {
            WindowEvent::RedrawRequested => { self.draw(); }
            WindowEvent::CloseRequested => { self.hide(); self.publish(); }
            WindowEvent::ScaleFactorChanged { .. } => { self.refresh_time(); self.restore_position(); }
            WindowEvent::Moved(_) if Instant::now() > self.placing && !matches!(self.press, Press::Scaling { .. }) => self.moved = soon(400),
            WindowEvent::ModifiersChanged(m) => self.modifiers = m.state(),
            WindowEvent::CursorEntered { .. } => { self.hovered = true; if !self.prefs.locked { self.draw(); } }
            WindowEvent::CursorLeft { .. } => if !matches!(self.press, Press::Scaling { .. }) {
                self.hovered = false;
                self.draw();
            },
            WindowEvent::CursorMoved { position, .. } => self.pointer_moved(position),
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. } => self.pressed(),
            WindowEvent::MouseInput { state: ElementState::Released, button: MouseButton::Left, .. } => {
                if matches!(self.press, Press::Scaling { .. }) { self.save = soon(450); self.press = Press::None; self.restore_position(); }
                self.press = Press::None;
            }
            WindowEvent::KeyboardInput { event: KeyEvent { logical_key, state: ElementState::Pressed, .. }, .. } => match logical_key.as_ref() {
                Key::Named(NamedKey::Escape) => self.unlock(),
                Key::Named(NamedKey::F2) => self.sender.send(Command::Settings),
                Key::Character(",") if self.modifiers.control_key() => self.sender.send(Command::Settings),
                _ => {}
            },
            _ => {}
        }
    }

    fn pressed(&mut self) {
        if self.last_click.take().is_some_and(|t| t.elapsed() < DOUBLE_CLICK) {
            self.press = Press::None;
            return self.sender.send(Command::Settings);
        }
        self.last_click = Some(Instant::now());
        if self.prefs.locked { return; }
        self.press = if self.on_grip() { Press::Scaling { start: self.pointer.x, scale: self.prefs.scale } } else { Press::Waiting(self.pointer) };
    }

    fn pointer_moved(&mut self, at: PhysicalPosition<f64>) {
        self.pointer = at;
        let grip = self.on_grip();
        let Some(face) = &self.face else { return };
        match self.press {
            Press::None => face.window.set_cursor(if grip { CursorIcon::SeResize } else { CursorIcon::Default }),
            // Hand the drag to the window manager only once the pointer moves, so a double-click still reaches us.
            Press::Waiting(from) if (at.x - from.x).hypot(at.y - from.y) >= 4.0 => {
                self.press = Press::None;
                self.last_click = None;
                self.dragged = face.window.drag_window().is_ok();
            }
            Press::Waiting(_) => {}
            Press::Scaling { start, scale } => {
                self.last_click = None;
                self.prefs.scale = (scale + (at.x - start) / (380.0 * face.window.scale_factor())).clamp(0.5, 2.0);
                self.apply();
            }
        }
    }

    // ---- Right-click menu ----

    fn open_menu(&mut self, events: &ActiveEventLoop) {
        let displays = self.displays();
        let Some(face) = &self.face else { return };
        let Ok(origin) = face.window.outer_position() else { return };
        let (x, y) = (origin.x as f64 + self.pointer.x, origin.y as f64 + self.pointer.y);
        let light = self.prefs.ui_theme == "Light" || self.prefs.ui_theme == "System" && platform::prefers_light();
        let menu = Menu::new(&self.fonts, &["Settings…", "Unlock and restore interaction", "Lock position", "Hide clock", "Exit Still"], face.window.scale_factor(), light);
        let (w, h) = menu.size();
        let (x, y) = match placement::containing(&displays, x, y, 1.0, 1.0) {
            Some(d) => (x.min(d.x + d.width - w as f64).max(d.x), y.min(d.y + d.height - h as f64).max(d.y)),
            None => (x, y),
        };
        let attributes = Window::default_attributes()
            .with_title("Still menu").with_name("still", "still").with_x11_window_type(vec![WindowType::PopupMenu])
            .with_decorations(false).with_transparent(true).with_resizable(false).with_window_level(WindowLevel::AlwaysOnTop)
            .with_inner_size(PhysicalSize::new(w, h)).with_position(PhysicalPosition::new(x as i32, y as i32));
        let Ok(window) = events.create_window(attributes).map(Rc::new) else { return };
        let Some(surface) = surface(&window) else { return };
        window.set_outer_position(PhysicalPosition::new(x as i32, y as i32));
        self.desktop.activate(&window);
        self.popup = Some(Popup { window, surface, menu, hover: None, focused: false });
        self.draw_menu();
    }

    fn draw_menu(&mut self) {
        let Some(p) = &mut self.popup else { return };
        if let Some(pixels) = p.menu.paint(p.hover) { present(&p.window, &mut p.surface, &pixels); }
    }

    fn choose(&mut self, item: usize) {
        self.popup = None;
        platform::release_memory();
        let command = match item { 0 => Command::Settings, 1 => Command::Unlock, 2 => Command::Lock, 3 => Command::ToggleVisible, 4 => Command::Exit, _ => return };
        self.sender.send(command);
    }

    fn menu_event(&mut self, event: WindowEvent) {
        let Some(popup) = &mut self.popup else { return };
        let count = popup.menu.len();
        let hover = match event {
            WindowEvent::RedrawRequested => return self.draw_menu(),
            WindowEvent::Focused(true) => { popup.focused = true; return; }
            WindowEvent::Focused(false) if !popup.focused => return,
            WindowEvent::Focused(false) | WindowEvent::CloseRequested => { self.popup = None; return; }
            WindowEvent::CursorMoved { position, .. } => popup.menu.item_at(position.x, position.y),
            WindowEvent::CursorLeft { .. } => None,
            WindowEvent::MouseInput { state: ElementState::Released, button: MouseButton::Left, .. } => match popup.hover { Some(i) => return self.choose(i), None => return },
            WindowEvent::KeyboardInput { event: KeyEvent { logical_key: Key::Named(key), state: ElementState::Pressed, .. }, .. } => match key {
                NamedKey::Escape => { self.popup = None; return; }
                NamedKey::ArrowDown => Some(popup.hover.map_or(0, |i| (i + 1) % count)),
                NamedKey::ArrowUp => Some(popup.hover.map_or(count - 1, |i| (i + count - 1) % count)),
                NamedKey::Enter | NamedKey::Space => match popup.hover { Some(i) => return self.choose(i), None => return },
                _ => return,
            },
            _ => return,
        };
        if hover != popup.hover { popup.hover = hover; self.draw_menu(); }
    }
}

impl ApplicationHandler<Command> for App {
    fn resumed(&mut self, events: &ActiveEventLoop) { if self.face.is_none() { self.create(events); } }

    fn user_event(&mut self, events: &ActiveEventLoop, command: Command) { self.command(events, command); }

    fn window_event(&mut self, events: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if self.popup.as_ref().is_some_and(|p| p.window.id() == id) { return self.menu_event(event); }
        if self.face.as_ref().is_none_or(|f| f.window.id() != id) { return; }
        if let WindowEvent::MouseInput { state: ElementState::Pressed, button, .. } = event {
            let was_open = self.popup.take().is_some();
            if button == MouseButton::Right && !was_open { return self.open_menu(events); }
        }
        self.face_event(event);
    }

    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        let time = Instant::now();
        let due = |t: Option<Instant>| t.is_some_and(|t| t <= time);
        if due(self.tick) { self.refresh_time(); }
        if due(self.moved) { self.capture_position(); }
        if due(self.save) { self.save_now(); }
        if due(self.forecast.next) { self.forecast.refresh(&self.prefs); }
        if due(self.hints) {
            self.hints = None;
            if let (true, Some(face)) = (self.visible, &self.face) {
                self.desktop.widget_hints(&face.window);
                self.level();
                platform::pin_to_all_desktops();
            }
        }
        let next = [self.tick, self.moved, self.save, self.forecast.next, self.hints].into_iter().flatten().min();
        events.set_control_flow(next.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
    }
}
