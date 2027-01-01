"""The ships. Local +x is the bow, z=0 the waterline, one unit is the side of a tile; make_ships.py turns them."""
from kit import *
import random
COL.update(sail=(.66,.59,.44),bronze=(.36,.20,.06),rope=(.42,.33,.20),net=(.24,.23,.15),cork=(.62,.40,.20),tar=(.115,.08,.055),oak=(.30,.20,.12),deck=(.44,.37,.27),fish=(.50,.54,.56),hide=(.20,.13,.08),iron=(.12,.12,.13))
def tube(k,pts,r,c,n=8):                    # round bar along points; r one radius or one per point (barrels, masts, oars, ropes)
    P=[V(p) for p in pts]; R=r if isinstance(r,(list,tuple)) else [r]*len(P); vs=[]; fs=[]
    for i,p in enumerate(P):
        t=(P[min(i+1,len(P)-1)]-P[max(i-1,0)]).normalized(); a=t.cross(V((0,0,1)) if abs(t.z)<.9 else V((1,0,0))).normalized(); b=t.cross(a)
        vs+=[tuple(p+(a*math.cos(q)+b*math.sin(q))*R[i]) for q in (2*math.pi*j/n for j in range(n))]
    for i in range(len(P)-1): fs+=[(i*n+j,i*n+(j+1)%n,(i+1)*n+(j+1)%n,(i+1)*n+j) for j in range(n)]
    k.mesh(vs,fs+[tuple(range(n))[::-1],tuple(range(len(vs)-n,len(vs)))],c)
def blob(k,x,y,z,rx,ry,rz,c,seed=1,rough=.12):   # uneven lump
    g=random.Random(seed); n,m=12,7; vs=[(x,y,z-rz)]; fs=[]
    for i in range(1,m):
        for j in range(n): a,b=math.pi*i/m,2*math.pi*j/n; q=1+g.uniform(-rough,rough); vs.append((x+rx*q*math.sin(a)*math.cos(b),y+ry*q*math.sin(a)*math.sin(b),z-rz*q*math.cos(a)))
    vs.append((x,y,z+rz)); e=len(vs)-1
    for j in range(n):
        J=(j+1)%n; fs+=[(0,1+J,1+j),(e,e-n+j,e-n+J)]+[(1+i*n+j,1+i*n+J,1+(i+1)*n+J,1+(i+1)*n+j) for i in range(m-2)]
    k.mesh(vs,fs,c)
def barrel(k,a,b,r,c='wood'):
    a,b=V(a),V(b); at=lambda t:a+(b-a)*t; tube(k,[at(t) for t in (0,.2,.5,.8,1)],[r*.82,r*.95,r,r*.95,r*.82],c,12)
    for t in (.16,.84): tube(k,[at(t-.05),at(t+.05)],r*.99,'iron',12)
class Hull:
    """Lofted: `sheer`, `keel` and `half` give the rail, the keel and the half breadth at s = -1 (stern) .. 1 (bow)."""
    def __init__(s,L,sheer,keel,half,deck): s.L,s.sheer,s.keel,s.half,s.deck=L,sheer,keel,half,deck
    def wide(s,x,z,gap=0):                   # half breadth at a height
        q=x*2/s.L; a,b=s.sheer(q),s.keel(q); u=min(1,max(0,(a-z)/max(a-b,1e-4))); return max(.004,s.half(q)*(1-u**2.4)**.7-gap)
    def rail(s,side,x0,x1,dz=0,out=0,n=24): return [(x,side*(s.wide(x,s.sheer(x*2/s.L))+out),s.sheer(x*2/s.L)+dz) for x in (x0+(x1-x0)*i/n for i in range(n+1))]
    def build(s,k,c='oak',inner='wood',deck='deck',trim='timber',n=36,m=9):
        xs=[s.L/2*math.sin(math.pi/2*(-1+2*i/n)) for i in range(n+1)]; H=s.L/2
        def skin(row,c,close=()):
            w=len(row(0)); vs=[p for x in xs for p in row(x)]; k.mesh(vs,[(i*w+j,i*w+j+1,(i+1)*w+j+1,(i+1)*w+j) for i in range(n) for j in range(w-1)],c)
        for d in (-1,1):
            def outer(x): a,b=s.sheer(x/H),s.keel(x/H); return [(x,d*s.wide(x,a+(b-a)*(j/m)),a+(b-a)*(j/m)) for j in range(m)]+[(x,0,b)]
            skin(outer,c)
            def floor(x): return min(s.sheer(x/H)-.01,max(s.deck,s.keel(x/H)+.03))
            def inside(x): a,f=s.sheer(x/H),floor(x); return [(x,d*s.wide(x,a+(f-a)*j/3,.022),a+(f-a)*j/3) for j in range(4)]
            skin(inside,inner); skin(lambda x:[inside(x)[-1],(x,0,floor(x))],deck)
            tube(k,s.rail(d,-H*.985,H*.985,0,-.008),.019,trim)
            tube(k,s.rail(d,-H*.96,H*.96,-.075,.004),.013,trim)              # rubbing strake
        for e in (-1,1):                     # curved stem and stern post
            q=[e*(1-(1-i/20)**2) for i in range(21)]; tube(k,[(H*t,0,s.keel(t)) for t in q],.024,trim)
