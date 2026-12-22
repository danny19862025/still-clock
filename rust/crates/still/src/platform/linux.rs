//! Linux: XDG folders and autostart, and the X11 hints that make a window behave like a widget.
//! Still runs through XWayland on Wayland desktops, because Wayland does not let apps place themselves.
use std::{fs, io, path::{Path, PathBuf}, process::{Command, Stdio}, time::Duration};
use still_core::DisplayArea;
use winit::{monitor::MonitorHandle, raw_window_handle::{HasWindowHandle, RawWindowHandle}, window::Window};
use x11rb::{connection::Connection, protocol::xproto::*, rust_connection::RustConnection, wrapper::ConnectionExt as _};

fn config_home() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|p| p.is_absolute())
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"))
}

pub fn settings_dir() -> PathBuf { config_home().join("still") }

// ---- Start at login ----

fn exec_line(executable: &Path) -> String {
    let mut quoted = String::new();
    for c in executable.to_string_lossy().chars() {
        if matches!(c, '\\' | '"' | '`' | '$') { quoted.push('\\'); }
        quoted.push(c);
    }
    format!("Exec=\"{quoted}\"")
}

fn login_enabled_in(config: &Path, executable: &Path) -> bool {
    fs::read_to_string(config.join("autostart/still.desktop")).is_ok_and(|t| t.lines().any(|l| l == exec_line(executable)))
}

fn set_login_in(config: &Path, executable: &Path, enabled: bool) -> io::Result<()> {
    let file = config.join("autostart/still.desktop");
    if !enabled {
        return match fs::remove_file(file) { Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e), _ => Ok(()) };
    }
    fs::create_dir_all(config.join("autostart"))?;
    fs::write(file, format!("[Desktop Entry]\nType=Application\nName=Still\nComment=Desktop clock\n{}\nIcon=still\nTerminal=false\nX-GNOME-Autostart-enabled=true\nX-KDE-autostart-after=panel\n", exec_line(executable)))
}

/// Whether the login entry starts this copy of Still.
pub fn login_enabled() -> bool { login_enabled_in(&config_home(), &super::executable()) }
pub fn set_login(enabled: bool) -> io::Result<()> { set_login_in(&config_home(), &super::executable(), enabled) }

// ---- Window hints ----

/// A second, small X11 connection for requests winit does not offer.
pub struct Desktop { x: Option<(RustConnection, u32)> }

impl Desktop {
    pub fn connect() -> Self {
        Desktop { x: x11rb::connect(None).ok().map(|(c, screen)| { let root = c.setup().roots[screen].root; (c, root) }) }
    }

    /// Displays with the space left by panels. Asks the X server each time, because winit keeps
    /// listing a display after it is unplugged; winit's list only supplies each display's scale.
    pub fn displays(&self, window: &Window) -> Vec<DisplayArea> {
        let known: Vec<MonitorHandle> = window.available_monitors().collect();
        let mut displays = self.monitors().unwrap_or_default();
        if displays.is_empty() {
            let primary = window.primary_monitor();
            displays = known.iter().map(|m| (m.name().unwrap_or_default(), m.position().into(), m.size().into(), primary.as_ref() == Some(m))).collect();
        }
        let work = self.work_area();
        displays.into_iter().enumerate().map(|(i, (name, (mut x, mut y), (mut w, mut h), primary))| {
            if let Some((wx, wy, ww, wh)) = work {
                let (left, top) = (x.max(wx), y.max(wy));
                let (right, bottom) = ((x + w).min(wx + ww), (y + h).min(wy + wh));
                if right > left && bottom > top { (x, y, w, h) = (left, top, right - left, bottom - top); }
            }
            let scale = known.iter().find(|m| m.name().as_deref() == Some(&name)).map_or(window.scale_factor(), |m| m.scale_factor()).max(0.1);
            DisplayArea { name: if name.trim().is_empty() { format!("display-{}", i + 1) } else { name }, x, y, width: w, height: h, scale, primary }
        }).collect()
    }

