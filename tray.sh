#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ ${1:-} != --stage ]]; then
    cargo install --locked --path . --root "$HOME/.local" --force
fi
"$HOME/.local/bin/nivra" kitty-sync
base="${XDG_CONFIG_HOME:-$HOME/.config}/hypr"
install -Dm755 profile/nivra-start "$HOME/.local/bin/nivra-start"
install -Dm644 profile/nivra-panel.service "${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user/nivra-panel.service"
if [[ -f $base/.nivra-profile ]]; then
    for ext in lua conf; do
        file="$base/hyprland.$ext"
        [[ -f $file && ! -L $file ]] || continue
        if grep -Eq 'nivra/tray/start|nivra .*run' "$file"; then
            cp --update=none "$file" "$file.before-native-tray"
            sed -i '
                s|^exec-once = \$nivra run$|exec-once = ~/.local/bin/nivra-start|
                s|^bind = SUPER CTRL, R, exec, \$nivra run$|bind = SUPER CTRL, R, exec, ~/.local/bin/nivra-start restart|
                s|^  hl.exec_cmd(nivra \.\. "run")$|  hl.exec_cmd("~/.local/bin/nivra-start")|
                s|^exec("SUPER + CTRL + R", nivra \.\. "run")$|exec("SUPER + CTRL + R", "~/.local/bin/nivra-start restart")|
                \|^exec-once = ~/.local/share/nivra/tray/start$|d;\|^hl.on("hyprland.start", function() hl.exec_cmd("~/.local/share/nivra/tray/start") end)$|d' "$file"
        fi
    done
fi
if [[ ${1:-} == --stage || -z ${WAYLAND_DISPLAY:-} ]]; then
    systemctl --user daemon-reload || true
    exit 0
fi
systemctl --user daemon-reload
systemctl --user stop nivra-panel.service
# Only retire the previous Nivra panel and its dedicated Waybar.
pkill -u "$UID" -f '^([^ ]*/)?waybar -c [^ ]*/nivra/tray/config[.]json( |$)' || true
pkill -u "$UID" -f '^([^ ]*/)?nivra run$' || true
sleep 0.4
"$HOME/.local/bin/nivra-start" restart
for _ in {1..40}; do
    if "$HOME/.local/bin/nivra" ping 2>/dev/null; then
        echo 'Nivra запущена'
        exit 0
    fi
    sleep 0.25
done
journalctl --user -u nivra-panel.service -n 12 --no-pager
exit 1
