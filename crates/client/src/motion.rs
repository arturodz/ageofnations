//! How units move on screen: eased positions, turning, and which frame of which movement to show. It follows the
//! simulation and never writes to it.
use crate::art::{sheet, sheet_at, steps};
use macroquad::prelude::*;
use sim::*;
use std::f32::consts::TAU;

/// The movements a unit's sheet can hold. Wood, Food and Ore are the walk with a load, Run is an animal's gallop.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Clip { Idle, Walk, Attack, Die, Wood, Food, Ore, Chop, Mine, Farm, Build, Forage, Sow, Yield, Cheer, Run, Carve, Carcass }
pub const CLIPS: [(&str, Clip); 18] = [
    ("idle", Clip::Idle), ("walk", Clip::Walk), ("attack", Clip::Attack), ("die", Clip::Die), ("wood", Clip::Wood), ("food", Clip::Food), ("ore", Clip::Ore),
    ("chop", Clip::Chop), ("mine", Clip::Mine), ("farm", Clip::Farm), ("build", Clip::Build), ("forage", Clip::Forage), ("sow", Clip::Sow),
    ("yield", Clip::Yield), ("cheer", Clip::Cheer), ("run", Clip::Run), ("carve", Clip::Carve), ("carcass", Clip::Carcass),
];

/// When each of the sixteen frames of work begins, as a share of the cycle: WORK in art/blender/units.py and the moments between.
const WORK: [f32; 16] = [0.0, 0.065, 0.13, 0.20, 0.27, 0.34, 0.41, 0.485, 0.56, 0.66, 0.76, 0.81, 0.86, 0.90, 0.94, 0.97];
/// Frame of an attack on which the blow lands or the shot leaves, and the last one.
const HIT: usize = 6;
const LAST: usize = 12;
/// Ticks each frame of an attack is shown.
const BEAT: f32 = 0.85;
/// Ticks in which someone struck staggers and recovers.
const REEL: f32 = 6.0;
/// How tightly what is drawn follows the simulation: it lags by 2 / SPRING seconds.
const SPRING: f32 = 24.0;
/// Seconds in which someone taken captive yields, or someone freed rejoices.
const RITE: f64 = 1.9;
/// Directions a unit is drawn in; ships have half as many.
const SECTORS: i32 = 16;
pub fn sectors(k: Kind) -> i32 { if k.is_ship() { SECTORS / 2 } else { SECTORS } }
/// The picture nearest to a heading.
pub fn sector(heading: f32, n: i32) -> i32 { (heading / TAU * n as f32).round() as i32 & (n - 1) }
/// Tiles per second above which an animal gallops, in strides twice as long.
const TROT: f32 = 0.9;
/// Point of the walk where the feet pass each other, the nearest to standing; again half a cycle later.
const PASSING: f32 = 0.28;

#[derive(Clone, Copy)]
pub struct Gait {
    id: u32,
    /// Position before the last tick.
    prev: (i32, i32),
    /// Smoothed position in tiles.
    pub at: Vec2,
    /// Tiles per second and where to.
    vel: Vec2,
    heading: f32,
    /// 0 faces the viewer, then clockwise as seen from above: a quarter left, a half away. In `sectors`.
    pub dir: i32,
    /// Share of the walking cycle, driven by distance so that feet do not slide.
    phase: f32,
    /// Tiles per second, smoothed.
    speed: f32,
    walking: bool,
    /// How much of a fighter's footwork shows, from 0 to 1, and what it amounts to now: tiles off his place, and how far the
    /// head leans to the right on screen, as a share of his height.
    heat: f32,
    shift: Vec2,
    lean: f32,
    pub sheet: &'static str,
    /// When this villager was last taken or freed, or this animal found an owner.
    rite: f64,
    owner: u8,
}
const NOBODY: Gait = Gait { id: 0, prev: (0, 0), at: Vec2::ZERO, vel: Vec2::ZERO, heading: 0.0, dir: 0, phase: 0.0, speed: 0.0, walking: false, heat: 0.0, shift: Vec2::ZERO, lean: 0.0, sheet: "", rite: f64::MIN, owner: sim::NOBODY };

