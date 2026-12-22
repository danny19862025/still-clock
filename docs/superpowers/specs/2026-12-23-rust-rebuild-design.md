# Still in Rust: design

Approved 2026-12-23 ("do what is best", in reply to the proposed design).

## Intent
A smaller, lighter Still with one codebase. (Our reading of the why; not stated by Danny.)
Baseline: C# Linux build is a 48 MB executable using about 199 MB RSS.

## Goals
- Linux first. The C# Windows and macOS apps stay shipped and untouched until Rust replaces them.
- Same features and look: 16 presets, 8 layouts, calendar, weather, six Settings pages, About, tray, update check.
- Reads and writes the existing `~/.config/still/settings.json`; `still-theme:` strings work both ways with C#.
- Same desktop behaviour: drag, resize grip, lock, click-through, topmost, all desktops, autostart, second launch unlocks and opens Settings.
- Materially lower memory use and download size, measured and reported.

## Non-goals
Redesign, new features, Windows/macOS Rust releases in this phase, Store submission.

## Anti-goals
Losing saved settings or position; a preset that visibly differs from the original; removing C# early.

## Constraints
- KDE Plasma 6 Wayland is the test desktop; the widget runs through XWayland as today, because Wayland gives clients no positioning.
- Network only for Check for updates and enabled Weather. No telemetry, no root.
- Platform code sits behind a small module so Windows and macOS can follow.

## Approaches
1. **Slint windows + CPU-drawn clock face (chosen).** One toolkit for all three systems, no GPU context. Risk: transparency and input shape on XWayland, so that is proven first.
2. GTK4. Good on Linux, heavy to ship on Windows and macOS.
3. egui/eframe. Simple, but needs a GPU context and does not look native to Still's Settings design.
If the first proof fails, change toolkit before porting anything else.

## Verification
- Port the existing core tests.
- Render each preset from C# and Rust at a fixed time and compare them.
- Live check on KDE: transparency, drag, click-through, tray, second launch, autostart; measure RSS and size.

## Release
Built beside the C# code in this repo. Linux becomes 4.0.0. C# is deleted only when all three systems have moved.

## Left to the builder
Crate layout, text and raster libraries, tray library, HTTP client.
