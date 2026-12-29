#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(( EUID != 0 )) || { echo 'Запусти без sudo'; exit 1; }
if ! command -v tty-clock >/dev/null; then
    if pacman -Si tty-clock &>/dev/null; then
        sudo pacman -S --needed tty-clock
    elif command -v yay >/dev/null; then
        yay -S --needed tty-clock
    else
        echo 'Установи tty-clock из AUR и повтори запуск.' >&2
        exit 1
    fi
fi
install -Dm755 profile/nivra-clock "$HOME/.local/bin/nivra-clock"
echo 'Запуск в Kitty: ~/.local/bin/nivra-clock'
