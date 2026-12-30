"""Plain blocks for walls, posts, palisades and gates, seen by the game's camera. art/kit/paint_walls.py runs this, has them
painted and cuts the painting into the pieces the game joins:  Blender -b -P art/blender/walls.py -- OUTDIR [NAME_PART]
Writes NAME.png (lit blocks) and NAME.pos.png (16 bits: red = place along the wall, green = which way the face looks,
blue = what it is made of and whether it lies flat). Game tiles map to Blender as x = x, y = -y, one unit per tile."""
import bpy, math, os, random, sys
from mathutils import Matrix, Vector

OUT, ONLY = (sys.argv[sys.argv.index("--") + 1:] + [""])[:2]
SCALE, SIZE, AT = 3, (330, 400), (165, 290)  # picture: pixels per atlas pixel, atlas pixels, and where the ground point lies
PX = 128 / math.sqrt(2)            # atlas pixels per unit across the view
HALF = 0.19                         # half the thickness of a wall
POST = 0.34                         # half the width of a pier
CHORD = math.sqrt(0.5)              # length of the piece that crosses a tile's corner
SPAN = {"x": 3 - 2 * POST, "y": 3 - 2 * POST, "h": 4 * CHORD - 2 * POST, "v": 4 * CHORD - 2 * POST}
TURN = {"x": 0, "y": -90, "h": 45, "v": -45}   # degrees that lay a piece modelled along x in its direction

# Plain colours only tell the painter what is what. The first group is the body of a wall, whose brightness is matched later.
BODY = dict(west=(.40, .38, .34), east=(.60, .48, .32), asia=(.20, .20, .21), log=(.27, .18, .11),
            north=(.33, .32, .30), africa=(.46, .30, .18), india=(.45, .30, .23), america=(.31, .30, .27))
COL = dict(BODY, band=(.40, .19, .11), walk=(.27, .25, .22), beam=(.16, .10, .06), cut=(.55, .42, .25), rope=(.50, .38, .2),
           shingle=(.24, .18, .13), tile=(.12, .125, .135), dome=(.20, .29, .27), dark=(.02, .018, .016), iron=(.08, .08, .09), cloth=(.9, 0, .9),
           straw=(.46, .37, .19), plaster=(.74, .68, .56), carved=(.36, .24, .18), brass=(.5, .34, .1))
CAPS = dict(asia="tile", north="shingle", america="straw")   # what whole towers wear as a roof
MAT, PASS = {}, {}
def mat(c):
    if c not in MAT:
        m = bpy.data.materials.new(c); m.use_nodes = True
        b = m.node_tree.nodes["Principled BSDF"]; b.inputs["Base Color"].default_value = (*COL[c], 1); b.inputs["Roughness"].default_value = 1
        MAT[c] = m
        m = bpy.data.materials.new(c + ".pos"); m.use_nodes = True
        t = m.node_tree; n, l = t.nodes, t.links
        g, e, out = n.new("ShaderNodeNewGeometry"), n.new("ShaderNodeEmission"), n.new("ShaderNodeCombineXYZ")
        def dot(what, v, k, add):
            d, a = n.new("ShaderNodeVectorMath"), n.new("ShaderNodeMath")
            d.operation, a.operation = "DOT_PRODUCT", "MULTIPLY_ADD"
            d.inputs[1].default_value, a.inputs[1].default_value, a.inputs[2].default_value = v, k, add
            l.new(g.outputs[what], d.inputs[0]); l.new(d.outputs["Value"], a.inputs[0])
            return a, d
        u, along = dot("Position", (1, 0, 0), 1 / 6, 0.5)
        l.new(u.outputs[0], out.inputs[0])
        l.new(dot("True Normal", (CHORD, CHORD, 0), 0.5, 0.5)[0].outputs[0], out.inputs[1])
        flat, _ = dot("True Normal", (0, 0, 1), 1, 0)
        f = n.new("ShaderNodeMath"); f.operation = "GREATER_THAN"; f.inputs[1].default_value = 0.5
        a = n.new("ShaderNodeMath"); a.operation = "MULTIPLY_ADD"; a.inputs[1].default_value, a.inputs[2].default_value = 0.25, 0.5 if c in BODY else 0
        l.new(flat.outputs[0], f.inputs[0]); l.new(f.outputs[0], a.inputs[0]); l.new(a.outputs[0], out.inputs[2])
        l.new(out.outputs[0], e.inputs["Color"]); l.new(e.outputs[0], n["Material Output"].inputs["Surface"])
        PASS[c] = (m, along)
    return MAT[c]


