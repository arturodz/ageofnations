"""The special units of the 24 later peoples, later units of everybody, and the trade cart. Same skeletons, wardrobe parts and movements as units.py.

  Blender -b -P specials.py -- OUT [NAME...]     plain sheets, OUT/NAME.png and NAME.txt, for art/kit/paint_units.py"""
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from units import *

INDIGO, WHITE, BAMBOO, TAWNY, NIGHT = (.035, .05, .13), (.62, .59, .52), (.50, .38, .15), (.52, .30, .10), (.055, .05, .055)
DUSK, EARTH, OLIVE = (.12, .065, .04), (.30, .16, .09), (.40, .24, .13)     # skins
at_head = lambda h, R, s: lambda *q: h + R @ V(*q) * s
around = np.linspace(0, 2 * np.pi, 17)

# --- Hats ----------------------------------------------------------------------------------------------------------

def beret(m, h, R, s, cover, J):
    m.turned(h + R @ V(-.01, .01, .055) * s, R @ roll(-10), [(.10, -.015), (.165, .0), (.17, .02), (.12, .055), (.02, .065)], NIGHT, "wool", 20)
    p = at_head(h, R, s)
    for i, c in enumerate((TEAM, WHITE, TEAM)): m.tube([p(-.06, .09, .08), p(-.12, .13 + .03 * i, .20), p(-.24, .13 + .05 * i, .20 - .03 * i), p(-.33, .12 + .06 * i, .10 - .04 * i)], [(.010, .010), (.032, .012), (.036, .012), (.006, .004)], c, "hair", n=7)
def tall_felt(m, h, R, s, cover, J):
    p = at_head(h, R, s); m.tube([p(0, 0, .03), p(0, 0, .16), p(-.02, 0, .27), p(-.08, 0, .32), p(-.15, 0, .24), p(-.17, 0, .08), p(-.17, 0, -.10)], [(.100, .108), (.092, .095), (.090, .080), (.085, .050), (.085, .028), (.090, .018), (.095, .010)], WHITE, "wool", side=R @ V(0, 1, 0), n=16)
    m.tube([p(.105 * np.cos(a), .100 * np.sin(a), .035) for a in around], .018, GOLD, "gold", n=6, cap=False)
def veil(m, h, R, s, cover, J):
    turban(INDIGO)(m, h, R, s, cover, J); m.ball(h + R @ V(.012, 0, -.075) * s, V(.098, .086, .062) * s, INDIGO, "cloth", R, 14, 8)
    m.tube([h + R @ V(-.01, 0, -.08) * s, J["neck"] + J["C"] @ V(0, 0, .02), J["neck"] + J["C"] @ V(0, 0, -.07)], [(.085, .09), (.105, .10), (.18, .125)], INDIGO, "cloth", side=J["C"] @ V(0, 1, 0), n=16)
def leaf_hat(m, h, R, s, cover, J): m.turned(h + R @ V(-.005, 0, .05) * s, R @ pitch(-4), [(.17, -.045), (.20, -.05), (.198, -.042), (.10, .035), (.012, .105), (.002, .11)], STRAW, "straw", 24)
SPOTS = lambda i, j: NIGHT if (int(i * 9) * 5 + int(j * 14) * 3) % 7 < 2 else TAWNY
def jaguar_head(m, h, R, s, cover, J):
    cover(-.85, TAWNY, "hair", 1.24, front=.40); p = at_head(h, R, s)
    m.ball(p(.03, 0, .13), V(.125, .095, .075) * s, SPOTS, "hair", R, 14, 9); m.ball(p(.14, 0, .105), V(.065, .060, .042) * s, (.60, .48, .30), "hair", R, 10, 7); m.ball(p(.197, 0, .122), V(.018, .026, .016) * s, NIGHT, "leather", R, 7, 5)
    for k in (-1, 1):
        m.ball(p(-.02, k * .075, .195), V(.018, .030, .034) * s, TAWNY, "hair", R, 8, 6); m.ball(p(.095, k * .050, .155), V(.018, .015, .014) * s, NIGHT, "horn", R, 6, 4)
        m.tube([p(.16, k * .035, .075), p(.165, k * .035, .035)], [.010, .002], (.75, .70, .55), "horn", n=5)
def mane(m, h, R, s, cover, J):
    p = at_head(h, R, s); m.tube([p(.02 + .10 * np.cos(a), .105 * np.sin(a), .07 + .02 * np.cos(a)) for a in around], .018, TEAM, "cloth", n=6, cap=False)
    for i in range(13): a = .75 + i * .4; m.tube([p(.085 * np.cos(a), .085 * np.sin(a), .07), p(.135 * np.cos(a), .135 * np.sin(a), .17), p(.18 * np.cos(a), .18 * np.sin(a), .20)], [.026, .022, .003], (.26, .13, .045), "hair", n=6)
def feather_helm(m, h, R, s, cover, J):
    m.turned(h + R @ V(-.004, 0, .02) * s, R, [(.108, -.02), (.112, .01), (.100, .06), (.065, .11), (.01, .13)], (.42, .28, .10), "straw", 18); p = at_head(h, R, s)
    m.tube([p(.112 * np.cos(a), .108 * np.sin(a), .025) for a in around], .018, TEAM, "cloth", n=6, cap=False)
    for k in (-1, 0, 1): m.tube([p(.10, k * .02, .05), p(.12, k * .05, .17), p(.10, k * .09, .29)], [(.008, .006), (.024, .006), (.004, .003)], (TEAM, WHITE)[k == 0], "hair", side=R @ V(0, 1, 0), n=6)
def tail_helm(col=STEEL, plume=None):
    """Round skull, peak, and a lobster tail over the neck."""
    def f(m, h, R, s, cover, J):
        cone_helm(col, "steel", plume, (col, "steel"), .17)(m, h, R, s, cover, J); m.turned(h + R @ V(.035, 0, .035) * s, R @ pitch(10), [(.09, .008), (.145, -.004), (.143, .006), (.09, .016)], col, "steel", 18)
    return f
def eagle_head(m, h, R, s, cover, J):
    """An eagle's head of white feathers; the face looks out of the open beak."""
    cover(-.85, WHITE, "hair", 1.24, front=.40); p = at_head(h, R, s)
    m.ball(p(.02, 0, .135), V(.125, .088, .075) * s, WHITE, "hair", R, 14, 9); m.tube([p(.10, 0, .150), p(.175, 0, .150), p(.235, 0, .115), p(.245, 0, .045)], [(.058, .050), (.042, .042), (.026, .030), (.004, .004)], (.72, .44, .08), "horn", side=R @ V(0, 1, 0), n=10)
    m.tube([p(.06, 0, -.125), p(.13, 0, -.118), p(.175, 0, -.100)], [(.060, .018), (.040, .016), (.006, .005)], (.72, .44, .08), "horn", side=R @ V(0, 1, 0), n=8)
    for k in (-1, 1): m.ball(p(.095, k * .066, .155), V(.020, .014, .018) * s, NIGHT, "horn", R, 7, 5)
    for i, a in enumerate((-.7, -.35, 0, .35, .7)): d = R @ unit(V(-1, np.sin(a) * .7, .42)); o = p(-.06, np.sin(a) * .07, .15); m.tube([o, o + d * .12, o + d * .22, o + d * .28], [(.012, .008), (.034, .008), (.030, .007), (.004, .003)], (.16, .09, .05) if i % 2 else WHITE, "hair", side=R @ V(0, 1, 0), n=6)
def nomad_hat(m, h, R, s, cover, J):
    """A tall pointed cap of felt with a thick brim of fur."""
    p = at_head(h, R, s); m.tube([p(0, 0, .05), p(-.005, 0, .13), p(-.02, 0, .22), p(-.05, 0, .29)], [(.095, .100), (.082, .086), (.045, .048), (.008, .008)], T, "wool", side=R @ V(0, 1, 0), n=14)
    m.tube([p(.115 * np.cos(a) - .005, .108 * np.sin(a), .055 - .015 * np.cos(a)) for a in around], .046, (.15, .085, .04), "hair", n=9, cap=False)
    m.tube([p(-.09, 0, .03), p(-.115, 0, -.05), p(-.115, 0, -.13)], [(.085, .035), (.085, .030), (.050, .012)], (.15, .085, .04), "hair", side=R @ V(0, 1, 0), n=10)

# --- Arms and clothes ----------------------------------------------------------------------------------------------

def board(pts, face, k=1.0, badge=(), rim=IRON):
    """A shield cut to an outline in metres, held in the left hand; `badge` is painted on it."""
    P_ = np.array(pts, float) * k
    def f(m, at, J):
        n = unit(J["C"] @ V(.55, .83, .05)); x = unit(np.cross(n, V(0, 0, 1))); R = np.stack([x, n, np.cross(x, n)], 1); c = at + n * .05
        m.plate(P_ * 1.06, .022, rim, "leather", c, R); m.plate(P_, .040, face, "wood", c + n * .006, R)
        for q, col in badge: m.plate(np.array(q, float) * k, .014, col, "cloth", c + n * .030, R)
    return f
HEATER = [(-.24, .30), (0, .33), (.24, .30), (.24, .02), (.15, -.22), (0, -.38), (-.15, -.22), (-.24, .02)]
KITE = [(-.17, .36), (0, .42), (.17, .36), (.21, .18), (.16, -.12), (0, -.56), (-.16, -.12), (-.21, .18)]
HEART = [(0, .22), (.12, .31), (.26, .24), (.27, .02), (.15, -.24), (0, -.35), (-.15, -.24), (-.27, .02), (-.26, .24), (-.12, .31)]
HIDE_ = [(-.20, .36), (.20, .36), (.24, 0), (.20, -.36), (-.20, -.36), (-.24, 0)]
SQUARE = [(-.21, .24), (.21, .24), (.21, -.24), (-.21, -.24)]
bar = lambda w, h: [(-w, h), (w, h), (w, -h), (-w, -h)]
def lance(L, back, flag=0.):
    def f(m, at, W, J):
        spear(L, back)(m, at, W, J)
        if flag:
            a, d = at + W @ V(L - back - .06, 0, 0), W[:, 0]; side = unit(V(-1, .12 * J["pose"]["sway"], -.12))
            m.loft([[a - d * z * .20 + side * flag * t * (1 - .35 * abs(z - .5)) + V(0, .04 * np.sin(6 * t + J["pose"]["sway"] * 2), 0) for z in np.linspace(0, 1, 5)] for t in np.linspace(0, 1, 9)], TEAM, "cloth", cap=False, closed=False)
    return f