def oars(k,xs,y,z,reach,sweep=.10):
    for x in xs:
        for d in (-1,1):
            a=V((x+.03,d*(y-.10),z+.05)); b=V((x-sweep,d*reach,-.02)); tube(k,[a,a+(b-a)*.78],.0105,'cork',6); tube(k,[a+(b-a)*.78,a+(b-a)*.86,b],[.012,.026,.024],'cork',6)
def turn(x,yaw):                             # a sail's own plane -> ship: u across, turned by yaw around the mast at x
    c,q=math.cos(yaw),math.sin(yaw); return lambda u,z,f=0:(x+u*q+f*c,u*c-f*q,z)
def sail(k,at,p,belly,stripe,n=18,m=10):     # p(s,t) -> (u,z); belly forward; columns inside `stripe` are team cloth
    pt=lambda i,j:at(*p(i/n,j/m),belly*math.sin(math.pi*min(1,max(0,i/n)))**.8*math.sin(math.pi*(.12+.80*j/m)))
    for a,b in zip([0,*stripe],[*stripe,n]):
        if b>a: k.mesh([pt(i,j) for i in range(a,b+1) for j in range(m+1)],[(i*(m+1)+j,i*(m+1)+j+1,(i+1)*(m+1)+j+1,(i+1)*(m+1)+j) for i in range(b-a) for j in range(m)],'cloth' if a==stripe[0] else 'sail')
def rope(k,a,b): tube(k,[a,b],.0065,'rope',5)

def fishing(k):
    h=Hull(1.55,lambda s:.20+.17*s*s+(.05*s*s if s>0 else 0),lambda s:-.10+.40*abs(s)**4,lambda s:.30*(1-abs(s)**2.6)**.75+.004,.05); h.build(k)
    for x in (-.42,-.12,.22): w=h.wide(x,.17)-.02; k.box(x-.045,-w,.145,x+.045,w,.175,'plank')
    tube(k,[(.24,0,.05),(.24,0,1.28)],[.028,.018],'timber'); at=turn(.24,.36)
    # small lugsail on a slanting yard
    p=lambda s,t:(-.30+.62*s,(.50+.05*s)*(1-t)+t*(.98+.24*s)); sail(k,at,p,.09,(6,12)); tube(k,[at(-.34,.975,.02),at(.36,1.245,.02)],.014,'timber')
    rope(k,(.24,0,1.26),(.74,0,.40)); rope(k,(.24,0,1.26),(-.72,0,.36)); rope(k,at(.32,.55),(-.45,.2,.24))
    for d in (-1,1): rope(k,(.24,0,1.2),(.10,d*.27,.22))
    # nets: a heap astern, one hung over each side to dry, cork floats
    for i,(x,y,r) in enumerate(((-.27,.06,.13),(-.29,-.09,.12),(-.22,-.02,.12))): blob(k,x,y,.13,r,r,.12,'net',i,.2)
    for d in (-1,1):
        X=[-.40+.40*i/12 for i in range(13)]; R=[[(x,d*(h.wide(x,.2)+.018+.02*(j>0)),.235-.052*j-(.02*math.sin(i*1.4) if j==3 else 0)) for j in range(4)] for i,x in enumerate(X)]
        k.mesh([q for r in R for q in r],[(i*4+j,i*4+j+1,i*4+5+j,i*4+4+j) for i in range(12) for j in range(3)],'net')
        for i in range(0,13,3): x,y,z=R[i][3]; blob(k,x,y+d*.012,z,.022,.022,.022,'cork',i,0)
    tube(k,[(.02,.10,.05),(.02,.10,.19)],[.075,.095],'straw',12); blob(k,.02,.10,.19,.08,.08,.03,'fish',3,.3)
    tube(k,[(.05,-.12,.05),(.05,-.12,.18)],[.07,.085],'straw',12); blob(k,.05,-.12,.18,.07,.07,.03,'fish',5,.3)
    tube(k,[(-.56,-.05,.46),(-.60,-.24,.24),(-.66,-.34,.0)],.014,'plank'); tube(k,[(-.655,-.33,.04),(-.70,-.38,-.10)],[.03,.045],'plank',6)
