"""Materials, light, camera and the sheet renderer: one orthographic picture holds every direction and frame of a unit."""
import bpy, math, os, numpy as np

ELEVATION = 30          # the game's 2:1 view
RAW = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "raw", "units")

# roughness, metallic, bump strength, bump grain per metre, colour variation, speckle
MATS = {
    "cloth": (0.92, 0, 0.35, 70, 0.30, 0.10), "wool": (0.97, 0, 0.8, 34, 0.35, 0.22), "skin": (0.55, 0, 0.05, 40, 0.12, 0.03), "leather": (0.62, 0, 0.35, 45, 0.40, 0.12),
    "hair": (0.70, 0, 0.7, 60, 0.45, 0.25), "steel": (0.34, 1, 0.12, 30, 0.35, 0.10), "mail": (0.45, 0.85, 1.0, 62, 0.25, 0.55), "gold": (0.38, 1, 0.2, 40, 0.25, 0.10),
    "wood": (0.75, 0, 0.4, 40, 0.45, 0.18), "straw": (0.85, 0, 0.7, 55, 0.35, 0.28), "coat": (0.60, 0, 0.12, 60, 0.30, 0.06), "horn": (0.5, 0, 0.1, 30, 0.2, 0.05), "scale": (0.40, 0.9, 1.0, 38, 0.25, 0.60),
}

def material(name, paint=None):
    rough, metal, bump, grain, vary, speck = MATS[name]
    m = bpy.data.materials.new(name)
    t = m.node_tree; N, L = t.nodes, t.links
    b = next(n for n in N if n.type == "BSDF_PRINCIPLED")
    b.inputs["Roughness"].default_value, b.inputs["Metallic"].default_value = rough, metal
    b.inputs["Specular IOR Level"].default_value = 0.3
    col, rest = N.new("ShaderNodeVertexColor"), N.new("ShaderNodeAttribute")
    col.layer_name, rest.attribute_name = "tint", "rest"
    def noise(scale, detail):
        n = N.new("ShaderNodeTexNoise"); n.inputs["Scale"].default_value, n.inputs["Detail"].default_value = scale, detail
        L.new(rest.outputs["Vector"], n.inputs["Vector"]); return n.outputs[0]
    def math_(op, a, b, c=None):
        n = N.new("ShaderNodeMath"); n.operation = op
        for i, x in enumerate((a, b, c)):
            if x is None: continue
            if isinstance(x, (int, float)): n.inputs[i].default_value = x
            else: L.new(x, n.inputs[i])
        return n.outputs[0]
    fine = noise(grain, 2)
    k = math_("ADD", math_("MULTIPLY_ADD", noise(7, 3), vary * 2, 1 - vary), math_("MULTIPLY_ADD", fine, speck * 2, -speck))
    v = N.new("ShaderNodeVectorMath"); v.operation = "SCALE"
    L.new(col.outputs[0], v.inputs[0]); L.new(k, v.inputs["Scale"]); base = v.outputs[0]
    if paint: base = painted(N, L, paint, base)
    L.new(base, b.inputs["Base Color"])
    p = N.new("ShaderNodeBump"); p.inputs["Strength"].default_value, p.inputs["Distance"].default_value = bump, 0.01
    L.new(fine, p.inputs["Height"]); L.new(p.outputs[0], b.inputs["Normal"])
    return m

def painted(N, L, img, base):
    """The painted turnaround laid over the figure: each view shows on what faces it and is not hidden from it."""
    cover = N.new("ShaderNodeAttribute"); cover.attribute_name = "cover"
    total = None
    for i in range(4):
        uv, w, t, k = N.new("ShaderNodeAttribute"), N.new("ShaderNodeAttribute"), N.new("ShaderNodeTexImage"), N.new("ShaderNodeVectorMath")
        uv.attribute_name, w.attribute_name, t.image, t.interpolation, k.operation = f"uv{i}", f"w{i}", img, "Cubic", "SCALE"
        L.new(uv.outputs["Vector"], t.inputs[0]); L.new(t.outputs[0], k.inputs[0]); L.new(w.outputs["Fac"], k.inputs["Scale"])
        if total is None: total = k.outputs[0]
        else:
            a = N.new("ShaderNodeVectorMath"); a.operation = "ADD"; L.new(total, a.inputs[0]); L.new(k.outputs[0], a.inputs[1]); total = a.outputs[0]
    m = N.new("ShaderNodeMix"); m.data_type = "RGBA"
    L.new(cover.outputs["Fac"], m.inputs[0]); L.new(base, m.inputs[6]); L.new(total, m.inputs[7])
    return m.outputs[2]

