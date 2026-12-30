# SPDX-License-Identifier: MIT
# Nivra / KATAMARI. No network, persistence, real dialogs or desktop capture.
import os,sys,io,tomllib
from pathlib import Path
from math import sin,cos,pi,exp,tau
from array import array
import pygame as p
from pygame.draw import rect,line,circle,polygon
import subprocess,shutil
home=Path.home()
def locate():
 if len(sys.argv)>1:return Path(sys.argv[1]).expanduser()
 for folder in ('Downloads','Загрузки','Music','Музыка','Desktop','Рабочий стол',''):
  root=home/folder
  if root.is_dir():
   for f in (root.rglob('*') if folder else root.iterdir()):
    if 'katamari' in f.stem.lower() and f.suffix.lower() in ('.mp3','.ogg','.wav','.flac','.m4a','.opus') and f.is_file():return f
 return Path(input('Перетащи файл KATAMARI в терминал и нажми Enter → ').strip().strip(chr(39)+chr(34)).replace(chr(92)+' ',' ')).expanduser()
track=locate()
if not track.is_file():sys.exit('Файл не найден. Укажи путь к треку после katamari.py')
if not shutil.which('ffmpeg'):sys.exit('Нужен ffmpeg. Установка: sudo pacman -S --needed ffmpeg')
print('Nivra ·',track.name)
def decode(*args):
 return subprocess.check_output(['ffmpeg','-nostdin','-v','error','-i',str(track.resolve()),'-map','0:a:0','-t','165',*args,'pipe:1'])
# Decode once to a seekable WAV in memory. Sample stereo at 10 ms intervals.
raw=decode('-ar','44100','-ac','2','-f','s16le')
if len(raw)<176400:sys.exit('Слишком короткий файл')
import wave
audio=io.BytesIO()
with wave.open(audio,'wb') as w:
 w.setparams((2,2,44100,0,'NONE',''))
 w.writeframes(raw)
audio.seek(0)
samples=memoryview(raw).cast('h')
levels=[]
prev=0
for j in range(0,len(samples)-881,882):
 block=samples[j:j+882:8]
 volume=sum(map(abs,block))/len(block)
 high=sum(abs(a-b) for a,b in zip(block,block[1:]))/len(block)
 levels.append((volume,high,max(0,volume+high-prev)))
 prev=volume+high
scale=[max(1,sorted(col)[int(.98*len(col))]) for col in zip(*levels)]
data=bytes(min(255,int(240*v/scale[k])) for row in levels for k,v in enumerate(row))
del raw,samples,block

# Arch's GTK bindings are installed system-wide by Nivra Winter.
sys.path.append(f'/usr/lib/python{sys.version_info.major}.{sys.version_info.minor}/site-packages')
import cairo
from bisect import bisect_right
p.mixer.init(44100,-16,2,512)
p.font.init()
fonts={}
def text(dst,msg,x,y,n,color,bold=False):
 key=n,bold
 if key not in fonts:fonts[key]=p.font.SysFont('Inter,DejaVu Sans,Arial',n,bold)
 dst.blit(fonts[key].render(msg,True,color),(x,y))
themes={'Fireside':('261d22','fff0db','ffc787',285),'Sumire':('241933','f6e5ff','daa6ff',164),'Sakura':('fff4f8','56233a','a33164',390),'Momo':('312426','ffeedd','ffb397',312),'Asa':('efeaf1','412f50','765887',354),'Momiji':('f5ebd9','512619','ad3f25',218)}
home=Path.home()
def preset():
 try:name=(home/'.local/share/nivra/preset').read_text().strip().title()
 except OSError:name=''
 if name in ('','Config'):
  try:name=tomllib.loads((home/'.config/hypr/nivra.toml').read_text())['theme'].title()
  except (OSError,ValueError,KeyError):pass
 return name if name in themes else 'Fireside'
def sound(freq):
 # Downward electronic error transient, stereo PCM
 a=array('h')
 for i in range(5733):
  u=i/44100
  q=tau*freq*(u-2.7*u*u)
  v=int(3100*min(1,u*600)*exp(-32*u)*(sin(q)+.37*sin(2.07*q)+.24*sin(4*q)))
  a.extend([v,v])
 return a.tobytes()
