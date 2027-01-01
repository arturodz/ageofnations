"""North-western Europe, and the building sites every region uses. Pattern: west_sample.py."""
from kit import *
from west_sample import STYLE as BASE, house as cottage
COL.update(iron=(.09,.09,.10),linen=(.62,.55,.40),red=(.42,.10,.05),coal=(.05,.05,.05),horse=(.22,.11,.05),rock=(.34,.31,.27),ore=(.45,.24,.12),turf=(.23,.23,.11),net=(.45,.38,.24),fire=(.95,.35,.05),veg=(.25,.35,.10))

# --- helpers
def beam(k,a,b,r=.03,c='timber'):                       # square bar between two points
    a,b=V(a),V(b); d=(b-a).normalized(); u=d.cross(V((0,0,1)) if abs(d.z)<.95 else V((1,0,0))).normalized()*r; w=d.cross(u).normalized()*r
    q=[p+s*u+t*w for p in (a,b) for s,t in ((-1,-1),(1,-1),(1,1),(-1,1))]
    k.mesh([tuple(p) for p in q],[(3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)],c)
def cyl(k,x,y,z0,z1,r0,r1,c,n=16):                      # upright cylinder or cone
    a=[2*math.pi*i/n for i in range(n)]
    k.mesh([(x+r*math.cos(t),y+r*math.sin(t),z) for r,z in ((r0,z0),(max(r1,.002),z1)) for t in a],[tuple(range(n))[::-1],tuple(range(n,2*n))]+[(i,(i+1)%n,n+(i+1)%n,n+i) for i in range(n)],c)
def disc(k,p,ax,r,t,c,n=18):                            # flat round thing facing low x or low y, front at p
    x,y,z=p; a=[2*math.pi*i/n for i in range(n)]
    vs=[(x+d,y+r*math.cos(q),z+r*math.sin(q)) if ax=='x' else (x+r*math.cos(q),y+d,z+r*math.sin(q)) for d in (0,t) for q in a]
    k.mesh(vs,[tuple(range(n)),tuple(range(n,2*n))]+[(i,(i+1)%n,n+(i+1)%n,n+i) for i in range(n)],c)
def wheel(k,p,ax,r,c='wood',spokes=6,w=.018):
    x,y,z=p; f=lambda t,q=r:(x,y+q*math.cos(t),z+q*math.sin(t)) if ax=='x' else (x+q*math.cos(t),y,z+q*math.sin(t))
    n=14
    for i in range(n): beam(k,f(2*math.pi*i/n),f(2*math.pi*(i+1.05)/n),w,c)
    for i in range(spokes//2): t=math.pi*i/(spokes//2)+.2; beam(k,f(t),f(t+math.pi),w*.7,c)
def lean(k,x0,y0,x1,y1,lo,hi,side,c,t=.07):             # single slope, low edge toward the viewer on side x or y
    k.slab([(x0,y0,lo),(x1,y0,hi if side=='x' else lo),(x1,y1,hi),(x0,y1,lo if side=='x' else hi)],t,c)
def hip(k,x0,y0,x1,y1,z,h,ax,c,o=.13):                  # hipped roof as one closed solid
    e=z-o*.7; x0-=o;y0-=o;x1+=o;y1+=o; w=min(x1-x0,y1-y0)/2
    r=[(x0+w,(y0+y1)/2,z+h),(x1-w,(y0+y1)/2,z+h)] if ax=='x' else [((x0+x1)/2,y0+w,z+h),((x0+x1)/2,y1-w,z+h)]
    q=[(x0,y0),(x1,y0),(x1,y1),(x0,y1)]; vs=[(*p,e-.07) for p in q]+[(*p,e) for p in q]+r
    f=[(3,2,1,0),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)]
    k.mesh(vs,f+([(4,5,9,8),(5,6,9),(6,7,8,9),(7,4,8)] if ax=='x' else [(4,5,8),(5,6,9,8),(6,7,9),(7,4,8,9)]),c)
def pyramid(k,x0,y0,x1,y1,z,h,c,o=.1):
    k.mesh([(x0-o,y0-o,z),(x1+o,y0-o,z),(x1+o,y1+o,z),(x0-o,y1+o,z),((x0+x1)/2,(y0+y1)/2,z+h)],[(0,1,4),(1,2,4),(2,3,4),(3,0,4),(3,2,1,0)],c)
def arcade(k,ax,p,a,b,n,h,c='stone',w=.12,t=.12):       # real arches in a wall running along ax, front at p
    B=(b-a-w)/n; m=lambda u,d,z:(u,p+d,z) if ax=='x' else (p+d,u,z)
    for i in range(n+1): u=a+i*B; (k.box(u,p,0,u+w,p+t,h,c) if ax=='x' else k.box(p,u,0,p+t,u+w,h,c))
    r=(B-w)/2; s=h-.07-r
    for i in range(n):
        o=a+i*B+w+r; q=[(o-r*math.cos(math.pi*j/8),s+r*math.sin(math.pi*j/8)) for j in range(9)]
        for (ua,za),(ub,zb) in zip(q,q[1:]): k.mesh([m(ua,0,za),m(ub,0,zb),m(ub,0,h),m(ua,0,h),m(ua,t,za),m(ub,t,zb),m(ub,t,h),m(ua,t,h)],[(0,1,2,3),(7,6,5,4),(4,5,1,0),(3,2,6,7)],c)
def frame(k,x0,y0,x1,y1,z0,z1,step=.45):                # timber framing on the two visible faces
    for a,b,f in ((x0,x1,0),(y0,y1,1)):
        n=max(1,round((b-a)/step))
        for i in range(n+1):
            u=a+(b-a)*i/n; u=min(max(u,a+.03),b-.03)
            k.box(*((u-.03,y0-.02,z0,u+.03,y0+.01,z1) if f==0 else (x0-.02,u-.03,z0,x0+.01,u+.03,z1)),'timber')
        for z in (z0,(z0+z1)/2,z1-.06): k.box(*((x0-.03,y0-.03,z,x1,y0+.01,z+.05) if f==0 else (x0-.026,y0-.034,z,x0+.01,y1,z+.05)),'timber')
def door(k,ax,p,u,w=.26,h=.55,z=0,c='dark'):
    if ax=='x': k.box(p-.03,u-w/2-.04,z,p+.01,u+w/2+.04,z+h+.05,'timber'); k.box(p-.04,u-w/2,z,p+.01,u+w/2,z+h,c)
    else: k.box(u-w/2-.04,p-.03,z,u+w/2+.04,p+.01,z+h+.05,'timber'); k.box(u-w/2,p-.04,z,u+w/2,p+.01,z+h,c)
def banner(k,ax,p,u,z0,z1,w=.26):
    if ax=='x': k.box(p-.05,u-w/2,z0,p-.03,u+w/2,z1,'cloth'); beam(k,(p-.04,u-w/2-.05,z1+.01),(p-.04,u+w/2+.05,z1+.01),.018,'wood')
    else: k.box(u-w/2,p-.05,z0,u+w/2,p-.03,z1,'cloth'); beam(k,(u-w/2-.05,p-.04,z1+.01),(u+w/2+.05,p-.04,z1+.01),.018,'wood')
def barrel(k,x,y,h=.27,r=.1,z=0): cyl(k,x,y,z,z+h/2,r*.85,r,'wood'); cyl(k,x,y,z+h/2+.001,z+h,r,r*.85,'wood')
def basket(k,x,y,c='veg',r=.12,h=.17,z=0): cyl(k,x,y,z,z+h,r*.8,r,'straw'); cyl(k,x,y,z+h+.001,z+h+.08,r*.85,r*.3,c,9)
def logs(k,x0,x1,y,n=4,d=.12,ax='x',c='wood',z=0):
    for i in range(n):
        for j in range(n-i):
            v=y+j*d+i*d/2; h=z+d*.5+i*d*.87
            f=(lambda u:(u,v,h)) if ax=='x' else (lambda u:(v,u,h)); m=.03*((i*3+j*5)%3)
            disc_log(k,f(x0+m),f(x1-m),d*.48,c)
def disc_log(k,a,b,r,c='wood',n=9):
    a,b=V(a),V(b); d=(b-a).normalized(); u=d.cross(V((0,0,1)) if abs(d.z)<.95 else V((1,0,0))).normalized(); w=d.cross(u)
    vs=[tuple(p+r*(math.cos(2*math.pi*i/n)*u+math.sin(2*math.pi*i/n)*w)) for p in (a,b) for i in range(n)]
    k.mesh(vs,[tuple(range(n))[::-1],tuple(range(n,2*n))]+[(i,(i+1)%n,n+(i+1)%n,n+i) for i in range(n)],c)
def cart(k,x,y,load=None):                              # long side along x, about .75 x .4
    k.box(x,y,.2,x+.55,y+.32,.24,'plank')
    for a in (y,y+.3): k.box(x+.001,a,.241,x+.549,a+.02,.36,'plank')
    k.box(x+.53,y+.021,.241,x+.55,y+.299,.36,'plank')
    for a in (y-.05,y+.37): wheel(k,(x+.3,a,.17),'y',.16)
    for a in (y+.05,y+.27): beam(k,(x+.01,a,.22),(x-.3,a,.06),.015,'wood')
    if load:
        for i in range(3): cyl(k,x+.13+i*.14,y+.16,.245,.42+.04*(i%2),.11,.03,load,7)
def heap(k,x,y,r,h,c,n=7,seed=1):                       # pile of blocks
    import random; q=random.Random(seed)
    for i in range(n*3):
        t=q.random()*6.283; d=r*q.random()**.5; s=.05+.05*q.random(); z=h*(1-d/r)*q.random(); X,Y=x+d*math.cos(t),y+d*math.sin(t); beam(k,(X-s*.8,Y+q.uniform(-.05,.05),z+s*.6),(X+s*.8,Y+q.uniform(-.05,.05),z+s*.6+q.uniform(-.03,.03)),s*.65,c)
def ladder(k,a,b,w=(0,.16),n=6):
    a,b=V(a),V(b); e=V((w[0],w[1],0)); beam(k,a,b,.016,'wood'); beam(k,a+e,b+e,.016,'wood')
    for i in range(1,n): p=a+(b-a)*i/n; beam(k,p,p+e,.011,'wood')
def trough(k,x0,y0,x1,y1,h=.17):
    k.box(x0,y0,0,x1,y1,h*.55,'wood'); t=.035
    k.box(x0,y0,h*.55+.001,x1,y0+t,h,'wood'); k.box(x0,y1-t,h*.55+.001,x1,y1,h,'wood'); k.box(x0,y0+t,h*.55+.001,x0+t,y1-t,h,'wood'); k.box(x1-t,y0+t,h*.55+.001,x1,y1-t,h,'wood')
def horse(k,x,y,c='horse'):                             # stands along y, looking to low y
    disc_log(k,(x,y,.42),(x,y+.5,.42),.12,c,10); beam(k,(x,y+.04,.46),(x,y-.16,.68),.065,c); beam(k,(x,y-.13,.69),(x,y-.32,.6),.045,c); beam(k,(x,y+.02,.55),(x,y-.13,.74),.03,'coal')
    for a,b in ((-.07,.05),(.07,.03),(-.07,.45),(.07,.43)): beam(k,(x+a,y+b,0),(x+a,y+b,.36),.03,c)
    beam(k,(x,y+.52,.46),(x,y+.58,.18),.028,'coal')
def dummy(k,x,y): k.post(x,y,.55,'straw',.055); k.box(x-.04,y-.18,.36,x+.04,y+.18,.43,'straw'); cyl(k,x,y,.551,.66,.05,.05,'straw',8)
def rack(k,x,y0,y1,n=4,h=.66):                          # spears leaning on a rail, seen from low x
    for y in (y0,y1): k.post(x,y,.4,'wood',.025)
    k.box(x-.02,y0-.03,.401,x+.02,y1+.03,.44,'wood')
    for i in range(n): y=y0+.06+(y1-y0-.12)*i/(n-1); beam(k,(x-.1,y,0),(x+.03,y,h),.013,'wood'); cyl(k,x+.03,y,h,h+.09,.025,.002,'iron',5)
def roundtop(k,x,y,r,z,n=9):                            # battlement of a round tower
    cyl(k,x,y,z,z+.1,r+.06,r+.06,'stone',24)
    for i in range(n):
        t=2*math.pi*(i+.25)/n; w=2*math.pi/n*.29; q=[(x+p*math.cos(s),y+p*math.sin(s)) for p,s in ((r+.055,t-w),(r+.055,t+w),(r-.03,t+w),(r-.03,t-w))]
        k.mesh([(*p,z+.101) for p in q]+[(*p,z+.25) for p in q],[(3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)],'stone')

