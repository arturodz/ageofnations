"""The buildings of every style in the Feudal and the Imperial Age, made from those of the Castle Age: other materials, another height,
and in the Imperial Age a tower in the manner of the country. Sheets: STYLE_early0..2 and STYLE_late0..4, e.g. make.py all ages west_early1"""
import sys, re, importlib
from kit import *
name=sys.argv[-1].split('_')[0]; base=importlib.import_module(name)
def find(b): return next((r for l in base.SHEETS.values() for r in l if r[0]==b),None)

# --- a tower for each country: w wide at (x,y), its walls h high
def pyramid(k,x,y,r,z,h,c): k.mesh([(x-r,y-r,z),(x+r,y-r,z),(x+r,y+r,z),(x-r,y+r,z),(x,y,z+h)],[(0,1,4),(1,2,4),(2,3,4),(3,0,4),(3,2,1,0)],c)
def flag(k,x,y,z): k.post(x,y,z+.5,'timber',.028,z); k.box(x-.36,y-.008,z+.24,x-.02,y+.008,z+.48,'cloth')
def west(k,x,y,w,h):
    r=w/2; k.box(x-r,y-r,0,x+r,y+r,h,'stone'); k.box(x-r-.04,y-r-.04,h-.1,x+r+.04,y+r+.04,h+.012,'stone'); k.box(x-r+.05,y-r+.05,h,x+r-.05,y+r-.05,h+.34,'wall')
    for d in (-.5,.5): k.box(x-r+.04,y+d*r-.07,h+.07,x-r+.06,y+d*r+.07,h+.27,'dark'); k.box(x+d*r-.07,y-r+.04,h+.07,x+d*r+.07,y-r+.06,h+.27,'dark')
    pyramid(k,x,y,r+.07,h+.34,w*1.25,'slate'); flag(k,x,y,h+.3+w*1.25)
def east(k,x,y,w,h):
    r=w/2; k.box(x-r,y-r,0,x+r,y+r,h,'sand')
    for z in (h*.55,h-.12): k.box(x-r-.03,y-r-.03,z,x+r+.03,y+r+.03,z+.1,'brick')
    lathe(k,x,y,[(h,r*.86),(h+.16,r*.86)],'brick',16); lathe(k,x,y,[(h+.16,r*.92),(h+.3,r*.9),(h+.44,r*.72),(h+.54,r*.42),(h+.6,.05),(h+.78,.02)],'lead'); flag(k,x,y,h+.6)
def asia(k,x,y,w,h):
    r=w/2; k.box(x-r-.08,y-r-.08,0,x+r+.08,y+r+.08,.16,'stone'); z=.16; n=3
    for i in range(n):
        q=r*(1-.16*i); s=(h-.16)/n; k.box(x-q,y-q,z,x+q,y+q,z+s,'plaster')
        for a,b in ((-1,-1),(1,-1),(-1,1)): k.post(x+a*q,y+b*q,z+s,'dtimber',.035,z)
        e=q+.2; t=q*.7; z+=s; k.mesh([(x+a*e,y+b*e,z-.03) for a,b in ((-1,-1),(1,-1),(1,1),(-1,1))]+[(x+a*t,y+b*t,z+.17) for a,b in ((-1,-1),(1,-1),(1,1),(-1,1))],[(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7),(3,2,1,0),(4,5,6,7)],'rtile'); z+=.06 if i<n-1 else .12
    pyramid(k,x,y,r*.5,z,.28,'rtile'); flag(k,x,y,z+.2)
def north(k,x,y,w,h):
    r=w/2; lathe(k,x,y,[(0,r*1.08),(h,r*1.08)],'log',8,.5); lathe(k,x,y,[(h-.02,r*1.34),(h+.14,r*1.3),(h+.3,r*1.3)],'log',8,.5)
    lathe(k,x,y,[(h+.28,r*1.5),(h+.3+w*1.5,.03)],'shake',8,.5); flag(k,x,y,h+.2+w*1.5)
def africa(k,x,y,w,h):
    r=w/2; lathe(k,x,y,[(0,r*1.45),(h*.5,r*1.25),(h,r*1.1)],'mud',4,.5)
    for z in (h*.45,h*.72):
        for d in (-.5,0,.5): k.box(x-r*1.02-.1,y+d*r-.018,z,x-r*.6,y+d*r+.018,z+.035,'palm'); k.box(x+d*r-.018,y-r*1.02-.1,z,x+d*r+.018,y-r*.6,z+.035,'palm')
    for a,b in ((-1,-1),(1,-1),(-1,1),(1,1)): lathe(k,x+a*r*.6,y+b*r*.6,[(h-.05,.09),(h+.16,.07),(h+.28,.015)],'mud',8)
    lathe(k,x,y,[(h-.02,r*.55),(h+.3,r*.4),(h+.5,.03)],'mud',10); flag(k,x,y,h+.42)
