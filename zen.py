#!/usr/bin/env python3
"""Install Nivra into the default Zen profile only."""
import configparser
import fcntl
from pathlib import Path
import os
import shutil
import subprocess
import sys

repo = Path(__file__).resolve().parent
home = Path.home()
def running(path):
    # Firefox holds a POSIX write lock. The file remains after shutdown.
    try:
        with (path / ".parentlock").open("rb") as lock:
            fcntl.lockf(lock, fcntl.LOCK_SH | fcntl.LOCK_NB)
    except BlockingIOError:
        return True
    except OSError:
        pass
    return False


def discover(roots):
    found, preferred, legacy = set(), set(), set()
    for root in roots:
        for folder, dirs, files in os.walk(root):
            path = Path(folder)
            if "prefs.js" in files:
                found.add(path.resolve())
                dirs.clear()
                continue
            if len(path.relative_to(root).parts) >= 6:
                dirs.clear()
            dirs[:] = [d for d in dirs if d not in ("cache", "storage", "extensions")]
            if "profiles.ini" not in files:
                continue
            cfg = configparser.ConfigParser(interpolation=None, strict=False)
            cfg.read(path / "profiles.ini", encoding="utf-8-sig")
            for section in cfg.sections():
                entry = cfg[section]
                install = section.startswith("Install")
                value = entry.get("Default" if install else "Path")
                if not value or not section.startswith(("Profile", "Install")):
                    continue
                target = (path / value).resolve()
                if not (target / "prefs.js").is_file():
                    continue
                found.add(target)
                if install:
                    preferred.add(target)
                elif entry.get("Default") == "1":
                    legacy.add(target)
    return {p for p in found if running(p)} or preferred or legacy or found


def select_profile():
    if os.getenv("ZEN_PROFILE"):
        path = Path(os.environ["ZEN_PROFILE"]).expanduser()
        if (path / "prefs.js").is_file():
            return path
        sys.exit("В ZEN_PROFILE не найден prefs.js")
    apps = home / ".var/app"
    roots = [apps / app for app in ("app.zen_browser.zen", "io.github.zen_browser.zen")]
    choices = discover(roots) or discover([home / ".zen", home / ".config/zen"])
    if not choices:
        sys.exit("Профили Zen не найдены. Открой about:profiles и проверь корневой каталог.")
    paths = sorted(choices)
    if len(paths) == 1:
        return paths[0]
    for i, path in enumerate(paths, 1):
        print(f"{i}. {path}")
    if sys.stdin.isatty():
        answer = input("Номер профиля Zen (Enter для отмены): ").strip()
        if answer in {str(i) for i in range(1, len(paths) + 1)}:
            return paths[int(answer) - 1]
    sys.exit("Профиль не выбран, файлы не изменены.")


profile = select_profile()
pal = configparser.ConfigParser()
pal.read(repo / "spicetify/Nivra/color.ini")
name = sys.argv[1] if len(sys.argv) > 1 else subprocess.check_output([repo / "profile/theme-name"], text=True).strip()
if name not in pal.sections():
    sys.exit("Выбери " + ", ".join(pal.sections()))
chrome = profile / "chrome"
chrome.mkdir(exist_ok=True)
for path, line in [
    (chrome / "userContent.css", '@import url("nivra-sites.css");'),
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
for source, target in [("browser.css", "nivra-zen.css"), ("sites.css", "nivra-sites.css")]:
    css = (repo / "zen" / source).read_text()
    css = css.replace("@scheme@", "dark" if name in {"Fireside", "Sumire", "Momo"} else "light")
    for key in ("main","text","highlight","main-elevated","button"):
        css = css.replace("@" + key + "@", "#" + p[key])
    if source == "sites.css" and "--no-sites" in sys.argv[2:]:
        css = "/* Nivra reading mode disabled */\n"
    (chrome / target).write_text(css)
print(f"Zen · {name} · {profile.name} — полностью перезапусти браузер")
