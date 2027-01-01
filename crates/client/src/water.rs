//! Water and everything that stands or floats in it: the sea itself, waterlines, reflections, foam and wakes.
//! All of it runs in the ground shader and the sprite batch, so it costs no extra draw call.
use crate::{art::*, fire, motion::trait_of};
use macroquad::prelude::*;
use sim::{Kind, SHALLOW, WATER};
use std::{collections::HashMap, f32::consts::TAU};

/// The sea, called by the ground shader. `land` is what lies on the shore, `q` the place in tiles, `b` how far out:
/// 0 dry, about 0.22 the shoreline, 1 deep; `ford` is 1 where one can wade.
pub const SEA: &str = "
vec3 sea(vec3 land, vec2 q, float b, float broad, float ford) {
    // Long swell from three directions that never line up again, bent by the broad patches.
    vec3 run = vec3(dot(q, vec2(0.83, 0.55)) * 2.1 + broad * 9.0, dot(q, vec2(0.21, 0.98)) * 3.3 - broad * 7.0, dot(q, vec2(-0.62, 0.78)) * 1.27) + time * vec3(0.55, 0.72, 0.38);
    float swell = dot(cos(run), vec3(0.42, 0.30, 0.38));
    // Ripples: the same picture at two sizes, turned against each other so that its repeat cannot be seen.
    vec2 q2 = vec2(q.x * 0.79 - q.y * 0.61, q.x * 0.61 + q.y * 0.79);
    vec2 r1 = q * 0.173 + vec2(time * 0.013, time * 0.009) + swell * 0.010;
    float h1 = texture2D(water, r1).g;
    float s1 = h1 - texture2D(water, r1 + vec2(0.010, 0.004)).g;
#ifdef LIGHT
    float h2 = h1; float s2 = s1;
#else
    vec2 r2 = q2 * 0.407 - vec2(time * 0.017, time * 0.021);
    float h2 = texture2D(water, r2).g;
    float s2 = h2 - texture2D(water, r2 + vec2(0.012, 0.0)).g;
#endif
    float slope = s1 * 3.2 + s2 * 2.4 + swell * 0.10;

    // The bottom, bent by the waves and swallowed by the depth, red light first.
    float deep = smoothstep(0.24, 1.0, b) * (1.0 - 0.16 * ford);
    vec3 bed = texture2D(sand, (q + slope * 0.5) / 8.0).rgb * vec3(0.80, 0.77, 0.66) * (0.86 + 0.40 * smoothstep(0.30, 0.60, h1) * (1.0 - deep));
    vec3 through = exp(-(deep * deep * 2.6 + deep * 0.20) * vec3(3.4, 1.7, 1.45));
    vec3 body = mix(vec3(0.200, 0.370, 0.350), vec3(0.085, 0.235, 0.300), smoothstep(0.1, 0.9, deep + (broad - 0.5) * 0.5));
    vec3 c = bed * through + body * (1.0 - through);
    // Sky on the slopes that lean towards it, and catspaws where the wind touches down.
    float wind = smoothstep(0.36, 0.66, broad);
    c += vec3(0.42, 0.52, 0.58) * clamp(0.13 + slope * (0.55 + 0.35 * wind), 0.0, 0.6) * (0.30 + 0.70 * deep);
    // The sun breaks into sparks on the steepest ripples.
    float spark = smoothstep(0.92, 1.12, h1 + h2 + slope * 0.9 + 0.06 * swell);
    // Coarse grain, 0.5 on average: thins out the sparks and tears the foam.
    float grain = 0.5 + (texture2D(dirt, q2 * 0.23 + slope * 0.06 + time * 0.006).g - 0.523) * 3.6;
    c += vec3(1.0, 0.93, 0.76) * spark * spark * smoothstep(0.46, 0.86, grain) * (0.10 + 0.50 * wind);

    // Waves run up the beach and slide back, each stretch in its own time.
    float beat = time * 0.75 + broad * 26.0 + swell * 0.7;
    float edge = 0.225 - 0.050 * sin(beat) + (grain - 0.5) * 0.05;
    float wet = smoothstep(edge - 0.010, edge + 0.050, b);
    vec3 shore = mix(land, land * vec3(0.62, 0.57, 0.52), smoothstep(0.08, 0.17, b));
    c = mix(shore, c, wet);
    // Foam: a torn line where the wave ends, and older lines breaking up behind it.
    float far = b - edge;
    float foam = smoothstep(-0.006, 0.012, far) * (1.0 - smoothstep(0.022, 0.085, far)) * smoothstep(0.24, 0.62, grain + 0.12);
    float back = fract(far * 4.6 + beat * 0.159);
    foam += 0.62 * smoothstep(0.03, 0.08, far) * (1.0 - smoothstep(0.10, 0.36, far)) * smoothstep(0.62, 0.90, back) * (1.0 - smoothstep(0.90, 1.0, back)) * smoothstep(0.46, 0.74, grain);
    // A wave carries its foam in and leaves most of it on the sand; between waves the water is nearly clear.
    foam *= 0.30 + 0.70 * smoothstep(-0.7, 0.8, sin(beat + 0.9)) * smoothstep(0.30, 0.62, grain * 0.5 + broad * 0.5);
    return mix(c, vec3(0.88, 0.92, 0.92), clamp(foam, 0.0, 1.0) * 0.80);
}
";