    #[allow(clippy::type_complexity)]
    fn monitors(&self) -> Option<Vec<(String, (f64, f64), (f64, f64), bool)>> {
        use x11rb::protocol::randr::ConnectionExt as _;
        let (c, root) = self.x.as_ref()?;
        let reply = c.randr_get_monitors(*root, true).ok()?.reply().ok()?;
        Some(reply.monitors.iter().map(|m| {
            let name = c.get_atom_name(m.name).ok().and_then(|n| n.reply().ok()).map(|n| String::from_utf8_lossy(&n.name).into_owned()).unwrap_or_default();
            (name, (m.x as f64, m.y as f64), (m.width as f64, m.height as f64), m.primary)
        }).collect())
    }

    fn work_area(&self) -> Option<(f64, f64, f64, f64)> {
        let (c, root) = self.x.as_ref()?;
        let atom = c.intern_atom(true, b"_NET_WORKAREA").ok()?.reply().ok()?.atom;
        let reply = c.get_property(false, *root, atom, AtomEnum::CARDINAL, 0, 4).ok()?.reply().ok()?;
        let v: Vec<f64> = reply.value32()?.map(|v| v as f64).collect();
        if v.len() == 4 { Some((v[0], v[1], v[2], v[3])) } else { None }
    }

    fn send(&self, window: &impl HasWindowHandle, message: &str, data: &[&str], numbers: [u32; 5]) -> Option<()> {
        let (c, root) = self.x.as_ref()?;
        let atom = |name: &str| Some(c.intern_atom(false, name.as_bytes()).ok()?.reply().ok()?.atom);
        let mut values = numbers;
        for (i, name) in data.iter().enumerate() { values[i + 1] = atom(name)?; }
        let event = ClientMessageEvent::new(32, xid(window)?, atom(message)?, values);
        c.send_event(false, *root, EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY, event).ok()?;
        c.flush().ok()
    }

    /// Before the window appears: ask to be placed on every virtual desktop.
    pub fn prepare(&self, window: &Window) {
        let (Some((c, _)), Some(id)) = (&self.x, xid(window)) else { return };
        if let Some(reply) = c.intern_atom(false, b"_NET_WM_DESKTOP").ok().and_then(|r| r.reply().ok()) {
            let _ = c.change_property32(PropMode::REPLACE, id, reply.atom, AtomEnum::CARDINAL, &[u32::MAX]);
            let _ = c.flush();
        }
    }

    /// Keeps the clock out of the taskbar, pager and Alt+Tab, and on every virtual desktop.
    pub fn widget_hints(&self, window: &Window) {
        self.send(window, "_NET_WM_STATE", &["_NET_WM_STATE_SKIP_TASKBAR", "_NET_WM_STATE_SKIP_PAGER"], [1, 0, 0, 1, 0]);
        self.send(window, "_NET_WM_STATE", &["_KDE_NET_WM_STATE_SKIP_SWITCHER", "_NET_WM_STATE_STICKY"], [1, 0, 0, 1, 0]);
        // The clock is never activated on purpose, so it does not need the attention flag.
        self.send(window, "_NET_WM_STATE", &["_NET_WM_STATE_DEMANDS_ATTENTION"], [0, 0, 0, 1, 0]);
        self.send(window, "_NET_WM_DESKTOP", &[], [u32::MAX, 1, 0, 0, 0]);
    }

    /// Raises the clock without giving it the keyboard. Source 2 passes focus-stealing prevention.
    pub fn raise(&self, window: &Window) { self.send(window, "_NET_RESTACK_WINDOW", &[], [2, 0, 0, 0, 0]); }

    /// Raises a window and gives it the keyboard.
    pub fn activate(&self, window: &impl HasWindowHandle) { self.send(window, "_NET_ACTIVE_WINDOW", &[], [2, 0, 0, 0, 0]); }
}

fn xid(window: &impl HasWindowHandle) -> Option<u32> {
    match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Xlib(h) => Some(h.window as u32),
        RawWindowHandle::Xcb(h) => Some(h.window.get()),
        _ => None,
    }
}