# --- big ones
def town_center(k):
    k.box(1.2,1.2,0,3.8,3.8,.85,'stone'); k.box(1.12,1.12,.85,3.86,3.86,1.6,'wall'); frame(k,1.12,1.12,3.86,3.86,.85,1.6,.42)
    k.gable(1.12,1.12,3.86,3.86,1.6,1.2,'x','tile')
    # cross gable over the shaded front, chimney
    k.box(2.55,.98,.86,3.45,1.11,1.75,'wall'); k.gable(2.55,.98,3.45,2.4,1.75,.62,'y','tile',o=.1); k.box(2.85,.95,1.15,3.15,.98,1.6,'dark')
    k.box(3.3,2.9,2.0,3.6,3.2,3.2,'stone')
    for t in (2.1,2.85): k.box(1.08,t,1.1,1.12,t+.22,1.42,'dark')
    # arcades with tiled lean-to roofs on both fronts
    arcade(k,'y',.35,1.55,3.8,3,.72); arcade(k,'x',.35,1.55,3.8,3,.72)
    lean(k,.22,1.5,1.115,3.88,.72,1.05,'x','tile'); lean(k,1.5,.22,3.88,1.115,.72,1.05,'y','tile')
    # bell turret on the near corner
    k.box(.5,.5,0,1.5,1.5,2.0,'stone'); k.box(.45,.45,2.0,1.55,1.55,2.08,'stone')
    for a in (.55,1.4):
        for b in (.55,1.4): k.post(a+.02,b+.02,2.75,r=.06,z=2.08)
    k.box(.5,.5,2.7,1.5,1.5,2.78,'timber'); cyl(k,1.0,1.0,2.3,2.55,.2,.1,'iron'); k.box(.52,.52,2.081,1.48,.56,2.25,'timber'); k.box(.52,.57,2.081,.56,1.48,2.25,'timber')
    pyramid(k,.5,.5,1.5,1.5,2.78,1.05,'tile',.16)
    door(k,'x',.5,1.0,.36,.62); k.box(.28,.75,0,.46,1.25,.08,'stone'); k.box(.48,.9,1.3,.5,1.1,1.6,'dark'); banner(k,'y',.5,1.0,1.0,1.75,.36)
    banner(k,'x',1.12,3.6,1.0,1.55,.24)
    for x,y,c in ((.62,2.0,'veg'),(.62,2.35,'red'),(.18,2.7,'veg'),(2.0,.62,'red'),(2.75,.6,'veg'),(3.1,.62,'straw')): basket(k,x,y,c)
    k.box(.12,3.15,0,.38,3.5,.26,'plank'); barrel(k,.2,1.75); barrel(k,3.55,.18); barrel(k,3.3,.2,.24)
def castle(k):
    H=1.15; T=((.5,.5),(.5,3.5),(3.5,.5),(3.5,3.5))
    k.box(.3,.6,0,.68,1.4,H,'stone'); k.box(.3,2.6,0,.68,3.4,H,'stone'); k.box(.6,.3,0,3.4,.68,H,'stone'); k.box(3.32,.6,0,3.7,3.4,H,'stone'); k.box(.6,3.32,0,3.4,3.7,H,'stone')
    def run(a,b,f):
        n=max(3,round((b-a)/.28)); w=(b-a)/n
        for i in range(n): f(a+(i+.2)*w,a+(i+.75)*w)
    run(.95,3.05,lambda p,q:k.box(p,.3,H,q,.38,H+.15,'stone'))
    run(.95,3.05,lambda p,q:k.box(p,3.62,H,q,3.7,H+.15,'stone')); run(.95,3.05,lambda p,q:k.box(3.62,p,H,3.7,q,H+.15,'stone'))
    for x,y in T: cyl(k,x,y,0,.35,.5,.45,'stone',24); cyl(k,x,y,.35,1.85,.45,.43,'stone',24); roundtop(k,x,y,.43,1.85)
    for x,y in T[:3]:
        for t in (.6,1.25): beam(k,(x-.31,y-.31,t),(x-.31,y-.31,t+.25),.03,'dark')
    # gatehouse in the sunlit wall
    for y in (1.05,2.35): k.box(.08,y,0,.85,y+.6,1.75,'stone'); k.box(.03,y-.05,1.75,.9,y+.65,1.85,'stone'); merlons(k,.03,y-.05,.9,y+.65,1.85)
    pts=[(2-.35*math.cos(math.pi*i/8),.45+.32*math.sin(math.pi*i/8)) for i in range(9)]
    for (a,za),(b,zb) in zip(pts,pts[1:]): k.mesh([(.2,a,za),(.2,b,zb),(.2,b,1.4),(.2,a,1.4),(.75,a,za),(.75,b,zb),(.75,b,1.4),(.75,a,1.4)],[(0,1,2,3),(7,6,5,4),(4,5,1,0),(3,2,6,7)],'stone')
    run(1.68,2.32,lambda p,q:k.box(.2,p,1.4,.28,q,1.55,'stone'))
    for i in range(5): k.box(.4,1.72+i*.13,.5,.43,1.75+i*.13,.85,'timber')
    banner(k,'x',.08,1.35,.85,1.55,.3); banner(k,'x',.08,2.65,.85,1.55,.3)
    # keep
    k.box(1.55,1.55,0,3.1,3.1,.5,'stone'); k.box(1.6,1.6,.5,3.05,3.05,2.95,'stone')
    for a in (1.52,2.72):
        for b in (1.52,2.72): k.box(a,b,0,a+.42,b+.42,3.3,'stone'); k.box(a-.04,b-.04,3.3,a+.46,b+.46,3.38,'stone'); merlons(k,a-.04,b-.04,a+.46,b+.46,3.38)
    k.box(1.99,1.55,2.8,2.66,1.62,3.1,'stone'); k.box(1.55,1.99,2.8,1.62,2.66,3.1,'stone'); run(1.96,2.7,lambda p,q:(k.box(p,1.55,3.1,q,1.62,3.23,'stone'),k.box(1.55,p,3.1,1.62,q,3.23,'stone')))
    k.gable(1.98,1.98,2.68,2.68,2.96,.42,'x','tile',o=.02)
    for z in (1.5,2.15):
        for t in (2.12,2.42): k.box(t,1.57,z,t+.1,1.6,z+.32,'dark'); k.box(1.57,t,z,1.6,t+.1,z+.32,'dark')
    banner(k,'y',1.52,2.93,2.3,3.1,.26)

def town_center0(k):
    # low hall with a great thatched roof
    k.box(1.35,1.75,0,3.75,3.6,.2,'stone'); k.box(1.38,1.78,.2,3.72,3.57,.72,'wall'); frame(k,1.38,1.78,3.72,3.57,.2,.72,.5)
    k.gable(1.38,1.78,3.72,3.57,.72,1.35,'x','thatch',o=.24,t=.13); door(k,'x',1.38,2.67,.42,.62); k.box(1.35,2.5,1.15,1.375,2.85,1.45,'dark')
    beam(k,(1.1,2.45,1.8),(1.1,2.95,2.55),.035); beam(k,(1.1,2.9,1.8),(1.1,2.4,2.55),.035)
    # thatched porch on the shaded side
    k.post(2.3,1.2,.62,r=.05); k.post(2.95,1.2,.62,r=.05); k.gable(2.3,1.2,2.95,2.2,.62,.42,'y','thatch',None,.12); door(k,'y',1.76,2.62,.36,.58)
    # working shed with plank roof along the sunlit side
    for y in (1.75,2.6,3.65): k.post(.25,y,.55,r=.05); k.post(.95,y,.85,r=.05)
    lean(k,.12,1.62,1.08,3.8,.56,.92,'x','plank'); logs(k,1.8,2.5,.4,4,.13,'y') ; barrel(k,.5,2.85); barrel(k,.72,3.1); k.box(.4,3.25,0,.75,3.5,.26,'plank')
    # open craft shed on the right
    for x in (3.1,3.8): k.post(x,.3,.55,r=.05); k.post(x,1.05,.55,r=.05)
    k.gable(3.1,.3,3.8,1.05,.55,.45,'x','thatch',None,.14); k.box(3.2,.5,.2,3.7,.72,.26,'wood'); k.post(3.25,.6,.2,'wood',.03); k.post(3.65,.6,.2,'wood',.03); basket(k,3.6,.92,'straw')
    # wooden lookout on the near corner
    for a in (.45,1.15):
        for b in (.45,1.15): beam(k,(a-.06*(1 if a<.8 else -1),b-.06*(1 if b<.8 else -1),0),(a,b,2.45),.05)
    for z in (.75,): 
        k.box(.38,.39,z,1.22,.43,z+.06,'timber'); k.box(.39,.44,z,.43,1.2,z+.06,'timber')
    beam(k,(.42,.42,.1),(1.16,.42,.74),.03); beam(k,(1.16,.42,.82),(.45,.42,1.5),.03); beam(k,(.42,.42,.82),(.42,1.16,1.5),.03); beam(k,(.42,1.16,.1),(.42,.45,.74),.03)
    k.box(.3,.3,1.55,1.3,1.3,1.63,'plank')
    k.box(.3,.3,1.631,1.3,.35,1.95,'plank'); k.box(.3,.351,1.631,.35,1.3,1.95,'plank'); pyramid(k,.45,.45,1.15,1.15,2.42,.6,'thatch',.24)
    ladder(k,(.05,.62,0),(.29,.62,1.6)); banner(k,'y',.3,.8,1.0,1.75,.34)
    # yard
    k.box(1.62,.62,0,1.7,.7,.5,'wood'); k.box(2.2,.62,0,2.28,.7,.5,'wood'); beam(k,(1.6,.66,.52),(2.3,.66,.52),.025,'wood'); cyl(k,1.95,.66,.14,.34,.1,.14,'iron'); beam(k,(1.95,.66,.34),(1.95,.66,.52),.01,'iron'); heap(k,1.95,.66,.16,.1,'wood',3)
    k.fence((1.6,.1),(2.9,.1),.3)
    banner(k,'y',1.78,3.4,.25,.62,.22)

# --- army
def barracks(k):                                        # two wings round a training yard
    k.box(2.0,.15,0,2.87,.8,.75,'stone'); k.box(.15,2.05,0,.8,2.87,.75,'stone'); k.box(2.5,.8,0,2.87,2.87,.75,'wall'); k.box(.8,2.5,0,2.5,2.87,.75,'wall')
    k.box(1.98,.13,.75,2.89,2.89,1.4,'wall'); k.box(.13,1.98,.75,1.98,2.89,1.4,'wall')
    for t in (.85,1.35,1.9): k.post(2.05,t,.75); k.post(t,2.05,.75)
    for t in (.2,.75,1.3,1.85): k.box(t-.03,1.955,.75,t+.03,1.99,1.4,'timber'); k.box(1.955,t-.03,.75,1.99,t+.03,1.4,'timber')
    k.box(1.945,.12,.73,1.99,1.94,.8,'timber'); k.box(.12,1.945,.73,1.94,1.99,.8,'timber')
    k.gable(1.98,.13,2.89,2.4,1.4,.52,'y','tile'); k.gable(.13,1.98,2.89,2.89,1.4,.52,'x','tile')
    k.box(2.6,.5,1.6,2.82,.72,2.25,'stone')
    for t in (.48,1.02,1.58): k.box(1.95,t-.08,1.0,1.99,t+.08,1.22,'dark')
    for t in (1.02,1.58): k.box(t-.08,1.95,1.0,t+.08,1.99,1.22,'dark')
    banner(k,'y',1.95,.48,.55,1.32,.27); banner(k,'y',.13,2.43,.65,1.3,.27); door(k,'x',2.0,.48)
    k.fence((.1,.1),(.1,1.95),.3); k.fence((.1,.1),(.8,.1),.3); k.fence((1.25,.1),(1.95,.1),.3)
    dummy(k,.55,1.4); dummy(k,.6,.75); rack(k,1.4,.7,1.35)
    for i in range(3): disc(k,(1.2+i*.02,1.55+i*.0+.12*i-.1,.13),'x',.12,.02,'red')
