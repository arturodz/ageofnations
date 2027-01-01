//! What allies do together: trade routes, joint sieges, gifts of troops, embassies, and shelter for whoever has lost his town.
use crate::{data::*, map::*, units::*, world::*};

/// Markets closer than this many tiles have nothing to offer each other; beyond it ten tiles are worth 7 gold, slowed as much as mining was.
pub const NEAR: i32 = 12;
/// Ticks a blow against a building counts towards a joint siege: longer than an engine takes to reload.
const TOGETHER: u32 = 12 * GSEC as u32;
/// People who make it out of a lost town.
const SURVIVORS: i32 = 4;

impl World {
    fn others(&self, p: u8) -> impl Iterator<Item = u8> + '_ { (0..self.players.len() as u8).filter(move |&q| q != p && self.players[q as usize].alive && !self.hostile(p, q)) }

    // --- Trade ---

    /// Gold one trip between two markets earns `p`.
    pub fn worth(&self, p: u8, a: &Ent, b: &Ent) -> i32 { (dist(a.x - b.x, a.y - b.y) / FP - NEAR).max(0) * 7 * self.players[p as usize].eco.trade / 1000 }

    /// The route a cart takes through market `at`, or the best one there is if `at` is 0.
    pub fn trade(&self, e: &Ent, at: u32) -> Option<Order> {
        if e.kind != Kind::TradeCart { return None }
        let markets = || self.iter().filter(|m| m.kind == Kind::Market && m.done && !self.hostile(e.owner, m.owner));
        if at != 0 && !markets().any(|m| m.id == at) { return None }
        let home = markets().filter(|m| m.owner == e.owner).min_by_key(|m| (m.id != at, dist(m.x - e.x, m.y - e.y), m.id))?;
        let far = markets().filter(|m| m.owner != e.owner).max_by_key(|m| (m.id == at, self.worth(e.owner, home, m), m.id))?;
        (self.worth(e.owner, home, far) > 0).then_some(Order::Trade { home: home.id, far: far.id, back: false })
    }

    /// Whether carts from this market would have anywhere to go.
    pub fn pays(&self, p: u8, home: u32) -> bool {
        self.get(home).is_some_and(|h| self.iter().any(|m| m.kind == Kind::Market && m.done && m.owner != p && !self.hostile(p, m.owner) && self.worth(p, h, m) > 0))
    }

    pub(crate) fn carry_on(&mut self, e: &mut Ent, home: u32, far: u32, back: bool) {
        if self.get(home).is_none() || !back && self.get(far).is_none() {
            // A market is gone: another will do, and goods already on board are still worth bringing in.
            match self.trade(e, if self.get(far).is_some() { far } else { 0 }) { Some(Order::Trade { home, far, .. }) => e.start(Order::Trade { home, far, back: e.carry > 0 }), _ => e.next() }
            return;
        }
        match self.travel(e, Goal::Ent(if back { home } else { far }), TOUCH, 0) {
            Trip::There if back => {
                let (gold, host) = (e.carry / SC, self.get(far).map(|m| (m.owner, m.x, m.y)));
                e.carry = 0;
                self.earn(e.owner, gold, (e.x, e.y));
                if let Some((q, x, y)) = host { self.earn(q, gold * self.players[q as usize].eco.partner / 100, (x, y)) }
                if e.queue.is_empty() { e.start(Order::Trade { home, far, back: false }) } else { e.next() }
            }
            Trip::There => {
                e.carry = self.worth(e.owner, self.get(home).unwrap(), self.get(far).unwrap()) * SC;
                e.carry_res = R_GOLD;
                e.start(Order::Trade { home, far, back: true });
            }
            // Held up by a crowd or a wall: a trader does not give up.
            Trip::Lost => { e.stuck = 0; e.wp_until = 0 }
            Trip::Going => {}
        }
    }
    pub(crate) fn earn(&mut self, p: u8, gold: i32, (x, y): (i32, i32)) {
        if gold == 0 { return }
        let pl = &mut self.players[p as usize];
        pl.res[GOLD] += gold;
        pl.gathered[GOLD] += gold;
        self.events.push(Event::Trade { owner: p, gold, x, y });
    }

