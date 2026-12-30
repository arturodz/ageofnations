//! How units move on screen: eased positions, turning, and which frame of which movement to show. It follows the
//! simulation and never writes to it.
use crate::art::sheet;
use macroquad::prelude::*;
use sim::*;
use std::f32::consts::{FRAC_PI_4, TAU};

/// The movements a unit's sheet can hold. Wood, Food and Ore are the walk with a load.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Clip { Idle, Walk, Attack, Die, Wood, Food, Ore, Chop, Mine, Farm, Build, Forage }
pub const CLIPS: [(&str, Clip); 12] = [
    ("idle", Clip::Idle), ("walk", Clip::Walk), ("attack", Clip::Attack), ("die", Clip::Die), ("wood", Clip::Wood), ("food", Clip::Food), ("ore", Clip::Ore),
    ("chop", Clip::Chop), ("mine", Clip::Mine), ("farm", Clip::Farm), ("build", Clip::Build), ("forage", Clip::Forage),
];

/// When each of the eight frames of work begins, as a share of the cycle; matches WORK in art/blender/units.py.
const WORK: [f32; 8] = [0.0, 0.13, 0.27, 0.41, 0.56, 0.76, 0.86, 0.94];
/// Frame of an attack on which the blow lands or the shot leaves.
const HIT: usize = 3;
/// Ticks each frame of an attack is shown.
const BEAT: f32 = 1.7;
/// Point of the walk where the feet pass each other, the nearest to standing; again half a cycle later.
const PASSING: f32 = 0.28;

#[derive(Clone, Copy)]
pub struct Gait {
    id: u32,
    /// Position before the last tick.
    prev: (i32, i32),
    /// Smoothed position in tiles.
    pub at: Vec2,
    heading: f32,
    /// 0 faces the viewer, then clockwise as seen from above: 2 left, 4 away, 6 right.
    pub dir: i32,
    /// Share of the walking cycle, driven by distance so that feet do not slide.
    phase: f32,
    /// Tiles per second, smoothed.
    speed: f32,
    walking: bool,
    pub sheet: &'static str,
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

/// Who is drawn for this entity. Men and women do the same work.
pub fn look(e: &Ent) -> &'static str {
    match (e.kind, e.captive > 0, trait_of(e.id, 1) < 0.5) {
        (Kind::Villager, false, false) => "villager_m",
        (Kind::Villager, false, true) => "villager_f",
        (Kind::Villager, true, false) => "captive_m",
        (Kind::Villager, true, true) => "captive_f",
        _ => sheet(e.kind),
    }
}

/// Angle on the ground from the viewer's side, for a facing in tile coordinates.
pub fn bearing(face: (i32, i32)) -> f32 { ((face.1 - face.0) as f32).atan2((face.0 + face.1) as f32) }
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

impl Motion {
    fn get(&self, id: u32) -> Option<&Gait> { self.by_slot.get((id & 0xffff) as usize).filter(|g| g.id == id) }

    /// Call before each simulation tick.
    pub fn remember(&mut self, w: &World) {
        for e in w.iter().filter(|e| !e.kind.is_building()) {
            let i = (e.id & 0xffff) as usize;
            if self.by_slot.len() <= i { self.by_slot.resize(i + 1, Gait { id: 0, prev: (0, 0), at: Vec2::ZERO, heading: 0.0, dir: 0, phase: 0.0, speed: 0.0, walking: false, sheet: "" }) }
            let g = &mut self.by_slot[i];
            if g.id != e.id { *g = Gait { id: e.id, prev: (e.x, e.y), at: tiles(e.x, e.y), heading: bearing(e.face), dir: (bearing(e.face) / FRAC_PI_4).round() as i32 & 7, phase: trait_of(e.id, 2), speed: 0.0, walking: false, sheet: look(e) } }
            g.prev = (e.x, e.y);
        }
    }

