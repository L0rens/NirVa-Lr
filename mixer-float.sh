#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname -- "$0")"
dir="${XDG_CONFIG_HOME:-$HOME/.config}/hypr"
found=0
for name in hyprland.lua hyprland.conf; do
    file="$dir/$name"
    [[ -f "$file" ]] || continue
    found=1
    if grep -Fq 'nivra-mixer-floating' "$file"; then continue; fi
    backup=$(mktemp "$file.backup.XXXXXX")
    cp -- "$file" "$backup"
    echo "Копия сохранена в $backup"
    {
        echo
        if [[ "$name" == hyprland.lua ]]; then
            grep -F 'nivra-mixer-floating' "profile/$name"
        else
            echo "windowrule {"
            sed -n '/nivra-mixer-floating/,/^}/p' "profile/$name"
        fi
    } >> "$file"
done
if (( ! found )); then echo "Не найден конфиг Hyprland в $dir" >&2; exit 1; fi
hyprctl reload
cargo install --locked --path . --root "$HOME/.local" --force
exec "$HOME/.local/bin/nivra" mixer
