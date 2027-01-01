//! Mountains and the faces of cliffs: the land itself folded up over every tile of rock, only drawn, never simulated. Worked out once
//! for a map; the shader (mode 9.75 of the sprite shader) adds the grain of the rock.
use crate::{art::*, town::{RAY, UP}, view::{noise, ART, RISE, TW}};
use macroquad::prelude::*;
use sim::{Map, DRY, LUSH, R_NONE, R_CLIFF, R_ROCK, R_TREE, WATER};

/// Steps along the side of a tile.
const S: usize = 6;
const W: usize = S + 1;
/// Steps of `Map::height` in the height of one tile.
const STEPS: f32 = UP * TW / ART / RISE;

/// `h` in tiles above the ground, `edge` how firmly the rock covers what lies under it, `sun` its light, `flat` 1 where level.
#[derive(Clone, Copy, Default)]
struct Point { h: f32, edge: f32, light: Vec3, flat: f32 }

pub struct Fold { points: Box<[Point; W * W]>, pub high: f32 }

/// By tile; None where there is no rock.
pub struct Relief {
    folds: Vec<Option<Fold>>,
    /// How dark the ground lies in the shade of a mountain, 0 to 1, at the same points; also under its thin foot.
    shades: Vec<Option<Box<[f32; W * W]>>>,
    /// Height of the land itself at the corners of the tiles, in tiles.
    land: Vec<f32>,
    /// How dry (up to 1) or lush (down to -1) it is around the corners of the tiles: rock changes its colour as gradually as the ground.
    clime: Vec<f32>,
    n: i32,
}

/// Sharp crests with smaller ones branching off, 0 to 1.
fn crests(x: f32, y: f32) -> f32 {
    // Bent, so that no crest runs straight.
    let (x, y) = (x + (noise(x, y, 3.1, 91) - 0.5) * 2.2, y + (noise(x, y, 3.1, 92) - 0.5) * 2.2);
    let (mut sum, mut part, mut all) = (0.0, 1.0, 0.0);
    for (i, (size, weight)) in [(4.6, 1.0), (2.1, 0.52), (1.0, 0.27), (0.48, 0.13)].into_iter().enumerate() {
        let r = 1.0 - (2.0 * noise(x + i as f32 * 17.3, y - i as f32 * 9.1, size, 93 + i as u32) - 1.0).abs();
        let r = r * r;
        sum += r * weight * part;
        all += weight;
        part = (r * 1.7).min(1.0);
    }
    sum / all
}

