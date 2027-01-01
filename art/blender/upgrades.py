"""How soldiers look once their kind has been improved. Each moves as some unit of units.py or specials.py does, in other clothes.

  Blender -b -P upgrades.py -- OUT [NAME...]     plain sheets, OUT/NAME.png and NAME.txt, for art/kit/paint_units.py"""
import sys, os, functools
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import specials
from specials import *

GILT, BRIGHT, SNOW, SHOE = (.66, .44, .12), (.60, .61, .63), (.60, .57, .52), (.27, .28, .30)

# --- Helmets -------------------------------------------------------------------------------------------------------

def crest(col=T, k=1.0):
    """A plume that stands up from the helmet and falls back."""
    def f(m, h, R, s, cover, J):
        p, sw = at_head(h, R, s), J["sway"]; path = curve([p(0, 0, .12), p(-.02, 0, .12 + .13 * k), p(-.16 * k, .01 * sw, .12 + .16 * k), p(-.27 * k, .03 * sw, .12), p(-.27 * k, .04 * sw, .12 - .12 * k)], 6, .5)
        m.tube(path, ramp([0, .2, .55, .85, 1], [.014, .040, .058, .046, .008], np.linspace(0, 1, len(path))) * (.6 + .4 * k), col, "hair", n=9)
    return f
def comb(m, h, R, s, cover, J): m.tube([h + R @ V(-.005 + .125 * np.cos(a), 0, .055 + .125 * np.sin(a)) * s for a in np.linspace(0, np.pi, 11)], [(.008, .030)] * 11, GILT, "gold", side=R @ V(0, 1, 0), n=8)
def bascinet(col=BRIGHT, snout=True):
    """A pointed helmet over mail, its visor shut."""
    def f(m, h, R, s, cover, J):
        coif(IRON)(m, h, R, s, cover, J); m.turned(h + R @ V(-.012, 0, .01) * s, R @ pitch(-6), [(.114, -.10), (.116, .0), (.104, .07), (.068, .135), (.010, .195)], col, "steel", 18)
        if snout: m.tube([h + R @ V(.045, 0, -.025) * s, h + R @ V(.115, 0, -.03) * s, h + R @ V(.175, 0, -.045) * s], [(.095, .085), (.066, .060), (.010, .010)], col, "steel", side=R @ V(0, 1, 0), n=14); m.beam(h + R @ V(.108, -.060, .035) * s, h + R @ V(.108, .060, .035) * s, .014, (.02, .02, .02), "leather", .014)
    return f
def crown(r=.118, z=.045, high=.07):
    """A gilt circlet with points."""
    def f(m, h, R, s, cover, J):
        p = at_head(h, R, s); m.tube([p(r * np.cos(a), r * np.sin(a), z) for a in around], .014, GILT, "gold", n=6, cap=False)
        for a in np.linspace(0, 2 * np.pi, 9)[:-1]: m.tube([p(r * np.cos(a), r * np.sin(a), z), p(r * 1.06 * np.cos(a), r * 1.06 * np.sin(a), z + high)], [.018, .004], GILT, "gold", n=5)
    return f
def feathers(n=7, L=.42, col=(T, WHITE), at=(-.06, 0, .08), lean=.45, spread=1.0):
    """A standing fan of long feathers behind the head."""
    def f(m, h, R, s, cover, J):
        o = h + R @ V(*at) * s
        for i, a in enumerate(np.linspace(-spread, spread, n)): d = R @ unit(V(-lean, np.sin(a), np.cos(a))); m.tube([o, o + d * L * .5, o + d * L * .85, o + d * L], [(.010, .006), (.034, .007), (.036, .007), (.006, .004)], col[i % len(col)], "hair", side=R @ V(0, np.cos(a), -np.sin(a)), n=6)
    return f

# --- Arms and clothes ----------------------------------------------------------------------------------------------

def halberd(m, at, W, J):
    shaft(m, at, W, -1.0, 1.10, .019); c = at + W @ V(.92, 0, 0)
    m.plate([(-.15, .02), (.15, .02), (.19, .27), (.02, .32), (-.17, .24)], .030, BRIGHT, "steel", c, W); m.plate([(-.05, -.02), (.05, -.02), (-.01, -.20)], .030, BRIGHT, "steel", c, W)
    m.loft([[c + W @ V(x, a, b) for a, b in ((0, r), (.4 * r, 0), (0, -r), (-.4 * r, 0))] for x, r in ((.14, .022), (.22, .034), (.50, .003))], BRIGHT, "steel")
def great_sword(m, at, W, J): sword(m, at, W, J, 1.18, .042); m.beam(at + W @ V(.065, 0, -.16), at + W @ V(.065, 0, .16), .030, GILT, "gold", .026); m.tube([at, at - W[:, 0] * .22], .018, DARK, "leather", n=7); m.ball(at - W[:, 0] * .24, .032, GILT, "gold", n=7, k=5)
def long_sword(m, a, W, J): sword(m, a, W, J, .92, .036)
def harness(col=BRIGHT, mat="steel"):
    """Back and breast plates."""
    return lambda m, J: m.ball(J["chest"] + J["C"] @ V(0, 0, -.02), V(.170, .190, .245) * J["bulk"], col, mat, J["C"], 18, 10, lambda q: np.stack([q[:, 0] * (1 + .10 * (q[:, 0] > 0)), q[:, 1], np.clip(q[:, 2], -.8, .75)], 1))
def tassets(col=BRIGHT, mat="steel"):
    """Plates over the hips."""
    def f(m, J):
        for a in np.linspace(.5, 2 * np.pi - .5, 7): q = J["pel"] + J["B"] @ V(.17 * np.cos(a) * J["bulk"], .20 * np.sin(a) * J["bulk"], -.04); m.box(q, (.022, .125, .20), col, mat, J["B"] @ yaw(np.degrees(a)) @ pitch(-12))
    return f
