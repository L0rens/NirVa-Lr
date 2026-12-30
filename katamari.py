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
def dialog(title,msg,classic):
 d=p.Surface((414,158),p.SRCALPHA)
 ink=p.Color('#292330')
 paper=p.Color('#fffdfa').lerp(accent,.06)
 rim=bg.lerp(accent,.48)
 rect(d,(0,0,0,90),(4,5,410,153),0,6)
 rect(d,rim,(0,0,410,153),0,5)
 for y in range(2,29):
  line(d,bg.lerp(accent,.28*(1-y/29)),(3,y),(406,y))
 rect(d,paper,(5,29,400,119))
 rect(d,paper.lerp(rim,.15),(5,106,400,42))
 text(d,'Nivra  —  '+title,10,5,14,fg,True)
 rect(d,'#be3d3a',(360,2,43,21),0,3)
 text(d,'×',374,0,17,'white',True)
 circle(d,'#bd3636',(39,67),18)
 for z in (-1,1):line(d,'white',(32,67-z*7),(46,67+z*7),4)
 text(d,msg,72,45,15,ink,True)
 text(d,'KATAMARI.exe  •  Exception 0xC0000005',72,70,14,ink)
 rect(d,paper,(300,114,91,26),0,3)
 rect(d,rim,(300,114,91,26),2,3)
 text(d,'OK',335,118,14,ink)
 if classic:
  rect(d,'#cacaca',(0,0,410,153),3)
  rect(d,'#33225c',(3,3,404,24))
  text(d,title,9,5,14,'white',True)
  rect(d,'#cacaca',(381,5,22,19))
  text(d,'×',385,3,16,ink,True)
  line(d,'white',(301,115),(389,115),2)
 return d
def setup(name):
 global theme,bg,fg,accent,panel,edge,muted,tiles,fx,pcm
 theme=name
 b,f,a,hz=themes[name]
 bg,fg,accent=[p.Color('#'+i) for i in (b,f,a)]
 panel=bg.lerp(fg,.055);edge=bg.lerp(accent,.63);muted=bg.lerp(fg,.72)
 tiles=[]
 for j in range(8):
  d=dialog(['Audio','System','Kernel','Memory'][j%4],['Audio buffer overflow','Signal lost','Stack overflow','Out of memory'][j%4],j>=4)
  pixels=bytearray(p.image.tobytes(d.premul_alpha(),'BGRA'))
  tiles.append(cairo.ImageSurface.create_for_data(pixels,cairo.FORMAT_ARGB32,414,158))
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
# Musical time interpolated between detected attacks. Each phrase owns
# its trails, so old windows remain pinned until the next cut.
beats=[a for a,k,extra,v in events if not extra]
# Half-width in tiles, with gaps for sockets, nasal cavity and teeth.
skull=[]
for row,r in enumerate([2,3,4,5,5,6,6,6,6,6,6,6,6,6,6,6,6,6,5,5,6,6,5,4,3,3,3,3,4,4,4,4,3,3,2]):
 for col in range(-r,r+1):
  a=abs(col)
  if ((a-3)/2.36)**2+((row-14+.45*(a-3))/4.3)**2<1:continue
  if (17<=row<=21 and not a) or (20<=row<=22 and a==1):continue
  if row==28 or (25<=row<=30 and a%2):continue
  skull.append((col,row))
def death_mask(c,stamp,b,pulse,variant):
 # Fly in along paired paths, bite on the attacks, fragment outwards.
 power=min(1,b,8-b)
 c.set_source_rgba(.035,.015,.045,.84*power);c.paint()
 for side in (-1,1):
  for slope in (-1,1):
   for j in range(int(power*12)):
    stamp(640+side*(600-26*j),360+slope*(275-18*j),j,.32)
 zoom=1+.036*pulse
 for col,row in skull:
  delay=((row*13+abs(col)*7)%19)/24
  scatter=min(1,max(0,1.08+delay-b,b-6.1-delay))**2
  x,y=col*46,(row-17)*17
  if row>28:y+=18*pulse
  side=1 if col>0 or (not col and row%2) else -1
  if variant==0:x+=side*scatter*1050
  elif variant==1:y+=(-1 if row%2 else 1)*scatter*840
  else:
   x+=scatter*(x*4+side*310)
   y+=scatter*(y*4+150*sin(col))
  stamp(640+x*zoom,350+y*zoom,row+abs(col),.117*zoom)
 if 1.7<b<6.4:
  for side in (-1,1):
   c.set_source_rgba(1,.14,.12,.58+.42*pulse)
   c.set_line_width(7+5*pulse)
   for sign in (-1,1):
    x=640+side*138*zoom
    y=350-51*zoom
    d=17+10*pulse
    c.move_to(x-d,y-sign*d);c.line_to(x+d,y+sign*d);c.stroke()