def india(k,x,y,w,h):
    r=w/2; k.box(x-r,y-r,0,x+r,y+r,h,'sand')
    for z in (.0,h*.5,h-.08): k.box(x-r-.05,y-r-.05,z,x+r+.05,y+r+.05,z+.09,'carved')
    for a,b in ((-1,-1),(1,-1),(-1,1),(1,1)): k.post(x+a*r*.75,y+b*r*.75,h+.36,'sand',.04,h)
    k.box(x-r-.08,y-r-.08,h+.36,x+r+.08,y+r+.08,h+.42,'carved'); lathe(k,x,y,[(h+.42,r*.95),(h+.54,r*.93),(h+.66,r*.72),(h+.74,r*.35),(h+.78,.06),(h+.9,.02)],'sand'); flag(k,x,y,h+.72)
def america(k,x,y,w,h):
    for i,(q,z) in enumerate(((.68,0),(.6,.33),(.52,.66))): k.box(x-w*q,y-w*q,z*h*.9,x+w*q,y+w*q,(z+.33)*h*.9,'fit'); k.box(x-w*q-.02,y-w*q-.02,(z+.33)*h*.9-.06,x+w*q+.02,y+w*q+.02,(z+.33)*h*.9+.012,'plast')
    z=h*.89; r=w*.4; k.box(x-r,y-r,z,x+r,y+r,z+.42,'plast'); k.box(x-r-.03,y-r-.03,z+.32,x+r+.03,y+r+.03,z+.432,'redp'); k.box(x-r-.01,y-.09,z,x-r,y+.09,z+.27,'dark')
    k.box(x-r*.3,y-r,z+.42,x+r*.3,y+r,z+.8,'plast'); k.box(x-r*.3-.02,y-r-.02,z+.72,x+r*.3+.02,y+r+.02,z+.812,'redp'); flag(k,x,y+r*.6,z+.78)
TOWER=globals()[name]

# What the blocks are made of, and what the painter hears about it.
POOR=dict(west=(dict(tile='thatch',stone='plank',slate='thatch',pale='plank'),"grey weathered planks, rough posts and brown daub; every roof is shaggy old straw thatch, no clay tiles, no dressed stone"),
 east=(dict(sand='mud',brick='mud',dome='mud',lead='mud',clay='reed',tile='reed',slab='mud'),"plain mud brick smoothed by hand, reed mats and palm poles; every roof is flat mud or reeds, no dressed stone, no brick bands, no tiles"),
 asia=(dict(rtile='bark',ridge='hay',plaster='ochre',stone='dtimber',brick='ochre'),"rough round posts, woven bamboo and brown clay walls; every roof is thick straw or bark held down by poles and stones, no clay tiles, no white plaster"),
 north=(dict(shake='sod',carved='log',plaster='log',stone='log'),"rough logs with the bark still on and wattle; every roof is living green turf with long grass, no shingles, no carved boards, no plaster"),
 africa=(dict(mud='pise',coral='pise',top='straw',carved='palm',redrock='pise'),"rough brown clay and bundles of sticks; roofs and shades are straw and woven palm mats, no buttresses with cones, no carved doors"),
 india=(dict(sand='clay',carved='teak',grey='clay',brass='teak',stone='clay',tile='leafthatch'),"washed brown mud walls and dark teak posts; every roof is thick shaggy palm-leaf thatch, no carved stone, no kiosks, no brass"),
 america=(dict(plast='clay',redp='reed',fit='rock',copper='clay',gold='clay',teal='reed'),"brown clay daubed on reeds and rough field stones; every roof is thick shaggy straw, no white plaster, no painted bands, no fitted stone"))
