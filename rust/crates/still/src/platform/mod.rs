//! Desktop integration. Each system gets one module with the same functions.
use std::path::PathBuf;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::*;

/// This program, for the login entry and for starting Settings.
pub fn executable() -> PathBuf {
    let path = std::env::current_exe().unwrap_or_else(|_| "still".into());
    // After an upgrade replaces the running file, Linux adds a marker to its old name.
    match path.to_str().and_then(|p| p.strip_suffix(" (deleted)")) { Some(p) => p.into(), None => path }
}

/// Opens a fixed https link in the default browser.
pub fn open_link(url: &str) {
    if !url.starts_with("https://") { return; }
    if let Ok(mut child) = std::process::Command::new("xdg-open").arg(url).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn() {
        let _ = crate::small_thread("link", move || { let _ = child.wait(); });
    }
}
