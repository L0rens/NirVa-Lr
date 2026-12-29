#!/usr/bin/env python3
"""Install Nivra into the default Zen profile only."""
import configparser
from pathlib import Path
import os
import shutil
import subprocess
import sys

repo = Path(__file__).resolve().parent
home = Path.home()
profiles = set()
for app in ("app.zen_browser.zen", "io.github.zen_browser.zen"):
    root = home / ".var/app" / app
    profiles.update(f for f in (root / ".zen/profiles.ini", root / "config/zen/profiles.ini", root / "zen/profiles.ini") if f.is_file())
if not profiles:
    profiles = {home / ".zen/profiles.ini"}
candidates = set()
for ini in profiles:
    cfg = configparser.ConfigParser(interpolation=None)
    cfg.read(ini)
    entries = [cfg[s] for s in cfg if s.startswith("Profile")]
    installs = {cfg[s].get("Default") for s in cfg if s.startswith("Install")}
    defaults = [e for e in entries if e.get("Path") in installs]
    defaults = defaults or [e for e in entries if e.get("Default") == "1"] or entries
    for e in defaults:
        path = ini.parent / e["Path"]
        if (path / "prefs.js").is_file():
            candidates.add(path.resolve())
if os.getenv("ZEN_PROFILE"):
    path = Path(os.environ["ZEN_PROFILE"]).expanduser()
    candidates = {path} if (path / "prefs.js").is_file() else set()
if len(candidates) != 1:
    sys.exit("Не удалось выбрать профиль Zen. Укажи путь из about:profiles через ZEN_PROFILE.")
profile = candidates.pop()
pal = configparser.ConfigParser()
pal.read(repo / "spicetify/Nivra/color.ini")
name = sys.argv[1] if len(sys.argv) > 1 else subprocess.check_output([repo / "profile/theme-name"], text=True).strip()
if name not in pal.sections():
    sys.exit("Выбери " + ", ".join(pal.sections()))
chrome = profile / "chrome"
chrome.mkdir(exist_ok=True)
for path, line in [
    (chrome / "userChrome.css", '@import url("nivra-zen.css");'),
    (profile / "user.js", 'user_pref("toolkit.legacyUserProfileCustomizations.stylesheets", true); // Nivra'),
]:
    data = path.read_text() if path.exists() else ""
    if line in data.splitlines():
        continue
    backup = path.with_name(path.name + ".before-nivra")
    if path.exists() and not backup.exists():
        shutil.copy2(path, backup)
    path.write_text(line + "\n" + data if path.suffix == ".css" else data + "\n" + line + "\n")
p = pal[name]
css = (repo / "zen/browser.css").read_text()
for key in ("main","text","highlight","main-elevated"):
    css = css.replace("@" + key + "@", "#" + p[key])
(chrome / "nivra-zen.css").write_text(css)
print(f"Zen · {name} · {profile.name} — полностью перезапусти браузер")
