"""The animals beside sheep and cow: herds, game and hunters of people.

  Blender -b -P wild.py -- cards OUT [NAME...]        turnarounds for painting, two to a card, OUT/A+B.card.png
  Blender -b -P wild.py -- CARDS OUT [NAME...]        the sheets OUT/NAME.png and NAME.txt, wearing the painted cards in CARDS"""
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from units import *
from specials import ears_and_trunk

def sized(b, k, thin=1.0, **more):
    """The same animal `k` times as large, with `thin` of its girth."""
    o = dict(b); rings = lambda v: [(x * k, z * k, ry * k * thin, rz * k * thin) for x, z, ry, rz in v]
    o["body"] = rings(b["body"])
    for n in ("neck", "head"): o[n] = [(x * k, z * k) for x, z in b[n]]
    for n in ("neckr", "headr"): o[n] = [(x * k * thin, z * k * thin) for x, z in b[n]]
    for n in ("ears", "tail", "fore", "hind"):
        if n in b: o[n] = tuple(v * k for v in b[n])
    o["hoof"], o["past"], o["thick"] = b["hoof"] * k, b["past"] * k, b["thick"] * k * thin
    return {**o, **more}

IVORY, DARKHORN = (.72, .66, .52), (.10, .085, .07)
DEER = sized(HORSE, .66, .86, coat=(.30, .15, .065), points=(.16, .09, .05), mane=False, antlers=True, tail=(-.52, .86, .15, .034), thick=.50, hoof=.036, ears=(.58, 1.27, .030, .15), earout=True,
    neck=[(.25, .82), (.37, .97), (.49, 1.12), (.56, 1.21)], neckr=[(.085, .165), (.066, .125), (.054, .098), (.048, .075)], head=[(.53, 1.25), (.60, 1.23), (.69, 1.16), (.78, 1.08), (.82, 1.05)], headr=[(.035, .04), (.062, .078), (.048, .060), (.033, .038), (.026, .024)])
IBEX = sized(DEER, .88, 1.22, coat=(.30, .22, .14), points=(.12, .085, .06), antlers=False, thick=.52, hoof=.036, tail=(-.47, .74, .10, .030),
    spikes=[((.53, 1.13), [(0, .025, 0), (-.05, .05, .20), (-.20, .09, .36), (-.40, .13, .38), (-.52, .15, .28)], [.036, .034, .028, .018, .004], (.22, .17, .11)), ((.66, .98), [(0, .008, 0), (-.01, .006, -.08), (-.03, .004, -.15)], [.022, .018, .003], (.16, .11, .07))])
ZEBRA = like(sized(HORSE, .86, 1.06), coat=(.60, .56, .50), points=(.05, .045, .04), tail=(-.68, 1.12, .52, .026), thick=.88)
GOAT = sized(DEER, .72, 1.42, coat=(.52, .44, .34), points=(.20, .14, .09), antlers=False, thick=.42, hoof=.032, tail=(-.38, .62, .09, .030), ears=(.415, .88, .026, .13),
    spikes=[((.435, .935), [(0, .022, 0), (-.05, .04, .11), (-.14, .07, .16), (-.21, .09, .13)], [.024, .020, .013, .003], (.34, .28, .20)), ((.52, .80), [(0, .006, 0), (-.01, .005, -.07), (-.02, .003, -.13)], [.020, .015, .003], (.40, .33, .25))])
HOG = dict(
    body=[(-.66, .62, .07, .09), (-.61, .60, .17, .19), (-.42, .58, .235, .255), (-.10, .58, .255, .265), (.16, .60, .25, .275), (.36, .62, .215, .255), (.50, .62, .16, .19), (.56, .62, .07, .09)],
    neck=[(.30, .64), (.48, .66), (.62, .665)], neckr=[(.20, .24), (.165, .205), (.125, .140)],
    head=[(.56, .67), (.66, .665), (.80, .59), (.90, .53), (.93, .515)], headr=[(.11, .12), (.135, .150), (.100, .110), (.072, .074), (.066, .068)],
    fore=(.34, .13, .46, .20, .18), hind=(-.44, .13, .47, .22, .20), thick=.66, hoof=.040, past=.055, mat="coat", tail=(-.66, .70, .22, .016))
