"""Eastern and northern Europe around 1200: heavy logs, carved gables, shingle and turf roofs (Rus, Poles, Hungarians, Bohemians)."""
from yard import *
COL.update(log=(.30,.21,.13),shake=(.27,.25,.22),sod=(.17,.24,.07),carved=(.55,.42,.24),plaster=(.66,.60,.48),hide=(.40,.27,.15))

# --- helpers
def logs_wall(k,x0,y0,x1,y1,z0,z1,c='log'):             # log house: round logs on the two visible sides, their ends crossing at the corners
    n=max(2,round((z1-z0)/.12)); d=(z1-z0)/n; k.box(x0,y0,z0,x1,y1,z1,c)
    for i in range(n):
        z=z0+d*(i+.5); disc_log(k,(x0-.09,y0,z),(x1+.05,y0,z),d*.52,c,10); disc_log(k,(x0,y0-.09,z+d*.12),(x0,y1+.05,z+d*.12),d*.52,c,10)
def roof(k,x0,y0,x1,y1,z,h,ax,c='shake',o=.17,t=.09,wall='log',cross=.2):   # gable with carved boards crossing over the ridge
    k.gable(x0,y0,x1,y1,z,h,ax,c,wall,o,t)
    if ax=='x': m=(y0+y1)/2; s=h/(m-y0); p=lambda u,w:(x0-o-.03,m+u,z+h+t*.6-abs(u)*s+w)
    else: m=(x0+x1)/2; s=h/(m-x0); p=lambda u,w:(m+u,y0-o-.03,z+h+t*.6-abs(u)*s+w)
    e=(y1-y0 if ax=='x' else x1-x0)/2+o
    for q in (-1,1): a=p(q*e,0); b=p(0,0); d=V(b)-V(a); beam(k,a,V(b)+d.normalized()*cross,.035,'carved')
    if c=='sod': 
        for q in (-1,1):                                # logs that hold the turf at the eaves
            f=(lambda u:(u,m+q*e,z-o*s+t*.9)) if ax=='x' else (lambda u:(m+q*e,u,z-o*s+t*.9)); disc_log(k,f((x0 if ax=='x' else y0)-o),f((x1 if ax=='x' else y1)+o),.05,'wood')
def tent(k,x,y,r,z,h,c='shake',n=8):                    # steep eight-sided roof with a flared skirt and a wooden finial
    lathe(k,x,y,[(z-.06,r*1.28),(z,r*1.28),(z+h*.13,r*.95),(z+h,.03)],c,n,.5); lathe(k,x,y,[(z+h-.03,.03),(z+h+.06,.055),(z+h+.12,.03),(z+h+.3,.01)],'carved',8)
def window(k,ax,p,u,z,w=.2,h=.24):                      # small window in a carved frame
    f=(lambda a,b,d,e,g:k.box(p-g,a,d,p+.02,b,e,'carved' if g<.07 else 'dark')) if ax=='x' else (lambda a,b,d,e,g:k.box(a,p-g,d,b,p+.02,e,'carved' if g<.07 else 'dark'))
    f(u-w/2-.05,u+w/2+.05,z-.05,z+h+.07,.065); f(u-w/2,u+w/2,z,z+h,.075)
def stakes(k,a,b,h=.32,r=.045,gap=()):                  # row of pointed stakes
    d=V(b)-V(a); n=round(d.length/(r*2.3))
    for i in range(n+1):
        if any(g<=i/n<=q for g,q in gap): continue
        p=V(a)+d*i/n; z=h+.05*((i*5)%3-1); cyl(k,p.x,p.y,0,z,r,r,'wood',8); cyl(k,p.x,p.y,z,z+.09,r,.004,'carved',8)
def shields(k,ax,p,us,z,r=.11):
    for i,u in enumerate(us): c=(p-.05,u,z) if ax=='x' else (u,p-.05,z); disc(k,c,ax,r,.03,('red','linen','hide')[i%3]); disc(k,(c[0]-.02,u,z) if ax=='x' else (u,c[1]-.02,z),ax,r*.3,.02,'iron')

# --- big ones
def town_center(k):
    # hall along the back, gable to the sun; cross wing, gable to the shade; stair tower where they meet
    k.box(.62,2.12,0,3.86,3.86,.14,'stone'); logs_wall(k,.7,2.2,3.8,3.8,.14,1.45); roof(k,.7,2.2,3.8,3.8,1.45,1.35,'x',cross=.3)
    k.box(2.22,.62,0,3.86,2.2,.14,'stone'); logs_wall(k,2.3,.7,3.8,2.2,.14,1.2); roof(k,2.3,.7,3.8,3.0,1.2,1.15,'y',cross=.3)
    logs_wall(k,1.45,1.5,2.4,2.45,.14,2.15); k.box(1.36,1.41,2.15,2.49,2.54,2.23,'timber')
    for i in range(8):
        t=math.pi/4*(i+.5); k.post(1.925+.42*math.cos(t),1.975+.42*math.sin(t),2.78,r=.04,z=2.23)
    lathe(k,1.925,1.975,[(2.23,.5),(2.36,.5)],'plank',8,.5); cyl(k,1.925,1.975,2.45,2.68,.17,.08,'iron'); tent(k,1.925,1.975,.46,2.84,1.3)
    # balcony on brackets along the sunlit gable, carved windows
    k.box(.32,2.3,.8,.62,3.7,.86,'plank'); 
    for u in (2.35,2.8,3.2,3.65): beam(k,(.6,u,.5),(.36,u,.8),.03); k.post(.36,u,1.16,z=.86,r=.028)
    k.box(.33,2.3,1.12,.39,3.7,1.17,'carved'); door(k,'x',.62,3.0,.3,.46,.86); window(k,'x',.62,2.55,.95); window(k,'x',.62,3.45,.95); window(k,'x',.68,3.0,1.75,.24,.28)
    door(k,'x',.62,3.4,.3,.46,.14); window(k,'y',.62,2.7,.55); window(k,'y',.62,3.4,.55); window(k,'y',.68,3.05,1.42,.24,.28)
    # roofed stair up to the tower door
    for i in range(7): k.box(1.52,.62+i*.125,0,2.1,.745+i*.125,.1+i*.1,'plank')
    for y,z in ((.6,.75),(1.36,1.35)):
        for x in (1.5,2.12): k.post(x,y,z+.12,r=.045)
    k.gable(1.5,.55,2.12,1.42,1.38,.36,'y','shake',None,.1,.06); beam(k,(1.38,.4,1.36),(1.81,.4,1.86),.03,'carved'); beam(k,(2.24,.4,1.36),(1.81,.4,1.86),.03,'carved')
    for x in (1.5,2.12): k.post(x,.6,1.4,r=.045); k.post(x,1.36,1.4,r=.045)
    door(k,'y',1.41,1.81,.3,.5,.72)
    banner(k,'y',1.41,1.62,1.62,2.1,.22); banner(k,'x',1.36,1.98,1.25,2.05,.34); banner(k,'y',.62,3.05,.5,1.1,.26)
    # open store shed on the sunlit side, sledge, barrels
    for y in (1.3,2.0): k.post(.3,y,.6); k.post(1.0,y,.82)
    lean(k,.18,1.18,1.12,2.1,.6,.9,'x','plank'); barrel(k,.5,1.5); barrel(k,.52,1.78); basket(k,.8,1.45,'veg'); basket(k,.8,1.75,'red')
    cart(k,.75,.45,'straw'); logs(k,2.5,3.3,.2,3,.12); barrel(k,3.55,.4); k.box(3.7,.25,0,3.92,.5,.24,'plank')
    k.fence((.1,.1),(1.2,.1),.3); k.fence((.1,.1),(.1,1.1),.3)
def house0(k):                                          # log house on a high foot, carved gable to the sun
    k.box(.5,.72,0,1.86,1.72,.14,'stone'); logs_wall(k,.55,.77,1.8,1.67,.14,.72); roof(k,.55,.77,1.8,1.67,.72,.82,'x')
    window(k,'x',.47,1.0,.36,.17,.2); window(k,'x',.47,1.44,.36,.17,.2); window(k,'x',.54,1.22,.88,.15,.18); window(k,'y',.69,1.55,.36,.17,.2)
    # porch on the shaded side
    for x in (.8,1.25): k.post(x,.32,.6,r=.035)
    k.box(.76,.28,0,1.29,.7,.14,'plank'); k.box(.86,.16,0,1.2,.28,.07,'plank'); k.gable(.8,.32,1.25,.85,.6,.26,'y','shake',None,.08,.05); door(k,'y',.7,1.03,.24,.42,.14)
    k.box(1.4,1.3,1.1,1.6,1.5,1.62,'stone'); logs(k,1.42,1.8,.36,3,.1); barrel(k,.3,1.78,.24,.09); basket(k,.25,1.0,'veg')
    k.fence((.08,.1),(.66,.1),.28); k.fence((.08,.1),(.08,1.85),.28); k.fence((1.4,.1),(1.9,.1),.28); banner(k,'x',.46,1.22,.28,.68,.18)
