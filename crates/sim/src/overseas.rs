//! The computer player across the water: villagers shipped to where more waits for them than at home, monks to relics, and both back again.
//! Whoever is ashore works by himself (`work_abroad`); a `Trip` is one ship, whom it carries and where to.
use crate::{ai::*, command::*, data::*, forecast::value, host::*, map::*, ring::Ring, world::*};
use std::collections::BTreeMap;
use Kind::*;

struct Trip { ship: u32, crew: Vec<u32>, to: (i32, i32), since: u32, off: bool }

#[derive(Default)]
pub(crate) struct Overseas {
    trips: Vec<Trip>,
    /// Lands people were lost on or driven from, and when.
    lost: Vec<(i16, u32)>,
    /// Villagers abroad for whom nothing is left to do where they are.
    spare: Vec<u32>,
    /// A trip would pay for a ship of its own.
    pub wants: bool,
}
impl Overseas {
    pub fn sails(&self, ship: u32) -> bool { self.trips.iter().any(|t| t.ship == ship) }
    pub fn takes(&self, who: u32) -> bool { self.trips.iter().any(|t| t.crew.contains(&who)) }
}

/// What a villager can go abroad for, and the building that takes it in.
const GOODS: [(usize, u8, Kind); 3] = [(WOOD, R_TREE, LumberCamp), (GOLD, R_GOLD, MiningCamp), (STONE, R_STONE, MiningCamp)];
/// Minutes of work a move is weighed by, and those boarding and landing take.
const STAY: i32 = 8;
const FUSS: i32 = 1;
/// Longest wait for the last ones to come aboard, and longest crossing, in ticks.
const BOARDING: u32 = 60 * TICKS_PER_SEC;
const CROSSING: u32 = 150 * TICKS_PER_SEC;
/// How long a land where people were lost is left alone.
const FEAR: u32 = 360 * TICKS_PER_SEC;
/// A camp serves what lies this near.
const NEAR: i32 = 6 * FP;
/// Hands that work side by side.
const GANG: usize = 6;

/// What lies together on a land, as far as we have seen.
struct Heap { land: i16, r: usize, amount: i32, at: (i32, i32) }

impl World {
    /// Everything on any land, by squares of ten tiles.
    fn heaps(&self, p: u8) -> Vec<Heap> {
        let vis = &self.vis[self.players[p as usize].team as usize];
        let mut v: BTreeMap<(i16, i32, i32, usize), (i32, Vec<(i32, i32)>)> = BTreeMap::new();
        for t in (0..vis.len()).filter(|&t| vis[t] > 0) {
            let Some(g) = GOODS.iter().find(|g| g.1 == self.map.res[t]) else { continue };
            let (x, y) = self.map.xy(t);
            let h = v.entry((self.isles[t], x / 10, y / 10, g.0)).or_default();
            h.0 += self.map.amount[t] / SC;
            h.1.push((x * FP, y * FP));
        }
        v.into_iter().map(|((land, _, _, r), (amount, tiles))| {
            let n = tiles.len() as i32;
            let mid = (tiles.iter().map(|t| t.0 / n).sum(), tiles.iter().map(|t| t.1 / n).sum());
            Heap { land, r, amount, at: tiles.into_iter().min_by_key(|&t| (apart(t, mid), t)).unwrap() }
        }).collect()
    }

    /// What a villager earns in a minute on every resource, at what it is worth to us, in sixteenths.
    fn wages(&self, p: u8, ai: &AiState) -> [i32; 4] { let make = self.yields(p); std::array::from_fn(|r| make[r] * ai.prices[r] / 100) }

