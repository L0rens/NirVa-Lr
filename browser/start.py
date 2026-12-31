"""Experimental Nivra profile for a private Mozilla runtime on Linux."""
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
    scheme = "dark" if name in ("Fireside", "Sumire", "Momo") else "light"
    colors += f":root {{--nivra-scheme:{scheme};}}" 
    colors += ":root {--wall:"+bgimage+";}"
    for weight in ["Medium","Bold"]:
        font = f"Manrope-{weight}.ttf"
        asset(ROOT/"assets"/font,profile/font)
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
    for dest in (icons/icon.name,profile/"mark.svg",chrome/icon.name):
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
Exec=bash "{command}"
StartupWMClass=nivra-browser
Categories=Network;WebBrowser;
Terminal=false
""")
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
        args = [AMO if "--ublock" in sys.argv else (path/"home.html").as_uri()]
    os.environ["MOZ_APP_REMOTINGNAME"] = "nivra-browser"
    runtime = DATA/"browser/runtime/firefox"
    built = DATA/"browser/built"
    if built.is_file():
        runtime = built.resolve()
    else:
        distribution = runtime.parent/"distribution"
        distribution.mkdir(exist_ok=True)
        policy = distribution/"policies.json"
        doc = json.loads(policy.read_text()) if policy.exists() else {}
        policies = doc.setdefault("policies", {})
        if policies.get("ManualAppUpdateOnly") is not True:
            policies["ManualAppUpdateOnly"] = True
            from tempfile import NamedTemporaryFile
            with NamedTemporaryFile(mode="w",dir=distribution,delete=False) as tmp:
                json.dump(doc,tmp,indent=2)
            os.replace(tmp.name,policy)
    os.execl(str(runtime),"nivra-browser","--name","nivra-browser","--class","nivra-browser",
             "--no-remote","--profile",str(path),*args)