VIEWS = (0, 2, 4, 6)     # looking at the viewer, left, away, right
CARD = (1.9, 2.35, 0.2)  # width, height and foot of a person's turnaround picture, in metres

def card_axes(d, el=12):
    """Right, up and towards-the-viewer of turnaround view `d`, in the figure's own space."""
    a, e = math.radians(90 + 45 * d), math.radians(el)
    spin = np.array([[math.cos(a), -math.sin(a), 0], [math.sin(a), math.cos(a), 0], [0, 0, 1]])
    return [spin @ np.array(v) for v in ((1, 0, 0.), (0, math.sin(e), math.cos(e)), (0, -math.cos(e), math.sin(e)))]

SHEET = (1536, 1024)
def card_scale(card): return min(SHEET[0] / 4 / card[0], SHEET[1] / 2 / card[1])

def load_paint(path):
    """Cuts the painting off its grey ground and spreads its edge colours outwards, so that a small misfit never shows grey."""
    img = bpy.data.images.load(path, check_existing=False)
    w, h = img.size
    a = np.array(img.pixels[:], dtype=np.float32).reshape(h, w, 4)[:, :, :3]
    ground = np.median(a[:8].reshape(-1, 3), 0)
    solid = np.abs(a - ground).max(2) > 0.085
    # Team cloth: equal red and blue, a little lighter, so that the game's recolouring sees one clean hue.
    hue = np.minimum(a[..., 0], a[..., 2]) - a[..., 1]
    team = np.clip((hue - 0.10) / 0.14, 0, 1)[..., None]
    rb = np.maximum(a[..., 0], a[..., 2])
    a = a * (1 - team) + np.stack([rb, a[..., 1] * .9 + .02, rb], 2) * team
    # Without this erosion the painted outline would keep a grey rim.
    for ax in (0, 1): solid = solid & np.roll(solid, 1, ax) & np.roll(solid, -1, ax)
    c, k = a * solid[..., None], solid.astype(np.float32)
    for _ in range(24):
        s, n = c.copy(), k.copy()
        for ax, by in ((0, 1), (0, -1), (1, 1), (1, -1)): s += np.roll(c, by, ax); n += np.roll(k, by, ax)
        new = (k == 0) & (n > 0)
        c[new] = s[new] / n[new][:, None]; k[new] = 1
    c = np.clip(c * 1.16, 0, 1)
    out = bpy.data.images.new("paint", w, h)
    out.pixels.foreach_set(np.concatenate([c, np.ones((h, w, 1), np.float32)], 2).ravel())
    out.pack()
    return out

LAID = {}
def laid(ref, row, card, scale):
    """Texture positions and weights in the four views for a figure in the pose it was painted in."""
    from mathutils import Vector
    from mathutils.bvhtree import BVHTree
    if id(ref) in LAID: return LAID[id(ref)]
    v = np.concatenate(ref.v)
    tree = BVHTree.FromPolygons(v.tolist(), ref.f)
    fn = np.zeros_like(v)
    for f in ref.f:
        q = v[list(f)]
        fn[list(f)] += np.cross(q[1] - q[0], q[2] - q[0]) if len(f) < 5 else 0
    fn /= np.maximum(np.linalg.norm(fn, axis=1, keepdims=True), 1e-9)
    px, views = card_scale(card), []
    for i, d in enumerate(VIEWS):
        r, u, t = card_axes(d)
        uv = np.stack([(i * card[0] + v @ r / scale + card[0] / 2) * px / SHEET[0], 1 - ((row + 1) * card[1] - card[2] - v @ u / scale) * px / SHEET[1], np.zeros(len(v))], 1)
        see = np.clip(fn @ t, 0, 1) ** 3
        for j in np.nonzero(see)[0]:
            if tree.ray_cast(Vector(v[j] + fn[j] * .004 + t * .012), Vector(t))[0] is not None: see[j] = 0
        views.append((uv, see))
    total = sum(w for _, w in views)
    LAID[id(ref)] = [(uv, w / np.maximum(total, 1e-6)) for uv, w in views], np.clip(total * 12, 0, 1)
    return LAID[id(ref)]

