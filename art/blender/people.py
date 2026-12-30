"""People: a skeleton posed by numbers, dressed from a wardrobe, and the movements they know."""
import numpy as np
from shapes import *

SKIN, LINEN, WOOLB, BROWN, DARK = (0.50, 0.29, 0.18), (0.55, 0.47, 0.34), (0.26, 0.17, 0.10), (0.16, 0.09, 0.045), (0.06, 0.04, 0.025)
STEEL, IRON, WOODC, HAIRB, STRAW, GOLD = (0.62, 0.63, 0.66), (0.30, 0.30, 0.32), (0.27, 0.15, 0.07), (0.09, 0.05, 0.025), (0.60, 0.42, 0.17), (0.80, 0.52, 0.16)

BASE = dict(pel=V(0, 0, 0.955), pyaw=0., ppitch=0., proll=0., lean=4., twist=0., bend=0., nod=0., look=0.,
            fR=V(0.03, -0.12, 0), fL=V(-0.03, 0.12, 0), pR=0., pL=0., tR=-14., tL=14.,
            hR=V(0.10, -0.27, -0.40), hL=V(0.10, 0.27, -0.40), wdir=V(1, 0, 0), wup=V(0, 0, 1), grip=0., draw=0., load=1., sway=0., flip=0., kz=0.)

def pose(base=None, **k): p = dict(BASE); p.update(base or {}); p.update({a: (np.asarray(b, float) if isinstance(b, (tuple, list)) else b) for a, b in k.items()}); return p
def mix(a, b, t):
    out = {}
    for k in a:
        out[k] = lerp(a[k], b[k], t) if not isinstance(a[k], (str, bool)) else a[k]
        if k in ("wdir", "wup"): out[k] = unit(out[k])
    return out
def play(keys, t):
    """Pose at time t from [(time, pose)], easing through the keys (Catmull-Rom)."""
    n = len(keys)
    i = max(0, min(n - 2, sum(1 for k in keys if k[0] <= t) - 1))
    (t0, a), (t1, b) = keys[i], keys[i + 1]
    u = np.clip((t - t0) / (t1 - t0), 0, 1)
    p, q = keys[max(i - 1, 0)], keys[min(i + 2, n - 1)]
    out = {}
    for k in a:
        m0 = (b[k] - p[1][k]) / max(t1 - p[0], 1e-6) * (t1 - t0) if i > 0 else b[k] - a[k]
        m1 = (q[1][k] - a[k]) / max(q[0] - t0, 1e-6) * (t1 - t0) if i + 2 < n else b[k] - a[k]
        u2, u3 = u * u, u * u * u
        out[k] = (2 * u3 - 3 * u2 + 1) * a[k] + (u3 - 2 * u2 + u) * m0 + (3 * u2 - 2 * u3) * b[k] + (u3 - u2) * m1
        if k in ("wdir", "wup"): out[k] = unit(out[k])
    return out

# --- Walking -------------------------------------------------------------------------------------------------------

def foot(ph, stride, duty=0.55, lift=0.13):
    """Ankle path of one foot: (x, z, pitch). On the ground it moves back exactly as fast as the body moves forward."""
    ph %= 1.0
    reach = stride * duty
    if ph < duty:
        u = ph / duty
        x = reach * (0.5 - u)
        heel = max(0, u - 0.55) / 0.45
        return x, 0.12 * heel ** 1.6, ramp([0, 0.18, 0.55, 1], [-20, 0, 0, 48], u)
    u = (ph - duty) / (1 - duty)
    e = u - np.sin(2 * np.pi * u) / (2 * np.pi) * 0.6
    return reach * (e - 0.5), lift * np.sin(np.pi * u) ** 0.9 + 0.12 * (1 - u) ** 2, ramp([0, 0.35, 0.8, 1], [48, 42, -12, -20], u)

def walk(ph, base, stride=1.5, swing=1.0, bounce=1.0, arms=(1, 1), width=0.075, lift=0.10):
    p = dict(base)
    c, s = np.cos(2 * np.pi * ph), np.sin(2 * np.pi * ph)
    (xr, zr, ar), (xl, zl, al) = foot(ph, stride, lift=lift), foot(ph + 0.5, stride, lift=lift)
    p["fR"], p["fL"], p["pR"], p["pL"] = V(xr, -width, zr), V(xl, width, zl), ar, al
    # Lowest just after each heel strike, highest as the legs pass.
    p["pel"] = p["pel"] + V(0.02 * np.cos(4 * np.pi * ph), -0.03 * np.sin(2 * np.pi * (ph + 0.0)), (-0.035 - 0.032 * np.cos(4 * np.pi * (ph - 0.05))) * bounce)
    p["pyaw"] = p["pyaw"] + 9 * c * swing; p["proll"] = p["proll"] + 4 * s
    p["twist"] = p["twist"] - 19 * c * swing; p["bend"] = p["bend"] - 3 * s
    p["lean"] = p["lean"] + 2.5 + 1.5 * np.cos(4 * np.pi * ph)
    p["look"] = p["look"] + 9 * c * swing
    for k, sg, on in (("hR", -1, arms[0]), ("hL", 1, arms[1])):
        a = sg * np.cos(2 * np.pi * (ph - 0.04))
        if on: p[k] = p[k] + V(0.25 * a, 0.03 * a * sg, 0.05 * abs(a) + 0.04 * max(a, 0)) * on
    p["sway"] = np.sin(2 * np.pi * ph - 0.7)
    return p

