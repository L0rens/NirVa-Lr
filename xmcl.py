#!/usr/bin/env python3
"""Build standalone XMCL Keystone archives from local Nivra wallpapers."""
import argparse
import base64
import configparser
import shutil
import re
import subprocess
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

pal = configparser.ConfigParser()
pal.read(repo / "spicetify/Nivra/color.ini")
template = (repo / "xmcl/launcher.css").read_text()
names = ("Asa", "Sakura", "Momiji", "Sumire", "Momo", "Fireside")
cli = argparse.ArgumentParser()
cli.add_argument("theme", nargs="?", choices=names)
cli.add_argument("--restore", action="store_true")
cli.add_argument("--native", action="store_true")
cli.add_argument("--launch", action="store_true")
args = cli.parse_args()
active = args.theme or subprocess.check_output([repo / "profile/theme-name"], text=True).strip()
data_home = walls.parent.parent
shortcut = data_home / "applications/nirva-launcher.desktop"
icon = data_home / "icons/nirva-launcher.png"
targets = [p / "themes" for p in roots if p.is_dir()]
if not targets:
    raise SystemExit("Сначала запусти XMCL и полностью закрой его.")
if len(targets) > 1:
    targets = [targets[0] if shutil.which("xmcl") else targets[1]]
root = targets[0].parent
backup = root / "nirva-before"
files = ("theme.json", "theme.css")


def write(path, content):
    path.parent.mkdir(parents=True, exist_ok=True)
    with NamedTemporaryFile(dir=path.parent, delete=False) as tmp:
        tmp.write(content)
    Path(tmp.name).replace(path)


# Use the installed desktop ID so XDG menus resolve our user override first.
apps = shortcut.parent
dirs = [data_home, home / ".local/share/flatpak/exports/share", Path("/var/lib/flatpak/exports/share")]
dirs.extend(Path(d) for d in (os.getenv("XDG_DATA_DIRS") or "/usr/local/share:/usr/share").split(":") if d)
overrides = backup / "desktop"
marker = "X-Nirva-Managed=true"


def entries():
    seen = set()
    for base in dirs:
        for path in (base / "applications").glob("*.desktop"):
            if path.name in seen or path.name == shortcut.name:
                continue
            seen.add(path.name)
            original = overrides / path.name
            try:
                raw = (original if original.exists() else path).read_text()
            except (OSError, UnicodeError):
                continue
            if marker in raw:
                continue
            main = raw.partition("[Desktop Entry]")[2].split("\n[", 1)[0]
            cmd = re.search(r"^Exec=(.+)", main, re.M)
            if not cmd:
                continue
            flat = "app.xmcl.voxelum" in cmd[1] or path.stem == "app.xmcl.voxelum"
            native = re.search(r'(?i)(?:^|[/ "\t])xmcl(?:[-._][\w.-]*)?(?:$|[ "\t])', cmd[1])
            named = re.search(r"(?im)^Name=(?:X Minecraft Launcher|XMCL)(?:$|\s)", main)
            match = flat if root == roots[1] else not flat and (native or named or path.stem.lower() == "xmcl")
            if match:
                yield path.name, raw


def install_menu():
    overrides.mkdir(exist_ok=True)
    found = False
    for name, raw in entries():
        dest = apps / name
        if not (overrides / name).exists():
            write(overrides / name, raw.encode())
            if dest.exists():
                (overrides / (name + ".local")).touch()
        head, sep, rest = raw.partition("[Desktop Entry]")
        main, delim, actions = rest.partition("\n[")
        main = re.sub(r"^(Name|Icon|X-GNOME-FullName)(\[.*?\])?=.*$", "", main, flags=re.M)
        if args.native:
            # Preserve the upstream URL handler for OAuth and modpack links.
            original = rest.partition("\n[")[0]
            original = re.sub(r"^NoDisplay=.*$", "", original, flags=re.M)
            write(dest, (head + sep + f"\n{marker}\nNoDisplay=true\n" +
                         original.lstrip() + delim + actions).encode())
            continue
        write(dest, (head + sep + f"\n{marker}\nName=Nirva Launcher\nIcon={icon}\n" +
                     main.lstrip() + delim + actions).encode())
        found = True
        print("Меню →", dest)
    if found and shortcut.exists() and "Name=Nirva Launcher" in shortcut.read_text():
        shortcut.unlink()
    return found


def refresh_menu():
    if shutil.which("update-desktop-database"):
        subprocess.run(["update-desktop-database", str(apps)], check=False)
    nivra = home / ".local/bin/nivra"
    if nivra.is_file() and os.access(nivra, os.X_OK):
        subprocess.run([nivra, "reload"], check=False)


