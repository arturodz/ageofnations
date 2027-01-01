"""Siege engines. `roll_` is the distance rolled in metres, so wheels turn exactly as far as they travel."""
import numpy as np
from shapes import *
from people import WOODC, IRON, STEEL, LINEN
OAK, PALE, HIDE, ROPE = (.155, .10, .058), (.24, .165, .10), (.20, .125, .075), (.34, .27, .17)
# Weathered cloth: the bright cloth of the figures would glare on so large a roof.
TEAM = (.30, .035, .30)

def wheel(m, c, r, turned, w=.10, spokes=8):
    a0 = -turned / r
    n = 24; a = np.arange(n) / n * 2 * np.pi
    ring = lambda k, y: np.stack([c[0] + r * k * np.cos(a), np.full(n, c[1] + y), c[2] + r * k * np.sin(a)], 1)
    m.loft([ring(.80, -w / 2), ring(.98, -w / 2), ring(1, -w / 3), ring(1, w / 3), ring(.98, w / 2), ring(.80, w / 2), ring(.80, -w / 2)], lambda t, j: IRON if .3 < t < .6 else OAK, "wood", cap=False)
    for i in range(spokes):
        q = a0 + i * 2 * np.pi / spokes; d = V(np.cos(q), 0, np.sin(q)); m.beam(V(*c) + d * .08 * r, V(*c) + d * .86 * r, .055, PALE if i % 4 else WOODC, "wood", .05, (0, 1, 0))
    m.tube([V(*c) + V(0, y, 0) for y in (-w * .8, 0, w * .8)], [.07, .085, .07], IRON, "steel", side=(1, 0, 0), n=10)

def pennant(m, at, sway, L=.42):
    m.tube([at, at + V(0, 0, .55)], .012, WOODC, "wood", n=6)
    m.loft([[at + V(-L * t, .05 * np.sin(5 * t + sway) * (.35 + t), .52 - .07 * t - z * .24 * (1 - .75 * t)) for z in np.linspace(0, 1, 4)] for t in np.linspace(0, 1, 9)], TEAM, "cloth", cap=False, closed=False)

def ram(m, roll_=0., swing=0., sway=0., wreck=0., whole=False):
    """`whole`: a wreck that keeps its roof and its cloth."""
    k = wreck
    for x in (-.85, .85):
        for y in (-.62, .62):
            m.xf = (roll(-np.sign(y) * 70 * k), V(x * .1 * k, y * .6 * k, .53 * k)) if k else None
            wheel(m, (x, y, .40), .40, roll_)
    m.xf = (roll(9 * k) @ pitch(-7 * k), V(0, 0, -.38 * k)) if k else None
    for y in (-.45, .45): m.beam((-1.35, y, .52), (1.35, y, .52), .15, OAK, "wood")
    for x in (-1.25, -.4, .4, 1.25): m.beam((x, -.5, .52), (x, .5, .52), .13, OAK, "wood")
    for x in (-1.25, 0, 1.25):
        for s in (-1, 1): m.beam((x, s * .50, .55), (x, s * .06, 1.85), .11, OAK, "wood", up=(1, 0, 0))
    m.beam((-1.42, 0, 1.86), (1.42, 0, 1.86), .12, OAK, "wood")
    # Roof of planks under raw hides, open at the foot.
    for s in (-1, 1):
        for i in range(9):
            x = -1.32 + i * .33
            if k and not whole and i % 3 == 1: continue
            m.beam((x, s * .08, 1.90), (x + .02 * np.sin(i * 2.1), s * (.66 + .02 * np.sin(i * 3)), .78), .36, tuple(np.array(PALE) * (.75 + .25 * abs(np.sin(i * 1.7)))), "wood", .045, up=(1, 0, 0))
        for i, (x, col) in enumerate(((-.95, HIDE), (-.32, TEAM), (.32, HIDE), (.98, TEAM))):
            if k and not whole and i % 2: continue
            m.loft([[V(x - .27 + u * .54 + .02 * np.sin(t * 7), s * (.10 + .60 * t + .035), 1.95 - 1.10 * t * (.86 + .05 * np.sin(u * 6 + i))) for u in np.linspace(0, 1, 7)] for t in np.linspace(0, 1, 7)], col, "leather" if col is HIDE else "cloth", cap=False, closed=False)
    d = swing
    for x in (-.7, .7): m.beam((x, 0, 1.75), (x + d, 0, 1.02), .025, ROPE, "cloth")
    m.tube([(-1.35 + d, 0, 1.0), (1.35 + d, 0, 1.0)], [.15, .14], (.24, .14, .07), "wood", n=12)
    m.tube([(1.33 + d, 0, 1.0), (1.50 + d, 0, 1.0), (1.72 + d, 0, 1.0), (1.80 + d, 0, 1.0)], [.165, .17, .11, .03], IRON, "steel", n=12)
    m.xf = None

