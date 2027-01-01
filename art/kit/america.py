"""Mexico and the Andes around 1400: stepped stone platforms, steep thatch, bright plaster, fitted stone; no wheels, no horses, no iron (Aztecs, Incas)."""
from yard import *
COL.update(plast=(.74,.68,.56),redp=(.42,.11,.06),fit=(.34,.32,.28),thick=(.46,.37,.19),clay=(.45,.22,.12),copper=(.50,.24,.10),reed=(.55,.46,.22),teal=(.08,.28,.26),gold=(.58,.40,.10),maize=(.70,.48,.12))

# --- helpers
def frust(k,x0,y0,x1,y1,z0,z1,t,c):                     # block with leaning sides
    a=[(x0,y0),(x1,y0),(x1,y1),(x0,y1)]; b=[(x0+t,y0+t),(x1-t,y0+t),(x1-t,y1-t),(x0+t,y1-t)]
    k.mesh([(*p,z0) for p in a]+[(*p,z1) for p in b],[(3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)],c)
def plat(k,x0,y0,x1,y1,z,h,c='fit',band='plast'):       # one step of a platform: leaning foot, upright framed panel above
    frust(k,x0,y0,x1,y1,z,z+h*.55,h*.22,c); t=h*.1; k.box(x0+t,y0+t,z+h*.55,x1-t,y1-t,z+h,c)
    if band:
        for e,f in ((.56,.66),(.9,1.0)): k.box(x0+t-.025,y0+t-.025,z+h*e,x1-t+.025,y1-t+.025,z+h*f+(.004 if f==1 else 0),band)
def stair(k,ax,p,u,w,h,run,n=6,c='fit',rail='plast',z=0,q=None):   # steep stairs with side walls, from p-run up to p
    q=p-run
    for i in range(n): a=q+run*i/n; k.box(*((a,u-w/2,z,p+.02,u+w/2,z+h*(i+1)/n) if ax=='x' else (u-w/2,a,z,u+w/2,p+.02,z+h*(i+1)/n)),c)
    for s in (-1,1):
        v0=u+s*(w/2)-(.07 if s<0 else 0); v1=v0+.07; m=lambda x,v,zz:(x,v,zz) if ax=='x' else (v,x,zz)
        A=[m(q-.05,v0,z),m(p,v0,z),m(p,v0,z+h+.06),m(q-.05,v0,z+.1),m(q-.05,v1,z),m(p,v1,z),m(p,v1,z+h+.06),m(q-.05,v1,z+.1)]; k.mesh(A,[(0,1,2,3),(7,6,5,4),(3,2,6,7),(0,3,7,4),(1,5,6,2),(0,4,5,1)],rail)
def teeth(k,x0,y0,x1,y1,z,c='plast',step=.3):           # stepped battlements
    merlon_row(k,x0,y0,x1,y1,z,c,step,.06,top=lambda k,a,b,d,e,g:(k.box(a,b,g,d,e,g+.07,c),k.box(*((a+(d-a)*.28,b,g+.07,d-(d-a)*.28,e,g+.14) if d-a>e-b else (a,b+(e-b)*.28,g+.07,d,e-(e-b)*.28,g+.14)),c)))
def portal(k,ax,p,u,z=0,w=.26,h=.44,c='redp'):          # doorway narrower at the top, painted frame
    for g,e,q in ((.02,.06,c),(.035,0,'dark')):
        a=[(u-w/2-e,z),(u+w/2+e,z),(u+w*.38+e,z+h+e),(u-w*.38-e,z+h+e)]; f=(lambda d,v:(d,v[0],v[1])) if ax=='x' else (lambda d,v:(v[0],d,v[1]))
        k.mesh([f(p-g,v) for v in a]+[f(p+.05,v) for v in a],[(0,1,2,3),(7,6,5,4),(0,4,5,1),(1,5,6,2),(2,6,7,3),(3,7,4,0)],q)
def house(k,x0,y0,x1,y1,z,h,c='plast',band='redp',t=.03): # plastered walls leaning in, painted foot and top
    frust(k,x0,y0,x1,y1,z,z+h,t,c)
    if band: k.box(x0-.012+t*.1,y0-.012+t*.1,z,x1+.012-t*.1,y1+.012-t*.1,z+h*.18,band); k.box(x0+t*.8-.014,y0+t*.8-.014,z+h*.82,x1-t*.8+.014,y1-t*.8+.014,z+h*.93,band)
def flatroof(k,x0,y0,x1,y1,z,rail='plast',tooth=True):
    k.box(x0-.05,y0-.05,z,x1+.05,y1+.05,z+.07,'redp'); k.box(x0-.03,y0-.03,z+.07,x1+.03,y1+.03,z+.13,rail)
    if tooth: teeth(k,x0,y0,x1,y1,z+.13,rail)
def straw(k,x0,y0,x1,y1,z,h,ax='x',o=.16): hip(k,x0,y0,x1,y1,z,h,ax,'thick',o)
def gstraw(k,x0,y0,x1,y1,z,h,ax='x',c='fit',o=.12): k.gable(x0,y0,x1,y1,z,h,ax,'thick',c,o,.12)
def brazier(k,x,y,z=0,h=.3): lathe(k,x,y,[(z,.1),(z+h*.35,.05),(z+h*.7,.12),(z+h,.13)],'clay',12); lathe(k,x,y,[(z+h+.001,.09),(z+h+.05,.05)],'fire',8)
def stones(k,x0,y0,x1,y1,h=.28,c='fit'): frust(k,x0,y0,x1,y1,0,h,.015,c)
def shieldpole(k,x,y,h=.5): k.post(x,y,h,'wood',.02); disc(k,(x-.04,y,h),'x',.12,.03,'teal'); disc(k,(x-.055,y,h),'x',.06,.02,'gold')
def sword(k,x,y0,y1,n=4):                               # flat wooden clubs edged with black glass, leaning on a rail
    for y in (y0,y1): k.post(x,y,.4,'wood',.025)
    k.box(x-.02,y0-.03,.401,x+.02,y1+.03,.44,'wood')
    for i in range(n): y=y0+.06+(y1-y0-.12)*i/(n-1); beam(k,(x-.1,y,0),(x-.05,y,.22),.014,'wood'); k.slab([(x-.05,y-.035,.22),(x-.05,y+.035,.22),(x+.03,y+.035,.6),(x+.03,y-.035,.6)],.02,'coal' if i%2 else 'wood')

