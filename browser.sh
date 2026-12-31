#!/usr/bin/env bash
set -eu
cd "$(dirname -- "$0")"
base=${XDG_DATA_HOME:-"$HOME/.local/share"}/nivra/browser
if [[ -x "$base/built" ]]; then exec python3 browser/start.py "$@"; fi
if [[ ! -x "$base/runtime/firefox" ]]; then
    [[ $(uname -m) == x86_64 ]] || { echo 'Требуется Linux x86_64'; exit 1; }
    mkdir -p "$base"
    (
        flock 9
        [[ ! -x "$base/runtime/firefox" ]] || exit 0
        tmp=$(mktemp -d "$base/.install.XXXXXXXX")
        trap 'rm -rf -- "$tmp"' EXIT
        echo 'Nivra Browser · загрузка отдельной сборки Firefox от Mozilla'
        url=$(curl -fLsS --proto '=https' -o "$tmp/runtime.tar.xz" -w '%{url_effective}' 'https://download.mozilla.org/?product=firefox-latest-ssl&os=linux64&lang=ru')
        [[ $url =~ /releases/([0-9.]+)/linux-x86_64/ru/(firefox-[0-9.]+\.tar\.xz)$ ]] || exit 1
        version=${BASH_REMATCH[1]}
        archive=${BASH_REMATCH[2]}
        hash=$(curl -fsSL --proto '=https' "https://archive.mozilla.org/pub/firefox/releases/$version/SHA512SUMS" | awk -v file="linux-x86_64/ru/$archive" '$2==file {print $1}')
        [[ $hash =~ ^[0-9a-f]{128}$ ]] || exit 1
        printf '%s  %s\n' "$hash" "$tmp/runtime.tar.xz" | sha512sum -c -
        tar -xJf "$tmp/runtime.tar.xz" -C "$tmp"
        test -x "$tmp/firefox/firefox"
        mv -T "$tmp/firefox" "$base/runtime"
    ) 9>"$base/install.lock"
fi
exec python3 browser/start.py "$@"
