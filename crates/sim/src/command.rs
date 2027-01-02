//! Everything a player can ask for, and the checks that make asking safe.
use crate::{data::*, garrison::admits, map::*, units::body, victory::Victory, world::*};
use serde::{Deserialize, Serialize};

/// Stockpile index, FOOD..=STONE.
pub type Res = u8;

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Act {
    /// Go to a point; (fx, fy) is the direction to face in formation, or zero to keep the travel direction.
    Move { x: i32, y: i32, fx: i32, fy: i32, attack: bool, width: i32 },
    /// Do the obvious thing to an entity: attack, build, repair, farm or drop off.
    Target(u32),
    Gather(u32),
    Stop,
    /// How to treat enemies nobody named. Holding ground also stops the unit where it is.
    Stance(Stance),
    /// Melee soldiers take villagers captive instead of killing them.
    Capture(bool),
    /// Go inside one of the player's own buildings, or aboard a ship, which comes to the shore for it.
    Enter(u32),
    /// Go back and forth between here and a point, fighting whatever turns up; `side` shifts the whole beat, for one block of a huge army.
    Patrol { x: i32, y: i32, side: i32 },
    /// The shape a group keeps from now on.
    Form(Shape),
    /// Everybody runs away from the middle of the group, out from under whatever is coming down on it.
    Scatter,
    /// Ships sail to the shore nearest to a point and let everybody off there.
    Unload { x: i32, y: i32 },
    /// Monks take up the relic of this number and bring it to a monastery.
    Relic(u8),
}