# --- big ones
def town_center(k):
    # palace on a broad platform: flat-roofed pillared wings, great thatched hall in the middle raised one step
    plat(k,.75,.75,3.85,3.85,0,.4); stair(k,'x',.76,2.3,.95,.42,.42,5); stair(k,'y',.76,2.6,.8,.42,.42,5)
    house(k,1.05,1.05,3.75,3.75,.4,.7,t=.02); flatroof(k,1.05,1.05,3.75,3.75,1.1)
    for u in (1.95,2.3,2.65): portal(k,'x',1.05,u,.4,.24,.48)
    for u in (2.25,2.6,2.95): portal(k,'y',1.05,u,.4,.24,.48)
    for u in (1.3,1.5,3.1,3.35,3.55): 
        for f in ('x','y'):
            if not (f=='y' and u in (3.1,)): disc(k,((1.04,u,.8) if f=='x' else (u,1.04,.8)),f,.065,.03,'gold' if u in (1.3,3.55) else 'teal')
    plat(k,1.5,1.5,3.5,3.5,1.23,.2); house(k,1.65,1.65,3.38,3.38,1.43,.62); portal(k,'x',1.66,2.5,1.43,.3,.46); portal(k,'y',1.66,2.5,1.43,.3,.46); straw(k,1.65,1.65,3.38,3.38,2.12,1.2,'x',.2)
    lathe(k,2.5,2.5,[(3.28,.05),(3.34,.09),(3.42,.03)],'thick',8)
    for u in (1.95,3.05): banner(k,'x',1.64,u,1.48,1.95,.22); banner(k,'y',1.64,u,1.48,1.95,.22)
    # platform altar with a brazier at the near corner, goods on the steps
    plat(k,.15,.15,.6,.6,0,.26); brazier(k,.375,.375,.27,.26); flag(k,1.25,.35,1.55,.34,.55);
    pots(k,((.35,1.05,.32),(.5,1.35,.26),(3.4,.4,.32),(3.62,.5,.26)),'clay'); basket(k,.3,3.2,'maize'); basket(k,.45,3.5,'red'); basket(k,3.2,.62,'veg'); basket(k,1.75,.55,'maize'); banner(k,'x',1.03,1.68,.5,1.0,.22); banner(k,'y',1.03,1.88,.5,1.0,.22)
def castle(k):
    # fortress of fitted stone: two leaning terraces, sawtooth front, towers with thatch, a tall keep
    H=.85
    for q in ((.35,.5,.75,1.5),(.35,2.5,.75,3.5),(.5,.35,3.5,.75),(3.25,.5,3.65,3.5),(.5,3.25,3.5,3.65)): frust(k,*q[:4],0,H,.05,'fit'); k.box(q[0]+.04,q[1]+.04,H,q[2]-.04,q[3]-.04,H+.08,'plast'); teeth(k,q[0]+.06,q[1]+.06,q[2]-.06,q[3]-.06,H+.08,'fit',.26)
    for i in range(4):                                  # buttress teeth on both fronts
        u=1.15+i*.6; frust(k,u,.2,u+.32,.5,0,.8,.05,'fit') 
    for y in (1.1,2.6): frust(k,.2,y,.5,y+.32,0,.8,.05,'fit')
    for x,y in ((.52,3.48),(3.48,3.48),(3.48,.52),(.52,.52)): frust(k,x-.46,y-.46,x+.46,y+.46,0,1.15,.07,'fit'); house(k,x-.36,y-.36,x+.36,y+.36,1.15,.42,t=.02); portal(k,'x',x-.35,y,1.18,.17,.24); portal(k,'y',y-.35,x,1.18,.17,.24); straw(k,x-.36,y-.36,x+.36,y+.36,1.62,.6,'x',.12)
    # gate: a real passage narrowing upward
    for a,b in ((1.42,1.78),(2.22,2.58)): 
        s=1 if a<2 else -1; m=[(a,0),(b,0),(b+(.07 if s>0 else 0),1.0),(a-(.07 if s<0 else 0),1.0)]; k.mesh([(.12,*p) for p in m]+[(.9,*p) for p in m],[(0,1,2,3),(7,6,5,4),(0,4,5,1),(1,5,6,2),(2,6,7,3),(3,7,4,0)],'fit')
    k.box(.08,1.38,.78,.92,2.62,.95,'fit'); k.box(.06,1.36,.95,.94,2.64,1.03,'plast'); house(k,.18,1.45,.86,2.55,1.03,.45,t=.02); straw(k,.18,1.45,.86,2.55,1.53,.55,'y',.12); banner(k,'x',.1,1.58,.2,.76,.2); banner(k,'x',.1,2.42,.2,.76,.2)
    # keep on two steps
    plat(k,1.2,1.2,3.15,3.15,0,.75); plat(k,1.45,1.45,2.95,2.95,.75,.55); stair(k,'x',1.46,2.2,.5,.55,.24,5,z=.75); house(k,1.65,1.65,2.75,2.75,1.3,.85); k.box(1.68,1.68,2.15,2.72,2.72,2.22,'redp'); house(k,1.75,1.75,2.65,2.65,2.22,.42); straw(k,1.75,1.75,2.65,2.65,2.7,.95,'x',.16)
    portal(k,'x',1.66,2.2,1.3,.28,.5); portal(k,'y',1.66,2.2,1.3,.28,.5); portal(k,'x',1.77,2.2,2.25,.2,.26); portal(k,'y',1.77,2.2,2.25,.2,.26)
    for f in 'xy': banner(k,f,1.65,1.86,1.45,2.05,.2); banner(k,f,1.65,2.54,1.45,2.05,.2)
def town_center0(k):
    # long thatched hall on a low stone step, lookout, round store, meeting shade
    plat(k,1.15,1.7,3.82,3.75,0,.22,band=None); house(k,1.35,1.9,3.65,3.55,.22,.62,band=None); k.gable(1.35,1.9,3.65,3.55,.86,1.25,'x','thick','plank',.24,.14); portal(k,'x',1.36,2.72,.22,.34,.48,'timber'); portal(k,'y',1.91,2.5,.22,.34,.48,'timber'); stair(k,'x',1.18,2.72,.6,.22,.24,3,rail='fit')
    for q in (-1,1): beam(k,(1.08,2.72+q*.25,1.86),(1.08,2.72-q*.22,2.5),.035,'wood')
    for a in (.4,1.1):
        for b in (.4,1.1): beam(k,(a+(-.06 if a<.7 else .06),b+(-.06 if b<.7 else .06),0),(a,b,2.15),.045,'wood')
    k.box(.33,.35,.7,1.2,.39,.75,'wood'); k.box(.35,.4,.7,.39,1.2,.75,'wood'); k.box(.24,.24,1.4,1.26,1.26,1.48,'plank'); k.box(.26,.26,1.481,1.24,.3,1.76,'reed'); k.box(.26,.3,1.481,.3,1.24,1.76,'reed'); straw(k,.35,.35,1.15,1.15,2.18,.75,'x',.2); ladder(k,(.02,.6,0),(.24,.6,1.5)); banner(k,'y',.22,.75,.8,1.38,.34)
    for x in (2.75,3.75):
        for y in (.35,1.1): k.post(x,y,.52,'wood',.045)
    straw(k,2.75,.35,3.75,1.1,.58,.5,'x',.12); k.box(2.95,.62,0,3.5,.82,.16,'wood'); pots(k,((3.3,.98,.26),(2.95,1.0,.24)),'clay')
    qollqa(k,1.95,.75,.3,.55); qollqa(k,.55,3.3,.36,.6); pots(k,((.45,1.75,.34),(.5,2.1,.3),(.72,1.9,.3)),'clay'); logs(k,.35,.85,2.35,2,.13,'y'); stones(k,.1,1.5,.2,3.0,.24); stones(k,1.5,.1,2.4,.2,.24); banner(k,'x',1.33,3.22,.3,.76,.24)
