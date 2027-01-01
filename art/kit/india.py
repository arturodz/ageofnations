"""India and the Khmer lands around 1200: carved stone, stepped tower roofs, pillared halls (Rajputs, Cholas, Khmer)."""
from yard import *
COL.update(sand=(.55,.42,.28),grey=(.36,.33,.29),carved=(.44,.32,.21),wash=(.66,.60,.49),clay=(.42,.21,.12),teak=(.20,.11,.06),brass=(.50,.34,.10),leafthatch=(.40,.33,.18))

# --- helpers
def base(k,x0,y0,x1,y1,h,c='sand',z=0):                 # moulded plinth
    k.box(x0-.06,y0-.06,z,x1+.06,y1+.06,z+h*.35,c); k.box(x0,y0,z+h*.35,x1,y1,z+h*.7,c); k.box(x0-.05,y0-.05,z+h*.7,x1+.05,y1+.05,z+h,c)
def steps(k,ax,p,u,w,h,n=4,c='sand',d=.09):             # flight of stairs up to a plinth whose edge is at p
    for i in range(n): q=p-d*(n-i); k.box(*((q,u-w/2,0,p,u+w/2,h*(i+1)/n) if ax=='x' else (u-w/2,q,0,u+w/2,p,h*(i+1)/n)),c)
def pillar(k,x,y,z0,z1,c='carved',r=.055):              # square foot, round shaft, bracket head
    h=z1-z0; k.box(x-r*1.3,y-r*1.3,z0,x+r*1.3,y+r*1.3,z0+h*.18,c); cyl(k,x,y,z0+h*.18,z1-h*.2,r*.95,r*.85,c,10); k.box(x-r*1.1,y-r*1.1,z1-h*.2,x+r*1.1,y+r*1.1,z1-h*.1,c); k.box(x-r*1.9,y-r*1.9,z1-h*.1,x+r*1.9,y+r*1.9,z1,c)
def eave(k,x0,y0,x1,y1,z,o=.16,d=.1,c='sand',t=.05):    # sloping stone eave all round, flat roof inside
    a=[(x0-o,y0-o),(x1+o,y0-o),(x1+o,y1+o),(x0-o,y1+o)]; b=[(x0,y0),(x1,y0),(x1,y1),(x0,y1)]
    k.mesh([(*p,z) for p in a]+[(*p,z+t) for p in a]+[(*p,z+t+d) for p in b],[(3,2,1,0),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7),(4,5,9,8),(5,6,10,9),(6,7,11,10),(7,4,8,11),(8,9,10,11)],c)
def layers(k,x0,y0,x1,y1,z,n=4,h=.14,s=.13,c='sand'):   # roof of receding ledges; returns its top
    for i in range(n):
        q=min(i*s,(x1-x0)/2-.05,(y1-y0)/2-.05); k.box(x0+q-.05,y0+q-.05,z+i*h,x1-q+.05,y1-q+.05,z+i*h+h*.45,c); k.box(x0+q+.02,y0+q+.02,z+i*h+h*.45,x1-q-.02,y1-q-.02,z+(i+1)*h,c)
    return z+n*h
def pot(k,x,y,z,r=.1): lathe(k,x,y,[(z,r*.7),(z+r*.3,r*1.3),(z+r*.6,r*.6),(z+r*1.2,r),(z+r*2,r*.5),(z+r*3,.01)],'brass',12)   # finial
def spire(k,x,y,z,r,h,c='sand',n=7,shape=.7):           # curved temple tower: ribbed square with stepped corners
    for i in range(n):
        a=i/n; q=r*(1-a**1.8*shape); z0=z+h*a; z1=z+h*(i+1)/n; g=(z1-z0)
        k.box(x-q,y-q*.72,z0,x+q,y+q*.72,z1-g*.22,c); k.box(x-q*.72,y-q,z0+.001,x+q*.72,y+q,z1-g*.22-.001,c); k.box(x-q*.86,y-q*.86,z0+.002,x+q*.86,y+q*.86,z1-.002,c)
    q=r*(1-shape)*1.15; lathe(k,x,y,[(z+h,q*.9),(z+h+.03,q*1.3),(z+h+.1,q*1.35),(z+h+.14,q*.8)],c,16); pot(k,x,y,z+h+.13,q*.55)
def kiosk(k,x,y,z,r=.2,h=.36,c='sand',n=8):             # small domed roof on pillars
    for i in range(4):
        a,b=((-1,-1),(1,-1),(1,1),(-1,1))[i]; k.post(x+a*r*.75,y+b*r*.75,z+h,c,r*.13,z)
    k.box(x-r,y-r,z-.03,x+r,y+r,z+.02,c); k.box(x-r*1.25,y-r*1.25,z+h,x+r*1.25,y+r*1.25,z+h+.05,c); lathe(k,x,y,[(z+h+.05,r*.95),(z+h+.05+r*.45,r*.95),(z+h+.05+r*.85,r*.6),(z+h+.05+r*1.1,.03)],c,14); pot(k,x,y,z+h+.03+r*1.1,r*.22)
def win(k,ax,p,u,z,w=.16,h=.24,c='carved'):             # carved stone window with a small hood
    f=(lambda a,b,d,e,g,q:k.box(p-g,a,d,p+.02,b,e,q)) if ax=='x' else (lambda a,b,d,e,g,q:k.box(a,p-g,d,b,p+.02,e,q))
    f(u-w/2-.05,u+w/2+.05,z-.05,z+h+.04,.05,c); f(u-w/2-.09,u+w/2+.09,z+h+.04,z+h+.08,.1,c); f(u-w/2,u+w/2,z,z+h,.06,'dark')
def gate(k,ax,p,u,w=.3,h=.52,z=0,c='carved'):           # doorway in a stepped stone frame
    f=(lambda a,b,d,e,g,q:k.box(p-g,a,d,p+.02,b,e,q)) if ax=='x' else (lambda a,b,d,e,g,q:k.box(a,p-g,d,b,p+.02,e,q))
    f(u-w/2-.11,u+w/2+.11,z,z+h+.12,.03,c); f(u-w/2-.05,u+w/2+.05,z,z+h+.06,.06,c); f(u-w/2,u+w/2,z,z+h,.07,'dark')
def leaf(k,x0,y0,x1,y1,z): merlon_row(k,x0,y0,x1,y1,z,'sand',.2,.06,top=lambda k,a,b,d,e,g:(k.box(a,b,g,d,e,g+.1,'sand'),pin_(k,a,b,d,e,g+.1)))
def pin_(k,a,b,d,e,z): k.mesh([(a,b,z),(d,b,z),(d,e,z),(a,e,z),((a+d)/2,(b+e)/2,z+.08)],[(3,2,1,0),(0,1,4),(1,2,4),(2,3,4),(3,0,4)],'sand')   # leaf-shaped battlement
def wall(k,x0,y0,x1,y1,h=.3,c='sand'): k.box(x0,y0,0,x1,y1,h,c); e=.002*(x1-x0>y1-y0); k.box(x0-.025-e,y0-.025-e,h-e,x1+.025+e,y1+.025+e,h+.05+e,c)
def thatch4(k,x0,y0,x1,y1,z,h,ax='x',c='leafthatch'): hip(k,x0,y0,x1,y1,z,h,ax,c,.2)
def nandi(k,x,y,z,c='grey'):                            # resting stone bull looking to low x
    disc_log(k,(x,y,z+.12),(x+.36,y,z+.11),.105,c,10); beam(k,(x+.02,y,z+.17),(x-.09,y,z+.29),.05,c); beam(k,(x-.06,y,z+.29),(x-.17,y,z+.25),.04,c); k.box(x-.1,y-.09,z,x+.38,y+.09,z+.05,c)