def lay_paint(me, parts):
    n = len(me.vertices)
    cover, uvs, ws = np.zeros(n), np.zeros((4, n, 3)), np.zeros((4, n))
    for start, ref, *how in parts:
        views, c = laid(ref, *how)
        s = slice(start, start + ref.n)
        cover[s] = c
        for i, (uv, w) in enumerate(views): uvs[i][s], ws[i][s] = uv, w
    me.attributes.new("cover", "FLOAT", "POINT").data.foreach_set("value", cover)
    for i in range(4):
        me.attributes.new(f"uv{i}", "FLOAT_VECTOR", "POINT").data.foreach_set("vector", uvs[i].ravel())
        me.attributes.new(f"w{i}", "FLOAT", "POINT").data.foreach_set("value", ws[i])

def setup(samples):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    s = bpy.context.scene
    s.render.engine = "CYCLES"
    try:
        p = bpy.context.preferences.addons["cycles"].preferences
        p.compute_device_type = "METAL"; p.get_devices()
        for d in p.devices: d.use = True
        s.cycles.device = "GPU"
    except Exception as e: print("no GPU:", e)
    s.cycles.samples, s.cycles.use_adaptive_sampling, s.cycles.use_denoising = samples, True, False
    s.cycles.max_bounces, s.cycles.pixel_filter_type, s.cycles.filter_width = 4, "BLACKMAN_HARRIS", 1.15
    s.render.film_transparent = True
    s.view_settings.view_transform, s.view_settings.look = "Standard", "None"
    s.render.image_settings.file_format, s.render.image_settings.color_mode = "PNG", "RGBA"; s.render.image_settings.compression = 90
    w = bpy.data.worlds.new("sky"); s.world = w
    N, L = w.node_tree.nodes, w.node_tree.links
    bg = next(n for n in N if n.type == "BACKGROUND")
    geo, sep, ramp = N.new("ShaderNodeTexCoord"), N.new("ShaderNodeSeparateXYZ"), N.new("ShaderNodeValToRGB")
    mr = N.new("ShaderNodeMapRange"); mr.inputs[1].default_value = -1
    L.new(geo.outputs["Generated"], sep.inputs[0]); L.new(sep.outputs[2], mr.inputs[0]); L.new(mr.outputs[0], ramp.inputs[0]); L.new(ramp.outputs[0], bg.inputs[0])
    # Warm light thrown back by the earth, pale horizon, cool sky.
    e = ramp.color_ramp.elements
    e[0].position, e[0].color = 0.40, (0.17, 0.13, 0.08, 1)
    e[1].position, e[1].color = 1.0, (0.50, 0.62, 0.86, 1)
    m = e.new(0.52); m.color = (0.62, 0.62, 0.60, 1)
    bg.inputs[1].default_value = 0.72
    sun = bpy.data.lights.new("sun", "SUN"); sun.energy, sun.angle, sun.color = 4.3, math.radians(3), (1.0, 0.94, 0.84)
    o = bpy.data.objects.new("sun", sun); s.collection.objects.link(o)
    from mathutils import Vector
    o.rotation_euler = Vector((0.74, 0.36, -0.95)).to_track_quat("-Z", "Y").to_euler()
    return s

def to_object(mesh, name, mats, paint={}):
    """`paint` gives, by tag, the picture that covers that part of the mesh, and how."""
    me = bpy.data.meshes.new(name)
    v = np.concatenate(mesh.v)
    me.from_pydata(v.tolist(), [], mesh.f)
    used = sorted(set(mesh.m), key=str); idx = {k: i for i, k in enumerate(used)}
    for k in used:
        if k not in mats: mats[k] = material(k[0], paint[k[1]][0] if k[1] in paint else None)
        me.materials.append(mats[k])
    me.polygons.foreach_set("material_index", [idx[k] for k in mesh.m])
    me.polygons.foreach_set("use_smooth", [True] * len(mesh.f))
    c = me.color_attributes.new("tint", "FLOAT_COLOR", "POINT")
    c.data.foreach_set("color", np.concatenate([np.concatenate(mesh.c), np.ones((len(v), 1))], 1).ravel())
    r = me.attributes.new("rest", "FLOAT_VECTOR", "POINT")
    r.data.foreach_set("vector", np.concatenate(mesh.r).ravel())
    me.set_sharp_from_angle(angle=math.radians(50))
    if paint: lay_paint(me, [(start, *paint[tag][1:]) for tag, start in mesh.parts if tag in paint])
    return me