def castle(k,x0,x1,w,z,h=.13):               # raised fighting deck with a notched parapet
    for x in (x0+.03,x1-.03):
        for y in (-w+.03,w-.03): k.post(x,y,z,'timber',.018,.27)
    k.box(x0,-w,z,x1,w,z+.035,'deck'); t=.022; Z=z+.035
    k.box(x0,-w,Z,x1,-w+t,Z+h*.6,'wood'); k.box(x0,w-t,Z,x1,w,Z+h*.6,'wood'); k.box(x1-t,-w+t,Z,x1,w-t,Z+h*.6,'wood'); k.box(x0,-w+t,Z,x0+t,w-t,Z+h*.6,'wood')
    n=round((x1-x0)/.07)//2*2+1; d=(x1-x0)/n
    for i in range(0,n,2):
        for a,b in ((-w,-w+t),(w-t,w)): k.box(x0+i*d,a,Z+h*.6,x0+(i+1)*d,b,Z+h,'wood')
    n=round(2*w/.07)//2*2+1; d=2*w/n
    for i in range(2,n-1,2):
        for a,b in ((x0,x0+t),(x1-t,x1)): k.box(a,-w+i*d,Z+h*.6,b,-w+(i+1)*d,Z+h,'wood')
def galley(k):
    h=Hull(2.2,lambda s:.24+(.12*s**4 if s>0 else .24*s**4),lambda s:-.13+(.44 if s>0 else .60)*abs(s)**5,lambda s:.235*(1-abs(s)**3)**.8+.004,.17); h.build(k)
    tube(k,[(1.00,0,.16),(1.12,0,.17),(1.24,0,.185)],[.042,.034,.012],'iron')                                  # spur
    tube(k,[(-1.08,0,.44),(-1.13,0,.55),(-1.10,0,.66),(-1.02,0,.70)],[.026,.024,.02,.014],'timber')            # sternpost curling in
    for d in (-1,1):                                                                                           # rowing frame
        k.box(-.62,min(d*.255,d*.305),.255,.50,max(d*.255,d*.305),.285,'timber')
        for i in range(6): x=-.6+i*.215; k.box(x-.012,min(d*.17,d*.255),.257,x+.012,max(d*.17,d*.255),.283,'timber')
    oars(k,[-.52+i*.12 for i in range(9)],.28,.29,.60)
    for i in range(8): x=-.46+i*.12; k.box(x-.02,-.2,.21,x+.02,.2,.23,'plank')                                  # benches
    k.box(-.62,-.045,.235,.52,.045,.262,'deck')                                                                # gangway
    castle(k,.52,.90,.17,.42); castle(k,-.96,-.62,.17,.42)
    tube(k,[(.02,0,.17),(.02,0,1.62)],[.032,.018],'timber'); at=turn(.02,.36)
    p=lambda s,t:((s-.5)*(.96+.06*(1-t)),.70*(1-t)+1.38*t); sail(k,at,p,.15,(6,12)); tube(k,[at(-.54,1.39,.03),at(0,1.39,.035),at(.54,1.39,.03)],[.013,.022,.013],'timber')
    k.mesh([(.02,0,1.62),(.02,0,1.52),(-.22,.04,1.55),(-.24,.03,1.60)],[(0,1,2,3)],'cloth')
    rope(k,(.02,0,1.55),(1.05,0,.36)); rope(k,(.02,0,1.55),(-1.0,0,.60))
    for d in (-1,1):
        rope(k,(.02,0,1.45),(-.10,d*.28,.28)); rope(k,(.02,0,1.45),(.10,d*.28,.28)); rope(k,at(d*.5,.70),(-.55,d*.24,.29))
    tube(k,[(-.86,-.16,.40),(-.92,-.27,.20),(-.99,-.34,-.02)],.015,'plank'); tube(k,[(-.98,-.335,.0),(-1.03,-.38,-.13)],[.03,.045],'plank',6)