# --- big ones
def town_center(k):
    # raised audience hall: open pillared front, closed upper hall, layered roof, kiosks on the corners, stair on the sunlit side
    base(k,.75,.75,3.8,3.8,.34); steps(k,'x',.7,2.3,.9,.34,5); 
    for u in (.95,1.6,2.95,3.6): pillar(k,.95,u,.34,1.0)
    for u in (1.6,2.27,2.95,3.6): pillar(k,u,.95,.34,1.0)
    for u in (1.95,2.65): pillar(k,.95,u,.34,1.0)
    k.box(1.4,1.4,.34,3.75,3.75,1.0,'sand'); gate(k,'x',1.4,2.3,.4,.5,.34); gate(k,'y',1.4,2.6,.36,.48,.34)
    k.box(.8,.8,1.0,3.78,3.78,1.1,'sand'); eave(k,.82,.82,3.76,3.76,1.08,.17,.1); leaf(k,.86,.86,3.72,3.72,1.23)
    k.box(1.35,1.35,1.2,3.4,3.4,1.75,'sand')
    for u in (1.7,2.38,3.05): win(k,'x',1.35,u,1.36,.2,.24); win(k,'y',1.35,u,1.36,.2,.24)
    eave(k,1.35,1.35,3.4,3.4,1.75,.17,.08); z=layers(k,1.5,1.5,3.25,3.25,1.87,4,.17,.17)
    lathe(k,2.375,2.375,[(z,.34),(z+.1,.36),(z+.25,.3),(z+.36,.12),(z+.4,.05)],'sand',16); pot(k,2.375,2.375,z+.38,.09)
    for x,y in ((1.05,1.05),(3.52,1.05),(1.05,3.52)): kiosk(k,x,y,1.24,.21,.34)
    basket(k,3.2,1.15,'red',z=.34); basket(k,1.95,1.18,'veg',z=.34); pots(k,((.35,1.0,.3),(.4,1.3,.34),(.55,3.3,.3)),'clay'); basket(k,.35,3.45,'red'); basket(k,.4,1.62,'straw')
    wall(k,.12,.12,1.2,.22,.24); wall(k,.12,.22,.22,.9,.24); nandi(k,.55,.45,0) ; flag(k,1.2,.4,1.45,.32,.55)
    banner(k,'x',.76,3.28,.42,.95,.26); banner(k,'y',.76,3.28,.42,.95,.26); banner(k,'y',.76,1.93,.42,.95,.26)
def castle(k):
    # sandstone hill fort: battered round bastions, leaf battlements, gate under a pillared gallery, palace keep with kiosks
    H=1.1
    for q in ((.35,.5,.68,1.5),(.35,2.5,.68,3.5),(.5,.35,3.5,.68),(3.32,.5,3.65,3.5),(.5,3.32,3.5,3.65)): k.box(*q[:2],0,*q[2:],H,'sand'); k.box(q[0]-.03,q[1]-.03,.75,q[2]+.03,q[3]+.03,.81,'carved'); leaf(k,*q,H)
    for x,y in ((.52,3.48),(3.48,3.48),(3.48,.52),(.52,.52)):
        lathe(k,x,y,[(0,.56),(.5,.48),(1.15,.44),(1.2,.5),(1.28,.5)],'sand',24)
        for i in range(12): t=math.pi/6*i; beam(k,(x+.44*math.cos(t),y+.44*math.sin(t),1.28),(x+.44*math.cos(t),y+.44*math.sin(t),1.42),.055,'sand')
        kiosk(k,x,y,1.31,.27,.36)
    # gate
    for y in (1.42,2.3): lathe(k,.45,y+.14,[(0,.3),(.6,.25),(1.45,.23)],'sand',18)
    k.box(.3,1.6,.75,.75,2.4,1.45,'sand'); k.box(.25,1.45,1.45,.8,2.55,1.5,'carved')
    for y in (1.52,1.84,2.16,2.48): pillar(k,.32,y,1.5,1.85,r=.035); pillar(k,.72,y,1.5,1.85,r=.035)
    eave(k,.28,1.47,.76,2.53,1.85,.1,.06); 
    for y in (1.7,2.3): kiosk(k,.52,y,2.0,.14,.2)
    banner(k,'x',.28,2.0,.85,1.38,.34)
    # palace keep
    base(k,1.4,1.4,3.05,3.05,.3); k.box(1.45,1.45,.3,3.0,3.0,1.75,'sand'); k.box(1.41,1.41,1.0,3.04,3.04,1.07,'carved'); eave(k,1.45,1.45,3.0,3.0,1.75,.17,.08); leaf(k,1.5,1.5,2.95,2.95,1.87)
    k.box(1.75,1.75,1.85,2.7,2.7,2.5,'sand'); eave(k,1.75,1.75,2.7,2.7,2.5,.14,.07); kiosk(k,2.225,2.225,2.65,.32,.38)
    for x,y in ((1.62,1.62),(2.83,1.62),(1.62,2.83)): kiosk(k,x,y,1.92,.16,.26)
    for u in (1.98,2.47): win(k,'x',1.75,u,2.0,.16,.26); win(k,'y',1.75,u,2.0,.16,.26)
    for p,ax in ((1.45,'x'),(1.45,'y')):                # hanging balconies
        for u in (1.75,2.7): win(k,ax,p,u,1.25,.18,.26)
        banner(k,ax,p-.02,2.225,.95,1.65,.34)
def town_center0(k):
    # village hall on a stone foot under a great leaf thatch, open pillared porch, shrine, look-out
    base(k,1.35,1.55,3.8,3.65,.2,'grey'); k.box(1.75,1.95,.2,3.7,3.55,.8,'wash')
    for u in (1.65,2.25,2.85,3.45): k.post(1.45,u,.8,'teak',.05,.2)
    for u in (1.45,2.05,2.65,3.25,3.72): k.post(u,1.65,.8,'teak',.05,.2)
    hip(k,1.35,1.55,3.8,3.65,.85,1.05,'x','leafthatch',.22); k.gable(2.2,2.35,2.95,2.85,1.72,.36,'x','leafthatch','teak',.14,.1); door(k,'x',1.75,2.55,.36,.5,.2); door(k,'y',1.95,2.6,.36,.5,.2); steps(k,'x',1.29,2.55,.6,.2,2,'grey'); 
    # lookout
    for a in (.4,1.1):
        for b in (.4,1.1): beam(k,(a+(-.06 if a<.7 else .06),b+(-.06 if b<.7 else .06),0),(a,b,2.15),.045,'teak')
    k.box(.33,.35,.7,1.2,.39,.75,'teak'); k.box(.35,.4,.7,.39,1.2,.75,'teak'); k.box(.24,.24,1.4,1.26,1.26,1.48,'plank')
    for u in (.3,.62,.92,1.22): k.post(u,.28,1.75,'teak',.02,1.48); k.post(.28,u,1.75,'teak',.02,1.48)
    k.box(.25,.26,1.72,1.25,.3,1.77,'teak'); k.box(.26,.3,1.72,.3,1.25,1.77,'teak'); hip(k,.35,.35,1.15,1.15,2.18,.62,'x','leafthatch',.2); ladder(k,(.02,.6,0),(.24,.6,1.5)); banner(k,'y',.22,.75,.8,1.38,.34)
    # small stone shrine, store shade
    base(k,2.3,.4,2.9,1.0,.14,'grey'); k.box(2.38,.48,.14,2.82,.92,.5,'grey'); layers(k,2.36,.46,2.84,.94,.5,3,.12,.08,'grey'); gate(k,'x',2.38,.7,.16,.26,.14,'grey')
    for x in (3.2,3.8): 
        for y in (.35,1.0): k.post(x,y,.5,'teak',.04)
    hip(k,3.2,.35,3.8,1.0,.55,.35,'x','leafthatch',.12); pots(k,((3.4,.65,.32),(3.65,.7,.28),(.45,1.75,.34),(.5,2.1,.3),(.7,1.9,.3)),'clay')
    logs(k,.35,.85,2.6,3,.13,'y'); k.fence((.1,1.6),(.1,3.7),.3); k.fence((1.5,.1),(2.9,.1),.3); banner(k,'x',1.42,3.15,.28,.74,.24)

