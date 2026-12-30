#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(( EUID )) || exit 1
cfg=${XDG_CONFIG_HOME:-$HOME/.config}
units=$cfg/systemd/user
dir=${XDG_DATA_HOME:-$HOME/.local/share}/nivra/telegram
if ! command -v magick >/dev/null || ! command -v python3 >/dev/null; then
    sudo pacman -S --needed imagemagick python
fi
mkdir -p "$units" "$dir"
python3 telegram/build.py "$dir"
install -Dm755 profile/theme-name "$HOME/.local/bin/nivra-telegram-name"
install -Dm755 telegram/sync "$HOME/.local/bin/nivra-telegram"
cat > "$units/nivra-telegram.path" <<UNIT
[Path]
PathChanged=${dir%/*}/preset
PathChanged=$cfg/hypr/nivra.toml
[Install]
WantedBy=default.target
UNIT
cat > "$units/nivra-telegram.service" <<'UNIT'
[Unit]
StartLimitIntervalSec=0
[Service]
Type=oneshot
ExecStartPre=/usr/bin/sleep 0.3
ExecStart=%h/.local/bin/nivra-telegram
[Install]
WantedBy=default.target
UNIT
systemctl --user daemon-reload
systemctl --user reset-failed nivra-telegram.path nivra-telegram.service 2>/dev/null || true
systemctl --user enable nivra-telegram.{path,service}
systemctl --user restart nivra-telegram.path
systemctl --user restart nivra-telegram.service
echo "В Telegram выбери локальную тему $dir/Nivra.tdesktop-theme"
