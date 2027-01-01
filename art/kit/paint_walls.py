"""Paints over the plain walls of art/blender/walls.py and cuts them into the pieces the game joins (art/raw/walls).
  uv run --with pillow --with numpy python -I art/kit/paint_walls.py STEP [STYLE...]      STYLE: west east asia wood north africa india america
  blocks  render the plain blocks      paint  have Codex paint over them, four pictures per style (finished ones are kept)
  cut     lay the paintings on the blocks, match brightness, cut, write art/raw/walls      all  the three in turn
Runs of wall are painted in one go. Every tile cut from them begins and ends with the same strip of masonry, so that any
piece joins any other without a seam."""
import sys, os, subprocess
from concurrent.futures import ThreadPoolExecutor
import numpy as np
from PIL import Image, ImageFilter
H = os.path.dirname(os.path.abspath(__file__)); W = f'{H}/work/walls'; OUT = f'{H}/../raw/walls'; SKY = (169, 212, 255); PW, PH = 1536, 1024
BL = os.environ.get('BLENDER', 'blender')
S, AX, AY = 3, 165, 290                                   # pictures of the blocks: pixels per atlas pixel, ground point
STYLES = sys.argv[2:] or ['west', 'east', 'asia', 'wood', 'north', 'africa', 'india', 'america']
LOOK = [l for l in open(f'{H}/look.txt').read().split('\n') if l.strip()][0]
SHEETS = dict(runs=[['run_x', 'run_y', 'run_v'], ['run_h']], posts=[['post_s', 'post_s_hurt', 'post_d', 'post_d_hurt'], ['pier_s', 'pier_s_hurt', 'pier_d', 'pier_d_hurt']],
              hurt=[['run_x_hurt', 'run_y_hurt'], ['run_h_hurt', 'run_v_hurt']], arches=[['arch_x', 'arch_y'], ['arch_h', 'arch_v', 'door']])
IS = dict(runs='four long straight stretches of the same wall, one running down to the right, one running down to the left, one running straight toward the viewer, one level',
          posts='upper row: corner towers of that wall, second and fourth ruined, corners of the top fallen in, broken stone edges and loose rubble instead of clean blocks; lower row: taller towers of the same masonry, second and fourth ruined in the same way. All towers are solid: no door, no gate, no arch, no portcullis and no opening except the narrow arrow slits that are drawn',
          hurt='four stretches of the wall whose middle part is battered by siege engines: broken top, cracks, fresh pale breaks, rubble at the foot; both outer ends stay whole',
          arches='four bridges that span the gateway between two gate towers, walled walk above an arch, open and see-through below; and a closed gate seen exactly from the front')
WALL = dict(west='Northern European castle wall around 1200: irregular rubble of grey and warm grey-tan limestone in rough courses with recessed lime mortar, about 10 courses from foot to top, battlements of the same rubble with lighter flat capstones, a little moss and dark damp near the foot. The walk on top and the tower floors are worn flagstones. The gate is a portcullis of dark old oak and iron.',
            east='Byzantine city wall: weathered ashlar blocks of dusty honey-grey limestone, about 10 courses from foot to top, with one thin band of two flat red-brown brick courses exactly where the red band is drawn, battlements of the same stone with thin flat capstones, faint stains. Low domes are weathered grey-green lead. The walk on top is worn flagstones. The gate is a portcullis of dark old oak and iron.',
            asia='Old Chinese fortress wall of large flat grey bricks with thin pale mortar, about 14 even courses from foot to top, battlements of the same brick with lighter capstones, slight stains and lichen near the foot. The walk on top is worn brick paving. The gate is a portcullis of dark old timber and iron.',
            north='Fortress wall of a northern forest land: big rounded grey field boulders packed with small stones and mortar, about 6 courses from foot to top, a rail and battlements of dark weathered squared oak logs where the brown blocks are drawn, a little moss near the foot. The walk on top is grey planks. The gate is a grid of dark old oak beams.',
            africa='West African city wall of smooth hand-plastered mud brick, dull dusty grey-brown earth, sun-bleached, low saturation, never orange, fine cracks and faint rain streaks, rounded edges, battlements of soft rounded clay cones, two rows of short dark palm-wood beam ends standing out exactly where they are drawn. The walk on top is packed clay. The gate is a grid of dark old timber.',
            india='Indian hill-fort wall of large smooth close-jointed blocks of muted rose-brown sandstone with grey weathering, never yellow, about 9 even courses from foot to top, one carved stone ledge with a fine moulding exactly where the darker band is drawn, battlements like stepped pointed leaves. The walk on top is worn flagstones. The gate is a grid of dark old teak and iron.',
            america='Andean fortress wall of huge many-cornered blocks of cool grey stone fitted without mortar, joints deep and tight, about 5 uneven courses from foot to top, one flat band of white lime plaster exactly where the pale band is drawn, stepped battlements of the same grey stone. The walk on top is grey flagstones. The gate is a grid of dark old timber tied with rope, no iron.',
            wood='Timber palisade of an early settlement: debarked grey-brown weathered logs with split grain, knots and bark remnants, pale freshly cut points, tied with rope to rough rails, dark damp at the foot. Every log stays exactly where it is drawn. Small roofs are grey-brown wooden shingles. The gate is made of the same stakes.')