    /// Work for the villagers on other lands who have none, and what they need for it: a camp, or a town center if one is wanted.
    pub(crate) fn work_abroad(&mut self, p: u8, ai: &mut AiState, t: &Town, on: &mut [i32; 4], town: bool) {
        let home = self.land(t.home);
        ai.sea.spare.clear();
        let idle: Vec<Man> = t.men.iter().copied().filter(|m| m.land != home && m.order == Order::Idle && !ai.sea.takes(m.id)).collect();
        let mut lands: Vec<i16> = idle.iter().map(|m| m.land).collect();
        lands.sort_unstable();
        lands.dedup();
        let (team, wages) = (self.players[p as usize].team, self.wages(p, ai));
        for land in lands {
            let men: Vec<Man> = idle.iter().copied().filter(|m| m.land == land).collect();
            for gang in men.chunks(GANG) {
                let free = self.within(self.map.tile_at(gang[0].x, gang[0].y), team);
                let (from, ids): (_, Vec<u32>) = ((gang[0].x, gang[0].y), gang.iter().map(|m| m.id).collect());
                let options: Vec<(i32, (usize, Kind, usize))> = GOODS.iter().filter_map(|&(r, k, camp)| {
                    let to = self.places(self.map.tile_at(from.0, from.1), k, 40, team, ids[0], 1, |q, post| self.vis[team as usize][q] > 0 && free[post]).first()?.0;
                    let (x, y) = self.map.xy(to);
                    Some((wages[r] - apart(from, (x * FP, y * FP)) / FP * 4, (r, camp, to)))
                }).collect();
                let Some((r, camp, to)) = self.choose(ai.level, 60, options) else { ai.sea.spare.extend(ids); continue };
                let (x, y) = self.map.xy(to);
                let at = (x * FP, y * FP);
                let store = t.sites.iter().filter(|s| s.land == land && takes(s.kind, r) && s.kind != Dock).map(|s| (apart((s.x, s.y), at), s.done, s.id)).min().filter(|s| s.0 < NEAR + FP);
                let act = match store {
                    Some((_, true, _)) => Act::Gather(to as u32),
                    Some((_, false, id)) => Act::Target(id),
                    None => {
                        let can = |k: Kind| (0..4).all(|q| self.players[p as usize].res[q] >= self.players[p as usize].stats[k as usize].cost[q]);
                        let k = if town && gang.len() == GANG && can(TownCenter) && !self.early(p, TownCenter) { TownCenter } else { camp };
                        if !can(k) { continue }
                        match self.find_site(p, k, at, from, &Ring::default()).filter(|s| apart((s.0 * FP, s.1 * FP), at) < NEAR + 2 * FP) {
                            Some((x, y)) => { self.run(p, Command::Place { ids, kind: k, x, y, queued: false }); break }
                            None => { ai.sea.spare.extend(ids); continue }
                        }
                    }
                };
                on[r] += ids.len() as i32;
                self.run(p, Command::Order { ids, act, queued: false });
            }
        }
    }

    /// Camps on other lands worth another tower, one a land: a tower for every three times its price that stands or works around the camp.
    pub(crate) fn unguarded(&self, p: u8, t: &Town, tower: Kind) -> Vec<(i32, i32)> {
        let (home, price) = (self.land(t.home), |k: Kind| value(&self.players[p as usize].stats[k as usize].cost));
        let guard = |k: Kind| matches!(k, Tower | BombardTower | Stronghold | Castle);
        let wanting = |c: (i32, i32)| {
            let around = || t.sites.iter().filter(move |s| apart((s.x, s.y), c) < 10 * FP);
            let worth = around().filter(|s| !guard(s.kind)).map(|s| price(s.kind)).sum::<i32>() + t.men.iter().filter(|m| apart((m.x, m.y), c) < 10 * FP).count() as i32 * price(Villager);
            (around().filter(|s| guard(s.kind)).count() as i32) < worth / (price(tower) * 3).max(1)
        };
        let camps: BTreeMap<i16, (i32, i32)> = t.sites.iter().rev().filter(|s| s.land != home && s.done && s.kind != Dock && GOODS.iter().any(|g| takes(s.kind, g.0)) && wanting((s.x, s.y))).map(|s| (s.land, (s.x, s.y))).collect();
        camps.into_values().collect()
    }

    /// Whether nobody who fights, and no fort, is near a point as far as we know.
    pub(crate) fn safe(&self, p: u8, t: &Town, at: (i32, i32)) -> bool { !t.foes.iter().any(|f| !matches!(f.kind, Monk | Transport) && from(f, at) < 11 * FP) && self.walls_near(p, at, 11).is_empty() }

    /// The same for the whole way over, as far as ships go.
    fn clear(&self, t: &Town, a: (i32, i32), b: (i32, i32)) -> bool {
        let all = apart(a, b) / FP;
        (0..=all / 6).map(|i| towards(a, b, i * 6)).all(|at| !t.foes.iter().any(|f| f.kind.is_ship() && f.kind != Transport && from(f, at) < 9 * FP))
    }