def musket(m, at, W, J):
    p = lambda *q: at + W @ V(*q)
    m.tube([p(-.34, 0, -.075), p(-.18, 0, -.035), p(-.02, 0, .0), p(.55, 0, .012)], [(.020, .055), (.022, .040), (.022, .028), (.016, .018)], (.22, .10, .045), "wood", side=W @ V(0, 1, 0), n=8)
    m.tube([p(-.03, 0, .035), p(.95, 0, .035)], [.019, .015], IRON, "steel", n=9)
    for x in (.12, .38, .62): m.tube([p(x - .012, 0, .028), p(x + .012, 0, .028)], .027, GOLD, "gold", n=8)
    m.tube([p(.02, -.025, .03), p(.0, -.03, .10), p(.05, -.03, .115)], .008, IRON, "steel", n=5)
def handgun(m, at, W, J):
    """A short iron tube on a long pole, which goes back under the arm."""
    p = lambda *q: at + W @ V(*q)
    m.tube([p(-.66, 0, 0), p(-.1, 0, 0), p(.46, 0, 0)], [.020, .023, .027], WOODC, "wood", n=8)
    m.tube([p(.34, 0, .012), p(.38, 0, .012), p(.60, 0, .012), p(.88, 0, .012), p(.89, 0, .012), p(.94, 0, .012)], [.044, .050, .044, .042, .056, .056], (.20, .20, .22), "steel", n=12)
    for x in (.40, .62): m.tube([p(x - .018, 0, .010), p(x + .018, 0, .010)], .056, IRON, "steel", n=10)
    m.ball(p(.935, 0, .012), .032, (.01, .01, .01), "wood", W, 8, 5)
def glass_spear(m, at, W, J):
    """A short spear whose broad wooden blade is edged with black glass."""
    shaft(m, at, W, -.62, .72, .017); c = at + W @ V(.70, 0, 0); m.plate([(0, -.03), (.10, -.070), (.30, -.050), (.44, 0), (.30, .050), (.10, .070), (0, .03)], .030, (.34, .20, .09), "wood", c, W)
    for k in (-1, 1):
        for i in range(4): m.plate([(-.040, 0), (.040, 0), (.018, .034 * k), (-.022, .034 * k)], .014, (.03, .03, .035), "steel", c + W @ V(.10 + .078 * i, 0, k * (.066 - .010 * i)), W)
def kontos(m, at, W, J):
    """A lance for both hands, longer than any other, with a horse's tail under the blade; `draw` is how far it slides back."""
    back = 1.35 + J["pose"]["draw"]; lance(4.3, back)(m, at, W, J); a = at + W @ V(4.21 - back, 0, 0); d = W[:, 0]; side = unit(V(-.35, .15 * J["pose"]["sway"], -1)); m.tube([a, a + side * .10, a + side * .24 - d * .03, a + side * .36 - d * .06], [.020, .045, .038, .006], T, "hair", n=8)
def feather_shield(face, r=.28, rim=(.55, .42, .20), fringe=(WHITE, (.16, .09, .05))):
    """A round shield with long feathers hanging from its lower rim."""
    def f(m, at, J):
        round_shield(face, r, rim)(m, at, J); n = unit(J["C"] @ V(.55, .83, .05)); x = unit(np.cross(V(0, 0, 1), n)); up = np.cross(n, x)
        for i, a in enumerate(np.linspace(-.95, .95, 7)): o = at + n * .045 + (x * np.sin(a) - up * np.cos(a)) * r * .92; d = unit(-up + x * .30 * np.sin(a)); m.tube([o, o + d * .09, o + d * .18, o + d * .23], [(.016, .006), (.034, .006), (.030, .006), (.005, .003)], fringe[i % 2], "hair", side=x, n=6)
    return f
def club(m, at, W, J):
    """A flat club edged with black glass."""
    m.tube([at + W @ V(-.12, 0, 0), at + W @ V(.12, 0, 0)], .020, WOODC, "wood", n=7); m.box(at + W @ V(.38, 0, 0), (.54, .030, .095), (.34, .20, .09), "wood", W)
    for i in range(6):
        for k in (-1, 1): m.plate([(-.036, 0), (.036, 0), (.022, .036 * k), (-.022, .036 * k)], .012, (.03, .03, .035), "steel", at + W @ V(.17 + .084 * i, 0, .047 * k), W)
def urumi(m, at, W, J):
    """A sword of long springy ribbons: `draw` 0 trails over the ground, 1 whips straight out."""
    d, x, y = J["pose"]["draw"], W[:, 0], unit(J["C"] @ V(0, 1, 0))
    m.tube([at - x * .06, at + x * .07], .020, GOLD, "gold", n=7); m.ball(at + x * .07, .032, GOLD, "gold", n=7, k=5)
    for j in (-1, 0, 1):
        pts = []
        for t in np.linspace(0, 1, 15):
            q = at + x * (.08 + 1.45 * t * (.4 + d)) + y * (.10 * j * t + .13 * (1 - .6 * d) * np.sin(7 * t + j)) - V(0, 0, 1) * (1 - d) * 1.1 * t ** 1.3 + W[:, 2] * .10 * np.sin(9 * t + 2 * j) * t
            q[2] = max(q[2], .04); pts.append(q)
        m.tube(pts, [(.004, .016 * (1 - .5 * t)) for t in np.linspace(0, 1, 15)], STEEL, "steel", side=y, n=5)
def sling(m, at, W, J):
    c = at + W @ V(.62, 0, 0)
    for k in (-1, 1): m.tube([at, at + W @ V(.3, .035 * k, 0), c + W @ V(0, .03 * k, 0)], .007, LINEN, "cloth", n=5)
    m.ball(c, V(.055, .045, .030), BROWN, "leather", W, 8, 5)
    if J["pose"]["load"] > .5: m.ball(c, .038, (.36, .34, .31), "horn", W, 8, 6)
def javelins(m, J):
    C = J["C"]
    for i in range(3): a, b = J["chest"] + C @ V(-.17, .14 - .05 * i, -.42), J["chest"] + C @ V(-.19, -.02 - .07 * i, .62); m.tube([a, b], .012, WOODC, "wood", n=6); m.tube([b, b + unit(b - a) * .14], [.022, .002], STEEL, "steel", n=5)
def wings(m, J):
    """Two tall frames of eagle feathers that bow forward over the head."""
    C, c = J["C"], J["chest"]
    for k in (-1, 1):
        path = curve([c + C @ V(*q) for q in ((-.19, k * .13, -.25), (-.25, k * .17, .15), (-.31, k * .21, .55), (-.24, k * .25, .88), (-.04, k * .28, 1.02))], 6, .3)
        m.tube(path, .018, (.30, .06, .04), "wood", n=7)
        for i in range(2, len(path)):
            t = unit(path[min(i + 1, len(path) - 1)] - path[i - 1]); out = unit(np.cross(t, C @ V(0, 1, 0))); out = out if out @ (C @ V(-1, 0, .3)) > 0 else -out; d = unit(out + t * .55)
            m.tube([path[i], path[i] + d * .13, path[i] + d * .27], [(.010, .005), (.030, .006), (.006, .003)], lambda u, j: WHITE if u < .7 else (.10, .07, .05), "hair", side=t, n=6)
pelt = cape(SPOTS, .55, "hair", .20)
def plaid(m, J):
    C, c, pad = J["C"], J["chest"], J["pad"]
    m.tube([c + C @ V(*q) for q in ((-.15, -.10, -.22), (-.15, .10, .10), (-.03, .19, .20), (.13 + pad, .10, .08), (.15 + pad, -.06, -.14), (.08, -.17, -.26))], [(.085, .018)] * 6, lambda i, j: (.24, .10, .06) if int(i * 12) % 2 else (.13, .16, .09), "wool", side=C @ V(0, .5, -.8), n=8)
def ring_(col, mat, r, w=(.13, .16), z=.20): return lambda m, J: m.tube([J["chest"] + J["C"] @ V(w[0] * np.cos(a), w[1] * np.sin(a), z) for a in around], r, col, mat, n=8, cap=False)
def headband(m, h, R, s, c, J): m.tube([at_head(h, R, s)(.098 * np.cos(a), .086 * np.sin(a), .06) for a in around], .015, TEAM, "cloth", n=6, cap=False)
def breastplate(m, J): m.ball(J["chest"] + J["C"] @ V(0, 0, -.02), V(.165, .185, .24) * J["bulk"], STEEL, "steel", J["C"], 18, 10, lambda q: np.stack([q[:, 0] * (1 + .10 * (q[:, 0] > 0)), q[:, 1], np.clip(q[:, 2], -.8, .75)], 1))
def straps(m, J):
    for k in (-1, 1): m.tube([J["chest"] + J["C"] @ V(*q) for q in ((-.10, k * .13, .20), (.12 + J["pad"], k * .08, .12), (.145 + J["pad"], -k * .05, -.06), (.12, -k * .13, -.20))], (.028, .010), DARK, "leather", side=J["C"] @ V(0, .7, .7), n=6)
