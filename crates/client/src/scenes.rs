//! The paintings behind the menus and the loading screen, and the little that moves in them: water, cloth and leaves,
//! firelight, smoke, mist and snow. The pictures are in `assets/scenes`, their prompts in `art/scenes`.
use crate::art::*;
use macroquad::{miniquad::{BlendFactor, BlendState, BlendValue, Equation}, prelude::*};
use std::thread::JoinHandle;

/// What moves where, in pixels of the 1536 by 1024 picture.
struct Scene {
    file: &'static str,
    /// Outlines of water, and of cloth and leaves with how freely they move.
    water: &'static [&'static [(u16, u16)]],
    loose: &'static [(f32, [u16; 4])],
    /// Mouths of chimneys and fires: where, how wide and how dark.
    smoke: &'static [(u16, u16, f32, f32)],
    /// Firelight, falling snow, drifting mist.
    air: Vec3,
}
const W: f32 = 1536.0;
const H: f32 = 1024.0;
const SCENES: [Scene; 4] = [
    Scene {
        file: "dawn",
        water: &[&[(935, 205), (1000, 215), (985, 270), (1010, 330), (1030, 395), (1190, 395), (1200, 480), (1060, 520), (990, 640), (1190, 690), (1200, 765), (1000, 755), (880, 830), (780, 900), (760, 1024), (610, 1024), (610, 960), (500, 850), (560, 740), (690, 690), (700, 590), (880, 540), (1000, 480), (985, 400), (870, 310), (900, 260)]],
        loose: &[(1.0, [340, 300, 375, 365]), (0.35, [0, 300, 210, 760]), (0.35, [150, 490, 300, 670]), (0.35, [1000, 750, 1140, 900]), (0.3, [1240, 860, 1536, 1024])],
        smoke: &[(285, 106, 7.0, 0.5), (1208, 238, 5.0, 0.5), (1098, 250, 4.0, 0.4), (1172, 268, 4.0, 0.4), (1448, 298, 5.0, 0.4), (1440, 398, 6.0, 0.5), (1269, 522, 8.0, 0.6)],
        air: Vec3::new(0.0, 0.0, 1.0),
    },
    Scene {
        file: "siege",
        water: &[],
        loose: &[(1.0, [135, 265, 168, 290]), (1.0, [105, 400, 145, 430]), (1.0, [108, 565, 153, 590]), (1.0, [435, 790, 485, 835]), (1.0, [226, 314, 248, 334]), (1.0, [1002, 72, 1040, 92]), (1.0, [1105, 137, 1148, 160]), (1.0, [1453, 348, 1512, 386]), (0.25, [0, 220, 120, 450]), (0.25, [0, 740, 330, 1024])],
        smoke: &[(165, 345, 8.0, 0.35), (125, 520, 9.0, 0.35), (185, 812, 8.0, 0.35), (1310, 268, 14.0, 0.7), (1312, 562, 12.0, 0.6), (1238, 158, 5.0, 0.4), (1260, 322, 7.0, 0.4)],
        air: Vec3::new(1.0, 0.0, 0.7),
    },
    Scene {
        file: "harbour",
        water: &[&[(600, 292), (1090, 240), (1110, 290), (1310, 302), (1225, 380), (1035, 580), (1035, 690), (1260, 800), (1360, 840), (1400, 1024), (380, 1024), (430, 790), (440, 640), (400, 520), (470, 410), (600, 410)]],
        loose: &[(0.6, [30, 0, 230, 190]), (0.6, [230, 10, 355, 110]), (0.5, [425, 60, 540, 160]), (0.5, [342, 180, 440, 290]), (0.35, [0, 335, 195, 590]), (0.7, [264, 366, 298, 474])],
        smoke: &[],
        air: Vec3::new(0.8, 0.0, 0.25),
    },
    Scene {
        file: "snow",
        water: &[],
        loose: &[(1.0, [262, 725, 278, 775]), (1.0, [122, 686, 136, 732]), (0.8, [1192, 516, 1214, 574]), (0.8, [1258, 404, 1274, 448])],
        smoke: &[(207, 334, 7.0, 0.5), (123, 420, 8.0, 0.55), (280, 212, 5.0, 0.4), (312, 218, 5.0, 0.4)],
        air: Vec3::new(0.8, 1.0, 0.35),
    },
];
/// Seconds a picture stays, and that the next takes to come through.
const STAY: f32 = 40.0;
const FADE: f32 = 2.5;

