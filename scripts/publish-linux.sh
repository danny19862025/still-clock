#!/usr/bin/env bash
# Tests, builds and packages Still for Linux: artifacts/Still-linux-<arch>.tar.gz
#   scripts/publish-linux.sh [linux-x64|linux-arm64]   (builds for the machine it runs on)
set -euo pipefail

case "$(uname -m)" in x86_64) native=linux-x64;; aarch64) native=linux-arm64;; *) echo "Unsupported processor: $(uname -m)" >&2; exit 2;; esac
runtime=${1:-$native}
[ "$runtime" = "$native" ] || { echo "This computer builds $native; run the script on a matching one for $runtime." >&2; exit 2; }
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

python3 tests/install_no_start.py
(cd rust && cargo test --release --locked --workspace && cargo build --release --locked -p still)

name="Still-$runtime"
out="$root/artifacts/$name"
rm -rf "$out" "$root/artifacts/$name.tar.gz"
mkdir -p "$out/licences/fonts"
cp "${CARGO_TARGET_DIR:-rust/target}/release/still" "$out/still"
cp README.md LICENSE THIRD-PARTY-NOTICES.md "$out/"
cp packaging/linux/install.sh packaging/linux/uninstall.sh packaging/linux/still.desktop "$out/"
cp rust/assets/still.png "$out/still.png"
chmod 755 "$out/still" "$out/install.sh" "$out/uninstall.sh"
cp rust/assets/fonts/OFL-*.txt "$out/licences/fonts/"
python3 scripts/crate-licences.py "$out/licences/rust-crates.txt"

"$out/still" --version
tar -C "$root/artifacts" -czf "$root/artifacts/$name.tar.gz" "$name"
sha256sum "$root/artifacts/$name.tar.gz"
