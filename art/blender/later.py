"""A ruler on foot, a man with a powder keg and a siege tower. Made and painted like the figures of specials.py:

  Blender -b -P later.py -- OUT [NAME...]"""
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from specials import *
from engines import OAK, PALE, HIDE, ROPE, wheel, pennant

# --- The king ------------------------------------------------------------------------------------------------------

ERMINE = lambda i, j: NIGHT if (int(i * 5) * 3 + int(j * 15)) % 5 == 0 else (.68, .64, .56)
def crown(m, h, R, s, cover, J):
    p = at_head(h, R, s); m.turned(h + R @ V(-.004, 0, .045) * s, R, [(.100, -.012), (.110, -.010), (.112, .030), (.104, .032), (.096, .020)], GOLD, "gold", 20)
    m.ball(p(-.004, 0, .085), V(.082, .076, .050) * s, (.34, .03, .03), "cloth", R, 12, 7)
    for i in range(8): a = i * np.pi / 4; q = lambda r, z: p(-.004 + r * np.cos(a), r * np.sin(a), z); m.tube([q(.106, .060), q(.112, .098), q(.116, .125)], [(.024, .008), (.014, .007), (.004, .004)], GOLD, "gold", side=R @ V(-np.sin(a), np.cos(a), 0), n=6); m.ball(q(.117, .128), .012, GOLD, "gold", n=6, k=4)
def collar_(m, J):
    """The ermine over the shoulders, and the chain on it."""
    C = J["C"]; m.tube([J["neck"] + C @ V(-.01, 0, z) for z in (.035, -.01, -.075, -.145, -.150)], [(.085, .090), (.125, .115), (.225, .155), (.275, .180), (.260, .165)], ERMINE, "hair", side=C @ V(0, 1, 0), n=20)
    m.tube([J["chest"] + C @ V(.155 * np.cos(a) + .02, .165 * np.sin(a), .055 - .075 * max(0, np.cos(a))) for a in np.linspace(-1.4, 1.4, 11)], .015, GOLD, "gold", n=6); m.ball(J["chest"] + C @ V(.182, 0, -.045), V(.014, .034, .034), GOLD, "gold", C, 8, 5)
def sceptre(m, at, W, J): shaft(m, at, W, -.40, .44, .015, GOLD); m.ball(at + W @ V(.47, 0, 0), .042, GOLD, "gold", n=10, k=7); m.box(at + W @ V(.545, 0, 0), (.09, .024, .024), GOLD, "gold", W); m.box(at + W @ V(.55, 0, 0), (.024, .024, .085), GOLD, "gold", W)
def border(t, j): return GOLD if t > .90 or min(j, 1 - j) < .05 else (.52, .46, .36)
WEAR.update({
    "king": dict(top=(.52, .46, .36), sleeve=(.52, .46, .36), cuff=.9, skirt=(.09, border, "cloth", .175), flare=.22, belt=GOLD, pouch=False, boots=(.20, .06, .03), hair=(.34, .31, .28), beard=1.5, bulk=1.06, pad=.012, hat=[crown], extra=[cape(T, 1.16, width=.27), collar_], tool=sceptre),
    "petard": dict(top=T, sleeve=LINEN, cuff=.55, skirt=(.58, T, "cloth", .170), belt=DARK, legs=(.20, .14, .09), hat=[coif((.30, .18, .09), "leather")], beard=.8, bulk=1.10, arm=1.08),
})
def king(name):
    b = P(FREE, hR=g(.25, -.28, -.14), grip=0., wdir=g(.26, -.16, .95), wup=g(.95, 0, -.26), hL=g(.20, .20, -.20), lean=1., fly=.14)
    clips, info = on_foot(name, WEAR[name], b, [b], 1.20, (.06, .25), False, .07)
    die = Cycle(person_mesh(name, WEAR[name], p) for p in fall(b, topple=True)); die.again = dict(clips)["die"].again      # no kneeling in a robe down to the ground
    return [clips[0], clips[1], ("die", die)], info

# --- The petard ----------------------------------------------------------------------------------------------------