def dialog(title,msg):
 d=p.Surface((308,142),p.SRCALPHA)
 rect(d,(0,0,0,52),(4,6,304,136),0,13)
 rect(d,panel,(0,0,304,136),0,12)
 rect(d,edge,(0,0,304,136),2,12)
 line(d,edge,(1,35),(302,35))
 text(d,'✦  Nivra   /   '+title,14,8,14,accent,True)
 text(d,'×',276,3,21,fg)
 polygon(d,accent,[(21,85),(39,52),(57,85)])
 text(d,'!',35,60,19,bg,True)
 text(d,msg,70,53,16,fg,True)
 text(d,'KATAMARI.exe    •    0x00FF',70,77,12,muted)
 rect(d,accent,(199,100,90,25),0,7)
 text(d,'RETRY',220,104,12,bg,True)
 return d
def setup(name):
 global theme,bg,fg,accent,panel,edge,muted,tiles,fx,pcm
 theme=name
 b,f,a,hz=themes[name]
 bg,fg,accent=[p.Color('#'+i) for i in (b,f,a)]
 panel=bg.lerp(fg,.055);edge=bg.lerp(accent,.63);muted=bg.lerp(fg,.72)
 tiles=[]
 for d in [dialog('Audio','Buffer overflow'),dialog('System','Signal lost'),dialog('Kernel','Stack overflow'),dialog('Memory','Out of memory')]:
  pixels=bytearray(p.image.tobytes(d.premul_alpha(),'BGRA'))
  tiles.append(cairo.ImageSurface.create_for_data(pixels,cairo.FORMAT_ARGB32,308,142))
 pcm=sound(hz);fx=p.mixer.Sound(buffer=pcm)

# Estimate the phase of the 170 BPM grid from attacks, then snap individual
# beats to nearby transients. Extra events follow strong off-grid hits.
flux=data[2::3]
step=6000/170
phase=max(range(round(step)),key=lambda j:sum(flux[round(j+k*step)] for k in range(int((len(flux)-j-1)/step))))
events=[]
for k in range(int((len(flux)-phase-1)/step)):
 center=round(phase+k*step)
 i=max(range(max(0,center-5),min(len(flux),center+6)),key=lambda j:flux[j]-abs(j-center)*9)
 events.append((i/100,k,False,flux[i]/255))
 end=min(len(flux),center+24)
 if end>center+12:
  j=max(range(center+12,end),key=flux.__getitem__)
  if flux[j]>165 and j-i>=11:events.append((j/100,k,True,flux[j]/255))
