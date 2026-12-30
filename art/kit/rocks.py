"""Gold and stone mines, each in three shapes and three stages of being dug away on the same foot, and loose boulders.
Sheets: gold, stone, loose."""
import random
from functools import partial
from kit import *
COL.update(rock=(.17,.14,.11),ore=(.80,.50,.06),lime=(.40,.38,.33),boulder=(.47,.42,.33))
STYLE="NOT buildings: natural rock standing in the wild, an exception to every sentence about buildings, blocks, walls and vertical edges above. The lumps of the guide are weathered natural rock; keep each lump's place, size, outline and main facets, but give it the surface of real rock: irregular fractures, worn rounded edges, cracks, small ledges, grit, dull lichen. No ruler-straight or upright edges, no slabs, no bricks, no crystals. The foot is half sunk in the ground: it ends unevenly in small broken stones, crumbs and a few short dull grass blades, never in a straight cut line. Facets looking to the lower right are clearly darker, about half as bright as those looking up or to the lower left. Lumps are angular and broken, never round cobbles No magenta, no cloth, no soil patch under the rock"
def rock(k,x,y,r,h,seed,c,ore=0):
    """A lump `r` in radius and `h` high whose lower half is under the ground, hewn from a ball by random planes. `ore` is the share of gold."""
    import bmesh
    from mathutils import noise
    R=random.Random(seed); bm=bmesh.new(); bmesh.ops.create_icosphere(bm,subdivisions=6 if r>.18 else 4,radius=1)
    cut=[(V((R.gauss(0,1),R.gauss(0,1),abs(R.gauss(.35,.5)))).normalized(),R.uniform(.54,.90)) for _ in range(12)]+[(V((R.uniform(-.35,.35),R.uniform(-.35,.35),1)).normalized(),.72)]
    a=R.uniform(0,math.pi); ca,sa=math.cos(a),math.sin(a); wide=R.uniform(.80,.95); vs=[]
    for v in bm.verts:
        d=v.co.normalized(); q=d*min([1]+[t/d.dot(n) for n,t in cut if d.dot(n)>.01]); o=V((seed*3.1,seed*1.7,0))
        q*=1+.10*noise.noise(q*2.2+o)+.05*noise.noise(q*6+o); X,Y=q.x*1.12,q.y*wide*1.12
        vs.append((x+r*(X*ca-Y*sa),y+r*(X*sa+Y*ca),max(0,q.z)*h*1.02))
    fs=[[v.index for v in f.verts] for f in bm.faces]; bm.free(); parts={}
    for f in fs:
        if all(vs[i][2]<=0 for i in f): continue
        p=sum((V(vs[i]) for i in f),V((0,0,0)))/3; n=noise.noise(p*3.4+V((seed*.37,0,0)))+.30*noise.noise(p*11)
        parts.setdefault('ore' if ore and n>.32-ore else c,[]).append(f)
    for m,f in parts.items():
        used=sorted({i for t in f for i in t}); at={i:j for j,i in enumerate(used)}; k.mesh([vs[i] for i in used],[[at[i] for i in t] for t in f],m)
# Big lumps of the three shapes: place, radius, height. Local +x runs up-right on screen and +y up-left.
SHAPES=[[(.58,.55,.47,.60),(.24,.70,.30,.36),(.70,.17,.28,.30)],[(.42,.62,.42,.54),(.76,.40,.34,.46),(.26,.22,.27,.24)],[(.52,.44,.46,.50),(.22,.30,.25,.32),(.72,.80,.30,.44)]]
def mine(shape,stage,c,ore,k):
    R=random.Random(shape*31+(7 if ore else 0))
    for i,(x,y,r,h) in enumerate(SHAPES[shape]):
        if not ore: x,y,r,h=y,1-x,r*1.06,h*.72       # stone lies lower and broader, and the other way round
        s=shape*10+i+(100 if ore else 1)
        if stage<2: rock(k,x,y,r,h*(1,.56)[stage],s,c,ore)
        else:                               # broken up: a few low stumps where the lump stood
            for j in range(3): a=j*2.1+R.random()*1.4; q=r*(.66,.42,.27)[j]; rock(k,x+math.cos(a)*(r-q)*.9,y+math.sin(a)*(r-q)*.9,q,q*R.uniform(.35,.65),s*7+j,c,ore)
    # Rubble fills the tile out to its edges, so that neighbours meet; the same at every stage, so the foot stays.
    # Few of it is large, and it lies in heaps with gaps between.
    for i in range(26):
        heap=(i*i*.37+shape*.3)%4; t=(heap+R.gauss(0,.13))%4; e=abs(R.gauss(0,.10))+.02; u=t%1; x,y=[(u,e),(1-e,u),(1-u,1-e),(e,1-u)][int(t)]; r=.03+.15*R.random()**2.6
        rock(k,x,y,r,r*R.uniform(.5,1.1),400+shape*50+i,c,ore)
def boulder(n,k):
    if n==0: rock(k,.25,.25,.20,.24,901,'boulder'); rock(k,.44,.10,.06,.06,902,'boulder'); rock(k,.05,.36,.05,.04,903,'boulder')
    if n==1:
        for a in ((.46,.42,.34,.42,911),(.18,.60,.20,.20,912),(.64,.16,.14,.13,913),(.10,.22,.10,.09,914),(.36,.06,.07,.06,915)): rock(k,*a,'boulder')
    if n==2:
        for a in ((.66,.62,.46,.66,921),(.28,.86,.30,.38,922),(.94,.26,.30,.34,923),(.30,.36,.22,.22,924),(.60,.10,.12,.12,925),(.08,.60,.10,.08,926),(1.10,.62,.16,.2,927)): rock(k,*a,'boulder')
    if n==3:
        R=random.Random(5)
        for i in range(9): r=R.uniform(.018,.055); rock(k,R.uniform(.04,.36),R.uniform(.04,.36),r,r*.8,940+i,'boulder')
def sheet(name,c,ore,what):
    look=['full height','dug down to about half','almost exhausted: low broken stumps and rubble']
    return [(f'{name}{s}{"abc"[g]}',partial(mine,s,g,c,ore),1,f'{what}, {look[g]}') for s in range(3) for g in range(3)]
SHEETS=dict(gold=sheet('gold','rock',.27,'dark grey-brown rock with thick lumps and broad bands of rich yellow native gold about where the guide is yellow, in natural lumps, seams and crusts with irregular soft-edged borders, never zigzag or striped; metal but not glowing'),
    stone=sheet('stone','lime',0,'pale grey limestone outcrop, clean light broken faces and greyer weathered ones'),
    loose=[('rock0',partial(boulder,0),.5,'single small fieldstone of light warm grey-buff, a little moss, with two crumbs beside it'),('rock1',partial(boulder,1),.8,'medium weathered boulder of light warm grey-buff stone with smaller ones at its foot, a little moss'),
        ('crag1',partial(boulder,2),1.2,'large weathered outcrop of light warm grey-buff rock of several boulders, dull moss and lichen'),('pebbles',partial(boulder,3),.4,'a few scattered separate small light grey-buff pebbles')])