def keg(m, J):
    """Held before the chest in both arms; `draw` is how far its fuse has burnt down."""
    C, d = J["C"], J["pose"]["draw"]; c = (J["R"] + J["L"]) / 2 + C @ V(.035, 0, .07); y = C @ V(0, 1, 0); a = np.linspace(-1, 1, 9)
    m.tube([c + y * .27 * u for u in a], [.165 + .050 * np.sqrt(1 - .8 * u * u) for u in a], (.30, .17, .08), "wood", side=C @ V(1, 0, 0), n=18)
    for u in (-.86, -.40, .40, .86): m.tube([c + y * (.27 * u + e) for e in (-.020, .020)], .172 + .050 * np.sqrt(1 - .8 * u * u), (.10, .10, .11), "steel", side=C @ V(1, 0, 0), n=18)
    for s in (-1, 1): m.tube([c + y * s * .262, c + y * s * .274], .145, (.40, .26, .13), "wood", side=C @ V(1, 0, 0), n=16)
    L = .20 * (1 - .75 * d); q = c + C @ V(.02, 0, .205); m.tube([q, q + C @ V(.03, .02, L * .5), q + C @ V(.08, .05, L)], .013, ROPE, "straw", n=6); m.ball(q + C @ V(.08, .05, L), .026 + .03 * d, (1., .55, .10), "gold", n=8, k=6)
def petard(name):
    b = P(FREE, hR=g(.34, -.17, -.17), hL=g(.34, .17, -.17), lean=-3., draw=0.); w = {**WEAR[name], "load": [keg]}
    st = dict(fR=g(-.22, -.13, 0), fL=g(.24, .13, 0)); rd = P(b, **st, pel=g(0, 0, .91), lean=6.)
    back = P(rd, pel=g(-.10, 0, .88), lean=-14., nod=10., hR=g(.27, -.17, .02), hL=g(.27, .17, .02), draw=.5)
    slam = P(rd, pel=g(.20, 0, .76), fL=g(.44, .13, 0), lean=46., nod=-16., hR=g(.46, -.17, -.10), hL=g(.46, .17, -.10), draw=1.)
    return on_foot(name, w, b, [play([(0, rd), (.24, back), (.32, back), (.43, slam), (.58, P(slam, lean=49.)), (1.0, rd)], t) for t in STRIKE], 1.45, (0, 0), True, .10)

# --- The siege tower -----------------------------------------------------------------------------------------------

