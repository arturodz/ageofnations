"""Every unit: what it wears, how it moves, and the commands that turn it into sheets.

  Blender -b -P units.py -- cards [NAME...]   turnarounds for painting, art/raw/units/paint/NAME.card.png
  Blender -b -P units.py -- [NAME...]         the sheets, art/raw/units/NAME.png and NAME.txt

Between the two, `spritegen paint` has Codex paint the cards; without a painting a unit keeps its plain colours."""
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from people import *
from beasts import *
import engines, stage

T, DARKT = TEAM, (.10, .09, .10)
SHOWN = 46.8                        # a person's pixels per metre once drawn, at 128 pixels to a tile across
BRONZE, SACK = (.62, .40, .14), (.40, .32, .21)

# --- Wardrobes -----------------------------------------------------------------------------------------------------

MAN = dict(top=T, sleeve=LINEN, cuff=.55, skirt=(.58, T, "cloth", .165), belt=DARK, legs=(.20, .13, .07), hat=[cap((.22, .13, .06))], beard=1, bulk=1.04)
WOMAN = dict(fem=True, top=T, sleeve=LINEN, cuff=.70, skirt=(.13, T, "cloth", .165), flare=.42, belt=DARK, pouch=False, apron=(.60, .54, .42), hat=[scarf((.62, .55, .42))], hair=(.20, .09, .035), skin=(.56, .34, .22))
WEAR = {
    "villager_m": MAN, "villager_f": WOMAN,
    "captive_m": dict(top=SACK, sleeve=SACK, cuff=.42, skirt=(.62, SACK, "wool", .165), extra=[sash], legs=(.24, .18, .11), beard=1.7, bulk=.93, barefoot=True),
    "captive_f": dict(fem=True, top=SACK, sleeve=SACK, cuff=.45, skirt=(.22, SACK, "wool", .16), flare=.36, extra=[sash], hair=(.10, .055, .03), hat=[braid((.10, .055, .03))], barefoot=True, skin=(.52, .31, .20)),
    "militia": dict(top=T, sleeve=IRON, sleevemat="mail", cuff=.86, skirt=(.56, T, "cloth", .175), belt=DARK, legs=WOOLB, hat=[coif(), nasal], bulk=1.10, pad=.008, tool=sword, off=round_shield(halves(T, (.45, .38, .27)))),
    "spearman": dict(top=T, topmat="cloth", sleeve=T, skirt=(.60, T, "cloth", .175), belt=DARK, legs=(.17, .14, .11), hat=[coif((.45, .38, .27), "cloth"), kettle], bulk=1.05, pad=.016, tool=spear()),
    "archer": dict(top=T, sleeve=(.24, .19, .11), skirt=(.62, T, "cloth", .165), belt=DARK, legs=(.16, .13, .08), hat=[hood((.17, .19, .09))], beard=.8, bracer=BROWN, extra=[quiver], off=bow()),
    "skirmisher": dict(top=(.25, .14, .07), topmat="leather", sleeve=T, cuff=.6, skirt=(.62, T, "cloth", .165), belt=DARK, legs=LINEN, hat=[cap((.14, .08, .04))], tool=spear(1.6, .7, True), off=round_shield((.33, .20, .10), .22)),
    "longbowman": dict(top=T, sleeve=IRON, sleevemat="mail", skirt=(.52, T, "cloth", .175), belt=DARK, legs=(.13, .10, .08), hat=[coif(), kettle], beard=.8, bulk=1.06, pad=.01, extra=[quiver], off=bow(.95)),
    "axe_thrower": dict(top=T, cuff=.18, skirt=(.62, T, "cloth", .165), belt=DARK, legs=(.40, .33, .22), hair=(.46, .27, .09), beard=.9, bulk=1.12, arm=1.12, tool=thrown(lambda m, a, W, J: axe(m, a, W, J, .85))),
    "berserk": dict(top=(.20, .12, .07), topmat="leather", cuff=.10, skirt=(.60, T, "wool", .185), belt=DARK, legs=(.23, .18, .12), hair=(.42, .20, .07), beard=1.8, bulk=1.18, arm=1.18, extra=[cape((.12, .075, .04), .72, "hair", .24)], hat=[fur_cap()], tool=lambda m, a, W, J: axe(m, a, W, J, 1.45)),
    "samurai": dict(top=T, topmat="scale", sleeve=DARKT, skirt=(.60, T, "scale", .19), flare=.40, fold=.012, belt=DARK, pouch=False, legs=(.12, .11, .13), hat=[kabuto], pad=.018, extra=[plates], tool=lambda m, a, W, J: sword(m, a, W, J, .82, .026, .05)),
    "repeater": dict(top=(.22, .13, .08), topmat="scale", sleeve=T, skirt=(.34, T, "cloth", .17), flare=.36, belt=DARK, pouch=False, legs=WOOLB, hat=[cone_helm(IRON, "steel", T, (DARK, "leather"), .16)], pad=.014, extra=[quiver], tool=crossbow),
    "monk": dict(top=(.20, .12, .065), sleeve=(.20, .12, .065), cuff=.92, skirt=(.09, (.20, .12, .065), "wool", .17), flare=.36, belt=LINEN, pouch=False, hairy=False, hat=[tonsure], extra=[stole], boots=DARK, tool=staff, pad=.008),
    "scout": dict(top=(.27, .15, .08), topmat="leather", sleeve=LINEN, skirt=(.62, T, "cloth", .175), belt=DARK, legs=WOOLB, hat=[cap((.20, .12, .06))], extra=[cape(T, .70)], tool=sword),
    "knight": dict(top=T, sleeve=STEEL, sleevemat="steel", greaves="steel", legs=STEEL, boots=STEEL, glove=IRON, skirt=(.62, T, "cloth", .185), belt=DARK, pouch=False, hairy=False, hat=[great_helm], bulk=1.12, pad=.014, extra=[pauldrons(STEEL, "steel")], tool=lambda m, a, W, J: sword(m, a, W, J, .88, .034), off=round_shield(halves(T, (.55, .48, .36), 2), .27)),
    "camel": dict(top=T, sleeve=LINEN, skirt=(.40, T, "cloth", .18), belt=DARK, legs=LINEN, hat=[turban((.62, .56, .45))], beard=1, skin=(.38, .21, .12), tool=scimitar, off=round_shield((.42, .25, .10), .24, BRONZE)),
    "horse_archer": dict(top=(.30, .17, .09), topmat="scale", sleeve=T, skirt=(.55, T, "cloth", .18), belt=DARK, legs=WOOLB, hat=[cone_helm(IRON, "steel", None, (DARK, "leather"))], beard=.8, pad=.012, extra=[quiver], off=bow(.55)),
    "cataphract": dict(top=BRONZE, topmat="scale", sleeve=BRONZE, sleevemat="scale", greaves="scale", legs=BRONZE, boots=BRONZE, glove=IRON, skirt=(.50, BRONZE, "scale", .19), fold=.01, belt=DARK, pouch=False, hat=[coif(BRONZE, "scale"), cone_helm(BRONZE, "gold", T)], bulk=1.10, pad=.014, extra=[cape(T, .80)], tool=mace, off=round_shield(T, .26, BRONZE)),
    "mangudai": dict(top=T, sleeve=T, skirt=(.42, T, "cloth", .185), belt=DARK, legs=WOOLB, hat=[fur_cap((.20, .13, .07)), cone_helm(STEEL, "steel", None, None, .24)], skin=(.46, .27, .15), beard=.7, pad=.016, extra=[quiver, lambda m, J: m.tube([J["chest"] + J["C"] @ V(.14 * np.cos(a), .16 * np.sin(a), .195) for a in np.linspace(0, 6.3, 13)], .036, (.20, .13, .07), "hair", n=8, cap=False)], off=bow(.55)),
    "mameluke": dict(top=T, sleeve=BRONZE, sleevemat="mail", skirt=(.42, T, "cloth", .185), belt=DARK, legs=LINEN, hat=[coif(IRON), cone_helm(BRONZE, "gold", None, None, .24)], beard=1, skin=(.40, .23, .13), pad=.012, extra=[cape((.60, .54, .43), .70)], tool=thrown(scimitar)),
}