/// Strategic guidance for a computer player, issued by the LLM layer. Percent weights; 0 means "decide yourself".
#[derive(Clone, Copy, Default, PartialEq, Debug, Serialize, Deserialize)]
pub struct Directive {
    pub economy: u8,
    pub infantry: u8,
    pub archers: u8,
    pub cavalry: u8,
    pub siege: u8,
    pub navy: u8,
    pub aggression: u8,
    /// Player index to focus on, plus one.
    pub focus: u8,
    /// Invest in towers and stay home longer.
    pub defend: bool,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Command {
    Order { ids: Vec<u32>, act: Act, queued: bool },
    Place { ids: Vec<u32>, kind: Kind, x: i32, y: i32, queued: bool },
    WallLine { ids: Vec<u32>, kind: Kind, from: (i32, i32), to: (i32, i32), queued: bool },
    Train { at: u32, kind: Kind, n: u8 },
    Research { at: u32, tech: u8 },
    DeepMine { at: u32 },
    Cancel { at: u32, slot: u8 },
    Rally { at: u32, x: i32, y: i32 },
    Delete { ids: Vec<u32> },
    AutoReseed(bool),
    Buy(Res),
    Sell(Res),
    Tribute { to: u8, res: Res, amount: u16 },
    /// Ask allies for a resource; computer allies answer.
    Ask(Res),
    Direct { player: u8, plan: Directive },
    Resign,
    /// Gives troops to an ally for good.
    Donate { ids: Vec<u32>, to: u8 },
    /// A gate in a chosen direction; `Place` picks the one that suits the wall already there.
    Gate { ids: Vec<u32>, kind: Kind, dir: u8, x: i32, y: i32, queued: bool },
    /// Keeps gates shut for everyone, or lets them open for friends again.
    Lock { ids: Vec<u32>, on: bool },
    /// Lets one unit out of a building or off a ship by the shore, or everybody if `who` is 0.
    Release { at: u32, who: u32 },
    /// Calls villagers into shelter, or sends them back to work.
    Bell(bool),
}

pub const MAX_IDS: usize = 200;
const MAX_WALL: i32 = 60;

impl World {
    pub(crate) fn run(&mut self, p: u8, cmd: Command) {
        if p as usize >= self.players.len() || !self.players[p as usize].alive || self.over.is_some() { return }
        match cmd {
            Command::Order { ids, act, queued } => self.order(p, &self.mine(p, &ids), act, queued),
            Command::Place { ids, kind, x, y, queued } => {
                let who = self.villagers(p, &ids);
                if !who.is_empty() {
                    if let Some(b) = self.place(p, kind, x, y) { self.send_builders(&who, &[b], queued) }
                }
            }
            Command::WallLine { ids, kind, from, to, queued } => {
                let who = self.villagers(p, &ids);
                if who.is_empty() || !matches!(kind, Kind::Palisade | Kind::Wall) { return }
                let sites: Vec<u32> = wall_tiles(from, to).into_iter().filter_map(|(x, y)| self.place(p, kind, x, y)).collect();
                self.send_builders(&who, &sites, queued);
            }
            Command::Train { at, kind, n } => {
                for _ in 0..n.min(15) {
                    let Some(e) = self.own_building(p, at) else { return };
                    let pl = &self.players[p as usize];
                    if kind.is_building() || !trains(e.kind).contains(&kind) || !self.may_train(p, kind) || self.early(p, kind) || e.prod.len() >= 15 { return }
                    let cost = pl.stats[kind as usize].cost;
                    if !self.pay(p, cost) { return }
                    self.get_mut(at).unwrap().prod.push_back(Item::Unit(kind));
                }
            }
            Command::Research { at, tech } => {
                let Some(e) = self.own_building(p, at) else { return };
                if (tech as usize) < TECHS.len() && TECHS[tech as usize].at == e.kind && e.prod.len() < 15 && self.can_research(p, tech as usize) && self.pay(p, self.players[p as usize].price(tech as usize)) {
                    if self.players[p as usize].price(tech as usize) == [0; 4] { self.players[p as usize].gift = Some(tech) }
                    self.players[p as usize].pending.add(tech as usize);
                    self.get_mut(at).unwrap().prod.push_back(Item::Tech(tech));
                }
            }
            Command::DeepMine { at } => {
                if self.can_deep_mine(p, at) && self.pay(p, DEEP_COST) {
                    self.get_mut(at).unwrap().prod.push_back(Item::DeepMine);
                }
            }
            Command::Cancel { at, slot } => {
                if self.own_building(p, at).is_none() { return }
                let e = self.get_mut(at).unwrap();
                if let Some(item) = e.prod.remove(slot as usize) {
                    if slot == 0 { e.prog = 0 }
                    self.refund(p, item);
                }
            }
            Command::Rally { at, x, y } => {
                let lim = self.map.n * FP - 1;
                if self.own_building(p, at).is_some() {
                    let (x, y) = (x.clamp(0, lim), y.clamp(0, lim));
                    let r = self.map.res[self.map.tile_at(x, y)];
                    let b = self.get_mut(at).unwrap();
                    (b.rally, b.rally_for) = (Some((x, y)), r);
                }
            }
            Command::Delete { ids } => {
                for id in self.mine(p, &ids) {
                    let e = self.get(id).unwrap();
                    if e.kind == Kind::King { continue }
                    // Unfinished work gives back what has not been built yet.
                    if e.kind.is_building() && !e.done {
                        let (left, all) = (e.need - e.work, e.need.max(1));
                        let cost = self.stat(e).cost;
                        for r in 0..4 { self.players[p as usize].res[r] += (cost[r] as i64 * left as i64 / all as i64) as i32 }
                    }
                    self.kill(id, NOBODY);
                }
            }
            Command::AutoReseed(on) => self.players[p as usize].reseed = on,
            Command::Buy(r) => self.buy(p, r as usize),
            Command::Sell(r) => self.sell(p, r as usize),
            Command::Tribute { to, res, amount } => {
                let (to, r, n) = (to as usize, res as usize, amount as i32);
                if to >= self.players.len() || to == p as usize || r > STONE || !self.players[to].alive || self.players[to].team != self.players[p as usize].team { return }
                let n = n.min(self.players[p as usize].res[r]);
                if n > 0 {
                    self.players[p as usize].res[r] -= n;
                    let n = n * (100 - self.players[p as usize].eco.toll) / 100;
                    self.players[to].res[r] += n;
                    self.events.push(Event::Tribute { from: p, to: to as u8, res, amount: n });
                }
            }
            Command::Ask(res) if (res as usize) <= STONE => {
                self.events.push(Event::Ask { from: p, res });
                for q in 0..self.players.len() as u8 {
                    let ally = &self.players[q as usize];
                    if q != p && ally.alive && ally.ai.is_some() && ally.team == self.players[p as usize].team {
                        let spare = (ally.res[res as usize] - 200) / 2;
                        if spare >= 50 { self.run(q, Command::Tribute { to: p, res, amount: spare.min(1000) as u16 }) }
                    }
                }
            }
            Command::Ask(_) => {}
            Command::Direct { player, plan } => {
                if let Some(ai) = self.players.get_mut(player as usize).and_then(|q| q.ai.as_mut()) { ai.plan = plan }
            }
            Command::Resign => self.defeat(p),
            Command::Donate { ids, to } => self.donate(p, &self.mine(p, &ids), to),
            Command::Gate { ids, kind, dir, x, y, queued } => {
                let who = self.villagers(p, &ids);
                if !who.is_empty() {
                    if let Some(b) = self.place_gate(p, kind, dir, x, y) { self.send_builders(&who, &[b], queued) }
                }
            }
            Command::Lock { ids, on } => { let ids = self.mine(p, &ids); self.lock(&ids, on) }
            Command::Release { at, who } => if self.get(at).is_some_and(|e| e.owner == p && !e.kind.is_ship()) { self.release(at, who) } else if self.get(at).is_some_and(|e| e.owner == p) {
                let slot = (at & 0xffff) as usize;
                let mut ship = self.ents[slot].take().unwrap();
                self.disembark(&mut ship, who);
                self.ents[slot] = Some(ship);
            },
            Command::Bell(on) => self.ring(p, on),
        }
    }

