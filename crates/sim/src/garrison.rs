//! Shelter: who may go inside which building, coming out again, and the town bell.
use crate::{data::*, world::*};
use std::collections::VecDeque;

/// Ticks a unit inside takes to regain one point of health.
const REST: u32 = 24;

/// How many units a building shelters.
pub fn room(b: Kind) -> usize { match b { Kind::TownCenter => 15, Kind::Castle => 20, Kind::Tower => 5, _ => 0 } }
/// Whether a building takes in units of a kind at all: people on foot anywhere, riders only in castles.
pub fn admits(b: Kind, k: Kind) -> bool {
    let c = BASE[k as usize].class;
    room(b) > 0 && c & (class::VILL | class::INF | class::ARCH | class::CAV | class::HOLY) != 0 && c & class::SIEGE == 0 && (c & class::CAV == 0 || b == Kind::Castle)
}

/// What a villager was doing when the bell rang.
#[derive(Clone, Debug)]
pub struct Work { order: Order, queue: VecDeque<Order>, returning: bool, job: Option<Order> }

impl Ent {
    /// Whether `e` could step inside right now.
    pub fn welcomes(&self, e: &Ent) -> bool {
        self.owner == e.owner && self.done && e.captive == 0 && admits(self.kind, e.kind) && self.guests.len() < room(self.kind)
    }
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
    pub(crate) fn rest(&self, e: &mut Ent) { if (self.tick + e.id) % REST == 0 { e.hp = (e.hp + 1).min(self.stat(e).hp) } }

    /// Arrows a building looses at once: archers and villagers inside each add one, up to a limit.
    pub fn volley(&self, b: &Ent) -> i32 {
        let most = match b.kind { Kind::TownCenter => 7, Kind::Castle => 10, Kind::Tower => 4, _ => 0 };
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
                self.iter().filter(|o| o.welcomes(e)).map(|o| (self.gap(e.home.0, e.home.1, o), o.id)).min()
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
        let mut open: Vec<(u32, usize)> = self.iter().filter(|b| b.owner == p && b.done && b.guests.len() < room(b.kind)).map(|b| (b.id, room(b.kind) - b.guests.len())).collect();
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