def barracks0(k):                                       # log hall, plank lean-to, stake fence
    k.box(.55,1.75,0,2.85,2.8,.12,'stone'); k.box(.6,1.8,.12,2.8,2.75,.72,'wood')
    for i in range(5):
        disc_log(k,(.42,1.8,.19+i*.115),(2.9,1.8,.19+i*.115),.055,'wood'); disc_log(k,(.6,1.62,.13+i*.115),(.6,2.85,.13+i*.115),.055,'wood')
    k.gable(.6,1.8,2.8,2.75,.74,.85,'x','thatch','plank',.2,.11); door(k,'y',1.74,1.25,.34,.58); door(k,'x',.54,2.28,.3,.56)
    for x in (1.9,2.75): k.post(x,1.0,.5,r=.045)
    lean(k,1.8,.88,2.85,1.75,.5,.74,'y','plank'); logs(k,1.95,2.7,1.35,3,.12); barrel(k,2.6,1.15)
    # yard: practice posts, weapon rack, stakes along two sides
    dummy(k,.7,.6); dummy(k,.75,1.2); rack(k,1.45,.55,1.15)
    for i in range(12):
        if i not in (5,6): k.post(.12,.12+i*.15,.36+.05*(i%3),'wood',.04)
    for i in range(1,19):
        if i not in (8,9,10): k.post(.12+i*.15,.12,.36+.05*((i*2)%3),'wood',.04)
    k.post(2.75,.45,1.35,r=.04); k.box(2.45,.43,.8,2.71,.45,1.3,'cloth'); beam(k,(2.42,.44,1.31),(2.75,.44,1.31),.015,'wood')
    k.post(.35,1.6,1.25,r=.04); k.box(.33,1.3,.72,.35,1.56,1.2,'cloth'); beam(k,(.34,1.27,1.21),(.34,1.6,1.21),.015,'wood')
def target(k,x,y,z=.42,r=.27):                          # straw butt on an easel, looks to low x
    disc(k,(x,y,z),'x',r,.09,'straw'); disc(k,(x-.012,y,z),'x',r*.68,.01,'white'); disc(k,(x-.024,y,z),'x',r*.36,.01,'red')
    for s in (-1,1): beam(k,(x+.13,y+s*.2,0),(x+.11,y+s*.06,.8),.022,'wood')
    beam(k,(x+.42,y,0),(x+.11,y,.78),.022,'wood')
def archery_range(k):
    k.box(.2,2.3,0,2.85,2.88,.8,'wall'); k.box(.18,2.28,0,2.87,2.9,.16,'stone'); k.gable(.2,1.85,2.85,2.88,.8,.62,'x','tile',None)
    k.mesh([(.2,2.3,.8),(.2,2.88,.8),(.2,2.365,1.38)],[(0,1,2)],'wall')
    for x in (.24,.9,1.55,2.2,2.81): k.post(x,1.9,.8)
    k.box(.2,1.86,.74,2.85,1.94,.81,'timber'); beam(k,(.24,1.9,.77),(.24,2.32,.77),.035)
    door(k,'y',2.28,1.22); k.box(1.75,2.25,.35,2.05,2.29,.6,'dark')
    for i in range(4): beam(k,(2.35+i*.11,2.12,0),(2.35+i*.11,2.26,.68),.013,'wood')
    k.box(.45,2.0,0,.8,2.2,.26,'plank'); banner(k,'x',.2,2.6,.25,.8,.24)
    for y in (.4,1.0,1.6): target(k,2.3,y)
    k.fence((2.88,.1),(2.88,1.7),.3); k.fence((1.5,.1),(2.88,.1),.3); k.fence((.1,.1),(.85,.1),.3)
    # shooting line: bow stand, quiver barrel, pennant
    k.post(.45,.5,.42,'wood',.022); k.post(.45,1.1,.42,'wood',.022); k.box(.43,.46,.421,.47,1.14,.46,'wood')
    for i in range(4):
        y=.56+i*.16
        for a,b in (((.36,0),(.31,.2)),((.31,.2),(.36,.45)),((.36,.45),(.47,.68))): beam(k,(a[0],y,a[1]),(b[0],y,b[1]),.012,'timber')
    barrel(k,.7,1.5,.24,.09)
    for i in range(5): beam(k,(.66+.02*i,1.5+.02*(i%3-1),.24),(.64+.03*i,1.5+.03*(i%3-1),.42),.008,'straw')
    k.post(.15,.15,1.2,r=.03); k.box(.18,.14,.75,.44,.16,1.17,'cloth')
def stable(k):
    # long open stalls on the right, closed tack room and hay loft at the back
    k.box(2.75,.2,0,2.87,2.0,.72,'plank'); k.box(1.75,2.0,0,2.87,2.87,1.15,'wall'); k.box(1.73,1.98,0,2.89,2.89,.18,'stone'); frame(k,1.75,2.0,2.87,2.87,.18,1.15,.55)
    k.gable(1.85,.2,2.87,1.96,.78,.55,'y','thatch',None,.16,.1)
    k.gable(1.75,2.0,2.87,2.87,1.15,.6,'y','thatch','wall',.15,.1)
    for y in (.24,.82,1.4,1.92): k.post(1.9,y,.78); k.post(2.7,y,.78)
    k.box(1.86,.2,.72,1.94,1.96,.79,'timber')
    for y in (.82,1.4): k.box(2.0,y-.02,.1,2.7,y+.02,.5,'plank')
    k.box(1.88,1.42,.42,1.92,1.9,.47,'wood')
    # low hay shed on the left
    for x in (.25,1.45): k.post(x,2.05,.6); k.post(x,2.8,.85)
    lean(k,.13,1.93,1.6,2.9,.6,.95,'y','plank'); 
    for x,y,z in ((.4,2.3,0),(.78,2.3,0),(.42,2.55,0),(.8,2.56,0),(.55,2.4,.26)): k.box(x,y,z,x+.34,y+.22,z+.24,'straw')
    # yard
    horse(k,1.25,1.0); trough(k,.4,.5,.62,1.2); cyl(k,.65,1.6,0,.2,.25,.17,'straw',10); cyl(k,.65,1.6,.201,.36,.17,.02,'straw',10)
    k.fence((.1,.1),(.1,1.8),.34); k.fence((.1,.1),(1.0,.1),.34); k.fence((1.5,.1),(2.85,.1),.34)
    banner(k,'x',1.75,2.62,.45,1.05,.24); k.post(1.68,.18,1.35,r=.035); k.box(1.71,.17,.85,1.98,.19,1.32,'cloth')
def siege_workshop(k):
    # high open shed
    for x in (.35,1.55,2.8):
        for y in (1.75,2.8): k.post(x,y,1.0,r=.055)
    for y in (1.75,2.8): k.box(.28,y-.05,.94,2.87,y+.05,1.02,'timber')
    for x in (.35,1.55,2.8): beam(k,(x,1.75,.98),(x,2.8,.98),.04)
    for x in (.35,2.8): k.post(x,2.27,1.6,z=1.02); beam(k,(x,1.85,1.03),(x,2.24,1.5),.03); beam(k,(x,2.7,1.03),(x,2.3,1.5),.03)
    k.gable(.35,1.75,2.8,2.8,1.02,.72,'x','tile',None,.14)
    logs(k,.5,1.4,2.2,3,.15); k.box(1.85,2.1,.32,2.65,2.4,.38,'plank')
    for x in (1.92,2.58):
        for y in (2.14,2.36): k.post(x,y,.32,'wood',.03)
    k.box(2.0,2.15,.381,2.25,2.3,.44,'wood'); banner(k,'x',.29,2.6,.35,.9,.24)
    # half-built catapult in the yard, long side up-right
    for y in (.55,1.15): beam(k,(.55,y,.2),(1.95,y,.2),.055,'wood')
    for x in (.62,1.25,1.88): beam(k,(x,.55,.21),(x,1.15,.21),.04,'wood')
    for x in (.8,1.7): wheel(k,(x,.46,.19),'y',.19,w=.028)
    wheel(k,(.8,1.24,.19),'y',.19,w=.028)
    for y in (.55,1.15): k.post(1.3,y,.92,'wood',.05,.25); beam(k,(.85,y,.25),(1.27,y,.8),.035,'wood'); beam(k,(1.75,y,.25),(1.33,y,.8),.035,'wood')
    beam(k,(1.3,.5,.93),(1.3,1.2,.93),.055,'wood'); disc_log(k,(1.25,.6,.32),(1.25,1.1,.32),.06,'straw'); beam(k,(1.25,.85,.32),(.5,.85,1.02),.04,'wood'); k.box(.38,.75,1.0,.56,.95,1.1,'iron')
    # stock: beams, spare wheel, stones
    for i in range(4): k.box(2.35+.0,.25+i*.14,.0,2.87,.36+i*.14,.11,'wood')
    for i in range(3): k.box(2.35,.32+i*.14,.111,2.87,.43+i*.14,.22,'wood')
    heap(k,2.55,1.15,.22,.2,'rock',6); wheel(k,(.1,1.95,.24),'x',.23,w=.028); 
    ladder(k,(1.45,1.35,0),(1.45,1.68,1.0),(.17,0)); k.post(2.9,1.55,1.2,r=.03); k.box(2.61,1.54,.75,2.87,1.56,1.17,'cloth')

# --- trade and faith
def blacksmith(k):
    k.box(1.2,1.3,0,2.85,2.85,.8,'stone'); k.gable(1.2,1.3,2.85,2.85,.8,.85,'x','tile','stone',.13)
    k.box(.72,2.0,0,1.19,2.7,1.0,'stone'); k.box(.8,2.1,1.0,1.18,2.6,1.35,'stone'); k.box(.86,2.18,1.35,1.18,2.52,2.75,'stone'); k.box(.82,2.14,2.75,1.22,2.56,2.85,'stone')
    k.box(.7,2.15,.3,.73,2.55,.62,'dark'); k.box(.69,2.2,.3,.71,2.5,.4,'fire'); k.box(.5,2.05,0,.7,2.65,.28,'stone')
    # open porch over the anvil
    for x in (1.3,2.1,2.8): k.post(x,.5,.66,r=.05)
    lean(k,1.15,.36,2.92,1.3,.66,.98,'y','plank'); k.box(1.25,.46,.6,2.85,.54,.67,'timber'); door(k,'y',1.3,2.45,.32,.58)
    cyl(k,1.72,.72,0,.2,.11,.1,'wood',10); k.box(1.62,.67,.201,1.84,.77,.31,'iron'); beam(k,(1.52,.72,.28),(1.62,.72,.28),.03,'iron')
    barrel(k,2.42,.72,.24); beam(k,(1.45,1.2,.62),(1.95,1.2,.62),.015,'iron')
    # yard: coal, iron bars, grindstone, wheel to mend
    heap(k,.4,1.55,.28,.2,'coal',9); wheel(k,(.62,.62,.24),'x',.22,w=.026); wheel(k,(1.13,1.62,.24),'x',.22,w=.026)
    disc(k,(.95,.35,.27),'y',.17,.07,'rock'); k.post(.95,.27,.28,'wood',.025); k.post(.95,.5,.28,'wood',.025)
    for i in range(3): k.box(.2,.9+i*.1,0,.75,.96+i*.1,.06,'iron')
    k.fence((.1,.1),(.7,.1),.3); k.fence((.1,.1),(.1,.8),.3); k.fence((1.2,.1),(2.88,.1),.3)
    banner(k,'x',.86,2.35,1.65,2.35,.24); k.post(2.9,.3,1.25,r=.03); k.box(2.61,.29,.8,2.87,.31,1.22,'cloth')
def stall(k,x,y,w,d,ax,c,load):                         # awning on four poles over a counter with goods
    lo,hi=.62,.8
    for a in (x+.04,x+w-.04):
        for b in (y+.04,y+d-.04): k.post(a,b,(lo if (a<x+w/2 if ax=='x' else b<y+d/2) else hi)-.04,'wood',.025)
    lean(k,x-.05,y-.05,x+w+.05,y+d+.05,lo-.02,hi+.03,ax,c,.035)
    if ax=='x':
        k.box(x+.09,y+.09,0,x+.34,y+d-.09,.26,'plank'); n=int((d-.2)/.2)
        for i in range(n): basket(k,x+.21,y+.2+i*(d-.4)/max(1,n-1),load[i%len(load)],.085,.08,.261)
    else:
        k.box(x+.09,y+.09,0,x+w-.09,y+.34,.26,'plank'); n=int((w-.2)/.2)
        for i in range(n): basket(k,x+.2+i*(w-.4)/max(1,n-1),y+.21,load[i%len(load)],.085,.08,.261)
