//! Terrain, resources on the ground, and random map generation.
use crate::data::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum MapKind { Plains, Lake, River }
pub const MAP_KINDS: [MapKind; 3] = [MapKind::Plains, MapKind::Lake, MapKind::River];
impl MapKind {
    pub fn name(self) -> &'static str {
        match self { MapKind::Plains => "Open Plains", MapKind::Lake => "Great Lake", MapKind::River => "River Crossing" }
    }
}

pub const GRASS: u8 = 0;
pub const DIRT: u8 = 1;
pub const SAND: u8 = 2;
pub const WATER: u8 = 3;
/// Ford: both land units and ships can cross.
pub const SHALLOW: u8 = 4;

/// What can be gathered from a tile.
pub const R_NONE: u8 = 0;
pub const R_BERRY: u8 = 1;
pub const R_TREE: u8 = 2;
pub const R_GOLD: u8 = 3;
pub const R_STONE: u8 = 4;
pub const R_FISH: u8 = 5;
pub const R_GAME: u8 = 6;
/// Stockpile that each ground resource feeds.
pub fn stock_of(r: u8) -> usize {
    match r { R_TREE => WOOD, R_GOLD => GOLD, R_STONE => STONE, _ => FOOD }
}

/// Fixed-point scale for gathered amounts.
pub const SC: i32 = 10_000;

/// What an untouched tile of each resource holds.
pub fn full_amount(r: u8) -> i32 {
    SC * match r { R_BERRY => 125, R_TREE => 100, R_GOLD => 800, R_STONE => 350, R_GAME => 160, _ => 200 }
}

/// xorshift64*: small, fast and identical everywhere.
#[derive(Clone)]
pub struct Rng(pub u64);
impl Rng {
    pub fn new(seed: u64) -> Self { Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1) }
    pub fn next(&mut self) -> u32 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32) as u32
    }
    /// Uniform in 0..n.
    pub fn below(&mut self, n: i32) -> i32 { (self.next() as u64 * n.max(1) as u64 >> 32) as i32 }
    pub fn range(&mut self, a: i32, b: i32) -> i32 { a + self.below(b - a + 1) }
}

/// cos of k/32 turns, scaled by 1024.
const COS: [i32; 9] = [1024, 1004, 946, 851, 724, 569, 392, 200, 0];
pub fn cos32(k: i32) -> i32 {
    let k = k.rem_euclid(32);
    match k { 0..=8 => COS[k as usize], 9..=16 => -COS[(16 - k) as usize], 17..=24 => -COS[(k - 16) as usize], _ => COS[(32 - k) as usize] }
}
pub fn sin32(k: i32) -> i32 { cos32(k - 8) }

pub fn isqrt(v: i64) -> i32 { v.max(0).isqrt() as i32 }

#[derive(Clone)]
pub struct Map {
    pub n: i32,
    pub terrain: Vec<u8>,
    pub res: Vec<u8>,
    pub amount: Vec<i32>,
    /// Tiles that were forest when the match began; only these regrow.
    pub forest: Vec<bool>,
    /// Seam already extended by a deep mine.
    pub deep: Vec<bool>,
    /// Building on the tile, or 0.
    pub occ: Vec<u32>,
    /// Team + 1 allowed through the gate on this tile, or 0, and the state of its door (`AJAR`, `SHUT`, `BOLTED`).
    pub gate: Vec<u8>,
    /// Ground height at tile corners, (n + 1) squared.
    pub height: Vec<u8>,
    /// Trees around each tile, for cover.
    pub cover: Vec<u8>,
    /// Bumped whenever walkability changes.
    pub version: u32,
}

impl Map {
    pub fn idx(&self, x: i32, y: i32) -> usize { (y * self.n + x) as usize }
    pub fn inside(&self, x: i32, y: i32) -> bool { x >= 0 && y >= 0 && x < self.n && y < self.n }
    pub fn tile_at(&self, x: i32, y: i32) -> usize { self.idx((x / FP).clamp(0, self.n - 1), (y / FP).clamp(0, self.n - 1)) }
    pub fn xy(&self, t: usize) -> (i32, i32) { (t as i32 % self.n, t as i32 / self.n) }
    /// Average corner height of a tile.
    pub fn high(&self, t: usize) -> i32 {
        let (x, y) = self.xy(t);
        let w = self.n + 1;
        let h = |x: i32, y: i32| self.height[(y * w + x) as usize] as i32;
        (h(x, y) + h(x + 1, y) + h(x, y + 1) + h(x + 1, y + 1)) / 4
    }
    pub fn is_water(&self, t: usize) -> bool { self.terrain[t] == WATER }

