//! Animals: which live on each map, where they stand when a match begins, and what the wild ones do.
//! What sets them apart is in `BEASTS` and `BASE`; the behaviour here goes by their `Way` alone.
use crate::{data::*, lands::MapKind, map::*, units::*, world::*};
use std::collections::VecDeque;
use Kind::*;

/// The animals of a map.
#[derive(Clone, Copy, Debug)]
pub struct Fauna {
    /// The small breed every player starts with, and the large one of the Castle Age.
    pub herd: [Kind; 2],
    /// Game near the towns and further off.
    pub prey: [Kind; 2],
    pub hunter: Kind,
}
impl Fauna {
    pub fn kinds(&self) -> Vec<Kind> { self.herd.into_iter().chain(self.prey).chain([self.hunter]).collect() }
}

pub fn fauna(map: MapKind) -> Fauna {
    use MapKind::*;
    let (small, large, near, far, hunter) = match map {
        Plains | Lake | River | Arena | FourLakes | Continental | Crimea | Steppe => (Sheep, Cow, Deer, Boar, Wolf),
        Hideout | Danube | BlackForest | Baltic => (Pig, Cow, Deer, Boar, Bear),
        Italy | InlandSea => (Pig, Cow, Deer, Boar, Wolf),
        Bosphorus | Carpathians => (Sheep, Cow, Deer, Boar, Bear),
        Fjords | Iceland => (Sheep, Cow, Deer, Deer, Wolf),
        Taiga => (Sheep, Cow, Deer, Deer, Bear),
        GoldRush | GreatLakes => (Turkey, Cow, Deer, Deer, Bear),
        Panama | Mexico | Yucatan => (Turkey, Cow, Deer, Boar, Panther),
        Andes => (Llama, Cow, Deer, Deer, Panther),
        Alps => (Goat, Cow, Ibex, Deer, Bear),
        Iberia | Acropolis | Aegean => (Goat, Cow, Ibex, Boar, Wolf),
        SilkRoad => (Goat, Cow, Ibex, Deer, Wolf),
        Khyber => (Goat, Buffalo, Ibex, Boar, Tiger),
        Arabia | Oases => (Goat, Cow, Ostrich, Ibex, Lion),
        Nile => (Goat, Buffalo, Ostrich, Ibex, Lion),
        Mesopotamia => (Goat, Buffalo, Ostrich, Boar, Lion),
        Rift => (Goat, Cow, Zebra, Elephant, Lion),
        Islands | Gorges | Archipelago | Treasure => (Pig, Buffalo, Deer, Boar, Tiger),
        Mekong => (Pig, Buffalo, Deer, Elephant, Tiger),
        Ganges => (Goat, Buffalo, Deer, Elephant, Tiger),
    };
    Fauna { herd: [small, large], prey: [near, far], hunter }
}

/// A wild animal when the match begins, on a tile.
#[derive(Clone, Copy, Debug)]
pub struct Den { pub kind: Kind, pub x: i32, pub y: i32, /** The start it belongs to. */ pub of: usize }

/// How near a town those that hunt may live, in tiles.
pub const QUIET: i32 = 20;

/// Places the wild animals: every player gets the same ones, as far away as everybody else's.
pub fn stock(m: &Map, kind: MapKind, starts: &[(i32, i32)], seed: u64) -> Vec<Den> {
    let f = fauna(kind);
    let mut rng = Rng::new(seed ^ 0xFA07A);
    let towns: Vec<(i32, i32)> = starts.iter().map(|s| (s.0 + 2, s.1 + 2)).collect();
    let steps: Vec<Vec<i32>> = starts.iter().map(|&s| walk(m, s)).collect();
    let mut dens: Vec<Den> = vec![];
    // How far out to look first, and how near it may be if there is no room for all.
    for (k, far, near) in [(f.prey[0], 16, 11), (f.prey[1], 23, 16), (f.prey[0], 31, 22), (f.hunter, 27, QUIET + 2)] {
        let (turn, group) = (rng.below(32), k.beast().unwrap().group);
        let found = (near..=far).rev().find_map(|d| {
            let mut taken: Vec<(i32, i32)> = vec![];
            (0..starts.len()).map(|i| (0..32).find_map(|a| {
                let (x, y) = (towns[i].0 + d * cos32(a * 5 + turn) / 1024, towns[i].1 + d * sin32(a * 5 + turn) / 1024);
                let apart = |q: (i32, i32), r: i32| (q.0 - x).pow(2) + (q.1 - y).pow(2) >= r * r;
                let fits = towns.iter().enumerate().all(|(j, &t)| j == i || apart(t, d)) && dens.iter().map(|a| (a.x, a.y)).chain(taken.iter().copied()).all(|q| apart(q, 7));
                if !fits { return None }
                let mut room: Vec<(i32, i32, i32)> = (-3..=3).flat_map(|b| (-3..=3).map(move |a| (a * a + b * b, x + a, y + b)))
                    .filter(|&(_, x, y)| x > 1 && y > 1 && x < m.n - 2 && y < m.n - 2 && (x + y) % 2 == 0 && steps[i][m.idx(x, y)] <= 2 * d).collect();
                room.sort_unstable();
                // The first of them stands on the very spot, so the distance is the same for everybody.
                if room.first().is_none_or(|r| r.0 > 1) || room.len() < group as usize + 3 { return None }
                taken.push((x, y));
                Some(room.into_iter().take(group as usize).map(|(_, x, y)| Den { kind: k, x, y, of: i }).collect::<Vec<_>>())
            })).collect::<Option<Vec<_>>>()
        });
        dens.extend(found.into_iter().flatten().flatten());
    }
    dens
}