# --- The body ------------------------------------------------------------------------------------------------------

def drape(m, axis, legs, girth, flare, col, mat, fold=0.02, sway=0., n=26, k=10):
    """A skirt along `axis` (hips to hem). Every ring is wide enough for the hips and the legs inside it, cloth hangs from
    whatever sticks out above, and folds deepen towards the hem."""
    a = np.arange(n) / n * 2 * np.pi
    A, B = axis
    down = unit(B - A)
    side = unit(np.cross(down, V(0, 1, 0))) if abs(down[1]) < .9 else V(1, 0, 0)
    left = np.cross(side, down)
    left = left if left[1] > 0 else -left
    D = np.stack([np.cos(a), np.sin(a)], 1)
    spots = [(L[j] + (L[j + 1] - L[j]) * t, r * lerp(1.0, .82, (j + t) / 2)) for L, r in legs for j in range(2) for t in np.linspace(0, 1, 9)]
    exts = []
    for i in range(k):
        t = i / (k - 1)
        c = lerp(A, B, t)
        r = girth * (1 + flare * t)
        ext = np.sqrt((D[:, 0] * r * 0.82) ** 2 + (D[:, 1] * r) ** 2)
        for p, rad in spots:
            h = (p - c) @ down
            if abs(h) < rad: ext = np.maximum(ext, D @ V((p - c) @ side, (p - c) @ left) + np.sqrt(rad * rad - h * h) + .012)
        ext = np.maximum(ext, (np.roll(ext, 1) + np.roll(ext, -1)) / 2)
        if exts: ext = np.maximum(ext, exts[-1] * .985)
        exts.append(ext)
    # Cloth pushed out below is stretched all the way from the waist.
    for i in range(1, k):
        for j in range(i + 1, k): exts[i] = np.maximum(exts[i], lerp(exts[0], exts[j], (i / j) ** .8))
    rings = []
    for i, ext in enumerate(exts):
        t = i / (k - 1)
        c = lerp(A, B, t)
        wave = np.sin(a * 5 + 1.3 + sway * 0.5) * 0.6 + np.sin(a * 8 + 0.4 - sway * 0.7) * 0.4
        e = ext + fold * t * wave
        x = c + np.outer(D[:, 0] * e, side) + np.outer(D[:, 1] * e + sway * 0.02 * t, left) - np.outer(0.012 * t * wave, down)
        x[:, 2] = np.maximum(x[:, 2], .015)
        rings.append(x)
    m.loft(rings, col, mat, cap=False)
    # The dark inside of the hem.
    mid = rings[-1].mean(0)
    m.loft([rings[-1], lerp(rings[-1], mid, .08) - down * .03], tuple(np.array(col(1, 0) if callable(col) else col) * 0.5), mat, cap=False)