    /// Ships under way for work or relics, and whether another one should leave.
    pub(crate) fn voyages(&mut self, p: u8, ai: &mut AiState, t: &Town) {
        let mut sea = std::mem::take(&mut ai.sea);
        if self.due(ai, 40) { self.steer(p, &mut sea, t) }
        sea.lost.retain(|l| self.tick < l.1 + FEAR);
        if self.due(ai, 200) { self.put_out(p, ai, &mut sea, t) }
        ai.sea = sea;
    }

    fn steer(&mut self, p: u8, sea: &mut Overseas, t: &Town) {
        for mut trip in std::mem::take(&mut sea.trips) {
            let (land, home) = (self.land(trip.to), self.land(t.home));
            let Some(ship) = self.get(trip.ship).filter(|s| s.owner == p) else {
                sea.lost.push((land, self.tick));
                self.send(p, &trip.crew, Act::Stop);
                continue;
            };
            let (at, empty, idle) = ((ship.x, ship.y), ship.guests.is_empty(), ship.order == Order::Idle);
            if !trip.off {
                let all = std::mem::take(&mut trip.crew);
                trip.crew = all.into_iter().filter(|&i| self.get(i).is_some_and(|e| e.owner == p && (e.inside == trip.ship || e.inside == 0 && (e.order == Order::Idle || e.order == Order::Enter(trip.ship))))).collect();
                let late: Vec<u32> = trip.crew.iter().copied().filter(|&i| self.get(i).unwrap().inside == 0).collect();
                if !late.is_empty() && self.tick < trip.since + BOARDING {
                    let lazy: Vec<u32> = late.into_iter().filter(|&i| self.get(i).unwrap().order == Order::Idle).collect();
                    self.send(p, &lazy, Act::Enter(trip.ship));
                    sea.trips.push(trip);
                    continue;
                }
                self.send(p, &late, Act::Stop);
                trip.crew.retain(|i| !late.contains(i));
                if empty { continue }
                (trip.off, trip.since) = (true, self.tick);
            } else if empty { continue }
            // Nobody lands among enemies, and a ship that does not get there comes back.
            else if land != home && (self.tick > trip.since + CROSSING || apart(at, trip.to) < 20 * FP && !self.safe(p, t, trip.to)) {
                sea.lost.push((land, self.tick));
                (trip.to, trip.since) = (t.home, self.tick);
            } else if !idle { sea.trips.push(trip); continue }
            self.send(p, &[trip.ship], Act::Unload { x: trip.to.0, y: trip.to.1 });
            sea.trips.push(trip);
        }
    }

