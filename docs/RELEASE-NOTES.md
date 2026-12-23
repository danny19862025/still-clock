Still 4.0.0 rebuilds the Linux app in Rust so the clock uses far less memory.

**Linux**

- **About 12 MB of memory instead of about 165 MB**, measured on KDE Plasma 6 with the same clock.
- **Settings opens as its own process** and gives all its memory back when you close it. Weather downloads work the same way.
- **Smaller download**, with no .NET runtime inside.
- The clock, all sixteen presets, Settings, tray menu and shortcuts look and work as before. Your settings, position and start-at-login choice are kept.
- Alt+letter shortcuts for individual settings are gone. Tab, arrow keys, Ctrl+1 to Ctrl+6 and F1 still work.
- Needs glibc 2.35 or newer (Ubuntu 22.04, Debian 12, Fedora 36 or later).

**Windows and macOS** have no changes in this version. The number moves so all three stay in step.

Windows: open About and press Check for updates, or download Still-Setup-win-x64.exe and run Setup.

macOS: download Still-macos-arm64.dmg (Apple Silicon) or Still-macos-x64.dmg (Intel), drag Still to Applications, then run `xattr -cr /Applications/Still.app` in Terminal before first launch.

Linux: download Still-linux-x64.tar.gz, then run: tar -xzf Still-linux-x64.tar.gz && cd Still-linux-x64 && ./install.sh

The downloads are unsigned. SHA256SUMS.txt contains the checksums of all five packages.
