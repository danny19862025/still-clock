# Still in Rust (Linux) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Cut the clock's memory use from 167 MB to under 15 MB PSS by replacing the C#/Avalonia Linux build with a Rust one that looks and behaves the same.

**Architecture:** A pure `still-core` crate (settings, formatting, dates, weather and release parsing), a `still-face` crate that lays out and paints the clock into a pixel buffer, and a `still` binary. Run normally it is the clock: a winit window, tray and X11 hints, no toolkit. It starts itself with `--settings-ui` for Settings and About (Slint) and `--fetch-weather` for one download; both exit when done. Clock and Settings exchange one JSON message per line over the child's stdin and stdout, and the clock owns the saved preferences. Settings pages are rows generated in Rust and drawn by one generic Slint page.

**Tech Stack:** Rust 2021, winit 0.30, softbuffer, Slint 1.19 (winit-x11, software renderer, Settings only), tiny-skia, ttf-parser, rustybuzz, fontdb, chrono with locales, serde_json, ureq (rustls), ksni, x11rb.

**Spec:** `docs/superpowers/specs/2026-12-23-rust-rebuild-design.md`

**Proof (done 2026-12-23):** transparent windows work under XWayland on Plasma 6 with both toolkits. PSS: winit 2.8 MB, Slint 11.4 MB, C# 167 MB.

## Global Constraints
- C# sources are the behavioural reference: `src/Still.Core`, `src/Still.Linux`. Copy text, colours, sizes and rules from there exactly.
- C# Windows and macOS code is not modified, except version numbers in Task 7.
- Settings: `$XDG_CONFIG_HOME/still/settings.json`, PascalCase keys, readable by both versions. Themes start `still-theme:`.
- Network only for update checks and enabled weather. User agent `Still-Clock/1.0`, nothing personal.
- The clock process never loads Slint, TLS or the system font list unless the chosen font needs it.
- Rust code lives in `rust/`. Binary name `still`, version 4.0.0.
- Tests never touch the real profile, the installed copy or the running clock.

## Review Focus
- Settings saved by C# with removed or null fields: load, keep the look (Task 1).
- Saved display unplugged: clock appears clamped on the primary display (Task 1).
- Requested font missing, or a weekday name the font has no glyphs for: fallback drawn, never blank or a panic (Task 2).
- Weather response arriving after weather is turned off or moved: ignored (Task 4).
- Socket left by a crashed copy: the next start still works (Task 4).

---

### Task 1: still-core
**Files:** `rust/Cargo.toml`; `rust/crates/still-core/src/{lib,prefs,store,format,locale,calendar,placement,palette,update,weather}.rs`; `rust/crates/still-core/tests/core.rs`

**Produces:** `Preferences` (snake_case fields, `create_default`, `apply_preset`, `normalize`, `export_theme`, `import_theme -> Result<(), String>`, `parse_hex_color`); `SettingsStore::{new, load, save, notice}`; `format::{validate, format, date_parts, compact_time, stacked_time, full_date, ordinal_date, zone_tag, next_update, needs_seconds}`; `Culture::{system, named}`; `calendar::*`; `placement::{restore, capture, DisplayArea, SavedPosition}`; `UiPalette::resolve`; `update::{parse_version, is_newer, parse_latest, summary}`; `weather::{parse, parse_places, condition, icon, forecast_url, search_url, short_place}`.

- [ ] Port every case in `tests/Still.Tests/Program.cs` with identical expected values (the Windows-only installer hash case is dropped). Add `csharp_settings_load_unchanged` using a full C# settings file and `null_strings_fall_back`.
- [ ] Implement until `cargo test -p still-core` passes. Commit.

### Task 2: still-face
**Files:** `rust/crates/still-face/src/{lib,fonts,canvas,face,layouts,panels}.rs`; `rust/assets/{fonts,weather}`; `rust/crates/still-face/examples/render.rs`; `rust/crates/still-face/tests/face.rs`

