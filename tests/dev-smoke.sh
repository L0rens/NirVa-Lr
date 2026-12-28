#!/usr/bin/env bash
# Run as a regular user after cargo build. No physical input or sound devices.
set -euo pipefail
export PATH="$(realpath "${CARGO_TARGET_DIR:-target}/debug"):$PATH"
for bin in dbus-run-session sway swaymsg wtype grim nivra; do command -v "$bin" >/dev/null; done
root=$(mktemp -d)
echo "Screenshots and logs: $root"
export HOME="$root" XDG_RUNTIME_DIR="$root" XDG_STATE_HOME="$root/state"
export XDG_CONFIG_HOME="$root/config" XDG_DATA_HOME="$root/data" XDG_CACHE_HOME="$root/cache"
export WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_HEADLESS_OUTPUTS=1
unset SWAYSOCK DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET HYPRLAND_INSTANCE_SIGNATURE
cd "$root"
printf 'output HEADLESS-1 mode 1440x900\n' >parent.conf
dbus-run-session -- sway -c "$root/parent.conf" >parent.log 2>&1 &
trap 'if [[ -n ${outer:-} ]]; then swaymsg -s "$outer" exit >/dev/null 2>&1 || true; fi' EXIT
wait_file() {
    for ((i=0;i<200;i++)); do
        if compgen -G "$1" >/dev/null; then return; fi
        sleep .1
    done
    echo "Missing $1" >&2
    exit 1
}
wait_file "$root/sway-ipc*.sock"
outer=$(echo "$root"/sway-ipc*.sock)
wait_file "$root/wayland-*.lock"
display=$(echo "$root"/wayland-*.lock)
export WAYLAND_DISPLAY=$(basename "$display" .lock)
dbus-run-session -- nivra dev --sway 1280x720 >dev.log 2>&1 &
child=$!
wait_file "$root/nv-*/nivra-wayland-*.sock"
export XDG_RUNTIME_DIR=$(echo "$root"/nv-*)
export SWAYSOCK=$(echo "$XDG_RUNTIME_DIR"/sway-ipc*.sock)
display=$(echo "$XDG_RUNTIME_DIR"/wayland-*.lock)
export WAYLAND_DISPLAY=$(basename "$display" .lock)
sleep 2
wtype -k Escape
sleep .5
for key in F2 F3 F4 F7 F8 F9; do
    wtype -k "$key"
    sleep 1
    grim "$key.png"
    wtype -k Escape
    sleep .4
done
wtype -M ctrl -M alt -k 3 -m alt -m ctrl
sleep .5
swaymsg -t get_workspaces | grep -q '"name": "3"'
wtype -k F5
wait "$child"
echo "Workspace switch and exit passed. Inspect F*.png for page contents."
