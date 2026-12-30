"""Things that stand in the yards of the four newer regions (north, africa, india, america). Everything of west.py is at hand too."""
from west import *
def butts(k,x=2.3,ys=(.4,1.0,1.6)):                     # targets, and a stand with bows and arrows opposite
    for y in ys: target(k,x,y)
    k.post(.45,.5,.42,'wood',.022); k.post(.45,1.1,.42,'wood',.022); k.box(.43,.46,.421,.47,1.14,.46,'wood')
    for i in range(4):
        y=.56+i*.16
        for a,b in (((.36,0),(.31,.2)),((.31,.2),(.36,.45)),((.36,.45),(.47,.68))): beam(k,(a[0],y,a[1]),(b[0],y,b[1]),.012,'timber')
    basket(k,.7,1.45,'straw',.09,.24)
def catapult(k,X=0,Y=0):                                # half built, long side along x, about 1.6 x .8 from (X+.4, Y+.4)
    b=lambda p,q,r,c='wood':beam(k,(p[0]+X,p[1]+Y,p[2]),(q[0]+X,q[1]+Y,q[2]),r,c)
    for y in (.55,1.15): b((.55,y,.2),(1.95,y,.2),.055)
    for x in (.62,1.25,1.88): b((x,.55,.21),(x,1.15,.21),.04)
    for x in (.8,1.7): wheel(k,(x+X,.46+Y,.19),'y',.19,w=.028)
    wheel(k,(.8+X,1.24+Y,.19),'y',.19,w=.028)
    for y in (.55,1.15): k.post(1.3+X,y+Y,.92,'wood',.05,.25); b((.85,y,.25),(1.27,y,.8),.035); b((1.75,y,.25),(1.33,y,.8),.035)
    b((1.3,.5,.93),(1.3,1.2,.93),.055); disc_log(k,(1.25+X,.6+Y,.32),(1.25+X,1.1+Y,.32),.06,'straw'); b((1.25,.85,.32),(.5,.85,1.02),.04); k.box(.38+X,.75+Y,1.0,.56+X,.95+Y,1.1,'iron')
def beams(k,x,y,n=4,l=.5):
    for i in range(n): k.box(x,y+i*.14,0,x+l,y+.11+i*.14,.11,'wood')
    for i in range(n-1): k.box(x,y+.07+i*.14,.111,x+l,y+.18+i*.14,.22,'wood')
def anvil(k,x,y):
    cyl(k,x,y,0,.2,.11,.1,'wood',10); k.box(x-.1,y-.05,.201,x+.12,y+.05,.31,'iron'); beam(k,(x-.2,y,.28),(x-.1,y,.28),.03,'iron')
def shed(k,x0,y0,x1,y1,lo,hi,side,c,r=.05,o=.1,n=2):    # posts under a single slope, open all round
    for i in range(n):
        for j in range(2):
            u=(y0+(y1-y0)*i/(n-1)) if side=='x' else (x0+(x1-x0)*i/(n-1)); h=(hi if j else lo)-.02
            k.post(*(((x0,x1)[j],u) if side=='x' else (u,(y0,y1)[j])),h,r=r)
    s=(hi-lo)/((x1-x0) if side=='x' else (y1-y0))
    lean(k,x0-o,y0-o,x1+o,y1+o,lo-o*s,hi+o*s,side,c)
def deck(k,Z=.36,pile='timber'):                        # jetty on piles, two arms
    k.box(1.0,1.15,Z-.07,2.88,2.88,Z,'plank'); k.box(.1,1.75,Z-.071,1.0,2.55,Z-.001,'plank'); k.box(1.75,.1,Z-.071,2.5,1.15,Z-.001,'plank')
    for x,y in ((.16,1.82),(.16,2.48),(.6,1.82),(.6,2.48),(1.06,1.22),(1.06,2.0),(1.06,2.8),(1.82,.16),(2.43,.16),(1.82,.62),(2.43,.62),(2.0,1.22),(2.8,1.22),(2.8,2.0),(2.8,2.8)): cyl(k,x,y,0,Z-.071,.055,.055,pile,9)
    for x,y in ((.16,1.82),(.16,2.48),(1.82,.16),(2.43,.16),(1.08,1.23)): cyl(k,x,y,Z+.001,Z+.2,.055,.05,pile,9)
