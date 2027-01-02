//! Sprites, fonts and the sprite batch. Everything drawn from the atlas shares one material, so a frame
//! with thousands of sprites costs only a handful of draw calls.
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation, FilterMode as Filter, MipmapFilterMode, PipelineParams, TextureWrap, UniformDesc, UniformType};
use macroquad::{models::Vertex, prelude::*};
use crate::{fire, lang::{raw, tr}, motion::{Clip, CLIPS}, pages::Page, pile::arrange, town::{self, Plot, UP}, water};
use sim::{data::{civ_has, civ_tech, line, ELITE, TECHS, TechSet}, Kind, BASE, CIVS};
use std::{collections::HashMap, path::PathBuf, rc::Rc, sync::{atomic::{AtomicUsize, Ordering}, mpsc, OnceLock}};

pub use crate::hues::TEAM;
/// An owner's colour; what belongs to nobody has the colour of the land.
pub fn tint(owner: u8) -> Color { if owner == sim::world::NOBODY { Color::new(0.72, 0.62, 0.44, 1.0) } else { TEAM[owner as usize % 8] } }

/// `page` is the texture it lies on, see `PAGES`.
#[derive(Clone, Copy, Default)]
pub struct Frame { pub x: f32, pub y: f32, pub w: f32, pub h: f32, pub ax: f32, pub ay: f32, pub page: usize }

/// Index into `Art::frames`; looking names up once keeps strings out of the frame loop.
pub type Spr = usize;

/// The shader's names for the textures: the common atlas, the buildings, the units everybody has and those of one people each.
/// The second and the last are put together for each match, see `Art::equip`.
const PAGES: [&str; 8] = ["Texture", "town", "special", "units0", "units1", "units2", "units3", "units4"];
const TOWN: usize = 1;
const SPECIAL: usize = 2;
const UNITS: usize = 3;
/// These pages are put together for each match: units of one people each, improved units, and the animals of the map.
const MUSTER: [usize; 4] = [SPECIAL, UNITS + 2, UNITS + 3, UNITS + 4];
/// Rows a page can have on any graphics card of the last fifteen years.
const DEEPEST: usize = 16384;
/// Pixels across every page. Shaders count on it.
const ACROSS: u32 = 4096;

/// Pictures that only some matches need: the buildings of a style, or a unit of one people. `own` is where they are in
/// their file, which is `size` large if units are in it, `first` the first of them in `Art::frames`.
/// `scale` is that of the unit on a sheet, as in `UnitArt`.
struct Piece { file: String, page: usize, size: (usize, usize), scale: f32, first: Spr, own: Vec<Frame>, plots: Vec<(Spr, Frame, f32)> }
impl Piece { fn name(&self) -> &str { self.file.split_once('/').unwrap().1 } }

/// The sheets on each page of `MUSTER`, by their place in `pieces`, and whether they lie there at half their size.
type Laid = [Vec<(usize, bool)>; 4];

/// The movements of a unit: clip by clip, and of each clip all frames of one direction after the other.
#[derive(Clone, Default, Debug)]
pub struct UnitArt {
    first: Spr,
    count: usize,
    /// First picture, number of frames and of directions, by `Clip`; an absent clip has none.
    clips: [(usize, usize, usize); CLIPS.len()],
    /// Tiles covered in one cycle of the walk.
    pub stride: f32,
    /// From atlas pixels to the 128 pixels a tile has in the common atlas.
    pub scale: f32,
}
impl UnitArt {
    pub fn len(&self, c: Clip) -> usize { self.clips[c as usize].1.max(1) }
    /// `dir` counts sixteenths of a turn.
    pub fn at(&self, dir: i32, c: Clip, i: usize) -> Spr {
        let (start, _, dirs) = self.clips[c as usize];
        self.first + start + (dir & 15) as usize * dirs / 16 * self.len(c) + i.min(self.len(c) - 1)
    }
}

/// Reads the index `spritegen pack` writes; frames are added to `frames`.
fn read_units(text: &str, page: usize, frames: &mut Vec<Frame>) -> HashMap<String, UnitArt> {
    let (mut units, mut now) = (HashMap::new(), (String::new(), UnitArt::default()));
    for l in text.lines() {
        let p: Vec<&str> = l.split_whitespace().collect();
        match p[..] {
            ["unit", name] => {
                let done = std::mem::replace(&mut now, (name.into(), UnitArt { first: frames.len(), ..Default::default() }));
                units.insert(done.0, done.1);
            }
            ["clip", name, n, dirs] => if let (Some((_, c)), Ok(n), Ok(dirs)) = (CLIPS.iter().find(|c| c.0 == name), n.parse(), dirs.parse()) { now.1.clips[*c as usize] = (now.1.count, n, dirs); now.1.count += n * dirs },
            ["stride", v] => now.1.stride = v.parse().unwrap_or(1.0),
            ["scale", v] => now.1.scale = v.parse().unwrap_or(1.0),
            _ => if let [x, y, w, h, ax, ay] = p.iter().filter_map(|v| v.parse().ok()).collect::<Vec<f32>>()[..] { frames.push(Frame { x, y, w, h, ax, ay, page }) },
        }
    }
    units.insert(now.0, now.1);
    units
}

/// Reads an index of named pictures. The places of plots have a seventh number: the tiles they take.
fn read_names(text: &str, page: usize, frames: &mut Vec<Frame>, names: &mut HashMap<String, Spr>) -> Vec<(Spr, Frame, f32)> {
    let mut plots = vec![];
    for l in text.lines() {
        let mut p = l.split_whitespace();
        let name = p.next().unwrap_or_default().to_string();
        match p.filter_map(|s| s.parse().ok()).collect::<Vec<f32>>()[..] {
            [x, y, w, h, ax, ay] => { names.insert(name, frames.len()); frames.push(Frame { x, y, w, h, ax, ay, page }) }
            [x, y, w, h, ax, ay, tiles] => if let Some(s) = names.get(&name) { plots.push((*s, Frame { x, y, w, h, ax, ay, page: 0 }, tiles)) },
            _ => {}
        }
    }
    plots
}

/// What the batch is being collected for.
#[derive(Clone, Copy, PartialEq)]
enum Pass { Sprites, Shadows, Decals }

pub struct Art {
    frames: Vec<Frame>,
    names: HashMap<String, Spr>,
    pieces: Vec<Piece>,
    /// The peoples whose buildings and units are loaded.
    pub civs: Vec<usize>, beasts: Vec<Kind>,
    /// By page. The large ones are missing in light graphics.
    full: Option<Vec<Texture2D>>,
    half: Vec<Texture2D>,
    size: Vec<Vec2>,
    /// For the large and the half-size textures: what a material samples cannot change within a frame.
    sprite: [Material; 2],
    mask: Material,
    decal: Material,
    shade: Material,
    earth: Texture2D,
    /// Materials keep only the number of a texture, so somebody has to own it.
    _effects: Texture2D,
    /// Where each building sprite can burn.
    hearths: HashMap<Spr, Rc<[fire::Hearth]>>,
    pub plots: HashMap<Spr, Plot>,
    pub ground_art: town::Ground,
    /// The shadow buffer, coarser than the screen; rebuilt when the window changes size.
    shadows: Option<RenderTarget>,
    /// Share of the buffer the screen takes: below and to the right it holds the ground that hidden feet stand on.
    cover: Vec2,
    /// Screen pixels per tile of height.
    unit: f32,
    pass: Pass,
    pub ground: Material,
    pub grass: Texture2D,
    pub units: HashMap<String, UnitArt>,
    /// Ships by direction: the whole ship, and what it holds out over the water.
    pub ships: HashMap<String, [(Spr, Option<Spr>); 8]>,
    /// By civ, then building kind, as it looks in the later ages.
    pub buildings: Vec<HashMap<Kind, Spr>>,
    /// What watch towers become, by people.
    pub keeps: Vec<Spr>,
    /// By civ and kind of building: its picture in each age.
    ages: Vec<HashMap<Kind, [Spr; 4]>>,
    /// By civ: two huts, the houses that follow them, and the two manors of the Imperial Age.
    homes: Vec<Vec<Spr>>,
    /// Trees by climate, each kind of wood by itself: `view::tree` picks among them.
    pub woods: [[Vec<Spr>; 2]; 4],
    /// How deep snow lies on what is drawn next, 0 to 9. Only things standing in the world take it.
    pub snow: f32,
    /// Wheat from young to ripe, then stubble.
    pub crops: [Spr; 6],
    pub fish: [Spr; 3],
    pub white: Spr,
    pub body: Font,
    pub title: Font,
    // Batch
    verts: Vec<Vertex>,
    idx: Vec<u16>,
    texts: Vec<(String, f32, f32, f32, Color, bool)>,
    on_half: bool,
    /// Whether the units of some peoples have been loaded before.
    mustered: Laid,
    plain: bool,
    pub drawn: usize,
}

/// By climate (`sim::MILD` and so on): the common wood, and another that takes its place in patches.
const WOODS: [[&str; 2]; 4] = [
    ["tree0 tree1 tree2 tree3 tree4 tree5 tree6 tree7 tree8", "tree2 tree3 tree6 tree3 tree6 tree0"],
    ["winter0 winter1 winter2 winter5 winter7 winter6 winter1", "winter3 winter4 winter6 winter8 winter2 winter4"],
    ["dry0 dry1 dry2 dry1 dry0 cactus0 dry1", "palm0 palm2 palm0 dry1 palm1"],
    ["jungle0 jungle1 palm1 jungle0 tree5 jungle0", "palm1 jungle1 palm2 jungle0 jungle1"],
];

const VERT: &str = "#version 100
precision highp float;
attribute vec3 position; attribute vec2 texcoord; attribute vec4 color0; attribute vec4 normal;
varying vec2 uv; varying vec4 color; varying vec4 extra;
uniform mat4 Model; uniform mat4 Projection;
void main() { gl_Position = Projection * Model * vec4(position, 1.0); color = color0 / 255.0; uv = texcoord; extra = normal; }";

/// The one colour grade, shared by the ground and everything standing on it. It runs inside their shaders, so it costs
/// no extra pass and never touches the interface.
const GRADE: &str = "
vec3 grade(vec3 c) {
    float l = dot(c, vec3(0.30, 0.59, 0.11));
    c = mix(vec3(l), c, 0.98);
    c = mix(c, c * c * (3.0 - 2.0 * c), 0.14);
    return c * mix(vec3(0.98, 1.00, 1.09), vec3(1.07, 1.03, 0.94), smoothstep(0.08, 0.6, l));
}";

/// The page a sprite lies on, so that buildings and units share one draw call.
const PAGE: &str = "
uniform sampler2D Texture; uniform sampler2D town; uniform sampler2D special; uniform sampler2D units0; uniform sampler2D units1; uniform sampler2D units2; uniform sampler2D units3; uniform sampler2D units4;
vec4 page(float p, vec2 at) {
    if (p < 0.5) return texture2D(Texture, at);
    if (p < 1.5) return texture2D(town, at);
    if (p < 2.5) return texture2D(special, at);
    if (p < 3.5) return texture2D(units0, at);
    if (p < 4.5) return texture2D(units1, at);
    if (p < 5.5) return texture2D(units2, at);
    if (p < 6.5) return texture2D(units3, at);
    return texture2D(units4, at);
}";