RICH=dict(west=(dict(thatch='slate',tile='slate',wall='stone',plank='timber'),"finely dressed pale limestone with moulded ledges, tall leaded windows and carved oak; every roof is steep blue-grey slate with lead ridges, no thatch, no daub; the square tower has an open belfry and a slate spire"),
 east=(dict(mud='sand',reed='clay',clay='clay',hay='hay'),"crisp dressed pale sandstone in neat courses with bands of red brick, pierced stone screens, carved doors with bronze; domes of dull grey lead; the square tower carries a small leaden dome"),
 asia=(dict(bark='rtile',ochre='plaster',hay='rtile'),"clean white plaster between dark polished timber, carved brackets, high podiums of dressed stone; sweeping roofs of glazed deep blue-green tile with heavy ridges; the tower is a slender pagoda of three roofs"),
 north=(dict(sod='shake',turf='shake',log='log',hide='plaster'),"squared logs with richly carved and lightly painted window frames above whitewashed brick ground floors; every roof is fresh silver shingle with carved crests, no turf; the eight-sided log tower has a tall tent roof"),
 africa=(dict(pise='mud',straw='top',palm='palm'),"smooth pale clay freshly plastered with moulded geometric patterns and tall pilasters, rows of beam ends, carved dark doors with iron studs; flat roofs behind parapets with many clay cones; the tapering tower bristles with beam ends"),
 india=(dict(clay='sand',leafthatch='carved',teak='sand',grey='sand'),"finely carved rose sandstone with inlay of white marble, pillared balconies and deep eaves, brass finials; no mud and no thatch; the square tower ends in a domed kiosk on four pillars"),
 america=(dict(rock='fit',reed='plast',clay='plast'),"perfectly fitted grey stone and brilliant white plaster with painted dark red and dull teal bands and round plaques; trimmed straw roofs with painted ridge boards; the stepped tower carries a small white shrine with a tall roof comb"))
# The old descriptions name the roofs of the Castle Age.
ROOF=dict(west=('thatch','slate'),east=('reed','dressed stone'),asia=('straw','glazed tile'),north=('turf','silver shingle'),africa=('straw','smooth clay'),india=('palm thatch','carved stone'),america=('straw','trimmed straw'))[name]
def said(d,late):
    if not late: d=d.replace('weathered dull turquoise dome','dome of bare brown mud brick')
    return re.sub(r'\b(clay[- ]til(e|ed)|til(e|ed)|slate|shingled?|thatch(ed)?|bark|straw roof|mat shade)\b(?! dumm)',lambda m:ROOF[late]+(' roof' if m[0]=='straw roof' else ' shade' if m[0]=='mat shade' else ''),d)
def dress(f,ways,high,tower=None):
    def g(k):
        swap=ways[name][0]; own=k.mesh; k.mesh=lambda v,s,c: own(v,s,(lambda d:d if d in COL else c)(swap.get(c,c)))
        k.M=k.M@Matrix.Diagonal((1,1,high,1)); f(k); k.mesh=own
        if tower: TOWER(k,*tower)
    return g
def early(b,out=None):
    r=find(f'{name}_{b}')
    return r and (f'{name}_{out or b+"1"}',dress(r[1],POOR,.9),r[2],f"POOR EARLY FORM of this building, a few generations older, built of {POOR[name][1]}. That holds whatever the following says about materials: {said(r[3],0)}")
def late(b,at,out=None,who=name):
    r=find(f'{who}_{b}')
    return r and (f'{who}_{out or b+"3"}',dress(r[1],RICH,1.1,at),r[2],f"RICH LATE FORM of this building, rebuilt at the height of the realm's wealth, of {RICH[name][1]}, a small magenta flag on top. That holds whatever the following says about materials: {said(r[3],1)}")
def sheet(*l): return [r for r in l if r]
SHEETS={f'{name}_early0':sheet(early('town_center')),
 f'{name}_early1':sheet(early('barracks'),early('archery_range'),early('stable'),early('blacksmith')),
 f'{name}_early2':sheet(early('market'),early('dock'),early('mill')),
 f'{name}_late0':sheet(late('town_center',(3.35,3.35,.85,2.35))),
 f'{name}_late1':sheet(late('castle',(3.45,3.45,.75,2.6))),
 f'{name}_late2':sheet(late('barracks',(2.55,2.55,.6,1.75)),late('archery_range',(.42,2.58,.5,1.45)),late('stable',(2.58,2.58,.5,1.45)),late('siege_workshop',(2.58,.42,.5,1.35))),
 f'{name}_late3':sheet(late('blacksmith',(2.58,2.58,.5,1.4)),late('market',(.45,2.55,.5,1.5)),name!='east' and late('monastery',(2.5,2.5,.62,2.0)),late('university',(2.5,2.5,.62,1.9))),
 f'{name}_late4':sheet(late('dock',(2.6,2.6,.5,1.5)),late('mill',(1.65,1.65,.4,1.25)),late('house0',(1.66,1.66,.36,1.3),'manor0'),late('house1',(1.66,1.66,.36,1.15),'manor1'))}
if name in('east','africa'): SHEETS[f'{name}_late5']=sheet(*(late('monastery',(2.5,2.5,.62,2.0),who=w) for w in ('byzantines','east','ethiopians')))
STYLE=base.STYLE
