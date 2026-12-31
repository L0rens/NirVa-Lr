#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname -- "$0")"
if (( EUID == 0 )); then echo "Запусти от обычного пользователя" >&2; exit 1; fi
install_icon() {
    local data="${XDG_DATA_HOME:-$HOME/.local/share}" theme
    local icons="$data/icons/hicolor/scalable/apps"
    for theme in Sumire Sakura Asa Momo Momiji Fireside; do
        install -Dm644 "assets/marks/$theme.svg" "$icons/io.nivra.Files-$theme.svg"
    done
    install -Dm644 files/io.nivra.Files.svg "$icons/io.nivra.Files.svg"
}
if [[ ${1:-} == --icon ]]; then
    install_icon
    systemctl --user try-restart nivra-panel.service
    exit 0
fi
if [[ ${1:-} != --stage ]]; then
    sudo pacman -S --needed gtk4 gst-plugins-good gst-libav gvfs adwaita-icon-theme file-roller pkgconf
fi
cargo install --locked --path files --root "$HOME/.local" --force
apps="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
mkdir -p "$apps"
install_icon
cat > "$apps/io.nivra.Files.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Nivra Files
Exec="$HOME/.local/bin/nivra-files" %f
Icon=io.nivra.Files
Keywords=Файлы;Папки;Files;
Categories=System;FileManager;
MimeType=inode/directory;
Terminal=false
DESKTOP
if [[ ${1:-} != --stage ]]; then
    cargo install --locked --path . --root "$HOME/.local" --force
    systemctl --user try-restart nivra-panel.service
    exec "$HOME/.local/bin/nivra-files"
fi
