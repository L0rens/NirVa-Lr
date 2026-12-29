#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
command -v electron >/dev/null || sudo pacman -S --needed electron
for theme in Asa Sakura Momiji Sumire Momo; do
  if [[ ! -f "${XDG_DATA_HOME:-$HOME/.local/share}/nivra/wallpapers/$theme-4k.png" ]]; then
    ./walls.sh
    break
  fi
done
exec ./xmcl.py --native --launch "$@"