/// Ticks since a fighter's last blow and until his next, and a number that differs from blow to blow.
#[derive(Clone, Copy)]
pub struct Blow { pub since: f32, pub left: f32, pub no: u32 }
impl Blow {
    pub fn of(w: &World, e: &Ent, alpha: f32) -> Blow {
        let full = full(w, e);
        let left = e.cooldown as f32 - alpha;
        Blow { since: full as f32 - left, left, no: (w.tick as i32 + e.cooldown - full) as u32 }
    }
    /// The one being wound up for.
    fn next(self) -> u32 { self.no.wrapping_add((self.since + self.left).round() as u32) }
}
fn full(w: &World, e: &Ent) -> i32 { (w.stat(e).reload * GSEC / 10).max(4) }
/// Whether this blow, the `no`th, is cut upwards: the same frames from last to first.
pub fn backhand(e: &Ent, no: u32) -> bool { cuts(e.kind) && trait_of(e.id ^ no << 8, 21) < 0.45 }
/// Swords and axes, which swing; spears and rams thrust.
pub fn cuts(k: Kind) -> bool { let s = &BASE[k as usize]; s.range == 0 && s.class & (class::INF | class::MCAV) != 0 && s.class & class::SPEAR == 0 }
/// How far through the lunge of a blow a fighter is: drawn back below 0, fully out at 1.
fn thrust(b: Blow) -> f32 {
    if b.left < 1.0 { 1.0 - b.left.max(0.0) } else if b.left < 4.0 { -0.35 * ((b.left - 1.0) / 3.0 * TAU / 2.0).sin() } else { let k = 1.0 - ((b.since - 1.0) / 6.0).clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) }
}
/// How far someone struck `t` ticks ago is thrown off balance, from 0 to 1.
fn reel(t: f32) -> f32 { if (0.0..REEL).contains(&t) { (t / 0.8).min(1.0) * (1.0 - t / REEL).powi(2) } else { 0.0 } }
/// The way a blow from each side of `Ent::hit_from` pushes.
const PUSH: [Vec2; 4] = [vec2(1.0, 0.0), vec2(-1.0, 0.0), vec2(0.0, 1.0), vec2(0.0, -1.0)];

/// Where a fighter stands and leans at this moment, relative to his place in the simulation.
fn footwork(w: &World, e: &Ent, alpha: f32, time: f64, heat: f32) -> (Vec2, f32) {
    let class = BASE[e.kind as usize].class;
    let (rider, siege) = (class & class::CAV != 0, crate::fray::engine(e.kind));
    let face = vec2(e.face.0 as f32, e.face.1 as f32) / 1024.0;
    let since = |h: u32| if h == 0 { REEL } else { w.tick as f32 - 1.0 - h as f32 + alpha };
    let struck = e.hit_from.iter().zip(PUSH).map(|(h, d)| d * reel(since(*h))).sum::<Vec2>().clamp_length_max(1.0);
    let (give, sway) = if siege { (0.0, 0.01) } else if rider { (0.07, 0.05) } else { (0.13, 0.11) };
    let (mut shift, mut lean) = (struck * give, struck * sway);
    if heat > 0.0 {
        let b = Blow::of(w, e, alpha);
        let mut own = Vec2::ZERO;
        if matches!(e.kind, Kind::Mangonel | Kind::Trebuchet | Kind::BombardCannon) {
            // The engine jumps back as the arm hits the beam, and rocks until it is still.
            let kick = (-b.since * 0.28).exp() * (b.since * 1.1).cos() * b.since.clamp(0.0, 1.0);
            own -= face * 0.09 * kick;
            lean -= face * 0.03 * kick;
        } else if w.stat(e).range == 0 {
            let out = thrust(b);
            own += face * out * if siege { 0.07 } else if rider { 0.16 } else { 0.20 };
            lean += face * out * heat * if siege { 0.0 } else if rider { 0.02 } else { 0.05 };
            if !siege {
                // A short step to a new footing every second or so, never at the same time as the neighbour.
                let t = time * (0.8 + 0.5 * trait_of(e.id, 9) as f64) + trait_of(e.id, 10) as f64 * 9.0;
                let spot = |n: u32| vec2(trait_of(e.id ^ n << 6, 11) - 0.5, trait_of(e.id ^ n << 6, 12) - 0.5) * if rider { 0.12 } else { 0.22 };
                let k = (t.fract() as f32 * 4.0).min(1.0);
                own += spot(t as u32).lerp(spot(t as u32 + 1), k * k * (3.0 - 2.0 * k));
                lean += vec2(0.5, -0.5) * (time * 2.3 + trait_of(e.id, 13) as f64 * 6.0).sin() as f32 * 0.018 * heat;
            }
        }
        shift += own * heat;
    }
    (shift, lean.x - lean.y)
}

