"""Synchronize the Nivra theme and launch the installed source build."""
from pathlib import Path
import json
import os
import tomllib
import time
import shutil
import fcntl
import argparse
import configparser
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parents[1]
DATA = Path(os.environ.get("XDG_DATA_HOME") or Path.home()/".local/share")/"nivra"
CONFIG = Path(os.environ.get("XDG_CONFIG_HOME") or Path.home()/".config")/"hypr/nivra.toml"
PALETTES = {
    "Fireside": "261d22 453032 fff0db ffc787",
    "Sumire": "241933 38264c f7ebff daa6ff",
    "Momo": "312426 493237 ffede4 ffb397",
    "Sakura": "fff4f8 f3dfea 422a40 a33164",
    "Momiji": "f5ebd9 e9dcc6 332925 ad3f25",
    "Asa": "efeaf1 e1d9e8 352e40 765887",
}

def theme():
    preset = DATA/"preset"
    name = preset.read_text().strip().title() if preset.exists() else ""
    if name not in PALETTES and CONFIG.exists():
        try:
            name = str(tomllib.loads(CONFIG.read_text()).get("theme", "")).title()
        except tomllib.TOMLDecodeError:
            pass
    return name if name in PALETTES else "Sumire"

AMO = "https://addons.mozilla.org/firefox/addon/ublock-origin/"

def wallpaper(name, *, use_active=True):
    folder = DATA/"wallpapers"
    active = DATA/("active-"+name.lower())
    if use_active and active.is_file():
        value = active.read_text().strip()
        if Path(value).name == value and Path(value).suffix.lower() in (".png",".jpg",".jpeg",".webp"):
            if (folder/value).is_file():
                return folder/value
    for suffix in ("-4k.png","-2k.png",".png",".jpg"):
        if (folder/(name+suffix)).is_file():
            return folder/(name+suffix)
    if name == "Fireside" and (ROOT/"assets/Fireside-4k.png").is_file():
        return ROOT/"assets/Fireside-4k.png"

def web_url(value):
    """The desktop launcher may receive untrusted URLs from other apps."""
    try:
        parsed = urlsplit(value)
        if (value.lower().startswith(("https://", "http://")) and parsed.hostname
                and not any(ord(ch) < 32 for ch in value)):
            return value
    except ValueError:
        pass
    raise argparse.ArgumentTypeError("Поддерживаются только адреса HTTP и HTTPS")

def preferences_text(profile, prefs):
    """Keep local user.js overrides outside our block, including on upgrade."""
    first, last = "// Nivra Browser defaults", "// End Nivra Browser defaults"
    prefs_file = profile / "user.js"
    previous = prefs_file.read_text() if prefs_file.is_file() else ""
    rules = [f'user_pref("{key}", {json.dumps(value)});' for key, value in prefs.items()]
    if first in previous or last in previous:
        before, start, body = previous.partition(first)
        _, end, after = body.partition(last)
        if not start or not end:
            raise SystemExit("Проверь границы блока Nivra в user.js")
        previous = before + after.removeprefix("\n")
    else:
        # Older releases wrote individual preferences without delimiters.
        old = set(rules)
        old.add('user_pref("browser.startup.page", 1);')
        home = json.dumps((profile/"home.html").as_uri())
        old.add(f'user_pref("browser.startup.homepage", {home});')
        previous = "".join(line for line in previous.splitlines(keepends=True)
                           if line.strip() not in old)
    return "\n".join([first, *rules, last, ""]) + previous