/// Steps from a place to every tile, far too many where nobody can go.
pub(crate) fn walk(m: &Map, from: (i32, i32)) -> Vec<i32> {
    let mut steps = vec![i32::MAX; m.terrain.len()];
    steps[m.idx(from.0, from.1)] = 0;
    let mut next = VecDeque::from([from]);
    while let Some((x, y)) = next.pop_front() {
        let n = steps[m.idx(x, y)] + 1;
        for (x, y) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
            if m.inside(x, y) && m.open(m.idx(x, y), BEAST_DOM) && n < steps[m.idx(x, y)] { steps[m.idx(x, y)] = n; next.push_back((x, y)) }
        }
    }
    steps
}

/// From how far villagers throw at wild animals.
pub(crate) const THROW: i32 = 3 * FP;
/// How far one that fights keeps after somebody, from where it lives.
const TERRITORY: i32 = 8 * FP;
/// How close one that hunts lets people come, and how far from home it looks for them.
const NOTICE: i32 = 4 * FP;
/// How far those that flee run, and how far the fright spreads.
const SCARE: i32 = 5 * FP;
/// Ticks a carcass keeps after somebody last cut from it, and what it loses a tick from then on.
const FRESH: u32 = 4 * GSEC as u32;
const ROT: i32 = SC / 2 / GSEC;

impl World {
    /// Whether the villagers of `p` may eat this animal, once it is down.
    pub fn edible(&self, p: u8, a: &Ent) -> bool { a.kind.beast().is_some() && (a.owner == p || a.owner == NOBODY && a.food > 0) }

    /// How many villagers it takes to bring an animal down before it has done for one of them.
    pub(crate) fn party(&self, p: u8, a: &Ent) -> i32 {
        let (t, v) = (self.stat(a), &self.players[p as usize].stats[Villager as usize]);
        if t.atk == 0 || a.hp <= 0 { return 1 }
        let time = a.hp / damage(v.atk, false, &v.bonus, t) * v.reload;
        1 + time * damage(t.atk, t.pierce, &t.bonus, v) / t.reload * 5 / (v.hp * 4).max(1)
    }

    /// Takes every wild animal off the map, for tests and staged scenes.
    pub fn tame(&mut self) {
        for e in self.ents.iter_mut() { if let Some(a) = e.take_if(|a| a.owner == NOBODY) { self.free.push(a.id & 0xffff) } }
        self.game = 0;
    }

    /// Food on all the game there is.
    pub(crate) fn wild_food(&self) -> i32 { self.iter().filter(|a| a.owner == NOBODY && a.hp > 0).map(|a| a.food / SC).sum() }

    /// A wild animal with meat on it stays where it is brought down. False if `id` is none, or there is nothing left of it.
    pub(crate) fn fell(&mut self, id: u32) -> bool {
        let now = self.tick;
        let Some(a) = self.get_mut(id).filter(|a| a.owner == NOBODY && a.food > 0) else { return false };
        (a.hp, a.target, a.fought) = (0, 0, now);
        true
    }

    /// What nobody eats spoils. Returns false once nothing is left.
    pub(crate) fn rot(&self, e: &mut Ent) -> bool {
        if self.tick > e.fought + FRESH { e.food -= ROT }
        e.food > 0
    }

