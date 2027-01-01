//! Burning, smoking and falling buildings. Flames and smoke come from the effects sheet, inside the sprite batch.
use crate::art::*;
use macroquad::prelude::*;

/// Smoke everywhere on the map drifts this way, in screen units per unit risen.
pub const WIND: f32 = 0.42;

/// Modes 4 and 5 of the sprite shader and the scorching of walls. `t` is read from the effects sheet.
pub const BURN: &str = "
/// Soot spreads in patches from the roof down; at the worst places the inside glows through. `high` is 1 at the foot.
vec3 scorch(vec3 c, vec2 at, float much, float high) {
    vec3 n = noise(at * vec2(17.0, 16.0));
    float fine = noise(at * vec2(27.0, 25.0)).b;
    float w = n.r * 0.60 + n.g * 0.24 + fine * 0.18 + clamp(-high, 0.0, 4.0) * 0.035;
    float line = 1.00 - much * 0.50;
    float soot = smoothstep(line - 0.30, line + 0.14, w);
    float hole = smoothstep(line + 0.12, line + 0.26, w);
    float l = dot(c, vec3(0.3, 0.6, 0.1));
    c = mix(c, vec3(0.20, 0.165, 0.14) * (0.35 + 1.7 * l), soot * 0.80);
    c = mix(c, vec3(0.022, 0.017, 0.015), hole * 0.80);
    float rim = smoothstep(line + 0.08, line + 0.14, w) * (1.0 - smoothstep(line + 0.14, line + 0.20, w));
    return c + vec3(1.0, 0.30, 0.05) * rim * smoothstep(0.55, 0.9, much) * (0.22 + 0.20 * sin(time * 3.1 + n.g * 19.0));
}
";

/// How badly a building is hurt, as a share of its health: 0 up to a scratch, 1 about to fall.
pub fn harm(hp: i32, full: i32) -> f32 { ((0.78 - hp as f32 / full.max(1) as f32) / 0.70).clamp(0.0, 1.0) }
/// How strongly it burns: smoke comes first, flames below half health.
pub fn blaze(harm: f32) -> f32 { ((harm - 0.38) / 0.62).clamp(0.0, 1.0) }

/// A place on a sprite that can burn, in atlas pixels from its ground point.
#[derive(Clone, Copy)]
pub struct Hearth { at: Vec2, kind: Seat }
#[derive(Clone, Copy, PartialEq)]
enum Seat { Window, Ridge, Roof }

/// Finds windows and doors (small dark places in a wall), the upper edge of the roof, and places on it.
pub fn hearths(img: &Image, f: Frame) -> Vec<Hearth> {
    let px = img.get_image_data();
    let at = |x: f32, y: f32| px[(f.y + y) as usize * img.width as usize + (f.x + x) as usize];
    let lum = |x: f32, y: f32| { let p = at(x, y); (p[0] as u32 + p[1] as u32 + p[2] as u32) as f32 / 765.0 };
    let mut out = vec![];
    let mut add = |x: f32, y: f32, kind| out.push(Hearth { at: vec2(x - f.ax, y - f.ay), kind });
    let step = (f.w / 26.0).max(5.0);
    let (mut x, mut col) = (step * 2.0, 0);
    while x < f.w - step * 2.0 {
        let top = (0..f.h as i32).find(|y| at(x, *y as f32)[3] > 200).unwrap_or(0) as f32;
        // Every column has an edge against the sky, but only the upper half of the picture is roof.
        if top < f.h * 0.55 {
            if col % 2 == 0 { add(x, top + 5.0, Seat::Ridge) }
            let depth = top + f.h * (0.08 + 0.05 * (col % 3) as f32);
            if at(x, depth)[3] > 250 { add(x, depth, Seat::Roof) }
        }
        let mut y = f.h * 0.35;
        while y < f.h * 0.86 {
            let r = step * 0.5;
            let inside = [(0.0, 0.0), (r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)].iter().all(|(a, b)| at(x + a, y + b)[3] > 250);
            let dark = (lum(x, y) + lum(x, y - r * 0.6) + lum(x, y + r * 0.6)) / 3.0;
            let wall = (lum(x - step * 1.4, y) + lum((x + step * 1.4).min(f.w - 1.0), y)) / 2.0;
            if inside && dark < 0.17 && wall > dark + 0.12 { add(x, y + r, Seat::Window); y += step * 3.0 }
            y += step;
        }
        x += step;
        col += 1;
    }
    out
}