def person(m, p, w):
    """Adds one figure to mesh `m`: pose `p`, wardrobe `w`. Returns the frames that tools and mounts need."""
    g = w.get
    k = g("size", 1.0)
    fem = g("fem", False)
    B = yaw(p["pyaw"]) @ roll(p["proll"]) @ pitch(p["ppitch"])
    pel = p["pel"]
    mid = B @ pitch(p["lean"] * 0.6) @ roll(p["bend"] * 0.5)
    waist = pel + B @ V(0, 0, 0.10)
    C = yaw(p["pyaw"] + p["twist"]) @ roll(p["proll"] * 0.4 + p["bend"]) @ pitch(p["ppitch"] + p["lean"])
    chest = waist + mid @ V(0, 0, 0.21)
    neck = chest + C @ V(-0.01, 0, 0.21)
    Hd = yaw(p["pyaw"] + p["twist"] + p["look"]) @ pitch(p["ppitch"] + p["lean"] * 0.45 + p["nod"])
    head = neck + Hd @ V(0.025, 0, 0.145)
    sw = 0.172 if fem else 0.215
    bulk = g("bulk", 1.0)
    skin, top = g("skin", SKIN), g("top", LINEN)
    # Legs
    legs = []
    trs, boots = g("legs", WOOLB), g("boots", BROWN)
    for s, fk, pk, tk in ((-1, "fR", "pR", "tR"), (1, "fL", "pL", "tL")):
        hip = pel + B @ V(0, s * 0.095, -0.02)
        an = p[fk] + V(0, 0, 0.085)
        toe = B @ V(1, 0, 0)
        toe = yaw(np.degrees(np.arctan2(toe[1], toe[0])) * 0.3 + p[tk]) @ V(1, 0, 0)
        kn, an = ik(hip, an, 0.44, 0.43, toe + V(0, s * 0.12, 0.05) + V(0, 0, p["kz"]))
        path = curve([hip, kn, an], 8, 0.22)
        t = np.linspace(0, 1, len(path))
        r = np.stack([ramp([0, .25, .5, .62, 1], [.090, .080, .058, .060, .040], t), ramp([0, .25, .5, .62, 1], [.098, .086, .062, .066, .042], t)], 1) * bulk
        barefoot = g("barefoot")
        m.tube(path, r, trs, "wool" if not g("greaves") else g("greaves"), side=(0, 1, 0), n=10)
        # Boot: shaft and foot, pitched about the ball.
        F = yaw(np.degrees(np.arctan2(toe[1], toe[0]))) @ pitch(p[pk])
        bc, bm = (skin, "skin") if barefoot else (boots, "leather")
        if not barefoot:
            top_ = lerp(an, kn, 0.42)
            m.tube([top_, lerp(top_, an, 0.5), an], [0.062, 0.058, 0.050], bc, bm, n=10)
        m.tube([an + F @ V(-0.055, 0, -0.045), an + F @ V(-0.03, 0, -0.035), an + F @ V(0.05, 0, -0.045), an + F @ V(0.13, 0, -0.060), an + F @ V(0.17, 0, -0.066)],
               [(0.034, 0.030), (0.042, 0.048), (0.044, 0.036), (0.046, 0.024), (0.026, 0.014)], bc, bm, n=10)
        legs.append((np.array([hip, kn, an]), 0.088 * bulk if not fem else 0.08))
    # Trunk, in ellipse rings from hips to neck
    th = [(0, .125, .165), (.10, .108, .145), (.21, .115, .160), (.33, .130, .188), (.43, .126, .205), (.49, .104, .190), (.53, .068, .088)]
    if fem: th = [(0, .128, .170), (.10, .100, .128), (.17, .092, .118), (.28, .118, .138), (.36, .125, .148), (.45, .100, .152), (.51, .058, .075)]
    a = np.arange(18) / 18 * 2 * np.pi
    rings = []
    pad = g("pad", 0.0)
    for h, dx, dy in th:
        u = h / 0.53
        c, R = (pel + (waist - pel) * (h / 0.10), B) if h <= 0.10 else (lerp(waist, chest, (h - .10) / .21), mid) if h < 0.31 else (chest + C @ V(-0.01 * (h - .31) / .21, 0, h - 0.31), C)
        fx = np.cos(a) * (dx * bulk + pad)
        if fem and 0.25 < h < 0.40: fx = fx + 0.030 * np.clip(np.cos(a), 0, 1) * (0.6 + 0.4 * np.abs(np.sin(2 * a)))
        rings.append(np.stack([fx, np.sin(a) * (dy * bulk + pad), np.zeros(18)], 1) @ R.T + c)
    m.loft(rings, top, g("topmat", "cloth"))
    # Neck and head
    m.tube([neck + C @ V(-0.01, 0, -0.03), lerp(neck, head, .5), head + Hd @ V(0, 0, -.03)], [.058, .050, .052] if not fem else [.046, .040, .044], skin, "skin", n=10)
    def face(q):
        x, y, z = q[:, 0], q[:, 1], q[:, 2]
        jaw = np.where(z < 0, 1 - 0.30 * z ** 2 - 0.10 * np.abs(z), 1.0)
        nose = 0.17 * np.exp(-((y / .16) ** 2)) * np.exp(-(((z + .12) / .20) ** 2)) * (x > 0)
        brow = 0.05 * np.exp(-(((z - .16) / .10) ** 2)) * (x > 0)
        eyes = -0.10 * np.exp(-(((np.abs(y) - .34) / .16) ** 2)) * np.exp(-(((z - .02) / .10) ** 2)) * (x > 0)
        return np.stack([x * jaw + nose + brow + eyes + np.where((z < -.4) & (x > 0), .08, 0), y * jaw, z], 1)
    def tone(i, j):
        z, an = i * 2 - 1, abs((j + .5) % 1 - .5) * 2 * np.pi
        c = np.array(skin)
        if -0.05 < z < 0.16 and 0.25 < an < 0.62: c = c * 0.38       # eyes in the shade of the brow
        if -0.55 < z < -0.40 and an < 0.35: c = c * V(.75, .5, .45)   # mouth
        return tuple(c * (0.90 if z < -.5 else 1.0))
    hs = 1.18 * k
    m.ball(head, V(.092, .074, .118) * hs, tone, "skin", Hd, n=20, k=14, shape=face)
    for s in (-1, 1): m.ball(head + Hd @ V(-.008, s * .078, -.01) * hs, V(.018, .010, .028) * hs, skin, "skin", Hd, 6, 4)
    hair = g("hair", HAIRB)
    def cover(lo, col, mat, grow=1.08, back=0.0, front=0.25, shift=V(0, 0, 0), n=18):
        """A shell over the skull: down to `lo` at the back and sides, `front` above the face."""
        def cut(q):
            x, y, z = q.T
            lim = np.where(x > 0.15, front, lo)
            lim = lo + (front - lo) * smooth((x + 0.25) / 0.7)
            return np.stack([x * np.where(z < lim, 0.9, 1), y * np.where(z < lim, .92, 1), np.maximum(z, lim)], 1)
        m.ball(head + Hd @ shift, V(.094, .080, .119) * hs * grow, col, mat, Hd, n, 14, cut)
    if g("hairy", True): cover(-.55 if not fem else -.7, hair, "hair", 1.06, front=.45)
    if g("beard"):
        def cut(q):
            x, y, z = q.T
            return np.stack([np.maximum(x, -0.05) * 1.0, y * (1 - .15 * (z < -.6)), np.minimum(z, -.30 - .15 * (np.abs(y) < .28))], 1)
        m.ball(head + Hd @ V(.012, 0, -.012 - .02 * g("beard")), V(.096, .078, .125 + .05 * (g("beard") - 1)) * hs, hair, "hair", Hd, 16, 12, cut)
        m.tube([head + Hd @ V(.098, -.04, -.052) * hs, head + Hd @ V(.112, 0, -.042) * hs, head + Hd @ V(.098, .04, -.052) * hs], [.007, .012, .007], hair, "hair", n=6)
    for f in g("hat", []): f(m, head, Hd, hs, cover, dict(neck=neck, C=C, chest=chest, sway=p["sway"]))
    # Clothes below the belt
    if g("skirt"):
        z1, col, mat, girth = g("skirt")
        lay = smooth((abs(p["ppitch"]) - 25) / 35)
        A = pel + B @ V(0, 0, .06)
        end = lerp(V(A[0], A[1], max(z1 + (pel[2] - .955) * .6, .05)), A + unit((legs[0][0][2] + legs[1][0][2]) / 2 - A) * (1.0 - z1), lay)
        if g("apron"):
            cloth = col
            col = lambda t, j: g("apron") if min(j, 1 - j) < .15 and t < .78 else cloth
        drape(m, (A, end), legs, girth, g("flare", .30), col, mat, g("fold", .022), p["sway"])
    if g("belt"):
        c0, R = pel + B @ V(0, 0, .085), B
        r = np.stack([np.cos(a) * (.128 * bulk + pad), np.sin(a) * ((.152 if not fem else .136) * bulk + pad), 0 * a], 1)
        m.loft([(r + V(0, 0, z)) @ R.T + c0 for z in (-.022, -.012, .012, .022)], g("belt"), "leather", cap=False)
        if g("pouch", True): m.box(c0 + B @ V(.03, .165 * bulk + pad, -.06), (.09, .05, .10), BROWN, "leather", B)
    # Arms
    slv, slm = g("sleeve", top), g("sleevemat", "cloth")
    hands = {}
    arm = g("arm", 1.0)
    for s, hk in ((-1, "hR"), (1, "hL")):
        sh = chest + C @ V(-0.01, s * (sw + pad * .6), .125)
        hd = chest + C @ (p[hk] if s < 0 or abs(p['grip']) < .01 else p['hR'] + p['wdir'] * p['grip'])
        el, hd = ik(sh, hd, .285, .265, C @ V(-.45, s * .55, -.7))
        path = curve([sh, el, hd], 8, .2)
        t = np.linspace(0, 1, len(path))
        rr = ramp([0, .2, .5, .7, 1], [.066, .058, .046, .046, .033], t) * bulk * arm * (.86 if fem else 1)
        cut = g("cuff", .88)
        i = max(2, int(cut * (len(path) - 1)))
        m.tube(path, rr * .93, skin, "skin", n=9)
        m.tube(path[:i + 1], rr[:i + 1] * 1.10 + pad * .5 + .008 * (t[:i + 1] > cut - .15), slv, slm, n=10)
        m.ball(sh, V(.075, .07, .075) * bulk * (.85 if fem else 1) + pad * .5, slv, slm, C, 10, 6)
        if g("bracer"): m.tube([lerp(el, hd, .35), lerp(el, hd, .92)], [.050, .042], g("bracer"), "leather", n=10)
        fw = unit(hd - el)
        fist = hd + fw * .045
        m.ball(fist, V(.050, .040, .050) * (1.12 if not fem else .9), g("glove", skin), "skin", np.stack([fw, unit(np.cross(V(0, 0, 1), fw) + 1e-6), unit(np.cross(fw, np.cross(V(0, 0, 1), fw) + 1e-6))], 1), 8, 6)
        hands[hk] = fist
    J = dict(pel=pel, B=B, chest=chest, C=C, neck=neck, head=head, Hd=Hd, hs=hs, R=hands["hR"], L=hands["hL"], pose=p, legs=legs, bulk=bulk, pad=pad)
    for f in g("extra", []): f(m, J)
    for f in g("load", []): f(m, J)
    # What the hands hold: x along the shaft, z towards the edge.
    x = unit(C @ p["wdir"]); y = unit(np.cross(C @ p["wup"], x)); W = np.stack([x, y, np.cross(x, y)], 1)
    if g("tool"): g("tool")(m, J["R"], W, J)
    if g("off"): g("off")(m, J["L"], J)
    return J