# --- army
def barracks(k):                                        # pillared barrack range on two sides, square bastion, stone yard wall
    base(k,1.75,.2,2.88,2.88,.14); base(k,.95,1.85,1.8,2.88,.14)
    k.box(2.2,.22,.14,2.86,2.86,.8,'sand'); k.box(1.0,2.25,.14,2.2,2.86,.8,'sand')
    for u in (.28,.85,1.42): pillar(k,1.85,u,.14,.8,r=.05)
    for u in (1.1,1.55): pillar(k,u,1.92,.14,.8,r=.05)
    pillar(k,1.85,1.92,.14,.8,r=.05); k.box(1.78,.2,.8,2.88,2.88,.88,'sand'); k.box(.98,1.85,.8,1.78,2.88,.879,'sand')
    eave(k,1.82,.25,2.84,2.84,.88,.14,.08); eave(k,1.0,1.9,1.9,2.84,.879,.14,.08); leaf(k,1.9,.32,2.8,2.8,1.01); layers(k,2.0,1.95,2.75,2.7,1.0,4,.13,.12); pot(k,2.375,2.325,1.5,.08)
    k.box(.14,1.95,0,1.0,2.82,1.35,'sand'); k.box(.1,1.91,.9,1.04,2.86,.96,'carved'); eave(k,.16,1.97,.98,2.8,1.35,.1,.06); kiosk(k,.57,2.385,1.5,.28,.38)
    gate(k,'x',.14,2.38,.26,.5); win(k,'y',1.95,.57,1.05,.14,.18); win(k,'x',.14,2.38,1.05,.14,.18)
    door(k,'x',2.2,.57,.26,.46,.14); door(k,'x',2.2,1.14,.26,.46,.14)
    wall(k,.1,.1,.2,1.9); wall(k,.2,.1,.8,.2); wall(k,1.3,.1,1.75,.2)
    dummy(k,.65,1.35); dummy(k,.62,.72); dummy(k,1.12,.72); rack(k,1.5,.65,1.3)
    for i in range(3): disc(k,(1.2+i*.02,1.45+.12*i,.13),'x',.12,.02,('brass','clay')[i%2])
    banner(k,'y',.17,2.4,.25,.72,.26); banner(k,'y',1.92,.57,.3,.88,.26)
def barracks0(k):                                       # thatched timber hall on a stone foot, stakes, shrine post
    base(k,.75,1.75,2.85,2.8,.16,'grey'); k.box(1.05,2.0,.16,2.78,2.75,.68,'teak')
    for u in (.85,1.5,2.15,2.78): k.post(u,1.82,.7,'teak',.045,.16)
    k.post(.85,2.72,.7,'teak',.045,.16); hip(k,.75,1.75,2.85,2.8,.75,.8,'x','leafthatch',.18); door(k,'x',1.05,2.4,.3,.44,.16); door(k,'y',2.0,1.85,.3,.44,.16)
    shed(k,1.9,.6,2.75,1.25,.5,.64,'y','leafthatch',.04); rack(k,2.3,.68,1.2,4,.42); dummy(k,.7,.7); dummy(k,1.25,.65); dummy(k,.75,1.25)
    for i in range(13): cyl(k,.12,.12+i*.135,0,.34+.03*(i%3),.04,.04,'wood',8)
    for i in range(1,20):
        if i not in (8,9,10,11): cyl(k,.12+i*.14,.12,0,.34+.03*(i%3),.04,.04,'wood',8)
    flag(k,1.7,.14,1.3); flag(k,.5,1.5,1.35); disc(k,(1.45,1.5,.13),'x',.12,.02,'brass'); disc(k,(1.47,1.62,.13),'x',.12,.02,'clay')
def archery_range(k):                                   # long open pillared hall
    base(k,.25,1.85,2.85,2.88,.14); k.box(.3,2.4,.14,2.8,2.84,.78,'sand')
    for x in (.35,.95,1.55,2.15,2.75): pillar(k,x,1.95,.14,.78,r=.05)
    k.box(.25,1.85,.78,2.85,2.88,.86,'sand'); eave(k,.3,1.9,2.8,2.84,.86,.15,.08); layers(k,.45,2.0,2.65,2.78,.99,3,.13,.12); pot(k,.95,2.39,1.36,.07); pot(k,2.15,2.39,1.36,.07); pot(k,1.55,2.39,1.36,.07)
    door(k,'y',2.4,1.25,.28,.46,.14); 
    for i in range(4): beam(k,(2.0+i*.12,2.2,.14),(2.0+i*.12,2.38,.68),.013,'wood')
    butts(k); banner(k,'x',.28,2.6,.24,.74,.26); flag(k,.35,.2,1.2); wall(k,2.78,.1,2.88,1.6,.24); wall(k,1.5,.1,2.78,.2,.24); wall(k,.1,.1,.8,.2,.24)
def stable(k):
    base(k,1.85,.2,2.88,2.88,.08); k.box(2.76,.22,.08,2.86,2.86,.75,'sand')
    for y in (.3,.93,1.56,2.2,2.8): pillar(k,1.95,y,.08,.75,r=.05); 
    for y in (.93,1.56,2.2): k.box(2.05,y-.02,.08,2.76,y+.02,.42,'sand')
    k.box(1.85,.2,.75,2.88,2.88,.83,'sand'); eave(k,1.9,.25,2.84,2.84,.83,.14,.08); layers(k,2.05,.4,2.72,2.68,.96,2,.12,.13)
    # fodder house with a thatched roof
    k.box(.3,2.05,0,1.5,2.8,.12,'grey'); k.box(.35,2.1,.12,1.45,2.75,.62,'wash'); hip(k,.35,2.1,1.45,2.75,.7,.55,'x','leafthatch',.16); door(k,'x',.35,2.42,.3,.44,.06)
    horse(k,1.2,1.05); trough(k,.4,.45,.62,1.15); cyl(k,.6,1.55,0,.2,.25,.17,'straw',10); cyl(k,.6,1.55,.201,.36,.17,.02,'straw',10)
    wall(k,.1,.1,.2,1.85,.26); wall(k,.2,.1,1.0,.2,.26); k.fence((1.5,.1),(1.85,.1),.32); banner(k,'y',2.08,.9,.18,.6,.24); flag(k,1.6,.3,1.3)
def siege_workshop(k):
    base(k,.3,1.65,2.88,2.88,.1,'grey')
    for x in (.42,1.2,1.98,2.76):
        for y in (1.77,2.76): pillar(k,x,y,.1,.95,r=.055)
    k.box(.3,1.65,.95,2.88,2.88,1.03,'teak'); hip(k,.3,1.65,2.88,2.88,1.1,.45,'x','leafthatch',.18); hip(k,.75,1.95,2.43,2.58,1.42,.42,'x','leafthatch',.12)
    logs(k,.6,1.5,2.2,3,.15,z=.1); k.box(1.7,2.1,.42,2.6,2.42,.48,'plank')
    for x in (1.78,2.52):
        for y in (2.14,2.38): k.post(x,y,.42,'wood',.03,.1)
    catapult(k); beams(k,2.35,.25); heap(k,2.55,1.1,.22,.2,'rock',6); wheel(k,(.1,1.6,.24),'x',.23,w=.028); banner(k,'x',.38,2.27,.3,.86,.28); flag(k,2.9,1.35,1.25)
# --- trade and faith
def blacksmith(k):
    base(k,1.2,1.35,2.88,2.88,.12,'grey'); k.box(1.25,1.4,.12,2.83,2.83,.85,'grey'); eave(k,1.25,1.4,2.83,2.83,.85,.14,.08,'grey'); layers(k,1.4,1.55,2.68,2.68,.98,3,.14,.15,'grey')
    k.box(.65,2.0,0,1.2,2.7,.9,'grey'); k.box(.72,2.08,.9,1.2,2.62,1.2,'grey'); k.box(.8,2.16,1.2,1.2,2.54,2.1,'grey'); k.box(.75,2.11,2.1,1.25,2.59,2.2,'grey'); k.box(.62,2.15,.3,.66,2.55,.62,'dark'); k.box(.6,2.2,.3,.63,2.5,.4,'fire'); k.box(.45,2.05,0,.65,2.65,.28,'grey')
    for x in (1.3,2.05,2.78): pillar(k,x,.5,0,.66,'teak',.045)
    lean(k,1.15,.34,2.92,1.35,.66,.88,'y','leafthatch',.08); anvil(k,1.72,.8); pots(k,((2.4,.8,.34),),'clay'); door(k,'y',1.4,2.4,.3,.5,.08); heap(k,.42,1.4,.28,.2,'coal',9); wheel(k,(.62,.5,.24),'x',.22,w=.026)
    for i in range(3): k.box(.2,.75+i*.1,0,.75,.81+i*.1,.06,'iron')
    wall(k,.1,.1,.2,.7,.24); wall(k,.2,.1,.9,.2,.24); banner(k,'x',.8,2.35,1.35,1.98,.24); flag(k,1.05,.4,1.3)
