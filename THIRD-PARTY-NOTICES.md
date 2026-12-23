# Inspiration and attribution

Still is an independent desktop application inspired by the configurable layouts
and live previews of **HTML Clock for Plasma**, by Marcin Orlowski:
https://github.com/MarcinOrlowski/html-clock-plasmoid

Inspected revision: `e725ef960231a00a99f6942d9fd9bd694a8c0781`.
Upstream README, metadata and source headers identify the licence as MIT and
copyright ©2020–2026 Marcin Orlowski <mail (#) marcinorlowski (.) com>.

No upstream source code, templates, graphics, fonts or icons are included in
Still. Its formatter, layouts, UI, and icon are original implementations.
The Linux edition bundles the open-licence fonts listed under *Linux release*.
Placeholder concepts and the product's flexibility are the inspiration; Still
does not implement upstream's markup syntax or claim compatibility with it.
The following standard MIT notice is retained here for clear attribution:

Copyright (c) 2020–2026 Marcin Orlowski

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

# Runtime

Self-contained releases bundle Microsoft's .NET Windows Desktop runtime.
.NET is distributed under MIT and other component licences. Runtime licence
and third-party notices supplied by the publish process are retained in the
release directory. WPF and WinForms are Microsoft .NET components. Windows
system fonts are used from the operating system. The Windows app also bundles
Quicksand and Michroma (SIL Open Font License 1.1, listed below); their licence
texts are in `licences/fonts/` beside Still.exe and in `src/Still.App/Fonts/`.

# Linux release

The Linux executable is written in Rust. It is built from the crates listed, with
their licence texts, in `licences/rust-crates.txt` in the release folder. Among them:

- **Slint** (SixtyFPS GmbH) draws Settings and About, used under the Slint Royalty-free
  Desktop, Mobile, and Web Applications License 2.0: https://slint.dev
- **winit**, **softbuffer**, **tiny-skia**, **rustybuzz**, **ttf-parser**, **ksni**, **x11rb**,
  **ureq** and **rustls** provide the window, drawing, text, tray and downloads.
- Names of months and days, and date orders, for each region come from .NET's culture data,
  which is based on the **Unicode CLDR** (Copyright © 1991-2026 Unicode, Inc., Unicode
  License v3: https://www.unicode.org/license.txt).

# macOS release

The macOS app is self-contained. It bundles:

- **.NET runtime** (Microsoft, MIT and component licences). Licence files are in
  `licences/runtime/` in the release folder.
- **Avalonia** UI framework 11.3, including Avalonia.Controls.ColorPicker and
  Avalonia.Fonts.Inter (AvaloniaUI OÜ, MIT): https://github.com/AvaloniaUI/Avalonia
- **SkiaSharp** and **HarfBuzzSharp** (Microsoft/.NET Foundation, MIT, with native Skia
  and HarfBuzz under their own licences). Licence files are in `licences/`.
- **Tmds.DBus.Protocol** (Tom Deseyn, MIT), used by Avalonia for the tray icon, and
  **MicroCom.Runtime** (AvaloniaUI, MIT).

Fonts in both, each under the SIL Open Font License 1.1 (https://openfontlicense.org). The
licence texts are in `licences/fonts/` and in `rust/assets/fonts/`:

- **Inter**, Copyright 2016 The Inter Project Authors (https://github.com/rsms/inter),
  taken unmodified from the Avalonia.Fonts.Inter package.
- **Barlow**, Copyright 2017 The Barlow Project Authors (https://github.com/jpt/barlow).
- **Kaushan Script**, Copyright (c) 2011 Pablo Impallari (www.impallari.com).
- **Share Tech Mono**, Copyright (c) 2012 Carrois Type Design, Ralph du Carrois.
- **Quicksand**, Copyright 2011 The Quicksand Project Authors
  (https://github.com/andrew-paglinawan/QuicksandFamily). Also bundled on Windows.
- **Michroma**, Copyright 2011 The Michroma Project Authors
  (https://github.com/googlefonts/Michroma-font). Also bundled on Windows.

Anurati is not bundled. The Spaced preset uses it only if you have installed it
yourself, and otherwise draws with Michroma.

The fonts are unmodified and are not sold on their own.

# Weather data (both releases)

When the optional weather panel is turned on, forecasts and place search
results come from **Open-Meteo** (https://open-meteo.com). Weather data by
Open-Meteo.com is licensed under CC BY 4.0
(https://creativecommons.org/licenses/by/4.0/). Still shows this credit in
Settings > Weather. The weather icons are drawn for Still by
`scripts/make-weather-icons.ps1` and are part of this project.
