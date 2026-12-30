from math import sin,cos,tau
import random
def draw(c,w,h,t,seed):
 rng=random.Random(seed)
 for i in range(max(24,int(w*h/15000))):
  z=rng.random(); phase=rng.random()*tau
  x=(rng.random()*w+13*t+22*sin(.45*t+phase)+9*sin(.85*t+phase))%(w+20)-10
  y=(rng.random()*h+t*(18+43*z))%(h+20)-10
  r=.8+1.65*z;alpha=(.28+.57*z)*(.88+.12*sin(1.7*t+phase))
  c.set_source_rgba(1,.97,.91,alpha)
  if z>.925:
   c.set_line_width(1.15)
   for j in range(6):
    a=phase+.24*t+j*tau/6;u,v=cos(a),sin(a)
    c.move_to(x,y);c.line_to(x+6*u,y+6*v)
    for s in (-1,1):
     c.move_to(x+3*u,y+3*v);c.line_to(x+4.5*u+s*1.6*v,y+4.5*v-s*1.6*u)
   c.stroke()
  else:
   c.arc(x,y,r,0,tau);c.fill()

def ambient(c,w,h,t,seed,theme):
 if theme=='fireside':
  draw(c,w,h,t,seed)
  return
 rng=random.Random(seed+91)
 falling=theme in ('sakura','momiji')
 for i in range(max(14,int(w*h/(65000 if falling else 36000)))):
  z=rng.uniform(.45,1);p=rng.random()*tau
  x=(rng.random()*(w+100)+t*(15 if falling else 3)*z+32*sin(t*.55+p))%(w+100)-50
  y=(rng.random()*(h+60)+t*(36 if falling else -9)*z+8*cos(t*.72+p))%(h+60)-30
  c.save();c.translate(x,y)
  if falling:
   c.rotate(p+.75*t+.6*sin(p+t));c.scale(z*(.65+.35*cos(p+2*t)),z)
   if theme=='sakura':
    c.move_to(0,7);c.curve_to(-9,0,-5,-9,-1,-6);c.line_to(0,-4)
    c.curve_to(5,-11,8,1,0,7);c.set_source_rgba(1,.66+.16*z,.79,.78*z)
    c.fill_preserve();c.set_source_rgba(.75,.27,.46,.32);c.set_line_width(.75);c.stroke()
   else:
    c.move_to(0,6)
    for a,b in [(-9,3),(-5,1),(-9,-5),(-3,-3),(0,-12),(3,-3),(9,-5),(5,1),(9,3),(0,6)]:
     c.line_to(a,b)
    c.set_source_rgba(.86,.2+.32*z,.08,.8*z);c.fill()
    c.move_to(0,-6);c.line_to(0,10);c.set_line_width(.8);c.set_source_rgba(.48,.16,.08,.55);c.stroke()
  else:
   pulse=.52+.48*sin(p+t*(.55+z))
   rgb={'sumire':(.86,.76,1),'momo':(1,.77,.35),'asa':(1,.97,.88)}[theme]
   for radius,opacity in [(10,.04),(6,.09),(3,.24),(1.6,.89)]:
    c.set_source_rgba(*rgb,opacity*pulse*z);c.arc(0,0,radius*z,0,tau);c.fill()
   if theme=='sumire' and z>.72:
    c.scale(z*pulse+.01,z*pulse+.01)
    for j in range(4):
     c.move_to(-1,0);c.line_to(0,-7);c.line_to(1,0);c.fill();c.rotate(tau/4)
  c.restore()