    /// Whether a unit may stand here. `dom` is SHIP for ships or the team number for land units.
    pub fn open(&self, t: usize, dom: u8) -> bool {
        if dom == SHIP_DOM {
            self.terrain[t] >= WATER && self.occ[t] == 0
        } else {
            let g = self.gate[t];
            self.terrain[t] != WATER && matches!(self.res[t], R_NONE | R_FISH | R_GAME) && (self.occ[t] == 0 || g == ANYONE || g & AJAR != 0 || g & 15 == dom + 1)
        }
    }
    /// Whether a unit may step here right now: `open` counts on a friendly gate opening, this waits until it has.
    pub fn pass(&self, t: usize, dom: u8) -> bool { self.open(t, dom) && (self.gate[t] == ANYONE || self.gate[t] & SHUT == 0) }

    pub fn clear_res(&mut self, t: usize) {
        if self.res[t] == R_TREE {
            self.shade(t, -1);
        }
        self.res[t] = R_NONE;
        self.amount[t] = 0;
        self.version += 1;
    }
    fn shade(&mut self, t: usize, d: i32) {
        let (x, y) = self.xy(t);
        for yy in y - 1..=y + 1 {
            for xx in x - 1..=x + 1 {
                if self.inside(xx, yy) {
                    let i = self.idx(xx, yy);
                    self.cover[i] = (self.cover[i] as i32 + d) as u8;
                }
            }
        }
    }
    /// Species of a fish or game tile, 0..3. Bigger catches are rarer.
    pub fn species(&self, t: usize) -> usize { [0, 0, 0, 1, 1, 2][(t * 7 + t / 13) % 6] }
    /// Adds animals, bigger species holding more food.
    pub fn wildlife(&mut self, x: i32, y: i32, r: u8) {
        if self.put(x, y, r) {
            let t = self.idx(x, y);
            self.amount[t] = self.amount[t] * [80, 130, 200][self.species(t)] / 100;
        }
    }
    pub(crate) fn put(&mut self, x: i32, y: i32, r: u8) -> bool {
        if !self.inside(x, y) || x < 1 || y < 1 || x > self.n - 2 || y > self.n - 2 { return false }
        let t = self.idx(x, y);
        if self.res[t] != R_NONE || (r == R_FISH) != (self.terrain[t] == WATER) || self.terrain[t] == SHALLOW || self.occ[t] != 0 { return false }
        self.res[t] = r;
        self.amount[t] = full_amount(r);
        if r == R_TREE { self.shade(t, 1) }
        true
    }

    fn clump(&mut self, rng: &mut Rng, x: i32, y: i32, r: u8, count: i32, keep: &dyn Fn(i32, i32) -> bool) {
        let mut spots = vec![(x, y)];
        let mut placed = 0;
        for _ in 0..count * 40 {
            if placed >= count || spots.is_empty() { break }
            let i = rng.below(spots.len() as i32) as usize;
            let (px, py) = spots[i];
            if keep(px, py) && self.put(px, py, r) {
                placed += 1;
            }
            let d = [(1, 0), (-1, 0), (0, 1), (0, -1)][rng.below(4) as usize];
            let next = (px + d.0, py + d.1);
            if self.inside(next.0, next.1) && (next.0 - x).abs() < 9 && (next.1 - y).abs() < 9 { spots.push(next) }
        }
    }
}
pub const SHIP_DOM: u8 = 255;
/// Gate value for walkable buildings such as farms.
pub const ANYONE: u8 = 255;
/// Door states added to `Map::gate`: open to all comers, closed, and locked (which stands in for the team).
pub const AJAR: u8 = 64;
pub const SHUT: u8 = 32;
pub const BOLTED: u8 = 16;

/// Returns the map and one town center corner tile per start position.
pub fn generate(kind: MapKind, players: usize, seed: u64) -> (Map, Vec<(i32, i32)>) {
    for attempt in 0.. {
        let (map, starts) = attempt_map(kind, players, seed.wrapping_add(attempt));
        if connected(&map, &starts) || attempt > 20 {
            return (map, starts);
        }
    }
    unreachable!()
}

