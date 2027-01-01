"""North, west and east Africa around 1200: mud brick with timber studs, flat roofs behind parapets, some coral stone (Berbers, Malians, Ethiopians, Swahili)."""
from yard import *
COL.update(mud=(.50,.32,.18),top=(.40,.27,.16),coral=(.62,.57,.47),palm=(.48,.40,.20),hide=(.40,.27,.15),indigo=(.08,.12,.26),redrock=(.40,.18,.11),carved=(.24,.13,.07))

# --- helpers
WEST=banner
def banner(k,ax,p,*a): WEST(k,ax,p-.1,*a)                # hangs clear of the beam ends
def pin(k,x,y,z0,z1,r,c='mud',n=10): h=z1-z0; lathe(k,x,y,[(z0,r),(z0+h*.55,r*.72),(z0+h*.85,r*.42),(z0+h*.97,r*.2),(z1,.01)],c,n)   # rounded clay pinnacle
def mass(k,x0,y0,x1,y1,z0,z1,c='mud',t=.05,rim=.12,pins=.2):   # walls leaning in a little, flat roof behind a parapet, pinnacles on the corners
    a=[(x0,y0),(x1,y0),(x1,y1),(x0,y1)]; b=[(x0+t,y0+t),(x1-t,y0+t),(x1-t,y1-t),(x0+t,y1-t)]
    k.mesh([(*p,z0) for p in a]+[(*p,z1) for p in b],[(3,2,1,0),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7),(4,5,6,7)],c); X0,Y0,X1,Y1=x0+t,y0+t,x1-t,y1-t; k.box(X0+.05,Y0+.05,z1,X1-.05,Y1-.05,z1+.006,'top')
    if rim:
        for q in ((X0,Y0,X1,Y0+.07),(X0,Y1-.07,X1,Y1),(X0,Y0+.07,X0+.07,Y1-.07),(X1-.07,Y0+.07,X1,Y1-.07)): k.box(q[0],q[1],z1+.001,q[2],q[3],z1+rim,c)
    if pins:
        for x in (X0+.06,X1-.06):
            for y in (Y0+.06,Y1-.06): pin(k,x,y,z1+rim*.6,z1+rim+pins,.085,c)
def studs(k,ax,p,us,zs,l=.13):                          # beam ends standing out of a wall
    for z in zs:
        for u in us: beam(k,(p+.06,u,z) if ax=='x' else (u,p+.06,z),(p-l,u,z) if ax=='x' else (u,p-l,z),.02,'timber')
def spread_(a,b,n): return [a+(b-a)*(i+.5)/n for i in range(n)]
def ribs(k,ax,p,us,z,r=.1,over=.3):                     # half-round buttresses that end above the parapet
    for u in us: pin(k,*((p,u) if ax=='x' else (u,p)),0,z+over,r)
def flat(k,x0,y0,x1,y1,z,c='palm',r=.05,n=2,posts=True):   # flat shade of palm mats on poles
    if posts:
        for i in range(n):
            for a in (0,1): k.post(*((x0+(x1-x0)*i/(n-1),(y0,y1)[a]) if x1-x0>=y1-y0 else ((x0,x1)[a],y0+(y1-y0)*i/(n-1))),z-.05,r=r*.8)
    for u in (y0,y1): beam(k,(x0-.1,u,z-.05),(x1+.1,u,z-.05),.03)
    k.box(x0-.13,y0-.13,z-.02,x1+.13,y1+.13,z+.05,c)
def slot(k,ax,p,u,z,w=.09,h=.17): k.box(*((p-.02,u-w/2,z,p+.05,u+w/2,z+h) if ax=='x' else (u-w/2,p-.02,z,u+w/2,p+.05,z+h)),'dark')
def lowwall(k,x0,y0,x1,y1,h=.32,c='mud'):               # yard wall with a rounded crest
    k.box(x0,y0,0,x1,y1,h,c)
    m=(x0+x1)/2 if x1-x0<y1-y0 else (y0+y1)/2; f=(lambda u:(m,u,h)) if x1-x0<y1-y0 else (lambda u:(u,m,h)); a,b=(y0,y1) if x1-x0<y1-y0 else (x0,x1); disc_log(k,f(a),f(b),min(x1-x0,y1-y0)/2,c,10)
def granary(k,x,y,r=.3,h=.62,cap=True):                 # clay store on stones under a straw cap
    for i in range(4): t=math.pi/2*(i+.5); cyl(k,x+r*.7*math.cos(t),y+r*.7*math.sin(t),0,.12,.07,.06,'stone',7)
    lathe(k,x,y,[(.12,r*.75),(.12+h*.4,r),(.12+h*.85,r*.92),(.12+h,r*.7)],'mud',18)
    if cap: lathe(k,x,y,[(.06+h,r*1.3),(.12+h,r*1.3),(.12+h+r*.9,.05),(.18+h+r*.9,.02)],'straw',18)
def kraal(k,a,b,h=.32):                                 # fence of upright sticks
    d=V(b)-V(a); n=round(d.length/.085)
    for i in range(n+1): p=V(a)+d*i/n; k.post(p.x,p.y,h+.04*((i*3)%5-2)/2,'wood',.02)
    beam(k,(*a,h*.6),(*b,h*.6),.016,'wood')

# --- big ones
def town_center(k):
    # broad two-storey hall, three towers with studs on the sunlit front, gallery on the shaded one
    mass(k,1.0,1.25,3.85,3.85,0,1.25); mass(k,1.55,1.75,3.6,3.6,1.25,1.95)
    for y,h,r in ((1.55,1.95,.34),(2.55,2.75,.42),(3.55,1.95,.34)):
        lathe(k,.95,y,[(0,r*1.45),(h*.5,r*1.2),(h*.85,r*1.0)],'mud',4,.5); lathe(k,.95,y,[(h*.85,r*.95),(h*1.0,r*.6),(h*1.1,r*.3),(h*1.16,.02)],'mud',10); 
        w=r*1.0
        for z in [h*.3,h*.48,h*.66,h*.8]: 
            q=r*(1.45-.5*z/h)*.707
            for u in (y-w*.45,y,y+w*.45): beam(k,(.95-q+.05,u,z),(.95-q-.14,u,z),.02)
    door(k,'x',.50,2.55,.34,.55); studs(k,'x',1.03,[1.95,2.12,2.98,3.15],(.55,1.0)); slot(k,'x',1.03,2.05,.72); slot(k,'x',1.03,3.06,.72)
    # gallery
    for x in (1.35,2.15,2.95,3.75): k.box(x-.08,.4,0,x+.08,.56,.68,'mud')
    k.box(1.2,.36,.68,3.88,1.3,.74,'timber'); k.box(1.17,.33,.74,3.9,1.32,.86,'mud'); k.box(1.24,.4,.861,3.83,1.3,.865,'top'); studs(k,'y',.36,spread_(1.25,3.85,11),(.71,),.1); door(k,'y',1.26,2.55,.36,.56)
    ribs(k,'y',1.32,[1.75,2.4,3.05,3.7],1.25,.11); studs(k,'y',1.8,spread_(1.7,3.5,8),(1.62,),.13)
    for u in (2.05,2.6,3.15): slot(k,'y',1.78,u,1.72,.1,.14)
    for x,y,c in ((1.7,.8,'red'),(2.0,.85,'veg'),(2.5,.62,'straw'),(3.3,.8,'red')): basket(k,x,y,c)
    pots(k,((3.45,.65,.34),(3.6,.9,.28)))
    # entry court at the near corner: low wall, shade, jars
    lowwall(k,.12,.12,.24,1.15); lowwall(k,.24,.12,.5,.24); lowwall(k,.95,.12,1.6,.24); pots(k,((.42,.9,.34),(.5,.6,.26),(.72,1.0,.3)),'redrock')

    banner(k,'x',.41,2.55,1.0,1.65,.3); banner(k,'y',1.2,3.38,.89,1.22,.34); flag(k,.6,.42,1.75,.34,.6)