def like(b, **k): return {**b, **k}
MOUNT = {
    "scout": (like(HORSE, coat=(.22, .10, .045), points=(.06, .035, .02)), [blanket(-.30, .26, .88, (.35, .24, .13)), saddle, reins]),
    "knight": (like(HORSE, coat=(.10, .06, .04), thick=1.08), [blanket(-.80, .62, .52, T, "cloth", .035), crinet(STEEL, "steel"), saddle, reins]),
    "camel": (CAMEL, [blanket(-.42, .34, 1.20, T), reins]),
    "horse_archer": (like(HORSE, coat=(.30, .13, .05), points=(.12, .05, .025)), [blanket(-.32, .28, .84, T), saddle, reins]),
    "cataphract": (like(HORSE, coat=(.12, .07, .045), thick=1.05), [blanket(-.80, .62, .58, BRONZE, "scale", .010, .035), crinet(BRONZE, "scale"), saddle, reins]),
    "mangudai": (like(HORSE, coat=(.055, .04, .035), points=(.02, .018, .016)), [blanket(-.32, .28, .86, (.32, .20, .11), "wool"), saddle, reins]),
    "mameluke": (like(CAMEL, coat=(.66, .60, .50), points=(.52, .44, .34)), [blanket(-.55, .46, 1.02, T, "cloth", .035), reins]),
}
WILD = {
    "sheep": (SHEEP, [lambda m, J: m.tube([J["fwd"]((.40, .86)) + J["HR"] @ V(.02 * np.sin(a) , .115 * np.cos(a), .125 * np.sin(a)) for a in np.linspace(0, 6.3, 13)], .017, T, "cloth", n=7, cap=False)]),
    "cow": (COW, [lambda m, J: m.tube([J["fwd"]((.74, 1.19)) + J["HR"] @ V(.03 * np.sin(a), .145 * np.cos(a), .215 * np.sin(a)) for a in np.linspace(0, 6.3, 13)], .022, T, "cloth", n=7, cap=False)]),
}

# --- Movements -----------------------------------------------------------------------------------------------------

FREE = pose(hR=V(.09, -.27, -.43), hL=V(.09, .27, -.43))
REF = pose(hR=V(.02, -.50, -.30), hL=V(.02, .50, -.30), fR=V(0, -.17, 0), fL=V(0, .17, 0), lean=2., pel=V(0, 0, .945))
P = lambda base, **k: pose(base, **k)
class Cycle(list): f = again = None     # for art/kit/smooth_units.py: `f` gives the moments between, `again` a better version of the whole movement (0 to 1)
def cycle(n, f): c = Cycle(f(i / n) for i in range(n)); c.f = f; return c

def idle(b):
    """Standing, the weight going over to one leg with a look around, and a glance the other way. Shown 0 1 2 1 0 3 0."""
    def f(s): return P(b, pel=b["pel"] + V(0, .032 * s, -.004 - .008 * abs(s)), proll=b["proll"] + 3.0 * s, bend=b["bend"] - 3.5 * s, look=b["look"] + 26 * s, twist=b["twist"] + 6 * s, lean=b["lean"] - 1.5 * abs(s),
                       hR=b["hR"] + V(.02 * s, 0, .012 * s), hL=b["hL"] + V(-.02 * s, 0, -.012 * s), sway=.6 * s)
    return [f(s) for s in (0, .5, 1, -.8)]