def pavise(m, J):
    """A standing shield carried on the back."""
    C, c = J["C"], J["chest"]; n = unit(C @ V(-1, 0, .06)); x = unit(C @ V(0, 1, 0)); R = np.stack([x, n, np.cross(x, n)], 1); o = c + C @ V(-.235, 0, -.10)
    P_ = np.array([(-.25, .42), (.25, .42), (.27, 0), (.25, -.46), (-.25, -.46), (-.27, 0)])
    m.plate(P_ * 1.05, .030, DARK, "leather", o, R); m.plate(P_, .045, T, "wood", o + n * .008, R); m.plate(np.array(bar(.055, .40)), .030, WHITE, "cloth", o + n * .034, R)
def banner(m, J):
    """A narrow flag on a pole strapped to the back."""
    a = J["chest"] + J["C"] @ V(-.19, 0, -.10); up = unit(J["C"] @ V(-.10, 0, 1)); m.tube([a, a + up * 1.18], .012, (.10, .07, .05), "wood", n=6); side = unit(J["C"] @ V(-1, .25 * J["pose"]["sway"], 0))
    m.loft([[a + up * z + side * .30 * t + J["C"] @ V(0, .025 * np.sin(6 * t + 5 * z + J["pose"]["sway"]), 0) for t in np.linspace(0, 1, 6)] for z in np.linspace(.48, 1.17, 9)], T, "cloth", cap=False, closed=False); m.tube([a + up * 1.17, a + up * 1.17 + side * .31], .010, (.10, .07, .05), "wood", n=5)
def plumed(col=T):
    """A tuft between the horse's ears."""
    def f(m, J): b = J["b"]; o = J["fwd"](b["head"][0]) + J["HR"] @ V(0, 0, b["headr"][0][1] * 1.05); m.tube([o, o + J["HR"] @ V(.02, 0, .16), o + J["HR"] @ V(-.10, 0, .25), o + J["HR"] @ V(-.22, 0, .17)], [.014, .040, .046, .010], col, "hair", n=8)
    return f
def chest_plate(col, mat):
    """Armour across a mount's chest."""
    def f(m, J): m.ball(J["at"]((.57, 0, 1.10)), V(.15, .255, .27) * J["b"]["thick"], col, mat, J["T"], 16, 10)
    return f
gold_guards = pauldrons(GILT, "gold", .105)
PLATE = dict(sleeve=BRIGHT, sleevemat="steel", greaves="steel", legs=BRIGHT, boots=SHOE, glove=IRON, pouch=False, hairy=False)
GUARD = [(-.25, .34), (0, .38), (.25, .34), (.25, .0), (.16, -.28), (0, -.46), (-.16, -.28), (-.25, .0)]

