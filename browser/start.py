"""Experimental Nivra profile for system Firefox on Linux."""
from pathlib import Path
import json
import os
import tomllib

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
    def write(path, content):
        from tempfile import NamedTemporaryFile
        with NamedTemporaryFile(mode="w",dir=path.parent,delete=False) as tmp:
            tmp.write(content)
        os.replace(tmp.name,path)
    write(chrome/"userChrome.css", colors+"\n"+(ROOT/"browser/ui.css").read_text())
    page = profile/"home.html"
    write(page,(ROOT/"browser/home.html").read_text().replace("PALETTE",colors)
          .replace("PRESET",name).replace("MARK",(ROOT/f"assets/marks/{name}.svg").read_text()))
    prefs = {
        "toolkit.legacyUserProfileCustomizations.stylesheets": True,
        "sidebar.revamp": True, "sidebar.verticalTabs": True,
        "browser.shell.checkDefaultBrowser": False,
        "browser.startup.homepage": page.as_uri(),
        "browser.startup.page": 1,
    }
    write(profile/"user.js", "".join(f'user_pref("{k}", {json.dumps(v)});\n' for k,v in prefs.items()))
    return profile

if __name__ == "__main__":
    path = prepare()
    print("Nivra Browser ·",theme(),flush=True)
    os.execlp("firefox","firefox","--no-remote","--profile",str(path))