    // --- Joint sieges ---

    /// Who on `by`'s side has struck this building within the last moments.
    pub(crate) fn besiegers<'a>(&'a self, t: &'a Ent, by: u8) -> impl Iterator<Item = u8> + 'a {
        t.raid.iter().filter(move |r| r.1 + TOGETHER > self.tick && !self.hostile(r.0, by)).map(|r| r.0)
    }
    /// Percentage `by`'s side adds to its damage to this building while at least two of them attack it: whoever is best at it leads.
    pub fn joint(&self, t: &Ent, by: u8) -> i32 {
        if self.besiegers(t, by).count() < 2 { return 0 }
        self.besiegers(t, by).map(|q| self.players[q as usize].eco.joint).max().unwrap_or(0)
    }
    /// Notes who strikes a building. Returns what `joint` then adds.
    pub(crate) fn join(&mut self, id: u32, by: u8) -> i32 {
        let now = self.tick;
        let t = self.get(id).unwrap();
        let (owner, x, y, before) = (t.owner, t.x, t.y, self.besiegers(t, by).count());
        let t = self.get_mut(id).unwrap();
        match t.raid.iter_mut().find(|r| r.0 == by) { Some(r) => r.1 = now, None => t.raid.push((by, now)) }
        let bonus = self.joint(self.get(id).unwrap(), by);
        if bonus > 0 && before < 2 && self.get(id).unwrap().kind.is_building() { self.events.push(Event::Joint { by, owner, x, y }) }
        bonus
    }

    // --- Embassies ---

    /// The ally whose ground this is, if `p` may send an embassy there: one each, and only to people with something to teach.
    pub fn host(&self, p: u8, x: i32, y: i32) -> Option<u8> {
        if !self.map.inside(x + 1, y + 1) { return None }
        let q = self.control[self.map.idx(x + 1, y + 1)].checked_sub(1)?;
        let unique = |q: u8| CIVS[self.players[q as usize].civ].unique;
        (self.others(p).any(|o| o == q) && unique(q) != unique(p) && !self.iter().any(|e| e.kind == Kind::Embassy && e.owner == p && e.host == q + 1)).then_some(q)
    }
    /// Embassies of `p` with peoples who have this special unit.
    pub fn embassies(&self, p: u8, k: Kind) -> i32 {
        self.iter().filter(|e| e.kind == Kind::Embassy && e.owner == p && e.done && e.host > 0 && CIVS[self.players[e.host as usize - 1].civ].unique == k).count() as i32
    }
    /// How many more of another people's special unit `p` may have, with this many embassies.
    pub fn legion(&self, p: u8, k: Kind, embassies: i32) -> i32 {
        let have = self.iter().filter(|e| e.owner == p).map(|e| if e.kind == k { 1 } else { e.prod.iter().filter(|i| **i == Item::Unit(k)).count() }).sum::<usize>();
        embassies * self.players[p as usize].eco.legion - have as i32
    }
    /// Whether a player's own people, or an embassy, let it train this unit, and the animal is at home here.
    pub fn may_train(&self, p: u8, k: Kind) -> bool { (!k.is_livestock() || self.fauna.herd.contains(&k)) && (civ_has(self.players[p as usize].civ, k) || self.legion(p, k, self.embassies(p, k)) > 0) }

    // --- Gifts ---

