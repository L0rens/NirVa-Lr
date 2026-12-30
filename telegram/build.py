"""Build local Telegram Desktop theme archives from the Nivra palettes."""
import configparser
import io
from pathlib import Path
import subprocess
import sys
import zipfile


def palette(p):
    colors = {}
    def put(value, names):
        for key in names.split():
            colors[key] = value

    def blend(a, b, weight):
        return bytes(round(x + (y-x)*weight) for x, y in
                     zip(bytes.fromhex(a), bytes.fromhex(b))).hex()

    bg, card, hover, accent, ink = (p[k] for k in
        ('main', 'main-elevated', 'highlight', 'button', 'ink'))
    text = blend(accent, 'ffffff' if ink.startswith(('2','3')) else '190f21', .61)
    sub = blend(text, bg, .26)
    put(bg, 'windowBg dialogsBg historyComposeAreaBg titleBg titleBgActive menuBg')
    put(card, 'msgInBg tooltipBg filterInputActiveBg')
    put(p['sidebar'], 'sideBarBg filterInputInactiveBg')
    put(hover, 'windowBgOver dialogsBgOver menuBgOver titleButtonBgOver titleButtonBgActiveOver')
    put(p['highlight-elevated'], 'windowBgRipple dialogsRippleBg menuBgRipple')
    put(text, 'windowFg windowFgOver windowBoldFg windowBoldFgOver dialogsNameFg dialogsNameFgOver historyComposeAreaFg tooltipFg titleFg titleFgActive')
    put(sub, 'windowSubTextFg windowSubTextFgOver dialogsTextFg dialogsDateFg dialogsDateFgOver dialogsTextFgOver placeholderFg menuIconFg historyComposeIconFg sideBarTextFg sideBarIconFg titleButtonFg titleButtonFgActive')
    put(accent, 'windowBgActive windowActiveTextFg activeButtonBg activeLineFg dialogsBgActive dialogsUnreadBg dialogsUnreadBgOver dialogsTextFgService dialogsTextFgServiceOver dialogsSentIconFg historySendIconFg historyComposeIconFgOver sideBarBgActive sideBarBadgeBg historyOutIconFg trayCounterBg')
    put(p['button-active'], 'activeButtonBgOver activeButtonBgRipple historySendIconFgOver menuIconFgOver')
    put(ink, 'windowFgActive activeButtonFg activeButtonFgOver dialogsNameFgActive dialogsTextFgActive dialogsTextFgServiceActive dialogsDateFgActive dialogsChatIconFgActive dialogsSentIconFgActive dialogsUnreadFg dialogsUnreadFgOver dialogsUnreadBgActive dialogsUnreadBgMutedActive sideBarTextFgActive sideBarIconFgActive sideBarBadgeFg trayCounterFg')
    put(accent, 'dialogsUnreadFgActive')
    put(sub, 'dialogsUnreadBgMuted dialogsUnreadBgMutedOver')
    put(blend(card, accent, .14), 'msgOutBg')
    for direction in ('In', 'Out'):
        msg = 'msg' + direction
        put(blend(card, accent, .26 if direction == 'In' else .34), msg+'BgSelected')
        for state in ('', 'Selected'):
            put(text, f'historyText{direction}Fg{state} {msg}MonoFg{state}')
            put(p['button-active'], f'historyLink{direction}Fg{state} {msg}ServiceFg{state}')
            put(sub if not state else text, msg+'DateFg'+state)
    return ''.join(f'{key}: #{value};\n' for key, value in colors.items())


root = Path(sys.argv[1])
config = configparser.ConfigParser()
config.read('spicetify/Nivra/color.ini')
for name in ('Asa', 'Momiji', 'Momo', 'Sakura', 'Sumire', 'Fireside'):
    data = io.BytesIO()
    with zipfile.ZipFile(data, 'w', zipfile.ZIP_DEFLATED) as archive:
        archive.writestr('colors.tdesktop-theme', palette(config[name]))
        for suffix in ('-4k.png', '-2k.png', '.png', '.jpg'):
            src = root.parent / 'wallpapers' / (name + suffix)
            if src.is_file():
                image = subprocess.check_output(['magick', str(src), '-thumbnail',
                    '1920x1080>', '-strip', '-quality', '87', 'jpg:-'])
                archive.writestr('background.jpg', image)
                break
        else:
            print(f'{name}: нет локальных обоев, установлена палитра')
    (root / f'{name}.tdesktop-theme').write_bytes(data.getvalue())
