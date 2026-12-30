"""The four approved buildings and the approved walls: the pattern for every other set."""
from kit import *
def house(k):
    k.box(.55,.95,0,1.9,1.9,.16,'stone'); k.box(.57,.97,.16,1.88,1.88,.72,'wall'); k.gable(.57,.97,1.88,1.88,.72,.62,'x','thatch')
    k.box(.555,1.3,.0,.575,1.55,.5,'timber'); k.box(.42,1.27,0,.55,1.58,.07,'stone'); k.box(.85,.955,.36,1.1,.975,.56,'timber')
    k.box(1.5,1.55,.9,1.72,1.77,1.62,'stone')
    k.slab([(1.2,.42,.46),(1.95,.42,.46),(1.95,.98,.66),(1.2,.98,.66)],.05,'plank'); k.post(1.25,.47,.42); k.post(1.9,.47,.42)
    for i in range(3):
        for j in range(3-i): k.box(1.35,.7+j*.09+i*.045,i*.08,1.8,.78+j*.09+i*.045,.075+i*.08,'wood')
    k.fence((.12,.12),(.75,.12)); k.fence((1.1,.12),(1.9,.12)); k.fence((.12,.12),(.12,1.85))
    k.box(.32,.42,.12,.72,.66,.24,'wood')
    k.box(1.0,.94,.5,1.0,.95,.5,'timber')
def barracks(k):
    # two storeys along the two far sides, open ground floor, yard in front
    k.box(1.95,.15,0,2.85,.75,.75,'stone'); k.box(.15,2.0,0,.75,2.85,.75,'wall'); k.box(2.45,.75,0,2.85,2.85,.75,'wall'); k.box(.75,2.45,0,2.45,2.85,.75,'wall')
    k.box(1.95,.15,.75,2.85,2.85,1.35,'wall'); k.box(.15,1.95,.75,2.85,2.85,1.35,'wall')
    for t in (.75,1.25,1.75): k.post(2.0,t,.75)
    for t in (.9,1.4,1.9): k.post(t,2.0,.75)
    for t in (.2,.9,1.4,1.9): k.post(t,1.955,1.35,z=.75); k.post(1.955,t,1.35,z=.75)
    k.box(1.93,.13,.72,2.0,1.98,.8,'timber'); k.box(.13,1.93,.72,1.98,2.0,.8,'timber')
    k.gable(1.95,.15,2.85,2.3,1.35,.5,'y','tile'); k.gable(.15,1.95,2.85,2.85,1.35,.5,'x','tile')
    k.box(2.55,.35,1.5,2.78,.58,2.15,'stone')
    for t in (.55,1.2,1.75): k.box(1.935,t-.08,.98,1.96,t+.08,1.2,'dark')
    k.box(.5,1.9,.55,.75,1.94,1.25,'cloth')
    k.fence((.12,.12),(.12,1.9),.3); k.fence((.12,.12),(.75,.12),.3); k.fence((1.15,.12),(1.9,.12),.3)
    for x,y in ((.6,1.35),(.65,.75)): k.post(x,y,.5,'straw',.05); k.box(x-.04,y-.17,.34,x+.04,y+.17,.41,'straw')
    k.post(1.3,.95,.36,'wood',.025); k.post(1.3,1.45,.36,'wood',.025); k.box(1.28,.92,.32,1.32,1.48,.36,'wood')
    for i in range(4): k.box(1.24,1.03+i*.11,0,1.26,1.05+i*.11,.62,'wood')
def store(k):
    for x in (.25,1.0,1.75):
        for y in (.45,1.6): k.post(x,y,.72,r=.055)
    for y in (.45,1.6): k.box(.2,y-.05,.68,1.8,y+.05,.77,'timber')
    for x in (.25,1.75): k.box(x-.05,.4,.68,x+.05,1.65,.77,'timber'); k.post(x,1.02,1.3,z=.72)
    k.gable(.25,.45,1.75,1.6,.75,.62,'x','thatch',None,.17)
    for y0 in (1.05,):
        for i in range(3):
            for j in range(4-i): k.box(.45,y0+j*.12+i*.06,i*.1,1.2,y0+.11+j*.12+i*.06,.095+i*.1,'wood')
    k.box(1.35,1.1,0,1.65,1.4,.28,'plank'); k.box(1.3,.6,0,1.5,.8,.24,'plank')
    k.box(.18,.55,.2,.2,.75,.7,'cloth'); k.box(.35,.1,.1,.85,.2,.16,'wood'); k.post(.4,.15,.12,'wood',.03); k.post(.8,.15,.12,'wood',.03)
