//! Shelter: who may go inside which building or siege tower or aboard which ship, coming out again, and the town bell.
use crate::{data::*, map::*, units::{Goal, Trip}, world::*};
use std::collections::VecDeque;

/// Ticks a unit inside takes to regain one point of health.
const REST: u32 = 24;

/// How far people jump between a ship and the shore.
const GANGWAY: i32 = FP * 7 / 2;

/// How many units a building shelters, or a ship carries before its upgrades: see `World::room`.
pub fn room(b: Kind) -> usize { match b { Kind::TownCenter => 15, Kind::Castle => 20, Kind::Stronghold | Kind::SiegeTower => 10, Kind::Tower | Kind::BombardTower => 5, Kind::Transport => 10, _ => 0 } }
/// Whether a building takes in units of a kind at all: people on foot anywhere, riders only in castles. The same for a siege tower.
/// A ship carries everybody but animals.
pub fn admits(b: Kind, k: Kind) -> bool {
    if b.is_ship() { return room(b) > 0 && !k.is_building() && !k.is_ship() && k.beast().is_none() }
    let c = BASE[k as usize].class;
    room(b) > 0 && c & (class::VILL | class::INF | class::ARCH | class::CAV | class::HOLY) != 0 && c & class::SIEGE == 0 && (c & class::CAV == 0 || matches!(b, Kind::Castle | Kind::Stronghold))
}

/// What a villager was doing when the bell rang.
#[derive(Clone, Debug)]
pub struct Work { order: Order, queue: VecDeque<Order>, returning: bool, job: Option<Order> }

impl Ent {
    /// Steps into a building, remembering in `home` which side of the wall it came from.
    pub(crate) fn shelter(&mut self, b: &mut Ent) {
        self.queue.clear();
        self.patrol = false;
        self.start(Order::Idle);
        self.inside = b.id;
        (self.x, self.y) = (b.x, b.y);
        self.anim = Anim::Idle;
        self.run = 0;
        b.guests.push(self.id);
    }
    /// Takes up the work the bell interrupted, or whatever was queued.
    pub(crate) fn resume(&mut self) {
        let Some(w) = self.left.take() else { return self.next() };
        self.start(w.order);
        (self.queue, self.returning, self.job) = (w.queue, w.returning, w.job);
    }
}

impl World {
    /// How many units this building or ship takes in.
    pub fn room(&self, b: &Ent) -> usize { room(b.kind) + self.stat(b).hold as usize }
    /// Whether `e` could step into `b` right now.
    pub fn welcomes(&self, b: &Ent, e: &Ent) -> bool {
        b.owner == e.owner && b.done && e.captive == 0 && e.guests.is_empty() && admits(b.kind, e.kind) && b.guests.len() < self.room(b)
    }

    // --- Ships ---

    /// Where a ship can lie beside the land around `at`: as near to that point as possible, and to the ship, the land counting `weight` times.
    pub(crate) fn berth(&mut self, ship: (i32, i32), team: u8, at: (i32, i32), weight: i32, taken: &[(i32, i32)]) -> Option<(i32, i32)> {
        let tile = |w: &World, p: (i32, i32), dom: u8| { let (x, y) = w.nearest_open(p.0, p.1, dom); w.map.tile_at(x, y) };
        let (from, ground) = (tile(self, ship, SHIP_DOM), tile(self, at, team));
        let land = self.nav.known(&self.map, ground, team).clone();
        let m = &self.map;
        let sea = self.nav.known(m, from, SHIP_DOM);
        let mid = |t: usize| { let (x, y) = m.xy(t); (x * FP + FP / 2, y * FP + FP / 2) };
        let far = |t: usize, p: (i32, i32)| { let (x, y) = mid(t); dist(x - p.0, y - p.1) };
        (0..sea.len()).filter(|&t| sea[t] && taken.iter().all(|&p| far(t, p) >= 2 * FP)).filter_map(|t| {
            let (x, y) = m.xy(t);
            let near = (-1..=1).flat_map(|b| (-1..=1).map(move |a| (x + a, y + b))).filter(|&(a, b)| m.inside(a, b) && land[m.idx(a, b)]).map(|(a, b)| far(m.idx(a, b), at)).min()?;
            Some((near * weight + far(t, ship), t))
        }).min().map(|(_, t)| mid(t))
    }