def castle(k):
    # coral and mud fortress: battered curtain, corner towers, tall stepped keep bristling with beams
    H=1.0
    for q in ((.35,.4,.7,1.5),(.35,2.5,.7,3.6),(.4,.35,3.6,.7),(3.3,.4,3.65,3.6),(.4,3.3,3.6,3.65)): mass(k,*q,0,H,'mud',.04,0,0); 
    def crest(k,a,b,d,e,z): k.box(a,b,z,d,e,z+.09,'mud'); pin(k,(a+d)/2,(b+e)/2,z+.07,z+.24,.055)
    for q in ((.39,.45,.66,1.5),(.39,2.5,.66,3.55),(.45,.39,3.55,.66),(3.34,.45,3.61,3.55),(.45,3.34,3.55,3.61)): merlon_row(k,*q,H,'mud',.26,.06,top=crest)
    for x,y in ((.5,3.5),(3.5,3.5),(3.5,.5),(.5,.5)):
        mass(k,x-.45,y-.45,x+.45,y+.45,0,.5,'coral',.03,0,0); mass(k,x-.42,y-.42,x+.42,y+.42,.5,1.55,'mud',.07,.12,.26); studs(k,'y',y-.4,(x-.22,x,x+.22),(.8,1.15,1.42),.12); studs(k,'x',x-.4,(y-.22,y,y+.22),(.8,1.15,1.42),.12)
    # gate, a real passage between two buttress towers
    for y in (1.5,2.3): mass(k,.1,y,.85,y+.28,0,1.3,'mud',.03,0,0); pin(k,.3,y+.14,1.2,1.75,.13)
    k.box(.16,1.75,.72,.8,2.33,1.3,'mud'); studs(k,'x',.12,(1.64,2.44),(.5,.8,1.1)); k.box(.12,1.76,.68,.8,2.32,.75,'timber'); merlon_row(k,.16,1.75,.8,2.33,1.3,'mud',.2,.06,top=crest); banner(k,'x',.16,2.04,.8,1.25,.36)
    # keep
    mass(k,1.35,1.35,3.1,3.1,0,1.6,'mud',.08,.1,.3); mass(k,1.6,1.6,2.88,2.88,1.6,2.45,'mud',.06,.1,.3); mass(k,1.9,1.9,2.6,2.6,2.45,2.95,'mud',.05,.09,.24)
    for z in (.95,1.3): studs(k,'y',1.42,spread_(1.45,3.0,7),(z,)); studs(k,'x',1.42,spread_(1.45,3.0,7),(z,))
    studs(k,'y',1.64,spread_(1.68,2.8,5),(1.95,2.28)); studs(k,'x',1.64,spread_(1.68,2.8,5),(1.95,2.28))
    for u in (1.95,2.5): slot(k,'y',1.61,u,2.05); slot(k,'x',1.61,u,2.05)
    ribs(k,'y',1.38,(1.75,2.7),1.6,.12); ribs(k,'x',1.38,(1.75,2.7),1.6,.12); banner(k,'y',1.35,2.22,.75,1.5,.32); banner(k,'x',1.35,2.22,1.05,1.55,.3)
def hutround(k,x,y,r,h,rh,c='mud',straw='straw'):       # round clay house under a straw cone
    lathe(k,x,y,[(0,r*1.04),(h,r)],c,24); lathe(k,x,y,[(h-.1,r*1.32),(h-.02,r*1.34),(h+rh*.5,r*.66),(h+rh,.07),(h+rh+.12,.03)],straw,24)
def town_center0(k):
    # council house under a great straw cone, open palaver shade, granaries, look-out platform
    hutround(k,2.6,2.6,1.05,.75,1.4); t=math.radians(225)
    for a in (-1,1): beam(k,(2.6-1.3*.95+a*.17,2.6-.42+a*-.17,0),(2.6-1.3*.95+a*.17,2.6-.42-a*.17,.62),.035)
    k.box(1.52,2.18,0,1.68,2.55,.6,'timber'); k.box(1.5,2.22,0,1.6,2.51,.54,'dark')
    hutround(k,.72,3.2,.48,.5,.75); k.box(.22,3.08,0,.32,3.34,.44,'dark')
    flat(k,2.35,.35,3.7,1.15,.62,n=3); k.box(2.6,.6,0,3.4,.8,.16,'wood'); pots(k,((2.55,.98,.3),(3.55,.95,.26)),'redrock')
    for a in (.4,1.15):
        for b in (.4,1.15): beam(k,(a+(-.06 if a<.7 else .06),b+(-.06 if b<.7 else .06),0),(a,b,2.15),.045,'wood')
    for z in (.7,): k.box(.32,.35,z,1.23,.39,z+.05,'wood'); k.box(.35,.4,z,.39,1.23,z+.05,'wood')
    k.box(.25,.25,1.35,1.3,1.3,1.43,'plank'); k.box(.28,.28,1.431,1.27,.32,1.72,'palm'); k.box(.28,.32,1.431,.32,1.27,1.72,'palm'); k.box(.2,.2,2.1,1.35,1.35,2.2,'palm'); ladder(k,(.02,.6,0),(.25,.6,1.45)); banner(k,'y',.24,.78,.8,1.4,.32)
    granary(k,.55,2.05,.3,.6); granary(k,1.75,.62,.27,.55); pots(k,((1.25,1.85,.32),(1.2,1.6,.26)),'redrock'); kraal(k,(.1,1.5),(.1,3.75)); kraal(k,(1.45,.1),(2.15,.1)); banner(k,'x',1.44,2.78,.2,.62,.2)

# --- army
def barracks(k):                                        # two-storey range on the right, watch tower at the back, walled drill yard
    mass(k,1.85,.2,2.88,2.88,0,1.15,'mud',.05,.12,.24); mass(k,.95,2.05,1.9,2.88,0,.75,'mud',.04,.1,0); mass(k,.12,1.95,1.02,2.85,0,1.95,'mud',.12,.12,.3)
    studs(k,'x',1.89,spread_(.35,1.95,6),(.62,.98)); studs(k,'y',.24,spread_(1.95,2.78,4),(.62,.98)); studs(k,'x',.2,spread_(2.1,2.7,3),(.75,1.15,1.55)); studs(k,'y',2.03,spread_(.3,.86,3),(.75,1.15,1.55))
    for u in (.55,1.1,1.65): slot(k,'x',1.87,u,.75)
    door(k,'x',1.86,.85,.28,.5); door(k,'x',.14,2.4,.28,.5); door(k,'y',2.06,1.45,.28,.48); slot(k,'x',.2,2.4,1.72,.1,.14); slot(k,'y',2.05,.57,1.72,.1,.14)

    lowwall(k,.1,.1,.22,1.9); lowwall(k,.22,.1,.8,.22); lowwall(k,1.3,.1,1.85,.22); pin(k,.8,.16,0,.62,.1); pin(k,1.3,.16,0,.62,.1)
    dummy(k,.65,1.35); dummy(k,.62,.72); dummy(k,1.15,.75); rack(k,1.5,.95,1.6)
    for i,y in enumerate((1.35,1.55)): k.box(1.82,y-.08,.1,1.86,y+.08,.5,('hide','linen')[i])
    banner(k,'y',.17,2.37,.55,1.12,.28); banner(k,'x',.16,2.4,.85,1.6,.28)
def barracks0(k):                                       # round houses inside a fence of sticks
    hutround(k,2.2,2.2,.6,.6,.95); k.box(1.56,2.08,0,1.66,2.36,.5,'dark'); hutround(k,.85,2.35,.45,.48,.7); k.box(.36,2.24,0,.46,2.48,.42,'dark')
    flat(k,1.9,.45,2.75,1.15,.55); rack(k,2.3,.5,1.1,5,.5); dummy(k,.7,.75); dummy(k,1.25,.65); dummy(k,.8,1.3)
    kraal(k,(.1,.1),(.1,2.8),.36); kraal(k,(.1,.1),(1.2,.1),.36); kraal(k,(1.7,.1),(2.88,.1),.36); 
    for i in range(3): disc(k,(1.45,1.35+i*.13,.14),'x',.13,.02,('hide','linen','red')[i])
    flag(k,1.7,.14,1.2); flag(k,.5,1.72,1.35)
def archery_range(k):                                   # long low range with a pillared front
    mass(k,.2,2.25,2.88,2.88,0,.95,'mud',.04,.12,.22); 
    for x in (.3,.95,1.6,2.25,2.8): k.box(x-.06,1.78,0,x+.06,1.9,.66,'mud')
    k.box(.2,1.74,.66,2.9,2.3,.72,'timber'); k.box(.18,1.72,.72,2.92,2.3,.8,'mud'); studs(k,'y',1.76,spread_(.3,2.85,10),(.69,),.09); door(k,'y',2.26,1.27,.28,.5); slot(k,'y',2.26,1.95,.38,.12,.16); studs(k,'x',.22,(2.4,2.57,2.74),(.45,.8))
    butts(k); lowwall(k,2.78,.1,2.9,1.6); lowwall(k,1.6,.1,2.78,.22); lowwall(k,.1,.1,.75,.22); pin(k,.75,.16,0,.55,.1); pin(k,1.6,.16,0,.55,.1); pots(k,((.55,1.95,.3),),'redrock'); banner(k,'y',1.7,2.58,.3,.63,.26); flag(k,.3,1.4,1.15)
