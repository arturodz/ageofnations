"""More pictures for every movement, without painting again: each painted picture lies exactly over a 3D figure, so the paint is
carried over the surface of that figure to the poses and directions between.
  uv run --with pillow --with numpy --with numba python art/kit/smooth_units.py OUT [NAME...]"""
import sys, os, types, difflib
H = os.path.dirname(os.path.abspath(__file__)); RAW = os.path.join(H, "..", "raw")
sys.modules["bpy"] = types.ModuleType("bpy"); sys.path.insert(0, os.path.join(H, "..", "blender"))
import numpy as np, numba as nb
from PIL import Image
import stage, units
from butcher import MORE
from shapes import halfway
S = 2                       # samples per pixel each way
SEE = .05                   # metres behind the front surface that still count as seen
EL = np.radians(stage.ELEVATION)

def triangles(f): return np.array([(q[0], q[i], q[i + 1]) for q in f for i in range(1, len(q) - 1)], np.int32)
class Body:
    """A pose: its corners, its triangles, and the pieces it is made of."""
    def __init__(s, m):
        s.v, s.T, s.keys, s.at = np.concatenate(m.v), triangles(m.f), [], []
        mat = np.zeros(m.n, int); names = sorted({str(k) for k in m.m})
        for q, k in zip(m.f, m.m): mat[q[0]] = names.index(str(k)) + 1
        c = np.concatenate(m.c); s.team = np.minimum(c[:, 0], c[:, 2]) - c[:, 1] > .2; s.piece = np.repeat(np.arange(len(m.v)), [len(v) for v in m.v])
        a = 0
        for v, c in zip(m.v, m.c): s.keys.append((len(v), names[mat[a:a + len(v)].max() - 1], tuple(np.round(c[0], 2)))); s.at.append(a); a += len(v)
    def like(s, o):
        """For each of this body's corners the same corner of `o`, or -1."""
        if s.keys == o.keys: return np.arange(len(s.v))
        out = np.full(len(s.v), -1)
        for i, j, n in difflib.SequenceMatcher(None, s.keys, o.keys, False).get_matching_blocks():
            for k in range(n): out[s.at[i + k]:s.at[i + k] + s.keys[i + k][0]] = np.arange(s.keys[i + k][0]) + o.at[j + k]
        return out
def between(p, a, b, c, t):
    """The pose `t` of the way from `a` to `b`, in a curve that comes from `p` and goes on to `c`. What only `a` holds stays as in `a`."""
    w = (-t / 2 + t * t - t ** 3 / 2, 1 - 2.5 * t * t + 1.5 * t ** 3, t / 2 + 2 * t * t - 1.5 * t ** 3, (t ** 3 - t * t) / 2); out = np.zeros_like(a.v); miss = np.zeros(len(a.v), bool)
    for k, o in zip(w, (p, a, b, c)): m = a.like(o); out += k * o.v[m]; miss |= m < 0
    out[miss] = a.v[miss]; r = object.__new__(Body); r.v, r.T, r.keys, r.at, r.team, r.piece = out, a.T, a.keys, a.at, a.team, a.piece; return r

@nb.njit(cache=True)
def raster(P, Z, T, W, H_):
    """Nearest triangle and where in it, for every sample."""
    zb = np.full((H_, W), 1e9); idx = np.full((H_, W), -1, np.int32); bc = np.zeros((H_, W, 2), np.float32)
    for t in range(len(T)):
        a, b, c = T[t]
        x0, y0, x1, y1, x2, y2 = P[a, 0], P[a, 1], P[b, 0], P[b, 1], P[c, 0], P[c, 1]
        D = (x1 - x0) * (y2 - y0) - (x2 - x0) * (y1 - y0)
        if abs(D) < 1e-9: continue
        for y in range(max(0, int(np.floor(min(y0, y1, y2) - .5))), min(H_, int(np.ceil(max(y0, y1, y2) + .5)))):
            for x in range(max(0, int(np.floor(min(x0, x1, x2) - .5))), min(W, int(np.ceil(max(x0, x1, x2) + .5)))):
                u = ((x + .5 - x0) * (y2 - y0) - (x2 - x0) * (y + .5 - y0)) / D
                v = ((x1 - x0) * (y + .5 - y0) - (x + .5 - x0) * (y1 - y0)) / D
                if u < -1e-6 or v < -1e-6 or u + v > 1 + 1e-6: continue
                z = Z[a] + u * (Z[b] - Z[a]) + v * (Z[c] - Z[a])
                if z < zb[y, x]: zb[y, x] = z; idx[y, x] = t; bc[y, x, 0] = u; bc[y, x, 1] = v
    return zb, idx, bc