    fn mine(&self, p: u8, ids: &[u32]) -> Vec<u32> {
        let mut v: Vec<u32> = ids.iter().copied().take(MAX_IDS).filter(|&id| self.get(id).is_some_and(|e| e.owner == p)).collect();
        v.sort_unstable();
        v.dedup();
        v
    }
    fn villagers(&self, p: u8, ids: &[u32]) -> Vec<u32> {
        self.mine(p, ids).into_iter().filter(|&id| { let e = self.get(id).unwrap(); e.kind == Kind::Villager && e.inside == 0 }).collect()
    }
    fn own_building(&self, p: u8, id: u32) -> Option<&Ent> {
        self.get(id).filter(|e| e.owner == p && e.kind.is_building() && e.done)
    }

    pub fn can_research(&self, p: u8, i: usize) -> bool {
        let (pl, t) = (&self.players[p as usize], &TECHS[i]);
        if pl.done.has(i) || pl.pending.has(i) || !civ_tech(pl.civ, i) { return false }
        if t.req.is_some_and(|r| !pl.done.has(r as usize)) { return false }
        if i < 3 { return pl.age as usize == i && self.age_buildings(p) >= 2 }
        pl.age >= t.age
    }

    /// Progress towards the next age: distinct buildings of the current age, castles counting double.
    pub fn age_buildings(&self, p: u8) -> i32 {
        let age = self.players[p as usize].age;
        ALL[Kind::TownCenter as usize..].iter().map(|&k| {
            let useful = BASE[k as usize].age == age && !matches!(k, Kind::TownCenter | Kind::House | Kind::Farm | Kind::Embassy) && !k.is_wall();
            if useful && self.count(p, k) > 0 { if k == Kind::Castle { 2 } else { 1 } } else { 0 }
        }).sum()
    }

    /// Seams a deep mine at this camp would extend.
    pub fn deep_seams(&self, at: u32) -> Vec<usize> {
        let Some(e) = self.get(at) else { return vec![] };
        let (cx, cy) = (e.x / FP, e.y / FP);
        let mut v = vec![];
        for y in cy - DEEP_REACH..=cy + DEEP_REACH {
            for x in cx - DEEP_REACH..=cx + DEEP_REACH {
                if self.map.inside(x, y) {
                    let t = self.map.idx(x, y);
                    if matches!(self.map.res[t], R_GOLD | R_STONE) && !self.map.deep[t] { v.push(t) }
                }
            }
        }
        v
    }
    pub fn can_deep_mine(&self, p: u8, at: u32) -> bool {
        self.own_building(p, at).is_some_and(|e| e.kind == Kind::MiningCamp && !e.prod.contains(&Item::DeepMine))
            && self.players[p as usize].done.has(DEEP_MINING)
            && !self.deep_seams(at).is_empty()
    }

    pub fn pay(&mut self, p: u8, cost: Cost) -> bool {
        let pl = &mut self.players[p as usize];
        if (0..4).any(|r| pl.res[r] < cost[r]) { return false }
        for r in 0..4 {
            pl.res[r] -= cost[r];
            self.market.used[r] += cost[r];
        }
        true
    }

