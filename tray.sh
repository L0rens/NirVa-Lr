#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ ${1:-} != --stage ]]; then
    cargo install --locked --path . --root "$HOME/.local" --force
fi
base="${XDG_CONFIG_HOME:-$HOME/.config}/hypr"
if [[ -f $base/.nivra-profile ]]; then
    for ext in lua conf; do
        file="$base/hyprland.$ext"
        [[ -f $file && ! -L $file ]] || continue
        if grep -Fq 'nivra/tray/start' "$file"; then
            cp --update=none "$file" "$file.before-native-tray"
            sed -i '\|^exec-once = ~/.local/share/nivra/tray/start$|d;\|^hl.on("hyprland.start", function() hl.exec_cmd("~/.local/share/nivra/tray/start") end)$|d' "$file"
        fi
    done
fi
echo 'Трей встроен в Nivra. Сохрани работу и перезайди в сеанс.'
