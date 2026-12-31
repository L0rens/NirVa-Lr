#!/usr/bin/env bash
# Build the pinned Nivra fork with the native Arch toolchain.
set -euo pipefail
export LC_ALL=C.UTF-8
root=$(cd "$(dirname -- "$0")/.." && pwd)
code="$root/browser"
[[ $(uname -sm) == 'Linux x86_64' ]] || { echo 'Требуется Linux x86_64'; exit 1; }
[[ $EUID != 0 ]] || { echo 'Запусти сборку без sudo'; exit 1; }
for tool in python3 curl tar xz sha512sum git rsvg-convert clang clang++ llvm-ar ld.lld rustc cargo cbindgen node nasm pkg-config make flock zip unzip; do
    command -v "$tool" >/dev/null || { echo "Не найден $tool. Зависимости перечислены в browser/README.md"; exit 1; }
done
python3 -c 'import sys, tarfile; sys.exit(not hasattr(tarfile, "data_filter") or sys.version_info < (3, 11))' || { echo 'Обнови Python до 3.12 или новее'; exit 1; }
wasi=${WASI_SYSROOT:-/usr/share/wasi-sysroot}
[[ -d $wasi ]] || { echo 'Нужны wasi-libc, wasi-compiler-rt, wasi-libc++ и wasi-libc++abi'; exit 1; }
version=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["version"])' "$code/fork/version.json")
read -r digest revision < <(python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); print(d["source_sha512"],d["ru_revision"])' "$code/fork/version.json")
[[ $version =~ ^[0-9.]+$ && $digest =~ ^[a-f0-9]{128}$ && $revision =~ ^[0-9a-f]{40}$ ]]
work=${NIVRA_BUILD_DIR:-${XDG_CACHE_HOME:-"$HOME/.cache"}/nivra/gecko}/$version
mkdir -p "$work"
cd "$work"
work=$PWD
if [[ $work == *[[:space:]]* ]]; then echo 'Задай NIVRA_BUILD_DIR без пробелов'; exit 1; fi
exec 9>build.lock
flock -n 9 || { echo 'Сборка уже идёт'; exit 1; }
if [[ ! -f src/.nivra-source ]]; then
    [[ ! -e src ]] || { echo "Проверь каталог $work/src"; exit 1; }
    (( $(df -Pk . | awk 'END{print $4}') >= 20971520 )) || { echo 'Освободи 20 ГиБ под сборку'; exit 1; }
    archive="firefox-$version.source.tar.xz"
    url="https://archive.mozilla.org/pub/firefox/releases/$version/source/$archive"
    if [[ ! -f $archive ]]; then
        curl -fL --proto '=https' --retry 3 -C - "$url" -o "$archive.part"
        printf '%s  %s\n' "$digest" "$archive.part" | sha512sum -c -
        mv "$archive.part" "$archive"
    else
        printf '%s  %s\n' "$digest" "$archive" | sha512sum -c -
    fi
    tmp=$(mktemp -d "$work/.source.XXXXXXXX")
    tar -xf "$archive" --strip-components=1 -C "$tmp"
    test -x "$tmp/mach"
    printf '%s\n' "$digest" > "$tmp/.nivra-source"
    mv -T "$tmp" src
fi
[[ $(cat src/.nivra-source) == "$digest" && $(cat src/browser/config/version.txt) == "$version" ]]
if [[ ! -d l10n/.git ]]; then
    git init -q l10n
    git -C l10n sparse-checkout init --cone
    git -C l10n sparse-checkout set ru
fi
if ! git -C l10n rev-parse --verify -q HEAD >/dev/null; then
    git -C l10n remote get-url origin >/dev/null 2>&1 || git -C l10n remote add origin https://github.com/mozilla-l10n/firefox-l10n.git
    git -C l10n fetch --depth=1 --filter=blob:none origin "$revision"
    git -C l10n checkout --detach FETCH_HEAD
fi
[[ $(git -C l10n rev-parse HEAD) == "$revision" ]]
python3 "$code/brand.py" src l10n
export MOZCONFIG="$work/mozconfig"
{
    cat "$code/fork/mozconfig"
    printf 'mk_add_options MOZ_OBJDIR=%s/obj\nac_add_options --with-l10n-base=%s/l10n\nac_add_options --with-wasi-sysroot=%s\n' "$work" "$work" "$wasi"
} > "$MOZCONFIG.new"
if ! cmp -s "$MOZCONFIG.new" "$MOZCONFIG"; then mv "$MOZCONFIG.new" "$MOZCONFIG"; fi
cd src
unset CARGO_TARGET_DIR
./mach build -j "${NIVRA_JOBS:-6}"
"$work/obj/dist/bin/nivra-browser" --version | grep -F "Nivra Browser $version"
# Package Russian first and keep Gecko's required en-US fallback. The build
# alone may still contain en-US symlinks in the ru chrome and Fluent trees.
make -C "$work/obj/browser/locales" chrome-ru chrome-en-US
LOCALES=ru ./mach package
./mach python "$code/verify.py" "$work/obj"
package="$work/obj/dist/$(cat "$work/obj/dist/package_name.txt")"
test -f "$package"
echo "Сборка готова · $package"
if [[ ${1:-} != --package-only ]]; then
    python3 "$code/install.py" --local-build "$package"
fi