/// Colours are premultiplied. extra.x is brightness, extra.y the mode, plus 100 for each page:
/// 0 interface sprite; 1 plain tint; 2 outline of a hidden unit, where extra.zw is a second atlas position that must be covered too, among the buildings if the mode is 2.3;
/// 3 soft round puff over extra.zw, adding light when extra.x is 0; 4 flame, extra.x of the way to the frame at uv + extra.zw;
/// 5 smoke worn thin by extra.x; 6 and 7 foam, see `water::FOAM`; 8 a sprite in the water, extra.z below its surface,
/// extra.w along it, mirrored if extra.x is negative; 9 its reflection. Modes 8 and up add 0.45 x scorching. 10 and up a sprite in the world: the ground kind
/// under it (see `ground_kind`), plus 10 if mirrored, extra.z the height in tiles, extra.w sideways, or 2 for what takes no shade; from 14 on a building,
/// see `town::Part`, extra.zw its place relative to the middle of the plan. From 10 on extra.x has 10 x the depth of snow added.
const SPRITE: &str = "
varying vec2 uv; varying vec4 color; varying vec4 extra;
uniform sampler2D effects; uniform float time; uniform vec4 rows; uniform vec4 crew;
vec3 noise(vec2 p) { return texture2D(effects, vec2(0.0, 0.875) + (fract(p) * 0.984 + 0.008) * 0.125).rgb; }
float lace(vec2 p) { return texture2D(effects, vec2(0.125, 0.875) + (fract(p) * 0.984 + 0.008) * 0.125).r; }
FOAM BURN SHADED
// The grain of rock lies in a band of its own below the common atlas, `ROCKY` pixels down, repeated across.
vec3 rock(vec2 at) { at = mod(at, 512.0); return texture2D(Texture, vec2((512.0 + at.x) / 4096.0, (ROCKY + at.y) / rows.x)).rgb; }
// Snow over a finished colour: `on` from 0 to 1 says how much of it lies here, before its edge is torn.
vec3 snowed(vec3 c, float on, float deep, vec2 at) {
    float torn = noise(at * vec2(37.0, 16.3)).r * 0.6 + noise(at * vec2(91.0, 40.0)).g * 0.4;
    float a = smoothstep(0.42, 0.62, on + (torn - 0.5) * 0.7) * min(1.0, deep * 1.4);
    // What is painted dark lies in shade. Bluer than snow is, for the grade warms whatever is bright.
    float l = dot(c, vec3(0.3, 0.59, 0.11));
    return mix(c, mix(vec3(0.42, 0.52, 0.70), vec3(0.80, 0.86, 0.98), smoothstep(0.04, 0.62, l)), a * 0.94);
}
void main() {
    float p = floor(extra.y * 0.01 + 0.001);
    float mode = extra.y - 100.0 * p;
    float deep = mode > 9.5 ? floor(extra.x * 0.1 + 0.001) : 0.0;
    float bright = extra.x - 10.0 * deep;
    deep /= 9.0;
    // The pages differ in height from match to match.
    float tall_page = p < 0.5 ? rows.x : p < 1.5 ? rows.y : p < 2.5 ? rows.z : p < 3.5 ? crew.x : p < 4.5 ? crew.y : p < 5.5 ? crew.z : p < 6.5 ? crew.w : rows.w;
    vec2 soot = vec2(uv.x, uv.y * tall_page / 1812.0);
    if (mode > 3.5 && mode < 7.5) {
        if (mode < 4.5) gl_FragColor = mix(texture2D(effects, uv), texture2D(effects, uv + extra.zw), extra.x) * vec4(color.rgb * vec3(1.12, 1.30, 1.15), 1.0) * color.a;
        else if (mode < 5.5) {
            vec4 s = texture2D(effects, uv);
            float a = s.a * smoothstep(extra.x * 0.8, extra.x * 0.8 + 0.45, s.a + 0.12) * color.a;
            gl_FragColor = vec4(s.rgb / max(s.a, 0.01) * color.rgb * a, a);
        }
        else if (mode < 6.5) { gl_FragColor = wake(uv, extra.z, extra.w, color.a); gl_FragColor.rgb *= color.r; }
        else { gl_FragColor = hull(uv, extra.zw, color.g, color.a); gl_FragColor.rgb *= color.r; }
        return;
    }
    if (mode > 2.5 && mode < 3.5) {
        float a = max(0.0, 1.0 - dot(extra.zw, extra.zw));
        a *= a * color.a;
        gl_FragColor = vec4(color.rgb * a, a * extra.x);
        return;
    }
    if (mode > 9.6 && mode < 9.9) {
        // A mountain, see `Relief::draw`: the light in the colour, snow in extra.z, dry above and mossy below 0 in extra.w.
        float t0 = rock(uv).g;
        vec3 r = rock(uv).rgb;
        // Edges of the grain catch the light from the upper left.
        float lift = t0 - rock(uv - vec2(3.0, 3.0)).g;
        float a = smoothstep(0.16, 0.86, color.a + (t0 - 0.42) * 1.1) * step(0.001, color.a);
        vec3 c = mix(r, r * vec3(0.80, 0.735, 0.63), max(extra.w, 0.0));
        c = mix(c, vec3(0.17, 0.215, 0.10) * (0.45 + t0 * 1.2), smoothstep(0.62, 0.92, -extra.w + (0.45 - t0) * 0.9) * 0.85);
        // Only where the sun gets to.
        lift *= smoothstep(0.22, 0.60, color.g);
        c *= 1.3 * (1.0 + 1.8 * lift);
        float white = smoothstep(0.40, 0.60, extra.z + (t0 - 0.42) * 0.9);
        c = mix(c, vec3(0.67, 0.745, 0.87) * (1.0 + 0.5 * lift), white);
        gl_FragColor = vec4(grade(min(c * color.rgb * 1.6, vec3(0.96))) * extra.x, 1.0) * a;
        return;
    }
    vec2 at = uv;
    // Ripples pull a reflection from side to side, more the farther it is from the waterline.
    if (mode > 8.5 && mode < 9.5) at.x += TEXEL * min(extra.z * 0.05, 1.0) * sin(extra.z * 0.42 - time * 2.6 + extra.w * 0.06);
    vec4 t = page(p, at);
    if (mode > 1.5 && mode < 2.5) {
        vec2 d = vec2(TEXEL * 1.5, 3.75 / tall_page);
        float inner = min(min(page(p, uv + vec2(d.x, 0.0)).a, page(p, uv - vec2(d.x, 0.0)).a),
            min(page(p, uv + vec2(0.0, d.y)).a, page(p, uv - vec2(0.0, d.y)).a));
        float a = t.a * page(step(2.2, mode), extra.zw).a * mix(1.0, 0.34, inner) * color.a;
        gl_FragColor = vec4(color.rgb * a, a);
        return;
    }
    if (mode > 0.5 && mode < 1.5) { gl_FragColor = vec4(t.rgb * color.rgb * extra.x, t.a) * color.a; return; }
    // Magenta marks team colour. Painted magenta varies from pink to violet: anything clearly in that range takes the
    // team colour at the same strength.
    float hi = max(t.r, t.b) - t.g;
    float magenta = smoothstep(0.32, 0.55, (min(t.r, t.b) - t.g) / max(hi, 0.02 * t.a + 0.0001));
    // Dyed cloth in the open is duller than the same colour in the interface.
    vec3 dye = mode > 7.5 ? mix(vec3(dot(color.rgb, vec3(0.30, 0.59, 0.11))), color.rgb, 0.86) * 0.90 : color.rgb;
    vec3 c = mix(t.rgb, vec3(t.g) + hi * dye, magenta);
    float charred = fract(mode) / 0.45;
    if (mode > 7.5 && mode < 9.5 && t.a > 0.004) {
        c /= t.a;
        if (mode > 8.6) {
            float a = t.a * broken(extra.z, extra.w) * color.a;
            gl_FragColor = vec4(grade(c * vec3(0.44, 0.60, 0.62) + vec3(0.02, 0.05, 0.06)) * extra.x, 1.0) * a;
            return;
        }
        if (charred > 0.01) c = scorch(c, soot, charred, extra.z * 0.03);
        vec4 w = dip(c * 1.06, t.a, extra.z, extra.w);
        gl_FragColor = vec4(grade(w.rgb) * abs(extra.x), 1.0) * w.a * color.a;
        return;
    }
    if (mode > 9.5 && t.a > 0.004) {
        c /= t.a;
        float flipped = step(19.5, mode);
        float kind = floor(mode) - 10.0 - 10.0 * flipped;
        if (kind > 3.5) {
            float z = tall(uv);
            // Half built: walls stand up to a height, and timber shows where they go on.
            float built = (fract(mode) - 0.5) / 0.48 * 5.0;
            if (built > -0.01) {
                charred = 0.0;
                float over = z - built - (noise(vec2(uv.x * 43.0, 0.3)).r - 0.5) * 0.30;
                if (over > 0.0) {
                    float post = abs(fract(extra.z * 2.3) - 0.5), rail = abs(fract(z * 2.1) - 0.5);
                    float wood = max(smoothstep(0.415, 0.44, post), smoothstep(0.40, 0.43, rail)) * step(over, 0.85 + 0.5 * noise(vec2(floor(extra.z * 2.3 + 0.5) * 0.137, 0.7)).g);
                    if (wood < 0.05) { gl_FragColor = vec4(0.0); return; }
                    c = vec3(0.50, 0.36, 0.21) * (0.55 + 0.75 * noise(soot * vec2(9.0, 60.0)).r) * (post > 0.465 || rail > 0.465 ? 0.72 : 1.0);
                    t.a *= wood;
                    deep *= 0.3;
                }
            }
            if (kind > 4.5 && kind < 6.5) {
                // The near fence of a yard is a layer of its own.
                vec2 q = vec2(extra.z, extra.w + z * 1.732) * 0.7071;
                if ((max(q.x + q.y, q.y - q.x) > 1.22) != (kind > 5.5)) { gl_FragColor = vec4(0.0); return; }
            }
            if (deep > 0.0) {
                // A wall rises one tile in 78 pixels of the picture; what rises less is a roof and holds snow, the flatter the more.
                float step = TEXEL * 2.4;
                float rise = (tall(uv - vec2(0.0, step * 4096.0 / tall_page)) - tall(uv + vec2(0.0, step * 4096.0 / tall_page))) * 78.4 / 12.0;
                c = snowed(c, (1.0 - smoothstep(0.62, 1.0, rise)) * (1.0 - 0.7 * magenta) * smoothstep(0.02, 0.12, z), deep * (1.0 - charred), soot);
            }
            if (charred > 0.01) c = scorch(c, soot, charred, 1.0 - z * 4.0);
            float shade = dark(z, 0.15);
            if (shade > 0.0) {
                // Heights that fall to the right are sides the sun never reached: they are painted dark already.
                float lean = tall(uv + vec2(TEXEL * 1.6, 0.0)) - tall(uv - vec2(TEXEL * 1.6, 0.0));
                c *= mix(vec3(1.0), DUSK, shade * (1.0 - 0.75 * smoothstep(0.015, 0.045, -lean)));
            }
            c = grade(c * 1.06);
            if (kind > 6.5) { vec4 w = dip(c, t.a, (0.10 - z) * 78.4, extra.z * 90.5); gl_FragColor = vec4(w.rgb * bright, 1.0) * w.a * color.a; return; }
            gl_FragColor = vec4(c * bright, 1.0) * t.a * color.a;
            return;
        }
        // A wall half built, course by course between its poles, or a palisade, stake by stake (extra.w 0.5).
        float built = (fract(mode) - 0.5) / 0.48 * 5.0;
        if (built > -0.01) {
            charred = 0.0;
            vec2 px = vec2(uv.x * 4096.0, uv.y * tall_page);
            float course = floor(extra.z * 10.0), stake = step(0.25, extra.w);
            float odd = noise(vec2(floor(px.x / mix(13.0, 7.0, stake) + 0.5 * (1.0 - stake) * mod(course, 2.0)) * 0.137, course * 0.21 * (1.0 - stake))).r - 0.5;
            float over = mix(course * 0.1 + 0.05, extra.z, stake) - built - odd * mix(0.5, 1.6, stake);
            if (over > 0.0) {
                float pole = abs(fract(px.x / 24.0) - 0.5), high = extra.z - built;
                if (stake > 0.5 || high > 0.50 || (pole > 0.07 && abs(high - 0.34) > 0.022)) { gl_FragColor = vec4(0.0); return; }
                c = vec3(0.50, 0.36, 0.21) * (pole > 0.035 ? 0.62 : 1.0);
                deep *= 0.3;
            }
        }
        if (deep > 0.0) {
            // Without heights: along the upper edge, and on what is painted lighter than what is above it.
            vec2 up = vec2(0.0, TEXEL * 1.6 * 4096.0 / tall_page);
            vec4 over = page(p, uv - up);
            float lit = dot(t.rgb, vec3(0.3, 0.59, 0.11)) / t.a - dot(over.rgb, vec3(0.3, 0.59, 0.11));
            c = snowed(c, (1.0 - page(p, uv - up * 0.7).a) * 0.9 + smoothstep(0.02, 0.22, lit) * 0.62, deep * (1.0 - magenta), soot);
        }
        if (charred > 0.01) c = scorch(c, soot, charred, 1.0 - extra.z * 4.0);
        // Mirroring turns the painted light around. The unit sheets are only about 5% brighter on the left than in the
        // middle, so twice that evens a mirrored unit with a painted one; more would make its far side too dark.
        c *= 1.0 - flipped * 0.10 * extra.w;
        if (extra.w < 1.5) c *= mix(vec3(1.0), DUSK, dark(extra.z, 0.35));
        // Light thrown back by the ground warms the foot of everything standing on it.
        float low = clamp(1.0 - extra.z * 5.0, 0.0, 1.0);
        vec3 earth = kind < 0.5 ? vec3(0.46, 0.54, 0.26) : kind < 1.5 ? vec3(0.76, 0.60, 0.38) : kind < 2.5 ? vec3(0.90, 0.80, 0.62) : vec3(0.30, 0.55, 0.66);
        c = mix(c, earth * (0.25 + dot(c, vec3(0.4, 0.5, 0.1))), 0.42 * low);
        c = grade(c * 1.06) * t.a;
    }
    gl_FragColor = vec4(c * bright, t.a) * color.a;
}";