impl Relief {
    pub fn new(m: &Map) -> Relief {
        let n = m.n;
        let rock = |x: i32, y: i32| !m.inside(x, y) || m.res[m.idx(x, y)] == R_ROCK;
        // The foot of a mountain reaches a little over the tiles around it, but not over what grows there.
        let near = |x: i32, y: i32| (-1..=1).any(|b| (-1..=1).any(|a| m.inside(x + a, y + b) && m.res[m.idx(x + a, y + b)] >= R_ROCK));
        let on: Vec<bool> = (0..m.res.len()).map(|t| { let (x, y) = m.xy(t); m.res[t] >= R_ROCK || (matches!(m.res[t], R_NONE | R_TREE) && m.terrain[t] < WATER && near(x, y)) }).collect();
        // How deep a place lies inside the rock, in tiles; below 0 outside.
        let depth = |x: f32, y: f32| {
            let (tx, ty) = (x.floor() as i32, y.floor() as i32);
            let inner = rock(tx, ty);
            let mut best = 5.0f32;
            for (a, b) in (-5..=5).flat_map(|b| (-5..=5).map(move |a| (tx + a, ty + b))) {
                if rock(a, b) == inner { continue }
                let (dx, dy) = ((a as f32 - x).max(x - a as f32 - 1.0).max(0.0), (b as f32 - y).max(y - b as f32 - 1.0).max(0.0));
                best = best.min(dx.hypot(dy));
            }
            if inner { best } else { -best }
        };
        let height = |x: f32, y: f32| {
            let d = depth(x, y) + 0.28 + (noise(x, y, 1.7, 97) - 0.5) * 0.7 + (noise(x, y, 0.6, 98) - 0.5) * 0.3;
            if d <= 0.0 { return (0.0, 0.0) }
            // Flat at the foot, so that it runs out into the land.
            let rise = 4.1 * (1.0 - (-(d / 2.3).powf(1.45)).exp());
            (rise * (0.26 + 1.05 * crests(x, y)), d)
        };
        let bare = Relief { folds: (0..m.res.len()).map(|_| None).collect(), shades: vec![], land: m.height.iter().map(|h| *h as f32 / STEPS).collect(), clime: vec![], n };
        let clime = (0..(n + 1) * (n + 1)).map(|i| {
            let (x, y) = (i % (n + 1), i / (n + 1));
            let around = (-2..2).flat_map(|b| (-2..2).map(move |a| (x + a, y + b))).filter(|p| m.inside(p.0, p.1));
            let (sum, all) = around.fold((0, 0), |s, (a, b)| { let c = m.climate[m.idx(a, b)]; (s.0 + (c == DRY) as i32 - (c == LUSH) as i32, s.1 + 1) });
            sum as f32 / all as f32
        }).collect();
        let cliff: Vec<bool> = (0..m.res.len()).map(|t| { let (x, y) = m.xy(t); (-1..=1).any(|b| (-1..=1).any(|a| m.inside(x + a, y + b) && m.res[m.idx(x + a, y + b)] == R_CLIFF)) }).collect();
        // Rock shows wherever the land itself is that steep.
        let face = |x: f32, y: f32| {
            let steep = bare.fall(x, y).length();
            // The gentle back of a cliff rises about 0.23 a tile and stays open ground.
            let d = smooth(0.36, 0.74, steep + (noise(x, y, 0.8, 95) - 0.5) * 0.2);
            // Few and broad buttresses: small bumps would only throw blots of shade that follow nothing.
            (d * (0.04 + 0.5 * crests(x * 1.15, y * 1.15)), d)
        };
        let mut folds: Vec<Option<Fold>> = (0..m.res.len()).map(|t| on[t].then(|| {
            let (x, y) = m.xy(t);
            let mut high = 0.0f32;
            let points = Box::new(std::array::from_fn(|i| {
                let (px, py) = (x as f32 + (i % W) as f32 / S as f32, y as f32 + (i / W) as f32 / S as f32);
                let (h, d) = height(px, py);
                let (mut g, mut e) = if cliff[t] { face(px, py) } else { (0.0, 0.0) };
                // The low tips stop people too, so they must not look like open ground.
                if m.res[t] == R_CLIFF {
                    e = e.max(1.2 * (px.fract().min(1.0 - px.fract()) * py.fract().min(1.0 - py.fract()) * 16.0).min(0.6));
                    g = g.max(0.12 * e);
                }
                high = high.max(h).max(g);
                Point { h: h.max(g), edge: (d / 0.8).min(1.0).max(e), ..Default::default() }
            }));
            Fold { points, high }
        })).collect();
        let (shades, land);
        let light: Vec<Option<Vec<(f32, f32, f32)>>> = {
            let r = Relief { folds: std::mem::take(&mut folds), shades: vec![], land: bare.land, clime: vec![], n };
            // Reaches as far as the highest crest throws its shadow.
            shades = (0..m.res.len()).map(|t| {
                let (x, y) = m.xy(t);
                if m.terrain[t] >= WATER || !(-4..=4).any(|b| (-4..=4).any(|a| m.inside(x + a, y + b) && m.res[m.idx(x + a, y + b)] >= R_ROCK)) { return None }
                let s: Box<[f32; W * W]> = Box::new(std::array::from_fn(|i| {
                    let (px, py) = (x as f32 + (i % W) as f32 / S as f32, y as f32 + (i / W) as f32 / S as f32);
                    let h = r.top(px, py);
                    1.0 - (1.0 - r.hidden(px, py, h)) * (1.0 - 0.45 * (1.0 - r.sky(px, py, h)).max(0.0))
                }));
                s.iter().any(|s| *s > 0.02).then_some(s)
            }).collect();
            let out = (0..m.res.len()).map(|t| r.folds[t].as_ref().filter(|f| f.high > 0.0).map(|f| {
                let (x, y) = m.xy(t);
                (0..W * W).map(|i| {
                    let (px, py) = (x as f32 + (i % W) as f32 / S as f32, y as f32 + (i / W) as f32 / S as f32);
                    let h = f.points[i].h + r.ground(px, py);
                    let e = 1.0 / S as f32;
                    let slope = (vec2(r.at(px - e, py) - r.at(px + e, py), r.at(px, py - e) - r.at(px, py + e)) / (2.0 * e) + r.fall(px, py)).extend(1.0).normalize();
                    let to_sun = vec3(-RAY.x, -RAY.y, 1.0).normalize();
                    // Crests in the way of the sun, and how much of the sky the slopes around leave open.
                    (slope.dot(to_sun).max(0.0) * (1.0 - r.hidden(px, py, h)), r.sky(px, py, h), slope.z)
                }).collect()
            })).collect();
            (folds, land) = (r.folds, r.land);
            out
        };
        for (t, (f, l)) in folds.iter_mut().zip(light).enumerate() {
            match (f.as_mut(), l) {
                (Some(f), Some(l)) => for (i, (p, (sun, sky, flat))) in f.points.iter_mut().zip(l).enumerate() {
                    // Warm sun, blue sky.
                    let c = vec3(1.02, 0.95, 0.82) * sun * 1.06 + vec3(0.39, 0.42, 0.48) * sky;
                    let (x, y) = m.xy(t);
                    let tone = 0.86 + 0.28 * noise(x as f32 + (i % W) as f32 / S as f32, y as f32 + (i / W) as f32 / S as f32, 2.7, 99);
                    (p.light, p.flat) = ((c * tone / 1.6).min(Vec3::ONE), flat)
                },
                _ => *f = None,
            }
        }
        Relief { folds, shades, land, clime, n }
    }