def crosses(m, J):
    for q in ((.012, .05, .22), (.012, .17, .05)): m.box(J["chest"] + J["C"] @ V(.142 + J["pad"], 0, -.02), q, GOLD, "cloth", J["C"])
def skull(col, lo=.05, front=.28): return lambda m, h, R, s, cover, J: cover(lo, col, "steel", 1.18, front=front)

BLACK = (.07, .07, .08)
PLUMES = lambda i, j: (.17, .10, .055) if (int(i * 8) + int(j * 9)) % 3 == 0 else (.64, .58, .47)
def powder(m, J): m.tube([J["chest"] + J["C"] @ V(*q) for q in ((-.14, .13, .17), (-.02, .12, .215), (.12 + J["pad"], .05, .10), (.14 + J["pad"], -.08, -.12), (.03, -.19, -.28))], (.013, .024), DARK, "leather", n=6); m.ball(J["chest"] + J["C"] @ V(.02, -.21 - J["pad"], -.33), V(.075, .045, .085), BROWN, "leather", J["C"], 10, 7)
WEAR.update({
    "hand_cannoneer": dict(top=T, topmat="cloth", sleeve=(.45, .36, .23), skirt=(.46, T, "cloth", .185), belt=DARK, legs=(.38, .31, .21), hat=[coif((.45, .38, .27), "cloth"), kettle], beard=.6, bulk=1.06, pad=.024, extra=[powder], tool=handgun),
    "eagle_warrior": dict(top=PLUMES, topmat="hair", sleeve=PLUMES, sleevemat="hair", cuff=.9, skirt=(.60, T, "cloth", .160), belt=(.62, .40, .10), pouch=False, legs=EARTH, greaves="skin", barefoot=True, hat=[eagle_head], hair=NIGHT, skin=EARTH, extra=[sash, cape(lambda i, j: (.16, .09, .05) if i > .74 or .40 < i < .52 else WHITE, .62, "hair", .24)], tool=glass_spear, off=feather_shield(lambda j: T if int(j * 4) % 2 == 0 else (.64, .58, .47))),
    "steppe_lancer": dict(top=(.36, .34, .31), topmat="scale", sleeve=T, skirt=(.46, T, "cloth", .185), belt=DARK, legs=(.24, .15, .08), hat=[nomad_hat], skin=(.46, .27, .15), hair=NIGHT, beard=.7, pad=.012, extra=[sash], tool=kontos),
    "camel_archer": dict(top=WHITE, sleeve=WHITE, cuff=.8, skirt=(.34, WHITE, "cloth", .185), flare=.34, belt=DARK, pouch=False, legs=LINEN, hat=[turban(T)], beard=1, skin=(.38, .21, .12), extra=[quiver, sash, ring_(T, "cloth", .045, (.12, .16), .18)], off=bow(.60, (.30, .15, .06))),
    "driver": dict(top=LINEN, sleeve=LINEN, cuff=.4, skirt=(1.34, T, "cloth", .160), flare=.10, belt=DARK, pouch=False, legs=LINEN, barefoot=True, hat=[turban(T)], skin=(.32, .18, .10), beard=.6),
    "elephant_warrior": dict(top=(.30, .17, .09), topmat="scale", sleeve=T, skirt=(.56, T, "cloth", .175), belt=DARK, legs=LINEN, barefoot=True, hat=[coif(IRON), skull(STEEL)], beard=1.2, skin=(.32, .18, .10), pad=.012, tool=lance(2.3, .95)),
    "elephant_bowman": dict(top=(.46, .38, .25), sleeve=EARTH, sleevemat="skin", cuff=.2, skirt=(.50, T, "cloth", .165), belt=(.45, .28, .08), pouch=False, legs=LINEN, barefoot=True, hat=[turban(WHITE)], beard=.8, hair=NIGHT, skin=(.32, .18, .10), extra=[quiver, sash], off=bow(.62, BAMBOO)),
    "engineer": dict(top=T, sleeve=LINEN, cuff=.6, skirt=(.56, T, "cloth", .165), belt=DARK, legs=WOOLB, hat=[coif((.45, .38, .27), "cloth")], beard=.9),
    "gunner": dict(top=T, topmat="cloth", sleeve=T, skirt=(.56, T, "cloth", .175), belt=DARK, legs=(.38, .31, .21), hat=[coif((.45, .38, .27), "cloth"), kettle], beard=.8, pad=.014),
    "brother_knight": dict(top=T, sleeve=IRON, sleevemat="mail", cuff=.9, greaves="mail", legs=IRON, boots=IRON, glove=IRON, skirt=(.30, T, "cloth", .18), flare=.24, belt=DARK, pouch=False, hairy=False, hat=[great_helm], bulk=1.20, pad=.02, extra=[cape(WHITE, .98, width=.23)], tool=lambda m, a, W, J: sword(m, a, W, J, .86, .036), off=board(HEATER, WHITE, 1.0, [(bar(.04, .22), T), ([(-.15, .10), (.15, .10), (.15, .02), (-.15, .02)], T)])),
    "reislaufer": dict(top=T, sleeve=T, skirt=(.74, T, "cloth", .175), belt=DARK, legs=(.40, .30, .16), hat=[beret], beard=.8, bulk=1.10, pad=.018, extra=[breastplate], tool=lance(3.5, 1.35)),
    "schiltron_spearman": dict(top=T, topmat="cloth", sleeve=(.42, .33, .18), skirt=(.50, T, "cloth", .185), belt=DARK, legs=(.36, .24, .15), hair=(.34, .13, .04), hat=[coif((.42, .35, .24), "cloth"), kettle], beard=1.3, bulk=1.08, pad=.024, extra=[plaid], tool=lance(3.0, 1.2)),
    "janissary": dict(top=T, sleeve=T, skirt=(.20, T, "cloth", .165), belt=(.45, .10, .04), legs=(.50, .42, .28), boots=(.42, .22, .05), hat=[tall_felt], beard=.7, hairy=False, skin=OLIVE, extra=[straps], tool=musket),
    "khevsur": dict(top=T, sleeve=IRON, sleevemat="mail", cuff=.9, skirt=(.52, T, "wool", .185), belt=DARK, legs=NIGHT, hat=[coif(STEEL), skull(STEEL, .42, .50)], beard=1.2, bulk=1.10, pad=.014, extra=[crosses], tool=lambda m, a, W, J: sword(m, a, W, J, .80, .030), off=round_shield((.13, .08, .05), .17, STEEL)),
    "chewa_warrior": dict(top=WHITE, sleeve=WHITE, cuff=.35, skirt=(.52, WHITE, "cloth", .175), belt=DARK, legs=WHITE, barefoot=True, hat=[mane], hair=NIGHT, beard=.6, skin=DUSK, extra=[ring_((.24, .12, .045), "hair", .042), cape(T, .62), sash], tool=lance(2.1, .9), off=round_shield(lambda j: T if int(j * 12) % 3 == 0 else (.16, .09, .05), .29, GOLD)),
    "urumi_fighter": dict(top=DUSK, topmat="skin", sleeve=DUSK, sleevemat="skin", cuff=.05, skirt=(.52, T, "cloth", .165), belt=GOLD, pouch=False, legs=DUSK, barefoot=True, hair=NIGHT, hat=[bun, headband], beard=.4, skin=DUSK, extra=[sash, ring_(GOLD, "gold", .016, (.13, .15), .17)], tool=urumi, off=round_shield((.20, .08, .04), .20, GOLD)),
    "bamboo_archer": dict(top=T, sleeve=T, cuff=.62, skirt=(.56, T, "cloth", .165), belt=(.42, .32, .18), pouch=False, legs=(.20, .15, .11), barefoot=True, hat=[leaf_hat], hair=NIGHT, skin=(.46, .28, .15), extra=[quiver], off=bow(.78, BAMBOO)),
    "jaguar_warrior": dict(top=SPOTS, topmat="hair", sleeve=SPOTS, sleevemat="hair", cuff=.95, skirt=(.60, T, "cloth", .165), belt=(.55, .42, .20), pouch=False, legs=SPOTS, greaves="hair", barefoot=True, hat=[jaguar_head], hair=NIGHT, skin=EARTH, bulk=1.08, extra=[sash], tool=club, off=round_shield(lambda j: T if int(j * 16) % 2 == 0 else (.62, .50, .22), .29, (.55, .42, .20))),
    "sling_guard": dict(top=T, sleeve=T, cuff=.42, skirt=(.50, lambda i, j: WHITE if i > .55 and (int(i * 4.99) + int(j * 12)) % 2 == 0 else T, "cloth", .175), flare=.22, belt=(.45, .14, .05), pouch=False, legs=EARTH, barefoot=True, hat=[feather_helm], hair=NIGHT, skin=EARTH, extra=[lambda m, J: m.ball(J["chest"] + J["C"] @ V(.135 + J["pad"], 0, .03), V(.012, .06, .06), GOLD, "gold", J["C"], 12, 6)], tool=sling, off=board(SQUARE, (.52, .40, .20), .85, [(bar(.21, .06), T)])),
    "jinete": dict(top=T, sleeve=LINEN, skirt=(.60, T, "cloth", .175), belt=DARK, legs=WOOLB, hat=[coif(), skull(STEEL)], beard=.9, skin=(.44, .26, .15), extra=[javelins], tool=spear(1.7, .75, True), off=board(HEART, (.50, .38, .22), .95, [(bar(.05, .18), T)])),
    "druzhina_rider": dict(top=STEEL, topmat="scale", sleeve=IRON, sleevemat="mail", skirt=(.52, T, "cloth", .185), belt=DARK, pouch=False, legs=WOOLB, hat=[coif(IRON), cone_helm(STEEL, "steel", None, None, .30)], beard=1.5, hair=(.30, .17, .07), bulk=1.10, pad=.016, extra=[cape(T, .85)], tool=lance(2.7, 1.1), off=board(KITE, T, 1.0, [(bar(.04, .30), (.60, .52, .36))])),
    "winged_hussar": dict(top=T, sleeve=T, skirt=(.62, T, "cloth", .18), belt=DARK, pouch=False, legs=(.30, .06, .04), hat=[tail_helm()], beard=.5, bulk=1.10, pad=.014, extra=[breastplate, pauldrons(STEEL, "steel"), pelt, wings], tool=lance(3.6, 1.2, .75)),
    "black_rider": dict(top=NIGHT, topmat="steel", sleeve=NIGHT, sleevemat="steel", skirt=(.58, T, "cloth", .18), belt=DARK, pouch=False, legs=NIGHT, greaves="steel", hat=[tail_helm(BLACK, T)], beard=.8, bulk=1.10, pad=.012, extra=[pauldrons(BLACK, "steel"), cape(NIGHT, .80), sash], tool=lambda m, a, W, J: sword(m, a, W, J, .80, .032, .08), off=board(HEATER, T, .9, [([(-.24, .05), (.24, .12), (.24, .02), (-.24, -.05)], (.10, .09, .09))])),
    "tuareg_raider": dict(top=T, sleeve=T, cuff=.8, skirt=(.30, T, "cloth", .19), flare=.34, belt=INDIGO, pouch=False, legs=INDIGO, hat=[veil], hairy=False, skin=EARTH, extra=[javelins], tool=spear(1.8, .8, True), off=board(HIDE_, (.58, .50, .36), 1.0, [(bar(.03, .22), (.35, .10, .05)), (bar(.12, .04), (.35, .10, .05))])),
    "mandekalu_rider": dict(top=T, topmat="cloth", sleeve=T, skirt=(.40, T, "cloth", .195), belt=(.45, .28, .08), legs=WHITE, hat=[turban(WHITE), lambda m, h, R, s, c, J: m.turned(h + R @ V(-.01, 0, .10) * s, R, [(.085, 0), (.075, .05), (.03, .10), (.006, .17)], BRONZE, "gold", 14)], beard=.5, skin=DUSK, bulk=1.08, pad=.026, tool=lance(2.8, 1.05), off=round_shield((.52, .42, .28), .27, BRONZE)),
    "sowar": dict(top=IRON, topmat="mail", sleeve=IRON, sleevemat="mail", skirt=(.38, T, "cloth", .19), belt=(.55, .28, .06), legs=WHITE, hat=[turban(T), lambda m, h, R, s, c, J: m.tube([at_head(h, R, s)(*q) for q in ((.08, 0, .12), (.09, 0, .21), (.05, 0, .28))], [.014, .020, .003], GOLD, "gold", n=6)], beard=1.3, hair=NIGHT, skin=(.32, .18, .10), bulk=1.06, pad=.012, extra=[sash], tool=scimitar, off=round_shield((.10, .06, .045), .24, GOLD)),
    "mahout": dict(top=LINEN, sleeve=LINEN, cuff=.4, skirt=(.50, T, "cloth", .165), belt=DARK, pouch=False, legs=LINEN, barefoot=True, hat=[turban(T)], skin=(.32, .18, .10), beard=.6),
    "tower_spearman": dict(top=T, topmat="scale", sleeve=T, skirt=(.60, T, "cloth", .175), belt=DARK, legs=LINEN, hat=[cone_helm(BRONZE, "gold", None, (IRON, "mail"))], beard=1.3, skin=OLIVE, pad=.012, tool=lance(2.6, 1.1)),
    "bolt_shooter": dict(top=T, sleeve=EARTH, sleevemat="skin", cuff=.1, skirt=(.56, T, "cloth", .165), belt=GOLD, legs=EARTH, barefoot=True, hat=[bun], hair=NIGHT, skin=EARTH),
    "wagoner": dict(top=T, topmat="cloth", sleeve=T, skirt=(.60, T, "cloth", .175), belt=DARK, legs=WOOLB, hat=[coif((.42, .35, .24), "cloth"), kettle], beard=1, pad=.016, tool=crossbow),
    "carter": dict(top=T, sleeve=LINEN, cuff=.6, skirt=(.58, T, "cloth", .165), belt=DARK, legs=WOOLB, hat=[straw_hat], beard=1),
})
MOUNT.update({
    "steppe_lancer": (like(HORSE, coat=(.46, .33, .17), points=(.07, .045, .03), thick=.96), [blanket(-.34, .28, .80, T), saddle, reins]),
    "camel_archer": (like(CAMEL, coat=(.34, .20, .10), points=(.20, .115, .06)), [blanket(-.60, .50, 1.08, lambda i, j: T if .14 < i < .86 else (.58, .48, .32)), reins]),
    "jinete": (like(HORSE, coat=(.30, .27, .24), points=(.10, .09, .09)), [blanket(-.32, .28, .86, T), saddle, reins]),
    "druzhina_rider": (like(HORSE, coat=(.50, .47, .42), points=(.30, .27, .24), thick=1.05), [blanket(-.46, .32, .80, (.26, .05, .035)), saddle, reins]),
    "winged_hussar": (like(HORSE, coat=(.26, .10, .04), points=(.05, .03, .02), thick=1.05), [blanket(-.55, .34, .74, T, "cloth", .03), saddle, reins]),
    "black_rider": (like(HORSE, coat=(.035, .03, .03), points=(.02, .018, .016), thick=1.04), [blanket(-.44, .32, .78, T), saddle, reins]),
    "tuareg_raider": (like(CAMEL, coat=(.60, .47, .32), points=(.44, .32, .20)), [blanket(-.46, .38, 1.10, T), reins]),
    "mandekalu_rider": (like(HORSE, coat=(.20, .10, .05)), [blanket(-.80, .62, .56, lambda i, j: T if (int(i * 9) + int(j * 14)) % 2 else (.60, .50, .32), "cloth", .03, .045), saddle, reins]),
    "sowar": (like(HORSE, coat=(.60, .56, .50), points=(.42, .36, .32)), [blanket(-.60, .42, .70, T, "cloth", .03), crinet(IRON, "mail"), saddle, reins]),
})