def fire(k):
    h=Hull(2.1,lambda s:.16+(.10*s**4 if s>0 else .30*s**4),lambda s:-.12+(.34 if s>0 else .56)*abs(s)**5,lambda s:.225*(1-abs(s)**3)**.8+.004,.10); h.build(k,'tar','oak')
    for y in (-.04,.04): tube(k,[(-1.03,y,.42),(-1.10,y*1.3,.55),(-1.06,y*1.6,.68),(-.96,y*1.8,.73)],[.022,.02,.018,.012],'timber')
    oars(k,[-.42+i*.125 for i in range(8)],.23,.19,.58)
    for i in range(7): x=-.36+i*.125; k.box(x-.02,-.2,.135,x+.02,.2,.155,'plank')
    k.box(-.52,-.04,.16,.45,.04,.185,'deck')
    # bow: deck, shields of wet hide, bronze siphon on a trestle, cauldron and pump behind it
    k.box(.50,-.15,.17,.86,.15,.20,'deck')
    for d in (-1,1): k.slab([(.50,min(d*.15,d*.18),.36),(.88,min(d*.10,d*.13),.38),(.88,max(d*.10,d*.13),.38),(.50,max(d*.15,d*.18),.36)],.19,'hide')
    for y in (-.05,.05): k.post(.84,y,.36,'timber',.014,.2)
    k.box(.82,-.07,.33,.86,.07,.355,'timber')
    tube(k,[(.52,0,.33),(.70,0,.36),(1.06,0,.40),(1.13,0,.41),(1.20,0,.42)],[.042,.034,.027,.034,.050],'bronze',14); tube(k,[(1.202,0,.42),(1.206,0,.42)],.034,'dark',12)
    blob(k,.50,0,.32,.09,.09,.10,'bronze',1,0); tube(k,[(.50,0,.41),(.50,0,.46)],[.05,.035],'bronze',12)
    for y in (-.11,.11): tube(k,[(.36,y,.16),(.36,y,.33)],.04,'bronze',10)
    k.box(.345,-.14,.36,.375,.14,.385,'timber')
    # small round awning astern
    A=[math.pi*i/8 for i in range(9)]; k.mesh([(x,.165*math.cos(a),.27+.17*math.sin(a)) for x in (-.90,-.56) for a in A],[(i,i+1,i+10,i+9) for i in range(8)],'hide')
    for x in (-.88,-.58):
        for y in (-.16,.16): k.post(x,y,.28,'timber',.012,.12)
    # lateen sail
    tube(k,[(.0,0,.10),(.03,0,1.22)],[.03,.02],'timber'); q=turn(.02,1.28); at=lambda u,z,f=0:q(-u,z,f)
    a,b,c=V((-.66,.55)),V((.62,1.56)),V((.56,.52))
    p=lambda s,t:tuple((a+(c-a)*s)*(1-t)+(a+(b-a)*s)*t); sail(k,at,p,.12,(9,14)); y0,y1=a+(a-b)*.06,b+(b-a)*.05; tube(k,[at(*y0,.02),at(*((y0+y1)/2),.03),at(*y1,.02)],[.012,.022,.010],'timber')
    rope(k,(.03,0,1.2),(-.62,.17,.26)); rope(k,(.03,0,1.2),(-.62,-.17,.26)); rope(k,(.03,0,1.2),(.46,.17,.2)); rope(k,(.03,0,1.2),(.46,-.17,.2)); rope(k,at(.55,.52),(-.8,0,.45))
    tube(k,[(-.80,-.15,.36),(-.86,-.25,.18),(-.92,-.32,-.02)],.015,'plank'); tube(k,[(-.91,-.315,.0),(-.96,-.36,-.12)],[.03,.045],'plank',6)
def demolition(k):
    h=Hull(1.6,lambda s:.27+.17*s*s,lambda s:-.13+.50*abs(s)**4,lambda s:.33*(1-abs(s)**3)**.75+.004,.14); h.build(k,'tar','oak')
    for x in (-.36,-.14,.08):                                                                                   # standing barrels, a second layer on its side
        for y in (-.165,0,.165): barrel(k,(x,y,.14),(x,y,.36),.082)
    for x in (-.25,-.03): barrel(k,(x,-.15,.435),(x,.12,.435),.078)
    g=random.Random(4)
    def faggot(x,y,z,yaw,L=.34):             # bundle of brushwood
        c,s=math.cos(yaw),math.sin(yaw)
        for i in range(11):
            a=2*math.pi*i/8 if i<8 else 0; r=.05 if i<8 else .015*(i-8); u,w=r*math.cos(a),r*math.sin(a); e=L/2+g.uniform(-.02,.05)
            tube(k,[(x-c*e-s*u*1.5,y-s*e+c*u*1.5,z+w*1.4),(x-s*u*.8,y+c*u*.8,z+w*.8),(x+c*e-s*u*1.5,y+s*e+c*u*1.5,z+w*1.4)],.0135,'cork' if i%2 else 'timber',5)
        tube(k,[(x-c*.018,y-s*.018,z),(x+c*.018,y+s*.018,z)],.062,'rope',10)
    faggot(-.52,.0,.27,1.5,.26); faggot(-.54,-.01,.37,1.7,.24); faggot(.47,.0,.28,1.5,.26); faggot(-.14,.03,.55,.15,.36); faggot(.28,-.14,.26,.35,.2); faggot(.28,.14,.26,-.35,.2)
    for i,(x,y,z) in enumerate(((.20,-.05,.2),(.19,.09,.2),(-.44,.17,.24),(-.44,-.17,.24))): blob(k,x,y,z,.09,.08,.06,'straw',i,.25)
    tube(k,[(.32,0,.14),(.32,0,1.12)],[.028,.018],'timber'); at=turn(.32,.36); tube(k,[at(-.24,1.02,.02),at(.24,1.02,.02)],.014,'timber')
    n=8; k.mesh([at(-.19+.38*i/n,1.01-.42*j/4,.055+.025*math.sin(i*1.5)*j/4) for i in range(n+1) for j in range(5)],[(i*5+j,i*5+j+1,i*5+6+j,i*5+5+j) for i in range(n) for j in range(4)],'cloth')
    rope(k,(.32,0,1.08),(.78,0,.45)); rope(k,(.32,0,1.08),(-.76,0,.44))
    for d in (-1,1): rope(k,(.32,0,1.0),(.16,d*.31,.28))
    tube(k,[(-.56,-.05,.52),(-.62,-.24,.26),(-.68,-.33,.0)],.015,'plank'); tube(k,[(-.675,-.325,.03),(-.72,-.37,-.12)],[.032,.05],'plank',6)