def market(k):                                          # stepped open pavilion with a raised middle
    base(k,1.25,1.35,2.88,2.88,.16)
    for x in (1.37,2.06,2.76):
        for y in (1.47,2.11,2.76):
            if (x,y)!=(2.06,2.11): pillar(k,x,y,.16,.85,r=.05)
    k.box(1.25,1.35,.85,2.88,2.88,.93,'sand'); eave(k,1.3,1.4,2.84,2.84,.93,.15,.08); k.box(1.65,1.72,1.05,2.47,2.52,1.3,'sand'); eave(k,1.65,1.72,2.47,2.52,1.3,.12,.07); z=layers(k,1.75,1.82,2.37,2.42,1.41,3,.13,.1); pot(k,2.06,2.12,z,.1); steps(k,'x',1.19,2.11,.5,.16,2)
    stall(k,.18,.95,.75,.85,'x','cloth',('red','veg')); stall(k,.18,2.02,.75,.82,'x','linen',('brass','clay'))
    stall(k,1.05,.18,.85,.75,'y','linen',('veg','red')); stall(k,2.05,.18,.8,.75,'y','cloth',('straw','brass'))
    pots(k,((.45,.5,.38),(.72,.62,.3),(.6,.3,.26),(.3,.75,.24)),'clay')
def monastery(k):                                       # temple: porch, hall and a great carved spire, small shrines on the terrace
    base(k,.55,1.2,2.88,2.88,.3); k.box(1.75,1.6,.3,2.75,2.6,1.05,'sand'); 
    for z in (.55,.8): k.box(1.71,1.56,z,2.79,2.64,z+.06,'carved')
    spire(k,2.25,2.1,1.05,.52,1.7,n=9,shape=.68)
    k.box(1.0,1.7,.3,1.75,2.5,.9,'sand'); eave(k,1.0,1.7,1.75,2.5,.9,.12,.07); layers(k,1.05,1.78,1.75,2.42,1.0,3,.13,.1)
    for y in (1.75,2.45): pillar(k,.72,y,.3,.8,r=.05)
    k.box(.62,1.65,.8,1.02,2.55,.88,'sand'); eave(k,.65,1.68,1.0,2.52,.88,.1,.06); gate(k,'x',1.0,2.1,.24,.4,.3); steps(k,'x',.49,2.1,.6,.3,4,d=.08); win(k,'y',1.6,2.25,.5,.22,.3); win(k,'y',1.7,1.38,.5,.15,.22)
    for x,y in ((.75,1.38),(2.68,1.36)): k.box(x-.14,y-.14,.3,x+.14,y+.14,.55,'sand'); spire(k,x,y,.55,.15,.42,n=5,shape=.7)
    # court: wall with a gate, tank with steps, bull
    wall(k,.1,.1,.2,1.75,.24); wall(k,.2,.1,1.1,.2,.24); wall(k,1.75,.1,2.88,.2,.24)
    for x in (1.13,1.72): k.box(x-.08,.07,0,x+.08,.23,.62,'sand')
    k.box(1.02,.05,.62,1.83,.25,.7,'carved'); layers(k,1.12,.08,1.73,.22,.7,2,.09,.06)
    nandi(k,.55,.95,0); cyl(k,2.3,.72,0,.12,.3,.3,'sand',20); cyl(k,2.3,.72,.121,.125,.2,.2,'dark',18); k.post(1.55,.8,1.0,'brass',.03); disc(k,(1.55,.8,1.05),'x',.08,.03,'brass')
    flag(k,.5,.42,1.4); banner(k,'y',1.62,1.55,.34,.84,.18)
def pasture(k):
    paddock(k); base(k,1.9,2.0,2.78,2.78,.1,'grey'); k.box(1.95,2.05,.1,2.73,2.73,.55,'wash'); hip(k,1.95,2.05,2.73,2.73,.62,.55,'x','leafthatch',.18); door(k,'x',1.95,2.4,.36,.44,.04); rick(k,.65,2.35); trough(k,.9,.9,1.45,1.12); k.box(1.25,2.45,0,1.57,2.65,.2,'straw'); k.box(1.25,2.15,0,1.57,2.35,.2,'straw'); flag(k,2.85,.16,.95)
def dock(k):
    Z=.36; deck(k,Z,'teak'); k.box(1.75,1.95,Z,2.78,2.8,Z+.1,'sand'); k.box(1.8,2.0,Z+.1,2.75,2.77,Z+.62,'sand'); eave(k,1.8,2.0,2.75,2.77,Z+.62,.14,.08); z=layers(k,1.92,2.1,2.63,2.67,Z+.75,3,.12,.1); pot(k,2.275,2.385,z,.07); gate(k,'x',1.8,2.38,.24,.42,Z+.06); win(k,'y',2.0,2.0,Z+.28,.13,.18); banner(k,'y',1.97,2.5,Z+.14,Z+.58,.22)
    crane(k); nets(k,1.25,1.85,1.4); pots(k,((2.6,1.4,.34),(2.38,1.5,.3),(2.6,1.65,.3)),'clay',Z); k.box(2.2,.55,Z,2.42,.8,Z+.22,'plank'); basket(k,1.95,.8,'white',.11,.13,Z); flag(k,2.8,1.2,1.45,z=Z)
# --- homes
def hut0(k):                                            # round-cornered mud hut under shaggy leaf thatch with a porch
    k.box(.5,.75,0,1.85,1.8,.12,'clay'); k.box(.75,1.0,.12,1.8,1.75,.52,'wash')
    for u in (.58,1.15,1.78): k.post(u,.83,.52,'teak',.032,.12)
    k.post(.58,1.7,.52,'teak',.032,.12); hip(k,.55,.8,1.8,1.75,.56,.75,'x','leafthatch',.18); door(k,'y',1.0,1.3,.26,.38,.12); door(k,'x',.75,1.4,.24,.38,.12)
    pots(k,((.3,.7,.28),(.32,1.0,.24),(1.55,.35,.24)),'clay'); k.fence((.08,.1),(1.0,.1),.28); k.fence((.08,.1),(.08,1.85),.28); flag(k,1.4,.3,.85,.22,.34)
def hut1(k):                                            # house on stilts of the wet lands
    for x in (.7,1.25,1.8):
        for y in (.9,1.7): k.post(x,y,.42,'teak',.045)
    k.box(.58,.75,.42,1.88,1.82,.48,'plank'); k.box(.85,.95,.48,1.82,1.76,.9,'leafthatch'); k.gable(.68,.85,1.85,1.8,.92,.72,'x','leafthatch','plank',.16,.11); door(k,'x',.85,1.35,.24,.36,.48); win(k,'y',.95,1.35,.6,.16,.16,'teak'); ladder(k,(.3,1.27,0),(.6,1.27,.5),(0,.18),4)
    logs(k,1.0,1.5,1.15,2,.1); pots(k,((1.55,1.1,.24),(.35,.6,.28)),'clay'); k.fence((.08,.1),(.9,.1),.28); k.fence((.08,.1),(.08,.95),.28)
    for x in (1.15,1.75): k.post(x,.35,.6,'wood',.02)
    beam(k,(1.1,.35,.58),(1.8,.35,.58),.012,'linen'); k.box(1.28,.34,.24,1.62,.36,.57,'cloth')
def house0(k):                                          # stone house with a pillared porch, flat roof and roof kiosk
    base(k,.5,.55,1.88,1.88,.14); k.box(.8,.95,.14,1.85,1.85,.72,'wash')
    for x in (.6,1.2,1.8): pillar(k,x,.68,.14,.72,r=.038)
    k.box(.5,.55,.72,1.88,1.88,.78,'sand'); eave(k,.55,.6,1.84,1.84,.78,.12,.07); leaf(k,.62,.67,1.78,1.78,.89); kiosk(k,1.45,1.45,.92,.24,.34); gate(k,'x',.8,1.4,.22,.4,.14); gate(k,'y',.95,1.5,.22,.4,.14); steps(k,'y',.49,1.5,.4,.14,2)
    pots(k,((.3,1.6,.28),(.32,1.3,.24),(.65,.9,.26)),'clay'); wall(k,.08,.08,.16,1.88,.22); wall(k,.16,.08,1.1,.16,.22); banner(k,'x',.55,.9,.2,.66,.2)