# --- On foot -------------------------------------------------------------------------------------------------------

g = V
over = lambda d: unit(g(-d[2], 0, d[0]))
def thrust(b, crouch=0.):
    """Two hands on a long shaft."""
    rd = P(b, fR=g(-.22, -.13, 0), fL=g(.24, .13, 0), pel=g(0, 0, .89 - crouch), lean=9. + 30 * crouch, twist=-22., look=18., hR=g(.02, -.28, -.16), grip=.50, wdir=g(.93, .34, .03), wup=g(0, 0, 1))
    pull, hit = P(rd, pel=g(-.08, 0, .90 - crouch), lean=3., twist=-34., look=30., hR=g(-.18, -.32, -.10)), P(rd, pel=g(.13, 0, .85 - crouch), fL=g(.38, .13, 0), lean=21., twist=6., look=-4., hR=g(.32, -.14, -.02), wdir=unit(g(.98, .02, .16 + crouch)))
    return strike(rd, pull, hit)
def strike(rd, pull, hit): return [play([(0, rd), (.26, pull), (.32, pull), (.43, hit), (.55, hit), (1.0, rd)], t) for t in STRIKE]
def stab(b, down=-.35):
    """A spear in one hand, over the shoulder."""
    A, B = unit(g(.95, .08, down * .4)), unit(g(.92, .10, down))
    rd = P(b, fR=g(-.10, -.14, 0), fL=g(.18, .13, 0), hR=g(.02, -.32, .20), wdir=A, wup=over(A), twist=-10., look=8.)
    return strike(rd, P(rd, lean=-5., twist=-34., look=30., hR=g(-.20, -.38, .32)), P(rd, fR=g(.08, -.14, 0), lean=20., twist=22., look=-18., hR=g(.42, -.14, .12), wdir=B, wup=over(B)))
def jab(b):
    """A quick level thrust of a short spear."""
    A, B = unit(g(.97, .24, .08)), unit(g(.90, -.36, .30)); rd = P(b, fR=g(-.14, -.14, 0), fL=g(.20, .13, 0), hR=g(.02, -.30, -.04), wdir=A, wup=over(A), twist=-14., look=12., lean=10., hL=g(.30, .20, -.02))
    return strike(rd, P(rd, pel=g(-.07, 0, .91), lean=2., twist=-36., look=32., hR=g(-.24, -.34, .04), wdir=unit(g(.80, .58, .0))), P(rd, pel=g(.16, 0, .84), fR=g(-.20, -.14, 0), fL=g(.40, .13, 0), lean=20., twist=24., look=-20., hR=g(.46, -.16, .06), wdir=B, wup=over(B), hL=g(.10, .32, -.12)))
def shoot(b):
    """Aim, fire on the fourth moment, then prime again."""
    aim = P(b, fR=g(-.18, -.13, 0), fL=g(.20, .12, 0), tR=-40., lean=4., twist=-34., look=32., nod=8., hR=g(.14, -.10, .10), grip=.40, wdir=g(.86, .50, .02), wup=g(0, 0, 1))
    prime = P(aim, lean=9., twist=-16., look=8., nod=22., hR=g(.20, -.16, -.12), grip=.36, wdir=g(.72, .55, .42), wup=g(-.4, 0, .9))
    return [mix(b, aim, .7), aim, P(aim, lean=6.), P(aim, lean=-4., hR=g(.08, -.12, .13), wdir=g(.85, .50, .10)), P(aim, lean=0., hR=g(.11, -.11, .10)), mix(aim, prime, .7), prime]
def blast(b):
    """As `shoot`, with the pole under the arm and a harder kick."""
    low = [P(p, hR=p["hR"] + g(-.06, -.13, -.15)) for p in shoot(b)]; return [P(p, lean=p["lean"] + d, pel=p["pel"] + g(x, 0, 0)) for p, d, x in zip(low, (0, 3, 4, -9, -4, 0, 0), (0, .02, .02, -.09, -.05, 0, 0))]
