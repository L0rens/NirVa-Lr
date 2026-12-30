#!/usr/bin/env bash
set -euo pipefail
dir=${XDG_DATA_HOME:-"$HOME/.local/share"}/nivra
dst=$dir/login.mp3
if [[ ${1:-} == --off ]]; then
    if [[ -L $dst ]]; then unlink "$dst"; fi
    exit 0
fi
song=${1:-}
if [[ -z $song ]]; then
    for folder in "$HOME/Downloads" "$HOME/Music" "$HOME/Desktop"; do
        [[ -d $folder ]] || continue
        song=$(find -H "$folder" -type f -iname '*katamari*.mp3' -print -quit)
        [[ -z $song ]] || break
    done
fi
[[ -f $song ]] || { echo 'Укажи путь: bash login-song.sh "/путь/трек.mp3"'; exit 1; }
command -v ffmpeg >/dev/null || { echo 'Нужен ffmpeg'; exit 1; }
song=$(realpath "$song")
ffmpeg -nostdin -v error -protocol_whitelist file -i "$song" -vn -t 10 -af 'volume=0.28,afade=t=in:d=0.35,afade=t=out:st=8:d=2' -ac 1 -ar 48000 -f null -
mkdir -p "$dir"
[[ -L $dst || ! -e $dst ]] || { echo "$dst уже существует"; exit 1; }
ln -sfnT "$song" "$dst"
echo "При входе · $song · 10 с"
