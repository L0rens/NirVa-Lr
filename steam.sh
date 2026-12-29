#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
steam=${STEAM_ROOT:-$HOME/.steam/steam}
[[ -d $steam/steamui ]] || steam="$HOME/.local/share/Steam"
[[ -d $steam/steamui ]] || { echo 'Сначала запусти Steam из pacman'; exit 1; }
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
rev=c424fd3e6269ebb68189b973dbfb2c1b3264e3fd
curl -fsSL --retry 2 "https://codeload.github.com/SaiyajinK/Minimal-Dark-for-Steam/tar.gz/$rev" -o "$tmp/base.tar.gz"
echo "9a3f9d3a6985643b86918f9e905ea0735bcf1378910a9eb9c9f97819a316c799  $tmp/base.tar.gz" | sha256sum -c -
tar -xzf "$tmp/base.tar.gz" --strip-components=1 -C "$tmp"
python3 steam/themes.py "$tmp" "$steam/millennium/themes"
echo "Папка тем: $steam/millennium/themes"
echo "Millennium → Themes → Nivra $(profile/theme-name)"