    pub(crate) fn refund(&mut self, p: u8, item: Item) {
        let cost = match item {
            Item::Unit(k) => self.players[p as usize].stats[k as usize].cost,
            Item::Tech(t) => {
                let pl = &mut self.players[p as usize];
                pl.pending.drop(t as usize);
                if pl.gift == Some(t) { pl.gift = None; [0; 4] } else { pl.full_price(t as usize) }
            }
            Item::DeepMine => DEEP_COST,
        };
        for r in 0..4 { self.players[p as usize].res[r] += cost[r] }
    }

    /// Whether a player has to reach a later age or learn something first for this. Whoever has lost the last town center may found a new one at any time.
    pub fn early(&self, p: u8, k: Kind) -> bool {
        let pl = &self.players[p as usize];
        k == Kind::Wonder && self.rules.victory != Victory::Standard || (pl.stats[k as usize].age > pl.age || key(k).is_some_and(|t| !pl.done.has(t))) && !(k == Kind::TownCenter && self.count(p, k) == 0)
    }

    /// Whether a building fits with its top corner at tile (x, y).
    pub fn can_place(&self, p: u8, kind: Kind, x: i32, y: i32) -> bool {
        if kind.is_gate() { return self.fit_gate(p, kind, x, y).is_some() }
        let pl = &self.players[p as usize];
        let size = BASE[kind as usize].size;
        if !kind.is_building() || self.early(p, kind) || !civ_has(pl.civ, kind) { return false }
        // Before adding the size: an order from the network may hold any number.
        if x.max(y) >= self.map.n { return false }
        if kind == Kind::Embassy && self.host(p, x, y).is_none() { return false }
        // No fort at somebody's door to open fire the moment the truce ends.
        if self.map.inside(x, y) && self.control[self.map.idx(x, y)].checked_sub(1).is_some_and(|o| self.peace(p, o)) { return false }
        // Its people need room like everybody else, under the limit as well.
        if kind == Kind::TradingPost && pl.pop + POST_POP > self.pop_limit { return false }
        let (mut water, mut land) = (0, 0);
        for ty in y..y + size {
            for tx in x..x + size {
                if tx < 1 || ty < 1 || tx > self.map.n - 2 || ty > self.map.n - 2 { return false }
                let t = self.map.idx(tx, ty);
                if self.vis[pl.team as usize][t] == 0 || self.map.occ[t] != 0 { return false }
                // Fish do not stop a dock.
                if self.map.res[t] != R_NONE && !(kind == Kind::Dock && self.map.res[t] == R_FISH) { return false }
                match self.map.terrain[t] { WATER => water += 1, SHALLOW => return false, _ => land += 1 }
            }
        }
        if kind == Kind::Dock { water >= 3 && land >= 2 } else { water == 0 }
    }

    fn place(&mut self, p: u8, kind: Kind, x: i32, y: i32) -> Option<u32> {
        if kind.is_gate() { return self.fit_gate(p, kind, x, y).and_then(|d| self.place_gate(p, kind, d, x, y)) }
        if !self.can_place(p, kind, x, y) || !self.pay(p, self.players[p as usize].stats[kind as usize].cost) { return None }
        let host = if kind == Kind::Embassy { self.host(p, x, y) } else { None };
        let id = self.add_building(p, kind, x, y, false);
        self.get_mut(id).unwrap().host = host.map_or(0, |q| q + 1);
        if kind == Kind::Wonder { let (x, y) = (self.get(id).unwrap().x, self.get(id).unwrap().y); self.events.push(Event::Wonder { owner: p, x, y }) }
        Some(id)
    }

    fn send_builders(&mut self, who: &[u32], sites: &[u32], queued: bool) {
        for (i, &v) in who.iter().enumerate() {
            for j in 0..sites.len() {
                // Split a wall between several builders instead of sending them all to one end.
                let b = sites[(j + i * sites.len() / who.len()) % sites.len()];
                self.give(v, Order::Build(b), queued || j > 0);
            }
        }
    }

    pub(crate) fn give(&mut self, id: u32, o: Order, queued: bool) {
        let Some(e) = self.get_mut(id) else { return };
        if queued && !matches!(e.order, Order::Idle) {
            if e.queue.len() < 64 { e.queue.push_back(o) }
            return;
        }
        if !queued { e.forget() }
        e.start(o);
    }

