"""Paints fire, smoke, noise and foam into assets/effects.png: 1024 x 1024 in cells of 128.
Rows 0-5: three flames of 16 looping frames. Row 6: eight puffs of smoke. Row 7: tiling noise, tiling foam, a stone, a broken plank, broken masonry.
Run from the repository root:  Blender -b -P art/blender/effects.py   (Blender is only needed for its numpy and image writer)"""
import bpy, os
import numpy as np

CELL, LOOP = 128, 16


def resize(a, w, h):
    y = np.clip((np.arange(h) + .5) * a.shape[0] / h - .5, 0, a.shape[0] - 1.001)
    x = np.clip((np.arange(w) + .5) * a.shape[1] / w - .5, 0, a.shape[1] - 1.001)
    yi, xi = y.astype(int), x.astype(int)
    fy, fx = (y - yi)[:, None], (x - xi)[None]
    return (a[yi][:, xi] * (1 - fx) + a[yi][:, xi + 1] * fx) * (1 - fy) + (a[yi + 1][:, xi] * (1 - fx) + a[yi + 1][:, xi + 1] * fx) * fy


def ramp(v, stops):
    k = np.array([s[0] for s in stops])
    return np.stack([np.interp(v, k, [s[1][c] for s in stops]) for c in range(len(stops[0][1]))], -1)


def edge(h, w, side=0.10):
    x = np.minimum(np.arange(w), np.arange(w)[::-1]) / w / side
    y = np.minimum(np.arange(h)[::-1] / h / 0.06, np.arange(h) / h / 0.12)
    return np.clip(x, 0, 1)[None] * np.clip(y, 0, 1)[:, None]


sheet = np.zeros((1024, 1024, 4), np.float32)


def put(cell, img):
    y, x = cell // 8 * CELL, cell % 8 * CELL
    sheet[y:y + CELL, x:x + CELL] = img


def fbm(n, octaves, base, rng):
    """Tiling noise from 0 to 1."""
    out, amp = np.zeros((n, n)), 1.0
    for o in range(octaves):
        c = base << o
        g = rng.random((c, c))
        t = np.arange(n) * c / n
        i, f = t.astype(int), t % 1
        f = f * f * (3 - 2 * f)
        j = (i + 1) % c
        a = g[np.ix_(i, i)] * (1 - f)[None] + g[np.ix_(i, j)] * f[None]
        b = g[np.ix_(j, i)] * (1 - f)[None] + g[np.ix_(j, j)] * f[None]
        out += amp * (a * (1 - f)[:, None] + b * f[:, None])
        amp *= 0.55
    return (out - out.min()) / (out.max() - out.min())


FIRE = [(0, (0.20, 0.02, 0.0, 0)), (0.10, (0.50, 0.07, 0.01, 0.25)), (0.24, (0.86, 0.22, 0.03, 0.80)), (0.45, (1.0, 0.46, 0.08, 0.95)), (0.72, (1.0, 0.74, 0.26, 1)), (1.0, (1.0, 0.93, 0.62, 1))]


