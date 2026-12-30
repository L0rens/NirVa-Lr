#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname -- "$0")"
entry=/boot/loader/entries/arch.conf
conf=/etc/mkinitcpio.conf
fail() { echo "$*" >&2; exit 1; }
if [[ ${1:-} == --status ]]; then
    echo "Тема Plymouth"
    sudo plymouth-set-default-theme
    echo "Содержимое initramfs-linux.img"
    sudo lsinitcpio /boot/initramfs-linux.img | grep -E 'plymouth/themes/.*(plymouth|script|fireside.png|mark.png)$|nvidia[_-]drm.ko' || echo "Совпадений нет"
    echo "Запуск Plymouth"
    sudo journalctl -b -u plymouth-start.service -u plymouth-quit.service --no-pager -n 12
    exit 0
fi
mountpoint -q /boot || fail "Проверь монтирование /boot"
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