#[derive(Default)]
pub struct Motion { by_slot: Vec<Gait> }

/// A repeatable number from 0 to 1 for an entity, so that every player sees the same person.
pub fn trait_of(id: u32, seed: u32) -> f32 {
    let mut h = id.wrapping_mul(0x9E37_79B1) ^ seed.wrapping_mul(0x85EB_CA77);
    h = (h ^ h >> 15).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ h >> 12).wrapping_mul(0x297A_2D39);
    ((h ^ h >> 15) & 4095) as f32 / 4096.0
}

/// Who is drawn for this entity. Men and women do the same work, and soldiers wear what their owner has researched.
pub fn look(w: &World, e: &Ent) -> &'static str {
    match (e.kind, e.captive > 0, trait_of(e.id, 1) < 0.5) {
        (Kind::Villager, false, false) => "villager_m",
        (Kind::Villager, false, true) => "villager_f",
        (Kind::Villager, true, false) => "captive_m",
        (Kind::Villager, true, true) => "captive_f",
        _ => sheet_at(e.kind, w.players.get(e.owner as usize).map_or(Default::default(), |p| p.done)),
    }
}

/// Angle on the ground from the viewer's side, for a facing in tile coordinates.
pub fn bearing(face: (i32, i32)) -> f32 { way(vec2(face.0 as f32, face.1 as f32)) }
fn way(v: Vec2) -> f32 { (v.y - v.x).atan2(v.x + v.y) }
/// How far to draw a ship from its place so that the hull, longer than the tile it holds, does not lie on the beach.
fn offing(m: &Map, p: Vec2) -> Vec2 {
    const HULL: f32 = 1.5;
    let (mut sum, mut weight, mut most) = (Vec2::ZERO, 0.0, 0.0f32);
    for (dx, dy) in (-2..=2).flat_map(|y| (-2..=2).map(move |x| (x, y))) {
        let (x, y) = (p.x as i32 + dx, p.y as i32 + dy);
        if !m.inside(x, y) || m.terrain[m.idx(x, y)] >= WATER { continue }
        let away = p - p.clamp(vec2(x as f32, y as f32), vec2(x as f32 + 1.0, y as f32 + 1.0));
        let near = (HULL - away.length()).max(0.0);
        sum += away.normalize_or_zero() * near;
        weight += near;
        most = most.max(near);
    }
    // Land on both sides cancels out.
    if weight > 0.0 { sum / weight * most } else { Vec2::ZERO }
}
fn wrap(a: f32) -> f32 { (a + TAU / 2.0).rem_euclid(TAU) - TAU / 2.0 }

/// How far a carcass is cut up: 0 whole, 1 opened, 4 little more than bones.
fn opened(food: i32, full: i32) -> usize { (120 - (food.max(0) / (full / 100).max(1)).min(100)) as usize / 25 }

impl Motion {
    fn get(&self, id: u32) -> Option<&Gait> { self.by_slot.get((id & 0xffff) as usize).filter(|g| g.id == id) }

    /// Call before each simulation tick.
    pub fn remember(&mut self, w: &World) {
        for e in w.iter().filter(|e| !e.kind.is_building()) {
            let i = (e.id & 0xffff) as usize;
            if self.by_slot.len() <= i { self.by_slot.resize(i + 1, NOBODY) }
            let g = &mut self.by_slot[i];
            if g.id != e.id { *g = Gait { id: e.id, prev: (e.x, e.y), at: tiles(e.x, e.y), heading: bearing(e.face), dir: sector(bearing(e.face), sectors(e.kind)), phase: trait_of(e.id, 2), sheet: look(w, e), owner: e.owner, ..NOBODY } }
            g.prev = (e.x, e.y);
        }
    }

