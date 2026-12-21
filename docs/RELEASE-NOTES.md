Still 2.9.0 brings native macOS support alongside Windows 11 and Linux.

- **macOS desktop app:** native Avalonia build for macOS 12+ with Apple Silicon (`Still-macos-arm64.dmg`) and Intel (`Still-macos-x64.dmg`) disk images, self-contained with .NET included.
- **macOS integration:** LaunchAgent auto-start option, preferences stored in `~/Library/Application Support/still`, and an included `uninstall.sh` script inside the app bundle.
- **Update checker:** detects macOS architecture and points to the matching `.dmg` release asset.

Existing Windows and Linux preferences are kept.

Windows: open About and press Check for updates, or download Still-Setup-win-x64.exe and run Setup.

macOS: download Still-macos-arm64.dmg (Apple Silicon) or Still-macos-x64.dmg (Intel), drag Still to Applications, then run `xattr -cr /Applications/Still.app` in Terminal before first launch.

Linux: download Still-linux-x64.tar.gz, then run: tar -xzf Still-linux-x64.tar.gz && cd Still-linux-x64 && ./install.sh

The downloads are unsigned. SHA256SUMS.txt contains the checksums of all five packages.
