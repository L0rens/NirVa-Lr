#!/usr/bin/env bash
set -eu
cd "$(dirname -- "$0")"
if ! command -v firefox >/dev/null; then
    sudo pacman -S --needed firefox
fi
exec python3 browser/start.py "$@"
