//! What a fight leaves in the air and on the ground: sparks, splinters, dust, and shot flying or fallen. Decoration only:
//! it is worked out from what is on screen anyway and never says more than that.
use crate::{art::*, fire::{piece, puff, roll, Piece, WIND}, motion::trait_of};
use macroquad::prelude::*;
use sim::*;
use std::f32::consts::TAU;

/// What a weapon meets.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Matter { Steel, Cloth, Wood, Stone, Earth, Water }
/// What the `no`th blow at one of these meets. Shields and mail catch some of them.
pub fn matter(kind: Kind, no: u32) -> Matter {
    let s = &BASE[kind as usize];
    if matches!(kind, Kind::Wall | Kind::Gate | Kind::Castle | Kind::Wonder | Kind::Stronghold | Kind::TradingPost | Kind::Caravanserai | Kind::Tower | Kind::BombardTower | Kind::TownCenter | Kind::Monastery | Kind::University) { Matter::Stone }
    else if s.class & (class::BLD | class::SHIP) != 0 || engine(kind) { Matter::Wood }
    else if s.armor != [0; 2] && trait_of(no, 42) < 0.65 { Matter::Steel } else { Matter::Cloth }
}
/// A blow that has just landed: `at` and `way` on screen, `age` in ticks, `size` 1 for a sword.
#[derive(Clone, Copy)]
pub struct Clash { pub at: Vec2, pub way: Vec2, pub age: f32, pub no: u32, pub on: Matter, pub light: f32, pub size: f32 }
/// Ticks a clash can be seen.
pub const CLASH: f32 = 7.0;
/// What is drawn for a share of the fighters only, and the most of each at once; in larger battles each stands for several.
#[derive(Clone, Copy)]
pub enum Sort { Clash, Sweep, Hooves }
const MOST: [usize; 3] = [24, 24, 30];

/// Where and how a shot ends: a place on the ground in tiles, how many tiles above it, and whether it stays there.
#[derive(Clone, Copy)]
pub struct End { pub at: Vec2, pub high: f32, pub stays: bool }
/// A spent arrow, in the ground, in a wall or, for a moment, in someone (`who`, then `at` is relative to him). `way` is its direction on screen.
pub struct Spent { pub at: Vec2, pub high: f32, pub way: Vec2, pub kind: Kind, pub born: f64, pub who: u32 }
/// The same moment for whatever it struck; `way` on screen.
pub struct Hit { pub at: Vec2, pub high: f32, pub way: Vec2, pub on: Matter, pub born: f64, pub no: u32 }
/// Seconds a struck unit carries an arrow.
pub const CARRIED: f64 = 1.6;
/// Seconds an arrow stays where it fell, and the most of them.
pub const SPENT: f64 = 9.0;
const LITTER: usize = 140;