/// Modes 6 to 9 of the sprite shader. `noise` and `lace` read the effects sheet, `c` is the finished colour of the sprite.
/// 6 wake: extra.z across, extra.w age; uv in tiles. 7 the water around a hull: extra.zw across it, 1 at the hull,
/// colour green the speed, uv in tiles.
pub const FOAM: &str = "
vec4 wake(vec2 q, float across, float age, float a) {
    float net = lace(q * 0.55 + vec2(time * 0.012, 0.0)) * 0.75 + lace(q.yx * 1.25) * 0.45;
    float side = abs(across);
    float arms = exp(-pow((side - 0.70) / (0.13 + 0.12 * age), 2.0));
    float churn = (1.0 - smoothstep(0.15, 0.62, side)) * (1.0 - age);
    float left = (1.0 - age) * (1.0 - age);
    float f = smoothstep(0.34, 0.80, net * 0.75 + (arms * 0.62 + churn * 0.72) * left) * (arms * 0.55 * (1.0 - age) + churn) * left * a;
    f = clamp(f * 1.1, 0.0, 0.80) * (1.0 - smoothstep(0.88, 1.0, side));
    // Smooth, darker water between the arms.
    float dark = 0.16 * left * (1.0 - smoothstep(0.4, 0.8, side)) * a;
    return vec4(vec3(0.88, 0.93, 0.92) * f + vec3(0.03, 0.10, 0.13) * dark, f + dark * (1.0 - f));
}
vec4 hull(vec2 q, vec2 at, float speed, float a) {
    float r = length(at);
    float net = lace(q * 0.9 + vec2(0.0, time * 0.02)) * 0.7 + noise(q * 0.35 + time * 0.03).g * 0.6;
    float dark = (1.0 - smoothstep(0.80, 1.45, r)) * 0.62;
    float bow = 0.26 + speed * (0.95 * smoothstep(-0.2, 0.9, at.x) + 0.40);
    float f = smoothstep(0.94, 1.02, r + (net - 0.5) * 0.10) * (1.0 - smoothstep(1.06, 1.18 + 0.30 * speed, r + (net - 0.5) * 0.25)) * smoothstep(0.62 - 0.35 * bow, 0.98 - 0.35 * bow, net) * bow;
    // Rings spread from whatever rocks on the swell.
    f += 0.07 * smoothstep(0.55, 1.0, sin(r * 13.0 - time * 2.4)) * smoothstep(1.05, 1.2, r) * (1.0 - smoothstep(1.2, 1.6, r)) * net;
    f = clamp(f, 0.0, 0.9) * a;
    dark *= a;
    return vec4(vec3(0.88, 0.93, 0.92) * f + vec3(0.025, 0.085, 0.105) * dark * (1.0 - f), f + dark * (1.0 - f));
}
/// A sprite in the water: `d` is how far below the surface, in atlas pixels, `x` the place along it.
vec4 dip(vec3 c, float alpha, float d, float x) {
    float n = noise(vec2(x * 0.006 + time * 0.02, time * 0.03)).r;
    d += (n - 0.5) * 5.0;
    float under = smoothstep(-0.8, 1.4, d);
    // Splashed wood is dark, and the water throws its light back up.
    c *= 1.0 - 0.42 * smoothstep(-9.0, -1.0, d);
    c = mix(c, vec3(0.30, 0.46, 0.48) * (0.3 + dot(c, vec3(0.3, 0.6, 0.1))), 0.35 * smoothstep(-26.0, 0.0, d));
    c = mix(c, vec3(0.07, 0.19, 0.22) + c * vec3(0.20, 0.38, 0.38), under);
    float f = exp(-pow((d + 0.4) / 1.5, 2.0)) * smoothstep(0.38, 0.62, noise(vec2(x * 0.012 - time * 0.02, 0.3)).g);
    c = mix(c, vec3(0.86, 0.91, 0.90), f * 0.75);
    return vec4(c, alpha * mix(1.0, 0.62 * exp(-max(d, 0.0) * 0.16), under));
}
/// Its picture in the water, `d` below the waterline, broken by ripples.
float broken(float d, float x) {
    float n = noise(vec2(x * 0.006, d * 0.034 - time * 0.11)).r * 0.6 + noise(vec2(x * 0.012 + 0.4, d * 0.075 - time * 0.16)).g * 0.4;
    return smoothstep(0.24, 0.62, n + 0.30 * exp(-d * 0.05)) * exp(-d * 0.013) * smoothstep(0.0, 2.0, d);
}
";

