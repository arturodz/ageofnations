"""Four-legged animals: one builder, many shapes and gaits. Same axes as people.py."""
import numpy as np
from shapes import *

HORSE = dict(
    body=[(-.80, 1.24, .06, .08), (-.75, 1.20, .17, .19), (-.58, 1.18, .255, .275), (-.30, 1.15, .27, .28), (0, 1.11, .28, .29), (.28, 1.13, .25, .31), (.47, 1.15, .21, .29), (.60, 1.15, .14, .19), (.67, 1.16, .05, .07)],
    neck=[(.36, 1.22), (.58, 1.42), (.78, 1.64), (.90, 1.80)], neckr=[(.14, .29), (.115, .23), (.090, .175), (.078, .130)],
    head=[(.84, 1.84), (.95, 1.80), (1.08, 1.68), (1.22, 1.54), (1.28, 1.48)], headr=[(.062, .07), (.098, .142), (.082, .115), (.062, .076), (.052, .052)],
    ears=(.88, 1.92, .045, .13), coat=(.17, .085, .04), points=(.05, .03, .02), mane=True, tail=(-.79, 1.32, .62, .055),
    fore=(.40, .145, .95, .43, .31), hind=(-.50, .15, 1.00, .47, .42), thick=1.0, hoof=.062, past=.13, mat="coat")
CAMEL = dict(
    body=[(-.72, 1.52, .06, .08), (-.67, 1.48, .16, .19), (-.50, 1.47, .235, .27), (-.25, 1.50, .26, .32), (0, 1.52, .27, .36), (.25, 1.46, .25, .33), (.45, 1.44, .20, .28), (.58, 1.45, .12, .17), (.64, 1.46, .05, .07)],
    neck=[(.42, 1.50), (.72, 1.36), (.98, 1.52), (1.10, 1.86), (1.14, 2.06)], neckr=[(.12, .20), (.10, .145), (.085, .115), (.070, .090), (.065, .080)],
    head=[(1.06, 2.13), (1.16, 2.14), (1.32, 2.09), (1.46, 2.03), (1.52, 2.00)], headr=[(.050, .055), (.075, .090), (.060, .070), (.050, .055), (.040, .038)],
    ears=(1.08, 2.20, .035, .07), coat=(.48, .30, .15), points=(.30, .18, .09), hump=(-.02, 1.86, .27, .17, .24), tail=(-.71, 1.60, .55, .022),
    fore=(.40, .13, 1.22, .56, .46), hind=(-.46, .13, 1.27, .58, .52), thick=.92, hoof=.075, past=.13, mat="coat")
COW = dict(
    body=[(-.86, 1.20, .08, .10), (-.81, 1.10, .20, .24), (-.62, 1.05, .285, .32), (-.30, 1.00, .32, .35), (.05, .98, .33, .36), (.35, 1.02, .28, .35), (.55, 1.02, .22, .31), (.68, 1.00, .13, .21), (.75, 1.00, .05, .08)],
    neck=[(.50, 1.12), (.72, 1.18), (.90, 1.24)], neckr=[(.17, .26), (.13, .21), (.10, .15)],
    head=[(.86, 1.33), (.98, 1.28), (1.12, 1.16), (1.24, 1.04), (1.30, .99)], headr=[(.09, .07), (.115, .125), (.085, .105), (.075, .080), (.060, .055)],
    ears=(.90, 1.30, .05, .15), earout=True, coat=(.23, .10, .04), points=(.30, .22, .15), tail=(-.87, 1.24, .85, .020), horns=True, udder=True,
    fore=(.42, .16, .80, .34, .27), hind=(-.62, .17, .86, .40, .34), thick=1.10, hoof=.070, past=.10, mat="coat")