PIG = like(HOG, coat=(.58, .36, .29), points=(.50, .29, .24), ears=(.66, .78, .045, .13), earout=True)
BOAR = like(sized(HOG, 1.06), head=[(.62, .71), (.70, .70), (.88, .60), (1.03, .50), (1.07, .48)], headr=[(.11, .12), (.135, .160), (.092, .105), (.058, .062), (.052, .052)], coat=(.085, .062, .045), points=(.045, .035, .03), mat="hair", ears=(.68, .84, .036, .12), tail=(-.70, .74, .24, .020),
    body=[(-.68, .64, .07, .09), (-.63, .62, .16, .19), (-.44, .61, .215, .26), (-.10, .65, .235, .30), (.18, .70, .235, .34), (.38, .70, .205, .30), (.52, .68, .16, .21), (.60, .67, .07, .10)],
    spikes=[((.94, .55), [(0, .050, 0), (.03, .085, .02), (.02, .095, .09)], [.014, .011, .002], IVORY), *[((x, z), [(0, 0, 0), (-.06, .004, .10)], [.050, .006], (.04, .03, .025)) for x, z in ((.56, .86), (.44, .96), (.30, 1.00), (.16, .99), (.02, .95))]])
LLAMA = sized(CAMEL, .60, 1.06, coat=(.56, .46, .34), points=(.40, .30, .21), woolly=True, mat="wool", tail=(-.42, .96, .18, .050), ears=(.49, 1.43, .024, .13), thick=.52, hoof=.040,
    neck=[(.24, .90), (.35, 1.04), (.42, 1.20), (.46, 1.34)], neckr=[(.115, .17), (.092, .125), (.074, .092), (.062, .072)], head=[(.44, 1.39), (.50, 1.40), (.59, 1.36), (.67, 1.32), (.70, 1.31)], headr=[(.045, .05), (.062, .068), (.046, .050), (.036, .036), (.026, .024)])
LLAMA.pop("hump")
BUFFALO = sized(COW, 1.06, 1.05, coat=(.105, .095, .09), points=(.14, .125, .11), horns=False, udder=False, tail=(-.92, 1.28, .80, .020), ears=(.94, 1.34, .055, .20),
    spikes=[((.94, 1.43), [(0, .08, 0), (-.06, .26, .02), (-.22, .44, .06), (-.42, .48, .14), (-.54, .42, .20)], [.050, .047, .038, .022, .004], DARKHORN)])
WOLF = dict(
    body=[(-.52, .69, .05, .06), (-.47, .67, .115, .135), (-.32, .665, .135, .155), (-.08, .66, .135, .160), (.16, .655, .155, .215), (.32, .68, .145, .195), (.43, .71, .09, .12)],
    neck=[(.24, .73), (.38, .83), (.52, .92)], neckr=[(.145, .185), (.125, .160), (.085, .090)],
    head=[(.47, .93), (.55, .945), (.66, .895), (.78, .845), (.82, .83)], headr=[(.07, .07), (.096, .096), (.064, .062), (.040, .040), (.030, .028)],
    ears=(.53, 1.01, .042, .12), coat=(.27, .24, .20), points=(.34, .29, .23), tail=(-.50, .75, .44, .040), brush=1.6, mat="hair", paws=True, column=([.13, .10, .062, .050], [.052, .040, .038, .042, .042]),
    fore=(.27, .085, .55, .245, .22), hind=(-.37, .095, .57, .28, .26), thick=.72, hoof=.036, past=.055)
CAT = dict(
    body=[(-.72, .84, .06, .07), (-.67, .81, .165, .185), (-.48, .80, .205, .225), (-.16, .775, .195, .215), (.14, .77, .205, .245), (.38, .80, .195, .235), (.52, .83, .13, .155)],
    neck=[(.34, .87), (.50, .96), (.66, 1.03)], neckr=[(.180, .215), (.160, .185), (.125, .130)],
    head=[(.58, 1.04), (.68, 1.06), (.79, 1.02), (.875, .985), (.905, .97)], headr=[(.10, .10), (.150, .145), (.118, .112), (.086, .082), (.066, .058)],
    ears=(.66, 1.17, .055, .08), mat="coat", paws=True, column=([.125, .100, .075, .065], [.066, .055, .052, .056, .056]), tail=(-.70, .90, .80, .032),
    fore=(.34, .125, .66, .29, .265), hind=(-.52, .135, .68, .34, .32), thick=1.0, hoof=.056, past=.06)