def lateen(k,x,h,z,size=1,stripe=(9,14)):   # mast at x, h high; the slanting yard hangs at height z and is `size` long
    tube(k,[(x-.02*size,0,.1),(x+.01,0,h)],[.03,.018],'timber'); q=turn(x,1.28); at=lambda u,w,f=0:q(-u*size,z+w*size,f); a,b,c=V((-.66,0)),V((.62,1.01)),V((.56,-.03))
    p=lambda s,t:tuple((a+(c-a)*s)*(1-t)+(a+(b-a)*s)*t); sail(k,at,p,.12*size,stripe); u,v=a+(a-b)*.06,b+(b-a)*.05; tube(k,[at(*u,.02),at(*((u+v)/2),.03),at(*v,.02)],[.012,.022,.010],'timber')
    for e in (-.55,.42):
        for y in (-.17,.17): rope(k,(x,0,h-.02),(x+e*size,y,.32))
def rudder(k,x,z): k.slab([(x-.05,-.014,z),(x+.05,-.014,z),(x+.05,.014,z),(x-.05,.014,z)],z+.06,'timber')
def gun(k,x,y,z,d,l=.13): tube(k,[(x,y,z),(x,y+d*l*.8,z),(x,y+d*l,z)],[.026,.021,.026],'iron',10); k.box(x-.035,min(y-d*.05,y+d*.04),z-.05,x+.035,max(y-d*.05,y+d*.04),z-.015,'timber')
def caravel(k):
    h=Hull(2.0,lambda s:.36+(.20*s**4 if s>0 else .26*s**4),lambda s:-.15+(.62 if s>0 else .40)*abs(s)**5,lambda s:.30*(1-abs(s)**(2.6 if s>0 else 5))**.7+.004,.22); h.build(k)
    # quarterdeck with a rail
    k.box(-.90,-.20,.50,-.42,.20,.53,'deck'); k.box(-.44,-.22,.24,-.42,.22,.53,'wood'); k.box(-.45,-.05,.24,-.415,.05,.44,'dark')
    for y in (-.21,.21):
        for i in range(5): k.post(-.88+i*.115,y,.66,'timber',.011,.45)
        tube(k,[(-.90,y,.66),(-.41,y,.66)],.014,'timber')
    for i in range(4): k.post(-.90,-.15+i*.10,.66,'timber',.011,.5)
    tube(k,[(-.90,-.21,.66),(-.90,.21,.66)],.014,'timber'); rudder(k,-.99,.50); tube(k,[(.90,0,.52),(1.22,0,.70)],[.022,.012],'timber')
    for x in (-.22,.02,.26):
        for d in (-1,1): gun(k,x,d*.30,.40,d)
    k.box(-.10,-.09,.23,.12,.09,.27,'plank'); barrel(k,(-.30,-.10,.29),(-.18,-.10,.29),.055); lateen(k,.28,1.62,.62,1.12); lateen(k,-.50,1.28,.74,.72,(8,13))
    k.mesh([(.29,0,1.63),(.29,0,1.54),(.05,.04,1.57),(.03,.03,1.62)],[(0,1,2,3)],'cloth')