def whip(b): return [P(p, draw=d, wdir=unit(p["wdir"] + g(0, 0, .1))) for p, d in zip(slash(b)[1], (.10, .45, .75, 1., .85, .45, .15))]
def whirl(b):
    st = dict(fR=g(-.16, -.13, 0), fL=g(.18, .12, 0)); up = P(b, **st, lean=-3., twist=-24., look=20., hR=g(.02, -.30, .48), wup=g(0, 0, 1))
    turn = lambda a, q=up: P(q, wdir=unit(g(np.cos(a), np.sin(a), .10)))
    loose = P(up, fR=g(.06, -.14, 0), lean=16., twist=20., look=-14., hR=g(.44, -.16, .26), wdir=g(.98, .1, .15), load=0.)
    return [turn(2.6), turn(4.4), turn(6.0, P(up, lean=-7.)), loose, P(loose, lean=19., hR=g(.34, .0, -.10), wdir=g(.4, .5, -.8)), P(mix(loose, b, .6), load=0., wdir=g(.2, .1, -1), wup=g(1, 0, 0)), P(b, **st)]
UPRIGHT = P(FREE, hR=g(.22, -.27, -.10), wdir=g(.05, .02, 1), wup=g(1, 0, 0))
ARMED = P(FREE, hR=g(.20, -.27, -.27), wdir=g(.55, -.10, .82), wup=g(.82, 0, -.55), hL=g(.20, .27, -.16))
cut_ = lambda b: slash(b)[1]
FOOTMEN = {     # stance, attack, and how the walk differs
    "hand_cannoneer": (P(FREE, hR=g(.14, -.22, -.24), grip=.36, wdir=g(.55, .42, .72), wup=g(-.72, 0, .55)), blast, dict(swing=(.10, .10))),
    "eagle_warrior": (ARMED, jab, dict(stride=1.95, swing=(.35, .35), fwd=True, lift=.14)),
    "brother_knight": (P(ARMED, hR=g(.24, -.26, -.22), wdir=g(.35, -.12, .93), wup=g(.93, 0, -.35), hL=g(.24, .22, -.12)), cut_, dict(stride=1.34, swing=(.18, .10), fwd=True, lift=.09)),
    "reislaufer": (UPRIGHT, thrust, dict(swing=(.12, .8))),
    "schiltron_spearman": (UPRIGHT, lambda b: thrust(b, .09), dict(stride=1.5, swing=(.12, .8))),
    "janissary": (P(FREE, hR=g(.16, -.20, -.20), grip=.34, wdir=g(.42, .45, .80), wup=g(-.8, 0, .5)), shoot, dict(swing=(.10, .10))),
    "khevsur": (P(ARMED, hL=g(.34, .18, -.02)), cut_, dict(fwd=True)),
    "chewa_warrior": (P(UPRIGHT, hL=g(.22, .26, -.14)), stab, dict(stride=1.72, swing=(.12, .25))),
    "urumi_fighter": (P(ARMED, hR=g(.16, -.34, -.22), wdir=g(.75, -.35, .30), wup=g(-.3, 0, .95), draw=.08), whip, dict(stride=1.72, swing=(.15, .3), fwd=True)),
    "bamboo_archer": (P(FREE, hL=g(.20, .28, -.26), wdir=g(.92, .2, .25), wup=g(.25, 0, .97), load=0.), lambda b: draw_bow(b, .10)[1], dict(swing=(.9, .3))),
    "jaguar_warrior": (ARMED, cut_, dict(stride=1.76, fwd=True)),
    "sling_guard": (P(FREE, hR=g(.18, -.28, -.20), wdir=g(.10, 0, -1), wup=g(1, 0, 0), hL=g(.22, .27, -.16)), whirl, dict(swing=(.25, .25))),
}
def footman(name): b, att, how = FOOTMEN[name]; return on_foot(name, WEAR[name], b, att(b), **how)

# --- Riders --------------------------------------------------------------------------------------------------------

SADDLE = P(FREE, hR=g(.20, -.30, -.16), wdir=g(.42, -.12, .90), wup=g(.90, 0, -.42), hL=g(.28, .16, -.20))
HIGH = P(SADDLE, hR=g(.22, -.30, -.10), wdir=g(.16, -.06, .98), wup=g(.98, 0, -.16))
LIFTED = P(SADDLE, hR=g(.14, -.32, .0), wdir=g(.80, -.05, .55), wup=g(-.55, 0, .80))
def couch(b):
    """The lance comes down under the arm and is driven home with the whole body."""
    A, B = unit(g(.98, .10, .14)), unit(g(.95, .06, .27)); rd = P(b, lean=10., hR=g(.10, -.30, -.12), wdir=A, wup=over(A))
    return strike(rd, P(rd, lean=6., twist=-16., look=14., hR=g(-.08, -.32, -.10)), P(rd, lean=26., twist=12., look=-10., hR=g(.34, -.24, -.12), wdir=B, wup=over(B)))
def kontos_thrust(b):
    """Both hands on the lance, across the horse's neck."""
    way = lambda yaw_, up: unit(g(np.cos(np.radians(yaw_)), np.sin(np.radians(yaw_)), up)); A, back, B = way(18, .03), way(34, -.10), way(10, .28)
    rd = P(b, lean=10., twist=-10., look=10., hR=g(.04, -.22, -.12), grip=.34, wdir=A, wup=over(A))
    return strike(rd, P(rd, lean=0., twist=-26., look=24., hR=g(-.12, -.26, -.08), grip=.38, draw=.55, wdir=back, wup=over(back)), P(rd, lean=31., twist=-3., look=2., nod=-14., hR=g(.17, -.07, -.10), grip=.27, draw=-.45, wdir=B, wup=over(B)))
def cast(b): return [P(p, wdir=d, wup=over(d)) for p, d in zip(hurl(b)[1], map(unit, [g(.95, .1, .25), g(.85, .3, .30), g(.80, .45, .28), g(.95, .2, -.1), g(.8, .3, -.3), g(.8, .1, .1), g(.9, 0, .3)]))]
RIDERS = {"steppe_lancer": (HIGH, kontos_thrust), "camel_archer": (P(FREE, hL=g(.26, .28, -.20), hR=g(.26, -.12, -.24), wdir=g(.92, .2, .25), wup=g(.25, 0, .97), load=0.), lambda b: draw_bow(b, .04)[1]),
          "jinete": (LIFTED, cast), "tuareg_raider": (LIFTED, cast), "druzhina_rider": (HIGH, lambda b: stab(b, -.50)), "winged_hussar": (HIGH, couch), "mandekalu_rider": (HIGH, couch), "black_rider": (None, None), "sowar": (None, None)}
def horseman(name): b, att = RIDERS[name]; return rider(name, b, att and att(b))

# --- Elephants -----------------------------------------------------------------------------------------------------

def ears_and_trunk(swing=0., curl=0., flap=0.):
    """The trunk hangs, or strikes upwards with `curl`; `swing` takes it sideways."""
    def f(m, J):
        fw, HR = J["fwd"], J["HR"]
        for k in (-1, 1):
            o = fw((1.20, 2.55)) + HR @ V(0, k * .30, 0); d = HR @ unit(V(-.75, k * (.38 + .5 * flap), 0)); dn = HR @ V(.05, 0, -1)
            m.plate([(0, .10), (.28, .14), (.50, .0), (.52, -.30), (.38, -.62), (.20, -.78), (.05, -.45)], .035, (.19, .15, .14), "leather", o, np.stack([d, unit(np.cross(-dn, d)), -dn], 1))
            m.tube([fw((1.60, 2.02)) + HR @ V(0, k * .15, 0), fw((1.88, 1.84)) + HR @ V(0, k * .19, 0), fw((2.12, 1.86)) + HR @ V(0, k * .20, 0), fw((2.28, 2.00)) + HR @ V(0, k * .18, 0)], [.050, .045, .034, .006], (.66, .60, .45), "horn", n=9)
        pts = [fw((1.70, 1.98))]
        for t in np.linspace(0, 1, 12)[1:]:
            a = np.radians(lerp(-62, -88, t) + curl * lerp(35, 150, t)); q = pts[-1] + HR @ (yaw(swing * t) @ V(np.cos(a), 0, np.sin(a))) * .135
            q[2] = max(q[2], .10); pts.append(q)
        m.tube(pts, np.linspace(.165, .058, 12), J["b"]["coat"], "leather", side=HR @ V(0, 1, 0), n=12)
    return f
def girths(m, J):
    for x in (-.45, .25): m.tube([J["at"]((x, y, z)) for y, z in ((-.50, 2.55), (-.73, 1.9), (-.58, 1.25), (0, .95), (.58, 1.25), (.73, 1.9), (.50, 2.55))], .030, BROWN, "leather", n=6, cap=False)
def head_cloth(m, J): m.loft([[J["fwd"]((x, z)) + J["HR"] @ V(0, w * u, -.10 * u * u) for u in np.linspace(-1, 1, 9)] for x, z, w in ((1.10, 2.68, .26), (1.32, 2.88, .28), (1.60, 2.74, .24), (1.84, 2.42, .13))], T, "cloth", cap=False, closed=False); m.ball(J["fwd"]((1.60, 2.76)), .06, GOLD, "gold", n=8, k=5)
def tower(m, J):
    """A fighting box of planks hung with cloth on the back."""
    at = J["at"]; girths(m, J)
    for y in (-.46, .46): m.beam(at((-.75, y, 2.56)), at((.52, y, 2.56)), .09, WOODC, "wood")
    for a, b in (((-.75, -.48), (.52, -.48)), ((-.75, .48), (.52, .48)), ((-.75, -.48), (-.75, .48)), ((.52, -.48), (.52, .48))):
        m.beam(at((*a, 2.88)), at((*b, 2.88)), .045, (.33, .19, .09), "wood", .50); m.beam(at((*a, 3.15)), at((*b, 3.15)), .075, WOODC, "wood"); m.beam(at((*a, 2.66)), at((*b, 2.66)), .060, GOLD, "wood", .06)
    for x in (-.75, .52):
        for y in (-.48, .48): m.beam(at((x, y, 2.55)), at((x, y, 3.25)), .09, WOODC, "wood", up=(1, 0, 0)); m.ball(at((x, y, 3.28)), .06, GOLD, "gold", n=8, k=5)