def prepare():
    profile = DATA/"browser/profile"
    profile.mkdir(mode=0o700, parents=True, exist_ok=True)
    if profile.is_symlink() or profile.resolve() != DATA.resolve()/"browser/profile":
        raise SystemExit("Unexpected profile link")
    marker = profile/".nivra"
    if marker.is_symlink() or (not marker.is_file() and any(profile.iterdir())):
        raise SystemExit("Папка профиля занята")
    if not marker.exists():
        marker.touch()
    chrome = profile/"chrome"
    chrome.mkdir(exist_ok=True)
    if chrome.is_symlink():
        raise SystemExit("Unexpected chrome link")
    name = theme()
    bg, panel, fg, accent = PALETTES[name].split()
    from tempfile import NamedTemporaryFile
    def write(path, content):
        if path.is_symlink():
            raise SystemExit(f"Ссылка вместо файла настроек — {path}")
        if path.is_file() and path.read_text() == content:
            return
        with NamedTemporaryFile(mode="w",dir=path.parent,delete=False) as tmp:
            tmp.write(content)
        os.replace(tmp.name,path)
    def asset(source, target):
        if not target.is_symlink() and target.is_file() and target.stat().st_mtime_ns == source.stat().st_mtime_ns and target.stat().st_size == source.stat().st_size:
            return
        with NamedTemporaryFile(dir=target.parent,delete=False) as tmp:
            shutil.copyfile(source,tmp.name)
        shutil.copystat(source,tmp.name)
        os.replace(tmp.name,target)

    wall = wallpaper(name)
    if wall:
        target = chrome/("wall"+wall.suffix.lower())
        asset(wall,target)
        bgimage = f'url("{target.as_uri()}")'
    else:
        bgimage = "linear-gradient(130deg,var(--np),var(--nb))"
    scheme = "dark" if name in ("Fireside", "Sumire", "Momo") else "light"
    colors = (
        f":root {{--nb:#{bg}!important;--np:#{panel}!important;"
        f"--nf:#{fg}!important;--na:#{accent}!important;"
        f"--nivra-scheme:{scheme}!important;--wall:{bgimage}!important;"
        f'--nivra-lynx:url("{(chrome/"nivra-browser.svg").as_uri()}")!important;}}'
    )
    for weight in ["Medium", "Bold"]:
        font = "Manrope-"+weight+".ttf"
        asset(ROOT/"assets"/font, chrome/font)
    icon = ROOT/"browser/nivra-browser.svg"
    icons = DATA.parent/"icons/hicolor/scalable/apps"
    apps = DATA.parent/"applications"
    for folder in (icons, apps):
        folder.mkdir(parents=True, exist_ok=True)
    inks = {
        "Fireside": "ffb452 e5544b ffeac8",
        "Sumire": "89a5ff b877da eee3ff",
        "Momo": "ffae94 d65b89 fff0db",
        "Sakura": "d44d83 823059 ffadbb",
        "Momiji": "c95821 873038 f5aa48",
        "Asa": "7665a4 404377 b19ae0",
    }
    themed = icon.read_text()
    for source, ink in zip(inks["Fireside"].split(), inks[name].split()):
        themed = themed.replace("#"+source, "#"+ink)
    for dest in (icons/icon.name,chrome/icon.name):
        if not dest.is_file() or dest.read_text() != themed:
            write(dest,themed)
            if dest.parent == icons:
                os.utime(icons.parents[1],None)
    command = str(ROOT/"browser.sh").replace("%","%%")
    for c in ('\\','"','`','$'):
        command = command.replace(c,'\\'+c)
    command = command.replace('\\','\\\\')
    write(apps/"nivra-browser.desktop",f"""[Desktop Entry]
Type=Application
Name=Nivra Browser
Icon=nivra-browser
Exec=bash "{command}" %u
StartupWMClass=nivra-browser
Categories=Network;WebBrowser;
MimeType=x-scheme-handler/http;x-scheme-handler/https;
Terminal=false
Actions=NewWindow;NewPrivateWindow;

[Desktop Action NewWindow]
Name=New window
Name[ru]=Новое окно
Exec=bash "{command}" --new-window

[Desktop Action NewPrivateWindow]
Name=New private window
Name[ru]=Новое приватное окно
Exec=bash "{command}" --private-window
""")
    # Keep launch colors available before the live stylesheet loads.
    motion = (ROOT/"browser/motion.css").read_text()
    chrome_css = ('@-moz-document url("chrome://browser/content/browser.xhtml") {\n'
                  '@font-face{font-family:NivraManrope;src:url("Manrope-Medium.ttf");font-weight:500;font-display:swap}\n'
                  + colors + motion + '\n}\n')
    dialogs = (ROOT/"browser/dialogs.css").read_text().replace("PALETTE",colors)
    write(chrome/"userChrome.css", chrome_css + dialogs)
    write(chrome/"userContent.css", (ROOT/"browser/newtab.css").read_text().replace("PALETTE",colors))
    scope = (ROOT/"browser/newtab.css").read_text().split("{", 1)[0].strip()
    scope += ', url("chrome://browser/content/browser.xhtml"), url("chrome://browser/content/aboutDialog.xhtml"), url("chrome://browser/content/sidebar/sidebar-customize.html")'
    themes = {}
    for style, palette in PALETTES.items():
        logo = chrome/("lynx-" + style + ".svg")
        svg = icon.read_text()
        for source, ink in zip(inks["Fireside"].split(), inks[style].split()):
            svg = svg.replace("#"+source, "#"+ink)
        write(logo, svg)
        image = wallpaper(style, use_active=False)
        mode = "dark" if style in ("Fireside", "Sumire", "Momo") else "light"
        values = "".join(f"--{key}:#{value}!important;" for key, value in
                         zip(("nb","np","nf","na"), palette.split()))
        themes[style.lower()] = {
            "vars": values + f'--nivra-scheme:{mode}!important;--nivra-lynx:url("{logo.as_uri()}")!important;',
            "wall": image.as_uri() if image else None,
            "bundled": (ROOT/"assets/Fireside-4k.png").as_uri() if style == "Fireside" else None,
        }
    write(chrome/"nivra-themes.json", json.dumps(dict(scope=scope, themes=themes, fallback=name.lower())))
    prefs = {
        "sidebar.animation.expand-on-hover.delay-duration-ms": 70,
        "toolkit.legacyUserProfileCustomizations.stylesheets": True,
        "sidebar.revamp": True, "sidebar.verticalTabs": True,
        "sidebar.visibility": "expand-on-hover",
        "sidebar.verticalTabs.dragToPinPromo.dismissed": True,
        "browser.newtabpage.activity-stream.showSponsored": False,
        "browser.newtabpage.activity-stream.showSponsoredTopSites": False,
        "browser.newtabpage.activity-stream.feeds.section.topstories": False,
        "browser.newtabpage.activity-stream.feeds.topsites": False,
        "browser.urlbar.suggest.quicksuggest.sponsored": False,
        "browser.urlbar.suggest.sponsoredTopSites": False,
        "privacy.trackingprotection.enabled": True,
        "browser.aboutwelcome.enabled": False,
        "browser.toolbars.bookmarks.visibility": "never",
        "browser.newtabpage.activity-stream.showSearch": True,
        "browser.newtabpage.activity-stream.asrouter.userprefs.cfr.addons": False,
        "browser.newtabpage.activity-stream.asrouter.userprefs.cfr.features": False,
        "browser.newtabpage.activity-stream.system.showSponsored": False,
        "browser.newtabpage.activity-stream.showWeather": False,
        "browser.newtabpage.activity-stream.widgets.system.enabled": False,
        "browser.newtabpage.activity-stream.widgets.enabled": False,
        "browser.newtabpage.activity-stream.widgets.weather.enabled": False,
        "browser.vpn_promo.enabled": False,
        "browser.promo.focus.enabled": False,
        "browser.promo.pin.enabled": False,
        "browser.preferences.moreFromMozilla": False,
        "browser.dataFeatureRecommendations.enabled": False,
        "extensions.htmlaboutaddons.recommendations.enabled": False,
        "browser.shell.checkDefaultBrowser": False,
        "browser.startup.homepage": "about:home",
        "browser.urlbar.sponsoredTopSites": False,
        "browser.topsites.contile.enabled": False,
        "browser.ipProtection.blockIPProtectionCallouts": True,
        "browser.newtabpage.activity-stream.default.sites": "",
        "browser.referrals.enabled": False,
    }
    write(profile/"user.js", preferences_text(profile, prefs))
    return profile