/// Lays the finished shadow buffer over the ground, softened, in one cool tint.
const SHADE: &str = "
varying vec2 uv; varying vec4 color;
uniform sampler2D Texture; uniform vec2 texel;
void main() {
    vec2 m = texture2D(Texture, uv).rg;
#ifndef LIGHT
    m = m * 0.28 + 0.18 * (texture2D(Texture, uv + texel * vec2(1.4, 0.5)).rg + texture2D(Texture, uv + texel * vec2(-0.5, 1.4)).rg
        + texture2D(Texture, uv - texel * vec2(1.4, 0.5)).rg + texture2D(Texture, uv - texel * vec2(-0.5, 1.4)).rg);
#endif
    float a = 1.0 - (1.0 - 0.56 * m.r) * (1.0 - 0.38 * m.g);
    gl_FragColor = vec4(vec3(0.03, 0.035, 0.07) * a, a);
}";

/// Worn earth around the foot of things, with a ragged edge. extra.xy is the position across the patch, extra.z its
/// roundness, extra.w brightness from the fog of war. With roundness 0 extra.xy is a place in the picture of worn plots.
const DECAL: &str = "
varying vec2 uv; varying vec4 color; varying vec4 extra;
uniform sampler2D Texture; uniform sampler2D worn;
void main() {
    vec3 t = texture2D(Texture, uv).rgb;
    float rough = texture2D(Texture, uv * 2.3).g * 1.6 + texture2D(Texture, uv * 0.71 + 0.4).g * 1.4 - 1.56;
    float a;
    if (extra.z < 0.5) { float w = texture2D(worn, extra.xy).a; a = smoothstep(0.30, 0.72, w + rough * 0.55) * smoothstep(0.02, 0.20, w) * color.a; }
    else {
        vec2 q = pow(abs(extra.xy) + 0.0001, vec2(extra.z));
        float d = pow(q.x + q.y, 1.0 / extra.z);
        a = smoothstep(0.0, 0.34, 1.0 - d + rough * 0.8) * (1.0 - smoothstep(0.82, 1.0, d)) * color.a;
    }
    gl_FragColor = vec4(grade(t * color.rgb) * extra.w, 1.0) * a;
}";

/// Blends the ground textures by painted weights, then applies water, slope light and fog in one pass.
const GROUND: &str = "
varying vec2 uv; varying vec4 color;
uniform sampler2D Texture; uniform sampler2D dirt; uniform sampler2D sand; uniform sampler2D water; uniform sampler2D farm;
uniform sampler2D weights; uniform sampler2D fog;
uniform sampler2D forest; uniform sampler2D meadow; uniform sampler2D pave; uniform sampler2D extra;
uniform float size; uniform float time;
SEA
// Lets the grain of the upper texture decide where it shows, so borders look ragged instead of airbrushed.
vec3 lay(vec3 under, vec3 over, float w, float gain) {
    float grain = dot(over, vec3(0.5, 0.4, 0.1)) * gain - 0.5;
    return mix(under, over, smoothstep(0.40, 0.60, w + grain * 0.9));
}
void main() {
    vec2 p = uv * size / 8.0;
    // Fog, and how much snow, dry country and jungle there is.
    vec4 f = texture2D(fog, uv);
    vec4 plain = texture2D(Texture, p);
    // Broad patches, tens of tiles wide, vary colour and hide the repeat of the tiles.
#ifdef LIGHT
    // The second term stands for the average of the texture left out, so that the colours match full graphics.
    float broad = texture2D(dirt, uv * size / 97.0).g * 0.6 + 0.32;
    vec3 g = plain.rgb;
#else
    float broad = texture2D(dirt, uv * size / 97.0).g * 0.6 + texture2D(sand, uv.yx * size / 41.0 + 0.3).g * 0.4;
    vec3 g = mix(plain.rgb, texture2D(Texture, vec2(p.y - p.x, p.x + p.y) * 0.31).rgb, 0.42);
#endif
    vec2 ragged = uv + (g.rg - 0.35) * 0.9 / size;
#ifndef LIGHT
    // Bays and tongues about a tile across, so that no border follows the tiles.
    ragged += (texture2D(sand, uv * size / 19.0).rg + texture2D(dirt, uv.yx * size / 11.0).gr - 1.1) * 2.6 / size;
#endif
    vec4 w = texture2D(weights, ragged);
    vec4 e = texture2D(extra, ragged);
    float patchy = smoothstep(0.42, 0.66, broad);
    // What stands on the ground must stand out from it: its own grain is kept faint.
    vec3 c = mix(vec3(0.368, 0.412, 0.148), g, 0.45) * mix(vec3(1.10, 1.06, 1.76), vec3(1.33, 1.15, 2.10), patchy);
    if (e.g > 0.02) c = lay(c, mix(vec3(0.651, 0.573, 0.349), texture2D(meadow, p * 1.1).rgb, 0.6) * vec3(0.78, 0.83, 1.05), e.g, 0.88);
    if (e.r > 0.02) {
        vec3 floor_ = texture2D(forest, p * 1.2).rgb * vec3(1.34, 1.62, 1.62);
        // Moss as dull as the grass beside it.
        floor_.g = min(floor_.g, 1.12 * floor_.r + 0.03);
        floor_.b = max(floor_.b, 0.48 * floor_.g);
        c = lay(c, floor_, e.r, 1.25);
    }
    if (w.r > 0.02) c = lay(c, mix(vec3(0.634, 0.523, 0.376), texture2D(dirt, p).rgb, 0.7) * vec3(0.98, 1.00, 1.08), w.r, 0.80);
    if (e.b > 0.02) c = lay(c, texture2D(pave, p * 1.6).rgb * vec3(1.25, 1.34, 1.36), e.b, 0.68);
    if (w.g > 0.02) c = lay(c, texture2D(sand, p).rgb * vec3(0.95, 0.92, 0.86), w.g + (0.41 - g.g) * 1.1 * w.g, 0.60);
    // The furrows fray where a field ends, and dry and damp patches run through it.
    if (w.a > 0.02) c = lay(c, texture2D(farm, uv * size / 3.0).rgb * mix(vec3(1.04, 1.06, 1.42), vec3(1.20, 1.18, 1.62), patchy), w.a + (broad - 0.5) * 0.7 * (1.0 - w.a), 1.1);
    // Dry country keeps a little of the colour beneath; snow covers all but the paths people tread.
    if (f.b > 0.02) {
        float grain = texture2D(dirt, p * 0.93 + 0.2).a;
        vec3 dry = mix(vec3(0.43, 0.35, 0.24), vec3(0.80, 0.70, 0.52), smoothstep(0.48, 0.76, grain)) * mix(vec3(0.92, 0.94, 0.98), vec3(1.08, 1.02, 0.94), patchy);
        c = mix(c, dry, smoothstep(0.30, 0.70, f.b + (grain - 0.64) * 1.6) * 0.90 * (1.0 - 0.45 * w.r) * (1.0 - 0.75 * e.b) * (1.0 - 0.8 * w.a) * (1.0 - w.g));
    }
    if (f.a > 0.02) c *= mix(vec3(1.0), mix(vec3(0.74, 0.96, 0.70), vec3(0.84, 1.02, 0.76), patchy), f.a * (1.0 - 0.6 * w.r) * (1.0 - e.b) * (1.0 - w.a) * (1.0 - w.g));
    if (f.g > 0.02) {
        float grain = plain.a;
        vec3 snow = mix(vec3(0.52, 0.60, 0.755), vec3(0.68, 0.74, 0.86), smoothstep(0.79, 0.91, grain)) * mix(vec3(0.90, 0.93, 0.97), vec3(1.0), patchy);
        float on = f.g * (1.0 - 0.62 * w.r) * (1.0 - 0.55 * e.b) * (1.0 - 0.55 * w.a) * (1.0 - 0.30 * w.g);
        c = mix(c, snow, smoothstep(0.34, 0.62, on + (grain - 0.87) * 2.4) * 0.96);
    }
    if (w.b > 0.01) c = sea(c, uv * size, w.b, broad, smoothstep(0.3, 0.55, w.g));
    // Ground under trees and beside walls gets less sky.
    c *= mix(vec3(1.0), vec3(0.66, 0.70, 0.80), e.a);
    gl_FragColor = vec4(grade(c * color.rgb * 1.3) * f.r, 1.0);
}";