# --- Hats ----------------------------------------------------------------------------------------------------------

def cap(col): return lambda m, h, R, s, cover, J: (cover(.02, col, "leather", 1.14, front=.36), m.tube([h + R @ (V(.1 * np.cos(a), .085 * np.sin(a), .035 + .012 * np.cos(a)) * s) for a in np.linspace(0, 2 * np.pi, 15)], .012, tuple(np.array(col) * .8), "leather", n=6, cap=False))
def straw_hat(m, h, R, s, cover, J): m.turned(h + R @ V(-.01, 0, .05) * s, R @ pitch(-4), [(.085, .02), (.205, -.012), (.21, -.004), (.10, .035), (.088, .09), (.060, .115), (.01, .12)], STRAW, "straw", 20)
def scarf(col): 
    def f(m, h, R, s, cover, J):
        cover(-.95, col, "cloth", 1.16, front=.42)
        # The tail over neck and shoulders.
        n, C = J["neck"], J["C"]
        m.tube([h + R @ V(-.045, 0, -.03) * s, h + R @ V(-.085, 0, -.10) * s, n + C @ V(-.105, 0, -.04), n + C @ V(-.12, .01 + .01 * J["sway"], -.13)], [(.085, .06), (.088, .045), (.095, .03), (.06, .012)], col, "cloth", side=C @ V(0, 1, 0), n=12)
        m.tube([n + C @ (V(.075 * np.cos(a), .085 * np.sin(a), .015)) for a in np.linspace(0, 2 * np.pi, 13)], .026, col, "cloth", n=8, cap=False)
    return f