    /// Moves everything on by one drawn frame. `stride` gives the tiles a sheet covers in one cycle.
    pub fn advance(&mut self, w: &World, alpha: f32, dt: f32, time: f64, stride: impl Fn(&str) -> f32) {
        for e in w.iter() {
            let Some(g) = self.by_slot.get_mut((e.id & 0xffff) as usize).filter(|g| g.id == e.id) else { continue };
            let sheet = look(w, e);
            if sheet != g.sheet || (e.kind.is_livestock() && e.owner != g.owner) { (g.sheet, g.rite, g.owner) = (sheet, time, e.owner) }
            // Units are pushed about a little every tick; following with a slight delay turns that into a flowing line.
            let mut goal = tiles(g.prev.0, g.prev.1).lerp(tiles(e.x, e.y), alpha);
            if e.kind.is_ship() { goal += offing(&w.map, goal) }
            let old = g.at;
            // A spring that never swings past: speed itself changes gently, so nobody jerks when his way bends or someone is in it.
            if goal.distance_squared(old) > 2.0 { (g.at, g.vel) = (goal, Vec2::ZERO) } else {
                let (off, fade) = (old - goal, (-dt * SPRING).exp());
                let push = (g.vel + off * SPRING) * dt;
                (g.at, g.vel) = (goal + (off + push) * fade, (g.vel - push * SPRING) * fade);
            }
            let step = g.at.distance(old).min(0.5);
            g.speed += (step / dt.max(0.001) - g.speed) * (1.0 - (-dt * 12.0).exp());
            // A unit held up for a moment keeps its legs going; one that is only being pushed does not start them.
            let on = match e.anim { Anim::Walk => g.speed > if g.walking { 0.10 } else { 0.25 }, Anim::Idle => g.walking && g.speed > 0.30, _ => false };
            if on && !g.walking { g.phase = PASSING + if trait_of(e.id, 3) < 0.5 { 0.0 } else { 0.5 } }
            let before = g.phase;
            if on || g.walking { g.phase += step / (stride(g.sheet) * if g.speed > TROT && e.kind.beast().is_some_and(|b| b.way != Way::Herd) { 2.0 } else { 1.0 } * (0.95 + 0.1 * trait_of(e.id, 4))) }
            if !on && g.walking {
                // Coming to a halt: finish the step until the feet are side by side.
                g.phase += dt * 1.1;
                let past = |p: f32| ((p - PASSING) * 2.0).floor();
                g.walking = past(g.phase) == past(before) && matches!(e.anim, Anim::Walk | Anim::Idle);
            } else { g.walking = on }
            let turn = if e.kind.is_ship() { 2.6 } else if crate::fray::engine(e.kind) { 4.0 } else { 9.5 } * dt;
            // Who walks looks where he really goes, which bends more gently than the way he is sent from tile to tile.
            let goal = if on && !e.kind.is_ship() && g.vel.length() > 0.3 { way(g.vel) } else { bearing(e.face) };
            // Ships with guns along the side lie across the line of fire, on the side they have to turn to least.
            let goal = if e.anim == Anim::Fight && gunship(e.kind) { goal + TAU / 4.0 * wrap(g.heading - goal).signum() } else { goal };
            g.heading = wrap(g.heading + (wrap(goal - g.heading) * (1.0 - (-dt * 8.0).exp())).clamp(-turn, turn));
            // Changing direction takes a little more than half way, so that nobody flickers between two.
            let n = sectors(e.kind);
            if wrap(g.heading - g.dir as f32 * TAU / n as f32).abs() > TAU / n as f32 * 0.85 { g.dir = sector(g.heading, n) }
            let fights = e.anim == Anim::Fight && !matches!(e.kind, Kind::Monk) && !e.kind.is_ship();
            g.heat += (fights as u8 as f32 - g.heat) * (1.0 - (-dt * 9.0).exp());
            if g.heat < 0.01 { g.heat = 0.0 }
            let struck = !e.kind.is_ship() && e.hit_from.iter().any(|h| *h > 0 && w.tick.saturating_sub(*h) as f32 <= REEL);
            (g.shift, g.lean) = if g.heat > 0.0 || struck { footwork(w, e, alpha, time, g.heat) } else { (Vec2::ZERO, 0.0) };
        }
    }