    /// The open ground beside a ship where people can get off, nearest first and all of one piece.
    pub fn shore(&self, ship: &Ent) -> Vec<(i32, i32)> {
        let (cx, cy) = (ship.x / FP, ship.y / FP);
        let mut near: Vec<(i32, i32, i32)> = (-3..=3).flat_map(|b| (-3..=3).map(move |a| (cx + a, cy + b)))
            .filter(|&(x, y)| self.map.inside(x, y) && self.map.open(self.map.idx(x, y), self.players[ship.owner as usize].team))
            .map(|(x, y)| (x * FP + FP / 2, y * FP + FP / 2)).map(|(x, y)| (dist(x - ship.x, y - ship.y), x, y)).filter(|s| s.0 <= 3 * FP).collect();
        near.sort_unstable();
        let mut land = vec![];
        if !near.is_empty() { let s = near.remove(0); land.push((s.1, s.2)) }
        let mut i = 0;
        while i < land.len() {
            let (x, y) = land[i];
            near.retain(|s| { let beside = (s.1 - x).abs() + (s.2 - y).abs() == FP; if beside { land.push((s.1, s.2)) } !beside });
            i += 1;
        }
        land
    }

    /// Sends people aboard, and the ship to the shore where they meet soonest. Nothing happens if there is no such place.
    pub(crate) fn embark(&mut self, ids: &[u32], ship: u32, queued: bool) {
        let s = self.get(ship).unwrap();
        let at = (s.x, s.y);
        let crew: Vec<u32> = ids.iter().copied().filter(|&i| self.get(i).is_some_and(|e| admits(s.kind, e.kind) && e.captive == 0)).collect();
        // Whoever is nearest speaks for all of them: the middle of a group may lie in the water.
        let Some(first) = crew.iter().map(|&i| self.get(i).unwrap()).min_by_key(|e| (dist(e.x - at.0, e.y - at.1), e.id)) else { return };
        let (team, from) = (self.players[first.owner as usize].team, (first.x, first.y));
        let Some((x, y)) = self.berth(at, team, from, 1, &[]) else { return };
        if dist(x - at.0, y - at.1) > FP { self.give(ship, Order::go(x, y, false), queued) }
        for id in crew { self.give(id, Order::Enter(ship), queued) }
    }

    /// Walks to the shore where the ship is or is bound for, and aboard once it is there.
    pub(crate) fn board(&mut self, e: &mut Ent, ship: u32) -> Trip {
        let s = self.get(ship).unwrap();
        if dist(s.x - e.x, s.y - e.y) <= GANGWAY { return Trip::There }
        if !e.posted || (self.tick + e.id) % 16 == 0 {
            let (x, y) = if let Order::Go { x, y, .. } | Order::Land { x, y } = s.order { (x, y) } else { (s.x, s.y) };
            e.post = self.nav.closest(&self.map, self.map.tile_at(e.x, e.y), self.dom(e), x / FP, y / FP) as u32;
            // Room has been made by those who went first.
            (e.posted, e.stuck) = (true, 0);
        }
        let (x, y) = self.map.xy(e.post as usize);
        let (x, y) = (x * FP + FP / 2, y * FP + FP / 2);
        // There only the ship is still missing.
        match self.travel(e, Goal::Pt { x, y, gx: x, gy: y }, FP / 2, 0) { Trip::There => Trip::Going, t => t }
    }

    /// Lets one unit or, if `who` is 0, everybody off onto the shore beside the ship, if there is any.
    pub(crate) fn disembark(&mut self, ship: &mut Ent, who: u32) {
        let land = self.shore(ship);
        if land.is_empty() { return }
        let (out, stay): (Vec<u32>, Vec<u32>) = std::mem::take(&mut ship.guests).into_iter().partition(|&g| who == 0 || g == who);
        ship.guests = stay;
        for (i, id) in out.into_iter().enumerate() {
            let Some(e) = self.get_mut(id) else { continue };
            e.inside = 0;
            (e.x, e.y) = land[i % land.len()];
            e.start(Order::Idle);
        }
    }

    // --- Buildings ---

    pub(crate) fn rest(&self, e: &mut Ent) { if (self.tick + e.id) % (REST / (1 + self.players[e.owner as usize].eco.mend as u32)).max(1) == 0 { e.hp = (e.hp + 1).min(self.stat(e).hp) } }