def bun(m, h, R, s, cover, J): m.ball(h + R @ V(-.115, 0, .03) * s, V(.05, .055, .05) * s, HAIRB, "hair", R, 10, 7)
def braid(col): return lambda m, h, R, s, cover, J: m.tube([h + R @ V(-.09, 0, -.03) * s, h + R @ V(-.12, 0, -.12) * s, J["neck"] + J["C"] @ V(-.13, .02 + .02 * J["sway"], -.14), J["neck"] + J["C"] @ V(-.145, .02 + .03 * J["sway"], -.28)], [.045, .034, .030, .012], col, "hair", n=8)
def nasal(m, h, R, s, cover, J): cover(-.05, STEEL, "steel", 1.18, front=.22); m.ball(h + R @ V(-.004, 0, .125) * s, V(.03, .03, .05) * s, STEEL, "steel", R, 8, 6); m.beam(h + R @ V(.118, 0, .06) * s, h + R @ V(.132, 0, -.035) * s, .020, STEEL, "steel", .012)
def coif(col=IRON, mat="mail"):
    def f(m, h, R, s, cover, J):
        cover(-.95, col, mat, 1.11, front=.30)
        m.tube([h + R @ V(-.01, 0, -.10) * s, J["neck"] + J["C"] @ V(-.005, 0, .02), J["neck"] + J["C"] @ V(-.005, 0, -.05)], [(.080, .085), (.095, .090), (.155, .115)], col, mat, side=J["C"] @ V(0, 1, 0), n=16)
    return f
def kettle(m, h, R, s, cover, J): m.turned(h + R @ V(0, 0, .045) * s, R, [(.10, -.01), (.172, -.035), (.176, -.028), (.115, .018), (.104, .06), (.070, .098), (.01, .112)], STEEL, "steel", 20)
def hood(col):
    def f(m, h, R, s, cover, J):
        cover(-.95, col, "cloth", 1.20, front=.34)
        m.ball(h + R @ V(-.105, 0, .05) * s, V(.055, .045, .05) * s, col, "cloth", R @ pitch(-35), 10, 6)
        m.tube([h + R @ V(-.012, 0, -.09) * s, J["neck"] + J["C"] @ V(-.01, 0, .01), J["neck"] + J["C"] @ V(-.01, 0, -.07), J["neck"] + J["C"] @ V(-.01, 0, -.11)], [(.085, .095), (.105, .100), (.200, .135), (.215, .145)], col, "cloth", side=J["C"] @ V(0, 1, 0), n=18)
    return f

# --- Tools ---------------------------------------------------------------------------------------------------------

def shaft(m, at, W, a, b, r=.016, col=WOODC): m.tube([at + W @ V(a, 0, 0), at + W @ V((a + b) / 2, 0, 0), at + W @ V(b, 0, 0)], r, col, "wood", n=7)
def pickaxe(m, at, W, J):
    shaft(m, at, W, -.34, .50); c = at + W @ V(.48, 0, 0)
    m.tube([c + W @ V(x, 0, z) for x, z in ((-.12, -.27), (-.02, -.15), (.015, 0), (-.02, .15), (-.10, .25))], [(.006, .008), (.018, .020), (.026, .030), (.018, .020), (.010, .018)], IRON, "steel", side=W @ V(0, 1, 0), n=7)
def axe(m, at, W, J, big=1.0, col=STEEL):
    shaft(m, at, W, -.34, .50 * big); c = at + W @ V(.44 * big, 0, 0)
    m.plate(np.array([(-.03, -.03), (.03, -.03), (.035, .03), (.075, .13), (.02, .155), (-.06, .15), (-.10, .10), (-.035, .03)]) * big, .035, col, "steel", c, W)
def hoe(m, at, W, J): shaft(m, at, W, -.50, .70); c = at + W @ V(.69, 0, 0); m.tube([c, c + W @ V(.02, 0, .05), c + W @ V(-.06, 0, .15)], [(.02, .015), (.05, .010), (.075, .006)], IRON, "steel", side=W @ V(0, 1, 0), n=8)
def hammer(m, at, W, J): shaft(m, at, W, -.08, .32, .015); m.box(at + W @ V(.32, 0, .01), (.075, .075, .17), IRON, "steel", W)
def sword(m, at, W, J, L=.74, w=.032, bend=0.):
    m.tube([at + W @ V(-.07, 0, 0), at + W @ V(.06, 0, 0)], .017, DARK, "leather", n=7); m.ball(at + W @ V(-.085, 0, 0), .026, GOLD, "gold", n=7, k=5)
    m.beam(at + W @ V(.065, 0, -.10), at + W @ V(.065, 0, .10), .026, IRON, "steel", .022)
    ts = np.linspace(0, 1, 7)
    m.loft([[at + W @ V(.07 + L * t, a, b - bend * t * t) for a, b in ((0, w * k), (.007, 0), (0, -w * k), (-.007, 0))] for t in ts for k in [1 - .75 * max(0, t - .75) / .25 if t > .75 else 1 + (.25 * t if bend else 0)]], STEEL, "steel")
def spear(L=2.2, back=1.0, thrown=False):
    def f(m, at, W, J):
        if thrown and J['pose']['load'] < .5: return
        shaft(m, at, W, -back, L - back, .0165); c = at + W @ V(L - back, 0, 0); m.loft([[c + W @ V(x, a, b) for a, b in ((0, r), (.4 * r, 0), (0, -r), (-.4 * r, 0))] for x, r in ((0, .018), (.05, .040), (.20, .003))], STEEL, "steel")
    return f
