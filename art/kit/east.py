"""Byzantine and Middle Eastern buildings around 1200 (see west_sample.py for the pattern)."""
import kit
from kit import *
COL.update(sand=(.62,.49,.31),mud=(.56,.45,.30),brick=(.45,.24,.14),reed=(.52,.42,.21),dome=(.20,.33,.30),lead=(.27,.29,.30),clay=(.50,.25,.12),linen=(.68,.60,.45),rug=(.36,.09,.07),hay=(.66,.52,.22),iron=(.12,.12,.13),horse=(.25,.13,.07),vine=(.16,.26,.07))
def lathe(k,x,y,prof,c,n=18):               # (radius, height) from the bottom up
    vs=[(x+r*math.cos(2*math.pi*i/n),y+r*math.sin(2*math.pi*i/n),z) for r,z in prof for i in range(n)]; m=len(prof)
    k.mesh(vs,[(j*n+i,j*n+(i+1)%n,(j+1)*n+(i+1)%n,(j+1)*n+i) for j in range(m-1) for i in range(n)]+[tuple(range(n))[::-1],tuple(range((m-1)*n,m*n))],c)
def cyl(k,x,y,z0,z1,r,c,n=18): lathe(k,x,y,[(r,z0),(r,z1)],c,n)
def dome(k,x,y,z,r,c='dome',h=None,ball=True):
    h=h or r; lathe(k,x,y,[(r+.05,z),(r+.05,z+.05)],'sand',24); lathe(k,x,y,[(r*math.cos(a*math.pi/20)+.004,z+.05+h*math.sin(a*math.pi/20)) for a in range(11)],c,28)
    if ball: k.post(x,y,z+h+.16,'iron',.015,z+h); sphere(k,x,y,z+h+.19,.055,'clay')
def sphere(k,x,y,z,r,c,ry=None,rz=None):
    ry=ry or r; rz=rz or r; n=12; vs=[(x+r*math.sin(math.pi*j/8)*math.cos(2*math.pi*i/n),y+ry*math.sin(math.pi*j/8)*math.sin(2*math.pi*i/n),z-rz*math.cos(math.pi*j/8)) for j in range(9) for i in range(n)]
    k.mesh(vs,[(j*n+i,j*n+(i+1)%n,(j+1)*n+(i+1)%n,(j+1)*n+i) for j in range(8) for i in range(n)],c)
def bar(k,a,b,c,r=.03):                     # beam between two points
    a,b=V(a),V(b); d=(b-a).normalized(); u=d.cross(V((0,0,1)) if abs(d.z)<.9 else V((1,0,0))).normalized()*r; w=d.cross(u).normalized()*r
    k.mesh([tuple(p+s*u+t*w) for p in (a,b) for s,t in ((-1,-1),(1,-1),(1,1),(-1,1))],[(3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)],c)
def disc(k,x,y,z,r,t,ax,c,n=20):            # round plate, its axis along ax
    p=[(r*math.cos(2*math.pi*i/n),r*math.sin(2*math.pi*i/n)) for i in range(n)]
    k.mesh([(x+s,y+u,z+v) if ax=='x' else (x+u,y+s,z+v) for s in (-t/2,t/2) for u,v in p],[tuple(range(n)),tuple(range(n,2*n))]+[(i,(i+1)%n,n+(i+1)%n,n+i) for i in range(n)],c)