SHEEP = dict(
    body=[(-.50, .70, .10, .12), (-.46, .66, .19, .20), (-.32, .64, .245, .25), (-.10, .62, .26, .265), (.12, .63, .25, .26), (.30, .66, .20, .22), (.40, .68, .11, .13)],
    neck=[(.28, .74), (.42, .86), (.50, .92)], neckr=[(.13, .16), (.10, .13), (.085, .10)],
    head=[(.47, .97), (.54, .95), (.63, .87), (.70, .80), (.73, .77)], headr=[(.05, .05), (.068, .075), (.052, .060), (.042, .042), (.032, .03)],
    ears=(.50, .97, .028, .11), earout=True, coat=(.62, .56, .45), points=(.10, .075, .055), tail=(-.50, .72, .20, .045), woolly=True,
    fore=(.25, .10, .50, .22, .17), hind=(-.32, .11, .52, .24, .20), thick=.55, hoof=.036, past=.07, mat="wool")

ELEPHANT = dict(
    body=[(-1.25, 1.75, .12, .16), (-1.15, 1.72, .40, .50), (-.85, 1.72, .60, .70), (-.40, 1.72, .68, .78), (.10, 1.75, .70, .80), (.55, 1.82, .64, .76), (.90, 1.90, .50, .60), (1.10, 1.95, .34, .42), (1.20, 1.98, .14, .18)],
    neck=[(.80, 2.05), (1.10, 2.18), (1.32, 2.28)], neckr=[(.40, .50), (.34, .42), (.31, .38)],
    head=[(1.12, 2.42), (1.28, 2.50), (1.50, 2.36), (1.68, 2.08), (1.74, 1.86)], headr=[(.18, .18), (.33, .35), (.31, .34), (.20, .22), (.15, .16)],
    ears=(1.24, 2.40, .02, .04), coat=(.155, .135, .125), points=(.13, .11, .10), tail=(-1.25, 1.95, 1.05, .028),
    fore=(.70, .33, 1.45, .68, .60), hind=(-.84, .33, 1.45, .68, .60), thick=1.0, hoof=.18, past=.12, mat="leather", column=([.34, .27, .215, .19], [.19, .165, .16, .175, .185]))

def gait(ph, stride, kind="gallop"):
    """Hoof paths (x, z) for fore right, fore left, hind right, hind left, and how the trunk moves: bob, pitch."""
    off, duty, lift = {"gallop": ((.50, .36, .12, .0), .30, .24), "walk": ((.0, .5, .75, .25), .62, .09), "trot": ((.0, .5, .5, .0), .48, .12)}[kind]
    out = []
    for i, o in enumerate(off):
        p, reach = (ph - o) % 1, stride * duty
        if p < duty: out.append((reach * (.5 - p / duty), 0.0, 0.0))
        else:
            u = (p - duty) / (1 - duty); e = smooth(u)
            out.append((reach * (e - .5) , lift * np.sin(np.pi * u) * (1.15 if i < 2 else .9), np.sin(np.pi * min(1, u * 1.35))))
    c = 2 * np.pi * ph
    if kind == "gallop": return out, .045 * np.sin(c + .9), 6.0 * np.sin(c - .5)
    return out, .012 * np.cos(2 * c), 1.0 * np.sin(2 * c)

STAND = ([(0.02, 0, 0), (-.05, 0, 0), (-.04, 0, 0), (.06, 0, 0)], 0., 0.)