/// Something in the water: its sprite cut along a waterline, given as screen height over the distance from `at.x`.
/// `None` marks a stretch that stands on dry land.
pub struct Afloat<'a> { pub spr: Spr, pub at: Vec2, pub scale: f32, pub flip: bool, pub color: Color, pub light: f32, pub lean: f32, pub charred: f32, pub cuts: usize, pub line: &'a dyn Fn(f32) -> Option<f32> }

impl Afloat<'_> {
    /// Calls `each` for every upright slice with its left and right edge from 0 to 1 and the waterline there.
    fn slices(&self, b: Rect, mut each: impl FnMut([f32; 2], [Option<f32>; 2])) {
        for i in 0..self.cuts {
            let f = [i as f32 / self.cuts as f32, (i + 1) as f32 / self.cuts as f32];
            let mid = (self.line)(b.x + b.w * (f[0] + f[1]) / 2.0 - self.at.x).is_some();
            each(f, f.map(|f| (self.line)(b.x + b.w * f - self.at.x).filter(|_| mid)));
        }
    }
    pub fn draw(&self, art: &mut Art) {
        let (b, uv) = (art.bounds(self.spr, self.at, self.scale, self.flip), art.uv(self.spr, 0.0, self.flip));
        let light = if self.flip { -self.light } else { self.light };
        let mode = 8.0 + self.charred * 0.45 + art.page(self.spr);
        self.slices(b, |f, wet| {
            let (x, u) = (f.map(|f| b.x + b.w * f), f.map(|f| uv[0].x + (uv[1].x - uv[0].x) * f));
            // Dry land counts as far above the water.
            let line = wet.map(|w| w.unwrap_or(b.y + b.h + 90.0 * self.scale));
            let (low, high) = (b.y + b.h, b.y);
            let p = |i: usize, y: f32| vec2(x[i] + self.lean * (line[i] - y), y);
            let e = |i: usize, y: f32| vec4(light, mode, (y - line[i]) / self.scale, (x[i] - self.at.x) / self.scale);
            art.push([p(0, high), p(1, high), p(1, low), p(0, low)], [vec2(u[0], uv[0].y), vec2(u[1], uv[0].y), vec2(u[1], uv[2].y), vec2(u[0], uv[2].y)], self.color, [e(0, high), e(1, high), e(1, low), e(0, low)]);
        });
    }
    /// Drawn before anything that stands on the water. It ends where `sea` says a place on the screen is dry.
    pub fn reflect(&self, art: &mut Art, sea: impl Fn(Vec2) -> bool) {
        let (b, uv) = (art.bounds(self.spr, self.at, self.scale, self.flip), art.uv(self.spr, 0.0, self.flip));
        // Seen this low, a reflection is a little shorter than the thing itself.
        const SHORT: f32 = 0.8;
        let mode = 9.0 + art.page(self.spr);
        self.slices(b, |f, wet| {
            let [Some(l), Some(r)] = wet else { return };
            let (x, u, line) = (f.map(|f| b.x + b.w * f), f.map(|f| uv[0].x + (uv[1].x - uv[0].x) * f), [l, r]);
            let row = |y: f32| uv[0].y + (uv[2].y - uv[0].y) * ((y - b.y) / b.h).clamp(0.0, 1.0);
            let v = line.map(row);
            const STEPS: usize = 6;
            let tall: [f32; 2] = std::array::from_fn(|i| {
                // Tapers off where the next slice stands on land.
                if (self.line)(x[i] + (x[i] - x[1 - i]) * 0.5 - self.at.x).is_none() { return 0.0 }
                let all = (line[i] - b.y).max(0.0) * SHORT;
                (1..=STEPS).map(|s| all * s as f32 / STEPS as f32).take_while(|d| sea(vec2(x[i], line[i] + d))).last().unwrap_or(0.0)
            });
            let end: [f32; 2] = std::array::from_fn(|i| row(line[i] - tall[i] / SHORT));
            let e = |i: usize, d: f32| vec4(self.light, mode, d / self.scale, (x[i] - self.at.x) / self.scale);
            let p = |i: usize, d: f32| vec2(x[i] + self.lean * d, line[i] + d);
            art.push([p(0, 0.0), p(1, 0.0), p(1, tall[1]), p(0, tall[0])], [vec2(u[0], v[0]), vec2(u[1], v[1]), vec2(u[1], end[1]), vec2(u[0], end[0])], Color { a: 0.72 * self.color.a, ..self.color }, [e(0, 0.0), e(1, 0.0), e(1, tall[1]), e(0, tall[0])]);
        });
    }
}