def market(k):
    # small open market house at the back, stalls round it
    for x in (1.35,2.75):
        for y in (1.5,2.8): k.box(x-.08,y-.08,0,x+.08,y+.08,.85,'stone')
    k.box(1.98,1.43,0,2.12,1.57,.85,'stone'); k.box(1.28,2.08,0,1.42,2.22,.85,'stone')
    k.box(1.25,1.4,.85,2.85,2.9,.95,'timber'); hip(k,1.25,1.4,2.85,2.9,1.03,.85,'x','tile',.12)
    k.box(1.85,1.95,1.5,2.25,2.35,1.95,'timber'); pyramid(k,1.85,1.95,2.25,2.35,1.95,.4,'tile',.08)
    k.box(1.7,1.8,0,2.3,2.3,.28,'plank'); barrel(k,2.55,1.9); k.box(1.6,2.45,0,1.9,2.7,.25,'plank')
    stall(k,.18,.95,.75,.85,'x','cloth',('red','veg')); stall(k,.18,2.02,.75,.82,'x','linen',('straw','veg'))
    stall(k,1.05,.18,.85,.75,'y','linen',('veg','red')); stall(k,2.05,.18,.8,.75,'y','cloth',('straw','red'))
    cart(k,.42,.32,'veg'); barrel(k,1.12,1.2); barrel(k,.98,2.75,.24); k.box(2.55,1.05,0,2.85,1.28,.22,'plank'); basket(k,2.35,1.15,'red')
def monastery(k):
    # church along the back left, tower at its near end, cloister court in front
    k.box(.95,1.95,0,2.87,2.85,1.15,'stone'); k.gable(.95,1.95,2.87,2.85,1.15,.85,'x','tile','stone',.1)
    k.box(.2,2.05,0,.95,2.8,1.95,'stone'); k.box(.16,2.01,1.95,.99,2.84,2.03,'stone'); k.box(.23,2.08,2.03,.92,2.77,2.45,'stone'); pyramid(k,.23,2.08,.92,2.77,2.45,.95,'tile',.12)
    for u in (2.25,2.5): k.box(.2,u,2.1,.24,u+.12,2.36,'dark')
    for u in (.4,.64): k.box(u,2.05,2.1,u+.12,2.09,2.36,'dark')
    door(k,'x',.2,2.42,.32,.6); k.box(.05,2.2,0,.17,2.66,.06,'stone')
    for x in (1.2,1.65): k.box(x,1.92,.8,x+.13,1.96,1.08,'dark')
    # east range and covered walk
    k.box(2.25,.2,0,2.87,1.95,.75,'stone'); k.gable(2.25,.2,2.87,1.95,.75,.5,'y','tile','stone',.1); arcade(k,'y',1.86,.25,1.6,4,.5,w=.08,t=.09); lean(k,1.78,.2,2.24,1.65,.5,.72,'x','tile',.06)
    arcade(k,'x',1.52,.98,1.85,3,.5,w=.08,t=.09); lean(k,.95,1.42,1.77,1.94,.5,.74,'y','tile',.06)
    door(k,'y',.2,2.56,.28,.52)
    # garden wall, beds, well, cross
    k.box(.1,.1,0,.2,1.95,.32,'stone'); k.box(.07,.07,.32,.23,1.98,.37,'stone'); k.box(.2,.1,0,.8,.2,.32,'stone'); k.box(.23,.07,.32,.82,.23,.37,'stone'); k.box(1.2,.1,0,2.2,.2,.32,'stone'); k.box(1.18,.07,.32,2.2,.23,.37,'stone')
    for x,y in ((.4,.45),(1.05,.45),(.4,1.0),(1.05,1.0)):
        k.box(x,y,0,x+.45,y+.35,.07,'wood')
        for i in range(3): cyl(k,x+.1+i*.125,y+.18,.071,.2,.06,.02,'veg',7)
    banner(k,'x',.2,2.42,.95,1.6,.26); banner(k,'y',2.05,.57,1.2,1.85,.24)

# --- homes
def hut0(k):                                            # low hipped cottage with a plank pen
    k.box(.5,.75,0,1.85,1.85,.1,'stone'); k.box(.53,.78,.1,1.82,1.82,.5,'wall'); hip(k,.53,.78,1.82,1.82,.58,.8,'x','thatch',.17)
    door(k,'y',.78,1.05,.28,.44); k.box(1.4,.74,.24,1.6,.78,.4,'dark'); beam(k,(.55,.76,.1),(.55,.76,.5),.03); beam(k,(1.8,.76,.1),(1.8,.76,.5),.03)
    k.box(.98,1.12,1.22,1.36,1.46,1.44,'timber'); k.gable(.96,1.1,1.38,1.48,1.44,.14,'x','thatch',None,.05,.05)
    k.fence((.1,.12),(.8,.12),.3); k.fence((.1,.12),(.1,1.8),.3); k.fence((1.25,.12),(1.88,.12),.3); logs(k,.15,.45,1.35,3,.1); barrel(k,.4,.62,.24,.09); basket(k,1.55,.5,'veg')
    k.box(1.72,.3,0,1.76,.34,.62,'wood'); k.box(1.2,.3,0,1.24,.34,.62,'wood'); beam(k,(1.2,.32,.6),(1.76,.32,.6),.01,'linen'); k.box(1.32,.31,.32,1.62,.325,.59,'cloth')
def hut1(k):                                            # turf-walled longhouse, gable to the sun side, byre lean-to
    k.box(.2,1.0,0,1.88,1.82,.42,'turf'); k.box(.17,.97,0,1.9,1.85,.12,'stone'); k.gable(.2,1.0,1.88,1.82,.42,.78,'x','turf','plank',.1,.1)
    door(k,'x',.2,1.41,.3,.52); beam(k,(.08,1.02,.38),(.08,1.47,1.32),.03); beam(k,(.08,1.8,.38),(.08,1.35,1.32),.03)
    k.box(1.3,1.3,1.05,1.5,1.5,1.32,'timber')
    for x in (.85,1.8): k.post(x,.35,.4,'wood',.035)
    lean(k,.76,.24,1.9,1.0,.4,.62,'y','thatch',.09); k.box(1.35,.4,0,1.72,.6,.18,'straw'); trough(k,.95,.42,1.25,.58,.14)
    heap(k,.4,.45,.2,.16,'wood',5); k.fence((.1,.12),(.7,.12),.28); k.fence((.1,.12),(.1,.9),.28); k.box(.06,1.68,.0,.12,1.72,.95,'wood'); k.box(.075,1.72,.55,.095,1.94,.92,'cloth')
def house0(k):
    cottage(k); k.box(.545,1.62,.3,.575,1.8,.62,'cloth')
def house1(k):                                          # two storeys, gable to the shaded side, tiled, low side wing
    k.box(.85,.35,0,1.85,1.88,.62,'stone'); k.box(.79,.29,.62,1.88,1.9,1.18,'wall'); frame(k,.79,.29,1.88,1.9,.62,1.18,.36); k.gable(.79,.29,1.88,1.9,1.18,.75,'y','tile',o=.1)
    k.box(1.2,.25,.82,1.45,.29,1.05,'dark'); k.box(.75,.95,.82,.79,1.2,1.05,'dark'); door(k,'y',.35,1.12); k.box(1.0,.2,0,1.28,.33,.06,'stone'); k.box(1.5,.32,.25,1.68,.35,.45,'dark')
    k.box(1.2,1.45,1.5,1.42,1.67,2.25,'stone')
    k.box(.25,1.1,0,.85,1.88,.5,'wall'); lean(k,.13,1.0,.79,1.92,.48,.78,'x','tile',.07); door(k,'x',.25,1.5,.24,.44)
    k.fence((.1,.12),(.8,.12),.28); k.fence((.1,.12),(.1,.9),.28); barrel(k,.68,.75,.25,.09); logs(k,.2,.5,.62,3,.1)
    for i in range(3): cyl(k,.25+i*.17,.32,0,.13,.06,.02,'veg',7)
    banner(k,'y',.29,1.7,.7,1.12,.2)
def house2(k):                                          # merchant's house: cross gables, gallery over an open ground floor
    k.box(.7,.75,0,1.88,1.88,.6,'stone'); k.box(.2,1.25,0,.7,1.88,.6,'stone'); k.box(.15,1.2,.6,1.9,1.9,1.15,'wall'); k.box(.95,.2,.6,1.9,1.2,1.15,'wall')
    k.gable(.15,1.2,1.9,1.9,1.15,.55,'x','thatch',o=.11); k.gable(.95,.2,1.9,1.55,1.15,.6,'y','thatch',o=.11)
    for x in (1.0,1.84): k.post(x,.26,.6)
    for x in (1.0,1.42,1.84): k.box(x-.03,.18,.6,x+.03,.21,1.15,'timber')
    k.box(.95,.17,.6,1.9,.21,.66,'timber'); k.box(1.32,.17,.78,1.52,.2,1.02,'dark'); k.box(.92,.6,.78,.95,.82,1.02,'dark'); door(k,'x',.7,.98,.24,.5); door(k,'x',.2,1.56,.26,.5)
    barrel(k,1.2,.48,.24,.09); k.box(1.45,.4,0,1.72,.62,.24,'plank'); k.box(1.5,1.55,1.5,1.7,1.75,2.1,'stone')
    k.fence((.1,.12),(.8,.12),.28); k.fence((.1,.12),(.1,1.1),.28); banner(k,'x',.15,1.32,.7,1.12,.18); trough(k,.3,.4,.6,.6,.15)

# --- work
def mill(k):                                            # post mill, sails to the sunlit side
    c=(1.15,1.0)
    for a,b in ((-.55,-.55),(.55,-.55),(-.55,.55),(.55,.55)): beam(k,(c[0]+a,c[1]+b,.1),(c[0]+a*.12,c[1]+b*.12,.72),.05); k.box(c[0]+a-.12,c[1]+b-.12,0,c[0]+a+.12,c[1]+b+.12,.14,'stone')
    cyl(k,*c,.1,.75,.09,.09,'timber',10); beam(k,(.6,.45,.17),(1.7,1.55,.17),.05); beam(k,(1.7,.45,.171),(.6,1.55,.171),.049)
    k.box(.75,.62,.75,1.65,1.38,1.75,'plank'); k.gable(.75,.62,1.65,1.38,1.75,.5,'x','thatch','plank',.1,.08); k.box(1.05,.59,1.15,1.28,.62,1.45,'dark'); k.box(.72,.59,.72,1.68,1.41,.8,'timber')
    ladder(k,(1.95,.9,0),(1.66,.9,.8),(0,.2),7)
    h=(.42,1.0,1.55); disc_log(k,(.36,1.0,1.55),(.76,1.0,1.6),.07,'timber')
    for i in range(4):
        t=math.pi/2*i+math.radians(28); u=(math.cos(t),math.sin(t)); n=(-u[1],u[0]); p=lambda r,s,x=.42:(x,h[1]+u[0]*r+n[0]*s,h[2]+u[1]*r+n[1]*s)
        beam(k,h,p(1.12,0),.03,'wood')
        for s in (.0,.24): beam(k,p(.26,s,.40),p(1.1,s,.40),.012,'wood')
        for j in range(5): r=.28+j*.2; beam(k,p(r,0,.40),p(r,.24,.40),.011,'wood')
        k.mesh([p(.3,.02,.41),p(1.08,.02,.41),p(1.08,.23,.41),p(.3,.23,.41),p(.3,.02,.418),p(1.08,.02,.418),p(1.08,.23,.418),p(.3,.23,.418)],[(0,1,2,3),(7,6,5,4),(0,4,5,1),(1,5,6,2),(2,6,7,3),(3,7,4,0)],'linen' if i%2 else 'cloth')
    for x,y in ((1.5,.22),(1.68,.3),(1.55,.42)): cyl(k,x,y,0,.2,.09,.05,'linen',8)
    k.fence((1.0,.08),(1.9,.08),.26)
def lumber_camp(k):
    for x in (.25,1.0,1.75):
        for y in (.5,1.65): k.post(x,y,.72,r=.055)
    for y in (.5,1.65): k.box(.19,y-.05,.68,1.81,y+.05,.77,'timber')
    for x in (.25,1.75): k.box(x-.045,.551,.68,x+.045,1.599,.77,'timber'); k.post(x,1.07,1.3,z=.77)
    k.gable(.25,.5,1.75,1.65,.75,.62,'x','thatch',None,.17)
    logs(k,.38,1.6,1.0,4,.17); k.box(1.35,.62,0,1.62,.85,.24,'plank'); k.box(.17,.6,.15,.19,.84,.66,'cloth')
    # sawhorse with a trunk, stump with an axe, planks
    for x in (.95,1.5): beam(k,(x,.06,0),(x,.3,.3),.02,'wood'); beam(k,(x,.3,0),(x,.06,.3),.02,'wood')
    disc_log(k,(.85,.18,.3),(1.8,.18,.3),.065,'wood'); beam(k,(1.2,.02,.33),(1.2,.36,.42),.012,'iron')
    cyl(k,.12,1.75,0,.16,.1,.09,'wood',10); beam(k,(.12,1.75,.17),(.12,1.55,.42),.014,'wood')