def house1(k):                                          # merchant's house round a tall front, balcony windows, layered roof
    base(k,.7,.45,1.86,1.86,.12); k.box(.74,.5,.12,1.82,1.82,1.2,'sand'); k.box(.7,.46,.64,1.86,1.86,.7,'carved'); eave(k,.74,.5,1.82,1.82,1.2,.13,.07); z=layers(k,.88,.64,1.68,1.68,1.31,3,.14,.13); pot(k,1.28,1.16,z,.08)
    gate(k,'x',.74,1.15,.24,.42,.08); 
    for u in (.85,1.45): win(k,'x',.74,u,.82,.17,.24)
    for u in (1.0,1.55): win(k,'y',.5,u,.82,.17,.24); win(k,'y',.5,u,.28,.14,.2)
    k.box(.3,1.3,0,.74,1.86,.45,'wash'); eave(k,.32,1.32,.72,1.84,.45,.08,.05); steps(k,'x',.64,1.15,.36,.12,2)
    pots(k,((.4,.85,.28),(1.6,.25,.26),(1.35,.22,.22)),'clay'); wall(k,.08,.08,.16,1.2,.22); wall(k,.16,.08,1.0,.16,.22); banner(k,'y',.47,1.275,.62,1.12,.2)
# --- work
def mill(k):                                            # millstones under an open pillared roof, turned by a pole; grain jars, store
    base(k,.35,.4,1.35,1.4,.12)
    for x in (.45,1.25):
        for y in (.5,1.3): pillar(k,x,y,.12,.85,r=.042)
    k.box(.36,.41,.85,1.34,1.39,.92,'sand'); eave(k,.4,.45,1.3,1.35,.92,.13,.07); z=layers(k,.5,.55,1.2,1.25,1.03,3,.12,.1); pot(k,.85,.9,z,.08)
    cyl(k,.85,.9,.12,.3,.3,.3,'grey',18); cyl(k,.85,.9,.301,.42,.2,.2,'rock',18); beam(k,(.85,.9,.5),(.05,.55,.5),.026,'wood'); k.post(.85,.9,.55,'wood',.03,.42)
    lathe(k,.3,1.62,[(0,.24),(.35,.31),(.7,.26),(.82,.18)],'clay',18); lathe(k,.3,1.62,[(.78,.34),(.84,.34),(1.12,.04)],'leafthatch',16); lathe(k,1.72,1.15,[(0,.17),(.25,.21),(.48,.17),(.55,.12)],'clay',16); lathe(k,1.72,1.15,[(.52,.24),(.56,.24),(.74,.03)],'leafthatch',16)
    for x,y in ((1.62,.45),(1.78,.55),(1.65,.65)): cyl(k,x,y,0,.2,.09,.05,'linen',8)
    basket(k,1.5,1.55,'straw'); flag(k,1.85,.3,1.05);
def lumber_camp(k):
    for x in (.35,1.7):
        for y in (.7,1.7): k.post(x,y,.7,'teak',.05)
    k.box(.28,.63,.7,1.77,1.77,.77,'teak'); hip(k,.35,.7,1.7,1.7,.82,.6,'x','leafthatch',.18); logs(k,.42,1.6,1.05,4,.15); sawing(k,.8,1.85,.25); beam(k,(1.25,.09,.33),(1.25,.43,.42),.012,'iron'); cyl(k,.15,1.0,0,.16,.1,.09,'wood',10); beam(k,(.15,1.0,.17),(.15,.8,.42),.014,'wood'); banner(k,'x',.28,1.4,.15,.65,.24); flag(k,.55,.25,.95)
def mining_camp(k):
    q=[(.95,1.05),(1.9,1.0),(1.92,1.92),(.9,1.9)]
    k.mesh([(*p,0) for p in q]+[(1.12,1.22,.65),(1.7,1.25,.9),(1.68,1.75,1.0),(1.1,1.72,.75)],[(3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)],'rock')
    for y in (1.24,1.76): pillar(k,.86,y,0,.6,r=.04)
    k.box(.76,1.12,.6,1.0,1.88,.68,'sand'); k.box(.88,1.3,0,1.02,1.7,.6,'dark')
    for x in (1.05,1.8):
        for y in (.3,.85): k.post(x,y,.5,'teak',.04)
    hip(k,1.05,.3,1.8,.85,.55,.36,'x','leafthatch',.14); heap(k,1.4,.56,.24,.24,'ore',7,2); cart(k,.35,.95,'ore'); basket(k,.3,.5,'ore'); basket(k,.58,.62,'ore'); basket(k,.6,.32,'rock'); picks(k,.85,.32); heap(k,.4,1.75,.22,.22,'ore',8,5); flag(k,.15,.12,1.0)
def tower(k):
    base(k,.14,.14,.86,.86,.2); k.box(.2,.2,.2,.8,.8,1.35,'sand'); k.box(.17,.17,.72,.83,.83,.78,'carved'); eave(k,.2,.2,.8,.8,1.35,.12,.06); 
    for a in (.24,.76):
        for b in (.24,.76): pillar(k,a,b,1.46,1.82,r=.035)
    k.box(.17,.17,1.82,.83,.83,1.88,'sand'); eave(k,.2,.2,.8,.8,1.88,.1,.05); layers(k,.26,.26,.74,.74,1.97,3,.11,.08); pot(k,.5,.5,2.3,.07)
    gate(k,'x',.2,.5,.18,.34,.12); banner(k,'y',.17,.5,.66,1.28,.22); banner(k,'x',.17,.5,.82,1.3,.2)

