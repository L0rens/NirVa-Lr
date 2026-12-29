#!/usr/bin/env python3
"""Build standalone XMCL Keystone archives from local Nivra wallpapers."""
import configparser
import json
import os
from pathlib import Path
from tempfile import NamedTemporaryFile
from zipfile import ZipFile

repo = Path(__file__).resolve().parent
home = Path.home()
walls = Path(os.getenv("XDG_DATA_HOME") or home / ".local/share") / "nivra/wallpapers"
roots = [Path(os.getenv("XDG_CONFIG_HOME") or home / ".config") / "xmcl",
         home / ".var/app/app.xmcl.voxelum/config/xmcl"]
targets = [p / "themes" for p in roots if p.is_dir()]
if not targets:
    targets = [walls.parent / "xmcl"]
pal = configparser.ConfigParser()
pal.read(repo / "spicetify/Nivra/color.ini")
template = (repo / "xmcl/launcher.css").read_text()
names = ("Asa", "Sakura", "Momiji", "Sumire", "Momo")
missing = [n for n in names if not (walls / f"{n}-4k.png").is_file()]
if missing:
    raise SystemExit("Нет обоев " + ", ".join(missing) + ". Выполни ./walls.sh && ./xmcl.py")

for folder in targets:
    folder.mkdir(parents=True, exist_ok=True)
    for name in names:
        p = pal[name]
        dark = name in ("Sumire", "Momo")
        asset = f"nirva-{name}.png"
        media = dict(type="image", mimeType="image/png", url="http://launcher/theme-media/" + asset)
        colors = dict(AppBarColor=p["sidebar"]+"ed", SideBarColor=p["main"]+"e6",
                      PrimaryColor=p["button"], AccentColor=p["button-active"],
                      Background=p["main"]+"59", CardColor=p["main-elevated"]+"e6",
                      DialogColor=p["main"]+"fa", FontColor="f8efff" if dark else "322639",
                      BorderColor=p["button"]+"36")
        data = dict(ui="keystone", version=1, assets=dict(backgroundImage=media, backgroundImageDark=media),
                    colors={mode+k: "#"+v for mode in ("light","dark") for k,v in colors.items()},
                    settings=dict(dark=dark, backgroundType="image", backgroundImageFit="cover",
                                  backgroundColorOverlay=True, blur=0, blurSidebar=18, blurCard=16,
                                  blurAppBar=18, blurDialog=22, borderRadiusEnabled=True,
                                  customCssEnabled=True, fontSize=16))
        css = template.replace("@name@", name)
        for key in ("main", "main-elevated", "button", "ink"):
            css = css.replace(f"@{key}@", "#" + p[key])
        with NamedTemporaryFile(dir=folder, delete=False) as tmp:
            with ZipFile(tmp, "w") as archive:
                archive.writestr("theme.json", json.dumps(data))
                archive.writestr("theme.css", css)
                archive.write(walls / f"{name}-4k.png", "assets/" + asset)
        Path(tmp.name).replace(folder / f"Nirva {name}.xtheme")
    print("5 тем Nirva Launcher →", folder)