def qollqa(k,x,y,r=.3,h=.6,c='fit'):                    # round stone maize store under a straw cone
    lathe(k,x,y,[(0,r*1.05),(h,r*.92)],c,20); k.box(x-r*.98-.03,y-.08,h*.35,x-r*.5,y+.08,h*.35+.22,'dark'); lathe(k,x,y,[(h-.05,r*1.25),(h+.02,r*1.27),(h+r*.9,r*.55),(h+r*1.6,.04),(h+r*1.6+.08,.02)],'thick',20)

# --- army
def barracks(k):                                        # drill court of the young warriors: pillared ranges on a step, corner tower
    plat(k,1.75,.2,2.9,2.9,0,.22); plat(k,.95,1.85,1.8,2.9,0,.22)
    k.box(2.2,.24,.22,2.84,2.84,.85,'plast'); k.box(1.0,2.25,.22,2.2,2.84,.85,'plast')
    for u in (.32,.86,1.4,1.94): k.box(1.84,u-.06,.22,1.96,u+.06,.85,'redp')
    for u in (1.05,1.5): k.box(u-.06,1.94,.22,u+.06,2.06,.85,'redp')
    flatroof(k,1.85,.27,2.83,2.83,.85); flatroof(k,1.02,1.95,1.9,2.83,.849)
    for u in (.6,1.15): portal(k,'x',2.2,u,.22,.22,.42)
    frust(k,.14,1.95,1.0,2.82,0,.75,.05,'fit'); house(k,.2,2.01,.94,2.76,.75,.55,t=.02); portal(k,'x',.21,2.385,.78,.2,.32); portal(k,'y',2.02,.57,.78,.2,.32); straw(k,.2,2.01,.94,2.76,1.36,.85,'x',.15); portal(k,'x',.17,2.385,0,.26,.46,'plast')
    dummy(k,.65,1.35); dummy(k,.62,.72); dummy(k,1.12,.72); sword(k,1.5,.6,1.25,5); shieldpole(k,1.35,1.6)
    stones(k,.1,.1,.2,1.9); stones(k,.2,.1,.8,.2); stones(k,1.3,.1,1.75,.2); banner(k,'y',.18,2.35,.3,.8,.28); banner(k,'y',1.95,.57,.12,.62,.28)
def barracks0(k):
    plat(k,.75,1.75,2.88,2.85,0,.16,band=None); house(k,.9,1.9,2.75,2.72,.16,.5,band=None); gstraw(k,.9,1.9,2.75,2.72,.68,.9,'x','plank',.2); portal(k,'x',.91,2.31,.16,.3,.42,'timber'); portal(k,'y',1.91,1.5,.16,.3,.42,'timber')
    for x in (1.85,2.75):
        for y in (.75,1.35): k.post(x,y,.5,'wood',.04)
    straw(k,1.85,.75,2.75,1.35,.55,.42,'x',.12); sword(k,2.35,.8,1.3,4); dummy(k,.7,.7); dummy(k,1.25,.65); dummy(k,.75,1.25); shieldpole(k,1.45,1.3)
    stones(k,.1,.1,.2,1.6,.26); stones(k,.2,.1,1.2,.2,.26); stones(k,1.75,.1,2.88,.2,.26); flag(k,1.7,.15,1.3); flag(k,.5,1.6,1.35)
def archery_range(k):
    plat(k,.2,1.8,2.88,2.9,0,.18); k.box(.3,2.35,.18,2.8,2.82,.75,'plast'); k.box(.285,2.33,.18,2.815,2.83,.3,'redp')
    for x in (.36,.96,1.55,2.15,2.74): k.box(x-.05,1.9,.18,x+.05,2.0,.75,'redp')
    k.box(.26,1.86,.75,2.84,2.86,.82,'timber'); straw(k,.3,1.9,2.8,2.82,.88,.75,'x',.16); portal(k,'y',2.35,1.25,.18,.24,.42)
    butts(k); banner(k,'x',.28,2.58,.24,.72,.24); flag(k,.35,.2,1.2); stones(k,2.78,.1,2.88,1.6,.24); stones(k,1.5,.1,2.78,.2,.24); stones(k,.1,.1,.8,.2,.24)
def stable(k):                                          # house of the eagle and jaguar warriors, no animals
    plat(k,.95,1.2,2.9,2.9,0,.4); stair(k,'x',.96,2.05,.6,.42,.34,5)
    house(k,1.2,1.45,2.75,2.75,.4,.72); flatroof(k,1.2,1.45,2.75,2.75,1.12,'plast'); 
    # doorway framed as the open jaws of a carved beast
    portal(k,'x',1.19,2.05,.4,.32,.5); k.box(1.02,1.7,.4,1.2,1.82,.95,'teal'); k.box(1.02,2.28,.4,1.2,2.4,.95,'teal'); k.box(.96,1.66,.95,1.2,2.44,1.1,'teal')
    for i in range(5): y=1.8+i*.125; k.mesh([(1.0,y-.04,.95),(1.0,y+.04,.95),(1.08,y+.04,.95),(1.08,y-.04,.95),(1.04,y,.82)],[(3,2,1,0),(0,1,4),(1,2,4),(2,3,4),(3,0,4)],'white')
    for y in (1.86,2.24): disc(k,(.96,y,1.03),'x',.045,.03,'gold')
    house(k,1.65,1.75,2.45,2.45,1.25,.4,t=.02); straw(k,1.65,1.75,2.45,2.45,1.72,.8,'x',.15); portal(k,'x',1.66,2.1,1.27,.2,.28); portal(k,'y',1.76,2.05,1.27,.2,.28)
    for u in (1.55,2.45): banner(k,'y',1.44,u,.5,1.0,.24)
    portal(k,'y',1.46,2.0,.4,.24,.42)
    # training court with shields, clubs and a round fighting stone
    cyl(k,1.3,.62,0,.22,.36,.36,'fit',24); cyl(k,1.3,.62,.221,.26,.3,.3,'plast',24); shieldpole(k,.5,.55); shieldpole(k,.5,.95); sword(k,2.3,.45,1.0,4); brazier(k,.35,1.45); brazier(k,.35,2.6); flag(k,.4,.25,1.3); stones(k,.1,.1,.2,1.2,.22); stones(k,1.75,.1,2.88,.2,.22)