def flame(seed, seats, tall, spread):
    """Burning gas as rising, thinning streaks torn by noise that climbs with them. Every streak lives exactly one loop."""
    rng, n = np.random.default_rng(seed), CELL
    yy, xx = np.mgrid[0:n, 0:n]
    X, Y = (xx + .5) / n * 2 - 1, 1 - (yy + .5) / n
    parts = []
    for _ in range(150):
        seat = seats[rng.integers(len(seats))]
        parts.append((seat[0] + rng.normal(0, spread), seat[1] * tall * rng.uniform(0.45, 1.05), rng.random(), rng.uniform(0.6, 1.2), rng.uniform(0, 6.28)))
    tear, fine = fbm(n, 4, 8, rng), fbm(n, 3, 16, rng)
    for i in range(LOOP):
        t = i / LOOP
        # The picture is bent sideways, more the higher it is, by waves that run upwards.
        bend = Y * (0.16 * np.sin(6.28 * (1.3 * Y - t) + seed) + 0.08 * np.sin(6.28 * (2.7 * Y - 2 * t) + 2 * X + seed * 2))
        f = np.zeros((n, n))
        for x0, h, ph, w, turn in parts:
            a = (t + ph) % 1
            y = 0.05 + h * a ** 1.15
            x = x0 * (1 - 0.55 * a) + 0.05 * a * np.sin(turn + 6.28 * a)
            r = 0.085 * w * (1 - a) ** 0.7 + 0.012
            f += (1 - a) ** 0.8 * min(a * 8, 1) * np.exp(-((X + bend - x) / r) ** 2 - ((Y - y) / (r * 1.5 + 0.03)) ** 2)
        up = (yy + int(round(t * n))) % n
        side = (xx + (bend * n * 0.5).astype(int)) % n
        # Streaks: the noise is stretched upwards, and eats deeper towards the tips.
        tall_up = ((yy * 0.45).astype(int) + int(round(t * n))) % n
        torn = 0.55 * tear[tall_up, side] + 0.45 * fine[tall_up, side]
        f = f / (np.percentile(f, 98) + 0.4) * (0.25 + 1.5 * torn) - (0.10 + 0.75 * Y) * torn
        v = np.clip(f, 0, 1) ** 0.95 * 0.92
        rgba = ramp(v, FIRE)
        rgba[..., 3] *= edge(n, n, 0.06)
        # Tongues grow out of whatever burns instead of standing on a line.
        rgba[..., 3] *= np.clip((Y - 0.02 - 0.05 * tear[0, side]) / 0.08, 0, 1)
        rgba[..., :3] *= rgba[..., 3:]
        yield rgba


for v, look in enumerate([([(0.0, 1.0)], 1.05, 0.07), ([(-0.22, 0.75), (0.08, 1.05), (0.30, 0.6)], 1.08, 0.08), ([(-0.55, 0.5), (-0.25, 0.9), (0.05, 0.7), (0.32, 1.05), (0.6, 0.55)], 1.02, 0.09)]):
    for i, img in enumerate(flame(11 + v, *look)):
        put(v * LOOP + i, img)


def cloud(n, base, octaves, rng):
    """Noise in three dimensions, from 0 to 1."""
    out, amp = np.zeros((n, n, n)), 1.0
    for o in range(octaves):
        g, t = rng.random([(base << o) + 2] * 3), np.linspace(0, base << o, n)
        i, f = t.astype(int), t % 1
        f = f * f * (3 - 2 * f)
        for axis in range(3):
            shape = [1, 1, 1]
            shape[axis] = n
            w = f.reshape(shape)
            g = np.take(g, i, axis) * (1 - w) + np.take(g, i + 1, axis) * w
        out += amp * g
        amp *= 0.6
    return (out - out.min()) / (out.max() - out.min())