    /// Whether `p` could give this unit to `to`, who needs housing for it.
    pub fn may_donate(&self, p: u8, e: &Ent, to: u8) -> bool {
        let q = &self.players[to as usize];
        self.others(p).any(|o| o == to) && e.owner == p && e.kind != Kind::King && !e.kind.is_building() && !e.kind.is_livestock() && e.captive == 0 && e.inside == 0 && e.guests.is_empty()
            && (q.pop < q.cap || self.lodging(p, e) > 0 && (self.iter().filter(|u| u.owner == to && !u.kind.is_building() && !u.kind.is_livestock()).count() as i32) < self.pop_limit)
            // Nobody gathers more of another people's special unit this way than embassies would allow.
            && (civ_has(q.civ, e.kind) || BASE[e.kind as usize].class & class::UNIQ == 0 || self.legion(to, e.kind, self.embassies(to, e.kind).max(1)) > 0)
    }
    /// Ticks this unit would need no housing if `p` gave it away: once only, or it could be passed to and fro for ever.
    fn lodging(&self, p: u8, e: &Ent) -> u32 { if e.lodged > 0 { 0 } else { (self.players[p as usize].eco.lodging * GSEC) as u32 } }
    pub(crate) fn donate(&mut self, p: u8, ids: &[u32], to: u8) {
        if to as usize >= self.players.len() { return }
        let (mut n, mut at) = (0, (0, 0));
        for &id in ids {
            let e = self.get(id).unwrap();
            if !self.may_donate(p, e, to) { continue }
            let (k, x, y, reload, housed) = (e.kind, e.x, e.y, e.cooldown, e.lodged <= self.tick);
            let full = |q: u8| self.players[q as usize].stats[k as usize].hp as i64;
            let hp = (e.hp as i64 * full(to) / full(p)).max(1) as i32;
            let (gift, free) = (self.players[p as usize].eco.gift, self.lodging(p, e));
            let until = if free > 0 { self.tick + free } else { e.lodged };
            self.transfer(id, to);
            let e = self.get_mut(id).unwrap();
            // Changing hands must not load an engine or restore a monk's faith.
            (e.hp, e.cooldown, e.gift, e.lodged) = (hp, reload, e.gift.max(gift), until);
            if housed { self.players[p as usize].pop -= 1 }
            if until <= self.tick { self.players[to as usize].pop += 1 }
            n += 1;
            at = (x, y);
        }
        if n > 0 { self.events.push(Event::Donate { from: p, to, n, x: at.0, y: at.1 }) }
    }

    // --- Last stand ---

    fn centre(&self, p: u8) -> Option<&Ent> { self.iter().find(|e| e.owner == p && e.kind == Kind::TownCenter && e.done) }
    /// Whether a player lives in an ally's town at the moment.
    pub fn exile(&self, p: u8) -> bool { let pl = &self.players[p as usize]; pl.alive && pl.fled && self.centre(p).is_none() }

    /// A player without a town moves in with an ally, once a match. Returns false if that is not possible.
    pub(crate) fn flee(&mut self, p: u8) -> bool {
        if self.players[p as usize].fled { return false }
        let Some((_, host, cx, cy)) = self.others(p).filter_map(|q| self.centre(q).map(|t| (self.score(q), q, t.x / FP, t.y / FP))).max() else { return false };
        let free = |x: i32, y: i32| self.can_place(p, Kind::House, x, y) && (y - 1..y + 3).all(|b| (x - 1..x + 3).all(|a| self.map.occ[self.map.idx(a, b)] == 0));
        let Some((_, x, y)) = (cy - 20..cy + 20).flat_map(|y| (cx - 20..cx + 20).map(move |x| ((x - cx).pow(2) + (y - cy).pow(2), x, y))).filter(|s| free(s.1, s.2)).min() else { return false };
        self.players[p as usize].fled = true;
        self.add_building(p, Kind::Camp, x, y, true);
        let left = self.iter().filter(|e| e.owner == p && e.kind == Kind::Villager).count() as i32;
        for i in left..SURVIVORS { self.add_unit(p, Kind::Villager, (x + i % 2) * FP, (y + 2) * FP); }
        self.events.push(Event::Refuge { player: p, host, x: x * FP, y: y * FP });
        true
    }
    /// For whoever sees no way to go on: shelter with an ally if there is one, or the end.
    pub(crate) fn fall(&mut self, p: u8) { if !self.flee(p) { self.defeat(p) } }
}