pub fn asset_dir() -> PathBuf {
    let exe = std::env::current_exe().ok().and_then(|p| p.parent().map(PathBuf::from)).unwrap_or_default();
    [exe.join("assets"), exe.join("../Resources/assets"), PathBuf::from("assets"), PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets"))]
        .into_iter().find(|p| p.join("atlas.txt").exists()).expect("The assets folder is missing: keep it next to the game program.")
}

/// For colours already multiplied by alpha.
fn over() -> PipelineParams {
    let b = BlendState::new(Equation::Add, BlendFactor::One, BlendFactor::OneMinusValue(BlendValue::SourceAlpha));
    PipelineParams { color_blend: Some(b), ..Default::default() }
}

/// Flames, smoke, noise and foam; see art/blender/effects.py. Its colours are already multiplied by alpha.
fn effects(low: bool) -> Texture2D {
    let img = Image::from_file_with_format(&std::fs::read(asset_dir().join("effects.png")).expect("effects.png"), None).expect("effects.png");
    let t = Texture2D::from_image(&if low { halve(&img) } else { img });
    t.set_filter(FilterMode::Linear);
    t
}

pub fn open(file: &str) -> Image { Image::from_file_with_format(&std::fs::read(asset_dir().join(file)).unwrap_or_else(|e| panic!("{file}: {e}")), None).unwrap_or_else(|e| panic!("{file}: {e}")) }
/// Copies a part `(w, h)` large at `(x, y)` of a picture to `(u, v)` of one `across` wide: `N` channels of it from `c` on.
#[allow(clippy::too_many_arguments)]
fn copy<const N: usize>(from: &Image, c: usize, (x, y): (usize, usize), (w, h): (usize, usize), to: &mut [u8], across: u32, (u, v): (u32, u32)) {
    for row in 0..h {
        let (a, b) = ((y + row) * from.width as usize + x, (v as usize + row) * across as usize + u as usize);
        for (p, q) in from.bytes[a * 4..(a + w) * 4].chunks_exact(4).zip(to[b * N..(b + w) * N].chunks_exact_mut(N)) { q.copy_from_slice(&p[c..c + N]) }
    }
}

/// Adds a band to the foot of a page, filled with a texture that repeats. Returns where the texture begins; a few rows around
/// it repeat too, so that filtering finds the right neighbours.
fn pave(page: &mut Image, with: &Image) -> usize {
    const MORE: usize = 8;
    let (w, h, side) = (page.width as usize, page.height as usize, with.width as usize);
    for y in 0..side + 2 * MORE {
        let row = (y + side - MORE) % side * side * 4;
        for _ in 0..w / side { page.bytes.extend_from_slice(&with.bytes[row..row + side * 4]) }
    }
    page.height += (side + 2 * MORE) as u16;
    h + MORE
}

/// `grain` is another texture of the same size whose brightness goes where nothing needs transparency: a material has room
/// for twelve textures and the ground uses them all.
fn tiled(name: &str, grain: Option<&str>, low: bool) -> Texture2D {
    let mut img = open(name);
    if let Some(g) = grain.map(open) {
        assert_eq!((g.width, g.height), (img.width, img.height), "{name}");
        for (px, g) in img.get_image_data_mut().iter_mut().zip(g.get_image_data()) { px[3] = ((g[0] as u32 * 3 + g[1] as u32 * 6 + g[2] as u32) / 10) as u8 }
    }
    let img = if low { halve(&img) } else { img };
    let q = unsafe { get_internal_gl() }.quad_context;
    let params = macroquad::miniquad::TextureParams {
        width: img.width as u32, height: img.height as u32, wrap: TextureWrap::Repeat, min_filter: Filter::Linear, mag_filter: Filter::Linear,
        mipmap_filter: MipmapFilterMode::Linear, allocate_mipmaps: true, ..Default::default()
    };
    let id = q.new_texture_from_data_and_format(&img.bytes, params);
    q.texture_generate_mipmaps(id);
    Texture2D::from_miniquad_texture(id)
}

/// Colours times alpha, so that filtering never mixes in what lies under transparent pixels.
fn premultiply(img: &mut Image) {
    for px in img.get_image_data_mut() { for c in 0..3 { px[c] = (px[c] as u32 * px[3] as u32 / 255) as u8 } }
}

/// Half-size copy of a premultiplied picture.
pub fn halve(img: &Image) -> Image {
    let (w, h) = (img.width as usize / 2, img.height as usize / 2);
    let src = img.get_image_data();
    let mut out = Image::gen_image_color(w as u16, h as u16, BLANK);
    for (y, row) in out.get_image_data_mut().chunks_mut(w).enumerate() {
        for (x, px) in row.iter_mut().enumerate() {
            let i = y * 2 * img.width as usize + x * 2;
            let s = [src[i], src[i + 1], src[i + img.width as usize], src[i + img.width as usize + 1]];
            for (c, v) in px.iter_mut().enumerate() { *v = (s.iter().map(|p| p[c] as u32).sum::<u32>() / 4) as u8 }
        }
    }
    out
}

pub fn smooth(img: &Image) -> Texture2D {
    let t = Texture2D::from_image(img);
    t.set_filter(FilterMode::Linear);
    t
}

const LOCAL: [Vec2; 4] = [vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0)];
pub fn corners(r: Rect) -> [Vec2; 4] { [vec2(r.x, r.y), vec2(r.x + r.w, r.y), vec2(r.x + r.w, r.y + r.h), vec2(r.x, r.y + r.h)] }

pub fn sheet(k: Kind) -> &'static str {
    use Kind::*;
    match k {
        Villager => "villager_m", Militia => "militia", Spearman => "spearman", Archer => "archer", Skirmisher => "skirmisher", Scout => "scout",
        Knight => "knight", Camel => "camel", HorseArcher => "horse_archer", Ram => "ram", Mangonel => "mangonel", Trebuchet => "trebuchet",
        Longbowman => "longbowman", AxeThrower => "axe_thrower", Cataphract => "cataphract", Mangudai => "mangudai", Berserk => "berserk",
        Mameluke => "mameluke", Samurai => "samurai", Repeater => "repeater", Monk => "monk", Sheep => "sheep", Cow => "cow",
        Goat => "goat", Pig => "pig", Turkey => "turkey", Llama => "llama", Buffalo => "buffalo", Deer => "deer", Ibex => "ibex", Zebra => "zebra", Ostrich => "ostrich",
        Boar => "boar", Elephant => "elephant", Wolf => "wolf", Bear => "bear", Lion => "lion", Tiger => "tiger", Panther => "panther",
        TradeCart => "trade_cart",
        FishingShip => "fishing", Galley => "galley", FireShip => "fire", DemoShip => "demolition",
        Transport => "transport", CannonGalleon => "cannon_galleon",
        _ => {
            static OWN: OnceLock<HashMap<Kind, &'static str>> = OnceLock::new();
            OWN.get_or_init(|| sim::ALL.into_iter().filter(|k| !k.is_building()).map(|k| (k, &*k.name().to_lowercase().replace(' ', "_").leak()))
                // Until they are painted.
                .map(|(k, n)| (k, match k { Petard if !painted("units", n) => "militia", SiegeTower if !painted("units", n) => "ram", _ => n })).collect()).get(&k).copied().unwrap_or("knight")
        }
    }
}

/// How a unit looks after each step of its line, the latest first: the technology, and the sheet that has its name.
pub fn steps(k: Kind) -> &'static [(usize, &'static str)] {
    static ALL: OnceLock<HashMap<Kind, Vec<(usize, &'static str)>>> = OnceLock::new();
    // A step may have joined the list long after the one that follows it.
    ALL.get_or_init(|| { let mut by_age: Vec<usize> = (0..TECHS.len()).collect(); by_age.sort_by_key(|&i| TECHS[i].age); sim::ALL.into_iter().filter(|k| k.is_military()).map(|k| (k, by_age.iter().rev().filter_map(|&i| {
        let name = if i == ELITE && BASE[k as usize].class & sim::class::UNIQ != 0 { format!("elite_{}", sheet(k)) } else if line(i) == Some(k) { TECHS[i].name.to_lowercase().replace([' ', '-'], "_") } else { return None };
        painted("units", &name).then(|| (i, &*name.leak()))
    }).collect())).collect() }).get(&k).map_or(&[], |v| v)
}
/// The sheet of a unit whose owner has researched `done`.
pub fn sheet_at(k: Kind, done: TechSet) -> &'static str { steps(k).iter().find(|s| done.has(s.0)).map_or(sheet(k), |s| s.1) }

/// The name of a technology's painting in the atlas.
pub fn painting(i: usize) -> String { format!("tech/{}", TECHS[i].name.replace(' ', "_")) }

/// Whether there is art of this name.
fn painted(folder: &str, name: &str) -> bool { asset_dir().join(folder).join(format!("{name}.txt")).exists() }

/// The building style of a people, or a painted one like it.
pub fn style(c: &sim::Civ) -> &'static str {
    static THERE: OnceLock<HashMap<&'static str, bool>> = OnceLock::new();
    let there = THERE.get_or_init(|| CIVS.iter().map(|c| c.set).collect::<std::collections::HashSet<_>>().into_iter().map(|s| (s, painted("town", s))).collect());
    if there[c.set] { return c.set }
    match c.set { "north" => "west", "india" => "asia", _ => "east" }
}

fn building(k: Kind) -> &'static str {
    use Kind::*;
    match k {
        TownCenter => "town_center", House => "house0", Mill => "mill", LumberCamp => "lumber_camp", MiningCamp => "mining_camp", Barracks => "barracks",
        ArcheryRange => "archery_range", Stable => "stable", SiegeWorkshop => "siege_workshop", Blacksmith => "blacksmith", Market => "market",
        Monastery => "monastery", Pasture => "pasture", Dock => "dock", Tower => "tower", BombardTower => "bombard_tower", Castle | Stronghold => "castle", TradingPost | Caravanserai => "market", Palisade => "palisade", Wall => "wall",
        Gate => "gate", PalisadeGate => "palisade_gate",
        Embassy => "embassy", Camp => "camp", University => "university", Wonder => "wonder", _ => "foundation",
    }
}

/// Places for sheets in eight columns, each where it lies highest, and how deep they reach. Wide ones take several columns.
fn stack(sizes: impl Iterator<Item = (usize, usize)>) -> (Vec<(usize, usize)>, usize) {
    let mut deep = [0; 8];
    let spots = sizes.map(|(w, h)| {
        let n = w * 8 / ACROSS as usize;
        let at = (0..=8 - n).step_by(n).min_by_key(|&c| deep[c..c + n].iter().max().copied()).unwrap();
        let y = *deep[at..at + n].iter().max().unwrap();
        deep[at..at + n].fill(y + h);
        (at * ACROSS as usize / 8, y)
    }).collect();
    (spots, deep.into_iter().max().unwrap())
}

/// Spreads sheets, given by name and size, over the pages. They stay where they are unless only a new order makes room for all.
/// In a match of many peoples some lie at half their size: first improved units of a few peoples, then those of all, the largest first.
fn share(sheets: &[(&str, (usize, usize))], units: &[usize], now: &Laid) -> Laid {
    let spread = |mut pages: Laid, small: &[usize]| -> Option<Laid> {
        let size = |&(i, small): &(usize, bool)| { let (w, h) = sheets[i].1; if small { (w / 2, h / 2) } else { (w, h) } };
        let mut new: Vec<(usize, bool)> = units.iter().filter(|&&i| !pages.iter().flatten().any(|s| s.0 == i)).map(|&i| (i, small.contains(&i))).collect();
        new.sort_by_key(|s| std::cmp::Reverse(size(s).0 * size(s).1));
        for s in new { pages.iter_mut().map(|p| (stack(p.iter().chain([&s]).map(size)).1, p)).filter(|p| p.0 <= DEEPEST).min_by_key(|p| p.0)?.1.push(s) }
        Some(pages)
    };
    let stay = now.clone().map(|p| p.into_iter().filter(|(i, small)| !small && units.contains(i)).collect());
    if let Some(pages) = spread(stay, &[]) { return pages }
    // Nothing would draw a ship of half the size larger again.
    let rank = |i: usize| sim::ALL.into_iter().filter(|k| !k.is_ship()).find(|k| steps(*k).iter().any(|s| s.1 == sheets[i].0)).map_or(2, |k| if crate::tree::rare(k) { 0 } else { 1 });
    let mut order = units.to_vec();
    order.sort_by_key(|&i| (rank(i), std::cmp::Reverse(sheets[i].1.0 * sheets[i].1.1)));
    (0..=order.len()).find_map(|n| spread(Default::default(), &order[..n])).expect("room for all sheets at half their size")
}

