import os,sys,signal,time,subprocess as sp,tomllib,json,threading
from pathlib import Path
import gi,cairo
gi.require_version('Gtk','3.0')
gi.require_version('GtkLayerShell','0.1')
from gi.repository import Gtk,Gdk,GLib,GtkLayerShell as L
from flakes import ambient
home=Path.home()
data=Path(os.getenv('XDG_DATA_HOME',home/'.local/share'))/'nivra'
config=Path(os.getenv('XDG_CONFIG_HOME',home/'.config'))
def preset():
 try:s=(data/'preset').read_text().strip().lower()
 except OSError:s=''
 if s in ('','config'):
  try:s=tomllib.loads((config/'hypr/nivra.toml').read_text()).get('theme','').lower()
  except (OSError,ValueError):return ''
 return s
def enabled():
 try:settings=json.loads((config/'hypr/nivra-desktop.json').read_text())
 except (OSError,ValueError):return True
 return isinstance(settings,dict) and settings.get('ambient',True) and settings.get('motion',1)!=0
def cmd(*args):
 try:return sp.run(args,text=True,capture_output=True,timeout=3).stdout.strip()
 except (OSError,sp.TimeoutExpired):return ''
def get(key):return cmd('gsettings','get','org.gnome.desktop.interface',key).strip("'")
def setcursor(name):
 result=cmd('hyprctl','setcursor',name,size)
 if result!='ok':print('hyprctl:',result,flush=True)
 if gtk:cmd('gsettings','set','org.gnome.desktop.interface','cursor-theme',name)
def paint(win,c,i):
 c.set_operator(cairo.OPERATOR_CLEAR);c.paint();c.set_operator(cairo.OPERATOR_OVER)
 ambient(c,win.get_allocated_width(),win.get_allocated_height(),time.monotonic()-start,i,active)
 return True
def rebuild(*args):
 for w in windows:w.destroy()
 windows.clear()
 if not active or paused:return
 for i in range(display.get_n_monitors()):
  w=Gtk.Window();windows.append(w)
  w.set_app_paintable(True);w.set_visual(w.get_screen().get_rgba_visual())
  L.init_for_window(w);L.set_namespace(w,'nivra-snow')
  L.set_monitor(w,display.get_monitor(i));L.set_layer(w,L.Layer.BOTTOM)
  L.set_keyboard_mode(w,L.KeyboardMode.NONE);L.set_exclusive_zone(w,-1)
  for edge in (L.Edge.LEFT,L.Edge.RIGHT,L.Edge.TOP,L.Edge.BOTTOM):L.set_anchor(w,edge,True)
  w.connect('draw',paint,i)
  w.connect('realize',lambda win:win.input_shape_combine_region(cairo.Region()))
  w.show_all()
def fullscreen(raw):
 try:
  info=json.loads(raw)
  if not isinstance(info,dict):return False
  state=info.get('fullscreen',0)
  return state is True or state in (2,3)
 except (TypeError,ValueError):return False

def probe():
 state=fullscreen(cmd('hyprctl','-j','activewindow'))
 GLib.idle_add(finish_probe,state)

def finish_probe(state):
 global probing,paused
 probing=False
 if active and paused!=state:
  paused=state
  rebuild()
  update_timer()
 return False

def update_timer():
 global timer
 if active and not paused:
  if not timer:timer=GLib.timeout_add(40,tick)
 elif timer:
  GLib.source_remove(timer)
  timer=0

def sync():
 global active,gtk,old,size,probing,paused,winter
 theme=preset()
 if winter!=(theme=='fireside'):
  winter=theme=='fireside'
  if winter:
   gtk=get('cursor-theme')
   old=os.getenv('HYPRCURSOR_THEME') or os.getenv('XCURSOR_THEME') or gtk or 'Adwaita'
   size=os.getenv('HYPRCURSOR_SIZE') or os.getenv('XCURSOR_SIZE') or get('cursor-size') or '24'
   setcursor('NivraWinter')
  else:restore()
 new=theme if theme in ('fireside','sakura','momiji','sumire','momo','asa') and enabled() else ''
 if new!=active:
  rebuild_needed=bool(new)!=bool(active)
  active=new
  if rebuild_needed:
   rebuild()
   update_timer()
 if active and not probing and os.getenv('HYPRLAND_INSTANCE_SIGNATURE'):
  probing=True
  threading.Thread(target=probe,daemon=True).start()
 return True
def restore():
 setcursor(old)
 if gtk and gtk!=old:cmd('gsettings','set','org.gnome.desktop.interface','cursor-theme',gtk)
def tick():
 for w in windows:w.queue_draw()
 return True
paused=False;probing=False;timer=0
windows=[];winter=False;active='';start=time.monotonic()
display=Gdk.Display.get_default()
if not L.is_supported():sys.exit('Требуется Wayland с layer-shell')
for event in ('monitor-added','monitor-removed'):display.connect(event,rebuild)
GLib.unix_signal_add(GLib.PRIORITY_DEFAULT,signal.SIGTERM,Gtk.main_quit)
GLib.timeout_add_seconds(1,sync)
try:sync();Gtk.main()
finally:
 if winter:restore()
