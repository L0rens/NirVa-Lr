"""Generate local CSS-only Millennium themes from Minimal Dark and Nivra."""
import configparser
import json
from pathlib import Path
import shutil
import sys

base, skins = map(Path, sys.argv[1:])
palette = configparser.ConfigParser()
palette.read("spicetify/Nivra/color.ini")
manifest = json.loads((base / "skin.json").read_text())
for option in list(manifest["Conditions"].values()):
    for variant in option["values"].values():
        variant.pop("TargetJs", None)
for key in ("github", "header_image", "splash_image"):
    manifest.pop(key, None)

for name in ("Asa", "Sumire", "Sakura", "Momo", "Momiji", "Fireside"):
    # Steam draws light labels and translucent black layers over these surfaces.
    accents = {"Momiji": "ffab89", "Sakura": "ffaacb"}
    accent = accents.get(name, palette[name]["button"])
    def tint(base, weight):
        return bytes(round(base + (c - base) * weight) for c in bytes.fromhex(accent)).hex()

    p = dict(button=accent, main=tint(12, .07), sidebar=tint(9, .05),
             highlight=tint(16, .21), text=tint(255, .28), subtext=tint(190, .26))
    p["main-elevated"] = tint(14, .12)
    if name == "Fireside":
        p = dict(palette[name], text="fff0db", subtext="dec0ab")
    if name == "Asa":
        p = dict(palette[name])
        p.update(sidebar=p["main"], subtext=p["text"], **{"main-elevated": "e8e1ed"})
    dest = skins / ("Nivra-" + name)
    marker = dest / ".nivra"
    if dest.exists() and not marker.exists():
        raise SystemExit(f"Папка уже занята: {dest}")
    dest.mkdir(parents=True, exist_ok=True)
    marker.touch()
    for src in base.rglob("*"):
        if src.suffix.lower() not in {".css", ".svg", ".png", ".webp", ".woff2", ".ttf", ".woff"}:
            continue
        target = dest / src.relative_to(base)
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(src, target)
    rgb = ", ".join(map(str, bytes.fromhex(p["button"])))
    colors = {
        "color": "button", "be_grey": "highlight", "black": "main-elevated",
        "blacker": "main", "blacker_alt": "sidebar", "blacker_alt1": "sidebar",
        "blacker_alt2": "sidebar", "greyblack": "highlight", "topgrey": "subtext",
        "topgrey1": "text", "less_white": "text", "installed_games": "button",
        "currency": "text", "progress_bar": "button",
    }
    with (dest / "elements/config.css").open("a") as css:
        css.write("\n:root {\n")
        for token, key in colors.items():
            css.write(f"  --minimal_dark_{token}: #{p[key]} !important;\n")
        css.write(f"  --minimal_dark_color_rgb: {rgb} !important;\n")
        css.write(f"  --minimal_dark_invisiblegrey: rgba({rgb}, .12);\n")
        css.write("  --minimal_dark_corner: 8px;\n}\n")
    with (dest / "libraryroot.custom.css").open("a") as css:
        css.write("\n" + Path("steam/library.css").read_text())
        if name == "Asa":
            css.write("\n" + Path("steam/asa.css").read_text())
    manifest.update(name="Nivra " + name, author="SaiyajinK / Nivra",
                    description=f"Minimal Dark 6.8.5 by SaiyajinK · Nivra {name}")
    (dest / "skin.json").write_text(json.dumps(manifest, indent=2))