def mining_camp(k):
    # timbered shaft mouth in a rocky knoll, open shed over the ore bins
    q=[(.95,1.05),(1.9,1.0),(1.92,1.92),(.9,1.9)]; r=[(1.12,1.25),(1.7,1.22),(1.72,1.78),(1.08,1.75)]
    k.mesh([(*p,0) for p in q]+[(1.12,1.22,.7),(1.7,1.25,.95),(1.68,1.75,1.05),(1.1,1.72,.8)],[(3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)],'rock')
    k.box(.82,1.3,0,1.05,1.36,.62,'timber'); k.box(.82,1.68,0,1.05,1.74,.62,'timber'); k.box(.8,1.25,.62,1.08,1.79,.7,'timber'); k.box(.93,1.36,0,1.0,1.68,.62,'dark')
    for x in (1.0,1.85): k.post(x,.25,.6); k.post(x,.9,.8)
    lean(k,.88,.14,1.96,1.0,.62,.9,'y','plank'); k.box(1.1,.35,0,1.72,.7,.22,'plank'); heap(k,1.41,.52,.22,.18,'ore',7,2)
    for a in (.04,): cart(k,.32,1.0,'ore')
    basket(k,.3,.55,'ore',.12,.17); basket(k,.58,.68,'ore',.12,.17); basket(k,.62,.35,'rock',.12,.17)
    for x,y in ((.84,.3),(.84,.46)): beam(k,(x,y,0),(x+.13,y,.5),.014,'wood'); beam(k,(x+.02,y-.0,.45),(x+.24,y,.53),.02,'iron')
    heap(k,.4,1.75,.24,.24,'ore',8,5); k.post(.12,.12,1.05,r=.03); k.box(.15,.11,.65,.41,.13,1.02,'cloth')
def rough(k,x,y,r,h,c,n=20,seed=1,big=.1):                # broken stones and tiles lying anyhow
    import random; q=random.Random(seed)
    for i in range(n):
        t=q.random()*6.283; d=r*q.random()**.6; z=h*(1-d/r)*q.random(); X,Y=x+d*math.cos(t),y+d*math.sin(t); s=big*(.45+.75*q.random()); a=q.random()*3.14; u=s*(.7+.6*q.random())
        beam(k,(X-u*math.cos(a),Y-u*math.sin(a),z+s*.55),(X+u*math.cos(a),Y+u*math.sin(a),z+s*(.35+.7*q.random())),s*.62,c)
def tower(k):
    k.box(.12,.12,0,.88,.88,.22,'stone'); k.box(.16,.16,.22,.84,.84,1.8,'stone'); k.box(.09,.09,1.8,.91,.91,1.92,'stone'); merlons(k,.09,.09,.91,.91,1.92,.15)
    for z in (.75,1.32): k.box(.48,.14,z,.53,.17,z+.24,'dark')
    k.box(.14,.48,1.32,.17,.53,1.56,'dark'); door(k,'x',.16,.5,.24,.46,.22); k.box(-.02,.36,0,.119,.64,.22,'stone'); k.box(-.12,.36,0,-.021,.64,.11,'stone'); banner(k,'y',.16,.68,1.1,1.68,.2); banner(k,'x',.16,.5,.78,1.24,.2)
def pasture(k):
    H=.34
    k.fence((.08,.08),(1.2,.08),H); k.fence((1.7,.08),(2.92,.08),H); k.fence((.08,.08),(.08,2.92),H); k.fence((.08,2.92),(2.92,2.92),H); k.fence((2.92,.08),(2.92,2.92),H)
    k.post(1.2,.08,.45,'wood',.035); k.post(1.7,.08,.45,'wood',.035); beam(k,(1.2,.08,.36),(1.45,-.04+.1,.36),.015,'wood')
    k.box(1.85,1.95,0,2.8,2.8,.1,'stone'); k.box(1.88,1.98,.1,2.77,2.77,.68,'plank'); k.gable(1.88,1.98,2.77,2.77,.68,.6,'x','thatch','plank',.14,.1); k.box(1.85,2.16,.0,1.88,2.6,.58,'dark')
    k.box(1.82,2.12,.0,1.875,2.16,.62,'timber'); k.box(1.82,2.6,0,1.875,2.64,.62,'timber'); k.box(1.82,2.12,.62,1.875,2.64,.67,'timber')
    cyl(k,.65,2.35,0,.32,.3,.34,'straw',14); cyl(k,.65,2.35,.321,.72,.34,.03,'straw',14); k.post(.65,2.35,.85,'wood',.015,.7)
    trough(k,.9,.9,1.45,1.12)
    for x,y in ((1.3,2.55),(1.3,2.3)): k.box(x,y,0,x+.32,y+.2,.2,'straw')
    k.post(2.85,.16,.95,r=.03); k.box(2.57,.15,.6,2.82,.17,.92,'cloth')
def dock(k):
    Z=.36
    k.box(1.0,1.15,Z-.07,2.88,2.88,Z,'plank'); k.box(.1,1.75,Z-.071,1.0,2.55,Z-.001,'plank'); k.box(1.75,.1,Z-.071,2.5,1.15,Z-.001,'plank')
    for x,y in ((.16,1.82),(.16,2.48),(.6,1.82),(.6,2.48),(1.06,1.22),(1.06,2.0),(1.06,2.8),(1.82,.16),(2.43,.16),(1.82,.62),(2.43,.62),(2.0,1.22),(2.8,1.22),(2.8,2.0),(2.8,2.8)): cyl(k,x,y,0,Z-.071,.055,.055,'timber',9)
    for x,y in ((.16,1.82),(.16,2.48),(1.82,.16),(2.43,.16),(1.08,1.23)): cyl(k,x,y,Z+.001,Z+.2,.055,.05,'timber',9)
    # house on the deck
    k.box(1.75,1.95,Z,2.78,2.8,Z+.62,'plank'); k.gable(1.75,1.95,2.78,2.8,Z+.62,.62,'x','tile','plank',.13,.08); door(k,'x',1.75,2.38,.32,.52,Z); k.box(2.1,1.92,Z+.25,2.35,1.95,Z+.48,'dark'); banner(k,'y',1.95,2.57,Z+.15,Z+.58,.22)
    # crane
    k.box(1.25,2.0,Z,1.5,2.25,Z+.1,'timber'); beam(k,(1.38,2.12,Z),(1.38,2.12,1.75),.05); beam(k,(1.5,2.12,1.5),(.35,2.12,2.0),.04); beam(k,(1.38,2.12,1.0),(.85,2.12,1.77),.03); beam(k,(.4,2.12,1.96),(.4,2.12,1.05),.012,'linen'); k.box(.27,1.99,.83,.53,2.25,1.05,'plank')
    # nets on a rack, barrels, crates, pennant
    k.post(1.25,1.4,Z+.55,'wood',.025,Z); k.post(1.85,1.4,Z+.55,'wood',.025,Z); beam(k,(1.2,1.4,Z+.55),(1.9,1.4,Z+.55),.02,'wood'); k.mesh([(1.28,1.36,Z+.1),(1.82,1.36,Z+.1),(1.82,1.39,Z+.53),(1.28,1.39,Z+.53),(1.28,1.33,Z+.1),(1.82,1.33,Z+.1),(1.82,1.36,Z+.53),(1.28,1.36,Z+.53)],[(3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)],'net')
    barrel(k,2.6,1.4,.27,.1,Z); barrel(k,2.38,1.5,.27,.1,Z); barrel(k,2.6,1.65,.27,.1,Z); k.box(2.2,.55,Z,2.42,.8,Z+.22,'plank'); basket(k,1.95,.8,'white',.11,.13,Z)
    k.post(2.8,1.2,1.5,r=.03,z=Z); k.box(2.5,1.19,1.05,2.77,1.21,1.47,'cloth'); k.box(1.2,2.6,Z,1.45,2.82,Z+.2,'plank')
def well(k):
    cyl(k,.5,.5,0,.3,.3,.28,'stone'); cyl(k,.5,.5,.301,.31,.21,.21,'dark')
    for y in (.17,.83): k.post(.5,y,.85,r=.04)
    k.gable(.25,.15,.75,.85,.85,.25,'y','plank',None,.07,.05); disc_log(k,(.5,.17,.66),(.5,.83,.66),.045,'wood'); beam(k,(.5,.5,.62),(.5,.5,.44),.01,'linen'); cyl(k,.5,.5,.33,.45,.06,.075,'wood',9); trough(k,.05,.1,.2,.55,.14)

# --- building sites, all regions
def scaffold(k,ax,p,a,b,levels,d=.28,step=.75):         # poles and plank walks in front of a wall, at p-d..p
    n=max(1,round((b-a)/step)); m=lambda u,v,z:(u,v,z) if ax=='x' else (v,u,z); top=levels[-1]+.32
    for i in range(n+1):
        u=a+(b-a)*i/n
        beam(k,m(u,p-d,0),m(u,p-d,top),.024,'wood')
        for z in levels: beam(k,m(u,p-d-.05,z-.05),m(u,p,z-.05),.018,'wood')
    for j,z in enumerate(levels):
        x=m(a-.08,p-d+.03,z-.03); y=m(b+.08,p-.05,z); k.box(*x,*y,'plank'); beam(k,m(a-.1,p-d-.03,z+.25),m(b+.1,p-d-.03,z+.25),.016,'wood')
    beam(k,m(a,p-d-.05,.05),m(a+(b-a)/n,p-d-.05,levels[0]+.2),.016,'wood')
def ragged(k,ax,p,a,b,h,t=.2,c='stone'):                # wall with a stepped, unfinished top
    n=len(h); w=(b-a)/n
    for i,z in enumerate(h): u=a+i*w; k.box(*((u,p,0,u+w,p+t,z) if ax=='x' else (p,u,0,p+t,u+w,z)),c)
def blocks(k,x,y,n=3,z=0,s=.17):
    for i in range(n):
        for j in range(n-i): k.box(x+j*s*1.15+i*s*.55,y,z+i*s*.8,x+j*s*1.15+i*s*.55+s,y+s,z+(i+1)*s*.8-.004,'stone')
def foundation(k):
    ragged(k,'y',.5,.5,1.8,(.5,.42,.3,.3,.45,.55)); ragged(k,'x',.5,.7,1.8,(.42,.3,.12,.12,.35,.5)); ragged(k,'x',1.6,.7,1.8,(.6,.75,.75,.55,.4)); ragged(k,'y',1.6,.7,1.6,(.45,.35,.5,.6))
    scaffold(k,'y',.48,1.0,1.8,(.5,)); k.post(.62,1.72,1.15,z=.55); k.post(1.7,1.7,1.05,z=.4)
    blocks(k,1.2,.14); blocks(k,.18,.35,2)
    for i in range(3): k.box(.7+i*.0,.62+.22+i*.13,.0,1.5,.73+.22+i*.13,.05+.02*i,'plank')
    beam(k,(1.75,.2,0),(1.75,.48,.62),.02,'wood'); beam(k,(1.88,.2,0),(1.88,.48,.6),.02,'wood')
def foundation1(k):
    ragged(k,'y',.8,.8,3.7,(.75,.75,.6,.6,.45,.3,.3,.5,.7,.9),.25); ragged(k,'x',.8,1.05,3.7,(.6,.45,.45,.3,.14,.14,.14,.35,.55,.55,.8),.25)
    ragged(k,'x',3.45,1.05,3.7,(1.0,1.2,1.2,1.05,.9,.9,1.1),.25); ragged(k,'y',3.45,1.05,3.45,(.8,.7,.7,.9,1.1,1.05),.25); ragged(k,'x',2.2,1.05,3.45,(.4,.3,.3,.45,.2,.2,.5),.2)
    scaffold(k,'y',.78,2.4,3.7,(.6,1.2),.32,.65); scaffold(k,'x',.78,2.7,3.7,(.6,1.15),.32,.5); ladder(k,(.12,2.55,0),(.44,2.55,.7),(0,.17),7); ladder(k,(2.85,.08,0),(2.85,.4,.7),(.17,0),7)
    # hoist: tripod with a rope and a block
    for a,b in ((-.45,-.4),(.45,-.4),(0,.5)): beam(k,(1.9+a,1.55+b,0),(1.9,1.55,1.9),.04)
    beam(k,(1.9,1.55,1.88),(1.9,1.55,.75),.012,'linen'); k.box(1.78,1.44,.55,2.02,1.66,.75,'stone')
    for y in (2.7,): k.box(1.5,y,0,3.0,y+.09,.1,'timber'); k.box(1.55,y+.14,0,3.05,y+.23,.1,'timber'); k.box(1.45,y+.05,.101,2.95,y+.14,.2,'timber')
    blocks(k,1.35,.2,4); blocks(k,1.4,.42,3); rough(k,.42,1.15,.32,.26,'rock',18,4,.11)
    for i in range(3): k.box(.2,1.75+i*.12,0,.72,1.85+i*.12,.09,'timber')
    k.post(3.55,3.55,1.75,r=.05,z=1.05); k.post(1.2,3.55,1.75,r=.05,z=1.0)