/// Something heavy has come down here: a boulder, a ram, a whole building, or, with nothing to break, horses at full tilt.
#[derive(Clone, Copy)]
pub struct Crash {
    /// Where, in tiles, and how many tiles above the ground.
    pub at: Vec2, pub high: f32,
    pub on: Matter,
    /// The middle of the building it struck and half its width; 0 on open ground.
    pub mid: Vec2, pub half: f32,
    /// The way it flew, in tiles.
    pub way: Vec2,
    /// 1 for the stone of a mangonel.
    pub force: f32,
    pub born: f64,
}
impl Crash {
    /// Only dust.
    pub fn dust(at: Vec2, born: f64) -> Crash { Crash { at, high: 0.0, on: Matter::Cloth, mid: at, half: 0.0, way: Vec2::ZERO, force: 0.75, born } }
    /// The smoke of a gun.
    pub fn smoke(at: Vec2, force: f32, born: f64) -> Crash { Crash { high: 0.5, force, ..Crash::dust(at, born) } }
    pub fn seed(&self) -> u32 { (self.at.x * 977.0) as u32 ^ (self.at.y * 64.0) as u32 ^ ((self.born * 8.0) as u32) << 12 }
    fn pieces(&self, low: bool) -> usize {
        let n = match self.on { Matter::Cloth => return 0, Matter::Water => 7.0, _ => 11.0 } * self.force.min(2.6);
        n as usize / if low { 2 } else { 1 }
    }
    /// Where the `i`th piece it knocks loose is `age` seconds later, in tiles; how high; how far it has turned; and whether it has come to rest.
    fn flung(&self, i: usize, age: f32) -> Option<(Vec2, f32, f32, bool)> {
        let id = self.seed();
        let r = |s: u32| roll(id, i, s);
        // A building sheds its pieces while it falls, a blow all at once.
        let t = age - if self.force > 2.0 { 1.3 * r(81) } else { 0.05 * r(81) };
        if t < 0.0 { return None }
        // Out of the wall that was struck, more to the near side, where they are seen.
        let d = (Vec2::from_angle(r(82) * TAU) - self.way * 0.7 + if self.half > 0.0 { vec2(0.45, 0.45) } else { Vec2::ZERO }).normalize_or(Vec2::X);
        let edge = if self.half > 0.0 { self.half / d.abs().max_element() } else { 0.0 };
        let (from, end) = (if self.force > 2.0 { self.mid + d * edge * 0.7 } else { self.at }, self.mid + d * (edge + 0.12 + (0.25 + 0.75 * r(83)) * self.force.min(1.6)));
        let (last, peak) = (0.50 + 0.35 * r(84), (0.35 + 0.75 * r(85)) * self.force.min(1.5));
        let turn = r(86) * TAU + (r(87) - 0.5) * 16.0 * t.min(last);
        let u = t / last;
        if u < 1.0 { return Some((from.lerp(end, u), self.high * (1.0 - u) + peak * 4.0 * u * (1.0 - u), turn, false)) }
        // One small bounce.
        let b = ((t - last) / 0.18).min(1.0);
        Some((end + d * 0.10 * b, 0.10 * 4.0 * b * (1.0 - b), turn, b >= 1.0))
    }
}
/// Seconds that debris and the mark of a boulder stay.
const SCAR: f64 = 16.0;
const CRASHES: usize = 24;

#[derive(Default)]
pub struct Fray {
    pub clashes: Vec<Clash>,
    /// How many of each `Sort` there were in the last frame, shown or not, and so far in this one.
    wanted: [usize; 3],
    count: [usize; 3],
    pub spent: Vec<Spent>,
    pub crashes: Vec<Crash>,
    pub hits: Vec<Hit>,
    /// Shots that hit something in this tick: where, and the way they flew.
    pub landed: Vec<(Vec2, Vec2)>,
}

impl Fray {
    pub fn begin(&mut self, now: f64) {
        self.clashes.clear();
        self.wanted = std::mem::take(&mut self.count);
        self.spent.retain(|s| now - s.born < if s.who != 0 { CARRIED } else { SPENT });
        self.crashes.retain(|c| now - c.born < SCAR);
        self.hits.retain(|h| (now - h.born) as f32 * TICKS_PER_SEC as f32 <= CLASH);
    }
    /// Whether one more may be drawn; which ones are left out does not change from frame to frame.
    pub fn room(&mut self, sort: Sort, no: u32) -> bool {
        let i = sort as usize;
        self.count[i] += 1;
        trait_of(no, 41) * self.wanted[i] as f32 <= MOST[i] as f32 && self.count[i] <= self.wanted[i].max(MOST[i])
    }
    pub fn stick(&mut self, s: Spent) {
        if self.spent.len() >= LITTER { self.spent.remove(0); }
        self.spent.push(s);
    }
    pub fn crash(&mut self, c: Crash) {
        if self.crashes.len() >= CRASHES { self.crashes.remove(0); }
        self.crashes.push(c);
    }
    /// How far, in screen units at zoom 1, a building at `p` is knocked off its place now by what has just struck it.
    pub fn jolt(&self, p: Vec2, half: f32, now: f64) -> Vec2 {
        self.crashes.iter().filter(|c| c.half > 0.0 && c.force <= 2.0 && c.mid.distance(p) <= half + 0.6).map(|c| {
            let t = (now - c.born) as f32;
            vec2((c.way.x - c.way.y).signum() * 3.2, 1.1) * c.force * (-t * 9.0).exp() * (t * 38.0).cos() * (t < 0.6) as u8 as f32
        }).sum::<Vec2>().clamp_length_max(5.0)
    }
    /// How far the whole picture shakes, in screen units. `seen` tells how near the middle of the screen a place is, 0 outside.
    pub fn shake(&self, now: f64, seen: impl Fn(Vec2) -> f32) -> Vec2 {
        self.crashes.iter().filter(|c| c.on != Matter::Cloth && c.force >= 1.0 && now - c.born < 0.9).map(|c| {
            let (t, long) = ((now - c.born) as f32, if c.force > 2.0 { 3.5 } else { 9.0 });
            vec2((t * 61.0).sin(), (t * 47.0 + 1.0).sin() * 0.7) * 1.5 * c.force * (-t * long).exp() * seen(c.at)
        }).sum::<Vec2>().clamp_length_max(4.0)
    }
}