def round_shield(face, r=.29, rim=IRON):
    def f(m, at, J):
        C = J["C"]; n = unit(C @ V(.55, .83, .05)); x = unit(np.cross(V(0, 0, 1), n)); R = np.stack([x, np.cross(n, x), n], 1); c = at + n * .055
        m.turned(c, R, [(.02, .062), (.06, .056), (.065, .035), (r * .6, .026), (r * .93, .004), (r, -.004), (r * .98, -.022), (.02, -.012)], lambda i, j: (IRON if i < .3 else rim if i > .6 and i < .88 else WOODC if i > .9 else face(j) if callable(face) else face), "wood", 24)
    return f
def halves(a, b, k=4): return lambda j: a if int(j * k) % 2 == 0 else b
def bow(H=.68, col=WOODC):
    """Held in the left hand; the string is drawn to the right hand by `draw`."""
    def f(m, at, J):
        d, C = J["pose"]["draw"], J["C"]
        aim = unit(J["pose"].get("aim") if J["pose"].get("aim") is not None else C @ J["pose"]["wdir"]); up = unit(C @ J["pose"]["wup"]); up = unit(up - aim * (up @ aim))
        tip = lambda s: at + up * s * (H - .10 * d) - aim * (.13 + .20 * d)
        lim = [at + up * z * (H - .10 * d) - aim * ((.13 + .20 * d) * abs(z) ** 1.9) for z in np.linspace(-1, 1, 13)]
        m.tube(lim, [.008 + .012 * (1 - abs(z)) for z in np.linspace(-1, 1, 13)], col, "wood", n=7)
        nock = lerp((tip(1) + tip(-1)) / 2, J["R"], d) if d > .02 else (tip(1) + tip(-1)) / 2
        for s in (1, -1): m.tube([tip(s), nock], .0035, LINEN, "cloth", n=4)
        if d > .02 and J["pose"]["load"] > .5: arrow(m, nock, unit(at - nock))
    return f
def arrow(m, a, x, L=.74):
    y = unit(np.cross(V(0, 0, 1), x)); W = np.stack([x, y, np.cross(x, y)], 1)
    m.tube([a, a + x * L], .0055, STRAW, "wood", n=5); m.loft([[a + W @ V(L + t, u * r, v * r) for u, v in ((0, 1), (1, 0), (0, -1), (-1, 0))] for t, r in ((-.01, .013), (.06, .001))], IRON, "steel")
    for u in ((0, 1), (.87, -.5), (-.87, -.5)): m.plate([(0, 0), (.13, 0), (.10, .026), (.0, .026)], .003, LINEN, "cloth", a, np.stack([x, W @ V(0, -u[1], u[0]), W @ V(0, *u)], 1))

# --- Loads, capes and other extras ---------------------------------------------------------------------------------

def quiver(m, J):
    C = J["C"]; a, b = J["chest"] + C @ V(-.16, .10, -.20), J["chest"] + C @ V(-.17, -.10, .20)
    m.tube([a, lerp(a, b, .5), b], [.045, .052, .058], BROWN, "leather", n=10); x = unit(b - a)
    for i in range(6): q = b + C @ V(.02 * np.cos(i), .03 * np.sin(i * 2.1), 0); m.tube([q - x * .05, q + x * .11], .006, STRAW, "wood", n=4); m.box(q + x * .10, (.022, .022, .07), LINEN, "cloth", np.stack([C[:, 0], np.cross(x, C[:, 0]), x], 1))
    m.tube([J["chest"] + C @ V(*q) for q in ((-.12, -.10, .19), (.02, -.09, .215), (.125 + J["pad"], .02, .06), (.10 + J["pad"], .14, -.12), (-.10, .13, -.16))], (.012, .02), DARK, "leather", n=6)
def cape(col, L=.85, mat="cloth", width=.21):
    def f(m, J):
        C, s = J["C"], J["pose"]["sway"]; back = .13 * J["bulk"] + J["pad"]; hang = J["pose"].get("fly", 0.)
        top, out = J["chest"], []
        for t in np.linspace(0, 1, 9):
            c = top + C @ V(-back - .02, 0, .17) + V(0, 0, -1) * L * t * (1 - .4 * hang) + (yaw(np.degrees(np.arctan2(C[1, 0], C[0, 0]))) @ V(-1, 0, 0)) * (L * t * (.12 + .75 * hang) + .03 * np.sin(5 * t + s * 1.5))
            c[2] = max(c[2], .05)
            y = unit(C @ V(0, 1, 0)); x = unit(C @ V(1, 0, 0))
            out.append([c + y * u * lerp(width, width * 1.5, t) + x * (.10 * (1 - t) * abs(u) ** 2 + .024 * t * np.sin(u * 8 + s)) for u in np.linspace(-1, 1, 15)])
        m.loft(out, col, mat, cap=False, closed=False, hub=top + C @ V(1, 0, -.3))
        m.tube([top + C @ V(*q) for q in ((-back, -.17, .15), (-.02, -.19, .19), (.10 + J["pad"], -.09, .165), (.10 + J["pad"], .09, .165), (-.02, .19, .19), (-back, .17, .15))], .026, col, mat, n=7)
    return f