    /// How much of the sun crests in its way keep from a place `h` above the ground: the same for rock and for level land, so
    /// that a shadow runs from one onto the other. Softer the farther away the crest is.
    fn hidden(&self, x: f32, y: f32, h: f32) -> f32 {
        let over = (1..22).map(|k| k as f32 * 0.2).map(|s| (self.top(x - RAY.x * s, y - RAY.y * s) - h - s) / (0.34 + 0.16 * s)).fold(0.0, f32::max);
        smooth(0.0, 1.0, over)
    }
    /// How much of the sky the slopes around leave open, 1 on level ground.
    fn sky(&self, x: f32, y: f32, h: f32) -> f32 {
        let around = [(0.7, 0.0), (-0.7, 0.0), (0.0, 0.7), (0.0, -0.7), (0.3, 0.3), (-0.3, -0.3)].iter().map(|(a, b)| self.top(x + a, y + b)).sum::<f32>() / 6.0;
        (1.0 - (around - h) * 0.75).clamp(0.35, 1.15)
    }

    /// Lays the shade of the mountains over the ground of a tile.
    pub fn shade(&self, art: &mut Art, t: usize, (x, y): (i32, i32), scale: f32, on: impl Fn(Vec2) -> Vec2) {
        let Some(s) = &self.shades[t] else { return };
        let step = steps(art, scale);
        let mut all = [(Vec2::ZERO, WHITE); W * W];
        for b in (0..W).step_by(step) { for a in (0..W).step_by(step) {
            all[b * W + a] = (on(vec2(x as f32 + a as f32 / S as f32, y as f32 + b as f32 / S as f32)), Color::new(0.03, 0.035, 0.07, 0.6 * s[b * W + a]));
        } }
        for j in (0..S).step_by(step) { for i in (0..S).step_by(step) {
            let q = [(i, j), (i + step, j), (i + step, j + step), (i, j + step)].map(|(a, b)| all[b * W + a]);
            if q.iter().any(|q| q.1.a > 0.01) { art.veil(q) }
        } }
    }

    pub fn fold(&self, t: usize) -> Option<&Fold> { self.folds[t].as_ref() }

    /// Height of the rock at a place, in tiles above the ground.
    pub fn at(&self, x: f32, y: f32) -> f32 {
        if x < 0.0 || y < 0.0 || x >= self.n as f32 || y >= self.n as f32 { return 0.0 }
        let Some(f) = &self.folds[(y as i32 * self.n + x as i32) as usize] else { return 0.0 };
        let (u, v) = (x.fract() * S as f32, y.fract() * S as f32);
        let (i, j) = ((u as usize).min(S - 1), (v as usize).min(S - 1));
        let (u, v, p) = (u - i as f32, v - j as f32, |a: usize, b: usize| f.points[(j + b) * W + i + a].h);
        (p(0, 0) * (1.0 - u) + p(1, 0) * u) * (1.0 - v) + (p(0, 1) * (1.0 - u) + p(1, 1) * u) * v
    }

    /// Height of the land under it.
    fn ground(&self, x: f32, y: f32) -> f32 { self.between(&self.land, x, y) }
    /// What lies between values given at the corners of the tiles.
    fn between(&self, corners: &[f32], x: f32, y: f32) -> f32 {
        let lim = self.n as f32 - 0.001;
        let (x, y) = (x.clamp(0.0, lim), y.clamp(0.0, lim));
        let (i, u, v) = (y as usize * (self.n as usize + 1) + x as usize, x.fract(), y.fract());
        let p = |k: usize| corners[i + k];
        let below = self.n as usize + 1;
        (p(0) * (1.0 - u) + p(1) * u) * (1.0 - v) + (p(below) * (1.0 - u) + p(below + 1) * u) * v
    }
    /// Which way the land falls and how steeply, over more than a tile: its flat facets are not to show in the rock.
    fn fall(&self, x: f32, y: f32) -> Vec2 {
        const E: f32 = 0.7;
        vec2(self.ground(x - E, y) - self.ground(x + E, y), self.ground(x, y - E) - self.ground(x, y + E)) / (2.0 * E)
    }
    fn top(&self, x: f32, y: f32) -> f32 { self.at(x, y) + self.ground(x, y) }