/// Where a shot is seen to end: one that missed (target 0) lies where it landed.
/// `mark` is where the target is seen now, if it is seen. A shot flies where it was aimed; only once it is `down` does it show whether the target dodged.
pub fn end(w: &World, s: &Shot, mark: Option<Vec2>, down: bool) -> End {
    let no = s.prof.src ^ s.launched << 9;
    let to = vec2(s.to.0 as f32, s.to.1 as f32) / FP as f32;
    let stone = heavy(&s.prof);
    if s.prof.kind == Kind::FireShip { return End { at: to, high: 0.0, stays: false } }
    let (r1, r2) = (trait_of(no, 31), trait_of(no, 32));
    if let Some(t) = w.get(s.target).filter(|t| t.kind.is_building()) {
        // In the wall that faces the archer, not in the middle of the house.
        let near = w.nearest(s.from.0, s.from.1, t);
        let half = BASE[t.kind as usize].size as f32 * 0.4;
        let (p, c) = (vec2(near.0 as f32, near.1 as f32) / FP as f32, vec2(t.x as f32, t.y as f32) / FP as f32);
        let aside = (r1 - 0.5) * 2.0 * half;
        let along = if (p.x - c.x).abs() > (p.y - c.y).abs() { vec2(p.x, (c.y + aside).lerp(p.y, 0.3)) } else { vec2((c.x + aside).lerp(p.x, 0.3), p.y) };
        return End { at: if t.kind.is_gate() { p } else { along }, high: if t.kind == Kind::Farm { 0.0 } else { 0.15 + 0.4 * r2 }, stays: !stone };
    }
    if stone { return End { at: to, high: 0.0, stays: false } }
    match mark {
        Some(_) if !down => End { at: to, high: 0.45, stays: false },
        Some(at) if w.finds(s) => End { at, high: 0.45, stays: false },
        _ => End { at: to, high: 0.0, stays: true },
    }
}
/// Timber on wheels; a man with a charge is none.
pub fn engine(k: Kind) -> bool { BASE[k as usize].class & class::SIEGE != 0 && k != Kind::Petard }
pub fn heavy(p: &Prof) -> bool { p.splash > 0 || matches!(p.kind, Kind::Trebuchet | Kind::Mangonel | Kind::BombardTower) }

/// A thing in flight or stuck: an arrow, a javelin, or an axe that turns over as it flies. `tip` is its point; `spin` in turns, none once it is stuck.
pub fn missile(art: &mut Art, kind: Kind, tip: Vec2, way: Vec2, z: f32, light: f32, a: f32, spin: Option<f32>) {
    let tone = |r: f32, g: f32, b: f32| Color::new(r * light, g * light, b * light, a);
    if kind == Kind::AxeThrower {
        let d = Vec2::from_angle(spin.unwrap_or(0.05) * TAU * way.x.signum()).rotate(way) * 6.5 * z;
        art.line(tip - d, tip + d, (1.8 * z).max(1.2), tone(0.30, 0.20, 0.11));
        let n = d.perp() * 0.55;
        art.poly([tip + d * 0.95, tip + d * 0.60, tip + d * 0.45 + n, tip + d * 1.05 + n], tone(0.46, 0.47, 0.50));
        return;
    }
    // A ball is too quick to see but for the streak behind it.
    if BASE[kind as usize].class & class::POWDER != 0 { return art.line(tip - way * 3.0 * z, tip, (1.6 * z).max(1.2), tone(0.16, 0.15, 0.15)) }
    // Javelins and the bolts of ships are longer and thicker, those of crossbows short.
    let (long, stout) = match kind { Kind::Villager | Kind::Skirmisher | Kind::Jinete | Kind::Tuareg => (24.0, 1.2), Kind::Galley | Kind::BallistaElephant | Kind::Scorpion => (30.0, 1.9), Kind::Repeater => (11.0, 1.2), _ => (17.0, 1.0) };
    let (d, thick) = (way * long * z, (0.9 * stout * z).clamp(1.0, 2.4 * stout));
    art.line(tip - d, tip, thick, tone(0.24, 0.17, 0.10));
    if spin.is_some() { art.line(tip - way * 3.5 * z, tip, thick * 1.7, tone(0.55, 0.56, 0.60)) }
    if kind != Kind::Skirmisher { art.line(tip - d, tip - d * 0.76, thick * 1.9, tone(0.60, 0.56, 0.48)) }
}