def rubble(k):
    ragged(k,'x',1.68,.75,1.88,(.25,.5,.75,.85,.6),.18); ragged(k,'y',1.68,.55,1.68,(.15,.22,.4,.55,.7),.2)
    rough(k,1.0,1.02,.92,.5,'stone',46,7,.13); rough(k,.75,.75,.6,.3,'rock',18,8,.1); rough(k,1.2,1.15,.6,.5,'red',16,9,.09)
    for a,b in (((.25,.55,.06),(1.45,1.35,.72)),((.4,1.7,.06),(1.3,.75,.5)),((1.8,.3,.05),(.8,1.2,.6)),((.12,1.05,.05),(.95,1.3,.42)),((1.0,.12,.05),(1.35,1.1,.55))): beam(k,a,b,.05)
def materials(k):                                       # stock of building stuff on one tile
    blocks(k,.12,.55,4,0,.17); logs(k,.1,.9,.12,3,.12); k.box(.72,.72,0,.94,.94,.2,'plank')


STYLE=BASE
SHEETS=dict(
  west_town_center=[("west_town_center",town_center,4,"grand town hall of a prosperous market town: rubble stone ground floor, half-timbered lime-washed upper floor, great faded clay tile roof with a cross gable and a stone chimney, round-arched stone arcades under tiled lean-to roofs on both fronts with baskets, crates and barrels in them, square stone turret on the near corner with an open timber bell stage, one bronze bell and a tiled pyramid roof")],
  west_castle=[("west_castle",castle,4,"massive royal castle of weathered grey rubble masonry with dressed corner stones: tall square keep with four corner turrets, lower curtain wall, four round corner towers with battlements, twin-towered gatehouse with an arched passage and a raised iron portcullis, narrow arrow slits; the gate passage is a real transparent hole; all wall tops and tower tops are solid stone")],
  west_town_center0=[("west_town_center0",town_center0,4,"early village meeting hall of the plainest local materials: long low hall under a huge weathered thatched roof, daub walls with rough grey posts, crossed gable timbers, small thatched porch, open lean-to shed of grey planks, small open thatched craft shed with a bench, rough wooden lookout tower on four splayed posts with a ladder and a thatched cap, iron cauldron on a frame, stacked logs, wattle fence")],
  west_army=[("west_barracks",barracks,3,"barracks: two wings with faded clay tile roofs, rubble stone ends, half-timbered upper floor on posts with bunks in the shade beneath, straw training dummies, a rack of spears and small round shields standing free in the open transparent yard, wattle fence"),
    ("west_archery_range",archery_range,3,"archery range: long low lime-washed hall with a clay tile roof and open front gallery on posts, open transparent yard with three round straw targets on wooden easels (plain straw with a pale ring and a dull red centre), bow stand, barrel of arrows, wattle fence"),
    ("west_stable",stable,3,"stable: long open stalls with plank partitions under a thatched roof, taller half-timbered hay barn behind, plank shed with straw bales, one brown horse standing in the open transparent yard, water trough, heap of hay, rail fence"),
    ("west_siege_workshop",siege_workshop,3,"siege workshop: big open carpenters' shed with a clay tile roof on heavy posts, half-built wooden catapult on wheels in front of it, squared beams, trunks, a spare wheel, stone shot, ladder; the shed and the yard are open and transparent")],
  west_trade=[("west_barracks0",barracks0,3,"early barracks: log hall with crossed log corners under a heavy thatched roof, lean-to of grey planks with stacked logs, straw training dummies, rack of spears, fence of rough pointed stakes; open transparent yard"),
    ("west_blacksmith",blacksmith,3,"blacksmith's forge: soot-blackened rubble stone house with a clay tile roof, heavy sooty stone chimney over an open hearth with a dull ember glow, plank porch on posts with an iron anvil on a stump, quenching barrel, charcoal heap, iron bars, cart wheels, grindstone"),
    ("west_market",market,3,"market: open stone and timber market house on pillars with a hipped clay tile roof with a small louvred roof turret, four stalls with plain worn cloth awnings (two pure magenta, two faded undyed linen, no stripes), baskets of vegetables, apples and grain, a handcart, barrels, crates"),
    ("west_monastery",monastery,3,"small monastery: rubble stone church with a clay tile roof and a square bell tower with a pyramid roof, side range, round-arched cloister walk, low garden wall, four small herb beds edged with boards standing free in the open transparent court")],
  west_homes=[("west_hut0",hut0,2,"poor cottage: very low stained daub walls under a big hipped weathered thatch roof with a small smoke vent, washing line with a clean magenta cloth, firewood, barrel, crooked wattle fence"),
    ("west_hut1",hut1,2,"poor turf longhouse: walls of stacked turf on stones, steep roof of grassy old turf over plank gable, crossed gable boards, small smoke vent, thatched lean-to byre with straw and a trough, wattle fence"),
    ("west_house0",house0,2,"peasant house, thatched roof with a wooden ridge, lime-washed timber-framed walls on a rubble plinth, small shuttered window, stone chimney, lean-to of weathered planks over stacked firewood, handcart in the yard, woven fence"),
    ("west_house1",house1,2,"craftsman's town house: rubble stone ground floor, jettied half-timbered lime-washed upper floor, faded clay tile roof, stone chimney, tiled side wing, barrel, firewood, small cabbages, wattle fence")],
  west_work=[("west_mill",mill,2,"post windmill: weathered plank body with a small thatched roof turning on a heavy timber trestle on four stones, four large lattice sails with cloth, two in worn linen and two in pure magenta, rear ladder, flour sacks, short fence; open and transparent under the body"),
    ("west_lumber_camp",lumber_camp,2,"lumber camp: open timber store with a thatched roof on posts, no walls, big stack of round trunks with bark and pale sawn ends, a crate, trunk on a sawhorse with a saw, chopping stump with an axe"),
    ("west_mining_camp",mining_camp,2,"mining camp: timber-framed shaft mouth in a small grey rock knoll, plank shed on posts over an ore bin, handcart full of rusty ore, wicker baskets of ore and stone, two iron pickaxes, heap of ore lumps"),
    ("west_tower",tower,1,"slender square watch tower of weathered rubble stone with dressed corners, narrow arrow slits, battlements, small oak door")],
  west_land=[("west_pasture",pasture,3,"fenced cattle paddock: weathered wooden rail fence all round, small plank barn with a thatched roof in the far corner, round hayrick, water trough, two straw bales, no animals; everything inside the fence is open and fully transparent"),
    ("west_dock",dock,3,"fishing dock: weathered plank decks on round timber piles that end cleanly at the bottom, plank dock house with a clay tile roof, wooden hoisting crane with a crate on its rope, fishing net drying on a rack, barrels, basket of fish; no water, everything between and under the piles is transparent"),
    ("west_house2",house2,2,"merchant's house: two crossing thatched gables, half-timbered lime-washed upper floor over a rubble stone ground floor, the front gable standing on posts over barrels and a crate, stone chimney, trough, wattle fence"),
    ("west_well",well,1,"village well: round rubble stone ring, two posts, small plank roof, winding drum with a rope and a bucket, wooden trough")],
  sites=[("foundation",foundation,2,"building site: low half-built rubble stone walls with ragged stepped tops, rough pole scaffolding of dull grey old poles with plank walks, planks, dressed stone blocks; all timber is dry and grey-brown, never reddish; no magenta cloth, inside the walls it is open and transparent"),
    ("foundation1",foundation1,4,"large building site: long half-built rubble stone walls with ragged stepped tops, tall pole scaffolding with plank walks and ladders, timber tripod hoist lifting a stone block, stacks of dressed stone, squared oak beams, heap of raw field stones; all timber is dry and grey-brown, never reddish; no magenta cloth, inside the walls it is open and transparent"),
    ("rubble",rubble,2,"remains of a collapsed house: low heap of irregular broken field stones of many sizes and crumbled mortar (no neat cubes), split and charred beams and a few broken clay tiles, ragged stumps of two walls; no magenta cloth"),
    ("materials",materials,1,"stock of building material: pile of dressed stone blocks, three trunks, a crate; no magenta cloth")],
)
# --- embassy ----------------------------------------------------------------------------------------------------------------
def embassy(k):                                         # guest hall: arcade below, timbered hall above, stepped gable to the sun
    k.box(.78,.6,0,1.88,1.85,.62,'stone'); arcade(k,'y',.55,.6,1.85,3,.62,w=.09,t=.1); k.box(.55,.6,.62,1.88,1.85,.7,'stone'); k.box(.5,.55,0,.8,1.88,.05,'stone')
    k.box(.6,.64,.7,1.86,1.81,1.22,'wall'); frame(k,.6,.64,1.86,1.81,.7,1.22,.3); k.gable(.68,.64,1.88,1.81,1.22,.78,'x','tile','stone',.08)
    for i in range(5): k.box(.58,.6+i*.125,1.22+i*.17,.7,1.85-i*.125,1.39+i*.17,'stone')
    for u in (.85,1.225,1.6): k.box(.565,u-.09,.84,.6,u+.09,1.1,'dark')
    k.box(.56,1.15,1.42,.6,1.3,1.68,'dark'); door(k,'x',.78,1.225,.28,.46); door(k,'y',.6,1.25,.24,.44)
    for u in (.95,1.55): k.box(u-.09,.6,.84,u+.09,.63,1.1,'dark')
    k.box(1.02,.36,0,1.48,.6,.05,'stone'); envoy(k); k.box(.12,1.08,0,.5,1.37,.012,'rug'); chest(k,.35,.5); chest(k,.62,.25,0,.16,.24)
SHEETS['west_embassy']=[("west_embassy",embassy,2,"stately guest hall of dressed grey stone with a row of three round arches along the front, timber-framed cream plastered upper hall with tall glazed windows, steep clay tile roof between stepped stone gables, stone paving and a dull red carpet before the door; on each side of the front a tall pole with one long narrow flat magenta banner, two closed gift chests in the forecourt; a dignified guest house for foreign envoys, no religious signs, no chimney, no workshop clutter")]
def gun_tower(k):                                       # low round gun tower
    lathe(k,.5,.5,[(0,.5),(.42,.445),(.42,.475),(.48,.475),(.48,.44),(.98,.43),(.98,.49),(1.1,.49)],'stone',32); breastwork(k,.5,.5,.49,1.1,'stone')
    for a in ('x','y'): gun(k,a,.03,.5,1.2); port(k,a,.065,.5,.72)
    k.mesh([(.05,.25,.5),(.25,.05,.5),(.25,.05,.95),(.05,.25,.95)],[(0,1,2,3)],'cloth')
def keep(k):                                            # the watch tower grown up: corner turrets and a raised lookout
    k.box(.03,.03,0,.97,.97,.16,'stone'); k.box(.07,.07,.16,.93,.93,.34,'stone'); k.box(.11,.11,.34,.89,.89,2.1,'stone'); k.box(.09,.09,1.12,.91,.91,1.18,'stone')
    for i in range(5):
        t=.235+i*.12; k.box(t,.05,2.0,t+.05,.11,2.1,'stone'); k.box(.05,t,2.0,.11,t+.05,2.1,'stone')
    k.box(.04,.04,2.1,.96,.96,2.24,'stone'); merlons(k,.04,.04,.96,.96,2.24,.13)
    for x,y in ((.1,.1),(.9,.1),(.1,.9),(.9,.9)): cyl(k,x,y,1.72,1.92,.03,.13,'stone',16); cyl(k,x,y,1.92,2.5,.13,.13,'stone',16); roundtop(k,x,y,.1,2.5,6)
    k.box(.3,.3,2.24,.7,.7,2.72,'stone'); merlons(k,.26,.26,.74,.74,2.72,.1)
    for z in (.72,1.42): k.box(.27,.09,z,.32,.12,z+.24,'dark'); k.box(.09,.27,z,.12,.32,z+.24,'dark')
    door(k,'x',.11,.5,.22,.42,.34); k.box(-.05,.36,0,.029,.64,.17,'stone'); k.box(.0,.36,.17,.069,.64,.34,'stone'); banner(k,'y',.11,.6,1.2,1.92,.24); banner(k,'x',.11,.6,1.2,1.92,.24)
