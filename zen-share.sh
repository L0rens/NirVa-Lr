#!/usr/bin/env bash
# Explicitly share current Zen playback ports for this Vesktop share.
set -eu
inputs=$(pw-link -i)
outputs=$(pw-link -oI)
count=0
for ch in FL FR; do
    target="vencord-screen-share:input_$ch"
    grep -Fxq "$target" <<<"$inputs" || { echo "Сначала запусти демку со звуком в Vesktop" >&2; exit 1; }
    while read -r id port; do
        [[ $id =~ ^[0-9]+$ && $port == "Zen:output_$ch" ]] || continue
        pw-link "$id" "$target"
        ((++count))
    done <<<"$outputs"
done
(( count )) || { echo "Включи воспроизведение в Zen" >&2; exit 1; }