def barracks(k):                                        # long hall, overhanging blockhouse, staked yard
    k.box(.95,1.95,0,2.88,2.88,.12,'stone'); logs_wall(k,1.0,2.0,2.82,2.82,.12,.85); roof(k,1.0,2.0,2.82,2.82,.85,.8,'x')
    k.box(.2,1.85,0,1.15,2.8,.14,'stone'); logs_wall(k,.27,1.92,1.08,2.73,.14,1.15); logs_wall(k,.17,1.82,1.18,2.83,1.15,1.7); pyramid(k,.17,1.82,1.18,2.83,1.7,1.0,'shake',.18); lathe(k,.675,2.325,[(2.66,.03),(2.74,.05),(2.95,.01)],'carved',8)
    for u in (2.1,2.55): k.box(.06,u-.06,1.36,.12,u+.06,1.5,'dark')
    for u in (.45,.9): k.box(u-.06,1.71,1.36,u+.06,1.77,1.5,'dark')
    door(k,'x',.2,2.32,.32,.6,.14)
    # gallery before the hall
    for x in (1.35,1.85,2.35,2.8): k.post(x,1.62,.6)
    lean(k,1.2,1.5,2.92,2.0,.6,.82,'y','shake'); door(k,'y',1.94,1.62,.3,.5,.12); shields(k,'y',1.93,(2.05,2.3,2.55),.42)
    # side shed for weapons
    for y in (.3,1.2): k.post(2.3,y,.55); k.post(2.82,y,.75)
    lean(k,2.2,.2,2.92,1.32,.55,.82,'x','plank'); rack(k,2.55,.35,1.15,5,.5)
    dummy(k,.8,.7); dummy(k,1.45,.62); dummy(k,.85,1.3); stakes(k,(.12,.12),(.12,1.75)); stakes(k,(.12,.12),(2.85,.12),gap=((.38,.56),))
    for x in (1.1,1.68): k.post(x,.12,.85,r=.05)
    k.gable(1.05,.02,1.73,.22,.85,.2,'x','shake',None,.06,.05)
    banner(k,'y',1.84,.67,.5,1.1,.26); banner(k,'x',.19,2.62,.35,1.0,.2); k.post(2.05,1.0,1.4,r=.03); k.box(2.02,.68,.85,2.04,.97,1.36,'cloth')
def castle(k):
    # boulder walls with a covered timber walk, round corner towers with wooden crowns, great keep under a steep roof
    H=.75
    def run(x0,y0,x1,y1,ax):
        k.box(x0,y0,0,x1,y1,H,'stone'); logs_wall(k,x0-.03 if ax=='y' else x0,y0-.03 if ax=='x' else y0,x1,y1,H,H+.32); k.gable(x0,y0,x1,y1,H+.42,.24,ax,'shake','log',.08,.06)
        for i in range(5):
            u=(x0 if ax=='x' else y0)+(i+.5)*((x1-x0) if ax=='x' else (y1-y0))/5
            k.box(*((u-.05,y0-.09,H+.13,u+.05,y0,H+.25) if ax=='x' else (x0-.09,u-.05,H+.13,x0,u+.05,H+.25)),'dark')
    run(.35,.5,.65,1.52,'y'); run(.35,2.5,.65,3.5,'y'); run(.5,.35,3.5,.65,'x'); k.box(3.35,.5,0,3.65,3.5,H+.3,'stone'); k.box(.5,3.35,0,3.5,3.65,H+.3,'stone')
    for x,y in ((.5,3.5),(3.5,.5),(3.5,3.5),(.5,.5)):
        lathe(k,x,y,[(0,.5),(.3,.45),(1.35,.43)],'stone',24); lathe(k,x,y,[(1.35,.5),(1.42,.55),(1.75,.55)],'plank',16); lathe(k,x,y,[(1.72,.66),(1.77,.66),(1.95,.5),(2.6,.03)],'shake',16); lathe(k,x,y,[(2.58,.03),(2.66,.05),(2.85,.01)],'carved',8)
        for t in (3.5,4.0,4.4): beam(k,(x+.53*math.cos(t),y+.53*math.sin(t),1.55),(x+.57*math.cos(t),y+.57*math.sin(t),1.55),.045,'dark')
    # gate tower, a real passage
    for y in (1.5,2.3): k.box(.1,y,0,.95,y+.22,1.2,'stone')
    k.box(.1,1.72,.72,.95,2.3,1.2,'stone'); logs_wall(k,.03,1.43,1.02,2.59,1.2,1.62); pyramid(k,.03,1.43,1.02,2.59,1.62,.85,'shake',.16)
    for u in (1.75,2.27): k.box(-.08,u-.06,1.36,-.02,u+.06,1.5,'dark')
    for i in range(4): k.box(.35,1.76+i*.14,.42,.38,1.8+i*.14,.72,'timber')
    k.box(.14,1.73,.0,.18,1.76,.6,'timber'); banner(k,'x',.1,1.61,.35,1.0,.18); banner(k,'x',.1,2.41,.35,1.0,.18)
    # keep
    k.box(1.55,1.55,0,3.05,3.05,.4,'stone'); k.box(1.6,1.6,.4,3.0,3.0,1.95,'stone'); logs_wall(k,1.48,1.48,3.12,3.12,1.95,2.5); hip(k,1.48,1.48,3.12,3.12,2.62,1.05,'x','shake',.18)
    for u in (1.75,2.15,2.55,2.95): beam(k,(u,1.6,1.7),(u,1.42,1.95),.035); beam(k,(1.6,u,1.7),(1.42,u,1.95),.035)
    for u in (1.8,2.3,2.8): k.box(u-.07,1.37,2.2,u+.07,1.43,2.35,'dark'); k.box(1.37,u-.07,2.2,1.43,u+.07,2.35,'dark')
    for u in (2.0,2.6): k.box(u-.05,1.57,1.2,u+.05,1.6,1.5,'dark'); k.box(1.57,u-.05,1.2,1.6,u+.05,1.5,'dark')
    banner(k,'y',1.58,2.3,.95,1.7,.3); banner(k,'x',1.58,2.3,1.2,1.75,.26)
def town_center0(k):
    # low hall under living turf, plank porch, well sweep, watch post
    k.box(1.0,1.95,0,3.8,3.72,.12,'stone'); logs_wall(k,1.05,2.0,3.75,3.65,.12,.68); roof(k,1.05,2.0,3.75,3.65,.7,.98,'x','sod',.26,.15,cross=.3)
    door(k,'x',.96,2.82,.4,.56,.12); window(k,'x',1.0,2.35,.36,.16,.18); window(k,'x',1.0,3.3,.36,.16,.18); k.box(2.3,2.65,1.55,2.75,3.0,1.85,'plank'); k.gable(2.3,2.65,2.75,3.0,1.85,.18,'x','plank',None,.07,.05)
    for x in (2.2,2.85): k.post(x,1.4,.6,r=.05)
    k.gable(2.2,1.4,2.85,2.3,.62,.4,'y','plank',None,.12); door(k,'y',1.92,2.52,.36,.5)
    # open store under turf on the right
    for x in (2.9,3.78):
        for y in (.3,1.1): k.post(x,y,.5,r=.055)
    roof(k,2.9,.3,3.78,1.1,.52,.4,'x','sod',.14,.12,None,.18); barrel(k,3.2,.6); barrel(k,3.5,.62); k.box(3.1,.8,0,3.5,1.0,.24,'plank')
    # watch post of four trunks
    for a in (.4,1.1):
        for b in (.4,1.1): beam(k,(a+(-.07 if a<.7 else .07),b+(-.07 if b<.7 else .07),0),(a,b,2.35),.055,'wood')
    for z in (.5,1.0): k.box(.3,.33,z,1.2,.37,z+.06,'wood'); k.box(.33,.38,z,.37,1.2,z+.06,'wood')
    k.box(.24,.24,1.45,1.26,1.26,1.53,'plank'); logs_wall(k,.3,.3,1.2,.36,1.53,1.85,'wood'); k.box(.3,.36,1.53,.36,1.2,1.85,'wood'); pyramid(k,.4,.4,1.1,1.1,2.32,.7,'shake',.25); ladder(k,(.02,.6,0),(.24,.6,1.55)); banner(k,'y',.2,.75,.95,1.6,.32)
    # well with a sweep, trunks, sledge
    logs_wall(k,1.65,.5,2.05,.9,0,.3,'wood'); k.box(1.7,.55,.301,2.0,.85,.31,'dark'); k.post(1.85,1.35,1.2,'wood',.05); beam(k,(1.86,1.75,.75),(1.85,.7,1.75),.035,'wood'); beam(k,(1.85,.7,1.73),(1.85,.7,.45),.01,'linen'); cyl(k,1.85,.7,.36,.5,.06,.08,'wood',9)
    logs(k,.35,.85,1.75,4,.13,'y'); logs(k,.35,.85,2.4,3,.13,'y'); banner(k,'x',.96,3.52,.2,.62,.18); stakes(k,(.1,1.5),(.1,3.0),.34); k.fence((1.5,.1),(2.7,.1),.3)