pub fn roll(id: u32, i: usize, seed: u32) -> f32 {
    let h = (id ^ (i as u32).wrapping_mul(0x9E37_79B1) ^ seed.wrapping_mul(0x85EB_CA77)).wrapping_mul(0x2C1B_3C6D);
    ((h ^ h >> 13).wrapping_mul(0x297A_2D39) >> 12 & 4095) as f32 / 4096.0
}
fn cell(i: usize) -> [Vec2; 4] {
    let (x, y) = ((i % 8) as f32 / 8.0, (i / 8) as f32 / 8.0);
    const E: f32 = 1.0 / 1024.0;
    [vec2(x + E, y + E), vec2(x + 0.125 - E, y + E), vec2(x + 0.125 - E, y + 0.125 - E), vec2(x + E, y + 0.125 - E)]
}

/// A flame of one of three breadths standing on `at`, `tall` pixels high. `t` is its own clock.
pub fn flame(art: &mut Art, at: Vec2, kind: usize, tall: f32, flip: bool, t: f64, c: Color) {
    let f = (t * 14.0).rem_euclid(16.0) as f32;
    let i = f as usize % 16;
    let (mut uv, next) = (cell(kind * 16 + i), cell(kind * 16 + (i + 1) % 16));
    let to = next[0] - uv[0];
    if flip { uv.swap(0, 1); uv.swap(2, 3) }
    // The painted flame fills about three quarters of its cell and starts a little above the lower edge.
    let h = tall * 1.35;
    let p = [vec2(-0.5, -0.94), vec2(0.5, -0.94), vec2(0.5, 0.06), vec2(-0.5, 0.06)].map(|q| at + q * h);
    art.push(p, uv, c, [vec4(f.fract(), 4.0, to.x, to.y); 4]);
}
/// A puff of smoke or dust; `thin` 0 is dense, 1 gone.
pub fn puff(art: &mut Art, at: Vec2, r: f32, i: usize, turn: f32, thin: f32, c: Color) { turned(art, at, r, 48 + i % 8, turn, thin, c) }
/// Loose pieces on the effects sheet: a stone, a broken plank, a lump of masonry.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Piece { Stone, Plank, Block }
pub fn piece(art: &mut Art, which: Piece, at: Vec2, r: f32, turn: f32, c: Color) { turned(art, at, r, 58 + which as usize, turn, 0.0, c) }
#[allow(clippy::too_many_arguments)]
fn turned(art: &mut Art, at: Vec2, r: f32, i: usize, turn: f32, thin: f32, c: Color) {
    let (s, k) = turn.sin_cos();
    let p = [vec2(-r, -r), vec2(r, -r), vec2(r, r), vec2(-r, r)].map(|q| at + vec2(q.x * k - q.y * s, q.x * s + q.y * k));
    art.push(p, cell(i), c, [vec4(thin, 5.0, 0.0, 0.0); 4]);
}