/// The blur of a blade around someone whose feet are at `foot`: `at` puts a place, in tiles from him and above the ground, on
/// screen. `t` runs in ticks and is 0 when the blow lands.
pub fn sweep(art: &mut Art, face: Vec2, t: f32, up: bool, rider: bool, light: f32, at: impl Fn(Vec2, f32) -> Vec2) {
    const N: usize = 6;
    let head = ((t + 1.0) / 1.7).clamp(0.0, 1.0);
    let tail = ((t + 0.4) / 2.6).clamp(0.0, 1.0);
    if head <= tail { return }
    let (r, base) = if rider { (0.62, 0.42) } else { (0.50, 0.08) };
    let edge = |k: f32, r: f32| {
        // From behind the right shoulder over the head and down across the body, or the same way back.
        let k = if up { 1.0 - k } else { k };
        at(face.rotate(Vec2::from_angle(1.75 - 2.4 * k)) * r, base + 0.92 - 0.72 * k * k)
    };
    for i in 0..N {
        let (a, b) = (i as f32 / N as f32, (i + 1) as f32 / N as f32);
        let (k0, k1) = (tail + (head - tail) * a, tail + (head - tail) * b);
        art.poly([edge(k0, r), edge(k1, r), edge(k1, r * (1.0 - 0.17 * b)), edge(k0, r * (1.0 - 0.17 * a))], Color::new(0.95 * light, 0.96 * light, light, 0.24 * b * b * (1.6 - t * 0.5).min(1.0)));
    }
}