    /// Weighs who should go where, and sends the best of it off if there is a ship.
    fn put_out(&mut self, p: u8, ai: &AiState, sea: &mut Overseas, t: &Town) {
        sea.wants = false;
        let Some(dock) = t.sites.iter().find(|s| s.kind == Dock && s.done).map(|s| (s.x, s.y)) else { return };
        let (me, home) = (p as usize, self.land(t.home));
        let free: Vec<(Body, usize)> = self.ferries(t).into_iter().filter(|f| !ai.host.needs(f.0.id) && self.get(f.0.id).unwrap().guests.is_empty() && !self.iter().any(|e| e.order == Order::Enter(f.0.id))).collect();
        let fare = if free.is_empty() { value(&self.players[me].stats[Transport as usize].cost) } else { 0 };
        let pace = self.players[me].stats[Transport as usize].speed;
        // Minutes from one place to another by way of wherever a ship is now.
        let way = |a: (i32, i32), b: (i32, i32)| FUSS + (apart(a, b) + free.iter().map(|f| from(&f.0, a)).min().unwrap_or(apart(dock, a))) / (pace * FP / 1000) / 60;
        let mut plans: Vec<(i32, (Vec<u32>, (i32, i32)))> = vec![];

        // A relic brings gold as long as it is kept, and keeps others from winning with it.
        let relic = 15 * 60 * GSEC / crate::victory::TITHE as i32 * ai.prices[GOLD].clamp(800, 3200) / 1600 + self.rush(p, |h, _| h == crate::victory::How::Relics) / 4;
        for m in t.army.iter().filter(|e| e.kind == Monk && !sea.takes(e.id) && !ai.host.leads(e.id)) {
            let (e, land) = (self.get(m.id).unwrap(), self.land((m.x, m.y)));
            let Some(b) = self.cloister(e).and_then(|b| self.get(b)).map(|b| (b.x, b.y)) else { continue };
            if self.carries(m.id) { if self.land(b) != land { plans.push((relic - fare, (vec![m.id], b))) } continue }
            if m.order != Order::Idle { continue }
            let taken = |i: usize| self.iter().any(|o| o.order == Order::Fetch(i as u8) && !self.hostile(p, o.owner)) || sea.trips.iter().any(|t| t.to == (self.relics[i].x, self.relics[i].y));
            let there = |i: &usize| { let r = self.relics[*i]; (r.x, r.y) };
            let open: Vec<usize> = self.lying(p).filter(|i| !taken(*i) && self.safe(p, t, there(i))).collect();
            if open.iter().any(|i| self.land(there(i)) == land) { continue }
            for to in open.iter().map(there).filter(|&q| !sea.lost.iter().any(|l| l.0 == self.land(q)) && self.clear(t, (m.x, m.y), q)) { plans.push((relic - fare - way((m.x, m.y), to) * 20, (vec![m.id], to))) }
            if land != home { plans.push((60 - fare, (vec![m.id], b))) }
        }

        // Villagers abroad in danger come home. Captives board no ship.
        let men: Vec<Man> = t.men.iter().copied().filter(|m| !sea.takes(m.id) && self.get(m.id).unwrap().captive == 0).collect();
        let mut lands: Vec<i16> = men.iter().filter(|m| m.land != home).map(|m| m.land).collect();
        lands.sort_unstable();
        lands.dedup();
        for &land in &lands {
            let men: Vec<u32> = men.iter().filter(|m| m.land == land && !self.safe(p, t, (m.x, m.y))).map(|m| m.id).collect();
            if men.is_empty() { continue }
            if !sea.lost.iter().any(|l| l.0 == land) { sea.lost.push((land, self.tick)) }
            // Among warships one more ship would only be lost with them.
            let at = self.get(men[0]).map(|e| (e.x, e.y)).unwrap();
            if self.clear(t, at, t.home) { plans.push((men.len() as i32 * 100 - fare, (men, t.home))) }
        }

        // Work: what the best place brings, less what each of them earns where he is.
        let heaps = self.heaps(p);
        let (wages, make) = (self.wages(p, ai), self.yields(p));
        let mut on = [0; 4];
        for m in &t.men { if let Order::Gather { r, .. } = m.order { if m.land == home { on[stock_of(r)] += 1 } } }
        let left = |r: usize| heaps.iter().filter(|h| h.land == home && h.r == r).map(|h| h.amount).sum::<i32>();
        // What does not last until a ship is there and back is as good as gone.
        let lasts: [bool; 4] = std::array::from_fn(|r| r == FOOD || left(r) > (on[r].max(5) * make[r]) * STAY / 2);
        let usual = (0..4).filter(|&r| lasts[r]).map(|r| wages[r]).max().unwrap_or(0);
        let pay = |m: &Man| match m.order { Order::Idle => Some(0), Order::Gather { r, .. } => Some(if lasts[stock_of(r)] { usual } else { 0 }), Order::Farm(_) => Some(usual), _ => None };
        let seats = crate::garrison::room(Transport) + self.players[me].stats[Transport as usize].hold as usize;
        let settling = sea.trips.iter().any(|q| !q.off && self.land(q.to) != home);
        let mut groups: Vec<(i16, Vec<Man>)> = vec![];
        if t.threat.is_empty() && !settling && t.villagers >= 20 { groups.push((home, men.iter().copied().filter(|m| m.land == home).collect())) }
        for &land in &lands { groups.push((land, men.iter().copied().filter(|m| m.land == land && m.order == Order::Idle && sea.spare.contains(&m.id)).collect())) }
        for (land, mut men) in groups {
            let Some(c) = men.iter().map(|m| (apart((m.x, m.y), dock), m.x, m.y)).min().map(|m| (m.1, m.2)) else { continue };
            men.retain(|m| pay(m).is_some());
            men.sort_by_key(|m| (pay(m), apart((m.x, m.y), c), m.id));
            for h in heaps.iter().filter(|h| h.land != land && h.land != home && !sea.lost.iter().any(|l| l.0 == h.land) && self.safe(p, t, h.at) && self.clear(t, c, h.at)) {
                let stay = STAY - way(c, h.at);
                if stay <= 0 { continue }
                let crew: Vec<&Man> = men.iter().filter(|m| pay(m).unwrap() < wages[h.r]).take(seats).collect();
                // Those who are there or on the way have the first claim on it.
                let there = t.men.iter().filter(|m| m.land == h.land && matches!(m.order, Order::Gather { r, .. } if stock_of(r) == h.r) && apart((m.x, m.y), h.at) < 14 * FP).count() + sea.trips.iter().filter(|q| apart(q.to, h.at) < 14 * FP).map(|q| q.crew.len()).sum::<usize>();
                let amount = h.amount - there as i32 * make[h.r] * STAY;
                if crew.len() < GANG / 2 || amount <= 0 { continue }
                let brings = (amount.min(crew.len() as i32 * make[h.r] * stay) as i64 * ai.prices[h.r] as i64 / 1600) as i32;
                let costs = crew.iter().map(|m| pay(m).unwrap()).sum::<i32>() * STAY / 16;
                let camp = if t.sites.iter().any(|s| s.land == h.land && s.kind != Dock && takes(s.kind, h.r) && apart((s.x, s.y), h.at) < NEAR) { 0 } else { 100 };
                // The nearer their towns, the more likely somebody comes by.
                let risk = self.known(p).filter(|b| apart((b.x, b.y), h.at) < 25 * FP).count().min(10) as i32 * crew.len() as i32 * 10;
                plans.push((brings - costs - camp - fare - risk, (ids_of(&crew), h.at)));
            }
            // Nobody waits on a shore for nothing.
            if land != home && !men.is_empty() { plans.push((men.len() as i32 * 20 - fare / 4, (men.iter().take(seats).map(|m| m.id).collect(), t.home))) }
        }
        plans.retain(|q| q.0 > 0);
        let Some((crew, to)) = self.choose(ai.level, 200, plans) else { return };
        let first = self.get(crew[0]).map(|e| (e.x, e.y)).unwrap();
        let Some((ship, seats)) = free.iter().min_by_key(|f| (from(&f.0, first), f.0.id)).map(|f| (f.0.id, f.1)) else { sea.wants = true; return };
        let crew: Vec<u32> = crew.into_iter().take(seats).collect();
        self.send(p, &crew, Act::Enter(ship));
        sea.trips.push(Trip { ship, crew, to, since: self.tick, off: false });
    }