def turned(v, d):
    a = np.radians(-90 - 45 * d); c, s = np.cos(a), np.sin(a)
    return v @ np.array([[c, s, 0], [-s, c, 0], [0, 0, 1]])
class View:
    """A pose seen from direction `d`, which may lie between two of the eight, with `k` samples to a pixel."""
    def __init__(s, body, d, size, k):
        W, H_, F, px = size; w = turned(body.v, d); s.k, s.body = k, body
        s.P = np.stack([(W / 2 + px * w[:, 0]) * k, (H_ - F - px * (w[:, 1] * np.sin(EL) + w[:, 2] * np.cos(EL))) * k], 1); s.Z = w[:, 1] * np.cos(EL) - w[:, 2] * np.sin(EL)
        s.zb, s.idx, s.bc = raster(s.P, s.Z, body.T, W * k, H_ * k)
        s.q = np.column_stack([s.P / (k * px), s.Z])
        # Paint strays a little over the border between two pieces: what lies well inside one is surer.
        o = np.where(s.idx >= 0, body.piece[body.T[s.idx, 0]], -1); s.pure = np.where(np.all([np.roll(o, *r) == o for r in ((1, 0), (-1, 0), (1, 1), (-1, 1))], 0), 1, .2)

def spread(idx, n):
    """Every sample within `n` of the figure learns which sample of the figure is next to it."""
    h, w = idx.shape; yy, xx = np.mgrid[:h, :w]; ny, nx = yy.copy(), xx.copy(); have = idx >= 0
    for i in range(n):
        for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0)):
            h2 = np.roll(have, (dy, dx), (0, 1)); take = h2 & ~have
            ny[take], nx[take] = np.roll(ny, (dy, dx), (0, 1))[take], np.roll(nx, (dy, dx), (0, 1))[take]; have = have | take
    return have, ny, nx

def bilinear(img, x, y):
    h, w, _ = img.shape; x, y = x - .5, y - .5; x0, y0 = np.floor(x).astype(int), np.floor(y).astype(int); fx, fy = (x - x0)[:, None], (y - y0)[:, None]
    g = lambda yy, xx: img[np.clip(yy, 0, h - 1), np.clip(xx, 0, w - 1)]
    return (g(y0, x0) * (1 - fx) + g(y0, x0 + 1) * fx) * (1 - fy) + (g(y0 + 1, x0) * (1 - fx) + g(y0 + 1, x0 + 1) * fx) * fy

def normals(q, t):
    n = np.cross(q[t[:, 1]] - q[t[:, 0]], q[t[:, 2]] - q[t[:, 0]]); return n / np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-12)