class Piece:
    """Collects simple solids, all placed in tiles."""
    def __init__(self, seed): self.r, self.obs = random.Random(seed), []
    def add(self, c, bevel=0.0):
        o = bpy.context.object
        o.data.materials.append(mat(c)); o["mat"] = c
        bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
        if bevel: b = o.modifiers.new("b", "BEVEL"); b.width, b.segments = bevel, 2
        self.obs.append(o)
        return o
    def box(self, x0, x1, y0, y1, z0, z1, c, bevel=0.0):
        bpy.ops.mesh.primitive_cube_add(size=1, location=((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2))
        bpy.context.object.scale = (x1 - x0, y1 - y0, z1 - z0)
        return self.add(c, bevel)
    def cone(self, x, y, z0, z1, r0, r1, c, sides=4, turn=45):
        bpy.ops.mesh.primitive_cone_add(vertices=sides, radius1=r0, radius2=r1, depth=z1 - z0, location=(x, y, (z0 + z1) / 2), rotation=(0, 0, math.radians(turn)))
        return self.add(c)
    def ball(self, x, y, z, r, h, c):
        bpy.ops.mesh.primitive_uv_sphere_add(radius=r, location=(x, y, z), segments=24, ring_count=12)
        bpy.context.object.scale = (1, 1, h / r)
        for p in self.add(c).data.polygons: p.use_smooth = True
    def log(self, a, b, r, c="log", point=0):
        a, b = Vector(a), Vector(b)
        d = b - a
        for r0, r1, high, at, col in ((r, r * 0.94, d.length, (a + b) / 2, c), (r * 0.94, 0.012, point, b + d.normalized() * point / 2, "cut")):
            if not high: continue
            bpy.ops.mesh.primitive_cone_add(vertices=12, radius1=r0, radius2=r1, depth=high, location=at)
            bpy.context.object.rotation_euler = d.to_track_quat("Z", "Y").to_euler()
            for p in self.add(col).data.polygons: p.use_smooth = len(p.vertices) == 4
    def rubble(self, n, x0, x1, y, c):
        for _ in range(n):
            s = self.r.uniform(0.03, 0.08)
            bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=1, radius=s, location=(self.r.uniform(x0, x1), y + self.r.uniform(-0.12, 0.06), s * 0.4), rotation=[self.r.uniform(0, 3) for _ in range(3)])
            self.add(c)


def teeth(p, st, x0, x1, y0, y1, z, n, along, skip=()):
    """A row of n merlons on a strip."""
    step = ((x1 - x0) if along else (y1 - y0)) / n
    for i in range(n):
        if i in skip: continue
        a = (x0 if along else y0) + step * (i + 0.2)
        b = a + step * 0.6
        q = (a, b, y0, y1) if along else (x0, x1, a, b)
        x, y, h = (q[0] + q[1]) / 2, (q[2] + q[3]) / 2, step * 0.3
        if st == "africa": p.cone(x, y, z - 0.01, z + 0.12, 0.085, 0.055, st, 8, 22.5); p.cone(x, y, z + 0.12, z + 0.2, 0.055, 0.012, st, 8, 22.5)
        elif st == "india":
            p.box(*q, z, z + 0.09, st)
            for u, v in (0.66, 0.09), (0.33, 0.13): p.box(*((x - h * u, x + h * u, y0, y1) if along else (x0, x1, y - h * u, y + h * u)), z + v, z + v + 0.04, st)
        elif st == "america": p.box(*q, z, z + 0.07, st); p.box(*((x - h * 0.5, x + h * 0.5, y0, y1) if along else (x0, x1, y - h * 0.5, y + h * 0.5)), z + 0.07, z + 0.14, st)
        elif st == "north": p.box(*q, z, z + 0.15, "beam", 0.008)
        else: p.box(*q, z, z + 0.13, st, 0.008)