def stable(k):                                          # stalls under a mud roof on pillars, domed fodder store
    k.box(2.75,.25,0,2.87,2.87,.75,'mud'); k.box(1.0,2.75,0,2.75,2.87,.75,'mud')
    for y in (.3,.95,1.6): k.box(1.88,y-.06,0,2.0,y+.06,.68,'mud'); k.box(2.0,y-.03,0,2.75,y+.03,.45,'mud')
    for x in (1.1,1.88): k.box(x-.06,2.0,0,x+.06,2.12,.68,'mud')
    k.box(1.82,.2,.68,2.88,2.88,.78,'mud'); k.box(1.0,1.94,.68,1.82,2.88,.78,'mud'); k.box(1.88,.26,.781,2.82,2.82,.785,'top'); k.box(1.06,2.0,.781,1.88,2.82,.785,'top'); studs(k,'x',1.84,spread_(.25,1.9,7),(.72,),.1); studs(k,'y',1.96,spread_(1.05,1.8,3),(.72,),.1)
    for x,y in ((1.88,.26),(2.8,.26),(1.06,2.0)): pin(k,x,y,.76,1.1,.07)
    lathe(k,.55,2.35,[(0,.42),(.4,.42),(.75,.33),(.98,.18),(1.08,.03)],'mud',20); k.box(.1,2.22,0,.18,2.48,.5,'dark'); studs(k,'x',.2,(2.2,2.5),(.62,),.1)
    horse(k,1.25,1.0); trough(k,.4,.5,.62,1.2); cyl(k,.6,1.6,0,.2,.25,.17,'straw',10); cyl(k,.6,1.6,.201,.36,.17,.02,'straw',10)
    lowwall(k,.1,.1,.22,1.8,.28); lowwall(k,.22,.1,1.0,.22,.28); lowwall(k,1.5,.1,2.8,.22,.28); banner(k,'x',1.8,1.28,.15,.62,.24); flag(k,1.5,.32,1.25)
def siege_workshop(k):                                  # wide shade of mats on heavy trunks beside a mud store
    mass(k,.15,1.9,.85,2.88,0,1.0,'mud',.05,.12,.22); studs(k,'x',.18,spread_(2.0,2.8,3),(.55,.85)); studs(k,'y',1.93,(.35,.65),(.55,.85)); door(k,'y',1.9,.5,.28,.5)
    for x in (1.1,1.95,2.8):
        for y in (1.75,2.8): k.post(x,y,.95,r=.06)
    for y in (1.75,2.8): beam(k,(1.0,y,.97),(2.92,y,.97),.045)
    for x in (1.1,1.5,1.95,2.4,2.8): beam(k,(x,1.62,1.04),(x,2.92,1.04),.03)
    k.box(.98,1.6,1.07,2.92,2.92,1.15,'palm'); logs(k,1.3,2.1,2.3,3,.14); beams(k,2.3,2.0,4,.45)
    catapult(k); heap(k,2.55,1.0,.24,.22,'rock',7); beams(k,2.3,.25); wheel(k,(.1,1.6,.24),'x',.23,w=.028); banner(k,'x',.13,2.4,.4,.95,.26); flag(k,2.92,1.45,1.3)
# --- trade and faith
def blacksmith(k):
    mass(k,1.35,1.45,2.88,2.88,0,.9,'mud',.05,.12,.22); studs(k,'y',1.5,spread_(1.5,2.8,5),(.75,)); studs(k,'x',1.39,spread_(1.6,2.8,4),(.75,)); door(k,'y',1.46,2.45,.3,.52)
    lathe(k,.7,2.2,[(0,.5),(.5,.42),(1.1,.27),(1.75,.2),(1.85,.24),(1.95,.22)],'mud',20); lathe(k,.7,2.2,[(1.951,.15),(1.955,.15)],'dark',12); k.box(.18,2.02,.1,.32,2.38,.46,'dark'); k.box(.16,2.08,.1,.3,2.32,.22,'fire')
    flat(k,1.4,.45,2.75,1.2,.66,n=3); anvil(k,1.75,.75); pots(k,((2.4,.7,.32),),'redrock'); heap(k,.42,1.35,.28,.2,'coal',9); heap(k,.75,1.15,.2,.16,'ore',6,3)
    for i in range(3): k.box(.2,.6+i*.1,0,.75,.66+i*.1,.06,'iron')
    lowwall(k,.1,.1,.22,.95,.26); lowwall(k,.22,.1,.95,.22,.26)
    flag(k,1.15,.35,1.3); flag(k,2.92,.35,1.2)
def market(k):                                          # vaulted trading hall and mat-shaded stalls
    for x in (1.35,2.05,2.75):
        for y in (1.45,2.78): k.box(x-.08,y-.08,0,x+.08,y+.08,.8,'mud')
    for x in (1.35,2.75): k.box(x-.08,2.03,0,x+.08,2.19,.8,'mud')
    k.box(1.22,1.33,.8,2.88,2.9,.86,'timber'); mass(k,1.2,1.3,2.9,2.92,.86,1.05,'mud',.02,.1,.26); mass(k,1.65,1.75,2.45,2.48,1.05,1.45,'mud',.04,.08,.22); studs(k,'y',1.32,spread_(1.25,2.85,7),(.95,),.1); studs(k,'x',1.22,spread_(1.4,2.85,6),(.95,),.1); slot(k,'y',1.76,2.05,1.2,.2,.14)
    k.box(1.6,1.8,0,2.4,2.2,.28,'plank'); pots(k,((2.5,2.5,.34),(2.2,2.55,.3),(1.6,2.55,.36)))
    stall(k,.18,.95,.75,.85,'x','cloth',('red','straw')); stall(k,.18,2.02,.75,.82,'x','palm',('straw','white'))
    stall(k,1.05,.18,.85,.75,'y','palm',('white','red')); stall(k,2.05,.18,.8,.75,'y','cloth',('straw','veg'))
    pots(k,((.45,.5,.38),(.72,.62,.3),(.6,.3,.26),(.3,.75,.24)),'redrock'); 
    for i in range(3): k.box(.95+.0,1.12+i*.09,0,1.12,1.19+i*.09,.16,'white')
def monastery(k):                                       # mosque: prayer hall, one great studded tower, court with an arcade
    mass(k,1.0,1.75,2.88,2.88,0,.95,'mud',.05,.12,0); ribs(k,'y',1.8,(1.2,1.65,2.1,2.55),.95,.09); ribs(k,'x',1.05,(2.05,2.45,2.8),.95,.08,.26)
    lathe(k,.72,2.35,[(0,.72),(.9,.58),(1.75,.45)],'mud',4,.5); lathe(k,.72,2.35,[(1.7,.42),(2.1,.3),(2.45,.15),(2.6,.03)],'mud',12)
    for z,q in ((.5,.64),(.85,.58),(1.2,.53),(1.55,.47)):
        for u in (-.24,0,.24): beam(k,(.72-q*.707+.05,2.35+u,z),(.72-q*.707-.14,2.35+u,z),.02); beam(k,(.72+u,2.35-q*.707+.05,z),(.72+u,2.35-q*.707-.14,z),.02)
    door(k,'x',.24,2.35,.26,.36); lathe(k,.72,2.35,[(2.58,.04),(2.64,.06),(2.7,.04),(2.78,.01)],'white',10)
    # arcade of the court on the right
    for y in (.3,.85,1.4): k.box(2.1,y-.07,0,2.22,y+.07,.6,'mud')
    k.box(2.78,.2,0,2.88,1.75,.6,'mud'); k.box(2.05,.18,.6,2.9,1.78,.7,'mud'); k.box(2.1,.24,.701,2.84,1.74,.705,'top'); studs(k,'x',2.07,spread_(.2,1.7,6),(.65,),.09)
    for y in (.24,.98): pin(k,2.12,y,.68,.98,.07)
    lowwall(k,.1,.1,.22,1.7); lowwall(k,.22,.1,.85,.22); lowwall(k,1.35,.1,2.05,.22); 
    for x in (.85,1.35): pin(k,x,.16,0,.85,.12)
    k.box(.85,.1,.5,1.35,.22,.6,'mud'); cyl(k,1.1,1.0,0,.22,.22,.2,'coral',16); cyl(k,1.1,1.0,.221,.225,.14,.14,'dark',14); pots(k,((.8,.8,.24),(1.4,1.2,.24)),'redrock')
    banner(k,'y',1.78,1.875,.3,.85,.24); flag(k,.45,.6,1.2)