STYLE="Country: Rajput and Chola kingdoms of India around 1200. Carved sandstone of muted rose-brown with grey weathering and pale lichen, clearly darker in the joints and under ledges, never yellow, fine horizontal mouldings, rows of small carved relief too fine to read as figures, stone pillars with bracket heads, sloping stone eaves, roofs of many receding stone ledges, small brass finials, small domed stone kiosks on four pillars. Poor buildings have washed mud walls, dark teak posts and thick shaggy roofs of brown palm-leaf thatch. Grey blocks are granite. No onion domes, no pointed arches, no tiles, no bright paint, no writing"
SHEETS=dict(
  india_town_center=[("india_town_center",town_center,4,"royal audience hall: high moulded sandstone terrace with a broad stair, open hall with rows of carved pillars and brackets on both fronts, sloping stone eaves, leaf-shaped battlements, closed upper hall with carved windows, roof of receding stone ledges crowned by a ribbed stone cushion with a brass finial, three small domed kiosks on the corners, baskets of fruit and clay jars, resting stone bull by the low yard wall")],
  india_castle=[("india_castle",castle,4,"hill fort of a king: high sandstone walls with leaf-shaped battlements, four mighty round leaning bastions each with a small domed kiosk on pillars, gate between two round towers with a dark open passage under a pillared gallery, palace keep of two storeys with carved windows, sloping stone eaves and domed kiosks; the gate passage is a real transparent hole; wall tops are solid stone")],
  india_town_center0=[("india_town_center0",town_center0,4,"early village assembly hall: long hall of washed mud walls on a granite foot, open porch of dark teak posts, great shaggy hipped roof of brown palm-leaf thatch with a small raised gable vent, wooden lookout on four posts with a thatched cap and a ladder, small granite shrine with a stepped roof, small thatched shade over clay jars, trunks, rail fence")],
  india_army=[("india_barracks",barracks,3,"barracks: sandstone ranges with an open gallery of carved pillars on two sides, stone eaves, leaf-shaped battlements, small stepped roof, square bastion with a domed kiosk, straw training dummies, rack of spears and round brass shields in the open transparent yard, low stone wall"),
    ("india_archery_range",archery_range,3,"archery range: long open sandstone hall with a row of carved pillars, sloping eave and a low roof of receding ledges with three brass finials, open transparent yard with three round straw targets on wooden easels (plain straw with a pale ring and a dull red centre), bow stand, basket of arrows, low stone wall"),
    ("india_stable",stable,3,"stable: long row of open stalls between carved stone pillars with low stone partitions and a flat stone roof with an eave, small fodder house with washed walls under palm-leaf thatch, one brown horse standing in the open transparent yard, water trough, heap of hay, low stone wall"),
    ("india_siege_workshop",siege_workshop,3,"siege workshop: high open carpenters' hall on carved stone pillars under a two-stage roof of palm-leaf thatch, half-built wooden catapult on wheels in front of it, squared beams, trunks, a spare wheel, stone shot; the yard is open and transparent")],
  india_trade=[("india_barracks0",barracks0,3,"early barracks: teak plank hall on a granite foot with an open porch of dark posts under a great hipped roof of palm-leaf thatch, thatched lean-to over a rack of spears, straw training dummies, round brass and hide shields, fence of rough stakes; open transparent yard"),
    ("india_blacksmith",blacksmith,3,"blacksmith's forge: soot-darkened granite house with a roof of receding ledges, heavy sooty granite chimney over an open hearth with a dull ember glow, open thatched porch on teak posts with an iron anvil on a stump, clay water jar, charcoal heap, iron bars, cart wheel, low stone wall"),
    ("india_market",market,3,"market: open sandstone pavilion on carved pillars with sloping eaves and a raised stepped roof with a brass finial, four stalls with plain worn cloth awnings (two pure magenta, two faded undyed linen, no stripes), baskets of mangoes, spices, grain and brass pots, tall clay jars"),
    ("india_monastery",monastery,3,"small stone temple: pillared porch with a stair, hall with a stepped roof, tall curved ribbed temple spire with a brass finial, two tiny shrines on the moulded terrace, resting stone bull, round stone basin, brass lamp column, low court wall with a carved gateway; the court is open and transparent")],
  india_land=[("india_pasture",pasture,3,"fenced cattle paddock: weathered wooden rail fence all round, small byre with washed walls under palm-leaf thatch in the far corner, round hayrick, water trough, two straw bales, no animals; everything inside the fence is open and fully transparent"),
    ("india_dock",dock,3,"fishing dock: weathered plank decks on round teak piles that end cleanly at the bottom, small carved sandstone dock house with a sloping eave and a stepped roof, wooden hoisting crane with a crate on its rope, fishing net drying on a rack, clay jars, basket of fish; no water, everything between and under the piles is transparent")],
  india_homes=[("india_hut0",hut0,2,"poor cottage: washed mud walls on a red clay foot, porch of thin teak posts, big shaggy hipped roof of brown palm-leaf thatch, clay jars, rail fence"),
    ("india_hut1",hut1,2,"poor house on teak stilts with walls of woven palm leaf and a steep gabled palm-leaf thatch roof, short ladder, firewood underneath, clay jars, washing line with a clean magenta cloth, rail fence; open and transparent under the floor"),
    ("india_house0",house0,2,"well-kept family house: washed walls, porch with carved sandstone pillars, sloping stone eave, flat roof with leaf-shaped battlements and a small domed kiosk, clay jars, low stone wall"),
    ("india_house1",house1,2,"merchant's tall sandstone town house: two storeys with carved windows under small hoods, sloping eave, stepped roof with a brass finial, low side room, clay jars, low stone wall")],
  india_work=[("india_mill",mill,2,"grain mill: heavy round granite millstones under a small open pavilion on four carved pillars with a stepped roof, long wooden turning pole, two big clay grain jars with thatched lids, flour sacks, basket of grain"),
    ("india_lumber_camp",lumber_camp,2,"lumber camp: open timber store with a hipped palm-leaf thatch roof on teak posts, no walls, big stack of round trunks with bark and pale sawn ends, trunk on sawhorses with a saw, chopping stump with an axe"),
    ("india_mining_camp",mining_camp,2,"mining camp: dark shaft mouth framed by carved stone pillars in a small grey rock knoll, small open shed with palm-leaf thatch over a heap of ore, handcart full of rusty ore, wicker baskets of ore and stone, two iron pickaxes, heap of ore lumps"),
    ("india_tower",tower,1,"slender watch tower: carved sandstone shaft on a moulded foot with a small dark door, sloping eave, open pillared lookout floor, small stepped stone roof with a brass finial")],
)
# --- embassy ----------------------------------------------------------------------------------------------------------------
def embassy(k):                                         # guest pavilion: high plinth, open pillared front hall, two roof kiosks and a balcony room
    base(k,.5,.5,1.9,1.9,.3); steps(k,'x',.46,1.2,.62,.29,4,d=.08); k.box(1.0,.95,.3,1.86,1.86,.86,'wash')
    for u in (.62,1.0,1.4,1.78): pillar(k,.62,u,.3,.84,r=.042)
    for u in (1.0,1.4,1.78): pillar(k,u,.62,.3,.84,r=.042)
    k.box(.53,.53,.84,1.89,1.89,.91,'sand'); eave(k,.56,.56,1.86,1.86,.91,.15,.08); leaf(k,.64,.64,1.8,1.8,1.03)
    k.box(1.02,1.0,1.03,1.76,1.76,1.36,'sand'); eave(k,1.02,1.0,1.76,1.76,1.36,.12,.07); layers(k,1.1,1.08,1.68,1.68,1.46,3,.09,.09); [win(k,'x',1.02,u,1.1,.15,.18) for u in (1.2,1.55)]; [win(k,'y',1.0,u,1.1,.15,.18) for u in (1.22,1.56)]
    kiosk(k,.8,1.66,1.04,.15,.26); kiosk(k,1.66,.8,1.04,.15,.26); gate(k,'x',1.0,1.2,.24,.42,.3); gate(k,'y',.95,1.4,.22,.4,.3)
    envoy(k,c='teak'); chest(k,.3,.42,0,.24,.15); chest(k,.62,.24,0,.16,.24); pots(k,((.32,1.66,.22),),'clay')
