//! Still, a desktop clock.
//!
//! The clock is one small process. Settings and About (`--settings-ui`) and each forecast download
//! (`--fetch-weather`) run as short-lived copies of the same program, so their memory goes when they do.
mod app;
mod capture;
mod forecast;
mod instance;
mod ipc;
mod net;
mod platform;
mod settings;
mod tray;

const HELP: &str = "Still, a desktop clock.

  still              start the clock (or bring up Settings if it is already running)
  still --settings   start with Settings open
  still --capture    save renders of every preset to ./screenshots
  still --version    print the version";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |flag: &str| args.iter().any(|a| a == flag);
    let code = if has("--help") || has("-h") {
        println!("{HELP}");
        0
    } else if has("--version") {
        println!("Still {}", still_core::VERSION);
        0
    } else if args.first().is_some_and(|a| a == "--fetch-weather") {
        net::fetch_weather(&args[1..])
    } else if args.first().is_some_and(|a| a == "--settings-ui") {
        std::io::copy(&mut std::io::stdin(), &mut std::io::stderr()).map_or(1, |_| 0)
    } else if has("--capture") {
        capture::run()
    } else {
        clock(has("--settings"))
    };
    std::process::exit(code);
}

fn clock(open_settings: bool) -> i32 {
    let dir = instance::runtime_dir();
    let Some(instance) = instance::acquire(&dir) else {
        if instance::signal(&dir, "show") { return 0; }
        eprintln!("Still is already running. Use its clock icon in the system tray to open Settings or unlock it.");
        return 1;
    };
    platform::limit_memory();
    match app::run(&instance, open_settings) {
        Ok(()) => 0,
        Err(e) => { eprintln!("Still could not open a window: {e}"); 1 }
    }
}

/// A named thread with a small stack; the clock's helpers do little and mostly sleep.
pub fn small_thread(name: &str, f: impl FnOnce() + Send + 'static) -> std::io::Result<()> {
    std::thread::Builder::new().name(name.into()).stack_size(256 * 1024).spawn(f).map(|_| ())
}
