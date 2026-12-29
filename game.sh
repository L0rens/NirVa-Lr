#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
dir=${XDG_CONFIG_HOME:-$HOME/.config}/hypr
found=0
for name in hyprland.lua hyprland.conf; do
    file="$dir/$name"
    [[ -f $file ]] || continue
    found=1
    grep -q 'End Nivra game mode$' "$file" && continue
    if grep -Ei 'SUPER[[:space:]]*([+]|,)[[:space:]]*G[",]|nivra-game' "$file"; then
        echo "Конфликт Win+G в $file" >&2
        exit 1
    fi
    backup=$(mktemp "$file.bak.XXXXXX")
    cp -p "$file" "$backup"
    echo "Копия: $backup"
    printf '\n' >> "$file"
    sed -n '/ Nivra game mode$/,/ End Nivra game mode$/p' "profile/$name" >> "$file"
done
(( found )) || { echo "Нет конфигурации Hyprland в $dir" >&2; exit 1; }
if [[ -n ${HYPRLAND_INSTANCE_SIGNATURE:-} ]]; then
    hyprctl reload
    hyprctl configerrors
fi