def mangonel(m, roll_=0., arm=10., sway=0., stone=True, wreck=0.):
    k = wreck
    for x in (-.75, .75):
        for y in (-.62, .62):
            m.xf = (roll(-np.sign(y) * 70 * k), V(0, y * .6 * k, .53 * k)) if k else None
            wheel(m, (x, y, .38), .38, roll_)
    m.xf = (roll(-8 * k) @ pitch(8 * k), V(0, 0, -.38 * k)) if k else None
    for y in (-.42, .42):
        m.beam((-1.25, y, .55), (1.25, y, .55), .17, OAK, "wood")
        m.beam((.30, y, .60), (.30, y, 1.62), .15, OAK, "wood"); m.beam((1.10, y, .60), (.34, y, 1.45), .11, OAK, "wood")
    for x in (-1.15, 1.15): m.beam((x, -.5, .55), (x, .5, .55), .15, OAK, "wood")
    m.beam((.30, -.52, 1.62), (.30, .52, 1.62), .20, HIDE, "leather")
    m.tube([(-.12, -.52, .72), (-.12, 0, .72), (-.12, .52, .72)], [.13, .10, .13], ROPE, "straw", side=(1, 0, 0), n=12)
    m.tube([(-1.0, -.5, .72), (-1.0, .5, .72)], .07, OAK, "wood", side=(1, 0, 0), n=10)
    # The arm turns in the rope: 0 lies back, 100 stands against the padded bar.
    a = np.radians(180 - arm); d = V(np.cos(a), 0, np.sin(a)); o = V(-.12, 0, .74); up = np.cross(d, V(0, 1, 0)); up = up if up[2] > 0 or arm > 80 else -up
    m.tube([o - d * .1, o + d * .7, o + d * 1.25], [.075, .065, .050], PALE, "wood", n=10)
    c = o + d * 1.36; R = np.stack([d, V(0, 1, 0), np.cross(d, V(0, 1, 0))], 1)
    m.turned(c, R, [(.05, -.10), (.16, -.06), (.21, .03), (.20, .035), (.14, -.02), (.02, -.05)], WOODC, "wood", 16)
    if stone: m.ball(c + R @ V(0, 0, .06), V(.15, .14, .13), (.33, .32, .30), "horn", n=10, k=7, shape=lambda q: q * (1 + .08 * np.sin(q[:, :1] * 9 + q[:, 1:2] * 7)))
    if arm < 60: m.beam((-1.0, 0, .72), tuple(o + d * 1.0), .022, ROPE, "cloth")
    pennant(m, V(.30, .42, 1.62), sway)
    m.xf = None