def barracks0(k):                                       # sunken hall under turf, stakes, weapon porch
    k.box(.75,1.75,0,2.85,2.8,.1,'stone'); logs_wall(k,.8,1.8,2.8,2.75,.1,.5); roof(k,.8,1.8,2.8,2.75,.52,.82,'x','sod',.2,.14,cross=.26); door(k,'x',.72,2.27,.32,.46,.08); shields(k,'x',.74,(1.95,2.6),.36,.09)
    shed(k,1.75,.95,2.75,1.55,.5,.66,'y','plank',.045); rack(k,2.2,1.05,1.5,4,.4); barrel(k,2.6,1.2)
    dummy(k,.7,.7); dummy(k,1.3,.65); dummy(k,.8,1.25); stakes(k,(.12,.12),(.12,2.85),.36,gap=((.72,.88),)); stakes(k,(.12,.12),(2.85,.12),.36,gap=((.42,.62),))
    for x in (1.27,1.82): k.post(x,.12,1.0,'wood',.05)
    disc_log(k,(1.15,.12,1.0),(1.94,.12,1.0),.05,'wood'); k.box(1.4,.11,.55,1.69,.13,.96,'cloth'); flag(k,.45,1.6,1.3)
def archery_range(k):                                   # long gallery at the back, raised on a log foot
    k.box(.25,2.25,0,2.85,2.88,.1,'stone'); logs_wall(k,.3,2.3,2.8,2.83,.1,.8); roof(k,.3,1.85,2.8,2.83,.8,.72,'x',wall=None)
    k.mesh([(.3,2.3,.8),(.3,2.83,.8),(.3,2.34,1.5)],[(0,1,2)],'log')
    for x in (.3,.92,1.55,2.18,2.8): k.post(x,1.88,.8)
    k.box(.22,1.84,.74,2.88,1.92,.81,'carved'); door(k,'y',2.24,1.24,.28,.5,.1); shields(k,'y',2.24,(1.75,2.0),.5,.09)
    for i in range(4): beam(k,(2.3+i*.12,2.05,0),(2.3+i*.12,2.22,.66),.013,'wood')
    k.box(.45,2.0,0,.8,2.18,.24,'plank'); butts(k); banner(k,'x',.22,2.57,.2,.8,.24)
    k.fence((2.88,.1),(2.88,1.7),.3); k.fence((1.5,.1),(2.88,.1),.3); k.fence((.1,.1),(.85,.1),.3); flag(k,.42,.18,1.2)
def stable(k):                                          # log barn with a hay loft, open stalls under shingles
    k.box(.2,1.95,0,1.7,2.87,.1,'stone'); logs_wall(k,.27,2.0,1.65,2.82,.1,1.0); roof(k,.27,2.0,1.65,2.82,1.0,.75,'x'); k.box(.17,2.24,.08,.22,2.6,.62,'timber'); k.box(.2,2.28,1.05,.24,2.54,1.32,'dark'); banner(k,'y',1.94,.72,.3,.85,.24)
    k.box(2.75,.3,0,2.85,2.82,.75,'plank'); k.box(1.75,2.72,0,2.85,2.82,.75,'plank')
    for y in (.3,.95,1.6,2.25,2.8): k.post(1.95,y,.62); 
    k.gable(1.95,.3,2.85,2.82,.72,.5,'y','shake',None,.15); k.box(1.9,.28,.6,2.0,2.85,.68,'timber')
    for y in (.95,1.6,2.25): k.box(2.0,y-.02,.1,2.75,y+.02,.5,'plank')
    horse(k,1.15,1.05); trough(k,.35,.45,.57,1.15); cyl(k,.6,1.55,0,.2,.25,.17,'straw',10); cyl(k,.6,1.55,.201,.36,.17,.02,'straw',10)
    k.fence((.1,.1),(.1,1.8),.34); k.fence((.1,.1),(1.0,.1),.34); k.fence((1.5,.1),(2.85,.1),.34); flag(k,1.68,.2,1.3)
def siege_workshop(k):                                  # high carpenters' hall, open to the yard
    for x in (.3,1.15,2.0,2.8):
        for y in (1.75,2.8): k.post(x,y,1.05,'log',.07)
    for y in (1.75,2.8): disc_log(k,(.18,y,1.05),(2.92,y,1.05),.065,'log')
    k.box(2.72,1.8,0,2.8,2.8,1.0,'plank'); roof(k,.3,1.75,2.8,2.8,1.1,.85,'x',wall=None); beam(k,(.3,1.75,1.08),(.3,2.8,1.08),.05); k.post(.3,2.27,1.9,z=1.08)
    logs(k,.5,1.3,2.25,3,.15); k.box(1.6,2.1,.32,2.5,2.42,.38,'plank')
    for x in (1.68,2.42):
        for y in (2.14,2.38): k.post(x,y,.32,'wood',.03)
    catapult(k); beams(k,2.35,.25); heap(k,2.55,1.15,.22,.2,'rock',6); wheel(k,(.1,1.95,.24),'x',.23,w=.028); banner(k,'x',.22,2.5,.4,.95,.26); flag(k,2.92,1.5,1.25)
def blacksmith(k):                                      # stone forge with a smoke hood, log house, open porch
    k.box(1.2,1.35,0,2.88,2.88,.14,'stone'); logs_wall(k,1.25,1.4,2.82,2.82,.14,.85); roof(k,1.25,1.4,2.82,2.82,.85,.85,'x')
    k.box(.6,1.9,0,1.1,2.75,.85,'stone'); k.box(.66,2.0,.85,1.1,2.65,1.2,'stone'); k.box(.74,2.12,1.2,1.1,2.52,2.25,'stone'); k.box(.69,2.07,2.25,1.15,2.57,2.35,'stone')
    k.box(.57,2.1,.3,.61,2.5,.6,'dark'); k.box(.55,2.15,.3,.58,2.45,.4,'fire'); k.box(.38,2.0,0,.6,2.6,.28,'stone')
    shed(k,1.25,.45,2.8,1.2,.62,.86,'y','plank',.055,n=3); anvil(k,1.75,.75); barrel(k,2.45,.75,.24); door(k,'y',1.33,2.4,.3,.54,.1)
    heap(k,.4,1.4,.28,.2,'coal',9); wheel(k,(.62,.5,.24),'x',.22,w=.026)
    for i in range(3): k.box(.2,.75+i*.1,0,.75,.81+i*.1,.06,'iron')
    k.fence((.1,.1),(.9,.1),.3); k.fence((.1,.1),(.1,.7),.3); banner(k,'x',.74,2.32,1.4,2.05,.24); flag(k,2.92,.3,1.25)
def market(k):                                          # open log hall with a raised middle roof
    for x in (1.35,2.05,2.75):
        for y in (1.45,2.78): k.post(x,y,.8,'log',.07)
    for x in (1.35,2.75): k.post(x,2.1,.8,'log',.07)
    k.box(1.25,1.37,.76,2.85,2.86,.86,'timber'); hip(k,1.25,1.37,2.85,2.86,.95,.55,'x','shake',.14); k.box(1.65,1.8,1.15,2.45,2.42,1.65,'log'); roof(k,1.65,1.8,2.45,2.42,1.65,.5,'x',o=.12,cross=.16)
    k.box(1.6,1.75,0,2.4,2.1,.28,'plank'); barrel(k,2.5,2.4); k.box(1.6,2.45,0,1.9,2.7,.25,'plank')
    stall(k,.18,.95,.75,.85,'x','cloth',('red','veg')); stall(k,.18,2.02,.75,.82,'x','linen',('hide','straw'))
    stall(k,1.05,.18,.85,.75,'y','hide',('veg','red')); stall(k,2.05,.18,.8,.75,'y','cloth',('straw','red'))
    cart(k,.42,.32,'veg'); barrel(k,1.12,1.2); barrel(k,2.55,1.15); barrel(k,2.75,1.3,.24)