def wheel(k,x,y,z,r,ax,c='wood',n=12):
    P=[(x,y+r*math.cos(2*math.pi*i/n),z+r*math.sin(2*math.pi*i/n)) if ax=='x' else (x+r*math.cos(2*math.pi*i/n),y,z+r*math.sin(2*math.pi*i/n)) for i in range(n)]
    for i in range(n): bar(k,P[i],P[(i+1)%n],c,.022)
    for i in range(n//2): bar(k,P[i],P[i+n//2],c,.012)
def arch(k,ax,a0,a1,at,t,z0,z1,ops,c='sand',e=0):
    """Wall from a0 to a1 along ax, front at `at`, thickness t, with arched holes (centre, half width, spring, rise); e=1 pointed."""
    f=(lambda u,v,z:(u,v,z)) if ax=='x' else (lambda u,v,z:(v,u,z))
    def bx(u0,u1,za,zb):
        if u1-u0>.002: p,q=f(u0,at,za),f(u1,at+t,zb); k.box(*p,*q,c)
    u=a0
    for m,w,s,r in ops:
        bx(u,m-w,z0,z1); u=m+w; R=w*(1+e); top=math.sqrt(R*R-(R-w)**2)
        q=[(m-w*math.cos(math.pi*i/14)) for i in range(15)]; h=[s+r*math.sqrt(max(0,R*R-(R-(w-abs(x-m)))**2))/top for x in q]
        for i in range(14): k.mesh([f(q[i],at,h[i]),f(q[i+1],at,h[i+1]),f(q[i+1],at,z1),f(q[i],at,z1),f(q[i],at+t,h[i]),f(q[i+1],at+t,h[i+1]),f(q[i+1],at+t,z1),f(q[i],at+t,z1)],[(0,1,2,3),(7,6,5,4),(4,5,1,0),(3,2,6,7)],c)
    bx(u,a1,z0,z1)
def ops(a0,a1,n,w,s,r): d=(a1-a0)/n; return [(a0+d*(i+.5),w,s,r) for i in range(n)]
def niche(k,ax,at,m,w,s,r,c='dark',e=0,z0=0,t=.012):   # arched door or window lying on a wall
    n=12; R=w*(1+e); top=math.sqrt(R*R-(R-w)**2); p=[(m-w,z0)]+[(m-w*math.cos(math.pi*i/n),s+r*math.sqrt(max(0,R*R-(R-(w-abs(w*math.cos(math.pi*i/n))))**2))/top) for i in range(n+1)]+[(m+w,z0)]; j=len(p)
    k.mesh([(at-s_,u,z) if ax=='y' else (u,at-s_,z) for s_ in (t,-t) for u,z in p],[tuple(range(j)),tuple(range(j,2*j))]+[(i,(i+1)%j,j+(i+1)%j,j+i) for i in range(j)],c)
def door(k,ax,at,m,w=.14,h=.42,c='timber',e=0): niche(k,ax,at,m,w+.06,h,w+.06,'brick',e,0,.008); niche(k,ax,at,m,w,h,w,c,e,0,.022)
def win(k,ax,at,m,z,w=.07,h=.13,e=0): niche(k,ax,at,m,w,z+h,w,'dark',e,z)
def rim(k,x0,y0,x1,y1,z,h=.1,t=.07,c='sand'):
    k.box(x0,y0,z,x1,y0+t,z+h,c); k.box(x0,y1-t,z,x1,y1,z+h,c); k.box(x0,y0+t,z,x0+t,y1-t,z+h,c); k.box(x1-t,y0+t,z,x1,y1-t,z+h,c)
def flat(k,x0,y0,x1,y1,z0,z1,c='sand',par=.1):         # block with a mud roof and a low parapet
    k.box(x0,y0,z0,x1,y1,z1,c); rim(k,x0,y0,x1,y1,z1,par,.07,c); k.box(x0+.07,y0+.07,z1-.01,x1-.07,y1-.07,z1+.012,'mud')
def crn(k,x0,y0,x1,y1,z,c='sand',s=.17,h=.14,t=.08):
    def run(a,b,f):
        n=max(1,round((b-a)/s/2))*2+1; w=(b-a)/n
        for i in range(0,n,2): f(a+i*w,a+(i+1)*w)
    run(x0,x1,lambda p,q:(k.box(p,y0,z,q,y0+t,z+h,c),k.box(p,y1-t,z,q,y1,z+h,c))); run(y0+s,y1-s,lambda p,q:(k.box(x0,p,z,x0+t,q,z+h,c),k.box(x1-t,p,z,x1,q,z+h,c)))
def rcrn(k,x,y,r,z,c='sand',n=9,h=.14,t=.08):
    for i in range(n):
        a=[2*math.pi*(i+f*.55/3)/n for f in range(4)]; P=[(x+q*math.cos(b),y+q*math.sin(b)) for q in (r,r-t) for b in a]; k.mesh([(u,v,w) for w in (z,z+h) for u,v in P],[(0,1,2,3,7,6,5,4),(8,9,10,11,15,14,13,12),(0,1,9,8),(1,2,10,9),(2,3,11,10),(4,5,13,12),(5,6,14,13),(6,7,15,14),(0,4,12,8),(3,7,15,11)],c)
def pyr(k,x0,y0,x1,y1,z,h,c='tile',o=.12): k.mesh([(x0-o,y0-o,z),(x1+o,y0-o,z),(x1+o,y1+o,z),(x0-o,y1+o,z),((x0+x1)/2,(y0+y1)/2,z+h)],[(0,1,4),(1,2,4),(2,3,4),(3,0,4),(3,2,1,0)],c)
def jar(k,x,y,r=.09,h=.26,z=0,c='clay'): lathe(k,x,y,[(r*.55,z),(r,z+h*.4),(r*.95,z+h*.62),(r*.5,z+h*.88),(r*.62,z+h)],c,14)
def basket(k,x,y,r=.11,h=.16,f='hay',z=0): lathe(k,x,y,[(r*.8,z),(r,z+h)],'reed',14); lathe(k,x,y,[(r*.9,z+h-.01),(r*.5,z+h+.05)],f,12)
def barrel(k,x,y,r=.1,h=.27,z=0): lathe(k,x,y,[(r*.82,z),(r,z+h*.5),(r*.82,z+h)],'wood',14)
def shed(k,x0,y0,x1,y1,za,zb,ax,c='reed',nx=2,ny=2,o=.08):  # posts and one slope: za at the low side of ax, zb at the high side
    H=lambda x,y:za+(zb-za)*((x-x0)/(x1-x0) if ax=='x' else (y-y0)/(y1-y0))
    k.slab([(x,y,H(x,y)+.07) for x,y in ((x0-o,y0-o),(x1+o,y0-o),(x1+o,y1+o),(x0-o,y1+o))],.06,c)
    for i in range(nx):
        for j in range(ny): x,y=x0+(x1-x0)*i/(nx-1),y0+(y1-y0)*j/(ny-1); k.post(x,y,H(x,y)+.02)
def stairs(k,ax,a,b,at,w,h,n=7,c='sand'):   # climbs from a to b
    for i in range(n):
        p,q=sorted((a+(b-a)*i/n,b)); z0,z1=h*i/n,h*(i+1)/n
        k.box(*((p,at,z0,q,at+w,z1) if ax=='x' else (at,p,z0,at+w,q,z1)),c)
def dummy(k,x,y): cyl(k,x,y,0,.5,.05,'hay'); k.box(x-.04,y-.18,.34,x+.04,y+.18,.41,'hay'); sphere(k,x,y,.56,.075,'hay')
def rack(k,x,y0,y1,n=5):
    for y in (y0,y1): k.post(x,y,.36,'wood',.025)
    k.box(x-.02,y0,.31,x+.02,y1,.35,'wood')
    for i in range(n): y=y0+(y1-y0)*(i+.5)/n; bar(k,(x-.1,y,0),(x+.03,y,.68),'wood',.013); bar(k,(x+.03,y,.68),(x+.05,y,.78),'iron',.02)
def cart(k,x,y,f='stone',w=.36,l=.55):      # shafts toward low y
    k.box(x,y,.17,x+w,y+l,.21,'plank'); rim(k,x,y,x+w,y+l,.21,.12,.03,'plank')
    if f: k.mesh([(x+.03,y+.03,.24),(x+w-.03,y+.03,.24),(x+w-.03,y+l-.03,.24),(x+.03,y+l-.03,.24),(x+w/2,y+l*.35,.44),(x+w/2,y+l*.65,.44)],[(0,1,4),(1,2,5,4),(2,3,5),(3,0,4,5)],f)
    wheel(k,x-.04,y+l*.55,.18,.17,'x'); wheel(k,x+w+.04,y+l*.55,.18,.17,'x'); bar(k,(x+.04,y,.19),(x+.04,y-.35,.03),'wood',.015); bar(k,(x+w-.04,y,.19),(x+w-.04,y-.35,.03),'wood',.015)
def horse(k,x,y,c='horse'):                 # faces low x
    sphere(k,x,y,.43,.31,c,.12,.135)
    for u in (-.2,.21):
        for v in (-.06,.06): bar(k,(x+u,y+v,.4),(x+u,y+v,0),c,.026)
    bar(k,(x-.22,y,.46),(x-.38,y,.7),c,.065); bar(k,(x-.36,y,.72),(x-.55,y,.6),c,.045); bar(k,(x+.29,y,.48),(x+.36,y,.2),'timber',.025); bar(k,(x-.17,y,.6),(x-.36,y,.79),'timber',.02)
def hayp(k,x,y,r=.3,h=.35): lathe(k,x,y,[(r,0),(r*.92,h*.35),(r*.6,h*.75),(r*.15,h)],'hay',14)
def logs(k,x0,x1,y,n=4,r=.07,c='wood'):
    for i in range(n):
        for j in range(n-i): disc(k,(x0+x1)/2,y+(2*j+i)*r*1.02+r,r+i*r*1.75,r,x1-x0-.03*((i+j)%3),'x',c,10)
def loww(k,ax,a0,a1,at,h=.26,c='sand'): k.box(*((a0,at,0,a1,at+.1,h) if ax=='x' else (at,a0,0,at+.1,a1,h)),c)
def rail(k,a,b,h=.36):                      # stout field fence, thick enough for the painter to keep to it
    d=V((*b,0))-V((*a,0)); n=round(d.length/.3)
    for i in range(n+1): q=V((*a,0))+d*i/n; k.post(q.x,q.y,h+.004*(a[1]==b[1]),'wood',.032)
    for z in (.085,.185): k.box(a[0]-.02*(a[0]==b[0]),a[1]-.02*(a[1]==b[1]),z,b[0]+.02*(a[0]==b[0]),b[1]+.02*(a[1]==b[1]),z+.05,'wood')
def pergola(k,x0,y0,x1,y1,z=.68):
    for x in (x0,x1):
        for y in (y0,y1): k.post(x,y,z,'wood',.03)
    for y in (y0,y1): k.box(x0-.06,y-.025,z,x1+.06,y+.025,z+.05,'wood')
    k.box(x0-.04,y0-.05,z+.055,x1+.04,y1+.05,z+.12,'vine')
    for x,y in ((x0-.02,y0-.03),(x1-.2,y0-.04)): k.box(x,y-.02,z-.16,x+.16,y+.03,z+.05,'vine')
def barracks(k):
    arch(k,'y',.15,2.05,1.95,.12,0,.72,ops(.25,2.0,3,.2,.36,.2)); k.box(2.45,.15,0,2.85,2.85,.72,'sand'); k.box(2.07,.15,0,2.45,.27,.72,'sand')
    arch(k,'x',.15,1.95,2.05,.12,0,.72,ops(.25,1.95,3,.2,.36,.2)); k.box(.15,2.5,0,2.45,2.85,.72,'sand'); k.box(.15,2.17,0,.27,2.5,.72,'sand')
    flat(k,1.95,.15,2.85,2.05,.72,1.3); flat(k,.15,2.05,1.95,2.85,.72,1.3); k.box(1.93,.13,.7,2.0,2.05,.76,'brick'); k.box(.13,2.03,.7,1.95,2.1,.76,'brick')
    k.box(1.95,2.05,.72,2.85,2.85,1.99,'sand'); k.box(1.9,2.0,1.88,2.9,2.9,2.0,'brick'); crn(k,1.9,2.0,2.9,2.9,2.0)
    for m in (.55,1.1,1.65): win(k,'y',1.95,m,.93); win(k,'x',2.05,m-.05,.93)
    win(k,'y',1.95,2.45,1.5); win(k,'x',2.05,2.4,1.5)
    k.box(.12,2.3,.5,.145,2.62,1.2,'cloth'); k.box(2.25,.115,.45,2.6,.145,1.15,'cloth')
    loww(k,'y',.12,2.0,.12); loww(k,'x',.22,.85,.12); loww(k,'x',1.35,1.95,.12)
    dummy(k,.7,1.5); dummy(k,.62,.75); dummy(k,1.05,.55); rack(k,1.5,.85,1.65); basket(k,1.2,1.8,.1,.2,'wood')
def archery_range(k):
    arch(k,'x',.15,2.0,2.0,.12,0,.75,ops(.2,1.95,4,.16,.38,.18),e=1); k.box(.15,2.45,0,2.0,2.85,.75,'sand'); k.box(.15,2.12,0,.25,2.45,.75,'sand'); flat(k,.15,2.0,2.0,2.85,.75,.95)
    flat(k,2.0,2.0,2.85,2.85,0,1.55); win(k,'y',2.0,2.45,1.1,e=1); win(k,'x',2.0,2.42,1.05,e=1); door(k,'x',2.0,2.42,e=1); k.box(.115,2.3,.2,.145,2.6,.8,'cloth')
    for y in (.45,1.05,1.65):
        disc(k,2.3,y,.5,.27,.14,'x','hay',22); disc(k,2.222,y,.5,.17,.012,'x','linen'); disc(k,2.212,y,.5,.075,.012,'x','rug')
        for s in (-.17,.17): bar(k,(2.2,y+s,0),(2.42,y+s*.4,.82),'wood',.022)
        bar(k,(2.7,y,0),(2.42,y,.8),'wood',.022)
        bar(k,(1.95,y+.05,.62),(2.23,y+.02,.53),'wood',.009)
    loww(k,'x',.12,1.0,.12); loww(k,'x',1.6,2.88,.12); loww(k,'y',.22,1.2,.12)
    for y in (.75,1.55): k.post(.75,y,.42,'wood',.025)
    k.box(.72,.72,.36,.78,1.58,.4,'wood')
    for i in range(4): y=.85+i*.2; bar(k,(.68,y,.03),(.62,y,.35),'timber',.014); bar(k,(.62,y,.35),(.72,y,.72),'timber',.014)
    basket(k,1.1,1.7,.1,.26,'wood'); basket(k,1.1,.5,.1,.26,'wood')
def stable(k):
    arch(k,'y',.15,2.1,1.85,.1,0,.8,ops(.2,2.05,3,.24,.44,.2)); k.box(2.5,.15,0,2.85,2.1,.8,'sand'); k.box(1.95,.15,0,2.5,.25,.8,'sand')
    for y in (.8,1.45): k.box(1.95,y-.03,0,2.5,y+.03,.45,'wood')
    k.slab([(1.7,.05,.9),(2.92,.05,1.3),(2.92,2.1,1.3),(1.7,2.1,.9)],.08,'tile')
    k.mesh([(1.95,.15,.8),(2.85,.15,.8),(2.85,.15,1.2),(1.95,.15,.88),(1.95,.2,.8),(2.85,.2,.8),(2.85,.2,1.2),(1.95,.2,.88)],[(0,1,2,3),(7,6,5,4),(0,4,5,1),(3,2,6,7),(0,3,7,4),(1,5,6,2)],'sand')
    flat(k,.9,2.1,2.85,2.85,0,1.3); door(k,'x',2.1,1.3); win(k,'x',2.1,1.65,.85); win(k,'y',.9,2.47,.75)
    shed(k,.2,2.15,.88,2.8,.55,.75,'x'); hayp(k,.55,2.5,.26,.4)
    k.box(.875,2.2,.95,.895,2.4,1.25,'cloth') ; k.box(2.35,.115,.2,2.65,.145,.75,'cloth')
    k.fence((.12,.12),(.12,2.0),.34); k.fence((.12,.12),(.8,.12),.345); k.fence((1.35,.12),(1.85,.12),.34)
    horse(k,1.1,1.15); k.box(.35,.55,0,.6,1.3,.2,'stone'); k.box(.4,.6,.19,.55,1.25,.205,'dark'); hayp(k,1.35,.5,.24,.3); hayp(k,2.25,1.12,.2,.25); hayp(k,2.2,.5,.2,.25)
def siege_workshop(k):
    for x in (1.3,2.05,2.8):
        for y in (.9,1.85,2.8): k.post(x,y,1.15,r=.06)
    for y in (.9,1.85,2.8): k.box(1.2,y-.05,1.1,2.88,y+.05,1.2,'timber')
    for x in (1.3,2.8): k.box(x-.05,.8,1.1,x+.05,2.88,1.2,'timber'); bar(k,(x,.9,.8),(x,1.25,1.12),'timber'); bar(k,(x,2.8,.8),(x,2.45,1.12),'timber')
    k.gable(1.3,.9,2.8,2.8,1.26,.5,'y','tile',None,.14)
    flat(k,2.2,1.95,2.72,2.72,0,.8); flat(k,.15,2.1,1.1,2.85,0,.85); door(k,'x',2.1,.6); win(k,'y',.15,2.5,.45); k.box(.115,2.25,.1,.145,2.38,.78,'cloth')
    # half-built catapult
    for y in (.55,1.05): k.box(.35,y-.05,.14,1.75,y+.05,.25,'wood'); bar(k,(.95,y,.25),(.95,y,.85),'wood',.045); bar(k,(1.4,y,.25),(.97,y,.8),'wood',.03)
    k.box(.4,.6,.15,.5,1.0,.24,'wood'); k.box(1.6,.6,.15,1.7,1.0,.24,'wood'); k.box(.9,.45,.82,1.0,1.15,.93,'wood')
    bar(k,(.98,.68,.3),(.98,.92,.3),'linen',.07); bar(k,(1.05,.8,.28),(.5,.8,1.2),'wood',.035); sphere(k,.47,.8,1.23,.08,'timber')
    for x in (.55,1.5): wheel(k,x,.44,.18,.18,'y'); 
    wheel(k,.55,1.16,.18,.18,'y'); wheel(k,1.72,.3,.2,.2,'y')
    for i in range(4): k.box(2.0,.2+i*.12,0,2.85,.3+i*.12,.1,'wood')
    for i in range(3): k.box(2.05,.26+i*.12,.1,2.8,.36+i*.12,.2,'wood')
    k.box(1.6,1.3,.3,2.0,1.95,.36,'plank'); [k.post(x,y,.3,'wood',.03) for x in (1.65,1.95) for y in (1.35,1.9)]
    for x,y,r in ((.3,1.5,.1),(.5,1.6,.1),(.38,1.72,.09)): sphere(k,x,y,r*.9,r,'stone')
    k.box(2.55,.86,.55,2.75,.885,1.05,'cloth')
def blacksmith(k):
    flat(k,1.35,1.2,2.85,2.85,0,.95); k.box(1.33,1.18,.62,2.87,1.2,.68,'brick')
    k.mesh([(1.75,1.55,.95),(2.55,1.55,.95),(2.55,2.35,.95),(1.75,2.35,.95),(1.93,1.73,2.3),(2.37,1.73,2.3),(2.37,2.17,2.3),(1.93,2.17,2.3)],[(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7),(4,5,6,7),(3,2,1,0)],'brick')
    k.box(1.87,1.67,2.29,2.43,2.23,2.4,'sand'); k.box(2.0,1.8,2.39,2.3,2.1,2.41,'dark')
    shed(k,.3,1.25,1.35,2.8,.72,.92,'x','tile',2,3); shed(k,1.6,.35,2.8,1.2,.7,.9,'y','reed',3,2)
    niche(k,'y',1.35,2.3,.24,.35,.2,'dark',0,.0); door(k,'x',1.2,1.75); win(k,'x',1.2,2.6,.42)
    cyl(k,.72,.72,0,.24,.15,'timber'); k.box(.64,.65,.24,.8,.79,.32,'iron'); k.box(.6,.55,.32,.84,.87,.41,'iron'); bar(k,(.72,.57,.385),(.72,.38,.385),'iron',.03)
    barrel(k,.6,2.2,.13,.27); k.box(.95,2.45,0,1.3,2.75,.3,'stone'); k.box(.98,2.48,.3,1.27,2.72,.31,'rug')
    lathe(k,.72,1.75,[(.28,0),(.2,.1),(.05,.2)],'dark',12); basket(k,1.25,.6,.12,.18,'dark'); k.fence((.12,.12),(.12,1.1),.3); k.fence((.12,.12),(1.1,.12),.35)
    k.box(1.9,.6,.3,2.6,.85,.35,'plank'); [k.post(x,y,.3,'wood',.025) for x in (1.95,2.55) for y in (.64,.81)]; bar(k,(1.95,.72,.38),(2.35,.7,.38),'iron',.02); bar(k,(2.1,.65,.38),(2.5,.8,.38),'iron',.02)
    k.box(1.325,1.3,.2,1.345,1.5,.72,'cloth'); k.box(1.5,.262,.3,1.85,.28,.66,'cloth')
def market(k):
    flat(k,2.2,.15,2.85,1.35,0,1.0); flat(k,.15,2.2,1.35,2.85,0,1.0)
    arch(k,'y',1.35,2.85,2.15,.7,0,1.55,[(1.77,.34,.62,.5)],e=1); rim(k,2.15,1.35,2.85,2.85,1.55); flat(k,1.35,2.2,2.15,2.85,0,1.2)
    for m in (.5,1.0): door(k,'y',2.2,m)
    door(k,'x',2.2,.45); door(k,'x',2.2,1.0); win(k,'x',2.2,1.75,.7,e=1)
    shed(k,1.55,.2,2.2,1.25,.62,.85,'x','linen',2,2); shed(k,.2,1.55,1.25,2.2,.62,.85,'y','brick',2,2)
    k.slab([(.18,.75,.72),(.8,.75,.72),(.8,1.35,.86),(.18,1.35,.86)],.03,'cloth'); [k.post(x,y,z,'wood',.03) for x in (.24,.74) for y,z in ((.8,.7),(1.3,.81))]
    k.slab([(.85,.15,.72),(1.45,.15,.72),(1.45,.7,.86),(.85,.7,.86)],.03,'linen'); [k.post(x,y,z,'wood',.03) for x in (.91,1.39) for y,z in ((.2,.7),(.65,.81))]
    k.box(.28,.85,.2,.7,1.25,.26,'plank'); k.box(.32,.89,0,.66,1.21,.2,'wood'); k.box(.95,.25,.2,1.35,.6,.26,'plank'); k.box(.99,.29,0,1.31,.56,.2,'wood')
    for x,y in ((.35,.93),(.35,1.13),(.55,.95),(.55,1.15)): jar(k,x,y,.07,.17,.26)
    for x,y in ((1.05,.33),(1.23,.33),(1.05,.5),(1.23,.5)): basket(k,x,y,.08,.08,'hay',.26)
    for i,c in enumerate(('rug','linen','rug')): k.box(1.7,.4,i*.09,2.05,.75,.085+i*.09,c)
    for x,y in ((1.65,1.05),(1.85,1.1)): basket(k,x,y,.11,.18)
    for x,y in ((.4,1.75),(.62,1.72),(.5,1.95)): jar(k,x,y,.11,.32)
    for x,y in ((.9,1.75),(1.1,1.85)): basket(k,x,y,.11,.18,'clay')
    basket(k,.15,.55,.1,.16) ; jar(k,.6,.45,.1,.3)
def barracks0(k):
    k.box(.35,1.85,0,2.85,2.85,.12,'stone'); k.box(.37,1.87,.12,2.83,2.83,.8,'plank'); k.gable(.37,1.87,2.83,2.83,.8,.6,'x','reed','plank')
    for x in (.4,1.0,1.6,2.2,2.8): k.post(x,1.86,.8,r=.04)
    k.box(1.2,1.83,.1,1.45,1.86,.58,'timber'); win(k,'x',1.87,1.8,.4); win(k,'y',.37,2.35,.45)
    shed(k,2.05,.25,2.8,1.8,.75,1.0,'x','reed',2,3); k.box(2.3,.4,.15,2.75,.8,.22,'linen'); k.box(2.3,1.05,.15,2.75,1.45,.22,'linen'); [k.post(x,y,.15,'wood',.025) for x in (2.34,2.71) for y in (.44,.76,1.09,1.41)]
    for i in range(12): bar(k,(.15,.15+i*.14,0),(.15,.15+i*.14,.42+.04*(i%2)),'wood',.05)
    for i in list(range(1,5))+list(range(9,13)): bar(k,(.15+i*.14,.15,0),(.15+i*.14,.15,.42+.04*(i%2)),'wood',.05)
    dummy(k,.6,1.35); dummy(k,.65,.7); rack(k,1.4,.7,1.4,4)
    k.post(1.15,.5,1.25,'wood',.03); k.box(1.18,.49,.78,1.5,.51,1.2,'cloth'); k.box(.34,2.05,.3,.36,2.2,.75,'cloth')
    k.box(.35,.42,0,.6,.5,.14,'wood') ; barrel(k,1.75,1.65,.1,.27)
def pasture(k):
    rail(k,(.1,.1),(.1,2.9)); rail(k,(.1,.1),(1.2,.1)); rail(k,(1.75,.1),(2.9,.1)); rail(k,(2.9,.1),(2.9,1.75)); rail(k,(.1,2.9),(1.75,2.9))
    bar(k,(1.2,.12,.08),(1.62,.4,.08),'wood',.018); bar(k,(1.2,.12,.28),(1.62,.4,.28),'wood',.018); bar(k,(1.2,.12,.08),(1.62,.4,.28),'wood',.015); k.post(1.63,.41,.34,'wood',.02)
    flat(k,2.05,1.75,2.88,2.88,0,.85); door(k,'x',1.75,2.45,.17,.45); win(k,'y',2.05,2.6,.45)
    shed(k,1.2,1.95,2.05,2.85,.6,.78,'x','reed',2,2); hayp(k,1.55,2.4,.3,.42); hayp(k,.7,2.45,.26,.36)
    k.box(.75,.9,0,1.0,1.75,.2,'stone'); k.box(.8,.95,.19,.95,1.7,.206,'dark'); k.box(2.62,1.72,.3,2.78,1.745,.75,'cloth'); k.post(.1,1.5,.95,'wood',.03); k.box(.09,1.17,.6,.11,1.47,.9,'cloth')
    basket(k,1.75,1.55,.1,.16); jar(k,1.95,1.5,.09,.26)
def hut0(k):                                # one mud room, reed lean-to, oven
    flat(k,.75,.85,1.88,1.88,0,.72,'mud',.06); door(k,'y',.75,1.2,.12,.38); win(k,'x',.85,1.5,.38,.06,.08)
    for t in (1.0,1.3,1.6): bar(k,(t,.76,.64),(t,.86,.64),'timber',.025)
    shed(k,.98,.22,1.8,.85,.46,.62,'y','reed',2,2); jar(k,1.15,.5,.09,.26); jar(k,1.35,.6,.08,.22); basket(k,1.6,.5,.1,.15)
    lathe(k,.45,1.45,[(.2,0),(.2,.1),(.17,.2),(.1,.28),(.03,.31)],'mud'); niche(k,'x',1.26,.45,.07,.07,.06,'dark')
    for x,y,x1,y1 in ((.1,.1,.18,.7),(.1,1.05,.18,1.9),(.2,.1,.75,.18)): k.box(x,y,0,x1,y1,.2,'mud')
    k.box(1.0,1.2,.735,1.6,1.65,.75,'reed'); k.box(1.0,.17,.2,1.25,.19,.44,'cloth'); basket(k,.45,.5,.09,.13)
def hut1(k):                                # low rubble cottage, reed gable, screen fence
    k.box(.9,.35,0,1.85,1.85,.6,'stone'); k.gable(.9,.35,1.85,1.85,.6,.42,'y','reed','mud',.1); door(k,'y',.9,1.1,.12,.36); win(k,'y',.9,.65,.3,.06,.08)
    k.box(.3,1.3,0,.9,1.85,.46,'mud'); k.slab([(.22,1.22,.5),(.9,1.22,.58),(.9,1.9,.58),(.22,1.9,.5)],.05,'reed'); win(k,'x',1.3,.6,.2,.05,.06)
    for i in range(7): k.box(.12+i*.1,.115+.01*(i%2),0,.2+i*.1,.135+.01*(i%2),.36+.03*(i%3),'reed')
    k.post(.12,.125,.42,'wood',.025); k.post(.82,.125,.42,'wood',.025)
    k.post(.35,.55,.62,'wood',.02); k.post(.35,1.1,.62,'wood',.02); k.box(.34,.55,.58,.36,1.1,.6,'wood'); k.box(.345,.65,.3,.355,.85,.59,'cloth'); k.box(.345,.9,.34,.355,1.06,.59,'linen')
    jar(k,.7,.45,.09,.26); logs(k,1.1,1.7,.12,2,.05); basket(k,.55,.35,.08,.13)
def house0(k):                              # two storeys, flat roofs, outside stair, vine pergola
    flat(k,.95,.95,1.88,1.88,0,1.3); flat(k,.3,1.2,.95,1.88,0,.72); stairs(k,'x',.32,.95,.98,.21,.72,6)
    door(k,'x',.95,1.25); win(k,'x',.95,1.65,.32); win(k,'x',.95,1.2,.88); win(k,'x',.95,1.6,.88); niche(k,'y',.95,1.5,.1,1.08,.1,'timber',0,.735); win(k,'y',.3,1.55,.33)
    pergola(k,1.05,.25,1.8,.9,.64); jar(k,1.55,.75,.09,.28); k.box(1.15,.45,.0,1.45,.62,.14,'plank')
    loww(k,'y',.12,.9,.12,.24); loww(k,'x',.22,.8,.12,.24); jar(k,.42,.5,.1,.3)
    for x,y in ((.5,1.7),(.66,1.72)): jar(k,x,y,.07,.2,.73)
    k.box(1.15,1.2,1.315,1.6,1.6,1.33,'rug'); k.box(.925,1.12,.85,.945,1.32,1.25,'cloth')
def house1(k):                              # tiled house over arches, balcony, side room with court wall
    arch(k,'y',.75,1.85,.85,.1,0,.68,ops(.8,1.8,2,.19,.32,.19)); k.box(1.2,.75,0,1.85,1.85,.68,'sand'); k.box(.95,.75,0,1.2,.83,.68,'sand'); k.box(.95,1.77,0,1.2,1.85,.68,'sand')
    k.box(.85,.75,.68,1.85,1.85,1.22,'sand'); k.gable(.85,.75,1.85,1.85,1.22,.32,'y','tile','sand',.1); k.box(.835,.74,.66,1.86,1.86,.7,'brick')
    k.box(.6,1.0,.72,.85,1.6,.76,'timber')
    for y in (1.02,1.3,1.58): k.post(.62,y,.96,'timber',.02,.76)
    k.box(.605,1.0,.94,.635,1.6,.97,'timber'); k.box(.59,1.08,.62,.603,1.28,.94,'cloth'); niche(k,'y',.85,1.3,.1,1.03,.1,'timber',0,.76)
    win(k,'x',.75,1.15,.88); win(k,'x',.75,1.55,.88); door(k,'x',.75,1.2); win(k,'x',.75,1.6,.3)
    shed(k,1.4,.2,1.85,.7,.5,.62,'y','reed',2,2); basket(k,1.6,.45,.1,.18); loww(k,'x',.12,.95,.12,.26); loww(k,'y',.22,.75,.12,.26); loww(k,'y',1.15,1.85,.12,.26)
    jar(k,.4,.42,.1,.3); jar(k,.62,.38,.08,.22); k.box(.3,1.4,0,.5,1.75,.14,'plank')
def mill(k):                                # stone tower mill, lattice sails toward low x
    lathe(k,1.3,1.2,[(.56,0),(.47,1.45)],'sand',24); lathe(k,1.3,1.2,[(.56,1.45),(.5,1.52),(.02,1.98)],'reed',24)
    niche(k,'x',.655,1.3,.12,.36,.12,'timber'); win(k,'x',.71,1.3,.95,.06,.08)
    bar(k,(.42,1.2,1.42),(1.0,1.2,1.5),'timber',.045); c=V((.46,1.2,1.42))
    for i in range(6):
        a=math.pi*i/3+.26; d=V((0,math.cos(a),math.sin(a))); n=V((0,-math.sin(a),math.cos(a))); e=c+d*.9; bar(k,c,e,'wood',.02)
        P=[c+d*.24+n*.02,c+d*.86+n*.02,c+d*.82+n*.32,c+d*.3+n*.2]; col='cloth' if i==1 else 'linen'
        k.mesh([tuple(p+V((t,0,0))) for t in (-.008,.008) for p in P],[(0,1,2,3),(7,6,5,4),(0,4,5,1),(1,5,6,2),(2,6,7,3),(3,7,4,0)],col)
    loww(k,'x',.9,1.9,.12,.24)
    for x,y in ((1.45,.4),(1.68,.42),(1.55,.55)): k.box(x-.1,y-.07,0,x+.1,y+.07,.16,'linen')
    k.box(1.47,.4,.16,1.67,.54,.3,'linen'); cyl(k,.95,.4,0,.09,.2,'stone'); cyl(k,.95,.4,.09,.12,.05,'dark'); basket(k,1.2,.45,.09,.16)
def lumber_camp(k):
    shed(k,.75,.95,1.8,1.8,.75,1.0,'y','reed',2,2); k.box(.75,1.76,.0,1.8,1.84,.7,'plank'); logs(k,.85,1.7,1.2,4,.075)
    logs(k,.95,1.85,.15,3,.085); k.box(.72,.98,.25,.74,1.2,.72,'cloth')
    for x in (.3,.62): bar(k,(x,.5,0),(x,.78,.42),'wood',.022); bar(k,(x,.78,0),(x,.5,.42),'wood',.022)
    disc(k,.46,.64,.4,.075,.66,'x','wood',12); k.box(.2,1.2,0,.5,1.78,.05,'plank'); k.box(.22,1.22,.05,.48,1.76,.1,'plank'); k.box(.2,1.25,.1,.46,1.72,.15,'plank')
    cyl(k,.3,.22,0,.17,.11,'wood',12); bar(k,(.32,.22,.18),(.12,.22,.4),'timber',.014); k.box(.3,.2,.16,.36,.24,.26,'iron')
def mining_camp(k):
    flat(k,.95,1.05,1.88,1.88,0,.78); door(k,'x',1.05,1.6,.12,.38); shed(k,.25,1.15,.95,1.85,.5,.66,'x','reed',2,2); win(k,'x',1.05,1.2,.36,.06,.08)
    cart(k,.2,.45,'iron',.34,.5); k.box(1.32,1.02,.3,1.45,1.04,.72,'cloth')
    for x,y,f in ((.95,.35,'iron'),(1.2,.25,'clay'),(1.2,.52,'iron')): basket(k,x,y,.13,.2,f)
    lathe(k,1.65,.42,[(.3,0),(.24,.14),(.1,.28)],'stone',9); lathe(k,.55,1.5,[(.22,0),(.17,.12),(.05,.24)],'iron',9)
    for t,s in ((.8,.0),(.62,.05)): bar(k,(t,1.02,.0),(t+.12,1.12,.55),'wood',.018); bar(k,(t-.05,1.13,.5),(t+.13,1.09,.55),'iron',.02); bar(k,(t+.13,1.09,.55),(t+.28,1.08,.5),'iron',.02)
def tower(k):
    k.mesh([(x0,y0,z) for z,o in ((0,.0),(.3,.07)) for x0,y0 in ((.03+o,.03+o),(.97-o,.03+o),(.97-o,.97-o),(.03+o,.97-o))],[(3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)],'sand')
    k.box(.11,.11,.29,.89,.89,1.72,'sand'); k.box(.095,.095,.95,.905,.905,1.02,'brick'); k.box(.03,.03,1.72,.97,.97,1.95,'sand'); crn(k,.03,.03,.97,.97,1.95)
    for i in range(4): t=.14+i*.2; k.box(.05,t,1.6,.11,t+.1,1.72,'sand'); k.box(t,.05,1.6,t+.1,.11,1.72,'sand')
    for z in (.55,1.25): k.box(.1,.47,z,.112,.53,z+.22,'dark'); k.box(.47,.1,z,.53,.112,z+.22,'dark')
    k.box(.085,.62,1.08,.105,.82,1.55,'cloth')
def lean(k,ax,a0,a1,at,to,za,zb,c='tile',t=.07):       # mitred arcade roof from the eaves at `at` up to the wall at `to`; a0/a1 = (eaves end, wall end)
    q=[(at,a0[0],za),(to,a0[1],zb),(to,a1[1],zb),(at,a1[0],za)]; k.slab([(u,v,z) if ax=='y' else (v,u,z) for u,v,z in q],t,c)
def town_center(k):
    flat(k,1.15,1.15,3.85,3.85,0,1.45); flat(k,1.6,1.6,3.6,3.6,1.45,1.95); k.box(1.13,1.13,1.28,3.87,3.87,1.36,'brick')
    lathe(k,2.6,2.6,[(.85,1.96),(.85,2.45)],'sand',8); lathe(k,2.6,2.6,[(.92,2.45),(.92,2.52)],'brick',8); dome(k,2.6,2.6,2.52,.8)
    for a in range(8):
        b=math.pi*(a+.5)/4; u,v=2.6+.79*math.cos(b),2.6+.79*math.sin(b); lathe(k,u,v,[(.09,2.03),(.09,2.28),(.05,2.36),(.0,2.39)],'dark',10)
    # market arcades on both front sides, tiled
    arch(k,'y',.3,2.05,.3,.13,0,.78,ops(.42,2.05,3,.2,.42,.2)); arch(k,'y',3.0,3.85,.3,.13,0,.78,[(3.38,.25,.42,.22)]); arch(k,'x',.43,2.95,.3,.13,0,.78,ops(.5,2.9,4,.21,.42,.21))
    lean(k,'y',(.2,1.15),(2.05,2.05),.2,1.15,.82,1.18); lean(k,'y',(3.0,3.0),(3.9,3.9),.2,1.15,.82,1.18); lean(k,'x',(.2,1.15),(2.95,2.95),.2,1.15,.82,1.18)
    # great door block on the sunlit side
    arch(k,'y',2.05,3.0,.16,1.05,0,1.5,[(2.525,.27,.6,.38)],e=1); rim(k,.16,2.05,1.21,3.0,1.5,.1); k.box(.23,2.12,1.49,1.14,2.93,1.512,'mud')
    win(k,'y',.16,2.525,1.14)
    niche(k,'y',.42,2.525,.262,.6,.37,'timber',1)
    # watch and bell turret on the shaded side
    k.box(2.95,.3,0,3.75,1.15,2.08,'sand'); k.box(2.92,.27,2.02,3.78,1.18,2.1,'brick')
    for x in (2.97,3.59):
        for y in (.32,.99): k.box(x,y,2.1,x+.14,y+.14,2.62,'sand')
    k.box(2.93,.28,2.6,3.77,1.17,2.7,'sand'); pyr(k,2.95,.3,3.75,1.15,2.7,.38,'tile',.06); lathe(k,3.35,.72,[(.17,2.22),(.12,2.34),(.1,2.48),(.03,2.55)],'iron')
    win(k,'x',.3,3.35,1.45,.09,.2); win(k,'y',2.95,.72,1.45,.08,.18); door(k,'x',.3,3.35,.15,.42)
    for m in (1.95,2.6,3.25): win(k,'y',1.6,m,1.62); win(k,'x',1.6,m,1.62)
    k.box(.12,2.08,.55,.145,2.23,1.4,'cloth'); k.box(.12,2.82,.55,.145,2.97,1.4,'cloth'); k.box(3.1,.262,.85,3.6,.29,1.32,'cloth')
    for x,y in ((.62,.72),(.65,1.3),(.6,1.85)): jar(k,x,y,.12,.36)
    for x,y in ((.8,1.05),(.75,3.3),(.65,3.6),(1.3,.7),(1.55,.62)): basket(k,x,y,.13,.22)
    for x in (1.9,2.15): jar(k,x,.7,.12,.36)
    k.box(2.4,.55,0,2.8,.85,.3,'rug')
def castle(k):
    C=lambda x0,y0,x1,y1,h:(k.box(x0,y0,0,x1,y1,h,'sand'),crn(k,x0,y0,x1,y1,h))
    C(.35,.7,.75,3.4,1.25); C(.7,.35,3.4,.75,1.25); k.box(.7,3.35,0,3.4,3.7,1.25,'sand'); k.box(3.35,.7,0,3.7,3.4,1.25,'sand')
    def rt(x,y,r,h): lathe(k,x,y,[(r+.08,0),(r,.35),(r,h-.2),(r+.06,h-.12),(r+.06,h)],'sand',26); lathe(k,x,y,[(r+.02,h*.55),(r+.02,h*.55+.08)],'brick',26); rcrn(k,x,y,r+.06,h)
    rt(.6,.6,.48,1.85); rt(.6,3.4,.44,1.75); rt(3.4,.6,.44,1.75); rt(3.4,3.4,.44,2.1)
    # keep
    k.box(1.55,1.55,0,3.35,3.35,2.75,'sand'); k.box(1.48,1.48,2.6,3.42,3.42,2.78,'sand'); k.box(1.53,1.53,1.9,3.37,3.37,1.98,'brick'); crn(k,1.48,1.48,3.42,3.42,2.78)
    for x,y in ((1.6,1.6),(3.3,1.6),(1.6,3.3),(3.3,3.3)): k.box(x-.24,y-.24,0,x+.24,y+.24,3.05,'sand'); crn(k,x-.24,y-.24,x+.24,y+.24,3.05,h=.12)
    lathe(k,2.45,2.45,[(.62,2.77),(.62,3.05)],'sand',8); dome(k,2.45,2.45,3.05,.56)
    for m in (2.05,2.45,2.85): win(k,'y',1.55,m,2.12,.09,.2,1); win(k,'x',1.55,m,2.12,.09,.2,1)
    for m in (2.2,2.7): win(k,'y',1.55,m,1.5,.05,.18); win(k,'x',1.55,m,1.5,.05,.18)
    # gatehouse on the sunlit side
    for y in (1.17,2.35): k.box(.1,y,0,.9,y+.5,1.75,'sand'); crn(k,.1,y,.9,y+.5,1.75); k.box(.09,y+.22,.9,.11,y+.28,1.15,'dark')
    arch(k,'y',1.67,2.35,.18,.6,0,1.5,[(2.01,.27,.55,.36)],e=1); crn(k,.18,1.68,.78,2.34,1.5)
    niche(k,'y',.32,2.01,.262,.55,.35,'timber',1)
    k.box(.07,1.24,1.18,.095,1.6,1.7,'cloth'); k.box(.07,2.42,1.18,.095,2.78,1.7,'cloth'); k.box(1.75,.32,.45,2.15,.345,1.15,'cloth')
    for m in (1.4,2.5): k.box(m,.34,.6,m+.05,.352,.85,'dark')
    for m in (1.1,3.0): k.box(.34,m,.6,.352,m+.05,.85,'dark')
def town_center0(k):
    flat(k,1.55,1.65,3.85,3.85,0,1.0,'mud',.08); flat(k,2.55,2.55,3.85,3.85,1.0,1.7,'mud',.08)
    for t in (1.8,2.2,2.6,3.0,3.4): bar(k,(1.42,t+.1,.9),(1.57,t+.1,.9),'timber',.035); bar(k,(t,1.52,.9),(t,1.67,.9),'timber',.035)
    for t in (2.8,3.2,3.6): bar(k,(2.43,t,1.58),(2.57,t,1.58),'timber',.035); bar(k,(t,2.43,1.58),(t,2.57,1.58),'timber',.035)
    door(k,'x',1.65,1.95,.17,.46); niche(k,'y',2.55,3.2,.14,1.4,.14,'timber',0,1.01); win(k,'x',2.55,3.2,1.25)
    k.box(1.75,2.0,1.012,2.35,2.6,1.03,'reed'); jar(k,2.3,3.5,.12,.34,1.01); jar(k,2.05,3.6,.1,.28,1.01); basket(k,1.8,3.5,.13,.2,'hay',1.01)
    # open working sheds
    shed(k,.35,1.95,1.5,3.75,.72,.92,'x','reed',2,4); shed(k,2.35,.75,3.75,1.62,.7,.88,'y','reed',3,2)
    for y in (2.2,2.45): jar(k,.8,y,.13,.38)
    basket(k,1.1,2.35,.14,.24); basket(k,.75,2.85,.14,.24,'clay'); k.box(.75,3.1,0,1.15,3.6,.28,'plank'); k.box(.8,3.2,.28,1.1,3.5,.36,'linen')
    logs(k,2.5,3.3,1.0,3,.075,'wood'); barrel(k,3.55,1.1,.12,.3)
    # wooden lookout
    x0,y0,x1,y1=1.35,.35,2.05,1.05
    for x in (x0,x1):
        for y in (y0,y1): bar(k,(x+(x-1.7)*.3,y+(y-.7)*.3,0),(x,y,1.75),'wood',.045); k.post(x,y,2.3,'wood',.035,1.75)
    k.box(x0-.12,y0-.12,1.7,x1+.12,y1+.12,1.78,'plank'); rim(k,x0-.1,y0-.1,x1+.1,y1+.1,1.78,.24,.03,'reed'); pyr(k,x0,y0,x1,y1,2.28,.34,'reed',.18)
    for a,b in (((1.3,.28,.5),(1.37,1.05,1.3)),((1.3,1.12,.5),(1.37,.35,1.3)),((1.28,.29,.5),(2.05,.35,1.3)),((2.12,.29,.5),(1.35,.35,1.3))): bar(k,a,b,'wood',.025)
    for v in (.58,.8): bar(k,(.98,v,0),(1.24,v,1.85),'wood',.022)
    for i in range(1,9): f=i/9; bar(k,(.98+.26*f,.57,1.85*f),(.98+.26*f,.81,1.85*f),'wood',.016)
    k.box(1.42,.2,1.28,1.98,.225,1.74,'cloth') ; k.box(.262,2.3,.3,.28,2.5,.66,'cloth')
    # yard: oven, well, mud walls
    lathe(k,.75,1.35,[(.28,0),(.28,.12),(.24,.27),(.14,.38),(.04,.42)],'mud'); niche(k,'x',1.08,.75,.09,.09,.08,'dark')
    for ax,a0,a1,at in (('y',.1,1.0,.1),('y',1.45,1.85,.1),('x',.22,1.05,.1)): loww(k,ax,a0,a1,at,.26,'mud')
    lathe(k,.6,.6,[(.23,0),(.23,.24)],'stone'); lathe(k,.6,.6,[(.16,.24),(.16,.245)],'dark'); k.post(.36,.6,.72,'wood',.025); k.post(.84,.6,.72,'wood',.025); k.box(.33,.58,.7,.87,.62,.75,'wood')
def cross(k,x,y,z,h=.3): k.post(x,y,z+h,'iron',.02,z); k.box(x-.018,y-.09,z+h*.58,x+.018,y+.09,z+h*.58+.036,'iron')
def drum(k,x,y,z,r,h,c='lead',n=8,ball=True):
    lathe(k,x,y,[(r,z),(r,z+h)],'sand',n); lathe(k,x,y,[(r+.05,z+h),(r+.05,z+h+.05)],'brick',n); dome(k,x,y,z+h+.05,r*.94,c,r*.8,ball)
    for a in range(n): b=2*math.pi*(a+.5)/n; q=r*math.cos(math.pi/n); lathe(k,x+q*math.cos(b),y+q*math.sin(b),[(r*.13,z+h*.2),(r*.13,z+h*.6),(r*.07,z+h*.78),(0,z+h*.84)],'dark',10)
def byzantines(k):
    # cross-in-square church at the back, narthex in front of it on the sunlit side
    k.box(1.3,.95,0,2.85,2.6,.95,'sand'); k.box(1.28,.93,.42,2.87,2.62,.5,'brick'); k.box(1.28,.93,.78,2.87,2.62,.84,'brick'); k.slab([(1.24,.89,1.0),(2.91,.89,1.0),(2.91,2.66,1.0),(1.24,2.66,1.0)],.06,'tile')
    k.gable(1.29,1.42,2.86,2.13,1.35,.24,'x','tile','sand',.05); k.box(1.29,1.42,.99,2.86,2.13,1.35,'sand'); k.gable(1.72,.94,2.43,2.61,1.35,.24,'y','tile','sand',.05); k.box(1.72,.94,.99,2.43,2.61,1.35,'sand')
    drum(k,2.075,1.775,1.35,.44,.5,ball=False); cross(k,2.075,1.775,1.35+.55+.05+.35)
    for x,y in ((1.5,1.18),(1.5,2.37)): drum(k,x,y,.99,.19,.27,ball=False)
    niche(k,'y',1.29,1.775,.13,1.2,.13,'dark',0,1.05); niche(k,'x',.94,2.075,.13,1.2,.13,'dark',0,1.05)
    for m in (1.55,2.075,2.6): niche(k,'x',.95,m,.13,.52,.13,'brick',0,.12,.008); win(k,'x',.95,m,.3,.07,.22)
    arch(k,'y',1.05,2.5,.92,.1,0,.6,ops(1.1,2.45,3,.16,.32,.16)); k.box(1.02,1.05,0,1.3,1.13,.6,'sand'); k.box(1.02,2.42,0,1.3,2.5,.6,'sand')
    k.slab([(.85,.99,.68),(1.3,.99,.82),(1.3,2.56,.82),(.85,2.56,.68)],.06,'tile'); door(k,'y',1.3,1.775,.15,.42)
    # walled court with cell wing, gate, well
    flat(k,.15,2.2,.8,2.85,0,.8); door(k,'x',2.2,.48,.12,.4); win(k,'y',.15,2.5,.4)
    arch(k,'y',1.3,1.85,.12,.14,0,.66,[(1.575,.16,.32,.16)]); k.slab([(.06,1.26,.68),(.32,1.26,.68),(.32,1.89,.68),(.06,1.89,.68)],.05,'tile')
    loww(k,'y',.12,1.3,.14,.34); loww(k,'y',1.85,2.2,.14,.34); loww(k,'x',.24,2.85,.12,.34); loww(k,'y',.22,.95,2.75,.34)
    lathe(k,.6,.8,[(.17,0),(.17,.2)],'stone'); lathe(k,.6,.8,[(.11,.2),(.11,.205)],'dark')
    for x,y in ((1.3,.5),(2.3,.5)): k.post(x,y,.45,'timber',.03); sphere(k,x,y,.6,.2,'vine',None,.22)
    k.box(1.65,.35,0,2.0,.65,.1,'stone'); k.box(1.68,.38,.1,1.97,.62,.17,'vine')
    k.box(.12,2.62,.25,.145,2.8,.75,'cloth'); k.box(2.25,.915,.32,2.42,.945,.75,'cloth')
def saracens(k):
    # prayer hall along the far right side, madrasa cells along the far left, arcaded court between
    flat(k,1.75,.2,2.85,2.85,0,1.05); flat(k,.2,2.1,1.75,2.85,0,.9)
    k.box(1.62,.95,0,1.8,1.95,1.45,'sand'); niche(k,'y',1.62,1.45,.3,.72,.42,'dark',1,0); niche(k,'y',1.6,1.45,.15,.36,.15,'timber',1,0,.012); rim(k,1.62,.95,1.8,1.95,1.45,.06,.05)
    k.box(1.95,.98,1.05,2.8,1.92,1.25,'sand'); drum(k,2.37,1.45,1.25,.4,.22,'dome')
    arch(k,'y',.25,.95,1.45,.1,0,.72,ops(.25,.95,2,.13,.36,.17),e=1); k.box(1.4,.2,.72,1.75,.95,.8,'mud'); k.box(1.45,.2,0,1.75,.25,.72,'sand')
    arch(k,'x',.25,1.62,1.78,.1,0,.68,ops(.25,1.6,4,.13,.34,.16),e=1); k.box(.2,1.73,.68,1.62,2.1,.76,'mud'); k.box(.2,1.78,0,.25,2.1,.68,'sand')
    for m in (2.05,2.3,2.6): win(k,'x',.2,m,.42,.07,.2,1)
    # short round minaret at the near left end
    x,y=.5,2.5; lathe(k,x,y,[(.24,.8),(.21,1.75),(.3,1.85),(.3,1.92)],'sand'); lathe(k,x,y,[(.235,1.2),(.235,1.28)],'brick')
    n=8; [lathe(k,x+.27*math.cos(a*math.pi/6),y+.27*math.sin(a*math.pi/6),[(.02,1.92),(.02,2.06)],'sand',6) for a in range(12)]; lathe(k,x,y,[(.14,1.92),(.14,2.3)],'sand'); dome(k,x,y,2.3,.14,'dome',.17); niche(k,'y',.36,2.5,.05,2.14,.05,'dark',1,1.95)
    # court wall with gate, pool, tree
    loww(k,'y',.12,2.1,.12,.32); loww(k,'x',.22,.6,.12,.32); loww(k,'x',1.15,1.75,.12,.32)
    arch(k,'x',.55,1.2,.1,.14,0,.78,[(.875,.17,.34,.2)],e=1); rim(k,.55,.1,1.2,.24,.78,.05,.04)
    lathe(k,.95,1.05,[(.26,0),(.26,.14)],'stone',8); lathe(k,.95,1.05,[(.2,.14),(.2,.145)],'dark',8); lathe(k,.95,1.05,[(.05,.14),(.04,.26),(.1,.32)],'stone',10)
    k.post(.42,.65,.5,'timber',.03); sphere(k,.42,.65,.66,.22,'vine',None,.24)
    k.box(.17,2.62,.2,.195,2.8,.72,'cloth'); k.box(2.68,.17,.32,2.82,.195,.9,'cloth')
def dock(k):
    def pile(x,y,h=.36): cyl(k,x,y,0,h,.055,'timber',10)
    def deck(x0,y0,x1,y1): k.box(x0,y0,.28,x1,y1,.34,'plank'); k.box(x0,y0+.03,.2,x1,y0+.1,.28,'timber'); k.box(x0+.03,y0+.11,.2,x0+.1,y1,.28,'timber')
    deck(1.0,1.0,2.9,2.9); deck(.1,1.75,.995,2.35); deck(1.75,.1,2.35,.995)
    for x in (1.06,1.65,2.25,2.84):
        for y in (1.06,1.65,2.25,2.84): pile(x,y,.28)
    for y in (1.72,2.38):
        for x in (.14,.6): pile(x,y,.5)
    for x in (1.72,2.38):
        for y in (.14,.6): pile(x,y,.5)
    z=.34; k.box(1.65,1.75,z,2.8,2.8,z+.7,'sand'); flat(k,1.65,1.75,2.8,2.8,z+.7,z+.85) ; k.box(2.15,2.05,z+.85,2.8,2.8,z+1.4,'sand') ; k.gable(2.15,2.05,2.8,2.8,z+1.4,.25,'x','tile','sand',.1)
    niche(k,'x',1.75,2.35,.16,z+.42,.16,'brick',0,z,.008); niche(k,'x',1.75,2.35,.12,z+.42,.12,'timber',0,z,.02); win(k,'x',1.75,1.9,z+.35); win(k,'y',2.15,2.45,z+1.05); arch(k,'y',1.8,2.75,1.3,.08,z,z+.62,ops(1.8,2.75,2,.18,z+.3,.18)); k.slab([(1.22,1.74,z+.66),(1.65,1.74,z+.8),(1.65,2.82,z+.8),(1.22,2.82,z+.66)],.05,'tile')
    # crane, jib over the water
    k.post(1.3,1.25,z+1.35,'wood',.05,z); bar(k,(1.3,1.25,z+1.25),(.55,.75,z+1.45),'wood',.035); bar(k,(1.3,1.25,z+.6),(.85,.95,z+1.33),'wood',.025); bar(k,(1.3,1.25,z+1.25),(1.5,1.4,z+.45),'wood',.02); bar(k,(1.3,1.25,z+1.25),(1.0,1.42,z),'wood',.025); bar(k,(.6,.78,z+1.4),(.6,.78,z+.75),'linen',.01); k.box(.49,.67,z+.5,.71,.89,z+.72,'wood')
    disc(k,1.3,1.18,z+.5,.14,.06,'y','timber',12)
    # nets on a rack, barrels, crates
    k.post(1.85,1.12,z+.55,'wood',.022,z); k.post(2.7,1.12,z+.55,'wood',.022,z); k.box(1.8,1.11,z+.5,2.75,1.13,z+.53,'wood'); k.box(1.92,1.105,z+.12,2.62,1.115,z+.5,'reed')
    for x,y in ((2.55,1.45),(2.72,1.3),(2.72,1.55)): barrel(k,x,y,.1,.27,z)
    k.box(.3,1.9,z,.55,2.15,z+.2,'wood'); basket(k,.75,2.1,.11,.16,'linen',z); k.box(1.9,.3,z,2.15,.55,z+.2,'wood'); jar(k,2.0,.75,.09,.28,z)
    k.box(2.125,2.14,z+.95,2.145,2.32,z+1.33,'cloth'); k.box(2.5,1.72,z+.12,2.72,1.745,z+.62,'cloth')

STYLE="Byzantine and Middle Eastern around 1200: weathered dusty ochre sandstone and mud plaster with patches and bands of worn red-brown brick, flat mud-plastered roofs with low parapets, reed mats, sparse low clay-tiled roofs with moss, sun-bleached linen, old grey timber; muted and dusty, no crescents, no crosses, no lettering"
SHEETS=dict(
  east_war=[("east_barracks",barracks,3,"barracks, two wings with arcades below and small arched windows above, flat mud roofs with parapets, a square crenellated corner tower, three straw training dummies and a spear rack standing free in the open transparent yard, low broken stone wall"),
    ("east_archery_range",archery_range,3,"archery range, low hall with pointed arches and a small tower, three round straw targets with pale rings and arrows on wooden easels, bow rack and arrow baskets standing free in the open transparent yard"),
    ("east_stable",stable,3,"stable, open arched stalls under a sloping clay tile roof, two-storey groom's house, reed-mat hay shelter, one realistic brown horse standing in the open transparent yard, stone water trough, hay heaps, plank fence"),
    ("east_siege_workshop",siege_workshop,3,"siege workshop, big open timber shed with clay tile roof, a half-built wooden catapult with throwing arm, rope bundle and spoked wheels standing in front, stacked squared beams, workbench, stone balls, small plastered store room; all cloth banners in all four cells are violet-magenta with red and blue equally strong (#FF00FF), not pink, not crimson, each hanging from a thin wooden rod with soft vertical folds; plaster in all four cells is old and weathered: rain streaks, grey-brown stains rising from the ground, worn patches of brick, chipped edges, dusty roofs, muted sand colour")],
)
SHEETS['east_work']=[("east_blacksmith",blacksmith,3,"blacksmith's forge, squat stone and brick workshop with a very large tapering soot-blackened brick chimney, porch with clay tile roof over a black iron anvil on a stump, stone hearth with dull glowing embers and quench barrel, reed-roofed bench with iron bars, heap of charcoal"),
    ("east_market",market,3,"market, stone gateway with a tall pointed arch and low flat-roofed shops behind four open stalls with faded striped and plain cloth awnings, clay jars, baskets of fruit and grain, folded rugs; one awning is the flat magenta player cloth"),
    ("east_barracks0",barracks0,3,"early plain timber barracks, long hall of weathered grey vertical planks with a dry reed thatch roof, open bunk shed with reed roof, low stake palisade, two straw training dummies, spear rack and banner pole standing free in the open transparent yard"),
    ("east_pasture",pasture,3,"fenced paddock, only thin weathered rail fences around a large fully transparent empty yard, small flat-roofed mud barn in the back corner, reed shelter over hay, stone water trough, open gate, no animals")]
SHEETS['east_homes']=[("east_hut0",hut0,2,"poor one-room hut of cracked mud brick with a flat mud roof and projecting roof poles, small ragged reed lean-to, round clay bread oven, broken low mud yard walls, reed mat drying on the roof"),
    ("east_hut1",hut1,2,"poor low cottage of rubble stone and mud with a ragged reed-thatched gable roof, tiny side room with reed roof, reed screen fence, washing line with one flat magenta cloth, a few clay jars"),
    ("east_house0",house0,2,"well-kept two-storey family house of ochre plaster and brick patches, flat roof terraces with parapets, outside stone stair, wooden pergola covered in grape vine, clay jars, rug on the upper roof"),
    ("east_house1",house1,2,"well-kept family house with a low-pitched mossy clay tile roof, two brick arches at the ground floor, wooden balcony with a flat magenta cloth hung over the rail, low garden wall, reed-roofed corner")]
SHEETS['east_land']=[("east_mill",mill,2,"round tower windmill of dusty ochre stone with a conical reed cap and six large triangular sails of patched linen on thin wooden spars, one sail flat magenta, grain sacks, millstone, low wall"),
    ("east_lumber_camp",lumber_camp,2,"lumber camp, open timber shed with sloping reed-mat roof over a big pile of logs, second log pile, sawhorse with a log, stacked planks, chopping block with an axe"),
    ("east_mining_camp",mining_camp,2,"mining camp, small flat-roofed stone hut with reed lean-to, two-wheeled wooden cart full of dark ore, wicker baskets of ore and red copper stone, pickaxes leaning on the wall, heap of rubble"),
    ("east_tower",tower,1,"slender square stone watch tower with battered base, one worn brick band, narrow arrow slits, corbelled crenellated top with a solid stone floor")]
SHEETS.update(
  east_town=[("east_town_center",town_center,4,"grand town hall of ochre sandstone with worn brick bands, flat mud-plastered terraces, an eight-sided drum with small arched windows carrying one large weathered dull turquoise dome with a plain ball finial, open market arcades with round arches and mossy clay tile lean-to roofs on both front sides with jars, baskets and folded rugs beneath, tall pointed-arch entrance block, square bell turret with open belfry and low tile roof; seen through the arches the ground is transparent")],
  east_castle=[("east_castle",castle,4,"massive castle of weathered dusty ochre sandstone, high square keep with corner turrets and a small dull lead-grey-turquoise dome with a plain ball finial, crenellated curtain walls, four round corner towers with a worn brick band, twin-towered gatehouse with a pointed arch and heavy timber doors, narrow arrow slits, stained masonry")],
  east_town0=[("east_town_center0",town_center0,4,"early simple town hall of plain cracked mud brick with flat mud roofs and projecting roof poles, open working sheds on rough posts with reed-mat roofs over jars, baskets, sacks and logs, wooden lookout tower with ladder and small reed roof, stone well with a wooden beam, round clay oven, low crumbling mud yard walls; the yard is fully transparent")])
SHEETS.update(
  byzantines_monastery=[("byzantines_monastery",byzantines,3,"Byzantine monastery church, walls of ochre stone banded with thin worn red-brown brick, one larger and two small lead-grey domes on eight-sided drums with arched windows, one small plain cross on the large dome, low mossy clay tile roofs, arcaded porch, walled garden court with arched gate, well and two small round-crowned olive trees; the court ground is fully transparent")],
  saracens_monastery=[("saracens_monastery",saracens,3,"mosque and small madrasa of dusty ochre plaster and sandstone, pointed arches with muted brick voussoirs, tall pointed entrance portal, one weathered dull turquoise dome with a plain ball finial, one short round minaret with a small balcony and tiny cap with a plain ball, flat mud roofs with parapets, arcaded court with an eight-sided stone fountain and a small tree, low wall with a pointed gate; no crescent; the court ground is fully transparent")],
  east_dock=[("east_dock",dock,3,"dock house of ochre stone with a clay tile roof and arched porch on a weathered plank jetty standing on round dark wooden piles, wooden crane with a hanging crate, fishing net drying on a rack, barrels, crates and jars; the piles end cleanly at the bottom and everything between and below them is fully transparent, no water")])
# --- embassy ----------------------------------------------------------------------------------------------------------------
def embassy(k):                                         # court house behind one great portal, arcaded wings, awning
    flat(k,.75,.62,1.88,1.88,0,.8); k.box(.72,.59,.62,1.9,1.9,.67,'brick')
    k.box(.55,.85,0,.8,1.6,1.4,'sand'); k.box(.52,.82,1.3,.83,1.63,1.37,'brick'); rim(k,.55,.85,.8,1.6,1.4,.1,.05); niche(k,'y',.55,1.225,.24,.75,.34,'brick',1,0,.008); niche(k,'y',.55,1.225,.19,.72,.3,'dark',1,0,.02); k.box(.525,1.1,0,.56,1.35,.45,'timber')
    for u in (.93,1.52): k.box(.53,u-.03,.05,.56,u+.03,1.25,'brick')
    flat(k,1.15,1.05,1.86,1.86,.8,1.22); [win(k,'x',1.05,u,.92,.07,.14,1) for u in (1.35,1.65)]; niche(k,'y',.75,1.75,.07,.4,.09,'dark',1,.28); niche(k,'y',.75,.73,.06,.4,.09,'dark',1,.28)
    for u in (.98,1.32,1.66): niche(k,'x',.62,u,.13,.34,.16,'dark',1,.02)
    shed(k,.95,.3,1.7,.6,.5,.6,'y','linen',3,2,.05); k.box(1.05,.33,0,1.6,.56,.05,'rug'); envoy(k); k.box(.1,1.1,0,.55,1.35,.012,'rug'); chest(k,.35,.5); chest(k,.55,.22,0,.16,.24); jar(k,.42,1.6,.08,.24)
SHEETS['east_embassy']=[("east_embassy",embassy,2,"noble guest house of dusty ochre stone banded with worn brick, one tall portal block with a deep pointed arch niche and a wooden door inside, low flat-roofed wings with pointed blind arches, small upper room, light bleached linen awning on posts over a rug and cushions at the side, dull red carpet to the door, no dome, no tower; on each side of the front a tall pole with one long narrow flat magenta banner, two closed gift chests in the forecourt; a dignified guest house for foreign envoys, no religious signs, no chimney, no workshop clutter")]
def gun_tower(k):                                       # low eight-sided gun tower
    for P,c in (([(0,.54),(.36,.47)],'sand'),([(.36,.46),(.94,.45)],'sand'),([(.5,.475),(.57,.475)],'brick'),([(.94,.49),(1.0,.49)],'brick'),([(1.0,.52),(1.14,.52)],'sand')): kit.lathe(k,.5,.5,P,c,8,.5)
    breastwork(k,.5,.5,.5,1.14,'sand')
    for a in ('x','y'): gun(k,a,.03,.5,1.24); port(k,a,.085,.5,.76,c='brick')
    k.mesh([(.09,.225,.58),(.225,.09,.58),(.225,.09,.93),(.09,.225,.93)],[(0,1,2,3)],'cloth')
def keep(k):                                            # the watch tower grown up: twice stepped, machicolated
    k.mesh([(x0,y0,z) for z,o in ((0,.0),(.42,.07)) for x0,y0 in ((.02+o,.02+o),(.98-o,.02+o),(.98-o,.98-o),(.02+o,.98-o))],[(3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)],'sand')
    k.box(.1,.1,.41,.9,.9,1.9,'sand'); k.box(.085,.085,.9,.915,.915,.98,'brick'); k.box(.085,.085,1.5,.915,.915,1.58,'brick')
    for i in range(6): t=.1+i*.15; k.box(.03,t,1.78,.1,t+.07,1.92,'sand'); k.box(t,.03,1.78,t+.07,.1,1.92,'sand')
    k.box(.02,.02,1.92,.98,.98,2.16,'sand'); crn(k,.02,.02,.98,.98,2.16,s=.13,h=.16)
    k.box(.24,.24,2.16,.76,.76,2.62,'sand'); k.box(.23,.23,2.44,.77,.77,2.5,'brick'); k.box(.19,.19,2.62,.81,.81,2.74,'sand'); crn(k,.19,.19,.81,.81,2.74,s=.12,h=.14)
    for a in ('x','y'): win(k,a,.24,.5,2.24,.06,.1,1); win(k,a,.1,.28,1.12,.04,.18); win(k,a,.1,.28,.52,.04,.16)
    k.box(.07,.52,1.02,.09,.76,1.72,'cloth'); k.box(.52,.07,1.02,.76,.09,1.72,'cloth')
SHEETS['east_towers']=[("east_bombard_tower",gun_tower,1,"squat eight-sided gun tower of weathered dusty ochre sandstone with very thick walls on a leaning base, two worn brick bands, flat solid stone gun platform on top behind broad low merlons, two short thick dark iron bombards looking out through the gaps, one to the lower left and one to the lower right, one round black gun port in a brick ring under each, one clean magenta banner on the near face"),
    ("east_keep",keep,1,"strong tall square keep of weathered dusty ochre sandstone with leaning base, two worn brick bands, heavy corbelled crenellated top, a second smaller crenellated tower stage standing on it with a pointed arched window in each face, solid stone floors on top, narrow arrow slits, two long clean magenta banners")]
# --- buildings of single peoples --------------------------------------------------------------------------------------------
COL.update(slab=(.30,.27,.24))
def bale(k,x,y,z=0,c='linen',a=.24,b=.18,h=.16): k.box(x,y,z,x+a,y+b,z+h,c); [k.box(x+a*u,y-.008,z-.001,x+a*u+.02,y+b+.008,z+h+.008,'timber') for u in (.25,.68)]
def caravanserai(k):                                    # road inn: blind walls with round buttresses, one great portal, arcaded court
    H=.48; L=.84
    k.box(.24,.24,0,.38,1.35,H,'sand'); k.box(.24,2.15,0,.38,2.76,H,'sand'); k.box(.38,.24,0,2.76,.38,H,'sand'); crn(k,.24,.24,.38,1.35,H,h=.11,t=.06); crn(k,.24,2.15,.38,2.76,H,h=.11,t=.06); crn(k,.38,.24,2.76,.38,H,h=.11,t=.06)
    for q in ((.22,.22,.24,1.35),(.22,2.15,.24,2.76),(.24,.22,2.76,.24)): k.box(*q[:2],.36,*q[2:],.41,'brick')
    # lodging ranges at the back, pointed arcades to the court
    arch(k,'y',.38,2.3,2.26,.12,0,L,ops(.42,2.26,4,.165,.36,.24),e=1); arch(k,'x',.38,2.38,2.26,.12,0,L,ops(.42,2.26,4,.165,.36,.24),e=1)
    k.box(2.64,.24,0,2.76,2.76,L,'sand'); k.box(.24,2.64,0,2.64,2.76,L,'sand'); k.box(2.38,.3,0,2.64,.42,L,'sand'); k.box(.3,2.38,0,.42,2.64,L,'sand')
    flat(k,2.22,.28,2.78,2.78,L,L+.07); flat(k,.28,2.22,2.22,2.78,L,L+.07); k.box(2.2,.38,L-.06,2.26,2.26,L,'brick'); k.box(.38,2.2,L-.06,2.2,2.26,L,'brick')
    def rt(x,y,r,h): lathe(k,x,y,[(r+.05,0),(r,.2),(r,h)],'sand',22); lathe(k,x,y,[(r+.015,h-.2),(r+.015,h-.14)],'brick',22); lathe(k,x,y,[(r+.04,h),(r+.04,h+.06),(r*.7,h+.12),(.02,h+.16)],'sand',22)
    for x,y,h in ((.3,.3,.66),(2.7,.3,.98),(.3,2.7,.98),(2.7,2.7,.98)): rt(x,y,.22,h)
    for u in (1.1,1.9): rt(u,.24,.12,.52)
    # portal block
    arch(k,'y',1.3,2.2,.04,.36,0,1.3,[(1.75,.29,.5,.42)],e=1); k.box(.04,1.3,1.299,.4,2.2,1.36,'sand'); k.box(.02,1.28,1.2,.42,2.22,1.26,'brick'); crn(k,.04,1.3,.4,2.2,1.36,h=.11)
    for a,b in ((1.34,1.41),(2.09,2.16)): k.box(.02,a,.1,.05,b,1.12,'brick')
    k.box(.02,1.41,1.05,.05,2.09,1.12,'brick'); niche(k,'y',.36,1.75,.28,.5,.4,'timber',1); niche(k,'y',.335,1.75,.13,.34,.18,'dark',1)
    # court: well, bales, awning
    lathe(k,1.25,1.25,[(.2,0),(.2,.22)],'stone'); lathe(k,1.25,1.25,[(.13,.22),(.13,.225)],'dark'); k.post(1.03,1.25,.6,'wood',.028); k.post(1.47,1.25,.6,'wood',.028); k.box(1.0,1.225,.58,1.5,1.275,.63,'wood'); bar(k,(1.25,1.25,.58),(1.25,1.25,.3),'linen',.01)
    for x,y,z,c in ((1.72,1.0,0,'linen'),(1.74,.78,0,'rug'),(1.74,.89,.161,'linen'),(1.9,1.6,0,'rug'),(1.62,1.62,0,'linen'),(1.76,1.61,.161,'linen')): bale(k,x,y,z,c)
    for x,y in ((1.7,1.35),(1.88,1.32),(.8,1.45)): jar(k,x,y,.09,.27)
    k.box(.2,.72,.04,.222,1.0,.42,'cloth'); k.box(.2,2.3,.04,.222,2.46,.42,'cloth'); k.box(1.34,.2,.03,1.66,.222,.42,'cloth'); k.box(.012,1.66,.95,.03,1.84,1.28,'cloth'); bale(k,.0,1.02,0,'linen')
def cone(k,x,y,z,r,h,n=12): lathe(k,x,y,[(r*1.16,z),(r*1.16,z+.05),(.02,z+h)],'slab',n); lathe(k,x,y,[(.025,z+h-.04),(.045,z+h+.03),(.01,z+h+.1)],'sand',8)
def fortified_church(k):                                # Georgian church: cross of high gables, drum under a stone cone, battlemented court
    k.box(.98,.98,0,2.72,2.72,.1,'sand'); k.box(1.1,1.1,.1,2.6,2.6,.82,'sand')
    k.mesh([(x,y,z) for z,a in ((.82,-.06),(.87,-.06),(1.02,.3)) for x,y in ((1.1+a,1.1+a),(2.6-a,1.1+a),(2.6-a,2.6-a),(1.1+a,2.6-a))],[(3,2,1,0)]+[(j+i,j+(i+1)%4,j+4+(i+1)%4,j+4+i) for j in (0,4) for i in range(4)]+[(8,9,10,11)],'slab')
    for a in ('x','y'):
        q=(1.02,1.5,2.68,2.2) if a=='x' else (1.5,1.02,2.2,2.68); k.box(*q[:2],.1,*q[2:],1.3,'sand'); k.gable(*q,1.3,.36,a,'slab','sand',.05,.06)
        f='y' if a=='x' else 'x'; niche(k,f,1.02,1.85,.24,.98,.24,'mud',0,.1,.012); niche(k,f,1.005,1.85,.075,1.0,.075,'dark',0,.76,.012)   # tall blind arch with a slim window
        for m in (1.28,2.42): niche(k,f,1.1,m,.11,.52,.11,'mud',0,.14,.01); niche(k,f,1.09,m,.04,.44,.04,'dark',0,.24,.01)
    niche(k,'y',1.0,1.85,.15,.42,.15,'timber',0,.1,.02)
    lathe(k,1.85,1.85,[(.43,1.5),(.43,1.66),(.38,1.68),(.38,2.2),(.43,2.24),(.43,2.28)],'sand',12)
    for i in range(12): b=2*math.pi*(i+.5)/12; q=.38*math.cos(math.pi/12); lathe(k,1.85+q*math.cos(b),1.85+q*math.sin(b),[(.045,1.76),(.045,2.06),(.025,2.12),(0,2.14)],'dark',8)
    cone(k,1.85,1.85,2.28,.43,.72)
    # court wall, gate under the bell tower
    for q in ((.2,.2,.34,.62),(.2,1.3,.34,2.8),(.34,.2,2.8,.34),(2.66,.34,2.8,2.8),(.34,2.66,2.66,2.8)): k.box(*q[:2],0,*q[2:],.44,'sand'); crn(k,*q,.44,s=.12,h=.11,t=.06)
    arch(k,'y',.62,1.3,.1,.62,0,1.02,[(.96,.17,.36,.17)]); k.box(.06,.58,.98,.76,1.34,1.05,'brick')
    for x in (.12,.58):
        for y in (.64,1.16): k.box(x,y,1.05,x+.12,y+.12,1.4,'sand')
    lathe(k,.41,.96,[(.13,1.14),(.1,1.24),(.07,1.34),(.02,1.38)],'iron'); k.box(.08,.6,1.4,.74,1.32,1.47,'sand'); pyr(k,.1,.62,.72,1.3,1.47,.44,'slab',.07)
    lathe(k,2.73,.27,[(.24,0),(.21,.2),(.21,.66)],'sand',20); rcrn(k,2.73,.27,.22,.66,h=.11)
    k.box(.075,.64,.52,.095,.74,.95,'cloth'); k.box(.075,1.18,.52,.095,1.28,.95,'cloth'); k.box(1.3,.17,.06,1.6,.195,.42,'cloth'); k.box(.99,2.3,.3,1.01,2.55,.74,'cloth')
SHEETS['east_caravanserai']=[("east_caravanserai",caravanserai,3,"caravanserai, a fortified road inn seen from above: low broad square of blind dusty ochre stone walls with worn brick bands and small battlements, stout round buttresses on the corners, one tall portal block with a huge deep pointed arch and a wooden gate inside, in the middle a wide open court with pointed arcades along the two rear ranges under flat mud roofs, round stone well with a wooden crossbeam, tied cloth bales in undyed linen and dull red, clay jars; no dome, no high tower, no animals; the floor of the court is open and fully transparent")]
SHEETS['east_fortified_church']=[("east_fortified_church",fortified_church,3,"fortified Georgian church: tall cross-shaped church of finely cut warm honey-grey stone blocks with high gables, slender blind arches and slim dark windows, roofs of grey-brown stone slabs, over the crossing a tall twelve-sided drum with slim windows under a steep pointed conical stone roof, around it a low battlemented court wall with a small gate tower to the lower left whose open top floor holds a bronze bell under a pyramid stone roof, small round wall turret on the right corner; no round dome, no clay tiles, no brick on the church; the court is open and fully transparent")]
# --- places of learning -----------------------------------------------------------------------------------------------------
def university(k):                                      # house of wisdom: great round observatory of three arcaded storeys, reading galleries, pool
    x,y=1.95,1.95; lathe(k,x,y,[(.95,0),(.95,.1),(.88,.12),(.88,1.5),(.94,1.53),(.94,1.62)],'sand',40)
    for z in (.56,1.03): lathe(k,x,y,[(.885,z),(.91,z+.01),(.91,z+.06),(.885,z+.07)],'brick',40)
    for j,(z,h) in enumerate(((.14,.4),(.66,.34),(1.13,.34))):
        for i in range(11):                             # pointed niches round the side that is seen
            b=math.radians(225+(i-5)*17.5); c,s=math.cos(b),math.sin(b); R=.885; w=.085
            for e,o,q in ((.022,.008,'brick'),(0,.02,'dark')): P=[(-w-e,z-e*(j>0)),(w+e,z-e*(j>0)),(w+e,z+h*.6),(w*.6+e,z+h*.84),(0,z+h+e),(-w*.6-e,z+h*.84),(-w-e,z+h*.6)]; k.mesh([(x+(R+o)*c-u*s,y+(R+o)*s+u*c,v) for u,v in P],[tuple(range(7))],q)
    rcrn(k,x,y,.94,1.62,n=22,h=.11,t=.07); lathe(k,x,y,[(.84,1.62),(.84,1.63)],'mud',40); armillary(k,x,y,1.63,.4,'stone',.3)
    # door block to the sun, reading galleries on both flanks
    arch(k,'y',1.6,2.3,.86,.3,0,.92,[(1.95,.2,.42,.28)],e=1); k.box(.86,1.6,.919,1.16,2.3,.97,'brick'); rim(k,.86,1.6,1.16,2.3,.97,.07,.05); niche(k,'y',1.12,1.95,.19,.42,.27,'timber',1)
    k.box(.2,2.4,0,1.15,2.85,.1,'stone'); arch(k,'x',.2,1.3,2.35,.1,0,.6,ops(.24,1.28,3,.13,.3,.17),e=1); k.box(.2,2.75,0,1.35,2.85,.6,'sand'); k.box(.2,2.45,0,.3,2.75,.6,'sand'); k.box(.14,2.29,.6,1.4,2.87,.66,'brick'); rim(k,.16,2.31,1.38,2.87,.66,.07,.06); k.box(.22,2.37,.655,1.32,2.81,.67,'mud')
    arch(k,'y',.2,1.25,2.35,.1,0,.6,ops(.24,1.23,3,.13,.3,.17),e=1); k.box(2.75,.2,0,2.85,1.35,.6,'sand'); k.box(2.45,.2,0,2.75,.3,.6,'sand'); k.box(2.29,.14,.6,2.87,1.4,.66,'brick'); rim(k,2.31,.16,2.87,1.38,.66,.07,.06); k.box(2.37,.22,.655,2.81,1.32,.67,'mud'); k.box(2.52,.17,.1,2.72,.19,.52,'cloth')
    # court: eight-sided pool, desks, rug with cushions
    lathe(k,.75,1.05,[(.28,0),(.28,.13)],'stone',8); lathe(k,.75,1.05,[(.21,.13),(.21,.135)],'dark',8); lathe(k,.75,1.05,[(.04,.13),(.04,.24),(.1,.29)],'stone',10)
    k.box(1.2,.3,0,2.0,.85,.015,'rug'); [lectern(k,u,.55,'y') for u in (1.38,1.8)]; lectern(k,.45,1.7)
    for u in (1.42,1.75): k.box(u-.07,.34,.015,u+.07,.44,.06,'linen')
    loww(k,'y',.12,2.2,.12,.24); loww(k,'x',.22,.75,.12,.24); loww(k,'x',1.25,2.2,.12,.24)
    k.box(.825,1.63,.25,.85,1.74,.78,'cloth'); k.box(.825,2.16,.25,.85,2.27,.78,'cloth'); k.post(.2,.2,1.2,'timber',.03); k.box(.23,.19,.72,.5,.21,1.16,'cloth')
SHEETS['east_university']=[("east_university",university,3,"house of wisdom with an observatory, a place of learning and not a mosque: one great low round drum building of dusty ochre stone with three storeys of pointed niches framed in worn brick and a flat battlemented top that carries a very large armillary sphere of bronze rings, tall pointed door block, two low arcaded reading galleries with flat mud roofs on its flanks, wooden reading desks with open books on a dull red rug, small eight-sided stone pool, low court wall; no dome, no minaret, no crescents; the court is open and fully transparent")]
# --- wonder -------------------------------------------------------------------------------------------------------------
def wonder(k):                                          # eight-sided domed hall on an arcaded terrace, turrets on its corners, four garden pavilions
    X=2.5; k.box(.2,.2,0,4.8,4.8,.12,'stone'); k.box(.3,.3,.12,4.7,4.7,.6,'sand'); k.box(.25,.25,.56,4.75,4.75,.64,'brick'); k.box(.3,.3,.639,4.7,4.7,.65,'mud')
    for a in ('x','y'):
        for m in (.62,.98,1.34,1.7,3.3,3.66,4.02,4.38): niche(k,a,.3,m,.11,.36,.14,'dark',1,.12)
        for i in range(6): (k.box(.02+.08*i,2.0,0,.52,3.0,.645*(i+1)/6,'sand') if a=='y' else k.box(2.0,.02+.08*i,0,3.0,.52,.645*(i+1)/6,'sand'))
    def oct(r0,z0,r1,z1,c): k.mesh([(X+r*math.cos(math.pi/4*(i+.5)),X+r*math.sin(math.pi/4*(i+.5)),z) for r,z in ((r0,z0),(r1,z1)) for i in range(8)],[tuple(range(8))[::-1],tuple(range(8,16))]+[(i,(i+1)%8,8+(i+1)%8,8+i) for i in range(8)],c)
    oct(1.72,.65,1.72,2.25,'sand'); oct(1.77,.65,1.77,.78,'stone'); oct(1.76,1.62,1.76,1.69,'brick'); oct(1.8,2.25,1.8,2.33,'brick'); oct(1.52,2.33,1.52,2.72,'sand'); oct(1.57,2.72,1.57,2.78,'brick')
    ap=math.cos(math.pi/8)
    def face(j,R,o,u0,z0,w,s,r,c,e=1):                  # pointed arch lying on side j of an octagon of radius R
        n=10; q=w*(1+e); top=math.sqrt(q*q-(q-w)**2); P=[(u0-w,z0)]+[(u0-w*math.cos(math.pi*i/n),s+r*math.sqrt(max(0,q*q-(q-(w-abs(w*math.cos(math.pi*i/n))))**2))/top) for i in range(n+1)]+[(u0+w,z0)]; t=math.pi/4*j; ct,sn=math.cos(t),math.sin(t); D=R*ap+o
        k.mesh([(X+D*ct-u*sn,X+D*sn+u*ct,z) for u,z in P],[tuple(range(len(P)))],c)
    for j in range(3,8):
        face(j,1.72,.012,0,.78,.44,1.1,.42,'brick'); face(j,1.72,.02,0,.78,.38,1.08,.38,'dark' if j in (4,6) else 'mud')
        if j not in (4,6): face(j,1.72,.03,0,.9,.12,1.15,.14,'dark'); 
        for u in (-.45,-.15,.15,.45): face(j,1.72,.015,u,1.78,.1,2.0,.13,'dark')
        for u in (-.36,0,.36): face(j,1.52,.015,u,2.42,.08,2.55,.1,'dark')
    for i in range(8):                                  # corner turrets
        t=math.pi/4*(i+.5); a,b=X+1.68*math.cos(t),X+1.68*math.sin(t); lathe(k,a,b,[(.17,.65),(.15,.8),(.14,2.5),(.19,2.56),(.19,2.62),(.12,2.64),(.12,2.95)],'sand',14); lathe(k,a,b,[(.155,1.62),(.155,1.69)],'brick',14); dome(k,a,b,2.95,.12,'dome',.2)
    # the great dome, slightly pointed
    lathe(k,X,X,[(1.28,2.78),(1.28,3.02),(1.34,3.03),(1.34,3.09)],'sand',32); lathe(k,X,X,[(1.3,2.9),(1.3,2.96)],'brick',32)
    P=[(1.27,3.09),(1.3,3.25),(1.26,3.5),(1.14,3.78),(.94,4.05),(.68,4.28),(.38,4.46),(.1,4.58),(.01,4.62)]; lathe(k,X,X,P,'dome',40)
    for i in range(20): t=2*math.pi*i/20; [bar(k,(X+r*math.cos(t),X+r*math.sin(t),z),(X+q*math.cos(t),X+q*math.sin(t),w),'dome',.022) for (r,z),(q,w) in zip(P[:-2],P[1:-1])]
    lathe(k,X,X,[(.05,4.56),(.05,4.66),(.1,4.74),(.04,4.82),(.06,4.87),(.005,5.0)],'bronze',12)
    # portal block toward the sun
    arch(k,'y',1.95,3.05,.72,.5,.65,2.5,[(2.5,.34,1.35,.6)],e=1); k.box(.72,1.95,2.499,1.22,3.05,2.56,'sand'); k.box(.69,1.92,2.3,1.25,3.08,2.37,'brick'); crn(k,.72,1.95,1.22,3.05,2.56,h=.12)
    for a,b in ((2.0,2.08),(2.92,3.0)): k.box(.695,a,.75,.73,b,2.18,'brick')
    k.box(.695,2.08,2.1,.73,2.92,2.18,'brick'); niche(k,'y',1.1,2.5,.33,1.35,.56,'timber',1,.65); niche(k,'y',1.08,2.5,.15,1.05,.2,'dark',1,.65)
    for y in (1.95,3.05): lathe(k,.75,y,[(.13,.65),(.11,2.75),(.16,2.8),(.16,2.86)],'sand',14); dome(k,.75,y,2.86,.11,'dome',.18)
    # pavilions on the corners of the terrace
    for x,y in ((.72,4.28),(4.28,.72),(4.28,4.28),(.72,.72)):
        f=x-.36,y-.36; arch(k,'x',f[0],f[0]+.72,f[1],.1,.65,1.3,[(x,.19,.95,.2)],e=1); arch(k,'y',f[1]+.1,f[1]+.72,f[0],.1,.65,1.3,[(y+.02,.19,.95,.2)],e=1); k.box(f[0]+.62,f[1]+.1,.65,f[0]+.72,f[1]+.72,1.3,'sand'); k.box(f[0]+.1,f[1]+.62,.65,f[0]+.62,f[1]+.72,1.3,'sand')
        k.box(f[0]-.04,f[1]-.04,1.3,f[0]+.76,f[1]+.76,1.37,'brick'); dome(k,x,y,1.37,.32,'dome',.32)
    for m in (1.99,3.01): k.box(.655,m-.1,1.0,.68,m+.1,1.8,'cloth')
    for m in (1.84,3.16): k.box(.27,m-.1,.12,.285,m+.1,.55,'cloth'); k.box(m-.1,.27,.12,m+.1,.285,.55,'cloth')
    for j,u in ((6,-.52),(6,.52),(5,-.52),(5,.52)): t=math.pi/4*j; D=1.72*ap+.05; k.mesh([(X+D*math.cos(t)-v*math.sin(t),X+D*math.sin(t)+v*math.cos(t),z) for v,z in ((u-.1,.95),(u+.1,.95),(u+.1,1.58),(u-.1,1.58))],[(0,1,2,3)],'cloth')
SHEETS['east_wonder']=[("east_wonder",wonder,5,"the greatest building of the caliphs and emperors, a colossal eight-sided domed hall: high square terrace of dusty ochre stone with blind arcades and broad stairs, massive octagon with one giant pointed arch recess on every side framed in worn brick, an upper gallery of small arches, a slender round turret with a small cap on each of its eight corners, one tall portal block with a huge pointed arch, and above everything one enormous slightly pointed ribbed dome of weathered blue-green glazed tiles with a bronze finial, four small domed garden pavilions on the corners of the terrace; fine geometric brick patterns without letters; no minaret taller than the dome, no crescents, no crosses")]