def howdah(m, J):
    """A low box with cloth walls for two archers."""
    at = J["at"]; girths(m, J)
    for y in (-.46, .46): m.beam(at((-.92, y, 2.56)), at((.58, y, 2.56)), .09, WOODC, "wood")
    for a, b in (((-.92, -.50), (.58, -.50)), ((-.92, .50), (.58, .50)), ((-.92, -.50), (-.92, .50)), ((.58, -.50), (.58, .50))):
        m.beam(at((*a, 2.84)), at((*b, 2.84)), .040, T, "cloth", .40); m.beam(at((*a, 3.06)), at((*b, 3.06)), .070, WOODC, "wood"); m.beam(at((*a, 2.64)), at((*b, 2.64)), .060, (.45, .33, .16), "wood", .07)
    for x in (-.92, .58):
        for y in (-.50, .50): m.beam(at((x, y, 2.55)), at((x, y, 3.14)), .09, WOODC, "wood", up=(1, 0, 0))
def pad(m, J):
    """A thick cushion to sit astride on, over a narrower cloth; scales on the breast."""
    at = J["at"]; girths(m, J); m.box(at((-.30, 0, 2.62)), (.80, .62, .20), (.30, .17, .09), "leather", J["T"]); m.ball(at((.86, 0, 1.75)), V(.32, .54, .58), (.30, .29, .28), "scale", J["T"], 18, 12)
def ballista(pull, bolt):
    """Two bows, one above the other, on a stand; `pull` 1 is drawn."""
    def f(m, J):
        at = J["at"]; girths(m, J); a = .38 - .85 * pull
        m.beam(at((-.95, 0, 2.60)), at((.60, 0, 2.60)), .95, WOODC, "wood", .08); m.beam(at((.10, 0, 2.6)), at((.10, 0, 3.05)), .16, WOODC, "wood", up=(1, 0, 0)); m.beam(at((-.62, 0, 3.10)), at((.86, 0, 3.10)), .13, (.33, .19, .09), "wood", .13)
        for z, w in ((3.06, .82), (3.20, .66)):
            m.tube([at((.72 - (.34 + .10 * pull) * abs(u) ** 1.7, u * w, z)) for u in np.linspace(-1, 1, 13)], [.018 + .024 * (1 - abs(u)) for u in np.linspace(-1, 1, 13)], BAMBOO, "horn", n=7)
            for k in (-1, 1): m.tube([at((.38 - .10 * pull, k * w, z)), at((a, 0, 3.18))], .009, LINEN, "cloth", n=4)
        if bolt: m.tube([at((a, 0, 3.19)), at((a + 1.25, 0, 3.19))], .016, STRAW, "wood", n=6); m.tube([at((a + 1.25, 0, 3.19)), at((a + 1.42, 0, 3.19))], [.036, .002], STEEL, "steel", n=6)
        for y in (-.48, .48):
            m.beam(at((-.95, y, 2.90)), at((.60, y, 2.90)), .05, WOODC, "wood")
            for x in (-.95, .60): m.beam(at((x, y, 2.6)), at((x, y, 2.92)), .06, GOLD, "wood", up=(1, 0, 0))
    return f
def elephant(name):
    battle, bows, stride = name == "battle_elephant", name == "elephant_archer", 1.9; war = battle or name == "war_elephant"
    body = like(ELEPHANT, coat=(.155, .135, .125) if war else (.165, .15, .145) if bows else (.18, .145, .12))
    aim = P(FREE, lean=14., fR=g(-.10, -.14, 0), fL=g(.08, .14, 0), hR=g(.38, -.10, -.18), hL=g(.38, .10, -.18))
    b = UPRIGHT if war else RIDERS["camel_archer"][0] if bows else aim
    cloths = [blanket(-1.0, .72, 1.25, (.30, .29, .28), "scale", .015, .045), blanket(-.72, .16, 1.42, T, "cloth", .03, .065)] if battle else [blanket(-1.0, .72, 1.15 if war else 1.35, (lambda i, j: T if .1 < i < .9 and .12 < j < .88 and not .44 < i < .56 else (.58, .50, .36)) if bows else lambda i, j: T if .1 < i < .9 and .12 < j < .88 else (.45, .33, .16), "cloth", .03, .05)]
    @remembers
    def m_(legs=STAND, nod=0., tail=0., turn=0., crew=b, trunk={}, pull=1., bolt=True, low=None):
        m = Mesh(); m.xf = low; d = legs[1]
        m.begin("mount"); beast(m, body, legs, nod, tail, turn, [*cloths, head_cloth, pad if battle else howdah if bows else tower if war else ballista(pull, bolt), ears_and_trunk(**trunk)])
        person(m, P(FREE, hR=g(.30, -.16, -.12), hL=g(.30, .16, -.12), pel=V(.92, 0, 2.66 + d), lean=8., fR=V(1.12, -.42, 1.95 + d), fL=V(1.12, .42, 1.95 + d), kz=.5, tR=-10., tL=10.), WEAR["driver" if battle or bows else "mahout"])
        if battle: crew = P(crew, pel=V(0, 0, .12), fR=V(.16, -.50, -.50), fL=V(.16, .50, -.50), kz=.5, tR=-10., tL=10.)     # sits astride
        for o in ((-.30, 0),) if battle else ((-.50, .16), (.20, -.16)) if bows else ((-.10 if war else -.66, 0),): o = V(*o, 2.62 + d); m.xf = (low[0], low[1] + low[0] @ o) if low else (np.eye(3), o); person(m, crew, WEAR["elephant_warrior" if battle else "elephant_bowman" if bows else "tower_spearman" if war else "bolt_shooter"])
        return m
    def rest(t): s = np.sin(2 * np.pi * t); return m_(nod=3 * s, tail=.8 * s, turn=4 * s, crew=idle(b)[round(t * 4)], trunk=dict(swing=16 * s, curl=.10 * max(s, 0), flap=.5 * max(-s, 0)))
    def go(t): s = np.sin(2 * np.pi * t); legs = gait(t, stride, "walk"); return m_(([(x, z, u * .4) for x, z, u in legs[0]], *legs[1:]), nod=3 * np.sin(4 * np.pi * t), tail=s, crew=P(b, bend=2.5 * s), trunk=dict(swing=12 * s, curl=.06, flap=.25 + .2 * s))
    if battle:      # the whole weight goes behind the tusks: down, forward and up
        keys = [play([(0, b), (.24, q), (.34, q), (.5, h), (.66, h), (1, b)], t / 12) for p in [stab(UPRIGHT, -.6)] for q, h in [(p[2], p[3])] for t in range(13)]
        def gore(u):
            at = lambda *v: float(np.interp(u * 6, range(7), v)); l = at(0, -.10, -.14, .34, .38, .20, 0)
            return m_(([(x - l, z, c) for x, z, c in STAND[0]], 0., at(0, -1, -2, 2, 2.5, 1, 0)), nod=at(0, 14, 24, 2, -22, -10, 0), turn=at(0, 3, 5, 0, -8, -4, 0), crew=keys[round(u * 12)], trunk=dict(curl=at(.05, .2, .5, .9, 1., .5, .05), flap=at(.1, .5, .9, .9, .6, .3, .1)), low=(np.eye(3), V(l, 0, 0)))
        att = Cycle(gore(i / 6) for i in range(7)); att.again = gore
    elif bows: att = [m_(crew=P(p, twist=p["twist"] * .9), nod=n, trunk=dict(curl=.03 * i, flap=.1)) for i, (p, n) in enumerate(zip(draw_bow(b, .0)[1], (0, 0, 1, -3, -2, 0, 0)))]
    elif war:   # head and trunk toss upwards on the blow while the spearman stabs down over the side
        att = [m_(nod=n, turn=u, crew=P(p, pel=V(0, 0, .92)), trunk=dict(curl=c, flap=f)) for n, u, c, f, p in zip((0, 10, 17, -17, -12, -5, 0), (0, 3, 6, -4, -4, -2, 0), (.05, .02, .0, .80, .65, .3, .1), (.1, .5, .9, .9, .6, .3, .1), stab(UPRIGHT, -.6))]
    else: att = [m_(crew=P(aim, lean=l), pull=p, bolt=k, nod=n) for l, p, k, n in ((14., 1, True, 0), (19., 1, True, 0), (20., 1, True, 1), (10., .15, False, -5), (12., .10, False, -2), (24., .5, False, 0), (16., .95, True, 0))]
    if not war and not bows:   # larger movements than the painted ones, which nobody could see from above
        at = lambda u, *v: np.interp(u * 6, range(7), v); att = Cycle(att)
        att.again = lambda u: m_(crew=P(aim, lean=at(u, 14, 23, 27, -9, 2, 35, 18)), pull=at(u, 1, 1, 1, .05, .05, .55, 1), bolt=not .42 < u < .95, nod=at(u, 0, 3, 5, -12, -7, 0, 0), trunk=dict(curl=at(u, 0, .02, .05, .5, .3, .1, 0)))
    def fallen(t): return m_(nod=-18 * np.sin(np.pi * t) + 8 * t, crew=fall(b)[min(1, int(t * 2))], trunk=dict(curl=.5 * np.sin(np.pi * t)), bolt=False, pull=.1, low=(roll(-80 * smooth((t - .2) / .8)) @ pitch(10 * np.sin(np.pi * t)), V(0, -1.1 * smooth(t), lerp(0, .62, smooth((t - .2) / .7)))))
    return [("idle", cycle(4, rest)), ("walk", cycle(8, go)), ("attack", att), ("die", [fallen(t) for t in np.linspace(.2, 1, 5)])], dict(stride=stride)