/// Flames of a building drawn with its ground point at `foot`. `size` is its width in tiles.
#[allow(clippy::too_many_arguments)]
pub fn flames(art: &mut Art, id: u32, spr: Spr, foot: Vec2, k: f32, size: f32, burn: f32, time: f64, light: f32) {
    if burn <= 0.0 { return }
    let seats = art.hearths(spr);
    if seats.is_empty() { return }
    let most = if art.low() { 3.0 + size } else { 4.0 + size * 3.0 };
    let n = (1.0 + burn * most) as usize;
    // Windows burn first, then the fire breaks through the roof.
    let mut chosen: Vec<(Hearth, usize)> = vec![];
    for i in 0..n * 4 {
        if chosen.len() == n { break }
        let h = seats[(roll(id, i, 1) * seats.len() as f32) as usize];
        if (h.kind != Seat::Window && burn < 0.22 + 0.3 * roll(id, i, 2)) || chosen.iter().any(|(o, _)| o.at.distance(h.at) < 26.0) { continue }
        chosen.push((h, i));
    }
    // At last the roof itself is one great fire.
    let great = chosen.iter().filter(|(h, _)| h.kind == Seat::Roof).map(|c| c.1).next().filter(|_| burn > 0.55);
    chosen.sort_by(|a, b| a.0.at.y.total_cmp(&b.0.at.y));
    for (h, i) in chosen {
        let own = time * (0.85 + 0.4 * roll(id, i, 3) as f64) + roll(id, i, 4) as f64 * 9.0;
        // Fires swell and die down, each in its own time.
        let surge = 0.80 + 0.20 * (own * 1.9).sin() as f32 + 0.12 * (own * 5.3).sin() as f32;
        let (kind, tall) = match h.kind { Seat::Window => (i % 2, 34.0), Seat::Ridge => (1 + i % 2, 50.0), Seat::Roof => (1 + i % 2, 44.0) };
        let (kind, tall) = if great == Some(i) { (2, 105.0) } else { (kind, tall) };
        let tall = tall * (0.60 + 0.8 * roll(id, i, 5).powi(2)) * (0.75 + 0.55 * burn) * surge * k * (0.8 + size * 0.10);
        let at = foot + h.at * k;
        // Light on the wall around it.
        art.puff(at - vec2(0.0, tall * 0.3), tall * 1.15, tall * 0.95, Color::new(1.0, 0.42, 0.10, 0.30 * light), 0.0);
        let own_color = 0.86 + 0.14 * roll(id, i, 6);
        flame(art, at, kind, tall, roll(id, i, 7) < 0.5, own, Color::new(light, own_color * light, own_color * light, 0.93));
        // A second, smaller tongue in front breaks up the outline.
        if burn > 0.45 && h.kind != Seat::Window && !art.low() { flame(art, at + vec2(tall * 0.22 * (roll(id, i, 8) - 0.5), tall * 0.10), 0, tall * 0.62, roll(id, i, 9) < 0.5, own * 1.2 + 3.0, Color::new(light, light, light * 0.9, 0.9)) }
    }
}

/// One column of smoke, the `c`th of something hurt as badly as `harm` says, rising `high` from a place on screen.
#[allow(clippy::too_many_arguments)]
pub fn plume(art: &mut Art, id: u32, c: usize, from: Vec2, high: f32, harm: f32, time: f64, light: f32) {
    let (burn, strong, each) = (blaze(harm), (harm * 1.5).min(1.0), if art.low() { 5 } else { 9 });
    let own = time * (0.15 + 0.04 * roll(id, c, 12) as f64) + roll(id, c, 13) as f64;
    // Oldest first, so that fresh dark smoke lies in front.
    let mut ages: Vec<(f32, usize)> = (0..each).map(|i| { let a = own + i as f64 / each as f64; (a.fract() as f32, i + a as usize * each) }).collect();
    ages.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (a, i) in ages {
        let (r1, r2) = (roll(id, i, 14), roll(id, i, 15));
        let rise = high * a.powf(0.82);
        let at = from + vec2(rise * WIND * (0.35 + a) + (r1 - 0.5) * high * 0.16 * a + (a * 7.0 + r2 * 6.0).sin() * high * 0.025, -rise);
        let r = high * (0.13 + 0.36 * a) * (0.75 + 0.5 * r2) * (0.8 + 0.25 * burn);
        // Burning timber smokes brown-black and pales as it spreads.
        let g = (0.62 - 0.40 * burn + 0.30 * a + 0.08 * r1).min(0.80);
        let alpha = (a * 9.0).min(1.0) * (1.0 - a).powf(0.7) * (0.42 + 0.50 * strong) * light;
        puff(art, at, r, i, (r1 - 0.5) * 1.6 + a * (r2 - 0.5) * 1.4, a * 0.35, Color::new(g * 1.02 * light, g * light, g * 0.99 * light, alpha));
    }
}

