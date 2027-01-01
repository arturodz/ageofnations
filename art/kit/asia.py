"""East Asian buildings around 1200, shared by the Japanese, Chinese and Mongol players."""
import kit
from kit import *
kit.COL.update(rtile=(.15,.16,.17),ridge=(.09,.095,.10),bark=(.20,.145,.09),plaster=(.60,.54,.43),dtimber=(.12,.075,.045),brick=(.27,.26,.25),jar=(.23,.12,.06),ochre=(.50,.34,.13),indigo=(.10,.14,.20),
  hay=(.55,.42,.16),rope=(.40,.32,.20),horse=(.19,.09,.045),mane=(.04,.025,.02),soot=(.07,.065,.06),iron=(.10,.10,.11),ore=(.22,.17,.14),sand=(.42,.34,.22),net=(.30,.28,.20),green=(.24,.30,.10),red=(.36,.09,.05),linen=(.46,.42,.34),ember=(.9,.22,.03))
# --- helpers -------------------------------------------------------------------------------------------------------
def rod(k,a,b,r,c,r2=None,n=8):           # round (n=4: square) bar between two points, r2 = radius at the far end
    a,b=V(a),V(b); d=(b-a).normalized(); u=(V((0,0,1)) if abs(d.z)<.9 else V((1,0,0))).cross(d).normalized(); w=d.cross(u); r2=r if r2 is None else r2
    P=[u*math.cos(math.tau*(i+.5)/n)+w*math.sin(math.tau*(i+.5)/n) for i in range(n)]
    k.mesh([tuple(a+p*r) for p in P]+[tuple(b+p*r2) for p in P],[tuple(range(n))[::-1],tuple(range(n,2*n))]+[(i,(i+1)%n,n+(i+1)%n,n+i) for i in range(n)],c)
