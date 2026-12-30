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