def paint(c,width,height,t,monitor):
 c.set_operator(cairo.OPERATOR_CLEAR);c.paint();c.set_operator(cairo.OPERATOR_OVER)
 i=bisect_right(beats,t)-1
 if i<0:return
 span=beats[i+1]-beats[i] if i+1<len(beats) else step/100
 beat=i+min(1,(t-beats[i])/span)
 c.scale(width/1280,height/720)
 def stamp(x,y,kind,size=1,angle=0):
  c.save()
  c.translate(round(1280-x if monitor%2 else x),round(y))
  if angle:c.rotate(angle)
  c.scale(size,size)
  c.set_source_surface(tiles[kind%4+era],-207,-79)
  if not angle:c.get_source().set_filter(cairo.FILTER_FAST)
  c.rectangle(-207,-79,414,158);c.fill();c.restore()
 era=4 if (i//64)%2 else 0
 hit=bisect_right(times,t)-1
 age=t-times[hit]
 pulse=exp(-19*age)*(.35+.65*events[hit][3])
 section=i//8
 mode=(0,1,2,3,4,1,5,2,6,3,1,7,2,5,4,7)[(section+3*(section//16))%16]
 b=beat%8
 if section in (8,24,44,51):
  death_mask(c,stamp,b,pulse,1 if section==44 else section%3)
  return
 if 87.6<t<96 or i<4:
  stamp(640,360,i,1+.07*pulse)
  return
 if i<8:b=beat-4
 if mode==0:
  for m,(x,y) in enumerate([(610,320),(874,200),(85,70),(210,440)]):
   for j in range(min(16,int((b-m)*3.25)+1) if b>=m else 0):
    stamp(x+j*19,y+j*18,m)
 elif mode in (1,2,3,4):
  # Stagger the entrances, then cut to a new pair every four beats.
  u=b%4
  for m in range(3):
   if u<m:continue
   for j in range(min(31,1+int((u-m)*11))):
    v=j/30
    if mode==1:x,y=130+700*v+225*m,85+515*v-110*m
    elif mode==2:x,y=130+1010*v,355+210*sin(tau*v+m*pi*.66)
    elif mode==3:x,y=180+420*m+105*sin(pi*v),90+540*v
    else:x,y=635+430*cos(pi*v+m*2.1),360+245*sin(pi*v+m*2.1)
    if int(b//4):x=1280-x
    if mode==3 and m==1:y=720-y
    stamp(x,y,m+i//4,.64 if mode==3 else .72)
 elif mode==5:
  for j in range(14):
   u=(b*1.6+j)%14/14
   stamp(640+(j%5-2)*310*u,360+((j*7)%9-4)*105*u,j,.22+1.55*u*u,.12*sin(j+b))
 elif mode==6:
  for j in range(int(b%4*10)+1):
   stamp(170+j*24,145+390*abs(sin(j*.115)),j//10,.81)
  for j in range(5):
   stamp(170+((hit-j)*281)%950,100+((hit-j)*137)%520,hit-j,.79)
 else:
  for m in range(2):
   for j in range(24):
    v=(j+int(b*12))%48
    stamp(100+v*23,360+(1-2*m)*225*sin(v*pi/24),m,.63)
 if events[hit][2] and age<.12 or i%8==7 and age<.22:
  stamp(640,360,hit,.87+.14*pulse)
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