def ring(m, p, q, ry, rz):
    """A collar in the owner's colour about the neck at `p`, which points to `q`."""
    d = unit(q - p); up = np.cross(d, V(0, 1, 0)); up = up * np.sign(up[2] or 1); m.tube([p + V(0, 1, 0) * np.cos(a) * ry + unit(up) * np.sin(a) * rz for a in np.linspace(0, 2 * np.pi, 15)], min(.03, ry * .30), T, "cloth", n=7, cap=False)
def collar(m, J): n, w, r = J["b"]["neck"], J["b"]["neckr"], .5; f = J["fwd"]; ring(m, f(lerp(np.array(n[1]), np.array(n[2]), r)), f(n[2]), *(lerp(np.array(w[1]), np.array(w[2]), r) * 1.06))
def manes(m, J):
    """The ruff of a male lion."""
    lump = lambda q: q * (1 + .07 * np.sin(q[:, 1:2] * 23 + q[:, 2:3] * 17))
    for (x, z), r in (((.62, 1.04), V(.13, .25, .255)), ((.50, .97), V(.17, .26, .30)), ((.37, .87), V(.18, .235, .29))): m.ball(J["fwd"]((x, z)), r, (.17, .085, .035), "hair", J["HR"], 16, 11, lump)
LION = like(CAT, coat=(.52, .33, .16), points=(.50, .33, .18), tail=(-.70, .90, .80, .026))
TIGER = like(CAT, coat=(.56, .24, .07), points=(.60, .44, .28))
JAGUAR = sized(CAT, .80, 1.05, coat=(.55, .36, .15), points=(.56, .42, .25))
BEAR = dict(
    body=[(-.84, .86, .09, .11), (-.78, .84, .25, .28), (-.55, .84, .325, .345), (-.15, .84, .335, .35), (.20, .89, .325, .365), (.45, .90, .28, .33), (.62, .90, .18, .22)],
    neck=[(.40, .95), (.62, 1.00), (.82, 1.04)], neckr=[(.27, .31), (.225, .255), (.155, .160)],
    head=[(.76, 1.05), (.86, 1.06), (1.00, .99), (1.14, .92), (1.18, .90)], headr=[(.13, .13), (.190, .185), (.125, .125), (.085, .082), (.066, .060)],
    ears=(.84, 1.19, .050, .08), coat=(.135, .075, .04), points=(.10, .06, .035), mat="hair", paws=True, column=([.155, .125, .095, .085], [.086, .076, .072, .074, .074]), tail=(-.80, .98, .10, .05),
    fore=(.42, .19, .68, .30, .26), hind=(-.58, .20, .68, .31, .28), thick=1.15, hoof=.085, past=.05)
TUSKER = like(ELEPHANT, coat=(.20, .17, .145), points=(.17, .145, .125))

# --- Birds ---------------------------------------------------------------------------------------------------------

OSTRICH = dict(body=V(.46, .30, .31), at=1.22, hip=(-.02, .13, 1.06), legs=(.54, .56), leg=.040, neck=[(.34, 1.30), (.52, 1.48), (.56, 1.76), (.56, 2.02), (.60, 2.16)], neckr=[.095, .058, .042, .038, .046], beak=.15, bill=(.42, .30, .20),
    coat=(.035, .03, .03), skin=(.52, .36, .29), tail=[(-.46, 1.28, .30, .19, 12, (.66, .62, .55))], wing=(.40, .07, .25), wingcol=(.05, .045, .04), toe=.15)
TURKEY = dict(owned=True, body=V(.30, .20, .22), at=.52, hip=(-.02, .08, .42), legs=(.20, .22), leg=.024, neck=[(.20, .60), (.29, .70), (.31, .80), (.33, .86)], neckr=[.075, .040, .030, .036], beak=.07, bill=(.50, .38, .22),
    coat=(.085, .05, .03), skin=(.42, .10, .09), tail=[(-.24, .58, .34, .30, 13, (.20, .10, .05))], wing=(.24, .075, .15), wingcol=(.15, .10, .065), toe=.09)