impl Art {
    /// `low` keeps only the half-size sprites: a quarter of the graphics memory.
    pub fn load(low: bool) -> Art {
        let dir = asset_dir();
        let text = |file: &str| std::fs::read_to_string(dir.join(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
        let (mut frames, mut names, mut pieces) = (vec![], HashMap::new(), vec![]);
        read_names(&text("atlas.txt"), 0, &mut frames, &mut names);
        let crew: Vec<String> = (0..PAGES.len() - UNITS).map(|i| std::fs::read_to_string(dir.join(format!("units{i}.txt"))).unwrap_or_default()).collect();
        let mut units = HashMap::new();
        for (i, t) in crew.iter().enumerate() { units.extend(read_units(t, UNITS + i, &mut frames)) }
        for (folder, page) in [("town", TOWN), ("units", SPECIAL)] {
            let mut files: Vec<String> = std::fs::read_dir(dir.join(folder)).expect(folder).filter_map(|f| Some(format!("{folder}/{}", f.ok()?.file_name().to_str()?.strip_suffix(".txt")?))).collect();
            files.sort();
            for file in files {
                let (first, text) = (frames.len(), text(&format!("{file}.txt")));
                let plots = if text.contains("\nunit ") { units.extend(read_units(&text, page, &mut frames)); vec![] } else { read_names(&text, page, &mut frames, &mut names) };
                let size = text.lines().next().and_then(|l| l.strip_prefix("page ")?.split_once(' ')).map_or((0, 0), |(w, h)| (w.parse().unwrap(), h.parse().unwrap()));
                let scale = units.get(file.split_once('/').unwrap().1).map_or(1.0, |u| u.scale);
                pieces.push(Piece { file, page, size, scale, first, own: frames[first..].to_vec(), plots });
            }
        }
        let get = |n: &str| *names.get(n).unwrap_or(&names["foundation"]);
        let ships = names.keys().filter_map(|n| Some(n.strip_suffix("/0")?.to_string())).collect::<Vec<_>>().into_iter().map(|s| (s.clone(), std::array::from_fn(|d| (get(&format!("{s}/{d}")), names.get(&format!("{s}/{d}/oars")).copied())))).collect();
        let named = |c: &sim::Civ, b: &str| names.get(&format!("{}_{b}", c.name.to_lowercase())).or_else(|| names.get(&format!("{}_{b}", style(c)))).copied();
        // Until every style has painted its university, its monastery stands in.
        let of = |c: &sim::Civ, b: &str| named(c, b).or_else(|| if b == "university" { named(c, "monastery") } else { None }).unwrap_or_else(|| get(b));
        let homes: Vec<Vec<Spr>> = CIVS.iter().map(|c| ["hut0", "hut1", "house0", "house1"].into_iter().map(|b| of(c, b)).chain(names.get(&format!("{}_house2", style(c))).copied()).chain(["manor0", "manor1"].map(|b| of(c, b))).collect()).collect();
        let buildings: Vec<HashMap<Kind, Spr>> = CIVS.iter().map(|c| sim::ALL[Kind::TownCenter as usize..].iter().map(|&k| (k, sim::OWN.iter().find(|o| CIVS[o.civ].name == c.name && o.kind == k).and_then(|o| names.get(o.look)).copied().unwrap_or_else(|| of(c, building(k))))).collect()).collect();
        // `west_stable` is how it looks in the Castle Age; a 0, 1 or 3 behind the name makes it the look of another age. An age without one borrows that of the next, or keeps the last.
        let called: HashMap<Spr, &str> = names.iter().map(|(n, s)| (*s, n.as_str())).collect();
        let ages = buildings.iter().map(|b| b.iter().map(|(&k, &s)| { let of = |ages: &[u8]| ages.iter().find_map(|a| names.get(&format!("{}{a}", called[&s]))).copied().unwrap_or(s); (k, [of(&[0, 1]), of(&[1]), s, of(&[3])]) }).collect()).collect();
        let keeps = CIVS.iter().map(|c| of(c, "keep")).collect();
        // Pages that are put together later stay empty for now.
        let (mut half, mut full, mut size, mut rocky) = (vec![], vec![], vec![], 0);
        for file in ["atlas.png", "", ""] {
            let mut img = if file.is_empty() { Image::gen_image_color(4, 4, BLANK) } else { let mut i = open(file); premultiply(&mut i); i };
            if size.is_empty() { rocky = pave(&mut img, &halve(&open("t_rock.png"))) }
            size.push(vec2(img.width as f32, img.height as f32));
            half.push(smooth(&halve(&img)));
            if !low { full.push(smooth(&img)) }
        }
        let read: Vec<Page> = std::thread::scope(|s| crew.iter().map(|t| &t[..]).enumerate().map(|(i, t)| s.spawn(move || if t.is_empty() { Page::new(8, 8) } else { Page::read(&format!("units{i}.png"), t) })).collect::<Vec<_>>().into_iter().map(|t| t.join().expect("units")).collect());
        for p in read {
            size.push(vec2(p.w as f32, p.h as f32));
            half.push(p.load(1));
            if !low { full.push(p.load(0)) }
        }
        let full = (!low).then_some(full);
        let font = |n: &str| {
            let mut f = load_ttf_font_from_bytes(&std::fs::read(dir.join("fonts").join(n)).expect(n)).expect(n);
            f.set_filter(FilterMode::Linear);
            f
        };
        let light = if low { "#define LIGHT\n" } else { "" };
        let material = |f: &str, p: PipelineParams, uniforms: Vec<UniformDesc>, textures: &[&str]| {
            let full = format!("#version 100\n{light}precision highp float;{GRADE}{f}");
            load_material(ShaderSource::Glsl { vertex: VERT, fragment: &full }, MaterialParams { pipeline_params: p, uniforms, textures: textures.iter().map(|t| t.to_string()).collect() }).expect("shader")
        };
        let units_on = |m: Material, t: &[Texture2D]| { for i in UNITS..PAGES.len() { m.set_texture(PAGES[i], t[i].weak_clone()) } m };
        let (fx, ground_art) = (effects(low), town::Ground::of(&[0; 4], vec2(2.0, 2.0), &[0; 4], &[0; 4], vec2(2.0, 2.0)));
        let sprite = [full.as_ref().unwrap_or(&half), &half].map(|t| {
            // Width of the outline around hidden units, 2.5 atlas pixels.
            let code = format!("\n#define TEXEL {:.8}\n{PAGE}{SPRITE}", 2.5 / ACROSS as f32).replace("ROCKY", &format!("{rocky}.0")).replace("FOAM", water::FOAM).replace("BURN", fire::BURN).replace("SHADED", town::SHADED);
            let m = units_on(material(&code, over(), vec![UniformDesc::new("time", UniformType::Float1), UniformDesc::new("sun", UniformType::Float4), UniformDesc::new("rim", UniformType::Float1), UniformDesc::new("rows", UniformType::Float4), UniformDesc::new("crew", UniformType::Float4)], &[&PAGES[1..], &["effects", "height", "shades"]].concat()), t);
            for (name, t) in [("effects", &fx), ("shades", &fx)] { m.set_texture(name, t.weak_clone()) }
            m
        });
        let mask = units_on(material(&format!("{PAGE}{}", town::MASK), over(), vec![], &[&PAGES[1..], &["shade"]].concat()), &half);
        let decal = material(DECAL, over(), vec![], &["worn"]);
        let shade = material(SHADE, over(), vec![UniformDesc::new("texel", UniformType::Float2)], &[]);
        let ground = material(&GROUND.replace("SEA", water::SEA), PipelineParams::default(), vec![UniformDesc::new("size", UniformType::Float1), UniformDesc::new("time", UniformType::Float1)],
            &["dirt", "sand", "water", "farm", "forest", "meadow", "pave", "weights", "fog", "extra"]);
        for t in ["dirt", "sand", "water", "farm", "forest", "meadow", "pave"] { ground.set_texture(t, tiled(&format!("t_{t}.png"), (t == "dirt").then_some("t_dry.png"), low)) }
        let mut art = Art {
            woods: WOODS.map(|w| w.map(|w| w.split(' ').map(get).collect())), snow: 0.0, crops: std::array::from_fn(|i| get(&format!("wheat{i}"))), fish: std::array::from_fn(|i| get(&format!("fish{i}"))),
            white: get("white"), units, buildings, keeps, body: font("AlegreyaSans-Medium.ttf"), title: font("AlegreyaSC-Bold.ttf"),
            size, plots: HashMap::new(), ground_art, cover: Vec2::ONE, unit: 1.0, ships, ages, homes, frames, names, pieces, civs: vec![], beasts: vec![], mustered: Default::default(), full, half, sprite, mask, decal, shade, ground, grass: tiled("t_grass.png", Some("t_snow.png"), low), earth: tiled("t_dirt.png", None, low), hearths: HashMap::new(), _effects: fx, shadows: None, pass: Pass::Sprites, verts: vec![], idx: vec![], texts: vec![], on_half: false, plain: true, drawn: 0,
        };
        // Three styles for the first screen.
        art.equip([0, 2, 3], &[]);
        art
    }

    /// Loads the buildings and units of these peoples and the animals of the map (none outside a match, where improved units are not needed either), and drops those of all others, which leave small still pictures behind.
    /// Costs nothing while they stay the same.
    pub fn equip(&mut self, civs: impl IntoIterator<Item = usize>, beasts: &[Kind]) {
        let mut civs: Vec<usize> = civs.into_iter().collect();
        civs.sort_unstable();
        civs.dedup();
        if civs == self.civs && beasts == self.beasts { return }
        self.flush();
        let better = sim::ALL.into_iter().flat_map(|k| steps(k).iter().map(move |s| (k, s))).filter(|(k, s)| !beasts.is_empty() && civs.iter().any(|&c| civ_has(c, *k) && civ_tech(c, s.0))).map(|(_, s)| format!("units/{}", s.1));
        // Special units and those of a few peoples; what everybody has lies on pages of its own.
        let own = sim::ALL.into_iter().filter(|k| !k.is_building() && k.beast().is_none() && civs.iter().any(|&c| civ_has(c, *k)) && painted("units", sheet(*k))).map(|k| format!("units/{}", sheet(k)));
        let files: Vec<String> = civs.iter().map(|&c| &CIVS[c]).flat_map(|c| [format!("town/{}", style(c)), format!("town/{}", c.name.to_lowercase())]).chain(own).chain(better).chain(beasts.iter().map(|&k| format!("units/{}", sheet(k)))).chain(["town/common".into()]).collect();
        (self.civs, self.beasts) = (civs, beasts.into());
        let (town, units): (Vec<usize>, Vec<usize>) = (0..self.pieces.len()).filter(|&i| files.contains(&self.pieces[i].file)).partition(|&i| self.pieces[i].page == TOWN);
        self.assemble(&town);
        let sheets: Vec<(&str, (usize, usize))> = self.pieces.iter().map(|p| (p.name(), p.size)).collect();
        let pages = share(&sheets, &units, &self.mustered);
        for (i, small) in pages.iter().flatten() {
            let p = &self.pieces[*i];
            if let Some(u) = self.units.get_mut(p.name()) { u.scale = p.scale * if *small { 2.0 } else { 1.0 } }
        }
        for (k, on) in pages.into_iter().enumerate() {
            if on != self.mustered[k] { self.muster(MUSTER[k], &on); self.mustered[k] = on }
        }
        // Whatever is not there looks like a building site, or as it does on a button.
        let site = self.names["foundation"];
        for p in self.pieces.iter().filter(|p| !files.contains(&p.file)) {
            let still = if p.page == TOWN { Some(&site) } else { self.names.get(&p.file.replace("units/", "face/")) };
            let still = self.frames[*still.unwrap_or(&self.white)];
            self.frames[p.first..p.first + p.own.len()].fill(still);
            for (s, ..) in &p.plots { self.plots.insert(*s, self.plots[&site]); }
        }
    }

    /// How deep the pages put together for this match are, and how many looks lie there at half their size.
    pub fn depths(&self) -> (Vec<usize>, usize) { (MUSTER.iter().map(|&p| self.size[p].y as usize).collect(), self.mustered.iter().flatten().filter(|s| s.1).count()) }

    /// Bytes of graphics memory the pages take.
    pub fn weight(&self) -> f32 { self.size.iter().enumerate().map(|(i, s)| s.x * s.y * if i >= SPECIAL && crate::pages::can() { 1.0 } else { 4.0 }).sum::<f32>() * if self.low() { 0.25 } else { 1.25 } }

    /// Lays the units of some peoples, or some animals, on a page of their own, whole sheets beside and below each other.
    fn muster(&mut self, to: usize, on: &[(usize, bool)]) {
        let pieces = &self.pieces;
        let sheets: Vec<Page> = std::thread::scope(|s| on.iter().map(|&(i, small)| s.spawn(move || {
            let file = &pieces[i].file;
            let page = Page::read(&format!("{file}.png"), &std::fs::read_to_string(asset_dir().join(format!("{file}.txt"))).unwrap_or_else(|e| panic!("{file}: {e}")));
            if small { page.small() } else { page }
        })).collect::<Vec<_>>().into_iter().map(|t| t.join().expect("a unit")).collect());
        let (spots, deep) = stack(sheets.iter().map(|p| (p.w, p.h)));
        let mut page = Page::new(ACROSS as usize, deep.max(8));
        for ((&(i, small), sheet), &(x, y)) in on.iter().zip(&sheets).zip(&spots) {
            page.lay(sheet, (x, y));
            let p = &self.pieces[i];
            let z = if small { 0.5 } else { 1.0 };
            for (k, f) in p.own.iter().enumerate() { self.frames[p.first + k] = Frame { page: to, x: f.x * z + x as f32, y: f.y * z + y as f32, w: f.w * z, h: f.h * z, ax: f.ax * z, ay: f.ay * z } }
        }
        let old = [Some(std::mem::replace(&mut self.half[to], page.load(1))), self.full.as_mut().map(|f| std::mem::replace(&mut f[to], page.load(0)))];
        self.size[to] = vec2(page.w as f32, page.h as f32);
        self.hang(to);
        // The first special one is a plain texture that frees itself.
        if to != SPECIAL || !std::mem::replace(&mut self.plain, false) { for t in old.iter().flatten() { crate::pages::free(t) } }
    }

    /// Gives the materials a page that has changed.
    fn hang(&self, page: usize) {
        let full = self.full.as_ref().unwrap_or(&self.half);
        for (m, t) in self.sprite.iter().zip([full, &self.half]).chain([(&self.mask, &self.half)]) { m.set_texture(PAGES[page], t[page].weak_clone()) }
        let y = |i: usize| self.size[i].y;
        for m in &self.sprite {
            m.set_uniform("rows", vec4(y(0), y(TOWN), y(SPECIAL), y(UNITS + 4)));
            m.set_uniform("crew", vec4(y(UNITS), y(UNITS + 1), y(UNITS + 2), y(UNITS + 3)));
        }
    }

    /// Lays the buildings of some styles on a page of their own.
    fn assemble(&mut self, on: &[usize]) {
        let boxes = |f: &Frame| (f.w as u32, f.h as u32);
        let sizes: Vec<_> = on.iter().flat_map(|&p| self.pieces[p].own.iter().map(boxes)).collect();
        // Heights have half the size, so buildings lie at even places.
        let (spots, rows) = arrange(&sizes, ACROSS, 2);
        let rows = rows.next_multiple_of(4);
        let mut img = Image { width: ACROSS as u16, height: rows as u16, bytes: vec![0; (ACROSS * rows * 4) as usize] };
        let sizes: Vec<_> = on.iter().flat_map(|&p| self.pieces[p].plots.iter().map(|p| boxes(&p.1))).collect();
        let (beds, deep) = arrange(&sizes, ACROSS / 2, 2);
        let (mut high, mut shade, mut worn) = (vec![0; (ACROSS * rows / 4) as usize], vec![0; (ACROSS / 2 * deep) as usize], vec![0; (ACROSS / 2 * deep) as usize]);
        // Unpacking a picture takes the time; the few that wait to be laid down take the memory.
        let (pieces, next) = (&self.pieces, AtomicUsize::new(0));
        std::thread::scope(|s| {
            let (send, done) = mpsc::sync_channel(1);
            for _ in 0..std::thread::available_parallelism().map_or(1, |n| n.get().min(4)) {
                let (send, next) = (send.clone(), &next);
                s.spawn(move || while let Some(&i) = on.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let p = &pieces[i];
                    let mut img = open(&format!("{}.png", p.file));
                    premultiply(&mut img);
                    let more = [".height.png", ".plot.png"].map(|e| open(&format!("{}{e}", p.file)));
                    let burns: Vec<(Spr, Vec<fire::Hearth>)> = p.plots.iter().map(|p| p.0).map(|s| (s, fire::hearths(&img, p.own[s - p.first]))).collect();
                    let _ = send.send((i, img, more, burns));
                });
            }
            drop(send);
            for (i, from, [h, bed], burns) in done {
                let p = &pieces[i];
                let before = |n: fn(&Piece) -> usize| on.iter().take_while(|&&o| o != i).map(|&o| n(&pieces[o])).sum::<usize>();
                for (k, (f, &(x, y))) in p.own.iter().zip(&spots[before(|p| p.own.len())..]).enumerate() {
                    let (at, size) = ((f.x as usize, f.y as usize), (f.w as usize, f.h as usize));
                    copy::<4>(&from, 0, at, size, &mut img.bytes, ACROSS, (x, y));
                    copy::<1>(&h, 0, (at.0 / 2, at.1 / 2), (size.0.div_ceil(2), size.1.div_ceil(2)), &mut high, ACROSS / 2, (x / 2, y / 2));
                    self.frames[p.first + k] = Frame { x: x as f32, y: y as f32, ..*f };
                }
                for (&(s, f, tiles), &(x, y)) in p.plots.iter().zip(&beds[before(|p| p.plots.len())..]) {
                    let (at, size) = ((f.x as usize, f.y as usize), (f.w as usize, f.h as usize));
                    for (c, to) in [(0, &mut shade), (1, &mut worn)] { copy::<1>(&bed, c, at, size, to, ACROSS / 2, (x, y)) }
                    self.plots.insert(s, Plot { at: Frame { x: x as f32, y: y as f32, ..f }, tiles });
                }
                self.hearths.extend(burns.into_iter().map(|(s, h)| (s, h.into())));
            }
        });
        self.size[TOWN] = vec2(ACROSS as f32, rows as f32);
        self.half[TOWN] = smooth(&halve(&img));
        if let Some(f) = &mut self.full { f[TOWN] = smooth(&img) }
        self.hang(TOWN);
        let half = ACROSS as f32 / 2.0;
        let new = town::Ground::of(&high, vec2(half, rows as f32 / 2.0), &shade, &worn, vec2(half, deep as f32));
        std::mem::replace(&mut self.ground_art, new).free();
        for m in &self.sprite { m.set_texture("height", self.ground_art.height.weak_clone()) }
        self.mask.set_texture("shade", self.ground_art.shade.weak_clone());
        self.decal.set_texture("worn", self.ground_art.worn.weak_clone());
    }

    pub fn get(&self, name: &str) -> Spr { *self.names.get(name).unwrap_or(&self.white) }
    pub fn frame(&self, s: Spr) -> Frame { self.frames[s] }
    /// What to add to a mode of the sprite shader for the page a sprite lies on.
    pub fn page(&self, s: Spr) -> f32 { 100.0 * self.frames[s].page as f32 }
    /// The picture of one building. Towns grow out of huts: each house is rebuilt an age earlier or later than the next.
    /// `plot` tells them apart, see `view::plot`.
    pub fn building(&self, civ: usize, k: Kind, age: u8, plot: u32) -> Spr {
        let pick = { let h = plot.wrapping_mul(0x9E37_79B1); (h ^ h >> 15).wrapping_mul(0x2C1B_3C6D) >> 24 };
        let age = age.min(3);
        if k != Kind::House { return self.ages[civ][&k][age as usize] }
        let (huts, rest) = self.homes[civ].split_at(2);
        let (houses, manors) = rest.split_at(rest.len() - 2);
        // One house in four is still the old one in the end.
        let of = if age as u32 + (pick & 1) < 2 { huts } else if age == 3 && pick >> 4 & 3 != 0 { manors } else { houses };
        of[(pick >> 1) as usize % of.len()]
    }

    /// Starts batching sprites that will be drawn at about `scale` screen pixels per atlas pixel.
    pub fn begin(&mut self, scale: f32) {
        self.flush();
        self.pass = Pass::Sprites;
        self.unit = scale * UP;
        self.on_half = self.full.is_none() || scale * screen_dpi_scale() < 0.55;
    }
    pub fn begin_decals(&mut self) { self.flush(); self.pass = Pass::Decals }

    /// Starts a new shadow buffer; `mask`, `lay` and `soft` draw into it until `lay_shadows`. `scale` as in `begin`.
    pub fn begin_shadows(&mut self, scale: f32) {
        self.flush();
        self.pass = Pass::Shadows;
        let part = if self.low() { 1.0 / 3.0 } else { screen_dpi_scale() / 2.0 };
        let (sw, sh) = (screen_width(), screen_height());
        // Screen pixels from a point one tile up to where its sun ray meets the ground.
        let ray = vec2(0.80 * 90.51, 0.25 * 45.25 + UP) * scale;
        let more = if self.low() { Vec2::ZERO } else { ray * 4.0 };
        self.cover = vec2(sw, sh) / (vec2(sw, sh) + more);
        let (k, dpi) = (self.cover, screen_dpi_scale());
        for m in &self.sprite {
            m.set_uniform("sun", vec4(k.x / (sw * dpi), k.y / (sh * dpi), ray.x * k.x / sw, ray.y * k.y / sh));
            m.set_uniform("rim", 1.0 - k.y);
        }
        let (w, h) = (((sw + more.x) * part).ceil().max(1.0) as u32, ((sh + more.y) * part).ceil().max(1.0) as u32);
        if self.shadows.as_ref().map(|t| (t.texture.width() as u32, t.texture.height() as u32)) != Some((w, h)) {
            let t = render_target(w, h);
            for m in &self.sprite { m.set_texture("shades", t.texture.weak_clone()) }
            self.shadows = Some(t);
        }
        let q = unsafe { get_internal_gl() }.quad_context;
        q.begin_pass(Some(self.shadows.as_ref().unwrap().render_pass.raw_miniquad_id()), macroquad::miniquad::PassAction::clear_color(0.0, 0.0, 0.0, 0.0));
        q.end_render_pass();
    }
    /// Spreads the shadow buffer over the ground drawn so far.
    pub fn lay_shadows(&mut self) {
        self.flush();
        let Some(t) = &self.shadows else { return };
        self.shade.set_uniform("texel", vec2(1.0 / t.texture.width(), 1.0 / t.texture.height()));
        let (w, h) = (screen_width(), screen_height());
        gl_use_material(&self.shade);
        let gl = unsafe { get_internal_gl() }.quad_gl;
        gl.texture(Some(&t.texture));
        gl.draw_mode(DrawMode::Triangles);
        // Pictures drawn on the graphics card are stored upside down.
        gl.geometry(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].map(|(u, v)| Vertex::new(w * u, h * v, 0.0, u * self.cover.x, 1.0 - v * self.cover.y, WHITE)), &[0, 1, 2, 0, 2, 3]);
        gl_use_default_material();
    }