def monastery(k):                                       # wooden church of stepped log cubes, bell tower, log wall round a court
    k.box(1.3,1.4,0,2.88,2.88,.14,'stone'); logs_wall(k,1.35,1.45,2.82,2.82,.14,1.05); hip(k,1.35,1.45,2.82,2.82,1.12,.5,'x','shake',.16)
    logs_wall(k,1.65,1.75,2.52,2.52,1.2,1.9); lathe(k,2.085,2.135,[(1.88,.72),(1.94,.72),(2.1,.52),(2.75,.17),(2.95,.15)],'shake',8,.5)
    lathe(k,2.085,2.135,[(2.93,.15),(3.0,.21),(3.1,.22),(3.2,.15),(3.3,.05),(3.45,.01)],'shake',14)
    k.box(.8,1.8,0,1.35,2.5,.1,'stone'); logs_wall(k,.85,1.85,1.35,2.45,.1,.75); roof(k,.85,1.85,1.35,2.45,.75,.5,'x',o=.12,cross=.16); door(k,'x',.77,2.15,.28,.5,.08); window(k,'y',1.37,1.75,.5,.16,.26); window(k,'y',1.37,2.35,.5,.16,.26)
    # bell tower

    logs_wall(k,2.1,.35,2.75,1.0,0,1.15); k.box(2.0,.25,1.15,2.85,1.1,1.22,'timber')
    for a in (2.12,2.73):
        for b in (.37,.98): k.post(a,b,1.68,r=.045,z=1.22)
    cyl(k,2.425,.675,1.38,1.6,.15,.07,'iron'); lathe(k,2.425,.675,[(1.66,.58),(1.71,.58),(1.85,.42),(2.65,.02)],'shake',8,.5); lathe(k,2.425,.675,[(2.63,.03),(2.7,.05),(2.9,.01)],'carved',8); banner(k,'y',.25,2.425,.35,1.05,.28)
    # log fence with a roofed gate, beds
    for a,b in (((.1,.1),(.1,1.6)),((.1,.1),(.75,.1)),((1.35,.1),(1.95,.1))): d=(b[0]-a[0]>.1); [disc_log(k,(a[0],a[1],.07+i*.11),(b[0],b[1],.07+i*.11),.055,'log') for i in range(3)]
    for x in (.8,1.3): k.post(x,.1,.7,r=.05)
    k.gable(.8,-.05,1.3,.25,.7,.24,'x','shake',None,.08,.05)
    for x,y in ((.4,.5),(1.15,.5),(.4,1.0),(1.15,1.0)):
        k.box(x,y,0,x+.45,y+.3,.07,'wood')
        for i in range(3): cyl(k,x+.1+i*.125,y+.15,.071,.2,.06,.02,'veg',7)
    banner(k,'x',1.26,1.62,.35,.95,.2)
def pasture(k):
    paddock(k); logs_wall(k,1.9,2.0,2.75,2.75,0,.62); roof(k,1.9,2.0,2.75,2.75,.62,.55,'x','sod',.14,.1,cross=.18); door(k,'x',1.82,2.38,.42,.5); rick(k,.65,2.35); k.post(.65,2.35,.95,'wood',.015,.7); trough(k,.9,.9,1.45,1.12)
    for x,y in ((1.25,2.5),(1.25,2.2)): cyl(k,x,y,0,.2,.16,.15,'straw',10)
    flag(k,2.85,.16,.95)
def dock(k):
    Z=.36; deck(k,Z,'log'); logs_wall(k,1.75,1.95,2.75,2.78,Z,Z+.62); roof(k,1.75,1.95,2.75,2.78,Z+.62,.66,'x',o=.14); door(k,'x',1.67,2.36,.3,.5,Z); window(k,'y',1.87,2.05,Z+.25); banner(k,'y',1.86,2.5,Z+.12,Z+.58,.22)
    crane(k); nets(k,1.25,1.85,1.4); barrel(k,2.6,1.4,.27,.1,Z); barrel(k,2.38,1.5,.27,.1,Z); k.box(2.2,.55,Z,2.42,.8,Z+.22,'plank'); basket(k,1.95,.8,'white',.11,.13,Z); flag(k,2.8,1.2,1.45,z=Z)
    # fish hung to dry
    for x in (1.2,1.7): k.post(x,2.7,Z+.6,'wood',.025,Z)
    beam(k,(1.15,2.7,Z+.6),(1.72,2.7,Z+.6),.02,'wood')
    for i in range(4): beam(k,(1.27+i*.11,2.7,Z+.57),(1.27+i*.11,2.7,Z+.36),.02,'linen')
# --- homes
def hut0(k):                                            # earth house: only the turf roof and a plank front above the ground
    k.box(.3,.6,0,1.85,1.7,.14,'stone'); logs_wall(k,.4,.68,1.8,1.62,.05,.3); roof(k,.4,.68,1.8,1.62,.32,.8,'x','sod',.16,.13,cross=.22); door(k,'x',.32,1.15,.28,.46,.02); k.box(1.0,1.0,.98,1.25,1.3,1.22,'plank')
    logs(k,1.0,1.5,.2,3,.1); barrel(k,.3,.35,.24,.09); k.fence((.08,.1),(.8,.1),.28); k.fence((.08,.1),(.08,.8),.28); flag(k,1.85,.4,.85,.2,.32); basket(k,.2,1.75,'veg')
def hut1(k):                                            # small log cabin on corner stones, plank roof held by poles
    logs_wall(k,.6,.7,1.75,1.7,.12,.55); roof(k,.6,.7,1.75,1.7,.55,.6,'x','plank',.17,cross=.22); door(k,'x',.52,1.2,.28,.42,.1); window(k,'y',.62,1.3,.28,.16,.16)
    for x,y in ((.6,.7),(1.7,.7),(.6,1.68)): k.box(x-.1,y-.1,0,x+.1,y+.1,.13,'stone')
    for u in (.95,1.4): beam(k,(u,.5,.42),(u,1.2,1.27),.025,'wood')
    # hides on a frame, wood, fence
    for x in (1.1,1.65): k.post(x,.25,.62,'wood',.02)
    beam(k,(1.05,.25,.6),(1.7,.25,.6),.018,'wood'); k.box(1.17,.24,.2,1.36,.26,.58,'hide'); k.box(1.42,.24,.28,1.62,.26,.58,'cloth'); logs(k,.2,.5,1.0,3,.1,'y'); k.fence((.08,.1),(.9,.1),.28); k.fence((.08,.1),(.08,.8),.28); cyl(k,.5,.45,0,.16,.1,.09,'wood',10)
def house1(k):                                          # two storeys, gable to the shade, gallery upstairs
    k.box(.75,.45,0,1.8,1.85,.14,'stone'); logs_wall(k,.8,.5,1.75,1.8,.14,1.12); roof(k,.8,.5,1.75,1.8,1.12,.72,'y'); 
    k.box(.45,.55,.6,.8,1.75,.65,'plank')
    for y in (.6,1.15,1.7): k.post(.5,y,1.02,r=.032)
    k.box(.47,.55,.84,.53,1.75,.88,'carved'); lean(k,.35,.45,.8,1.85,1.0,1.16,'x','shake',.06); door(k,'x',.72,1.15,.22,.4,.65); door(k,'y',.42,1.1,.24,.42,.12); window(k,'y',.42,1.48,.35,.16,.2); window(k,'y',.42,1.27,.9,.16,.2); banner(k,'y',.41,1.02,.62,1.0,.18)
    k.box(1.2,1.4,1.4,1.42,1.62,2.05,'stone'); barrel(k,.62,.9,.24,.09); logs(k,1.3,1.8,.15,3,.1); k.fence((.08,.1),(.9,.1),.28); k.fence((.08,.1),(.08,1.85),.28)
