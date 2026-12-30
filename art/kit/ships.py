"""The four ships. Local +x is the bow, z=0 the waterline, one unit is the side of a tile; make_ships.py turns them."""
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

SHIPS=dict(
  fishing=(fishing,"small clinker-built fishing boat of weathered oak, open inside with thwarts, brown nets heaped astern and hung over both rails with cork floats, two wicker baskets of silver fish, one small mast with a small undyed linen lugsail, the middle third of the sail is one plain vertical magenta stripe, steering oar at the stern"),
  galley=(galley,"war galley around 1200, long slim oak hull, iron-tipped spur at the bow, nine oars on each side in a rowing frame, benches and a central gangway, a raised archers' deck with notched wooden parapet at the bow and another at the stern, sternpost curling inward, one mast with one square undyed linen sail, the middle third of the sail is one plain vertical magenta stripe, small magenta pennant"),
  fire=(fire,"low Byzantine dromon, black tarred hull, eight oars on each side, long bronze flame siphon with a flared mouth on a trestle at the bow, bronze cauldron and two pump cylinders behind it, shields of smooth plain dark brown leather beside it, small rounded awning of the same plain dark brown leather at the stern, no spots or mottling, twin curved sternposts, one mast with one triangular undyed lateen sail on a long slanting yard, one plain magenta stripe down the sail; no fire, no flame, no smoke"),
  demolition=(demolition,"small old tarred hulk, a tubby worn hull packed with wooden powder barrels in iron hoops, bundles of brushwood kindling tied with rope and tufts of straw, one short mast with a yard from which hangs one small clean new unpatched cloth in plain pure magenta (#FF00FF), steering oar at the stern; nobody aboard, no fire, no smoke"))