def bird(m, b, step=None, nod=0., turn=0., fold=0., puff=0., bob=0.):
    """A bird on two legs; `step` gives the feet, `nod` lowers the neck, `puff` spreads the tail and lifts the wings."""
    S = V(0, 0, bob); z = b["at"]; c = V(0, 0, z) + S
    m.ball(c, b["body"], b["coat"], "hair", pitch(-8), 18, 12, lambda q: q * (1 + .03 * np.sin(q[:, :1] * 31 + q[:, 2:3] * 27)))
    root = V(b["neck"][0][0], 0, b["neck"][0][1]); k = len(b["neck"]) - 1; pts = []
    for i, (x, h) in enumerate(b["neck"]): pts.append(root + S + yaw(turn * i / k) @ pitch(nod * (.45 + .55 * i / k)) @ (V(x, 0, h) - root))
    m.tube(pts, b["neckr"], lambda t, j: tuple(b["coat"] if t < .22 else b["skin"]), "skin", n=12)
    if b.get("owned"): ring(m, lerp(pts[1], pts[2], .1), pts[2], *(np.array([1.25, 1.25]) * b["neckr"][1]))
    H = yaw(turn) @ pitch(nod * 1.0); head, r = pts[-1], b["neckr"][-1]
    m.ball(head + H @ V(r * .5, 0, 0), V(r * 1.7, r * 1.15, r * 1.2), b["skin"], "skin", H, 12, 8)
    m.tube([head + H @ V(r * 1.6, 0, -r * .1), head + H @ V(r * 1.6 + b["beak"] * .6, 0, -r * .25), head + H @ V(r * 1.6 + b["beak"], 0, -r * .6)], [(r * .75, r * .45), (r * .55, r * .30), (.004, .004)], b["bill"], "horn", n=7)
    for s in (-1, 1): m.ball(head + H @ V(r * .7, s * r * 1.02, r * .35), .24 * r + .004, (.01, .01, .01), "horn", n=6, k=4)
    wl, wt, wh = b["wing"]
    for s in (-1, 1): m.ball(c + V(-.04 - .05 * puff, s * (b["body"][1] * .92 + .06 * puff), .02 - .04 * puff), V(wl, wt, wh), b["wingcol"], "hair", roll(-s * 14 * (1 + puff)) @ pitch(-10), 14, 9)
    for x, h, l, w, n, col in b["tail"]:
        for i in range(n):
            a = np.radians(lerp(38, 82, puff)) * (i / (n - 1) * 2 - 1); R = pitch(-lerp(28, 62, puff)); d = R @ V(-np.cos(a), np.sin(a), 0); o = V(x, 0, h) + S
            m.tube([o, o + d * l * .55, o + d * l * .92, o + d * l], [(.020, .010), (w * .17, .010), (w * .20, .010), (w * .08, .004)], col, "hair", side=np.cross(R @ V(0, 0, 1), d), n=7)
    feet = step or [(.05, 0, 0), (-.05, 0, 0)]
    for i, (dx, dz, bend) in enumerate(feet):
        s = -1 if i == 0 else 1; x, y, h = b["hip"]; l1, l2 = b["legs"]; top = V(x, s * y, h) + S
        foot = V(x + .04 + dx, s * y * .9, dz + .02)
        if fold: foot = V(lerp(foot[0], x + .22, fold), foot[1], lerp(foot[2], h - .45 * (l1 + l2), fold))
        knee, foot = ik(top, foot, l1, l2, V(-1, 0, .05)); q = b["leg"]
        m.tube([top + V(0, 0, .06), lerp(top, knee, .4), knee], [q * 2.8, q * 2.1, q * 1.05], b["skin"] if b["legs"][0] > .4 else b["coat"], "skin", n=10); m.tube([knee, lerp(knee, foot, .5), foot], [q * 1.05, q * .8, q], b["skin"], "skin", n=8)
        for t in (-22, 22): d = yaw(t) @ pitch(50 * bend) @ V(1, 0, 0); m.tube([foot, foot + d * b["toe"] * .6, foot + d * b["toe"]], [q * .9, q * .75, .006], b["skin"], "horn", n=6)