    /// Moves everything on by one drawn frame. `stride` gives the tiles a sheet covers in one cycle.
    pub fn advance(&mut self, w: &World, alpha: f32, dt: f32, stride: impl Fn(&str) -> f32) {
        for e in w.iter() {
            let Some(g) = self.by_slot.get_mut((e.id & 0xffff) as usize).filter(|g| g.id == e.id) else { continue };
            g.sheet = look(e);
            // Units are pushed about a little every tick; following with a slight delay turns that into a flowing line.
            let mut goal = tiles(g.prev.0, g.prev.1).lerp(tiles(e.x, e.y), alpha);
            if e.kind.is_ship() { goal += offing(&w.map, goal) }
            let old = g.at;
            g.at = if goal.distance_squared(old) > 2.0 { goal } else { old.lerp(goal, 1.0 - (-dt * 20.0).exp()) };
            let step = g.at.distance(old).min(0.5);
            g.speed += (step / dt.max(0.001) - g.speed) * (1.0 - (-dt * 12.0).exp());
            // A unit held up for a moment keeps its legs going; one that is only being pushed does not start them.
            let on = if e.anim == Anim::Walk { g.speed > if g.walking { 0.10 } else { 0.25 } } else { false };
            if on && !g.walking { g.phase = PASSING + if trait_of(e.id, 3) < 0.5 { 0.0 } else { 0.5 } }
            let before = g.phase;
            if on || g.walking { g.phase += step / (stride(g.sheet) * (0.95 + 0.1 * trait_of(e.id, 4))) }
            if !on && g.walking {
                // Coming to a halt: finish the step until the feet are side by side.
                g.phase += dt * 1.1;
                let past = |p: f32| ((p - PASSING) * 2.0).floor();
                g.walking = past(g.phase) == past(before) && matches!(e.anim, Anim::Walk | Anim::Idle);
            } else { g.walking = on }
            let turn = if e.kind.is_ship() { 2.6 } else if BASE[e.kind as usize].class & class::SIEGE != 0 { 4.0 } else { 9.5 } * dt;
            g.heading = wrap(g.heading + wrap(bearing(e.face) - g.heading).clamp(-turn, turn));
            // Changing direction takes a little more than half way, so that nobody flickers between two.
            if wrap(g.heading - g.dir as f32 * FRAC_PI_4).abs() > FRAC_PI_4 * 0.6 { g.dir = (g.heading / FRAC_PI_4).round() as i32 & 7 }
        }
    }

    /// Smoothed position in tiles. Workers may share one spot in the simulation, so each keeps a little to one side.
    pub fn at(&self, e: &Ent) -> Vec2 {
        let aside = if e.kind == Kind::Villager { vec2(trait_of(e.id, 7) - 0.5, trait_of(e.id, 8) - 0.5) * 0.15 } else { Vec2::ZERO };
        self.get(e.id).map_or(tiles(e.x, e.y), |g| g.at) + aside
    }
    pub fn dir(&self, e: &Ent) -> i32 { self.get(e.id).map_or((bearing(e.face) / FRAC_PI_4).round() as i32 & 7, |g| g.dir) }

    /// Who fell at this spot, for the body: the sheet, the way they looked and where they were drawn.
    pub fn fallen(&self, kind: Kind, x: i32, y: i32) -> Option<(&'static str, i32, Vec2)> {
        let far = |g: &&Gait| (g.prev.0 - x).abs() + (g.prev.1 - y).abs();
        let same = |g: &&Gait| if kind == Kind::Villager { g.sheet.starts_with("villager") || g.sheet.starts_with("captive") } else { g.sheet == sheet(kind) };
        self.by_slot.iter().filter(same).min_by_key(far).filter(|g| far(g) < FP).map(|g| (g.sheet, g.dir, g.at))
    }