def crane(k,Z=.36):
    k.box(1.25,2.0,Z,1.5,2.25,Z+.1,'timber'); beam(k,(1.38,2.12,Z),(1.38,2.12,1.75),.05); beam(k,(1.5,2.12,1.5),(.35,2.12,2.0),.04); beam(k,(1.38,2.12,1.0),(.85,2.12,1.77),.03); beam(k,(.4,2.12,1.96),(.4,2.12,1.05),.012,'linen'); k.box(.27,1.99,.83,.53,2.25,1.05,'plank')
def nets(k,x0,x1,y,Z=.36):                              # fishing net on a rack along x
    for x in (x0,x1): k.post(x,y,Z+.55,'wood',.025,Z)
    beam(k,(x0-.05,y,Z+.55),(x1+.05,y,Z+.55),.02,'wood'); a,b=x0+.03,x1-.03
    k.slab([(a,y-.05,Z+.1),(b,y-.05,Z+.1),(b,y,Z+.53),(a,y,Z+.53)],.03,'net')
def flag(k,x,y,h,w=.27,d=.45,z=0):                      # standing cloth, flat to the shaded side, to the left of its pole
    k.post(x,y,h,r=.03,z=z); k.box(x-.03-w,y-.01,h-.04-d,x-.03,y+.01,h-.04,'cloth')
def sawing(k,x0,x1,y):                                  # trunk on sawhorses
    for x in (x0+.1,x1-.25): beam(k,(x,y-.12,0),(x,y+.12,.3),.02,'wood'); beam(k,(x,y+.12,0),(x,y-.12,.3),.02,'wood')
    disc_log(k,(x0,y,.3),(x1,y,.3),.065,'wood')
def picks(k,x,y):
    for v in (y,y+.16): beam(k,(x,v,0),(x+.13,v,.5),.014,'wood'); beam(k,(x+.02,v,.45),(x+.24,v,.53),.02,'iron')
def pots(k,ps,c='red',z=0):                             # clay jars, (x, y, height)
    for x,y,h in ps: lathe(k,x,y,[(z,h*.22),(z+h*.45,h*.42),(z+h*.8,h*.2),(z+h*.86,h*.17),(z+h,h*.24)],c,12)
def paddock(k,H=.34):                                   # rail fence round three tiles with a gate
    k.fence((.08,.08),(1.2,.08),H); k.fence((1.7,.08),(2.92,.08),H); k.fence((.08,.08),(.08,2.92),H); k.fence((.08,2.92),(2.92,2.92),H); k.fence((2.92,.08),(2.92,2.92),H)
    k.post(1.2,.08,.45,'wood',.035); k.post(1.7,.08,.45,'wood',.035); beam(k,(1.2,.08,.36),(1.45,.06,.36),.015,'wood')
def rick(k,x,y,r=.32): cyl(k,x,y,0,r,r*.9,r,'straw',14); cyl(k,x,y,r+.001,r*2.3,r,.03,'straw',14)
def sails(k,x,y,z,R=1.1,n=4,turn=28):                   # windmill sails looking to low x
    disc_log(k,(x-.06,y,z),(x+.4,y,z),.07,'timber')
    for i in range(n):
        t=2*math.pi/n*i+math.radians(turn); u=(math.cos(t),math.sin(t)); m=(-u[1],u[0]); p=lambda r,s,X=x:(X,y+u[0]*r+m[0]*s,z+u[1]*r+m[1]*s); w=.24 if n<5 else .17
        beam(k,(x,y,z),p(R,0),.028,'wood')
        for s in (0,w): beam(k,p(.26,s,x-.02),p(R,s,x-.02),.012,'wood')
        for j in range(5): r=.28+j*(R-.32)/4; beam(k,p(r,0,x-.02),p(r,w,x-.02),.011,'wood')
        k.slab([p(.3,.02,x-.01),p(R-.02,.02,x-.01),p(R-.02,w-.01,x-.01),p(.3,w-.01,x-.01)],.008,'linen' if i%2 else 'cloth')
def merlon_row(k,x0,y0,x1,y1,z,c,step=.24,w=.07,h=.14,top=None):   # battlement round a rectangle; top(k,x0,y0,x1,y1,z) makes one merlon
    f=top or (lambda k,a,b,d,e,g:k.box(a,b,g,d,e,g+h,c))
    for a,b,ax in ((x0,x1,0),(y0,y1,1)):
        n=max(2,round((b-a)/step)); s=(b-a)/n
        for i in range(n):
            p,q=a+(i+.2)*s,a+(i+.8)*s
            for v in ((y0,y1-w) if ax==0 else (x0,x1-w)): f(k,*((p,v,q,v+w) if ax==0 else (v,p,v+w,q)),z)