    /// Smoothed position in tiles. Workers may share one spot in the simulation, so each keeps a little to one side.
    pub fn at(&self, e: &Ent) -> Vec2 {
        let aside = if e.kind == Kind::Villager { vec2(trait_of(e.id, 7) - 0.5, trait_of(e.id, 8) - 0.5) * 0.15 } else { Vec2::ZERO };
        self.get(e.id).map_or(tiles(e.x, e.y), |g| g.at) + aside
    }
    /// What fighting adds to that for the figure itself, in tiles, and how far it leans. Rings, bars and clicks stay put.
    pub fn poise(&self, e: &Ent) -> (Vec2, f32) { self.get(e.id).map_or((Vec2::ZERO, 0.0), |g| (g.shift, g.lean)) }
    /// How long ago, in shares of a second and a half, an animal changed hands; None when that is over.
    pub fn claimed(&self, e: &Ent, time: f64) -> Option<f32> { self.get(e.id).map(|g| ((time - g.rite) / 1.5) as f32).filter(|t| (0.0..1.0).contains(t) && e.owner != sim::NOBODY) }
    /// Tiles per second.
    pub fn speed(&self, e: &Ent) -> f32 { self.get(e.id).map_or(0.0, |g| g.speed) }
    pub fn dir(&self, e: &Ent) -> i32 { self.get(e.id).map_or(sector(bearing(e.face), sectors(e.kind)), |g| g.dir) }

    /// Who fell at this spot, for the body: the sheet, the way they looked and where they were drawn.
    pub fn fallen(&self, kind: Kind, x: i32, y: i32) -> Option<(&'static str, i32, Vec2)> {
        let far = |g: &&Gait| (g.prev.0 - x).abs() + (g.prev.1 - y).abs();
        let same = |g: &&Gait| if kind == Kind::Villager { g.sheet.starts_with("villager") || g.sheet.starts_with("captive") } else { g.sheet == sheet(kind) || steps(kind).iter().any(|s| s.1 == g.sheet) };
        self.by_slot.iter().filter(same).min_by_key(far).filter(|g| far(g) < FP).map(|g| (g.sheet, g.dir, g.at + g.shift))
    }