def beast(m, b, hooves=STAND, nod=0., tail=0., turn=0., gear=(), fold=0., scale=1.0):
    """Adds an animal. `nod` lowers the head, `turn` looks aside, `fold` tucks the legs in for a fall. Returns seat position and trunk frame."""
    legs, bob, tilt = hooves
    S = V(0, 0, bob); T = pitch(-tilt); hub = V(0, 0, b["body"][4][1] if len(b["body"]) > 4 else .6)
    at = lambda p: (T @ (np.asarray(p, float) - hub) + hub + S)
    coat, pts, mat = b["coat"], b["points"], b["mat"]
    n = 20; a = np.arange(n) / n * 2 * np.pi
    rings = []
    for x, z, ry, rz in b["body"]:
        w = 1 + (.035 * np.sin(a * 5 + x * 23) + .03 * np.sin(a * 3 - x * 31) if b.get("woolly") else 0)
        # Broader below the middle, with a hint of a spine.
        rings.append(np.array([at((x, np.cos(q) * ry * k * (1 - .10 * np.sin(q)), z + np.sin(q) * rz * k)) for q, k in zip(a, np.broadcast_to(w, n))]))
    m.loft(rings, coat, mat)
    if "hump" in b: x, z, rx, ry, rz = b["hump"]; m.ball(at((x, 0, z)), V(rx, ry, rz), coat, "hair", T, 14, 10)
    # Neck and head swing about the root of the neck.
    root = V(b["neck"][0][0], 0, b["neck"][0][1]); H = yaw(turn) @ pitch(nod)
    def fwd(p, k=1.0): p = V(p[0], 0, p[1]) - root; return at(root + (yaw(turn * k) @ pitch(nod * k)) @ p)
    neck = [fwd(p, .35 + .65 * i / (len(b["neck"]) - 1)) for i, p in enumerate(b["neck"])]
    m.tube(neck, b["neckr"], coat, mat, side=T @ yaw(turn) @ V(0, 1, 0), n=16)
    head = [fwd(p) for p in b["head"]]
    m.tube(head, b["headr"], lambda t, j: tuple(np.array(coat if t < .72 else pts)), mat if not b.get("woolly") else "coat", side=T @ yaw(turn) @ V(0, 1, 0), n=14)
    HR = T @ H
    ex, ez, er, el = b["ears"]
    for s in (-1, 1):
        o = fwd((ex, ez)) + HR @ V(0, s * b["headr"][1][0] * .72, -.03)
        d = HR @ (V(-.15, s * 1.0, .02) if b.get("earout") else V(.05, s * .25, 1.0))
        m.tube([o, o + d * el * .5, o + d * el], [(er * .6, er * .4), (er * .8, er * .35), (.004, .004)], coat, mat if not b.get("woolly") else "coat", n=7)
        eye = head[1] * .55 + head[2] * .45 + HR @ V(0, s * b["headr"][1][0] * .93, .035)
        m.ball(eye, .016 if b["headr"][1][0] > .07 else .010, (.015, .01, .008), "horn", n=6, k=4)
        if b.get("horns"): p = fwd((.90, 1.40)); m.tube([p + HR @ V(0, s * .07, -.01), p + HR @ V(.02, s * .20, .03), p + HR @ V(.08, s * .27, .13)], [.028, .020, .004], (.55, .48, .36), "horn", n=7)
        if b.get("antlers"):
            p = o + HR @ V(-.01, -s * .02, .02)
            m.tube([p, p + HR @ V(-.10, s * .12, .18), p + HR @ V(-.06, s * .24, .38), p + HR @ V(.06, s * .22, .52)], [.016, .014, .011, .004], (.30, .20, .11), "horn", n=6)
            for q, r in (((-.08, s * .10, .15), (.10, s * .12, .24)), ((-.08, s * .20, .30), (.10, s * .26, .40)), ((-.06, s * .24, .38), (-.14, s * .34, .52))): m.tube([p + HR @ V(*q), p + HR @ V(*r)], [.011, .003], (.30, .20, .11), "horn", n=5)
        for (sx, sz), path, rad, col in b.get("spikes", ()): p = fwd((sx, sz)); m.tube([p + HR @ V(x, s * y, z) for x, y, z in path], rad, col, "horn", n=7)     # any other horns, tusks and beards
        if b.get("tusks"): m.tube([head[3] + HR @ V(0, s * .045, -.03), head[3] + HR @ V(.03, s * .07, .0), head[3] + HR @ V(.02, s * .075, .04)], [.010, .008, .002], (.7, .65, .5), "horn", n=5)
    if b.get("mane"):
        crest = [neck[i] + HR @ V(-.05, 0, .03) + (T @ unit(V(-(b["neck"][min(i + 1, 3)][1] - b["neck"][max(i - 1, 0)][1]), 0, b["neck"][min(i + 1, 3)][0] - b["neck"][max(i - 1, 0)][0]))) * b["neckr"][i][1] * .92 for i in range(4)]
        for s in (-1, 1): m.loft([[c + HR @ V(-.02 * u, s * (.018 + .075 * u ** .6), -.17 * u + .02 * np.sin(i * 2.3 + u * 5)) for u in np.linspace(0, 1, 6)] for i, c in enumerate(curve(crest + [head[0] + HR @ V(.05, 0, .06)], 5))], pts, "hair", cap=False, closed=False)
    tx, tz, tl, tr = b["tail"]
    o = at((tx, 0, tz)); sw = tail
    if b.get("paws") and tl > .3:     # long tails hang, and curl up at the tip
        m.tube([o + V(.08, 0, -.02), o + V(-.06, .02 * sw, -.06), o + V(-.14 - bob, .08 * sw, -tl * .45), o + V(-.19 - bob * 2, .15 * sw, -tl * .78), o + V(-.33 - bob * 3, .22 * sw, -tl * .86)], [tr * .9, tr, tr * b.get("brush", 1), tr * b.get("brush", 1), tr * .5], coat, "hair", n=9)
    else: m.tube([o + V(.04, 0, -.02), o + V(-.09 - .10 * abs(bob) * 8, .02 * sw, -.05), o + V(-.13 - bob * 1.5, .08 * sw, -tl * .5), o + V(-.09 - bob * 2.5, .16 * sw, -tl)], [tr * .55, tr * .9, tr * 1.25, tr * (.35 if tr > .03 else 2.2)], pts if b.get("mane") or tr < .03 else coat, "hair", n=9)
    if b.get("udder"): m.ball(at((-.42, 0, .70)), V(.15, .11, .09), (.55, .34, .27), "skin", T, 10, 6)
    # Legs: shoulder or stifle, knee or hock, fetlock, hoof.
    th = b["thick"]
    for i, (dx, dz, bend) in enumerate(legs):
        s = -1 if i % 2 == 0 else 1
        x, y, z, l1, l2 = b["fore"] if i < 2 else b["hind"]
        top = at((x, s * y, z))
        hx, hz = x + (0 if i < 2 else -.10) + dx, dz
        if fold: hx, hz = lerp(hx, x + (.38 if i < 2 else .30), fold), lerp(hz, z - .42 * (l1 + l2), fold)
        hoof = V(hx, s * y * .92, hz + b["hoof"])
        fet = hoof + V(-.045 - .10 * bend, 0, b["past"] * (1 - .35 * bend))
        joint, fet = ik(top, fet, l1, l2, V(1, 0, .1) if i < 2 else V(-1, 0, .1))
        up = .085 if i < 2 else .115
        thigh, shin = b.get("column") or ([up * 1.25, up, .060, .052], [.054, .037, .034, .042, .040])
        m.tube(curve([at((x + (.02 if i < 2 else .03), s * (y - .02), z + .16 * z)), top, joint], 6, .25), ramp([0, .45, .8, 1], thigh, np.linspace(0, 1, 13)) * th, coat, mat if not b.get("woolly") else "coat", n=10)
        m.tube([joint, lerp(joint, fet, .25), lerp(joint, fet, .75), fet, hoof + V(0, 0, .012)], np.array(shin) * th, lambda t, j: tuple(lerp(np.array(coat if not b.get("woolly") else pts), np.array(pts), min(1, t * 1.6))), "coat", n=9)
        if b.get("paws"):
            m.ball(top, V(.15, .085, .17) * th, coat, mat, T, 12, 8)     # shoulder and haunch run into the trunk
            m.ball(hoof + V(b["hoof"] * .45, 0, -b["hoof"] * .35), V(b["hoof"] * 1.5, b["hoof"] * 1.05, b["hoof"] * .70), pts, "coat", pitch(35 * bend), n=10, k=7)
        else: m.turned(hoof - V(0, 0, b["hoof"]), pitch(35 * bend), [(b["hoof"] * 1.0, 0), (b["hoof"] * 1.02, .015), (b["hoof"] * .78, b["hoof"] * 1.1)], (.06, .045, .035), "horn", 10)
    J = dict(at=at, T=T, fwd=fwd, HR=HR, b=b, sway=tail, bob=bob, top=b["body"][4][1] + b["body"][4][3] + (.20 if "hump" in b else 0))
    for g in gear: g(m, J)
    return at((-.02, 0, J["top"])), T