    /// What a wild animal does in a tick. Returns false once it is gone.
    pub(crate) fn live(&mut self, e: &mut Ent) -> bool {
        e.anim = Anim::Idle;
        if e.carcass() { return self.rot(e) }
        e.cooldown = (e.cooldown - 1).max(0);
        let Some(way) = e.kind.beast().map(|b| b.way) else { return e.hp > 0 };
        if way == Way::Herd { self.graze(e) }
        let now = self.tick + (e.id & 0xffff) * 37;
        if way == Way::Hunts && e.target == 0 && now % 8 == 0 { e.target = self.victim(e) }
        if e.target != 0 {
            let id = e.target;
            let close = self.get(id).is_some_and(|t| t.inside == 0 && t.hp > 0 && dist(t.x - e.home.0, t.y - e.home.1) < TERRITORY) && dist(e.x - e.home.0, e.y - e.home.1) < TERRITORY;
            if close && self.strike(e, id) { return e.hp > 0 }
            let stop = self.get(id).map_or(0, |t| self.reach(e, t)) * 9 / 10;
            if !close || self.travel(e, Goal::Ent(id), stop, 0) == Trip::Lost { (e.target, e.stuck, e.wp_until) = (0, 0, 0) }
            return e.hp > 0;
        }
        // Grazes here and there around its home, and hurries only when it is far from it.
        let spot = (now / (14 * GSEC as u32)).wrapping_mul(2_654_435_761) >> 16;
        let (a, r) = (spot as i32 % 32, FP * (spot as i32 / 32 % 4) / 2);
        let far = dist(e.x - e.home.0, e.y - e.home.1) > SCARE / 2;
        let (x, y) = if far { e.home } else { (e.home.0 + r * cos32(a) / 1024, e.home.1 + r * sin32(a) / 1024) };
        if self.map.open(self.map.tile_at(x, y), BEAST_DOM) && self.travel(e, Goal::Pt { x, y, gx: x, gy: y }, FP / 3, if far { 0 } else { 320 }) == Trip::Lost {
            (e.home, e.stuck, e.wp_until) = ((e.x, e.y), 0, 0);
        }
        e.hp > 0
    }

    /// Somebody who came too close to an animal that hunts.
    fn victim(&self, e: &Ent) -> u32 {
        let (cx, cy, r) = (e.x / FP, e.y / FP, NOTICE / FP);
        let mut best = (NOTICE, 0);
        for (x, y) in (cy - r..=cy + r).flat_map(|y| (cx - r..=cx + r).map(move |x| (x, y))) {
            if !self.map.inside(x, y) { continue }
            let mut i = self.first[self.map.idx(x, y)];
            while i != 0 {
                let slot = i as usize - 1;
                i = self.after[slot];
                let Some(o) = &self.ents[slot] else { continue };
                if o.owner == NOBODY || o.kind.is_ship() || o.kind.beast().is_some() || o.inside != 0 || dist(o.x - e.home.0, o.y - e.home.1) > TERRITORY * 3 / 4 { continue }
                best = best.min((dist(o.x - e.x, o.y - e.y), o.id));
            }
        }
        best.1
    }

    /// A blow lands on a wild animal or comes from one: the animal and those around it answer, and a villager at work defends himself.
    pub(crate) fn provoke(&mut self, id: u32, prof: &Prof) {
        let Some(t) = self.get(id) else { return };
        let (x, y, way) = (t.x, t.y, t.kind.beast().map(|b| b.way));
        if t.owner == NOBODY && way == Some(Way::Flees) {
            let flock: Vec<u32> = self.iter().filter(|a| a.owner == NOBODY && a.hp > 0 && a.kind.beast().is_some_and(|b| b.way == Way::Flees) && dist(a.x - x, a.y - y) < SCARE).map(|a| a.id).collect();
            for a in flock { self.bolt(a, prof.pos) }
        } else if t.owner == NOBODY && t.target == 0 && way != Some(Way::Herd) {
            self.get_mut(id).unwrap().target = prof.src;
        } else if prof.owner == NOBODY && t.kind == Villager && matches!(t.order, Order::Idle | Order::Gather { .. } | Order::Farm(_) | Order::Build(_) | Order::Butcher(_) | Order::DropOff(_)) && t.order != Order::Butcher(prof.src) {
            let t = self.get_mut(id).unwrap();
            if t.order != Order::Idle { t.queue.push_front(t.order) }
            (t.order, t.stuck, t.wp_until) = (Order::Attack(prof.src), 0, 0);
        }
    }

    /// Runs from a place, and lives where it stops.
    fn bolt(&mut self, id: u32, from: (i32, i32)) {
        let a = self.get(id).unwrap();
        let (dx, dy) = (a.x - from.0, a.y - from.1);
        let (l, edge) = (dist(dx, dy).max(1), self.map.n * FP - 2 * FP);
        let (dx, dy) = (dx * 1024 / l, dy * 1024 / l);
        let to = [0, 3, -3, 6, -6, 9, -9].into_iter().map(|k| (a.x + (dx * cos32(k) - dy * sin32(k)) / 1024 * 5, a.y + (dx * sin32(k) + dy * cos32(k)) / 1024 * 5))
            .find(|p| p.0 > 2 * FP && p.1 > 2 * FP && p.0 < edge && p.1 < edge && self.map.open(self.map.tile_at(p.0, p.1), BEAST_DOM));
        if let Some(to) = to { let a = self.get_mut(id).unwrap(); (a.home, a.wp_until, a.stuck) = (to, 0, 0) }
    }
}