def logs(m, J):
    c, C = J["neck"] + J["C"] @ V(-.02, -.17, .035), J["C"]; x = unit(C @ V(1, .10, .10)); y = unit(C @ V(0, 1, 0)); z = np.cross(x, y)
    for u, v, r in ((0, 0, .045), (-.085, .01, .048), (-.04, .078, .046), (.04, .07, .036)): q = c + y * u + z * (v + .05); m.tube([q - x * .47, q - x * .46, q + x * .46, q + x * .47], [r * .8, r, r * .93, r * .75], lambda i, j: (.45, .29, .14) if i in (0, 1) else WOOLB, "wood", n=8)
def basket(m, J):
    c = (J["R"] + J["L"]) / 2 + J["C"] @ V(.05, 0, .0); R = J["C"]
    m.turned(c, R, [(.10, -.09), (.15, -.02), (.175, .06), (.18, .075), (.165, .07), (.02, .05)], (.36, .22, .09), "straw", 16)
    for i in range(9): a = i * 2.4; r = .035 + .012 * i; m.ball(c + R @ V(r * np.cos(a), r * np.sin(a), .085), .045, [(.62, .45, .15), (.45, .12, .05), (.35, .38, .10)][i % 3], "straw", R, 7, 5)
def seedbag(m, at, W, J):
    """A bag of seed on the left arm; `draw` above 0 is a handful in the air, further away the larger it is."""
    c, R, d = J["L"] + J["C"] @ V(.0, -.05, -.07), J["C"], J["pose"]["draw"]
    m.turned(c, R, [(.03, -.13), (.11, -.10), (.13, .0), (.115, .07), (.10, .06), (.01, .045)], (.46, .37, .23), "cloth", 14)
    m.ball(c + R @ V(0, 0, .055), V(.09, .09, .025), (.62, .46, .16), "straw", R, 8, 5)
    m.tube([c + R @ V(-.09, .02, .06), J["chest"] + J["C"] @ V(-.02, .10, .20)], .014, (.30, .23, .14), "cloth", n=6)
    if d > .02:
        for i in range(16):
            a, r = -.9 + 1.5 * (i * .618 % 1), .10 + d * (.35 + .55 * (i * .37 % 1))
            m.ball(J["R"] + J["C"] @ V(r * np.cos(a), r * np.sin(a), .05 - .75 * d * d * (.5 + .5 * (i * .77 % 1))), .013, (.66, .50, .18), "straw", R, 5, 4)
def sack(m, J):
    c, R = J["chest"] + J["C"] @ V(-.20, -.02, .13), J["C"]
    m.ball(c, V(.15, .19, .21), (.40, .31, .19), "cloth", R, 14, 10, lambda q: q * V(1, 1, 1) * (1 + .05 * np.sin(q[:, 1:2] * 7 + q[:, 2:3] * 5))); m.tube([c + R @ V(.03, -.04, .19), c + R @ V(.09, -.10, .25), J["R"]], [.05, .032, .025], (.40, .31, .19), "cloth", n=8)

def tonsure(m, h, R, s, cover, J): m.tube([h + R @ (V(-.012 + .098 * np.cos(a), .086 * np.sin(a), .035 - .01 * np.cos(a)) * s) for a in np.linspace(0, 2 * np.pi, 17)], [(.030, .014)] * 17, HAIRB, "hair", n=8, cap=False)
def turban(col, tip=False):
    def f(m, h, R, s, cover, J):
        for i in range(5): m.tube([h + R @ (V(-.01 + (.098 - .006 * i) * np.cos(a), (.090 - .006 * i) * np.sin(a), .035 + .026 * i + .018 * np.cos(a + i * 2.2)) * s) for a in np.linspace(0, 2 * np.pi, 17)], .030, col, "cloth", n=8, cap=False)
        m.ball(h + R @ V(-.01, 0, .10) * s, V(.085, .08, .07) * s, col, "cloth", R, 12, 8)
        if tip: m.turned(h + R @ V(-.01, 0, .14) * s, R, [(.055, 0), (.045, .04), (.012, .09), (.002, .14)], STEEL, "steel", 10)
    return f
def cone_helm(col=STEEL, mat="steel", plume=None, flaps=None, h1=.20):
    def f(m, h, R, s, cover, J):
        m.turned(h + R @ V(-.004, 0, .03) * s, R, [(.106, -.02), (.108, .0), (.098, .05), (.070, .105), (.028, .155), (.010, h1)], col, mat, 18)
        if flaps: m.tube([h + R @ V(-.03, 0, .02) * s, h + R @ V(-.045, 0, -.07) * s, h + R @ V(-.05, 0, -.17) * s], [(.095, .075), (.102, .070), (.115, .065)], *flaps, side=R @ V(0, 1, 0), n=16)
        if plume: top = h + R @ V(0, 0, h1 + .02) * s; m.tube([top, top + R @ V(-.03, 0, .10), top + R @ V(-.12, .01 * J["sway"], .12), top + R @ V(-.22, .03 * J["sway"], .03)], [.012, .035, .045, .012], plume, "hair", n=9)
    return f
def great_helm(m, h, R, s, cover, J):
    m.turned(h + R @ V(.004, 0, -.02) * s, R, [(.100, -.125), (.114, -.10), (.120, .02), (.112, .09), (.074, .145), (.01, .165)], STEEL, "steel", 18)
    m.beam(h + R @ V(.120, -.066, .012) * s, h + R @ V(.120, .066, .012) * s, .014, (.02, .02, .02), "leather", .016); m.beam(h + R @ V(.126, 0, .07) * s, h + R @ V(.122, 0, -.12) * s, .016, GOLD, "gold", .012)