def siege_workshop(k):
    plat(k,.2,1.65,2.9,2.9,0,.1,band=None)
    for x in (.35,1.17,1.98,2.78):
        for y in (1.77,2.78): k.post(x,y,.98,'wood',.06,.1)
    for y in (1.77,2.78): beam(k,(.25,y,1.0),(2.88,y,1.0),.045)
    straw(k,.35,1.77,2.78,2.78,1.08,.95,'x',.2); logs(k,.55,1.45,2.2,3,.15,z=.1); beams(k,1.75,2.1,4,.6)
    # stone thrower on a sledge, long side along x
    for y in (.5,1.1): beam(k,(.45,y,.07),(2.0,y,.07),.06,'wood'); beam(k,(.45,y,.07),(.3,y,.2),.05,'wood')
    for x in (.7,1.25,1.8): beam(k,(x,.45,.15),(x,1.15,.15),.04,'wood')
    for y in (.5,1.1): k.post(1.3,y,.92,'wood',.05,.13); beam(k,(.85,y,.13),(1.27,y,.8),.035,'wood'); beam(k,(1.75,y,.13),(1.33,y,.8),.035,'wood')
    beam(k,(1.3,.45,.93),(1.3,1.15,.93),.055,'wood'); disc_log(k,(1.25,.55,.3),(1.25,1.05,.3),.06,'straw'); beam(k,(1.25,.8,.3),(.5,.8,1.0),.04,'wood'); k.box(.38,.7,.98,.56,.9,1.07,'straw')
    beams(k,2.35,.25); heap(k,2.55,1.15,.24,.22,'rock',7); heap(k,.3,1.4,.16,.14,'rock',4,3); banner(k,'x',.29,2.27,.35,.92,.28); flag(k,2.92,1.4,1.25)
# --- trade and faith
def blacksmith(k):                                      # copper smithy: clay furnaces blown with pipes
    plat(k,1.15,1.35,2.9,2.9,0,.14,band=None); house(k,1.3,1.5,2.78,2.78,.14,.66,'fit',None); gstraw(k,1.3,1.5,2.78,2.78,.82,.9,'x','fit',.14); portal(k,'x',1.31,2.5,.14,.22,.4,'plast')
    for x,y,r,h in ((.62,2.3,.36,1.0),(.5,1.55,.25,.68)): lathe(k,x,y,[(0,r),(h*.5,r*.85),(h,r*.5),(h*1.05,r*.55)],'clay',18); lathe(k,x,y,[(h*1.051,r*.4),(h*1.055,r*.4)],'dark',12); k.box(x-r*1.02,y-.1,.08,x-r*.6,y+.1,.3,'dark'); k.box(x-r*1.06,y-.07,.08,x-r*.7,y+.07,.17,'fire')
    for x in (1.35,2.1,2.8): k.post(x,.5,.62,'wood',.045)
    lean(k,1.2,.34,2.92,1.45,.6,.86,'y','thick',.09); k.box(1.6,.65,0,1.85,.85,.2,'rock'); beam(k,(1.62,.75,.22),(1.82,.75,.22),.025,'copper'); pots(k,((2.4,.75,.32),),'clay'); portal(k,'y',1.51,2.4,.14,.26,.42,'plast')
    heap(k,.75,.95,.24,.18,'coal',8); heap(k,.35,.95,.18,.14,'ore',5,3)
    for i in range(3): k.box(.3,.45+i*.1,0,.8,.51+i*.1,.05,'copper')
    stones(k,.1,.1,.2,.8,.24); stones(k,.2,.1,.95,.2,.24); flag(k,1.1,.4,1.3); banner(k,'x',1.28,1.95,.25,.72,.24)
def market(k):                                          # low round-stepped market altar and awnings
    plat(k,1.3,1.4,2.9,2.9,0,.24); plat(k,1.5,1.6,2.75,2.75,.24,.2)
    for x in (1.62,2.62):
        for y in (1.72,2.62): k.box(x-.06,y-.06,.44,x+.06,y+.06,1.0,'redp')
    k.box(1.52,1.62,1.0,2.72,2.72,1.07,'plast'); straw(k,1.62,1.72,2.62,2.62,1.13,.95,'x',.18); k.box(1.9,1.95,.44,2.35,2.4,.6,'plast'); basket(k,2.1,2.15,'maize',z=.6)
    stall(k,.18,.95,.75,.85,'x','cloth',('red','veg')); stall(k,.18,2.02,.75,.82,'x','reed',('maize','clay'))
    stall(k,1.05,.18,.85,.75,'y','reed',('veg','maize')); stall(k,2.05,.18,.8,.75,'y','cloth',('teal','red'))
    pots(k,((.45,.5,.38),(.72,.62,.3),(.6,.3,.26),(.3,.75,.24)),'clay')
def monastery(k):                                       # stepped pyramid with a double stair and two shrines
    plat(k,.75,.6,2.9,2.9,0,.42); plat(k,1.0,.82,2.8,2.72,.42,.42); plat(k,1.25,1.04,2.7,2.54,.84,.42)
    for u in (1.4,2.15): stair(k,'x',1.27,u,.56,1.28,.98,13)
    for y,c,d in ((1.42,'redp','plast'),(2.14,'teal','plast')):
        house(k,1.62,y-.29,2.45,y+.29,1.26,.5,d,c); portal(k,'x',1.63,y,1.28,.22,.36,c); frust(k,1.58,y-.33,2.49,y+.33,1.76,2.35,.17,'thick'); k.box(1.73,y-.18,2.35,2.34,y+.18,2.42,c)
        for i in range(3): k.box(1.74,y-.15+i*.12,2.42,1.8,y-.09+i*.12,2.52,'plast')
    brazier(k,.35,.75,0,.34); brazier(k,.35,2.8,0,.34); plat(k,.2,1.6,.5,1.95,0,.2) ; banner(k,'y',1.12,2.03,1.32,1.7,.24); flag(k,1.0,.3,1.35); flag(k,2.6,.32,1.35); stones(k,.1,.1,.2,.55,.22); stones(k,.2,.1,.7,.2,.22)
def pasture(k):                                         # llama pen of dry stone
    H=.3
    for q in ((.05,.05,1.15,.17),(1.75,.05,2.95,.17),(.05,.17,.17,2.95),(.17,2.83,2.95,2.95),(2.83,.17,2.95,2.83)): stones(k,*q,H,'rock')
    house(k,1.9,2.0,2.72,2.72,0,.5,'fit',None); gstraw(k,1.9,2.0,2.72,2.72,.52,.65,'x','fit',.14); portal(k,'x',1.91,2.36,0,.32,.42,'plast'); rick(k,.65,2.3); k.box(.9,.9,0,1.45,1.12,.16,'fit'); k.box(.95,.95,.161,1.4,1.07,.165,'dark')
    for x,y in ((1.3,2.45),(1.45,2.2)): cyl(k,x,y,0,.2,.16,.14,'reed',10)
    flag(k,2.75,.32,1.0)
def dock(k):
    Z=.36; deck(k,Z); house(k,1.75,1.95,2.75,2.78,Z,.5,t=.02); k.gable(1.75,1.95,2.75,2.78,Z+.52,.72,'x','thick','plank',.15,.11); portal(k,'x',1.76,2.36,Z,.24,.4); portal(k,'y',1.96,2.0,Z+.12,.14,.22); banner(k,'y',1.94,2.45,Z+.1,Z+.46,.24)
    crane(k); nets(k,1.25,1.85,1.4); pots(k,((2.6,1.4,.34),(2.38,1.5,.3),(2.6,1.65,.3)),'clay',Z); basket(k,2.3,.7,'maize',.11,.14,Z); basket(k,1.95,.8,'white',.11,.13,Z); flag(k,2.8,1.2,1.45,z=Z)
    # reed boat drying on the deck
    for d,r in ((0,.09),(.13,.09)): disc_log(k,(.25,2.0+d,Z+.1),(.85,2.0+d,Z+.1),r,'reed',10); beam(k,(.25,2.0+d,Z+.1),(.12,2.065,Z+.34),.05,'reed')