def ethiopian(k):                                       # church hewn from one block of red rock, standing in its pit's cut stones
    k.box(.7,.7,0,2.7,2.7,.1,'redrock'); k.box(.8,.8,.1,2.6,2.6,.2,'redrock')
    X=lambda x0,x1,y0,y1,z0,z1,c='redrock':k.box(x0,y0,z0,x1,y1,z1,c)
    X(1.35,2.05,.9,2.5,.2,1.6); X(.9,2.5,1.35,2.05,.2,1.6)
    for z in (.7,1.15,1.5): X(1.32,2.08,.87,2.53,z,z+.06); X(.87,2.53,1.32,2.08,z,z+.06)
    # nested crosses on the flat roof
    for i,(a,w) in enumerate(((.72,.3),(.5,.19),(.28,.08))):
        z=1.6+i*.05; X(1.7-w,1.7+w,1.7-a,1.7+a,z,z+.05); X(1.7-a,1.7+a,1.7-w,1.7+w,z+.001,z+.051)
    door(k,'x',.9,1.7,.26,.44,.2); door(k,'y',.9,1.7,.26,.44,.2)
    for u in (1.5,1.9): 
        for z in (.85,1.27): slot(k,'x',.9,u,z,.11,.15); slot(k,'y',.9,u,z,.11,.15)
    for u in (1.12,2.28): slot(k,'x',1.35,u,.8,.11,.18); slot(k,'y',1.35,u,.8,.11,.18)
    for i in range(3): k.box(.7-.1*(i+1),1.5,0,.7-.1*i,1.9,.1-.03*i,'redrock')
    # broken rock rim behind, monks' round house, wall, beds
    q=[(2.75,.6),(2.92,.5),(2.92,2.92),(.6,2.92),(.7,2.75),(2.75,2.75)]
    k.mesh([(*p,0) for p in q]+[(*p,h) for p,h in zip(q,(.35,.4,.85,.45,.4,.75))],[tuple(range(6))[::-1],tuple(range(6,12))]+[(i,(i+1)%6,6+(i+1)%6,6+i) for i in range(6)],'redrock')
    hutround(k,.5,2.35,.33,.42,.55); k.box(.13,2.26,0,.2,2.46,.36,'dark'); lowwall(k,.1,.1,.2,1.7,.26,'rock'); lowwall(k,.2,.1,1.3,.2,.26,'rock'); lowwall(k,1.8,.1,2.7,.2,.26,'rock')
    banner(k,'x',.86,1.7,.72,1.12,.2); banner(k,'y',.86,1.7,.72,1.12,.2); flag(k,.45,.5,1.3)
def pasture(k):
    H=.34
    for a,b in (((.08,.08),(1.2,.08)),((1.7,.08),(2.92,.08)),((.08,.08),(.08,2.92)),((.08,2.92),(2.92,2.92)),((2.92,.08),(2.92,2.92))): kraal(k,a,b,H)
    k.post(1.2,.08,.5,'wood',.035); k.post(1.7,.08,.5,'wood',.035); hutround(k,2.25,2.3,.42,.5,.62); k.box(1.79,2.15,0,1.88,2.45,.44,'dark'); granary(k,.6,2.35,.28,.5); trough(k,.9,.9,1.45,1.12)
    cyl(k,1.3,2.45,0,.2,.24,.16,'straw',10); cyl(k,1.3,2.45,.201,.34,.16,.02,'straw',10); flag(k,2.85,.16,.95)
def dock(k):
    Z=.36; deck(k,Z); mass(k,1.7,1.9,2.82,2.82,Z,Z+.75,'coral',.03,.1,.16); door(k,'x',1.7,2.36,.3,.52,Z); slot(k,'y',1.92,2.0,Z+.3,.13,.2); studs(k,'y',1.93,spread_(1.8,2.75,5),(Z+.66,),.1); studs(k,'x',1.73,spread_(2.0,2.75,4),(Z+.66,),.1); banner(k,'y',1.9,2.5,Z+.12,Z+.58,.24)
    crane(k); nets(k,1.25,1.85,1.4); pots(k,((2.6,1.4,.34),(2.38,1.5,.3),(2.6,1.65,.3)),'red',Z); k.box(2.2,.55,Z,2.42,.8,Z+.22,'plank'); basket(k,1.95,.8,'white',.11,.13,Z); flag(k,2.8,1.2,1.45,z=Z); logs(k,1.15,1.6,2.62,2,.1,z=Z)
# --- homes
def hut0(k):
    hutround(k,1.2,1.2,.55,.5,.85); k.box(.61,1.08,0,.7,1.34,.44,'dark'); granary(k,1.65,.42,.2,.38); pots(k,((.45,.75,.24),(.4,1.75,.28)),'redrock'); kraal(k,(.08,.1),(1.1,.1),.28); kraal(k,(.08,.1),(.08,1.88),.28); flag(k,.9,.35,.85,.22,.34)
def hut1(k):                                            # low mud box, mat shade in front
    mass(k,.65,.95,1.88,1.88,0,.55,'mud',.04,.08,0); studs(k,'x',.67,spread_(1.05,1.8,4),(.46,),.1); studs(k,'y',.97,spread_(.75,1.8,5),(.46,),.1); door(k,'y',.95,1.05,.26,.4); slot(k,'x',.67,1.42,.26)
    flat(k,.95,.3,1.75,.85,.44,r=.04); logs(k,1.3,1.7,.45,2,.1); pots(k,((.4,1.2,.28),(.42,1.5,.24)),'redrock'); kraal(k,(.08,.1),(.8,.1),.26); kraal(k,(.08,.1),(.08,1.8),.26); 
    beam(k,(.45,.7,0),(.45,.7,.55),.018,'wood'); beam(k,(.45,.2,0),(.45,.2,.55),.018,'wood'); beam(k,(.45,.17,.53),(.45,.73,.53),.012,'linen'); k.box(.44,.3,.2,.46,.6,.52,'cloth')
def house0(k):                                          # family house of two heights with a roof terrace
    mass(k,.55,.75,1.88,1.88,0,.7,'mud',.04,.1,.15); mass(k,1.05,1.15,1.85,1.85,.7,1.25,'mud',.04,.09,.17); studs(k,'x',.57,spread_(.85,1.8,4),(.58,)); studs(k,'y',.77,spread_(.65,1.8,5),(.58,)); studs(k,'y',1.17,spread_(1.12,1.8,3),(1.1,)); studs(k,'x',1.07,spread_(1.2,1.8,3),(1.1,))
    door(k,'x',.55,1.35,.26,.44); slot(k,'y',.75,.9,.3); slot(k,'y',.75,1.55,.3); slot(k,'y',1.15,1.45,.88); door(k,'x',1.05,1.6,.2,.32,.71); ladder(k,(.35,.95,0),(.58,.95,.82),(0,.15),6)
    pots(k,((.32,1.65,.28),(1.6,.5,.26),(1.8,.55,.22)),'redrock'); lowwall(k,.08,.08,.17,1.88,.22); lowwall(k,.17,.08,.9,.17,.22); banner(k,'y',.73,1.22,.12,.5,.22)
def house1(k):                                          # coral stone town house, carved door, pillared top floor
    mass(k,.45,.45,1.88,1.88,0,1.05,'coral',.02,.08,0); k.box(.9,.9,1.05,1.84,1.84,1.5,'coral'); k.box(.82,.82,1.5,1.9,1.9,1.57,'timber'); mass(k,.8,.8,1.92,1.92,1.57,1.6,'coral',.01,.07,.1)
    for u in (.58,.86,1.14,1.42,1.7): k.box(u-.03,.46,1.05,u+.03,.52,1.32,'timber'); k.box(.46,u-.03,1.05,.52,u+.03,1.32,'timber')
    k.box(.42,.42,1.32,.9,1.86,1.38,'palm'); k.box(.9,.42,1.32,1.86,.9,1.38,'palm')
    door(k,'x',.45,1.15,.3,.52,c='carved'); studs(k,'x',.47,spread_(.55,1.8,6),(.92,),.08); studs(k,'y',.47,spread_(.55,1.8,6),(.92,),.08); k.box(.26,.95,0,.45,1.35,.08,'coral')
    for u in (.85,1.5): slot(k,'y',.45,u,.45,.14,.24)
    slot(k,'x',.45,1.62,.45,.14,.24); slot(k,'x',.45,.7,.45,.14,.24); banner(k,'y',.43,1.18,.3,.82,.22); pots(k,((.25,1.7,.28),(1.45,.25,.26),(1.7,.22,.3))); lowwall(k,.08,.08,.17,.7,.2,'coral'); lowwall(k,.17,.08,.9,.17,.2,'coral')