TONE = dict(west=((148, 131, 110), (98, 90, 77), (150, 134, 113)), east=((160, 136, 109), (98, 86, 73), (160, 138, 112)))     # sunlit, shaded, flat: the approved picture's
ROOF = dict(west=('', ''), east=('', ''), wood=('', ''), africa=('', ''), india=('', ' The small domes are ribbed sandstone with a brass tip.'), **{k: (' There are no roofs on this wall: bare stone up to the battlements.', f' The roofs of the whole towers are {v}.') for k, v in dict(north='steep and covered with small overlapping silver-grey wooden shingles', america='steep thick shaggy straw thatch').items()}, asia=(' There are no roofs, no tiles, no eaves and no timber on this wall: bare brick up to the battlements.', ' The roofs of the whole towers are dark grey half-round clay tiles with simple ridges and dark timber eaves.'))
def name(st, n): return f'{W}/{st}_{n}'
def load(p): return np.asarray(Image.open(p).convert('RGBA')).astype(float)
def layout(st, sheet):
    """Where every picture of blocks lies on a sheet: name, box in the picture, corner on the sheet, scale."""
    box = {n: Image.open(name(st, n) + '.png').getchannel('A').point(lambda v: 255 * (v > 40)).getbbox() for r in SHEETS[sheet] for n in r}
    size = lambda n: (box[n][2] - box[n][0], box[n][3] - box[n][1]); gap = 44; rows = SHEETS[sheet]
    z = min([(PW - gap * (len(r) + 1)) / sum(size(n)[0] for n in r) for r in rows] + [(PH - gap * (len(rows) + 1)) / sum(max(size(n)[1] for n in r) for r in rows), 1.0])
    out = []; free = (PH - z * sum(max(size(n)[1] for n in r) for r in rows)) / (len(rows) + 1); y = free
    for r in rows:
        high = max(size(n)[1] for n in r) * z; g = (PW - z * sum(size(n)[0] for n in r)) / (len(r) + 1); x = g
        for n in r: out.append((n, box[n], (round(x), round(y + (high - size(n)[1] * z) / 2)), z)); x += size(n)[0] * z + g
        y += high + free
    return out
def blocks():
    os.makedirs(W, exist_ok=True)
    for st in STYLES:
        r = subprocess.run([BL, '-b', '-t', '4', '--python-exit-code', '3', '-P', f'{H}/../blender/walls.py', '--', W, st], capture_output=True, text=True)
        if r.returncode: sys.exit(r.stdout[-1500:] + r.stderr[-1500:])