    /// Whether rock stands between the viewer and somebody with his feet at `p`.
    pub fn hides(&self, p: Vec2) -> bool { (1..14).map(|k| k as f32 * 0.45).any(|s| self.at(p.x + s, p.y + s) * UP > s * 64.0 + 26.0) }

    /// Draws one tile of rock. `on` puts a place on the map on the screen, `lit` is the light of the fog of war there.
    pub fn draw(&self, art: &mut Art, m: &Map, t: usize, scale: f32, on: impl Fn(Vec2) -> Vec2, lit: impl Fn(Vec2) -> f32, white: f32) {
        let Some(f) = self.fold(t) else { return };
        let (x, y) = m.xy(t);
        let step = steps(art, scale);
        let n = S / step;
        let mode = 9.75;
        let v = |i: usize| {
            let q = &f.points[i];
            let p = vec2(x as f32 + (i % W) as f32 / S as f32, y as f32 + (i / W) as f32 / S as f32);
            let snow = if white > 0.0 { white * (0.04 + 0.92 * smooth(0.50, 0.88, q.flat) + 0.11 * q.h) } else { 0.0 };
            // The grain of the rock is laid out as the viewer sees it, so steep faces do not stretch it.
            let grain = vec2((p.x - p.y) * 64.0, (p.x + p.y) * 32.0 - (q.h + self.ground(p.x, p.y)) * UP);
            let (c, clime) = (q.light, self.between(&self.clime, p.x, p.y));
            (on(p) - vec2(0.0, q.h * UP * scale), grain, Color::new(c.x, c.y, c.z, q.edge), vec4(lit(p), mode, snow, if clime > 0.0 { clime } else { clime * q.flat }))
        };
        let mut all = [(Vec2::ZERO, Vec2::ZERO, WHITE, Vec4::ZERO); W * W];
        for b in 0..=n { for a in 0..=n { let i = (b * W + a) * step; all[i] = v(i) } }
        // From the back to the front, without what is turned away.
        for d in 0..2 * n - 1 { for i in d.saturating_sub(n - 1)..=d.min(n - 1) {
            let at = |a: usize, b: usize| (b * W + a) * step;
            let j = d - i;
            let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            if q.iter().all(|&k| f.points[k].edge <= 0.0) { continue }
            let q = q.map(|k| all[k]);
            if (q[2].0 - q[0].0).perp_dot(q[3].0 - q[1].0) <= 0.0 { continue }
            art.mesh(q);
        } }
    }
}

/// Points left out along a tile, by how large it is on the screen.
fn steps(art: &Art, scale: f32) -> usize { if scale > 0.42 && !art.low() { 1 } else if scale > 0.3 { 2 } else { 3 } }
fn smooth(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }

#[test]
fn mountains_stand_on_their_rock_and_join_from_tile_to_tile() {
    let (m, starts) = sim::generate(sim::MapKind::Alps, Default::default(), 2, 1);
    let r = Relief::new(&m);
    assert!(r.folds.iter().flatten().any(|f| f.high > 1.8), "no peaks");
    assert!(starts.iter().all(|s| r.fold(m.idx(s.0, s.1)).is_none()));
    for t in 0..m.res.len() {
        let (x, y) = m.xy(t);
        if m.res[t] == R_ROCK && x + 1 < m.n && m.res[t + 1] == R_ROCK {
            if let (Some(a), Some(b)) = (r.fold(t), r.fold(t + 1)) { for j in 0..W { assert!((a.points[j * W + S].h - b.points[j * W].h).abs() < 1e-3, "a gap at {x} {y}") } }
        }
    }
}

#[test]
fn rock_shows_wherever_a_cliff_stops_people() {
    let (m, _) = sim::generate(sim::MapKind::Arabia, Default::default(), 4, 2);
    let r = Relief::new(&m);
    let cliffs: Vec<usize> = (0..m.res.len()).filter(|&t| m.res[t] == R_CLIFF).collect();
    assert!(cliffs.len() > 20);
    for t in cliffs { assert!(r.fold(t).unwrap().points.iter().filter(|p| p.edge > 0.5).count() > 8, "{:?} looks open", m.xy(t)) }
}
