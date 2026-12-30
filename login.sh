#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname -- "$0")"
fail() { echo "$*" >&2; exit 1; }
(( EUID != 0 )) || fail "Запусти ./login.sh без sudo"
bin="$HOME/.local/bin/nivra"
[[ -x $bin ]] || fail "Сначала выполни ./install.sh"
compgen -G '/usr/share/wayland-sessions/hyprland*.desktop' >/dev/null || fail "Не найден сеанс Hyprland"
dm=/etc/systemd/system/display-manager.service
if [[ -L $dm && $(readlink -f "$dm") != */sddm.service ]]; then
    fail "Уже включён другой менеджер входа"
fi
cfg=/etc/sddm.conf.d/90-nivra.conf
theme=/usr/share/sddm/themes/nivra
settings=$'[Theme]\nCurrent=nivra'
if [[ -e $cfg ]] && [[ $(cat "$cfg") != "$settings" ]]; then
    fail "Сохрани свои настройки в $cfg перед установкой"
fi
if [[ ! -f ${XDG_CONFIG_HOME:-$HOME/.config}/hypr/.nivra-profile ]]; then
    "$bin" install
fi
sudo pacman -S --needed sddm xorg-server qt6-declarative
sudo install -Dm644 -t "$theme" sddm/{Main.qml,metadata.desktop,theme.conf}
./lock.sh
sudo install -d /etc/sddm.conf.d
echo "$settings" | sudo tee "$cfg" >/dev/null
sudo systemctl enable sddm.service
if [[ $(systemctl get-default) != graphical.target ]]; then
    sudo systemctl set-default graphical.target
fi
echo "Готово. После перезагрузки выбери Hyprland и войди со своим паролем."