/// Plasma does not apply the X11 "all desktops" request to XWayland windows, so ask KWin itself
/// through its scripting interface. Does nothing elsewhere, or if busctl is missing.
pub fn pin_to_all_desktops() {
    if !std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|d| d.to_uppercase().contains("KDE")) { return; }
    let _ = crate::small_thread("kwin", || {
        let pid = std::process::id();
        let script = crate::instance::runtime_dir().join(format!("still-kwin-{pid}.js"));
        let name = format!("still-pin-{pid}");
        let code = format!("for (const w of workspace.windowList()) {{\n  if (w.pid === {pid} && String(w.caption).indexOf(\"desktop clock\") >= 0) {{ w.onAllDesktops = true; w.skipTaskbar = true; w.skipPager = true; w.skipSwitcher = true; }}\n}}\n");
        if fs::write(&script, code).is_err() { return; }
        let scripting = |method: &str, signature: &str, args: &[&str]| busctl("/Scripting", "org.kde.kwin.Scripting", method, signature, args);
        scripting("unloadScript", "s", &[&name]);
        let loaded = scripting("loadScript", "ss", &[&script.to_string_lossy(), &name]);
        if let Some(id) = loaded.and_then(|l| l.trim().strip_prefix("i ").and_then(|n| n.parse::<u32>().ok())) {
            busctl(&format!("/Scripting/Script{id}"), "org.kde.kwin.Script", "run", "", &[]);
        }
        std::thread::sleep(Duration::from_millis(500));
        scripting("unloadScript", "s", &[&name]);
        let _ = fs::remove_file(script);
    });
}

/// Whether the desktop asks apps for a light appearance, from the settings portal.
pub fn prefers_light() -> bool {
    Command::new("busctl").args(["--user", "--timeout=2", "call", "org.freedesktop.portal.Desktop", "/org/freedesktop/portal/desktop",
        "org.freedesktop.portal.Settings", "Read", "ss", "org.freedesktop.appearance", "color-scheme"])
        .stdin(Stdio::null()).stderr(Stdio::null()).output()
        .is_ok_and(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).trim().ends_with("u 2"))
}

fn busctl(path: &str, interface: &str, method: &str, signature: &str, args: &[&str]) -> Option<String> {
    let mut command = Command::new("busctl");
    command.args(["--user", "--timeout=3", "call", "org.kde.KWin", path, interface, method]);
    if !signature.is_empty() { command.arg(signature).args(args); }
    let out = command.stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Keeps the C library from holding on to memory the clock has finished with.
pub fn limit_memory() {
    // SAFETY: plain allocator settings, made before any other thread starts.
    unsafe {
        libc::mallopt(libc::M_ARENA_MAX, 1);
        libc::mallopt(libc::M_MMAP_THRESHOLD, 64 * 1024);
        libc::mallopt(libc::M_TRIM_THRESHOLD, 64 * 1024);
    }
}

/// Returns freed memory to the system after a large, temporary use.
pub fn release_memory() {
    // SAFETY: has no preconditions.
    unsafe { libc::malloc_trim(0); }
}

/// Calls `f` when the session ends or the installer asks the clock to close.
pub fn on_terminate(f: impl Fn() + Send + 'static) {
    use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
    if let Ok(mut signals) = signal_hook::iterator::Signals::new([SIGTERM, SIGINT, SIGHUP]) {
        let _ = crate::small_thread("signals", move || for _ in signals.forever() { f(); });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn login_entry_matches_the_installer_and_the_csharp_edition() {
        let config = std::env::temp_dir().join(format!("still-login-{}", std::process::id()));
        let exe = Path::new("/home/me/.local/opt/still/still");
        assert!(!login_enabled_in(&config, exe));
        set_login_in(&config, exe, true).unwrap();
        let text = fs::read_to_string(config.join("autostart/still.desktop")).unwrap();
        assert_eq!(text, "[Desktop Entry]\nType=Application\nName=Still\nComment=Desktop clock\nExec=\"/home/me/.local/opt/still/still\"\nIcon=still\nTerminal=false\nX-GNOME-Autostart-enabled=true\nX-KDE-autostart-after=panel\n");
        assert!(login_enabled_in(&config, exe));
        assert!(!login_enabled_in(&config, Path::new("/elsewhere/still")), "another copy's entry is not ours");
        set_login_in(&config, exe, false).unwrap();
        set_login_in(&config, exe, false).unwrap();
        assert!(!login_enabled_in(&config, exe));
        assert_eq!(exec_line(Path::new("/a \"b\"/$c")), "Exec=\"/a \\\"b\\\"/\\$c\"");
        fs::remove_dir_all(config).unwrap();
    }
}