W_, M_ = WEAR, MOUNT
GEAR = {     # name: (whose movements, clothes, mount)
    # Swords
    "man_at_arms": ("militia", like(W_["militia"], hat=[coif(), kettle], legs=IRON, greaves="mail", skirt=(.42, T, "cloth", .18), off=board(HEATER, T, 1.05, [(bar(.045, .24), WHITE)])), None),
    "long_swordsman": ("militia", like(W_["militia"], **PLATE, hat=[bascinet(), crest(T, .9)], bulk=1.14, skirt=(.66, T, "cloth", .18), extra=[harness(), pauldrons(BRIGHT, "steel")], tool=long_sword, off=board(GUARD, T, 1.0, [([(-.25, .06), (.25, .06), (.25, -.06), (-.25, -.06)], WHITE)], BRIGHT)), None),
    "champion": ("samurai", like(W_["militia"], **PLATE, hat=[great_helm, crown(.124, .06), crest(T, 1.25)], bulk=1.20, pad=.012, skirt=(.60, T, "cloth", .185), off=None, extra=[harness(), pauldrons(GILT, "gold", .125), tassets(), cape(T, .98, width=.24)], tool=great_sword), None),
    # Spears
    "pikeman": ("spearman", like(W_["spearman"], hat=[coif(), cone_helm(BRIGHT, "steel", None, None, .22)], sleeve=IRON, sleevemat="mail", extra=[harness()], legs=(.17, .14, .11), tool=lance(3.3, 1.25, .5)), None),
    "halberdier": ("spearman", like(W_["spearman"], **PLATE, hat=[bascinet(BRIGHT, False), comb, crest(T, 1.1)], bulk=1.12, extra=[harness(), pauldrons(BRIGHT, "steel", .12), tassets()], skirt=(.56, T, "cloth", .18), tool=halberd), None),
    # Bows
    "crossbowman": ("repeater", like(W_["archer"], bracer=None, top=T, sleeve=(.42, .34, .22), skirt=(.54, T, "cloth", .175), pad=.018, hat=[coif((.42, .35, .24), "cloth"), kettle], extra=[quiver], off=None, tool=crossbow), None),
    "arbalester": ("repeater", like(W_["archer"], bracer=None, top=T, sleeve=IRON, sleevemat="mail", skirt=(.50, T, "cloth", .18), pad=.014, bulk=1.08, legs=IRON, greaves="mail", hat=[bascinet(BRIGHT, False), crest(T, .8)], extra=[harness(), pauldrons(BRIGHT, "steel"), pavise], off=None, tool=crossbow), None),
    "elite_skirmisher": ("skirmisher", like(W_["skirmisher"], top=IRON, topmat="scale", sleeve=T, hat=[coif(), cone_helm(BRIGHT, "steel", T, None, .20)], pad=.012, legs=WOOLB, extra=[cape(T, .60)], off=board(HIDE_, T, .92, [(bar(.03, .24), WHITE), (bar(.15, .03), WHITE)], BRIGHT)), None),
    "heavy_horse_archer": ("horse_archer", like(W_["horse_archer"], top=BRIGHT, topmat="scale", sleeve=BRIGHT, sleevemat="scale", bulk=1.08, hat=[coif(IRON), cone_helm(GILT, "gold", T, None, .22)], extra=[quiver, cape(T, .75)], legs=IRON, greaves="scale"), (M_["horse_archer"][0], [blanket(-.80, .62, .66, BRIGHT, "scale", .012, .035), blanket(-.34, .30, .80, T, "cloth", .02, .045), crinet(BRIGHT, "scale"), plumed(), saddle, reins])),
    # Light horse
    "light_cavalry": ("scout", like(W_["scout"], top=IRON, topmat="mail", sleeve=IRON, sleevemat="mail", hat=[coif(), cone_helm(BRIGHT, "steel", T)], off=round_shield(halves(T, WHITE), .25, BRIGHT)), (like(M_["scout"][0], coat=(.30, .15, .07)), [blanket(-.52, .34, .74, T, "cloth", .03), saddle, reins])),
    "hussar": ("scout", like(W_["scout"], top=T, sleeve=T, skirt=(.62, T, "cloth", .175), legs=(.34, .07, .05), hat=[fur_cap((.07, .05, .04)), feathers(3, .40, (WHITE, T), (.0, .03, .13), .25)], extra=[pelt, sash, straps], tool=lambda m, a, W, J: sword(m, a, W, J, .88, .036, .18), off=None), (like(M_["scout"][0], coat=(.42, .39, .35), points=(.20, .18, .17)), [blanket(-.72, .36, .60, T, "cloth", .035), blanket(-.50, .30, .86, SPOTS, "hair", .01, .045), plumed(WHITE), saddle, reins])),
    # Knights
    "cavalier": ("knight", like(W_["knight"], hat=[great_helm, crest(T, 1.2)], extra=[harness(), pauldrons(BRIGHT, "steel", .115)], tool=long_sword, off=board(HEATER, T, 1.05, [(bar(.045, .24), WHITE), (bar(.17, .045), WHITE)], BRIGHT)), (like(M_["knight"][0], coat=(.20, .09, .04)), [blanket(-.80, .62, .44, lambda i, j: T if int(i * 4) % 2 == 0 else WHITE, "cloth", .035), crinet(BRIGHT, "steel"), chest_plate(BRIGHT, "steel"), plumed(), saddle, reins])),
    "paladin": ("knight", like(W_["knight"], hat=[great_helm, crown(.126, .05, .09), crest(WHITE, 1.3)], sleeve=BRIGHT, legs=BRIGHT, boots=GILT, bulk=1.18, extra=[harness(), pauldrons(GILT, "gold", .135), cape(T, 1.0, width=.25)], tool=lambda m, a, W, J: sword(m, a, W, J, 1.0, .042), off=board(GUARD, WHITE, 1.05, [(bar(.045, .30), T), (bar(.19, .045), T)], GILT)), (like(M_["knight"][0], coat=SNOW, points=(.50, .46, .41), thick=1.12), [blanket(-.80, .62, .40, T, "cloth", .035), blanket(-.80, .62, .80, BRIGHT, "scale", .008, .045), crinet(BRIGHT, "scale"), chest_plate(GILT, "gold"), plumed(WHITE), saddle, reins])),
    "heavy_camel": ("camel", like(W_["camel"], top=BRIGHT, topmat="scale", sleeve=IRON, sleevemat="mail", pad=.014, bulk=1.08, hat=[coif(), turban(T), cone_helm(GILT, "gold", None, None, .27)], extra=[cape(WHITE, .85), sash], off=round_shield(halves(T, GILT, 6), .29, GILT)), (like(M_["camel"][0], coat=(.50, .36, .20)), [blanket(-.60, .50, .96, T, "cloth", .03), blanket(-.44, .36, 1.34, BRIGHT, "scale", .008, .045), crinet(BRIGHT, "scale"), plumed(), reins])),
    # The guard of each people
    "elite_longbowman": ("longbowman", like(W_["longbowman"], hat=[bascinet(BRIGHT, False), crest(T, .9)], extra=[quiver, harness(), pauldrons(BRIGHT, "steel")], off=bow(1.02, (.42, .22, .07))), None),
    "elite_axe_thrower": ("axe_thrower", like(W_["axe_thrower"], top=BRIGHT, topmat="scale", hat=[cone_helm(GILT, "gold", T, (IRON, "mail"), .18)], extra=[cape((.17, .11, .06), .60, "hair", .24)], belt=GILT), None),
    "elite_berserk": ("berserk", like(W_["berserk"], top=IRON, topmat="mail", sleeve=IRON, sleevemat="mail", cuff=.45, hat=[fur_cap((.36, .34, .31)), nasal], extra=[cape((.36, .34, .31), .95, "hair", .26), ring_(GILT, "gold", .018, (.14, .17), .18)], tool=lambda m, a, W, J: axe(m, a, W, J, 1.7, BRIGHT)), None),
    "elite_samurai": ("samurai", like(W_["samurai"], top=DARKT, extra=[plates, banner], hat=[kabuto, lambda m, h, R, s, c, J: [m.tube([at_head(h, R, s)(.11, k * .02, .08), at_head(h, R, s)(.12, k * .14, .20), at_head(h, R, s)(.10, k * .15, .36)], [(.018, .007), (.026, .006), (.003, .003)], GILT, "gold", n=6) for k in (-1, 1)]], sleeve=GILT, sleevemat="scale"), None),
    "elite_repeater": ("repeater", like(W_["repeater"], top=BRIGHT, hat=[cone_helm(GILT, "gold", T, (T, "scale"), .20), crest(T, .9)], extra=[quiver, gold_guards, cape(T, .72)]), None),
    "elite_cataphract": ("cataphract", like(W_["cataphract"], top=BRIGHT, sleeve=BRIGHT, legs=BRIGHT, boots=SHOE, skirt=(.50, BRIGHT, "scale", .19), hat=[coif(BRIGHT, "scale"), cone_helm(GILT, "gold", T), crest(T, 1.3)], extra=[gold_guards, cape(T, 1.0, width=.25)], off=round_shield(halves(T, GILT, 6), .29, GILT)), (M_["cataphract"][0], [blanket(-.80, .62, .48, BRIGHT, "scale", .010, .035), blanket(-.40, .34, .84, T, "cloth", .02, .045), crinet(GILT, "scale"), chest_plate(GILT, "scale"), plumed(), saddle, reins])),
    "elite_mangudai": ("mangudai", like(W_["mangudai"], top=BRIGHT, topmat="scale", hat=[fur_cap((.20, .13, .07)), cone_helm(GILT, "gold", T, None, .28)], extra=[*W_["mangudai"]["extra"], cape(T, .70)]), (M_["mangudai"][0], [blanket(-.62, .50, .72, BRIGHT, "scale", .010, .035), blanket(-.32, .28, .90, T, "cloth", .02, .045), crinet(IRON, "scale"), plumed(), saddle, reins])),
    "elite_mameluke": ("mameluke", like(W_["mameluke"], top=GILT, topmat="scale", hat=[coif(IRON), turban(WHITE), cone_helm(GILT, "gold", T, None, .28)], extra=[cape(T, .95), gold_guards]), (M_["mameluke"][0], [blanket(-.62, .52, .90, T, "cloth", .035), blanket(-.42, .34, 1.40, GILT, "scale", .008, .045), crinet(GILT, "scale"), plumed(), reins])),
    "elite_brother_knight": ("brother_knight", like(W_["brother_knight"], hat=[great_helm, crown(.124, .05, .08)], greaves="steel", legs=BRIGHT, boots=SHOE, extra=[pauldrons(BRIGHT, "steel", .125), cape(WHITE, 1.0, width=.27)], off=board(GUARD, WHITE, 1.05, [(bar(.045, .28), T), (bar(.19, .045), T)], GILT)), None),
    "elite_reislaufer": ("reislaufer", like(W_["reislaufer"], sleeve=BRIGHT, sleevemat="steel", hat=[beret, feathers(4, .36, (T, WHITE), (-.04, .04, .10), .8)], extra=[harness(), pauldrons(BRIGHT, "steel", .12), tassets()], tool=lance(3.6, 1.35, .6)), None),
    "elite_schiltron_spearman": ("schiltron_spearman", like(W_["schiltron_spearman"], sleeve=IRON, sleevemat="mail", hat=[bascinet(BRIGHT, False), crest(T, .8)], extra=[harness(), plaid, pauldrons(BRIGHT, "steel")], tool=lance(3.0, 1.2, .5)), None),
    "elite_janissary": ("janissary", like(W_["janissary"], hat=[tall_felt, feathers(3, .34, (T, WHITE), (.09, 0, .10), .1, .4)], top=IRON, topmat="mail", sleeve=T, skirt=(.16, T, "cloth", .175), extra=[harness(GILT, "gold"), cape((.20, .12, .07), .55, "hair", .20), straps]), None),
    "elite_khevsur": ("khevsur", like(W_["khevsur"], top=BRIGHT, topmat="scale", hat=[coif(BRIGHT), cone_helm(GILT, "gold", T, None, .19)], extra=[pauldrons(BRIGHT, "steel"), cape(T, .90)], legs=IRON, greaves="mail", off=round_shield(T, .22, GILT)), None),
    "elite_chewa_warrior": ("chewa_warrior", like(W_["chewa_warrior"], hat=[mane, feathers(5, .32, (T, WHITE), (-.02, 0, .10), .3)], extra=[ring_((.24, .12, .045), "hair", .055), harness(GILT, "scale"), cape(T, .90, width=.25), sash], off=round_shield(halves(GILT, T, 8), .33, GILT)), None),
    "elite_urumi_fighter": ("urumi_fighter", like(W_["urumi_fighter"], hat=[bun, headband, crown(.100, .07, .09)], skirt=(.46, T, "cloth", .17), extra=[sash, harness(GILT, "gold"), gold_guards], off=round_shield(halves(T, GILT, 8), .25, GILT)), None),
    "elite_bamboo_archer": ("bamboo_archer", like(W_["bamboo_archer"], top=(.30, .08, .04), topmat="scale", hat=[leaf_hat, lambda m, h, R, s, c, J: m.turned(h + R @ V(0, 0, .14) * s, R, [(.050, 0), (.030, .04), (.014, .10), (.002, .15)], GILT, "gold", 10), crest(T, .7)], extra=[quiver, pauldrons(T, "scale", .12), sash], off=bow(.90, BAMBOO)), None),
    "elite_jaguar_warrior": ("jaguar_warrior", like(W_["jaguar_warrior"], hat=[jaguar_head, feathers(9, .46, (T, (.05, .22, .10)), (-.08, 0, .06), .55)], extra=[sash, ring_(GILT, "gold", .030, (.15, .17), .17)], off=round_shield(halves(T, GILT, 10), .33, GILT)), None),
    "elite_sling_guard": ("sling_guard", like(W_["sling_guard"], hat=[feather_helm, feathers(7, .36, (T, WHITE), (.02, 0, .08), .25)], extra=[harness(GILT, "gold"), cape(T, .80)], off=board(SQUARE, GILT, 1.05, [(bar(.21, .07), T)], GILT)), None),
    "elite_jinete": ("jinete", like(W_["jinete"], top=T, hat=[coif(), skull(BRIGHT), crest(T, 1.0)], extra=[javelins, harness(), cape(WHITE, .70)], off=board(HEART, WHITE, 1.1, [(bar(.05, .20), T), (bar(.20, .04), T)], GILT)), (M_["jinete"][0], [blanket(-.66, .44, .70, T, "cloth", .03), blanket(-.30, .26, .92, GILT, "cloth", .01, .045), plumed(), saddle, reins])),
    "elite_tuareg_raider": ("tuareg_raider", like(W_["tuareg_raider"], top=WHITE, topmat="cloth", hat=[veil, crown(.112, .05, .05)], extra=[javelins, cape(T, 1.0, width=.25), ring_(GILT, "gold", .020)], off=board(HIDE_, WHITE, 1.12, [(bar(.03, .24), T), (bar(.14, .04), T)], GILT)), (like(M_["tuareg_raider"][0], coat=(.72, .66, .56), points=(.58, .50, .40)), [blanket(-.62, .50, .92, T, "cloth", .03), blanket(-.42, .34, 1.34, GILT, "cloth", .01, .045), plumed(), reins])),
    "elite_druzhina_rider": ("druzhina_rider", like(W_["druzhina_rider"], top=GILT, hat=[coif(BRIGHT), cone_helm(GILT, "gold", T, None, .33)], extra=[pauldrons(BRIGHT, "steel", .12), cape(T, 1.0, width=.25)], off=board(KITE, T, 1.08, [(bar(.04, .34), GILT), (bar(.15, .04), GILT)], GILT)), (M_["druzhina_rider"][0], [blanket(-.80, .62, .60, BRIGHT, "scale", .010, .035), blanket(-.46, .32, .84, T, "cloth", .02, .045), crinet(BRIGHT, "scale"), plumed(), saddle, reins])),
    "elite_winged_hussar": ("winged_hussar", like(W_["winged_hussar"], hat=[tail_helm(GILT), crest(T, 1.0)], extra=[harness(), gold_guards, pelt, wings], legs=BRIGHT, greaves="steel"), (like(M_["winged_hussar"][0], coat=(.48, .45, .40), points=(.28, .25, .22)), [blanket(-.72, .40, .58, T, "cloth", .035), blanket(-.50, .30, .88, GILT, "cloth", .01, .045), crinet(BRIGHT, "steel"), plumed(WHITE), saddle, reins])),
    "elite_black_rider": ("black_rider", like(W_["black_rider"], hat=[tail_helm(BLACK), crest(T, 1.3)], extra=[pauldrons(GILT, "gold", .12), cape(T, 1.0, width=.25), sash]), (M_["black_rider"][0], [blanket(-.80, .62, .56, BLACK, "steel", .010, .035), blanket(-.44, .32, .82, T, "cloth", .02, .045), crinet(BLACK, "steel"), chest_plate(BLACK, "steel"), plumed(), saddle, reins])),
    "elite_mandekalu_rider": ("mandekalu_rider", like(W_["mandekalu_rider"], hat=[turban(WHITE), cone_helm(GILT, "gold", T, None, .30), crest(T, 1.1)], extra=[harness(GILT, "gold"), cape(T, .90)], off=round_shield(halves(T, GILT, 8), .31, GILT)), (M_["mandekalu_rider"][0], [blanket(-.80, .62, .50, lambda i, j: T if int(i * 5) % 2 == 0 else (.60, .50, .32), "cloth", .045), crinet(T, "cloth"), chest_plate(GILT, "gold"), plumed(), saddle, reins])),
    "elite_sowar": ("sowar", like(W_["sowar"], top=BRIGHT, topmat="scale", hat=[turban(T), feathers(3, .30, (GILT, WHITE), (.07, 0, .12), .1, .5)], extra=[sash, harness(GILT, "gold"), cape(T, .90)], off=round_shield(halves(T, GILT, 8), .28, GILT)), (M_["sowar"][0], [blanket(-.80, .62, .58, BRIGHT, "scale", .010, .035), blanket(-.56, .40, .82, T, "cloth", .03, .045), crinet(GILT, "scale"), plumed(), saddle, reins])),
    # Units that several peoples have, and their guard
    "elite_eagle_warrior": ("eagle_warrior", like(W_["eagle_warrior"], hat=[eagle_head, feathers(7, .50, (T, WHITE), (-.10, 0, .04), .75, .85)], belt=GILT, extra=[sash, cape(lambda i, j: GILT if i > .86 else T if i > .45 else WHITE, .98, "hair", .27), ring_(GILT, "gold", .034, (.15, .17), .17), lambda m, J: m.ball(J["chest"] + J["C"] @ V(.135, 0, .01), V(.016, .085, .085), GILT, "gold", J["C"], 14, 6)], off=feather_shield(halves(T, GILT, 8), .33, GILT, (T, WHITE))), None),
    "elite_steppe_lancer": ("steppe_lancer", like(W_["steppe_lancer"], top=BRIGHT, sleeve=BRIGHT, sleevemat="scale", bulk=1.08, hat=[fur_cap((.15, .085, .04)), cone_helm(GILT, "gold", T, (IRON, "mail"), .30), crest(T, 1.1)], extra=[sash, gold_guards, cape(T, .85)]), (like(M_["steppe_lancer"][0], coat=(.055, .04, .035), points=(.02, .018, .016), thick=1.02), [blanket(-.80, .62, .62, BRIGHT, "scale", .010, .035), blanket(-.50, .32, .80, T, "cloth", .03, .045), crinet(BRIGHT, "scale"), chest_plate(GILT, "scale"), plumed(), saddle, reins])),
    "heavy_camel_archer": ("camel_archer", like(W_["camel_archer"], top=BRIGHT, topmat="scale", sleeve=BRIGHT, sleevemat="scale", pad=.014, bulk=1.08, skirt=(.40, T, "cloth", .185), legs=IRON, greaves="scale", hat=[coif(IRON), turban(T), cone_helm(GILT, "gold", T, None, .30)], extra=[quiver, gold_guards, cape(T, .80)], off=bow(.66, (.45, .12, .05))), (like(M_["camel_archer"][0], coat=(.42, .27, .14)), [blanket(-.62, .52, .94, lambda i, j: T if .12 < i < .88 else GILT, "cloth", .03), blanket(-.46, .38, 1.36, BRIGHT, "scale", .008, .045), crinet(GILT, "scale"), plumed(), reins])),
}

