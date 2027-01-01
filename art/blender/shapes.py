"""Mesh building blocks. A figure is rebuilt from joint positions for every frame, so limbs bend without creases and cloth
drapes over the legs. Lengths in metres; a figure looks along +x, its left is +y, up is +z."""
import functools, inspect
import numpy as np

TEAM = (0.60, 0.05, 0.60)  # magenta: the game puts the player's colour here

def V(*a): return np.array(a, float)
def unit(v): v = np.asarray(v, float); return v / max(np.linalg.norm(v), 1e-9)
def rot(axis, deg):
    a, (x, y, z) = np.radians(deg), unit(axis)
    c, s, C = np.cos(a), np.sin(a), 1 - np.cos(a)
    return np.array([[c + x * x * C, x * y * C - z * s, x * z * C + y * s], [y * x * C + z * s, c + y * y * C, y * z * C - x * s], [z * x * C - y * s, z * y * C + x * s, c + z * z * C]])
def yaw(d): return rot((0, 0, 1), d)
def pitch(d): return rot((0, 1, 0), d)   # positive leans forward
def roll(d): return rot((1, 0, 0), d)
def lerp(a, b, t): return a + (b - a) * t
def smooth(t): t = np.clip(t, 0, 1); return t * t * (3 - 2 * t)

def remembers(f):
    """Marks a maker of figures: each figure keeps what it was made with, so that `halfway` can make the moments between."""
    sig = inspect.signature(f); loose = [n for n, v in sig.parameters.items() if v.kind is v.VAR_KEYWORD]
    @functools.wraps(f)
    def g(*a, **k): m = f(*a, **k); q = sig.bind(*a, **k); q.apply_defaults(); m.made = (f, {**{n: v for n, v in q.arguments.items() if n not in loose}, **q.kwargs}); return m
    return g
def blend(w, xs):
    """Poses, numbers, turns and lists of them, weighed together; whatever cannot be weighed stays as in the second."""
    a = xs[1]
    if any(isinstance(x, (bool, str, type(None))) for x in xs): return a
    if isinstance(a, dict): return {k: unit(blend(w, [x[k] for x in xs])) if k in ("wdir", "wup") else blend(w, [x[k] for x in xs]) for k in a} if all(isinstance(x, dict) and a.keys() <= x.keys() for x in xs) else a
    if isinstance(a, (list, tuple)): return type(a)(blend(w, q) for q in zip(*xs)) if all(isinstance(x, (list, tuple)) and len(x) == len(a) for x in xs) else a
    if callable(a) or np.ndim(a) and len({np.shape(x) for x in xs}) > 1: return a
    o = sum(k * np.asarray(x, float) for k, x in zip(w, xs))
    if np.shape(o) == (3, 3): u, _, v = np.linalg.svd(o); return u @ v
    return o if np.ndim(o) else float(o)
def halfway(p, a, b, c, t):
    """The figure `t` of the way from `a` to `b`, in a curve that comes from `p` and goes on to `c`; None if they were made differently."""
    if any(getattr(m, "made", (None,))[0] is not getattr(a, "made", (0,))[0] for m in (p, a, b, c)): return None
    w = (-t / 2 + t * t - t ** 3 / 2, 1 - 2.5 * t * t + 1.5 * t ** 3, t / 2 + 2 * t * t - 1.5 * t ** 3, (t ** 3 - t * t) / 2); f = a.made[0]
    return f(**blend(w, [m.made[1] for m in (p, a, b, c)]))

