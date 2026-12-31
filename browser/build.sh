#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname -- "$0")/.."
root=$PWD
base=${XDG_DATA_HOME:-"$HOME/.local/share"}/nivra/browser
mkdir -p "$base"
exec 9>"$base/build.lock"
flock -n 9 || exit 1
for tool in rsvg-convert clang rustc cargo node nasm pkg-config; do
    command -v "$tool" >/dev/null || { echo "Missing $tool — see browser/README.md"; exit 1; }
done
version=$(curl -fsSL https://product-details.mozilla.org/1.0/firefox_versions.json | python3 -c 'import json,sys; print(json.load(sys.stdin)["LATEST_FIREFOX_VERSION"])')
[[ $version =~ ^[0-9.]+$ ]]
dir="$base/build-$version"
mkdir -p "$dir"
cd "$dir"
url="https://archive.mozilla.org/pub/firefox/releases/$version"
src="firefox-$version.source.tar.xz"
if [[ ! -f source/.unpacked ]]; then
    (( $(df -Pk . | awk 'END{print $4}') > 52428800 )) || { echo 'Нужно 50 ГиБ свободного места для сборки'; exit 1; }
    curl -fsSL --retry 3 "$url/SHA512SUMS" -o SHA512SUMS
    hash=$(awk -v path="source/$src" '$2==path{print $1}' SHA512SUMS)
    [[ $hash =~ ^[0-9a-f]{128}$ ]]
    curl -fL --retry 3 -C - "$url/source/$src" -o "$src"
    printf '%s  %s\n' "$hash" "$src" | sha512sum -c -
    mkdir -p source
    tar -xf "$src" --strip-components=1 -C source
    touch source/.unpacked
fi
cd source
python3 "$root/browser/brand.py" .
cat > .mozconfig <<'CONFIG'
mk_add_options MOZ_OBJDIR=@TOPSRCDIR@/obj-nivra
ac_add_options --enable-application=browser
ac_add_options --with-branding=browser/branding/unofficial
ac_add_options --disable-updater
ac_add_options --disable-debug-symbols
ac_add_options --disable-tests
CONFIG
export MOZCONFIG="$PWD/.mozconfig"
./mach --no-interactive bootstrap --application-choice browser --no-system-changes
./mach build -j "${NIVRA_JOBS:-6}"
bin="$PWD/obj-nivra/dist/bin/firefox"
"$bin" --version | grep -i nivra
ln -s "$bin" "$base/.built-$$"
mv -Tf "$base/.built-$$" "$base/built"
flock -u 9
cd "$root"
exec bash browser.sh