/// Smoke and sparks of a building, drawn after everything that stands on the ground because they rise above it.
#[allow(clippy::too_many_arguments)]
pub fn smoke(art: &mut Art, id: u32, spr: Spr, foot: Vec2, k: f32, size: f32, harm: f32, time: f64, light: f32) {
    let burn = blaze(harm);
    let seats = art.hearths(spr);
    if harm <= 0.12 || seats.is_empty() { return }
    let low = art.low();
    let columns = if burn > 0.5 && size > 2.0 && !low { 3 } else if burn > 0.2 { 2 } else { 1 };
    let roofs = seats.iter().filter(|h| h.kind != Seat::Window).copied().collect::<Vec<_>>();
    if roofs.is_empty() { return }
    let high = (75.0 + 150.0 * harm) * k * (0.7 + size * 0.14);
    for c in 0..columns {
        let from = foot + roofs[(roll(id, c, 11) * roofs.len() as f32) as usize].at * k;
        plume(art, id, c, from, high, harm, time, light);
    }
    if burn < 0.3 || low { return }
    for i in 0..(burn * 5.0 * size) as usize {
        let a = (time * (0.32 + 0.2 * roll(id, i, 16) as f64) + roll(id, i, 17) as f64).fract() as f32;
        let from = foot + seats[(roll(id, i, 18) * seats.len() as f32) as usize].at * k;
        let sway = (a * 9.0 + roll(id, i, 19) * 6.0).sin() * 7.0 * k;
        let at = from + vec2(a * a * high * WIND + sway, -a * high * (0.5 + 0.4 * roll(id, i, 20)));
        let r = (1.0 + 1.1 * roll(id, i, 21)) * (1.0 - 0.5 * a) * k.max(0.35) * 1.5;
        art.puff(at, r, r, Color::new(1.0, 0.62 - 0.3 * a, 0.18, (1.0 - a) * light), 0.25);
    }
}

/// Seconds a building takes to come down, and how long its rubble lies.
pub const FALL: f32 = 1.7;
pub const RUBBLE: f64 = 24.0;

/// How far down a falling building is at the place `x`, 0 to 1 across it, `age` seconds after its last blow. It shudders, sags
/// where it was weakest, and comes down piece after piece; a `slim` one (0 to 1), a tower, comes down more in one piece, one side first.
pub fn fallen(id: u32, x: f32, age: f32, slim: f32) -> f32 {
    // Neighbours are far apart in turn, so that no building comes down in one piece.
    let at = |i: usize| ((i * 2 + id as usize % 5) % 5) as f32 / 5.0 + 0.2 * roll(id, i, 35);
    let (i, f) = ((x * 4.0).min(3.99) as usize, (x * 4.0).fract());
    let weak = at(i) + (at(i + 1) - at(i)) * f * f * (3.0 - 2.0 * f);
    let begins = 0.18 + 0.75 * (weak * (1.0 - slim) * (1.0 - slim) + slim * (0.3 + 0.18 * if id % 2 == 0 { x } else { 1.0 - x }));
    let k = ((age - begins) / (FALL - 0.93)).clamp(0.0, 1.0);
    (0.04 * (age / 0.3).min(1.0) * weak * (1.0 - slim)).max(k * k)
}
/// Dust of a falling building, then thin smoke from the ruin. `age` in seconds, `at` the middle of its ground.
pub fn ruin(art: &mut Art, id: u32, at: Vec2, half: f32, z: f32, age: f32, time: f64, light: f32) {
    if age < 6.0 {
        let n = if art.low() { 12 } else { 34 };
        for i in 0..n {
            // One cloud goes up with every piece that comes down; every third rolls outwards along the ground.
            let since = age - FALL * 0.75 * i as f32 / n as f32;
            if since <= 0.0 { continue }
            let (a, r1, r2, rolls) = ((since / (2.6 + 1.6 * roll(id, i, 31))).min(1.0), roll(id, i, 32), roll(id, i, 33), i % 3 == 0);
            let turn = r1 * std::f32::consts::TAU;
            let out = half * if rolls { 0.55 + 1.15 * a.powf(0.4) } else { 0.10 + 0.55 * r2 + 0.45 * a.powf(0.45) };
            let up = if rolls { 0.10 + 0.12 * a } else { (0.12 + 0.85 * r2) * a.sqrt() };
            let p = at + vec2(turn.cos() * out + a * a * half * 0.9, turn.sin() * out * 0.5 - half * up);
            let r = half * (0.34 + 0.50 * a) * (0.7 + 0.6 * r2) * if rolls { 0.8 } else { 1.0 };
            let c = Color::new(0.80 * light, 0.72 * light, 0.60 * light, (since * 6.0).min(1.0) * (1.0 - a) * 0.75);
            if i % 2 == 0 { art.puff(p, r * 1.2, r, Color { r: c.r * 0.82, g: c.g * 0.82, b: c.b * 0.80, a: c.a * 0.7 }, 1.0) }
            puff(art, p, r, i, r1 * 5.0 + a * (r2 - 0.5), a * 0.45, c);
        }
    }
    let left = 1.0 - (age / (RUBBLE as f32 * 0.8)).min(1.0);
    if left <= 0.0 || age < 0.5 { return }
    for i in 0..if art.low() { 4 } else { 7 } {
        let a = (time * 0.16 + i as f64 / 7.0).fract() as f32;
        let (r1, high) = (roll(id, i, 34), 70.0 * z + half * 0.5);
        let p = at + vec2((r1 - 0.5) * half * 0.7 + a * high * WIND, -a * high);
        puff(art, p, high * (0.10 + 0.20 * a), i, r1 * 4.0, a * 0.6, Color::new(0.42 * light, 0.40 * light, 0.40 * light, (a * 8.0).min(1.0) * (1.0 - a) * 0.5 * left));
    }
}

