#!/bin/sh
# Install just for this user. The extracted binary can also run directly.
set -eu
cd "$(dirname "$0")"
bin="$HOME/.local/bin"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
icons="$data/icons/hicolor/256x256/apps"
apps="$data/applications"

# The desktop entry quotes its absolute Exec path. Reject special field codes
# and characters that would need additional desktop-entry escaping.
case "$bin" in
    *['"\$`%']*|*'
'*) echo "Unsupported characters in HOME. Run ./redboard directly." >&2; exit 1 ;;
esac

install -d "$bin" "$icons" "$apps"
install -m 755 redboard "$bin/redboard"
install -m 644 redboard.png "$icons/redboard.png"
cat > "$apps/redboard.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Redboard
Comment=Draw on an infinite whiteboard
Exec="$bin/redboard" %F
Icon=redboard
Terminal=false
Categories=Graphics;Education;
StartupWMClass=redboard
EOF
echo "Installed Redboard in $bin. Open Redboard from your applications menu."
