#!/bin/sh
# Installs the kwant app for this user, next to the kwant_x86_64.AppImage it ships with: checks what the app
# needs, copies it to ~/.local/bin/kwant and adds it to the app menu. Never uses sudo. Run it again to replace
# the app; your data (~/.kwnt) stays. The app updates itself in place.
# The menu entry must be named kwant.desktop: Wayland desktops find the window's icon (Alt-Tab) by that name.
set -eu

fail() { printf 'kwant install: %s\n' "$*" >&2; exit 1; }
has() { command -v "$1" >/dev/null 2>&1; }

src=$(cd "$(dirname "$0")" && pwd)/kwant_x86_64.AppImage
[ -f "$src" ] || fail "kwant_x86_64.AppImage isn't next to this script. Extract the whole archive first."
[ "$(uname -m)" = x86_64 ] || fail "the app is for x86_64, and this computer is $(uname -m)."

glibc=$(getconf GNU_LIBC_VERSION 2>/dev/null | cut -d' ' -f2)
[ "$(printf '2.35\n%s\n' "$glibc" | sort -V | head -n1)" = 2.35 ] || fail "the app needs glibc 2.35 or newer (here: ${glibc:-none})."
has fusermount3 || has fusermount || fail "FUSE is missing. Install the package \"fuse3\", then run this again."
has python3 && python3 -c 'import venv, ensurepip' 2>/dev/null || echo "Note: python3 with venv is missing, so the model router won't start (Debian, Ubuntu: python3-venv)."
has xdg-open || echo "Note: xdg-open is missing, so links won't open in your browser (package: xdg-utils)."
has ffmpeg || echo "Note: ffmpeg is missing, so bots can't look inside videos."

data=${XDG_DATA_HOME:-$HOME/.local/share}
app=$HOME/.local/bin/kwant
icon=usr/share/icons/hicolor/128x128/apps/kwant.png
mkdir -p "$HOME/.local/bin" "$data/applications" "$data/icons/hicolor/128x128/apps"

tmp=$(mktemp -d)
trap 'rm -rf "$tmp" "$app.new"' EXIT
# A copy then a rename: a running kwant keeps its own file
cp "$src" "$app.new"
chmod 755 "$app.new"
(cd "$tmp" && "$app.new" --appimage-extract "$icon" >/dev/null) && [ -f "$tmp/squashfs-root/$icon" ] || fail "this AppImage can't be read. Download it again."
mv "$app.new" "$app"
cp "$tmp/squashfs-root/$icon" "$data/icons/hicolor/128x128/apps/kwant.png"
cat > "$data/applications/kwant.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=kwant
Comment=Your team of AI bots
Exec="$app"
Icon=kwant
StartupWMClass=kwant
Categories=Development;
Terminal=false
EOF
if has update-desktop-database; then update-desktop-database "$data/applications" 2>/dev/null || true; fi

echo "kwant is installed. Open it from your app menu."
echo "To remove it: rm \"$app\" \"$data/applications/kwant.desktop\" \"$data/icons/hicolor/128x128/apps/kwant.png\""
