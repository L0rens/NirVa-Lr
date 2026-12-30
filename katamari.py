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

p.mixer.pre_init(44100,-16,2,512)
p.init()
W,H=1280,720
screen=p.display.set_mode((W,H),p.SCALED|p.RESIZABLE)
p.display.set_caption('Nivra   /   KATAMARI    •    Esc exit')
p.mouse.set_visible(False)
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
 global theme,bg,fg,accent,panel,edge,muted,tiles,back,fx,pcm
 theme=name
 b,f,a,hz=themes[name]
 bg,fg,accent=[p.Color('#'+i) for i in (b,f,a)]
 panel=bg.lerp(fg,.055);edge=bg.lerp(accent,.63);muted=bg.lerp(fg,.72)
 tiles=[]
 for d in [dialog('Audio','Buffer overflow'),dialog('System','Signal lost'),dialog('Kernel','Stack overflow'),dialog('Memory','Out of memory')]:
  tiles.append([p.transform.smoothscale(d,(round(308*r),round(142*r))) for r in (.57,.74,.88,1,1.3)])
 back=p.Surface((W,H));back.fill(bg)
 wall=home/'.local/share/nivra/wallpapers'/(theme+'.png')
 if wall.is_file():
  try:
   w=p.transform.smoothscale(p.image.load(str(wall)),(W,H));w.set_alpha(68);back.blit(w,(0,0))
  except (OSError,p.error):pass
 for x in range(16,W,32):
  for y in range(8,H,32):circle(back,bg.lerp(accent,.21),(x,y),1)
 pcm=sound(hz);fx=p.mixer.Sound(buffer=pcm)
def blit(i,x,y,j):
 d=tiles[i%4][j];screen.blit(d,d.get_rect(center=(round(x),round(y))))
def frame(t):
 beat=(t-.03)*170/60
 k=max(0,min(len(data)//3-1,int(t*100)))*3
 bass=max(data[max(0,k-21):k+1:3])/255
 hit=max(data[max(0,k-9)+2:k+3:3])/255
 mode=next(i for end,i in [(11.3,0),(24,1),(35.3,2),(46.6,3),(57.9,1),(69.2,4),(80.5,2),(87.6,5),(96,0),(103.1,1),(114.4,3),(125.7,5),(137,4),(148.3,2),(156.8,5),(999,0)] if t<end)
 screen.blit(back,(0,0))
 for j in range(112):
  m=max(0,min(k+3*(j-56),len(data)-3))
  h=int(data[m+1]*.19)
  rect(screen,edge,(82+j*10,360-h,4,h*2),0,2)
 screen.set_clip((0,58,W,604))
 a=beat*pi/8
 n=int(20+10*bass)
 for i in range(n):
  u=i/n;r=a*2+u*tau;v=beat*.8-u*3
  if mode==0:break
  if mode==1:x,y=640+513*sin(v),360+193*sin(2*v)
  if mode==2:x,y=640+490*cos(r),360+216*sin(r)
  if mode==3:x,y=640+(i%2*2-1)*(510-445*u),360+200*sin(6*u+a*3)
  if mode==4:x,y=640+530*u*cos(2*r),360+263*u*sin(2*r)
  if mode==5:x,y=640+524*sin(v*1.6),360+218*cos(v*2.4)
  blit(int(beat/8)+i//10,x,y,min(3,i*4//n))
 if mode in (0,2,3,4):
  if mode==0 and t<11:
   for j in range(min(9,int(t*2)),0,-1):blit(0,640-17*j,360-16*j,3)
  blit(int(beat/4),640+hit*5*sin(80*t),360+7*sin(a),4)
 if hit>.85 and mode in (3,5):
  for i in range(3):
   y=74+int((t*640+i*173)%540);screen.blit(screen,(int(16*sin(73*t+i)),y),(0,y,W,6))
 screen.set_clip(None)
 rect(screen,bg,(0,0,W,55));rect(screen,bg,(0,665,W,55))
 text(screen,'NIVRA   /   ERROR SYMPHONY',28,17,15,accent,True)
 text(screen,'femtanyl   —   KATAMARI',512,16,17,fg,True)
 text(screen,theme.upper()+'    /    170 BPM',1055,18,14,muted,True)
 rect(screen,edge,(0,664,W,2));rect(screen,accent,(0,663,int(W*t/158.267),4))
 text(screen,'ESC   EXIT      SPACE   PAUSE      F11   FULLSCREEN      T   THEME      M   FX '+('ON' if effects else 'OFF'),28,684,14,fg,True)
 text(screen,'%02d:%02d   /   02:38'%(t//60,t%60),1110,684,14,accent,True)
def peak(t):
 i=int(t*100)*3
 return i+2<len(data) and data[i+2]>213
effects=True
setup(preset())
p.mixer.music.load(audio,'wav')
p.mixer.music.set_volume(.7)
clock=p.time.Clock();paused=False;last=-1;old=-1;running=True
p.mixer.music.play()
while running:
 for e in p.event.get():
  if e.type==p.QUIT:running=False
  if e.type!=p.KEYDOWN:continue
  if e.key==p.K_ESCAPE:running=False
  if e.key==p.K_F11:p.display.toggle_fullscreen()
  if e.key==p.K_m:effects=not effects
  if e.key==p.K_t:setup(list(themes)[(list(themes).index(theme)+1)%6])
  if e.key==p.K_SPACE:
   paused=not paused
   if paused:p.mixer.music.pause();fx.stop()
   else:p.mixer.music.unpause()
 if not paused:
  if not p.mixer.music.get_busy():break
  t=max(0,p.mixer.music.get_pos()/1000)
  if effects and t-last>.23 and any(peak(j/100) for j in range(max(old+1,int(t*100)-5),int(t*100)+1)):
   fx.play();last=t
  old=int(t*100);frame(t)
 else:
  rect(screen,bg,(510,318,260,84),0,16);text(screen,'PAUSED',578,340,29,accent,True)
 p.display.flip();clock.tick(60)
p.quit()