def galleass(k):
    h=Hull(2.6,lambda s:.34+(.12*s**4 if s>0 else .26*s**4),lambda s:-.16+(.50 if s>0 else .64)*abs(s)**5,lambda s:.31*(1-abs(s)**3)**.75+.004,.24); h.build(k)
    tube(k,[(1.20,0,.24),(1.34,0,.26),(1.48,0,.285)],[.05,.038,.012],'iron')
    for d in (-1,1):                         # rowing frame with its own low wall, guns between the oars
        k.box(-.80,min(d*.33,d*.40),.35,.66,max(d*.33,d*.40),.385,'timber'); k.box(-.80,min(d*.385,d*.40),.385,.66,max(d*.385,d*.40),.45,'wood')
        for x in (-.50,-.14,.22): gun(k,x,d*.37,.50,d,.12)
    oars(k,[-.70+i*.125 for i in range(11)],.36,.37,.70); k.box(-.80,-.30,.33,.66,.30,.355,'deck')
    # round fore castle bristling with guns, square stern castle under an awning
    n=16; ring=lambda r,z:[(.86+r*math.cos(2*math.pi*i/n),r*.84*math.sin(2*math.pi*i/n),z) for i in range(n)]; wall=lambda a,b,c:k.mesh(a+b,[(i,(i+1)%n,n+(i+1)%n,n+i) for i in range(n)],c)
    wall(ring(.25,.34),ring(.27,.62),'wood'); wall(ring(.235,.62),ring(.235,.50),'timber'); k.mesh(ring(.27,.62)+ring(.235,.62),[(i,(i+1)%n,n+(i+1)%n,n+i) for i in range(n)],'timber'); k.mesh(ring(.24,.50),[tuple(range(n))],'deck')
    for a in (-60,-30,0,30,60): c,q=math.cos(math.radians(a)),math.sin(math.radians(a)); tube(k,[(.86+.22*c,.19*q,.45),(.86+.40*c,.34*q,.45)],[.028,.024],'iron',10)
    k.box(-1.16,-.21,.42,-.80,.21,.66,'wood'); k.box(-1.18,-.23,.66,-.78,.23,.69,'timber')
    A=[math.pi*i/8 for i in range(9)]; k.mesh([(x,.20*math.cos(a),.72+.17*math.sin(a)) for x in (-1.15,-.81) for a in A],[(i,i+1,i+10,i+9) for i in range(8)],'cloth')
    for x in (-1.13,-.83):
        for y in (-.20,.20): k.post(x,y,.73,'timber',.012,.68)
    rudder(k,-1.27,.44); lateen(k,.36,1.72,.74,1.10); lateen(k,-.46,1.50,.78,.90,(8,13))
def dhow(k):
    h=Hull(2.1,lambda s:.23+(.24*s**3 if s>0 else .20*s**4),lambda s:-.13+(.60*s**2.4 if s>0 else .46*abs(s)**6),lambda s:.27*(1-abs(s)**(2 if s>0 else 5))**.75+.004,.12); h.build(k)
    k.box(-.92,-.18,.34,-.50,.18,.365,'deck')
    for y in (-.20,.20): tube(k,[(-.98,y*.8,.52),(-.50,y,.46)],.013,'timber'); [k.post(x,y,.47,'timber',.010,.3) for x in (-.88,-.70,-.52)]
    rudder(k,-1.03,.36); tube(k,[(-1.05,0,.38),(-.80,0,.44)],.013,'timber')
    # cargo under a palm mat, jars, a rolled cloth
    A=[math.pi*i/8 for i in range(9)]; k.mesh([(x,.20*math.cos(a),.20+.16*math.sin(a)) for x in (-.36,.02) for a in A],[(i,i+1,i+10,i+9) for i in range(8)],'straw'); k.mesh([(.02,.20*math.cos(a),.20+.16*math.sin(a)) for a in A],[tuple(range(9))],'hide')
    for x,y in ((.42,-.07),(.44,.07),(.54,0)): tube(k,[(x,y,.12),(x,y,.20),(x,y,.27),(x,y,.31)],[.035,.06,.05,.028],'cork',10)
    tube(k,[(-.46,-.15,.40),(-.46,.15,.40)],.045,'cloth',10); lateen(k,.20,1.46,.46,1.24)