def siege_tower(m, roll_=0., bridge=0., sway=0., wreck=0.):
    """Three floors on four wheels under planks and raw hides; `bridge` 1 lies level on the enemy's wall."""
    k = wreck; r = .42; H = 4.1; half = lambda z: lerp(.92, .66, (z - .6) / (H - .6))      # narrower towards the top
    for x in (-.78, .78):
        for y in (-.90, .90): m.xf = (roll(-np.sign(y) * 70 * k), V(x * .12 * k, y * .45 * k, .05 * k)) if k else None; wheel(m, (x, y, r), r, roll_, .15)
    sink = smooth(k); m.xf = (roll(13 * sink) @ pitch(-9 * sink), V(-.15 * sink, 0, -.50 * sink)) if k else None
    Z = lambda z: .5 + (z - .5) * (1 - .55 * sink) if k else z      # a wreck has fallen in on itself
    lean_ = lambda i: k * .10 * np.sin(i * 2.7)
    for s in (-1, 1): m.beam((-1.12, s * .74, .52), (1.12, s * .74, .52), .17, OAK, "wood"); m.beam((s * .95, -.86, .52), (s * .95, .86, .52), .16, OAK, "wood")
    for i, (a, c) in enumerate(((-1, -1), (1, -1), (1, 1), (-1, 1))): m.beam((a * half(.6), c * half(.6) * .86, .55), (a * half(H) + lean_(i), c * half(H) * .86 + lean_(i + 4), Z(H)), .13, OAK, "wood", up=(0, 1, 0))
    def side(z, u, face, out=0.):      # a point on one of the four walls, `u` from -1 to 1 along it
        h, w = half(z) + out, half(z) * .86 + out; e = lean_(z * 3) * max(0, z - 1.5) / 3
        return {"back": V(-h + e, u * w, Z(z)), "front": V(h + e, u * w, Z(z)), "right": V(u * h + e, -w, Z(z)), "left": V(u * h + e, w, Z(z))}[face]
    for f in ("back", "front", "right", "left"):
        for i in range(11):
            z = .74 + .30 * i
            if k > .5 and i * 7 % 4 == {"back": 0, "front": 1, "right": 2, "left": 3}[f]: continue
            if f == "front" and 2.55 < z < 3.55:      # the door behind the bridge
                for a, b in ((-1, -.62), (.62, 1)): m.beam(side(z, a, f), side(z, b, f), .045, PALE, "wood", .285)
                continue
            m.beam(side(z, -1, f), side(z, 1, f), .05, tuple(np.array(PALE) * (.72 + .28 * abs(np.sin(i * 1.9 + len(f))))), "wood", .285)
        for z in (.66, 1.75, 2.85, 3.95): m.beam(side(z, -1.04, f, .03), side(z, 1.04, f, .03), .085, OAK, "wood", .10)
        # Raw hides and cloth hang over the planks.
        if f != "front":
            for i, (u, z0, z1, c) in enumerate(((-.48, 3.85, 2.30, T), (.46, 3.80, 2.65, HIDE), (-.45, 2.05, .95, HIDE), (.48, 2.30, 1.05, (.27, .18, .11)))):
                if k > .5 and i % 2: continue
                m.loft([[side(lerp(z0, z1, t) + .05 * np.sin(q * 4 + i) * t, u + q * .40, f, .065 + .015 * np.sin(q * 6 + t * 4)) for q in np.linspace(-1, 1, 7)] for t in np.linspace(0, 1, 7)], c, "cloth" if c is T else "leather", cap=False, closed=False)
        else:
            for u in (-.42, .42): m.loft([[side(lerp(2.25, .95, t), u + q * .34, f, .065 + .015 * np.sin(q * 6 + t * 4)) for q in np.linspace(-1, 1, 7)] for t in np.linspace(0, 1, 7)], HIDE, "leather", cap=False, closed=False)
    x, y = half(H), half(H) * .86
    if k < .7:
        m.box((0, 0, Z(H) - .10), (2 * x, 2 * y, .07), PALE, "wood")
        for f in ("back", "front", "right", "left"):      # a parapet with gaps
            for u in (-.78, 0, .78): p = side(H, u, f); m.box(p + V(0, 0, .17), (.07, .34, .42) if f in ("back", "front") else (.38, .07, .42), PALE, "wood")
        pennant(m, V(-x, y, Z(H) + .2), sway, .62); pennant(m, V(-x, -y, Z(H) + .2), sway + 1.5, .62)
    # The bridge turns on the sill of the door, held by two ropes.
    z = 2.58; h = V(half(z) + .07, 0, Z(z)); a = np.radians(lerp(86, -3, bridge) - 50 * k); d = V(np.cos(a), 0, np.sin(a)); L = 1.28 * (1 - .3 * sink)
    for i in range(5): u = -.44 + .22 * i; m.beam(h + V(0, u, 0), h + V(0, u, 0) + d * L, .205, tuple(np.array(PALE) * (.85 + .2 * np.sin(i * 2.2))), "wood", .06, up=V(-d[2], 0, d[0]))
    for t in (.15, .55, .95): m.beam(h + V(0, -.56, 0) + d * L * t, h + V(0, .56, 0) + d * L * t, .09, OAK, "wood", .09)
    if k < .5:
        for s in (-1, 1): m.tube([h + V(0, s * .52, 0) + d * L * .95, V(half(3.9), s * .50, Z(3.9))], .020, ROPE, "straw", n=6)
    m.xf = None
@remembers
def tower_(roll_=0., bridge=0., sway=0., wreck=0.): m = Mesh(); m.begin(None); siege_tower(m, roll_, bridge, sway, wreck); return m
def rolling(name):
    turn = 2 * np.pi * .42 / 8; die = Cycle(tower_(wreck=t) for t in (.35, .75, 1.))
    return [("idle", [tower_()]), ("walk", cycle(4, lambda t: tower_(turn * t, sway=2 * np.pi * t))), ("attack", [tower_(bridge=v, sway=i * 1.3) for i, v in enumerate((0, .12, .35, 1., 1., .92, .40))]), ("die", die)], dict(stride=turn)

LATER = {"king": (king, (3.8, 3.7, 1.25), 48, 1.0), "petard": (petard, (3.8, 3.7, 1.25), 48, 1.0), "siege_tower": (rolling, (6.2, 7.2, 2.2), 32, .85)}
if __name__ == "__main__":
    out, *names = sys.argv[sys.argv.index("--") + 1:]; stage.RAW = os.path.abspath(out)
    for name in names or LATER: render(name, *LATER[name], paint=lambda tags: dict)