# --- work
def mill(k):                                            # ox mill: stones turned by a long pole, granaries, shade
    cyl(k,.72,.72,0,.2,.42,.4,'coral',20); cyl(k,.72,.72,.201,.34,.24,.24,'rock',18); k.post(.72,.72,.62,r=.04,z=.34); beam(k,(.72,.72,.55),(.72,.02,.42),.028,'wood'); beam(k,(.72,.72,.55),(1.25,.72,.55),.028,'wood')
    granary(k,1.5,1.5,.38,.85); granary(k,.62,1.6,.32,.62); mass(k,1.35,.35,1.9,.95,0,.55,'mud',.03,.08,.12); studs(k,'x',1.36,(.5,.65,.8),(.45,),.08); door(k,'x',1.35,.65,.2,.36)
    for x,y in ((1.08,1.15),(1.1,1.35)): cyl(k,x,y,0,.2,.09,.05,'linen',8)
    basket(k,.25,1.2,'straw'); basket(k,1.1,.2,'straw'); flag(k,.18,.3,1.05); banner(k,'y',.33,1.62,.12,.44,.2)
def lumber_camp(k):
    flat(k,.35,.75,1.75,1.7,.78,n=3,r=.06); logs(k,.4,1.6,1.05,4,.15); k.box(.28,1.35,.15,.31,1.6,.6,'cloth'); sawing(k,.8,1.85,.3); beam(k,(1.25,.14,.33),(1.25,.48,.42),.012,'iron'); cyl(k,.2,.95,0,.16,.1,.09,'wood',10); beam(k,(.2,.95,.17),(.2,.75,.42),.014,'wood'); logs(k,.25,.7,.2,2,.12); flag(k,1.9,.6,1.15)
def mining_camp(k):                                     # open salt and gold pit: shaft in a low ochre hill, mat shade, slabs
    q=[(.95,1.05),(1.9,1.0),(1.92,1.92),(.9,1.9)]
    k.mesh([(*p,0) for p in q]+[(1.12,1.22,.6),(1.7,1.25,.82),(1.68,1.75,.95),(1.1,1.72,.7)],[(3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)],'redrock')
    for y in (1.28,1.72): k.post(.88,y,.58,r=.04)
    k.box(.82,1.2,.58,.96,1.8,.65,'timber'); k.box(.88,1.32,0,1.02,1.68,.58,'dark'); flat(k,1.05,.3,1.8,.85,.58,r=.045); heap(k,1.4,.58,.24,.24,'ore',7,2)
    basket(k,.3,.5,'ore'); basket(k,.58,.62,'ore'); basket(k,.6,.32,'ore'); picks(k,.85,.3); heap(k,.4,1.72,.24,.24,'ore',8,5)
    for i in range(3): k.box(.2+i*.12,.95,0,.28+i*.12,1.3,.26,'white')
    flag(k,.15,.14,1.0)
def tower(k):
    mass(k,.1,.1,.9,.9,0,.5,'coral',.03,0,0); mass(k,.13,.13,.87,.87,.5,1.7,'mud',.08,.12,.26); studs(k,'x',.2,(.3,.5,.7),(.8,1.15,1.5),.12); studs(k,'y',.2,(.3,.5,.7),(.8,1.15,1.5),.12); slot(k,'y',.16,.4,1.28,.07,.16); slot(k,'x',.16,.6,1.28,.07,.16); door(k,'x',.1,.5,.24,.42); banner(k,'y',.13,.6,.62,1.12,.2); banner(k,'x',.12,.4,.66,1.12,.2)

STYLE="Country: West African river towns and the Swahili coast around 1200. Smooth hand-plastered mud brick of dull dusty grey-brown earth, dry and sun-bleached, low saturation, never orange, with fine cracks, rain streaks and soft worn edges, walls leaning in slightly, rounded buttresses that end in soft clay cones above the parapet, bundles of dark palm-wood beam ends standing out of the walls in rows, flat roofs of packed clay behind parapets, shades of woven palm mats on crooked poles, rough pale grey coral stone where the guide is pale. Dark openings are deep doorways or carved dark wooden doors. No roof tiles, no domes, no brick bands, no arches, no plants growing on walls, no writing"
SHEETS=dict(
  africa_town_center=[("africa_town_center",town_center,4,"great assembly palace of a trading city: broad two-storey mud-brick hall with stepped flat roofs, three tapering towers with rows of beam ends and rounded clay tops on the sunlit front, the middle one tallest with a dark doorway, pillared gallery with a flat clay roof on the other front with baskets of fruit and grain and clay jars, low rounded yard wall at the near corner")],
  africa_castle=[("africa_castle",castle,4,"royal mud-brick fortress: leaning curtain walls crowned with rows of small rounded clay cones, four square corner towers on coral stone feet, gate between two buttress towers with a dark open passage, tall stepped keep of three storeys bristling with beam ends; the gate passage is a real transparent hole; all wall tops and tower tops are solid clay")],
  africa_town_center0=[("africa_town_center0",town_center0,4,"early village meeting place: large round clay council house under a great steep straw cone roof, a small round house, open palaver shade of palm mats on poles with a long bench, lookout platform on four trunks with mat walls and a ladder, two clay granaries on stones under straw caps, clay jars, fence of upright sticks")],
  africa_army=[("africa_barracks",barracks,3,"barracks: two-storey mud-brick range with rows of beam ends, tall leaning watch tower with clay pinnacles, low wing, walled drill yard with straw training dummies, a rack of spears and hide shields, low rounded yard wall; the yard is open and transparent"),
    ("africa_archery_range",archery_range,3,"archery range: long low mud-brick hall with a pillared open front gallery under a flat clay roof, open transparent yard with three round straw targets on wooden easels (plain straw with a pale ring and a dull red centre), bow stand, basket of arrows, low rounded yard wall"),
    ("africa_stable",stable,3,"stable: L-shaped row of open stalls with clay partitions under a flat clay roof on clay pillars, beehive-shaped clay fodder store, one brown horse standing in the open transparent yard, water trough, heap of hay, low rounded yard wall"),
    ("africa_siege_workshop",siege_workshop,3,"siege workshop: wide open shade of woven palm mats on heavy trunks beside a small mud-brick store, half-built wooden catapult on wheels in front of it, squared beams, trunks, a spare wheel, stone shot; the shade and the yard are open and transparent")],
  africa_trade=[("africa_barracks0",barracks0,3,"early barracks: two round clay houses under steep straw cone roofs, open palm mat shade over a rack of spears, straw training dummies, round hide shields, fence of upright sticks; open transparent yard"),
    ("africa_blacksmith",blacksmith,3,"blacksmith's forge: tall bottle-shaped clay smelting furnace with a dull ember glow at its mouth, soot around the top, mud-brick house with a flat roof, open shade of palm mats on poles with an iron anvil on a stump, clay water jar, charcoal heap, ore, iron bars, low rounded yard wall"),
    ("africa_market",market,3,"market: open mud-brick trading hall on square clay pillars with stepped flat roof and clay pinnacles, four stalls, two with pure magenta cloth awnings and two with woven palm mats, no stripes, baskets of grain, peppers, dates and white salt, tall clay jars, white salt slabs"),
    ("africa_monastery",monastery,3,"small mud-brick mosque: prayer hall with rounded buttresses ending in clay cones, one great tapering tower with rows of beam ends, a rounded top and an ostrich egg on its tip, open pillared arcade on the right side of the court, small round well, low rounded court wall with a gateway; the court is open and transparent")],
  africa_land=[("africa_pasture",pasture,3,"cattle kraal: fence of upright sticks all round, small round clay house under a straw cone in the far corner, clay granary on stones with a straw cap, water trough, heap of hay, no animals; everything inside the fence is open and fully transparent"),
    ("africa_dock",dock,3,"fishing dock: weathered plank decks on round timber piles that end cleanly at the bottom, coral stone dock house with a flat roof and a row of beam ends, wooden hoisting crane with a crate on its rope, fishing net drying on a rack, clay oil jars, basket of fish; no water, everything between and under the piles is transparent"),
    ("ethiopians_monastery",ethiopian,3,"church hewn out of one single block of red volcanic rock in the shape of a cross, with ledges, small windows and three nested raised crosses carved on its flat roof, stepped plinth, broken rock face behind it, small round monks' house of clay under a straw cone, low walls of loose field stones; no mud brick on the church, no beam ends; the court is open and transparent")],
  africa_homes=[("africa_hut0",hut0,2,"poor round clay hut under a steep shaggy straw cone roof, small clay granary with a straw cap, clay jars, fence of upright sticks"),
    ("africa_hut1",hut1,2,"poor low mud-brick house with a flat clay roof and one row of beam ends, shade of palm mats on poles in front, firewood, clay jars, washing line with a clean magenta cloth, fence of upright sticks"),
    ("africa_house0",house0,2,"family house of mud brick in two steps with a roof terrace, clay pinnacles on the corners, rows of beam ends, leaning ladder, clay jars, low rounded yard wall"),
    ("africa_house1",house1,2,"merchant's town house of the Swahili coast, plastered pale coral stone, tall richly carved dark door, square windows, roof terrace shaded by palm mats on posts, upper room with a flat roof, clay jars, low coral stone wall")],
  africa_work=[("africa_mill",mill,2,"grain mill: round millstone on a coral stone base turned by a long wooden pole, two big clay granaries on stones under straw caps, small mud-brick store, flour sacks, baskets of grain"),
    ("africa_lumber_camp",lumber_camp,2,"lumber camp: open shade of woven palm mats on crooked trunks, no walls, big stack of round trunks with bark and pale sawn ends, trunk on sawhorses with a saw, chopping stump with an axe"),
    ("africa_mining_camp",mining_camp,2,"mining camp: timber-framed dark shaft mouth in a small red-ochre rock knoll, shade of palm mats over a heap of ore, wicker baskets of ore, two iron pickaxes, white slabs of rock salt standing on edge, heap of ore lumps"),
    ("africa_tower",tower,1,"slender watch tower: coral stone foot, leaning mud-brick shaft with rows of beam ends and clay pinnacles round the flat top, small dark door")],
)
# --- embassy ----------------------------------------------------------------------------------------------------------------
def embassy(k):                                         # guest palace: tall ribbed portal with cones, roof hall, mat-shaded reception
    mass(k,.8,.62,1.88,1.88,0,.82,'mud',.04,.1,.18); studs(k,'y',.64,spread_(.85,1.85,6),(.68,)); mass(k,1.15,1.05,1.86,1.86,.82,1.25,'mud',.03,.09,.17)
    mass(k,.55,.92,.95,1.62,0,1.28,'mud',.03,.08,0); [pin(k,.6,u,0,1.72,.09) for u in (.95,1.59)]; pin(k,.62,1.27,1.3,1.66,.08); k.box(.545,1.08,0,.6,1.46,.72,'coral'); door(k,'x',.55,1.27,.24,.52,c='carved'); studs(k,'x',.6,(1.14,1.27,1.4),(.86,1.06),.1)
    for u in (1.3,1.65): slot(k,'y',1.07,u,.92,.1,.18)
    slot(k,'x',.82,1.76,.35,.09,.2); flat(k,.95,.28,1.72,.56,.56); k.box(1.0,.3,0,1.66,.56,.05,'rug'); [k.box(u,.42,.05,u+.14,.54,.12,'white') for u in (1.08,1.4)]; door(k,'y',.62,1.32,.2,.42)
    k.box(.12,1.14,0,.55,1.4,.012,'rug'); envoy(k); chest(k,.35,.5); chest(k,.58,.24,0,.16,.24); lowwall(k,.08,.08,.17,.8,.2); lowwall(k,.17,.08,.9,.17,.2); pots(k,((.35,1.62,.24),),'redrock')
