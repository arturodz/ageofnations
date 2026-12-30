//! Gates: several tiles in line with a wall, piers at both ends and a passage between them that opens for friends.
use crate::{data::*, map::*, world::*};

/// Ticks the door takes to open, and stays open after the last one through.
pub const SWING: i32 = 10;
const LINGER: i32 = 12;
/// How near a friend on the move calls the door open.
const CALL: i32 = 5 * FP / 2;
/// Directions a gate can take: along either axis, then both diagonals, each of which runs over two stairs of tiles.
pub const GATE_DIRS: u8 = 6;

/// Tiles of a gate in order along the wall; the first and last carry the piers and never open.
pub fn gate_tiles(dir: u8, x: i32, y: i32) -> Vec<(i32, i32)> {
    let d: &[(i32, i32)] = match dir {
        0 => &[(-1, 0), (0, 0), (1, 0), (2, 0)],
        1 => &[(0, -1), (0, 0), (0, 1), (0, 2)],
        2 => &[(-1, -1), (0, -1), (0, 0), (1, 0), (1, 1)],
        3 => &[(-1, -1), (-1, 0), (0, 0), (0, 1), (1, 1)],
        4 => &[(-1, 1), (0, 1), (0, 0), (1, 0), (1, -1)],
        _ => &[(-1, 1), (-1, 0), (0, 0), (0, -1), (1, -1)],
    };
    d.iter().map(|d| (x + d.0, y + d.1)).collect()
}

/// Where the middle of a gate lies, in sub-tile units.
fn middle(dir: u8, x: i32, y: i32) -> (i32, i32) {
    (x * FP + if dir == 0 { FP } else { FP / 2 }, y * FP + if dir == 1 { FP } else { FP / 2 })
}

impl Ent {
    /// The tiles of a gate, piers first and last.
    pub fn gate_tiles(&self) -> Vec<(i32, i32)> {
        gate_tiles(self.dir, self.x / FP - (self.dir == 0) as i32, self.y / FP - (self.dir == 1) as i32)
    }
}

impl World {
    /// Closest point of an entity's footprint.
    pub fn nearest(&self, x: i32, y: i32, t: &Ent) -> (i32, i32) {
        if t.kind.is_gate() {
            let at = |(a, b): (i32, i32)| (x.clamp(a * FP, a * FP + FP), y.clamp(b * FP, b * FP + FP));
            return t.gate_tiles().into_iter().map(at).min_by_key(|p| dist(p.0 - x, p.1 - y)).unwrap();
        }
        let half = BASE[t.kind as usize].size * FP / 2;
        (x.clamp(t.x - half, t.x + half), y.clamp(t.y - half, t.y + half))
    }

    /// Whether a gate fits, on open ground or over the player's own finished wall.
    pub fn can_gate(&self, p: u8, kind: Kind, dir: u8, x: i32, y: i32) -> bool {
        let pl = &self.players[p as usize];
        kind.is_gate() && self.map.inside(x, y) && dir < GATE_DIRS && pl.stats[kind as usize].age <= pl.age && gate_tiles(dir, x, y).into_iter().all(|(x, y)| self.gate_ground(p, kind, x, y))
    }
    /// Whether one tile of a gate could stand here.
    pub fn gate_ground(&self, p: u8, kind: Kind, x: i32, y: i32) -> bool {
        if x < 1 || y < 1 || x > self.map.n - 2 || y > self.map.n - 2 { return false }
        let t = self.map.idx(x, y);
        let team = self.players[p as usize].team as usize;
        self.vis[team][t] > 0 && self.map.terrain[t] < WATER && self.map.res[t] == R_NONE && (self.map.occ[t] == 0 || self.own_wall(p, kind, t))
    }
    fn own_wall(&self, p: u8, kind: Kind, t: usize) -> bool {
        self.get(self.map.occ[t]).is_some_and(|e| e.owner == p && e.done && (e.kind == Kind::Palisade || (e.kind == Kind::Wall && kind == Kind::Gate)))
    }

    /// The direction that replaces most of the wall already standing here, or the first that fits.
    pub fn fit_gate(&self, p: u8, kind: Kind, x: i32, y: i32) -> Option<u8> {
        let wall = |d: u8| gate_tiles(d, x, y).into_iter().filter(|&(x, y)| self.own_wall(p, kind, self.map.idx(x, y))).count();
        (0..GATE_DIRS).filter(|&d| self.can_gate(p, kind, d, x, y)).max_by_key(|&d| (wall(d), GATE_DIRS - d))
    }

    pub(crate) fn place_gate(&mut self, p: u8, kind: Kind, dir: u8, x: i32, y: i32) -> Option<u32> {
        if !self.can_gate(p, kind, dir, x, y) || !self.pay(p, self.players[p as usize].stats[kind as usize].cost) { return None }
        for (x, y) in gate_tiles(dir, x, y) { self.kill(self.map.occ[self.map.idx(x, y)], NOBODY) }
        Some(self.add_gate(p, kind, dir, x, y, false))
    }

    pub fn add_gate(&mut self, p: u8, kind: Kind, dir: u8, x: i32, y: i32, done: bool) -> u32 {
        let at = middle(dir, x, y);
        let id = self.found(p, kind, at, done);
        self.get_mut(id).unwrap().dir = dir;
        self.stamp(id);
        id
    }

    /// Locks or unlocks the player's gates. Everyone looks for a new way at once.
    pub(crate) fn lock(&mut self, gates: &[u32], on: bool) {
        for &id in gates {
            let Some(mut e) = self.ents[(id & 0xffff) as usize].take_if(|e| e.id == id) else { continue };
            if e.kind.is_gate() { e.locked = on; self.swing(&mut e) }
            self.ents[(id & 0xffff) as usize] = Some(e);
        }
        self.nav.forget();
        for e in self.ents.iter_mut().flatten() { e.wp_until = 0 }
    }

    /// Opens and closes a gate, and tells the map who may pass.
    pub(crate) fn swing(&mut self, e: &mut Ent) {
        let tiles = self.footprint(e);
        let inside = &tiles[1..tiles.len() - 1];
        let mut state = self.players[e.owner as usize].team + 1;
        if e.done {
            let (mut held, mut called) = (false, false);
            let (cx, cy) = (e.x / FP, e.y / FP);
            for y in (cy - 5).max(0)..=(cy + 5).min(self.map.n - 1) {
                for x in (cx - 5).max(0)..=(cx + 5).min(self.map.n - 1) {
                    let mut i = self.first[self.map.idx(x, y)];
                    while i != 0 {
                        let slot = i as usize - 1;
                        i = self.after[slot];
                        let Some(o) = &self.ents[slot] else { continue };
                        // The grid is from the start of the tick; where a unit stands is from now.
                        let within = inside.contains(&self.map.tile_at(o.x, o.y));
                        held |= within;
                        called |= !self.hostile(o.owner, e.owner) && !o.kind.is_ship() && (within || (o.anim == Anim::Walk && self.gap(o.x, o.y, e) < CALL));
                    }
                }
            }
            if (called && !e.locked) || (held && e.ajar == SWING) {
                e.ajar = (e.ajar + 1).min(SWING);
                e.prog = LINGER;
            } else if e.prog > 0 && !e.locked && e.ajar == SWING { e.prog -= 1 } else { e.ajar = (e.ajar - 1).max(0) }
            state = if e.locked { BOLTED } else { state } | if e.ajar == SWING { AJAR } else { SHUT };
        }
        if inside.iter().all(|&t| self.map.gate[t] == state) { return }
        for &t in inside { self.map.gate[t] = state }
        self.map.version += 1;
    }
}
