#!/bin/sh
# Removes Still on macOS for the current user.
#   ./uninstall.sh          remove the app and login item, keep settings in ~/Library/Application Support/still
#   ./uninstall.sh --purge  also remove your settings
set -eu

plist="$HOME/Library/LaunchAgents/io.github.danny19862025.still.plist"
config="$HOME/Library/Application Support/still"

pkill -TERM -u "$(id -u)" -x still 2>/dev/null || true
for _ in 1 2 3 4 5 6 7 8 9 10; do pgrep -u "$(id -u)" -x still >/dev/null 2>&1 || break; sleep 0.3; done

if [ -f "$plist" ]; then
    launchctl unload "$plist" 2>/dev/null || true
    rm -f "$plist"
fi

for app in "/Applications/Still.app" "$HOME/Applications/Still.app"; do
    if [ -d "$app" ]; then
        rm -rf "$app" || echo "Could not remove $app (try dragging Still.app to the Trash)." >&2
    fi
done

if [ "${1:-}" = "--purge" ]; then
    rm -rf "$config"
    echo "Still and its settings have been removed."
else
    echo "Still has been removed. Your settings remain in $config (use --purge to delete them)."
fi