def disable_telemetry():
    path = root / "setting.json"
    settings = json.loads(path.read_text()) if path.exists() else {}
    if not isinstance(settings, dict):
        raise SystemExit("Некорректный setting.json, изменения отменены")
    settings["disableTelemetry"] = True
    settings["agentControlEnabled"] = False
    write(path, json.dumps(settings, ensure_ascii=False, indent=2).encode())
    if json.loads(path.read_text()).get("disableTelemetry") is not True:
        raise SystemExit("Не удалось отключить телеметрию XMCL")
    print("XMCL · disableTelemetry=true")


if args.restore:
    if not (backup / "ready").exists():
        raise SystemExit("Нет резервной копии")
    for item in files:
        if (backup / item).exists():
            write(root / item, (backup / item).read_bytes())
        else:
            (root / item).unlink(missing_ok=True)
    for saved in overrides.glob("*.desktop"):
        dest = apps / saved.name
        if dest.exists() and marker in dest.read_text():
            if saved.with_suffix(".desktop.local").exists():
                write(dest, saved.read_bytes())
            else:
                dest.unlink()
    if shortcut.exists() and "Name=Nirva Launcher" in shortcut.read_text():
        shortcut.unlink()
    refresh_menu()
    print("Оформление XMCL восстановлено")
    raise SystemExit

disable_telemetry()
missing = [n for n in names if not (walls / f"{n}-4k.png").is_file()]
if missing:
    raise SystemExit("Нет обоев " + ", ".join(missing) + ". Выполни ./walls.sh && ./xmcl.py")

for folder in targets:
    folder.mkdir(parents=True, exist_ok=True)
    for name in names:
        p = pal[name]
        dark = name in ("Sumire", "Momo", "Fireside")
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
        mark = (repo / f"assets/marks/{name}.png").read_bytes()
        css = css.replace("@mark@", base64.b64encode(mark).decode())
        for key in ("main", "main-elevated", "button", "ink"):
            css = css.replace(f"@{key}@", "#" + p[key])
        with NamedTemporaryFile(dir=folder, delete=False) as tmp:
            with ZipFile(tmp, "w") as archive:
                archive.writestr("theme.json", json.dumps(data))
                archive.writestr("theme.css", css)
                archive.write(walls / f"{name}-4k.png", "assets/" + asset)
        Path(tmp.name).replace(folder / f"Nirva {name}.xtheme")
    print("6 тем Nirva Launcher →", folder)

backup.mkdir(exist_ok=True)
if not (backup / "ready").exists():
    for item in files:
        if (root / item).is_file():
            shutil.copy2(root / item, backup / item)
    (backup / "ready").touch()

with ZipFile(targets[0] / f"Nirva {active}.xtheme") as archive:
    image = f"nirva-{active}.png"
    write(root / "theme-media" / image, archive.read("assets/" + image))
    for item in ("theme.css", "theme.json"):
        write(root / item, archive.read(item))

command = "flatpak run app.xmcl.voxelum" if root == roots[1] else "xmcl"
write(icon, (repo / f"assets/marks/{active}.png").read_bytes())
argv = command.split()
desktop_cmd = command
if args.native:
    electron = shutil.which("electron")
    if not electron:
        raise SystemExit("Установи electron через pacman")
    native = data_home / "nivra/native"
    for src in (repo / "native").iterdir():
        if src.is_file():
            write(native / src.name, src.read_bytes())
    for name in names:
        write(native / f"{name}.png", (walls / f"{name}-4k.png").read_bytes())
    write(native / "icon.png", icon.read_bytes())
    write(native / "config.json", json.dumps(dict(root=str(root),command=argv,theme=active)).encode())
    argv = [electron, "--class=nirva-launcher", str(native)]
    desktop_cmd = f'"{electron}" --class=nirva-launcher "{native}"'
if not install_menu():
    write(shortcut, f"""[Desktop Entry]
Type=Application
Name=Nirva Launcher
Comment=Minecraft · XMCL
Exec={desktop_cmd}
{"StartupWMClass=nirva-launcher" if args.native else ""}
Icon={icon}
Terminal=false
Categories=Game;
Keywords=XMCL;Minecraft;Nirva;
""".encode())
refresh_menu()
print(f"Nirva Launcher · {active} — оформление применится при запуске")
if args.launch:
    subprocess.Popen(argv, start_new_session=True,
                     stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
