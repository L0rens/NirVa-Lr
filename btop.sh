#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(( EUID != 0 )) || { echo 'Запусти без sudo'; exit 1; }
command -v btop >/dev/null || sudo pacman -S --needed btop
base=${XDG_CONFIG_HOME:-$HOME/.config}
root="$base/btop"
conf="$root/btop.conf"
mkdir -p "$root/themes" "$base/systemd/user" "$HOME/.local/bin"
if [[ -L $conf ]]; then echo "Символическая ссылка $conf. Укажи тему Nivra вручную."; exit 1; fi
if [[ -f $conf && ! -e $conf.before-nivra ]]; then cp -p "$conf" "$conf.before-nivra"; fi
install -m644 btop/*.theme "$root/themes/"
install -Dm755 btop/sync "$HOME/.local/bin/nivra-btop"
install -Dm755 profile/theme-name "$HOME/.local/bin/nivra-btop-name"
install -m644 btop/nivra-btop.{path,service} "$base/systemd/user/"
touch "$conf"
for pair in 'color_theme = "Nivra"' 'truecolor = True' 'theme_background = False'; do
    key=${pair%% *}
    if grep -Eq "^[[:space:]]*$key[[:space:]]*=" "$conf"; then
        sed -i -E "s|^[[:space:]]*$key[[:space:]]*=.*|$pair|" "$conf"
    else
        printf '\n%s\n' "$pair" >> "$conf"
    fi
done
"$HOME/.local/bin/nivra-btop"
systemctl --user daemon-reload
systemctl --user enable nivra-btop.service
systemctl --user enable --now nivra-btop.path
echo "btop · Nivra · $(profile/theme-name)"
