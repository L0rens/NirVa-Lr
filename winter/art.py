from PIL import Image,ImageDraw
import struct,math
def icon(n,k):
 a=Image.new('RGBA',(192,192));d=ImageDraw.Draw(a)
 ink='#361e29';cream='#fff5de';red='#ce3846';gold='#ffc273'
 def line(p,c,w):d.line([(x*6,y*6) for x,y in p],c,w*6,joint='curve')
 def poly(p,c):
  d.polygon([(x*6,y*6) for x,y in p],c);line(p+[p[0]],ink,1)
 def dot(x,y,r,c):d.ellipse(((x-r)*6,(y-r)*6,(x+r)*6,(y+r)*6),c)
 if k=='text':
  for c,w in [(ink,4),(cream,2)]:
   for p in [[(11,5),(21,5)],[(16,5),(16,27)],[(11,27),(21,27)]]:line(p,c,w)
  line([(15,13),(17,11)],red,2);line([(15,20),(17,18)],red,2)
 else:
  if k=='hand':
   poly([(10,18),(10,5),(11,3),(13,3),(14,5),(14,12),(17,11),(24,14),(25,18),(23,26),(12,26),(5,17),(6,15),(8,15)],cream)
   poly([(11,24),(24,24),(24,29),(11,29)],red);dot(21,26.5,1.3,gold)
  else:
   poly([(2,2),(22,16),(15,17),(20,26),(15,29),(10,19),(4,24)],cream)
   poly([(3,4),(18,15),(4,16)],red)
   line([(4,15),(18,14)],cream,3)
   dot(19,14,2.4,ink);dot(19,14,1.7,cream)
   dot(7,11,1,gold)
   poly([(24,3),(25,7),(28,8),(25,9),(24,13),(23,9),(20,8),(23,7)],gold)
 return a.resize((n,n),Image.Resampling.LANCZOS)
def pack(*v):return struct.pack('<'+'I'*len(v),*v)
def make(k):
 sizes=[24,32,40,48,64,96];h=b'Xcur'+pack(16,65536,len(sizes));b=b''
 for n in sizes:
  t=0xfffd0002;h+=pack(t,n,16+12*len(sizes)+len(b))
  x,y={'hand':(12,3),'text':(16,16),'arrow':(2,2)}[k]
  b+=pack(36,t,n,1,n,n,round(x*n/32),round(y*n/32),0)
  b+=b''.join(bytes((B*A//255,G*A//255,R*A//255,A)) for R,G,B,A in icon(n,k).getdata())
 return h+b