def kabuto(m, h, R, s, cover, J):
    m.turned(h + R @ V(-.005, 0, .03) * s, R, [(.112, 0), (.110, .03), (.094, .075), (.055, .115), (.01, .125)], (.10, .09, .10), "steel", 18)
    m.loft([[h + R @ (V(-.01 + r * np.cos(a), r * np.sin(a), z) * s) for a in np.linspace(.75, 2 * np.pi - .75, 15)] for r, z in ((.108, .04), (.135, -.01), (.160, -.06), (.185, -.105))], TEAM, "scale", cap=False, closed=False)
    for k in (-1, 1): m.tube([h + R @ V(.105, k * .015, .07) * s, h + R @ V(.13, k * .07, .13) * s, h + R @ V(.13, k * .10, .24) * s], [(.015, .006), (.018, .005), (.003, .003)], GOLD, "gold", n=6)
    m.ball(h + R @ V(.02, 0, -.075) * s, V(.082, .072, .055) * s, (.10, .07, .06), "leather", R, 12, 8)
def fur_cap(col=(.13, .08, .04)): return lambda m, h, R, s, cover, J: (cover(.0, col, "hair", 1.25, front=.40), m.ball(h + R @ V(.03, 0, .115) * s, V(.085, .06, .045) * s, col, "hair", R, 10, 7), [m.ball(h + R @ V(-.01, k * .075, .125) * s, V(.02, .028, .032) * s, col, "hair", R, 7, 5) for k in (-1, 1)])
def stole(m, J):
    C, c = J["C"], J["chest"]
    for s in (-1, 1): m.tube([c + C @ V(*q) for q in ((-.12, s * .03, .19), (-.02, s * .10, .235), (.115, s * .085, .13), (.155, s * .075, -.10), (.165, s * .08, -.32), (.19, s * .085, -.52))], [(.034, .009)] * 6, TEAM, "cloth", side=C @ V(0, 1, 0), n=8)
def pauldrons(col, mat, r=.10): return lambda m, J: [m.ball(J["chest"] + J["C"] @ V(-.005, s * (.225 + J["pad"]), .135), V(r * .95, r * .85, r * .8), col, mat, J["C"] @ roll(-s * 25), 12, 8, lambda q: q * np.where(q[:, 2:] < -.35, .8, 1)) for s in (-1, 1)]
def plates(m, J):
    """Square shoulder guards laced in the player's colour."""
    for s in (-1, 1): R = J["C"] @ roll(s * 28); m.box(J["chest"] + J["C"] @ V(-.01, s * .285, .02), (.20, .035, .24), TEAM, "scale", R)
def sash(m, J):
    B, c = J["B"], J["pel"] + J["B"] @ V(0, 0, .08)
    m.tube([c + B @ V(.135 * np.cos(a) * J["bulk"], .158 * np.sin(a) * J["bulk"], .01 * np.sin(2 * a)) for a in np.linspace(0, 2 * np.pi, 17)], [(.04, .014)] * 17, TEAM, "cloth", side=B @ V(0, 0, 1), n=8, cap=False)
    m.tube([c + B @ V(.10, .12, 0), c + B @ V(.13, .15, -.12), c + B @ V(.13 + .02 * J["pose"]["sway"], .16, -.26)], [(.03, .012), (.035, .010), (.045, .006)], TEAM, "cloth", n=8)
def crossbow(m, at, W, J):
    m.beam(at + W @ V(-.22, 0, .03), at + W @ V(.46, 0, .03), .038, WOODC, "wood", .045, W @ V(0, 0, 1)); m.box(at + W @ V(.12, 0, .10), (.26, .05, .10), (.20, .10, .05), "wood", W)
    m.tube([at + W @ V(.42 - .16 * abs(u) ** 1.7, u * .36, .035) for u in np.linspace(-1, 1, 11)], [(.012 + .010 * (1 - abs(u))) for u in np.linspace(-1, 1, 11)], (.30, .20, .08), "horn", n=7)
    b = .40 * J["pose"]["draw"]
    for s in (-1, 1): m.tube([at + W @ V(.26, s * .36, .04), at + W @ V(.26 - b * .8, 0, .05)], .004, LINEN, "cloth", n=4)
    a = J["pose"]["draw"]; m.beam(at + W @ V(.05, 0, .12), at + W @ V(.05 - .20 * np.sin(a * 1.4), 0, .12 + .22 * np.cos(a * 1.4)), .022, IRON, "steel")
def staff(m, at, W, J): shaft(m, at, W, -1.05, .72, .017); c = at + W @ V(.78, 0, 0); m.tube([c + W @ V(.075 * np.cos(a), 0, .075 * np.sin(a)) for a in np.linspace(0, 2 * np.pi, 13)], .013, GOLD, "gold", n=6, cap=False); m.ball(c, .026, GOLD, "gold", n=8, k=6)
def mace(m, at, W, J): shaft(m, at, W, -.12, .52, .015, IRON); m.ball(at + W @ V(.55, 0, 0), V(.062, .052, .052), GOLD, "gold", W, 8, 6); m.box(at + W @ V(.55, 0, 0), (.09, .14, .02), GOLD, "gold", W); m.box(at + W @ V(.55, 0, 0), (.09, .02, .14), GOLD, "gold", W)
def scimitar(m, at, W, J): sword(m, at, W, J, .74, .036, .16)
def thrown(tool): return lambda m, at, W, J: tool(m, at, W, J) if J["pose"]["load"] > .5 else None