    // --- Ships that burst ---

    /// What `n` ships of a kind that bursts do to a crowd, less their price: first they have to get there under fire, which `others` of ours draw their part of.
    /// Of everybody in the crowd: numbers, value, health left, and how much of the blast reaches him in percent.
    fn blast(&self, s: &Stats, n: i32, others: i32, crowd: &[(&Stats, i32, i32, i32)]) -> i32 {
        let secs = FP * 8 * 1000 / (s.speed * FP);
        let shot = crowd.iter().map(|c| damage(c.0.atk, c.0.pierce, &c.0.bonus, s) * c.0.arrows * c.0.aim * secs / (c.0.reload.max(1) * 10)).sum::<i32>();
        let mut left: Vec<i32> = crowd.iter().map(|c| c.2).collect();
        let mut gain = -n * value(&s.cost);
        // Half of them shoot late, or past somebody that quick.
        for _ in 0..n - (shot * n / (n + others) / 2 / s.hp).min(n) {
            for (h, c) in left.iter_mut().zip(crowd).filter(|(h, c)| **h > 0 && c.3 > 0) {
                let d = (damage(s.atk, s.pierce, &s.bonus, c.0) * c.3 / 100).min(*h);
                *h -= d;
                gain += c.1 * d / c.2;
            }
        }
        gain
    }

    /// The enemy ships around a point in the terms of `blast`, or nobody where a fort guards them.
    fn crowd(&self, p: u8, s: &Stats, foes: &[Body], at: (i32, i32)) -> Vec<(&Stats, i32, i32, i32)> {
        let reach = s.splash * FP / 10;
        if !self.walls_near(p, at, 9).is_empty() { return vec![] }
        foes.iter().filter(|e| from(e, at) < 8 * FP).map(|e| (&self.players[e.owner as usize].stats[e.kind as usize], self.price(e), e.hp, if from(e, at) <= reach { 100 - 60 * from(e, at) / reach } else { 0 })).collect()
    }