# --- Engines, elephants and wagons: the same makers with some parts exchanged --------------------------------------

def on_ram(f):
    """Roof and sides under iron plates."""
    def g_(m, roll_=0., swing=0., sway=0., wreck=0., whole=False):
        f(m, roll_, swing, sway, wreck, whole); k = wreck; m.xf = (roll(9 * k) @ pitch(-7 * k), V(0, 0, -.38 * k)) if k else None; steel = (.23, .24, .26)
        for s in (-1, 1):
            for i in range(5):
                if k and not whole and i % 2: continue
                x = -1.10 + i * .55
                for j, (y0, z0, y1, z1) in enumerate(((.16, 2.06, .53, 1.50), (.50, 1.55, .86, .95))): m.beam((x, s * y0, z0), (x, s * y1, z1), .54, steel if i % 2 == 0 else engines.TEAM, "steel" if i % 2 == 0 else "cloth", .05, up=(0, 1, 0))
            m.beam((-1.35, s * .76, .74), (1.35, s * .76, .74), .05, engines.OAK, "wood", .34)
        m.beam((-1.50, 0, 2.03), (1.50, 0, 2.03), .17, steel, "steel"); d = swing; m.tube([(1.20 + d, 0, 1.0), (1.45 + d, 0, 1.0)], .215, steel, "steel", n=12); m.tube([(1.60 + d, 0, 1.0), (1.95 + d, 0, 1.06)], [.13, .05], GILT, "gold", n=10)
        m.xf = None; k < .5 and engines.pennant(m, V(-1.3, 0, 2.05), sway)
    return g_
