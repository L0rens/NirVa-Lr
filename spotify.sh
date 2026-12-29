#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$PATH:$HOME/.spicetify:$HOME/.local/bin"
[[ $EUID != 0 ]] || { echo 'Запусти без sudo'; exit 1; }
command -v spicetify >/dev/null || { echo 'Установи Spicetify CLI с https://spicetify.app/docs/getting-started'; exit 1; }
base=${XDG_CONFIG_HOME:-$HOME/.config}
spicetify config >/dev/null
ini=$(spicetify -c)
[[ -f $ini ]] || { echo 'Проверь spicetify -c'; exit 1; }
if [[ ${1:-} == --restore ]]; then
    [[ -f $ini.before-nivra ]] || exit 1
    systemctl --user disable --now nivra-spice.path nivra-spice.service
    # Preserve the new backup version and Marketplace extensions.
    args=()
    for key in current_theme color_scheme inject_css replace_colors inject_theme_js; do
        value=$(awk -v k="$key" '$1==k { sub(/^[^=]*=[[:space:]]*/, ""); print; exit }' "$ini.before-nivra")
        args+=("$key" "$value")
    done
    spicetify config "${args[@]}"
    spicetify apply -n
    exit
fi
[[ -d /opt/spotify/Apps && -f $base/spotify/prefs ]] || { echo 'Открой Spotify из AUR, войди в аккаунт и закрой его.'; exit 1; }
if pgrep -u "$UID" -x spotify >/dev/null; then echo 'Полностью закрой Spotify и повтори установку.'; exit 1; fi
dest="$(dirname "$ini")/Themes/Nivra"
mkdir -p "$dest"
if [[ ! -e $ini.before-nivra ]]; then
    cp -p "$ini" "$ini.before-nivra"
    if [[ -f $dest/user.css ]]; then cp -a "$dest" "$dest.before-nivra"; fi
fi
install -m644 spicetify/Nivra/{theme.js,user.css,color.ini} "$dest/"
scheme=$(spicetify/sync --name)
if [[ ! -w /opt/spotify || ! -w /opt/spotify/Apps ]]; then
    command -v setfacl >/dev/null || sudo pacman -S --needed acl
    # Spicetify replaces Apps on initial apply. Restore parent ACL afterwards.
    if [[ ! -w /opt/spotify ]]; then
        original=$(getfacl -cp /opt/spotify)
        trap 'printf "%s\n" "$original" | sudo setfacl --set-file=- /opt/spotify' EXIT
        sudo setfacl -m "u:$UID:rwx" /opt/spotify
    fi
    if [[ ! -w /opt/spotify/Apps ]]; then
        sudo setfacl -R -m "u:$UID:rwX" /opt/spotify/Apps
    fi
fi
spicetify config spotify_path /opt/spotify prefs_path "$base/spotify/prefs" current_theme Nivra color_scheme "$scheme" inject_css 1 replace_colors 1 inject_theme_js 1
if [[ -d /opt/spotify/Apps/xpui ]]; then
    spicetify apply -n
else
    spicetify backup apply -n
fi
install -Dm755 spicetify/sync "$HOME/.local/bin/nivra-spice"
mkdir -p "$base/systemd/user"
install -m644 spicetify/nivra-spice.{service,path} "$base/systemd/user/"
systemctl --user daemon-reload
systemctl --user enable nivra-spice.service
systemctl --user enable --now nivra-spice.path
echo "Nivra · $scheme. Можно открыть Spotify."
