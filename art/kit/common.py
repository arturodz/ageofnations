"""What every people builds alike. Sheet: camp."""
from kit import *
from ships import tube, blob, barrel
COL.update(linen=(.62,.55,.42),patch=(.40,.33,.24),iron=(.12,.12,.13),sack=(.50,.40,.26),ash=(.08,.07,.07))
STYLE="NOT a building of stone or timber: a poor makeshift refugee camp of tents and blankets, an exception to every sentence about walls, roofs and moss above. Undyed worn linen and patched grey-brown wool cloth with soft sags between the poles, rope stays, rough branches as poles. No wall, no fence, no masonry."
def ridge(k,x0,y0,x1,y1,h,ax,c,back='patch'):         # ridge tent, its near gable open
    k.gable(x0,y0,x1,y1,.02,h,ax,c,None,.03,.025); m=(y0+y1)/2 if ax=='x' else (x0+x1)/2
    if ax=='x':
        k.mesh([(x1,y0,0),(x1,y1,0),(x1,m,h)],[(0,1,2)],back); k.mesh([(x0+.06,y0+.04,0),(x0+.06,y1-.04,0),(x0+.06,m,h-.05)],[(0,2,1)],'dark'); e=[(x0-.05,m),(x1+.05,m)]
        k.mesh([(x0-.02,y0-.02,.02),(x0-.02,m-.10,.02),(x0-.02,m,h)],[(0,2,1)],c); tube(k,[(e[0][0],m,0),(e[0][0],m,h+.12)],.018,'wood',6)
        for y in (y0-.16,y1+.12): tube(k,[(x0,m,h),(x0-.12,y,0)],.006,'linen',4)
    else:
        k.mesh([(x0,y1,0),(x1,y1,0),(m,y1,h)],[(0,2,1)],back); k.mesh([(x0+.04,y0+.06,0),(x1-.04,y0+.06,0),(m,y0+.06,h-.05)],[(0,1,2)],'dark')
        k.mesh([(x0-.02,y0-.02,.02),(m-.10,y0-.02,.02),(m,y0-.02,h)],[(0,1,2)],c); tube(k,[(m,y0-.05,0),(m,y0-.05,h+.12)],.018,'wood',6)
        for x in (x0-.12,x1+.12): tube(k,[(m,y0,h),(x,y0-.12,0)],.006,'linen',4)
def camp(k):
    ridge(k,.95,1.10,1.88,1.86,.78,'x','linen'); ridge(k,.14,1.12,.74,1.80,.58,'y','patch','linen'); ridge(k,1.22,.36,1.80,.94,.50,'x','patch','linen')
    # a blanket on four poles for the shade, bedding under it
    for x,y,h in ((.12,.50,.52),(.12,1.0,.62),(.66,.50,.52),(.66,1.0,.62)): tube(k,[(x,y,0),(x,y,h)],.016,'wood',6)
    k.slab([(.08,.46,.52),(.70,.46,.52),(.70,1.04,.62),(.08,1.04,.62)],.02,'cloth'); k.mesh([(.08,.46,.51),(.70,.46,.51),(.70,.45,.40),(.08,.45,.40)],[(0,3,2,1)],'cloth')
    for i in range(2): tube(k,[(.20+.25*i,.62,.05),(.20+.25*i,.92,.05)],.06,('sack','patch')[i],10)
    # fire and cauldron
    for i in range(3): a=2.1*i; tube(k,[(.95+.17*math.cos(a),.36+.17*math.sin(a),0),(.95,.36,.42)],.012,'wood',5)
    tube(k,[(.95,.36,.40),(.95,.36,.26)],.006,'iron',4); blob(k,.95,.36,.20,.085,.085,.075,'iron',1,0); blob(k,.95,.36,.02,.12,.12,.04,'ash',2,.3)
    for i in range(7): a=.9*i; blob(k,.95+.17*math.cos(a),.36+.17*math.sin(a),.02,.04,.04,.035,'stone',i,.2)
    k.box(.92,.86,0,1.08,1.02,.15,'plank'); k.box(.96,.88,.15,1.07,1.0,.26,'wood'); barrel(k,(.84,1.0,.0),(.84,1.0,.22),.075)
    for i,(x,y) in enumerate(((1.02,.70),(1.12,.78),(.36,.24),(.50,.22))): blob(k,x,y,.08,.08,.07,.09,'sack',i,.12)
    tube(k,[(1.86,.18,0),(1.86,.18,1.0)],.016,'wood',6); k.box(1.60,.172,.66,1.86,.188,.96,'cloth')
SHEETS=dict(camp=[("camp",camp,2,"refugee camp: a large ridge tent of worn linen, two smaller patched tents of grey-brown wool cloth with dark open fronts, a clean magenta blanket stretched over four rough poles as a sun shade with bedrolls below, a small iron cauldron hanging from three sticks over a dead fire ringed with stones, a barrel, two crates, sacks, a pole with a small magenta flag; the ground between them is fully transparent")])