def heap(k,x,y,r,h,c,z=0): rod(k,(x,y,z),(x,y,z+h*.55),r,c,r*.72,10); rod(k,(x,y,z+h*.55),(x,y,z+h),r*.72,c,r*.2,10)
def barrel(k,x,y,z=0,c='wood',r=.1,h=.25): rod(k,(x,y,z),(x,y,z+h),r,c,n=12); rod(k,(x,y,z+h),(x,y,z+h+.012),r*.8,'dark',n=12)
def jar(k,x,y,z=0,h=.24): rod(k,(x,y,z),(x,y,z+h*.6),h*.26,'jar',h*.42,10); rod(k,(x,y,z+h*.6),(x,y,z+h),h*.42,'jar',h*.2,10)
def basket(k,x,y,c,z=0,r=.12): rod(k,(x,y,z),(x,y,z+.15),r*.8,'rope',r,10); heap(k,x,y,r*.88,.09,c,z+.15)
def shell(k,R,c,th,n=6):                  # roof skin through rectangles (x0,y0,x1,y1,z,corner lift); a side that stays in place from one to the next is an open gable
    T=[]
    for x0,y0,x1,y1,z,l in R:
        q=[(x0,y0),(x1,y0),(x1,y1),(x0,y1)]
        for s in range(4):
            a,b=q[s],q[(s+1)%4]
            for i in range(n): t=i/n; T.append((a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t,z+l*abs(2*t-1)**3))
    N=4*n; m=len(T); vs=T+[(x,y,z-th) for x,y,z in T]; F=[(j,m+j,m+(j+1)%N,(j+1)%N) for j in range(N) if R[0][(1,2,3,0)[j//n]]!=R[1][(1,2,3,0)[j//n]]]
    for i in range(len(R)-1):
        a,b=R[i],R[i+1]; still=[a[1]==b[1],a[2]==b[2],a[3]==b[3],a[0]==b[0]]
        for s in range(4):
            if still[s]:
                for e in (s*n,((s+1)%4)*n): p,q=i*N+e,(i+1)*N+e; F.append((p,q,m+q,m+p))
                continue
            for j in range(s*n,s*n+n):
                p,q=i*N+j,i*N+(j+1)%N; F+=[(p,q,q+N,p+N),(m+p+N,m+q+N,m+q,m+p)]
    k.mesh(vs,F,c)
def curve(t): return .6*t+.4*t*t
def roof(k,x0,y0,x1,y1,z,h,c='rtile',o=.15,g=.45,lift=.07,th=.06,wall='plaster',ax=None,ridge='ridge'):
    # curved roof over walls whose top is z. g=1 hip, 0 plain gable, between: hip and gable
    ax=ax or ('x' if x1-x0>=y1-y0 else 'y'); X0,Y0,X1,Y1=x0-o,y0-o,x1+o,y1+o; m=min(X1-X0,Y1-Y0)/2 if g==1 else ((Y1-Y0) if ax=='x' else (X1-X0))/2
    ze=z+th-h*curve(o/m); S=[i/6 for i in range(7)]
    if 0<g<1: S=sorted(set(S+[g]))
    def rect(t):
        e,s=min(t,g)*m,t*m; l=lift*(1-t)**2; zz=ze+h*curve(t)
        return (X0+e,Y0+s,X1-e,Y1-s,zz,l) if ax=='x' else (X0+s,Y0+e,X1-s,Y1-e,zz,l)
    R=[rect(t) for t in S]; shell(k,R,c,th); G=[r for t,r in zip(S,R) if t>=g-1e-6]; d=.09
    if g<1:
        for e in (0,1):
            if ax=='x': p=(G[0][0]+d) if not e else (G[0][2]-d); vs=[(p,r[1],r[4]-th*.6) for r in G]+[(p,r[3],r[4]-th*.6) for r in G[-2::-1]]
            else: p=(G[0][1]+d) if not e else (G[0][3]-d); vs=[(r[0],p,r[4]-th*.6) for r in G]+[(r[2],p,r[4]-th*.6) for r in G[-2::-1]]
            k.mesh(vs,[tuple(range(len(vs)))],wall)
            if g>0:
                r=G[0]; q=(r[0]+.01,r[1]+.03,r[0]+d+.02,r[3]-.03) if ax=='x' and not e else (r[2]-d-.02,r[1]+.03,r[2]-.01,r[3]-.03) if ax=='x' else (r[0]+.03,r[1]+.01,r[2]-.03,r[1]+d+.02) if not e else (r[0]+.03,r[3]-d-.02,r[2]-.03,r[3]-.01)
                k.box(q[0],q[1],r[4]-.05,q[2],q[3],r[4]-.004,c)
    a=R[-1]; zt=a[4]
    if ridge:
        if ax=='x' and a[2]-a[0]>.1: k.box(a[0]-.01,a[1]-.04,zt-.05,a[2]+.01,a[1]+.04,zt+.06,ridge); [k.box(p-.04,a[1]-.048,zt-.04,p+.04,a[1]+.048,zt+.1,ridge) for p in (a[0]+.03,a[2]-.03)]
        elif ax=='y' and a[3]-a[1]>.1: k.box(a[0]-.04,a[1]-.01,zt-.05,a[0]+.04,a[3]+.01,zt+.06,ridge); [k.box(a[0]-.048,p-.04,zt-.04,a[0]+.048,p+.04,zt+.1,ridge) for p in (a[1]+.03,a[3]-.03)]
        else: rod(k,(a[0],a[1],zt-.06),(a[0],a[1],zt+.14),.06,ridge,.03)
    return zt
def skirt(k,O,I,z,h,c='rtile',lift=.07,th=.06):      # lower roof running round a building, outer rectangle to inner
    shell(k,[tuple(O[i]+(I[i]-O[i])*t for i in range(4))+(z+h*(.75*t+.25*t*t),lift*(1-t)**2) for t in (0,.33,.66,1)],c,th)
def framed(k,x0,y0,x1,y1,z0,z1,nx=3,ny=3,wall='plaster',r=.03,rails=(1,)):       # plaster between posts on the two visible faces
    k.box(x0,y0,z0,x1,y1,z1,wall)
    for i in range(nx+1): p=x0+r+(x1-x0-2*r)*i/nx; k.box(p-r,y0-.025,z0,p+r,y0+.02,z1-.01,'dtimber')
    for i in range(ny+1): p=y0+r+(y1-y0-2*r)*i/ny; k.box(x0-.025,p-r,z0,x0+.02,p+r,z1-.01,'dtimber')
    for f in rails: z=z0+(z1-z0)*f-.07; k.box(x0-.035,y0-.035,z,x1,y0+.02,z+.06,'dtimber'); k.box(x0-.035,y0+.02,z,x0+.02,y1,z+.06,'dtimber')
def opening(k,side,at,p,w,z,h,c='dark',d=.03):       # door or window: side l = low x face, r = low y face
    k.box(*((at-d,p-w/2,z,at+.01,p+w/2,z+h) if side=='l' else (p-w/2,at-d,z,p+w/2,at+.01,z+h)),c)
def door(k,side,at,p,w=.34,z=0,h=.55,c='wood'):
    opening(k,side,at,p,w,z,h,c); opening(k,side,at,p,w+.12,z+h,.06,'dtimber',.05)
    for e in (-1,1): opening(k,side,at,p+e*(w/2+.03),.055,z,h,'dtimber',.045)
def steps(k,side,at,p,w,h,n=2):
    for i in range(n): a=at-.1*(i+1); k.box(*((a,p-w/2,0,a+.1,p+w/2,h*(n-i)/(n+1)) if side=='l' else (p-w/2,a,0,p+w/2,a+.1,h*(n-i)/(n+1))),'stone')
def lowwall(k,x0,y0,x1,y1,h=.42):         # plastered yard wall with a small tile cap
    ax='x' if x1-x0>y1-y0 else 'y'; k.box(x0,y0,.12,x1,y1,h,'plaster'); k.box(x0-.02,y0-.02,0,x1+.02,y1+.02,.13,'stone'); k.gable(x0,y0,x1,y1,h,.07,ax,'rtile',None,.05,.035)
def fence(k,a,b,h=.26): d=.004 if a[0]==b[0] else 0; k.fence((a[0]-d,a[1]-d),(b[0]-d,b[1]-d),h+d)      # two fences meeting at a corner never share a face
def flag(k,x,y,h=1.5,side='l'):           # tall narrow standing banner
    rod(k,(x,y,0),(x,y,h),.022,'dtimber'); k.box(*((x-.012,y-.27,h-.8,x+.012,y-.02,h-.04) if side=='l' else (x+.02,y-.012,h-.8,x+.27,y+.012,h-.04)),'cloth')
def dummy(k,x,y): k.post(x,y,.16,'wood',.03); rod(k,(x,y,.14),(x,y,.46),.075,'straw'); rod(k,(x,y,.47),(x,y,.6),.05,'straw'); rod(k,(x-.02,y-.2,.4),(x-.02,y+.2,.4),.035,'straw')
def rack(k,x,y,n=5,w=.6,h=.72,ax='y'):
    P=lambda t,z,d=0:(x+d,y+t,z) if ax=='y' else (x+t,y+d,z)
    for t in (0,w): rod(k,P(t,0),P(t,.42),.028,'dtimber',n=4)
    for z in (.14,.38): rod(k,P(-.04,z),P(w+.04,z),.022,'dtimber',n=4)
    for i in range(n): t=w*(i+.7)/(n+.4); rod(k,P(t,0,-.05),P(t,h,.0),.014,'wood'); rod(k,P(t,h,.0),P(t,h+.13,.008),.026,'iron',.003,4)
def wheel(k,x,y,z,r,ax='x',c='wood',w=.05,spokes=6,n=16,t=.03):
    P=lambda a,q,d=0:(x+d,y+q*math.cos(a),z+q*math.sin(a)) if ax=='x' else (x+q*math.cos(a),y+d,z+q*math.sin(a))
    for i in range(n): rod(k,P(math.tau*i/n,r),P(math.tau*(i+1)/n,r),t,c,n=4)
    for i in range(spokes): a=math.tau*(i+.5)/spokes; rod(k,P(a,0),P(a,r),t*.7,c,n=4)
    rod(k,P(0,0,-w),P(0,0,w),t*2.2,'dtimber')
def logs(k,x0,y0,x1,n,r=.08,c='wood',ax='x'):         # pyramid of round logs
    for i in range(n):
        for j in range(n-i):
            p,z=y0+r+j*2*r+i*r,r+i*r*1.74; a,b=x0+.03*((i+j)%2),x1-.04*((i*2+j)%3)
            rod(k,(a,p,z) if ax=='x' else (p,a,z),(b,p,z) if ax=='x' else (p,b,z),r*.97,c,n=10)
def cart(k,x,y,load=None):                # two-wheeled handcart along x, shafts toward low x
    k.box(x,y,.2,x+.5,y+.34,.25,'plank'); k.box(x,y,.25,x+.5,y+.025,.36,'plank'); k.box(x,y+.315,.25,x+.5,y+.34,.36,'plank'); k.box(x+.475,y+.026,.25,x+.499,y+.314,.36,'plank')
    for q in (y-.04,y+.38): wheel(k,x+.28,q,.17,.15,'y',w=.03,n=12,t=.02)
    for q in (y+.03,y+.31): rod(k,(x,q,.23),(x-.32,q,.05),.018,'wood',n=4)
    if load: heap(k,x+.25,y+.17,.14,.22,load,.25)
def horse(k,x,y):                         # looks toward low x
    rod(k,(x+.12,y,.4),(x+.55,y,.41),.095,'horse',.1); rod(k,(x+.15,y,.44),(x-.01,y,.62),.07,'horse',.045); rod(k,(x,y,.63),(x-.17,y,.52),.045,'horse',.03); rod(k,(x+.18,y,.53),(x+.02,y,.69),.025,'mane',.02,4); rod(k,(x+.63,y,.44),(x+.69,y,.18),.03,'mane',.015)
    for a,b in ((.15,-.06),(.18,.06),(.52,-.06),(.56,.06)): rod(k,(x+a,y+b,.36),(x+a,y+b,0),.035,'horse',.022)
def palisade(k,a,b,h=.5,step=.09):
    a,b=V((*a,0)),V((*b,0)); n=round((b-a).length/step)
    for i in range(n+1): p=a+(b-a)*(i/n); z=h+.05*((i*7)%3-1); rod(k,(p.x,p.y,0),(p.x,p.y,z),.042,'wood',n=6); rod(k,(p.x,p.y,z),(p.x,p.y,z+.09),.042,'wood',.005,6)
def tub(k,x0,y0,x1,y1,c='dark',h=.18): k.box(x0,y0,0,x1,y1,h,'wood'); k.box(x0+.03,y0+.03,h,x1-.03,y1-.03,h+.008,c)
def shed(k,x0,y0,x1,y1,z,h,c='bark',nx=3,ny=1,**a):   # roof on posts
    for i in range(nx+1):
        for j in range(ny+1): k.post(x0+.05+(x1-x0-.1)*i/nx,y0+.05+(y1-y0-.1)*j/ny,z,'dtimber')
    for p in (y0+.05,y1-.05): k.box(x0,p-.035,z-.08,x1,p+.035,z,'dtimber')
    for p in (x0+.05,x1-.05): k.box(p-.03,y0+.09,z-.075,p+.03,y1-.09,z-.005,'dtimber')
    roof(k,x0,y0,x1,y1,z,h,c,**a)
# --- big buildings ----------------------------------------------------------------------------------------------------
def town_center(k):
    k.box(1.0,1.0,0,3.9,3.9,.2,'stone'); framed(k,1.15,1.15,3.8,3.8,.2,1.05,5,5)
    skirt(k,(.3,.3,3.95,3.95),(1.4,1.4,3.6,3.6),.84,.62,lift=.1)
    framed(k,1.42,1.42,3.58,3.58,1.3,1.95,4,3); [opening(k,'r',1.42,p,.3,1.6,.2) for p in (1.7,2.23,2.76,3.29)]; [opening(k,'l',1.42,p,.36,1.6,.2) for p in (1.78,2.5)]
    roof(k,1.42,1.42,3.58,3.58,1.95,1.35,o=.24,g=.42,lift=.12,ax='x')
    for t in (.4,1.0,1.55,2.5,3.1,3.8): k.post(t,.4,.86,'dtimber',.05)
    for t in (1.0,1.6,2.2,2.75): k.post(.4,t,.86,'dtimber',.05)
    k.box(.35,.355,.76,3.85,.445,.85,'dtimber'); k.box(.355,.45,.76,.445,2.8,.85,'dtimber')
    # entrance porch and stair on the right front
    door(k,'r',1.15,2.02,.5,.2,.6); k.post(1.68,.12,1.0,'dtimber',.05); k.post(2.36,.12,1.0,'dtimber',.05); k.box(1.6,.06,.9,2.44,.18,.99,'dtimber'); roof(k,1.65,.1,2.39,1.4,1.0,.42,o=.12,g=0,lift=.05,ax='y'); steps(k,'r',1.0,2.02,.6,.2)
    k.box(1.76,.11,.62,2.28,.13,.9,'cloth')
    # bell turret on the left front
    k.box(.1,2.82,0,1.08,3.8,.95,'stone'); framed(k,.16,2.88,1.02,3.74,.95,1.75,2,2); door(k,'l',.1,3.3,.36); k.box(.05,2.77,1.72,1.13,3.85,1.8,'dtimber')
    for x in (.15,1.03):
        for y in (2.87,3.75): k.post(x,y,2.52,'dtimber',.05,1.8)
    for z in (1.95,): k.box(.09,2.85,z,.12,3.77,z+.05,'dtimber'); k.box(.13,2.81,z,1.05,2.84,z+.05,'dtimber')
    rod(k,(.59,3.31,1.92),(.59,3.31,2.2),.17,'iron',.13,12); rod(k,(.59,3.31,2.2),(.59,3.31,2.52),.03,'dtimber'); roof(k,.12,2.84,1.06,3.78,2.52,.62,o=.2,g=1,lift=.12)
    k.box(.115,3.13,1.05,.135,3.47,1.68,'cloth')
    # goods in the arcades
    for x,y,c in ((.68,.72,'green'),(.7,1.25,'ochre'),(.68,1.75,'red'),(1.25,.7,'sand'),(2.75,.7,'red'),(3.3,.68,'green')): basket(k,x,y,c,r=.15)
    k.box(.55,2.05,0,.9,2.6,.28,'plank'); jar(k,.95,.75,0,.3); jar(k,3.02,.72,0,.34); k.box(3.45,.55,0,3.72,.85,.25,'plank'); 
def castle(k):
    # keep on a high sloping stone base, three storeys
    shell(k,[(1.45,1.45,3.75,3.75,0,0),(1.6,1.6,3.6,3.6,.75,0),(1.68,1.68,3.52,3.52,1.35,0)],'stone',.01); k.box(1.7,1.7,1.2,3.5,3.5,1.34,'stone')
    framed(k,1.78,1.78,3.42,3.42,1.34,2.0,4,4); skirt(k,(1.5,1.5,3.7,3.7),(2.0,2.0,3.2,3.2),1.88,.33,lift=.1)
    framed(k,2.0,2.0,3.2,3.2,2.1,2.7,3,3); skirt(k,(1.76,1.76,3.44,3.44),(2.2,2.2,3.0,3.0),2.6,.3,lift=.09)
    framed(k,2.2,2.2,3.0,3.0,2.8,3.25,2,2); roof(k,2.2,2.2,3.0,3.0,3.25,.55,o=.24,g=.5,lift=.1,ax='x')
    for at,z,P in ((1.78,1.6,(2.2,2.6,3.0)),(2.0,2.36,(2.3,2.6,2.9)),(2.2,2.98,(2.4,2.8))):
        for p in P: opening(k,'l',at,p,.14,z,.16); opening(k,'r',at,p,.14,z,.16)
    # curtain walls: stone foot, plastered parapet under a tile cap
    def wall(x0,y0,x1,y1): ax='x' if x1-x0>y1-y0 else 'y'; k.box(x0,y0,0,x1,y1,.72,'stone'); k.box(x0+.04,y0+.04,.72,x1-.04,y1-.04,1.0,'plaster'); k.gable(x0+.04,y0+.04,x1-.04,y1-.04,1.0,.12,ax,'rtile',None,.08,.05)
    wall(.9,.25,3.1,.6); wall(.25,.9,.6,1.25); wall(.25,2.45,.6,3.1); wall(3.4,.9,3.75,3.1); wall(.9,3.4,3.1,3.75)
    for p in (1.25,1.65,2.05,2.45,2.85): opening(k,'r',.29,p,.06,.78,.14)
    for x,y in ((.1,.1),(3.0,.1),(.1,3.0),(3.0,3.0)):
        shell(k,[(x-.0,y-.0,x+.9,y+.9,0,0),(x+.07,y+.07,x+.83,y+.83,.95,0)],'stone',.01); k.box(x+.08,y+.08,.8,x+.82,y+.82,.94,'stone')
        framed(k,x+.1,y+.1,x+.8,y+.8,.94,1.5,2,2); [opening(k,s,q+.1,p+.45+e,.1,1.14,.17) for s,q,p in (('l',x,y),('r',y,x)) for e in (-.17,.17)]
        roof(k,x+.1,y+.1,x+.8,y+.8,1.5,.5,o=.2,g=.5,lift=.1,ax='x' if (x+y)<4 and x>1 else 'y')
    # gatehouse on the sunlit side
    k.box(.05,1.2,0,.95,1.52,.8,'stone'); k.box(.05,2.18,0,.95,2.5,.8,'stone'); k.box(.04,1.19,.8,.96,2.51,.94,'dtimber'); k.box(.3,1.52,0,.36,2.18,.8,'wood'); k.box(.27,1.83,0,.31,1.87,.8,'dtimber')
    framed(k,.1,1.25,.9,2.45,.94,1.55,2,4); [opening(k,'l',.1,p,.16,1.2,.2) for p in (1.45,2.25)]; roof(k,.1,1.25,.9,2.45,1.55,.6,o=.2,g=.45,lift=.12,ax='y')
    k.box(.05,1.68,.98,.07,2.02,1.5,'cloth'); k.box(1.8,.225,.2,2.1,.24,.7,'cloth')
def town_center0(k):
    # one big thatched hall of planks and mud plaster, open sheds, lookout on poles
    k.box(1.3,1.7,0,3.8,3.75,.12,'stone'); framed(k,1.4,1.8,3.72,3.68,.12,.85,5,4,'sand'); roof(k,1.4,1.8,3.72,3.68,.85,1.35,'thatch',o=.26,g=.62,lift=0,th=.15,wall='dtimber',ridge='bark')
    door(k,'r',1.8,2.5,.46,.12,.55); steps(k,'r',1.7,2.5,.6,.12,1); [opening(k,'r',1.8,p,.3,.45,.18) for p in (1.75,3.3)]; [opening(k,'l',1.4,p,.3,.45,.18) for p in (2.3,3.0)]
    flag(k,2.1,1.0,1.5,'r')
    # open shed right, open shed left
    shed(k,2.5,.25,3.8,1.15,.72,.36,'bark',3,1,g=0,lift=0,wall='dtimber',ridge='wood'); logs(k,3.05,.45,3.65,3,.07); k.box(2.62,.45,0,2.9,.85,.26,'plank'); jar(k,2.75,.95,0,.26)
    shed(k,.2,1.2,1.0,2.6,.7,.34,'bark',1,3,g=0,lift=0,wall='dtimber',ridge='wood',ax='y'); basket(k,.45,1.5,'ochre',r=.14); basket(k,.75,1.55,'green',r=.13); basket(k,.5,1.95,'sand',r=.14); k.box(.4,2.2,0,.8,2.5,.24,'plank')
    # lookout
    for x in (.2,.9):
        for y in (2.95,3.65): rod(k,(x-.04 if x<.5 else x+.04,y-.04 if y<3.3 else y+.04,0),(x,y,2.35),.04,'dtimber',n=6)
    rod(k,(.17,2.92,.1),(.2,3.65,1.0),.025,'wood',n=4); rod(k,(.17,3.68,.1),(.2,2.95,1.0),.025,'wood',n=4); rod(k,(.2,2.92,.1),(.9,2.95,1.0),.025,'wood',n=4); rod(k,(.9,2.92,.1),(.2,2.95,1.0),.025,'wood',n=4)
    k.box(.08,2.83,1.62,1.02,3.77,1.7,'plank')
    for z in (1.82,1.94): k.box(.14,2.9,z,.17,3.7,z+.04,'wood'); k.box(.17,2.89,z,.93,2.92,z+.04,'wood')
    roof(k,.2,2.95,.9,3.65,2.35,.5,'thatch',o=.2,g=1,lift=0,th=.1,ridge='bark'); k.box(.3,2.80,1.1,.7,2.82,1.72,'cloth')
    for i in range(9): z=.1+i*.17; rod(k,(.02+.012*i,3.2,z),(.02+.012*i,3.4,z),.012,'wood',n=4)
    for y in (3.2,3.4): rod(k,(.01,y,0),(.13,y,1.7),.016,'wood',n=4)
    cart(k,1.35,.6,'hay'); fence(k,(.15,.15),(1.0,.15)); fence(k,(.15,.15),(.15,1.0)); fence(k,(1.6,.15),(2.3,.15)); heap(k,.6,.6,.2,.3,'hay')
# --- military -----------------------------------------------------------------------------------------------------------
def barracks(k):
    k.box(.12,1.85,0,2.88,2.88,.14,'stone'); framed(k,.24,2.15,2.8,2.8,.14,.7,6,2); skirt(k,(.08,1.72,2.92,2.96),(.4,2.12,2.6,2.8),.7,.3)
    for t in (.2,.72,1.24,1.76,2.2): k.post(t,1.9,.72,'dtimber',.045,.14)
    for t in (.46,1.5): door(k,'r',2.15,t,.32,.14,.5)
    opening(k,'r',2.15,.98,.3,.4,.2); framed(k,.42,2.13,2.58,2.78,.92,1.42,5,2); [opening(k,'r',2.13,p,.24,1.1,.18) for p in (.63,1.06,1.5,1.93)]; opening(k,'l',.42,2.45,.24,1.1,.18)
    roof(k,.42,2.13,2.58,2.78,1.42,.62,o=.2,g=.42,lift=.1,ax='x')
    k.box(2.12,.12,0,2.88,1.75,.12,'stone'); framed(k,2.4,.2,2.82,1.72,.12,.78,1,4); [k.post(2.2,t,.7,'dtimber',.045,.12) for t in (.2,.7,1.2,1.66)]; roof(k,2.14,.2,2.82,1.75,.78,.5,o=.14,g=.4,lift=.08,ax='y')
    for t in (.45,1.45): rod(k,(2.36,t,.45),(2.4,t,.45),.14,'red',n=12)
    door(k,'l',2.4,.95,.32,.12,.5)
    lowwall(k,.12,.12,.22,1.6); lowwall(k,.3,.12,.95,.22); lowwall(k,1.55,.12,2.05,.22); k.post(1.0,.17,.75,'dtimber',.045); k.post(1.5,.17,.75,'dtimber',.045); k.box(.86,.12,.72,1.64,.22,.8,'dtimber')
    dummy(k,.75,1.2); dummy(k,.8,.65); rack(k,1.7,.6,5,.7); rod(k,(1.15,1.5,.42),(1.4,1.5,.42),.2,'red',n=14); rod(k,(1.14,1.5,.42),(1.41,1.5,.42),.17,'plaster',n=14); [k.post(1.27,q,.5,'dtimber',.03) for q in (1.27,1.73)]
    flag(k,.45,1.62,1.5,'r')
def barracks0(k):
    framed(k,1.75,.3,2.8,2.8,0,.72,2,5,'plank'); roof(k,1.75,.3,2.8,2.8,.72,.85,'bark',o=.16,g=0,lift=0,th=.09,wall='plank',ax='y',ridge='wood'); door(k,'l',1.75,1.1,.4); [opening(k,'l',1.75,p,.28,.36,.16) for p in (.6,1.65)]
    k.slab([(.95,1.95,.6),(1.78,1.95,.78),(1.78,2.85,.78),(.95,2.85,.6)],.06,'bark'); [k.post(1.02,t,.56,'wood') for t in (2.0,2.4,2.8)]; barrel(k,1.2,2.2); k.box(1.35,2.35,0,1.65,2.75,.24,'plank')
    palisade(k,(.15,.15),(.15,2.8)); palisade(k,(.24,.15),(.75,.15)); palisade(k,(1.35,.15),(2.2,.15)); dummy(k,.7,1.55); dummy(k,.7,.85); rack(k,1.3,.55,5,.65); [k.post(p,.15,.85,'dtimber',.045) for p in (.8,1.3)]; k.box(.72,.11,.76,1.38,.19,.84,'dtimber'); k.box(.88,.12,.42,1.22,.14,.76,'cloth')
def archery_range(k):
    k.box(.12,1.95,0,2.88,2.88,.12,'stone'); framed(k,.2,2.3,2.8,2.82,.12,.8,6,1); [k.post(t,2.02,.74,'dtimber',.045,.12) for t in (.2,.72,1.24,1.76,2.28,2.8)]; roof(k,.2,2.05,2.8,2.82,.8,.62,o=.15,g=.42,lift=.09,ax='x'); door(k,'r',2.3,1.5,.4,.12,.5); [opening(k,'r',2.3,p,.3,.4,.2) for p in (.46,.98,2.02)]
    # sand butt under a roof, targets in front of it
    k.mesh([(2.25,.2,0),(2.8,.2,0),(2.8,1.75,0),(2.25,1.75,0),(2.6,.2,.62),(2.8,.2,.62),(2.8,1.75,.62),(2.6,1.75,.62)],[(3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)],'sand')
    for t in (.15,.97,1.8): k.post(2.86,t,.95,'dtimber')
    k.slab([(2.3,.08,.86),(2.95,.08,1.04),(2.95,1.88,1.04),(2.3,1.88,.86)],.06,'bark'); [k.post(2.38,t,.84,'dtimber',.035) for t in (.15,1.8)]
    for y in (.45,1.0,1.55):
        x=1.75; rod(k,(x,y,.42),(x+.1,y,.45),.26,'straw',n=18); rod(k,(x-.012,y,.418),(x+.05,y,.43),.19,'white',n=18); rod(k,(x-.022,y,.416),(x+.05,y,.43),.12,'soot',n=16); rod(k,(x-.032,y,.414),(x+.05,y,.43),.055,'white',n=12)
        for e in (-.18,.18): rod(k,(x+.03,y+e,0),(x+.08,y+e*.6,.6),.02,'wood',n=4)
        rod(k,(x+.35,y,0),(x+.08,y,.6),.02,'wood',n=4)
    fence(k,(.12,.12),(.12,1.85)); fence(k,(.12,.12),(1.5,.12)); rack(k,.45,1.2,4,.5,.62); basket(k,.5,.75,'wood'); k.box(.7,.35,.12,1.15,.5,.17,'plank'); k.box(.74,.38,0,.79,.47,.12,'plank'); k.box(1.06,.38,0,1.11,.47,.12,'plank'); flag(k,.2,1.75,1.5,'l')
def stable(k):
    # long open stalls on the right, closed hay barn at the back
    k.box(2.72,.2,0,2.84,2.0,.85,'plank'); [k.post(1.78,t,.86,'dtimber',.05) for t in (.22,.82,1.42,2.0)]; [k.box(1.85,t-.02,0,2.72,t+.02,.42,'plank') for t in (.82,1.42)]; k.box(1.8,.18,0,2.72,.22,.42,'plank'); k.box(1.74,.17,.77,1.82,2.05,.86,'dtimber')
    roof(k,1.78,.2,2.84,2.1,.86,.62,'rtile',o=.14,g=.4,lift=.08,ax='y'); [tub(k,2.45,t-.2,2.7,t+.2,'hay',.24) for t in (.52,1.12,1.7)]
    framed(k,.2,2.05,2.8,2.82,0,1.05,5,2); roof(k,.2,2.05,2.8,2.82,1.05,.72,o=.16,g=.42,lift=.1,ax='x'); opening(k,'r',2.05,.95,.62,0,.72); opening(k,'r',2.05,.95,.78,.72,.06,'dtimber',.05); opening(k,'l',.2,2.45,.3,.55,.22); heap(k,.98,1.75,.27,.42,'hay')
    horse(k,.75,1.05); tub(k,.35,.4,.55,1.0,'indigo'); fence(k,(.12,.12),(.12,1.95),.34); fence(k,(.12,.12),(.9,.12),.34); fence(k,(1.45,.12),(1.75,.12),.34); heap(k,1.3,.45,.2,.3,'hay'); flag(k,.2,1.85,1.6,'l')
def siege_workshop(k):
    shed(k,.25,1.75,2.8,2.8,1.1,.72,'bark',4,1,g=.4,lift=.04,th=.09,wall='plank',ridge='wood'); k.box(.3,2.74,0,2.78,2.8,1.05,'plank'); k.box(1.0,2.2,.3,1.9,2.55,.36,'plank'); [k.post(x,y,.3,'wood',.03) for x in (1.05,1.85) for y in (2.25,2.5)]; wheel(k,.55,2.62,.33,.3,'y'); k.box(2.2,2.2,0,2.6,2.6,.3,'plank')
    # traction catapult half built in the yard: base frame, two A-frames, axle and long arm
    for y in (.55,1.35): rod(k,(.55,y,.14),(1.85,y,.14),.05,'wood',n=4); rod(k,(.7,y,.14),(1.2,y,1.0),.04,'wood',n=4); rod(k,(1.7,y,.14),(1.2,y,1.0),.04,'wood',n=4); rod(k,(.95,y,.55),(1.45,y,.55),.03,'wood',n=4)
    for x in (.62,1.78): rod(k,(x,.45,.17),(x,1.45,.17),.05,'dtimber',n=4)
    rod(k,(1.2,.42,1.0),(1.2,1.48,1.0),.045,'dtimber'); rod(k,(.55,.95,.72),(2.1,.95,1.55),.05,'wood',.03); [rod(k,(.6+.05*i,.95,.74),(.45+.09*i,.8+.1*i,.3),.01,'rope',n=4) for i in range(4)]
    wheel(k,2.35,.35,.32,.3,'y',spokes=8); wheel(k,2.5,.62,.32,.3,'y',spokes=8)
    for i in range(3): rod(k,(2.05+.02*i,1.0+.13*i,.07),(2.85,1.0+.13*i,.07),.06,'wood',n=4)
    [rod(k,(2.1+.02*i,1.07+.13*i,.19),(2.8,1.07+.13*i,.19),.06,'wood',n=4) for i in range(2)]; barrel(k,.35,1.05); k.box(.2,.3,0,.45,.6,.2,'plank'); flag(k,.15,1.5,1.5,'l')
def blacksmith(k):
    k.box(1.0,1.15,0,2.88,2.88,.12,'stone'); framed(k,1.35,1.5,2.8,2.8,.12,1.12,3,3); roof(k,1.35,1.5,2.8,2.8,1.12,.8,o=.18,g=.42,lift=.1,ax='y')
    # porch along the sunlit side with forge, big chimney at its left end
    k.slab([(.25,.35,.98),(1.4,.35,1.25),(1.4,2.75,1.25),(.25,2.75,.98)],.06,'rtile'); [k.post(.35,t,.95,'dtimber',.05) for t in (.45,1.2,1.95,2.65)]; [k.post(1.3,t,1.16,'dtimber',.05) for t in (.45,1.2)]; k.box(.31,.4,.86,.39,2.7,.955,'dtimber')
    k.box(.5,1.9,0,1.2,2.6,.4,'brick'); k.box(.56,2.0,.4,.99,2.5,.44,'soot'); heap(k,.75,2.2,.15,.06,'ember',.44); k.box(1.0,2.1,.38,1.38,2.6,1.9,'brick'); k.box(.96,2.06,1.9,1.42,2.64,2.0,'brick'); k.box(1.06,2.16,2.0,1.32,2.54,2.1,'soot')
    rod(k,(.55,1.58,0),(.55,1.58,.22),.13,'wood',n=10); k.box(.48,1.42,.27,.62,1.72,.36,'iron'); k.box(.5,1.51,.22,.6,1.65,.27,'iron'); rod(k,(.55,1.42,.33),(.55,1.28,.34),.045,'iron',.01); barrel(k,.6,.72,r=.13,h=.28); rack(k,1.2,.55,4,.5,.6)
    door(k,'r',1.5,2.0,.38,.12,.55); opening(k,'r',1.5,2.55,.26,.45,.2); steps(k,'r',1.15,2.0,.5,.12,1); k.box(1.85,.45,0,2.45,.75,.24,'plank'); heap(k,2.6,.8,.24,.26,'soot'); fence(k,(1.7,.15),(2.85,.15)); flag(k,1.55,.45,1.5,'r')
    logs(k,.0+2.2,.98,2.75,1,.05)
def market(k):
    # tiled shop at the back, four cloth-roofed stalls in front
    k.box(1.5,1.95,0,2.88,2.88,.12,'stone'); framed(k,1.6,2.05,2.8,2.8,.12,.82,3,2); opening(k,'r',2.05,1.95,.6,.3,.4); opening(k,'r',2.05,1.95,.7,.24,.06,'wood',.12); door(k,'r',2.05,2.55,.28,.12,.52); roof(k,1.6,2.05,2.8,2.8,.82,.68,o=.17,g=.42,lift=.1,ax='x')
    def stall(x,y,w,d,c,ax,goods):
        for a in (x+.04,x+w-.04):
            for b in (y+.04,y+d-.04): k.post(a,b,.66 if (a if ax=='l' else b)<(x+w/2 if ax=='l' else y+d/2) else .86,'wood',.028)
        z0,z1=.72,.92; k.slab([(x-.1,y-.06,z0-.02),(x+w,y-.06,z1),(x+w,y+d+.06,z1),(x-.1,y+d+.06,z0-.02)] if ax=='l' else [(x-.06,y-.1,z0-.02),(x+w+.06,y-.1,z0-.02),(x+w+.06,y+d,z1),(x-.06,y+d,z1)],.03,c)
        k.box(x+.08,y+.08,.24,x+w-.08,y+d-.08,.29,'plank'); [k.post(a,b,.24,'wood',.025) for a in (x+.12,x+w-.12) for b in (y+.12,y+d-.12)]; n=len(goods)
        for i,g in enumerate(goods):
            t=(i+.5)/n; p=(x+w*.42,y+.08+(d-.16)*t) if ax=='l' else (x+.08+(w-.16)*t,y+d*.42)
            jar(k,*p,.29,.2) if g=='jar' else heap(k,*p,.1,.13,g,.29)
    stall(.25,1.75,.7,1.0,'cloth','l',('green','red','ochre')); stall(.25,.45,.7,.95,'ochre','l',('jar','jar','red')); stall(1.3,.25,1.0,.65,'indigo','r',('green','sand','ochre')); stall(1.45,1.15,.95,.6,'linen','r',('red','jar','green'))
    basket(k,2.6,.5,'green',r=.14); basket(k,2.65,.95,'red',r=.14); jar(k,2.6,1.45,0,.36); jar(k,2.8,1.3,0,.28); k.box(1.05,2.3,0,1.35,2.65,.26,'plank'); barrel(k,1.2,2.05)
def monastery(k):
    # three-tier pagoda, prayer hall, walled garden court with a small roofed gate
    k.box(.1,1.8,0,1.2,2.9,.2,'stone'); z=.2; a=.32
    for i,(r,w) in enumerate(((.36,.58),(.29,.42),(.22,.36))):
        framed(k,.65-r,2.35-r,.65+r,2.35+r,z,z+w,3 if i<1 else 2,3 if i<1 else 2); opening(k,'l',.65-r,2.35,.17,z+.08 if i else z,.3 if not i else .16,'wood' if not i else 'dark'); opening(k,'r',2.35-r,.65,.17,z+.08 if i else z,.3 if not i else .16,'wood' if not i else 'dark')
        if i<2: q=r+.23; p=r-.07; skirt(k,(.65-q,2.35-q,.65+q,2.35+q),(.65-p,2.35-p,.65+p,2.35+p),z+w-.05,.24,lift=.1,th=.05); z+=w+.12
        else: zt=roof(k,.65-r,2.35-r,.65+r,2.35+r,z+w,.42,o=.22,g=1,lift=.1,th=.05); rod(k,(.65,2.35,zt),(.65,2.35,zt+.42),.03,'iron',.01); [rod(k,(.65,2.35,zt+e),(.65,2.35,zt+e+.03),.065,'iron') for e in (.16,.24,.32)]
    k.box(1.4,1.55,0,2.9,2.9,.2,'stone'); framed(k,1.6,1.8,2.8,2.8,.2,.85,4,3); [k.post(t,1.62,.78,'dtimber',.045,.2) for t in (1.5,1.95,2.4,2.82)]; roof(k,1.5,1.65,2.82,2.82,.85,.9,o=.17,g=.42,lift=.12,ax='x'); door(k,'r',1.8,2.17,.42,.2,.5); steps(k,'r',1.55,2.17,.6,.2)
    lowwall(k,.12,.3,.22,1.75); lowwall(k,.12,.12,1.2,.22); lowwall(k,1.9,.12,2.8,.22); lowwall(k,2.78,.3,2.88,1.5)
    [k.post(p,.17,.72,'dtimber',.05) for p in (1.3,1.8)]; roof(k,1.28,.1,1.82,.24,.72,.24,o=.12,g=0,lift=.05,ax='x'); flag(k,2.05,1.25,1.5,'r')
    k.box(.92,1.0,0,1.08,1.16,.1,'stone'); k.post(1.0,1.08,.3,'stone',.035,.1); k.box(.91,.99,.3,1.09,1.17,.45,'stone'); roof(k,.93,1.01,1.07,1.15,.45,.13,'stone',o=.07,g=1,lift=.02,th=.03,ridge=None)
    rod(k,(.55,.75,0),(.62,.7,.42),.045,'wood',.03); rod(k,(.62,.7,.42),(.5,.78,.62),.03,'wood',.02); [(rod(k,(x,y,z),(x,y,z+.09),r,'leaf',r*.6,9)) for x,y,z,r in ((.7,.62,.42,.2),(.48,.82,.55,.22),(.62,.72,.72,.16))]; [heap(k,x,y,r,r*1.1,'leaf') for x,y,r in ((2.45,.5,.17),(2.5,.95,.13))]; heap(k,2.2,.55,.12,.13,'stone')
# --- dwellings ------------------------------------------------------------------------------------------------------------
def hut0(k):                              # low hipped straw hut, ridge up-right
    k.box(.5,.85,0,1.85,1.85,.08,'stone'); framed(k,.55,.9,1.8,1.8,.08,.52,3,2,'sand'); roof(k,.55,.9,1.8,1.8,.52,.82,'thatch',o=.2,g=.7,lift=0,th=.12,wall='dark',ax='x',ridge='bark'); door(k,'r',.9,1.02,.32,.06,.42,'dark'); opening(k,'l',.55,1.35,.24,.24,.14)
    fence(k,(.12,.12),(.95,.12)); fence(k,(.12,.12),(.12,1.6)); logs(k,1.35,.3,1.85,3,.055); jar(k,.35,.55,0,.26); basket(k,.65,.45,'ochre'); k.box(.96,.35,0,1.2,.5,.1,'wood'); flag(k,.2,1.88,1.0)
def hut1(k):                              # board hut with stone-weighted bark roof, ridge up-left, side porch
    framed(k,.95,.55,1.85,1.85,0,.62,2,3,'plank'); roof(k,.95,.55,1.85,1.85,.62,.42,'bark',o=.14,g=0,lift=0,th=.06,wall='plank',ax='y',ridge='wood'); door(k,'r',.55,1.28,.32,0,.5); opening(k,'r',.55,1.65,.18,.3,.14)
    for y in (.65,1.1,1.55): rod(k,(.98,y-.0,.79),(1.02,y+.1,.8),.05,'stone',n=6)
    for x in (.94,1.18): rod(k,(x,.45,.71 if x<1 else .89),(x,1.95,.71 if x<1 else .89),.02,'wood',n=4)
    k.slab([(.3,.95,.44),(.98,.95,.6),(.98,1.8,.6),(.3,1.8,.44)],.05,'thatch'); [k.post(.36,t,.41,'wood',.035) for t in (1.0,1.75)]; barrel(k,.55,1.25); k.box(.6,1.45,0,.85,1.7,.22,'plank')
    [k.post(x,.25,.5,'wood',.025) for x in (.3,.9)]; [rod(k,(.24,.25,z),(.96,.25,z),.015,'wood',n=4) for z in (.3,.47)]; [k.box(.36+.13*i,.235,.24,.43+.13*i,.262,.46,'hay') for i in range(4)]; heap(k,1.6,.25,.16,.2,'wood'); basket(k,.45,.65,'green'); k.box(.285,1.12,.1,.305,1.44,.4,'cloth')
def house0(k):                            # tiled, raised veranda along the front, ridge up-right
    k.box(.2,.72,0,1.9,1.9,.12,'stone'); framed(k,.32,1.02,1.82,1.82,.12,.8,4,2); k.box(.26,.76,.12,1.84,1.02,.18,'plank'); [k.post(t,.8,.74,'dtimber',.035,.18) for t in (.32,.82,1.32,1.8)]; roof(k,.32,.84,1.82,1.82,.8,.75,o=.16,g=.42,lift=.09,ax='x')
    door(k,'r',1.02,1.07,.34,.18,.48); opening(k,'r',1.02,1.55,.24,.36,.22); opening(k,'r',1.02,.55,.24,.36,.22); opening(k,'l',.32,1.42,.3,.38,.2); k.box(.88,.785,.42,1.26,.8,.7,'cloth'); steps(k,'r',.72,1.07,.4,.12,1)
    fence(k,(.12,.12),(.8,.12)); fence(k,(1.3,.12),(1.88,.12)); fence(k,(.12,.12),(.12,.68)); [jar(k,x,.4,0,.26) for x in (1.5,1.74)]; heap(k,.42,.42,.17,.24,'leaf')
def house1(k):                            # L-shape, gable end to the front, walled yard with a small gate
    k.box(1.0,.12,0,1.9,1.9,.12,'stone'); k.box(.2,1.2,0,1.0,1.9,.1,'stone'); framed(k,.28,1.28,1.2,1.84,.1,.68,3,2); roof(k,.28,1.28,1.5,1.84,.68,.48,o=.13,g=.4,lift=.06,ax='x')
    framed(k,1.08,.2,1.82,1.82,.12,.98,2,4); roof(k,1.08,.2,1.82,1.82,.98,.62,o=.15,g=0,lift=.06,ax='y'); k.box(1.02,.14,.68,1.86,.2,.74,'dtimber'); door(k,'l',1.08,.78,.32,.12,.5); [opening(k,'r',.2,p,.22,.4,.22) for p in (1.28,1.62)]; opening(k,'r',1.28,.62,.3,.32,.2); steps(k,'l',1.0,.78,.4,.12,1); k.box(1.03,.65,.4,1.045,.91,.62,'cloth')
    lowwall(k,.12,.12,.2,.38,.36); lowwall(k,.12,.9,.2,1.15,.36); lowwall(k,.27,.12,.94,.2,.36); [k.post(.16,p,.6,'dtimber',.035) for p in (.45,.84)]; roof(k,.11,.42,.21,.87,.6,.17,o=.1,g=0,lift=.03,th=.04,ax='y'); barrel(k,.45,1.02); jar(k,.65,.4,0,.24)
# --- economy ----------------------------------------------------------------------------------------------------------------
def mill(k):                              # water wheel on the sunlit side with a wooden flume above
    k.box(.85,.55,0,1.88,1.88,.3,'stone'); framed(k,.92,.62,1.82,1.82,.3,.95,2,3); roof(k,.92,.62,1.82,1.82,.95,.7,'rtile',o=.15,g=.42,lift=.09,ax='y'); door(k,'r',.62,1.45,.32,.3,.48); steps(k,'r',.55,1.45,.4,.3,3)
    x,y,z,r=.5,1.2,.68,.62
    for q in (x-.12,x+.12): wheel(k,q,y,z,r,'x','wood',.02,8,20,.035)
    for i in range(16): a=math.tau*i/16; c,s=math.cos(a),math.sin(a); k.mesh([(x+e,y+c*q+s*f,z+s*q-c*f) for q in (r-.09,r+.05) for f in (-.012,.012) for e in (-.13,.13)],[(0,1,3,2),(4,6,7,5),(0,4,5,1),(2,3,7,6),(0,2,6,4),(1,5,7,3)],'plank')
    rod(k,(.2,y,z),(.95,y,z),.055,'dtimber'); [rod(k,(.24,y+e,0),(.24,y,z),.04,'dtimber',n=4) for e in (-.22,.22)]
    k.box(.38,1.3,1.36,.62,1.95,1.4,'plank'); k.box(.35,1.3,1.4,.38,1.95,1.48,'plank'); k.box(.62,1.3,1.4,.65,1.95,1.48,'plank'); k.box(.38,1.3,1.4,.62,1.95,1.41,'timber'); [k.post(p,1.9,1.36,'dtimber',.035) for p in (.4,.6)]
    [heap(k,p,q,.1,.24,'rope') for p,q in ((1.78,.4),(1.82,.2),(1.0,.22))]; rod(k,(1.06,.4,.17),(1.06,.5,.2),.17,'stone',n=16); rod(k,(1.06,.39,.17),(1.06,.51,.2),.035,'dark'); k.box(.98,.58,.46,1.2,.595,.82,'cloth')
def lumber_camp(k):
    shed(k,.85,1.1,1.85,1.85,.75,.5,'bark',2,1,g=0,lift=0,th=.07,wall='plank',ridge='wood',ax='x'); k.box(.9,1.79,0,1.82,1.85,.7,'plank'); logs(k,1.0,1.25,1.72,3,.075)
    logs(k,.95,.15,1.85,4,.085); [k.post(p,q,.35,'dtimber',.03) for p in (1.1,1.7) for q in (.1,.88)]
    # trestle with a log being sawn
    for q in (1.05,1.6): [rod(k,(.42+e,q,0),(.42-e*.6,q,.42),.025,'wood',n=4) for e in (-.18,.18)]
    rod(k,(.42,.9,.42),(.42,1.85,.42),.075,'wood',n=10); k.box(.2,1.31,.44,.66,1.325,.56,'iron'); [k.post(p,1.318,.66,'wood',.02,.42) for p in (.2,.66)]; rod(k,(.2,1.318,.64),(.66,1.318,.64),.014,'wood',n=4)
    rod(k,(.45,.45,0),(.45,.45,.2),.13,'wood',n=12); rod(k,(.45,.45,.24),(.2,.45,.5),.018,'plank',n=4); k.box(.42,.42,.18,.54,.48,.29,'iron'); k.box(1.0,1.075,.38,1.25,1.09,.7,'cloth'); [k.box(.22+.03*i,.62+.13*i,0,.4+.03*i,.68+.13*i,.05,'plank') for i in range(2)]
def mining_camp(k):
    shed(k,.95,.95,1.85,1.85,.78,.6,'rtile',2,2,g=.4,lift=.07,wall='plank',ax='x'); k.box(1.79,1.0,0,1.85,1.82,.74,'plank'); k.box(1.0,1.79,0,1.78,1.85,.74,'plank'); heap(k,1.45,1.45,.3,.32,'ore')
    for x,y,c in ((.3,1.2,'ore'),(.3,1.55,'stone'),(.62,1.45,'ore'),(1.15,1.1,'stone')): basket(k,x,y,c,r=.15)
    cart(k,.65,.3,'ore'); heap(k,1.6,.5,.24,.3,'stone'); heap(k,1.35,.75,.12,.14,'ore'); k.box(1.2,.925,.4,1.45,.94,.73,'cloth')
    [rod(k,(.7,y,0),(.7,y,.45),.025,'dtimber',n=4) for y in (.95,1.75)]; rod(k,(.7,.92,.43),(.7,1.78,.43),.022,'dtimber',n=4)
    for y in (1.05,1.22,1.62): rod(k,(.55,y,0),(.67,y,.58),.018,'wood',n=4); rod(k,(.66,y-.15,.52),(.665,y,.58),.012,'iron',.022,4); rod(k,(.665,y,.58),(.66,y+.15,.52),.022,'iron',.012,4)
def pasture(k):
    framed(k,1.75,1.95,2.8,2.8,0,.7,2,2,'plank'); roof(k,1.75,1.95,2.8,2.8,.7,.6,'thatch',o=.16,g=.5,lift=0,th=.11,wall='plank',ax='x',ridge='bark'); opening(k,'r',1.95,2.1,.5,0,.52); opening(k,'r',1.95,2.1,.62,.52,.06,'dtimber',.05); k.box(2.45,1.9,.28,2.65,1.915,.6,'cloth')
    for a,b in (((.12,.12),(1.0,.12)),((1.55,.12),(2.88,.12)),((.12,.12),(.12,2.88)),((.12,2.88),(1.7,2.88)),((2.88,.12),(2.88,1.9))): fence(k,a,b,.36)
    [k.post(p,.12,.5,'dtimber',.04) for p in (1.02,1.52)]; heap(k,1.25,2.3,.34,.5,'hay'); tub(k,.7,1.0,.9,1.7,'indigo',.2); tub(k,1.9,.7,2.5,.88,'hay',.2)
def dock(k):
    z=.42
    for x0,y0,x1,y1 in ((.15,1.35,2.85,2.85),(1.75,.12,2.85,1.35)): k.box(x0,y0,z-.06,x1,y1,z,'plank'); k.box(x0-.02,y0-.02,z-.13,x1+.0,y0+.05,z-.062,'dtimber'); k.box(x0-.02,y0+.05,z-.13,x0+.05,y1-.01,z-.062,'dtimber')
    for x,y in [(x,1.4) for x in (.2,.7,1.2,1.68)]+[(.2,y) for y in (1.85,2.3,2.8)]+[(1.8,y) for y in (.17,.6,1.0)]+[(x,.17) for x in (2.3,2.8)]: rod(k,(x,y,0),(x,y,z+.1 if (x,y) in ((.2,1.4),(1.8,.17),(2.8,.17),(.2,2.8)) else z-.06),.055,'dtimber')
    framed(k,1.35,1.85,2.78,2.78,z,1.12,4,2); roof(k,1.35,1.85,2.78,2.78,1.12,.75,o=.16,g=.42,lift=.1,ax='x'); door(k,'r',1.85,1.75,.36,z,.5); opening(k,'r',1.85,2.35,.34,z+.28,.22); opening(k,'l',1.35,2.3,.3,z+.28,.2); flag(k,2.78,1.5,1.95,'l')
    # crane at the outer end, nets on a frame, goods
    rod(k,(2.35,.55,z),(2.35,.55,1.55),.06,'dtimber'); rod(k,(2.8,.55,1.15),(1.3,.55,1.8),.045,'wood',.035,4); rod(k,(2.35,.55,z+.4),(1.85,.55,1.52),.028,'wood',n=4); rod(k,(1.36,.55,1.76),(1.36,.55,.72),.012,'rope',n=4); k.box(1.23,.42,.46,1.49,.68,.72,'plank'); [k.post(a,b,z+.12,'dtimber',.03,z) for a,b in ((2.2,.4),(2.5,.7))]
    [k.post(.35,y,z+.62,'wood',.03,z) for y in (1.6,2.6)]; rod(k,(.35,1.55,z+.6),(.35,2.65,z+.6),.022,'wood',n=4); k.mesh([(.34,1.65,z+.58),(.34,2.55,z+.58),(.25,2.5,z+.1),(.22,2.1,z+.16),(.25,1.7,z+.1)],[(0,1,2,3,4),(4,3,2,1,0)],'net')
    barrel(k,.75,1.65,z); barrel(k,1.0,1.6,z); barrel(k,.85,1.88,z); k.box(.7,2.3,z,1.05,2.65,z+.24,'plank'); basket(k,2.6,1.35,'stone',z); basket(k,2.6,1.65,'rope',z); heap(k,1.95,1.15,.12,.09,'rope',z)
def tower(k):
    shell(k,[(.09,.09,.91,.91,0,0),(.155,.155,.845,.845,.6,0),(.19,.19,.81,.81,1.6,0)],'stone',.01); k.box(.2,.2,1.4,.8,.8,1.59,'stone'); k.box(.11,.11,1.59,.89,.89,1.67,'dtimber'); k.box(.15,.15,1.67,.85,.85,1.84,'plank')
    for x in (.18,.82):
        for y in (.18,.82): k.post(x,y,2.12,'dtimber',.04,1.67)
    roof(k,.16,.16,.84,.84,2.12,.42,o=.17,g=1,lift=.1,th=.05)
    for z,d in ((.45,.14),(1.1,.172)): opening(k,'l',d,.5,.07,z,.24)
    opening(k,'r',.14,.5,.07,.45,.24)
    k.box(.36,.09,1.05,.64,.105,1.64,'cloth')
STYLE="East Asian around 1200: dark weathered timber posts, stained off-white plaster, gently curved roofs of dull charcoal-grey clay tile, bark or straw, low rough stone podiums; everything aged and plain, no bright red or gold"
T="dull charcoal-grey tiled roof"
SHEETS=dict(
  asia_town_center=[("asia_town_center",town_center,4,"grand town hall, two storeys, large hip-and-gable roof of dull charcoal-grey tile above a wide lower tile roof, open market arcades on timber posts along both front sides with baskets of food, jars and crates in them, entrance porch with stairs, bell turret with a stone base and a bronze bell")],
  asia_castle=[("asia_castle",castle,4,"massive castle, tall keep of three storeys with dark tile roofs on a high sloping base of rough fitted stone, corner towers and curtain walls of stone with plastered parapets, gatehouse with closed heavy timber doors, small arrow windows")],
  asia_town_center0=[("asia_town_center0",town_center0,4,"early simple town hall of the plainest materials: low hall with mud-plastered walls and a huge old straw thatch roof, two open working sheds with bark roofs, wooden lookout on four poles with a ladder, handcart with hay, plain fences")],
  asia_monastery=[("asia_monastery",monastery,3,"small Buddhist monastery, slender three-tier pagoda with bronze finial, prayer hall with dull charcoal-grey tile roof and open porch, walled garden court with a small roofed gate, stone lantern, twisted old pine, clipped bushes; the court has no floor, it is a transparent hole")],
  asia_dock=[("asia_dock",dock,3,"harbour dock house with dull charcoal-grey tile roof on a plank jetty standing on dark wooden piles, timber crane with a crate hanging on a rope, fishing net drying on a frame, barrels, baskets; the piles end cleanly, no water, nothing under the jetty")],
  asia_military=[("asia_barracks",barracks,3,f"barracks, two-storey hall with {T}, lower wing, training yard with straw dummies, spear rack and a big war drum on a stand, plastered yard wall with tile cap, tall standing banner"),
    ("asia_barracks0",barracks0,3,"early barracks, long plain hall of weathered boards with a bark shingle roof, lean-to, palisade of pointed logs, straw dummies, spear rack"),
    ("asia_archery_range",archery_range,3,f"archery range, long hall with open gallery and {T} at the back, three round straw targets with black and white rings on wooden legs, sloping sand bank under a small bark roof behind them, bow rack, bench, tall standing banner"),
    ("asia_stable",stable,3,f"stable, open horse stalls with partitions, hay barn, {T}s, one brown horse standing in the yard, water trough, hay heaps, rail fence")],
  asia_work=[("asia_siege_workshop",siege_workshop,3,"siege workshop, big open shed with bark roof on posts, half-built wooden traction catapult with a long arm on two A-frames in the yard, two big spare wheels standing free, a stack of plain squared beams lying behind them, tall standing banner"),
    ("asia_blacksmith",blacksmith,3,f"blacksmith, workshop with {T}, heavy sooty brick chimney, brick forge and iron anvil on a stump under an open porch, solid dark wooden quenching barrel, charcoal heap, rack of tools, tall standing banner"),
    ("asia_market",market,3,f"market, small shop with {T} and open counter, four stalls with faded cloth awnings, two of them clean flat magenta, one ochre, one grey-blue, vegetables, fruit, jars, baskets; nothing stored on the ground under the stalls"),
    ("asia_pasture",pasture,3,"pasture, empty paddock with a rail fence all round, small board barn with thatched roof in the back corner, one low round haystack, wooden water trough, hay trough, slim fence posts exactly as drawn; no animals; the paddock is a transparent hole")],
  asia_homes=[("asia_hut0",hut0,2,"poor hut, mud-plastered walls, heavy old straw thatch hip roof, firewood, jar, basket, crooked fence, tall narrow standing cloth banner"),
    ("asia_hut1",hut1,2,"poor hut of grey weathered boards, low bark roof held down by poles and stones, thatched lean-to, drying rack with bundles of grain, back wall of boards solid down to the ground, clean cloth hung as a curtain at the open side of the lean-to"),
    ("asia_house0",house0,2,f"well-kept family house, plaster and dark timber, {T}, raised plank veranda along the front, sliding lattice windows, small flat pure magenta (#FF00FF) door curtain, jars, fence"),
    ("asia_house1",house1,2,f"well-kept L-shaped family house, plaster and dark timber, {T}s, gable end to the front, small yard wall with roofed gate, small flat pure magenta (#FF00FF) door curtain, barrel")],
  asia_economy=[("asia_mill",mill,2,f"watermill, large wooden water wheel with paddles on the left side, wooden flume above it, stone base, plaster walls, {T}, sacks of grain, a millstone leaning; no water below"),
    ("asia_lumber_camp",lumber_camp,2,"lumber camp, open shed with bark roof, big stacks of round logs, a log on trestles with a frame saw, chopping block with an axe"),
    ("asia_mining_camp",mining_camp,2,f"mining camp, open shed with {T}, baskets full of ore, handcart loaded with ore, iron pickaxes leaning on a rail, heaps of broken stone"),
    ("asia_tower",tower,1,f"slender watch tower of rough grey stone with narrow arrow slits, open timber lookout on top under a small {T}")])
# --- embassy ----------------------------------------------------------------------------------------------------------------
def embassy(k):                                         # two-storey guest pavilion on a high podium, gallery round the upper floor
    k.box(.45,.45,0,1.92,1.92,.26,'stone'); k.box(.42,.42,.22,1.94,1.94,.28,'stone'); framed(k,.78,.78,1.78,1.78,.28,.8,3,3)
    for u in (.58,.98,1.42,1.82): k.post(.58,u,.76,'dtimber',.035,.28); k.post(u,.58,.76,'dtimber',.035,.28)
    skirt(k,(.42,.42,1.94,1.94),(.84,.84,1.72,1.72),.76,.26,lift=.1,th=.05); framed(k,.88,.88,1.68,1.68,.98,1.3,3,3,rails=()); roof(k,.88,.88,1.68,1.68,1.3,.62,o=.24,g=.42,lift=.12,ax='y')
    for u in (1.08,1.48): opening(k,'l',.88,u,.2,1.06,.17); opening(k,'r',.88,u,.2,1.06,.17)
    door(k,'l',.78,1.28,.36,.28,.44); opening(k,'r',.78,1.05,.24,.42,.24); opening(k,'r',.78,1.5,.24,.42,.24); steps(k,'l',.45,1.28,.5,.26,4)
    envoy(k,((.16,1.82,'x'),(1.8,.18,'y')),1.6,'dtimber'); chest(k,.28,.4,0,.24,.14); chest(k,.65,.24,0,.16,.24)
SHEETS['asia_embassy']=[("asia_embassy",embassy,2,"elegant two-storey guest pavilion on a high podium of cut stone with a flight of steps, open veranda of dark timber posts on both visible sides, sweeping lower roof and a smaller upper storey with latticed paper windows under a second curved charcoal-grey tile roof; on each side of the front a tall pole with one long narrow flat magenta banner, two closed gift chests in the forecourt; a dignified guest house for foreign envoys, no religious signs, no chimney, no workshop clutter")]
def gun_tower(k):                                       # broad leaning stone base, guns under a wide low roof
    shell(k,[(.02,.02,.98,.98,0,0),(.08,.08,.92,.92,.4,0),(.12,.12,.88,.88,.86,0)],'stone',.01); k.box(.13,.13,.6,.87,.87,.85,'stone'); k.box(.06,.06,.85,.94,.94,.93,'dtimber')
    for a,b in ((.1,.36),(.64,.9)):                     # breastwork, open in the middle of each side
        for v in (.08,.86): k.box(a,v,.93,b,v+.06,1.13,'plank'); k.box(v,a+.002,.93,v+.06,b-.002,1.13,'plank')
    for x in (.12,.88):
        for y in (.12,.88): k.post(x,y,1.42,'dtimber',.045,.93)
    roof(k,.1,.1,.9,.9,1.42,.36,o=.17,g=1,lift=.1,th=.05)
    for a in ('x','y'): gun(k,a,.06,.5,1.06,.08,.15,.5); port(k,a,.085,.5,.5)
    k.box(.66,.045,.3,.86,.06,.84,'cloth'); k.box(.045,.66,.3,.06,.86,.84,'cloth')
def keep(k):                                            # the watch tower grown up: two plastered storeys under two roofs
    shell(k,[(.02,.02,.98,.98,0,0),(.09,.09,.91,.91,.6,0),(.13,.13,.87,.87,1.3,0)],'stone',.01); k.box(.14,.14,1.0,.86,.86,1.29,'stone'); k.box(.08,.08,1.29,.92,.92,1.37,'dtimber'); framed(k,.14,.14,.86,.86,1.37,1.8,3,3)
    skirt(k,(-.04,-.04,1.04,1.04),(.2,.2,.8,.8),1.76,.22); framed(k,.2,.2,.8,.8,1.92,2.34,2,2); roof(k,.2,.2,.8,.8,2.34,.5,o=.2,g=1,lift=.11,th=.05)
    for s in ('l','r'):
        opening(k,s,.14,.5,.13,1.47,.18,d=.04); opening(k,s,.2,.5,.12,2.06,.15,d=.04); opening(k,s,.1,.3,.07,.75,.24,d=.02)
    door(k,'l',.05,.5,.2,0,.38); k.box(.5,.06,.5,.76,.075,1.26,'cloth'); k.box(.06,.58,.5,.075,.8,1.26,'cloth')
SHEETS['asia_towers']=[("asia_bombard_tower",gun_tower,1,f"squat broad gun tower: very thick sloping base of rough fitted grey stone, open timber gun platform on top with a low plank breastwork under a wide low {T}, two short thick dark iron bombards looking out through the gaps, one to the lower left and one to the lower right, one round black gun port in a stone ring in each stone face, two clean magenta banners"),
    ("asia_keep",keep,1,f"strong tall tower keep: high sloping base of rough fitted grey stone with a small timber door and narrow arrow slits, above it two storeys of stained off-white plaster between dark timber posts with small dark windows, a lower skirt of dull charcoal-grey tiles between them and a {T} on top, two long clean magenta banners")]
# --- places of learning -----------------------------------------------------------------------------------------------------
def university(k):                                      # academy: star terrace of brick with a bronze sphere, library, open lecture hall
    shell(k,[(.12,1.55,1.42,2.88,0,0),(.24,1.67,1.3,2.76,1.15,0)],'brick',.01); k.box(.25,1.68,1.0,1.29,2.75,1.15,'stone'); k.box(.2,1.63,1.15,1.34,2.8,1.22,'stone')
    for a in ((.2,1.63,1.34,1.69),(.2,1.69,.26,2.8),(1.28,1.69,1.34,2.8),(.26,2.74,1.28,2.8)): k.box(*a[:2],1.22,*a[2:],1.36,'stone')
    armillary(k,.77,2.2,1.22,.37,'stone',.28)
    for i in range(9): y=1.62-.1*i; k.box(.5,y-.1,0,1.0,y,1.14-.125*i,'stone')        # stair up the shaded side
    for x in (.42,1.0): k.mesh([(u,v,z) for u in (x,x+.08) for v,z in ((1.66,0),(.68,0),(.68,.16),(1.66,1.34))],[(0,1,2,3),(7,6,5,4),(0,4,5,1),(1,5,6,2),(2,6,7,3),(3,7,4,0)],'brick')
    # library of two storeys
    k.box(1.55,1.7,0,2.9,2.9,.18,'stone'); framed(k,1.72,1.9,2.78,2.8,.18,.82,4,3); skirt(k,(1.5,1.68,2.98,2.98),(1.9,2.06,2.62,2.66),.76,.3,lift=.1)
    framed(k,1.88,2.04,2.64,2.68,1.02,1.5,3,2); [opening(k,'r',2.04,p,.17,1.12,.24) for p in (2.0,2.26,2.52)]; [opening(k,'l',1.88,p,.17,1.12,.24) for p in (2.2,2.5)]; roof(k,1.88,2.04,2.64,2.68,1.5,.62,o=.24,g=.45,lift=.12,ax='x')
    door(k,'r',1.9,2.25,.34,.18,.44); [opening(k,'r',1.9,p,.2,.34,.24) for p in (1.88,2.62)]; steps(k,'r',1.7,2.25,.5,.18)
    # open lecture hall on the right
    k.box(1.75,.2,0,2.88,1.25,.14,'stone'); [k.post(x,y,.72,'dtimber',.045,.14) for x in (1.88,2.32,2.75) for y in (.33,1.12)]; k.box(2.68,.36,.14,2.74,1.1,.7,'plaster'); roof(k,1.82,.28,2.82,1.18,.72,.6,o=.16,g=.45,lift=.1,ax='x')
    for x,y in ((2.1,.45),(2.5,.45)): lectern(k,x,y,'y',.14,'dtimber')
    for x,y in ((1.35,.95),(1.35,.5)): lectern(k,x,y,c='dtimber')
    lowwall(k,.12,.12,.22,1.35,.36); lowwall(k,.22,.12,.55,.22,.36); lowwall(k,1.15,.12,1.7,.22,.36); [k.post(p,.17,.64,'dtimber',.05) for p in (.62,1.08)]; roof(k,.6,.1,1.1,.24,.64,.22,o=.12,g=0,lift=.05,ax='x')
    flag(k,1.5,1.45,1.35,'r'); k.box(.155,2.02,.32,.17,2.4,.95,'cloth')
SHEETS['asia_university']=[("asia_university",university,3,"academy with a star terrace, a place of learning and not a temple: massive square observation terrace of dark grey brick with leaning sides, a stone parapet and a long straight stair, on its flat top one very large armillary sphere of bronze rings, two-storey library with latticed paper windows under sweeping dull charcoal-grey tile roofs, small open lecture hall on dark timber posts, low reading desks with open books and scrolls, plastered yard wall with a tile cap and a small roofed gate; no pagoda, no stone lantern; the court is open and transparent")]
# --- wonder -------------------------------------------------------------------------------------------------------------
def wonder(k):                                          # triple-roofed great hall on two white terraces between twin pagodas
    kit.COL.update(pave=(.50,.48,.43))
    for a,z0,z1 in ((.15,0,.3),(.62,.3,.62)):
        k.box(a,a,z0,5-a,5-a,z1-.05,'pave'); k.box(a-.05,a-.05,z1-.06,5-a+.05,5-a+.05,z1,'stone'); n=14 if a<.5 else 11
        for i in range(n+1):
            u=a+.04+(5-2*a-.08)*i/n
            if 1.9<u<3.1: continue
            k.post(u,a+.03,z1+.2,'pave',.035,z1); i and k.post(a+.03,u,z1+.2,'pave',.035,z1)
        for p,q in ((a,1.95),(3.05,5-a)): k.box(p,a+.01,z1+.08,q,a+.05,z1+.15,'pave'); k.box(a+.01,p,z1+.08,a+.05,q,z1+.15,'pave')
    for s in 'lr':
        for x,z0,h in ((.17,0,.3),(.64,.3,.32)):
            for i in range(4): o=x-.09*(i+1)+.02; z=z0+h*(4-i)/5; k.box(*((o,2.05,z0,x,2.95,z) if s=='l' else (2.05,o,z0,2.95,x,z)),'stone')
    # the hall
    Z=.62; framed(k,1.35,1.35,3.95,3.95,Z,1.45,7,7); [k.post(u,1.05,1.42,'red',.06,Z) for u in (1.05,1.52,2.0,2.95,3.42,3.95)]; [k.post(1.05,u,1.42,'red',.06,Z) for u in (1.52,2.0,2.95,3.42,3.95)]
    k.box(1.0,1.0,1.33,4.0,1.1,1.44,'dtimber'); k.box(1.0,1.1,1.33,1.1,4.0,1.44,'dtimber'); skirt(k,(.78,.78,4.25,4.25),(1.7,1.7,3.6,3.6),1.38,.62,lift=.16,th=.08)
    for s in 'lr': door(k,s,1.35,2.48,.5,Z,.6); [opening(k,s,1.35,p,.24,.85,.32) for p in (1.75,3.2,3.6)]
    framed(k,1.75,1.75,3.55,3.55,1.95,2.5,5,5); skirt(k,(1.38,1.38,3.92,3.92),(2.1,2.1,3.2,3.2),2.4,.52,lift=.15,th=.07)
    framed(k,2.12,2.12,3.18,3.18,2.88,3.35,3,3); roof(k,2.12,2.12,3.18,3.18,3.35,1.0,o=.36,g=.45,lift=.18,ax='x')
    for s in 'lr': [opening(k,s,1.75,p,.2,2.1,.24) for p in (1.95,3.3)]; [opening(k,s,2.12,p,.2,3.0,.2) for p in (2.3,2.65,3.0)]
    # twin pagodas
    for x,y in ((.98,4.12),(4.12,.98)):
        z=Z
        for i in range(5):
            r=.36-.035*i; w=.34-.02*i; framed(k,x-r,y-r,x+r,y+r,z,z+w,2,2); opening(k,'l',x-r,y,.15,z+.06,.18); opening(k,'r',y-r,x,.15,z+.06,.18); q=r+.23; p=r-.07
            if i<4: skirt(k,(x-q,y-q,x+q,y+q),(x-p,y-p,x+p,y+p),z+w-.05,.18,lift=.09,th=.045); z+=w+.08
            else: zt=roof(k,x-r,y-r,x+r,y+r,z+w,.38,o=.22,g=1,lift=.1,th=.05); rod(k,(x,y,zt),(x,y,zt+.45),.03,'bronze',.008); [rod(k,(x,y,zt+e),(x,y,zt+e+.03),.07-.01*j,'bronze') for j,e in enumerate((.12,.2,.28))]
    # great bronze urns at the stairs, long banners
    for x,y in ((.4,1.6),(.4,3.4),(1.6,.4),(3.4,.4)): rod(k,(x,y,.3),(x,y,.42),.07,'bronze',.13,12); rod(k,(x,y,.42),(x,y,.54),.13,'bronze',.1,12)
    for p in (1.78,3.2):
        k.box(1.0-.04,p-.14,.72,.99,p+.14,1.34,'cloth'); k.box(p-.14,1.0-.04,.72,p+.14,.99,1.34,'cloth')
    for s in (0,1): k.box(*((1.69,2.5,1.98,1.71,2.84,2.42) if s else (2.5,1.69,1.98,2.84,1.71,2.42)),'cloth')
SHEETS['asia_wonder']=[("asia_wonder",wonder,5,"the greatest building of the empire, a colossal hall of state: two broad square terraces of pale weathered marble with low balustrades and wide stairs on both fronts, an immense timber hall with a colonnade of dull dark red columns and three great sweeping roofs one above the other with strongly upturned corners, the topmost with a high curved ridge, and on the left and right corners two slender five-tier pagodas with bronze ringed finials, large bronze urns beside the stairs; dark timber, off-white plaster, latticed windows, all roofs of charcoal-grey glazed tiles with a dull sheen; noble and well kept; no dragons, no bright gold, no writing")]