SHEETS['west_towers']=[("west_bombard_tower",gun_tower,1,"squat round gun tower of weathered rubble stone with very thick leaning walls, a rounded stone moulding, a flat solid stone gun platform on top behind broad low merlons, two short thick dark iron bombards looking out through the gaps, one to the lower left and one to the lower right, one round black gun port in a dressed stone ring under each, no door on these sides, one clean magenta banner on the near side"),
    ("west_keep",keep,1,"strong tall square keep of weathered rubble stone with dressed corners and a stone string course, stepped plinth, four small round corner turrets with battlements, projecting battlements on stone corbels, a smaller raised lookout turret with battlements in the middle, all tower tops solid stone floors, narrow arrow slits, small iron-bound oak door, two clean magenta banners")]
# --- buildings of single peoples --------------------------------------------------------------------------------------------
COL.update(slate=(.15,.16,.18),wash=(.72,.69,.62))
def crow(k,ax,a,b,p,q,z,h,n=5,c='stone'):               # crow-stepped gable wall from p to q along ax, spanning a to b
    m=(a+b)/2
    for i in range(n):
        u=(b-a)/2*(1-i/n)+.03; z1=z+h*(i+1)/n+.1; k.box(*((p,m-u,z+h*i/n-.02,q,m+u,z1) if ax=='x' else (m-u,p,z+h*i/n-.02,m+u,q,z1)),c)
def bartizan(k,x,y,z,h=.5,r=.19,c='stone'):             # round turret growing out of a corner
    lathe(k,x,y,[(z-.34,.03),(z-.22,r*.55),(z-.2,r*.72),(z-.1,r*.8),(z-.08,r),(z,r*1.05),(z+.02,r),(z+h,r)],c,18); lathe(k,x,y,[(z+h-.02,r*1.25),(z+h+.03,r*1.25),(z+h+.46,.02)],'slate',18); lathe(k,x,y,[(z+h+.44,.02),(z+h+.5,.035),(z+h+.56,.005)],c,8)
    for t in (190,260): a=math.radians(t); beam(k,(x+(r-.02)*math.cos(a),y+(r-.02)*math.sin(a),z+h*.4),(x+(r-.02)*math.cos(a),y+(r-.02)*math.sin(a),z+h*.75),.03,'dark')
def tower_house(k):                                     # Scottish tower house: L plan, bartizans, crow steps, yard wall
    Z=1.95; k.box(1.0,1.62,0,2.72,2.72,.16,'stone'); k.box(1.04,1.66,.16,2.68,2.68,Z,'stone'); k.box(1.82,.72,0,2.72,1.7,.16,'stone'); k.box(1.86,.76,.16,2.68,1.7,Z,'stone')
    k.gable(1.14,1.66,2.62,2.68,Z,.68,'x','slate','stone',.04); k.gable(1.86,.86,2.68,2.17,Z,.55,'y','slate','stone',.04)
    crow(k,'x',1.66,2.68,1.04,1.18,Z,.68); crow(k,'x',1.66,2.68,2.56,2.68,Z,.68); crow(k,'y',1.86,2.68,.76,.9,Z,.55)
    k.box(1.02,2.02,Z+.6,1.22,2.32,Z+1.0,'stone'); k.box(2.13,.74,Z+.48,2.41,.94,Z+.86,'stone'); k.box(2.5,2.02,Z+.6,2.7,2.32,Z+1.0,'stone')
    for x,y in ((1.06,1.68),(1.06,2.66),(1.88,.78),(2.66,.78)): bartizan(k,x,y,Z-.14)
    for u,z in ((2.17,1.25),(2.17,.72)): k.box(1.01,u-.06,z,1.06,u+.06,z+.2,'dark')
    for u,z in ((2.27,1.42),(2.27,.86),(2.27,Z+.1)): k.box(u-.06,.73,z,u+.06,.78,z+.2,'dark')
    for z in (.9,1.45): k.box(1.83,1.2,z,1.88,1.3,z+.18,'dark'); k.box(1.42,1.63,z+.08,1.52,1.68,z+.26,'dark')
    k.box(1.8,1.3,.1,1.87,1.6,.66,'stone'); door(k,'x',1.82,1.45,.2,.44,.1)
    # yard wall with a small arched gate, byre against it
    def w(x0,y0,x1,y1,h=.4): k.box(x0,y0,0,x1,y1,h,'stone'); e=.003*(x1-x0>y1-y0); k.box(x0-.02-e,y0-.02-e,h-e,x1+.02+e,y1+.02+e,h+.05+e,'stone')
    w(.15,.15,2.85,.29); w(.15,.29,.29,1.0); w(.15,1.5,.29,2.85); w(.29,2.71,1.0,2.85); w(2.72,.29,2.85,.76)
    for y in (.92,1.42): k.box(.1,y,0,.34,y+.16,.66,'stone')
    k.box(.1,1.08,.52,.34,1.42,.66,'stone'); crow(k,'x',.92,1.58,.1,.34,.66,.2,3)
    k.box(.3,1.85,0,.86,2.7,.38,'stone'); lean(k,.24,1.8,.96,2.76,.4,.68,'x','slate'); k.box(.28,2.1,0,.31,2.34,.32,'dark')
    logs(k,1.0,1.6,.45,3,.11); barrel(k,.65,.5); barrel(k,.5,.72,.24); banner(k,'y',.75,2.27,.28,.76,.26); banner(k,'x',1.03,2.47,.62,1.3,.24)
def quoin(k,x,y,z0,z1,sx=1,sy=1,c='stone'):             # dressed corner stones, long and short by turns; the wall lies toward sx, sy
    n=max(2,round((z1-z0)/.13)); d=(z1-z0)/n
    for i in range(n):
        a,b=((.15,.09),(.09,.15))[i%2]; X=sorted((x-.014*sx,x+a*sx)); Y=sorted((y-.014*sy,y+b*sy)); k.box(X[0],Y[0],z0+i*d,X[1],Y[1],z0+(i+1)*d-.006,c)
def bale(k,x,y,z=0,a=.26,b=.2,h=.17): k.box(x,y,z,x+a,y+b,z+h,'linen'); [k.box(x+a*u,y-.008,z-.001,x+a*u+.02,y+b+.008,z+h+.01,'timber') for u in (.25,.68)]
def feitoria(k):                                        # Portuguese trading house: white walls, arcade with goods, lookout turret, sentry box
    k.box(.98,.93,0,2.87,2.87,.16,'stone'); k.box(1.0,.95,.16,2.85,2.85,1.32,'wash'); k.box(.97,.92,1.26,2.88,2.88,1.33,'stone'); hip(k,1.0,.95,2.85,2.85,1.4,.56,'y','tile',.14)
    for x,y,a,b in ((1.0,.95,1,1),(2.85,.95,-1,1)): quoin(k,x,y,.16,1.26,a,b)
    arcade(k,'y',.42,.95,2.3,3,.66,'wash',.13,.14); k.box(.42,.95,0,1.0,1.07,.66,'wash'); lean(k,.3,.86,1.02,2.34,.66,.98,'x','tile'); quoin(k,.42,.95,0,.66)
    # turret over the sunlit end
    k.box(.36,2.26,0,1.04,2.89,.14,'stone'); k.box(.4,2.3,.14,1.0,2.85,1.75,'wash'); quoin(k,.4,2.3,.14,1.75); quoin(k,.4,2.85,.14,1.75,1,-1); k.box(.34,2.24,1.75,1.06,2.91,1.83,'stone')
    for x in (.4,.88):
        for y in (2.3,2.73): k.box(x,y,1.83,x+.12,y+.12,2.16,'wash')
    k.box(.38,2.28,2.14,1.02,2.87,2.22,'stone'); pyramid(k,.38,2.28,1.02,2.87,2.22,.36,'tile',.1); k.box(.41,2.31,1.831,.44,2.84,1.95,'wash'); k.box(.45,2.31,1.831,.95,2.34,1.95,'wash')
    k.box(.37,2.5,.95,.41,2.64,1.25,'dark'); door(k,'x',.38,2.57,.24,.46)
    def w(ax,p,u,z,a=.17,h=.26):                       # window in a stone frame
        for m,o,c in ((.045,.03,'stone'),(0,.04,'dark')): k.box(*((p-o,u-a/2-m,z-m,p+.01,u+a/2+m,z+h+m) if ax=='x' else (u-a/2-m,p-o,z-m,u+a/2+m,p+.01,z+h+m)),c)
    for u in (1.25,1.65,2.05): w('x',1.0,u,1.01,h=.17)
    w('y',.95,1.35,.84); w('y',.95,1.35,.34,.13,.16)
    k.box(1.7,.72,.72,2.15,.95,.77,'stone'); [k.box(x,.73,.77,x+.025,.755,.98,'timber') for x in (1.71,1.82,1.93,2.04,2.12)]; k.box(1.69,.72,.98,2.16,.76,1.01,'timber'); door(k,'y',.95,1.925,.2,.38,.77); door(k,'y',.95,1.925,.3,.5,0)
    # walled landing with a round sentry box on its corner
    for q in ((1.05,.15,2.7,.28),(2.72,.3,2.85,.95)): k.box(*q[:2],0,*q[2:],.36,'wash'); k.box(q[0]-.02,q[1]-.02,.36,q[2]+.02,q[3]+.02,.42,'stone')
    lathe(k,2.74,.26,[(0,.2),(.4,.19),(.42,.23),(.5,.23),(.52,.19),(.95,.19)],'wash',18); lathe(k,2.74,.26,[(.93,.23),(.98,.23),(1.08,.17),(1.16,.06),(1.24,.03),(1.3,.005)],'stone',18)
    k.box(2.52,.2,.62,2.57,.27,.82,'dark'); k.box(2.7,.05,.62,2.77,.1,.82,'dark')
    # goods
    for x,y,z in ((.62,1.2,0),(.62,1.42,0),(.62,1.3,.17)): bale(k,x,y,z)
    barrel(k,.72,1.85); barrel(k,.72,2.08); k.box(.12,1.2,0,.34,1.46,.22,'plank'); barrel(k,.2,1.72); barrel(k,.22,1.96,.24); bale(k,.5,.5); bale(k,.52,.72); bale(k,.52,.6,.171); k.box(1.0,.5,0,1.28,.76,.24,'plank'); k.box(1.04,.54,.241,1.22,.7,.4,'plank'); barrel(k,1.5,.48); barrel(k,1.72,.48); barrel(k,1.62,.65)
    banner(k,'x',.4,2.57,1.3,1.68,.24); banner(k,'y',.94,2.5,.42,1.14,.26)
SHEETS['west_tower_house']=[("west_tower_house",tower_house,3,"Scottish lord's tower house: one tall plain L-shaped tower of weathered grey-brown rubble stone with dressed corners and very few small dark windows, small round corbelled corner turrets with conical dark slate caps high on the corners, crow-stepped stone gables, steep roofs of dark blue-grey slate, stone chimneys on the gables, small iron-bound oak door in the inner corner, low rubble yard wall with a flat coping and a small crow-stepped gate, low slate-roofed byre against the wall, stacked firewood, barrels; no battlements, no thatch, no clay tiles, no timber framing; the yard and its gate are open and transparent")]
SHEETS['west_feitoria']=[("west_feitoria",feitoria,3,"fortified trading house of Portuguese merchants, an exception to the country above: thick smooth whitewashed walls, slightly stained by rain, with clear alternating corner stones, stone cornice and stone window frames of pale grey granite, low hipped roof of faded red-brown curved clay tiles, ground floor arcade of white round arches under a tiled lean-to roof full of tied linen bales and barrels, white square lookout turret with an open top floor and a small tiled cap, wooden balcony over the side door, low white landing wall with a stone coping and a small round white sentry box with a stone dome on its corner, crates, barrels and bales stacked in front; no timber framing, no thatch, no battlements; the ground between the goods is open and transparent")]
# --- places of learning -----------------------------------------------------------------------------------------------------
COL.update(pale=(.60,.55,.45))
def lancet(k,ax,p,u,z,w,h,c='pale',bar=True):           # tall pointed window in a stone frame
    for e,o,q in ((.05,.03,c),(0,.045,'dark')):
        a=[(u-w/2-e,z-e),(u+w/2+e,z-e),(u+w/2+e,z+h*.72),(u+w*.3,z+h*.9+e*.5),(u,z+h+e*1.3),(u-w*.3,z+h*.9+e*.5),(u-w/2-e,z+h*.72)]; f=(lambda d,v:(d,v[0],v[1])) if ax=='x' else (lambda d,v:(v[0],d,v[1])); n=len(a)
        k.mesh([f(p-o,v) for v in a]+[f(p+.03,v) for v in a],[tuple(range(n)),tuple(range(n,2*n))]+[(i,(i+1)%n,n+(i+1)%n,n+i) for i in range(n)],q)
    if bar: k.box(*((p-.055,u-.012,z,p,u+.012,z+h*.9) if ax=='x' else (u-.012,p-.055,z,u+.012,p,z+h*.9)),c)