# Moments of the eight work frames: the blow lands on the first, the tool rests longest at the top. `WORK` in view.rs shows
# each for as long as it lasts here.
WORK = [0, .13, .27, .41, .56, .76, .86, .94]
STRIKE = [i / 7 for i in range(7)]          # the blow lands on frame 3
def loop(*keys): ks = list(keys) + [(1.0, keys[0][1])]; ks = [(ks[-2][0] - 1, ks[-2][1])] + ks + [(1 + ks[1][0], ks[1][1])]; return lambda t: play(ks, t)

def work(kind, b):
    g = V
    st = dict(fR=g(-.16, -.16, 0), fL=g(.20, .13, 0), tR=-28.)
    if kind == "chop":
        hit = P(b, **st, pel=g(.05, .02, .88), lean=20., twist=30., nod=8., hR=g(.40, .02, -.08), grip=-.26, wdir=g(.86, .46, -.12), wup=g(-.45, .85, 0))
        wind = P(b, **st, pel=g(-.05, -.03, .92), lean=3., twist=-42., look=34., hR=g(.16, -.36, .16), grip=-.26, wdir=g(-.25, -.62, .74), wup=g(.55, -.60, -.45))
        mid = P(b, **st, pel=g(0, 0, .91), lean=9., twist=-8., look=8., hR=g(.34, -.26, .06), grip=-.26, wdir=g(.55, -.72, .30), wup=g(.72, .66, 0))
        back = P(mid, twist=5., hR=g(.32, -.12, -.06), wdir=g(.80, -.25, .25), wup=g(.25, .95, 0))
        return loop((0, hit), (.14, P(hit, lean=17.)), (.34, back), (.60, wind), (.78, P(wind, twist=-46.)), (.93, mid))
    if kind == "mine":
        hit = P(b, **st, pel=g(-.04, 0, .84), lean=44., nod=6., hR=g(.42, -.07, -.16), grip=-.26, wdir=g(.72, .05, -.69), wup=g(-.69, 0, -.72))
        up = P(b, **st, pel=g(0, 0, .93), lean=-7., nod=-6., hR=g(.17, -.10, .47), grip=-.26, wdir=g(-.42, .05, .90), wup=g(.90, 0, .42))
        half = P(b, **st, pel=g(-.02, 0, .90), lean=17., hR=g(.42, -.09, .22), grip=-.26, wdir=g(.78, .05, .62), wup=g(.62, 0, -.78))
        return loop((0, hit), (.14, P(hit, lean=41.)), (.36, half), (.58, up), (.78, P(up, lean=-10.)), (.92, half))
    if kind == "farm":
        hit = P(b, **st, pel=g(-.06, 0, .86), lean=36., nod=8., hR=g(.44, -.06, -.12), grip=-.34, wdir=g(.70, .05, -.71), wup=g(-.71, 0, -.70))
        drag = P(hit, lean=27., pel=g(-.10, 0, .88), hR=g(.27, -.08, -.17), wdir=g(.62, .05, -.78), wup=g(-.78, 0, -.62))
        up = P(b, **st, pel=g(-.01, 0, .92), lean=6., hR=g(.36, -.08, .26), grip=-.34, wdir=g(.62, .05, .78), wup=g(.78, 0, -.62))
        return loop((0, hit), (.27, drag), (.60, up), (.78, up), (.93, P(up, lean=22., hR=g(.44, -.07, .06), wdir=g(.99, .05, .05), wup=g(.05, 0, -.99))))
    if kind == "build":
        hold = g(.42, .10, -.14)
        hit = P(b, **st, pel=g(0, 0, .86), lean=24., nod=12., hR=g(.40, -.08, -.02), hL=hold, wdir=g(.93, .20, -.25), wup=g(-.25, 0, -.97))
        up = P(b, **st, pel=g(-.02, 0, .88), lean=13., nod=10., hR=g(.17, -.27, .28), hL=hold + g(.0, 0, .04), wdir=g(-.20, .0, .98), wup=g(.98, 0, .20))
        return loop((0, hit), (.14, P(hit, hR=g(.38, -.09, .03))), (.45, up), (.78, up), (.93, P(up, hR=g(.36, -.18, .16), wdir=g(.62, .1, .78), wup=g(.78, 0, -.62))))
    if kind == "sow":
        bag = g(.19, .25, -.13)
        dip = P(b, **st, pel=g(0, 0, .92), lean=10., twist=16., nod=12., hR=g(.24, .13, -.10), hL=bag)
        cast = P(b, **st, pel=g(.05, 0, .91), lean=9., twist=-6., nod=4., hR=g(.50, -.16, .06), hL=bag, draw=.15)
        wide = P(cast, twist=-30., look=14., hR=g(.30, -.50, .10), draw=.8)
        return loop((0, cast), (.13, P(cast, twist=-18., hR=g(.44, -.36, .10), draw=.45)), (.27, wide), (.38, P(wide, draw=1.)), (.41, P(wide, draw=0., hR=g(.24, -.44, .0))), (.55, dip), (.87, dip), (.95, P(mix(dip, cast, .6), draw=0.)))
    # Kneeling to pick, or to cut up an animal.
    k = P(b, pel=g(-.10, 0, .52), fR=g(-.42, -.13, .06), pR=55., fL=g(.18, .13, 0), kz=.35, lean=38., nod=6.)
    return loop((0, P(k, hR=g(.44, -.10, -.30), hL=g(.30, .12, -.24))), (.30, P(k, lean=20., nod=-2., hR=g(.20, -.10, .04), hL=g(.42, .12, -.26))), (.60, P(k, lean=44., hR=g(.46, -.20, -.30), hL=g(.22, .10, .02))), (.80, P(k, lean=33., look=10., hR=g(.42, -.04, -.26), hL=g(.34, .12, -.22))))

