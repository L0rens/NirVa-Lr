#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(( EUID != 0 )) || { echo "Запусти без sudo"; exit 1; }
base=${XDG_CONFIG_HOME:-$HOME/.config}
units=$base/systemd/user
walls=${XDG_DATA_HOME:-$HOME/.local/share}/nivra/wallpapers
name=$(bash profile/theme-name)
if [[ ! -s $walls/$name-4k.png && ! -s $walls/$name-2k.png && ! -s $walls/$name.png ]]; then
    ./walls.sh
fi
if ! command -v hypridle >/dev/null || ! command -v hyprlock >/dev/null; then
    sudo pacman -S --needed hypridle hyprlock
fi
mkdir -p "$units" "$base/hypr"
for file in hypridle.conf hyprlock.conf; do
    dest="$base/hypr/$file"
    if [[ -e $dest && ! -e $dest.before-nivra-lock ]]; then
        cp -p "$dest" "$dest.before-nivra-lock"
    fi
    install -m644 "profile/$file" "$dest"
done
install -Dm755 profile/theme-name "$HOME/.local/bin/nivra-lock-name"
install -Dm755 profile/lock-wall "$HOME/.local/bin/nivra-lock-wall"
sudo install -d -m755 /var/lib/nivra
if [[ ! -e /var/lib/nivra/lock.png ]]; then
    sudo install -m644 -o "$UID" /dev/null /var/lib/nivra/lock.png
fi
"$HOME/.local/bin/nivra-lock-wall"
if [[ -f /usr/share/sddm/themes/nivra/Main.qml ]]; then
    sudo install -m644 sddm/theme.conf /usr/share/sddm/themes/nivra/theme.conf
else
    echo "Для экрана входа SDDM выполни ./login.sh"
fi
cat > "$units/nivra-lock-wall.path" <<UNIT
[Path]
PathChanged=${walls%/*}/preset
PathChanged=$base/hypr/nivra.toml
PathChanged=$walls
[Install]
WantedBy=default.target
UNIT
cat > "$units/nivra-lock-wall.service" <<'UNIT'
[Service]
Type=oneshot
ExecStart=%h/.local/bin/nivra-lock-wall
[Install]
WantedBy=default.target
UNIT
systemctl --user daemon-reload
systemctl --user enable nivra-lock-wall.service nivra-lock-wall.path
systemctl --user restart nivra-lock-wall.path
if [[ -n ${HYPRLAND_INSTANCE_SIGNATURE:-} ]]; then
    if systemctl --user is-active --quiet hypridle.service; then
        systemctl --user restart hypridle.service
    else
        pkill -u "$UID" -x hypridle || :
        hyprctl dispatch exec hypridle
    fi
    sleep 1
    pgrep -u "$UID" -x hypridle >/dev/null || { echo 'hypridle не запустился'; exit 1; }
fi