SHEETS['africa_embassy']=[("africa_embassy",embassy,2,"noble guest palace of smooth plastered mud brick: tall entrance block with rounded buttresses ending in clay cones and a pale lime-washed frame round a carved dark door, projecting palm beam ends, flat roofs with parapet and an upper room, at the side a palm-mat shade on poles over a dull red rug with pale cushions, red carpet to the door, water jar; on each side of the front a tall pole with one long narrow flat magenta banner, two closed gift chests in the forecourt; a dignified guest house for foreign envoys, no religious signs, no chimney, no workshop clutter")]
def gun_tower(k):                                       # leaning drum, clay cones between the guns
    lathe(k,.5,.5,[(0,.5),(.36,.465)],'coral',28); lathe(k,.5,.5,[(.36,.455),(1.0,.41),(1.06,.45),(1.14,.45)],'mud',28); cyl(k,.5,.5,1.14,1.146,.4,.4,'top',28); breastwork(k,.5,.5,.45,1.14,'mud',.2,.13,w=.3,top=lambda x,y,z:pin(k,x,y,z-.08,z+.17,.09))
    for a in ('x','y'):
        gun(k,a,.06,.5,1.24); port(k,a,.07,.5,.62,c='coral')
    for t in (200,216,234,250):
        c,s=math.cos(math.radians(t)),math.sin(math.radians(t)); beam(k,(.5+.38*c,.5+.38*s,.9),(.5+.55*c,.5+.55*s,.9),.02,'timber')
    k.mesh([(.05,.24,.4),(.24,.05,.4),(.24,.05,.82),(.05,.24,.82)],[(0,1,2,3)],'cloth')
def keep(k):                                            # the watch tower grown up: a second stage, twice the cones
    mass(k,.03,.03,.97,.97,0,.6,'coral',.03,0,0); mass(k,.07,.07,.93,.93,.6,1.85,'mud',.07,.13,.28); mass(k,.27,.27,.73,.73,1.85,2.55,'mud',.04,.1,.28)
    for u in (.5,): pin(k,.17,u,1.9,2.2,.075); pin(k,u,.17,1.9,2.2,.075)
    for a in ('x','y'): studs(k,a,.13,(.24,.42,.6,.78),(.85,1.2,1.55),.12); studs(k,a,.3,(.4,.6),(2.2,),.1); slot(k,a,.105,.32,1.32,.07,.17); slot(k,a,.29,.5,2.32,.08,.15)
    door(k,'x',.03,.5,.24,.44); banner(k,'y',.08,.69,.68,1.42,.2); banner(k,'x',.08,.69,.68,1.42,.2)
SHEETS['africa_towers']=[("africa_bombard_tower",gun_tower,1,"squat round gun tower: thick foot of pale grey coral stone, leaning drum of smooth mud brick, flat solid clay gun platform on top ringed by broad low merlons that end in soft clay cones, two short thick dark iron bombards looking out through the gaps, one to the lower left and one to the lower right, one round black gun port in a pale coral ring under each, few beam ends, one clean magenta banner on the near side"),
    ("africa_keep",keep,1,"strong tall tower keep: coral stone foot with a small dark door, broad leaning mud-brick shaft with many rows of beam ends, parapet crowned with clay cones on corners and sides, a second smaller mud-brick stage on top with its own four clay cones and dark slits, flat clay floors, two long clean magenta banners")]
# --- buildings of single peoples --------------------------------------------------------------------------------------------
COL.update(pise=(.45,.31,.20))
def moved(k,dx,dy,f,*a):                                # build f shifted over the plan
    M=k.M; k.M=M@Matrix.Translation((dx,dy,0)); f(k,*a); k.M=M
def relief(k,ax,p,a,b,z,rows=3,c='pise'):               # bands of sunk lozenges between two ledges, near the top of a wall
    d=.055; n=max(3,round((b-a)/.13)); s=(b-a)/n
    f=lambda u,v,z0,z1,o,q:k.box(*((p-o,u,z0,p+.05,v,z1) if ax=='x' else (u,p-o,z0,v,p+.05,z1)),q)
    f(a,b,z-.05,z-.015,.025,c); f(a,b,z+rows*d+.015,z+rows*d+.05,.025,c)
    for j in range(rows):
        for i in range(n):
            if (i+j)%2==0: f(a+(i+.15)*s,a+(i+.85)*s,z+j*d,z+(j+1)*d-.008,.012,'dark')
