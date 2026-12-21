#!/usr/bin/env bash
# Tests, publishes and packages Still for macOS: artifacts/Still-macos-<arch>.dmg
#   scripts/publish-macos.sh [osx-arm64|osx-x64]
set -euo pipefail

runtime=${1:-osx-arm64}
case "$runtime" in
    osx-arm64) arch="arm64" ;;
    osx-x64)   arch="x64" ;;
    *) echo "Runtime must be osx-arm64 or osx-x64." >&2; exit 2 ;;
esac

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
dotnet=${DOTNET:-dotnet}
[ -x "$root/.dotnet/dotnet" ] && [ -z "${DOTNET:-}" ] && dotnet="$root/.dotnet/dotnet"

version=$(sed -n 's:.*<Version>\(.*\)</Version>.*:\1:p' src/Still.Linux/Still.Linux.csproj | head -1)
[ -n "$version" ] || { echo "Could not read version from src/Still.Linux/Still.Linux.csproj" >&2; exit 1; }

"$dotnet" build tests/Still.Tests -c Release --disable-build-servers -m:1
"$dotnet" tests/Still.Tests/bin/Release/net10.0/Still.Tests.dll

name="Still-macos-$arch"
stage="$root/artifacts/$name"
app="$stage/Still.app"
dmg="$root/artifacts/$name.dmg"
rm -rf "$stage" "$dmg"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"

# Keep native .dylib libraries directly inside Still.app/Contents/MacOS so codesign signs every binary cleanly.
"$dotnet" publish src/Still.Linux -c Release -r "$runtime" --self-contained true -o "$app/Contents/MacOS" \
    -p:PublishSingleFile=false -p:DebugType=None -p:DebugSymbols=false --disable-build-servers -m:1
chmod 755 "$app/Contents/MacOS/still"

sed "s|@VERSION@|$version|g" packaging/macos/Info.plist > "$app/Contents/Info.plist"

# Build Still.icns from the 256x256 PNG icon using macOS sips + iconutil.
iconset="$stage/.Still.iconset"
mkdir -p "$iconset"
src_icon="src/Still.Linux/Assets/still.png"
for sz in 16 32 128 256; do
    sips -z "$sz" "$sz" "$src_icon" --out "$iconset/icon_${sz}x${sz}.png" >/dev/null
    sz2=$((sz * 2))
    sips -z "$sz2" "$sz2" "$src_icon" --out "$iconset/icon_${sz}x${sz}@2x.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/Still.icns"
rm -rf "$iconset"

# Documentation, uninstaller, and third-party licences inside the bundle and alongside it in the DMG.
cp README.md LICENSE THIRD-PARTY-NOTICES.md "$stage/"
cp README.md LICENSE THIRD-PARTY-NOTICES.md packaging/macos/uninstall.sh "$app/Contents/Resources/"
chmod 755 "$app/Contents/Resources/uninstall.sh"

licences="$app/Contents/Resources/licences"
mkdir -p "$licences/fonts" "$licences/runtime"
cp src/Still.Linux/Assets/Fonts/OFL-*.txt "$licences/fonts/"
packages=$(sed -n 's/.*"packagesPath": "\(.*\)",/\1/p' src/Still.Linux/obj/project.assets.json | head -1)
for pack in "microsoft.netcore.app.runtime.$runtime" "microsoft.netcore.app.host.$runtime"; do
    dir=$(ls -d "$packages/$pack"/*/ 2>/dev/null | sort -V | tail -1 || true)
    [ -n "$dir" ] || continue
    mkdir -p "$licences/runtime/$pack"
    find "$dir" -maxdepth 1 -type f \( -iname 'LICENSE*' -o -iname 'THIRD-PARTY-NOTICES*' \) -exec cp {} "$licences/runtime/$pack/" \;
done
for pack in avalonia skiasharp harfbuzzsharp; do
    dir=$(ls -d "$packages/$pack"/*/ 2>/dev/null | sort -V | tail -1 || true)
    [ -n "$dir" ] || continue
    for file in "$dir"LICENSE* "$dir"license* "$dir"THIRD-PARTY-NOTICES*; do
        [ -f "$file" ] && { mkdir -p "$licences/$pack"; cp "$file" "$licences/$pack/"; }
    done
done

# Ad-hoc sign the bundle (required on Apple Silicon).
codesign --force --deep --sign - "$app"

# Add Applications symlink for drag-and-drop install, then build the compressed DMG.
ln -s /Applications "$stage/Applications"
hdiutil create -volname "Still $version" -srcfolder "$stage" -ov -format UDZO "$dmg"
shasum -a 256 "$dmg"