def paint():
    def one(st, sheet, ref):
        D = f'{W}/{st}/{sheet}'; done = f'{D}/ok.png'; os.makedirs(D, exist_ok=True)
        if os.path.exists(done): return
        g = Image.new('RGBA', (PW, PH), SKY + (255,))
        for n, b, at, z in layout(st, sheet): p = Image.open(name(st, n) + '.png').convert('RGBA').crop(b); g.alpha_composite(p.resize((round(p.width * z), round(p.height * z)), Image.LANCZOS), at)
        g.convert('RGB').save(f'{D}/guide.png'); args = ['-i', f'{D}/guide.png']
        if ref: b = Image.new('RGB', (PW, PH), SKY); r = Image.open(ref).convert('RGBA'); b.paste(r, (0, 0), r); b.save(f'{D}/reference.png'); args += ['-i', f'{D}/reference.png']
        ask = f"""Use the built-in image_gen tool exactly once, with the attached picture{'s as its input images' if ref else ' as its input image'}, then copy the generated file to ./paint.png. Do not write code, do not post-process, do nothing else. Image prompt: {LOOK} THE FIRST ATTACHED PICTURE IS THE EXACT GEOMETRY. Paint finished, detailed surfaces over these plain blocks and keep every block in place: same position, same size, same outline, same angles, the same number of battlements in the same places. True isometric parallel projection: NO perspective, nothing converges, every horizontal edge stays exactly as drawn, every vertical is exactly vertical. Do not turn, tilt, re-frame, bend or enlarge anything; outlines must not grow outward by more than small chips. Light is as in the guide: faces looking to the lower left are sunlit, faces looking to the lower right are in cool shade, tops are lit. Masonry and timber are uniform along a wall: no single stone, stain or plant that stands out, because the wall will be repeated. The plain light blue backdrop becomes fully transparent, also under arches; everything else is solid. Magenta blocks are clean cloth banners, flat pure magenta (#FF00FF); no magenta anywhere else. {'THE SECOND PICTURE shows finished stretches of the very same wall: use exactly its masonry or timber, stone size, colours and brightness, but take no shapes from it. ' if ref else ''}Subject: {IS[sheet]}. Material: {WALL[st]}{ROOF[st][sheet == 'posts']} Add nothing that is not drawn. No ground, no shadow on the ground, no text. Landscape 1536x1024."""
        best = (0,)
        for t in range(3):
            p = f'{D}/paint.png'
            if os.path.exists(p): os.remove(p)
            try: r = subprocess.run(['codex', 'exec', '--ephemeral', '--skip-git-repo-check', '-s', 'workspace-write', '-C', D, *args, '-'], input=ask, text=True, capture_output=True, timeout=900); open(f'{D}/log', 'w').write(r.stdout[-3000:] + r.stderr[-3000:])
            except subprocess.TimeoutExpired: continue
            if not os.path.exists(p): continue
            a = Image.open(p).convert('RGBA').resize((PW, PH), Image.LANCZOS); v = min(fit(st, a, l)[1] for l in layout(st, sheet)); print(f'{st} {sheet} try {t + 1}: worst match {v:.3f}', flush=True)
            if v > best[0]: best = (v, a)
            if v > .93: break
        if best[0] < .8: print(f'{st} {sheet} FAILED', flush=True); return
        best[1].save(done)
    def style(st):
        one(st, 'runs', None)
        with ThreadPoolExecutor(3) as e: list(e.map(lambda s: one(st, s, f'{W}/{st}/runs/ok.png'), ('posts', 'hurt', 'arches')))
    with ThreadPoolExecutor(4) as e: list(e.map(style, STYLES))