def steps4(k,x,y,z,s=.085,c='pise'): k.box(x-s,y-s,z,x+s,y+s,z+.1,c); k.box(x-s*.62,y-s*.62,z+.1,x+s*.62,y+s*.62,z+.19,c); k.box(x-s*.3,y-s*.3,z+.19,x+s*.3,y+s*.3,z+.27,c)   # stepped corner horn
def kasbah(k):                                          # Berber kasbah: closed high block, four tapering corner towers with patterned tops
    mass(k,.95,.95,2.7,2.7,0,1.45,'pise',.08,.12,0); mass(k,1.4,1.4,2.2,2.2,1.45,1.72,'pise',.03,.09,0)
    for x,y in ((.98,.98),(2.62,.98),(.98,2.62),(2.62,2.62)):
        h=2.05; r=.38; t=.12; mass(k,x-r,y-r,x+r,y+r,0,h,'pise',t,.1,0); q=r-t
        for a in (-1,1):
            for b in (-1,1): steps4(k,x+a*(q-.07),y+b*(q-.07),h+.08)
        for ax,u,v in (('x',x,y),('y',y,x)):
            p=u-q-.02; relief(k,ax,p,v-q+.03,v+q-.03,h-.3); [slot(k,ax,u-r+t*.62,v+e,1.3,.055,.17) for e in (-.09,.09)]
            if (ax,x)!=('y',2.62): slot(k,ax,u-r+t*.4,v,.82,.055,.15)
    for ax in ('x','y'): relief(k,ax,1.0,1.34,2.26,1.13,3); [slot(k,ax,.985,u,.78,.07,.17) for u in (1.5,1.8,2.1)]
    for u in (1.5,1.8,2.1): steps4(k,1.06,u,1.53,.07); steps4(k,u,1.06,1.53,.07)
    # tall gate in a stepped frame on the sunlit side
    k.box(.82,1.5,0,1.02,2.1,.72,'pise'); k.box(.79,1.56,0,.84,2.04,.64,'coral'); k.box(.77,1.63,0,.84,1.97,.54,'carved'); relief(k,'x',.82,1.52,2.08,.0+.76,2)
    # low store and yard wall before it
    mass(k,1.5,.3,2.45,.98,0,.5,'pise',.03,.08,0); door(k,'x',1.52,.62,.2,.34,c='carved'); slot(k,'y',.31,1.85,.26); slot(k,'y',.31,2.2,.26)
    lowwall(k,.12,.12,.24,1.35,.3,'pise'); lowwall(k,.24,.12,1.5,.24,.3,'pise'); lowwall(k,.12,2.15,.24,2.85,.3,'pise')
    for y in (1.35,2.15): k.box(.1,y-.08,0,.26,y+.08,.5,'pise'); steps4(k,.18,y,.5,.07)
    pots(k,((.5,.55,.32),(.72,.45,.26),(.48,.82,.28)),'redrock'); basket(k,1.1,.55,'straw'); k.box(1.25,.45,0,1.42,.72,.16,'plank')
    banner(k,'x',.78,1.17,.62,1.2,.0+.22); banner(k,'y',.78,2.62,.6,1.25,.24)
def quay(k,Z=.36,c='coral'):                            # the dock's plan in stone, a little wider at the foot
    for x0,y0,x1,y1 in ((1.0,1.15,2.88,2.88),(.1,1.75,1.0,2.55),(1.75,.1,2.5,1.15)):
        k.box(x0-.03,y0-.03,0,x1,y1,.1,c); k.box(x0,y0,.1,x1,y1,Z-.07,c); k.box(x0-.03,y0-.03,Z-.07,x1,y1,Z-(x0!=1)*.003,c)
    for x,y in ((.2,1.85),(.2,2.45),(1.85,.2),(2.4,.2),(1.12,1.27)): cyl(k,x,y,Z,Z+.17,.06,.05,'stone',10)   # mooring stones
    for x,y in ((.06,1.95),(.06,2.35),(1.95,.06),(2.3,.06),(1.3,1.11),(.96,1.45)): cyl(k,x,y,0,Z+.08,.035,.035,'timber',8)   # fenders
def harbour(k):                                         # Swahili harbour: coral quay, long store, squat tower with slits
    Z=.36; quay(k)
    mass(k,1.0,1.98,1.86,2.84,Z,Z+1.15,'coral',.07,0,0); k.box(1.03,2.01,Z+1.15,1.83,2.81,Z+1.23,'coral'); k.box(1.1,2.08,Z+1.23,1.76,2.74,Z+1.236,'top'); merlon_row(k,1.03,2.01,1.83,2.81,Z+1.23,'coral',.2,.08,top=lambda k,a,b,d,e,g:k.box(a,b,g,d,e,g+.16+.004*(d-a>e-b),'coral'))
    for u in (1.22,1.43,1.64): slot(k,'y',2.04,u,Z+.78,.05,.24)
    for u in (2.2,2.41,2.62): slot(k,'x',1.06,u,Z+.78,.05,.24)
    slot(k,'y',2.02,1.3,Z+.3,.05,.22); door(k,'x',1.01,2.41,.24,.46,Z,'carved')
    mass(k,1.98,1.45,2.86,2.86,Z,Z+.66,'coral',.03,.1,0); k.box(2.3,2.0,Z+.66,2.82,2.82,Z+1.02,'coral'); k.box(2.24,1.94,Z+1.02,2.87,2.87,Z+1.1,'palm'); studs(k,'x',2.0,spread_(1.5,2.8,7),(Z+.57,),.1); studs(k,'y',1.47,spread_(2.02,2.84,5),(Z+.57,),.1)
    door(k,'x',1.98,1.72,.26,.44,Z,'carved'); slot(k,'y',1.46,2.42,Z+.22,.13,.2); k.box(2.28,2.3,Z+.76,2.32,2.5,Z+.94,'dark')
    moved(k,-.02,-.56,crane); pots(k,((2.05,1.25,.32),(2.25,1.3,.28),(2.62,1.27,.34)),'red',Z); basket(k,1.95,.75,'white',.11,.13,Z); k.box(2.15,.5,Z,2.38,.74,Z+.22,'plank'); logs(k,.35,.85,2.28,2,.1,z=Z); basket(k,.5,1.95,'straw',.11,.15,Z)
    banner(k,'x',1.08,2.67,Z+.12,Z+.7,.2); flag(k,2.82,1.25,1.5,z=Z)
SHEETS['africa_kasbah']=[("africa_kasbah",kasbah,3,"Berber kasbah of the Atlas valleys, an exception to the country above: one tall closed block of rammed earth and mud brick in dull dusty ochre-brown, sun-bleached and low in saturation, never red, pink or salmon, with four high square corner towers that taper upward, smooth plain lower walls with fine cracks and rain streaks, near the top of every tower and wall a broad band of geometric relief of small sunk brick lozenges and chevrons between two ledges, stepped pointed horns on all corners, few narrow slits, tall carved dark wooden gate in a pale frame, low flat store, low yard wall, clay jars; no beam ends, no rounded cones, no plaster studs; the yard is open and transparent")]
SHEETS['africa_harbour']=[("africa_harbour",harbour,3,"fortified stone harbour of the Swahili coast: solid quay of rough pale grey coral stone blocks with a smooth worn edge, dark and weedy toward its foot, two short stone piers, round mooring stones and wooden fender posts, squat massive square defence tower of pale coral stone with narrow dark slits and square battlements, long low coral stone warehouse with a flat roof, a row of beam ends, a small upper room under palm mats and richly carved dark wooden doors, every wall of rough pitted pale grey coral blocks and not of smooth plaster, no pink light on the stone beside the cloths, wooden hoisting crane with a crate on its rope, clay jars, mangrove poles, baskets; the quay is solid stone with a paved top; no water, nothing below the foot of the quay, no grass and no loose stones at its foot")]
# --- places of learning -----------------------------------------------------------------------------------------------------
def university(k):                                      # scholars' court: manuscript house, pillared walk, round star tower with a stair winding up outside
    mass(k,1.2,1.95,2.88,2.88,0,1.15,'mud',.05,.13,.22); studs(k,'y',2.0,spread_(1.3,2.15,4),(1.0,)); studs(k,'x',1.25,spread_(2.05,2.8,4),(1.0,))
    mass(k,2.1,.25,2.88,2.0,0,.95,'mud',.05,.12,.2)
    for y in (.35,.75,1.15,1.55): k.box(1.72,y-.06,0,1.84,y+.06,.62,'mud'); pin(k,1.78,y,.7,.98,.075)
    k.box(1.68,.26,.62,2.16,1.98,.66,'timber'); k.box(1.66,.24,.66,2.16,1.98,.76,'mud'); k.box(1.72,.3,.761,2.12,1.94,.765,'top'); studs(k,'x',1.7,spread_(.3,1.6,6),(.64,),.09)
    def lattice(ax,p,u,z,w=.2,h=.28): k.box(*((p-.03,u-w/2-.04,z-.04,p+.05,u+w/2+.04,z+h+.04) if ax=='x' else (u-w/2-.04,p-.03,z-.04,u+w/2+.04,p+.05,z+h+.04)),'coral'); k.box(*((p-.05,u-w/2,z,p+.05,u+w/2,z+h) if ax=='x' else (u-w/2,p-.05,z,u+w/2,p+.05,z+h)),'carved')
    for u in (1.45,2.02): lattice('y',1.97,u,.5)
    door(k,'y',1.95,1.73,.26,.5,c='carved'); lattice('x',1.22,2.45,.45,.24,.3)
    lattice('y',.27,2.64,.42)
    for u in (.55,.95,1.35): door(k,'x',2.12,u,.2,.42,c='carved')
    # tower and its stair
    x,y=.64,2.3; lathe(k,x,y,[(0,.43),(.1,.41),(1.62,.3),(1.68,.42),(1.76,.44),(1.84,.44)],'mud',26); cyl(k,x,y,1.84,1.846,.37,.37,'top',24)
    for i in range(11): t=2*math.pi/11*i; pin(k,x+.395*math.cos(t),y+.395*math.sin(t),1.8,2.04,.055)
    n=22
    for i in range(n):
        t=math.radians(178+i*13); z=.07*(i+1); r=.41-.11*z/1.62; u=math.radians(13.5); q=[(x+R*math.cos(a),y+R*math.sin(a)) for R,a in ((r-.05,t),(r+.16,t),(r+.16,t+u),(r-.05,t+u))]; z0=max(0,z-.2)
        k.mesh([(*p,z0) for p in q]+[(*p,z) for p in q],[(3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)],'coral')
    armillary(k,x,y,1.846,.28,'coral',.24)
    # mat shade over the desks, jars, wall
    flat(k,.55,.62,1.35,1.2,.66,r=.04); k.box(.5,.55,0,1.42,1.28,.012,'hide')
    for p in ((.72,.92),(1.14,.92)): lectern(k,*p,c='carved')
    lowwall(k,.1,.1,.22,1.6,.28); lowwall(k,.22,.1,.7,.22,.28); lowwall(k,1.25,.1,2.05,.22,.28); pots(k,((.42,1.5,.28),(1.45,1.7,.26)),'redrock')
    for u in (.7,1.25): pin(k,u,.16,0,.56,.09)
    banner(k,'y',.3,2.33,.2,.78,.22); flag(k,.4,.4,1.15,.22,.38)