# --- Carts ---------------------------------------------------------------------------------------------------------

def collar(m, J): m.tube([J["at"]((.52 + .05 * np.sin(a), .20 * np.cos(a), 1.16 + .30 * np.sin(a))) for a in around], .045, BROWN, "leather", n=8, cap=False)
def drawn(m, body, x, y, t, stride, nod, down=0., gear=()):
    """A draught animal in the shafts; it stands without `t`, and falls on its side with `down`."""
    s = 1 if y > 0 else -1
    m.xf = (roll(80 * s * down), V(x, y + .45 * s * down, .20 * down)); beast(m, body, STAND if t is None else gait(t + (.12 if y > 0 else 0), stride, "trot"), nod=nod, tail=0 if t is None else np.sin(2 * np.pi * t), gear=[reins, collar, *gear]); m.xf = None
def loose_wheel(m, x, y, r, turned, k):
    s = np.sign(y); m.xf = (roll(-s * 72 * k), V(x * .05 * k, s * .3 * k, r * k)) if k else None; engines.wheel(m, (x, y, r), r, turned); m.xf = None
CART = like(HORSE, thick=1.12, coat=(.24, .13, .065), points=(.10, .06, .035))
def shift(m, x):
    for q in m.v: q[:, 0] += x
    return m
def war_wagon(name):
    """A plank fort on wheels behind two horses; three crossbowmen shoot over the walls."""
    stride, r = 2.6, .46; b = P(FREE, hR=g(.18, -.17, -.16), grip=.30, wdir=g(.85, .30, -.10), wup=g(0, 0, 1), draw=1.)
    @remembers
    def m_(crew, t=None, k=0., nod=4., sway=0., stay=False):
        m = Mesh(); m.begin(None)
        for x in (-2.05, -.35):
            for y in (-.68, .68): loose_wheel(m, x, y, r, 0 if t is None else stride * t, k)
        body = (roll(7 * k) @ pitch(-5 * k), V(0, 0, -.35 * k)); m.xf = body
        for y in (-.5, .5): m.beam((-2.45, y, .60), (.05, y, .60), .13, engines.OAK, "wood")
        m.box((-1.2, 0, .72), (2.6, 1.30, .10), engines.PALE, "wood")
        for y in (-.68, .68):
            for i in range(4):
                if not (k and i == 2): m.beam((-2.55, y, .86 + .235 * i), (.15, y, .86 + .235 * i), .055, tuple(np.array(engines.PALE) * (.75 + .2 * np.sin(i * 2.3 + y))), "wood", .215)
            for x in (-2.45, -1.2, .05): m.beam((x, y * 1.06, .62), (x, y * 1.06, 1.85), .09, engines.OAK, "wood", up=(1, 0, 0))
            for x in (-1.85, -.60): m.box((x, y * 1.06, 1.30), (.42, .05, .50), T, "cloth"); m.box((x, y * 1.09, 1.30), (.05, .05, .24), (.02, .02, .02), "wood")
        for x in (-2.55, .15):
            for i in range(4): m.beam((x, -.66, .86 + .235 * i), (x, .66, .86 + .235 * i), .055, engines.PALE, "wood", .215)
        if k < .6 or stay:
            for x, s in ((-2.0, -1), (-1.2, 1), (-.4, -1)): B = yaw(30 * s); m.xf = (body[0] @ B, body[1] + body[0] @ V(x, -.10 * s, .77)); person(m, crew, WEAR["wagoner"])
        m.xf = body; engines.pennant(m, V(-2.45, .66, 1.85), sway, .55); m.beam((.10, 0, .62), (2.35, 0, .80), .09, engines.OAK, "wood")
        for y in (-.42, .42): drawn(m, like(CART, coat=(.24, .13, .065) if y < 0 else (.11, .07, .05)), 1.55, y, t, stride, nod, k)
        return shift(m, .35)
    aim = P(b, lean=8., twist=-14., look=10., hR=g(.20, -.13, .06), wdir=g(.96, .26, .0))
    att = [aim, aim, P(aim, lean=9.), P(aim, lean=4., hR=g(.13, -.14, .08), draw=.0), P(aim, lean=6., hR=g(.17, -.13, .07), draw=.2), P(aim, hR=g(.19, -.13, .05), draw=.8), aim]
    at = lambda u, *v: np.interp(u * 6, range(7), v); att = Cycle(m_(p, sway=i) for i, p in enumerate(att))
    att.again = lambda u: m_(P(aim, lean=at(u, 8, 13, 16, -8, 2, 32, 8), hR=g(at(u, .20, .21, .22, .10, .13, .16, .20), -.13, at(u, .06, .08, .10, .14, .04, -.10, .06)), draw=at(u, 1, 1, 1, 0, .1, .8, 1)), sway=6 * u, nod=at(u, 4, 4, 6, -12, -5, 2, 4))
    die = Cycle(m_(fall(b)[0], k=t) for t in (.35, .75, 1.)); die.again = lambda u: m_(P(b, pel=V(0, 0, .955 - .72 * u), lean=6 + 62 * u, nod=30 * u, bend=14 * u), k=.35 + .65 * u, nod=4 + 34 * u, stay=True)      # the crew sinks down behind the planks
    return [("idle", [m_(p, nod=4 + 14 * max(0, np.sin(i * 1.57)), sway=i) for i, p in enumerate(idle(b))]), ("walk", cycle(8, lambda t: m_(b, t, nod=8 + 4 * np.sin(4 * np.pi * t), sway=2 * np.pi * t))),
            ("attack", att), ("die", die)], dict(stride=stride)

def trade_cart(name):
    """A mule and its driver; the clip `ore` is, as with villagers, the walk with a load."""
    stride, r = 2.5, .58; mule = like(CART, coat=(.30, .20, .12), points=(.14, .10, .07), ears=(.88, 1.92, .050, .22), thick=.98); hand = P(FREE, hL=g(.24, .20, .02))
    lump = lambda q: q * (1 + .05 * np.sin(q[:, 1:2] * 7 + q[:, 2:3] * 5))
    @remembers
    def m_(p, t=None, full=False, k=0., nod=4.):
        m = Mesh(); m.begin(None)
        for y in (-.62, .62): loose_wheel(m, -1.05, y, r, 0 if t is None else stride * t, k)
        m.xf = (pitch(9 * k) @ roll(8 * k), V(0, 0, -.45 * k)); m.box((-1.05, 0, .82), (1.75, 1.0, .08), engines.PALE, "wood")
        for y in (-.50, .50):
            m.beam((-1.95, y, .78), (.85, y * .86, .95), .08, engines.OAK, "wood")
            for z in (.98, 1.14): m.beam((-1.92, y, z), (-.18, y, z), .045, engines.PALE, "wood", .12)
            for x in (-1.88, -1.05, -.22): m.beam((x, y * 1.05, .78), (x, y * 1.05, 1.24), .06, engines.OAK, "wood", up=(1, 0, 0))
        for x in (-1.92, -.18): m.beam((x, -.5, 1.06), (x, .5, 1.06), .045, engines.PALE, "wood", .24)
        if full:
            for x, y, z, s in ((-1.62, .22, 1.12, .25), (-1.60, -.24, 1.12, .25), (-.52, .26, 1.10, .23), (-1.62, 0, 1.46, .23)): m.ball((x, y, z), V(s, s * .95, s * .88), (.46, .36, .22), "cloth", np.eye(3), 14, 10, lump)
            m.tube([(-1.05, y, 1.16) for y in (-.40, -.20, .20, .40)], [.22, .27, .27, .22], WOODC, "wood", side=(1, 0, 0), n=16); m.box((-.52, -.24, 1.08), (.42, .42, .40), (.28, .15, .07), "wood")
            for x, z, w in ((-1.05, 1.52, .165), (-.55, 1.42, .145)):
                m.tube([(x, -.40, z), (x, .40, z)], w, T, "cloth", side=(1, 0, 0), n=14)
                for y in (-.15, .15): m.tube([(x, y - .025, z), (x, y + .025, z)], w * 1.06, engines.ROPE, "cloth", side=(1, 0, 0), n=14)
        else: m.box((-1.45, .05, .90), (.62, .50, .10), T, "cloth"); m.tube([(-.55, -.3, .92), (-.55, .1, .92)], .07, engines.ROPE, "straw", side=(1, 0, 0), n=10)
        drawn(m, mule, 1.02, 0, t, stride, nod, k, [blanket(-.32, .20, .92, T)])
        m.xf = (np.eye(3), V(1.30, -.72 + .1 * k, 0)); person(m, p, WEAR["carter"]); m.xf = None      # leads the mule by its head
        return shift(m, -.05)
    go = lambda t, full: m_(walk(t * 2 % 1, hand, stride / 2, .8, arms=(.8, .1)), t, full, nod=8 + 3 * np.sin(4 * np.pi * t))
    return [("idle", [m_(p, nod=4 + 16 * max(0, np.sin(i * 1.57))) for i, p in enumerate(idle(hand))]), ("walk", cycle(8, lambda t: go(t, False))), ("ore", cycle(8, lambda t: go(t, True))), ("die", [m_(fall(hand)[i], k=t) for i, t in ((1, .3), (3, .65), (5, 1.))])], dict(stride=stride)