def on_mangonel(f):
    """Iron on the joints, a shield for the crew, a second pennant and a larger stone."""
    def g_(m, roll_=0., arm=10., sway=0., stone=True, wreck=0.):
        f(m, roll_, arm, sway, stone, wreck); k = wreck; m.xf = (roll(-8 * k) @ pitch(8 * k), V(0, 0, -.38 * k)) if k else None; steel = (.23, .24, .26)
        for y in (-.42, .42):
            for x in (-1.0, .30, 1.0): m.box((x, y, .55), (.13, .20, .20), steel, "steel")
            m.box((.30, y, 1.05), (.19, .19, .12), steel, "steel"); m.box((.30, y, 1.62), (.25, .15, .25), steel, "steel")
        for i in range(5):
            y = -.60 + i * .30
            if not (k and i % 2): m.beam((1.34, y, .45), (1.16, y, 1.42), .28, engines.TEAM if i % 2 else engines.PALE, "wood", .06, up=(1, 0, 0))
        for z, x in ((.62, 1.34), (1.24, 1.22)): m.beam((x, -.76, z), (x, .76, z), .05, steel, "steel", .09)
        a = np.radians(180 - arm); d = V(np.cos(a), 0, np.sin(a)); o = V(-.12, 0, .74)
        for t in (.35, .75, 1.12): m.tube([o + d * t, o + d * (t + .09)], .092 - .018 * t, steel, "steel", n=10)
        m.xf = None; engines.pennant(m, V(.30, -.42, 1.62), sway + 1)
    return g_
