from pathlib import Path
import os,subprocess as sp,sys
home=Path.home()
base=home/'.local/share/nivra/winter'
units=Path(os.getenv('XDG_CONFIG_HOME',home/'.config'))/'systemd/user'
icons=home/'.icons/NivraWinter'
unit='nivra-winter.service'
def ctl(*a):sp.run(['systemctl','--user',*a],check=True)
if '--off' in sys.argv:
 ctl('disable','--now',unit);sys.exit()
if not os.getenv('HYPRLAND_INSTANCE_SIGNATURE'):sys.exit('Запусти в Hyprland')
deps='gtk3 gtk-layer-shell python-gobject python-cairo python-pillow'.split()
missing=[p for p in deps if sp.call(['pacman','-Qq',p],stdout=sp.DEVNULL,stderr=sp.DEVNULL)]
if missing:sp.run(['sudo','pacman','-S','--needed',*missing],check=True)
if (units/unit).exists():ctl('stop',unit)
for p in (base,units,icons/'cursors'):p.mkdir(parents=True,exist_ok=True)
from art import make
for name in ['flakes.py','run.py']:
 (base/name).write_bytes(Path(__file__).with_name(name).read_bytes())
for k,names in [('arrow','left_ptr default arrow top_left_arrow'),('hand','pointer hand1 hand2 pointing_hand'),('text','text xterm ibeam')]:
 cursor=make(k)
 for n in names.split():(icons/'cursors'/n).write_bytes(cursor)
(icons/'index.theme').write_text('[Icon Theme]\nName=NivraWinter\nInherits=Adwaita\n')
link=home/'.local/share/icons/NivraWinter'
link.parent.mkdir(parents=True,exist_ok=True)
if not link.exists() and not link.is_symlink():link.symlink_to(icons)
(units/unit).write_text("""[Unit]
Description=Nivra Fireside snow and cursors
PartOf=graphical-session.target
After=nivra-panel.service
[Service]
ExecStart=/usr/bin/python %h/.local/share/nivra/winter/run.py
Restart=on-failure
RestartSec=4
[Install]
WantedBy=nivra-panel.service
""")
ctl('import-environment',*[k for k in ('WAYLAND_DISPLAY','HYPRLAND_INSTANCE_SIGNATURE','XCURSOR_THEME','XCURSOR_SIZE','HYPRCURSOR_THEME','HYPRCURSOR_SIZE','XDG_CONFIG_HOME','XDG_DATA_HOME') if k in os.environ])
ctl('daemon-reload');ctl('enable','--now',unit)
import time
time.sleep(1)
ctl('is-active',unit)
print('Nivra Winter · включается с Fireside')
