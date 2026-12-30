//! Sprites, fonts and the sprite batch. Everything drawn from the atlas shares one material, so a frame
//! with thousands of sprites costs only a handful of draw calls.
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation, FilterMode as Filter, MipmapFilterMode, PipelineParams, TextureWrap, UniformDesc, UniformType};
use macroquad::{models::Vertex, prelude::*};
use crate::{fire, motion::{Clip, CLIPS}, town::{self, Plot, UP}, water};
use sim::{Kind, CIVS};
use std::{collections::HashMap, path::PathBuf, rc::Rc};

pub const TEAM: [Color; 8] = [
    Color::new(0.16, 0.36, 0.95, 1.0), Color::new(0.88, 0.12, 0.10, 1.0), Color::new(0.10, 0.68, 0.18, 1.0), Color::new(0.96, 0.82, 0.12, 1.0),
    Color::new(0.10, 0.78, 0.80, 1.0), Color::new(0.68, 0.22, 0.80, 1.0), Color::new(0.62, 0.62, 0.64, 1.0), Color::new(0.98, 0.52, 0.08, 1.0),
];

/// `page` is the texture it lies on: 0 the common atlas, then the units' own.
#[derive(Clone, Copy, Default)]
pub struct Frame { pub x: f32, pub y: f32, pub w: f32, pub h: f32, pub ax: f32, pub ay: f32, pub page: usize }

/// Index into `Art::frames`; looking names up once keeps strings out of the frame loop.
pub type Spr = usize;

/// Textures of the common atlas, of the buildings and of the units.
const PAGES: [(&str, &str); 4] = [("atlas.png", "Texture"), ("town.png", "town"), ("units0.png", "units0"), ("units1.png", "units1")];

/// The movements of a unit in 8 directions: for each direction in turn, all frames of all clips.
#[derive(Default, Debug)]
pub struct UnitArt {
    first: Spr,
    cols: usize,
    /// First column and number of frames, by `Clip`; an absent clip has none.
    clips: [(usize, usize); CLIPS.len()],
    /// Tiles covered in one cycle of the walk.
    pub stride: f32,
    /// From atlas pixels to the 128 pixels a tile has in the common atlas.
    pub scale: f32,
}
impl UnitArt {
    pub fn len(&self, c: Clip) -> usize { self.clips[c as usize].1.max(1) }
    pub fn at(&self, dir: i32, c: Clip, i: usize) -> Spr { self.first + (dir & 7) as usize * self.cols + self.clips[c as usize].0 + i.min(self.len(c) - 1) }
}

/// Reads the index `spritegen pack` writes; frames are added to `frames`.
fn read_units(text: &str, frames: &mut Vec<Frame>) -> HashMap<String, UnitArt> {
    let (mut units, mut now) = (HashMap::new(), (String::new(), UnitArt::default()));
    for l in text.lines() {
        let p: Vec<&str> = l.split_whitespace().collect();
        match p[..] {
            ["unit", name] => {
                let done = std::mem::replace(&mut now, (name.into(), UnitArt { first: frames.len(), ..Default::default() }));
                units.insert(done.0, done.1);
            }
            ["clip", name, n] => if let Some((_, c)) = CLIPS.iter().find(|c| c.0 == name) { let n = n.parse().unwrap_or(0); now.1.clips[*c as usize] = (now.1.cols, n); now.1.cols += n },
            ["stride", v] => now.1.stride = v.parse().unwrap_or(1.0),
            ["scale", v] => now.1.scale = v.parse().unwrap_or(1.0),
            _ => if let [page, x, y, w, h, ax, ay] = p.iter().filter_map(|v| v.parse().ok()).collect::<Vec<f32>>()[..] { frames.push(Frame { x, y, w, h, ax, ay, page: page as usize + 2 }) },
        }
    }
    units.insert(now.0, now.1);
    units
}

/// What the batch is being collected for.
#[derive(Clone, Copy, PartialEq)]
enum Pass { Sprites, Shadows, Decals }