EDGE = 0.09                         # thickness of a parapet
def curtain(p, st, x0, x1, n, hurt=False, top=0.95, z0=0.0):
    """A stretch of wall along x with a walk between two parapets."""
    if z0 == 0: p.box(x0, x1, -HALF - 0.03, HALF + 0.03, -0.03, 0.12, st)
    k = 7 if hurt else 1
    low = [top - (p.r.choice([0.1, 0.2, 0.3, 0.42]) if 0 < i < k - 1 else 0) for i in range(k)]
    for i, h in enumerate(low):
        a, b = x0 + (x1 - x0) * i / k, x0 + (x1 - x0) * (i + 1) / k
        p.box(a, b, -HALF, HALF, z0 or 0.12, h, st)
        if h < top: continue
        p.box(a, b, -HALF + EDGE, HALF - EDGE, top, top + 0.004, "walk")
        for y in (-HALF, HALF - EDGE): p.box(a, b, y, y + EDGE, top, top + 0.07, st)
    for y in (-HALF, HALF - EDGE):
        if not hurt: teeth(p, st, x0, x1, y, y + EDGE, top + 0.07, n, True)
    if hurt: p.rubble(12, x0 + 0.08, x1 - 0.08, -HALF - 0.1, st)
    elif z0 == 0: trim(p, st, x0, x1)


def band(p, x0, x1, z, c="band"): p.box(x0 - 0.004, x1 + 0.004, -HALF - 0.008, HALF + 0.008, z, z + 0.06, c)


def trim(p, st, x0, x1, size=1):
    """What runs along a whole wall or arch: a carved ledge, a plastered edge, a log rail or rows of beam ends."""
    if st == "india": band(p, x0, x1, 0.82, "carved")
    if st == "america": band(p, x0, x1, 0.89, "plaster")
    if st == "north": p.box(x0 - 0.004, x1 + 0.004, -HALF - 0.02, HALF + 0.02, 0.88, 0.945, "beam")
    if st == "africa":
        n = round((x1 - x0) / size * 3)
        for i in range(n):
            x = x0 + (i + 0.5) * (x1 - x0) / n
            for z in (0.4, 0.68): p.box(x - 0.022, x + 0.022, -HALF - 0.09, HALF + 0.09, z, z + 0.045, "beam")


def slit(p, z, half):
    for q in ((-0.022, 0.022, -half - 0.004, -half + 0.05), (half - 0.05, half + 0.004, -0.022, 0.022)): p.box(*q, z, z + 0.2, "dark")


def tower(p, st, top, half, hurt=0.0, open_=True):
    """Square post with a spreading foot and a crown that stands out a little."""
    p.cone(0, 0, -0.03, 0.2, (half + 0.05) * math.sqrt(2), half * math.sqrt(2), st)
    out = half + 0.04
    p.box(-half, half, -half, half, 0.1, top - 0.5 if hurt else top, st)
    if hurt:
        # The crown is gone and the corners are broken down; the middle of each side still holds the banner.
        for i in range(4):
            for j in range(4):
                x, y, corner = (i - 2) * half / 2, (j - 2) * half / 2, i in (0, 3) and j in (0, 3)
                p.box(x, x + half / 2, y, y + half / 2, top - 0.5, top - (p.r.uniform(0.1, 0.42) if corner else p.r.uniform(0.0, 0.12)), st)
    else: p.box(-out, out, -out, out, top - 0.1, top + 0.06, st)
    if st == "east":
        for z in (0.36,) if hurt else (0.36, 0.7): p.box(-half - 0.008, half + 0.008, -half - 0.008, half + 0.008, top * z, top * z + 0.06, "band")
    if st == "india": p.box(-half - 0.015, half + 0.015, -half - 0.015, half + 0.015, top * 0.52, top * 0.52 + 0.05, "carved")
    if st == "america" and not hurt: p.box(-out - 0.01, out + 0.01, -out - 0.01, out + 0.01, top - 0.02, top + 0.03, "plaster")
    if st == "africa":
        for z in (top * 0.3, top * 0.5):
            for u in (-half * 0.7, half * 0.7): p.box(u - 0.022, u + 0.022, -half - 0.1, half + 0.1, z, z + 0.045, "beam"); p.box(-half - 0.1, half + 0.1, u - 0.022, u + 0.022, z, z + 0.045, "beam")
    slit(p, top * 0.62 - 0.24, half)
    if hurt: p.rubble(16, -half, half, -half - 0.1, st)
    if hurt or not open_: return out
    for a in (-out, out - EDGE):
        teeth(p, st, -out, out, a, a + EDGE, top + 0.06, 3, True)
        teeth(p, st, a, a + EDGE, -out, out, top + 0.06, 3, False, skip=(0, 2))
    p.box(-out + EDGE, out - EDGE, -out + EDGE, out - EDGE, top + 0.06, top + 0.064, "walk")
    return out