# --- work
def mill(k):                                            # log windmill turning on a crib of crossed trunks
    for i in range(5):
        s=.52-.05*i; z=.07+i*.13
        for v in (-s,s): disc_log(k,(1.15-s-.1,1.0+v,z),(1.15+s+.1,1.0+v,z),.065,'log'); disc_log(k,(1.15+v,1.0-s-.1,z+.065),(1.15+v,1.0+s+.1,z+.065),.065,'log')
    logs_wall(k,.8,.68,1.55,1.32,.74,1.6); roof(k,.8,.68,1.55,1.32,1.6,.5,'x',o=.12,cross=.01); window(k,'y',.6,1.2,1.1,.16,.2); sails(k,.48,1.0,1.55,1.05,6,10); ladder(k,(1.92,.9,0),(1.6,.9,.8),(0,.2),7)
    for x,y in ((1.5,.22),(1.68,.3),(1.55,.42)): cyl(k,x,y,0,.2,.09,.05,'linen',8)
    k.fence((1.0,.08),(1.9,.08),.26)
def lumber_camp(k):
    for x in (.3,1.7):
        for y in (.65,1.7): k.post(x,y,.7,'log',.065)
    for y in (.65,1.7): disc_log(k,(.15,y,.72),(1.85,y,.72),.06,'log')
    roof(k,.3,.65,1.7,1.7,.74,.62,'x','sod',.18,.13,None); logs(k,.4,1.6,1.05,4,.16); sawing(k,.75,1.8,.2); beam(k,(1.2,.04,.33),(1.2,.38,.42),.012,'iron'); cyl(k,.15,1.0,0,.16,.1,.09,'wood',10); beam(k,(.15,1.0,.17),(.15,.8,.42),.014,'wood'); banner(k,'x',.26,1.62,.15,.62,.18)
def mining_camp(k):                                     # log-framed adit in a knoll, turf shed over the ore
    q=[(.95,1.05),(1.9,1.0),(1.92,1.92),(.9,1.9)]
    k.mesh([(*p,0) for p in q]+[(1.12,1.22,.65),(1.7,1.25,.9),(1.68,1.75,1.0),(1.1,1.72,.75)],[(3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)],'rock')
    for y in (1.28,1.72): disc_log(k,(.86,y,0),(.86,y,.6),.05,'log')
    disc_log(k,(.86,1.15,.62),(.86,1.85,.62),.06,'log'); k.box(.86,1.32,0,1.02,1.68,.6,'dark')
    for x in (1.0,1.8):
        for y in (.25,.8): k.post(x,y,.5,'log',.05)
    roof(k,1.0,.25,1.8,.8,.52,.36,'x','sod',.13,.1,None,.14); heap(k,1.4,.52,.24,.24,'ore',7,2); cart(k,.35,.95,'ore'); basket(k,.3,.5,'ore'); basket(k,.58,.62,'ore'); basket(k,.6,.32,'rock'); picks(k,.82,.3); heap(k,.4,1.75,.22,.22,'ore',8,5); flag(k,.15,.12,1.0)
def tower(k):
    k.box(.14,.14,0,.86,.86,.6,'stone'); logs_wall(k,.2,.2,.8,.8,.6,1.45); logs_wall(k,.1,.1,.9,.9,1.45,1.8); pyramid(k,.1,.1,.9,.9,1.8,.75,'shake',.14); lathe(k,.5,.5,[(2.52,.03),(2.6,.04),(2.76,.01)],'carved',8)
    for u in (.32,.68): k.box(u-.05,-.01,1.56,u+.05,.04,1.7,'dark'); k.box(-.01,u-.05,1.56,.04,u+.05,1.7,'dark')
    door(k,'x',.14,.5,.24,.42,.0); banner(k,'y',.11,.5,.75,1.3,.22); banner(k,'x',.11,.5,.85,1.3,.2)

STYLE="Country: Rus and Poland around 1200, a rich but rough land of forests. Heavy round logs, stacked, honey-brown to warm brown with dark cracks and moss chinking, crossing log ends at the corners. Steep roofs of small overlapping wooden shingles bleached to cool silver grey, clearly greyer and lighter than the warm brown logs, or of living green turf where the guide is green. Gable edges are carved boards of paler oak that cross over the ridge; small carved window frames. Field stone footings. Boxes on the ground are wooden crates. No half-timbering, no lime-wash, no clay tiles, no bright paint, no writing"
SHEETS=dict(
  north_town_center=[("north_town_center",town_center,4,"great log hall of a prince's town: long main hall and cross wing under steep silver-grey shingle roofs with carved crossed gable boards, a square log stair tower between them with an open bell stage, bronze bell and a tall eight-sided shingled tent roof with a carved finial, roofed outside stair of planks, carved balcony on brackets, small windows in carved frames, open plank store shed with barrels and baskets, handcart, stacked trunks, a wooden crate, rail fence")],
  north_castle=[("north_castle",castle,4,"princely fortress: walls of big grey field boulders with a roofed fighting walk of logs on top, four round boulder towers with overhanging plank crowns and conical shingle roofs, gate tower with a dark open passage and a raised grid of timber, great square boulder keep with an overhanging log storey and a steep hipped shingle roof; the gate passage is a real transparent hole")],
  north_town_center0=[("north_town_center0",town_center0,4,"early village meeting place: long low log hall under a thick living green turf roof held by trunks at the eaves, carved crossed gable boards, plank porch, open store shed under turf, rough lookout on four trunks with a shingled cap and a ladder, log-lined well with a long wooden sweep and a bucket, stacked trunks, row of pointed stakes")],
  north_army=[("north_barracks",barracks,3,"barracks: long log hall with a shingled gallery on posts and round shields hung on the wall, square blockhouse with an overhanging upper floor, narrow slits and a pyramid shingle roof, open plank shed over a rack of spears, straw training dummies in the open transparent yard, fence of pointed stakes with a small roofed gate"),
    ("north_archery_range",archery_range,3,"archery range: long low log hall with an open front gallery on posts under a shingle roof, open transparent yard with three round straw targets on wooden easels (plain straw with a pale ring and a dull red centre), bow stand, basket of arrows, rail fence"),
    ("north_stable",stable,3,"stable: tall log hay barn with a shingle roof, long row of open stalls with plank partitions under a shingle roof, one brown horse standing in the open transparent yard, water trough, heap of hay, rail fence"),
    ("north_siege_workshop",siege_workshop,3,"siege workshop: big open carpenters' hall with a shingle roof on heavy round posts, half-built wooden catapult on wheels in front of it, squared beams, trunks, a spare wheel, stone shot; the hall and the yard are open and transparent")],
  north_trade=[("north_barracks0",barracks0,3,"early barracks: low sunken log hall under a thick living green turf roof with carved crossed gable boards, two round shields by the door, open plank lean-to with spears, straw training dummies, fence of rough pointed stakes with a simple gate of three trunks from which a magenta cloth hangs; open transparent yard"),
    ("north_blacksmith",blacksmith,3,"blacksmith's forge: sooty log house with a shingle roof, heavy boulder chimney over an open hearth with a dull ember glow, open plank porch on posts with an iron anvil on a stump, quenching barrel, charcoal heap, iron bars, cart wheel"),
    ("north_market",market,3,"market: open log hall on round posts with a two-stage shingle roof and small carved gable, four stalls with plain worn awnings (two pure magenta cloth, one faded undyed linen, one brown hide, no stripes), baskets of apples, grain and furs, handcart with vegetables, barrels"),
    ("north_monastery",monastery,3,"small wooden monastery church of stacked log cubes that step inward to a tall eight-sided shingled roof with one small shingled cupola, small entrance hall with carved gable, free-standing log bell tower with an open bell stage and a tent roof, low log fence with a small roofed gate, four herb beds edged with boards standing free in the open transparent court")],
  north_land=[("north_pasture",pasture,3,"fenced cattle paddock: weathered wooden rail fence all round, small log barn with a living green turf roof in the far corner, round hayrick, water trough, two straw rolls, no animals; everything inside the fence is open and fully transparent"),
    ("north_dock",dock,3,"fishing dock: weathered plank decks on round timber piles that end cleanly at the bottom, log dock house with a shingle roof and carved crossed gable boards, wooden hoisting crane with a crate on its rope, fishing net drying on a rack, fish hung to dry, barrels; no water, everything between and under the piles is transparent")],
  north_homes=[("north_hut0",hut0,2,"poor earth house: thick living green turf roof coming almost down to the ground, front of split logs with a low door, plank smoke vent, firewood, barrel, rail fence"),
    ("north_hut1",hut1,2,"poor small log cabin on corner boulders, roof of rough grey planks held down by poles, a brown hide and a clean magenta cloth hanging on a drying frame, stacked trunks, chopping stump, rail fence"),
    ("north_house0",house0,2,"well-kept family log house: carved gable, steep shingle roof, small carved window frames, small roofed porch with plank steps, short field stone chimney, firewood, barrel, rail fence"),
    ("north_house1",house1,2,"tall two-storey log house of a merchant, carved gable to the front, shingle roof, roofed wooden gallery with a carved rail along the upper floor, carved window frames, field stone chimney, barrel, trunks, rail fence")],
  north_work=[("north_mill",mill,2,"small log windmill turning on a pyramid of crossed trunks, shingle roof, six slim lattice sails with cloth, three in worn linen and three in pure magenta, rear ladder, flour sacks, short fence"),
    ("north_lumber_camp",lumber_camp,2,"lumber camp: open timber store with a living green turf roof on round posts, no walls, big stack of round trunks with bark and pale sawn ends, trunk on sawhorses with a saw, chopping stump with an axe"),
    ("north_mining_camp",mining_camp,2,"mining camp: log-framed dark shaft mouth in a small grey rock knoll, small open shed with a turf roof over a heap of ore, handcart full of rusty ore, wicker baskets of ore and stone, two iron pickaxes, heap of ore lumps"),
    ("north_tower",tower,1,"slender watch tower: square boulder foot, log shaft, overhanging log fighting floor with narrow slits, pyramid shingle roof")],
)
# --- embassy ----------------------------------------------------------------------------------------------------------------
def embassy(k):                                         # tall guest hall on a stone foot, stairs to a tent-roofed porch, gallery
    k.box(.8,.7,0,1.88,1.86,.2,'stone'); logs_wall(k,.86,.76,1.82,1.8,.2,.78); k.box(.76,.66,.78,1.88,1.86,.84,'timber'); logs_wall(k,.86,.76,1.82,1.8,.84,1.3); roof(k,.86,.76,1.82,1.8,1.3,.8,'y')
    for u in (1.1,1.55): window(k,'y',.68,u,.42,.18,.22)
    for u in (1.02,1.34,1.66): window(k,'y',.68,u,.96,.17,.24)
    window(k,'x',.78,.98,.96,.17,.24); window(k,'x',.78,1.62,.96,.17,.24); window(k,'x',.78,1.62,.42,.17,.22); k.box(1.2,.7,1.55,1.48,.76,1.8,'carved')
    k.box(.42,1.0,0,.8,1.44,.24,'plank'); [k.post(x,y,.86,'carved',.04,.24) for x in (.46,.76) for y in (1.04,1.4)]; tent(k,.6,1.22,.36,.86,.62); door(k,'x',.76,1.22,.26,.46,.24)
    for i in range(3): k.box(.18+i*.08,1.05,0,.42,1.39,.08*(i+1),'plank')
    k.fence((.1,.1),(1.2,.1),.24); k.fence((.1,.1),(.1,.85),.24); envoy(k); chest(k,.32,.5); chest(k,.62,.28,0,.16,.24); k.box(.98,.42,.12,1.5,.54,.16,'plank'); k.box(1.02,.44,0,1.08,.52,.12,'wood'); k.box(1.4,.44,0,1.46,.52,.12,'wood')