def trebuchet(m, arm=0., sling=0., sway=0., stone=True, roll_=0., wreck=0., fall=0.):
    """`arm` 0 is pulled down and loaded, 1 fully swung. With `fall` the frame gives way until the axle lies near the ground."""
    k = wreck; H = 2.55 - 1.75 * fall ** 1.6; arm = arm + .30 * fall; lean = .55 * fall
    m.xf = (roll(0) @ pitch(0), V(0, 0, 0))
    for y in (-.62, .62):
        m.beam((-1.55, y, .20), (1.55, y, .20), .20, OAK, "wood")
        if k > .5: continue
        for x in (-1.15, 1.15): m.beam((x * (1 + .3 * fall), y * (1 + .25 * fall), .25), (lean, y * .62, H), .15, OAK, "wood")
        h = lerp(1.35, .45, fall ** 1.6); m.beam((-.58, y * .82, h), (.58 + lean * .6, y * .82, h), .10, OAK, "wood"); m.beam((0, y, .25), (lean, y * .62, H), .12, PALE, "wood")
    for x in (-1.45, -.5, .5, 1.45): m.beam((x, -.75, .20), (x, .75, .20), .16, OAK, "wood")
    for x in (-1.2, 1.2):
        for y in (-.80, .80): wheel(m, (x, y, .30), .30, roll_, .10, 6)
    if k > .5:
        # Broken timbers in a heap.
        for i in range(9): a = i * 2.4; m.beam((np.cos(a) * .9, np.sin(a) * .6, .30 + .05 * i), (-np.cos(a + .5) * .8, -np.sin(a + .4) * .7, .38 + .06 * i), .14, OAK if i % 2 else PALE, "wood")
        m.box((.5, 0, .55), (.8, .75, .6), OAK, "wood", roll(18) @ pitch(12)); m.xf = None; return
    m.tube([(lean, -.55, H), (lean, .55, H)], .07, IRON, "steel", side=(1, 0, 0), n=10)
    # Long end points back and down when loaded, up and forward when loosed.
    a = np.radians(lerp(218, 68, arm)); d = V(np.cos(a), 0, np.sin(a)); o = V(lean, 0, H)
    m.tube([o - d * .85, o, o + d * 1.6, o + d * 2.85], [.15, .15, .10, .06], PALE, "wood", n=10)
    for t in (.4, 1.0, 1.7): m.tube([o + d * (t - .05), o + d * (t + .05)], .13 - .02 * t, ROPE, "straw", n=10)
    q = o - d * .80; w = q + V(.22 * np.sin(sling * 2.5), 0, -.62); w[2] = max(w[2], .42) if fall else w[2]
    for y in (-.22, .22): m.beam(q + V(0, y, 0), w + V(0, y, .3), .05, IRON, "steel")
    m.box(w, (.80, .72, .72), OAK, "wood", taper=1.12); m.box(w + V(0, 0, .33), (.80, .74, .16), (.26, .23, .20), "horn")
    tip = o + d * 2.85
    pouch = lerp(V(-.35, 0, .32), tip + V(.55, 0, .75) * (1 if stone else .6), smooth(sling)) if sling < 1.2 else tip + V(.3, 0, -.9)
    if fall: pouch[2] = max(pouch[2], .15); tip[2] = max(tip[2], .12)
    for y in (-.05, .05): m.tube([tip + V(0, y, 0), pouch + V(0, y * 2, .05)], .014, ROPE, "cloth", n=5)
    if stone: m.ball(pouch, V(.17, .17, .16), (.33, .32, .30), "horn", n=10, k=7)
    else: m.ball(pouch, V(.14, .09, .04), HIDE, "leather", n=8, k=5)
    pennant(m, V(lean, .38, H + .05), sway, .55)
    m.xf = None