def roof(p, z, half, high, c, posts):
    """A hipped roof on timber posts."""
    a = half - 0.12
    for x in (-a, a):
        for y in (-a, a): p.box(x - 0.03, x + 0.03, y - 0.03, y + 0.03, z, z + posts, "beam")
    p.box(-a + 0.05, a - 0.05, -a + 0.05, a - 0.05, z, z + posts, "dark")
    z += posts
    p.box(-half + 0.02, half - 0.02, -half + 0.02, half - 0.02, z - 0.025, z + 0.01, "beam")
    # Swept eaves: a shallow skirt, then the steep part.
    p.cone(0, 0, z, z + high * 0.24, half * 1.52, half * 1.02, c)
    p.cone(0, 0, z + high * 0.24, z + high, half * 1.02, 0.02, c)
    return z + high


def banner(p, half, top, turned):
    # Turned, only one side faces the viewer.
    for q in ((-0.12, 0.12, -half - 0.03, -half - 0.012), (half + 0.012, half + 0.03, -0.12, 0.12))[:1 if turned else 2]: p.box(*q, top - 0.62, top - 0.14, "cloth")


def bough(p, x0, x1, hurt=False, h=0.92, n=10):
    """One tile of palisade: sharpened logs lashed to two rails. The outer logs are the same in every tile."""
    r = (x1 - x0) / n * 0.62
    for i in range(n):
        x, edge = x0 + (i + 0.5) * (x1 - x0) / n, i in (0, n - 1)
        if hurt and not edge and p.r.random() < 0.4:
            p.log((x, 0, -0.02), (x, 0, h * p.r.uniform(0.2, 0.5)), r)
            continue
        lean = 0 if edge else p.r.uniform(-0.02, 0.02) * (4 if hurt else 1)
        p.log((x, 0, -0.02), (x + lean, lean * 0.6, h + (0 if edge else p.r.uniform(-0.05, 0.05))), r, point=0.13)
    if not hurt:
        for z in (0.3, 0.7):
            for y in (-r - 0.045, r - 0.004): p.box(x0, x1, y, y + 0.049, z - 0.028, z + 0.028, "beam")


def bundle(p, top, half, hurt=False):
    """Corner post of a palisade: thick trunks around a core, bound with rope."""
    for i in range(4):
        for j in range(4):
            if 0 < i < 3 and 0 < j < 3: continue
            x, y = (i / 3 * 2 - 1) * (half - 0.07), (j / 3 * 2 - 1) * (half - 0.07)
            h = top + p.r.uniform(-0.07, 0.07)
            if hurt and p.r.random() < 0.4: h *= p.r.uniform(0.4, 0.75)
            p.log((x, y, -0.02), (x, y, h), 0.088, point=0.15)
    for z in (top * 0.35, top * 0.78): p.box(-half - 0.03, half + 0.03, -half - 0.03, half + 0.03, z - 0.03, z + 0.03, "rope", 0.012)