    fn order(&mut self, p: u8, ids: &[u32], act: Act, queued: bool) {
        let units: Vec<u32> = ids.iter().copied().filter(|&i| { let e = self.get(i).unwrap(); !e.kind.is_building() && !e.carcass() && e.inside == 0 }).collect();
        match act {
            Act::Move { x, y, fx, fy, attack, width } => self.march(&units, x, y, fx, fy, attack, width, queued),
            Act::Stop | Act::Stance(_) => {
                for id in units {
                    let e = self.get_mut(id).unwrap();
                    if let Act::Stance(s) = act { e.stance = s }
                    if matches!(act, Act::Stop | Act::Stance(Stance::Hold)) { e.forget(); e.start(Order::Idle) }
                }
            }
            Act::Enter(b) => {
                let Some(kind) = self.get(b).filter(|e| e.owner == p && e.done).map(|b| b.kind) else { return };
                if kind.is_ship() { return self.embark(&units, b, queued) }
                for id in units {
                    let e = self.get(id).unwrap();
                    // A monk with a relic has no business anywhere but in a monastery.
                    if if self.carries(id) { kind == Kind::Monastery } else { admits(kind, e.kind) && e.captive == 0 } { self.give(id, Order::Enter(b), queued) }
                }
            }
            Act::Unload { x, y } => {
                let lim = self.map.n * FP - 1;
                let mut taken = vec![];
                for id in units {
                    let e = self.get(id).unwrap();
                    if !e.kind.is_ship() || self.room(e) == 0 { continue }
                    let Some((x, y)) = self.berth((e.x, e.y), self.players[p as usize].team, (x.clamp(0, lim), y.clamp(0, lim)), 8, &taken) else { continue };
                    taken.push((x, y));
                    self.give(id, Order::Land { x, y }, queued);
                }
            }
            Act::Patrol { x, y, side } => {
                let Some((ax, ay)) = self.middle(&units) else { return };
                let lim = self.map.n * FP - 1;
                let (x, y) = (x.clamp(0, lim), y.clamp(0, lim));
                let (fx, fy, side) = ((x - ax) as i64, (y - ay) as i64, side.clamp(-lim, lim) as i64);
                let len = dist(x - ax, y - ay).max(1) as i64;
                let (ox, oy) = ((-fy * side / len) as i32, (fx * side / len) as i32);
                let (x, y, ax, ay) = ((x + ox).clamp(0, lim), (y + oy).clamp(0, lim), (ax + ox).clamp(0, lim), (ay + oy).clamp(0, lim));
                self.march(&units, x, y, x - ax, y - ay, true, 0, false);
                self.march(&units, ax, ay, ax - x, ay - y, true, 0, true);
                for id in units { self.get_mut(id).unwrap().patrol = true }
            }
            Act::Form(shape) => {
                for &id in &units { self.get_mut(id).unwrap().shape = shape }
                // A group with nothing to do takes up the new shape where it stands.
                if units.len() > 1 && units.iter().all(|&i| { let e = self.get(i).unwrap(); e.order == Order::Idle && e.target == 0 }) {
                    let ((x, y), f) = (self.middle(&units).unwrap(), self.get(units[0]).unwrap().face);
                    self.march(&units, x, y, f.0, f.1, false, 0, false);
                }
            }
            Act::Scatter => {
                let Some((cx, cy)) = self.middle(&units) else { return };
                let lim = self.map.n * FP - 1;
                for (i, id) in units.into_iter().enumerate() {
                    let e = self.get(id).unwrap();
                    let (dx, dy, d) = (e.x - cx, e.y - cy, dist(e.x - cx, e.y - cy));
                    // Nobody is left standing in the middle.
                    let (dx, dy) = if d > FP / 4 { (dx * 1024 / d, dy * 1024 / d) } else { (cos32(i as i32 * 5 % 32), sin32(i as i32 * 5 % 32)) };
                    let far = FP * 3 / 2 + d / 2;
                    let (x, y) = ((e.x + dx * far / 1024).clamp(0, lim), (e.y + dy * far / 1024).clamp(0, lim));
                    let (x, y) = if self.map.open(self.map.tile_at(x, y), self.dom(e)) { (x, y) } else { self.nearest_open(e.x, e.y, self.dom(e)) };
                    self.give(id, Order::Go { x, y, gx: x, gy: y, face: (0, 0), cap: 0, attack: false }, queued);
                }
            }
            Act::Capture(on) => {
                for id in units { self.get_mut(id).unwrap().capture = on }
            }
            Act::Gather(t) => {
                let t = t as usize;
                if t >= self.map.res.len() || matches!(self.map.res[t], R_NONE | R_ROCK | R_CLIFF) { return }
                let r = self.map.res[t];
                let crew: Vec<u32> = units.into_iter().filter(|&i| self.get(i).unwrap().kind == if r == R_FISH { Kind::FishingShip } else { Kind::Villager }).collect();
                let Some(&first) = crew.first() else { return };
                // Those who work there already give up their places, to be handed out again.
                if !queued { for &id in &crew { self.get_mut(id).unwrap().post = 0 } }
                let mut places = self.places(t, r, 4, self.dom(self.get(first).unwrap()), first, crew.len(), |_, _| true);
                places.resize(crew.len(), (t, 0));
                for (id, (t, post)) in crew.into_iter().zip(places) {
                    self.give(id, Order::Gather { t: t as u32, r }, queued);
                    if !queued { self.get_mut(id).unwrap().post = post }
                }
            }
            Act::Relic(i) => {
                let Some(r) = self.relics.get(i as usize).copied().filter(|r| r.by == 0 && r.seen >> self.players[p as usize].team & 1 == 1) else { return };
                let (monks, escorts): (Vec<u32>, Vec<u32>) = units.into_iter().partition(|&u| self.get(u).unwrap().kind == Kind::Monk);
                for u in monks { self.give(u, Order::Fetch(i), queued) }
                self.march(&escorts, r.x, r.y, 0, 0, false, 0, queued);
            }
            Act::Target(id) => {
                let Some(t) = self.get(id) else { return };
                let (owner, kind, done, tx, ty) = (t.owner, t.kind, t.done, t.x, t.y);
                let (food, dead) = (self.edible(p, t), t.hp <= 0);
                let (hostile, keeps) = (self.hostile(p, owner) && !self.peace(p, owner), self.keeps(p, t));
                let mut escorts = vec![];
                for u in units {
                    let k = self.get(u).unwrap().kind;
                    if food && k == Kind::Villager {
                        self.give(u, Order::Butcher(id), queued);
                    } else if keeps && self.carries(u) {
                        self.give(u, Order::Enter(id), queued);
                    } else if hostile && !dead {
                        if k == Kind::Monk && !self.converts(p, self.get(id).unwrap()) { continue }
                        if self.players[p as usize].stats[k as usize].atk > 0 || k == Kind::Monk || k == Kind::SiegeTower && kind.is_wall() { self.give(u, Order::Attack(id), queued) }
                    } else if owner == p && kind == Kind::SiegeTower && admits(kind, k) && self.get(u).unwrap().captive == 0 {
                        self.give(u, Order::Enter(id), queued);
                    } else if k == Kind::Villager && kind.is_building() {
                        let carrying = self.get(u).unwrap().carry > 0 && takes(kind, stock_of(self.get(u).unwrap().carry_res));
                        if owner == p && done && kind == Kind::Farm { self.give(u, Order::Farm(id), queued) }
                        else if owner == p && done && carrying { self.give(u, Order::DropOff(id), queued) }
                        else { self.give(u, Order::Build(id), queued) }
                    } else if k == Kind::FishingShip && kind == Kind::Dock && owner == p {
                        self.give(u, Order::DropOff(id), queued);
                    } else if let Some(o) = self.trade(self.get(u).unwrap(), id) {
                        self.give(u, o, queued);
                    } else {
                        escorts.push(u);
                    }
                }
                self.march(&escorts, tx, ty, 0, 0, false, 0, queued);
            }
        }
    }

