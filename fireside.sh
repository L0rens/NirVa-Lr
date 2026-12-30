#!/usr/bin/env bash
# Upgrade Nivra and the integrations present on this account.
set -euo pipefail
cd "$(dirname "$0")"
(( EUID )) || { echo "Запусти без sudo"; exit 1; }
bin=$HOME/.local/bin
cfg=${XDG_CONFIG_HOME:-$HOME/.config}
data=${XDG_DATA_HOME:-$HOME/.local/share}/nivra
export PATH="$bin:$HOME/.spicetify:$PATH"
cargo install --locked --path . --root "$HOME/.local" --force
install -Dm644 assets/Fireside-4k.png "$data/wallpapers/Fireside-4k.png"
for app in btop lock telegram; do
    if [[ -x $bin/nivra-$app-name ]]; then
        install -m755 profile/theme-name "$bin/nivra-$app-name"
    fi
done
if [[ -x $bin/nivra-clock ]]; then install -m755 profile/nivra-clock "$bin/"; fi
if [[ -x $bin/nivra-btop ]]; then
    install -Dm644 btop/Nivra-Fireside.theme "$cfg/btop/themes/Nivra-Fireside.theme"
fi
spice=${SPICETIFY_CONFIG:-$cfg/spicetify}/Themes/Nivra
if [[ -d $spice && -x $bin/nivra-spice ]]; then
    install -m644 spicetify/Nivra/color.ini "$spice/"
    install -m755 spicetify/sync "$bin/nivra-spice"
fi
failed=()
run() {
    local label=$1
    shift
    if ! "$@"; then failed+=("$label"); fi
}
if [[ -d $data/telegram ]] || command -v Telegram >/dev/null; then
    run Telegram ./telegram.sh
fi
"$bin/nivra" theme fireside
"$bin/nivra" kitty-sync
"$bin/nivra-start" restart
if [[ -x $bin/nivra-lock-wall ]]; then run Lock "$bin/nivra-lock-wall"; fi
if [[ -x $bin/nivra-btop ]]; then run btop "$bin/nivra-btop"; fi
if [[ -x $bin/nivra-telegram ]]; then run Telegram "$bin/nivra-telegram"; fi
if [[ -x $bin/nivra-spice ]]; then run Spotify "$bin/nivra-spice"; fi
if [[ -d ${STEAM_ROOT:-$HOME/.steam/steam}/steamui || -d $HOME/.local/share/Steam/steamui ]]; then
    run Steam ./steam.sh
fi
if [[ -d $cfg/vesktop || -d $cfg/Vesktop || -d $HOME/.var/app/dev.vencord.Vesktop ]]; then
    run Vesktop ./discord.py
fi
if [[ -n ${ZEN_PROFILE:-} || -d $HOME/.zen || -d $cfg/zen || -d $HOME/.var/app/app.zen_browser.zen || -d $HOME/.var/app/io.github.zen_browser.zen ]]; then
    run Zen ./zen.py Fireside
fi
if [[ -f $data/native/config.json ]]; then
    run Native ./xmcl.py --native Fireside
elif [[ -d $cfg/xmcl/nirva-before || -d $HOME/.var/app/app.xmcl.voxelum/config/xmcl/nirva-before ]]; then
    run XMCL ./xmcl.py Fireside
fi
echo 'Steam → Millennium → Themes и Vesktop → Vencord → Themes → Nivra Fireside'
echo 'Telegram → Nivra.tdesktop-theme. Перезапусти Zen. В лаунчере выбери Fireside.'
if (( ${#failed[@]} )); then printf 'Проверь ошибки выше: %s\n' "${failed[*]}"; exit 1; fi