def hwacha(name):
    """A two-wheeled cart whose box looses a hundred rockets."""
    r = .62; turn = 2 * np.pi * r / 8
    @remembers
    def m_(rolled=0., tilt=0., left=1., sway=0., k=0., kick=0.):
        m = Mesh(); m.begin(None)
        for y in (-.66, .66): loose_wheel(m, 0, y, r, rolled, k)
        m.xf = (roll(10 * k) @ pitch(8 * k), V(-kick, 0, -.5 * k))
        for y in (-.36, .36): m.beam((-1.75, y * .7, .62), (.75, y, .80), .10, engines.OAK, "wood")
        m.beam((-1.70, -.36, .63), (-1.70, .36, .63), .08, engines.OAK, "wood"); m.beam((0, -.6, .66), (0, .6, .66), .12, engines.OAK, "wood"); m.beam((-.95, 0, .66), (-.95, 0, .05), .07, engines.OAK, "wood", up=(1, 0, 0))
        R = pitch(-(26 + tilt)); q = lambda *p: V(.10, 0, 1.18) + R @ V(*p)
        for y in (-.36, .36): m.beam((.05, y, .78), tuple(q(0, y, 0)), .09, engines.OAK, "wood", up=(1, 0, 0))
        m.box(q(0, 0, 0), (.80, .98, .66), (.24, .12, .06), "wood", R)
        for y in (-.50, .50): m.box(q(0, y, 0), (.60, .03, .46), T, "cloth", R)
        m.box(q(0, 0, .335), (.60, .80, .03), T, "cloth", R)
        for x in (-.40, .40):
            for z in (-.33, .33): m.beam(q(x, -.52, z), q(x, .52, z), .06, engines.OAK, "wood", .06, R[:, 2])
        for i in range(8):
            for j in range(5):
                c, x = q(.41, -.42 + .12 * i, -.24 + .12 * j), R[:, 0]; m.ball(c, .040, (.015, .012, .012), "wood", R, 7, 4)
                if (i * 5 + j * 3) % 13 / 13 < left: m.tube([c, c + x * .24], .014, STRAW, "wood", n=5); m.tube([c + x * .10, c + x * .20], .026, (.45, .10, .05), "cloth", n=6); m.tube([c + x * .24, c + x * .33], [.024, .002], STEEL, "steel", n=5)
        engines.pennant(m, V(-.30, .50, 1.45), sway); m.xf = None; return m
    return [("idle", [m_()]), ("walk", cycle(4, lambda t: m_(turn * t, sway=2 * np.pi * t))), ("attack", [m_(tilt=t, left=l, kick=c, sway=i * 1.3) for i, (t, l, c) in enumerate(((0, 1, 0), (6, 1, 0), (10, 1, 0), (10, .55, .05), (10, .15, .08), (6, 0, .03), (0, 0, 0)))]), ("die", [m_(k=t, left=.4) for t in (.35, .75, 1.)])], dict(stride=turn)

# --- Engines with a crew -------------------------------------------------------------------------------------------

PUSH = P(FREE, pel=g(0, 0, .90), lean=26., nod=-14., hR=g(.40, -.16, -.10), hL=g(.40, .16, -.10), fR=g(-.10, -.12, 0), fL=g(.12, .12, 0))
def crewed(name):
    """A gun on two wheels and the two men who push and serve it."""
    shape, who, arms = (engines.scorpion, ("engineer", "engineer"), {}) if name == "scorpion" else (engines.bombard, ("gunner", "engineer"), dict(tool=linstock)); r, back = (.52, -1.50) if name == "scorpion" else (.56, -1.62); stride = np.pi * r     # half a turn of the wheel to two steps
    @remembers
    def m_(p, q, t=None, k=0., armed=False, **parts):
        m = Mesh(); m.begin(None)
        shape(m, stride * (t or 0.), wreck=k, stowed=not armed, **parts)
        for s, x, w in ((1, p, {**WEAR[who[0]], **(arms if armed else {})}), (-1, q, WEAR[who[1]])): m.xf = (yaw(-s * 55 * k), V(back - .40 * k, s * (.44 + .25 * k), 0)); person(m, x, w)
        m.xf = None; return shift(m, .45)
    hold = P(PUSH, pel=g(0, 0, .945), lean=12., nod=2., fR=g(-.04, -.12, 0), fL=g(.06, .12, 0), hR=g(.43, -.16, -.20), hL=g(.43, .16, -.20))
    if name == "scorpion":
        wind = [P(hold, pel=g(-.02, 0, .90), lean=l, nod=8., hR=g(.36, -.16, z), hL=g(.40, .16, -z - .36)) for l, z in ((22., -.02), (14., -.34))]
        flinch = P(hold, lean=-3., nod=-4., hR=g(.34, -.20, -.06), hL=g(.34, .20, -.10))
        one = [(0, hold), (.25, P(hold, lean=22.)), (.42, P(hold, lean=24.)), (.5, flinch), (.62, flinch), (.72, wind[0]), (.80, wind[1]), (.88, wind[0]), (1., hold)]
        two = [(0, hold), (.25, P(hold, lean=16.)), (.42, P(hold, lean=17.)), (.5, P(flinch, twist=12.)), (.62, hold), (.80, P(hold, lean=30., hR=g(.46, -.05, .16))), (.90, P(hold, lean=26., hR=g(.50, .02, .10))), (1., hold)]
        parts = lambda u: dict(pull=float(np.interp(u * 6, range(7), (1, 1, 1, 0, 0, .5, .97))), bolt=not .42 < u < .88, kick=float(np.interp(u * 6, range(7), (0, 0, 0, .05, .01, 0, 0))))
        rest = lambda i: (idle(hold)[i], idle(hold)[(i + 2) % 4], {})
    else:
        up = P(FREE, hR=g(.24, -.24, .0), wdir=g(.10, -.02, 1), wup=g(1, 0, 0), hL=g(.10, .26, -.40)); lit = P(up, fR=g(-.14, -.12, 0), fL=g(.18, .12, 0), lean=14., hR=g(.34, -.20, .02), wdir=g(.90, -.34, .02), wup=g(0, 0, 1))
        ears = P(FREE, lean=12., nod=12., twist=0., hR=g(.06, -.15, .30), hL=g(.06, .15, .30), fR=g(-.10, -.13, 0), fL=g(.12, .13, 0), pel=g(-.06, 0, .88))
        one = [(0, up), (.25, mix(up, lit, .7)), (.42, lit), (.5, P(lit, lean=-4., hR=g(.24, -.26, .10), wdir=g(.80, -.34, .40))), (.70, mix(up, lit, .3)), (1., up)]; two = [(0, hold), (.25, ears), (.42, P(ears, lean=16.)), (.5, P(ears, lean=2., pel=g(-.12, 0, .90))), (.64, ears), (.84, PUSH), (1., hold)]
        parts = lambda u: dict(kick=float(np.interp(u * 6, range(7), (0, 0, 0, .22, .20, .10, 0))))
        rest = lambda i: (idle(up)[i], idle(hold)[(i + 2) % 4], {})
    fight = lambda u: m_(play(one, u), play(two, u), armed=True, sway=6 * u, **parts(u)); att = Cycle(fight(i / 6) for i in range(7)); att.again = fight
    gone = [fall(play(x, 0.), False, 25, True) for x in (one, two)]; fallen = lambda u: m_(gone[0][round(24 * u)], gone[1][round(24 * max(0, u - .08))], k=float(smooth(u * 1.15)), armed=True, sway=2 * u); die = Cycle(fallen(t) for t in np.linspace(.2, 1, 5)); die.again = lambda u: fallen(.2 + .8 * u)
    push = lambda t, o: walk(t + o, PUSH, stride, .15, .7, arms=(0, 0), lift=.09)
    return [("idle", [m_(a, b, armed=True, sway=i) for i in range(4) for a, b, _ in [rest(i)]]), ("walk", cycle(8, lambda t: m_(push(t, 0), push(t, .5), t, sway=2 * np.pi * t))), ("attack", att), ("die", die)], dict(stride=stride)
def linstock(m, at, W, J): shaft(m, at, W, -.95, .62, .017); m.tube([at + W @ V(.60, 0, 0), at + W @ V(.70, 0, .03), at + W @ V(.76, 0, .0)], [.022, .026, .008], ROPE_, "straw", n=7); m.ball(at + W @ V(.765, 0, 0), .018, (.9, .25, .03), "horn", n=6, k=4)
ROPE_ = engines.ROPE

# Maker, cell in metres (width, height, foot), pixels per metre in the atlas, and size in the game relative to a person.
SPECIAL = {**{n: (footman, (6.4, 5.4, 2.0) if n in ("reislaufer", "schiltron_spearman") else (5.6, 4.6, 1.7), 48, 1.0) for n in FOOTMEN},
           **{n: (horseman, (8.4, 7.5, 2.6) if n == "steppe_lancer" else (6.6, 6.4, 2.1), 44, .92) for n in RIDERS},
           "battle_elephant": (elephant, (8.0, 7.6, 2.7), 30, .72), "elephant_archer": (elephant, (8.0, 8.4, 2.7), 30, .74),
           "scorpion": (crewed, (7.0, 5.0, 2.2), 38, .85), "bombard_cannon": (crewed, (7.0, 4.8, 2.2), 38, .85),
           "war_elephant": (elephant, (8.0, 8.4, 2.7), 29, .80), "ballista_elephant": (elephant, (8.0, 8.4, 2.7), 29, .80),
           "war_wagon": (war_wagon, (7.4, 6.4, 2.7), 30, .80), "hwacha": (hwacha, (4.6, 4.6, 1.7), 38, .85), "trade_cart": (trade_cart, (5.8, 5.0, 2.1), 34, .85)}

if __name__ == "__main__":
    out, *names = sys.argv[sys.argv.index("--") + 1:]; stage.RAW = os.path.abspath(out)
    for name in names or SPECIAL: render(name, *SPECIAL[name], paint=lambda tags: dict)