def fall(b, forward=False, n=6, topple=False):
    """Struck, down on a knee, and over; with `topple` straight over, which a tunic of any length survives."""
    g, z = V, .93
    hurt = P(b, pel=g(-.05, 0, .88), lean=-16. if not forward else 24., nod=-14. if not forward else 20., hR=g(.20, -.34, -.10), hL=g(.24, .30, .02), grip=0.)
    sink = P(hurt, pel=g(-.10, 0, .52), lean=14. if not forward else 34., nod=22., fR=g(-.30, -.16, .05), fL=g(.12, .16, 0), pR=40., kz=.3, hR=g(.18, -.36, -.28), hL=g(.20, .34, -.26))
    s = 1 if forward else -1
    down = P(hurt, pel=g(s * .32, 0, .14), ppitch=s * 86., lean=s * 3., nod=s * -4., look=35., proll=0., fR=g(s * -.52, -.20, .0), fL=g(s * -.40, .22, .02), pR=s * 62., pL=s * 58., tR=-30., tL=35., kz=0. if forward else .5, hR=g(.02, -.46, .20 if not forward else .34), hL=g(.05, .40, -.22), wdir=g(-.1 * s, -.9, .4), wup=g(1, 0, 0), sway=1.)
    tip = P(mix(sink, down, .55), pel=g(s * .16, 0, .34))
    if topple:
        half = P(mix(hurt, down, .5), pel=g(s * .16, 0, .60), fR=g(s * -.16, -.16, .02), fL=g(s * -.06, .18, .0), bend=8., kz=.15)
        return [play([(0, b), (.26, hurt), (.58, half), (.86, P(down, pel=down["pel"] + g(0, 0, .03))), (1.0, down)], t) for t in np.linspace(.12, 1, n)]
    return [play([(0, b), (.22, hurt), (.50, sink), (.74, tip), (.92, P(down, pel=down["pel"] + g(0, 0, .05))), (1.0, down)], t) for t in np.linspace(.12, 1, n)]

def slash(b, reach=1.0):
    g = V
    st = dict(fR=g(.24, -.14, 0), fL=g(-.24, .14, 0))
    wind = P(b, **st, pel=b["pel"] + g(-.05, 0, -.05), lean=-3., twist=-32., look=26., hR=g(-.02, -.34, .36), wdir=g(-.55, -.15, .82), wup=g(.80, .15, .55))
    hit = P(b, **st, pel=b["pel"] + g(.12, 0, -.09), lean=20., twist=20., look=-14., hR=g(.50 * reach, -.06, .02), wdir=g(.90, .36, -.12), wup=g(-.05, -.1, -1))
    past = P(hit, lean=21., twist=33., look=-24., hR=g(.32, .12, -.20), wdir=g(.35, .75, -.56), wup=g(.20, -.65, -.73))
    ready = P(b, **{k: v * .7 for k, v in st.items() if k != "x"}, pel=b["pel"] + g(0, 0, -.03))
    return ready, [play([(0, ready), (.24, wind), (.32, wind), (.43, hit), (.60, past), (1.0, ready)], t) for t in STRIKE]

def draw_bow(b, up=0.0):
    g = V
    f = unit((.57, .82, .02 + up))
    st = dict(fR=g(-.17, -.12, 0), fL=g(.17, .10, 0), tR=-50.)
    aim = P(b, **st, twist=-56., look=54., lean=0., hL=g(.36, .56, .15), hR=g(.09, .06, .20), wdir=f, wup=g(0, 0, 1), draw=1., load=1.)
    nock = P(aim, twist=-40., look=38., hL=g(.36, .42, -.02), hR=g(.30, .14, .0), draw=.05, lean=5.)
    loose = P(aim, hR=g(-.02, -.10, .19), draw=0., load=0.)
    reach_ = P(aim, twist=-32., look=30., hL=g(.36, .34, -.10), hR=g(-.06, -.24, .34), draw=0., load=0.)
    return nock, [nock, P(mix(nock, aim, .6), draw=.55), aim, loose, P(mix(loose, reach_, .45), draw=0., load=0.), reach_, P(mix(reach_, nock, .7), draw=0., load=0.)]

def hurl(b):
    g = V
    st = dict(fR=g(-.18, -.14, 0), fL=g(.20, .12, 0))
    ready = P(b, **st, twist=-14., look=12., hR=g(.06, -.34, .12), wdir=g(.93, .10, .30), wup=g(0, 0, 1), load=1.)
    wind = P(ready, lean=-8., twist=-44., look=40., hR=g(-.24, -.40, .32), wdir=g(.80, .50, .28))
    loose = P(ready, fR=g(.10, -.14, .0), lean=22., twist=24., look=-18., hR=g(.48, -.12, .20), wdir=g(.95, .2, -.1), load=0.)
    return ready, [ready, mix(ready, wind, .7), wind, loose, P(loose, lean=24., twist=30., hR=g(.34, .04, -.16)), P(mix(loose, ready, .5), load=0.), P(ready, load=0.)]