# --- homes
def hut0(k):                                            # one-room house of reeds and clay under straw
    plat(k,.55,.8,1.88,1.85,0,.1,band=None); house(k,.68,.92,1.78,1.75,.1,.42,'clay',None,.02); straw(k,.68,.92,1.78,1.75,.56,.85,'x',.16); portal(k,'y',.93,1.2,.1,.24,.36,'timber'); portal(k,'x',.69,1.32,.1,.22,.34,'timber')
    pots(k,((.3,.7,.28),(.32,1.0,.24),(1.65,.5,.24)),'clay'); stones(k,.06,.06,.15,1.88,.2,'rock'); stones(k,.15,.06,1.05,.15,.2,'rock'); flag(k,1.4,.3,.85,.22,.34)
    for i in range(4): cyl(k,.45+i*.17,.3,0,.3,.03,.02,'veg',6)
def hut1(k):                                            # field stone house with steep gable
    house(k,.6,.85,1.82,1.72,0,.48,'rock',None,.03); gstraw(k,.6,.85,1.82,1.72,.5,.85,'x','rock',.1); portal(k,'x',.61,1.28,0,.22,.38,'timber'); portal(k,'y',.86,1.45,.2,.13,.18,'timber')
    qollqa(k,1.6,.42,.2,.36,'clay'); stones(k,.06,.06,.15,1.88,.2,'rock'); stones(k,.15,.06,1.0,.15,.2,'rock')
    for y in (.4,.95): k.post(.4,y,.58,'wood',.02)
    beam(k,(.4,.36,.56),(.4,.99,.56),.012,'linen'); k.box(.39,.5,.22,.41,.86,.55,'cloth'); pots(k,((.9,.5,.26),),'clay')
def house0(k):                                          # plastered house on a step, thatch, small porch
    plat(k,.5,.6,1.9,1.88,0,.18); stair(k,'x',.51,1.3,.4,.18,.2,3); house(k,.8,.8,1.78,1.78,.18,.55); straw(k,.8,.8,1.78,1.78,.78,.8,'x',.17); portal(k,'x',.81,1.3,.18,.24,.4); portal(k,'y',.81,1.3,.18,.2,.36)
    banner(k,'x',.79,1.62,.24,.62,.17); pots(k,((.65,.85,.26),(1.7,.35,.28),(1.5,.3,.22)),'clay'); basket(k,.3,.7,'maize'); stones(k,.06,.06,.15,.95,.2); stones(k,.15,.06,1.1,.15,.2)
def house1(k):                                          # noble's house: flat roofs, painted bands, roof room under thatch
    plat(k,.45,.5,1.9,1.9,0,.2); stair(k,'y',.51,1.1,.4,.2,.22,3); house(k,.6,.65,1.82,1.82,.2,.62); flatroof(k,.6,.65,1.82,1.82,.82); house(k,1.0,1.05,1.75,1.75,.95,.38,t=.02); straw(k,1.0,1.05,1.75,1.75,1.4,.62,'x',.13)
    portal(k,'y',.66,1.1,.2,.24,.42); portal(k,'x',.61,1.3,.2,.22,.4); portal(k,'x',1.01,1.4,.97,.18,.28); portal(k,'y',1.06,1.4,.97,.18,.28); banner(k,'y',.64,1.52,.26,.72,.2); banner(k,'x',.59,.88,.26,.72,.18)
    pots(k,((.25,1.6,.28),(1.6,.3,.26)),'clay'); stones(k,.06,.06,.15,1.2,.2); stones(k,.15,.06,.8,.15,.2); basket(k,1.8,.4,'red',.1)
# --- work
def mill(k):                                            # maize stores and grinding stones under a shade
    qollqa(k,1.45,1.45,.38,.85); qollqa(k,.6,1.6,.3,.62); qollqa(k,1.68,.55,.25,.5,'clay')
    for x in (.35,1.15):
        for y in (.35,.95): k.post(x,y,.52,'wood',.035)
    straw(k,.35,.35,1.15,.95,.56,.4,'x',.1)
    for y in (.5,.75): k.box(.55,y-.07,0,.85,y+.07,.14,'rock'); disc_log(k,(.7,y-.09,.17),(.7,y+.09,.17),.035,'fit')
    basket(k,.2,1.2,'maize'); basket(k,1.05,1.15,'maize'); basket(k,1.35,.25,'maize'); k.box(.33,.55,.1,.35,.8,.48,'cloth'); flag(k,.2,.15,1.05); pots(k,((.95,.72,.2),),'clay')
def lumber_camp(k):
    for x in (.35,1.7):
        for y in (.7,1.7): k.post(x,y,.68,'wood',.055)
    k.gable(.35,.7,1.7,1.7,.72,.72,'x','thick',None,.17,.12); logs(k,.42,1.6,1.05,4,.15); sawing(k,.8,1.85,.25); beam(k,(1.2,.1,.33),(1.2,.4,.45),.014,'wood'); k.box(1.17,.37,.4,1.23,.45,.5,'rock'); cyl(k,.15,1.0,0,.16,.1,.09,'wood',10); beam(k,(.15,1.0,.17),(.15,.8,.42),.014,'wood'); banner(k,'x',.31,1.45,.15,.62,.24); flag(k,.55,.25,.95)
def mining_camp(k):
    q=[(.95,1.05),(1.9,1.0),(1.92,1.92),(.9,1.9)]
    k.mesh([(*p,0) for p in q]+[(1.12,1.22,.65),(1.7,1.25,.9),(1.68,1.75,1.0),(1.1,1.72,.75)],[(3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)],'rock')
    frust(k,.8,1.12,1.1,1.88,0,.66,.03,'fit'); portal(k,'x',.82,1.5,0,.36,.52,'plast')
    for x in (1.05,1.8):
        for y in (.3,.85): k.post(x,y,.5,'wood',.04)
    straw(k,1.05,.3,1.8,.85,.55,.42,'x',.12); heap(k,1.4,.56,.24,.24,'ore',7,2); basket(k,.3,.5,'ore'); basket(k,.58,.62,'ore'); basket(k,.6,.32,'rock'); basket(k,.35,1.05,'gold'); basket(k,.55,1.3,'ore'); heap(k,.4,1.75,.22,.22,'ore',8,5); flag(k,.15,.12,1.0)
    for y in (.32,.48): beam(k,(.85,y,0),(.98,y,.45),.014,'wood'); k.box(.92,y-.03,.42,1.06,y+.03,.5,'rock')
def tower(k):
    frust(k,.1,.1,.9,.9,0,1.15,.08,'fit'); k.box(.15,.15,1.15,.85,.85,1.21,'plast'); house(k,.2,.2,.8,.8,1.21,.42,t=.015); straw(k,.2,.2,.8,.8,1.68,.7,'x',.13); portal(k,'x',.11,.5,0,.2,.36,'plast'); portal(k,'x',.21,.5,1.24,.16,.24); portal(k,'y',.21,.5,1.24,.16,.24); banner(k,'y',.12,.5,.5,1.08,.22); banner(k,'x',.12,.5,.55,1.1,.2)

