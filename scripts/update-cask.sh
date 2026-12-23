#!/usr/bin/env bash
# Points the Homebrew cask at a published release. Usage: scripts/update-cask.sh 4.0.0
# Run it after the GitHub release exists, then commit Casks/still.rb.
set -euo pipefail
version=${1:?version, for example 4.0.0}
cask="$(cd "$(dirname "$0")/.." && pwd)/Casks/still.rb"
sums=$(curl -fsSL "https://github.com/danny19862025/still-clock/releases/download/v$version/SHA256SUMS.txt" | tr -d '\r')
sum() { awk -v f="$1" '$2 == f { print $1 }' <<<"$sums" | grep -E '^[0-9a-f]{64}$'; }
arm=$(sum Still-macos-arm64.dmg)
intel=$(sum Still-macos-x64.dmg)
sed -i.bak -E \
    -e "s/^(  version )\".*\"/\1\"$version\"/" \
    -e "s/^(  sha256 arm: +)\"[0-9a-f]+\"/\1\"$arm\"/" \
    -e "s/^( +intel: )\"[0-9a-f]{64}\"/\1\"$intel\"/" "$cask"
rm "$cask.bak"
echo "Casks/still.rb now installs Still $version"