    fn middle(&self, ids: &[u32]) -> Option<(i32, i32)> {
        let n = ids.len() as i64;
        let (x, y) = ids.iter().filter_map(|&i| self.get(i)).fold((0, 0), |a, e| (a.0 + e.x as i64, a.1 + e.y as i64));
        (n > 0).then(|| ((x / n) as i32, (y / n) as i32))
    }

    /// Lays a group out in ranks: melee in front, then ranged, then siege, all facing the same way.
    #[allow(clippy::too_many_arguments)]
    fn march(&mut self, ids: &[u32], x: i32, y: i32, fx: i32, fy: i32, attack: bool, width: i32, queued: bool) {
        let Some((sx, sy)) = self.middle(ids) else { return };
        let lim = self.map.n * FP - 1;
        let (mut x, mut y) = (x.clamp(0, lim), y.clamp(0, lim));
        // Onto a building means before it, on the side we come from. Ships go to the nearest water.
        let dom = self.dom(self.get(ids[0]).unwrap());
        if dom != SHIP_DOM && !self.map.open(self.map.tile_at(x, y), dom) {
            let far = dist(sx - x, sy - y).max(1) as i64;
            let on = |k: i64| (x + ((sx - x) as i64 * k / far) as i32, y + ((sy - y) as i64 * k / far) as i32);
            (x, y) = (1..=16.min(far / (FP as i64 / 2))).map(|k| on(k * FP as i64 / 2)).find(|&(x, y)| self.map.open(self.map.tile_at(x, y), dom)).unwrap_or_else(|| self.nearest_open(x, y, dom));
        }
        let n = ids.len() as i64;
        let set = fx != 0 || fy != 0;
        let (mut fx, mut fy) = if set { (fx.clamp(-1 << 20, 1 << 20), fy.clamp(-1 << 20, 1 << 20)) } else { (x - sx, y - sy) };
        let len = dist(fx, fy).max(1);
        (fx, fy) = (((fx as i64 * 1024) / len as i64) as i32, ((fy as i64 * 1024) / len as i64) as i32);
        if fx == 0 && fy == 0 { fx = 1024 }

        let mut line: Vec<(i32, u32, i32)> = ids.iter().map(|&i| {
            let e = self.get(i).unwrap();
            let s = self.stat(e);
            let rank = if s.class & class::SIEGE != 0 { 2 } else if s.range > 0 { 1 } else { 0 };
            (rank, i, s.speed)
        }).collect();
        line.sort_unstable();
        let cap = if line.len() > 1 { line.iter().map(|l| l.2).min().unwrap() } else { 0 };
        let shape = self.get(ids[0]).unwrap().shape;
        let mut slots = vec![];
        let mut depth = 0;
        for rank in line.chunk_by(|a, b| a.0 == b.0) {
            let room = rank.iter().map(|l| body(self.get(l.1).unwrap().kind)).max().unwrap();
            let gap = if self.get(rank[0].1).unwrap().kind.is_ship() { FP * 2 } else { room * 2 + FP / 8 } * if shape == Shape::Loose { 2 } else { 1 };
            let across = if width > gap { (width / gap + 1).clamp(1, 60) } else if shape == Shape::Box { isqrt(n - 1) + 1 } else { (isqrt(n * 3) + 1).max(1) };
            for row in rank.chunks(across as usize) {
                if !slots.is_empty() { depth += gap }
                for (col, l) in row.iter().enumerate() { slots.push((l.1, (col as i32 * 2 - (row.len() as i32 - 1)) * gap / 2, depth)) }
            }
        }
        for (id, side, row) in slots {
            let back = row - depth / 2;
            let mut px = (x + (-fy * side - fx * back) / 1024).clamp(0, lim);
            let mut py = (y + (fx * side - fy * back) / 1024).clamp(0, lim);
            let dom = self.dom(self.get(id).unwrap());
            if !self.map.open(self.map.tile_at(px, py), dom) { (px, py) = self.nearest_open(x, y, dom) }
            let face = if set { (fx, fy) } else { (0, 0) };
            self.give(id, Order::Go { x: px, y: py, gx: x, gy: y, face, cap, attack }, queued);
        }
    }
}

/// Which stockpile resources a building accepts.
pub fn takes(k: Kind, r: usize) -> bool {
    match k {
        Kind::TownCenter | Kind::Camp => true,
        Kind::Mill | Kind::Dock => r == FOOD,
        Kind::LumberCamp => r == WOOD,
        Kind::MiningCamp => r == GOLD || r == STONE,
        _ => false,
    }
}

/// A gap-free line of tiles: no diagonal steps for enemies to slip through.
pub fn wall_tiles(a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)> {
    let (mut x, mut y) = a;
    let mut v = vec![a];
    let (dx, dy) = ((b.0 as i64 - a.0 as i64).abs(), (b.1 as i64 - a.1 as i64).abs());
    let (mut ix, mut iy) = (0i64, 0i64);
    while (ix < dx || iy < dy) && (v.len() as i32) < MAX_WALL {
        if (1 + 2 * ix) * dy < (1 + 2 * iy) * dx { x += (b.0 - a.0).signum(); ix += 1 } else { y += (b.1 - a.1).signum(); iy += 1 }
        v.push((x, y));
    }
    v
}