def on_onager(f):
    """Twice the timber: plank walls, a hand wheel on each side of the winch, a spiked brow, a banner and a stone for two men."""
    h_ = on_mangonel(f)
    def g_(m, roll_=0., arm=10., sway=0., stone=True, wreck=0.):
        h_(m, roll_, arm, sway, stone, wreck); k = wreck; m.xf = (roll(-8 * k) @ pitch(8 * k), V(0, 0, -.38 * k)) if k else None; steel = (.23, .24, .26)
        for s in (-1, 1):
            m.beam((-1.30, s * .47, .86), (.20, s * .47, .86), .05, engines.PALE, "wood", .30); m.beam((-1.30, s * .50, 1.00), (.20, s * .50, 1.00), .05, steel, "steel", .06)
            for x in (-1.1, -.5, .1): m.beam((x, s * .50, .60), (x, s * .50, 1.04), .05, steel, "steel", .07, up=(1, 0, 0))
            c = V(-1.0, s * .66, .72); n = np.linspace(0, 2 * np.pi, 17); m.tube([c + V(.30 * np.cos(a), 0, .30 * np.sin(a)) for a in n], .032, engines.PALE, "wood", side=(0, 1, 0), n=7, cap=False)      # hand wheels
            for i in range(6): a = i * np.pi / 3 + np.radians(arm) * 2; d = V(np.cos(a), 0, np.sin(a)); m.beam(c, c + d * .38, .035, engines.PALE, "wood", up=(0, 1, 0))
            m.beam((.30, s * .42, 1.60), (.30, s * .42, 1.98), .15, engines.OAK, "wood", up=(1, 0, 0)); m.beam((-.60, s * .42, .62), (.24, s * .42, 1.52), .13, engines.OAK, "wood"); m.turned((.30, s * .42, 1.96), np.eye(3), [(.11, 0), (.11, .07), (.05, .12), (.01, .24)], GILT, "gold", 10)
        if k:
            for y in (-.30, .30): m.beam((1.34, y, .45), (1.16, y, 1.42), .28, engines.TEAM, "wood", .06, up=(1, 0, 0))       # its shield stays whole: the painter fills gaps in it with grey
        m.beam((.30, -.55, 1.86), (.30, .55, 1.86), .16, engines.OAK, "wood")
        m.loft([[V(.40 + .03 * t, u, 1.90 - .50 * t) for u in np.linspace(-.34, .34, 9)] for t in np.linspace(0, 1, 5)], T, "cloth", cap=False, closed=False)
        for i in range(5): y = -.60 + i * .30; m.beam((1.16, y, 1.40), (1.42, y, 1.62), .05, steel, "steel")
        a = np.radians(180 - arm); d = V(np.cos(a), 0, np.sin(a)); o = V(-.12, 0, .74); up = np.cross(d, V(0, 1, 0)); up = up if up[2] > 0 or arm > 80 else -up; R = np.stack([d, V(0, 1, 0), up], 1); c = o + d * 1.38
        m.turned(c, R, [(.07, -.17), (.24, -.11), (.31, .05), (.29, .055), (.20, -.04), (.02, -.08)], steel, "steel", 16)
        if stone: m.ball(c + up * .13, V(.23, .22, .20), (.42, .40, .37), "horn", n=12, k=8, shape=lambda q: q * (1 + .08 * np.sin(q[:, :1] * 9 + q[:, 1:2] * 7)))
        m.xf = None
    return g_
def on_siege_ram(f):
    """A bronze ram's head with curled horns, shields and spikes on the roof, hanging iron skirts."""
    h_ = on_ram(f)
    def g_(m, roll_=0., swing=0., sway=0., wreck=0., whole=False):
        h_(m, roll_, swing, sway, wreck, whole); k = wreck; m.xf = (roll(9 * k) @ pitch(-7 * k), V(0, 0, -.38 * k)) if k else None; d = swing; steel = (.23, .24, .26); bronze = (.50, .30, .09)
        m.tube([(1.38 + d, 0, 1.0), (1.62 + d, 0, 1.06), (1.86 + d, 0, 1.06), (2.10 + d, 0, .96), (2.16 + d, 0, .94)], [(.22, .22), (.27, .28), (.25, .26), (.16, .17), (.10, .10)], bronze, "gold", n=16)
        for s in (-1, 1):
            m.tube([(1.74 + d + .25 * np.cos(a) * (1 - a / 14), s * (.26 + .022 * a), 1.04 + .27 * np.sin(a) * (1 - a / 14)) for a in np.linspace(1.2, 7.6, 20)], np.linspace(.085, .018, 20), GILT, "gold", n=9); m.ball((1.98 + d, s * .17, 1.07), .035, (.03, .02, .02), "horn", n=7, k=5)
            n = unit(V(0, s * .83, .52)); x = V(1, 0, 0); R = np.stack([x, np.cross(n, x), n], 1)
            for i, q in enumerate((-1.10, 0, 1.10)):
                if not (k and not whole and i == 1): m.turned(V(q, s * .58, 1.52) + n * .04, R, [(.02, .12), (.06, .10), (.075, .06), (.27, .035), (.31, .0), (.30, -.03)], lambda i_, j: GILT if i_ < .45 or i_ > .75 else T if int(j * 8) % 2 == 0 else WHITE, "wood", 24)
            for i in range(6): m.beam((-1.20 + i * .48, s * .90, .98), (-1.20 + i * .48, s * .93, .56 + .22 * k), .40, steel, "steel", .03, up=(1, 0, 0))
        for i in range(6): m.turned((-1.25 + i * .50, 0, 2.08), np.eye(3), [(.07, 0), (.05, .08), (.004, .30)], steel, "steel", 8)
        for s in (-1, 1): m.beam((1.52, s * .10, 2.06), (1.52, s * .88, .84), .12, bronze, "gold", .09, up=(1, 0, 0))
        m.xf = None; k < .5 and engines.pennant(m, V(1.25, 0, 2.05), sway + 1, .60)
    return g_