SHEETS['north_embassy']=[("north_embassy",embassy,2,"tall noble guest hall: two storeys of heavy round logs on a stone foot, carved pale window frames on the upper floor, steep silver-grey shingle gable roof with crossed carved boards, wooden stairs up to an open carved porch with its own eight-sided pointed shingle roof, plank bench, low rail fence; on each side of the front a tall pole with one long narrow flat magenta banner, two closed gift chests in the forecourt; a dignified guest house for foreign envoys, no religious signs, no chimney, no workshop clutter")]
def gun_tower(k):                                       # boulder drum, guns in a log gallery under a low cap
    lathe(k,.5,.5,[(0,.49),(.3,.45),(.78,.42)],'stone',28); lathe(k,.5,.5,[(.78,.5),(.86,.5)],'timber',12,.5); lathe(k,.5,.5,[(.86,.48),(1.3,.48)],'plank',12,.5); lathe(k,.5,.5,[(1.24,.5),(1.31,.5)],'log',12,.5)
    tent(k,.5,.5,.44,1.33,.52,n=12)
    for a in ('x','y'):
        k.box(*((.0,.38,.94,.1,.62,1.2) if a=='x' else (.38,.0,.94,.62,.1,1.2)),'dark'); k.box(*((-.02,.35,.9,.06,.65,.94) if a=='x' else (.35,-.02,.9,.65,.06,.94)),'carved'); gun(k,a,.0,.5,1.06,.085,.17,.1); port(k,a,.075,.5,.42)
    k.mesh([(.05,.25,.34),(.25,.05,.34),(.25,.05,.78),(.05,.25,.78)],[(0,1,2,3)],'cloth')
def keep(k):                                            # the watch tower grown up: boulders twice as high, two fighting floors, two roofs
    k.box(.06,.06,0,.94,.94,.3,'stone'); k.box(.1,.1,.3,.9,.9,1.05,'stone'); logs_wall(k,.16,.16,.84,.84,1.05,1.6); logs_wall(k,.06,.06,.94,.94,1.6,1.95)
    k.mesh([(x,y,z) for z,a in ((1.93,-.08),(2.0,-.08),(2.24,.24)) for x,y in ((a,a),(1-a,a),(1-a,1-a),(a,1-a))],[(3,2,1,0)]+[(j+i,j+(i+1)%4,j+4+(i+1)%4,j+4+i) for j in (0,4) for i in range(4)]+[(8,9,10,11)],'shake')
    logs_wall(k,.24,.24,.76,.76,2.2,2.55); pyramid(k,.24,.24,.76,.76,2.55,.72,'shake',.16); lathe(k,.5,.5,[(3.24,.03),(3.32,.04),(3.46,.01)],'carved',8)
    for u in (.25,.5,.75): k.box(u-.045,-.05,1.71,u+.045,.0,1.85,'dark'); k.box(-.05,u-.045,1.71,.0,u+.045,1.85,'dark')
    k.box(.44,.14,2.32,.56,.2,2.46,'dark'); k.box(.14,.44,2.32,.2,.56,2.46,'dark'); k.box(.25,.08,.5,.3,.11,.74,'dark')
    door(k,'x',.06,.5,.24,.42); banner(k,'y',.08,.58,.72,1.5,.26); banner(k,'x',.08,.5,.78,1.5,.24)
SHEETS['north_towers']=[("north_bombard_tower",gun_tower,1,"squat round gun tower: very thick low drum of big grey field boulders, overhanging twelve-sided gallery of heavy planks and logs, low conical cap of silver-grey shingles, two short thick dark iron bombards looking out of square dark openings of the gallery, one to the lower left and one to the lower right, one round black gun port in a stone ring in the boulders under each, one clean magenta banner on the near side"),
    ("north_keep",keep,1,"strong tall tower keep: high foot of big grey field boulders with a small oak door, log shaft, overhanging log fighting floor with three dark slits on each side, skirt roof of silver-grey shingles, smaller upper log lookout with a steep pyramid shingle roof and carved wooden finial, two long clean magenta banners")]
# --- buildings of single peoples --------------------------------------------------------------------------------------------
def folwark(k):                                         # Polish manor farm: broken roof and porch, grain barn, sheaves, kitchen garden
    k.box(.5,1.12,0,1.9,1.86,.12,'stone'); logs_wall(k,.56,1.18,1.84,1.8,.12,.56)
    k.mesh([(x,y,z) for z,a in ((.5,-.16),(.57,-.16),(.9,.16)) for x,y in ((.56+a,1.18+a),(1.84-a,1.18+a),(1.84-a,1.8-a),(.56+a,1.8-a))],[(3,2,1,0)]+[(j+i,j+(i+1)%4,j+4+(i+1)%4,j+4+i) for j in (0,4) for i in range(4)]+[(8,9,10,11)],'shake')
    logs_wall(k,.76,1.38,1.64,1.6,.86,1.0); hip(k,.72,1.34,1.68,1.64,1.06,.46,'x','shake',.13); k.box(1.0,1.42,1.2,1.16,1.58,1.66,'stone')
    window(k,'x',.47,1.5,.28,.17,.18); window(k,'y',1.09,1.13,.28,.15,.17); door(k,'y',1.1,.82,.22,.36,.12)     # porch before the door
    k.box(.6,.84,0,1.04,1.12,.1,'plank'); [k.post(x,.88,.56,'carved',.032,.1) for x in (.64,1.0)]; k.gable(.62,.86,1.02,1.35,.56,.28,'y','shake','carved',.09,.05)
    # barn of planks under straw, its gate to the shaded side
    k.box(1.3,.4,0,1.9,1.16,.1,'stone'); k.box(1.33,.43,.1,1.87,1.14,.62,'plank'); k.gable(1.33,.43,1.87,1.3,.62,.58,'y','thatch','plank',.13,.1); k.box(1.45,.4,.06,1.75,.44,.5,'timber'); k.box(1.53,.4,.74,1.67,.44,.9,'dark')
    for x,y in ((1.12,.5),(1.16,.24),(1.42,.17)):        # shocks of sheaves
        cyl(k,x,y,0,.17,.1,.045,'straw',9); cyl(k,x,y,.171,.3,.045,.1,'straw',9)
    for a,b in (((.08,.08),(.78,.08)),((.08,.08),(.08,1.0)),((.78,.08),(.78,.62))): k.fence(a,b,.26)
    for i in range(3):
        y=.2+i*.24; k.box(.2,y,0,.68,y+.13,.05,'wood'); [cyl(k,.27+j*.115,y+.065,.051,.14,.05,.02,'veg',7) for j in range(4)]
    banner(k,'x',.47,1.24,.2,.54,.17); banner(k,'y',.41,1.83,.16,.56,.13); barrel(k,.3,1.35,.24,.09); basket(k,.28,1.6,'veg')