    /// The clock of everything that moves by itself in the sprite shader.
    pub fn set_time(&self, t: f32) { for m in &self.sprite { m.set_uniform("time", t) } }
    pub fn hearths(&self, s: Spr) -> Rc<[fire::Hearth]> { self.hearths.get(&s).cloned().unwrap_or_else(|| Rc::new([])) }

    pub fn push(&mut self, p: [Vec2; 4], uv: [Vec2; 4], c: Color, extra: [Vec4; 4]) {
        if self.verts.len() + 4 > 5900 { self.flush() }
        let c: [u8; 4] = c.into();
        let b = self.verts.len() as u16;
        for i in 0..4 { self.verts.push(Vertex { position: vec3(p[i].x, p[i].y, 0.0), uv: uv[i], color: c, normal: extra[i] }) }
        self.idx.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
        self.drawn += 1;
    }
    pub fn uv(&self, s: Spr, inset: f32, flip: bool) -> [Vec2; 4] {
        let f = self.frames[s];
        let size = self.size[f.page];
        let (mut u0, v0, mut u1, v1) = ((f.x + inset) / size.x, (f.y + inset) / size.y, (f.x + f.w - inset) / size.x, (f.y + f.h - inset) / size.y);
        if flip { std::mem::swap(&mut u0, &mut u1) }
        [vec2(u0, v0), vec2(u1, v0), vec2(u1, v1), vec2(u0, v1)]
    }
    #[allow(clippy::too_many_arguments)]
    fn quad(&mut self, p: [Vec2; 4], s: Spr, inset: f32, flip: bool, color: Color, light: f32, tint: f32) {
        self.push(p, self.uv(s, inset, flip), color, [vec4(light, tint + 100.0 * self.frames[s].page as f32, 0.0, 0.0); 4]);
    }