STYLE="Country: city states of highland Mexico and the Andes around 1400. Platforms of tightly fitted grey stone with leaning feet and framed upper edges, walls of bright white lime plaster (never yellow), a little stained and flaking, with matt dark red painted bands at foot and top, doorways that narrow toward the top, steep thick shaggy straw roofs combed smooth with ragged eaves, small round clay plaques. Pale edges on platforms are white plaster. Stone is grey, not yellow. No wheels, no iron, no horses, no barrels, no skulls, no blood, no carved faces, no writing"
SHEETS=dict(
  america_town_center=[("america_town_center",town_center,4,"great council palace: broad stepped platform of fitted grey stone with two wide stairs with white side walls, flat-roofed palace of white lime plaster with red bands, row of dark doorways in red frames, stepped battlements and round painted plaques, raised thatched hall with a great steep straw roof in the middle, small platform with a clay fire bowl at the near corner, clay jars, baskets of maize and peppers")],
  america_castle=[("america_castle",castle,4,"royal fortress: massive leaning walls of huge closely fitted grey stones with projecting buttresses and stepped battlements, four square corner towers each with a small white guard house under a steep straw roof, gateway narrowing toward the top with a dark open passage and a thatched guard house above, tall white and red tower house on two steps with a steep straw roof; the gate passage is a real transparent hole; wall tops are solid stone")],
  america_town_center0=[("america_town_center0",town_center0,4,"early village meeting place: long hall with plain weathered whitewashed clay walls on a low step of field stones under a huge steep shaggy straw gable roof, crossed gable poles, wooden lookout on four posts with reed walls, straw cap and ladder, two round field stone maize stores under straw cones, straw shade over a bench, clay jars, low dry stone walls")],
  america_army=[("america_barracks",barracks,3,"barracks: flat-roofed white and red ranges with an open gallery of square dark red pillars on a stone step, stepped battlements, corner tower of fitted grey stone with a white guard room under a steep straw roof, straw training dummies, rack of flat wooden war clubs edged with black glass, round feathered shield on a pole in the open transparent yard, low stone wall"),
    ("america_archery_range",archery_range,3,"archery range: long white plastered hall with an open front gallery of square dark red pillars under a long steep straw roof, open transparent yard with three round straw targets on wooden easels (plain straw with a pale ring and a dull red centre), bow stand, basket of arrows, low stone wall"),
    ("america_stable",stable,3,"house of the elite warriors: stone platform with a stair, flat-roofed white and red hall whose doorway is framed in blue-green stone like an open jaw with a row of short white pointed teeth above it, thatched upper room, round flat fighting stone, two round feathered shields in blue-green and gold on poles, rack of flat wooden war clubs edged with black glass, clay fire bowls; no animals"),
    ("america_siege_workshop",siege_workshop,3,"siege workshop: big open carpenters' hall under a great hipped straw roof on heavy posts, half-built wooden stone thrower standing on a sledge with two runners in front of it (no wheels), squared beams, trunks, stone shot; the hall and the yard are open and transparent")],
  america_trade=[("america_barracks0",barracks0,3,"early barracks: plain hall of weathered whitewashed clay on a low step of field stones under a steep shaggy straw gable roof, straw shade over a rack of flat wooden war clubs edged with black glass, straw training dummies, round feathered shield on a pole, low dry stone walls; open transparent yard"),
    ("america_blacksmith",blacksmith,3,"copper smithy: house of fitted grey stone with a steep straw gable roof, two pear-shaped clay furnaces with a dull ember glow at the mouth and soot on top, straw lean-to on posts over a stone anvil, bars of reddish copper, charcoal heap, copper ore, clay water jar, low stone wall"),
    ("america_market",market,3,"market: open pavilion of dark red pillars with a steep straw roof on a two-step white and grey stone platform, four stalls, two with pure magenta cloth awnings and two with woven reed mats, no stripes, baskets of maize, peppers, squash and blue-green stones, tall clay jars"),
    ("america_monastery",monastery,3,"temple: stepped pyramid of three levels of fitted grey stone with white edges, broad double stair with white side walls, on top two small shrines side by side with tall steep roofs, one with dark red bands and one with blue-green bands, clay fire bowls and a small altar at the foot of the stairs, low stone wall")],
  america_land=[("america_pasture",pasture,3,"llama pen: low dry walls of grey field stones all round, small hut of fitted stone with a steep straw gable roof in the far corner, round hayrick, stone water trough, bundles of reeds, no animals; everything inside the walls is open and fully transparent"),
    ("america_dock",dock,3,"fishing dock: weathered plank decks on round timber piles that end cleanly at the bottom, white plastered dock house with red bands and a steep straw gable roof, wooden hoisting crane with a crate on its rope, fishing net drying on a rack, small boat of bundled reeds lying on the deck, clay jars, basket of fish; no water, everything between and under the piles is transparent")],
  america_homes=[("america_hut0",hut0,2,"poor one-room house of brown clay daubed on reeds under a steep shaggy hipped straw roof, clay jars, a few maize plants, low dry stone wall"),
    ("america_hut1",hut1,2,"poor house of rough grey field stones under a steep shaggy straw gable roof, small round clay maize store with a straw cone, washing line with a clean magenta cloth, clay jar, low dry stone wall"),
    ("america_house0",house0,2,"family house: white plastered walls with dark red bands on a stone step with a small stair, steep straw roof, red-framed doorways, clay jars, basket of maize, low stone wall"),
    ("america_house1",house1,2,"noble's house: flat-roofed white plastered house with dark red bands and stepped battlements on a stone step, upper room under a steep straw roof, red-framed doorways, clay jars, low stone wall")],
  america_work=[("america_mill",mill,2,"maize stores: three round towers of fitted stone and clay with a small dark hatch and shaggy straw cone roofs, small straw shade over two grinding stones, baskets of yellow maize cobs, clay jar"),
    ("america_lumber_camp",lumber_camp,2,"lumber camp: open timber store with a steep straw gable roof on posts, no walls, big stack of round trunks with bark and pale sawn ends, trunk on sawhorses, axes with stone heads, chopping stump"),
    ("america_mining_camp",mining_camp,2,"mining camp: dark shaft mouth in a frame of fitted grey stone narrowing toward the top, set in a small grey rock knoll, small straw shade over a heap of ore, wicker baskets of ore, stone and dull gold nuggets, two mallets with stone heads, heap of ore lumps"),
    ("america_tower",tower,1,"slender watch tower: leaning shaft of closely fitted grey stone with a small doorway narrowing toward the top, white and red guard room under a steep straw roof")],
)
# --- embassy ----------------------------------------------------------------------------------------------------------------
def embassy(k):                                         # guest house of the lords: two steps, pillared portico with a painted frieze, high thatch behind
    plat(k,.45,.45,1.92,1.92,0,.18); plat(k,.58,.58,1.9,1.9,.18,.18); stair(k,'x',.59,1.22,.6,.36,.42,5); house(k,1.05,.82,1.84,1.84,.36,.68); straw(k,1.05,.82,1.84,1.84,1.06,.8,'y',.12)
    for u in (.72,1.05,1.39,1.72): k.box(.66,u-.05,.36,.76,u+.05,.84,'redp')
    k.box(.62,.64,.84,1.1,1.84,1.02,'plast'); k.box(.6,.62,1.02,1.12,1.86,1.07,'redp'); [disc(k,(.61,u,.93),'x',.055,.02,'teal') for u in (.8,1.01,1.22,1.43,1.64)]; [k.box(.64,u-.06,1.07,.72,u+.06,1.17,'plast') for u in (.72,.97,1.22,1.47,1.74)]
    portal(k,'x',1.06,1.22,.36,.24,.4); portal(k,'y',.83,1.45,.36,.22,.4); k.box(.7,.66,.36,1.05,.7,.44,'fit')
    envoy(k,c='wood'); chest(k,.22,.42,0,.24,.15); chest(k,.6,.22,0,.16,.24); stones(k,.06,.06,.15,.8,.18); stones(k,.15,.06,1.1,.15,.18); pots(k,((.32,1.62,.22),),'clay')