    /// Whether the next ship should be one that bursts: for a crowd in sight, in waters of ours, that is more than our fleet can take on. Among equals one that shoots does better.
    pub(crate) fn burster(&self, p: u8) -> Option<Kind> {
        let pl = &self.players[p as usize];
        let fleet: i32 = warships().map(|k| self.count(p, k)).sum();
        let kinds: Vec<Kind> = warships().filter(|&k| BASE[k as usize].once && civ_has(pl.civ, k) && !self.early(p, k)).collect();
        if kinds.is_empty() || fleet == 0 { return None }
        let ours: Vec<i16> = self.iter().filter(|e| e.owner == p && e.kind.is_ship() && e.kind != FishingShip).map(|e| self.isles[self.map.tile_at(e.x, e.y)]).collect();
        let foes: Vec<Body> = self.iter().filter(|e| e.kind.is_ship() && e.kind.is_military() && self.hostile(p, e.owner) && self.sees(p, e) && ours.contains(&self.isles[self.map.tile_at(e.x, e.y)])).map(body).collect();
        kinds.into_iter().find(|&k| {
            let (s, have) = (&pl.stats[k as usize], self.count(p, k));
            foes.iter().map(|f| self.crowd(p, s, &foes, (f.x, f.y))).filter(|c| c.len() as i32 > fleet - have).any(|c| (have + 1..=(fleet + 1) / 2).any(|n| self.blast(s, n, 0, &c) * 2 > n * value(&s.cost)))
        })
    }