def sheet(name, meshes, cell=(3.0, 2.8), foot=0.75, px=48, samples=64, out=None, dirs=range(8), paint=dict):
    """Renders `meshes` (one per frame) seen from the 8 directions: rows are directions, columns frames.
    `cell` in metres of picture, `foot` how far above the bottom of a cell the ground point lies."""
    s = setup(samples)
    paint = paint()
    W, H = round(cell[0] * px), round(cell[1] * px)
    F = round(foot * px)
    dirs = list(dirs)
    cols, rows = len(meshes), len(dirs)
    el = math.radians(ELEVATION)
    right, up, view = np.array([1, 0, 0.]), np.array([0, math.sin(el), math.cos(el)]), np.array([0, math.cos(el), -math.sin(el)])
    mats = {}
    for i, m in enumerate(meshes):
        me = to_object(m, f"{name}{i}", mats, paint)
        for j, d in enumerate(dirs):
            o = bpy.data.objects.new(f"{name}{i}_{j}", me); s.collection.objects.link(o)
            # Spread in depth as well, which an orthographic camera does not see, so nobody shades a neighbour.
            p = right * (i * W + W / 2) / px + up * ((rows - 1 - j) * H + F) / px + view * ((i * 7 + j * 3) % 23) * 40
            o.location = p; o.rotation_euler = (0, 0, math.radians(-90 - 45 * d))
    cam = bpy.data.cameras.new("cam"); cam.type = "ORTHO"
    tw, th = cols * W, rows * H
    cam.ortho_scale, cam.clip_end = max(tw, th) / px, 5000
    c = bpy.data.objects.new("cam", cam); s.collection.objects.link(c); s.camera = c
    c.location = right * tw / 2 / px + up * th / 2 / px - view * 200
    c.rotation_euler = (math.radians(90 - ELEVATION), 0, 0)
    s.render.resolution_x, s.render.resolution_y = tw, th
    os.makedirs(RAW, exist_ok=True)
    s.render.filepath = os.path.abspath(out or os.path.join(RAW, name + ".png"))
    bpy.ops.render.render(write_still=True)
    print("SHEET", name, cols, rows, W, H, F)

def cards(rows, out, card):
    """The turnarounds to be painted over: a figure per row in four views, evenly lit."""
    s = setup(24)
    bpy.data.objects["sun"].data.energy = 0.6
    s.world.node_tree.nodes["Background"].inputs[1].default_value = 1.1
    px = card_scale(card)
    mats, cam_r, (cam_u, cam_t) = {}, np.array([1, 0, 0.]), card_axes_world()
    tw, th = SHEET[0] / px, SHEET[1] / px
    for i, (m, scale) in enumerate(rows):
        me = to_object(m, f"card{i}", mats)
        for j, d in enumerate(VIEWS):
            o = bpy.data.objects.new(f"card{i}_{j}", me); s.collection.objects.link(o)
            o.location = cam_r * (j + .5) * card[0] + cam_u * (th - (i + 1) * card[1] + card[2]) - cam_t * ((i * 5 + j) % 13) * 40
            o.rotation_euler = (0, 0, math.radians(-90 - 45 * d)); o.scale = (1 / scale,) * 3
    cam = bpy.data.cameras.new("cam"); cam.type, cam.clip_end = "ORTHO", 5000
    s.render.resolution_x, s.render.resolution_y = SHEET
    cam.ortho_scale = tw
    c = bpy.data.objects.new("cam", cam); s.collection.objects.link(c); s.camera = c
    c.location = cam_r * tw / 2 + cam_u * th / 2 + cam_t * 200
    c.rotation_euler = (math.radians(90 - 12), 0, 0)
    s.render.filepath = os.path.abspath(out)
    bpy.ops.render.render(write_still=True)
    # Over plain grey, as the painter needs it.
    img = bpy.data.images.load(s.render.filepath); a = np.array(img.pixels[:]).reshape(-1, 4)
    a[:, :3] = a[:, :3] * a[:, 3:] + 0.55 * (1 - a[:, 3:]); a[:, 3] = 1
    img.pixels.foreach_set(a.astype(np.float32).ravel()); img.save()

def card_axes_world(el=12):
    e = math.radians(el)
    return np.array([0, math.sin(e), math.cos(e)]), np.array([0, -math.cos(e), math.sin(e)])
