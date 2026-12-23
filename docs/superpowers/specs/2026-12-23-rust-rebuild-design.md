# Still in Rust: design

Approved 2026-12-23 ("do what is best", in reply to the proposed design).

## Intent
**Danny's main purpose: cut memory use. Over 100 MB for one clock is too much.** One codebase is a bonus.
Baseline on his machine: 48 MB executable, 167 MB PSS (214 MB RSS).

## Goals
- Linux first. The C# Windows and macOS apps stay shipped and untouched until Rust replaces them.
- Same features and look: 16 presets, 8 layouts, calendar, weather, six Settings pages, About, tray, update check.
- Reads and writes the existing `~/.config/still/settings.json`; `still-theme:` strings work both ways with C#.
- Same desktop behaviour: drag, resize grip, lock, click-through, topmost, all desktops, autostart, second launch unlocks and opens Settings.
- **The running clock stays under 15 MB PSS** with Settings closed, tray and weather included. Measured, not estimated.
- A much smaller download.

## Non-goals
Redesign, new features, Windows/macOS Rust releases in this phase, Store submission.

## Anti-goals
Losing saved settings or position; a preset that visibly differs from the original; removing C# early.

## Constraints
- KDE Plasma 6 Wayland is the test desktop; the widget runs through XWayland as today, because Wayland gives clients no positioning.
- Network only for Check for updates and enabled Weather. No telemetry, no root.
- Platform code sits behind a small module so Windows and macOS can follow.

## Approaches
1. **A bare window for the clock, Slint only for Settings (chosen, revised 2026-12-23 after Danny named memory as the purpose).** The clock process is winit + softbuffer with a CPU-drawn face. Settings and About run in a second process that starts on demand and exits when closed, so the toolkit never stays in memory. Forecast downloads also run in a short-lived process. Measured empty windows: winit 2.8 MB PSS, Slint 11.4 MB. Both work on all three systems.
1b. Slint for everything (the first choice). Simpler, but about four times the idle memory and it grows after Settings has been opened.
2. GTK4. Good on Linux, heavy to ship on Windows and macOS.
3. egui/eframe. Simple, but needs a GPU context and does not look native to Still's Settings design.
Transparency under XWayland was proven for both on 2026-12-23.

## Verification
- Port the existing core tests.
- Render each preset from C# and Rust at a fixed time and compare them.
- Live check on KDE: transparency, drag, click-through, tray, second launch, autostart; measure RSS and size.

## Release
Built beside the C# code in this repo. Linux becomes 4.0.0. C# is deleted only when all three systems have moved.

## Left to the builder
Crate layout, text and raster libraries, tray library, HTTP client.