fn attempt_map(kind: MapKind, players: usize, seed: u64) -> (Map, Vec<(i32, i32)>) {
    let mut rng = Rng::new(seed);
    let n = match players { 0..=2 => 100, 3..=4 => 132, 5..=6 => 156, _ => 176 };
    let nn = (n * n) as usize;
    let mut m = Map {
        n, terrain: vec![GRASS; nn], res: vec![0; nn], amount: vec![0; nn], forest: vec![false; nn], deep: vec![false; nn], occ: vec![0; nn], gate: vec![0; nn],
        height: vec![0; ((n + 1) * (n + 1)) as usize], cover: vec![0; nn], version: 1,
    };
    let c = n / 2;
    let step = 32 / players.max(1) as i32;
    let turn = if players % 4 == 0 { step / 2 } else { 0 };
    let radius = n * 35 / 100;
    let starts: Vec<(i32, i32)> = (0..players as i32)
        .map(|i| {
            // 32 divides evenly only for powers of two; spread the remainder.
            let a = i * 32 / players as i32 + turn;
            (c + radius * cos32(a) / 1024 - 2, c + radius * sin32(a) / 1024 - 2)
        })
        .collect();
    let far = |x: i32, y: i32, d: i32| starts.iter().all(|s| (s.0 + 2 - x).pow(2) + (s.1 + 2 - y).pow(2) > d * d);

    // Dirt patches
    for _ in 0..n / 3 {
        let (x, y, r) = (rng.below(n), rng.below(n), rng.range(2, 6));
        blob(&mut m, &mut rng, x, y, r, |m, t| m.terrain[t] = DIRT);
    }
    // Water
    let wobble: Vec<i32> = (0..32).scan(0, |w, _| { *w = (*w * 3 / 4 + rng.range(-2, 2)).clamp(-4, 4); Some(*w) }).collect();
    let mut fish_spots = vec![];
    match kind {
        MapKind::Plains => {}
        MapKind::Lake => {
            let r = n * 17 / 100;
            for y in 0..n {
                for x in 0..n {
                    let d = isqrt(((x - c).pow(2) + (y - c).pow(2)) as i64);
                    let w = wobble[(((x - c) * 3 / r.max(1) + (y - c) * 5 / r.max(1)).rem_euclid(32)) as usize] / 2;
                    let t = m.idx(x, y);
                    if d < r + w { m.terrain[t] = WATER } else if d < r + w + 2 { m.terrain[t] = SAND }
                }
            }
            for _ in 0..players * 7 { fish_spots.push((c + rng.range(-r, r), c + rng.range(-r, r))) }
        }
        MapKind::River => {
            let w = 5 + n / 50;
            let fords = [n / 6, n / 2, n * 5 / 6];
            for y in 0..n {
                let mid = c + wobble[(y * 32 / n) as usize];
                let ford = fords.iter().any(|f| (y - f).abs() <= 3);
                for x in 0..n {
                    let d = (x - mid).abs();
                    let t = m.idx(x, y);
                    if d <= w { m.terrain[t] = if ford { SHALLOW } else { WATER } } else if d <= w + 2 { m.terrain[t] = SAND }
                }
            }
            for _ in 0..players * 7 { fish_spots.push((c + rng.range(-w, w), rng.below(n))) }
        }
    }
    for (x, y) in fish_spots { m.wildlife(x, y, R_FISH) }

    // Ridges are chains of hills, with low mounds between them; all kept off bases and water.
    let w = n + 1;
    let mut hills = vec![];
    for _ in 0..n / 9 {
        let (mut x, mut y, mut a) = (rng.below(n), rng.below(n), rng.below(32));
        for _ in 0..rng.range(1, 5) {
            hills.push((x, y, rng.range(5, 10), rng.range(14, 28)));
            a += rng.range(-3, 3);
            (x, y) = (x + 5 * cos32(a) / 1024, y + 5 * sin32(a) / 1024);
        }
    }
    for _ in 0..n / 4 { hills.push((rng.below(n), rng.below(n), rng.range(3, 5), rng.range(5, 10))) }
    for (hx, hy, r, peak) in hills {
        if !far(hx, hy, r + 9) { continue }
        for y in (hy - r).max(0)..=(hy + r).min(n) {
            for x in (hx - r).max(0)..=(hx + r).min(n) {
                let d = isqrt(((x - hx).pow(2) + (y - hy).pow(2)) as i64 * 256);
                let h = ((r * 16 - d) * 5 / 16).clamp(0, peak);
                let i = (y * w + x) as usize;
                m.height[i] = m.height[i].max(h as u8);
            }
        }
    }
    for y in 0..=n {
        for x in 0..=n {
            let mut near = 9;
            for yy in (y - 5).max(0)..(y + 5).min(n) {
                for xx in (x - 5).max(0)..(x + 5).min(n) {
                    if m.terrain[(yy * n + xx) as usize] >= SAND { near = near.min((xx - x).abs().max((yy - y).abs())) }
                }
            }
            let i = (y * w + x) as usize;
            m.height[i] = (m.height[i] as i32).min((near - 1).max(0) * 5) as u8;
        }
    }

    // Every player gets the same deposits at the same distances, at angles shifted per player.
    for s in &starts {
        let (tx, ty) = (s.0 + 2, s.1 + 2);
        let toward = (0..32).max_by_key(|&k| cos32(k) * (c - tx) + sin32(k) * (c - ty)).unwrap_or(0);
        let clear = |x: i32, y: i32| (x - tx).pow(2) + (y - ty).pow(2) > 25;
        let mut angles: Vec<i32> = (0..8).map(|i| i * 4).collect();
        for i in (1..8).rev() { angles.swap(i, rng.below(i as i32 + 1) as usize) }
        let plan = [(R_BERRY, 10, 8), (R_GOLD, 7, 11), (R_STONE, 5, 12), (R_TREE, 38, 15), (R_TREE, 38, 16), (R_TREE, 30, 15), (R_GOLD, 4, 17), (R_STONE, 4, 17)];
        for (i, (r, count, dist)) in plan.into_iter().enumerate() {
            // Try further angles if water or the map edge is in the way.
            for turn in 0..32 {
                let a = angles[i] + turn;
                // Forward gold and stone make map control matter.
                let a = if i >= 6 { toward + if i == 6 { 3 } else { -3 } + turn } else { a };
                let (x, y) = (tx + dist * cos32(a) / 1024, ty + dist * sin32(a) / 1024);
                if x < 4 || y < 4 || x > n - 5 || y > n - 5 { continue }
                let t = m.idx(x, y);
                if m.terrain[t] >= SAND || m.res[t] != R_NONE || m.cover[t] > 0 { continue }
                m.clump(&mut rng, x, y, r, count, &clear);
                break;
            }
        }
        for _ in 0..6 {
            let a = rng.below(32);
            m.put(tx + 7 * cos32(a) / 1024, ty + 7 * sin32(a) / 1024, R_TREE);
        }
    }
    // Neutral forests and deposits
    for i in 0..n / 4 + n * n / 400 {
        let (x, y) = (rng.below(n), rng.below(n));
        // Real woods first, then copses and lone trees.
        let count = if i < n / 4 { rng.range(24, 75) } else { rng.range(1, 5) };
        if far(x, y, 24) { m.clump(&mut rng, x, y, R_TREE, count, &|x, y| far(x, y, 14)) }
    }
    for i in 0..players * 4 {
        for _ in 0..30 {
            let (x, y) = (rng.below(n), rng.below(n));
            if far(x, y, 22) && m.inside(x, y) && m.res[m.idx(x, y)] == R_NONE && m.terrain[m.idx(x, y)] < SAND {
                m.clump(&mut rng, x, y, if i % 2 == 0 { R_GOLD } else { R_STONE }, 5, &|_, _| true);
                break;
            }
        }
    }
    for t in 0..nn { m.forest[t] = m.res[t] == R_TREE }
    for _ in 0..n / 4 {
        let (x, y) = (rng.below(n), rng.below(n));
        if far(x, y, 12) { m.wildlife(x, y, R_GAME) }
    }
    m.version = 1;
    (m, starts)
}

fn blob(m: &mut Map, rng: &mut Rng, x: i32, y: i32, r: i32, f: impl Fn(&mut Map, usize)) {
    for yy in y - r..=y + r {
        for xx in x - r..=x + r {
            if m.inside(xx, yy) && (xx - x).pow(2) + (yy - y).pow(2) <= r * r - rng.below(r * 2) {
                let t = m.idx(xx, yy);
                f(m, t);
            }
        }
    }
}

fn connected(m: &Map, starts: &[(i32, i32)]) -> bool {
    let mut seen = vec![false; m.terrain.len()];
    let first = m.idx(starts[0].0, starts[0].1);
    let mut stack = vec![first];
    seen[first] = true;
    while let Some(t) = stack.pop() {
        let (x, y) = m.xy(t);
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            if m.inside(x + dx, y + dy) {
                let u = m.idx(x + dx, y + dy);
                if !seen[u] && m.open(u, 0) { seen[u] = true; stack.push(u) }
            }
        }
    }
    starts.iter().all(|s| seen[m.idx(s.0, s.1)])
}
