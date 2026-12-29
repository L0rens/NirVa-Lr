#!/usr/bin/env bash
set -eu
dir=${XDG_CONFIG_HOME:-$HOME/.config}/hypr
found=0
for file in "$dir/hyprland.lua" "$dir/hyprland.conf"; do
    [[ -f $file ]] || continue
    case $file in
        *.lua) old='exec("Print", nivra .. "shot")'
               new='exec("Print", nivra .. "area")'
               full='exec("SHIFT + Print", nivra .. "shot")' ;;
        *) old='bind = , Print, exec, $nivra shot'
           new='bind = , Print, exec, $nivra area'
           full='bind = SHIFT, Print, exec, $nivra shot' ;;
    esac
    if grep -Fxq "$old" "$file"; then
        tmp=$(mktemp)
        trap 'rm -f "$tmp"' EXIT
        awk -v old="$old" -v new="$new" -v full="$full" '
            $0 == old {print new; print full; next} 1
        ' "$file" > "$tmp"
        cat "$tmp" > "$file"
        rm -f "$tmp"
    fi
    if grep -Fxq "$new" "$file"; then found=1; fi
done
(( found )) || { echo 'Не нашёл привязку Print в профиле Nivra' >&2; exit 1; }
hyprctl reload