SHEETS['america_embassy']=[("america_embassy",embassy,2,"noble guest house on two low steps of fitted grey stone with a broad stair, open portico of square dark red pillars under a white plastered frieze with small round teal discs and low stepped battlements, behind it a white hall under a high shaggy straw hipped roof, water jar, low dry stone wall, not a temple, no pyramid; on each side of the front a tall pole with one long narrow flat magenta banner, two closed gift chests in the forecourt; a dignified guest house for foreign envoys, no religious signs, no chimney, no workshop clutter")]
def gun_tower(k):                                       # low leaning block of two steps
    frust(k,.01,.01,.99,.99,0,.5,.06,'fit'); frust(k,.1,.1,.9,.9,.5,.98,.05,'fit'); k.box(.09,.09,.98,.91,.91,1.1,'plast')
    for a,b in ((.07,.37),(.63,.93)):                   # stepped breastwork, open in the middle of each side
        for v in (.07,.8):
            k.box(a,v,1.1,b,v+.13,1.24,'plast'); k.box(v+.001,a+.001,1.101,v+.129,b-.001,1.239,'plast')
    for x in (.07,.77):
        for y in (.07,.77): k.box(x+.025,y+.025,1.24,x+.135,y+.135,1.31,'redp')
    for a in ('x','y'): gun(k,a,.08,.5,1.21); port(k,a,.115,.5,.74); banner(k,a,.06,.78,.3,.88,.18)
    portal(k,'x',.03,.4,0,.18,.34,'plast')
def keep(k):                                            # the watch tower grown up: two leaning terraces with battlements under the guard room
    frust(k,.01,.01,.99,.99,0,1.1,.1,'fit'); k.box(.08,.08,1.1,.92,.92,1.17,'plast'); frust(k,.15,.15,.85,.85,1.17,1.75,.04,'fit'); k.box(.13,.13,1.75,.87,.87,1.83,'plast'); teeth(k,.13,.13,.87,.87,1.83,'plast',.2)
    house(k,.25,.25,.75,.75,1.83,.5,t=.015); straw(k,.25,.25,.75,.75,2.38,.85,'x',.15)
    for x in (.14,.86):
        for y in (.14,.86): frust(k,x-.07,y-.07,x+.07,y+.07,1.17,1.42,.015,'plast'); k.box(x-.045,y-.045,1.42,x+.045,y+.045,1.5,'redp')
    for a in ('x','y'): portal(k,a,.26,.5,1.85,.16,.28); portal(k,a,.165,.5,1.2,.13,.3,'plast'); banner(k,a,.06,.72,.42,1.04,.2)
    portal(k,'x',.03,.42,0,.22,.42,'plast')
SHEETS['america_towers']=[("america_bombard_tower",gun_tower,1,"squat square gun tower of two low leaning steps of huge tightly fitted grey stones, flat solid stone gun platform on top with a low stepped breastwork of white plaster and dark red corner blocks, two short thick dark iron bombards (the only iron here) looking out through the gaps, one to the lower left and one to the lower right, one round black gun port in a stone ring under each, small doorway narrowing toward the top, two clean magenta banners, no roof"),
    ("america_keep",keep,1,"strong tall tower keep: two leaning terraces of huge tightly fitted grey stones with white plaster edges, small white and red corner posts on the lower terrace, stepped white battlements on the upper one, white and red guard room on top under a very steep straw roof, dark doorways narrowing toward the top, two clean magenta banners")]
# --- places of learning -----------------------------------------------------------------------------------------------------
def university(k):                                      # school of the sky watchers: round tower on a platform, pillared hall, great calendar stone
    plat(k,1.0,1.0,2.9,2.9,0,.42); stair(k,'x',1.02,1.75,.6,.44,.42,5)
    x,y=1.98,1.95; lathe(k,x,y,[(.42,.74),(.48,.74),(.5,.7),(1.1,.68)],'plast',32); lathe(k,x,y,[(1.1,.7),(1.12,.76),(1.2,.76),(1.22,.7)],'redp',32); lathe(k,x,y,[(1.22,.72),(1.3,.72)],'plast',32); lathe(k,x,y,[(.5,.715),(.6,.712)],'redp',32)
    lathe(k,x,y,[(1.3,.48),(1.78,.45),(1.8,.5),(1.88,.5),(1.9,.45)],'fit',28); lathe(k,x,y,[(1.9,.44),(2.02,.42),(2.16,.32),(2.26,.16),(2.3,.03)],'plast',28)
    for a in (203,247): c,s=math.cos(math.radians(a)),math.sin(math.radians(a)); k.mesh([(x+.5*c-u*s,y+.5*s+u*c,z) for u,z in ((-.07,1.4),(.07,1.4),(.055,1.66),(-.055,1.66))],[(0,1,2,3)],'dark')
    for a,w in ((188,.13),(262,.1)): c,s=math.cos(math.radians(a)),math.sin(math.radians(a)); [k.mesh([(x+R*c-u*s,y+R*s+u*c,z) for u,z in ((-w-e,.5),(w+e,.5),(w*.78+e,.96+e),(-w*.78-e,.96+e))],[(0,1,2,3)],q) for R,e,q in ((.725,.05,'redp'),(.74,0,'dark'))]
    # pillared hall along the right front
    plat(k,1.35,.2,2.9,.98,0,.2); k.box(1.5,.72,.2,2.8,.92,.78,'plast')
    for u in (1.5,1.92,2.34,2.76): k.box(u-.05,.3,.2,u+.05,.4,.7,'redp')
    k.box(1.4,.25,.7,2.86,.95,.76,'redp'); k.box(1.42,.27,.76,2.84,.93,.88,'plast'); teeth(k,1.42,.27,2.84,.93,.88)
    for u in (1.7,2.14,2.56): disc(k,(u,.26,.82),'y',.045,.02,'teal')
    # calendar stone on its stand
    k.box(.42,1.95,0,.78,2.85,.16,'fit'); disc(k,(.5,2.4,.68),'x',.5,.16,'fit',32)
    for r,o,c in ((.42,.02,'plast'),(.36,.03,'fit'),(.25,.04,'redp'),(.2,.05,'fit'),(.1,.065,'gold')): disc(k,(.5-o,2.4,.68),'x',r,.02,c,32)
    for i in range(12): t=2*math.pi*i/12; beam(k,(.465,2.4+.28*math.cos(t),.68+.28*math.sin(t)),(.465,2.4+.34*math.cos(t),.68+.34*math.sin(t)),.014,'gold')
    # low stands with folding books, star sights of crossed sticks
    for px,py in ((.6,.75),(.95,.5)): k.box(px,py,0,px+.24,py+.34,.15,'plank'); k.slab([(px+.02,py+.02,.19),(px+.22,py+.02,.24),(px+.22,py+.17,.17),(px+.02,py+.17,.17)],.02,'page'); k.slab([(px+.02,py+.17,.17),(px+.22,py+.17,.17),(px+.22,py+.32,.24),(px+.02,py+.32,.19)],.02,'page')
    for d in (-.13,.13): beam(k,(.55+d,1.4,0),(.55-d,1.4,.6),.018,'wood')
    stones(k,.1,.1,.2,1.5,.22); stones(k,.2,.1,1.0,.2,.22); pots(k,((.35,1.05,.24),),'clay')
    flag(k,1.25,.35,1.35); c=math.cos(math.radians(225)); k.mesh([(x+.77*c-u*c,y+.77*c+u*c,z) for u,z in ((-.11,.52),(.11,.52),(.11,1.06),(-.11,1.06))],[(0,1,2,3)],'cloth')