    /// The movement and frame to show now; `len` gives the number of frames in a clip, 1 for one the sheet does not have.
    pub fn pose(&self, w: &World, e: &Ent, alpha: f32, time: f64, len: impl Fn(Clip) -> usize) -> (Clip, usize) {
        // Game falls when it is struck down, an animal of the herd as the first cut is made: the meat taken since tells how long ago.
        if let Some(b) = e.kind.beast().filter(|_| e.carcass()) {
            let since = if e.hp > 0 { 0 } else { (w.tick.saturating_sub(e.hit_from.iter().max().copied().unwrap_or(0)) / 2) as i32 };
            let (fall, step) = (since.max((b.food * SC - e.food) / 750) as usize, opened(e.food, b.food * SC));
            if fall >= len(Clip::Die) && step > 0 && len(Clip::Carcass) > 1 { return (Clip::Carcass, (step - 1).min(len(Clip::Carcass) - 1)) }
            return (Clip::Die, fall.min(len(Clip::Die) - 1));
        }
        let g = self.get(e.id);
        let salt = trait_of(e.id, 5);
        if let Some(g) = g.filter(|g| g.walking) {
            let clip = if g.speed > TROT && len(Clip::Run) > 1 { Clip::Run } else if !matches!(e.kind, Kind::Villager | Kind::TradeCart) || e.carry <= SC { Clip::Walk } else { match stock_of(e.carry_res) { WOOD if e.captive == 0 => Clip::Wood, FOOD if e.captive == 0 => Clip::Food, _ => Clip::Ore } };
            let n = len(clip);
            return (clip, (g.phase.rem_euclid(1.0) * n as f32 + 0.5) as usize % n);
        }
        if let Some(g) = g.filter(|g| e.kind == Kind::Villager && e.anim != Anim::Fight && (0.0..RITE).contains(&(time - g.rite))) {
            let clip = if e.captive > 0 { Clip::Yield } else { Clip::Cheer };
            return (clip, ((time - g.rite) / RITE * len(clip) as f64) as usize);
        }
        let siege = crate::fray::engine(e.kind);
        let swing = (e.anim == Anim::Fight && e.kind != Kind::Monk).then(|| {
            let (b, class) = (Blow::of(w, e, alpha), BASE[e.kind as usize].class);
            // An archer takes his time to draw; a swordsman winds up now slowly, now fast.
            let wind = if class & class::ARCH != 0 { 3.4 } else if siege { BEAT } else { 1.3 + 1.3 * trait_of(e.id ^ b.next() << 8, 22) };
            (b, blow(b.left, b.since + b.left, wind, siege))
        });
        // Struck while not striking: he doubles up for a moment, which is how a fall begins. A long spear would flip upright.
        if !siege && BASE[e.kind as usize].class & class::SPEAR == 0 && e.kind.beast().is_none() && !e.kind.is_ship() && matches!(e.anim, Anim::Idle | Anim::Fight) && swing.is_none_or(|s| s.1 == 0) {
            let last = e.hit_from.iter().max().copied().unwrap_or(0);
            let t = w.tick as f32 - 1.0 - last as f32 + alpha;
            if last > 0 && (0.0..3.6).contains(&t) && trait_of(e.id ^ last << 8, 23) < 0.75 { return (Clip::Die, if t < 0.5 { 0 } else if (1.0..2.4).contains(&t) { 2 } else { 1 }) }
        }
        match e.anim {
            Anim::Fight if swing.is_some() && !e.kind.is_ship() => {
                let (b, i) = swing.unwrap();
                if i == 0 && w.stat(e).range == 0 && !siege {
                    // On guard: the weapon is never still for long.
                    let t = time * (1.5 + salt as f64) + salt as f64 * 31.0;
                    return (Clip::Attack, match trait_of(e.id ^ (t as u32) << 8, 24) { k if k < 0.42 => LAST, k if k < 0.54 && cuts(e.kind) => 2, _ => 0 });
                }
                (Clip::Attack, if i != 0 && backhand(e, if i < HIT { b.next() } else { b.no }) { LAST - i } else { i })
            }
            Anim::Fight | Anim::Work if e.kind == Kind::Monk => (Clip::Attack, (time * 16.0 + salt as f64 * 16.0) as usize % len(Clip::Attack)),
            Anim::Work if e.kind == Kind::Villager => {
                let clip = match e.order { Order::Gather { r: R_TREE, .. } => Clip::Chop, Order::Gather { r: R_GOLD | R_STONE, .. } => Clip::Mine, Order::Farm(_) => Clip::Farm, Order::Build(id) => match w.get(id) {
                    // The earth is broken first, then sown.
                    Some(b) if b.kind == Kind::Farm && !b.done => if b.work as i64 * 12 / b.need.max(1) as i64 % 2 == 0 || e.captive > 0 { Clip::Farm } else { Clip::Sow },
                    _ => Clip::Build,
                }, Order::Butcher(_) if len(Clip::Carve) > 1 => Clip::Carve, _ => Clip::Forage };
                // The simulation reports a stroke, and the sound plays, when this reaches 0.
                let p = ((w.tick.wrapping_sub(1).wrapping_add(e.id) % 20) as f32 + alpha) / 20.0;
                (clip, WORK.iter().rposition(|t| *t <= p).unwrap_or(0))
            }
            _ => {
                let n = len(Clip::Idle);
                // Mostly standing still; now and then a shift of weight and a look around, each at their own time.
                let every = 6.0 + 6.0 * salt as f64;
                let t = (time + 40.0 * salt as f64).rem_euclid(every);
                let path: &[usize] = match n { 12 => &[0, 1, 2, 3, 2, 4, 2, 3, 2, 4, 1, 0, 5, 0], 7 => &[1, 2, 2, 2, 2, 2, 1, 0, 0, 3, 3, 3, 0], _ => return (Clip::Idle, 0) };
                // Animals graze most of the time.
                let beat = if n == 12 { every / 14.0 } else { 0.22 };
                let at = (t / beat) as usize;
                let (a, b) = (*path.get(at).unwrap_or(&0), *path.get(at + 1).unwrap_or(&0));
                (Clip::Idle, if t / beat % 1.0 < 0.5 { a } else { eased(a, b, n) })
            }
        }
    }
}

/// The pose of rest between two others; EASE in art/kit/smooth_units.py says which there are.
fn eased(a: usize, b: usize, n: usize) -> usize {
    let pairs: &[(usize, usize)] = if n == 12 { &[(0, 1), (1, 2), (2, 3), (2, 4), (1, 4), (0, 5)] } else { &[(0, 1), (1, 2), (0, 3)] };
    pairs.iter().position(|p| *p == (a.min(b), a.max(b))).map_or(b, |i| n - pairs.len() + i)
}

/// Frame of an attack: the blow falls the moment the simulation deals it, the swing before it is timed to end there.
/// `wind` is how long each frame of that swing is shown.
fn blow(left: f32, full: f32, wind: f32, siege: bool) -> usize {
    let since = full - left;
    // Engines are slowly wound back.
    let after = if siege { full * 0.085 } else { BEAT };
    if since < 2.0 * BEAT { HIT + (since / BEAT) as usize } else if since < 2.0 * BEAT + 5.0 * after { HIT + 2 + ((since - 2.0 * BEAT) / after) as usize } else if left < wind * 2.0 { HIT - 1 - (left.max(0.0) / wind * 2.0) as usize } else { 0 }
}