def scorpion(m, roll_=0., pull=1., bolt=True, kick=0., sway=0., wreck=0., stowed=False):
    """A bolt thrower on two wheels: two bundles of twisted rope, each with an arm; `pull` 1 is drawn."""
    k = wreck; r = .52
    for y in (-.56, .56): m.xf = (roll(-np.sign(y) * 72 * k), V(.05 * k - kick, y * .35 * k, (r - .1) * k)); wheel(m, (.05, y, r), r, roll_)
    m.xf = (roll(9 * k) @ pitch(-10 * k), V(-kick, 0, -.34 * k))
    for y in (-.28, .28): m.beam((-1.0, y, .60), (.72, y, .60), .11, OAK, "wood")
    for x in (-.80, .05, .66): m.beam((x, -.40 if x != .05 else -.52, .58), (x, .40 if x != .05 else .52, .58), .11, OAK, "wood")
    for y in (-.28, .28): m.beam((-.98, y, .62), (-1.06, y, 1.02), .07, OAK, "wood", up=(1, 0, 0))
    m.tube([(-1.06, y, 1.02) for y in (-.72, 0, .72)], .035, PALE, "wood", side=(1, 0, 0), n=8); m.beam((-.72, 0, .60), (-.72, 0, .05 + .42 * k), .08, OAK, "wood", up=(1, 0, 0))
    for y in (-.24, .24): m.beam((.45, y, .62), (.10, y * .3, 1.36), .09, OAK, "wood", up=(1, 0, 0)); m.beam((-.45, y, .62), (.02, y * .3, 1.36), .08, OAK, "wood", up=(1, 0, 0))
    R = pitch(-7); q = lambda *p: V(.05, 0, 1.43) + R @ V(*p)
    m.beam(q(-1.0, 0, 0), q(.75, 0, 0), .13, PALE, "wood", .12); m.beam(q(-.95, 0, .075), q(.72, 0, .075), .06, WOODC, "wood", .04)      # stock and slider
    for z in (-.20, .36): m.beam(q(.45, -.50, z), q(.45, .50, z), .20, OAK, "wood", .09); m.beam(q(.555, -.50, z), q(.555, .50, z), .012, IRON, "steel", .05)
    for y in (-.15, .15): m.beam(q(.45, y, -.18), q(.45, y, .34), .16, OAK, "wood", .07, up=(0, 1, 0))
    for y in (-.47, .47): m.tube([q(.53, y, -.18), q(.53, y, .34)], .020, IRON, "steel", n=6)
    n = lerp(.02, -.55, pull)
    for s in (-1, 1):
        c = V(.45, s * .30, .08); m.tube([q(*(c + V(0, 0, z))) for z in (-.16, 0, .30 - .08)], [.080, .066, .080], ROPE, "straw", side=(1, 0, 0), n=12)
        for z in (-.27, .43): m.tube([q(c[0], c[1], z - .02), q(c[0], c[1], z + .03)], .088, (.62, .40, .14), "gold", side=(1, 0, 0), n=12)
        a = lerp(16, -26, pull); d = V(np.sin(np.radians(a)), s * np.cos(np.radians(a)), 0); tip = c + d * .74
        m.tube([q(*(c - d * .06)), q(*(c + d * .35)), q(*tip)], [.052, .044, .028], PALE, "wood", n=8); m.tube([q(*tip), q(n, 0, .11)], .012, LINEN, "cloth", n=5)
    if bolt: m.tube([q(n, 0, .125), q(n + 1.18, 0, .125)], .020, (.55, .40, .19), "wood", n=7); m.tube([q(n + 1.16, 0, .125), q(n + 1.22, 0, .125), q(n + 1.42, 0, .125)], [.020, .046, .002], STEEL, "steel", n=7); m.box(q(n + .12, 0, .165), (.22, .012, .07), TEAM, "cloth", R)
    m.tube([q(-.86, y, .02) for y in (-.20, 0, .20)], .060, WOODC, "wood", side=(1, 0, 0), n=10)      # the winch
    for s in (-1, 1):
        for i in range(4): a = i * np.pi / 2 + pull * 5; m.beam(q(-.86, s * .21, .02), q(-.86 + .20 * np.cos(a), s * .21, .02 + .20 * np.sin(a)), .030, PALE, "wood", up=(0, 1, 0))
    m.loft([[V(.66 + .05 * t + .02 * np.sin(u * 9), u, .62 + .36 - .52 * t) for u in np.linspace(-.38, .38, 9)] for t in np.linspace(0, 1, 5)], TEAM, "cloth", cap=False, closed=False)
    m.beam((.64, -.42, .99), (.64, .42, .99), .05, OAK, "wood")
    for y in (-.38, .38): m.beam((.64, y, .60), (.64, y, .99), .05, OAK, "wood", up=(1, 0, 0))
    pennant(m, q(.45, .47, .40), sway); m.xf = None

