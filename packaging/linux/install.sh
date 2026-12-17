#!/bin/sh
set -e
here=$(cd "$(dirname "$0")" && pwd)
share=${XDG_DATA_HOME:-$HOME/.local/share}

install -Dm755 "$here/rift" "$HOME/.local/bin/rift"
install -Dm644 "$here/rift.png" "$share/icons/hicolor/256x256/apps/rift.png"
install -Dm644 "$here/rift.desktop" "$share/applications/rift.desktop"
sed -i "s|^Exec=rift|Exec=$HOME/.local/bin/rift|" "$share/applications/rift.desktop"
echo "Rift is in your app menu now."