/// Sparks, splinters, chips and dust of one blow.
pub fn draw_clash(art: &mut Art, c: &Clash, z: f32) {
    let z = z * c.size;
    let k = c.age / CLASH;
    let r = |i: usize, s: u32| roll(c.no, i, s);
    let (low, light) = (art.low(), c.light);
    if c.on == Matter::Steel && c.age < 3.0 {
        let k = c.age / 3.0;
        art.puff(c.at, 7.5 * z * (1.0 - k * 0.5), 6.5 * z * (1.0 - k * 0.5), Color::new(1.0, 0.92, 0.74, 0.62 * (1.0 - k)), 0.0);
        for i in 0..if low { 2 } else { 5 } {
            let d = Vec2::from_angle(c.way.to_angle() + (r(i, 61) - 0.5) * 4.2) * (0.3 + 1.0 * r(i, 62));
            let drop = vec2(0.0, 9.0 * k * k * z);
            let (a, b) = (c.at + d * z * 17.0 * (k + 0.05).sqrt() + drop, c.at + d * z * (17.0 * (k + 0.05).sqrt() + 3.5 * (1.0 - k)) + drop);
            art.line(a, b, (0.8 * z).clamp(1.0, 1.6), Color::new(1.0, 0.90 - 0.3 * k, 0.66 - 0.4 * k, 0.9 * (1.0 - k * k)));
        }
    }
    if c.on == Matter::Water {
        let on = |a: f32| Color::new(0.90 * c.light, 0.97 * c.light, c.light, a);
        for (from, a) in [(0.0, 0.8), (0.35, 0.5)] { let k = ((k - from) / (1.0 - from)).max(0.0); if k > 0.0 { art.ring(c.at, (3.0 + 15.0 * k) * z, (1.4 * z).clamp(1.0, 2.5), on(a * (1.0 - k))) } }
        for i in 0..if low { 2 } else { 5 } {
            let p = c.at + vec2((r(i, 63) - 0.5) * 22.0 * k, -(14.0 + 16.0 * r(i, 64)) * 4.0 * k * (1.0 - k)) * z;
            art.puff(p, 2.2 * z, 3.4 * z, on(0.9 * (1.0 - k)), 1.0);
        }
        return;
    }
    if matches!(c.on, Matter::Wood | Matter::Stone | Matter::Earth) {
        for i in 0..if low { 2 } else { 5 } {
            let (r1, r2) = (r(i, 63), r(i, 64));
            // Thrown back at whoever struck.
            let p = c.at + (-c.way * (6.0 + 16.0 * r1) + vec2((r2 - 0.5) * 30.0, -14.0 - 18.0 * r1)) * z * k + vec2(0.0, 40.0 * z * k * k);
            let (turn, a) = (r2 * 6.0 + k * 9.0 * (r1 - 0.5), (3.0 - 3.0 * k).min(1.0));
            let (what, size, c) = match c.on { Matter::Wood => (Piece::Plank, 5.0 + 6.0 * r2, vec3(1.0, 0.95, 0.9)), Matter::Earth => (Piece::Stone, 1.6 + 1.8 * r2, vec3(0.42, 0.33, 0.22)), _ => (Piece::Stone, 2.2 + 2.6 * r2, vec3(0.85, 0.83, 0.78)) };
            piece(art, what, p, size * z, turn, Color::new(c.x * light, c.y * light, c.z * light, a));
        }
    }
    if low { return }
    let (g, a) = match c.on { Matter::Steel => return, Matter::Cloth => (0.80, 0.30), Matter::Wood => (0.86, 0.45), Matter::Earth => (0.86, 0.55), _ => (1.0, 0.6) };
    for i in 0..if c.on == Matter::Cloth { 1 } else { 2 } {
        let p = c.at + (vec2((r(i, 65) - 0.5) * 16.0, -5.0 - 6.0 * r(i, 66)) + c.way * 4.0) * z * k.sqrt();
        dust(art, p, (6.0 + 9.0 * k) * z, (c.no as usize) + i, k, vec3(0.80, 0.72, 0.58) * g * c.light, a);
    }
}

/// One puff of dust, `k` of the way through its life.
fn dust(art: &mut Art, at: Vec2, r: f32, i: usize, k: f32, c: Vec3, a: f32) {
    let a = a * (k * 8.0).min(1.0) * (1.0 - k);
    art.puff(at, r * 1.25, r, Color::new(c.x, c.y, c.z, a * 0.8), 1.0);
    // The painted puffs are grey themselves.
    let c = c * 1.4;
    puff(art, at, r, i, i as f32 * 1.7 + k * 0.6, 0.0, Color::new(c.x.min(1.0), c.y.min(1.0), c.z.min(1.0), a * 0.40));
}
/// The colour of dust by the kind of ground, see `ground_kind` in view.rs; over water it is spray.
fn soil(kind: f32) -> (Vec3, f32) { if kind < 0.5 { (vec3(0.74, 0.62, 0.45), 0.70) } else if kind < 1.5 { (vec3(0.74, 0.60, 0.43), 0.90) } else if kind < 2.5 { (vec3(0.88, 0.78, 0.60), 0.80) } else { (vec3(0.86, 0.94, 0.98), 0.9) } }

