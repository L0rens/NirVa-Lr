#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if ! command -v unzip >/dev/null; then sudo pacman -S --needed unzip; fi
dest="${XDG_DATA_HOME:-$HOME/.local/share}/nivra/wallpapers"
install -Dm644 assets/Fireside-4k.png "$dest/Fireside-4k.png"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
curl -fL --retry 2 https://codeload.github.com/L0rens/NirVa-Lr/zip/refs/tags/walls-4k -o "$tmp/pack.zip"
for name in Asa Momiji Momo Sakura Sumire; do
    unzip -p "$tmp/pack.zip" "NirVa-Lr-walls-4k/$name.png" > "$tmp/$name.png"
done
(cd "$tmp" && sha256sum -c -) < walls.sha256
mkdir -p "$dest"
for name in Asa Momiji Momo Sakura Sumire; do
    file="$dest/$name-4k.png"
    if [[ -e $file ]]; then
        cmp -s "$tmp/$name.png" "$file" || echo "Оставлен существующий $file"
    else
        install -m644 "$tmp/$name.png" "$file"
    fi
done
"$HOME/.local/bin/nivra" reload
