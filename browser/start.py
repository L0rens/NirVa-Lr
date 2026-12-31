"""Experimental Nivra profile for system Firefox on Linux."""
from pathlib import Path
import json
import os
import tomllib
import shutil
import fcntl
import sys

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

def wallpaper(name):
    folder = DATA/"wallpapers"
    active = DATA/("active-"+name.lower())
    if active.is_file():
        value = active.read_text().strip()
        if Path(value).name == value and Path(value).suffix.lower() in (".png",".jpg",".jpeg",".webp"):
            if (folder/value).is_file():
                return folder/value
    for suffix in ("-4k.png","-2k.png",".png",".jpg"):
        if (folder/(name+suffix)).is_file():
            return folder/(name+suffix)
    if name == "Fireside":
        return ROOT/"assets/Fireside-4k.png"

def prepare():
    profile = DATA/"browser/profile"
    profile.mkdir(mode=0o700, parents=True, exist_ok=True)
    if profile.is_symlink() or profile.resolve() != DATA.resolve()/"browser/profile":
        raise SystemExit("Unexpected profile link")
    marker = profile/".nivra"
    if not marker.exists() and any(profile.iterdir()):
        raise SystemExit("Папка профиля занята")
    marker.touch()
    chrome = profile/"chrome"
    chrome.mkdir(exist_ok=True)
    if chrome.is_symlink():
        raise SystemExit("Unexpected chrome link")
    name = theme()
    bg, panel, fg, accent = PALETTES[name].split()
    colors = f":root {{--nb:#{bg};--np:#{panel};--nf:#{fg};--na:#{accent};}}"
    from tempfile import NamedTemporaryFile
    def write(path, content):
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
    colors += ":root {--wall:"+bgimage+";}"
    for weight in ["Medium","Bold"]:
        font = f"Manrope-{weight}.ttf"
        asset(ROOT/"assets"/font,profile/font)
    asset(ROOT/f"assets/marks/{name}.svg",profile/"mark.svg")
    write(chrome/"userChrome.css", colors+"\n"+(ROOT/"browser/ui.css").read_text())
    write(chrome/"userContent.css",(ROOT/"browser/newtab.css").read_text().replace("PALETTE",colors))
    page = profile/"home.html"
    write(page,(ROOT/"browser/home.html").read_text().replace("PALETTE",colors))
    prefs = {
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
        "browser.shell.checkDefaultBrowser": False,
        "browser.startup.homepage": page.as_uri(),
        "browser.startup.page": 1,
    }
    write(profile/"user.js", "".join(f'user_pref("{k}", {json.dumps(v)});\n' for k,v in prefs.items()))
    return profile

if __name__ == "__main__":
    DATA.mkdir(parents=True,exist_ok=True)
    with (DATA/"browser.lock").open("a") as lock:
        fcntl.flock(lock,fcntl.LOCK_EX)
        path = prepare()
        marker = path/".ublock-offered"
        offer = not marker.exists() or "--ublock" in sys.argv
        args = [(path/"home.html").as_uri()]
        if offer:
            args.append(AMO)
            marker.touch()
    print("Nivra Island ·",theme(),flush=True)
    os.execlp("firefox","firefox","--no-remote","--profile",str(path),*args)
