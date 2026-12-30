#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname -- "$0")"
theme=/usr/share/sddm/themes/nivra
case ${1:---preview} in
    --audio-status)
        sudo journalctl -b --no-pager _SYSTEMD_UNIT=sddm.service + _UID="$(id -u sddm)" |
            grep -Ei 'Nivra.*Ember|Ember.qml|qt.multimedia|PulseAudio|audio output|pipewire|soundeffect' | tail -25 || true
        exit 0;;
    --fix-audio)
        cmp -s "$theme/Main.qml" "$theme/Main.with-intro" || { echo "Не найдена активная заставка Nivra"; exit 1; }
        sudo install -m644 -t "$theme" sddm/{Ember.qml,Intro.qml}
        echo "Обновлены только файлы заставки. SDDM не перезапускался."
        set -- --preview;;
    --setup)
        if [[ ! -f /usr/lib/qt6/qml/QtMultimedia/qmldir ]]; then
            sudo pacman -S --needed qt6-multimedia-ffmpeg
        fi
        set -- --preview;;
    --off)
        sudo cmp "$theme/Main.qml" "$theme/Main.with-intro" || { echo "Тема изменилась, автоматический откат отменён"; exit 1; }
        sudo mv "$theme/Main.before-intro" "$theme/Main.qml"
        exit 0;;
    --preview|--install|--render) ;;
    *) exit 2;;
esac
stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT
cp sddm/{metadata.desktop,theme.conf,Intro.qml,Ember.qml} "$stage/"
cp assets/Fireside-4k.png "$stage/Fireside.png"
cp assets/marks/Fireside.png "$stage/mark.png"
cp plymouth/snow.png "$stage/"
sed -e 's/Component.onCompleted: (account.text ? password : account).forceActiveFocus()/Component.onCompleted: if (!welcome.active) (account.text ? password : account).forceActiveFocus()/' -e '$d' sddm/Main.qml > "$stage/Main.qml"
cat sddm/intro-loader.txt >> "$stage/Main.qml"
echo '}' >> "$stage/Main.qml"
ffmpeg -nostdin -loglevel error -i assets/Ember.mp3 -af 'volume=0.28,afade=t=in:d=0.35,afade=t=out:st=8:d=2' -t 10 -ar 48000 -ac 2 "$stage/Ember.wav"
if [[ ${1:-} == --render ]]; then
    cp -r "$stage/." "${2:?Нужен каталог}"
    exit 0
fi
[[ -f /usr/lib/qt6/qml/QtMultimedia/qmldir ]] || { echo 'Нужен sudo pacman -S --needed qt6-multimedia-ffmpeg'; exit 1; }
if [[ ${1:-} != --install ]]; then
    greeter=$(command -v sddm-greeter-qt6 || command -v sddm-greeter) || { echo "Не найден SDDM"; exit 1; }
    echo "Предпросмотр. Пароль не вводи. Выход — закрой окно или подожди 15 секунд."
    sed -i "s/if (busy ||/if (true || busy ||/" "$stage/Main.qml"
    timeout 15s "$greeter" --test-mode --theme "$stage" || [[ $? == 124 ]]
    exit 0
fi
systemctl is-active --quiet sddm || { echo "SDDM не активен"; exit 1; }
cmp -s "$theme/Main.qml" sddm/Main.qml || { echo "Установленная тема отличается. Изменений нет."; exit 1; }
sudo test ! -e "$theme/Main.before-intro"
sudo cp "$theme/Main.qml" "$theme/Main.before-intro"
sudo install -m644 -t "$theme" "$stage"/{Intro.qml,Ember.qml,Ember.wav,mark.png,Fireside.png,snow.png}
sudo install -m644 "$stage/Main.qml" "$theme/Main.with-intro"
sudo install -m644 "$stage/Main.qml" "$theme/Main.new"
sudo mv "$theme/Main.new" "$theme/Main.qml"
bash login-song.sh --off
echo "Готово. SDDM не перезапускался."