pub struct Art {
    frames: Vec<Frame>,
    names: HashMap<String, Spr>,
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
    pub ships: HashMap<&'static str, [(Spr, Option<Spr>); 8]>,
    /// By civ, then building kind, as it looks in the later ages.
    pub buildings: Vec<HashMap<Kind, Spr>>,
    /// By civ: the first town centre and barracks, two huts, and the houses that follow them.
    looks: Vec<Vec<Spr>>,
    pub trees: [Spr; 9],
    /// Wheat from young to ripe, then stubble.
    pub crops: [Spr; 6],
    pub fish: [Spr; 3],
    pub game: [Spr; 3],
    pub white: Spr,
    pub body: Font,
    pub title: Font,
    // Batch
    verts: Vec<Vertex>,
    idx: Vec<u16>,
    texts: Vec<(String, f32, f32, f32, Color, bool)>,
    on_half: bool,
    pub drawn: usize,
}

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
uniform sampler2D Texture; uniform sampler2D town; uniform sampler2D units0; uniform sampler2D units1;
vec4 page(float p, vec2 at) { return p < 0.5 ? texture2D(Texture, at) : p < 1.5 ? texture2D(town, at) : p < 2.5 ? texture2D(units0, at) : texture2D(units1, at); }";

/// Colours are premultiplied. extra.x is brightness, extra.y the mode, plus 100 for each page:
/// 0 interface sprite; 1 plain tint; 2 outline of a hidden unit, where extra.zw is a second atlas position that must be covered too, among the buildings if the mode is 2.3;
/// 3 soft round puff over extra.zw, adding light when extra.x is 0; 4 flame, extra.x of the way to the frame at uv + extra.zw;
/// 5 smoke worn thin by extra.x; 6 and 7 foam, see `water::FOAM`; 8 a sprite in the water, extra.z below its surface,
/// extra.w along it, mirrored if extra.x is negative; 9 its reflection. Modes 8 and up add 0.45 x scorching. 10 and up a sprite in the world: the ground kind
/// under it (see `ground_kind`), plus 10 if mirrored, extra.z the height in tiles, extra.w sideways, or 2 for what takes no shade; from 14 on a building,
/// see `town::Part`, extra.zw its place relative to the middle of the plan.
const SPRITE: &str = "
varying vec2 uv; varying vec4 color; varying vec4 extra;
uniform sampler2D effects; uniform float time;
vec3 noise(vec2 p) { return texture2D(effects, vec2(0.0, 0.875) + (fract(p) * 0.984 + 0.008) * 0.125).rgb; }
float lace(vec2 p) { return texture2D(effects, vec2(0.125, 0.875) + (fract(p) * 0.984 + 0.008) * 0.125).r; }
FOAM BURN SHADED
void main() {
    float p = floor(extra.y * 0.01 + 0.001);
    float mode = extra.y - 100.0 * p;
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
    vec2 at = uv;
    // Ripples pull a reflection from side to side, more the farther it is from the waterline.
    if (mode > 8.5 && mode < 9.5) at.x += TEXEL.x * min(extra.z * 0.05, 1.0) * sin(extra.z * 0.42 - time * 2.6 + extra.w * 0.06);
    vec4 t = page(p, at);
    if (mode > 1.5 && mode < 2.5) {
        float inner = min(min(page(p, uv + vec2(TEXEL.x, 0.0)).a, page(p, uv - vec2(TEXEL.x, 0.0)).a),
            min(page(p, uv + vec2(0.0, TEXEL.y)).a, page(p, uv - vec2(0.0, TEXEL.y)).a));
        float a = t.a * page(step(2.2, mode), extra.zw).a * mix(1.0, 0.24, inner) * color.a;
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
        if (charred > 0.01) c = scorch(c, uv, charred, extra.z * 0.03);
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
            if (kind > 4.5 && kind < 6.5) {
                // The near fence of a yard is a layer of its own.
                vec2 q = vec2(extra.z, extra.w + z * 1.732) * 0.7071;
                if ((max(q.x + q.y, q.y - q.x) > 1.22) != (kind > 5.5)) { gl_FragColor = vec4(0.0); return; }
            }
            if (charred > 0.01) c = scorch(c, uv, charred, 1.0 - z * 4.0);
            float shade = dark(z, 0.15);
            if (shade > 0.0) {
                // Heights that fall to the right are sides the sun never reached: they are painted dark already.
                float lean = tall(uv + vec2(TEXEL.x * 1.6, 0.0)) - tall(uv - vec2(TEXEL.x * 1.6, 0.0));
                c *= mix(vec3(1.0), DUSK, shade * (1.0 - 0.75 * smoothstep(0.015, 0.045, -lean)));
            }
            c = grade(c * 1.06);
            if (kind > 6.5) { vec4 w = dip(c, t.a, (0.10 - z) * 78.4, extra.z * 90.5); gl_FragColor = vec4(w.rgb * extra.x, 1.0) * w.a * color.a; return; }
            gl_FragColor = vec4(c * extra.x, 1.0) * t.a * color.a;
            return;
        }
        if (charred > 0.01) c = scorch(c, uv, charred, 1.0 - extra.z * 4.0);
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
    gl_FragColor = vec4(c * extra.x, t.a) * color.a;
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
    // Broad patches, tens of tiles wide, vary colour and hide the repeat of the tiles.
#ifdef LIGHT
    float broad = texture2D(dirt, uv * size / 97.0).g;
    vec3 g = texture2D(Texture, p).rgb;
#else
    float broad = texture2D(dirt, uv * size / 97.0).g * 0.6 + texture2D(sand, uv.yx * size / 41.0 + 0.3).g * 0.4;
    vec3 g = mix(texture2D(Texture, p).rgb, texture2D(Texture, vec2(p.y - p.x, p.x + p.y) * 0.31).rgb, 0.42);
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
    if (e.r > 0.02) c = lay(c, texture2D(forest, p * 1.2).rgb * vec3(1.34, 1.62, 1.62), e.r, 1.25);
    if (w.r > 0.02) c = lay(c, mix(vec3(0.634, 0.523, 0.376), texture2D(dirt, p).rgb, 0.7) * vec3(0.98, 1.00, 1.08), w.r, 0.80);
    if (e.b > 0.02) c = lay(c, texture2D(pave, p * 1.6).rgb * vec3(1.25, 1.34, 1.36), e.b, 0.68);
    if (w.g > 0.02) c = lay(c, texture2D(sand, p).rgb * vec3(0.95, 0.92, 0.86), w.g + (0.41 - g.g) * 1.1 * w.g, 0.60);
    // The furrows fray where a field ends, and dry and damp patches run through it.
    if (w.a > 0.02) c = lay(c, texture2D(farm, uv * size / 3.0).rgb * mix(vec3(1.04, 1.06, 1.42), vec3(1.20, 1.18, 1.62), patchy), w.a + (broad - 0.5) * 0.7 * (1.0 - w.a), 1.1);
    if (w.b > 0.01) c = sea(c, uv * size, w.b, broad, smoothstep(0.3, 0.55, w.g));
    // Ground under trees and beside walls gets less sky.
    c *= mix(vec3(1.0), vec3(0.66, 0.70, 0.80), e.a);
    gl_FragColor = vec4(grade(c * color.rgb * 1.3) * texture2D(fog, uv).r, 1.0);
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

fn tiled(name: &str, low: bool) -> Texture2D {
    let bytes = std::fs::read(asset_dir().join(name)).expect(name);
    let img = Image::from_file_with_format(&bytes, None).expect(name);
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
fn halve(img: &Image) -> Image {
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

const LOCAL: [Vec2; 4] = [vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0)];
pub fn corners(r: Rect) -> [Vec2; 4] { [vec2(r.x, r.y), vec2(r.x + r.w, r.y), vec2(r.x + r.w, r.y + r.h), vec2(r.x, r.y + r.h)] }

pub fn sheet(k: Kind) -> &'static str {
    use Kind::*;
    match k {
        Villager => "villager_m", Militia => "militia", Spearman => "spearman", Archer => "archer", Skirmisher => "skirmisher", Scout => "scout",
        Knight => "knight", Camel => "camel", HorseArcher => "horse_archer", Ram => "ram", Mangonel => "mangonel", Trebuchet => "trebuchet",
        Longbowman => "longbowman", AxeThrower => "axe_thrower", Cataphract => "cataphract", Mangudai => "mangudai", Berserk => "berserk",
        Mameluke => "mameluke", Samurai => "samurai", Repeater => "repeater", Monk => "monk", Sheep => "sheep", Cow => "cow",
        FishingShip => "fishing", Galley => "galley", FireShip => "fire", _ => "demolition",
    }
}

fn building(k: Kind) -> &'static str {
    use Kind::*;
    match k {
        TownCenter => "town_center", House => "house0", Mill => "mill", LumberCamp => "lumber_camp", MiningCamp => "mining_camp", Barracks => "barracks",
        ArcheryRange => "archery_range", Stable => "stable", SiegeWorkshop => "siege_workshop", Blacksmith => "blacksmith", Market => "market",
        Monastery => "monastery", Pasture => "pasture", Dock => "dock", Tower => "tower", Castle => "castle", Palisade => "palisade", Wall => "wall",
        Gate => "gate", PalisadeGate => "palisade_gate", _ => "foundation",
    }
}