/// Dust behind a horse going at `speed` tiles a second. `back` gives the screen position so many tiles behind it.
pub fn hooves(art: &mut Art, id: u32, time: f64, speed: f32, z: f32, light: f32, kind: f32, back: impl Fn(f32, f32) -> Vec2) {
    const LAST: f32 = 0.75;
    let (c, a) = soil(kind);
    for i in 0..4 {
        // Each cloud stays where it was raised, so it falls behind as fast as the horse goes on.
        let t = time / LAST as f64 + i as f64 / 4.0 + trait_of(id, 33) as f64;
        let (k, n) = (t.fract() as f32, i + t as usize * 4);
        let p = back(0.25 + speed * k * LAST, (roll(id, n, 71) - 0.5) * 0.30) - vec2(0.0, (3.0 + 11.0 * k) * z);
        dust(art, p, (9.0 + 15.0 * k) * z, n, k, c * light, a * ((speed - 0.8) * 1.5).clamp(0.0, 1.0));
    }
}
/// A body strikes the ground. `age` in seconds since it was hit.
pub fn thud(art: &mut Art, id: u32, at: Vec2, age: f32, big: bool, z: f32, light: f32, kind: f32) {
    let k = (age - 0.38) / 0.7;
    if !(0.0..1.0).contains(&k) { return }
    let (c, a) = soil(kind);
    let r = if big { 1.7 } else { 1.0 };
    for i in 0..if big { 5 } else { 3 } {
        let p = at + vec2((roll(id, i, 72) - 0.5) * 46.0 * r * (0.5 + 0.7 * k), -2.0 - 8.0 * k + (roll(id, i, 73) - 0.5) * 12.0) * z;
        dust(art, p, (7.0 + 9.0 * k) * r * z, i + id as usize, k, c * light, a * 0.8);
    }
}
/// The mark a boulder leaves, under everything that stands.
pub fn scar(art: &mut Art, at: Vec2, age: f64, z: f32, light: f32) {
    let a = (age as f32 * 12.0).min(1.0) * ((SCAR - age) as f32 / 4.0).min(1.0);
    art.puff(at, 40.0 * z, 21.0 * z, Color::new(0.16 * light, 0.12 * light, 0.08 * light, 0.85 * a), 1.0);
    art.puff(at + vec2(-2.0, -2.0) * z, 20.0 * z, 10.0 * z, Color::new(0.06 * light, 0.045 * light, 0.03 * light, 0.9 * a), 1.0);
}
/// The dust a crash throws up, which hangs and drifts away, and its debris: only that in the air, or, if `rest`, only that on
/// the ground. `on` puts a place, in tiles and above the ground, on screen.
pub fn draw_crash(art: &mut Art, c: &Crash, now: f64, z: f32, light: f32, kind: f32, rest: bool, on: impl Fn(Vec2, f32) -> Vec2) {
    let (id, age, low) = (c.seed(), (now - c.born) as f32, art.low());
    let (tone, a) = match c.on { Matter::Stone => (vec3(0.74, 0.69, 0.60), 0.70), Matter::Wood => (vec3(0.76, 0.65, 0.50), 0.75), _ => soil(kind) };
    let left = ((SCAR as f32 - age) / 3.0).min(1.0);
    // From afar only the larger half of the pieces, and none once they lie still.
    let count = if z > 0.42 { c.pieces(low) } else if rest { 0 } else { c.pieces(low) / 2 };
    for i in 0..count {
        let Some((p, high, turn, still)) = c.flung(i, age) else { continue };
        if still != rest { continue }
        let (r1, r2) = (roll(id, i, 88), roll(id, i, 89));
        let (what, size, t) = match c.on {
            Matter::Wood if i % 5 == 4 => (Piece::Stone, 3.0 + 3.0 * r1, vec3(0.66, 0.60, 0.50)),
            Matter::Wood => (Piece::Plank, 8.0 + 11.0 * r1 * r1, Vec3::splat(0.70 + 0.30 * r2)),
            Matter::Stone if i % 4 == 0 => (Piece::Block, 8.0 + 5.0 * r1, vec3(0.76, 0.73, 0.66)),
            Matter::Stone => (Piece::Stone, 3.0 + 5.5 * r1 * r1, vec3(0.72, 0.69, 0.62) * (0.85 + 0.2 * r2)),
            Matter::Water => (Piece::Stone, 0.0, tone),
            // Clods of earth, and splinters of the boulder.
            _ if i % 3 == 0 => (Piece::Stone, 3.0 + 4.0 * r1, vec3(0.74, 0.72, 0.68)),
            _ => (Piece::Stone, 2.5 + 4.0 * r1, tone * 0.60),
        };
        let q = on(p, high);
        if c.on == Matter::Water { if !still { art.puff(q, (2.5 + 2.5 * r1) * z, (4.0 + 4.0 * r1) * z, Color::new(tone.x * light, tone.y * light, tone.z * light, 0.9), 1.0) } continue }
        // Whatever flies has a shadow running under it, and what lies there a dark foot.
        let s = size * z * if what == Piece::Plank { 0.7 } else { 0.8 };
        art.puff(on(p, 0.0) + vec2(0.15 * s, 0.25 * s), s, s * 0.5, Color::new(0.0, 0.0, 0.0, 0.55 * left / (1.0 + high * 1.5)), 1.0);
        piece(art, what, q, size * z, turn, Color::new(t.x * light, t.y * light, t.z * light, left));
    }
    if rest { return }
    if c.on == Matter::Water && age < 1.0 { for d in [0.0, 0.22] { let k = (age - d) / 0.78; if k > 0.0 && k < 1.0 { art.ring(on(c.at, 0.0), (8.0 + 42.0 * k) * z, (2.2 * z).max(1.0), Color::new(0.9 * light, 0.97 * light, light, 0.8 * (1.0 - k))) } } }
    // The flash at the muzzle.
    if c.on == Matter::Cloth && c.high > 0.0 && age < 0.13 { let r = (26.0 + 30.0 * c.force) * z * (1.0 - age * 4.0); art.puff(on(c.at, c.high), r, r * 0.8, Color::new(1.0, 0.72, 0.30, 0.9 * light), 0.0) }
    // A building brings its own dust, see `fire::ruin`.
    if c.force > 2.0 { return }
    let long = if c.half > 0.0 { 2.4 } else { 1.2 };
    let size = c.force.min(1.5);
    for i in 0..if low { 4 } else if c.on == Matter::Cloth { 6 } else { 12 } {
        let (turn, r2) = (roll(id, i, 74) * TAU, roll(id, i, 75));
        let k = age / long / (0.6 + 0.4 * roll(id, i, 79));
        if k >= 1.0 { continue }
        let out = (8.0 + 40.0 * r2) * size * k.powf(0.35);
        let p = on(c.at, c.high) + vec2(turn.cos() * out + 34.0 * WIND * long * k * k, turn.sin() * out * 0.5 - (6.0 + 30.0 * r2 * size) * k.sqrt()) * z;
        dust(art, p, (11.0 + 24.0 * k.sqrt()) * size * z, i, k, tone * light * (0.85 + 0.2 * r2), a);
    }
}