**Produces:** `Face::new()`, `Face::update(&mut self, &Preferences, NaiveDateTime, &Culture, Option<&WeatherReport>, &str)`, `Face::size() -> (f64, f64)`, `Face::paint(&self, scale: f32) -> Pixmap` (premultiplied RGBA); `fonts::{display_name, choices}`.

- [ ] Render references from C# at 2026-11-12 09:41:28: all presets, plus variants for 12-hour, seconds, each calendar style and placement, weather, glow, frames, indicators, custom text and scale.
- [ ] Tests: every preset and layout has a finite non-zero size and visible ink; size is identical on each day of a year for fixed-reserve layouts; missing font and Japanese weekday draw ink.
- [ ] Implement, then compare: sizes equal to within 1 px and side-by-side images show no visible difference. Commit.

### Task 3: Clock window
**Files:** `rust/crates/still/{Cargo.toml,build.rs}`; `src/{main,app,clock,menu,platform/mod,platform/linux}.rs`

**Produces:** `App` (prefs, `apply`, `unlock`, `toggle_visibility`, `refresh_time`, `save_soon`, `exit`); `platform::{displays, apply_widget_hints, set_click_through, bring_to_front, pin_to_all_desktops, login_enabled, set_login}`.

- [ ] Tests: autostart file contents equal the C# format, written under a temporary config directory.
- [ ] Implement drag, resize grip, double-click, context menu, position save and restore, tick scheduling.
- [ ] Live check with a throwaway profile: transparent, positioned, skip-taskbar/pager/sticky set, input shape empty when click-through is on and restored by unlock. Commit.

### Task 4: Single instance, tray, weather
**Files:** `src/{instance,tray,net,forecast,ipc}.rs`

**Produces:** `instance::{acquire, listen}`; `tray::{start, update}`; `forecast::Service::{sync, refresh}` tagging each request with a generation number; `net::{latest_release, forecast, search}`.

- [ ] Tests: second acquire fails while the first is held; stale socket is replaced; `show` message is delivered; a result from an old generation is dropped.
- [ ] Implement. Live check the tray registers and a second launch unlocks and opens Settings. Commit.

### Task 5: Settings and About
**Files:** `ui/{widgets,settings,about}.slint`; `src/settings/{mod,pages,actions}.rs`; `src/about.rs`

**Produces:** `pages::rows(page, &Preferences, &Context) -> Vec<Row>`; `actions::change(&mut Preferences, id, Value) -> Effect` where `Effect` is `None | Apply | Rebuild`.

- [ ] Tests: for all 8 layouts and 6 pages, every row id accepts its minimum, maximum and each choice and leaves preferences normalized; option visibility matches C# (`Condense` only for Script/Overlay and so on).
- [ ] Implement all six pages, sidebar, live preview, shortcuts (Ctrl+1–6, F1, Esc), Dark/Light/System, clipboard, About with update check.
- [ ] Live check by screenshot of every page in dark and light against the C# window. Commit.

### Task 6: Packaging
**Files:** `scripts/publish-linux.sh`, `packaging/linux/*`, `tests/install_no_start.py`, `THIRD-PARTY-NOTICES.md`

- [ ] Build the same archive layout from Rust, with crate licences generated from `cargo metadata`. Existing installer test passes. Measure size and PSS against the 15 MB limit. Commit.

### Task 7: Release preparation
**Files:** `.github/workflows/release.yml`, both `.csproj` versions, `README.md`, `docs/RELEASE-NOTES.md`

- [ ] All packages carry 4.0.0 so `releases/latest/download` links keep working on Windows and macOS. Version check compares `rust/Cargo.toml` with the csproj files.
- [ ] README and notes say what changed on Linux and that Windows and macOS are unchanged. `src/Still.Linux` stays because macOS still builds from it.
- [ ] Full review, all tests, push to main. Publishing the release stays Danny's call.
