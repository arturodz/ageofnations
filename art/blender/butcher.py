"""Movements added to sheets painted before: folk who kneel and cut up an animal, and what is left of the animal meanwhile.

  Blender -b -P butcher.py -- OUT [NAME...]     OUT/NAME.png and NAME.txt, to be painted by art/kit/paint_units.py and kept in art/raw/more"""
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wild
from units import *

FLESH, DARKFLESH, FAT, BONE = (.40, .055, .04), (.20, .03, .025), (.60, .40, .30), (.72, .66, .53)

def knife(m, at, W, J): m.tube([at + W @ V(-.07, 0, 0), at + W @ V(.06, 0, 0)], .020, WOODC, "wood", n=7); m.loft([[at + W @ V(x, a, b) for a, b in ((0, r), (.008, 0), (0, -r), (-.008, 0))] for x, r in ((.05, .026), (.24, .030), (.34, .004))], STEEL, "steel")
def cut_meat(m, J):
    """A basket on the ground beside the knees, and the piece in the left hand while `draw` is above one half."""
    c = V(.40, .56, .09); R = np.eye(3)
    m.turned(c, R, [(.12, -.09), (.165, -.02), (.185, .07), (.19, .085), (.172, .08), (.02, .05)], (.40, .25, .10), "straw", 18)
    for x, y, r in ((-.06, .04, .075), (.06, -.05, .07), (.05, .07, .06)): m.ball(c + V(x, y, .085), V(r * 1.2, r, r * .7), FLESH, "skin", yaw(x * 900), 9, 6)
    if J["pose"]["draw"] > .5: q = J["L"] + J["C"] @ V(.05, -.02, -.07); m.ball(q, V(.075, .065, .115), FLESH, "skin", J["C"], 10, 7); m.ball(q + J["C"] @ V(.02, .0, .07), V(.05, .05, .04), FAT, "skin", J["C"], 8, 5)
def carving(name):
    g, poor = V, name.startswith("captive"); b = P(FREE, lean=11. if poor else 4., nod=10. if poor else 0.)
    k = P(b, pel=g(.22, 0, .47), fR=g(-.18, -.13, .05), pR=60., fL=g(-.18, .13, .05), pL=60., kz=-.1, lean=44., nod=-4.)
    cut = P(k, lean=50., hR=g(.44, -.05, -.20), hL=g(.40, .15, -.20), wdir=g(.70, .25, -.65), wup=g(-.65, 0, -.70), draw=0.)
    saw = P(cut, lean=45., twist=-7., hR=g(.27, -.14, -.18), hL=g(.42, .15, -.18))
    lift = P(k, lean=24., nod=6., hR=g(.27, -.20, -.20), hL=g(.34, .12, -.02), wdir=g(.80, .20, -.35), wup=g(-.35, 0, -.80), draw=1.)
    lay = P(k, lean=28., twist=20., look=12., nod=10., hR=g(.24, -.18, -.24), hL=g(.30, .28, -.28), wdir=g(.80, .20, -.35), wup=g(-.35, 0, -.80), draw=1.)
    f = loop((0, cut), (.13, saw), (.27, P(cut, lean=51.)), (.50, lift), (.66, P(lay, lean=32.)), (.78, P(lay, draw=0., hL=g(.34, .26, -.20))), (.93, P(mix(lay, cut, .7), draw=0.)))
    make = lambda t: person_mesh(name, WEAR[name], f(t), dict(tool=knife, load=[cut_meat]))
    ms = Cycle(make(t) for t in WORK); ms.f = lambda i: make((WORK[int(i)] + [*WORK, 1.][int(i) + 1]) / 2)
    return [("carve", ms)], dict(stride=1.)