/// The shadow of a shot on the ground at `spot`, `high` tiles below it: faint and wide while it is far up, sharp as it comes down.
pub fn shade(art: &mut Art, spot: Vec2, way: Vec2, size: f32, high: f32, z: f32) {
    let (r, a) = (size * (1.0 + high * 0.3) * z, 0.75 / (1.0 + high * 0.4));
    let c = Color::new(0.0, 0.0, 0.0, a);
    if size > 6.0 { art.puff(spot, r, r * 0.55, c, 1.0) } else { art.line(spot - way * 15.0 * z, spot, (1.3 * z).max(1.0), Color { a: a * 0.7, ..c }) }
}
/// The faint line a shaft leaves on the eye, from `far` behind it.
pub fn streak(art: &mut Art, tip: Vec2, far: Vec2, z: f32, light: f32) {
    let mid = tip.lerp(far, 0.45);
    for (a, b, t) in [(mid, tip, 0.20), (far, mid, 0.09)] { art.line(a, b, (0.9 * z).max(1.0), Color::new(light, light, 0.94 * light, t)) }
}
/// Dust and crumbs a boulder sheds in flight; `back` gives its place some ticks ago.
pub fn trail(art: &mut Art, no: u32, z: f32, light: f32, size: f32, back: impl Fn(f32) -> Vec2) {
    for i in (1..=if art.low() { 2 } else { 6 }).rev() {
        let k = i as f32 / 7.0;
        let p = back(i as f32 * 0.75) + vec2(roll(no, i, 91) - 0.5, roll(no, i, 92) - 0.3) * 7.0 * k * z;
        art.puff(p, size * (0.75 + 0.8 * k) * z, size * (0.65 + 0.7 * k) * z, Color::new(0.78 * light, 0.74 * light, 0.67 * light, 0.34 * (1.0 - k)), 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_great_battle_does_not_flood_the_screen() {
        let mut f = Fray::default();
        let frame = |f: &mut Fray, n: u32| {
            f.begin(0.0);
            for no in 0..n { if f.room(Sort::Clash, no * 977) { f.clashes.push(Clash { at: Vec2::ZERO, way: Vec2::X, age: 1.0, no: no * 977, on: Matter::Steel, light: 1.0, size: 1.0 }) } }
            f.clashes.iter().map(|c| c.no).collect::<Vec<_>>()
        };
        assert_eq!(frame(&mut f, 12).len(), 12);
        assert!(frame(&mut f, 600).len() <= MOST[0]);
        let shown = frame(&mut f, 600);
        assert!(shown.len() < MOST[0] * 2 && shown.len() > MOST[0] / 3, "{}", shown.len());
        assert_eq!(shown, frame(&mut f, 600), "the same ones stay");
        for i in 0..1000 { f.stick(Spent { at: Vec2::ZERO, high: 0.0, way: Vec2::X, kind: Kind::Archer, born: i as f64 * 0.001, who: 0 }) }
        assert_eq!(f.spent.len(), LITTER);
    }
    #[test]
    fn debris_flies_out_of_a_building_and_comes_to_rest_beside_it() {
        for (on, force) in [(Matter::Stone, 1.0), (Matter::Wood, 1.6), (Matter::Wood, 2.6)] {
            let c = Crash { at: vec2(9.0, 10.0), high: 0.5, on, mid: vec2(10.0, 10.0), half: 1.0, way: Vec2::X, force, born: 3.0 };
            assert!(c.pieces(true) * 2 <= c.pieces(false) && c.pieces(false) <= 30);
            for i in 0..c.pieces(false) {
                let (p, high, _, still) = c.flung(i, 3.0).unwrap();
                let d = (p - c.mid).abs().max_element();
                assert!(still && high == 0.0 && d > 1.0 && d < 3.0, "{p}");
                assert!((0..60).filter_map(|t| c.flung(i, t as f32 * 0.05)).all(|q| q.1 >= 0.0));
            }
        }
    }
    #[test]
    fn arrows_end_in_the_near_wall_or_by_their_target() {
        let mut w = World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 1, pop: 50, seats: (0..2).map(|i| Seat { civ: 0, team: i, ai: 0, boost: 0 }).collect() });
        let c = w.map.n / 2;
        let house = w.add_building(1, Kind::House, c, c, true);
        let man = w.add_unit(1, Kind::Militia, (c + 6) * FP, c * FP);
        let archer = w.add_unit(0, Kind::Archer, (c - 5) * FP, (c + 1) * FP);
        let prof = Prof { kind: Kind::Archer, owner: 0, src: archer, atk: 1, pierce: true, home: 0, bonus: BASE[0].bonus, splash: 0, pos: (0, 0), charge: false, capture: false };
        for launched in 0..200 {
            let s = |target| Shot { from: ((c - 5) * FP, (c + 1) * FP), to: ((c + 1) * FP, (c + 1) * FP), launched, lands: launched + 9, target, prof };
            let wall = end(&w, &s(house), None, true);
            assert!((wall.at.x - c as f32).abs() < 0.01 && (0.0..=2.0).contains(&(wall.at.y - c as f32)) && wall.stays, "{}", wall.at);
            let at = vec2((c + 6) as f32, c as f32);
            let near = Shot { to: ((c + 6) * FP, c * FP), ..s(man) };
            let e = end(&w, &near, Some(at), true);
            assert!(e.at == at && !e.stays);
            let dodged = end(&w, &s(man), Some(at), true);
            assert!(dodged.at == vec2((c + 1) as f32, (c + 1) as f32) && dodged.stays);
        }
        let lost = end(&w, &Shot { target: 0, ..Shot { from: (0, 0), to: (7 * FP, 9 * FP), launched: 3, lands: 9, target: 0, prof } }, None, true);
        assert!(lost.at == vec2(7.0, 9.0) && lost.stays && lost.high == 0.0, "a real miss is shown where it lands");
    }
}
