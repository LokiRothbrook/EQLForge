#!/bin/sh
# Linux (KDE / GNOME on Wayland) only: the taskbar and Alt-Tab icon comes from
# an installed .desktop entry, which `pnpm tauri dev` doesn't have. This adds
# one for your user so the dev build shows the EQL Forge icon too.
# Installed builds (AppImage / deb / rpm) don't need this.
# Remove again with:  sh scripts/dev-desktop-entry.sh --remove
set -e
here=$(cd "$(dirname "$0")/.." && pwd)
apps="$HOME/.local/share/applications"
icons="$HOME/.local/share/icons/hicolor/512x512/apps"
if [ "$1" = "--remove" ]; then
    rm -f "$apps/eqlforge.desktop" "$icons/eqlforge.png"
    echo "removed"; exit 0
fi
mkdir -p "$apps" "$icons"
cp "$here/src-tauri/icons/icon.png" "$icons/eqlforge.png"
cat > "$apps/eqlforge.desktop" <<EOT
[Desktop Entry]
Type=Application
Name=EQL Forge (dev)
Comment=Build your own EverQuest Legends UI
Exec=$here/target/debug/eqlforge %f
Icon=eqlforge
Terminal=false
Categories=Utility;Game;
StartupWMClass=eqlforge
EOT
command -v update-desktop-database >/dev/null && update-desktop-database "$apps" >/dev/null 2>&1 || true
echo "installed $apps/eqlforge.desktop (restart the dev app to see the icon)"
