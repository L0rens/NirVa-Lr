#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname -- "$0")"

if (( EUID == 0 )); then
    echo "Запусти ./install.sh от обычного пользователя без sudo." >&2
    exit 1
fi
command -v pacman >/dev/null || { echo "Для установки нужен Arch Linux с pacman." >&2; exit 1; }

packages=(
    base-devel pkgconf libxkbcommon fontconfig ttf-dejavu
    hyprland hyprlock hypridle hyprpolkitagent xdg-desktop-portal-hyprland
    gtk3 gtk4 gst-plugins-good gst-libav adwaita-icon-theme gvfs file-roller python-gobject kitty fish fastfetch glib2 xdg-utils networkmanager
    brightnessctl playerctl curl grim slurp wl-clipboard hyprpicker
    pipewire pipewire-pulse wireplumber pavucontrol blueman libpulse wdisplays unzip
)
if ! command -v rustup >/dev/null && ! pacman -Qq rustup &>/dev/null; then
    packages+=(rust)
fi
if ! command -v dolphin thunar nautilus nemo pcmanfm-qt pcmanfm caja >/dev/null; then
    packages+=(thunar)
fi

sudo pacman -S --needed "${packages[@]}"
if ! cargo --version || ! rustc --version; then
    echo "Проверь Rust. Для rustup выполни rustup default stable и повтори запуск." >&2
    exit 1
fi
./files.sh --stage
cargo install --locked --path . --root "$HOME/.local"
"$HOME/.local/bin/nivra" doctor
install -Dm644 assets/Fireside-4k.png "${XDG_DATA_HOME:-$HOME/.local/share}/nivra/wallpapers/Fireside-4k.png"
./tray.sh --stage
echo "Сборка готова. Для установки профиля Hyprland выполни ~/.local/bin/nivra install"
