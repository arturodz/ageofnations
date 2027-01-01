//! The computer player's town wall: a ring with cut corners and a gate in every side, laid gates first so that no
//! building takes their place. It counts as closed when no stranger can walk through the line.
use crate::{ai::*, command::*, data::*, gate::*, map::*, nav::Step, world::*};

/// Tiles from the town centre to each side, best first, and how much of every corner is cut off.
const REACH: [i32; 6] = [15, 14, 16, 13, 17, 12];
const CUT: i32 = 6;
/// The same for the walls a match can begin with.
const FORT: i32 = 18;
/// A `dom` that no gate opens for.
const STRANGER: u8 = 200;
/// Ticks until builders are sent to the same piece again, times the number of tries: one deep in a wood is never reached.
const AGAIN: u32 = 400;

/// Gates still to be found or raised, as direction and tile, and the corners of the ring.
#[derive(Default)]
pub struct Ring {
    gates: Vec<(u8, i32, i32)>,
    corners: Vec<(i32, i32)>,
    planned: bool,
    /// Tiles of the line and of the lanes through its gates, in order, where nothing else may be built.
    keep: Vec<usize>,
    /// Unfinished pieces, how often builders were sent to each, and when last.
    sent: Vec<(u32, u32, u32)>,
}

impl Ring {
    /// A wall once begun is finished.
    pub(crate) fn begun(&self) -> bool { !self.gates.is_empty() }
    pub(crate) fn keeps(&self, t: usize) -> bool { self.keep.binary_search(&t).is_ok() }
}

impl World {
    /// Begins the match with a stone wall around every town. Its owner's computer looks after it as after its own.
    pub(crate) fn fortify(&mut self) {
        let fog = std::mem::take(&mut self.vis);
        self.vis = fog.iter().map(|v| vec![1; v.len()]).collect();
        for p in 0..self.players.len() as u8 {
            let Some(home) = self.iter().find(|e| e.owner == p && e.kind == Kind::TownCenter).map(|e| (e.x, e.y)) else { continue };
            // Nothing grows on the line or right beside it.
            let line: Vec<_> = Self::line(&Ring { corners: self.corners(home, FORT), ..Ring::default() }).collect();
            for &(x, y) in &line { for (a, b) in (-1..=1).flat_map(|b| (-1..=1).map(move |a| (x + a, y + b))) {
                let t = self.map.idx(a, b);
                if self.map.res[t] != R_NONE { self.map.clear_res(t); self.map.forest[t] = false }
            } }
            let ring = self.ring_at(p, home, FORT);
            if !ring.begun() { continue }
            for &(dir, x, y) in &ring.gates { self.add_gate(p, Kind::Gate, dir, x, y, true); }
            for (x, y) in line { if self.map.occ[self.map.idx(x, y)] == 0 { self.add_building(p, Kind::Wall, x, y, true); } }
            if let Some(ai) = &mut self.players[p as usize].ai { ai.ring = ring }
        }
        self.vis = fog;
    }

    /// Marks out the line before the first farm can lie across it.
    pub(crate) fn mark_ring(&self, ring: &mut Ring, home: (i32, i32)) {
        if ring.keep.is_empty() { ring.corners = self.corners(home, REACH[0]); self.keep_clear(ring) }
    }