impl Art {
    /// `low` keeps only the half-size sprites: a quarter of the graphics memory.
    pub fn load(low: bool) -> Art {
        let dir = asset_dir();
        let (mut frames, mut names) = (vec![], HashMap::new());
        for (page, list) in ["atlas.txt", "town.txt"].into_iter().enumerate() {
            for l in std::fs::read_to_string(dir.join(list)).expect(list).lines() {
                let mut p = l.split_whitespace();
                let name = p.next().unwrap_or_default().to_string();
                let v: Vec<f32> = p.filter_map(|s| s.parse().ok()).collect();
                if let [x, y, w, h, ax, ay] = v[..] { names.insert(name, frames.len()); frames.push(Frame { x, y, w, h, ax, ay, page }) }
            }
        }
        let plots = std::fs::read_to_string(dir.join("plot.txt")).expect("plot.txt").lines().filter_map(|l| {
            let (name, v) = l.split_once(' ')?;
            let [x, y, w, h, ax, ay, tiles] = v.split(' ').filter_map(|v| v.parse().ok()).collect::<Vec<f32>>()[..] else { return None };
            Some((*names.get(name)?, Plot { at: Frame { x, y, w, h, ax, ay, page: 0 }, tiles }))
        }).collect();
        let get = |n: &str| *names.get(n).unwrap_or(&names["foundation"]);
        let ships = ["fishing", "galley", "fire", "demolition"].into_iter().map(|s| (s, std::array::from_fn(|d| (get(&format!("{s}/{d}")), names.get(&format!("{s}/{d}/oars")).copied())))).collect();
        let of = |c: &sim::Civ, b: &str| names.get(&format!("{}_{b}", c.name.to_lowercase())).or_else(|| names.get(&format!("{}_{b}", c.set))).copied().unwrap_or_else(|| get(b));
        let looks: Vec<Vec<Spr>> = CIVS.iter().map(|c| ["town_center0", "barracks0", "hut0", "hut1", "house0", "house1"].into_iter().map(|b| of(c, b)).chain(names.get(&format!("{}_house2", c.set)).copied()).collect()).collect();
        let buildings: Vec<HashMap<Kind, Spr>> = CIVS.iter().map(|c| sim::ALL[Kind::TownCenter as usize..].iter().map(|&k| (k, of(c, building(k)))).collect()).collect();
        let (mut half, mut full, mut size) = (vec![], vec![], vec![]);
        let mut hearths = HashMap::new();
        // One at a time, so that a small machine never holds all of them unpacked.
        for (page, (name, _)) in PAGES.into_iter().enumerate() {
            let bytes = std::fs::read(dir.join(name)).expect(name);
            let mut img = Image::from_file_with_format(&bytes, None).expect(name);
            premultiply(&mut img);
            for &s in buildings.iter().flatten().filter(|(k, _)| !k.is_wall() && **k != Kind::Farm).map(|b| b.1).chain(looks.iter().flatten()) {
                if frames[s].page == page { hearths.entry(s).or_insert_with(|| fire::hearths(&img, frames[s]).into()); }
            }
            size.push(vec2(img.width as f32, img.height as f32));
            half.push(Texture2D::from_image(&halve(&img)));
            if !low { full.push(Texture2D::from_image(&img)) }
        }
        for t in full.iter().chain(&half) { t.set_filter(FilterMode::Linear) }
        let full = (!low).then_some(full);
        let units = read_units(&std::fs::read_to_string(dir.join("units.txt")).expect("units.txt"), &mut frames);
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
        // Width of the outline around hidden units, 2.5 atlas pixels.
        let units_on = |m: Material, t: &[Texture2D]| { for i in 1..PAGES.len() { m.set_texture(PAGES[i].1, t[i].weak_clone()) } m };
        let (fx, ground_art) = (effects(low), town::Ground::load());
        let sprite = [full.as_ref().unwrap_or(&half), &half].map(|t| {
            let code = format!("\n#define TEXEL vec2({:.8}, {:.8})\n{PAGE}{SPRITE}", 2.5 / size[2].x, 2.5 / size[2].y).replace("FOAM", water::FOAM).replace("BURN", fire::BURN).replace("SHADED", town::SHADED);
            let m = units_on(material(&code, over(), vec![UniformDesc::new("time", UniformType::Float1), UniformDesc::new("sun", UniformType::Float4), UniformDesc::new("rim", UniformType::Float1)], &["town", "units0", "units1", "effects", "height", "shades"]), t);
            for (name, t) in [("effects", &fx), ("height", &ground_art.height), ("shades", &fx)] { m.set_texture(name, t.weak_clone()) }
            m
        });
        let mask = units_on(material(&format!("{PAGE}{}", town::MASK), over(), vec![], &["town", "units0", "units1", "shade"]), &half);
        mask.set_texture("shade", ground_art.shade.weak_clone());
        let decal = material(DECAL, over(), vec![], &["worn"]);
        decal.set_texture("worn", ground_art.worn.weak_clone());
        let shade = material(SHADE, over(), vec![UniformDesc::new("texel", UniformType::Float2)], &[]);
        let ground = material(&GROUND.replace("SEA", water::SEA), PipelineParams::default(), vec![UniformDesc::new("size", UniformType::Float1), UniformDesc::new("time", UniformType::Float1)],
            &["dirt", "sand", "water", "farm", "forest", "meadow", "pave", "weights", "fog", "extra"]);
        for t in ["dirt", "sand", "water", "farm", "forest", "meadow", "pave"] { ground.set_texture(t, tiled(&format!("t_{t}.png"), low)) }
        Art {
            trees: std::array::from_fn(|i| get(&format!("tree{i}"))), crops: std::array::from_fn(|i| get(&format!("wheat{i}"))), fish: std::array::from_fn(|i| get(&format!("fish{i}"))), game: std::array::from_fn(|i| get(&format!("game{i}"))),
            white: get("white"), units, buildings, body: font("AlegreyaSans-Medium.ttf"), title: font("AlegreyaSC-Bold.ttf"),
            size, plots, ground_art, cover: Vec2::ONE, unit: 1.0, ships, looks, frames, names, full, half, sprite, mask, decal, shade, ground, grass: tiled("t_grass.png", low), earth: tiled("t_dirt.png", low), hearths, _effects: fx, shadows: None, pass: Pass::Sprites, verts: vec![], idx: vec![], texts: vec![], on_half: false, drawn: 0,
        }
    }

