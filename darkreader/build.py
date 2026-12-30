"""Generate theme-only Dark Reader imports. Never export site lists."""
import configparser
import json
from pathlib import Path

here = Path(__file__).resolve().parent
palette = configparser.ConfigParser()
palette.read(here.parent / "spicetify/Nivra/color.ini")
# Companion palette if Dark Reader automation switches modes.
partners = {"Fireside": "Momiji", "Momo": "Sakura", "Sumire": "Asa"}
partners.update({v: k for k, v in partners.items()})
text = dict(Fireside="fff0db", Momiji="332925", Momo="ffede4",
            Sakura="422a40", Sumire="f7ebff", Asa="352e40")
for name, colors in palette.items():
    if name == "DEFAULT":
        continue
    dark = name in ("Fireside", "Momo", "Sumire")
    theme = dict(mode=int(dark), engine="dynamicTheme", brightness=100,
                 contrast=100, grayscale=0, sepia=0, useFont=False,
                 fontFamily="sans-serif", textStroke=0, styleSystemControls=True,
                 immediateModify=False, scrollbarColor="#"+colors["button"],
                 selectionColor="#"+colors["button"],
                 stylesheet="")
    for mode in ("light", "dark"):
        key = name if (mode == "dark") == dark else partners[name]
        theme[mode+"ColorScheme"] = "Default"
        theme[mode+"SchemeBackgroundColor"] = "#"+palette[key]["main"]
        theme[mode+"SchemeTextColor"] = "#"+text[key]
    settings = dict(theme=theme, changeBrowserTheme=False)
    (here / (name+".json")).write_text(json.dumps(settings, indent=2)+"\n")