def build(style, part, hurt):
    p, timber = Piece(f"{style}{part}{hurt}"), style == "wood"
    kind, _, way = part.partition("_")
    turn = 45 if way == "d" else TURN.get(way, 0)
    if kind == "run":
        # Tiles in a row; with damage only the middle one of three is hurt.
        size, n = (1, 3) if way in "xy" else (CHORD, 2)
        for i in range(3 if hurt else 4):
            x = (i - (1.5 if hurt else 2)) * size
            broken = bool(hurt) and i == 1
            if timber: bough(p, x, x + size, broken, n=10 if way in "xy" else 7)
            else: curtain(p, style, x, x + size, n, broken)
        if style == "east":
            for a, b in ((-1.5, -0.5), (0.5, 1.5)) if hurt else ((-2, 2),): band(p, a * size, b * size, 0.475)
    elif kind == "post":
        if timber: bundle(p, 1.22, 0.24, hurt)
        else:
            tiled = style in CAPS and not hurt
            out = tower(p, style, 1.42, 0.30, hurt, not tiled)
            if tiled: roof(p, 1.48, out + 0.06, 0.34 if style == "asia" else 0.5, CAPS[style], 0.14)
    elif kind == "pier":
        if timber:
            bundle(p, 1.5, 0.27, hurt)
            if not hurt:
                p.box(-0.33, 0.33, -0.33, 0.33, 1.42, 1.47, "beam")
                z = roof(p, 1.47, 0.36, 0.42, "shingle", 0.34)
                p.box(-0.012, 0.012, -0.012, 0.012, z - 0.05, z + 0.32, "beam")
                p.box(0.01, 0.27, -0.008, 0.008, z + 0.14, z + 0.31, "cloth")
        else:
            tiled = style in CAPS and not hurt
            out = tower(p, style, 1.95, POST, hurt, not tiled)
            banner(p, POST, 1.92, turn)
            if tiled: roof(p, 2.01, out + 0.10, 0.46 if style == "asia" else 0.62, CAPS[style], 0.2)
            if style == "east" and not hurt:
                p.cone(0, 0, 2.01, 2.2, 0.25, 0.25, "east", sides=8, turn=22.5)
                p.ball(0, 0, 2.2, 0.25, 0.2, "dome")
            if style == "india" and not hurt:
                for x in (-0.16, 0.16):
                    for y in (-0.16, 0.16): p.box(x - 0.03, x + 0.03, y - 0.03, y + 0.03, 2.01, 2.24, "carved")
                p.box(-0.25, 0.25, -0.25, 0.25, 2.24, 2.28, "carved"); p.ball(0, 0, 2.27, 0.2, 0.19, style); p.cone(0, 0, 2.44, 2.58, 0.035, 0.006, "brass", 8)
    elif kind == "arch":
        L = SPAN[way] / 2 + 0.03
        if timber:
            for y in (-0.1, 0.1): p.log((-L, y, 1.36), (L, y, 1.36), 0.075)
            p.box(-L, L, -0.2, 0.2, 1.42, 1.46, "beam")
            for y in (-0.19, 0.19):
                for i in range(int(L * 2 / 0.115)): p.log((-L + 0.06 + i * 0.115, y, 1.4), (-L + 0.06 + i * 0.115, y, 1.6 + p.r.uniform(-0.02, 0.02)), 0.05, point=0.08)
        else:
            curtain(p, style, -L, L, round(L * 6), top=1.70, z0=1.38)
            if style == "east": band(p, -L, L, 1.5)
            # Haunches turn the opening into an arch.
            for s in (-1, 1):
                for i in range(60):
                    a, b = s * (L - 0.7 * i / 60), s * (L - 0.7 * (i + 1) / 60)
                    p.box(min(a, b), max(a, b), -HALF, HALF, 1.38 - 0.5 * (1 - (i // 10 + 0.5) / 6 if style in ("india", "america") else 1 - math.sqrt(1 - (1 - (i + 0.5) / 60) ** 2)), 1.38, style)
    else:
        # The door square on: a portcullis, or a gate of stakes. The game slants it to fit and slides it up.
        L, H = 1.0, 1.4
        if timber:
            for i in range(17): p.log((-L + 0.06 + i * 0.1175, 0, 0.03 + p.r.uniform(0, 0.03)), (-L + 0.06 + i * 0.1175, 0, H), 0.054)
            for z in (0.28, 0.72, 1.15): p.box(-L, L, -0.09, -0.04, z - 0.045, z + 0.045, "beam", 0.006)
        else:
            for i in range(10):
                x = -L + 0.055 + i * 0.21
                p.box(x - 0.032, x + 0.032, -0.03, 0.03, 0.09, H, "beam"); p.cone(x, 0, 0.0, 0.1, 0.004, 0.042, "iron")
            for i in range(6): p.box(-L, L, -0.045, 0.0, 0.17 + i * 0.22 - 0.028, 0.17 + i * 0.22 + 0.028, "beam")
    return p, turn


def shoot(name, p, turn):
    cam = s.camera
    big = max(SIZE)
    if name.endswith("door"):
        cam.data.ortho_scale = big / 100
        cam.matrix_world = Matrix.Translation((0, -10, (AT[1] - SIZE[1] / 2) / 100)) @ Matrix.Rotation(math.radians(90), 4, "X")
    else:
        cam.data.ortho_scale = big / PX
        up = (AT[1] - SIZE[1] / 2) / (PX * math.cos(math.radians(30)))
        cam.matrix_world = Matrix.Translation((10, -10, up + math.sqrt(200) * math.tan(math.radians(30)))) @ Matrix.Rotation(math.radians(45), 4, "Z") @ Matrix.Rotation(math.radians(60), 4, "X")
    def shot(end, samples, width, view, depth):
        s.cycles.samples, s.cycles.use_denoising, s.render.filter_size, s.view_settings.view_transform, s.render.image_settings.color_depth = samples, samples > 1, width, view, depth
        s.render.filepath = os.path.join(OUT, name + end)
        bpy.ops.render.render(write_still=True)
    shot(".png", 24, 1.2, "Standard", "8")
    along = Matrix.Rotation(math.radians(turn), 4, "Z") @ Vector((1, 0, 0))
    for o in p.obs:
        m, d = PASS[o["mat"]]
        d.inputs[1].default_value = along
        o.data.materials[0] = m
    shot(".pos.png", 1, 0.01, "Raw", "16")


bpy.ops.wm.read_factory_settings(use_empty=True)
s = bpy.context.scene
s.render.engine = "CYCLES"
s.cycles.max_bounces = 3
s.render.film_transparent = True
s.render.resolution_x, s.render.resolution_y = (v * SCALE for v in SIZE)
s.camera = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
s.camera.data.type = "ORTHO"
s.collection.objects.link(s.camera)
# The game's one sun: (0.80, -0.25, -1) in screen right, away from the viewer, up.
sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
sun.data.energy, sun.data.angle = 3.2, 0.03
sun.rotation_euler = Vector((-0.7425, -0.3889, 1)).to_track_quat("Z", "Y").to_euler()
s.collection.objects.link(sun)
s.world = bpy.data.worlds.new("sky")
s.world.use_nodes = True
s.world.node_tree.nodes["Background"].inputs[0].default_value = (0.8, 0.88, 1.0, 1)
s.world.node_tree.nodes["Background"].inputs[1].default_value = 0.8

for style in ("west", "east", "asia", "wood", "north", "africa", "india", "america"):
    for part in ("run_x", "run_y", "run_h", "run_v", "post_s", "post_d", "pier_s", "pier_d", "arch_x", "arch_y", "arch_h", "arch_v", "door"):
        for hurt in (0.0, 0.5) if part[:3] in ("run", "pos", "pie") else (0.0,):
            name = f"{style}_{part}" + ("_hurt" if hurt else "")
            if not name.startswith(ONLY): continue
            p, turn = build(style, part, hurt)
            for o in p.obs: o.matrix_world = Matrix.Rotation(math.radians(turn), 4, "Z") @ o.matrix_world
            shoot(name, p, turn)
            for o in p.obs: bpy.data.objects.remove(o, do_unlink=True)