def strut(ph, stride, run=False):
    duty, lift = (.36, .30) if run else (.60, .14); out = []
    for o in (0, .5):
        p, reach = (ph - o) % 1, stride * duty
        if p < duty: out.append((reach * (.5 - p / duty), 0., 0.))
        else: u = (p - duty) / (1 - duty); out.append((reach * (smooth(u) - .5), lift * stride * np.sin(np.pi * u) * .7, np.sin(np.pi * min(1, u * 1.35))))
    return out

# --- Movements -----------------------------------------------------------------------------------------------------

def flying(name, b, stride):
    tall = name == "ostrich"; down = 118 if tall else 92
    def m_(low=None, **k): m = Mesh(); m.xf = low; m.begin(name + "_wild"); bird(m, b, **k); return m
    idle_ = [m_(nod=down * a, turn=u, puff=p) for a, u, p in ((0, 0, .1), (.45, 4, .1), (1, 8, 0), (.93, -6, 0), (1, -10, 0), (.45, -4, .1))]
    def go(t, run): return m_(step=strut(t, stride * (2 if run else 1), run), nod=(16 if run else 0) + (3 if tall else 7) * np.sin(4 * np.pi * t), puff=.25 if run else 0., bob=.02 * np.cos(4 * np.pi * t) * (2 if run else 1))
    side = V(0, 0, 0)
    die = [m_(nod=60 * t, fold=.8 * smooth(t), puff=.3 * t, low=(roll(-80 * smooth((t - .1) / .8)), V(0, .1 * t, lerp(0, b["body"][1] * .55 - .0, smooth(t))))) for t in np.linspace(.25, 1, 4)]
    clips = [("idle", idle_), ("walk", cycle(8, lambda t: go(t, False)))]
    if tall: clips.append(("run", cycle(8, lambda t: go(t, True))))
    return clips + [("die", die)], dict(stride=stride)

def creature(name):
    b, stride, graze, hits = WILDS[name][:4]
    if "hip" in b: return flying(name, b, stride)
    gear = GEAR.get(name, []); big = name == "elephant"; low_z = b["body"][4][2] * .82
    def m_(low=None, trunk={}, **k): m = Mesh(); m.xf = low; m.begin(name + "_wild"); beast(m, b, gear=gear + ([ears_and_trunk(**trunk)] if big else []), **k); return m
    if big: idle_ = [m_(nod=3 * s, tail=.8 * s, turn=4 * s, trunk=dict(swing=16 * s, curl=.10 * max(s, 0), flap=.5 * max(-s, 0))) for s in (0, .6, 1, .2, -1, -.5)]
    else: idle_ = [m_(nod=graze * a, tail=t, turn=u) for a, t, u in ((0, 0, 0), (.45, .3, 4), (1, .8, 6), (.94, 0, -5), (1, -.8, -8), (.45, -.3, 0))]
    def go(t, kind, k): return m_(hooves=gait(t, stride * k, kind), nod=(3 if big else 5) * np.sin(4 * np.pi * t), tail=np.sin(2 * np.pi * t), **(dict(trunk=dict(swing=12 * np.sin(2 * np.pi * t), curl=.06, flap=.25)) if big else {}))
    clips = [("idle", idle_), ("walk", cycle(8, lambda t: go(t, "walk", 1)))]
    if WILDS[name][4]: clips.append(("run", cycle(8, lambda t: go(t, "trot" if big else "gallop", 2))))
    if hits:
        # A lunge: the head goes down and back, then up and forward with the weight on the hind legs.
        rear = [(0, 0, 0), (8, -3, -.06), (14, -6, -.12), (-14, 9, .22), (-9, 6, .16), (-3, 2, .05), (0, 0, 0)]
        reach = lambda f: ([(.10 + f * 1.1, max(0, f) * .9, max(0, f) * 1.5), (.02 + f * .9, max(0, f) * .6, max(0, f)), (-.06, 0, 0), (.06, 0, 0)], 0., 0.)
        paw = b.get("paws"); k = b["body"][4][1]
        clips.append(("attack", [m_(hooves=reach(f) if paw else STAND, nod=n * (1 if paw else 1.5), tail=.5 * np.sin(i), low=(pitch(-p * (1 if paw else .4)), V(f * .5 * k, 0, abs(p) * .006 * k)), **(dict(trunk=dict(curl=.7 * max(0, f * 4), flap=.5)) if big else {})) for i, (n, p, f) in enumerate(rear)]))
    clips.append(("die", [m_(nod=20 * t, fold=.5 * smooth(t), low=(roll(-86 * smooth((t - .1) / .8)), V(0, 0, lerp(0, low_z, smooth(t))))) for t in np.linspace(.25, 1, 4)]))
    return clips, dict(stride=stride)