    /// Sends ships that burst where enemies lie so close together that it pays, as many as it takes, and keeps the others out of it.
    pub(crate) fn burst(&mut self, p: u8, ai: &AiState, t: &Town) {
        let (charges, others): (Vec<Body>, Vec<Body>) = t.army.iter().filter(|e| e.kind.is_ship()).partition(|e| BASE[e.kind as usize].once);
        if charges.is_empty() || !self.due(ai, 20) { return }
        let wild: Vec<u32> = ids(charges.iter().filter(|e| self.get(e.id).unwrap().stance != Stance::Passive));
        if !wild.is_empty() { self.send(p, &wild, Act::Stance(Stance::Passive)) }
        let s = self.players[p as usize].stats[charges[0].kind as usize];
        let foes: Vec<Body> = t.foes.iter().copied().filter(|e| e.kind.is_ship()).collect();
        let sea = |e: &Body| self.isles[self.map.tile_at(e.x, e.y)];
        let best = foes.iter().filter_map(|f| {
            let at = (f.x, f.y);
            // A fleet that lies somewhere waiting is worth a long way.
            let near = charges.iter().filter(|e| sea(e) == sea(f)).count() as i32;
            let with = others.iter().filter(|e| from(e, at) < 14 * FP).count() as i32;
            let crowd = self.crowd(p, &s, &foes, at);
            // Once under way they turn back only from a loss.
            let least = if charges.iter().any(|e| e.order == Order::Attack(f.id)) { 0 } else { value(&s.cost) / 2 };
            (1..=near).map(|n| (self.blast(&s, n, with, &crowd), n)).max_by_key(|g| (g.0, -g.1)).filter(|g| g.0 > g.1 * least).map(|g| (g.0, g.1, f.id, at))
        }).max_by_key(|b| (b.0, b.2));
        let mut rest = charges;
        if let Some((_, n, id, at)) = best {
            rest.sort_by_key(|e| (from(e, at), e.id));
            let go: Vec<Body> = rest.drain(..n as usize).collect();
            self.send(p, &ids(go.iter().filter(|e| e.order != Order::Attack(id))), Act::Target(id));
        }
        // The others stay a little behind the fleet, or by the dock.
        let Some(home) = t.sites.iter().find(|s| s.kind == Dock && s.done).map(|s| (s.x, s.y)) else { return };
        let post = centre(&others).map_or(home, |c| towards(c, home, 3));
        let post = self.nearest_open(post.0, post.1, SHIP_DOM);
        let late = ids(rest.iter().filter(|e| matches!(e.order, Order::Attack(_)) || idle(e) && from(e, post) > 5 * FP));
        if !late.is_empty() { self.send(p, &late, go(post.0, post.1, false)) }
    }
}
fn ids_of(v: &[&Man]) -> Vec<u32> { v.iter().map(|m| m.id).collect() }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::victory::Relic;

    /// A computer on an island of its own with a dock and a transport, in the castle age, who has seen the whole map, and an idle neighbour.
    fn isle() -> (World, (i32, i32)) {
        let seats = (0..2).map(|i| Seat { civ: 5, team: i, ai: if i == 0 { 3 } else { 0 }, boost: 0 }).collect();
        let mut w = World::new(&Setup { map: crate::MapKind::Archipelago, size: Default::default(), rules: Default::default(), seed: 5, pop: 200, seats });
        for _ in 0..20 { w.step(&[]) }
        w.vis[0].fill(2);
        w.players[0].age = 2;
        let home = w.iter().find(|e| e.owner == 0 && e.kind == TownCenter).map(|e| (e.x, e.y)).unwrap();
        let (x, y) = w.find_site(0, Dock, home, home, &Ring::default()).unwrap();
        w.add_building(0, Dock, x, y, true);
        let at = w.nearest_open(x * FP, y * FP, SHIP_DOM);
        w.add_unit(0, Transport, at.0, at.1);
        (w, home)
    }

    #[test]
    fn villagers_cross_for_gold_when_there_is_none_at_home() {
        let (mut w, home) = isle();
        let ground = w.land(home);
        for t in 0..w.map.res.len() { if w.isles[t] == ground && w.map.res[t] == R_GOLD { w.map.clear_res(t) } }
        for i in 0..20 { w.add_unit(0, Villager, home.0 + (i % 5 - 2) * 500, home.1 + 3 * FP + i / 5 * 500); }
        w.players[0].res = [1000, 1000, 0, 500];
        let digs = |w: &World| w.iter().any(|e| e.owner == 0 && e.kind == MiningCamp && e.done && w.land((e.x, e.y)) != ground) && w.iter().filter(|e| e.owner == 0 && matches!(e.order, Order::Gather { r: R_GOLD, .. }) && w.land((e.x, e.y)) != ground).count() >= 3;
        assert!((0..8000).any(|_| { w.step(&[]); digs(&w) }), "nobody digs across the water");
    }

    #[test]
    fn a_monk_fetches_a_relic_from_another_island() {
        let (mut w, home) = isle();
        let ground = w.land(home);
        let far = (0..w.relics.len()).find(|&i| w.land((w.relics[i].x, w.relics[i].y)) != ground).unwrap();
        w.relics = vec![Relic { seen: 1, ..w.relics[far] }];
        let (x, y) = w.find_site(0, Monastery, home, home, &Ring::default()).unwrap();
        w.add_building(0, Monastery, x, y, true);
        w.add_unit(0, Monk, home.0, home.1 + 3 * FP);
        assert!((0..8000).any(|_| { w.step(&[]); w.events.iter().any(|e| matches!(e, Event::Relic { owner: 0, kept: true, .. })) }), "the relic never came home");
    }

    #[test]
    fn ships_that_burst_are_for_crowds() {
        let goes = |foes: i32| {
            let (mut w, _) = isle();
            w.players[0].age = 3;
            let at = w.iter().find(|e| e.kind == Transport).map(|e| (e.x, e.y)).unwrap();
            let mine: Vec<u32> = (0..3).map(|_| w.add_unit(0, DemoShip, at.0, at.1)).collect();
            for _ in 0..5 { w.add_unit(0, Galley, at.0, at.1); }
            for i in 0..foes { let p = w.nearest_open(at.0 + 6 * FP + i % 4 * 500, at.1 + i / 4 * 500, SHIP_DOM); w.add_unit(1, Galley, p.0, p.1); }
            w.step(&[]);
            let mut ai = w.players[0].ai.take().unwrap();
            let t = w.look_round(0, &mut ai).unwrap();
            while !w.due(&ai, 20) { w.tick += 1 }
            w.burst(0, &ai, &t);
            (mine.iter().filter(|i| matches!(w.get(**i).unwrap().order, Order::Attack(_))).count(), w.burster(0).is_some())
        };
        let (one, many) = (goes(1), goes(14));
        assert!(one == (0, false) && many.0 > 0 && many.1, "{one:?} {many:?}");
    }
}