EATEN = [n for n, w in wild.WILDS.items() if n not in ("wolf", "lion", "tiger", "panther")] + ["sheep", "cow"]
def carcass(name):
    """The fallen animal in four steps: opened, half cut up, mostly ribs, and bones on a flat hide."""
    maker = units_or_wild(name)[0]; out = []
    for step in range(4):
        die = dict(maker(name)[0])["die"]; m = die.again(1.) if getattr(die, "again", None) else die[-1]
        v = m.v[0]; lo, hi = v.min(0), v.max(0); mid, half = (lo + hi) / 2, (hi - lo) / 2; top = hi[2] - max(lo[2], 0); low = max(lo[2], 0.)
        bird = name in ("ostrich", "turkey"); hide = np.array(m.c[0]).mean(0)
        # The trunk sinks in, least at shoulders and haunches; head and legs stay as they fell.
        k, ends = (.92, .66, .34, .12)[step], (1., .86, .52, .20)[step]
        u = np.abs((v[:, 0] - mid[0]) / half[0]); v[:, 2] = low + (v[:, 2] - low) * lerp(k, ends, smooth((u - .35) / .6)); m.v[0] = v
        m.xf = None; m.begin(None); flat = lambda x, y, z: V(mid[0] + x * half[0], mid[1] + y * half[1], low + z * top)
        # The hide, turned inside out towards the belly and the back.
        w = (.0, .55, .95, 1.05)[step]
        if w and not bird:
            for s, c in ((-1, FAT), (1, tuple(hide * .9))): m.loft([[flat(x, s * (.55 + w * q * (1 - .35 * abs(x) ** 3) * (1 + .12 * np.sin(x * 9 + s))), .05 + .10 * (1 - q) + .03 * np.sin(x * 7 + q * 4)) for x in np.linspace(-.80, .78, 12)] for q in (0, .35, .7, 1)], c, "skin" if s < 0 else "wool", cap=False, closed=False)
        size = (.50, .74, .70, .0)[step]; high = (1.02, .90, .52, .0)[step]
        if size: m.ball(flat(-.04, -.04, high * .5), V(half[0] * size, half[1] * (.66, .84, .74)[step], top * high * .52), lambda i, j: FLESH if (int(i * 9) + int(j * 12)) % 4 else DARKFLESH, "skin", np.eye(3), 18, 10)
        if step == 0:    # the cut edges of the hide
            m.tube([flat(-.04 + .50 * np.cos(a), -.04 + .62 * np.sin(a), .86 + .05 * np.sin(3 * a)) for a in np.linspace(0, 2 * np.pi, 25)], half[1] * .09, FAT, "skin", n=7, cap=False)
        else:
            m.ball(flat(-.62, .0, (.44, .30, .10)[step - 1]), V(half[0] * .24, half[1] * (.70, .55, .34)[step - 1], top * (.44, .30, .12)[step - 1]), FLESH if step < 3 else DARKFLESH, "skin", np.eye(3), 12, 8)
            m.tube([flat(x, .62, .30 + .05 * np.cos(x * 3)) for x in np.linspace(-.80, .86, 15)], [half[1] * (.10 if i % 2 else .14) for i in range(15)], BONE, "horn", n=7)
        n = (3, 5, 6, 6)[step]; h = (1.04, .96, .88, .74)[step]
        for i in range(n):
            x = lerp(-.18, .62, i / 5) + (.10 if step == 0 else 0); a = np.linspace(.15, (2.0, 2.4, 2.65, 2.5)[step] - .25 * (i % 2) * (step == 3), 10); wy = .66 - .10 * abs(x - .2)
            if step == 0: a = np.linspace(1.1, 2.1, 6)
            m.tube([flat(x + .05 * np.cos(q), np.cos(q) * wy, .05 + np.sin(q) * h * (1 - .10 * abs(i - 2.5) / 2.5)) for q in a], half[0] * .030, BONE, "horn", side=(1, 0, 0), n=7)
        out.append(m)
    return [("carcass", out)], dict(stride=1.)

def units_or_wild(n): return ALL[n] if n in ALL else wild.RECIPES[n]
def herd(n):     # `card_of` counts other riders once specials.py is loaded
    f, row = {"sheep": ("mameluke_mount+sheep_mount", 1), "cow": ("cow_mount", 0)}[n]; t = n + "_mount"
    return lambda tags: (lambda: {t: (stage.load_paint(os.path.join(PAINT, f + ".png")), ref_of(t), row, MOUNT_CARD, scale_of(t))})
MORE = {**{n: carving for n in FOLK}, **{n: carcass for n in EATEN}}

if __name__ == "__main__":
    out, *names = sys.argv[sys.argv.index("--") + 1:]; stage.RAW = os.path.abspath(out)
    for n in names or MORE: render(n, MORE[n], *units_or_wild(n)[1:], paint=paintings if n in FOLK else herd(n) if n in ALL else wild.worn(n))