fn tiles(x: i32, y: i32) -> Vec2 { vec2(x as f32, y as f32) / FP as f32 }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blows_are_wound_up_land_on_time_and_are_followed_through() {
        for (full, wind) in [(18.0, 1.3), (21.0, 2.6), (24.0, 3.4), (36.0, 1.7), (72.0, 1.7)] {
            let seen: Vec<usize> = (0..=(full as i32 * 4)).map(|i| blow(full - i as f32 / 4.0, full, wind, full > 60.0)).collect();
            assert_eq!(seen[0], HIT);
            let mut order = seen.clone();
            order.dedup();
            assert_eq!(order, [6, 7, 8, 9, 10, 11, 12, 0, 2, 3, 4, 5], "{full}");
        }
    }
    #[test]
    fn a_carcass_is_whole_until_it_is_cut_and_bones_when_it_is_eaten() {
        let full = 100 * SC;
        assert_eq!([100, 96, 95, 71, 70, 45, 20, 0].map(|left| opened(left * SC, full)), [0, 0, 1, 1, 2, 3, 4, 4]);
    }
    #[test]
    fn who_has_no_run_walks_however_fast() {
        let mut w = World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 1, pop: 50, seats: (0..2).map(|i| Seat { civ: 0, team: i, ai: 0, boost: 0 }).collect() });
        let (id, x, y) = w.iter().find(|e| e.owner == 0 && e.kind == Kind::Scout).map(|e| (e.id, e.x, e.y)).unwrap();
        let go = [(0, Command::Order { ids: vec![id], act: Act::Move { x: x + 9 * FP, y, fx: 0, fy: 0, attack: false, width: 0 }, queued: false })];
        let mut m = Motion::default();
        for i in 0..20 {
            m.remember(&w);
            w.step(if i == 0 { &go } else { &[] });
            m.advance(&w, 1.0, 0.05, 0.0, |_| 1.0);
        }
        let e = w.get(id).unwrap();
        assert!(m.speed(e) > TROT);
        assert_eq!(m.pose(&w, e, 1.0, 0.0, |c| if c == Clip::Run { 1 } else { 20 }).0, Clip::Walk);
        assert_eq!(m.pose(&w, e, 1.0, 0.0, |_| 20).0, Clip::Run);
    }
    #[test]
    fn a_lunge_is_out_when_the_blow_lands_and_never_jumps() {
        let full = 21.0;
        let at = |t: f32| thrust(Blow { since: t, left: full - t, no: 0 });
        assert!(at(0.0) == 1.0 && at(full) == 1.0 && at(10.0) == 0.0 && at(full - 2.5) < -0.3);
        assert!((0..840).all(|i| (at(i as f32 / 40.0) - at((i + 1) as f32 / 40.0)).abs() < 0.05));
        assert!(reel(0.0) == 0.0 && reel(0.8) > 0.7 && reel(REEL) == 0.0 && reel(-1.0) == 0.0);
    }
    #[test]
    fn ships_are_drawn_clear_of_the_beach_but_stay_in_the_middle_of_a_channel() {
        let mut w = World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 1, pop: 50, seats: (0..2).map(|i| Seat { civ: 0, team: i, ai: 0, boost: 0 }).collect() });
        let mut sea = |from: i32, to: i32| {
            for t in 0..w.map.terrain.len() { let (x, _) = w.map.xy(t); w.map.terrain[t] = if (from..to).contains(&x) { WATER } else { GRASS } }
            offing(&w.map, vec2(20.5, 20.5))
        };
        let coast = sea(20, 40);
        assert!(coast.x > 0.6 && coast.x < 1.1 && coast.y.abs() < 0.01, "{coast}");
        assert!(sea(20, 21).length() < 0.01);
        assert_eq!(sea(10, 40), Vec2::ZERO);
    }
    #[test]
    fn half_the_villagers_are_women_and_walking_follows_the_ground() {
        let women = (0..2000).filter(|i| trait_of(1 << 16 | i, 1) < 0.5).count();
        assert!((900..1100).contains(&women), "{women}");

        let mut w = World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 1, pop: 50, seats: (0..2).map(|i| Seat { civ: 0, team: i, ai: 0, boost: 0 }).collect() });
        let id = w.iter().find(|e| e.kind == Kind::Villager).unwrap().id;
        let (x, y) = (w.get(id).unwrap().x, w.get(id).unwrap().y);
        w.step(&[(w.get(id).unwrap().owner, Command::Order { ids: vec![id], act: Act::Move { x: x + 6 * FP, y: y + 6 * FP, fx: 0, fy: 0, attack: false, width: 0 }, queued: false })]);
        let mut m = Motion::default();
        let (mut frames, mut walked, mut turned) = (0.0, 0.0, 0.0f32);
        for _ in 0..60 {
            m.remember(&w);
            w.step(&[]);
            for i in 1..=3 {
                let was = m.get(id).copied().unwrap();
                m.advance(&w, i as f32 / 3.0, 1.0 / 60.0, 0.0, |_| 1.0);
                let g = m.get(id).unwrap();
                turned = turned.max(wrap(g.heading - was.heading).abs());
                if g.walking && was.walking { frames += g.phase - was.phase; walked += g.at.distance(was.at) }
            }
        }
        assert!(walked > 1.0 && (frames / walked - 1.0).abs() < 0.06, "{frames} cycles over {walked} tiles");
        assert!(turned < 0.2, "turning is gradual");
    }
    /// What the eye sees of a match between computers, in numbers: cargo test -p client --release smooth -- --ignored --nocapture
    #[test]
    #[ignore]
    fn smooth() {
        let mut w = World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 3, pop: 200, seats: (0..2).map(|i| Seat { civ: i, team: i, ai: 3, boost: 0 }).collect() });
        while w.tick < 20 * 60 * 14 { w.step(&[]) }
        let mut m = Motion::default();
        #[derive(Default, Clone, Copy)]
        struct Sum { secs: f32, dirs: f32, flips: f32, stops: f32, jerk: f32, off: f32, shown: f32, astray: f32 }
        let mut sums = [Sum::default(); 3];
        let mut turned: std::collections::HashMap<u32, (i32, f32)> = Default::default();
        for t in 0..20 * 120 {
            m.remember(&w);
            w.step(&[]);
            let now = t as f32 / 20.0;
            for f in 1..=3 {
                let was: Vec<Gait> = m.by_slot.clone();
                m.advance(&w, f as f32 / 3.0, 1.0 / 60.0, 0.0, |_| 1.0);
                for e in w.iter().filter(|e| !e.kind.is_building() && !e.kind.is_ship() && e.kind.beast().is_none()) {
                    let (Some(a), Some(b)) = (was.get((e.id & 0xffff) as usize).filter(|g| g.id == e.id), m.get(e.id)) else { continue };
                    if !a.walking && !b.walking { continue }
                    let s = &mut sums[if e.kind == Kind::Villager { 0 } else if BASE[e.kind as usize].class & class::CAV != 0 { 2 } else { 1 }];
                    s.secs += 1.0 / 60.0;
                    if a.dir != b.dir {
                        s.dirs += 1.0;
                        // Back to where it looked less than a second ago: a twitch.
                        if turned.get(&e.id).is_some_and(|(d, at)| *d == b.dir && now - at < 1.0) { s.flips += 1.0 }
                        turned.insert(e.id, (a.dir, now));
                    }
                    s.stops += (a.walking != b.walking) as u8 as f32;
                    s.jerk += (a.speed - b.speed).abs();
                    let v = b.at - a.at;
                    if v.length() > 0.005 {
                        let off = wrap(way(v) - b.dir as f32 * TAU / SECTORS as f32).abs();
                        s.shown += 1.0;
                        s.off += off;
                        s.astray += (off > 1.0) as u8 as f32;
                    }
                }
            }
        }
        for (name, s) in ["villagers", "on foot", "mounted"].into_iter().zip(sums) {
            println!("{name:9} {:5.0} s of walking; each second {:.2} turns, {:.2} twitches, {:.2} starts or stops, {:.1} tiles/s of speed change; {:.0} degrees off its way, {:.1}% of the time sideways or back",
                s.secs, s.dirs / s.secs, s.flips / s.secs, s.stops / s.secs, s.jerk / s.secs, (s.off / s.shown).to_degrees(), 100.0 * s.astray / s.shown);
        }
    }
}