    /// Where a sprite lands on screen with its ground point at `at`.
    pub fn bounds(&self, s: Spr, at: Vec2, scale: f32, flip: bool) -> Rect {
        let f = self.frames[s];
        let ax = if flip { f.w - f.ax } else { f.ax };
        Rect::new(at.x - ax * scale, at.y - f.ay * scale, f.w * scale, f.h * scale)
    }
    /// Draws an interface sprite with its ground point at `at`.
    pub fn put(&mut self, s: Spr, at: Vec2, scale: f32, flip: bool, color: Color, light: f32) {
        self.quad(corners(self.bounds(s, at, scale, flip)), s, 0.0, flip, color, light, 0.0);
    }
    /// Draws a sprite standing in the world on ground of the given kind.
    #[allow(clippy::too_many_arguments)]
    pub fn stand(&mut self, s: Spr, at: Vec2, scale: f32, flip: bool, color: Color, light: f32, kind: f32) { self.stand_charred(s, at, scale, flip, color, light, kind, 0.0, 0.0) }
    /// The same, `charred` from 0 to 1 by fire, or leaning: `lean` is how far the head is to the right of the feet, as a share of the height.
    #[allow(clippy::too_many_arguments)]
    pub fn stand_charred(&mut self, s: Spr, at: Vec2, scale: f32, flip: bool, color: Color, light: f32, kind: f32, charred: f32, lean: f32) {
        let f = self.frames[s];
        // Plants are too deep for shade to fall on their flat pictures: it would streak.
        let side = if flip { 1.0 } else { 0.0 };
        let still = if f.page == 0 && !flip { 2.0 } else { side };
        let mode = 10.0 + kind + 10.0 * side + charred.min(1.0) * 0.45 + 100.0 * f.page as f32;
        let (k, light) = (scale / self.unit, light + 10.0 * self.snow);
        // Feet nearer to the viewer reach below the ground point.
        let (head, foot) = (f.ay * k, (f.ay - f.h) * k);
        let (over, under) = (lean * f.ay * scale, lean * (f.ay - f.h) * scale);
        let [a, b, c, d] = corners(self.bounds(s, at, scale, flip));
        self.push([a + vec2(over, 0.0), b + vec2(over, 0.0), c + vec2(under, 0.0), d + vec2(under, 0.0)], self.uv(s, 0.0, flip), color, [vec4(light, mode, head, if flip { -side } else { still }), vec4(light, mode, head, still), vec4(light, mode, foot, still), vec4(light, mode, foot, if flip { -side } else { still })]);
    }
    /// Any four-cornered part of a sprite in the world. `q` holds its corners in atlas pixels from the ground point, `to`
    /// where they land on screen, `foot` how near each is to the ground, 1 being on it and 0 a fifth of a tile above.
    #[allow(clippy::too_many_arguments)]
    pub fn piece(&mut self, s: Spr, q: [Vec2; 4], to: [Vec2; 4], color: Color, light: f32, kind: f32, foot: [f32; 4]) { self.part_built(s, q, to, color, light, kind, foot, None) }
    /// The same of a wall still being built: how many tiles high it stands, and whether it is of stakes.
    #[allow(clippy::too_many_arguments)]
    pub fn part_built(&mut self, s: Spr, q: [Vec2; 4], to: [Vec2; 4], color: Color, light: f32, kind: f32, foot: [f32; 4], built: Option<(f32, bool)>) {
        let f = self.frames[s];
        let uv = q.map(|q| (vec2(f.x + f.ax, f.y + f.ay) + q) / self.size[f.page]);
        let (state, stakes) = built.map_or((0.0, 0.0), |(h, stakes)| (0.5 + (h / 5.0).clamp(0.0, 1.0) * 0.48, stakes as u8 as f32 * 0.5));
        let (mode, light) = (10.0 + kind + state + self.page(s), light + 10.0 * self.snow);
        self.push(to, uv, color, foot.map(|h| vec4(light, mode, (1.0 - h) * 0.2, stakes)));
    }
    /// Four corners with everything about them given, for `Relief::draw`.
    pub fn mesh(&mut self, q: [(Vec2, Vec2, Color, Vec4); 4]) { 
        if self.verts.len() + 4 > 5900 { self.flush() }
        let b = self.verts.len() as u16;
        for (p, uv, c, e) in q { self.verts.push(Vertex { position: vec3(p.x, p.y, 0.0), uv, color: c.into(), normal: e }) }
        self.idx.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
        self.drawn += 1;
    }
    /// Plain colour, different at every corner.
    pub fn veil(&mut self, q: [(Vec2, Color); 4]) {
        let (uv, page) = (self.uv(self.white, 3.0, false)[0], self.frames[self.white].page as f32);
        self.mesh(q.map(|(p, c)| (p, uv, c, vec4(1.0, 1.0 + 100.0 * page, 0.0, 0.0))));
    }
    /// The part of a unit, drawn at `u`, that the building drawn at `b` covers, as an outline.
    pub fn silhouette(&mut self, unit: Spr, u: Rect, block: Spr, b: Rect, color: Color) {
        let Some(r) = u.intersect(b) else { return };
        let (uu, bu) = (self.uv(unit, 0.0, false), self.uv(block, 0.0, false));
        let at = |q: &[Vec2; 4], o: Rect, p: Vec2| vec2(q[0].x + (q[1].x - q[0].x) * (p.x - o.x) / o.w, q[0].y + (q[2].y - q[0].y) * (p.y - o.y) / o.h);
        // The block may lie among the buildings or in the common atlas.
        let (p, mode) = (corners(r), 2.0 + 0.3 * self.frames[block].page as f32 + self.page(unit));
        self.push(p, p.map(|p| at(&uu, u, p)), color, p.map(|p| { let v = at(&bu, b, p); vec4(1.0, mode, v.x, v.y) }));
    }
    /// A soft round puff; `solid` 0 only adds light, 1 covers like smoke.
    pub fn puff(&mut self, at: Vec2, rx: f32, ry: f32, c: Color, solid: f32) {
        self.push(corners(Rect::new(at.x - rx, at.y - ry, rx * 2.0, ry * 2.0)), self.uv(self.white, 3.0, false), c, LOCAL.map(|q| vec4(solid, 3.0, q.x, q.y)));
    }
    /// A sprite's outline laid on the ground, into the shadow buffer. `high` says how many tiles above the ground each corner
    /// of what throws it is.
    pub fn mask(&mut self, p: [Vec2; 4], s: Spr, flip: bool, a: f32, high: [f32; 4]) {
        let inset = if s == self.white { 3.0 } else { 0.0 };
        self.push(p, self.uv(s, inset, flip), Color::new(a, 0.0, 0.0, 1.0), high.map(|h| vec4(0.0, self.frames[s].page as f32, h, h)));
    }
    /// Contact shade, into the shadow buffer and before anything else there: round at 2, square at 6 and more.
    pub fn soft(&mut self, p: [Vec2; 4], round: f32, core: f32, a: f32) {
        self.push(p, [Vec2::ZERO; 4], Color::new(0.0, a * 0.8, 0.0, 1.0), LOCAL.map(|q| vec4(round, q.x, q.y, core)));
    }
    /// A worn patch of ground; `uv` places the earth texture.
    pub fn patch(&mut self, p: [Vec2; 4], uv: [Vec2; 4], round: f32, c: Color, light: f32) { self.push(p, uv, c, LOCAL.map(|q| vec4(q.x, q.y, round, light))) }
    pub fn low(&self) -> bool { self.full.is_none() }
    /// A falling building: it slides into the ground it stood on. `down` tells for every place across it, 0 to 1, how much of
    /// it is gone; `half` is half the width of its plan on screen. What has sunk is cut along the two near edges.
    #[allow(clippy::too_many_arguments)]
    pub fn sink(&mut self, s: Spr, at: Vec2, scale: f32, half: f32, down: impl Fn(f32) -> f32, color: Color, light: f32) {
        const N: usize = 6;
        let (b, uv) = (self.bounds(s, at, scale, false), self.uv(s, 0.0, false));
        let e = [vec4(light, 11.0 + 0.45 * 0.9 + self.page(s), 1.0, 0.0); 4];
        // At a place on screen: the upper edge, the lower edge, and where the picture is cut there.
        let edge = |x: f32| {
            let top = b.y + b.h * down((x - b.x) / b.w);
            let end = (at.y + (half - (x - at.x).abs()) / 2.0).clamp(top, top + b.h);
            (top, end, uv[0].x + (uv[1].x - uv[0].x) * (x - b.x) / b.w, uv[0].y + (uv[2].y - uv[0].y) * (end - top) / b.h)
        };
        for (l, r) in [(b.x, at.x), (at.x, b.x + b.w)] {
            for i in 0..N {
                let (x0, x1) = (l + (r - l) * i as f32 / N as f32, l + (r - l) * (i + 1) as f32 / N as f32);
                let ((t0, e0, u0, v0), (t1, e1, u1, v1)) = (edge(x0), edge(x1));
                if e0 - t0 < 0.5 && e1 - t1 < 0.5 { continue }
                self.push([vec2(x0, t0), vec2(x1, t1), vec2(x1, e1), vec2(x0, e0)], [vec2(u0, uv[0].y), vec2(u1, uv[0].y), vec2(u1, v1), vec2(u0, v0)], color, e);
            }
        }
    }
    /// Fits a sprite inside a rectangle, for icons.
    pub fn icon(&mut self, s: Spr, r: Rect, color: Color, light: f32) {
        let f = self.frames[s];
        let k = (r.w / f.w).min(r.h / f.h);
        let (w, h) = (f.w * k, f.h * k);
        let (x, y) = (r.x + (r.w - w) / 2.0, r.y + (r.h - h) / 2.0);
        self.quad([vec2(x, y), vec2(x + w, y), vec2(x + w, y + h), vec2(x, y + h)], s, 0.0, false, color, light, 0.0);
    }
    /// The same for small squares: of somebody who stands, only the upper part, larger.
    pub fn bust(&mut self, s: Spr, r: Rect, color: Color, light: f32) {
        let f = self.frames[s];
        if f.h < f.w * 1.15 { return self.icon(s, r, color, light) }
        let (high, wide) = (f.h * 0.62, f.w.min(f.h * 0.62 * r.w / r.h));
        let (k, size) = (r.h / high, self.size[f.page]);
        let (x, u) = (r.x + (r.w - wide * k) / 2.0, f.x + (f.w - wide) / 2.0);
        let uv = corners(Rect::new(u / size.x, f.y / size.y, wide / size.x, high / size.y));
        self.push(corners(Rect::new(x, r.y, wide * k, r.h)), uv, color, [vec4(light, 100.0 * f.page as f32, 0.0, 0.0); 4]);
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        self.quad([vec2(x, y), vec2(x + w, y), vec2(x + w, y + h), vec2(x, y + h)], self.white, 3.0, false, c, 1.0, 1.0);
    }
    pub fn poly(&mut self, p: [Vec2; 4], c: Color) { self.quad(p, self.white, 3.0, false, c, 1.0, 1.0) }
    pub fn line(&mut self, a: Vec2, b: Vec2, w: f32, c: Color) {
        let n = (b - a).normalize_or_zero().perp() * w * 0.5;
        self.poly([a + n, b + n, b - n, a - n], c);
    }
    pub fn frame_rect(&mut self, r: Rect, w: f32, c: Color) {
        self.rect(r.x, r.y, r.w, w, c);
        self.rect(r.x, r.y + r.h - w, r.w, w, c);
        self.rect(r.x, r.y + w, w, r.h - 2.0 * w, c);
        self.rect(r.x + r.w - w, r.y + w, w, r.h - 2.0 * w, c);
    }
    /// Circle lying on the ground.
    pub fn ring(&mut self, at: Vec2, r: f32, w: f32, c: Color) {
        let n = if r > 40.0 { 32 } else { 16 };
        let p = |i: usize| { let a = i as f32 / n as f32 * std::f32::consts::TAU; at + vec2(a.cos() * r, a.sin() * r * 0.5) };
        for i in 0..n { self.line(p(i), p(i + 1), w, c) }
    }