GEAR = {"lion": [manes], **{n: [collar] for n in ("goat", "pig", "llama", "buffalo")}}
# Figure, stride, how far it bends to graze, whether it strikes, whether it gallops; cell in metres, pixels per metre, size in the game.
WILDS = {
    "goat": (GOAT, .95, 66, 0, 0, (3.0, 2.9, 1.0), 48, 1.14), "pig": (PIG, .95, 26, 0, 0, (3.4, 2.7, 1.1), 48, .92), "turkey": (TURKEY, .42, 92, 0, 0, (2.3, 2.3, .8), 56, 1.25), "llama": (LLAMA, 1.25, 84, 0, 0, (3.4, 3.4, 1.2), 46, .95), "buffalo": (BUFFALO, 1.75, 58, 0, 0, (4.4, 3.7, 1.5), 44, .92),
    "deer": (DEER, 1.35, 78, 0, 1, (3.8, 3.6, 1.25), 46, 1.08), "ibex": (IBEX, 1.1, 74, 0, 1, (3.4, 3.2, 1.15), 46, 1.10), "zebra": (ZEBRA, 1.75, 80, 0, 1, (4.4, 3.9, 1.45), 44, .92), "ostrich": (OSTRICH, 1.5, 118, 0, 1, (4.0, 4.3, 1.3), 42, .92),
    "boar": (BOAR, 1.05, 26, 1, 1, (3.8, 3.2, 1.3), 46, 1.0), "elephant": (TUSKER, 1.9, 0, 1, 1, (7.0, 6.2, 2.5), 30, .80),
    "wolf": (WOLF, 1.05, 34, 1, 1, (3.4, 2.8, 1.1), 48, 1.16), "bear": (BEAR, 1.35, 30, 1, 1, (4.6, 3.8, 1.6), 42, .95), "lion": (LION, 1.45, 30, 1, 1, (4.6, 3.6, 1.5), 42, .95), "tiger": (TIGER, 1.45, 30, 1, 1, (4.6, 3.6, 1.5), 42, .95), "panther": (JAGUAR, 1.2, 30, 1, 1, (3.9, 3.1, 1.3), 44, 1.02),
}
RECIPES = {n: (creature, *w[5:]) for n, w in WILDS.items()}
CARD, WIDE = (3.0, 2.4, .3), {"elephant": 1.75, "turkey": .50, "ostrich": 1.14, "goat": .62, "pig": .74, "llama": .74, "deer": .90, "ibex": .80, "lion": .88, "tiger": .88, "boar": .84, "wolf": .70, "buffalo": 1.02, "bear": .92, "panther": .70}
def ref(n):
    m = Mesh(); b = WILDS[n][0]
    if "hip" in b: bird(m, b)
    else: beast(m, b, gear=[ears_and_trunk()] if n == "elephant" else GEAR.get(n, []))
    return m
def pair(n): L = list(WILDS); i = L.index(n); return L[i // 2 * 2: i // 2 * 2 + 2], i % 2

def worn(n, cards_=PAINT):
    """The painted card of an animal, laid over its figure."""
    p, row = pair(n); f = os.path.join(cards_, "+".join(p) + ".png"); r = ref(n)
    if not os.path.exists(f): print("not painted:", f)
    return lambda tags: (lambda: {n + "_wild": (stage.load_paint(f), r, row, CARD, WIDE.get(n, 1.0))} if os.path.exists(f) else {})

if __name__ == "__main__":
    cards_, out, *names = sys.argv[sys.argv.index("--") + 1:]; names = names or list(WILDS)
    if cards_ == "cards":
        os.makedirs(out, exist_ok=True)
        for p in sorted({tuple(pair(n)[0]) for n in names}): stage.cards([(ref(n), WIDE.get(n, 1.0)) for n in p], os.path.join(out, "+".join(p) + ".card.png"), CARD)
    else:
        stage.RAW = os.path.abspath(out)
        for n in names: render(n, *RECIPES[n], paint=worn(n, cards_))