GUN = (.155, .155, .17)
def bombard(m, roll_=0., kick=0., sway=0., wreck=0., stowed=False):
    """An iron gun built of staves and hoops, bedded in a heavy oak beam on two wheels. `stowed`: the gunner's match lies on the carriage."""
    k = wreck; r = .56
    for y in (-.56, .56): m.xf = (roll(-np.sign(y) * 72 * k), V(.05 * k - kick, y * .35 * k, (r - .1) * k)); wheel(m, (.20, y, r), r, roll_, .13)
    m.xf = (roll(8 * k) @ pitch(-9 * k), V(-kick, 0, -.36 * k)); m.beam((.20, -.60, .56), (.20, .60, .56), .14, IRON, "steel")
    for y in (-.25, .25): m.beam((-1.15, y * .9, .58), (.85, y, .74), .15, OAK, "wood", .22)
    for x in (-1.05, -.35, .70): m.beam((x, -.30, .60 + .08 * (x + 1.05)), (x, .30, .60 + .08 * (x + 1.05)), .13, OAK, "wood")
    for y in (-.24, .24): m.beam((-1.10, y, .60), (-1.18, y, .98), .07, OAK, "wood", up=(1, 0, 0))
    m.tube([(-1.18, y, .98) for y in (-.72, 0, .72)], .036, PALE, "wood", side=(1, 0, 0), n=8); m.beam((-.90, 0, .58), (-.90, 0, .05 + .40 * k), .10, OAK, "wood", up=(1, 0, 0))
    R = pitch(-6); q = lambda x, y=0., z=0.: V(.15, 0, 1.02) + R @ V(x, y, z)
    m.beam(q(-.95, 0, -.16), q(.62, 0, -.16), .44, PALE, "wood", .16)
    m.tube([q(x) for x in (-.96, -.92, -.44, -.38, -.32, .50, 1.10, 1.12, 1.22)], [.10, .155, .155, .18, .215, .205, .20, .25, .25], GUN, "steel", n=20)
    for x, w in ((-.90, .175), (-.68, .175), (-.46, .18), (-.26, .24), (.0, .235), (.26, .232), (.52, .228), (.80, .225)): m.tube([q(x - .030), q(x - .022), q(x + .022), q(x + .030)], [w * .9, w, w, w * .9], IRON, "steel", n=20)
    m.tube([q(1.20), q(1.226)], .155, (.008, .008, .008), "wood", n=16); m.box(q(-.55, 0, .165), (.06, .06, .05), (.02, .02, .02), "steel", R)
    for x in (-.55, .15): m.tube([q(x, y, z) for y, z in ((-.25, -.22), (-.24, .02), (-.14, .22 - .05 * (x < 0)), (0, .245 - .06 * (x < 0)), (.14, .22 - .05 * (x < 0)), (.24, .02), (.25, -.22))], (.040, .014), IRON, "steel", side=R @ V(1, 0, 0), n=6)
    for s in (-1, 1): m.loft([[q(x, s * (.235 + .03 * t), -.07 - .30 * t + .015 * np.sin(x * 12)) for x in np.linspace(-.42, .06, 9)] for t in np.linspace(0, 1, 5)], TEAM, "cloth", cap=False, closed=False)
    for x, y in ((-.78, -.10), (-.78, .12), (-.98, .0)): m.ball((x - .02, y, .86 if x > -.9 else .84), .105, (.33, .32, .30), "horn", n=10, k=7)
    if stowed: m.tube([(-1.02, .34, .78), (.45, .36, .90)], .018, WOODC, "wood", n=6)
    pennant(m, V(-1.0, .26, .72), sway, .50); m.xf = None