times=[e[0] for e in events]
setup(preset())
p.mixer.music.load(audio,'wav')
p.mixer.music.set_volume(.7)
t=0
def paint(c,width,height,t,monitor):
 c.set_operator(cairo.OPERATOR_CLEAR);c.paint();c.set_operator(cairo.OPERATOR_OVER)
 c.scale(width/1280,height/720)
 if monitor%2:c.translate(1280,0);c.scale(-1,1)
 def stamp(x,y,size,alpha,kind):
  c.save();c.translate(x,y)
  c.scale(-size if monitor%2 else size,size)
  c.set_source_surface(tiles[kind%4],-154,-71)
  c.paint_with_alpha(alpha);c.restore()
 for idx in range(bisect_right(times,t-1.1),bisect_right(times,t)):
  start,k,extra,intensity=events[idx]
  age=t-start
  quiet=87.6<start<96
  mode=(k//8+monitor)%6
  storm=not quiet and k>=8 and (k%16>=12 or 57.9<start<62)
  if storm:mode=6
  side=1 if k%2 else -1
  life=.32 if extra else (.78 if quiet else .62+.34*intensity)
  if age>=life:continue
  n=1 if quiet or k<4 else (4 if extra else 12+int(10*intensity))
  fade=min(1,(life-age)/.19)
  for j in range(n):
   dt=age-j*.011
   if dt<0:break
   u=j/max(1,n-1)
   q=(k%4)/3
   if quiet or k<4:x,y=640,360
   elif mode==6:
    x=158+((k%4)*187)+295*u
    y=128+430*u if (k//4)%2==0 else 590-430*u
   elif mode==0:x,y=640+side*(490-800*u),130+460*u
   elif mode==1:x,y=160+960*u,360+side*185*sin(tau*u+q*pi)
   elif mode==2:x,y=640+side*(520-465*u),135+450*q
   elif mode==3:x,y=210+860*q,360+side*(280-530*u)
   elif mode==4:x,y=640+side*(470-470*u),360+(1 if k%4<2 else -1)*(250-250*u)
   else:x,y=170+940*u,150+410*abs(2*u-1)
   if extra:x,y=1280-x,720-y
   boost=1+.32*exp(-dt*21)
   size=(.76+.17*u)*boost*(.73 if extra else 1)
   if n==1:size=boost
   if not storm:
    x+=side*dt*42
    y+=dt*dt*86
   stamp(x,y,size,fade*(.9+.1*u),k+int(extra))
   if j==n-1 and intensity>.68 and dt<.13:
    for band in (-34,12,39):
     c.save()
     c.rectangle(x-165,y+band,330,7)
     c.clip()
     stamp(x+side*19,y,size,fade,k+int(extra))
     c.restore()
 if t<3:
  c.set_source_rgba(0,0,0,.8);c.rectangle(443,655,394,36);c.fill()
  c.set_source_rgb(1,.95,.88);c.set_font_size(15);c.move_to(465,679)
  c.show_text('ESC   exit      SPACE   pause      M   FX      T   theme')

import gi,signal
gi.require_version('Gtk','3.0')
gi.require_version('Gdk','3.0')
gi.require_version('GtkLayerShell','0.1')
from gi.repository import Gtk,Gdk,GLib,GtkLayerShell as L
if not L.is_supported():sys.exit('Нужен Hyprland с Wayland')
paused=False
effects=True
last=-1
def key(w,e):
 global paused,effects
 if e.keyval==Gdk.KEY_Escape:Gtk.main_quit()
 elif e.keyval==Gdk.KEY_space:
  paused=not paused
  if paused:p.mixer.music.pause();fx.stop()
  else:p.mixer.music.unpause()
 elif e.hardware_keycode==58:effects=not effects
 elif e.hardware_keycode==28:setup(list(themes)[(list(themes).index(theme)+1)%6])
 return True
def tick():
 global t,last
 if paused:return True
 if not p.mixer.music.get_busy():Gtk.main_quit();return False
 t=max(0,p.mixer.music.get_pos()/1000)
 now=bisect_right(times,t)-1
 if now>last:
  last=now
  if effects and t-times[now]<.1:fx.play()
 for w in windows:w.queue_draw()
 return True
def draw(w,c,i):
 paint(c,w.get_allocated_width(),w.get_allocated_height(),t,i)
 return True
windows=[]
display=Gdk.Display.get_default()
for i in range(display.get_n_monitors()):
 w=Gtk.Window()
 windows.append(w)
 w.set_app_paintable(True)
 w.set_visual(w.get_screen().get_rgba_visual())
 L.init_for_window(w)
 L.set_namespace(w,'nivra-katamari')
 L.set_monitor(w,display.get_monitor(i))
 L.set_layer(w,L.Layer.OVERLAY)
 L.set_keyboard_mode(w,L.KeyboardMode.EXCLUSIVE if i==0 else L.KeyboardMode.NONE)
 L.set_exclusive_zone(w,-1)
 for edge in (L.Edge.LEFT,L.Edge.RIGHT,L.Edge.TOP,L.Edge.BOTTOM):L.set_anchor(w,edge,True)
 w.connect('realize',lambda win:win.input_shape_combine_region(cairo.Region()))
 w.connect('draw',draw,i)
 w.connect('key-press-event',key)
 w.connect('destroy',lambda *_:Gtk.main_quit())
 w.show_all()
for sig in (signal.SIGINT,signal.SIGTERM):GLib.unix_signal_add(GLib.PRIORITY_DEFAULT,sig,Gtk.main_quit)
GLib.timeout_add(16,tick)
print('Esc — выход, пробел — пауза, M — звук эффектов, T — тема')
try:
 p.mixer.music.play()
 Gtk.main()
finally:p.quit()