    fn line(ring: &Ring) -> impl Iterator<Item = (i32, i32)> + '_ {
        (0..ring.corners.len()).flat_map(|i| wall_tiles(ring.corners[i], ring.corners[(i + 1) % ring.corners.len()]))
    }

    fn keep_clear(&self, ring: &mut Ring) {
        let lanes = ring.gates.iter().flat_map(|&(dir, x, y)| (-2..=2).flat_map(move |d| gate_tiles(dir, x, y).into_iter().map(move |(x, y)| if dir == 0 { (x, y + d) } else { (x + d, y) })));
        let mut keep: Vec<usize> = Self::line(ring).chain(lanes).filter(|&(x, y)| self.map.inside(x, y)).map(|(x, y)| self.map.idx(x, y)).collect();
        keep.sort_unstable();
        keep.dedup();
        ring.keep = keep;
    }

    /// One step of building or mending the ring.
    pub(crate) fn wall_town(&mut self, p: u8, ring: &mut Ring, home: (i32, i32), men: &[Man]) {
        if !ring.planned { *ring = self.plan_ring(p, home) }
        if ring.gates.is_empty() { return }
        let now = self.tick;
        // One crew at a time, or half the town ends up at the wall.
        let busy = |m: &Man| self.get(m.id).is_some_and(|e| e.queue.iter().chain([&e.order]).any(|o| matches!(o, Order::Build(b) if self.get(*b).is_some_and(|b| b.kind.is_wall() && !b.done))));
        if men.iter().any(busy) { return }
        let walls: Vec<u32> = self.iter().filter(|e| e.owner == p && e.kind.is_wall() && !e.done && ring.sent.iter().find(|s| s.0 == e.id).is_none_or(|s| now > s.2 + s.1 * AGAIN)).map(|e| e.id).collect();
        let open: Vec<usize> = Self::line(ring).map(|(x, y)| self.map.idx(x, y)).filter(|&t| self.map.open(t, STRANGER) && !self.get(self.map.occ[t]).is_some_and(|e| e.kind.is_gate())).collect();
        let mut near: Vec<(i32, u32)> = men.iter().filter(|m| !matches!(m.order, Order::Build(_))).map(|m| (dist(m.x - home.0, m.y - home.1), m.id)).collect();
        near.sort_unstable();
        // Three are enough to raise it without the fields running empty; the last holes, and breaches, close faster.
        let ids: Vec<u32> = near.iter().take(if open.len() + walls.len() > 12 { 3 } else { 5 }).map(|n| n.1).collect();
        if ids.is_empty() { return }
        if !walls.is_empty() {
            for (i, w) in walls.iter().take(20).enumerate() {
                self.run(p, Command::Order { ids: ids.clone(), act: Act::Target(*w), queued: i > 0 });
                match ring.sent.iter_mut().find(|s| s.0 == *w) { Some(s) => *s = (*w, s.1 + 1, now), None => ring.sent.push((*w, 1, now)) }
            }
            return;
        }
        ring.sent.retain(|s| self.get(s.0).is_some_and(|e| !e.done));
        let stone = self.players[p as usize].age >= 2 && self.players[p as usize].res[STONE] > 900;
        for &(dir, x, y) in &ring.gates {
            let kind = if stone { Kind::Gate } else { Kind::PalisadeGate };
            if !self.can_gate(p, kind, dir, x, y) || self.get(self.map.occ[self.map.idx(x, y)]).is_some_and(|e| e.kind.is_gate()) { continue }
            self.run(p, Command::Gate { ids, kind, dir, x, y, queued: false });
            return;
        }
        let kind = if stone { Kind::Wall } else { Kind::Palisade };
        for i in 0..ring.corners.len() {
            let (from, to) = (ring.corners[i], ring.corners[(i + 1) % ring.corners.len()]);
            // A side may rise in stretches: whatever cannot be paid for yet waits for the next pass. Where a stranger cannot
            // pass anyway there is nothing to close, except for the better wall.
            if !wall_tiles(from, to).into_iter().any(|(x, y)| self.can_place(p, kind, x, y)) { continue }
            self.run(p, Command::WallLine { ids, kind, from, to, queued: false });
            return;
        }
        // What is left lies under a farm or something that grazes there, and neither stops anybody.
        for t in open {
            match self.get(self.map.occ[t]).map(|e| (e.id, e.owner, e.kind)) {
                Some((id, q, Kind::Farm)) if q == p => self.run(p, Command::Delete { ids: vec![id] }),
                None if self.map.res[t] == R_GAME && !men.iter().any(|m| matches!(m.order, Order::Gather { r: R_GAME, .. })) => self.run(p, Command::Order { ids, act: Act::Gather(t as u32), queued: false }),
                _ => continue,
            }
            return;
        }
    }

    fn corners(&self, home: (i32, i32), r: i32) -> Vec<(i32, i32)> {
        let n = self.map.n;
        let at = |dx: i32, dy: i32| ((home.0 / FP + dx).clamp(3, n - 4), (home.1 / FP + dy).clamp(3, n - 4));
        let s = r - CUT;
        vec![at(-s, -r), at(s, -r), at(r, -s), at(r, s), at(s, r), at(-s, r), at(-r, s), at(-r, -s)]
    }

    fn plan_ring(&self, p: u8, home: (i32, i32)) -> Ring {
        // The line with the fewest places no wall can ever close, such as a ford.
        let team = self.players[p as usize].team;
        let never = |r: i32| {
            let c = self.corners(home, r);
            let ring = Ring { corners: c, ..Ring::default() };
            let holes: i32 = Self::line(&ring).map(|(x, y)| self.map.idx(x, y)).map(|t| if self.vis[team as usize][t] == 0 || !self.map.open(t, STRANGER) { 0 } else if self.map.terrain[t] >= SHALLOW { 20 } else if self.map.occ[t] != 0 || self.map.res[t] != R_NONE { 2 } else { 0 }).sum();
            holes
        };
        let mut plans: Vec<(i32, usize)> = REACH.iter().enumerate().map(|(i, &r)| (never(r) + i as i32, i)).collect();
        plans.sort_unstable();
        plans.into_iter().map(|(_, i)| self.ring_at(p, home, REACH[i])).find(|r| !r.gates.is_empty()).unwrap_or(Ring { planned: true, ..Ring::default() })
    }

    /// A ring of this size, without gates if it cannot be used.
    fn ring_at(&self, p: u8, home: (i32, i32), r: i32) -> Ring {
        let n = self.map.n;
        let at = |dx: i32, dy: i32| ((home.0 / FP + dx).clamp(3, n - 4), (home.1 / FP + dy).clamp(3, n - 4));
        let s = r - CUT;
        let corners = self.corners(home, r);
        let mut gates = vec![];
        for side in 0..4 {
            let dir = (side % 2) as u8;
            // As near the middle of the side as the ground allows.
            let spot = (0..s * 2 - 6).map(|i| (i + 1) / 2 * if i % 2 == 0 { 1 } else { -1 }).map(|o| match side { 0 => at(o, -r), 1 => at(r, o), 2 => at(o, r), _ => at(-r, o) })
                .find(|&(x, y)| self.can_gate(p, Kind::PalisadeGate, dir, x, y));
            if let Some((x, y)) = spot { gates.push((dir, x, y)) }
        }
        // Never wall ourselves in: with the ring closed there must still be a way to the middle of the map.
        let team = self.players[p as usize].team;
        let mut shut = self.map.clone();
        for i in 0..corners.len() { for (x, y) in wall_tiles(corners[i], corners[(i + 1) % corners.len()]) { let t = shut.idx(x, y); shut.occ[t] = 1; shut.gate[t] = 0 } }
        for &(dir, x, y) in &gates { let v = gate_tiles(dir, x, y); for (x, y) in &v[1..v.len() - 1] { let t = shut.idx(*x, *y); shut.gate[t] = team + 1 } }
        let (from, to) = (self.nearest_open(home.0, home.1, team), self.nearest_open(n * FP / 2, n * FP / 2, team));
        let mut nav = crate::nav::Nav::default();
        let goal = shut.tile_at(to.0, to.1);
        let free = matches!(nav.step(&shut, (goal as u32, false, team), shut.tile_at(from.0, from.1), 0, || vec![goal]), Step::To(_) | Step::Here);
        let mut ring = Ring { gates: if free && gates.len() > 1 { gates } else { vec![] }, corners, planned: true, ..Ring::default() };
        self.keep_clear(&mut ring);
        ring
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn towns_of_the_arena_begin_walled_in_and_can_be_left() {
        for (players, seed) in [(2, 1), (4, 2), (8, 3)] {
            let w = World::new(&Setup { map: crate::MapKind::Arena, size: Default::default(), seed, pop: 200, seats: (0..players).map(|i| Seat { civ: 5, team: i, ai: 3, boost: 0 }).collect() });
            for p in 0..players {
                let home = w.iter().find(|e| e.owner == p && e.kind == Kind::Villager).map(|e| (e.x / FP, e.y / FP)).unwrap();
                assert!(w.iter().filter(|e| e.owner == p && e.kind == Kind::Gate).count() > 1 && w.players[p as usize].ai.as_ref().unwrap().ring.begun());
                // How far one gets without leaving through a gate, and with the owner's leave.
                let far = |dom: u8| {
                    let (mut seen, mut stack) = (vec![false; w.map.occ.len()], vec![home]);
                    while let Some((x, y)) = stack.pop() {
                        if !w.map.inside(x, y) || seen[w.map.idx(x, y)] || !w.map.open(w.map.idx(x, y), dom) { continue }
                        seen[w.map.idx(x, y)] = true;
                        stack.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
                    }
                    seen[w.map.idx(w.nearest_open(w.map.n * FP / 2, w.map.n * FP / 2, dom).0 / FP, w.nearest_open(w.map.n * FP / 2, w.map.n * FP / 2, dom).1 / FP)]
                };
                assert!(!far(STRANGER) && far(p), "{players} players, player {p}");
            }
        }
    }

    #[test]
    fn a_farm_on_the_line_leaves_no_hole_and_a_breach_is_mended() {
        let mut w = World::new(&Setup { map: crate::MapKind::Plains, size: Default::default(), seed: 8, pop: 200, seats: (0..2).map(|i| Seat { civ: 5, team: 0, ai: 3 * (i == 0) as u8, boost: 0 }).collect() });
        w.step(&[]);
        let home = w.iter().find(|e| e.owner == 0 && e.kind == Kind::TownCenter).map(|e| (e.x, e.y)).unwrap();
        w.vis[0].iter_mut().for_each(|v| *v = (*v).max(1));
        for i in 0..30 { w.add_unit(0, Kind::Villager, home.0 + (i % 6 - 3) * FP, home.1 + 4 * FP + i / 6 * FP); }
        (w.players[0].age, w.players[0].res) = (1, [3000, 3000, 500, 200]);
        // A farm across every line there is to choose from.
        let line = w.corners(home, REACH[0]);
        for (a, b) in [(0, 1), (2, 3)] { let (x, y) = ((line[a].0 + line[b].0) / 2, (line[a].1 + line[b].1) / 2); for d in [-4, 0] { let at = if a == 0 { (x + 3, y + d) } else { (x + d, y + 3) }; if w.can_place(0, Kind::Farm, at.0, at.1) { w.add_building(0, Kind::Farm, at.0, at.1, true); } } }
        // Tiles of the wall where a stranger can pass; None before there is one.
        let holes = |w: &World| { let ai = w.players[0].ai.as_ref().unwrap(); ai.ring.begun().then(|| World::line(&ai.ring).filter(|&(x, y)| { let t = w.map.idx(x, y); w.map.open(t, STRANGER) && !w.get(w.map.occ[t]).is_some_and(|e| e.kind.is_gate()) }).count()) };
        let done = |w: &mut World| (0..12000).any(|_| { w.step(&[]); holes(w) == Some(0) && !w.iter().any(|e| e.owner == 0 && e.kind.is_wall() && !e.done) });
        assert!(done(&mut w), "{:?} holes", holes(&w));
        let hit: Vec<u32> = w.iter().filter(|e| e.owner == 0 && e.kind == Kind::Palisade).map(|e| e.id).step_by(9).collect();
        assert!(hit.len() > 4);
        w.step(&[(0, Command::Delete { ids: hit })]);
        assert!(holes(&w).unwrap() > 0);
        assert!(done(&mut w), "{:?} holes", holes(&w));
    }
}