def ostrog(k):                                          # Rus timber fort: walls of upright trunks, gate tower, one great corner tower
    H=.74
    for a,b in (((.2,.2),(.2,1.0)),((.2,1.86),(.2,2.8)),((.2,.2),(2.8,.2)),((2.8,.2),(2.8,2.0)),((.2,2.8),(2.0,2.8))): stakes(k,a,b,H,.068)
    k.box(.27,.28,.3,.5,1.0,.36,'plank'); k.box(.5,.28,.3,2.3,.5,.36,'plank'); k.box(.27,1.86,.3,.5,2.72,.36,'plank')   # walk behind the walls
    for x in (.9,1.5,2.1): k.post(x,.46,.3,'wood',.03)
    # gate tower, a real passage
    for y in (.98,1.7): logs_wall(k,.1,y,.78,y+.2,0,.78)
    logs_wall(k,.02,.9,.86,1.98,.78,1.24); pyramid(k,.02,.9,.86,1.98,1.24,.66,'shake',.15); lathe(k,.44,1.44,[(1.87,.03),(1.95,.05),(2.12,.01)],'carved',8)
    for u in (1.17,1.71): k.box(-.1,u-.055,.96,-.05,u+.055,1.1,'dark')
    k.box(.3,.78,.96,.46,.84,1.1,'dark'); k.box(.6,1.22,.02,.66,1.66,.62,'timber')
    # great tower: square shaft, overhanging fighting floor, tall tent roof with a lookout
    k.box(1.72,1.72,0,2.9,2.9,.2,'stone'); logs_wall(k,1.8,1.8,2.82,2.82,.2,1.5); logs_wall(k,1.64,1.64,2.9,2.9,1.5,1.95); pyramid(k,1.64,1.64,2.9,2.9,1.95,1.05,'shake',.17)
    k.box(2.05,2.05,2.4,2.49,2.49,2.78,'log'); pyramid(k,2.05,2.05,2.49,2.49,2.78,.5,'shake',.11); lathe(k,2.27,2.27,[(3.24,.03),(3.3,.045),(3.46,.01)],'carved',8)
    for a in ('x','y'):
        for u in (1.9,2.27,2.64): k.box(*((1.52,u-.06,1.68,1.58,u+.06,1.83) if a=='x' else (u-.06,1.52,1.68,u+.06,1.58,1.83)),'dark')
        k.box(*((2.02,2.2,2.52,2.06,2.34,2.68) if a=='x' else (2.2,2.02,2.52,2.34,2.06,2.68)),'dark')
    for u in (1.95,2.27,2.6): beam(k,(1.8,u,1.24),(1.62,u,1.5),.035); beam(k,(u,1.8,1.24),(u,1.62,1.5),.035)
    door(k,'x',1.71,2.27,.28,.46,.2)
    # low tower on the right corner
    logs_wall(k,2.22,.1,2.9,.78,0,.98); logs_wall(k,2.14,.02,2.98,.86,.98,1.28); pyramid(k,2.14,.02,2.98,.86,1.28,.62,'shake',.14); lathe(k,2.56,.44,[(1.87,.03),(1.95,.05),(2.1,.01)],'carved',8)
    for u in (2.36,2.74): k.box(u-.05,-.1,1.07,u+.05,-.05,1.2,'dark')
    k.box(2.02,.38,1.07,2.07,.5,1.2,'dark')
    banner(k,'y',.01,2.56,.3,.92,.26); banner(k,'x',1.72,1.98,.62,1.24,.22); banner(k,'x',0,1.44,.8,1.22,.2); logs(k,.95,1.45,.8,3,.12); barrel(k,1.35,2.5); barrel(k,1.15,2.55)
SHEETS['north_folwark']=[("north_folwark",folwark,2,"prosperous manor farm of the Polish countryside: low wide manor house of heavy logs under a steep broken roof of silver-grey shingles in two stages with a short log band between them, field stone chimney, small carved-wood porch with two posts and a gable before the door, attached grain barn of weathered planks under a thick roof of old golden-grey rye straw thatch with a tall closed double door, shocks of golden wheat sheaves standing in the forecourt, kitchen garden in the near corner with three board-edged beds of green cabbages and leeks inside a wattle and rail fence, barrel, basket; no windmill, no sails; the garden and forecourt ground is open and transparent")]
SHEETS['north_ostrog']=[("north_ostrog",ostrog,3,"small timber stockade fort of the Rus: walls of tall thick upright trunks set side by side with sharpened tips, one great square corner tower of stacked logs on a low field stone foot with an overhanging fighting floor on brackets, narrow dark slits and a tall pyramid shingle roof carrying a small lookout with its own pointed roof, square log gate tower over a dark open passage, smaller log tower on the right corner, plank walk behind the palisade, no stone walls; the yard and the gate passage are open and transparent")]
# --- places of learning -----------------------------------------------------------------------------------------------------
def gallery(k,ax,p,a,b,d,z,h,n):                        # upper walk on posts before a wall at p that looks to low x or y, d deep
    B=lambda u0,u1,o0,o1,z0,z1,c:k.box(*((p-o1,u0,z0,p-o0,u1,z1) if ax=='x' else (u0,p-o1,z0,u1,p-o0,z1)),c)
    B(a,b,0,d,z-.06,z,'plank'); B(a,b,d-.03,d+.01,z+.13,z+.18,'carved'); B(a,b,d-.05,d+.02,z+h-.08,z+h,'carved')
    for i in range(n+1): u=a+.04+(b-a-.08)*i/n; B(u-.04,u+.04,d-.06,d+.02,0,z+h,'carved')
    for i in range(n*4): u=a+(b-a)*(i+.5)/n/4; B(u-.015,u+.015,d-.02,d,z,z+.13,'carved')