def soldier(name):
    w, g = WEAR[name], V
    fwd = name in ("militia", "berserk", "axe_thrower", "skirmisher")
    swing = (.35, .30)
    if name == "militia": b = P(FREE, hR=g(.20, -.27, -.27), wdir=g(.55, -.10, .82), wup=g(.82, 0, -.55), hL=g(.20, .27, -.16)); att = slash(b)[1]
    elif name == "spearman":
        b = P(FREE, hR=g(.22, -.27, -.10), wdir=g(.03, .02, 1), wup=g(1, 0, 0)); swing = (.12, .8)
        rd = P(b, fR=g(-.20, -.12, 0), fL=g(.20, .12, 0), pel=g(0, 0, .90), lean=9., twist=-22., look=18., hR=g(.02, -.28, -.16), grip=.44, wdir=g(.92, .38, .03), wup=g(0, 0, 1))
        pull, hit = P(rd, pel=g(-.07, 0, .90), lean=3., twist=-34., look=30., hR=g(-.16, -.32, -.10)), P(rd, pel=g(.13, 0, .86), fL=g(.36, .12, 0), lean=21., twist=6., look=-4., hR=g(.32, -.14, -.02), wdir=g(.99, .02, -.10))
        att = [play([(0, rd), (.26, pull), (.32, pull), (.43, hit), (.55, hit), (1.0, rd)], t) for t in STRIKE]
    elif name in ("archer", "longbowman"): b = P(FREE, hL=g(.20, .28, -.26), wdir=g(.92, .2, .25), wup=g(.25, 0, .97), load=0.); swing = (.9, .3); att = draw_bow(b, .10)[1]
    elif name in ("skirmisher", "axe_thrower"):
        b = P(FREE, hR=g(.16, -.28, -.20), wdir=g(.72, 0, .69), wup=g(.69, 0, -.72), hL=g(.18, .27, -.20)); att = hurl(b)[1]
        if name == "axe_thrower":
            spin = [g(.5, 0, .86), g(-.1, 0, 1), g(-.75, 0, .66), g(1, 0, 0), g(.7, .5, -.5), g(.7, 0, .3), g(.6, 0, .8)]
            att = [P(p, wdir=unit(d), wup=unit(g(d[2], 0, -d[0]))) for p, d in zip(att, spin)]
    elif name in ("berserk", "samurai"):
        big = name == "berserk"; gr = -.30 if big else -.13
        b = P(FREE, hR=g(.30, -.10, -.20), grip=gr, wdir=g(.42, -.30, .86) if big else g(.70, -.15, .70), wup=g(.86, 0, -.42)); swing = (.10, .10)
        st = dict(fR=g(.24, -.14, 0), fL=g(-.24, .14, 0))
        up = P(b, **st, pel=g(-.03, 0, .93), lean=-9., hR=g(.16, -.08, .46), wdir=g(-.60, -.15, .78), wup=g(.78, 0, .60)); hit = P(b, **st, pel=g(.12, 0, .85), lean=30., nod=-8., hR=g(.46, -.04, -.08), wdir=g(.93, .15, -.32), wup=g(-.32, 0, -.93))
        att = [play([(0, P(b, **st, pel=g(0, 0, .92))), (.24, up), (.32, up), (.385, P(mix(up, hit, .55), wdir=g(.62, 0, .78), wup=g(.78, 0, -.62))), (.43, hit), (.58, P(hit, lean=32., hR=g(.40, .03, -.20))), (1.0, P(b, **st, pel=g(0, 0, .92)))], t) for t in STRIKE]
    elif name == "repeater":
        b = P(FREE, hR=g(.18, -.17, -.16), grip=.30, wdir=g(.85, .30, -.10), wup=g(0, 0, 1), draw=1.); swing = (.10, .10)
        aim = P(b, fR=g(-.16, -.12, 0), fL=g(.18, .12, 0), lean=8., twist=-14., look=10., hR=g(.20, -.13, .06), wdir=g(.96, .26, .0))
        att = [aim, aim, P(aim, lean=9.), P(aim, lean=4., hR=g(.13, -.14, .08), draw=.0), P(aim, lean=6., hR=g(.17, -.13, .07), draw=.2), P(aim, hR=g(.19, -.13, .05), draw=.8), P(aim, draw=1.)]
    else:   # monk
        b = P(FREE, hR=g(.30, -.24, .0), wdir=g(.02, .02, 1), wup=g(1, 0, 0), hL=g(.24, .10, -.12)); swing = (.10, .12)
        lo, hi = P(b, lean=4., hL=g(.30, .28, .16), hR=g(.32, -.26, .14)), P(b, lean=-7., nod=-16., hL=g(.24, .36, .46), hR=g(.26, -.32, .38), wdir=g(.12, -.08, .99))
        att = cycle(8, lambda t: P(mix(lo, hi, .5 - .5 * np.cos(2 * np.pi * t)), bend=5 * np.sin(2 * np.pi * t), sway=np.sin(2 * np.pi * t)))
    return on_foot(name, w, b, att, 1.25 if name == "monk" else 1.62, swing, fwd, .08 if name == "monk" else .11)

def falls(name, w, b, fwd): c = Cycle(person_mesh(name, w, p) for p in fall(b, fwd)); c.again = lambda u: person_mesh(name, w, fall(b, fwd, 11, True)[round(u * 10)]); return c
def on_foot(name, w, b, att, stride=1.62, swing=(.35, .30), fwd=False, lift=.11):
    walks = cycle(8, lambda t: walk(t, b, stride, .8, arms=swing, lift=lift))
    clips = [("idle", idle(b)), ("walk", walks), ("attack", att), ("die", fall(b, fwd))]
    return [(c, falls(name, w, b, fwd) if c == "die" else [person_mesh(name, w, p) for p in ps]) for c, ps in clips], dict(stride=stride)

@remembers
def person_mesh(tag, wear, p, more={}):
    m = Mesh(); m.begin(tag); person(m, p, {**wear, **more}); return m