# --- Tack ----------------------------------------------------------------------------------------------------------

def blanket(x0, x1, hem, col, mat="cloth", fold=.02, grow=.025):
    """Cloth or armour over the back, hanging to `hem`."""
    def f(m, J):
        B = np.array(J["b"]["body"]); rings = []
        for x in np.linspace(x0, x1, 15):
            zc, ry, rz = (np.interp(x, B[:, 0], B[:, i]) for i in (1, 2, 3))
            ry, rz = max(ry, .15) + grow, max(rz, .17) + grow
            if "hump" in J["b"]: hx, hz, rx, hy, hr = J["b"]["hump"]; rz = max(rz, hz + hr * np.sqrt(max(0, 1 - ((x - hx) / rx) ** 2)) + grow - zc)
            row = []
            for u in np.linspace(-1, 1, 21):
                if abs(u) < .6: q = u / .6 * np.pi / 2; y, z = np.sin(q) * ry, zc + np.cos(q) * rz
                else: t = (abs(u) - .6) / .4; y = np.sign(u) * (ry + .05 * t + fold * t * np.sin(x * 17 + J["sway"] * 1.5) + .03 * J["sway"] * t); z = lerp(zc, hem, t)
                p = J["at"]((x, y, z)); row.append(p)
            rings.append(row)
        m.loft(rings, col, mat, cap=False, closed=False)
    return f