class Mesh:
    def __init__(self): self.v, self.f, self.c, self.r, self.m, self.n, self.xf, self.tag, self.parts = [], [], [], [], [], 0, None, None, []
    def begin(self, tag): self.tag = tag; self.parts.append((tag, self.n))
    def add(self, v, f, col, mat, rest=None):
        v = np.asarray(v, float)
        rest = v if rest is None else np.asarray(rest, float)
        col = np.asarray(col, float)
        if col.ndim == 1: col = np.tile(col, (len(v), 1))
        if self.xf is not None: v = v @ self.xf[0].T + self.xf[1]
        self.v.append(v); self.c.append(col); self.r.append(rest + 3.7 * len(self.v))
        self.f += [tuple(i + self.n for i in q) for q in f]
        self.m += [(mat, self.tag)] * len(f)
        self.n += len(v)

    def loft(self, rings, col, mat, cap=True, closed=True, along=None, hub=None):
        """Skin over rings of equal length. `col` may be a function of (ring share, angle share)."""
        rings = [np.asarray(r, float) for r in rings]
        k, n = len(rings), len(rings[0])
        v = np.concatenate(rings)
        if along is None: along = np.cumsum([0] + [np.linalg.norm(rings[i + 1].mean(0) - rings[i].mean(0)) + 1e-3 for i in range(k - 1)])
        size = np.mean([np.linalg.norm(r - r.mean(0), axis=1).mean() for r in rings])
        ang = np.arange(n) / n * 2 * np.pi
        rest = np.array([[np.cos(a) * size, np.sin(a) * size, h] for h in along for a in ang])
        m = n if closed else n - 1
        f = [(i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j) for i in range(k - 1) for j in range(m)]
        if cap and closed: f += [tuple(range(n))[::-1], tuple((k - 1) * n + j for j in range(n))]
        # Faces must look outwards, whichever way the rings run.
        q, mid = v[np.array([x[:4] for x in f[:(k - 1) * m]])], v.mean(0) if hub is None else hub
        if np.einsum("ij,ij->i", np.cross(q[:, 1] - q[:, 0], q[:, 2] - q[:, 0]), q[:, 0] - mid).sum() < 0: f = [x[::-1] for x in f]
        if callable(col): col = np.array([col(i / max(k - 1, 1), j / n) for i in range(k) for j in range(n)])
        self.add(v, f, col, mat, rest)

    def tube(self, pts, rad, col, mat, side=(0, 1, 0), n=12, cap=True):
        """`rad` per point: a radius, or a pair (along `side`, across it)."""
        P = np.asarray(pts, float)
        R = np.asarray(rad, float)
        if R.ndim == 0: R = np.full(len(P), float(R))
        if R.ndim == 1: R = np.stack([R, R], 1)
        T = np.gradient(P, axis=0)
        s, rings, a = unit(side), [], np.arange(n) / n * 2 * np.pi
        for p, t, r in zip(P, T, R):
            t = unit(t)
            s = unit(s - t * (s @ t))
            u = np.cross(t, s)
            rings.append(p + np.outer(np.cos(a) * r[0], s) + np.outer(np.sin(a) * r[1], u))
        self.loft(rings, col, mat, cap)

    def ball(self, c, r, col, mat, R=np.eye(3), n=12, k=8, shape=None):
        r = np.broadcast_to(np.asarray(r, float), (3,))
        rings = []
        for i in range(k + 1):
            th = np.pi * (0.02 + 0.96 * i / k)
            a = np.arange(n) / n * 2 * np.pi
            q = np.stack([np.sin(th) * np.cos(a), np.sin(th) * np.sin(a), np.full(n, -np.cos(th))], 1)
            if shape: q = shape(q)
            rings.append(q * r @ R.T + c)
        self.loft(rings, col, mat)

    def turned(self, c, R, profile, col, mat, n=16):
        """Lathe work: profile of (radius, height) around the local z axis."""
        a = np.arange(n) / n * 2 * np.pi
        self.loft([np.stack([r * np.cos(a), r * np.sin(a), np.full(n, h)], 1) @ R.T + c for r, h in profile], col, mat)

    def box(self, c, size, col, mat, R=np.eye(3), taper=1.0):
        x, y, z = np.asarray(size, float) / 2
        # A small bevel catches the light.
        b = min(x, y, z) * 0.35
        def ring(h, k, i): return [((sx * (x - i) + tx * 0) * k, (sy * (y - i)) * k, h) for sx, sy, tx in ((-1, -1, 0), (1, -1, 0), (1, 1, 0), (-1, 1, 0))]
        rs = [ring(-z, 1, b), ring(-z + b, 1, 0), ring(z - b, taper, 0), ring(z, taper, b)]
        self.loft([np.array(r) @ R.T + c for r in rs], col, mat)

    def beam(self, a, b, w, col, mat, h=None, up=(0, 0, 1)):
        a, b = np.asarray(a, float), np.asarray(b, float)
        x = unit(b - a); y = np.cross(up, x)
        y = unit(y) if np.linalg.norm(y) > 1e-6 else V(0, 1, 0)
        R = np.stack([x, y, np.cross(x, y)], 1)
        self.box((a + b) / 2, (np.linalg.norm(b - a), w, h or w), col, mat, R)

    def plate(self, pts, thick, col, mat, c, R):
        """Flat outline in the local x-z plane with bevelled faces."""
        P = np.asarray(pts, float); mid = P.mean(0)
        ring = lambda y, k: np.stack([mid[0] + (P[:, 0] - mid[0]) * k, np.full(len(P), y), mid[1] + (P[:, 1] - mid[1]) * k], 1) @ R.T + c
        self.loft([ring(-thick / 2, 0.86), ring(0, 1.0), ring(thick / 2, 0.86)], col, mat)

def curve(pts, k=12, soft=0.35):
    """Polyline with rounded corners, sampled `k` times per segment."""
    P = [np.asarray(p, float) for p in pts]
    out = [P[0]]
    for i in range(1, len(P) - 1):
        a, b, c = lerp(P[i], P[i - 1], soft), P[i], lerp(P[i], P[i + 1], soft)
        out += [lerp(out[-1], a, t) for t in np.linspace(0, 1, k // 2 + 1)[1:]]
        out += [(1 - t) ** 2 * a + 2 * t * (1 - t) * b + t * t * c for t in np.linspace(0, 1, k // 2 + 1)[1:]]
    out += [lerp(out[-1], P[-1], t) for t in np.linspace(0, 1, k // 2 + 1)[1:]]
    return np.array(out)

def ik(a, b, l1, l2, pole):
    """Middle joint of a two-bone limb from a to b, and the reachable end."""
    d = b - a
    L = np.linalg.norm(d)
    if L > (l1 + l2) * 0.995: b = a + d * (l1 + l2) * 0.995 / L; d = b - a; L = np.linalg.norm(d)
    x = unit(d)
    p = np.asarray(pole, float); p = unit(p - x * (p @ x))
    q = np.clip((l1 * l1 - l2 * l2 + L * L) / (2 * L), -l1, l1)
    return a + x * q + p * np.sqrt(max(l1 * l1 - q * q, 0)), b

def ramp(ts, vs, t): return np.interp(t, ts, vs)