SHEETS['america_university']=[("america_university",university,3,"school of the sky watchers, a place of learning and not a pyramid temple: round white plastered observatory tower with dark red bands on a broad low platform of fitted grey stone, its smaller upper drum of bare grey stone with narrow sighting windows under a low rounded stone cap, pillared hall with dark red square pillars, small teal discs and stepped battlements, one great round carved calendar stone standing upright on a plinth with plain concentric rings and rays and a small gold centre, low wooden stands with opened folding books, crossed wooden sighting sticks, low dry stone wall; no straw roof, no faces, no writing; the court is open and transparent")]
# --- wonder -------------------------------------------------------------------------------------------------------------
def wonder(k):                                          # great pyramid of six steps, stairs on both fronts, temple with a high roof crest
    n=6; h=.43; s=.335
    for i in range(n): a=.3+i*s; plat(k,a,a,5-a,5-a,i*h,h)
    top=n*h; a=.3+(n-1)*s; run=a-.08
    for f in 'xy': stair(k,f,a+.08,2.5,1.0,top+.02,run,20)
    for f in 'xy':                                      # dark red panels with plaques on every step, both sides of the stairs
        for i in range(n-1):
            b=.3+i*s+h*.1; z=i*h+h*.67
            for u0,u1 in ((b+.12,1.85),(3.15,5-b-.12)):
                if u1-u0<.3: continue
                k.box(*((b-.012,u0,z,b+.02,u1,z+.09) if f=='x' else (u0,b-.012,z,u1,b+.02,z+.09)),'redp')
                m=max(1,round((u1-u0)/.4)); [disc(k,((b-.03,u0+(u1-u0)*(j+.5)/m,z+.045) if f=='x' else (u0+(u1-u0)*(j+.5)/m,b-.03,z+.045)),f,.05,.03,'teal' if (i+j)%2 else 'gold',12) for j in range(m)]
    # temple on the top
    q=a+.12; house(k,q,q,5-q,5-q,top,.72,'plast','redp',.03)
    for f in 'xy': portal(k,f,q,2.5,top,.34,.5)
    frust(k,q-.1,q-.1,5-q+.1,5-q+.1,top+.72,top+.8,-.02,'redp'); frust(k,q-.04,q-.04,5-q+.04,5-q+.04,top+.8,top+1.16,.2,'plast'); k.box(q+.14,q+.14,top+1.16,4.86-q,4.86-q,top+1.22,'redp')
    # crest: tall pierced wall across the roof, seen from both fronts
    for d,z0,z1,c in ((.42,1.22,1.5,'plast'),(.38,1.5,1.56,'redp'),(.36,1.56,1.82,'plast'),(.32,1.82,1.88,'redp'),(.26,1.88,2.06,'plast')): k.box(2.5-d,2.5-d,top+z0,2.5+d,2.5+d,top+z1,c)
    for f in 'xy':
        for u in (-.2,0,.2): k.box(*((2.5-.425,2.5+u-.05,top+1.28,2.5-.4,2.5+u+.05,top+1.44) if f=='x' else (2.5+u-.05,2.5-.425,top+1.28,2.5+u+.05,2.5-.4,top+1.44)),'dark')
        disc(k,((2.5-.4,2.5,top+1.69) if f=='x' else (2.5,2.5-.4,top+1.69)),f,.12,.03,'gold',18)
    for d in ((-1,-1),(1,-1),(-1,1),(1,1)): k.box(2.5+d[0]*.2-.06,2.5+d[1]*.2-.06,top+2.06,2.5+d[0]*.2+.06,2.5+d[1]*.2+.06,top+2.2,'plast')
    # fire bowls, side shrines on the lowest step, banners
    for x,y in ((.14,1.78),(.14,3.22),(1.78,.14),(3.22,.14)): plat(k,x-.13,y-.13,x+.13,y+.13,0,.2,band=None); brazier(k,x,y,.2,.3)
    for x,y in ((a+.1,a+.1),(a+.1,4.9-a),(4.9-a,a+.1)): brazier(k,x,y,top,.24)
    for x,y in ((.6,4.4),(4.4,.6),(.6,.6)): house(k,x-.22,y-.22,x+.22,y+.22,h,.4,'plast','redp',.02); portal(k,'x',x-.21,y,h,.15,.24); portal(k,'y',y-.21,x,h,.15,.24); straw(k,x-.22,y-.22,x+.22,y+.22,h+.44,.45,'x',.1)
    for f in 'xy': [banner(k,f,q-.01,u,top+.12,top+.6,.16) for u in (2.17,2.83)]; [banner(k,f,.3+2*s,u,2*h+.03,3*h-.06,.24) for u in (1.68,3.32)]
    flag(k,1.2,.18,1.6,.36,.62); flag(k,4.2,.18,1.6,.36,.62); k.post(.18,1.2,1.6,r=.03); k.box(.17,1.23,.94,.19,1.59,1.56,'cloth'); k.post(.18,3.85,1.6,r=.03); k.box(.17,3.88,.94,.19,4.24,1.56,'cloth')
SHEETS['america_wonder']=[("america_wonder",wonder,5,"the greatest building of the lords of the city, a colossal stepped pyramid of six high terraces of closely fitted grey stone with bright white plastered edges and long dark red panels set with round plaques of dull gold and blue-green stone, one broad steep stair with white side walls on each visible front, on the summit a white temple with dark red bands and dark doorways under a high mansard roof that carries a tall square pierced crest of white plaster and dark red bands with a golden disc, clay fire bowls with flames beside the stairs and on the summit, three small thatched shrines on the corners of the lowest terrace; crisp and well kept; no twin shrines, no faces, no skulls, no writing")]
