#!/usr/bin/env bash
# Update only integrations already installed by Nivra.
set -euo pipefail
cd "$(dirname "$0")"
./tray.sh
bin="$HOME/.local/bin"
base=${XDG_CONFIG_HOME:-$HOME/.config}
if [[ -x $bin/nivra-clock ]]; then
    install -m755 profile/nivra-clock "$bin/nivra-clock"
fi
if [[ -x $bin/nivra-btop && -d $base/btop/themes ]]; then
    install -m644 btop/*.theme "$base/btop/themes/"
    "$bin/nivra-btop"
fi
spice=${SPICETIFY_CONFIG:-$base/spicetify}
if [[ -x $bin/nivra-spice && -f $spice/Themes/Nivra/color.ini ]]; then
    install -m644 spicetify/Nivra/color.ini "$spice/Themes/Nivra/color.ini"
    "$bin/nivra-spice"
fi
echo 'Открой новое окно Kitty через Super + T'