def carry(view, sources):
    """The picture of `view`. `sources`: (weight, view at one sample per pixel, painted picture with colours times alpha)."""
    have, ny, nx = spread(view.idx, 2 * view.k); ys, xs = np.nonzero(have); by, bx = ny[ys, xs], nx[ys, xs]
    t, (u, v) = view.idx[by, bx], view.bc[by, bx].T; inside = view.idx[ys, xs] >= 0; tri = view.body.T[t]; a, b, c = tri.T; n = len(ys); team = view.body.team[tri].any(1)
    col, tot, edge, et, last, lt = np.zeros((n, 3)), np.zeros(n), np.zeros(n), np.zeros(n), np.zeros((n, 3)), np.zeros(n)
    off = np.stack([xs - bx, ys - by], 1) / view.k; N = normals(view.q, tri)
    for w, src, img in sources:
        m = view.body.like(src.body); there = m[a] >= 0; A, B, C = m[a], m[b], m[c]
        at = lambda q: q[A] + (q[B] - q[A]) * (u[:, None] if q.ndim > 1 else u) + (q[C] - q[A]) * (v[:, None] if q.ndim > 1 else v)
        p, z = at(src.P), at(src.Z); ix, iy = np.clip(p[:, 0].astype(int), 0, src.zb.shape[1] - 1), np.clip(p[:, 1].astype(int), 0, src.zb.shape[0] - 1)
        s = bilinear(img, p[:, 0] + off[:, 0], p[:, 1] + off[:, 1]); al = s[:, 3]; rgb = s[:, :3] / np.maximum(al, 1e-3)[:, None]
        behind = z - src.zb[iy, ix]; M = normals(src.q, np.stack([A, B, C], 1)); same = np.exp(6 * ((N * M).sum(1) - 1)) * np.clip(np.abs(M[:, 2]) * 3, .1, 1)
        near = there & (behind < SEE); q = (w * near * np.clip(al * 1.5 - .5, 0, 1) * same) ** 2
        q *= src.pure[iy, ix] ** 2 * np.where(~team & (np.minimum(rgb[:, 0], rgb[:, 2]) - rgb[:, 1] > .15), .02, 1)
        # Beside the figure only what lies beside it there as well, and not before another part of it, tells where paint ends.
        near &= inside | (src.idx[np.clip((p[:, 1] + off[:, 1]).astype(int), 0, src.zb.shape[0] - 1), np.clip((p[:, 0] + off[:, 0]).astype(int), 0, src.zb.shape[1] - 1)] < 0)
        col += rgb * q[:, None]; tot += q; e = (w * near) ** 2; edge += e * al; et += e
        f = there * w * np.exp(-np.maximum(np.minimum(behind, 50), 0) * 20) * al + 1e-9 * al; last += rgb * f[:, None]; lt += f
    seen = tot > 1e-7; rgb = np.where(seen[:, None], col / np.maximum(tot, 1e-12)[:, None], last / np.maximum(lt, 1e-12)[:, None])
    # What no picture shows well gets the usual colour of its piece, or a raised arm would be painted with scraps from around it.
    pc = view.body.piece[a]; k = pc.max() + 1; sure = np.bincount(pc, tot, k); usual = np.stack([np.bincount(pc, rgb[:, i] * tot, k) for i in range(3)], 1) / np.maximum(sure, 1e-12)[:, None]
    f = np.where(sure[pc] > 1, tot / (tot + 1e-4), 1)[:, None]; rgb = rgb * f + usual[pc] * (1 - f)
    alpha = np.where(inside, 1, edge / np.maximum(et, 1e-9))
    h, w = view.idx.shape; out = np.zeros((h, w, 4)); out[ys, xs] = np.column_stack([rgb * alpha[:, None], alpha]); k = view.k
    return out.reshape(h // k, k, w // k, k, 4).mean((1, 3)), (inside & ~seen).sum() / max(1, inside.sum())

def detail(p):
    """What of a picture (colours times alpha) is finer than three pixels, and where that can be told: inside the figure."""
    b = sum(np.roll(p, (y, x), (0, 1)) * (2 - abs(y)) * (2 - abs(x)) for y in (-1, 0, 1) for x in (-1, 0, 1)) / 16
    return p[..., :3] - b[..., :3] / np.maximum(b[..., 3:], 1e-3), b[..., 3] > .995
def crisp(o, like):
    """Carrying softens the paint; give it back as much fine detail as the pictures it came from, or every other picture would shimmer."""
    h, m = detail(o); L = [(w, np.square(g[i]).mean()) for w, (g, i) in ((w, detail(c)) for w, c in like) if i.any()]
    if not m.any() or not L: return o
    gain = (sum(w * e for w, e in L) / sum(w for w, _ in L) / max(np.square(h[m]).mean(), 1e-9)) ** .5 * 1.13 - 1      # some of it is lost again where colours reach black or white
    o = o.copy(); o[..., :3][m] = (o[..., :3] + np.clip(gain, 0, 2.5) * h)[m].clip(0, 1); return o

WALKS, WORKS = ("walk", "wood", "food", "ore", "run"), ("chop", "mine", "farm", "build", "forage", "sow", "carve")
EASE = {4: ((0, 1), (1, 2), (0, 3)), 6: ((0, 1), (1, 2), (2, 3), (2, 4), (1, 4), (0, 5))}     # moments added between the poses of rest; `REST` in motion.rs plays them
FLAT = {"ram": ("walk", "die"), "war_wagon": ("attack", "die"), "war_elephant": ("attack",), "ballista_elephant": ("attack",)}   # painted without the player's colour, or with it in the wrong place: paint from `idle`
def targets(c, ms, bodies, first, IDLE):
    """What to draw for a clip: bodies with their sources as (weight, painted column, body it was painted on)."""
    n, col = len(ms), lambda i: first + i % n; B = bodies; own = lambda i: (B[i], [(1, col(i), B[i])]); loops = c in WORKS or c == "attack" and n == 8
    def body(p, i, j, q, t):
        m = halfway(ms[p], ms[i], ms[j], ms[q], t); return Body(m) if m else between(B[p], B[i], B[j], B[q], t)
    def mid(i, j, p, q): return body(p, i, j, q, .5), [(1, col(i), B[i]), (.6, col(j), B[j])]
    if c in WALKS:
        m = 20 if n == 8 else 8; f = getattr(ms, "f", None); out = []; at = {}
        pose = lambda i: B[i] if i < n else at.setdefault(i, Body(f(i / n))) if f and not isinstance(f(0), dict) else B[i % n]
        for k in range(m):
            i, t = divmod(k * n / m, 1); i = int(i); body = B[i] if t < 1e-6 else Body(f(k / m)) if f and not isinstance(f(0), dict) else between(B[i - 1], B[i], B[(i + 1) % n], B[(i + 2) % n], t)
            out.append((body, [(1 - .6 * t, col(i), B[i]), (.4 + .6 * t, col(i + 1), pose(i + 1))][:1 if t < 1e-6 else 2]))
        return out
    if c == "carcass": return [own(i) for i in range(n)]
    if c == "idle": return [own(i) for i in range(n)] + [mid(i, j, i, j) for i, j in EASE.get(n, ())]
    if c in WORKS: return [x for i in range(n) for x in (own(i), (Body(ms.f(i)), [(1, col(i), B[i]), (.3, col(i + 1), B[(i + 1) % n])]))]
    if loops: return [x for i in range(n) for x in (own(i), mid(i, (i + 1) % n, i - 1, (i + 2) % n))]
    if getattr(ms, "again", None):
        m = 8 if n == 3 else 2 * n - 2 + 4 * (c == "die" and n == 5); near = lambda u: (int(u), u % 1)
        return [(Body(ms.again(k / m)), [(w, col(i), B[i]) for i, t in [near(k / m * (n - 1))] for i, w in ((i, 1 - .6 * t), (min(i + 1, n - 1), .4 + .6 * t))] + [IDLE]) for k in range(m + 1)]
    if c == "die" and n == 3:      # a siege engine goes from whole to wreck in one step
        return [x for i in range(n) for x in [own(i)] + [(body(max(i - 1, 0), i, i + 1, min(i + 2, n - 1), t), [(1 - t, col(i), B[i]), (t, col(i + 1), B[i + 1])]) for t in (.25, .5, .75) if i + 1 < n]]
    return [x for i in range(n) for x in ([own(i)] + ([mid(i, i + 1, max(i - 1, 0), min(i + 2, n - 1))] if i + 1 < n else []))]

def make(name, recipe, folder, out):
    """Writes the smooth sheet: the cells of each clip, direction by direction, 32 to a row."""
    maker, (cw, ch, foot), px, size = recipe; clips, _ = maker(name); W, H_, F = round(cw * px), round(ch * px), round(foot * px); S4 = (W, H_, F, px)
    im = np.asarray(Image.open(f"{folder}/{name}.png").convert("RGBA")).astype(np.float32) / 255; im = np.concatenate([im[..., :3] * im[..., 3:], im[..., 3:]], 2)
    info = [l for l in open(f"{folder}/{name}.txt").read().split("\n") if l and not l.startswith("clip")]; assert info[0] == f"cell {W} {H_} {F}", (name, info[0], W, H_, F)
    if added := os.path.exists(f"{RAW}/more/{name}.png"):      # movements painted later, art/blender/butcher.py
        clips += MORE[name](name)[0]; late = np.asarray(Image.open(f"{RAW}/more/{name}.png").convert("RGBA")).astype(np.float32) / 255; im = np.concatenate([im, np.concatenate([late[..., :3] * late[..., 3:], late[..., 3:]], 2)], 1)
    bodies, first, n = {}, {}, 0
    for c, ms in clips: bodies[c] = [Body(m) for m in ms]; first[c] = n; n += len(ms)
    assert im.shape[1] == W * n, (name, im.shape, W * n)
    cell, seen = lambda f, d: im[d * H_:d * H_ + H_, f * W:f * W + W], {}
    def src(f, b, d): return seen.get((f, id(b), d)) or seen.setdefault((f, id(b), d), View(b, d, S4, 1))
    todo = [(c, 8 if c in WORKS or c in ("die", "carcass") else 16, targets(c, ms, bodies[c], first[c], (.35, first["idle"], bodies["idle"][0]))) for c, ms in clips]
    for i, (c, dirs, T) in enumerate(todo):
        if c in FLAT.get(name, ()): todo[i] = (c, dirs, [(b, [(1, first["idle"], bodies["idle"][0]), *((.2 * w, f, sb) for w, f, sb in S_), (1e-3, *S_[0][1:])]) for b, S_ in T])
    if name in units.FOLK:
        for c, ms, like in units.more(name): todo = [x for x in todo if x[0] != c]; todo.append((c, 16 if c == "attack" else 8, [(Body(m), [(1, first[l] + i, bodies[l][i]) for l in like for i in range(0, len(bodies[l]), 2)]) for m in ms]))
        if added: todo = [x for x in todo if x[0] != "carve"] + [x for x in todo if x[0] == "carve"]      # new clips stand last, so that nothing before them moves
    cells, worst = [], (0, "")
    for c, dirs, T in todo:
        info.append(f"clip {c} {len(T)} {dirs}")
        for d16 in range(dirs):
            d = d16 * 8 / dirs; lo = int(d); even = [(1, lo)] if d == lo else [(1, lo), (.45, (lo + 1) % 8)]
            for i, (b, S_) in enumerate(T):
                new = len(S_) > 2; sides = even + [(.3, (lo - 1) % 8), (.3, (lo + 1 + (d != lo)) % 8), (.1, (lo - 2) % 8), (.1, (lo + 2) % 8)] * new
                if d == lo and (len(S_) == 1 or c in WORKS and (cell(S_[0][1], lo) == cell(S_[1][1], lo)).all()): cells.append(cell(S_[0][1], lo)); continue      # a painted picture stays as it is
                more = [(.05, first[c] + (i + 3) % len(bodies[c]), bodies[c][(i + 3) % len(bodies[c])])] if c in bodies and not new else []
                o, hole = carry(View(b, d, S4, S), [(w * v, src(f, sb, e), cell(f, e)) for w, f, sb in S_ for v, e in sides] + [(w, src(f, sb, lo), cell(f, lo)) for w, f, sb in more] + ([(.05, src(f, sb, (lo - 1) % 8), cell(f, (lo - 1) % 8)) for _, f, sb in S_[:1]] if not new else []))
                o = crisp(o, [(w * v, cell(f, e)) for w, f, _ in S_ for v, e in sides if v >= .45])
                worst = max(worst, (hole, f"{c} {i} direction {d}")); cells.append(o)
    rows = -(-len(cells) // 32); sheet = np.zeros((rows * H_, 32 * W, 4), np.uint8)
    for k, o in enumerate(cells): y, x = k // 32 * H_, k % 32 * W; sheet[y:y + H_, x:x + W] = (np.concatenate([o[..., :3] / np.maximum(o[..., 3:], 1e-4), o[..., 3:]], 2).clip(0, 1) * 255 + .5).astype(np.uint8)
    os.makedirs(out, exist_ok=True); Image.fromarray(sheet, "RGBA").save(f"{out}/{name}.png", compress_level=1); open(f"{out}/{name}.txt", "w").write("\n".join(info) + "\n")
    print(f"{name}: {n * 8} painted, {len(cells)} in all; most of a figure no picture shows: {worst[0]:.1%} ({worst[1]})", flush=True)

def sheets():
    import specials, wild, later
    try: from upgrades import UPGRADE
    except ImportError: UPGRADE = {}
    return {n: (r, f"{RAW}/{d}", d) for d, R in (("units", {**units.ALL, "trade_cart": specials.SPECIAL["trade_cart"]}), ("special", {**units.ALL, **specials.SPECIAL, **wild.RECIPES, **later.LATER}), ("upgrade", UPGRADE)) for n, r in R.items() if os.path.exists(f"{RAW}/{d}/{n}.png")}
if __name__ == "__main__":
    from concurrent.futures import ProcessPoolExecutor
    out, *names = sys.argv[1:]; L = sheets()
    with ProcessPoolExecutor(8) as e:
        for j in [e.submit(make, n, L[n][0], L[n][1], os.path.join(out, L[n][2])) for n in names or L]: j.result()
