# Still

<p>
  <a href="https://danny19862025.github.io/still-clock/">
    <img src="website/favicon.svg" alt="Still website" width="24" height="24" align="absmiddle">
    <strong>Website — danny19862025.github.io/still-clock</strong>
  </a>
</p>

A simple, customizable desktop clock for Windows 11, Linux and macOS.

Still is an actual borderless desktop widget with a separate settings window
and notification-area (system tray / menu bar) menu. The Linux edition is written in Rust
and uses about 12 MB of memory. Windows and macOS use C# / .NET 10 LTS (WPF and
Avalonia). All three read the same settings and themes. No web view, server, account, telemetry,
plugins, or administrator/root privileges. Still goes online only when you
press **Check for updates** (GitHub) or turn on **Weather** (Open-Meteo, every
15 minutes, sending only the location you chose).

Made by Danny Rudd. If Still brightens your desktop, you can
[buy me a coffee](https://buymeacoffee.com/danny1986) ☕

![Still settings window showing Poster layout, Week calendar, Weather panel, and all six tabs](docs/images/settings-v2.8.png)

| Flip | Flip Light |
| --- | --- |
| ![Flip preset](docs/images/preset-flip.png) | ![Flip Light preset](docs/images/preset-flip-light.png) |

![Spaced preset](docs/images/preset-spaced.png)

| Poster | Signature |
| --- | --- |
| ![Poster preset](docs/images/preset-poster.png) | ![Signature preset](docs/images/preset-signature.png) |
| **Midnight** | **Arc** |
| ![Midnight preset](docs/images/preset-midnight.png) | ![Arc preset](docs/images/preset-arc.png) |
| **Split** | |
| ![Split preset](docs/images/preset-split.png) | |
| **Neon** | **HUD** |
| ![Neon preset](docs/images/preset-neon.png) | ![HUD preset](docs/images/preset-hud.png) |
| **Holo** | **Terminal** |
| ![Holo preset](docs/images/preset-holo.png) | ![Terminal preset](docs/images/preset-terminal.png) |

*Actual Windows renders (`Still.exe --capture` and live Settings capture). The grey backdrop stands in for a wallpaper.*

## Install on Windows 11

**[Download the Still installer](https://github.com/danny19862025/still-clock/releases/latest/download/Still-Setup-win-x64.exe)** · [Microsoft Store](https://apps.microsoft.com/detail/9np3j0vcgtzp) · [Portable ZIP](https://github.com/danny19862025/still-clock/releases/latest/download/Still-win-x64.zip) · [All releases](https://github.com/danny19862025/still-clock/releases)

1. Exit an older Still from its notification-area clock icon > **Exit Still**. Closing Settings leaves the clock running.
2. Download and run **Still-Setup-win-x64.exe** from the latest release.
3. Follow Setup. Still installs for your Windows user, adds a Start menu shortcut, and offers an optional desktop shortcut.
4. Launch Still and pick a preset such as **Flip**, **Minimal**, **Poster** or **Split**. Drag the clock to move it; double-click it to open Settings.

The installer includes .NET, requires no administrator privileges, and targets Intel/AMD x64 Windows 11. Preferences remain in `%LOCALAPPDATA%\Still` across upgrades and uninstall. Remove the app using **Windows Settings > Apps > Installed apps > Still > Uninstall**. Uninstall also removes the app's sign-in entry when it points to the installed copy.

Still is also on the **[Microsoft Store](https://apps.microsoft.com/detail/9np3j0vcgtzp)**, which installs and updates it for you.

The release is unsigned. Checksums are published in **SHA256SUMS.txt** alongside the downloads.

For portable use, extract **Still-win-x64.zip** into a permanent folder and run **Still.exe**. Keep every file together. To update a portable copy, exit Still and replace its files. To remove it, disable launch at sign-in, exit Still and delete its folder.

## Install on Linux

**[Download Still for Linux x64](https://github.com/danny19862025/still-clock/releases/latest/download/Still-linux-x64.tar.gz)** · [All releases](https://github.com/danny19862025/still-clock/releases)

```sh
tar -xzf Still-linux-x64.tar.gz
cd Still-linux-x64
./install.sh
```

`install.sh` installs for your user only, without root: the app goes to
`~/.local/opt/still`, a `still` command to `~/.local/bin`, and **Still** appears in
your application menu. It starts Still when it finishes and sets it to start when you
log in (use `./install.sh --no-autostart` to skip that, or switch it off in Settings). Run it again from a newer
download to upgrade; a running Still is closed (saving its settings) and restarted.
To remove Still, run `~/.local/opt/still/uninstall.sh` (add `--purge` to also delete
your settings). You can also run `./still` straight from the extracted folder.

The download is one small native executable. It needs fontconfig and glibc 2.35 or
newer, which desktop distributions from 2022 onwards include. It targets Intel/AMD x64. It is tested on Arch Linux with KDE Plasma 6
(Wayland), and should work on any distribution with a compositing X11 or Wayland
desktop. Still uses X11 through XWayland on Wayland sessions, which Plasma, GNOME and
most other desktops provide by default.

Linux notes:

- **Memory:** the clock is one small process. Settings and each weather download run as
  separate short-lived processes, so their memory is returned as soon as they finish.
- **Tray icon:** Still uses the standard StatusNotifierItem tray. KDE Plasma shows it
  out of the box; GNOME needs the *AppIndicator and KStatusNotifierItem Support*
  extension. Without a tray, launch Still again (from the menu or with `still`): a
  second launch unlocks the clock, restores interaction and opens Settings.
- **Fonts:** Inter, Barlow, Kaushan Script and Share Tech Mono are built in. The
  presets name Windows fonts (Segoe UI, Bahnschrift, Segoe Script, Cascadia Mono); on
  Linux they are drawn with those built-in equivalents. Any installed font can be picked.
- **Themes are shared:** *Copy theme* on Windows and *Paste theme* on Linux (or the
  other way round) carries a look across.
- Preferences are stored in `~/.config/still/settings.json`. **Launch Still when I
  log in** adds `~/.config/autostart/still.desktop`.
- The widget skips the taskbar, pager and Alt+Tab and appears on every virtual desktop
  (on KDE Plasma, Still asks KWin for this through its scripting interface). Transparency needs a compositor (standard on Plasma, GNOME and most others).

## Install on macOS

**[Download Still for Apple Silicon (M1–M4)](https://github.com/danny19862025/still-clock/releases/latest/download/Still-macos-arm64.dmg)** · [Intel Mac DMG](https://github.com/danny19862025/still-clock/releases/latest/download/Still-macos-x64.dmg) · [All releases](https://github.com/danny19862025/still-clock/releases)

1. Download **Still-macos-arm64.dmg** (Apple Silicon) or **Still-macos-x64.dmg** (Intel). Each disk image is self-contained and includes .NET.
2. Open the DMG and drag **Still** into **Applications** (or `~/Applications` if you prefer no administrator prompt).
3. Because the release is unsigned, remove macOS's quarantine flag once in Terminal before launching Still:

```sh
xattr -dr com.apple.quarantine /Applications/Still.app
```

4. Open **Still** from Applications or Spotlight, then pick a preset. Drag the clock to move it; double-click it to open Settings.

### With Homebrew

```sh
brew tap danny19862025/still-clock https://github.com/danny19862025/still-clock
brew install --cask danny19862025/still-clock/still
xattr -dr com.apple.quarantine /Applications/Still.app
```

The last line is needed because the release is unsigned; run it again after each `brew upgrade --cask danny19862025/still-clock/still`. Remove Still with `brew uninstall --cask danny19862025/still-clock/still` (add `--zap` to also delete your settings and login item).

macOS notes:

- **Menu bar app:** Still runs in the menu bar without a Dock icon, skips Cmd+Tab, and appears on every Space.
- **Click-through:** Supported natively via `NSWindow.ignoresMouseEvents`. Use the menu bar clock icon > **Unlock and restore interaction** (or launch Still again) to regain control.
- **Preferences & login item:** Preferences are stored in `~/Library/Application Support/still/settings.json`. **Launch Still when I log in** creates `~/Library/LaunchAgents/io.github.danny19862025.still.plist`.
- **Themes are shared:** *Copy theme* and *Paste theme* work across Windows, Linux and macOS.
- **Uninstall:** Drag **Still** to the Trash, or run `/Applications/Still.app/Contents/Resources/uninstall.sh` (add `--purge` to also delete your settings). Requires macOS 12 or newer; checksums are in **SHA256SUMS.txt**.

### Everyday controls

Settings has six pages (**Ctrl+1–6**):

- **Sidebar:** the six pages, then **Show clock**, **About** (or **F1**) and **Buy me a coffee**. A live preview stays above every page.
- **Theme:** a live gallery of all sixteen presets, one-click colours, the window appearance (Dark, Light or Match Windows/system), theme sharing (**Copy theme** / **Paste theme**) and **Reset to defaults**.
- **Style:** layout (Classic, Poster, Script, Overlay, Arc, Split, Spaced or Flip), scale, text size, opacity, font, weight, letter spacing, text and accent colours (pick one or type a hex code such as `#E8A92C`), time format, seconds, AM/PM, weekday, date and uppercase. Options that only suit one layout, such as alignment or the handwriting font, appear when you pick it.
- **Effects:** seconds indicator, blinking separator, background (Transparent, Card or Solid) with its colour, opacity, corner radius and scanlines, frame, header text, time zone, and an optional glow.
- **Calendar:** an optional calendar with the clock. Pick a mode from live previews: **Month** (the whole month), **Week** (this week) or **Strip** (every day of the month in one row). Place it below or to the right of the clock, choose the first day of the week, and show week numbers, dimmed weekends and days from neighbouring months. Today is marked in the accent colour. Off by default; it stays when you switch presets.
- **Weather:** an optional weather panel. Turn it on or off, search for any city or town to change the location, show or hide the location name, sunrise/sunset and tonight's summary, and place it below or to the right of the clock.
- **Advanced:** position (lock, click-through, always-on-top), startup, displays and optional custom text.
- **Notification-area clock icon:** settings, show/hide, unlock, About, Check for updates, Buy Me a Coffee and exit. Windows may put the icon under the up arrow.

### Weather

| Neon with weather | Flip Light with weather on the right |
| --- | --- |
| ![Neon with the weather panel](docs/images/weather-neon.png) | ![Flip Light with the weather panel to the right](docs/images/weather-flip-light.png) |

Turn on **Settings > Weather > Show weather** to add the current weather to any
clock look:

- **Location:** the place name, such as SYDNEY, across the top (switch it off if you prefer).
- **Now:** a line icon that changes with the conditions and with day or night, the temperature in °C, and the condition, such as "Partly Cloudy".
- **Sun:** sunrise and sunset times.
- **Tonight**, covering 6 pm to 6 am: the most common conditions, the overnight low, and the average wind direction and speed in km/h.

It starts on Sydney. Type a city or town under **Change location**, press
Enter, and pick the right match. The panel uses your clock's font, colours and
glow, and sits below or to the right of the clock and calendar.

Weather is **off by default**. While it's on, Still downloads a forecast from
[Open-Meteo](https://open-meteo.com) every 15 minutes. That's free and needs no
account. Only the chosen location's coordinates are sent. After a failed
download it retries after 2 minutes and keeps the last forecast showing. Your
location stays on your computer and is never included in a copied theme.
Weather data by Open-Meteo.com, licensed
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

![Weather settings](docs/images/settings-weather.png)

### About and updates

| Dark | Light |
| --- | --- |
| ![About Still in dark mode](docs/images/about-dark.png) | ![About Still in light mode](docs/images/about-light.png) |

**About Still** shows the version, who made it, and links to the
[GitHub repository](https://github.com/danny19862025/still-clock), the issue
tracker and [Buy Me a Coffee](https://buymeacoffee.com/danny1986).

**Check for updates** asks GitHub for the latest stable release. Nothing is
checked automatically. When a newer version exists:

- **Windows (installed with Setup):** **Download and install** fetches
  `Still-Setup-win-x64.exe`, checks its SHA-256 against the release's
  `SHA256SUMS.txt`, and refuses it if they differ. Setup then updates Still in
  place and reopens it, keeping your settings.
- **Windows portable copy and Linux:** the button opens the release page to
  download the ZIP or `Still-linux-x64.tar.gz`.

The settings window's **Dark / Light / Match system** choice stays on your
computer and is never included in a copied theme. The live preview and preset
cards use the same grey in every mode, because it stands in for your wallpaper.

### Sixteen starting points

- **Poster:** a huge slate day number with the bold month across it, the time and a fine underline beneath, and the weekday up the side.
- **Signature:** the Script layout. A tall, narrow white day number, the month running up its side, a blue handwritten weekday sweeping across it, and a bold time beneath.
- **Midnight:** the Overlay layout. A big see-through condensed time, a white handwritten weekday across it, and a condensed ordinal date such as 27TH FEBRUARY 2026.
- **Arc:** hours stacked over minutes, with a teal arc and a small date such as 17 Tue Sep beneath. Turn on a seconds indicator and the arc sweeps with the seconds.
- **Flip** (default) and **Flip Light:** a split-flap clock. Each digit sits on its own tile with a split line and hinge tabs, inside a tray, under the weekday in amber and the date. Flip is charcoal; Flip Light is warm white. A pin appears when Always on top is on. The tray and tiles take their colours from the background colour, so any colour works.
- **Spaced:** the look of the popular "Mond" desktop skin. A wide, letter-spaced weekday such as MONDAY, the full date beneath (SEPTEMBER 28, 2026 or 28 SEPTEMBER 2026, following your region), and the time between two short rules. The weekday uses **Anurati** if you have installed it (it is free for personal use, so Still cannot include it), and otherwise the bundled **Michroma**. The date and time use the bundled **Quicksand**.
- **Split:** a flat translucent panel with a bold red hour, a dim colon, white minutes with small raised seconds and a compact `2026-NOV-18` date.
- **Neon:** thin digits, a sweeping seconds bar, a blinking colon and an ISO date in soft cyan.
- **Neon Poster:** the Poster layout in magenta.
- **HUD:** a dark card with corner brackets, a UTC offset tag and segmented seconds.
- **Holo:** white digits in a lilac-outlined card with a dotted seconds track.
- **Terminal:** soft green monospace on a solid dark panel.
- **Minimal:** light hours/minutes and date on a transparent surface.
- **Typography:** larger time and weekday on a solid dark card.
- **Glass:** a rounded translucent card with a thin outline.

A preset is only a starting point; every setting can be changed afterwards.
The one-click colours (White, Black, Amber, Sage, Sky, Rose, Lilac, Red) set text
and accent together. Indicators, frames and the optional glow follow the accent
colour. Scanlines appear on Card and Solid backgrounds. Every fill is a flat colour:
there are no gradients, fades or wallpaper blur. A theme or settings file that used
the old gradient text or fade options opens with flat colours.

Fresh installs start on Flip with normal stacking, an unlocked position and login
launch off. Settings files from Still 1.x keep their look: every new effect is off
until you turn it on. Basic customization never needs markup.

**Theme sharing:** *Copy theme* puts a single `still-theme:` line on the clipboard.
*Paste theme* applies one. Themes carry appearance only. Position, lock,
click-through, always-on-top and startup always stay on your PC. Invalid or
oversized themes are rejected, and values are clamped the same way as saved settings.

## Desktop controls

- Drag the unlocked clock to reposition. Drag its lower-right corner to scale;
  the grip appears on hover. Double-click, press **F2** or **Ctrl+,**, or use the
  tray menu to open Settings. Keyboard shortcuts apply while the clock has focus.
- In Settings, **Advanced** contains lock, click-through, always-on-top, startup,
  and buttons to move to each connected display.
- Right-click the **clock icon in the notification area** for Settings,
  Show/Hide, Lock/Unlock, **Unlock and restore interaction**, and Exit.
  Windows may put the icon in the notification-area overflow (the up arrow).
- The explicit restore action disables click-through, unlocks, shows, unminimizes
  and places the clock within a connected display. It always remains available
  from the tray, even when the clock cannot receive mouse input. Launching Still
  again while it is running does the same and opens Settings.
- **Always on top** is independent of lock and defaults off. The clock has no
  border, taskbar button, or Alt+Tab entry. Settings has a normal taskbar entry.
- This is a standard top-level window, **not wallpaper embedding**. Other windows
  can cover it; **Win+D / Show Desktop may hide or minimize it**, including with
  always-on-top enabled. Use the tray's **Show clock** or **Unlock and restore
  interaction** to restore it. Pin the tray icon for easier access.
- The saved display and offsets use device-independent units relative to that
  display's working area. Physical monitor origins can be negative. Positions
  are clamped; a disconnected display falls back to the primary display. Oversized
  widgets scale down to fit the working area. The app is Per-Monitor V2 DPI aware.
- Size is content-driven; the font-size and overall-scale choices determine it
  and are saved. There is one clock and one app instance per user session.
- Login launch uses the current user's Windows Run entry, off initially. Settle
  the executable in its permanent folder first. Disable and re-enable after
  moving it. Exit does not remove the startup preference; switch it off before
  deleting the portable app. Windows startup policy can override this preference.

Settings supports Tab/Shift+Tab, Space, arrow keys, labelled controls and access
keys. **Ctrl+1–6** switches Theme/Style/Effects/Calendar/Weather/Advanced. **Reset defaults**
restores appearance and interaction defaults and disables login launch; it keeps
the current position. The tray restore action recovers visibility and interaction.

## Advanced, optional

Turn on **Use custom text** in Advanced. Up to three lines and 240 characters;
first line large, others smaller. Insert placeholders using buttons or type:

```text
{time} {ampm}
{weekday}
{day} {month} {year}
```

| Placeholder | Meaning |
| --- | --- |
| `{time}` | Hours/minutes, follows 12/24-hour and seconds settings |
| `{hour}` | Two-digit hour in selected format |
| `{minute}`, `{second}` | Two-digit minute or second |
| `{ampm}` | Regional AM/PM in 12-hour mode, empty in 24-hour mode |
| `{weekday}` | Full regional weekday name |
| `{date}` | Day, full month name and year |
| `{day}`, `{month}`, `{year}` | Two-digit day, full month name, four-digit year |

Placeholders are case-sensitive. All other characters are literal plain text.
Unmatched braces, unknown placeholders, empty text and overlong layouts produce
an inline validation message; the last valid template continues to preview and
save. There is no HTML/CSS subset, scripts, expression evaluation, remote content,
filesystem lookup, command launching, animation, or compatibility layer for Plasma
templates. In Advanced mode the template determines visible text; weekday/date/
AM-PM checkboxes apply to presets. `{time}` still follows seconds and time format.

## Local preferences and timekeeping

`%LOCALAPPDATA%\Still\settings.json` stores appearance, size/scale, display,
position and behaviour. Writes use a temporary file and atomic replacement.
Malformed files are copied to `settings.json.damaged` where possible, then safe
defaults load. Invalid fields are normalized. A save failure leaves session
changes active and displays a status message in Settings. Delete the JSON while
Still is stopped for a fresh start. Startup registration is maintained separately
in your user profile.

The clock samples **DateTime.Now** on each refresh, never increments a counter.
The timer aligns to the next second only when visible seconds require it;
otherwise it aligns to the next minute. With both clock and Settings hidden,
there is no ticking. Windows time, power, regional/timezone and display notifications
refresh/reposition as appropriate. Tray restoration handles Explorer restart.

## Build, test, publish

Use the **.NET 10 SDK**, supported through November 2028. Windows is required
to run WPF; Linux can cross-compile with `EnableWindowsTargeting` (already set).
An internet connection is needed to restore SDK runtime/reference packs during
the build, never to run the app.

```powershell
dotnet run --project tests/Still.Tests -c Release
dotnet run --project src/Still.App -c Release
powershell -ExecutionPolicy Bypass -File scripts/publish.ps1
```

Direct reproducible x64 publish command (from this directory):

```powershell
dotnet publish src/Still.App -c Release -r win-x64 --self-contained true -o artifacts/Still-win-x64 -p:DebugType=None -p:DebugSymbols=false
```

The release folder includes the .NET desktop runtime. Keep all files together for portable use; the installer packages them automatically.

To build the installer, install Inno Setup 6.3+ or 7 and run:

```powershell
./scripts/build-installer.ps1
```

The installer is written to `artifacts/Still-Setup-win-x64.exe`. GitHub Actions tests and packages app changes on main. After bumping the app version, run the Windows release workflow manually to publish a new versioned release.

Do not enable trimming for WPF. For a smaller download on machines with the
.NET 10 **Desktop Runtime** already installed:

```powershell
dotnet publish src/Still.App -c Release -r win-x64 --self-contained false -o artifacts/Still-framework-dependent
```

Tests are a dependency-free executable: any failure returns a nonzero exit code.
They cover time boundaries/localization, safe formatting, adaptive scheduling,
settings round-trips/recovery/write failures and off-screen/mixed-DPI restoration.
See [verification](docs/VERIFICATION.md) for exact verified and unverified scope.

On Windows, run `Still.exe --capture` from a writable release folder to export
**actual WPF renders** of all sixteen presets and settings into `screenshots/` beside
the executable. This is optional and does not change saved appearance preferences.
Screenshots do not establish native interaction correctness; use the manual
Windows checklist as well.

### Linux

Use a current stable Rust toolchain, a C compiler, `pkg-config` and the fontconfig
development files, on Linux x64 or arm64:

```sh
cd rust && cargo run --release -p still          # run from source
bash scripts/publish-linux.sh                    # tests + artifacts/Still-linux-<arch>.tar.gz
```

The release workflow builds the Linux package on Ubuntu alongside the Windows
installer and attaches both to each GitHub release.

`still --capture` saves renders of all sixteen presets to `screenshots/` in the
current folder.

## Source and attribution

`src/Still.Core` is the platform-independent settings/formatting/placement code.
`src/Still.App` contains the WPF UI, Win32 interaction and tray integration.
`src/Still.Linux` is the Avalonia edition that the macOS app is built from.
`rust/` is the Linux edition: `still-core` (settings, wording, dates, weather),
`still-face` (draws the clock) and `still` (the clock window, tray, and Settings made
with [Slint](https://slint.dev)).
`tests/Still.Tests` runs core regression tests on Linux or Windows.

Inspired by [HTML Clock for Plasma](https://github.com/MarcinOrlowski/html-clock-plasmoid).
See [the design review](docs/REFERENCE-REVIEW.md) and
[third-party attribution](THIRD-PARTY-NOTICES.md). No source, templates or visual
assets from that project are copied. Still uses the MIT licence.