def saddle(m, J):
    z = J["top"]; m.ball(J["at"]((-.02, 0, z - .02)), V(.27, .20, .065), (.13, .06, .03), "leather", J["T"], 14, 8)
    for x, h in ((.20, .09), (-.26, .11)): m.tube([J["at"]((x, y, z + h - abs(y) * abs(y) * 5)) for y in np.linspace(-.13, .13, 7)], .028, (.13, .06, .03), "leather", n=7)
def reins(m, J):
    b = J["b"]; h = [J["fwd"](p) for p in b["head"]]
    for k, w in ((1, 1.08), (3, 1.12)):
        r = np.array(b["headr"][k]) * w; m.tube([h[k] + J["HR"] @ V(0, r[0] * np.cos(a), r[1] * np.sin(a)) for a in np.linspace(0, 2 * np.pi, 13)], .010, (.10, .05, .025), "leather", n=5, cap=False)
    for s in (-1, 1): m.tube([h[3] + J["HR"] @ V(0, s * .06, 0), J["at"]((.55, s * .16, J["top"] + .05)), J["at"]((.32, s * .05, J["top"] + .24))], .008, (.10, .05, .025), "leather", n=5)
def crinet(col, mat):
    """Neck and head armour."""
    def f(m, J):
        b = J["b"]; side = J["HR"] @ V(0, 1, 0)
        m.tube([J["fwd"](p, .35 + .65 * i / (len(b["neck"]) - 1)) for i, p in enumerate(b["neck"])], np.array(b["neckr"]) * 1.13, col, mat, side=side, n=16)
        m.tube([J["fwd"](p) for p in b["head"][:4]], np.array(b["headr"][:4]) * 1.14, col, mat, side=side, n=14)
    return f