def university(k):                                      # college: library hall and lodgings round an arcaded court, star tower in the corner
    k.box(1.93,.18,0,2.87,2.87,.14,'stone'); k.box(1.97,.22,.14,2.84,2.84,1.3,'pale'); k.gable(1.97,.22,2.84,2.84,1.3,.72,'y','slate','pale',.07); crow(k,'y',1.97,2.84,.2,.32,1.3,.72,6,'pale')
    k.box(.2,2.13,0,1.97,2.87,.14,'stone'); k.box(.23,2.17,.14,1.97,2.84,.95,'pale'); k.gable(.23,2.17,2.1,2.84,.95,.55,'x','slate','pale',.07); crow(k,'x',2.17,2.84,.21,.33,.95,.55,5,'pale')
    lancet(k,'y',.2,2.405,.42,.5,1.0); k.box(2.1,.16,.34,2.71,.2,.4,'stone')
    for u in (.42,.85,1.28): lancet(k,'x',1.97,u,.74,.17,.5)
    for u in (.2,.63,1.07,1.5): k.box(1.87,u-.05,.66,1.97,u+.05,1.2,'stone')
    arcade(k,'y',1.55,.22,1.68,4,.56,'pale',.08,.09); lean(k,1.46,.16,1.98,1.74,.56,.72,'x','slate',.05)
    for u in (.45,.8,1.15): lancet(k,'y',2.17,u,.72,.13,.2,bar=False)
    arcade(k,'x',1.82,.24,1.34,3,.5,'pale',.08,.09); lean(k,.17,1.73,1.44,2.18,.5,.66,'y','slate',.05); lancet(k,'x',.23,2.5,.4,.26,.5); k.box(.8,2.4,1.25,.98,2.6,1.78,'stone')
    # star tower
    lathe(k,1.72,1.97,[(0,.44),(.14,.44),(.16,.4),(1.72,.38),(1.74,.44),(1.82,.47),(1.9,.47)],'pale',8,.5); breastwork(k,1.72,1.97,.47,1.9,'pale',.13,.08,n=8,w=.3); armillary(k,1.72,1.97,1.9,.3)
    a=math.radians(225); q=(1.72+.36*math.cos(a),1.97+.36*math.sin(a))
    for z in (1.0,1.42): k.mesh([(q[0]-.06,q[1]+.06,z),(q[0]+.06,q[1]-.06,z),(q[0]+.06,q[1]-.06,z+.24),(q[0]-.06,q[1]+.06,z+.24)],[(0,1,2,3)],'dark')
    # court: wall with a gate, desks, bench, sundial
    def w(x0,y0,x1,y1,h=.3): k.box(x0,y0,0,x1,y1,h,'stone'); e=.003*(x1-x0>y1-y0); k.box(x0-.02-e,y0-.02-e,h-e,x1+.02+e,y1+.02+e,h+.05+e,'pale')
    w(.12,.12,.22,1.95); w(.22,.12,.62,.22); w(1.14,.12,1.95,.22)
    for x in (.62,1.02): k.box(x,.08,0,x+.12,.26,.72,'pale')
    k.gable(.6,.08,1.16,.26,.72,.2,'x','slate','pale',.05,.04)
    for x,y in ((.62,1.25),(1.1,1.3),(.62,.75)): lectern(k,x,y)
    k.box(1.0,.62,.16,1.12,1.0,.2,'plank'); k.box(1.02,.64,0,1.1,.7,.16,'plank'); k.box(1.02,.92,0,1.1,.98,.16,'plank')
    banner(k,'y',.2,2.06,.3,.84,.16); banner(k,'y',.2,2.75,.3,.84,.16); banner(k,'x',.21,2.74,.25,.85,.17)
SHEETS['west_university']=[("west_university",university,3,"university college, a place of learning and not a church: long library hall of pale dressed limestone with tall pointed traceried windows, small buttresses and stepped gables, lower range of lodgings, both under steep dark blue-grey slate roofs, covered arcades along two sides of an open court, in the corner a stout eight-sided star tower with a flat battlemented top that carries a large armillary sphere of bronze rings; wooden reading desks with open books and a bench in the court, low wall with a small gabled gate; no crosses, no bells, no clay tiles, no timber framing; the court and arcades are open and transparent")]
# --- wonder -------------------------------------------------------------------------------------------------------------
def rose(k,ax,p,u,z,r,c='pale'):                        # round traceried window
    disc(k,((p-.05,u,z) if ax=='x' else (u,p-.05,z)),ax,r*1.16,.07,c,28); disc(k,((p-.06,u,z) if ax=='x' else (u,p-.06,z)),ax,r,.02,'dark',28)
    f=lambda a,q:(p-.07,u+q*math.cos(a),z+q*math.sin(a)) if ax=='x' else (u+q*math.cos(a),p-.07,z+q*math.sin(a))
    for i in range(8): beam(k,f(math.pi/4*i,r*.25),f(math.pi/4*i,r),.014,c)
    disc(k,((p-.085,u,z) if ax=='x' else (u,p-.085,z)),ax,r*.3,.02,c,14)
def needle(k,x,y,z,r,h,c='pale',n=4): lathe(k,x,y,[(z,r),(z+h*.35,r),(z+h*.37,r*1.3),(z+h*.42,r*1.3),(z+h,.01)],c,n,.5)   # pinnacle
def wonder(k):                                          # great cathedral: two front towers, flying buttresses, cross arm, tall spire over the crossing
    P='pale'; F=.16; k.box(.25,.75,0,4.85,4.25,F,'stone'); k.box(2.95,.3,0,4.1,4.7,F+.004,'stone')
    for i in range(3): k.box(.02+.08*i,1.2,0,.3,3.8,F*(i+1)/3.2,'stone')
    k.box(.9,1.25,F,4.75,3.75,1.15,P); lean(k,1.1,1.16,4.8,1.95,1.14,1.5,'y','slate',.07); k.box(.9,1.9,1.1,4.75,3.1,2.25,P); k.gable(.9,1.9,4.75,3.1,2.25,.95,'x','slate',P,.07,.07)
    k.box(3.05,.42,F,4.0,4.58,2.25,P); k.gable(3.05,.42,4.0,4.58,2.25,.8,'y','slate',P,.07,.07); rose(k,'y',.42,3.525,1.88,.3); lancet(k,'y',.42,3.525,.95,.4,.46); [lancet(k,'y',.42,u,.35,.2,.42) for u in (3.28,3.77)]
    for x in (3.05,4.0): k.box(x-.09,.3,0,x+.09,.5,1.7,P); needle(k,x,.4,1.7,.1,.85); 
    needle(k,3.525,.44,3.0,.06,.4)
    # bays of the nave with their flying buttresses
    for u in (1.3,1.85,2.4,2.9,4.5):
        if u!=2.9:
            k.box(u-.07,.8,0,u+.07,1.25,1.25,P); k.box(u-.07,.8,1.25,u+.07,1.0,1.5,P); needle(k,u,.9,1.5,.1,.6); k.slab([(u-.05,.98,1.5),(u+.05,.98,1.5),(u+.05,1.92,2.12),(u-.05,1.92,2.12)],.12,P)
    for u in (1.57,2.12,2.67,4.25): lancet(k,'y',1.25,u,.4,.26,.55); lancet(k,'y',1.9,u,1.58,.26,.52)
    for u in (1.15,1.75,2.35,2.95,4.15,4.6): needle(k,u,1.92,2.25,.035,.3)
    # west front
    for y in (1.0,3.05):
        k.box(.34,y,F,1.3,y+.95,2.55,P)
        for a in (.34,1.3):
            for b in (y,y+.95): k.box(a-.07,b-.07,0,a+.07,b+.07,2.7,P)
        for z in (1.15,1.95,2.55): k.box(.29,y-.05,z,1.35,y+1.0,z+.06,P)
        k.box(.42,y+.08,2.6,1.22,y+.87,3.25,P); lancet(k,'x',.34,y+.475,.45,.34,.55); lancet(k,'x',.34,y+.475,1.3,.22,.5); lancet(k,'y',y,.82,1.3,.22,.5); lancet(k,'y',y,.82,.45,.26,.5)
        for e in (-.17,.17): lancet(k,'x',.42,y+.475+e,2.7,.16,.42); lancet(k,'y',y+.08,.82+e,2.7,.16,.42)
        for a in (.42,1.22):
            for b in (y+.08,y+.87): needle(k,a,b,3.2,.07,.45)
        lathe(k,.82,y+.475,[(3.24,.5),(3.3,.48),(4.85,.02)],'slate',8,.5); lathe(k,.82,y+.475,[(4.82,.02),(4.87,.045),(4.95,.01)],'bronze',8)
    k.box(.4,1.95,F,1.0,3.05,2.35,P); k.gable(.4,1.95,1.2,3.05,2.35,.75,'x','slate',P,.03,.07); rose(k,'x',.4,2.5,1.72,.36); [k.box(.37,2.0+i*.135,1.16,.41,2.08+i*.135,1.3,'dark') for i in range(8)]
    for e,o,c in ((.34,.16,P),(.26,.18,'stone'),(.18,.2,P)): a=[(2.5-e,F),(2.5+e,F),(2.5+e,.62),(2.5+e*.6,.86),(2.5,1.0+e*.35),(2.5-e*.6,.86),(2.5-e,.62)]; n=7; k.mesh([(.4-o,*v) for v in a]+[(.42,*v) for v in a],[tuple(range(n)),tuple(range(n,2*n))]+[(i,(i+1)%n,n+(i+1)%n,n+i) for i in range(n)],c)
    lancet(k,'x',.2,2.5,F,.26,.62,'timber')
    # crossing spire
    lathe(k,3.525,2.5,[(2.5,.52),(3.3,.5),(3.32,.56),(3.38,.56)],P,8,.5)
    for i in range(8):
        t=math.pi/4*i; c,s=math.cos(t),math.sin(t); R=.49; k.mesh([(3.525+R*c-u*s,2.5+R*s+u*c,z) for u,z in ((-.09,2.86),(.09,2.86),(.09,3.1),(0,3.22),(-.09,3.1))],[(0,1,2,3,4)],'dark'); t+=math.pi/8; needle(k,3.525+.5*math.cos(t),2.5+.5*math.sin(t),3.3,.045,.4)
    lathe(k,3.525,2.5,[(3.36,.42),(5.35,.02)],'slate',8,.5); lathe(k,3.525,2.5,[(5.32,.02),(5.38,.05),(5.5,.01)],'bronze',8)
    # round chapel in the corner, banners
    lathe(k,4.45,.78,[(0,.44),(F,.44),(F+.02,.4),(.95,.39),(.97,.44),(1.02,.44)],P,8,.5); lathe(k,4.45,.78,[(1.0,.45),(1.06,.45),(1.75,.02)],'slate',8,.5)
    for y in (2.08,2.92): banner(k,'x',.4,y,.45,1.1,.15)
    for y in (1.475,3.525): banner(k,'x',.29,y,1.28+.62,2.5,.3)
    banner(k,'y',.95,.82,1.9,2.5,.3); banner(k,'y',.42,3.2,1.0+.0,1.5,.14); banner(k,'y',.42,3.85,1.0,1.5,.14)
SHEETS['west_wonder']=[("west_wonder",wonder,5,"the greatest building of the kingdom, a soaring cathedral of pale warm-grey limestone: two tall front towers with pointed bell openings and slim eight-sided slate spires, deep pointed main portal under a large round traceried window, long high nave with tall pointed windows, a row of flying buttresses with pinnacles along its side, lower aisle roof, a broad cross arm with its own round window, and over the crossing an eight-sided lantern with a very tall needle spire higher than all else, small round chapel; steep dark blue-grey slate roofs, bronze finials, finely carved clean masonry with crisp edges, a little weathering; no crosses, no clay tiles, no timber framing, no thatch")]