def more(name):
    """Movements that were never painted: they take their paint from the movements named with them."""
    w, g, poor = WEAR[name], V, name.startswith("captive")
    b = P(FREE, lean=11. if poor else 4., nod=10. if poor else 0.)
    kneel = P(b, pel=g(-.06, 0, .49), fR=g(-.44, -.12, .05), pR=60., fL=g(-.44, .12, .05), pL=60., kz=-.1)
    up = P(b, lean=-3., nod=-4., hR=g(.16, -.34, .46), hL=g(.16, .34, .46))
    low = P(kneel, lean=6., nod=4., hR=g(.16, -.34, .42), hL=g(.16, .34, .42)); bow = P(kneel, lean=30., nod=26., hR=g(.10, -.12, -.16), hL=g(.10, .12, -.16))
    yield_ = [(0, b), (.14, up), (.24, up), (.42, low), (.60, low), (.76, bow), (.86, bow), (1.0, b)]
    joy = P(b, pel=b["pel"] + g(0, 0, .09), lean=-9., nod=-14., hR=g(.06, -.26, .62), hL=g(.06, .26, .62), fR=g(-.06, -.12, .10), fL=g(.06, .12, .10))
    crouch = P(b, pel=b["pel"] - g(0, 0, .09), lean=16., hR=g(.10, -.30, -.30), hL=g(.10, .30, -.30))
    cheer = [(0, b), (.14, crouch), (.28, joy), (.40, crouch), (.54, joy), (.66, P(joy, pel=b["pel"], fR=b["fR"], fL=b["fL"], lean=-4.)), (.82, P(joy, pel=b["pel"], fR=b["fR"], fL=b["fL"], lean=-4.)), (1.0, b)]
    hands = ["idle", "walk", "forage"]
    # Bent over a bush or an animal, one hand after the other.
    bend = P(b, pel=g(-.12, 0, .86), lean=58., nod=-14., fR=g(-.14, -.17, 0), fL=g(.16, .15, 0), hR=g(.50, -.13, -.10), hL=g(.46, .14, -.08))
    pick = loop((0, P(bend, lean=62., hR=g(.54, -.10, -.12))), (.28, P(bend, lean=50., hR=g(.26, -.04, -.10), hL=g(.50, .14, -.10))), (.55, P(bend, lean=61., twist=9., hR=g(.44, -.12, -.06), hL=g(.55, .10, -.12))), (.80, P(bend, lean=51., hR=g(.50, -.14, -.10), hL=g(.27, .05, -.10))))
    out = [("attack", [person_mesh(name, w, p, dict(tool=axe)) for p in (play([(0, q[0]), (.24, q[1]), (.32, q[1]), (.43, q[2]), (.60, q[3]), (1.0, q[0])], t) for q in [blows(b)] for t in np.arange(13) / 14)], ["chop"]), ("forage", [person_mesh(name, w, pick(t)) for a, c in zip(WORK, [*WORK[1:], 1.]) for t in (a, (a + c) / 2)], ["farm", "chop", "idle"])]
    return out + ([("yield", [person_mesh(name, w, play(yield_, t)) for t in np.linspace(0, 1, 36)], hands)] if poor else [("cheer", [person_mesh(name, w, play(cheer, t)) for t in np.linspace(0, 1, 36)], hands)])
def blows(b):
    """On guard, drawn back, struck, followed through: an axe held in both hands like a weapon."""
    g = V; st = dict(fR=g(.24, -.14, 0), fL=g(-.24, .14, 0), grip=-.20)
    guard = P(b, **st, pel=g(0, 0, .90), lean=9., twist=-16., look=14., hR=g(.28, -.16, .02), wdir=g(.50, -.25, .83), wup=g(.83, 0, -.50))
    up = P(b, **st, pel=g(-.05, 0, .92), lean=-6., twist=-28., look=24., hR=g(.10, -.22, .44), wdir=g(-.45, -.30, .84), wup=g(.84, 0, .45))
    hit = P(b, **st, pel=g(.12, 0, .84), lean=27., twist=14., nod=-6., hR=g(.46, -.06, .0), wdir=g(.93, .22, -.18), wup=g(-.18, 0, -.97))
    return guard, up, hit, P(hit, lean=29., twist=24., hR=g(.36, .04, -.16), wdir=g(.66, .45, -.60), wup=g(-.60, 0, -.70))

JOBS = {"chop": axe, "mine": pickaxe, "farm": hoe, "build": hammer, "forage": None, "sow": seedbag}
def villager(name):
    w, fem, poor = WEAR[name], name.endswith("_f"), name.startswith("captive")
    b = P(FREE, lean=11. if poor else 4., nod=10. if poor else 0.)
    stride = 1.36 if fem else 1.5
    step = dict(stride=stride, lift=.07 if fem else .10, swing=.8 if fem else 1.)
    carry = {"wood": (logs, P(b, hR=V(.13, -.24, .27), lean=8., bend=5.), (0, .8)), "food": (basket, P(b, hR=V(.36, -.15, -.12), hL=V(.36, .15, -.12), lean=1.), (0, 0)), "ore": (sack, P(b, hR=V(.20, -.13, .24), lean=17., nod=-6.), (0, .8))}
    out = [("idle", [person_mesh(name, w, p) for p in idle(b)]), ("walk", [person_mesh(name, w, p) for p in cycle(8, lambda t: walk(t, b, **step))])]
    if poor: del carry["wood"], carry["food"]    # whatever they carry goes into a sack
    for c, (load, q, arms) in carry.items(): out.append((c, [person_mesh(name, w, p, dict(load=[load])) for p in cycle(8, lambda t: walk(t, q, **{**step, "swing": .5}, arms=arms))]))
    for j, tool in JOBS.items():
        if poor and j == "sow": continue       # the textures have no room for it
        f = work(j, b)
        make = lambda t, f=f, tool=tool: person_mesh(name, w, f(t), dict(tool=tool))
        ms = Cycle(make(t) for t in WORK); ms.f = lambda i, make=make: make((WORK[int(i)] + [*WORK, 1.][int(i) + 1]) / 2); out.append((j, ms))
    out.append(("die", falls(name, w, b, fem)))
    return out, dict(stride=stride)