    pub fn get(&self, name: &str) -> Spr { *self.names.get(name).unwrap_or(&self.white) }
    pub fn frame(&self, s: Spr) -> Frame { self.frames[s] }
    /// What to add to a mode of the sprite shader for the page a sprite lies on.
    pub fn page(&self, s: Spr) -> f32 { 100.0 * self.frames[s].page as f32 }
    /// The picture of one building. Towns grow out of huts: each house is rebuilt an age earlier or later than the next.
    /// `plot` tells them apart, see `view::plot`.
    pub fn building(&self, civ: usize, k: Kind, age: u8, plot: u32) -> Spr {
        let l = &self.looks[civ];
        let pick = { let h = plot.wrapping_mul(0x9E37_79B1); (h ^ h >> 15).wrapping_mul(0x2C1B_3C6D) >> 24 };
        match k {
            Kind::House if age as u32 + (pick & 1) >= 2 => l[4 + (pick >> 1) as usize % (l.len() - 4)],
            Kind::House => l[2 + (pick >> 1 & 1) as usize],
            Kind::TownCenter if age == 0 => l[0],
            Kind::Barracks if age == 0 => l[1],
            _ => self.buildings[civ][&k],
        }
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
    pub fn stand(&mut self, s: Spr, at: Vec2, scale: f32, flip: bool, color: Color, light: f32, kind: f32) { self.stand_charred(s, at, scale, flip, color, light, kind, 0.0) }
    /// The same, `charred` from 0 to 1 by fire.
    #[allow(clippy::too_many_arguments)]
    pub fn stand_charred(&mut self, s: Spr, at: Vec2, scale: f32, flip: bool, color: Color, light: f32, kind: f32, charred: f32) {
        let f = self.frames[s];
        // Plants are too deep for shade to fall on their flat pictures: it would streak.
        let side = if flip { 1.0 } else { 0.0 };
        let still = if f.page == 0 && !flip { 2.0 } else { side };
        let mode = 10.0 + kind + 10.0 * side + charred.min(1.0) * 0.45 + 100.0 * f.page as f32;
        let k = scale / self.unit;
        // Feet nearer to the viewer reach below the ground point.
        let (head, foot) = (f.ay * k, (f.ay - f.h) * k);
        self.push(corners(self.bounds(s, at, scale, flip)), self.uv(s, 0.0, flip), color, [vec4(light, mode, head, if flip { -side } else { still }), vec4(light, mode, head, still), vec4(light, mode, foot, still), vec4(light, mode, foot, if flip { -side } else { still })]);
    }
    /// Any four-cornered part of a sprite in the world. `q` holds its corners in atlas pixels from the ground point, `to`
    /// where they land on screen, `foot` how near each is to the ground, 1 being on it and 0 a fifth of a tile above.
    #[allow(clippy::too_many_arguments)]
    pub fn piece(&mut self, s: Spr, q: [Vec2; 4], to: [Vec2; 4], color: Color, light: f32, kind: f32, foot: [f32; 4]) {
        let f = self.frames[s];
        let uv = q.map(|q| (vec2(f.x + f.ax, f.y + f.ay) + q) / self.size[f.page]);
        let mode = 10.0 + kind + self.page(s);
        self.push(to, uv, color, foot.map(|h| vec4(light, mode, (1.0 - h) * 0.2, 0.0)));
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
    /// A falling building: it slides into the ground it stood on, `k` of the way down. `half` is half the width of its plan
    /// on screen; what has sunk is cut along the two near edges.
    #[allow(clippy::too_many_arguments)]
    pub fn sink(&mut self, s: Spr, at: Vec2, scale: f32, half: f32, k: f32, color: Color, light: f32) {
        let (b, uv) = (self.bounds(s, at, scale, false), self.uv(s, 0.0, false));
        let top = b.y + b.h * k;
        let e = [vec4(light, 11.0 + 0.45 * 0.9 + self.page(s), 1.0, 0.0); 4];
        for (l, r) in [(b.x, at.x), (at.x, b.x + b.w)] {
            let end = |x: f32| (at.y + (half - (x - at.x).abs()) / 2.0).clamp(top, top + b.h);
            let u = |x: f32| uv[0].x + (uv[1].x - uv[0].x) * (x - b.x) / b.w;
            let v = |y: f32| uv[0].y + (uv[2].y - uv[0].y) * (y - top) / b.h;
            self.push([vec2(l, top), vec2(r, top), vec2(r, end(r)), vec2(l, end(l))], [vec2(u(l), uv[0].y), vec2(u(r), uv[0].y), vec2(u(r), v(end(r))), vec2(u(l), v(end(l)))], color, e);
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
        self.texts.push((s.to_string(), x, y, size, c, title));
        self.width(s, size, title)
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
        measure_text(s, Some(if title { &self.title } else { &self.body }), size.round().max(6.0) as u16, 1.0).width
    }
}

/// Every unit has its sheet, and every sheet the movements its unit makes.
#[test]
fn every_unit_has_its_movements() {
    let mut frames = vec![];
    let units = read_units(&std::fs::read_to_string(asset_dir().join("units.txt")).unwrap(), &mut frames);
    let kinds = sim::ALL.iter().filter(|k| !k.is_building() && !k.is_ship()).map(|&k| sheet(k));
    for name in kinds.chain(["villager_f", "captive_m", "captive_f"]) {
        let u = units.get(name).unwrap_or_else(|| panic!("no sheet for {name}"));
        let folk = name.starts_with("villager") || name.starts_with("captive");
        let need: &[Clip] = if folk { &[Clip::Ore, Clip::Chop, Clip::Mine, Clip::Farm, Clip::Build, Clip::Forage] } else if matches!(name, "sheep" | "cow") { &[] } else { &[Clip::Attack] };
        for c in need.iter().chain(&[Clip::Idle, Clip::Walk, Clip::Die]) { assert!(u.clips[*c as usize].1 > 0, "{name} has no {c:?}") }
        assert!(u.stride > 0.1 && u.scale > 0.5 && u.at(7, Clip::Die, 99) < frames.len(), "{name}: {u:?}");
    }
    assert!(frames.iter().all(|f| f.page < PAGES.len() && f.x + f.w <= 4096.0 && f.y + f.h <= 4096.0));
}