def active_interfaces(base, proc=Path("/proc")):
    releases = (base/"releases").resolve()
    found = set()
    for pid in proc.iterdir():
        if not pid.name.isdigit():
            continue
        try:
            exe = (pid/"exe").readlink()
        except OSError:
            continue
        if exe.name == "nivra-browser" and exe.parent.parent == releases:
            found.add(exe.parent.name)
    return sorted(found)


def profile_busy(base):
    try:
        with (base/"profile/.parentlock").open("r+") as lock:
            fcntl.lockf(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except FileNotFoundError:
        return False
    except BlockingIOError:
        return True
    return False


def main():
    if __package__:
        from .install import app_info
    else:
        from install import app_info
    parser = argparse.ArgumentParser(description="Nivra Browser · Linux", allow_abbrev=False,
        epilog="Установка — ./browser.sh --install [АРХИВ] или ./browser.sh --build")
    actions = parser.add_mutually_exclusive_group()
    actions.add_argument("--ublock", action="store_true", help="открыть каталог uBlock Origin")
    actions.add_argument("--refresh", action="store_true", help="дождаться выхода и обновить интерфейс")
    actions.add_argument("--status", action="store_true", help="показать установленную сборку")
    actions.add_argument("--new-window", action="store_true", help="новое окно")
    actions.add_argument("--private-window", action="store_true", help="приватное окно")
    parser.add_argument("url", nargs="?", type=web_url, help="адрес HTTP или HTTPS")
    options = parser.parse_args()
    if options.url and (options.status or options.ublock):
        parser.error("Адрес несовместим с выбранной командой")
    base = DATA/"browser"
    runtime = (base/"built").resolve()
    if not runtime.is_file() or runtime.name != "nivra-browser":
        raise SystemExit("Nivra Browser ещё не установлен. Используй ./browser.sh --install или ./browser.sh --build. Старый профиль сохранён.")
    try:
        app = app_info(runtime.parent)
    except (OSError, ValueError, KeyError, configparser.Error) as error:
        parser.exit(1, f"Нужна повторная установка Nivra Browser. {error}\n")
    if options.status:
        print(f"{app['CodeName']} {app['Version']} · {app['BuildID']} · {theme()}")
        print("Базовая сборка", runtime)
        print("Запущено", ", ".join(active_interfaces(base)) or "нет")
        print("Профиль", base/"profile")
        print("Ручные обновления")
        return
    if options.refresh:
        if active_interfaces(base) or profile_busy(base):
            print("Закрой все окна Nivra Browser через Ctrl+Shift+Q. Жду выхода…", flush=True)
            while active_interfaces(base) or profile_busy(base):
                time.sleep(.5)
    with (DATA/"browser.lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        from interface import updated_runtime
        runtime = updated_runtime(runtime)
        path = prepare()
    os.environ["MOZ_APP_REMOTINGNAME"] = "nivra-browser"
    args = ["--name", "nivra-browser", "--class", "nivra-browser", "--profile", str(path)]
    if options.refresh:
        print("Запускаю", runtime.parent.name, flush=True)
        args.append("--purgecaches")
    if options.private_window:
        args.append("--private-window")
    elif options.new_window:
        args.append("--new-window")
    if options.url:
        args.append(options.url)
    elif options.new_window:
        args.append("about:home")
    elif options.ublock:
        args.append(AMO)
    os.execv(runtime, [str(runtime), *args])


if __name__ == "__main__":
    main()