def rider(name, base=None, att=None):
    (b, gear), w, g = MOUNT[name], WEAR[name], V
    k = .90 if "hump" in b else 1.0
    if att: pass
    elif name in ("horse_archer", "mangudai"):
        base = P(FREE, hL=g(.26, .28, -.20), hR=g(.26, -.12, -.24), wdir=g(.92, .2, .25), wup=g(.25, 0, .97), load=0.); att = draw_bow(base, .04)[1]
    elif name == "mameluke": base = P(FREE, hR=g(.20, -.30, -.10), wdir=g(.35, -.1, .93), wup=g(.93, 0, -.35), hL=g(.28, .12, -.24)); att = [P(p, wdir=d, wup=unit(g(d[2], 0, -d[0]))) for p, d in zip(hurl(base)[1], map(unit, [g(.4, 0, .9), g(-.2, 0, 1), g(-.7, 0, .7), g(1, 0, 0), g(.7, .4, -.5), g(.7, 0, .3), g(.4, 0, .9)]))]
    else:
        base = P(FREE, hR=g(.20, -.30, -.16), wdir=g(.42, -.12, .90), wup=g(.90, 0, -.42), hL=g(.28, .16, -.20))
        att = slash(base)[1]
        # From the saddle the blow goes down past the horse's shoulder.
        att = [P(p, hR=p["hR"] + g(0, -.10, -.06 if i in (3, 4) else 0), wdir=unit(p["wdir"] + g(0, -.25, -.25 if i in (3, 4) else 0)), lean=p["lean"] * .9) for i, p in enumerate(att)]
    att = [P(p, twist=p["twist"] * .85) for p in att]
    @remembers
    def mount(p, legs=STAND, nod=0., tail=0., turn=0., tilt=0., fold=0., fly=0., low=None, thrown=None):
        m = Mesh()
        if low: m.xf = low
        m.begin(name + "_mount"); seat, Tr = beast(m, b, legs, nod, tail, turn, gear, fold)
        z = seat[2]
        q = P(p, pel=seat + V(-.02, 0, .10), fR=V(.14, -.37, z - .80), fL=V(.14, .37, z - .80), kz=.45, tR=-12., tL=12., pR=-8., pL=-8., ppitch=tilt, sway=tail)
        q["fly"] = fly
        if thrown:      # the pose on the ground, and how much of the way there is done
            q, s = mix(q, {**q, **thrown[0]}, thrown[1]), 1 - thrown[1]; m.xf = (roll(thrown[2] * s), low[1] * s)
        m.begin(name); person(m, q, w)
        return m
    def ride(t):
        legs = gait(t, 2.9 if k == 1 else 3.1)
        s, c = np.sin(2 * np.pi * t), np.cos(2 * np.pi * t)
        p = P(base, lean=base["lean"] + 9 + 4 * s, hR=base["hR"] + V(0, 0, .035 * c), hL=base["hL"] + V(0, 0, .03 * c), look=0.)
        return mount(p, legs, nod=8 - 7 * np.sin(2 * np.pi * t + .6), tail=np.sin(2 * np.pi * t), fly=.55 + .12 * s)
    def rest(t):
        s = np.sin(2 * np.pi * t); return mount(idle(base)[round(t * 4)], nod=9 * max(s, 0), tail=.8 * np.sin(2 * np.pi * t + 1), turn=6 * s)
    land = fall(base, True)
    def fallen(t, flat=0.):
        # The mount goes down on its left side and throws the rider clear.
        r = 82 * smooth((t - .15) / .75); drop = lerp(0, .28, smooth(t))
        p = P(base, lean=base["lean"] + 30 * smooth(t * 2) , bend=18 * smooth(t), hR=V(.25, -.40, .10), hL=V(.30, .30, -.05), grip=0., load=0.)
        off = None if t < .5 else P(land[3 if t < .7 else 4 if t < .9 else 5], load=0.)
        if off: off["pel"] = off["pel"] + V(.35, .75 if t < .7 else 1.05, .35 if t < .7 else 0); off["fR"] = off["fR"] + (V(0, 0, .35) if t < .7 else 0); off["fL"] = off["fL"] + (V(0, 0, .35) if t < .7 else 0); off = off, 1., 0.
        if flat: off = P(land[5], load=0.); off["pel"] = off["pel"] + V(.35, 1.05, 0); off = off, smooth((t - .25) / .6), -r
        return mount(p, STAND, thrown=off, nod=-20 * np.sin(np.pi * t) + 6 * t + flat * 46 * smooth((t - .25) / .6), tail=.5, fold=lerp(.75, .34, flat) * smooth(t * 1.4), low=(roll(-r) @ pitch(6 * np.sin(np.pi * t)), V(0, -.55 * smooth(t), lerp(-.42 * smooth(t * 2.2), .20 if k == 1 else .18, smooth((t - .3) / .6)))))
    die = Cycle(fallen(t) for t in np.linspace(.2, 1, 5)); die.again = lambda u: fallen(.2 + .8 * u, 1.)
    clips = [("idle", cycle(4, rest)), ("walk", cycle(8, ride)), ("attack", [mount(p, nod=(-7 if i in (2, 3) else 0), tail=.4 * np.sin(i)) for i, p in enumerate(att)]), ("die", die)]
    return clips, dict(stride=2.9 if k == 1 else 3.1)

def animal(name):
    b, gear = WILD[name]
    stride = {"sheep": 1.0, "cow": 1.75}[name]
    @remembers
    def m_(hooves=STAND, nod=0., tail=0., turn=0., fold=0., low=None): m = Mesh(); m.xf = low; m.begin(name + "_mount"); beast(m, b, hooves, nod, tail, turn, gear, fold); return m
    graze = 58 if name == "sheep" else 62
    idle_ = [m_(nod=graze * a, tail=t, turn=u) for a, t, u in ((0, 0, 0), (.45, .3, 4), (1, .8, 6), (.94, 0, -5), (1, -.8, -8), (.45, -.3, 0))]
    def fallen(t, flat=0.): return m_(nod=lerp(20, 50, flat) * t, fold=lerp(.5, .22, flat) * smooth(t), low=(roll(-86 * smooth((t - .1) / .8)), V(0, 0, lerp(0, .20 if name == "sheep" else .27, smooth(t)))))
    die = Cycle(fallen(t) for t in np.linspace(.25, 1, 4)); die.again = lambda u: fallen(.25 + .75 * u, 1.)
    return [("idle", idle_), ("walk", cycle(8, lambda t: m_(hooves=gait(t, stride, "walk"), nod=5 * np.sin(4 * np.pi * t), tail=np.sin(2 * np.pi * t)))), ("die", die)], dict(stride=stride)