def alpha(a): return np.clip((a[..., 3] / 255 - .25) / .65, 0, 1)       # the painter leaves a faint veil
def fit(st, sheet, spot):
    """The part of a painting that shows one picture of blocks, laid exactly on it, and how well it matches."""
    n, b, (x, y), z = spot; g = Image.open(name(st, n) + '.png').getchannel('A').crop(b); w, h = g.size; m = 24; q = 3
    small = np.asarray(g.resize((w // q, h // q), Image.BOX)) > 127; big = np.pad(small, m // q); best = (-1,)
    for k in np.arange(.96, 1.045, .01):
        cw, ch = w / 2 / k + m, h / 2 / k + m; cx, cy = x + w * z / 2, y + h * z / 2     # box around the middle, in pixels of the blocks
        p = sheet.crop([round(v) for v in (cx - cw * z, cy - ch * z, cx + cw * z, cy + ch * z)]); p = alpha(np.asarray(p.resize((round(2 * cw * k / q), round(2 * ch * k / q)), Image.BOX)).astype(float)) > .5
        t = np.zeros_like(big); ph, pw = min(p.shape[0], t.shape[0]), min(p.shape[1], t.shape[1]); oy, ox = (p.shape[0] - t.shape[0]) // 2, (p.shape[1] - t.shape[1]) // 2
        yy, xx = np.arange(t.shape[0]) + oy, np.arange(t.shape[1]) + ox; oky, okx = (yy >= 0) & (yy < p.shape[0]), (xx >= 0) & (xx < p.shape[1]); t[np.ix_(oky, okx)] = p[np.ix_(yy[oky], xx[okx])]
        for dy in range(-7, 8):
            for dx in range(-7, 8):
                s = np.roll(t, (dy, dx), (0, 1)); v = (s & big).sum() / (s | big).sum()
                if v > best[0]: best = (v, k, dx * q, dy * q)
    v, k, dx, dy = best
    # Refine to a pixel, then sample the whole picture of blocks through that placement.
    G = np.asarray(Image.open(name(st, n) + '.png').getchannel('A')) > 127; best = (-1,); own = np.zeros(G.shape); own[max(0, b[1] - 18):b[3] + 18, max(0, b[0] - 18):b[2] + 18] = 1    # not its neighbours on the sheet
    def at(k, dx, dy): cx, cy = (b[0] + b[2]) / 2 + dx, (b[1] + b[3]) / 2 + dy; f = z / k; return sheet.transform(G.shape[::-1], Image.AFFINE, (f, 0, x + w * z / 2 - cx * f, 0, f, y + h * z / 2 - cy * f), Image.BICUBIC)
    for ex in range(-3, 4):
        for ey in range(-3, 4):
            p = at(k, dx + ex, dy + ey); s = alpha(np.asarray(p).astype(float)[::2, ::2]) * own[::2, ::2] > .5; g2 = G[::2, ::2]; v = (s & g2).sum() / (s | g2).sum()
            if v > best[0]: best = (v, p)
    return np.asarray(best[1]).astype(float) * own[..., None], best[0]
def spread(v, known, n):
    """Lets the values next to an edge flow outward by n pixels."""
    v = v.copy(); known = known.copy()
    for _ in range(n):
        for a, d in ((0, 1), (0, -1), (1, 1), (1, -1)): s, k = np.roll(v, d, a), np.roll(known, d, a); new = k & ~known; v[new] = s[new]; known |= new
    return v, known
def cut():
    os.makedirs(OUT, exist_ok=True)
    for st in STYLES: style(st)
def style(st):
    T, pos = {}, {}
    for sheet in SHEETS:
        a = Image.open(f'{W}/{st}/{sheet}/ok.png').convert('RGBA')
        for spot in layout(st, sheet):
            n = spot[0]; T[n], v = fit(st, a, spot); print(st, n, f'match {v:.3f}', flush=True)

            pos[n] = pos16(name(st, n) + '.pos.png')
    # One brightness and colour for sunlit, shaded and flat stone in every picture.
    kinds = lambda n: [(pos[n][..., 2] > .4) & (pos[n][..., 3] > .5) & m for m in ((pos[n][..., 2] < .6) & (pos[n][..., 1] < .3), (pos[n][..., 2] < .6) & (pos[n][..., 1] > .45), pos[n][..., 2] > .6)]
    solid = lambda n: T[n][..., 3] > 240
    goal = [T[n][..., :3][kinds(n)[i] & solid(n)] for i, n in enumerate(('run_x', 'run_y', 'run_x'))]
    for i, c in enumerate(TONE.get(st, ())): goal[i] = goal[i] * np.array(c) / goal[i].mean(0)
    for n in T:
        gain = np.ones(T[n].shape[:2] + (3,))
        for i, k in enumerate(kinds(n)):
            if min((k & solid(n)).sum(), len(goal[i])) > 400: gain[k] = np.clip(goal[i].mean(0) / T[n][..., :3][k & solid(n)].mean(0), .7, 1.4)
        gain, _ = spread(gain, pos[n][..., 3] > .5, 12); T[n][..., :3] = (T[n][..., :3] * gain).clip(0, 255)
    def save(out, c, a, size=(320, 320), at=(160, 264)):
        """c: colour, a: 0 to 1, both on the canvas of the blocks; the ground point comes to `at`."""
        q = np.dstack([c, a * 255]).clip(0, 255).astype('uint8'); q = Image.fromarray(q, 'RGBA').resize((q.shape[1] // S, q.shape[0] // S), Image.BOX); f = Image.new('RGBA', size); f.paste(q, (at[0] - AX, at[1] - AY))
        f = np.array(f); f[f[..., 3] < 3] = 0; Image.fromarray(f).save(f'{OUT}/{st}_{out}.png')
    def near(n, r=5): g = pos[n][..., 3] > .5; return spread(g.astype(float), g, r)[1]
    def cloth(n):
        """Team cloth is clean magenta where the blocks have it, and nowhere else."""
        G = load(name(st, n) + '.png'); p = np.clip((np.minimum(G[..., 0], G[..., 2]) - G[..., 1]) / 60 - .5, 0, 1) * (G[..., 3] > 100); c = T[n][..., :3]; own = np.clip((np.minimum(c[..., 0], c[..., 2]) - c[..., 1] - 12) / 40, 0, 1)
        zone = spread(p, p > .5, 6)[1]; m = (own * zone)[..., None]; v = c.max(-1, keepdims=True); c = c * (1 - m) + v * np.array((1, .06, 1)) * m; s = (own * ~zone)[..., None]; T[n][..., :3] = c * (1 - s) + c.mean(-1, keepdims=True) * np.array((1.1, 1, .88)) * s
    for n in T: cloth(n)
    for n in T:
        if n == 'door': continue
        if n[:3] != 'run': save(n, T[n][..., :3], alpha(T[n]) * near(n))
    d = T['door']; save('door', d[..., :3], alpha(d) * near('door', 3), (200, 140), (100, 140))

    step = dict(x=(64, 32), y=(-64, 32), h=(64, 0), v=(0, 32))
    for w in 'xyhv':
        n, L = f'run_{w}', 1 if w in 'xy' else .5 ** .5
        def place(n): p = pos[n]; g = p[..., 3] > .5; return spread((p[..., 0] - .5) * 6, g, 5)
        sx, sy = step[w]; move = lambda a, t: np.roll(a, (round(sy * S * t), round(sx * S * t)), (0, 1))
        R = np.dstack([T[n][..., :3], alpha(T[n]) * 255]); u, k = place(n)
        def tile(R, u, k, mid, last):
            """One tile, its middle brought to the ground point: what lies on it, and the end face it shows while nothing follows."""
            lay = lambda t: (move(R, -t), move(u, -t) - t * L, move(k, -t)); c, v, on = lay(mid); e, ev, eon = lay(last); O = .035
            face = eon & (ev > L / 2 - .12) & (ev < L / 2 + .02); body = on & (v > -L / 2 - O) & (v <= L / 2 + O)
            out = np.where(body[..., None], c, np.where((face & ~body)[..., None], e, 0)); return out, np.where(body, v, 9)
        a, va = tile(R, u, k, -.5, 1.5); b, vb = tile(R, u, k, .5, 1.5)
        # The strip around the joint of these two becomes the beginning and the end of every tile.
        J0, J1 = move(R, 0 + .5), move(R, 0 - .5)                       # joint at the start edge, joint at the end edge
        ju0, ju1 = move(u, .5) - .5 * L, move(u, -.5) + .5 * L; jk0, jk1 = move(k, .5), move(k, -.5)
        def join(c, v, F0=J0, F1=J1):
            t = np.clip((np.abs(v) - (L / 2 - .17)) / .10, 0, 1); f = np.where((v < 0)[..., None], F0, F1); ok = np.where(v < 0, jk0, jk1) & (c[..., 3] > 0) | (np.abs(v) > L / 2 - .07)
            t = np.where(ok & (np.abs(v) < L / 2 + .034), t, 0)[..., None]; q = c.copy(); al, bl = c[..., 3:] * (1 - t), f[..., 3:] * t; q[..., :3] = (c[..., :3] * al + f[..., :3] * bl) / np.maximum(al + bl, 1); q[..., 3:] = al + bl; return q
        A, B = join(a, va), join(b, vb)
        put = lambda out, q: save(out, q[..., :3], q[..., 3] / 255)
        put(f'wall_{w}', A); put(f'wallb_{w}', B)
        if w in 'xy':
            # Half pieces reach from the face of a post to the edge of the tile.
            out, back = dict(x=('arm_e', 'arm_w'), y=('arm_s', 'arm_n'))[w]; q = A.copy(); q[va < .30] = 0; put(out, q); q = A.copy(); q[va > -.30] = 0; put(back, q)
        m = f'run_{w}_hurt'; Rh = np.dstack([T[m][..., :3], alpha(T[m]) * 255]); uh, kh = place(m); c, v = tile(Rh, uh, kh, 0, 1); put(f'wall_{w}_hurt', join(c, v))
    icons(st)
def pos16(p):
    """Pillow cuts 16-bit colour down to 8 bits, so the file is read here."""
    import zlib, struct
    d = open(p, 'rb').read(); w, h, bits, kind = struct.unpack('>IIBB', d[16:26]); assert (bits, kind) == (16, 6), p; i, z = 8, b''
    while i < len(d):
        l = struct.unpack('>I', d[i:i + 4])[0]
        if d[i + 4:i + 8] == b'IDAT': z += d[i + 8:i + 8 + l]
        i += l + 12
    r = np.frombuffer(zlib.decompress(z), 'uint8').reshape(h, w * 8 + 1); out = np.zeros((h, w * 8), 'uint8'); prev = np.zeros(w * 8, 'uint8')
    for y in range(h):
        f, x = r[y, 0], r[y, 1:]
        if f == 1: x = np.cumsum(x.reshape(-1, 8), 0, dtype='uint8').reshape(-1)
        elif f == 2: x = x + prev
        elif f:                                             # average and Paeth depend on the pixel before, one after the other
            o = [0] * (w * 8 + 8); X, P = x.tolist(), [0] * 8 + prev.tolist()
            for j in range(w * 8):
                a, b, c = o[j], P[j + 8], P[j]
                if f == 3: e = (a + b) >> 1
                else: q = a + b - c; pa, pb, pc = abs(q - a), abs(q - b), abs(q - c); e = a if pa <= pb and pa <= pc else b if pb <= pc else c
                o[j + 8] = (X[j] + e) & 255
            x = np.array(o[8:], 'uint8')
        out[y] = prev = x
    return out.reshape(h, w, 4, 2).astype(float) @ np.array((256, 1)) / 65535
def icons(st):
    """Whole pictures for the command panel, put together from the pieces."""
    get = lambda n: Image.open(f'{OUT}/{st}_{n}.png').convert('RGBA')
    for out, parts in dict(wall=[('post_s', -1), ('arm_e', -1), ('wall_x', 0), ('arm_w', 1), ('post_s', 1)], gate=[('pier_s', -1.5), ('door', 0), ('arch_x', 0), ('pier_s', 1.5)]).items():
        c = Image.new('RGBA', (640, 640))
        for n, at in parts:
            p = get(n); x, y = 320 + round(64 * at), 420 + round(32 * at)
            if n == 'door': p = p.transform((320, 320), Image.AFFINE, (100 / 74.5, 0, 100 - 160 * 100 / 74.5, -.5 * 140 / 110, 140 / 110, 140 - 264 * 140 / 110 + 80 * 140 / 110), Image.BICUBIC)
            c.alpha_composite(p, (x - 160, y - 264))
        b = c.getbbox(); m = max(b[2] - b[0], b[3] - b[1]) + 6; f = Image.new('RGBA', (m, m)); f.paste(c.crop(b), ((m - b[2] + b[0]) // 2, (m - b[3] + b[1]) // 2)); f.resize((128, 128), Image.LANCZOS).save(f'{OUT}/' + {'wall': 'palisade', 'gate': 'palisade_gate'}[out] + '.png' if st == 'wood' else f'{OUT}/{st}_{out}.png')
for f in (blocks, paint, cut) if sys.argv[1] == 'all' else (globals()[sys.argv[1]],): f()