    /// Arrows a building looses at once: archers and villagers inside each add one, up to a limit.
    pub fn volley(&self, b: &Ent) -> i32 {
        let most = match b.kind { Kind::TownCenter => 7, Kind::Castle => 10, Kind::Stronghold => 5, Kind::Tower => 4, _ => 0 };
        let shooters = b.guests.iter().filter_map(|&g| self.get(g)).filter(|g| BASE[g.kind as usize].class & (class::VILL | class::ARCH) != 0).count();
        self.stat(b).arrows + (shooters as i32).min(most)
    }

    /// Puts someone already struck off the guest list back outside, where they went in.
    pub(crate) fn emerge(&mut self, id: u32, from: u32, rally: Option<(i32, i32)>) {
        let Some(e) = self.get(id) else { return };
        let at = self.nearest_open(e.home.0, e.home.1, self.dom(e));
        let e = self.get_mut(id).unwrap();
        e.inside = 0;
        (e.x, e.y) = at;
        if e.left.is_some() { return e.resume() }
        e.start(Order::Idle);
        // A flag planted on the building itself means "gather inside", not "come straight back".
        if let Some(r) = rally.filter(|r| self.map.occ[self.map.tile_at(r.0, r.1)] != from) {
            let there = self.get(from).map_or(self.map.res[self.map.tile_at(r.0, r.1)], |b| b.rally_for);
            self.follow(id, r, there)
        }
    }

    /// Lets one unit out of a building, or everybody if `who` is 0.
    pub(crate) fn release(&mut self, at: u32, who: u32) {
        let Some(b) = self.get_mut(at) else { return };
        let rally = b.rally;
        let (out, stay) = std::mem::take(&mut b.guests).into_iter().partition(|&g| who == 0 || g == who);
        b.guests = stay;
        let out: Vec<u32> = out;
        for id in out { self.emerge(id, at, rally) }
    }

    /// The building is gone: everyone comes out, and while the bell rings villagers look for the next shelter.
    pub(crate) fn turn_out(&mut self, b: &Ent) {
        for &id in &b.guests {
            let Some(e) = self.get(id) else { continue };
            let next = if e.left.is_some() && self.players[b.owner as usize].bell {
                self.iter().filter(|o| o.kind.is_building() && self.welcomes(o, e)).map(|o| (self.gap(e.home.0, e.home.1, o), o.id)).min()
            } else { None };
            let work = next.and_then(|_| self.get_mut(id).unwrap().left.take());
            self.emerge(id, b.id, None);
            if let Some((_, o)) = next { let e = self.get_mut(id).unwrap(); e.left = work; e.start(Order::Enter(o)) }
        }
    }

    /// Rings the town bell, or sounds the all-clear.
    pub(crate) fn ring(&mut self, p: u8, on: bool) {
        self.players[p as usize].bell = on;
        if !on {
            let away: Vec<(u32, u32)> = self.iter().filter(|e| e.owner == p && e.left.is_some()).map(|e| (e.id, e.inside)).collect();
            for (id, b) in away { if b != 0 { self.release(b, id) } else { self.get_mut(id).unwrap().resume() } }
            return;
        }
        let mut open: Vec<(u32, usize)> = self.iter().filter(|b| b.owner == p && b.kind.is_building() && b.done && b.guests.len() < room(b.kind)).map(|b| (b.id, room(b.kind) - b.guests.len())).collect();
        for e in self.iter().filter(|e| e.owner == p) {
            if let Order::Enter(id) = e.order { if let Some(b) = open.iter_mut().find(|b| b.0 == id) { b.1 = b.1.saturating_sub(1) } }
        }
        open.retain(|b| b.1 > 0);
        // Whoever stands closest to a door goes first; those left without a place work on.
        let mut ways = vec![];
        for v in self.iter().filter(|e| e.owner == p && e.kind == Kind::Villager && e.captive == 0 && e.inside == 0 && e.left.is_none() && !matches!(e.order, Order::Enter(_))) {
            for (i, b) in open.iter().enumerate() { ways.push((self.gap(v.x, v.y, self.get(b.0).unwrap()), v.id, i)) }
        }
        ways.sort_unstable();
        for (_, id, i) in ways {
            if open[i].1 == 0 { continue }
            let e = self.get_mut(id).unwrap();
            if e.left.is_some() { continue }
            open[i].1 -= 1;
            // Nothing to do is also something to go back to: the same spot.
            let order = if e.order == Order::Idle { Order::go(e.x, e.y, false) } else { e.order };
            e.left = Some(Box::new(Work { order, queue: std::mem::take(&mut e.queue), returning: e.returning, job: e.job }));
            e.start(Order::Enter(open[i].0));
        }
    }
}