const VERTEX: &str = "#version 100
attribute vec3 position; attribute vec2 texcoord; attribute vec4 color0;
varying vec2 uv; varying vec2 at; varying float a;
uniform mat4 Model; uniform mat4 Projection; uniform vec4 view;
void main() { gl_Position = Projection * Model * vec4(position, 1.0); at = texcoord; uv = view.xy + texcoord * view.zw; a = color0.a / 255.0; }";
/// `mask`: water, cloth and leaves. `air`: firelight, snow, mist. `veil`: how much darker the middle and everything is.
const FRAGMENT: &str = "#version 100
precision highp float;
varying vec2 uv; varying vec2 at; varying float a;
uniform sampler2D Texture; uniform sampler2D mask;
uniform float time; uniform vec3 air; uniform vec2 veil; uniform float wide;
float hash(vec2 p) { p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float noise(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}
#ifndef LIGHT
float flakes(vec2 p, float cells, float fall, float size) {
    p *= cells;
    p += vec2(sin(time * 0.3 + p.y * 0.35) * 0.5 - time * fall * 0.25, -time * fall);
    vec2 i = floor(p);
    float h = hash(i);
    float d = length(fract(p) - 0.25 - 0.5 * vec2(h, fract(h * 17.0)));
    return smoothstep(size, size * 0.3, d) * step(0.45, fract(h * 31.0));
}
#endif
void main() {
    vec4 m = texture2D(mask, uv);
    // Ripples lie flatter and closer together the farther off they are.
    float near = 0.35 + uv.y;
    vec2 ripple = vec2(sin(uv.y * 420.0 / near + time * 1.1 + sin(uv.x * 38.0 + time * 0.4) * 2.0), sin(uv.y * 260.0 / near - time * 0.8 + uv.x * 21.0) * 0.4) * 0.0011 * near * m.r;
    vec2 sway = vec2(sin(time * 1.9 + uv.x * 160.0 + uv.y * 40.0), sin(time * 2.6 + uv.x * 210.0)) * 0.0011 * m.g * (0.7 + 0.3 * sin(time * 0.37));
    vec2 q = uv + ripple + sway;
    vec3 c = texture2D(Texture, q).rgb;
#ifndef LIGHT
    // Now and then a crest catches the light.
    float crest = noise(vec2(uv.x * 70.0 / near, log(near) * 260.0) + vec2(time * 0.25, time * 0.7)) * (0.6 + 0.4 * noise(uv * 14.0 - time * 0.1));
    c *= 1.0 + m.r * (smoothstep(0.55, 0.90, crest) * 0.30 - 0.03);
    float drift = noise(uv * vec2(3.2, 7.0) + vec2(-time * 0.035, time * 0.006)) * 0.65 + noise(uv * vec2(8.0, 16.0) + vec2(-time * 0.06, 0.0)) * 0.35;
    float where = smoothstep(0.08, 0.28, uv.y) * smoothstep(0.80, 0.45, uv.y);
    c = mix(c, vec3(dot(c, vec3(0.33))) * 0.6 + vec3(0.30, 0.31, 0.34), smoothstep(0.45, 0.85, drift) * where * air.z * 0.42);
#endif
    // Whatever is bright and yellow burns; each fire has its own beat.
    float hot = smoothstep(0.22, 0.55, c.r - c.b) * smoothstep(0.45, 0.8, c.r) * smoothstep(0.13, 0.17, uv.y) * air.x;
    vec2 hearth = floor(uv * vec2(24.0, 16.0));
    c *= 1.0 + hot * (noise(vec2(time * 5.0, hash(hearth) * 90.0)) - 0.45) * 0.55;
#ifndef LIGHT
    if (air.y > 0.0) {
        vec2 p = vec2(at.x * wide, at.y);
        float s = flakes(p, 46.0, 2.4, 0.10) * 0.45 + flakes(p + 3.7, 27.0, 2.1, 0.10) * 0.65 + flakes(p + 9.1, 13.0, 1.5, 0.085) * 0.75;
        c = mix(c, vec3(0.93, 0.95, 1.0), clamp(s, 0.0, 1.0) * air.y);
    }
#endif
    vec2 mid = abs(at - 0.5) * vec2(2.0, 1.1);
    c *= 1.0 - veil.y - veil.x * smoothstep(0.95, 0.15, mid.x) * (1.0 - 0.4 * mid.y);
    gl_FragColor = vec4(c, a);
}";

/// Even-odd rule.
fn inside(p: &[(u16, u16)], x: f32, y: f32) -> bool {
    (0..p.len()).filter(|&i| {
        let ((ax, ay), (bx, by)) = (p[i], p[(i + 1) % p.len()]);
        let (ax, ay, bx, by) = (ax as f32, ay as f32, bx as f32, by as f32);
        (ay > y) != (by > y) && x < (bx - ax) * (y - ay) / (by - ay) + ax
    }).count() % 2 == 1
}
const MASK: (usize, usize) = (256, 171);
/// Where things move, with soft edges so that nothing tears.
fn mask(s: &Scene) -> Image {
    let (w, h) = MASK;
    let mut v: Vec<[f32; 2]> = (0..w * h).map(|i| {
        let (x, y) = (((i % w) as f32 + 0.5) * W / w as f32, ((i / w) as f32 + 0.5) * H / h as f32);
        let wet = s.water.iter().any(|p| inside(p, x, y)) as u8 as f32;
        let free = s.loose.iter().filter(|(_, r)| (r[0] as f32..r[2] as f32).contains(&x) && (r[1] as f32..r[3] as f32).contains(&y)).map(|l| l.0).fold(0.0, f32::max);
        [wet, free]
    }).collect();
    for step in [1, w] { v = (0..w * h).map(|i| { let at = |j: usize| v.get(j).copied().unwrap_or(v[i]); let (a, b, c) = (at(i.wrapping_sub(step)), v[i], at(i + step)); [0, 1].map(|k| (a[k] + b[k] * 2.0 + c[k]) / 4.0) }).collect() }
    let mut img = Image::gen_image_color(w as u16, h as u16, BLACK);
    for (px, v) in img.get_image_data_mut().iter_mut().zip(v) { *px = [(v[0] * 255.0) as u8, (v[1] * 255.0) as u8, 0, 255] }
    img
}

struct Shown { which: usize, picture: Texture2D, mask: Texture2D, since: f32 }

pub struct Scenes { shown: Vec<Shown>, coming: Option<(usize, JoinHandle<Image>)>, material: Material, time: f32, low: bool }

fn read(file: &str, low: bool) -> Image { let img = open(&format!("scenes/{file}.png")); if low { halve(&img) } else { img } }

impl Scenes {
    pub fn new(low: bool, first: usize) -> Scenes {
        let blend = BlendState::new(Equation::Add, BlendFactor::Value(BlendValue::SourceAlpha), BlendFactor::OneMinusValue(BlendValue::SourceAlpha));
        let uniforms = vec![UniformDesc::new("view", UniformType::Float4), UniformDesc::new("time", UniformType::Float1), UniformDesc::new("air", UniformType::Float3), UniformDesc::new("veil", UniformType::Float2), UniformDesc::new("wide", UniformType::Float1)];
        let light = if low { "#version 100\n#define LIGHT\n" } else { "#version 100\n" };
        let material = load_material(ShaderSource::Glsl { vertex: VERTEX, fragment: &FRAGMENT.replace("#version 100\n", light) }, MaterialParams { pipeline_params: PipelineParams { color_blend: Some(blend), ..Default::default() }, uniforms, textures: vec!["mask".into()] }).unwrap();
        let mut s = Scenes { shown: vec![], coming: None, material, time: 0.0, low };
        let first = first % SCENES.len();
        let img = read(SCENES[first].file, low);
        s.show(first, &img);
        s
    }
    fn show(&mut self, which: usize, img: &Image) {
        self.shown.push(Shown { which, picture: smooth(img), mask: smooth(&mask(&SCENES[which])), since: self.time });
    }
    /// Another picture comes through as soon as it is read, which happens beside the game.
    pub fn next(&mut self) {
        if self.coming.is_some() { return }
        let (which, low) = ((self.shown.last().unwrap().which + 1) % SCENES.len(), self.low);
        self.coming = Some((which, std::thread::spawn(move || read(SCENES[which].file, low))));
    }

    /// Fills the window. `middle` darkens the middle, where text will stand, `all` everything.
    pub fn draw(&mut self, art: Option<&mut Art>, moving: bool, middle: f32, all: f32) {
        // A long frame, as when something is loaded, must not make the picture jump.
        self.time += get_frame_time().min(0.05);
        if self.coming.as_ref().is_some_and(|c| c.1.is_finished()) {
            let (which, job) = self.coming.take().unwrap();
            if let Ok(img) = job.join() { self.show(which, &img) }
        }
        if self.shown.len() > 1 && self.time - self.shown.last().unwrap().since > FADE { self.shown.remove(0); }
        if self.time - self.shown.last().unwrap().since > STAY { self.next() }
        let (sw, sh) = (screen_width(), screen_height());
        let time = if moving { self.time } else { 0.0 };
        let mut puffs = vec![];
        for (i, s) in self.shown.iter().enumerate() {
            let scene = &SCENES[s.which];
            let alpha = if i == 0 { 1.0 } else { ((self.time - s.since) / FADE).clamp(0.0, 1.0) };
            // Covers the window with a margin, within which the view wanders.
            let part = vec2((sw / sh * H / W).min(1.0), (W / H * sh / sw).min(1.0)) * 0.955;
            let room = (Vec2::ONE - part) / 2.0;
            let go = vec2((time * 0.045 + s.which as f32).sin(), (time * 0.033).cos() * 0.5);
            let from = room + go * vec2(0.0225, 0.0225);
            let m = &self.material;
            m.set_uniform("view", [from.x, from.y, part.x, part.y]);
            m.set_uniform("time", time);
            m.set_uniform("air", scene.air.to_array());
            m.set_uniform("veil", [middle, all]);
            m.set_uniform("wide", sw / sh);
            m.set_texture("mask", s.mask.clone());
            gl_use_material(m);
            draw_texture_ex(&s.picture, 0.0, 0.0, Color::new(1.0, 1.0, 1.0, alpha), DrawTextureParams { dest_size: Some(vec2(sw, sh)), ..Default::default() });
            gl_use_default_material();
            // Pixels of the window for one of the picture.
            let k = sw / (part.x * W);
            for &(x, y, wide, dark) in scene.smoke {
                for j in 0..9 {
                    let age = (time * 0.09 + j as f32 / 9.0 + x as f32 * 0.37).fract();
                    let at = (vec2(x as f32 / W, y as f32 / H) - from) / part * vec2(sw, sh);
                    let off = vec2(age * 26.0 + (time * 0.5 + age * 6.0 + x as f32).sin() * 5.0 * age, -age * 62.0) * wide / 7.0;
                    puffs.push((at + off * k, wide * k * (0.35 + age * 1.9), alpha * dark * 0.30 * (age * 8.0).min(1.0) * (1.0 - age) * (1.0 - all), scene.air.x > 0.9));
                }
            }
        }
        let Some(art) = art else { return };
        art.begin(1.0);
        for (at, r, a, dusk) in puffs { art.puff(at, r, r, if dusk { Color::new(0.34, 0.33, 0.37, a) } else { Color::new(0.78, 0.77, 0.77, a) }, 0.0) }
    }
}

#[test]
fn everything_that_moves_lies_in_its_picture() {
    for s in &SCENES {
        let img = open(&format!("scenes/{}.png", s.file));
        assert_eq!((img.width as f32, img.height as f32), (W, H), "{}", s.file);
        let on = |x: u16, y: u16| x as f32 <= W && y as f32 <= H;
        assert!(s.water.iter().all(|p| p.len() > 2 && p.iter().all(|p| on(p.0, p.1))) && s.smoke.iter().all(|p| on(p.0, p.1)), "{}", s.file);
        assert!(s.loose.iter().all(|(_, r)| r[0] < r[2] && r[1] < r[3] && on(r[2], r[3])), "{}", s.file);
        let m = mask(s);
        assert_eq!(m.get_image_data().iter().any(|p| p[0] > 200), !s.water.is_empty(), "{}", s.file);
    }
}
