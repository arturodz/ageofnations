"""What no people owns: the monument to be held in King of the Hill, and the relic. Sheets: monument, relic."""
from yard import *
COL.update(old=(.47,.44,.37),worn=(.38,.35,.29),gold=(.62,.42,.09),ivory=(.66,.60,.47),gem=(.05,.20,.14),ruby=(.30,.03,.03),silver=(.5,.5,.48))
STYLE="One single object of no particular country, NOT a house or a yard: an exception to every sentence about buildings, roofs, walls, yards, fences and wear above"
def monument(k):                                        # weathered needle on three steps, stumps of four pillars, pole for the holder's flag
    for i in range(3): a=.12+.2*i; k.box(a,a,.13*i,2-a,2-a,.13*(i+1),'old' if i%2==0 else 'worn')
    z=.39; k.box(.66,.66,z,1.34,1.34,z+.07,'old'); k.box(.71,.71,z+.07,1.29,1.29,z+.36,'worn'); k.box(.66,.66,z+.36,1.34,1.34,z+.43,'old'); z+=.43
    f=lambda t:.24-.095*t; H=1.75
    lathe(k,1,1,[(z,f(0)*1.414),(z+H,f(1)*1.414)],'old',4,.5)
    for t in (.06,.3,.34,.62,.66,.94): d=f(t)+.012; k.box(1-d,1-d,z+H*t,1+d,1+d,z+H*t+.04,'worn')
    for t0,t1 in ((.10,.27),(.40,.58),(.72,.9)):        # sunk panels
        d=f(t0); [k.box(*((1-d-.004,1-d*.55,z+H*t0,1-d+.06,1+d*.55,z+H*t1) if a else (1-d*.55,1-d-.004,z+H*t0,1+d*.55,1-d+.06,z+H*t1)),'worn') for a in (0,1)]
    lathe(k,1,1,[(z+H,f(1)*1.5),(z+H+.03,f(1)*1.5),(z+H+.3,.01)],'bronze',4,.5)
    for x,y,h in ((.3,.3,.3),(.3,1.7,.62),(1.7,1.7,.5),(1.7,.3,.22)): cyl(k,x,y,.13,.2,.13,.13,'old',16); cyl(k,x,y,.2,.13+h,.1,.095,'old',16)
    beam(k,(.95,.25,.2),(1.3,.22,.2),.075,'old')        # fallen drum
    k.post(1.5,.5,.5,'worn',.08,.26); k.post(1.5,.5,2.35,r=.026,z=.3); lathe(k,1.5,.5,[(2.33,.03),(2.38,.05),(2.44,.01)],'bronze',10); k.box(1.525,.49,1.72,2.07,.51,2.28,'cloth')
def relic(k):                                           # house-shaped golden casket on a folded cloth
    R=lambda t:.215+.012*math.sin(5*t)+.008*math.sin(11*t+1); n=48; A=[2*math.pi*i/n for i in range(n)]
    sq=lambda t:min(1/max(abs(math.cos(t)),abs(math.sin(t))),1.2)
    k.mesh([(.25+R(t)*sq(t)*math.cos(t),.25+R(t)*sq(t)*math.sin(t),.002) for t in A]+[(.25+.2*sq(t)*math.cos(t),.25+.2*sq(t)*math.sin(t),.018+.006*math.sin(7*t)) for t in A],[tuple(range(n,2*n))]+[(i,(i+1)%n,n+(i+1)%n,n+i) for i in range(n)],'ivory')
    x0,y0,x1,y1=.17,.11,.33,.39
    for x in (x0+.015,x1-.015):
        for y in (y0+.015,y1-.015): lathe(k,x,y,[(.018,.012),(.032,.018),(.05,.012)],'gold',10)
    k.box(x0-.012,y0-.012,.045,x1+.012,y1+.012,.06,'gold'); k.box(x0,y0,.06,x1,y1,.165,'gold'); k.box(x0-.01,y0-.01,.16,x1+.01,y1+.01,.175,'silver'); k.gable(x0,y0,x1,y1,.175,.1,'y','gold','gold',.012,.01)
    k.box(.245,y0-.01,.28,.255,y1+.01,.298,'gold'); [lathe(k,.25,y,[(.295,.008),(.308,.014),(.322,.004)],'gold',10) for y in (y0,.25,y1)]
    for y in (.155,.25,.345):                           # arched panels of dark enamel with a stone in each
        k.box(x0-.004,y-.032,.072,x0+.01,y+.032,.148,'gem'); disc(k,(x0-.012,y,.112),'x',.014,.01,'ruby',12)
    for y in (.11,.2025,.2975,.39): k.box(x0-.008,y-.006,.06,x0+.01,y+.006,.16,'silver')
    k.box(.2,y0-.004,.072,.3,y0+.01,.148,'gem'); disc(k,(.25,y0-.012,.112),'y',.018,.01,'ruby',12); disc(k,(.25,y0-.016,.215),'y',.02,.01,'silver',12)
SHEETS=dict(
  monument=[("monument",monument,2,"ancient standing monument: a tall slender four-sided needle of weathered warm-grey stone with worn plain relief bands and chipped edges, a green-tinged bronze cap, on a moulded pedestal and three broad worn stone steps with cracks, a little moss and grass in the joints, on the corners the broken stumps of four round pillars, one fallen piece; beside it a dark wooden flag pole with a bronze knob that carries one large clean magenta flag with soft cloth folds, gently shaded from bright to darker magenta, the only magenta; no writing, no faces, no figures")],
  relic=[("relic",relic,.5,"one small precious reliquary casket in the shape of a little house, of warm gilded metal with silver ridges and beading, arched panels of dark green enamel each with one dark red gemstone, small knobs on the ridge, four ball feet, soft metallic shine; it stands on a small square cloth of thick ivory-white linen with soft folds and a thin dull gold hem lying flat on the ground; NO magenta anywhere in this picture, no banner, no cloth of the player, no cross, no writing, no grass, no stones")],
)
