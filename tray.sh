#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
dest="$HOME/.local/share/nivra/tray"
if [[ ${1:-} != --stage ]]; then
    sudo pacman -S --needed waybar libappindicator-gtk3
fi
install -Dm644 -t "$dest" tray/config.json tray/style.css
install -Dm755 tray/start "$dest/start"
base="${XDG_CONFIG_HOME:-$HOME/.config}/hypr"
if [[ -f $base/.nivra-profile ]]; then
    for ext in lua conf; do
        file="$base/hyprland.$ext"
        [[ -f $file && ! -L $file ]] || continue
        if ! grep -Fq 'nivra/tray/start' "$file"; then
            cp --update=none "$file" "$file.before-tray"
            echo >> "$file"
            grep -F 'nivra/tray/start' "profile/hyprland.$ext" >> "$file"
        fi
    done
fi
if [[ -n ${HYPRLAND_INSTANCE_SIGNATURE:-} && -z ${NIVRA_DEV:-} ]]; then
    setsid -f "$dest/start" </dev/null >"$XDG_RUNTIME_DIR/nivra-tray.log" 2>&1
fi