def transport(k):
    h=Hull(2.2,lambda s:.44+(.16*s**4 if s>0 else .20*s**4),lambda s:-.16+(.58 if s>0 else .52)*abs(s)**5,lambda s:.42*(1-abs(s)**4)**.7+.004,.16); h.build(k)
    for i in range(8): x=-.72+i*.20; w=h.wide(x,.40)-.02; k.box(x-.014,-w,.33,x+.014,-w+.03,.43,'timber'); k.box(x-.014,w-.03,.33,x+.014,w,.43,'timber')      # ribs inside the open hold
    k.box(-1.0,-.27,.46,-.66,.27,.49,'deck'); k.box(-.68,-.33,.17,-.66,.33,.47,'wood'); k.box(-.69,-.07,.17,-.65,.07,.40,'dark')                                # small stern deck with a door under it
    for y in (-.28,.28): tube(k,[(-1.0,y*.8,.64),(-.66,y,.62)],.014,'timber'); [k.post(x,y*(.9 if x<-.8 else 1),.62,'timber',.012,.46) for x in (-.96,-.82,-.68)]
    tube(k,[(-1.0,-.22,.64),(-1.0,.22,.64)],.014,'timber'); rudder(k,-1.09,.56)
    # the ramp, hoisted over the bow on two ropes
    a,b=V((.80,0,.50)),V((1.42,0,.94)); d=b-a; n=V((-d.z,0,d.x)).normalized(); q=lambda t,y,e=0:tuple(a+d*t+V((0,y,0))+n*e)
    k.slab([q(0,-.17,.03),q(1,-.17,.03),q(1,.17,.03),q(0,.17,.03)],.035,'plank')
    for t in (.12,.34,.56,.78,.96): k.slab([q(t-.02,-.18,.055),q(t+.02,-.18,.055),q(t+.02,.18,.055),q(t-.02,.18,.055)],.03,'timber')
    for y in (-.16,.16): rope(k,q(.95,y,.05),(.12,0,1.30)); k.box(.76,min(y*1.05,y*1.25),.38,.84,max(y*1.05,y*1.25),.60,'timber')
    # benches for the passengers, a few things of theirs
    for x in (-.42,-.20,.34,.56): w=h.wide(x,.30)-.03; k.box(x-.045,-w,.25,x+.045,w,.28,'plank')
    barrel(k,(-.55,-.20,.17),(-.55,-.20,.38),.075); k.box(-.60,.10,.16,-.48,.27,.30,'wood'); blob(k,.02,.22,.22,.09,.09,.08,'straw',2,.2); tube(k,[(.0,-.28,.22),(.20,-.25,.22)],.05,'cloth',10)
    tube(k,[(.08,0,.16),(.08,0,1.72)],[.036,.020],'timber'); at=turn(.08,.36)
    p=lambda s,t:((s-.5)*(1.14+.08*(1-t)),.78*(1-t)+1.50*t); sail(k,at,p,.17,(6,12)); tube(k,[at(-.63,1.51,.03),at(0,1.51,.035),at(.63,1.51,.03)],[.014,.024,.014],'timber')
    k.mesh([(.08,0,1.72),(.08,0,1.62),(-.16,.04,1.65),(-.18,.03,1.70)],[(0,1,2,3)],'cloth'); rope(k,(.08,0,1.66),(-1.02,0,.62))
    for y in (-1,1): rope(k,(.08,0,1.55),(-.06,y*.41,.45)); rope(k,(.08,0,1.55),(.22,y*.41,.45)); rope(k,at(y*.58,.79),(-.62,y*.33,.50))
def cannon_galleon(k):
    h=Hull(2.5,lambda s:.56+(.10*s**4 if s>0 else .24*s**4),lambda s:-.18+(.78 if s>0 else .56)*abs(s)**5,lambda s:.36*(1-abs(s)**(3 if s>0 else 6))**.7+.004,.46); h.build(k)
    for d in (-1,1):                         # two decks of guns behind lidded ports
        for z,X in ((.20,(-.72,-.42,-.12,.18,.48)),(.40,(-.58,-.28,.02,.32,.62))):
            for x in X: w=h.wide(x,z); gun(k,x,d*(w-.03),z,d,.16); k.slab([(x-.05,min(d*w,d*(w+.07)),z+.09),(x+.05,min(d*w,d*(w+.07)),z+.09),(x+.05,max(d*w,d*(w+.07)),z+.09),(x-.05,max(d*w,d*(w+.07)),z+.09)],.015,'cloth')
        tube(k,h.rail(d,-1.1,1.1,-.26,.006),.014,'timber')
    # high stern castle in two steps, low fore castle
    def house(x0,x1,w,z0,z1,c='wood'):
        k.box(x0,-w,z0,x1,w,z1,c); k.box(x0-.015,-w-.015,z1,x1+.015,w+.015,z1+.03,'deck')
        for y in (-w,w): tube(k,[(x0,y,z1+.15),(x1,y,z1+.15)],.013,'timber'); [k.post(x0+(x1-x0)*i/4,y,z1+.15,'timber',.010,z1+.03) for i in range(5)]
    house(-1.12,-.56,.29,.50,.78); house(-1.16,-.84,.26,.80,1.02); house(.66,1.02,.20,.50,.72)
    k.box(-.57,-.05,.50,-.545,.05,.70,'dark'); tube(k,[(-1.17,-.25,1.17),(-1.17,.25,1.17)],.013,'timber')
    for y in (-.13,0,.13): k.box(-1.185,y-.04,.84,-1.155,y+.04,.97,'bronze')                                                                                    # windows of the great cabin
    tube(k,[(-1.17,0,1.05),(-1.22,0,1.25)],.010,'timber'); blob(k,-1.22,0,1.28,.035,.035,.05,'bronze',1,0); rudder(k,-1.22,.62)
    k.slab([(1.02,-.05,.55),(1.34,-.02,.66),(1.34,.02,.66),(1.02,.05,.55)],.04,'timber'); tube(k,[(.98,0,.66),(1.52,0,.98)],[.026,.014],'timber')                     # beak and bowsprit
    k.box(-.20,-.12,.46,.10,.12,.50,'plank'); k.box(-.50,-.10,.46,-.36,.10,.56,'wood')
    def square(x,H,rows,size):
        tube(k,[(x,0,.46),(x,0,H)],[.034,.016],'timber'); at=turn(x,.36)
        for z0,z1,w in rows: sail(k,at,lambda s,t:((s-.5)*(w*1.10-w*.14*t),z0*(1-t)+z1*t),.13*size,(6,12)); tube(k,[at(-w*.53,z1+.01,.03),at(0,z1+.01,.035),at(w*.53,z1+.01,.03)],[.012,.020,.012],'timber')
        k.mesh([(x,0,H),(x,0,H-.10),(x-.24,.04,H-.07),(x-.26,.03,H-.02)],[(0,1,2,3)],'cloth')
        for y in (-1,1): rope(k,(x,0,H-.3),(x-.14,y*.34,.57)); rope(k,(x,0,H-.3),(x+.04,y*.34,.57))
    square(.52,1.86,((.86,1.30,.78),(1.36,1.72,.58)),.9); square(-.08,2.06,((.86,1.40,.92),(1.46,1.90,.68)),1)
    rope(k,(.52,0,1.80),(1.50,0,.97)); rope(k,(-.08,0,2.0),(.52,0,1.3)); lateen(k,-.72,1.72,1.16,.58,(8,13))