    pub fn flush(&mut self) {
        if self.verts.is_empty() { return }
        let (tex, material) = match self.pass {
            Pass::Sprites => (if self.on_half { &self.half[0] } else { &self.full.as_ref().unwrap_or(&self.half)[0] }, &self.sprite[self.on_half as usize]),
            Pass::Shadows => (&self.half[0], &self.mask),
            Pass::Decals => (&self.earth, &self.decal),
        };
        if self.pass == Pass::Shadows { for v in &mut self.verts { v.position.x *= self.cover.x; v.position.y *= self.cover.y } }
        gl_use_material(material);
        let gl = unsafe { get_internal_gl() }.quad_gl;
        if self.pass == Pass::Shadows { gl.render_pass(self.shadows.as_ref().map(|t| t.render_pass.raw_miniquad_id())) }
        gl.texture(Some(tex));
        gl.draw_mode(DrawMode::Triangles);
        gl.geometry(&self.verts, &self.idx);
        gl.render_pass(None);
        gl_use_default_material();
        self.verts.clear();
        self.idx.clear();
    }

    /// Text is held back until the layer ends, so words do not split the sprite batch.
    pub fn text(&mut self, s: &str, x: f32, y: f32, size: f32, c: Color, title: bool) -> f32 {
        let s = tr(s);
        let w = self.width(&raw(&s), size, title);
        self.texts.push((s.into_owned(), x, y, size, c, title));
        w
    }
    /// Draws everything queued so far; what follows goes on top.
    pub fn layer(&mut self) {
        self.flush();
        for title in [false, true] {
            for (s, x, y, size, c, _) in self.texts.iter().filter(|t| t.5 == title) {
                let font = if title { &self.title } else { &self.body };
                draw_text_ex(s, *x, *y, TextParams { font: Some(font), font_size: size.round().max(6.0) as u16, color: *c, ..Default::default() });
            }
        }
        self.texts.clear();
    }
    pub fn width(&self, s: &str, size: f32, title: bool) -> f32 {
        measure_text(&tr(s), Some(if title { &self.title } else { &self.body }), size.round().max(6.0) as u16, 1.0).width
    }
}

/// Every people has a picture of each building it can put up, and of those that change, one for every age.
#[test]
fn every_people_has_all_its_buildings() {
    let names: std::collections::HashSet<String> = std::fs::read_dir(asset_dir().join("town")).unwrap().map(|f| f.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "txt"))
        .flat_map(|p| std::fs::read_to_string(p).unwrap().lines().filter_map(|l| l.split(' ').next().map(String::from)).collect::<Vec<_>>()).collect();
    for (i, c) in CIVS.iter().enumerate() {
        let has = |b: &str| names.contains(&format!("{}_{b}", c.name.to_lowercase())) || names.contains(&format!("{}_{b}", style(c)));
        let drawn = |k: &Kind| civ_has(i, *k) && !matches!(k, Kind::Wall | Kind::Gate | Kind::Palisade | Kind::PalisadeGate | Kind::Farm | Kind::Camp) && !sim::OWN.iter().any(|o| o.civ == i && o.kind == *k);
        let bare: Vec<&str> = sim::ALL[Kind::TownCenter as usize..].iter().filter(|k| drawn(k)).map(|k| building(*k)).filter(|b| !has(b)).collect();
        assert!(bare.is_empty(), "{} has no picture of {bare:?}", c.name);
        let changing = ["town_center0", "town_center1", "town_center3", "barracks0", "castle3", "manor0", "manor1"].map(String::from).into_iter().chain(["barracks", "archery_range", "stable", "blacksmith", "market", "dock", "mill"].iter().flat_map(|b| [format!("{b}1"), format!("{b}3")])).chain(["siege_workshop3", "monastery3", "university3"].map(String::from));
        let still: Vec<String> = changing.filter(|b| !has(b)).collect();
        assert!(still.is_empty(), "{} lacks {still:?}", c.name);
    }
}

/// Every unit has its sheet, and every sheet the movements its unit makes.
#[test]
fn every_unit_has_its_movements() {
    let (mut frames, mut units, mut names) = (vec![], HashMap::new(), HashMap::new());
    let text = |f: &str| std::fs::read_to_string(asset_dir().join(f)).unwrap();
    read_names(&text("atlas.txt"), 0, &mut frames, &mut names);
    for i in 0..PAGES.len() - UNITS { if let Ok(t) = std::fs::read_to_string(asset_dir().join(format!("units{i}.txt"))) { units.extend(read_units(&t, UNITS + i, &mut frames)) } }
    for f in std::fs::read_dir(asset_dir().join("units")).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).filter(|f| f.ends_with(".txt")) {
        let (name, text) = (f.strip_suffix(".txt").unwrap(), text(&format!("units/{f}")));
        assert!(names.contains_key(&format!("face/{name}")), "no picture of {name} for its button");
        if text.contains("\nunit ") { units.extend(read_units(&text, SPECIAL, &mut frames)) } else { read_names(&text, SPECIAL, &mut frames, &mut names); assert!((0..8).all(|d| names.contains_key(&format!("{name}/{d}")))) }
    }
    units.remove("");
    let kinds = sim::ALL.iter().filter(|k| !k.is_building() && !k.is_ship()).map(|&k| sheet(k));
    for k in sim::ALL.iter().filter(|k| k.is_ship()) { assert!(names.contains_key(&format!("{}/0", sheet(*k))), "no pictures of the {}", k.name()) }
    for k in sim::ALL {
        let at = |i: usize| steps(k).iter().position(|s| s.0 == i);
        for s in steps(k) { assert!(TECHS[s.0].req.and_then(|r| at(r as usize)).is_none_or(|before| before > at(s.0).unwrap()), "{} is hidden by the step before it", s.1) }
    }
    // A step in a unit's line shows the unit, every other technology a painting that no other has.
    let steps_of = |i: usize| i == ELITE || line(i).is_some_and(|k| steps(k).iter().any(|s| s.0 == i));
    let bare: Vec<&str> = (0..TECHS.len()).filter(|&i| !steps_of(i) && !names.contains_key(&painting(i))).map(|i| TECHS[i].name).collect();
    assert!(bare.is_empty(), "no painting of {bare:?}");
    // The steps of common lines, and the elite of every people that fights on land.
    let better: Vec<_> = sim::ALL.iter().flat_map(|&k| steps(k)).collect();
    assert_eq!(better.len(), 29 + sim::ALL.iter().filter(|k| BASE[**k as usize].class & sim::class::UNIQ != 0 && !k.is_ship()).count(), "{better:?}");
    assert_eq!((sheet_at(Kind::Militia, 0.into()), sheet_at(Kind::Militia, (1 << 29 | 1 << 30).into()), sheet_at(Kind::Samurai, (1 << ELITE).into())), ("militia", "long_swordsman", "elite_samurai"));
    for name in kinds.chain(["villager_f", "captive_m", "captive_f"]) { assert!(units.contains_key(name), "no sheet for {name}") }
    for (name, u) in &units {
        let name = name.as_str();
        let folk = name.starts_with("villager") || name.starts_with("captive");
        let need: &[Clip] = if folk { &[Clip::Attack, Clip::Ore, Clip::Chop, Clip::Mine, Clip::Farm, Clip::Build, Clip::Forage] } else if let Some(b) = sim::ALL.iter().find(|k| sheet(**k) == name).and_then(|k| k.beast()) { if b.way == sim::Way::Herd { &[] } else if b.way == sim::Way::Flees { &[Clip::Run] } else { &[Clip::Attack] } } else if name == "trade_cart" { &[Clip::Ore] } else if name == "king" { &[] } else { &[Clip::Attack] };
        if folk { for c in if name.starts_with("villager") { [Clip::Sow, Clip::Cheer] } else { [Clip::Yield; 2] } { assert!(u.clips[c as usize].1 > 0, "{name} has no {c:?}") } }
        for c in need.iter().chain(&[Clip::Idle, Clip::Walk, Clip::Die]) { assert!(u.clips[*c as usize].1 > 0, "{name} has no {c:?}") }
        assert!(u.stride > 0.1 && u.scale > 0.5 && u.at(15, Clip::Die, 99) < frames.len() && u.clips[Clip::Walk as usize].2 == 16, "{name}: {u:?}");
    }
    assert!(frames.iter().all(|f| f.page < PAGES.len() && f.x + f.w <= ACROSS as f32 && f.y + f.h <= 16384.0));
}

/// Two peoples have all their looks at full size. Of eight, only improved ones may lie there at half.
#[test]
fn the_largest_match_fits_on_the_pages() {
    let kinds = || sim::ALL.into_iter().filter(|k| !k.is_building());
    let mut names: Vec<&str> = kinds().flat_map(|k| [sheet(k)].into_iter().chain(steps(k).iter().map(|s| s.1))).filter(|n| painted("units", n)).collect();
    names.sort_unstable();
    names.dedup();
    let sheets: Vec<(&str, (usize, usize))> = names.into_iter().map(|n| {
        let text = std::fs::read_to_string(asset_dir().join(format!("units/{n}.txt"))).unwrap();
        let (w, h) = text.lines().next().unwrap().strip_prefix("page ").unwrap().split_once(' ').unwrap();
        (n, (w.parse().unwrap(), h.parse().unwrap()))
    }).collect();
    let (mut seed, mut most) = (7u32, 0);
    for round in 0..120 {
        let n = if round % 2 == 0 { 2 } else { 8 };
        let mut civs: Vec<usize> = (0..CIVS.len()).collect();
        for i in 0..n { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); civs.swap(i, i + (seed >> 8) as usize % (CIVS.len() - i)) }
        let civs = &civs[..n];
        let wild = sim::beasts::fauna(sim::lands::MAP_KINDS[round % sim::lands::MAP_KINDS.len()]).kinds();
        let own = |k: Kind| civs.iter().any(|&c| civ_has(c, k));
        let wanted = |name: &str| kinds().any(|k| sheet(k) == name && if k.beast().is_some() { wild.contains(&k) } else { own(k) } || steps(k).iter().any(|s| s.1 == name && civs.iter().any(|&c| civ_has(c, k) && civ_tech(c, s.0))));
        let units: Vec<usize> = (0..sheets.len()).filter(|&i| wanted(sheets[i].0)).collect();
        let pages = share(&sheets, &units, &Default::default());
        assert_eq!(pages.iter().flatten().count(), units.len());
        let small: Vec<&str> = pages.iter().flatten().filter(|s| s.1).map(|s| sheets[s.0].0).collect();
        assert!(n == 8 || small.is_empty(), "{civs:?}: {small:?}");
        assert!(small.iter().all(|s| kinds().any(|k| !k.is_ship() && steps(k).iter().any(|t| t.1 == *s))), "{civs:?}: {small:?}");
        most = most.max(small.len());
    }
    println!("at most {most} looks at half their size");
}