rng = np.random.default_rng(5)
for i in range(8):
    # A ball eaten by noise, lit from the upper left through its own thickness.
    n = 64
    z, y, x = np.meshgrid(*[np.linspace(-1, 1, n)] * 3, indexing='ij')
    body = np.zeros((n, n, n))
    for _ in range(9):
        p = rng.normal(0, 0.24, 3)
        q = np.sqrt((x - p[2]) ** 2 + (y - p[1]) ** 2 + (z - p[0]) ** 2) / rng.uniform(0.35, 0.60)
        body = np.maximum(body, np.clip(1 - q, 0, 1))
    rho = np.clip(body * 2.0 - 0.75 * cloud(n, 4, 3, rng) - 0.95 * cloud(n, 9, 3, rng), 0, 1) * 0.34
    acc = np.zeros_like(rho)
    for k in range(1, 18):
        s = np.roll(rho, (k, k, k // 2), (1, 2, 0))
        acc += s
    shade = np.exp(-acc * 1.1)
    a, c = np.zeros((n, n)), np.zeros((n, n))
    for k in range(n):
        t = 1 - np.exp(-rho[k] * 2.4)
        c += (1 - a) * t * (0.30 + 0.70 * shade[k])
        a += (1 - a) * t
    a, c = resize(a, CELL, CELL) * edge(CELL, CELL, 0.06), resize(c, CELL, CELL) * edge(CELL, CELL, 0.06)
    put(48 + i, np.stack([c, c, c, a], -1))

n1, n2, n3 = fbm(CELL, 5, 4, rng), fbm(CELL, 4, 8, rng), fbm(CELL, 3, 16, rng)
put(56, np.stack([n1, n2, n3, np.ones_like(n1)], -1))
# Foam: the walls between bubbles, large and small.
def cells(count):
    pts = rng.random((count, 2)) * CELL
    yy, xx = np.mgrid[0:CELL, 0:CELL]
    dist = []
    for p in pts:
        dy, dx = np.abs(yy - p[0]), np.abs(xx - p[1])
        dist.append(np.hypot(np.minimum(dy, CELL - dy), np.minimum(dx, CELL - dx)))
    dist = np.sort(np.stack(dist), 0)
    return (dist[1] - dist[0]) / (CELL / np.sqrt(count))
big, small = cells(26), cells(110)
lace = np.clip(1 - big * 3.0, 0, 1) * 0.8 + np.clip(1 - small * 2.6, 0, 1) * 0.45
warp = (fbm(CELL, 3, 4, rng) * 14).astype(int)
yy, xx = np.mgrid[0:CELL, 0:CELL]
lace = np.clip(lace[(yy + warp) % CELL, (xx + warp.T) % CELL] * (0.55 + 0.9 * n1), 0, 1)
put(57, np.stack([lace, n2, n1, np.ones_like(lace)], -1))

# A stone: a ball cut by random planes, lit from the upper left.
rng = np.random.default_rng(9)
y, x = np.mgrid[0:CELL, 0:CELL] / (CELL / 2) - 1
normals = rng.normal(0, 1, (26, 3))
normals /= np.linalg.norm(normals, axis=1)[:, None]
normals = normals[normals[:, 2] > 0.05]
depth = np.stack([(d - n[0] * x - n[1] * y) / n[2] for n, d in zip(normals, rng.uniform(0.66, 0.80, len(normals)))])
near, z = depth.argmin(0), depth.min(0)
light = np.clip(normals[near] @ np.array([-0.55, -0.60, 0.58]), 0, 1)
corner = np.sort(rng.uniform(0, 2 * np.pi, 9))
inside = np.clip((np.min([r - np.cos(t) * x - np.sin(t) * y for t, r in zip(corner, rng.uniform(0.58, 0.72, 9))], 0)) * 50, 0, 1) * np.clip((0.80 - np.hypot(x, y)) * 40, 0, 1)
grain = resize(fbm(64, 4, 8, rng), CELL, CELL)
tone = (0.34 + 0.56 * light) * (0.78 + 0.40 * grain) * inside
put(58, np.stack([tone * 1.02, tone, tone * 0.95, inside], -1))

# A plank torn off at both ends, its edge in shade; and two courses of masonry with mortar on them.
def solid(tone, inside, tint):
    tone = tone * inside
    return np.stack([tone * t for t in tint] + [inside], -1)
row = fbm(CELL, 4, 4, rng)
torn = 0.78 - 0.28 * row[:, 5][:, None]
along = resize(fbm(CELL, 4, 16, rng)[:, :12], CELL, CELL)
inside = np.clip((0.15 - np.abs(y + 0.02 * np.sin(x * 3))) * 60, 0, 1) * np.clip((torn - np.abs(x + 0.05)) * 30, 0, 1)
put(59, solid((0.42 + 0.40 * along) * np.where(y > 0.07, 0.48, 1.0), inside, (1.0, 0.78, 0.55)))
lump = 0.50 + 0.20 * fbm(CELL, 3, 4, rng)
course = np.floor((y + 0.5) / 0.34)
joint = np.minimum(np.abs((y + 0.5) % 0.34), np.abs((x + 0.27 * course) % 0.54))
inside = np.clip((lump - np.maximum(np.abs(x) * 0.86, np.abs(y) * 1.1)) * 40, 0, 1)
stones = np.where(joint < 0.035, 0.40, 0.56 + 0.16 * np.sin(course * 5 + np.floor((x + 0.27 * course) / 0.54) * 3))
put(60, solid((stones + 0.22 * grain) * (1.10 - 0.55 * np.clip(x + y * 0.8, 0, 1)), inside, (1.0, 0.96, 0.88)))

img = bpy.data.images.new("effects", 1024, 1024, alpha=True)
img.alpha_mode = 'STRAIGHT'
# Colours are stored already multiplied by alpha; the game reads them that way.
img.pixels.foreach_set(np.clip(sheet[::-1], 0, 1).astype(np.float32).ravel())
img.filepath_raw = os.path.abspath("assets/effects.png")
img.file_format = 'PNG'
img.save()
print("wrote", img.filepath_raw)