SHIPS=dict(
  fishing=(fishing,"small clinker-built fishing boat of weathered oak, open inside with thwarts, brown nets heaped astern and hung over both rails with cork floats, two wicker baskets of silver fish, one small mast with a small undyed linen lugsail, the middle third of the sail is one plain vertical magenta stripe, steering oar at the stern"),
  galley=(galley,"war galley around 1200, long slim oak hull, iron-tipped spur at the bow, nine oars on each side in a rowing frame, benches and a central gangway, a raised archers' deck with notched wooden parapet at the bow and another at the stern, sternpost curling inward, one mast with one square undyed linen sail, the middle third of the sail is one plain vertical magenta stripe, small magenta pennant"),
  fire=(fire,"low Byzantine dromon, black tarred hull, eight oars on each side, long bronze flame siphon with a flared mouth on a trestle at the bow, bronze cauldron and two pump cylinders behind it, shields of smooth plain dark brown leather beside it, small rounded awning of the same plain dark brown leather at the stern, no spots or mottling, twin curved sternposts, one mast with one triangular undyed lateen sail on a long slanting yard, one plain magenta stripe down the sail; no fire, no flame, no smoke"),
  demolition=(demolition,"small old tarred hulk, a tubby worn hull packed with wooden powder barrels in iron hoops, bundles of brushwood kindling tied with rope and tufts of straw, one short mast with a yard from which hangs one small clean new unpatched cloth in plain pure magenta (#FF00FF), steering oar at the stern; nobody aboard, no fire, no smoke"),
  caravel=(caravel,"Portuguese caravel of about 1480, sturdy rounded oak hull with high sides, three small iron guns on each rail, a raised quarterdeck with a railing at the stern, stern rudder, bowsprit, two masts with triangular undyed lateen sails on long slanting yards, the larger in front, one plain magenta stripe down each sail, small magenta pennant"),
  galleass=(galleass,"great Venetian galleass, a large heavy broad oak war galley, eleven long oars on each side below a low plank wall, iron guns between the oars, a round wooden fore castle with five iron guns, iron-tipped spur, square cabin with a small round magenta awning at the stern, stern rudder, two masts with triangular undyed lateen sails on long slanting yards, one plain magenta stripe down each sail"),
  dhow=(dhow,"Swahili trading dhow, long sharp bow raking far forward, low open hull of dark teak planks, small raised deck with a rail at the stern, stern rudder, cargo under a rounded woven palm mat, clay jars, a rolled magenta cloth, one mast with one very large triangular undyed sail on a long slanting yard, one plain magenta stripe down the sail"),
  transport=(transport,"broad medieval cargo ship that carries soldiers and horses, tubby deep oak hull with an open hold, benches, ribs, a barrel, a crate and a bale of straw inside, a plank ramp with cross cleats hoisted over the bow on two ropes, small stern deck with a railing, stern rudder, one mast with one large square undyed linen sail, the middle third of the sail is one plain vertical magenta stripe, small magenta pennant, no guns, no oars"),
  cannon_galleon=(cannon_galleon,"war galleon of about 1570, high oak hull with two decks of iron guns looking out of square gun ports on each side, every port lid plain magenta, high stern castle in two steps with railings, three small bronze-framed cabin windows and a lantern, low fore castle, beak and bowsprit, stern rudder, two masts with two square undyed linen sails each and one plain vertical magenta stripe down the middle of every sail, a small triangular lateen sail at the stern, magenta pennants"))