def university(k):                                      # school of logs: two-storey ranges with carved galleries, open star platform on an eight-sided tower
    k.box(1.0,2.0,0,2.88,2.88,.12,'stone'); logs_wall(k,1.05,2.1,2.82,2.82,.12,1.2); roof(k,1.05,1.95,2.82,2.82,1.24,.8,'x',cross=.22); gallery(k,'y',2.05,1.1,2.1,.3,.66,.5,3); lean(k,1.0,1.66,2.15,2.1,1.18,1.36,'y','shake',.06)
    k.box(2.05,.25,0,2.88,2.1,.12,'stone'); logs_wall(k,2.15,.3,2.82,2.1,.12,1.2); roof(k,2.1,.3,2.82,2.3,1.24,.72,'y',cross=.22); gallery(k,'x',2.1,.3,1.75,.3,.66,.5,4); lean(k,1.7,.22,2.14,1.85,1.18,1.36,'x','shake',.06)
    for u in (.6,1.0,1.4): window(k,'x',2.07,u,.84,.14,.2)
    door(k,'x',2.08,1.0,.28,.46,.1); door(k,'y',2.03,1.45,.28,.46,.1)
    for u in (2.33,2.64): window(k,'y',.22,u,.3,.17,.24); window(k,'y',.22,u,.8,.17,.24)
    window(k,'y',.27,2.46,1.42,.16,.2)
    # tower with the star platform
    x,y=.66,2.3; lathe(k,x,y,[(0,.52),(.35,.48)],'stone',8,.5)
    for i in range(12): z=.35+i*.11; lathe(k,x,y,[(z,.42),(z+.02,.45),(z+.09,.45),(z+.11,.42)],'log',8,.5)
    lathe(k,x,y,[(1.6,.45),(1.72,.62),(1.78,.62)],'plank',8,.5)
    for i in range(8):
        t=math.pi/4*(i+.5); u=math.pi/4*(i+1.5); A=(x+.56*math.cos(t),y+.56*math.sin(t)); D=(x+.56*math.cos(u),y+.56*math.sin(u)); k.post(*A,2.06,'carved',.035,1.78); beam(k,(*A,2.04),(*D,2.04),.025,'carved'); beam(k,(*A,1.9),(*D,1.9),.015,'carved')
    armillary(k,x,y,1.78,.33,'timber',.28); window(k,'y',1.91,.66,.95,.14,.22); door(k,'x',.24,2.3,.24,.42,.02)
    # court
    for p in ((.6,1.2),(1.05,1.25),(.75,.7)): lectern(k,*p,c='carved')
    for p in ((1.3,.5),): k.box(p[0],p[1],.15,p[0]+.12,p[1]+.55,.19,'plank'); [k.box(p[0]+.02,p[1]+e,0,p[0]+.1,p[1]+e+.05,.15,'wood') for e in (.04,.46)]
    k.fence((.1,.1),(.1,1.7),.28); k.fence((.1,.1),(.75,.1),.28); k.fence((1.35,.1),(2.1,.1),.28)
    for u in (.8,1.3): k.post(u,.1,.66,'carved',.045)
    k.gable(.8,-.02,1.3,.22,.66,.24,'x','shake',None,.1,.05); flag(k,1.5,.3,1.35); banner(k,'x',.25,2.3,.72,1.45,.24)
SHEETS['north_university']=[("north_university",university,3,"town school and library of carved logs, a place of learning and not a church: two long two-storey log ranges at a right angle under steep silver-grey shingle roofs, carved pale oak galleries on posts along the upper floors, carved window frames, at the left end a stout eight-sided log tower on a boulder foot with an open railed platform on top that carries a large armillary sphere of bronze rings; wooden reading desks with open books and a bench in the court, rail fence with a small roofed gate; no cupola, no bell, no crosses; the court is open and transparent")]
# --- wonder -------------------------------------------------------------------------------------------------------------
def cupola(k,x,y,z,r):                                  # slim neck and a pointed shingled bulb
    lathe(k,x,y,[(z-.05,r*.62),(z+r*.9,r*.55),(z+r*.92,r*.8),(z+r*1.0,r*.8)],'carved',12); z+=r; lathe(k,x,y,[(z,r*.6),(z+r*.35,r*1.0),(z+r*.75,r*1.06),(z+r*1.2,r*.8),(z+r*1.7,r*.34),(z+r*2.2,r*.1),(z+r*2.5,.01)],'shake',16); lathe(k,x,y,[(z+r*2.35,.012),(z+r*2.45,.035),(z+r*2.75,.005)],'carved',8)
def octagon(k,x,y,z0,z1,r):                             # eight-sided log tower
    n=max(2,round((z1-z0)/.13)); d=(z1-z0)/n
    for i in range(n): z=z0+d*i; lathe(k,x,y,[(z,r*.95),(z+d*.2,r),(z+d*.8,r),(z+d,r*.95)],'log',8,.5)
def wonder(k):                                          # many-towered hall of logs: thirteen roofs climbing to one great tent
    frame_=lambda x,y,r,z,a=.14:[k.box(*((x-r-.06,y-a/2,z,x-r+.05,y+a/2,z+a*1.5) if f else (x-a/2,y-r-.06,z,x+a/2,y-r+.05,z+a*1.5)),'dark') for f in (0,1)]
    k.box(.2,.2,0,4.8,4.8,.3,'stone'); k.box(.3,.3,.3,4.7,4.7,.34,'plank')
    # covered gallery all round on carved posts
    logs_wall(k,1.0,1.0,4.2,4.2,.34,1.0)
    for i in range(9):
        u=.5+i*.5; [k.post(a,b,.86,'carved',.045,.34) for a,b in ((u,.5),(.5,u))]
    for z in (.52,.8): k.box(.47,.47,z,4.53,.53,z+.05,'carved'); k.box(.47,.53,z,.53,4.53,z+.05,'carved')
    k.mesh([(x,y,z) for z,a in ((.84,.36),(.9,.36),(1.22,1.1)) for x,y in ((a,a),(5-a,a),(5-a,5-a),(a,5-a))],[(3,2,1,0)]+[(j+i,j+(i+1)%4,j+4+(i+1)%4,j+4+i) for j in (0,4) for i in range(4)]+[(8,9,10,11)],'shake')
    # arms with crossed gables, each under a cupola
    for x0,y0,x1,y1,ax in ((.95,1.95,2.0,3.05,'x'),(3.0,1.95,4.05,3.05,'x'),(1.95,.95,3.05,2.0,'y'),(1.95,3.0,3.05,4.05,'y')):
        logs_wall(k,x0,y0,x1,y1,1.0,1.85); roof(k,x0,y0,x1,y1,1.85,.62,ax,o=.14,cross=.22); cupola(k,(x0+x1)/2-(.12 if ax=='x' else 0),(y0+y1)/2-(.12 if ax=='y' else 0),2.44,.17)
    for a in ('x','y'): window(k,a,.9,2.5,1.25,.24,.3); window(k,a,.9,2.2,1.25,.14,.24); window(k,a,.9,2.8,1.25,.14,.24)
    # four corner towers under tents
    for x,y in ((1.25,3.75),(3.75,3.75),(3.75,1.25),(1.25,1.25)):
        h=1.95 if (x,y)!=(1.25,1.25) else 1.6; octagon(k,x,y,1.0,h,.44); frame_(x,y,.41,h-.42); tent(k,x,y,.42,h,.78); cupola(k,x,y,h+.68,.13)
    # the great middle tower
    logs_wall(k,1.75,1.75,3.25,3.25,1.2,2.35); k.mesh([(x,y,z) for z,a in ((2.3,1.62),(2.36,1.62),(2.56,1.95)) for x,y in ((a,a),(5-a,a),(5-a,5-a),(a,5-a))],[(3,2,1,0)]+[(j+i,j+(i+1)%4,j+4+(i+1)%4,j+4+i) for j in (0,4) for i in range(4)]+[(8,9,10,11)],'shake')
    octagon(k,2.5,2.5,2.45,3.1,.66); frame_(2.5,2.5,.61,2.72,.18); tent(k,2.5,2.5,.64,3.1,1.25); cupola(k,2.5,2.5,4.2,.19)
    # roofed stairs on both fronts
    for a in ('x','y'):
        B=lambda u0,u1,o0,o1,z0,z1,c:k.box(*((o0,u0,z0,o1,u1,z1) if a=='x' else (u0,o0,z0,u1,o1,z1)),c)
        for i in range(4): B(2.1,2.9,.02+.08*i,.5,0,.335*(i+1)/4,'plank')
        for u in (2.1,2.9):
            for o in (.1,.62): k.post(*((o,u) if a=='x' else (u,o)),1.12,'carved',.055,.0)
        if a=='x': roof(k,.1,2.1,1.1,2.9,1.12,.5,'x',o=.12,wall=None,cross=.2)
        else: roof(k,2.1,.1,2.9,1.1,1.12,.5,'y',o=.12,wall=None,cross=.2)
        door(k,a,.93,2.5,.34,.52,.36)
    for f in ('x','y'): [banner(k,f,.88,u,1.12,1.75,.2) for u in (2.02,2.98)]; banner(k,f,.8,1.25,1.0+.02,1.42,.2); banner(k,f,.8,3.75,1.05,1.72,.26)
SHEETS['north_wonder']=[("north_wonder",wonder,5,"the greatest building of the realm, a colossal many-towered hall of honey-brown logs: broad field stone terrace, covered gallery on carved pale posts all round, and behind its posts everywhere a solid wall of dark brown logs in deep shadow (the openings are filled with dark logs, never see-through, never background), four arms with steep crossed carved gables, four eight-sided corner towers under tall pointed shingle tents, in the middle a huge stepped tower under one very tall eight-sided tent roof, and on every roof a slim pointed bulb cupola covered with tiny silver-grey shingles, roofed stairs on both fronts; rich carved window frames and gable boards, all roofs of silver-grey wooden shingles; no crosses, no painted domes, no gold, no clay tiles")]
