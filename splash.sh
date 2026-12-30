#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname -- "$0")"
entry=/boot/loader/entries/arch.conf
conf=/etc/mkinitcpio.conf
fail() { echo "$*" >&2; exit 1; }
if [[ ${1:-} == --preview ]]; then
    echo "Параметры текущей загрузки"
    tr ' ' '\n' </proc/cmdline | grep -E '^(splash$|plymouth\.)' || true
    echo "Графика и Plymouth"
    journalctl -qb -o short-monotonic --no-pager 2>/dev/null |
        grep -Ei 'Initialized (simpledrm|nvidia-drm)|Show Plymouth Boot Screen|Terminate Plymouth Boot Screen|Flip event timeout|plymouthd.*(error|failed)' |
        tail -14 || true
    exec /usr/bin/python3 plymouth/preview.py
fi
if [[ ${1:-} == --status ]]; then
    echo "Тема Plymouth"
    sudo plymouth-set-default-theme
    echo "Содержимое initramfs-linux.img"
    sudo lsinitcpio /boot/initramfs-linux.img | grep -E 'plymouth/themes/.*(plymouth|script|fireside.png|mark.png|snow.png)$|nvidia[_-]drm.ko' || echo "Совпадений нет"
    echo "Запуск Plymouth"
    sudo journalctl -b -u plymouth-start.service -u plymouth-quit.service --no-pager -n 12
    exit 0
fi
mountpoint -q /boot || fail "Проверь монтирование /boot"
if [[ ${1:-} == --retire ]]; then
    sudo /usr/bin/python3 -I plymouth/early.py --retire
    bash login-song.sh --off
    echo "Старая заставка и мелодия после входа отключены"
    exit 0
fi
if [[ ${1:-} == --quiet || ${1:-} == --undo-quiet || ${1:-} == --early || ${1:-} == --undo-early ]]; then
    exec sudo /usr/bin/python3 -I plymouth/early.py "$1"
fi
if [[ ${1:-} == --refresh-fireside ]]; then
    [[ $(sudo plymouth-set-default-theme) == nivra ]] || fail "Тема nivra не активна"
    grep -qw splash /proc/cmdline || fail "Нет splash"
    sudo test -s /boot/initramfs-linux.img || fail "Нет initramfs-linux.img"
    sudo test -s /boot/vmlinuz-linux || fail "Нет vmlinuz-linux"
    theme=/usr/share/plymouth/themes/nivra
    sudo test -s "$theme/nivra.plymouth" || fail "Тема не установлена"
    sudo install -d /var/backups
    backup=$(sudo mktemp -d /var/backups/nivra-XXXXXX)
    echo "Копия темы и образа: $backup"
    sudo cp -a "$theme" /boot/initramfs-linux.img "$backup/"
    sudo install -m644 assets/marks/Fireside.png "$theme/mark.png"
    sudo install -m644 assets/Fireside-4k.png "$theme/fireside.png"
    sudo install -m644 plymouth/snow.png "$theme/snow.png"
    sudo install -m644 plymouth/fireside.script "$theme/nivra.script"
    verify_image() {
        local files asset
        files=$(sudo lsinitcpio /boot/initramfs-linux.img) || return 1
        for asset in nivra.script nivra.plymouth fireside.png mark.png snow.png; do
            grep -Fq "plymouth/themes/nivra/$asset" <<<"$files" || return 1
        done
    }
    if ! sudo mkinitcpio -p linux || ! verify_image; then
        sudo cp "$backup/initramfs-linux.img" /boot/initramfs-linux.img
        sudo cp -a "$backup/nivra/." "$theme/"
        fail "Ошибка сборки или проверки. Предыдущий образ восстановлен."
    fi
    echo "Nivra Fireside · снег и логотип в образе"
    exit 0
fi
sudo test -s /boot/initramfs-linux-lts.img
sudo test -s /boot/vmlinuz-linux-lts
sudo test -s /boot/loader/entries/arch-lts.conf
sudo grep -Eq '^initrd[[:space:]]+/initramfs-linux\.img$' "$entry"
sudo grep -Eq '^options .*root=LABEL=Arch .*rootflags=subvol=@( |$)' "$entry" || fail "Ожидается профиль Arch с подтомом @"
hooks=$(grep '^HOOKS=(' "$conf")
[[ $hooks == *')' && $hooks != *encrypt* && $hooks == *' kms '* ]] || fail "Проверь HOOKS в mkinitcpio.conf"
if [[ ${2:-} == --check || ${1:-} == --check ]]; then
    echo "Базовые проверки Nivra пройдены. Изменений нет."
    exit 0
fi
sudo pacman -S --needed plymouth
sudo install -Dm644 -t /usr/share/plymouth/themes/nivra plymouth/{*.png,nivra.script,nivra.plymouth}
if [[ ${1:-} == --fireside ]]; then
    sudo install -m644 assets/marks/Fireside.png /usr/share/plymouth/themes/nivra/mark.png
    sudo install -m644 assets/Fireside-4k.png /usr/share/plymouth/themes/nivra/fireside.png
    sudo install -m644 plymouth/fireside.script /usr/share/plymouth/themes/nivra/nivra.script
fi
sudo plymouth-set-default-theme nivra
sudo cp --update=none "$conf" "$conf.before-nivra"
sudo cp --update=none "$entry" "$entry.before-nivra"
if [[ $hooks != *plymouth* ]]; then
    sudo sed -i -E '/^HOOKS=\(/s/ (systemd|udev) / \1 plymouth /' "$conf"
fi
grep -E '^HOOKS=.* plymouth[ )]' "$conf"
sudo mkinitcpio -p linux
sudo lsinitcpio /boot/initramfs-linux.img | grep 'themes/nivra/nivra.script'
if ! sudo grep -Eq '^options .* splash( |$)' "$entry"; then
    sudo sed -i '/^options /s/$/ quiet splash/' "$entry"
fi
sudo grep '^options ' "$entry"
echo "Plymouth настроен. Для диагностики выбери Arch Linux LTS."