def on_scorpion(f):
    """Iron on frame and arms, a plank shield in front, two pennants."""
    def g_(m, roll_=0., pull=1., bolt=True, kick=0., sway=0., wreck=0., stowed=False):
        f(m, roll_, pull, bolt, kick, sway, wreck, stowed); k = wreck; m.xf = (roll(9 * k) @ pitch(-10 * k), V(-kick, 0, -.34 * k)); R = pitch(-7); q = lambda *p: V(.05, 0, 1.43) + R @ V(*p); steel = (.23, .24, .26)
        for i in range(5):
            y = -.56 + i * .28
            if not (k > .5 and i == 3): m.beam((.98, y, .40), (.86, y, 1.26 + .06 * (i % 2)), .27, TEAM if i % 2 else engines.PALE, "cloth" if i % 2 else "wood", .06, up=(1, 0, 0))
        for z, x in ((.58, 1.00), (1.10, .93)): m.beam((x, -.72, z), (x, .72, z), .05, steel, "steel", .09)
        for s in (-1, 1):
            m.beam((.70, s * .28, .66), (.92, s * .28, .80), .08, engines.OAK, "wood"); c = V(.45, s * .30, .08); a = np.radians(lerp(16, -26, pull)); d = V(np.sin(a), s * np.cos(a), 0)
            for t in (.24, .46): m.tube([q(*(c + d * t)), q(*(c + d * (t + .07)))], .060 - .02 * t, steel, "steel", n=9)
            for z in (-.20, .36): m.beam(q(.45, s * .36, z), q(.45, s * .53, z), .225, steel, "steel", .115)
            m.turned(q(.45, s * .30, .46), R, [(.10, 0), (.10, .05), (.04, .08), (.008, .20)], GILT, "gold", 10)
        for x in (-.55, -.15, .25): m.beam(q(x - .04, 0, 0), q(x + .04, 0, 0), .165, steel, "steel", .15)
        engines.pennant(m, q(.45, -.47, .40), sway + 1); m.xf = None
    return g_
def war_pad(m, J):
    """A long cloth with a broad gilt hem under the cushion, and a flag behind the seat."""
    blanket(-1.04, .62, 1.10, lambda i, j: GILT if i < .09 or i > .91 or j < .14 or j > .86 else T, "cloth", .03, .085)(m, J); specials_pad(m, J); at = J["at"]
    m.tube([at((-.72, 0, 2.6)), at((-.78, 0, 4.15))], .022, WOODC, "wood", n=6); m.loft([[at((-.76 - .55 * t, .05 * np.sin(5 * t + 3 * z + J["sway"]), 4.10 - .55 * z)) for t in np.linspace(0, 1, 7)] for z in np.linspace(0, 1, 6)], T, "cloth", cap=False, closed=False)
def war_howdah(m, J):
    """The box with round shields on its walls, gilt knobs and two pennants."""
    specials_howdah(m, J); at = J["at"]
    for s in (-1, 1):
        for x in (-.58, -.17, .24): n = J["T"] @ V(0, s, 0); R = np.stack([J["T"] @ V(1, 0, 0), np.cross(n, J["T"] @ V(1, 0, 0)), n], 1); m.turned(at((x, s * .535, 2.86)), R, [(.02, .09), (.05, .075), (.06, .04), (.17, .025), (.195, .0), (.18, -.02)], lambda i, j: GILT if i < .45 or i > .75 else WHITE if int(j * 8) % 2 else (.45, .09, .05), "wood", 20)
        for x in (-.92, .58): m.ball(at((x, s * .50, 3.20)), .075, GILT, "gold", n=9, k=6)
        o = at((-.92, s * .50, 3.15)); m.tube([o, o + J["T"] @ V(0, 0, .95)], .018, WOODC, "wood", n=6); m.loft([[o + J["T"] @ V(-.55 * t, .05 * np.sin(5 * t + J["sway"] + s), .92 - .05 * t - z * .30 * (1 - .8 * t)) for z in np.linspace(0, 1, 4)] for t in np.linspace(0, 1, 9)], T, "cloth", cap=False, closed=False)
specials_pad, specials_howdah = specials.pad, specials.howdah
def war_head(m, J):
    """Brow and breast of an elephant under gilt scales, its tusks shod with iron."""
    specials_head(m, J); fw, HR = J["fwd"], J["HR"]
    m.loft([[fw((x, z)) + HR @ V(0, w * u, .05 - .10 * u * u) for u in np.linspace(-1, 1, 9)] for x, z, w in ((1.28, 2.88, .17), (1.60, 2.76, .16), (1.86, 2.42, .09))], GILT, "scale", cap=False, closed=False)
    for k in (-1, 1): m.tube([fw((1.96, 1.845)) + HR @ V(0, k * .195, 0), fw((2.14, 1.87)) + HR @ V(0, k * .20, 0), fw((2.36, 2.06)) + HR @ V(0, k * .18, 0)], [.056, .050, .004], BRIGHT, "steel", n=9)
    m.ball(J["at"]((.86, 0, 1.75)), V(.34, .56, .62), BRIGHT, "scale", J["T"], 18, 12); m.tube([fw((1.36, 2.90)), fw((1.34, 3.10)), fw((1.22, 3.22)), fw((1.06, 3.12))], [.02, .07, .08, .02], T, "hair", n=9)
