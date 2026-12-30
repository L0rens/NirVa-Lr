#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
dir="$HOME/.local/share/nivra/reader"
units="$HOME/.config/systemd/user"
mkdir -p "$dir" "$units"
tmp=$(mktemp)
trap 'rm -f "$tmp"' EXIT
curl -fsSL https://cdn.jsdelivr.net/npm/darkreader@4.9.135/darkreader.js -o "$tmp"
echo "6bc5cb7bc3dd4014902a73898cfad95e07474755d64abbfe9e7bac02c2f59937  $tmp" | sha256sum -c -
install -m644 darkreader/*.json darkreader/bridge.py "$dir/"
install -m755 profile/theme-name "$dir/"
sed "/^\/\/ ENGINE$/r $tmp" darkreader/client.js > "$dir/nivra.user.js"
cat > "$units/nivra-reader.service" <<'UNIT'
[Unit]
Description=Nivra browser palette
[Service]
ExecStart=/usr/bin/python3 %h/.local/share/nivra/reader/bridge.py
NoNewPrivileges=yes
[Install]
WantedBy=default.target
UNIT
systemctl --user daemon-reload
systemctl --user enable nivra-reader.service
systemctl --user restart nivra-reader.service
for attempt in {1..30}; do
    if curl -fs --max-time 1 http://127.0.0.1:19438/theme > /dev/null; then break; fi
    sleep .2
done
curl -fsS --max-time 3 http://127.0.0.1:19438/theme >/dev/null
echo 'Nivra → http://127.0.0.1:19438/'
xdg-open http://127.0.0.1:19438/nivra.user.js