@remembers
def engine(f, k): m = Mesh(); m.begin(None); f(m, **k); return m
def siege(name):
    e = lambda f, **k: engine(f, k)
    fl = lambda i: i * 1.3
    if name == "ram":
        r, wheel_ = engines.ram, 2 * np.pi * .40
        att = [e(r, swing=s, sway=fl(i)) for i, s in enumerate((0, -.35, -.62, .55, .30, .05, -.08))]
    elif name == "mangonel":
        r, wheel_ = engines.mangonel, 2 * np.pi * .38
        # Loosed on frame 3, then winched down again.
        att = [e(r, arm=a, stone=i < 3 or i == 6, sway=fl(i)) for i, a in enumerate((8, 6, 4, 97, 92, 60, 28))]
    else:
        r, wheel_ = engines.trebuchet, 2 * np.pi * .30
        att = [e(r, arm=a, sling=s, stone=i < 3 or i > 5, sway=fl(i)) for i, (a, s) in enumerate(((0, 0), (.22, .25), (.62, .75), (1.0, 1.0), (1.08, 1.3), (.94, 1.3), (.45, 0)))]
    # A wheel turned on by one spoke looks as before, so four frames roll for ever.
    turn = wheel_ / (6 if name == "trebuchet" else 8)
    die = Cycle(e(r, wreck=t) for t in (.35, .75, 1.))
    if name == "trebuchet": die.again = lambda u: e(r, wreck=.35, fall=1.15 * u * (.5 + .5 * u))
    elif name == "ram": die.again = lambda u: e(r, wreck=.1 + .9 * u, whole=True)
    clips = [("idle", [e(r)]), ("walk", cycle(4, lambda t: e(r, roll_=turn * t, sway=2 * np.pi * t))), ("attack", att), ("die", die)]
    return clips, dict(stride=turn)

FOOT = ["militia", "spearman", "archer", "skirmisher", "longbowman", "axe_thrower", "berserk", "samurai", "repeater", "monk"]
FOLK = ["villager_m", "villager_f", "captive_m", "captive_f"]
# Maker, cell in metres (width, height, foot), pixels per metre in the atlas, and size in the game relative to a person.
ALL = {**{n: (soldier, (4.6, 4.0, 1.5) if n in ("spearman", "skirmisher") else (3.8, 3.7, 1.25), 48, 1.0) for n in FOOT}, **{n: (villager, (3.4, 3.4, 1.15), 48, 1.0) for n in FOLK},
       **{n: (rider, (5.9, 6.1, 1.9) if "hump" in MOUNT[n][0] else (4.4, 4.4, 1.35), 44, .92) for n in MOUNT}, "sheep": (animal, (3.4, 2.9, 1.1), 48, .95), "cow": (animal, (3.8, 3.4, 1.35), 44, .92),
       "ram": (siege, (4.9, 4.6, 1.9), 38, .85), "mangonel": (siege, (5.0, 4.8, 1.9), 38, .85), "trebuchet": (siege, (7.6, 8.6, 2.2), 29, .74)}

# --- Painting ------------------------------------------------------------------------------------------------------

MOUNT_CARD = (3.6, 2.9, .3)
def card_of(tag):
    """Who shares a card, and its size: two figures to a card keep faces large enough."""
    if tag.endswith("_mount"):
        names = [n + "_mount" for n in [*MOUNT, *WILD]]; size = MOUNT_CARD
    else: names, size = [*FOLK, *FOOT, *MOUNT], stage.CARD
    i = names.index(tag); return names[i // 2 * 2: i // 2 * 2 + 2], i % 2, size
def ref_of(tag):
    m = Mesh()
    if tag.endswith("_mount"):
        n = tag[:-6]; b, gear = MOUNT.get(n) or WILD[n]; beast(m, b, gear=gear)
    else: person(m, REF, {k: v for k, v in WEAR[tag].items() if k not in ("tool", "off", "load")})
    return m
def scale_of(tag): return .62 if tag == "sheep_mount" else 1.02 if tag in ("camel_mount", "mameluke_mount") else 1.0
PAINT = os.path.join(stage.RAW, "paint")
def paintings(tags):
    out = {}
    for t in tags:
        names, row, size = card_of(t)
        f = os.path.join(PAINT, "+".join(names) + ".png")
        if os.path.exists(f): out[t] = (f, ref_of(t), row, size, scale_of(t))
        else: print("not painted:", f)
    images = {}
    def load(): return {t: (images.get(f) or images.setdefault(f, stage.load_paint(f)), *rest) for t, (f, *rest) in out.items()}
    return load

def render(name, make, cell, px, size, paint=paintings):
    (w, h, foot), (clips, info) = cell, make(name)
    meshes = [m for _, ms in clips for m in ms]
    tags = {t for m in meshes for t, _ in m.parts if t}
    stage.LAID.clear()
    stage.sheet(name, meshes, cell=(w, h), foot=foot, px=px, paint=paint(tags))
    # `stride`: tiles covered in one cycle of the walk. `scale`: from atlas pixels to the game's 128 to a tile.
    with open(os.path.join(stage.RAW, name + ".txt"), "w") as f:
        f.write(f"cell {round(w * px)} {round(h * px)} {round(foot * px)}\nstride {info['stride'] * SHOWN * size / (128 / 2 ** .5):.3f}\nscale {SHOWN * size / px:.3f}\n")
        for c, ms in clips: f.write(f"clip {c} {len(ms)}\n")

if __name__ == "__main__":
    a = sys.argv[sys.argv.index("--") + 1:]
    if a[:1] == ["cards"]:
        os.makedirs(PAINT, exist_ok=True)
        tags, done = a[1:] or [*FOLK, *FOOT, *MOUNT, *(n + "_mount" for n in [*MOUNT, *WILD])], set()
        for t in tags:
            names, _, size = card_of(t); f = "+".join(names)
            if f in done: continue
            done.add(f); stage.cards([(ref_of(n), scale_of(n)) for n in names], os.path.join(PAINT, f + ".card.png"), size)
        sys.exit()
    for name in a or ALL: render(name, *ALL[name])
