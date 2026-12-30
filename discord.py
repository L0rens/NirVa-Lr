#!/usr/bin/env python3
"""Install standalone local themes without touching Vencord settings."""
import configparser
import os
from pathlib import Path

repo = Path(__file__).resolve().parent
home = Path.home()
roots = [home / ".var/app/dev.vencord.Vesktop/config", Path(os.getenv("XDG_CONFIG_HOME") or home / ".config")]
paths = [root / name for root in roots for name in ("vesktop", "Vesktop")]
base = next((p for p in paths if (p / "settings").is_dir() or (p / "themes").is_dir()), None)
if not base:
    raise SystemExit("Открой Vesktop → Vencord → Themes → Open Themes Folder и проверь путь.")
dest = base / "themes"
dest.mkdir(exist_ok=True)
pal = configparser.ConfigParser()
pal.read(repo / "spicetify/Nivra/color.ini")
template = (repo / "vesktop/theme.css").read_text()
for name in ("Asa", "Sumire", "Sakura", "Momiji", "Momo", "Fireside"):
    scheme = "dark" if name in ("Sumire", "Momo", "Fireside") else "light"
    css = template.replace("@NAME@", name).replace("@SCHEME@", scheme)
    for key, value in pal[name].items():
        css = css.replace(f"@{key}@", "#" + value)
    (dest / f"Nivra-{name}.theme.css").write_text(css)
    print("✓ Nivra", name)
print(dest)