/// Half the length and half the breadth of a hull at the waterline, in atlas pixels; from art/kit/ships.py.
fn lines(k: Kind) -> (f32, f32) {
    match k {
        Kind::FishingShip => (51.0, 21.0),
        Kind::Galley | Kind::Caravel | Kind::Galleass | Kind::Dhow | Kind::Transport | Kind::CannonGalleon => (77.0, 17.0),
        Kind::FireShip => (75.0, 18.0),
        _ => (53.0, 23.0),
    }
}

/// Where a ship of this kind meets the water, seen in direction `dir` (0 towards the viewer, 2 to the left, 4 away).
pub struct Hull { along: Vec2, across: Vec2 }
impl Hull {
    pub fn new(k: Kind, dir: i32, scale: f32) -> Hull {
        let (long, wide) = lines(k);
        let (s, c) = (dir as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
        Hull { along: vec2(-s, c * 0.5) * long * scale, across: vec2(-c, -s * 0.5) * wide * scale }
    }
    /// How far below the middle of the hull its near side meets the water, `x` to the right of the middle.
    fn near(&self, x: f32) -> f32 {
        let (a, b) = (self.along, self.across);
        let w2 = a.x * a.x + b.x * b.x;
        let x = x.clamp(-w2.sqrt(), w2.sqrt());
        ((a.x * a.y + b.x * b.y) * x + (a.x * b.y - a.y * b.x).abs() * (w2 - x * x).max(0.0).sqrt()) / w2
    }
}

/// A ship lying at `at` on screen; `spr` is its picture and the one of its oars.
/// `harm` is how badly it is hurt, see `fire::harm`.
pub struct Ship { pub harm: f32, pub kind: Kind, pub id: u32, pub spr: (Spr, Option<Spr>), pub dir: i32, pub at: Vec2, pub scale: f32, pub color: Color, pub light: f32 }
impl Ship {
    fn hull(&self) -> Hull { Hull::new(self.kind, self.dir, self.scale) }
    /// How far it has been lifted by the swell, and how far it leans.
    fn rock(&self, time: f64, speed: f32) -> (f32, f32) {
        let t = time as f32 + self.id as f32 * 1.7;
        let rock = 0.7 + 0.5 * speed;
        // With water in the hold it lies deep, and over to one side.
        let list = self.harm * self.harm * if self.id % 2 == 0 { 0.13 } else { -0.13 };
        (((t * 1.25).sin() * 1.5 + (t * 0.71).sin() * 1.2) * rock * self.scale + 7.0 * self.harm * self.scale, ((t * 0.9).sin() * 0.020 + (t * 0.53).sin() * 0.012) * rock + list)
    }
    fn float<R>(&self, down: f32, lean: f32, charred: f32, then: impl FnOnce(&Afloat) -> R) -> R {
        let hull = self.hull();
        then(&Afloat { spr: self.spr.0, at: self.at + vec2(0.0, down), scale: self.scale, flip: false, color: self.color, light: self.light, lean, charred, cuts: 12, line: &|x| Some(self.at.y + hull.near(x)) })
    }
    fn oars(&self, art: &mut Art, down: f32, lean: f32, color: Color) {
        let Some(s) = self.spr.1 else { return };
        let f = art.frame(s);
        let q = [vec2(0.0, 0.0), vec2(f.w, 0.0), vec2(f.w, f.h), vec2(0.0, f.h)].map(|q| q - vec2(f.ax, f.ay));
        art.piece(s, q, q.map(|q| self.at + vec2(q.x - lean * q.y, q.y) * self.scale + vec2(0.0, down)), color, self.light, 3.0, [0.0; 4]);
    }
    /// Its reflection and the foam around it; `q` is its place in tiles.
    pub fn under(&self, art: &mut Art, time: f64, speed: f32, q: Vec2, sea: impl Fn(Vec2) -> bool) {
        let (bob, lean) = self.rock(time, speed);
        self.float(bob, lean, 0.0, |a| a.reflect(art, sea));
        let hull = self.hull();
        around(art, self.at, hull.along, hull.across, q, speed, self.light, 1.0);
    }
    pub fn draw(&self, art: &mut Art, time: f64, speed: f32) {
        let (bob, lean) = self.rock(time, speed);
        self.float(bob, lean, self.harm * 0.8, |a| a.draw(art));
        self.oars(art, bob, lean, self.color);
        self.flames(art, time, bob, lean, fire::blaze(self.harm), self.scale);
    }
    /// The `i`th place on deck where something burns.
    fn deck(&self, i: usize, down: f32, lean: f32) -> Vec2 {
        let (hull, high) = (self.hull(), (17.0 + 9.0 * fire::roll(self.id, i, 102)) * self.scale);
        self.at + hull.along * (fire::roll(self.id, i, 101) * 1.3 - 0.65) + vec2(lean * high, down - high)
    }
    fn flames(&self, art: &mut Art, time: f64, down: f32, lean: f32, burn: f32, size: f32) {
        if burn <= 0.0 { return }
        for i in 0..1 + (burn * if art.low() { 2.0 } else { 4.5 }) as usize {
            let (at, own) = (self.deck(i, down, lean), time * 1.1 + fire::roll(self.id, i, 103) as f64 * 9.0);
            let tall = (26.0 + 34.0 * burn) * (0.7 + 0.5 * fire::roll(self.id, i, 104)) * (0.88 + 0.16 * (own * 2.3).sin() as f32) * size;
            art.puff(at - vec2(0.0, tall * 0.3), tall * 1.1, tall * 0.9, Color::new(1.0, 0.42, 0.10, 0.32 * self.light), 0.0);
            fire::flame(art, at, i % 3, tall, i % 2 == 0, own, Color::new(self.light, 0.94 * self.light, 0.94 * self.light, 0.93));
        }
    }
    /// The smoke of a ship on fire, drawn after everything that stands.
    pub fn smoke(&self, art: &mut Art, time: f64) {
        if self.harm <= 0.12 { return }
        let burn = fire::blaze(self.harm);
        for c in 0..if burn > 0.3 && !art.low() { 2 } else { 1 } { fire::plume(art, self.id, c, self.deck(c, 0.0, 0.0), (55.0 + 110.0 * self.harm) * self.scale, self.harm, time, self.light) }
    }
    /// Marks it as chosen, a little outside the hull.
    pub fn ring(&self, art: &mut Art, w: f32, c: Color) {
        let Hull { along, across } = self.hull();
        let p = |i: usize| { let (s, c) = (i as f32 / 28.0 * std::f32::consts::TAU).sin_cos(); self.at + along * c * 1.25 + across * s * 1.8 };
        for i in 0..28 { art.line(p(i), p(i + 1), w, c) }
    }
    /// Goes down where it floated, bow first; `k` runs from 0 to 1.
    pub fn sink(&self, art: &mut Art, k: f32, q: Vec2) {
        let hull = self.hull();
        around(art, self.at, hull.along, hull.across, q, 0.45, self.light, 1.0 - k);
        // It rolls over while the sea comes in, then goes all at once.
        let (down, lean) = ((20.0 * k + 130.0 * k.powi(3)) * self.scale, (k * 0.75).min(0.5) * if hull.along.x < -0.1 { -1.0 } else { 1.0 });
        self.float(down, lean, 0.9, |a| a.draw(art));
        let left = 1.0 - k * 1.5;
        if left > 0.0 { self.flames(art, k as f64 * SINKS, down, lean, 1.0, self.scale * left.sqrt()) }
        self.oars(art, down, lean, Color { a: self.color.a * (1.0 - k * 5.0).max(0.0), ..self.color });
    }
}

/// Seconds a ship takes to go down, and how long its timbers drift.
pub const SINKS: f64 = 6.0;
pub const WRECK: f64 = 20.0;
/// What the sea gives back where a ship went down `age` seconds ago: air, foam, and planks that drift apart.
pub fn wreck(art: &mut Art, id: u32, at: Vec2, scale: f32, age: f32, time: f64, light: f32) {
    let r = |i: usize, s: u32| fire::roll(id, i, s);
    let (gone, last) = (SINKS as f32, WRECK as f32);
    let since = age - gone * 0.55;
    if since <= 0.0 { return }
    let on = |a: f32| Color::new(0.90 * light, 0.97 * light, light, a);
    let foam = (since * 0.8).min(1.0) * (1.0 - since / 9.0).max(0.0);
    for i in 0..if art.low() { 5 } else { 12 } {
        let d = Vec2::from_angle(r(i, 120) * TAU) * (10.0 + (20.0 + 5.0 * since) * r(i, 121).sqrt());
        let size = (9.0 + 9.0 * r(i, 122) + 1.5 * since) * scale;
        art.puff(at + vec2(d.x, d.y * 0.5) * scale, size, size * 0.42, on(0.34 * foam), 0.4);
    }
    for i in 0..if art.low() { 4 } else { 9 } {
        let k = (since - 4.5 * r(i, 111)) / 0.8;
        if (0.0..1.0).contains(&k) { let p = at + vec2(r(i, 112) - 0.5, (r(i, 113) - 0.5) * 0.5) * 70.0 * scale; art.ring(p, (3.0 + 13.0 * k) * scale, (1.5 * scale).max(1.0), on(0.7 * (1.0 - k))); art.puff(p - vec2(0.0, 7.0 * k * scale), 4.0 * scale, 4.0 * scale, on(0.8 * (1.0 - k)), 1.0) }
    }
    for i in 0..if art.low() { 4 } else { 10 } {
        // They come up one after the other and spread more and more slowly.
        let t = since - 1.6 * r(i, 114);
        if t <= 0.0 { continue }
        let d = Vec2::from_angle(r(i, 115) * TAU) * (12.0 + (18.0 + 42.0 * r(i, 116)) * (1.0 - (-t * 0.35).exp()));
        let bob = (time as f32 * 1.6 + i as f32 * 2.1).sin();
        let p = at + vec2(d.x, d.y * 0.5 + bob * 1.1) * scale;
        let a = (t * 3.0).min(1.0) * ((last - age) / 4.0).clamp(0.0, 1.0);
        let size = (7.0 + 11.0 * r(i, 117)) * scale;
        art.puff(p + vec2(0.0, 2.0 * scale), size * 1.15, size * 0.55, Color::new(0.01, 0.05, 0.07, 0.55 * a), 1.0);
        art.puff(p + vec2(0.0, 1.0 * scale), size * 1.05, size * 0.42, on(0.30 * a), 1.0);
        fire::piece(art, fire::Piece::Plank, p, size, r(i, 118) * 6.3 + 0.12 * bob + t * 0.04 * (r(i, 119) - 0.5), Color::new(0.62 * light, 0.58 * light, 0.55 * light, a));
    }
}

/// Dark water and foam close around a hull; `q` is its place in tiles.
pub fn around(art: &mut Art, at: Vec2, along: Vec2, across: Vec2, q: Vec2, speed: f32, light: f32, a: f32) {
    const R: f32 = 1.6;
    let corners = [vec2(-R, -R), vec2(R, -R), vec2(R, R), vec2(-R, R)];
    // One tile is 128 atlas pixels wide; the foam is fixed to the sea, not to the ship.
    let size = along.length() / across.length().max(1.0);
    art.push(corners.map(|c| at + along * c.x + across * c.y), corners.map(|c| q + vec2(c.x * 0.6, c.y * 0.6 / size)), Color::new(light, speed, 0.0, a), corners.map(|c| vec4(1.0, 7.0, c.x, c.y)));
}

/// Seconds until a wake has closed again.
const WAKE: f64 = 3.2;

/// Where every ship in sight has been lately.
#[derive(Default)]
pub struct Wakes(HashMap<u32, Vec<(Vec2, f64)>>);
impl Wakes {
    /// Notes where a ship is and returns its speed, from 0 at anchor to 1.
    pub fn note(&mut self, id: u32, p: Vec2, now: f64) -> f32 {
        let path = self.0.entry(id).or_default();
        if path.last().is_none_or(|(q, _)| q.distance(p) > 0.22) { path.push((p, now)) }
        let Some((q, then)) = path.iter().rev().find(|(_, t)| now - t > 0.35) else { return 0.0 };
        (p.distance(*q) / (now - then).max(0.05) as f32 / 1.1).min(1.0)
    }
    pub fn tidy(&mut self, now: f64) {
        self.0.retain(|_, path| { path.retain(|(_, t)| now - t < WAKE); !path.is_empty() });
    }
    /// The ribbon behind a ship at `p`; `on` takes tiles to the screen.
    pub fn draw(&self, art: &mut Art, id: u32, p: Vec2, now: f64, light: f32, on: impl Fn(Vec2) -> Vec2) {
        let Some(path) = self.0.get(&id) else { return };
        let ages: Vec<(Vec2, f32)> = [(p, 0.0)].into_iter().chain(path.iter().rev().map(|(q, t)| (*q, ((now - t) / WAKE) as f32))).filter(|(_, a)| *a < 1.0).collect();
        let every = if art.low() { 2 } else { 1 };
        let ages: Vec<_> = ages.iter().enumerate().filter(|(i, _)| i % every == 0 || *i + 1 == ages.len()).map(|(_, a)| *a).collect();
        if ages.len() < 3 { return }
        let side = |i: usize| (ages[(i + 1).min(ages.len() - 1)].0 - ages[i.saturating_sub(1)].0).normalize_or_zero().perp();
        for i in 0..ages.len() - 1 {
            let [a, b] = [i, i + 1].map(|j| { let (q, age) = ages[j]; let w = side(j) * (0.16 + 1.05 * age.powf(0.8)); (q - w, q + w, age) });
            let c = Color::new(light, 0.0, 0.0, 1.0);
            art.push([a.0, a.1, b.1, b.0].map(&on), [a.0, a.1, b.1, b.0], c, [vec4(1.0, 6.0, -1.0, a.2), vec4(1.0, 6.0, 1.0, a.2), vec4(1.0, 6.0, 1.0, b.2), vec4(1.0, 6.0, -1.0, b.2)]);
        }
    }
}

/// Fish under one tile of water: `at` its middle on screen, `sort` the species, `left` how much of the shoal is, from 0 to 1.
pub struct Shoal { pub id: u32, pub sort: usize, pub at: Vec2, pub scale: f32, pub left: f32, pub light: f32, pub time: f64 }
/// By species: how many, how long in atlas pixels, how many leap together, and where one fish lies in the picture: its
/// four corners, tail and nose.
const FISH: [(usize, f32, usize, [(f32, f32); 4], [(f32, f32); 2]); 3] = [
    (12, 21.0, 3, [(57.8, 14.4), (71.9, 6.0), (75.1, 11.6), (61.0, 20.0)], [(59.4, 17.2), (73.5, 8.8)]),
    (4, 46.0, 1, [(0.0, 36.0), (30.0, 0.0), (76.0, 0.0), (24.0, 58.0)], [(10.0, 43.0), (73.0, 1.5)]),
    (7, 33.0, 2, [(24.0, 28.0), (60.0, 0.0), (75.0, 0.0), (36.0, 39.0)], [(30.0, 31.0), (71.5, 2.0)]),
];
impl Shoal {
    fn count(&self) -> usize { (FISH[self.sort].0 as f32 * self.left).ceil().max(1.0) as usize }
    fn place(&self, v: Vec2) -> Vec2 { self.at + vec2(v.x, v.y * 0.5) * self.scale }
    /// Where the `i`th fish is at a time, in atlas pixels on the plane of the water: round and round, all the same way, each on a path of its own.
    fn path(&self, i: usize, t: f32) -> Vec2 {
        let r = |s: u32| trait_of(self.id ^ (i as u32) << 20, s);
        let own = self.id as f32 * 0.61 % 50.0;
        let way = if self.id % 2 == 0 { 1.0 } else { -1.0 };
        let a = way * (t * (0.62 + 0.10 * r(61)) + 0.9 * (t * 0.31 + own).sin()) + own + r(62) * 4.2;
        vec2((t * 0.23 + own).sin(), (t * 0.19 + own * 2.0).cos()) * 12.0 + Vec2::from_angle(a) * (18.0 + 26.0 * r(63) + 5.0 * (t * 0.7 + r(64) * TAU).sin())
    }
    /// Dark backs below the surface, and the flash of a flank in a turn.
    pub fn swim(&self, art: &mut Art) {
        let (_, long, ..) = FISH[self.sort];
        let flank = [Color::new(0.72, 0.82, 0.84, 1.0), Color::new(0.50, 0.68, 0.78, 1.0), Color::new(0.88, 0.50, 0.32, 1.0)][self.sort];
        let t = self.time as f32;
        let n = self.count();
        for i in 0..if art.low() { n.div_ceil(2) } else { n } {
            let at = self.path(i, t);
            let d = (self.path(i, t + 0.1) - at).normalize_or(Vec2::X);
            let size = long * (0.8 + 0.35 * trait_of(self.id ^ (i as u32) << 20, 65));
            // `s` runs from the tail fin at -0.7 to the nose at 0.5; the sway grows towards the tail.
            let p = |s: f32, side: f32| self.place(at + d * s * size + d.perp() * size * (side + (t * 8.0 + i as f32 * 2.0 + s * 5.0).sin() * 0.11 * (0.5 - s)));
            let back = Color::new(0.02 * self.light, 0.075 * self.light, 0.10 * self.light, 0.72);
            for (a, b, wa, wb) in [(0.5, 0.34, 0.03, 0.12), (0.34, 0.08, 0.12, 0.165), (0.08, -0.22, 0.165, 0.12), (-0.22, -0.52, 0.12, 0.025), (-0.50, -0.74, 0.025, 0.17)] { art.poly([p(a, -wa), p(a, wa), p(b, wb), p(b, -wb)], back) }
            let flash = (t * 0.9 + i as f32 * 1.9).sin().max(0.0).powi(8);
            let side = Color { r: flank.r * self.light, g: flank.g * self.light, b: flank.b * self.light, a: 0.60 + 0.4 * flash };
            for (a, b, wa, wb) in [(0.44, 0.10, 0.0, 0.11), (0.10, -0.46, 0.11, 0.0)] { art.poly([p(a, 0.03 - wa), p(a, 0.03 + wa), p(b, 0.03 + wb), p(b, 0.03 - wb)], side) }
        }
    }
    /// Now and then a few leap out of the water and fall back.
    pub fn leap(&self, art: &mut Art, spr: Spr) {
        const LONG: f32 = 0.8;
        let (_, _, many, corners, [tail, nose]) = FISH[self.sort];
        let every = 2.6 + 2.4 * trait_of(self.id, 66);
        let t = self.time as f32 + 40.0 * trait_of(self.id, 67);
        let (turn, since) = ((t / every) as u32, t % every);
        let f = art.frame(spr);
        let (mid, lie) = (vec2(tail.0 + nose.0, tail.1 + nose.1) / 2.0, (nose.1 - tail.1).atan2(nose.0 - tail.0));
        for i in 0..many.min(self.count()) {
            let r = |s: u32| trait_of(self.id ^ turn << 12 ^ (i as u32) << 20, s);
            let age = since - 0.22 * i as f32;
            if !(0.0..LONG + 0.5).contains(&age) { continue }
            let way = if trait_of(self.id ^ turn << 12, 68) < 0.5 { 1.0 } else { -1.0 };
            let (far, high) = (26.0 + 12.0 * r(69), 17.0 + 11.0 * r(70));
            let from = self.place(vec2(r(71) - 0.5, r(72) - 0.5) * 44.0 - vec2(way * far / 2.0, 0.0));
            let over = vec2(way * far * self.scale, 0.0);
            for (at, age) in [(from, age), (from + over, age - LONG + 0.05)] {
                let age = age * 14.0;
                if (0.0..crate::fray::CLASH).contains(&age) { crate::fray::draw_clash(art, &crate::fray::Clash { at, way: Vec2::X, age, no: self.id ^ turn, on: crate::fray::Matter::Water, light: self.light, size: self.scale * if self.sort == 0 { 0.8 } else { 1.4 } }, 1.0) }
            }
            let u = age / LONG;
            if u >= 1.0 { continue }
            let at = from + over * u - vec2(0.0, high * 4.0 * u * (1.0 - u) * self.scale);
            let lean = Vec2::from_angle((-4.0 * high * (1.0 - 2.0 * u)).atan2(far) - lie);
            let out = (u.min(1.0 - u) * 9.0).min(1.0);
            let q = corners.map(|c| vec2(c.0, c.1));
            art.piece(spr, q.map(|q| q - vec2(f.ax, f.ay)), q.map(|q| { let v = lean.rotate(q - mid); at + vec2(v.x * way, v.y) * self.scale }), Color { a: out, ..WHITE }, self.light, 3.0, [0.0; 4]);
        }
    }
}

pub fn wet(m: &sim::Map, x: f32, y: f32) -> bool {
    let (x, y) = (x as i32, y as i32);
    m.inside(x, y) && matches!(m.terrain[m.idx(x, y)], WATER | SHALLOW)
}

/// The waterline of a square building with its nearest corner at `foot` on screen and `p` in tiles: only the stretches
/// of its two near sides that stand in water.
pub fn block_line<'a>(m: &'a sim::Map, p: Vec2, foot: Vec2, tile: f32, sink: f32) -> impl Fn(f32) -> Option<f32> + 'a {
    move |x| {
        let back = x.abs() / (tile / 2.0);
        let q = if x > 0.0 { p - vec2(0.05, back.max(0.05)) } else { p - vec2(back.max(0.05), 0.05) };
        wet(m, q.x, q.y).then(|| foot.y - x.abs() * 0.5 - sink)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn waterlines_follow_the_hull() {
        for dir in 0..8 {
            let h = Hull::new(Kind::Galley, dir, 1.0);
            // Bow and stern lie on the waterline or behind the near side, and the bow points where the ship is heading.
            for end in [h.along, -h.along] { assert!(h.near(end.x) >= end.y - 0.01, "{dir}") }
            assert_eq!((h.along.x < -1.0, h.along.x > 1.0), ((1..4).contains(&dir), dir > 4), "{dir}");
            assert_eq!((h.along.y > 1.0, h.along.y < -1.0), (dir < 2 || dir == 7, (3..6).contains(&dir)), "{dir}");
        }
    }
    #[test]
    fn fish_swim_round_their_tile_and_grow_few_with_the_shoal() {
        let shoal = |id, left| Shoal { id, sort: id as usize % 3, at: Vec2::ZERO, scale: 1.0, left, light: 1.0, time: 0.0 };
        for id in 0..30 {
            let s = shoal(id, 1.0);
            for i in 0..s.count() { for t in 0..200 {
                let p = s.path(i, t as f32 * 0.5);
                assert!(p.length() < 68.0 && p.distance(s.path(i, t as f32 * 0.5 + 0.05)) > 0.01, "{id} {i} {t}");
            } }
            assert!(shoal(id, 0.5).count() < s.count() && shoal(id, 0.0).count() == 1);
        }
    }
    #[test]
    fn wakes_close_behind_a_ship_that_stops() {
        let mut w = Wakes::default();
        for i in 0..40 { w.note(1, vec2(i as f32 * 0.1, 0.0), i as f64 * 0.05); }
        assert!(w.note(1, vec2(4.0, 0.0), 2.0) > 0.9);
        assert!(w.note(1, vec2(4.0, 0.0), 3.0) < 0.15);
        w.tidy(20.0);
        assert!(w.0.is_empty());
    }
}