SHEETS['india_embassy']=[("india_embassy",embassy,2,"graceful guest pavilion of rose-brown carved sandstone on a high moulded plinth with a broad flight of stairs, open hall with slender bracketed pillars on both visible sides, wide sloping stone eave, upper room with carved stone windows and a low stepped roof, two small domed kiosks on the roof corners, not a temple, no spire, no statue; on each side of the front a tall pole with one long narrow flat magenta banner, two closed gift chests in the forecourt; a dignified guest house for foreign envoys, no religious signs, no chimney, no workshop clutter")]
def gun_tower(k):                                       # round leaning bastion
    lathe(k,.5,.5,[(0,.5),(.1,.5),(.1,.47),(.5,.44),(.5,.465),(.57,.465),(.57,.43),(.96,.41),(1.02,.48),(1.14,.48)],'sand',32); breastwork(k,.5,.5,.48,1.14,'sand',.2,.12)
    for i in range(16):                                 # two leaf points on every merlon
        t=math.radians(45*(i//2)+(15 if i%2 else 30)); x,y=.5+.42*math.cos(t),.5+.42*math.sin(t); pin_(k,x-.05,y-.05,x+.05,y+.05,1.34)
    for a in ('x','y'): gun(k,a,.04,.5,1.24); port(k,a,.075,.5,.76,c='carved')
    k.mesh([(.05,.24,.58),(.24,.05,.58),(.24,.05,.95),(.05,.24,.95)],[(0,1,2,3)],'cloth')
def keep(k):                                            # the watch tower grown up: battlements, corner kiosks, pillared lookout
    base(k,.08,.08,.92,.92,.26); k.box(.13,.13,.26,.87,.87,1.75,'sand'); k.box(.1,.1,.85,.9,.9,.92,'carved'); k.box(.1,.1,1.4,.9,.9,1.47,'carved'); k.box(.06,.06,1.75,.94,.94,1.87,'sand'); leaf(k,.06,.06,.94,.94,1.87)
    for x in (.17,.83):
        for y in (.17,.83): kiosk(k,x,y,1.9,.11,.22)
    k.box(.3,.3,1.87,.7,.7,2.2,'sand'); eave(k,.3,.3,.7,.7,2.2,.1,.05)
    for a in (.34,.66):
        for b in (.34,.66): pillar(k,a,b,2.3,2.6,r=.032)
    k.box(.27,.27,2.6,.73,.73,2.66,'sand'); eave(k,.3,.3,.7,.7,2.66,.1,.05); layers(k,.34,.34,.66,.66,2.75,3,.1,.06); pot(k,.5,.5,3.05,.06)
    gate(k,'x',.13,.5,.18,.36,.16); win(k,'y',.13,.3,1.02,.1,.2); win(k,'x',.13,.3,1.02,.1,.2); banner(k,'y',.1,.64,.72,1.66,.24); banner(k,'x',.1,.68,.72,1.66,.22)
SHEETS['india_towers']=[("india_bombard_tower",gun_tower,1,"squat round leaning gun bastion of carved sandstone with moulded foot and one carved band, very thick walls, flat solid stone gun platform on top ringed by broad low merlons with pointed leaf tops, two short thick dark iron bombards looking out through the gaps, one to the lower left and one to the lower right, one round black gun port in a carved stone ring under each, one clean magenta banner on the near side"),
    ("india_keep",keep,1,"strong tall tower keep of carved sandstone: moulded foot with a small dark door in a stepped frame, two carved bands, projecting top with leaf-shaped battlements and a small domed stone kiosk on each corner, in the middle a raised open pillared lookout with sloping eaves, a roof of receding stone ledges and a brass finial, carved windows, two long clean magenta banners")]
# --- buildings of single peoples --------------------------------------------------------------------------------------------
def harbour(k):                                         # Chola harbour: carved quay on the dock's plan, pillared pavilion store, squat bastion
    Z=.36
    for x0,y0,x1,y1 in ((1.0,1.15,2.88,2.88),(.1,1.75,1.0,2.55),(1.75,.1,2.5,1.15)):
        k.box(x0-.05,y0-.05,0,x1,y1,.09,'sand'); k.box(x0,y0,.09,x1,y1,.16,'sand'); k.box(x0-.03,y0-.03,.16,x1,y1,.21,'carved'); k.box(x0+.01,y0+.01,.21,x1,y1,Z-.07,'sand'); k.box(x0-.05,y0-.05,Z-.07,x1,y1,Z-(x0!=1)*.003,'sand')
    for x,y in ((.2,1.85),(.2,2.45),(1.85,.2),(2.4,.2),(1.12,1.27)): lathe(k,x,y,[(Z,.07),(Z+.05,.07),(Z+.06,.045),(Z+.13,.045),(Z+.15,.07),(Z+.2,.03)],'grey',12)   # mooring posts
    for i in range(3): k.box(1.16,1.15-.1*(3-i),0,1.66,1.15,.09*(i+1),'sand')   # steps to the water
    # bastion
    x,y=1.42,2.4; lathe(k,x,y,[(Z,.45),(Z+.1,.45),(Z+.12,.41),(Z+.5,.38),(Z+.52,.41),(Z+.58,.41),(Z+.6,.37),(Z+.98,.36),(Z+1.04,.43),(Z+1.14,.43)],'sand',28); breastwork(k,x,y,.43,Z+1.14,'sand',.15,.09,n=10)
    for i in range(20): t=math.radians(36*(i//2)+(12 if i%2 else 24)); u,v=x+.385*math.cos(t),y+.385*math.sin(t); pin_(k,u-.04,v-.04,u+.04,v+.04,Z+1.29)
    for t in (188,212,238,262): a=math.radians(t); beam(k,(x+.35*math.cos(a),y+.35*math.sin(a),Z+.68),(x+.35*math.cos(a),y+.35*math.sin(a),Z+.9),.032,'dark')
    k.box(x-.43,y-.16,Z,x-.36,y+.16,Z+.46,'carved'); k.box(x-.45,y-.1,Z,x-.38,y+.1,Z+.4,'dark')
    # pavilion store
    base(k,2.0,1.42,2.84,2.84,.1,z=Z); k.box(2.3,1.72,Z+.1,2.82,2.82,Z+.66,'sand')
    for v in (1.5,1.93,2.36,2.78): pillar(k,2.07,v,Z+.1,Z+.66,r=.042)
    for u in (2.43,2.78): pillar(k,u,1.5,Z+.1,Z+.66,r=.042)
    k.box(2.0,1.43,Z+.66,2.85,2.85,Z+.73,'sand'); eave(k,2.03,1.46,2.83,2.83,Z+.73,.14,.08); z=layers(k,2.12,1.55,2.75,2.75,Z+.86,4,.11,.085)
    for v in (1.9,2.15,2.4): pot(k,2.435,v,z,.05)
    gate(k,'x',2.3,2.14,.18,.36,Z+.1); pots(k,((2.18,1.72,.24),(2.18,2.55,.26)),'clay',Z+.1)
    M=k.M; k.M=M@Matrix.Translation((-.02,-.56,0)); crane(k); k.M=M
    pots(k,((1.72,1.32,.3),(1.9,1.28,.26)),'clay',Z); basket(k,1.95,.75,'white',.11,.13,Z); k.box(2.15,.5,Z,2.38,.74,Z+.22,'plank'); basket(k,.5,1.95,'red',.11,.15,Z); basket(k,.75,2.0,'straw',.11,.15,Z); nandi(k,.4,2.36,Z)
    k.mesh([(1.07,2.1,Z+.16),(1.18,1.98,Z+.16),(1.18,1.98,Z+.62),(1.07,2.1,Z+.62)],[(0,1,2,3)],'cloth'); banner(k,'y',1.5,2.6,Z+.14,Z+.6,.22); flag(k,2.82,1.22,1.5,z=Z)
SHEETS['india_harbour']=[("india_harbour",harbour,3,"fortified stone harbour of a Chola port: solid quay of carved rose-brown sandstone with horizontal mouldings and one band of fine relief, dark and weedy toward its foot, two short stone piers with round granite mooring posts, steps down to the water, squat round leaning defence bastion with narrow dark slits and leaf-shaped battlements, long open pillared pavilion warehouse with a wide sloping stone eave and a low roof of receding ledges with three small brass finials, wooden hoisting crane with a crate on its rope, clay jars, baskets of spice, a small resting granite bull; the three cloths are exactly pure magenta #FF00FF with as much blue as red, never crimson or rose; the quay is solid stone with a paved top; no water, nothing below the foot of the quay, no grass and no loose stones at its foot")]
# --- places of learning -----------------------------------------------------------------------------------------------------
def university(k):                                      # court of the stars: giant stone sundial with a stair on its edge, pillared study halls
    x0,x1,y0,y1,T=.82,1.12,.42,2.02,1.55
    k.mesh([(x,y,z) for x in (x0,x1) for y,z in ((y0,0),(y1,0),(y1,T),(y0,.1))],[(0,1,2,3),(7,6,5,4),(0,4,5,1),(1,5,6,2),(2,6,7,3),(3,7,4,0)],'sand')
    for i in range(16): y=y0+(y1-y0)*i/16; z=.1+(T-.1)*i/16; k.box(x0+.07,y,z-.02,x1-.07,y+.1,z+.09,'carved')
    for x in (x0-.012,x1-.05): k.mesh([(u,v,z) for u in (x,x+.062) for v,z in ((y0,.0),(y1,T-.1),(y1,T+.1),(y0,.2))],[(0,1,2,3),(7,6,5,4),(0,4,5,1),(1,5,6,2),(2,6,7,3),(3,7,4,0)],'sand')
    k.box(x0-.04,y1,0,x1+.04,y1+.24,T,'sand'); kiosk(k,(x0+x1)/2,y1+.12,T+.02,.17,.28)
    for z in (.3,.62): k.box(x0-.02,1.5,z,x0+.03,1.72,z+.2,'dark')
    def quad(x,s,y,r=.56,t=.1,w=.3,n=12):               # quarter hoop that the shadow falls on
        P=[(x+s*R*math.sin(a),.1+r+.06-R*math.cos(a)) for R in (r,r+t) for a in [math.pi/2*i/n for i in range(n+1)]]; m=n+1
        k.mesh([(u,v,z) for v in (y,y+w) for u,z in P],[(i,i+1,m+i+1,m+i) for i in range(n)]+[(2*m+i,2*m+i+1,3*m+i+1,3*m+i) for i in range(n)]+[(i,i+1,2*m+i+1,2*m+i) for i in range(n)]+[(m+i,m+i+1,3*m+i+1,3*m+i) for i in range(n)]+[(0,m,3*m,2*m),(n,m+n,3*m+n,2*m+n)],'wash'); k.box(*sorted((x+s*(r-.02),x+s*(r+t+.03)))[:1],y+.06,0,sorted((x+s*(r-.02),x+s*(r+t+.03)))[1],y+w-.06,.1+r,'sand')
    quad(x0,-1,.95); quad(x1,1,.95)
    # study halls on two sides with an open upper pavilion where they meet
    base(k,1.3,2.15,2.88,2.88,.14); base(k,2.15,.25,2.88,2.2,.14); k.box(1.4,2.5,.14,2.86,2.86,.78,'sand'); k.box(2.5,.28,.14,2.86,2.5,.78,'sand')
    for u in (1.42,1.82): pillar(k,u,2.24,.14,.78,r=.045)
    for u in (.36,.8,1.24,1.68,2.24): pillar(k,2.24,u,.14,.78,r=.045)
    k.box(1.32,2.16,.78,2.88,2.88,.86,'sand'); k.box(2.16,.27,.78,2.88,2.2,.859,'sand'); eave(k,1.36,2.2,2.84,2.84,.86,.14,.08); eave(k,2.2,.31,2.84,2.3,.859,.14,.08); leaf(k,2.28,.38,2.8,2.1,.99); leaf(k,1.42,2.28,2.1,2.8,.99)
    k.box(2.14,2.14,.99,2.86,2.86,1.12,'sand'); [pillar(k,a,b,1.12,1.52,r=.04) for a in (2.22,2.5,2.78) for b in (2.22,2.78)]; k.box(2.14,2.14,1.52,2.86,2.86,1.58,'sand'); eave(k,2.18,2.18,2.82,2.82,1.58,.13,.07); z=layers(k,2.26,2.26,2.74,2.74,1.68,3,.1,.08); pot(k,2.5,2.5,z,.07)
    for u in (.58,1.02,1.46): door(k,'x',2.5,u,.2,.42,.14)
    win(k,'y',.28,2.68,.34,.14,.22)
    # desks, second instrument, wall
    for p in ((1.55,.5),(1.75,1.0)): lectern(k,*p,c='teak')
    wall(k,.1,.1,.2,1.9,.22); wall(k,.2,.1,.95,.2,.22); wall(k,1.5,.1,2.1,.2,.22); armillary(k,.5,2.45,0,.24,'grey',.34); pots(k,((1.25,.25,.24),),'clay')
    banner(k,'y',.27,2.38,.22,.72,.18); flag(k,1.9,.35,1.25); banner(k,'x',.78,2.15,.55,1.2,.18)
SHEETS['india_university']=[("india_university",university,3,"school with an observatory, a place of learning and not a temple: in its court a giant sundial of smooth stone, a tall thin triangular ramp with a narrow stair climbing its sloping edge to a tiny domed kiosk, and on both sides of the ramp a great upright quarter-circle hoop of pale polished stone with fine scale marks; behind it low study halls of carved rose-brown sandstone with open rows of bracketed pillars, sloping stone eaves and leaf-shaped battlements, an open pillared upper pavilion with a low stepped roof at the corner, armillary sphere of bronze rings on a granite foot, wooden reading desks with open palm-leaf books, low court wall; no temple spire, no statue, no writing; the court is open and transparent")]
# --- wonder -------------------------------------------------------------------------------------------------------------
def wonder(k):                                          # temple mountain: great curved spire gathered from smaller ones, stepped halls before it, four corner spires
    base(k,.25,.25,4.75,4.75,.36); base(k,.72,.72,4.6,4.6,.34,z=.36); Z=.7
    for a in ('x','y'):                                 # row of small niches along the foot
        for i in range(13):
            u=.55+i*.325
            if abs(u-2.5)>.6: k.box(*((.17,u-.08,.1,.22,u+.08,.27) if a=='x' else (u-.08,.17,.1,u+.08,.22,.27)),'dark')
    steps(k,'x',.22,2.5,1.0,.355,4,d=.05); steps(k,'x',.72,2.5,.9,.34,4,d=.08); [k.box(.3,2.5+s*.54-.06,.36,.72,2.5+s*.54+.06,Z+.04,'carved') for s in (-1,1)]
    steps(k,'y',.22,2.95,.9,.355,4,d=.05); steps(k,'y',.72,2.95,.8,.34,4,d=.08)
    # sanctum and its spires
    cx,cy=3.05,2.5; k.box(cx-.98,cy-.98,Z,cx+.98,cy+.98,1.75,'sand')
    for z in (.95,1.2,1.5): k.box(cx-1.03,cy-1.03,z,cx+1.03,cy+1.03,z+.07,'carved')
    eave(k,cx-.95,cy-.95,cx+.95,cy+.95,1.72,.16,.1)
    spire(k,cx,cy,1.8,.92,2.35,n=14,shape=.7)
    for dx,dy in ((-1,0),(0,-1),(1,0),(0,1)): spire(k,cx+dx*.62,cy+dy*.62,1.8,.42,1.35,n=9,shape=.72)
    for dx in (-1,1):
        for dy in (-1,1): spire(k,cx+dx*.72,cy+dy*.72,1.8,.27,.85,n=7,shape=.72)
    for f,p,u in (('y',cy-.98,cx),('x',cx-.98,cy)):
        if f=='y': k.box(u-.34,p-.2,Z,u+.34,p,1.5,'sand'); gate(k,f,p-.2,u,.3,.56,Z); eave(k,u-.34,p-.2,u+.34,p+.1,1.5,.1,.07); layers(k,u-.3,p-.16,u+.3,p+.2,1.6,3,.1,.07)
        for e in (-.68,.68): win(k,f,p,u+e,.98,.2,.34)
    # halls in front, each lower than the one behind
    k.box(1.35,1.6,Z,2.1,3.4,1.5,'sand'); eave(k,1.35,1.6,2.15,3.4,1.5,.15,.09); z=layers(k,1.42,1.72,2.15,3.28,1.66,5,.13,.1); [pot(k,1.78,y,z,.07) for y in (2.3,2.7)]
    for u in (1.85,3.15): win(k,'x',1.35,u,.95,.2,.3)
    win(k,'y',1.6,1.72,.95,.24,.3)
    k.box(.84,1.9,Z,1.35,3.1,Z+.06,'carved'); [pillar(k,.93,y,Z+.06,1.32,r=.06) for y in (1.98,2.28,2.72,3.02)]; k.box(.82,1.88,1.32,1.4,3.12,1.4,'sand'); eave(k,.86,1.92,1.36,3.08,1.4,.14,.08); layers(k,.92,2.0,1.4,3.0,1.53,3,.11,.09); gate(k,'x',1.35,2.5,.34,.52,Z)
    # corner shrines, lamp pillars, resting bulls
    for x,y in ((1.05,4.2),(4.25,4.25),(4.2,1.05),(1.05,1.05)): base(k,x-.25,y-.25,x+.25,y+.25,.1,z=Z); k.box(x-.22,y-.22,Z+.1,x+.22,y+.22,1.15,'sand'); gate(k,'x',x-.22,y,.13,.24,Z+.1); gate(k,'y',y-.22,x,.13,.24,Z+.1); eave(k,x-.21,y-.21,x+.21,y+.21,1.13,.09,.05); spire(k,x,y,1.2,.22,.75,n=7,shape=.72)
    for y in (1.72,3.28): nandi(k,.38,y,.36,'grey')
    for y in (2.12,2.88): k.box(.82,y-.1,Z+.1,.84,y+.1,1.26,'cloth')
    for u in (2.35,3.75): banner(k,'y',cy-1.03,u,1.0,1.66,.22)
    banner(k,'x',1.33,1.68,.9,1.44,.13); flag(k,.5,.5,1.75,.36,.62,z=.36); flag(k,4.5,.5,1.75,.36,.62,z=.36)
SHEETS['india_wonder']=[("india_wonder",wonder,5,"the greatest building of the kings, a colossal temple mountain of rose-brown carved sandstone: two high moulded terraces with broad stairs on both fronts, one immense curved and ribbed tower that is gathered from many smaller towers leaning against its sides, crowned by a ribbed stone cushion and a brass finial, in front of it two halls with roofs of receding ledges, each lower than the last, and an open porch of bracketed pillars, four slim corner shrines with their own curved spires, resting granite bulls beside the stair; rich horizontal mouldings and fine rows of small relief, deep shadows between the ledges; crisp and noble; no lotus-bud towers, no human figures, no writing")]