/// A powder ship going up, `age` seconds ago, seen at zoom `z`.
pub fn blast(art: &mut Art, id: u32, at: Vec2, z: f32, age: f32, time: f64, light: f32) {
    const LAST: f32 = 0.9;
    if age < LAST {
        let k = age / LAST;
        art.puff(at - vec2(0.0, 30.0 * z), 150.0 * z, 110.0 * z, Color::new(1.0, 0.55, 0.18, (1.0 - k).powi(2) * light), 0.0);
        for i in 0..if art.low() { 6 } else { 12 } {
            let (r, turn) = (roll(id, i, 51), roll(id, i, 52) * std::f32::consts::TAU);
            let out = vec2(turn.cos(), turn.sin() * 0.5 - 0.35) * 80.0 * z * k.sqrt() * (0.4 + 0.6 * r);
            flame(art, at + out, i % 3, (40.0 + 60.0 * r) * z * (1.0 - k * k), r < 0.5, time * 1.5 + i as f64, Color::new(light, light, light, 1.0 - k * k));
        }
    }
    ruin(art, id, at, 62.0 * z, z, age, time, light);
}

/// What a ruin `size` tiles wide leaves, back to front: sprite, offset in tiles, scale and mirroring.
pub fn heap(id: u32, size: f32) -> Vec<(&'static str, Vec2, f32, bool)> {
    // One picture serves two by two tiles; larger ruins take several.
    let r = (size / 2.0 - 1.0).max(0.0);
    let mut out: Vec<(&str, Vec2, f32, bool)> = if r == 0.0 { vec![("rubble", Vec2::ZERO, size / 2.0, false)] } else { [(-r, -r), (r, -r), (-r, r), (r, r)].map(|(x, y)| ("rubble", vec2(x, y), 1.0, roll(id, (x + 2.0 * y + 9.0) as usize, 44) < 0.5)).into() };
    out.sort_by(|a, b| (a.1.x + a.1.y).total_cmp(&(b.1.x + b.1.y)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fire_grows_with_damage() {
        assert_eq!((harm(100, 100), blaze(harm(60, 100))), (0.0, 0.0));
        assert!(harm(60, 100) > 0.12 && blaze(harm(40, 100)) > 0.0 && blaze(harm(8, 100)) == 1.0);
    }
    #[test]
    fn a_building_comes_down_piece_by_piece_but_all_the_way() {
        for id in 0..50 {
            let at = |age: f32| -> Vec<f32> { (0..=8).map(|i| fallen(id, i as f32 / 8.0, age, 0.0)).collect() };
            assert!(at(0.15).iter().all(|k| *k < 0.06) && at(FALL).iter().all(|k| *k > 0.999));
            let mid = at(0.9);
            assert!(mid.iter().fold(0.0f32, |a, b| a.max(*b)) - mid.iter().fold(1.0f32, |a, b| a.min(*b)) > 0.05, "{mid:?}");
        }
    }
    #[test]
    fn rubble_stays_on_its_ground() {
        for id in 0..50 { for size in 1..=4 { assert!(heap(id, size as f32).iter().all(|(_, p, ..)| p.abs().max_element() <= size as f32 / 2.0)) } }
    }
}