SHEETS['africa_university']=[("africa_university",university,3,"scholars' court with a manuscript library, a place of learning and not a mosque: two-storey mud-brick library and a row of study rooms with finely carved dark wooden lattice windows in pale coral frames, a flat-roofed walk on square clay pillars, a round mud tower with a stair of pale stone steps winding up around its outside to a flat top ringed by small clay cones that carries an armillary sphere of bronze rings, a shade of woven palm mats over wooden reading desks with open books, clay jars, low rounded yard wall; the court is open and transparent")]
# --- wonder -------------------------------------------------------------------------------------------------------------
def wonder(k):                                          # great cone tower with a winding ramp inside round walls, four pylons
    X=2.5; G=math.radians(180)
    def ringwall(R,t,z0,z1,c,gap=0,n=72,top=0):         # round wall, open at the sunlit gate
        a0=G+gap; a1=G+2*math.pi-gap; A=[a0+(a1-a0)*i/n for i in range(n+1)]; vs=[(X+r*math.cos(a),X+r*math.sin(a),z) for r,z in ((R+.05,z0),(R,z1),(R-t,z1),(R-t,z0)) for a in A]; m=n+1
        k.mesh(vs,[(j*m+i,j*m+i+1,((j+1)%4)*m+i+1,((j+1)%4)*m+i) for j in range(4) for i in range(n)]+([(0,m,2*m,3*m),(n,m+n,2*m+n,3*m+n)] if gap else []),c)
    ringwall(2.3,.24,0,.95,'coral',.17); ringwall(2.33,.05,.9,.97,'coral',.17)
    for i in range(64):                                 # two courses of stones set zigzag under the crest
        a=G+.2+(2*math.pi-.4)*(i+.5)/64; d=.035*(1 if i%2 else -1); [beam(k,(X+2.34*math.cos(a-.03),X+2.34*math.sin(a-.03),z-d),(X+2.34*math.cos(a+.03),X+2.34*math.sin(a+.03),z+d),.014,'dark') for z in (.68,.79)]
    for i in range(20): a=G+.3+(2*math.pi-.6)*i/19; pin(k,X+2.18*math.cos(a),X+2.18*math.sin(a),.93,1.3,.1,'coral')
    # round terrace with ribs, its roof a walk
    lathe(k,X,X,[(0,1.72),(1.42,1.62),(1.44,1.68),(1.56,1.68)],'mud',48); cyl(k,X,X,1.56,1.566,1.6,1.6,'top',48)
    for i in range(24): a=2*math.pi*i/24+.13; pin(k,X+1.64*math.cos(a),X+1.64*math.sin(a),0,2.0,.12)
    for i in range(24):
        a=2*math.pi*(i+.5)/24+.13; c,s=math.cos(a),math.sin(a)
        for z in (.95,1.25): beam(k,(X+1.5*c,X+1.5*s,z),(X+1.82*c,X+1.82*s,z),.024,'timber')
    # the cone
    f=lambda z:1.22-.72*((z-1.5)/2.6); H=4.0
    lathe(k,X,X,[(1.5,f(1.5)),(2.6,f(2.6)),(3.55,f(3.55)),(3.95,.46),(4.25,.3),(4.45,.13),(4.52,.02)],'mud',40); lathe(k,X,X,[(4.48,.05),(4.58,.1),(4.68,.09),(4.8,.01)],'white',12)
    n=104
    for i in range(n):                                  # ramp, one turn and three quarters
        a=G+math.radians(20)+math.radians(6.1)*i; b=a+math.radians(6.4); z=1.58+2.0*i/n; r=f(z); q=[(X+R*math.cos(t),X+R*math.sin(t)) for R,t in ((r-.1,a),(r+.17,a),(r+.17,b),(r-.1,b))]; k.mesh([(*p,z-.1) for p in q]+[(*p,z+.02) for p in q],[(3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)],'coral')
    for z in (1.95,2.3,2.65,3.0,3.35,3.7):
        for i in range(14): a=2*math.pi*(i+(round(z*20)%2)*.5)/14; c,s=math.cos(a),math.sin(a); r=f(z); beam(k,(X+(r-.1)*c,X+(r-.1)*s,z),(X+(r+.13)*c,X+(r+.13)*s,z),.024,'timber')
    for i in range(8): a=2*math.pi*(i+.5)/8; pin(k,X+.5*math.cos(a),X+.5*math.sin(a),3.55,4.05,.09)
    # pylons on the corners
    for x,y,h in ((.62,4.38,2.1),(4.38,4.38,2.1),(4.38,.62,2.1),(.62,.62,1.55)):
        mass(k,x-.48,y-.48,x+.48,y+.48,0,.4,'coral',.03,0,0); mass(k,x-.44,y-.44,x+.44,y+.44,.4,h,'mud',.13,.12,.36); pin(k,x,y-.27,h,h+.34,.07); pin(k,x-.27,y,h,h+.34,.07)
        for z in [.75+.34*i for i in range(4) if .75+.34*i<h-.15]: e=.44-.13*(z-.4)/(h-.4); [studs(k,a,(x if a=='x' else y)-e,[(y if a=='x' else x)+d for d in (-.2,0,.2)],(z,),.12) for a in 'xy']
    # gate
    for y in (2.0,3.0): mass(k,.06,y-.2,.6,y+.2,0,1.55,'mud',.05,0,0); pin(k,.32,y,1.45,2.1,.17); studs(k,'x',.1,(y-.1,y+.1),(.5,.8,1.1,1.35),.11)
    k.box(.14,2.18,.95,.54,2.82,1.4,'mud'); k.box(.1,2.18,.9,.56,2.82,.97,'timber'); [pin(k,.32,u,1.38,1.72,.08) for u in (2.32,2.5,2.68)]; door(k,'x',.86,2.5,.42,.8,c='carved'); k.box(.8,2.2,0,.9,2.8,.95,'coral')
    banner(k,'x',.16,2.0,.45,1.2,.24); banner(k,'x',.16,3.0,.45,1.2,.24); banner(k,'x',.24,4.38,.75,1.7,.34); banner(k,'y',.24,4.38,.75,1.7,.34); banner(k,'y',.24,.62,.55,1.25,.34)
SHEETS['africa_wonder']=[("africa_wonder",wonder,5,"the greatest building of the golden empire, a colossal round tower palace: high circular outer wall of finely laid pale grey coral stone blocks with a zigzag frieze and a ring of low cones, inside it a broad round mud-brick terrace with close-set rounded buttresses ending in clay cones, and rising from it one immense tapering cone-shaped mud-brick tower with rows of projecting palm beam ends, a ramp of pale stone winding around it to the top, and a white ostrich egg on its rounded tip, four tall leaning square pylons with clay cones on the corners, gate between two cone-topped buttress towers with a carved dark wooden door; smooth plaster, crisp and well kept")]