specials_head = specials.head_cloth
two_flags = lambda f: lambda m, at, sway, L=.42: (f(m, at, sway, L * 1.35), f(m, at * V(1, -1, 1), sway + 1, L * 1.35))
IRONED = (.17, .17, .18)
CREW = {"mahout": like(W_["mahout"], top=GILT, topmat="scale"), "tower_spearman": like(W_["tower_spearman"], top=BRIGHT, hat=[cone_helm(GILT, "gold", T, (IRON, "mail")), crest(T, 1.1)], extra=[cape(T, .6)]), "bolt_shooter": like(W_["bolt_shooter"], top=BRIGHT, topmat="scale", hat=[cone_helm(GILT, "gold", T)]), "driver": like(W_["driver"], top=GILT, topmat="scale"), "elephant_warrior": like(W_["elephant_warrior"], top=BRIGHT, hat=[cone_helm(GILT, "gold", T, (IRON, "mail")), crest(T, 1.1)], extra=[gold_guards]), "elephant_bowman": like(W_["elephant_bowman"], top=BRIGHT, topmat="scale", hat=[cone_helm(GILT, "gold", T, (IRON, "mail"))], extra=[quiver, sash, gold_guards]),
        "engineer": like(W_["engineer"], top=T, sleeve=IRON, sleevemat="mail", hat=[coif(), kettle], extra=[harness()]), "wagoner": like(W_["wagoner"], sleeve=IRON, sleevemat="mail", hat=[bascinet(BRIGHT, False), crest(T, .9)], extra=[harness()])}
PARTS = {    # name: (whose movements, parts to exchange)
    "covered_ram": ("ram", [(engines, "ram", on_ram(engines.ram))]), "heavy_mangonel": ("mangonel", [(engines, "mangonel", on_mangonel(engines.mangonel))]),
    "elite_war_elephant": ("war_elephant", [(specials, "head_cloth", war_head)]), "elite_ballista_elephant": ("ballista_elephant", [(specials, "head_cloth", war_head)]),
    "siege_ram": ("ram", [(engines, "ram", on_siege_ram(engines.ram))]), "siege_onager": ("mangonel", [(engines, "mangonel", on_onager(engines.mangonel))]), "heavy_scorpion": ("scorpion", [(engines, "scorpion", on_scorpion(engines.scorpion))]),
    "elite_battle_elephant": ("battle_elephant", [(specials, "head_cloth", war_head), (specials, "pad", war_pad)]), "elite_elephant_archer": ("elephant_archer", [(specials, "head_cloth", war_head), (specials, "howdah", war_howdah)]),
    "elite_war_wagon": ("war_wagon", [(engines, "pennant", two_flags(engines.pennant)), (engines, "PALE", IRONED)]), "elite_hwacha": ("hwacha", [(engines, "pennant", two_flags(engines.pennant)), (engines, "OAK", (.26, .05, .03))]),
}
def improved(name):
    """Dresses a unit in its better clothes whenever one of its figures is made."""
    if name in GEAR: base, clothes, mount = GEAR[name]; swaps = [(WEAR, base, clothes)] + ([(MOUNT, base, mount)] if mount else [])
    else: base, parts = PARTS[name]; swaps = [(vars(where), what, part) for where, what, part in parts] + [(WEAR, k, v) for k, v in CREW.items()]
    def dressed(f):
        @functools.wraps(f)
        def g(*a, **k):
            was = [(where, n, where[n]) for where, n, _ in swaps]
            for where, n, v in swaps: where[n] = v
            try: return f(*a, **k)
            finally:
                for where, n, v in was: where[n] = v
        return g
    clips, more = dressed({**ALL, **SPECIAL}[base][0])(base); makers = {}
    for _, poses in clips:      # the pictures between are made later, and need the better clothes too
        for k in ("f", "again"):
            if getattr(poses, k, None): setattr(poses, k, dressed(getattr(poses, k)))
        for m in {id(m): m for m in poses}.values():
            if hasattr(m, "made") and m.made[0] not in makers.values(): f, k = m.made; m.made = (makers.setdefault(f, dressed(f)), k)
    return clips, more

ROOM = {"champion": (5.6, 4.8, 1.8), "long_swordsman": (4.1, 4.0, 1.35), "pikeman": (6.4, 5.4, 2.0), "halberdier": (5.0, 4.4, 1.6), "elite_samurai": (4.4, 4.4, 1.45), "elite_longbowman": (4.0, 3.9, 1.35), "elite_berserk": (4.2, 4.0, 1.4), "covered_ram": (5.2, 5.3, 1.9), "elite_reislaufer": (7.0, 5.8, 2.2), "elite_urumi_fighter": (6.4, 5.6, 2.4), "elite_war_elephant": (8.8, 8.4, 2.7), "siege_ram": (5.8, 5.6, 2.1), "siege_onager": (5.6, 5.4, 2.0), "heavy_scorpion": (7.0, 5.2, 2.2), "elite_battle_elephant": (8.8, 7.6, 2.7), "elite_elephant_archer": (8.8, 8.6, 2.7), **dict.fromkeys(("paladin", "cavalier", "hussar", "elite_mangudai"), (4.9, 4.9, 1.5))}
# As SPECIAL: maker, cell in metres, pixels per metre, size in the game.
BIGGER = {"siege_ram": (42, .94), "siege_onager": (43, .96)}      # pixels per metre and size of what outgrows the engine it moves like
UPGRADE = {n: (improved, ROOM.get(n, cell), *BIGGER.get(n, (px, size))) for n, (base, *_) in {**GEAR, **PARTS}.items() for _, cell, px, size in [{**ALL, **SPECIAL}[base]]}

if __name__ == "__main__":
    out, *names = sys.argv[sys.argv.index("--") + 1:]; stage.RAW = os.path.abspath(out)
    for name in names or UPGRADE: render(name, *UPGRADE[name], paint=lambda tags: dict)