    /// The movement and frame to show now; `len` gives the number of frames in a clip.
    pub fn pose(&self, w: &World, e: &Ent, alpha: f32, time: f64, len: impl Fn(Clip) -> usize) -> (Clip, usize) {
        // It falls as the first cut is made; the meat taken since tells how long ago.
        if e.carcass() { return (Clip::Die, (((meat(e.kind) * SC - e.food) / 1500) as usize).min(len(Clip::Die) - 1)) }
        let g = self.get(e.id);
        let salt = trait_of(e.id, 5);
        if let Some(g) = g.filter(|g| g.walking) {
            let clip = if e.kind != Kind::Villager || e.carry <= SC { Clip::Walk } else { match stock_of(e.carry_res) { WOOD if e.captive == 0 => Clip::Wood, FOOD if e.captive == 0 => Clip::Food, _ => Clip::Ore } };
            let n = len(clip);
            return (clip, (g.phase.rem_euclid(1.0) * n as f32 + 0.5) as usize % n);
        }
        match e.anim {
            Anim::Fight | Anim::Work if e.kind == Kind::Monk => (Clip::Attack, (time * 8.0 + salt as f64 * 8.0) as usize % len(Clip::Attack)),
            Anim::Fight => (Clip::Attack, blow(e.cooldown as f32 - alpha, (w.stat(e).reload * GSEC / 10).max(4) as f32, BASE[e.kind as usize].class & class::SIEGE != 0)),
            Anim::Work if e.kind == Kind::Villager => {
                let clip = match e.order { Order::Gather { r: R_TREE, .. } => Clip::Chop, Order::Gather { r: R_GOLD | R_STONE, .. } => Clip::Mine, Order::Farm(_) => Clip::Farm, Order::Build(_) => Clip::Build, _ => Clip::Forage };
                // The simulation reports a stroke, and the sound plays, when this reaches 0.
                let p = ((w.tick.wrapping_sub(1).wrapping_add(e.id) % 20) as f32 + alpha) / 20.0;
                (clip, WORK.iter().rposition(|t| *t <= p).unwrap_or(0))
            }
            _ => {
                let n = len(Clip::Idle);
                // Mostly standing still; now and then a shift of weight and a look around, each at their own time.
                let every = 6.0 + 6.0 * salt as f64;
                let t = (time + 40.0 * salt as f64).rem_euclid(every);
                if n > 4 {
                    // Animals graze most of the time.
                    (Clip::Idle, [0, 1, 2, 3, 2, 4, 2, 3, 2, 4, 1, 0, 5, 0][(t / every * 14.0) as usize % 14])
                } else { (Clip::Idle, *[1, 2, 2, 2, 2, 2, 1, 0, 0, 3, 3, 3].get((t / 0.22) as usize).unwrap_or(&0) % n) }
            }
        }
    }
}

/// Frame of an attack: the blow falls the moment the simulation deals it, the swing before it is timed to end there.
fn blow(left: f32, full: f32, siege: bool) -> usize {
    let since = full - left;
    // Engines are slowly wound back.
    let after = if siege { full * 0.17 } else { BEAT };
    if since < BEAT { HIT } else if since < BEAT + 3.0 * after { HIT + 1 + ((since - BEAT) / after) as usize } else if left < BEAT * HIT as f32 { HIT - 1 - (left / BEAT).max(0.0) as usize } else { 0 }
}

fn tiles(x: i32, y: i32) -> Vec2 { vec2(x as f32, y as f32) / FP as f32 }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blows_are_wound_up_land_on_time_and_are_followed_through() {
        for full in [18.0, 24.0, 36.0, 72.0] {
            let seen: Vec<usize> = (0..=(full as i32 * 4)).map(|i| blow(full - i as f32 / 4.0, full, full > 60.0)).collect();
            assert_eq!(seen[0], HIT);
            let mut order = seen.clone();
            order.dedup();
            assert_eq!(order, [3, 4, 5, 6, 0, 1, 2], "{full}");
        }
    }
    #[test]
    fn ships_are_drawn_clear_of_the_beach_but_stay_in_the_middle_of_a_channel() {
        let mut w = World::new(&Setup { map: MapKind::Plains, seed: 1, pop: 50, seats: (0..2).map(|i| Seat { civ: 0, team: i, ai: 0 }).collect() });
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

        let mut w = World::new(&Setup { map: MapKind::Plains, seed: 1, pop: 50, seats: (0..2).map(|i| Seat { civ: 0, team: i, ai: 0 }).collect() });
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
                m.advance(&w, i as f32 / 3.0, 1.0 / 60.0, |_| 1.0);
                let g = m.get(id).unwrap();
                turned = turned.max(wrap(g.heading - was.heading).abs());
                if g.walking && was.walking { frames += g.phase - was.phase; walked += g.at.distance(was.at) }
            }
        }
        assert!(walked > 1.0 && (frames / walked - 1.0).abs() < 0.06, "{frames} cycles over {walked} tiles");
        assert!(turned < 0.2, "turning is gradual");
    }
}