def hall(k):
    k.box(1.2,1.2,0,3.7,3.7,1.35,'wall'); k.box(1.17,1.17,0,3.73,3.73,.3,'stone')
    k.gable(1.2,1.2,3.7,3.7,1.35,1.15,'x','tile')
    # lean-to arcades on both front sides
    k.slab([(.4,1.6,.72),(1.22,1.6,1.1),(1.22,3.7,1.1),(.4,3.7,.72)],.07,'tile'); k.slab([(1.6,.4,.72),(3.7,.4,.72),(3.7,1.22,1.1),(1.6,1.22,1.1)],.07,'tile')
    for t in (1.7,2.35,3.0,3.6): k.post(.5,t,.72,r=.055); k.post(t,.5,.72,r=.055)
    # corner tower toward the viewer
    k.box(.7,.7,0,1.6,1.6,1.5,'stone'); k.box(.75,.75,1.5,1.55,1.55,2.1,'wall')
    for a,b in ((.75,.75),(1.55,.75),(.75,1.55)): k.post(a,b,2.1,z=1.5)
    c=(1.15,1.15,3.0); q=[(.58,.58,2.08),(1.72,.58,2.08),(1.72,1.72,2.08),(.58,1.72,2.08)]; k.mesh(q+[c],[(0,1,4),(1,2,4),(2,3,4),(3,0,4),(3,2,1,0)],'tile')
    k.box(.685,.98,0,.7,1.32,.75,'dark'); k.box(.5,.92,0,.7,1.38,.08,'stone'); k.box(.38,.92,0,.5,1.38,.04,'stone')
    k.box(.98,.68,.75,1.32,.7,1.4,'cloth')
    for x,y in ((.8,2.0),(.8,3.2)): k.box(x,y,0,x+.25,y+.3,.25,'plank')
    for x,y in ((2.0,.8),(2.7,.75),(3.2,.8)): k.box(x,y,0,x+.28,y+.25,.26,'plank')
def wallx(k,x0=0,x1=2,y=1):               # runs up-right
    k.box(x0,y-.2,0,x1,y+.2,.8,'stone')
    n=round((x1-x0)/.2)
    for i in range(0,n,2): k.box(x0+i*.2+.05,y-.2,.8,x0+i*.2+.25,y-.13,.95,'stone'); k.box(x0+i*.2+.05,y+.13,.8,x0+i*.2+.25,y+.2,.95,'stone')
def wally(k,y0=0,y1=2,x=1):               # runs up-left
    k.box(x-.2,y0,0,x+.2,y1,.8,'stone')
    n=round((y1-y0)/.2)
    for i in range(0,n,2): k.box(x-.2,y0+i*.2+.05,.8,x-.13,y0+i*.2+.25,.95,'stone'); k.box(x+.13,y0+i*.2+.05,.8,x+.2,y0+i*.2+.25,.95,'stone')
def tower(k,x=.5,y=.5,w=.9,h=1.45):
    a,b=x-w/2,y-w/2; k.box(a,b,0,a+w,b+w,h,'stone'); k.box(a-.05,b-.05,h-.12,a+w+.05,b+w+.05,h,'stone'); merlons(k,a-.05,b-.05,a+w+.05,b+w+.05,h)
def gate(k):                               # wall runs up-right; the road crosses it
    tower(k,.45,1.5,.9,1.45); tower(k,2.55,1.5,.9,1.45)
    pts=[]; r=.52; n=10
    for i in range(n+1): t=math.pi*i/n; pts.append((1.5-r*math.cos(t),.55+r*.75*math.sin(t)))
    for (xa,za),(xb,zb) in zip(pts,pts[1:]):   # wall over the arch
        k.mesh([(xa,1.2,za),(xb,1.2,zb),(xb,1.2,1.15),(xa,1.2,1.15),(xa,1.8,za),(xb,1.8,zb),(xb,1.8,1.15),(xa,1.8,1.15)],[(0,1,2,3),(7,6,5,4),(4,5,1,0),(3,2,6,7)],'stone')
    k.box(.9,1.2,0,.98,1.8,1.15,'stone'); k.box(2.02,1.2,0,2.1,1.8,1.15,'stone'); merlons(k,.9,1.2,2.1,1.8,1.15)
    for i in range(6): k.box(1.05+i*.165,1.3,.72,1.08+i*.165,1.33,1.0,'timber')
    k.box(2.4,1.04,.45,2.7,1.05,1.15,'cloth')

STYLE="North-western European around 1200: grey timber framing with lime-washed daub, rubble stone, faded red-brown clay tile or thatch"
# sheet: one or four of (sprite name, model, size in tiles, what the painter should make of it)
SHEETS=dict(
  sample=[("sample_house",house,2,"peasant house, thatched roof with a wooden ridge, lime-washed timber-framed walls on a rubble plinth, small shuttered window, stone chimney, lean-to of weathered planks over stacked firewood, handcart in the yard, woven fence"),
    ("sample_barracks",barracks,3,"barracks, two wings with clay tile roofs, half-timbered upper floor on posts, bunks in the shade under it, straw training dummies and a spear rack standing free in the open transparent yard, wattle fence"),
    ("sample_store",store,2,"open timber store, thatched roof on posts, no walls, stacked logs, crates, a bench"),
    ("sample_hall",hall,4,"town hall, clay tile roofs, square stone tower with bell stage and pyramid roof, arcades on posts with market goods beneath")],
  sample_walls=[("sample_wallx",wallx,2,"straight stone wall piece, both ends cut straight and flat"),("sample_wally",wally,2,"straight stone wall piece, both ends cut straight and flat"),
    ("sample_tower",tower,1,"square stone tower with small arrow slits"),("sample_gate",gate,3,"gatehouse, two towers with an arched passage between them, a raised iron portcullis at the top of the arch, the passage a real transparent hole")])
