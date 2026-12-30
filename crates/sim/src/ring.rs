//! The computer player's town wall: a ring with cut corners and a gate in every side, laid gates first so that no
//! building takes their place.
use crate::{ai::*, command::*, data::*, gate::*, nav::Step, world::*};

/// Tiles from the town centre to each side, and how much of every corner is cut off.
const REACH: i32 = 15;
const CUT: i32 = 6;

/// Gates still to be found or raised, as direction and tile, and the corners of the ring.
#[derive(Default)]
pub struct Ring {
    gates: Vec<(u8, i32, i32)>,
    corners: Vec<(i32, i32)>,
    planned: bool,
    /// Unfinished pieces, once for every time builders were sent; a piece deep in a wood can never be reached.
    sent: Vec<u32>,
}

impl World {
    /// One step of building or mending the ring.
    pub(crate) fn wall_town(&mut self, p: u8, ring: &mut Ring, home: (i32, i32), men: &[Man]) {
        if !ring.planned { *ring = self.plan_ring(p, home) }
        if ring.gates.is_empty() { return }
        let walls: Vec<u32> = self.iter().filter(|e| e.owner == p && e.kind.is_wall() && !e.done && ring.sent.iter().filter(|s| **s == e.id).count() < 3).map(|e| e.id).collect();
        let mut near: Vec<(i32, u32)> = men.iter().filter(|m| !matches!(m.order, Order::Build(_))).map(|m| (dist(m.x - home.0, m.y - home.1), m.id)).collect();
        near.sort_unstable();
        let ids: Vec<u32> = near.iter().take(4).map(|n| n.1).collect();
        if ids.is_empty() { return }
        if !walls.is_empty() {
            let busy = |m: &Man| self.get(m.id).is_some_and(|e| e.queue.iter().chain([&e.order]).any(|o| matches!(o, Order::Build(b) if walls.contains(b))));
            if men.iter().any(busy) { return }
            for (i, w) in walls.iter().take(20).enumerate() { self.run(p, Command::Order { ids: ids.clone(), act: Act::Target(*w), queued: i > 0 }) }
            ring.sent.extend(walls.iter().take(20));
            return;
        }
        let stone = self.players[p as usize].age >= 2 && self.players[p as usize].res[STONE] > 900;
        for &(dir, x, y) in &ring.gates {
            let kind = if stone { Kind::Gate } else { Kind::PalisadeGate };
            if !self.can_gate(p, kind, dir, x, y) || self.get(self.map.occ[self.map.idx(x, y)]).is_some_and(|e| e.kind.is_gate()) { continue }
            self.run(p, Command::Gate { ids, kind, dir, x, y, queued: false });
            return;
        }
        for i in 0..ring.corners.len() {
            let (from, to) = (ring.corners[i], ring.corners[(i + 1) % ring.corners.len()]);
            let kind = if stone { Kind::Wall } else { Kind::Palisade };
            let gaps = wall_tiles(from, to).into_iter().filter(|&(x, y)| self.can_place(p, kind, x, y)).count() as i32;
            // A side may rise in stretches: whatever cannot be paid for yet waits for the next pass.
            if gaps == 0 { continue }
            self.run(p, Command::WallLine { ids, kind, from, to, queued: false });
            return;
        }
    }

    fn plan_ring(&self, p: u8, home: (i32, i32)) -> Ring {
        let n = self.map.n;
        let at = |dx: i32, dy: i32| ((home.0 / FP + dx).clamp(3, n - 4), (home.1 / FP + dy).clamp(3, n - 4));
        let (r, s) = (REACH, REACH - CUT);
        let corners = vec![at(-s, -r), at(s, -r), at(r, -s), at(r, s), at(s, r), at(-s, r), at(-r, s), at(-r, -s)];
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
        Ring { gates: if free && gates.len() > 1 { gates } else { vec![] }, corners, planned: true, sent: vec![] }
    }
}
