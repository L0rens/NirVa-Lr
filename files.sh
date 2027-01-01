#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname -- "$0")"
if (( EUID == 0 )); then echo "Запусти от обычного пользователя" >&2; exit 1; fi
install_icon() {
    local data="${XDG_DATA_HOME:-$HOME/.local/share}" theme
    local icons="$data/icons/hicolor/scalable/apps"
    for theme in Sumire Sakura Asa Momo Momiji Fireside; do
        install -Dm644 "files/icons/$theme.svg" "$icons/io.nivra.Files-$theme.svg"
    done
    install -Dm644 files/io.nivra.Files.svg "$icons/io.nivra.Files.svg"
}
if [[ ${1:-} == --icon ]]; then
    install_icon
    systemctl --user try-restart nivra-panel.service
    exit 0
fi
if [[ ${1:-} == --default ]]; then
    if [[ ! -x "$HOME/.local/bin/nivra-files" ]]; then
        echo "Сначала установи Nivra Files через ./files.sh" >&2
        exit 1
    fi
elif [[ ${1:-} != --stage ]]; then
    sudo pacman -S --needed gtk4 gst-plugins-good gst-libav gvfs adwaita-icon-theme file-roller pkgconf
fi
if [[ ${1:-} != --default ]]; then
    cargo install --locked --path files --root "$HOME/.local" --force
fi
apps="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
mkdir -p "$apps"
install_icon
# Generic xdg-open splits Exec on whitespace and treats quotes literally.
exe="$HOME/.local/bin/nivra-files"
if [[ ! $exe =~ ^[[:alnum:]_./+-]+$ ]]; then
    exe="\"$exe\""
fi
cat > "$apps/io.nivra.Files.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Nivra Files
Exec=$exe %f
Icon=io.nivra.Files
Keywords=Файлы;Папки;Files;
Categories=System;FileManager;
MimeType=inode/directory;
Terminal=false
DESKTOP
if command -v update-desktop-database >/dev/null; then
    update-desktop-database "$apps"
fi
if [[ ${1:-} == --default ]]; then
    # Steam opens local game directories via the desktop's folder handler.
    # Do not claim arbitrary file URLs or change the steam: protocol.
    gio mime inode/directory io.nivra.Files.desktop
    if command -v xdg-mime >/dev/null; then
        xdg-mime default io.nivra.Files.desktop inode/directory
        if [[ $(xdg-mime query default inode/directory) != io.nivra.Files.desktop ]]; then
            echo "Проверь обработчик папок в настройках окружения" >&2
            exit 1
        fi
    fi
    echo "Папки открываются через Nivra Files"
    exit 0
fi
if [[ ${1:-} != --stage ]]; then
    cargo install --locked --path . --root "$HOME/.local" --force
    systemctl --user try-restart nivra-panel.service
    exec "$HOME/.local/bin/nivra-files"
fi
