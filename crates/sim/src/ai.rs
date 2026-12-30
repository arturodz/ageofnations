//! The computer player. It runs inside the simulation on every machine, sees only what its team can see,
//! and acts only through ordinary commands, so it cannot cheat. An optional `Directive` steers its strategy.
use crate::{command::*, data::*, map::*, ring::Ring, world::*};
use Kind::*;

pub struct AiState {
    /// 1 easy, 2 standard, 3 hard.
    pub level: u8,
    pub plan: Directive,
    /// Remembered enemy army by kind, scaled by 16 and fading over time.
    pub seen: [i32; KINDS],
    raid: Vec<u32>,
    prongs: [Vec<u32>; 2],
    stage: [(i32, i32); 2],
    target: (i32, i32),
    phase: Phase,
    since: u32,
    /// Grows after failed attacks and shrinks after good ones.
    caution: i32,
    lost_mark: i32,
    killed_mark: i32,
    ring: Ring,
    /// When the town bell last changed.
    bell: u32,
}

#[derive(PartialEq, Clone, Copy)]
enum Phase { Gather, Approach, Assault }

impl AiState {
    pub fn new(level: u8) -> Self {
        AiState {
            level: level.clamp(1, 3), plan: Directive::default(), seen: [0; KINDS], raid: vec![], prongs: [vec![], vec![]], stage: [(0, 0); 2],
            target: (0, 0), phase: Phase::Gather, since: 0, caution: 100, lost_mark: 0, killed_mark: 0, ring: Ring::default(), bell: 0,
        }
    }
}

/// Longest the villagers stay in shelter, and shortest from the all-clear to the next alarm, in ticks.
const SHELTER: u32 = 20 * TICKS_PER_SEC;
const WORK: u32 = 60 * TICKS_PER_SEC;
/// Value of a raiding party that villagers do not fight by hand.
const MOB: i32 = 400;

struct Site { id: u32, kind: Kind, x: i32, y: i32, done: bool, queue: usize }
pub(crate) struct Man { pub id: u32, pub x: i32, pub y: i32, pub order: Order }

fn value(c: &Cost) -> i32 { c[0] + c[1] + c[2] * 5 / 4 + c[3] }

/// How well `a` trades against `b` for equal resources; 100 is even.
pub fn matchup(a: &Stats, b: &Stats) -> i64 {
    let kill = |x: &Stats, y: &Stats| -> i64 {
        // Shots to kill times reload; reach and speed buy free hits.
        let hits = (y.hp as i64 + damage(x.atk, x.pierce, &x.bonus, y) as i64 - 1) / damage(x.atk, x.pierce, &x.bonus, y) as i64;
        let reach = 100 + (x.range - y.range).max(0) as i64 / 2 - if y.speed > x.speed + 200 { 12 } else { 0 };
        // Most shots are taken from a little less than full range.
        hits * x.reload as i64 * 1000 / reach.max(60) * 100 / (100 - (100 - x.aim) as i64 * 7 / 10)
    };
    let (me, them) = (kill(a, b).max(1), kill(b, a).max(1));
    // Lanchester: with equal spending, numbers count squared.
    let (ca, cb) = (value(&a.cost).max(20) as i64, value(&b.cost).max(20) as i64);
    (them * 100 / me) * cb / ca * cb.min(ca * 3) / ca
}

impl World {
    pub(crate) fn think(&mut self, p: u8) {
        let mut ai = self.players[p as usize].ai.take().unwrap();
        let every = [40, 20, 10][ai.level as usize - 1];
        if self.tick / 10 % (every / 10) == 0 { self.play(p, &mut ai) }
        self.players[p as usize].ai = Some(ai);
    }

    /// Strength of an army by resource value, weighted by health.
    fn strength<'a>(&self, it: impl Iterator<Item = &'a Ent>) -> i32 {
        it.map(|e| { let s = self.stat(e); value(&s.cost) * (e.hp * 100 / s.hp.max(1) + 30) / 130 }).sum()
    }

    fn play(&mut self, p: u8, ai: &mut AiState) {
        let me = p as usize;
        let (age, civ, limit) = (self.players[me].age, self.players[me].civ, if self.exile(p) { self.players[me].eco.refuge } else { self.pop_limit });
        let mut sites: Vec<Site> = vec![];
        let mut men: Vec<Man> = vec![];
        let mut army: Vec<u32> = vec![];
        // Everybody counts, but only those not sheltering can be given work.
        let (mut boats, mut herd, mut n_vil) = (vec![], 0, 0);
        for e in self.iter().filter(|e| e.owner == p) {
            if e.kind.is_building() { sites.push(Site { id: e.id, kind: e.kind, x: e.x, y: e.y, done: e.done, queue: e.prod.len() }) }
            else if e.kind == Villager { n_vil += 1; if e.inside == 0 && e.left.is_none() { men.push(Man { id: e.id, x: e.x, y: e.y, order: e.order }) } }
            else if e.kind == FishingShip { if e.order == Order::Idle { boats.push(e.id) } }
            else if e.kind.is_livestock() { herd += 1 }
            else if e.kind == TradeCart {}
            else { army.push(e.id) }
        }
        let has = |k: Kind| sites.iter().filter(|s| s.kind == k && s.done).count() as i32;
        let any = |k: Kind| sites.iter().filter(|s| s.kind == k).count() as i32;
        let Some(home) = sites.iter().find(|s| s.kind == TownCenter && s.done).or(sites.first()).map(|s| (s.x, s.y)) else {
            if n_vil == 0 { self.fall(p) }
            return;
        };
        // A handful of people who cannot found a new town have lost; nobody should have to hunt them down.
        let lost = (0..4).any(|r| self.players[me].res[r] < self.players[me].stats[TownCenter as usize].cost[r]) && n_vil + (army.len() as i32) < 12;
        if any(TownCenter) == 0 && army.len() < 4 && (n_vil < 3 || lost) && !self.exile(p) { return self.fall(p) }

        // --- Intelligence ---
        let fade = self.tick % 200 < 10;
        if fade { ai.seen.iter_mut().for_each(|s| *s = *s * 15 / 16) }
        let mut now = [0; KINDS];
        let mut threat: Option<(i32, i32, i32)> = None;
        let mut threat_value = 0;
        for e in self.iter() {
            if !self.hostile(p, e.owner) || !e.kind.is_military() || !self.sees(p, e) { continue }
            now[e.kind as usize] += 16;
            let near = sites.iter().filter(|s| s.kind != Farm).map(|s| dist(s.x - e.x, s.y - e.y)).min().unwrap_or(i32::MAX);
            if near < 13 * FP {
                threat_value += value(&self.stat(e).cost);
                if threat.is_none_or(|t| near < t.2) { threat = Some((e.x, e.y, near)) }
            }
        }
        for (s, n) in ai.seen.iter_mut().zip(now) { *s = (*s).max(n) }

        // The raid has passed, or has gone on for so long that hiding costs more than it saves.
        if self.players[me].bell && (threat.is_none() || self.tick > ai.bell + SHELTER) {
            self.run(p, Command::Bell(false));
            ai.bell = self.tick;
        }

        // --- Economy ---
        let goal = [[18, 26, 45, 60], [22, 34, 70, 95], [24, 55, 110, 130]][ai.level as usize - 1][age as usize].min(limit * 45 / 100);
        let goal = goal * (100 + (ai.plan.economy as i32 - 50) * (ai.plan.economy > 0) as i32 / 2) / 100;
        // Weaker players also grow more slowly, in villagers per ten minutes.
        let goal = goal.min(6 + (self.tick / 100) as i32 * [17, 23, 99][ai.level as usize - 1] / 120);
        let ready = [21, 30, 75, 999][age as usize] * [80, 95, 100][ai.level as usize - 1] / 100;
        let up_cost = if age < 3 { TECHS[age as usize].cost } else { [0; 4] };
        let saving = age < 3 && n_vil >= ready && self.age_buildings(p) >= 2 && self.players[me].pending & 7 == 0 && threat.is_none();
        if saving {
            if let Some(tc) = sites.iter().find(|s| s.kind == TownCenter && s.done && s.queue == 0) { self.run(p, Command::Research { at: tc.id, tech: age }) }
        }
        // The next age comes out of the stockpile, so its price is never traded away or outweighed by other needs.
        let keep = if n_vil >= ready * 9 / 10 { up_cost } else { [0; 4] };
        // More town centers come before more soldiers, unless there is no stone to build one with.
        let centre = self.players[me].stats[TownCenter as usize].cost;
        let expand = any(TownCenter) == 0 || age >= 2 && any(TownCenter) < [1, 2, 3][ai.level as usize - 1];
        let first = if saving { up_cost } else if expand && threat.is_none() && self.players[me].res[STONE] >= centre[STONE] { centre } else { [0; 4] };
        let spare = |w: &World, c: &Cost| (0..4).all(|r| w.players[me].res[r] >= c[r] + first[r]);

        for tc in sites.iter().filter(|s| matches!(s.kind, TownCenter | Camp) && s.done && s.queue == 0) {
            if n_vil < goal { self.run(p, Command::Train { at: tc.id, kind: Villager, n: 1 }) }
        }

        // What each stockpile is worth to us right now.
        let mut want: [i32; 4] = match age { 0 => [70, 38, 0, 0], 1 => [48, 40, 18, 2], 2 => [42, 32, 26, 8], _ => [40, 28, 32, 8] };
        if any(Castle) == 0 && age >= 2 { want[STONE] += 8 }
        let market = has(Market) > 0;
        for r in [FOOD, WOOD, STONE] {
            let price = self.market.price[r];
            // Cheap goods are better bought than gathered, dear ones better sold.
            if market && price < 45 { want[r] = want[r] / 2; want[GOLD] += 10 } else if market && price > 170 { want[r] += 8 }
        }
        // Lean towards whatever is running short.
        for r in 0..4 {
            let have = self.players[me].res[r];
            want[r] = want[r] * (900 * 100 / (have - keep[r] + 600).max(1)).clamp(5, 150) / 10;
        }
        if market && self.tick % 40 < 10 {
            for r in [FOOD, WOOD, STONE] {
                let (have, gold, price) = (self.players[me].res[r] - keep[r], self.players[me].res[GOLD] - keep[GOLD], self.market.price[r]);
                let need = if r == STONE { age >= 2 && any(Castle) == 0 && have < 650 } else { have < 150 || gold > 1200 && have < 700 };
                if need && gold > 350 && price < 100 + gold / 5 { self.run(p, Command::Buy(r as u8)) }
                // Gold is only worth having while something needs it.
                else if gold < 800 && (have > 900 && price > 55 || have > 500 && gold < 100 && price > 30 || have > 2500) { self.run(p, Command::Sell(r as u8)) }
            }
        }

        let mut on = [0; 4];
        let mut idle = vec![];
        let mut builders = 0;
        for m in &men {
            match m.order {
                Order::Gather { r, .. } => on[stock_of(r)] += 1,
                // Nothing left to slaughter and nothing coming.
                Order::Butcher(a) if self.get(a).is_none() && herd * 3 < 5 * any(Pasture).max(1) && self.tick % 100 < 20 => idle.push(m),
                Order::Farm(_) | Order::Butcher(_) => on[FOOD] += 1,
                Order::Idle => idle.push(m),
                Order::Build(_) => builders += 1,
                _ => {}
            }
        }
        let total: i32 = want.iter().sum();
        // Move a few hands when the balance is off.
        if idle.is_empty() && self.tick % 100 < 10 {
            let gap = |r: usize| want[r] * n_vil / total.max(1) - on[r];
            let (hi, lo) = ((0..4).max_by_key(|&r| gap(r)).unwrap(), (0..4).min_by_key(|&r| gap(r)).unwrap());
            if gap(hi) >= 3 && gap(lo) <= -3 {
                idle.extend(men.iter().filter(|m| match m.order { Order::Gather { r, .. } => stock_of(r) == lo, Order::Farm(_) => lo == FOOD, _ => false }).take(3));
                on[lo] -= idle.len() as i32;
            }
        }
        let mut farms_wanted = false;
        // Close resources first; now and then look much further, because nearby woods and seams run out.
        let far = if self.tick % 100 < 10 { 70 } else { 0 };
        let mut pick = want;
        for m in idle.iter().take(12) {
            let at = self.map.tile_at(m.x, m.y);
            let base = self.map.tile_at(home.0, home.1);
            let team = self.players[me].team;
            let find = |w: &World, from: usize, k: u8, rad: i32| w.find_res(from, k, rad, team, m.id).filter(|&t| w.vis[team as usize][t] > 0);
            let act = loop {
                let total: i32 = pick.iter().sum();
                if total == 0 { break None }
                let r = (0..4).filter(|&r| pick[r] > 0).max_by_key(|&r| pick[r] * n_vil * 10 / total - on[r] * 10).unwrap();
                let near_camps = |w: &World, camp: Kind, k: u8, rad: i32| {
                    let mut v: Vec<(i32, usize)> = sites.iter().filter(|s| s.kind == camp && s.done).map(|s| (dist(s.x - m.x, s.y - m.y), w.map.tile_at(s.x, s.y))).collect();
                    v.sort_unstable();
                    v.into_iter().find_map(|c| find(w, c.1, k, rad))
                };
                let act = match r {
                    FOOD => {
                        let eaters = men.iter().filter(|m| matches!(m.order, Order::Butcher(_))).count() as i32;
                        let animal = (herd > 0 && eaters < 5 + 2 * any(Pasture).min(herd)).then(|| self.iter().filter(|a| a.owner == p && a.kind.is_livestock()).map(|a| (dist(a.x - home.0, a.y - home.1), a.id)).min()).flatten();
                        if let Some((_, a)) = animal { Some(Act::Target(a)) }
                        else if let Some(t) = find(self, base, R_BERRY, 16) { Some(Act::Gather(t as u32)) }
                        else if let Some(f) = self.free_farm(p, m.x, m.y, 30, m.id) { Some(Act::Target(f)) }
                        else { farms_wanted = true; find(self, base, R_GAME, 14).map(|t| Act::Gather(t as u32)) }
                    }
                    WOOD => near_camps(self, LumberCamp, R_TREE, 9).or_else(|| find(self, base, R_TREE, 26)).or_else(|| find(self, at, R_TREE, 24)).or_else(|| find(self, base, R_TREE, far)).map(|t| Act::Gather(t as u32)),
                    _ => {
                        let k = if r == GOLD { R_GOLD } else { R_STONE };
                        near_camps(self, MiningCamp, k, 7).or_else(|| find(self, base, k, 30)).or_else(|| find(self, base, k, far)).map(|t| Act::Gather(t as u32))
                    }
                };
                if act.is_some() { on[r] += 1; break act }
                pick[r] = 0;
            };
            if let Some(act) = act { self.run(p, Command::Order { ids: vec![m.id], act, queued: false }) }
        }
        for b in boats {
            let e = self.get(b).unwrap();
            if let Some(t) = self.find_res(self.map.tile_at(e.x, e.y), R_FISH, 40, SHIP_DOM, b) { self.run(p, Command::Order { ids: vec![b], act: Act::Gather(t as u32), queued: false }) }
        }

        // A wall once the town can spare the hands, before the rest of the wood is spoken for; later passes mend it.
        if ai.level > 1 && age >= 1 && n_vil >= 28 && threat.is_none() && self.tick % 60 < 10 && spare(self, &[0, 60, 0, 0]) {
            self.wall_town(p, &mut ai.ring, home, &men);
        }

        // --- Construction ---
        let (pop, cap) = (self.players[me].pop, self.players[me].cap);
        let pending = sites.iter().filter(|s| !s.done && !s.kind.is_wall()).count() as i32;
        let room = 5 + n_vil / 12 + sites.iter().filter(|s| !trains(s.kind).is_empty()).count() as i32 * 2;
        let homes = sites.iter().filter(|s| s.kind == House && !s.done).count() as i32;
        let mut wish: Vec<(Kind, (i32, i32), usize)> = vec![];
        if cap < limit && cap + homes * 5 - pop < room && homes < 1 + n_vil / 25 { wish.push((House, home, 1)) }
        // Drop-off points next to the resource that needs one.
        for (k, camp, share) in [(R_TREE, LumberCamp, WOOD), (R_GOLD, MiningCamp, GOLD), (R_STONE, MiningCamp, STONE), (R_BERRY, Mill, FOOD)] {
            if on[share] < 2 && !(camp == Mill && self.tick > 1500 && any(Mill) == 0) { continue }
            let far = men.iter().find_map(|m| match m.order {
                Order::Gather { t, r } if r == k => {
                    let (x, y) = self.map.xy(t as usize);
                    let (x, y) = (x * FP, y * FP);
                    let near = sites.iter().any(|s| takes(s.kind, share) && s.kind != Dock && dist(s.x - x, s.y - y) < if k == R_TREE { 7 * FP } else { 6 * FP });
                    (!near).then_some((x, y))
                }
                _ => None,
            });
            if let Some(at) = far { if sites.iter().filter(|s| s.kind == camp && !s.done).count() == 0 { wish.push((camp, at, 2)) } }
        }
        if any(Mill) == 0 && self.tick > 2400 { wish.push((Mill, home, 1)) }
        let farms = any(Farm);
        // Hands that find nothing left to cut or mine go to the fields.
        let total = want[FOOD] + pick[WOOD] + pick[GOLD] + pick[STONE];
        let farm_goal = want[FOOD] * n_vil / total.max(1) - if any(Pasture) > 0 { 5 * any(Pasture) } else { 0 };
        if (farms_wanted || self.players[me].res[FOOD] < 300 && age > 0) && farms < farm_goal && sites.iter().filter(|s| s.kind == Farm && !s.done).count() < 4 { wish.push((Farm, home, 1)) }
        let army_kinds = self.pick_army(p, ai);
        let main = army_kinds.first().map(|k| self.maker(*k)).unwrap_or(Barracks);
        let second = army_kinds.get(1).map(|k| self.maker(*k)).unwrap_or(ArcheryRange);
        let wet = self.map.terrain.iter().step_by(37).filter(|&&t| t == WATER).count() > 8;
        if n_vil >= 14 && any(Barracks) == 0 { wish.push((Barracks, home, 2)) }
        if wet && n_vil >= 16 && any(Dock) == 0 && self.tick % 200 < 10 { wish.push((Dock, home, 2)) }
        if age >= 1 {
            if any(Pasture) < age as i32 / 2 && n_vil > 20 { wish.push((Pasture, home, 2)) }
            for k in [main, second, Blacksmith, Market] { if any(k) == 0 { wish.push((k, home, 2)) } }
            if (ai.plan.defend || ai.caution > 140) && any(Tower) < 2 + age as i32 { wish.push((Tower, sites.iter().find(|s| s.kind == MiningCamp).map_or(home, |s| (s.x, s.y)), 2)) }
        }
        if expand && age < 2 { wish.push((TownCenter, home, 4)) }
        if age >= 2 {
            if expand { wish.push((TownCenter, sites.iter().find(|s| s.kind == LumberCamp).map_or(home, |s| (s.x, s.y)), 4)) }
            if any(Castle) < 1 + (age as i32 - 2) { wish.push((Castle, home, 5)) }
            if any(SiegeWorkshop) == 0 { wish.push((SiegeWorkshop, home, 2)) }
            if any(Monastery) == 0 && n_vil > 50 { wish.push((Monastery, home, 2)) }
        }
        // More production when money piles up.
        let rich = (0..3).filter(|&r| self.players[me].res[r] - keep[r] > 400).count() >= 2;
        if age >= 1 && rich && pop < limit * 9 / 10 { for k in [main, second] { if k != Castle && any(k) < [1, 2, 5, 9][age as usize] { wish.push((k, home, 2)) } } }
        let mut placed = 0;
        for (k, at, hands) in wish {
            if placed >= 2 || pending + placed >= 3 + n_vil / 10 || builders > n_vil / 3 { break }
            if self.early(p, k) { continue }
            let cost = self.players[me].stats[k as usize].cost;
            if !(if matches!(k, House | Farm | LumberCamp | MiningCamp | Mill) || k == TownCenter && !saving { (0..4).all(|r| self.players[me].res[r] >= cost[r]) } else { spare(self, &cost) }) { continue }
            let Some((x, y)) = self.find_site(p, k, at) else { continue };
            let (cx, cy) = (x * FP, y * FP);
            // A camp that ends up away from its resource would only call for another one.
            if matches!(k, LumberCamp | MiningCamp) && dist(cx + FP - at.0, cy + FP - at.1) > 6 * FP { continue }
            let mut near: Vec<(i32, u32)> = men.iter().filter(|m| !matches!(m.order, Order::Build(_))).map(|m| (dist(m.x - cx, m.y - cy), m.id)).collect();
            near.sort_unstable();
            let ids: Vec<u32> = near.iter().take(hands).map(|n| n.1).collect();
            if ids.is_empty() { break }
            self.run(p, Command::Place { ids, kind: k, x, y, queued: false });
            placed += 1;
        }
        // Someone must finish abandoned sites and mend what was damaged.
        if self.tick % 60 < 10 {
            if let Some(s) = sites.iter().filter(|s| s.done || !s.kind.is_wall()).find(|s| if s.done { self.get(s.id).is_some_and(|b| b.hp < self.stat(b).hp * 3 / 4) && threat.is_none() } else { !men.iter().any(|m| m.order == Order::Build(s.id)) }) {
                if let Some((_, id)) = men.iter().filter(|m| !matches!(m.order, Order::Build(_))).map(|m| (dist(m.x - s.x, m.y - s.y), m.id)).min() {
                    self.run(p, Command::Order { ids: vec![id], act: Act::Target(s.id), queued: false });
                }
            }
        }

        // --- Research ---
        // Where soldiers are trained the queue is never empty, so there upgrades wait behind one of them.
        let turn = |s: &Site| s.queue < if matches!(s.kind, Barracks | ArcheryRange | Stable | SiegeWorkshop | Castle) { 2 } else { 1 };
        // Soldiers would eat up the price of every late upgrade, so a town that is nearly full holds back for one of them at a time.
        let mut save = [0; 4];
        for s in sites.iter().filter(|s| s.done && turn(s)) {
            if s.kind == MiningCamp && self.deep_seams(s.id).len() >= 3 && spare(self, &DEEP_COST) { self.run(p, Command::DeepMine { at: s.id }) }
            for (i, t) in TECHS.iter().enumerate().skip(3) {
                if t.at != s.kind || !self.can_research(p, i) { continue }
                // Only pay for lines we actually field. Engines, monks and ships are never among the chosen army.
                let fielded = |k: Kind| self.count(p, k) >= 3 && (army_kinds.contains(&k) || matches!(k, Ram | Mangonel | Monk) || k.is_ship());
                let useful = match t.fx.first() {
                    Some((Who::Kind(k), ..)) if k.is_military() => t.fx.iter().any(|f| matches!(f.0, Who::Kind(k) if fielded(k))),
                    Some((Who::Class(c), ..)) if *c != class::BLD => army_kinds.iter().any(|k| BASE[*k as usize].class & c != 0) && army.len() >= 6,
                    Some((Who::Class(_), ..)) => false,
                    _ => ai.level > 1 || i % 2 == 0,
                };
                if !useful { continue }
                if spare(self, &t.cost.map(|c| c * 6 / 5)) { self.run(p, Command::Research { at: s.id, tech: i as u8 }); break }
                if age == 3 && pop >= limit * 2 / 3 && threat.is_none() && save == [0; 4] { save = t.cost.map(|c| c * 6 / 5) }
            }
        }

        // --- Training ---
        let spare = |w: &World, c: &Cost| spare(w, &std::array::from_fn(|r| c[r] + save[r]));
        let ships: i32 = ai.seen[Galley as usize] + ai.seen[FireShip as usize] + ai.seen[DemoShip as usize];
        for s in sites.iter().filter(|s| s.done && s.queue < 2) {
            if s.kind == Dock {
                let fleet = self.count(p, Galley) + self.count(p, FireShip);
                let k = if self.count(p, FishingShip) < 5 { FishingShip }
                    else if age >= 1 && fleet < 2 + ships / 12 + ai.plan.navy as i32 / 8 { if ai.seen[Galley as usize] > ai.seen[FireShip as usize] + 16 { FireShip } else { Galley } }
                    else { continue };
                if spare(self, &self.players[me].stats[k as usize].cost) { self.run(p, Command::Train { at: s.id, kind: k, n: 1 }) }
                continue;
            }
            if s.kind == Monastery && self.count(p, Monk) < 2 + age as i32 && spare(self, &[0, 0, 300, 0]) { self.run(p, Command::Train { at: s.id, kind: Monk, n: 1 }); continue }
            // Economy first: a small guard early, everything once established.
            let guard = [4, 14, 60, limit][age as usize] * [50, 75, 100][ai.level as usize - 1] / 100 * if threat.is_some() { 3 } else { 1 };
            if army.len() as i32 >= guard && n_vil < goal * 9 / 10 { continue }
            let stats = self.players[me].stats;
            // With the gold gone, food and wood still make soldiers.
            let plain = || trains(s.kind).iter().find(|&&k| { let u = &stats[k as usize]; age == 3 && u.cost[GOLD] == 0 && self.players[me].res[GOLD] < 200 && spare(self, &u.cost.map(|c| c * 8)) });
            if let Some(&k) = army_kinds.iter().find(|&&k| trains(s.kind).contains(&k) && spare(self, &stats[k as usize].cost)).or_else(plain) {
                let c = stats[k as usize].cost;
                self.run(p, Command::Train { at: s.id, kind: k, n: if spare(self, &c.map(|c| c * 4)) { 3 } else { 1 } });
            } else if s.kind == SiegeWorkshop && self.count(p, Ram) + self.count(p, Mangonel) < 2 + army.len() as i32 / 12 + ai.plan.siege as i32 / 15 {
                let k = if self.count(p, Mangonel) < self.count(p, Ram) / 2 { Mangonel } else { Ram };
                if spare(self, &self.players[me].stats[k as usize].cost) { self.run(p, Command::Train { at: s.id, kind: k, n: 1 }) }
            }
        }
        if civ_has(civ, Trebuchet) && age == 3 && self.count(p, Trebuchet) < 3 {
            if let Some(c) = sites.iter().find(|s| s.kind == Castle && s.done && s.queue == 0) { self.run(p, Command::Train { at: c.id, kind: Trebuchet, n: 1 }) }
        }

        // --- Allies ---
        if self.tick % 600 < 10 {
            for r in 0..4 {
                if self.players[me].res[r] < 2500 { continue }
                if let Some(q) = (0..self.players.len()).find(|&q| q != me && self.players[q].alive && self.players[q].team == self.players[me].team && self.players[q].res[r] < 200) {
                    self.run(p, Command::Tribute { to: q as u8, res: r as u8, amount: 500 });
                }
            }
        }
        if age >= 2 && self.tick % 200 < 10 && self.count(p, TradeCart) < n_vil / 10 && spare(self, &self.players[me].stats[TradeCart as usize].cost) {
            if let Some(m) = sites.iter().find(|s| s.kind == Market && s.done && s.queue == 0 && self.pays(p, s.id)) { self.run(p, Command::Train { at: m.id, kind: TradeCart, n: 1 }) }
        }

        self.command_army(p, ai, &army, home, threat.map(|t| (t.0, t.1)), threat_value);
    }

    fn maker(&self, k: Kind) -> Kind { [Barracks, ArcheryRange, Stable, Castle, SiegeWorkshop].into_iter().find(|&b| trains(b).contains(&k)).unwrap_or(Barracks) }

    /// Up to three unit types, best first, judged against the army the enemy has shown.
    fn pick_army(&self, p: u8, ai: &AiState) -> Vec<Kind> {
        let pl = &self.players[p as usize];
        let total: i64 = ai.seen.iter().map(|s| *s as i64).sum();
        let mut v: Vec<(i64, Kind)> = ALL[..TownCenter as usize].iter().copied()
            .filter(|&k| k.is_military() && !k.is_ship() && !matches!(k, Ram | Mangonel | Trebuchet | Monk) && civ_has(pl.civ, k) && BASE[k as usize].age <= pl.age)
            .map(|k| {
                let s = &pl.stats[k as usize];
                let c = s.class;
                // A mixed imaginary army keeps the choice sensible before anything is known.
                let guess = [Militia, Archer, Spearman, if pl.age >= 2 { Knight } else { Scout }];
                let mut score: i64 = guess.iter().map(|g| matchup(s, &BASE[*g as usize]).min(400) * 8).sum();
                let mut weight = 32;
                for (i, n) in ai.seen.iter().enumerate() {
                    if *n > 0 && !ALL[i].is_ship() { score += matchup(s, &BASE[i]).min(400) * *n as i64; weight += *n as i64 }
                }
                let mut v = score / weight.max(1);
                if total == 0 && pl.civ < CIVS.len() && CIVS[pl.civ].unique == k { v = v * 5 / 4 }
                let lean = if c & class::ARCH != 0 { ai.plan.archers } else if c & class::CAV != 0 { ai.plan.cavalry } else { ai.plan.infantry } as i64;
                (v * (60 + lean * 2) / 60, k)
            })
            .collect();
        v.sort_unstable_by(|a, b| b.cmp(a));
        // Two of the three should not need the same scarce resource.
        let mut out: Vec<Kind> = vec![];
        for (_, k) in &v {
            if out.len() == 3 { break }
            let gold = pl.stats[*k as usize].cost[GOLD] > 0;
            if out.len() == 2 && gold && out.iter().all(|o| pl.stats[*o as usize].cost[GOLD] > 0) { continue }
            out.push(*k);
        }
        out
    }

    /// Nearest valid spot around a point that leaves a lane free on every side.
    fn find_site(&self, p: u8, k: Kind, at: (i32, i32)) -> Option<(i32, i32)> {
        let size = BASE[k as usize].size;
        let (cx, cy) = (at.0 / FP - size / 2, at.1 / FP - size / 2);
        let clear = |x: i32, y: i32| (y - 1..=y + size).all(|ty| (x - 1..=x + size).all(|tx| {
            if !self.map.inside(tx, ty) { return false }
            let t = self.map.idx(tx, ty);
            (self.map.occ[t] == 0 || self.map.gate[t] == ANYONE) && !matches!(self.map.res[t], R_GOLD | R_STONE | R_BERRY)
        }));
        // A dock with most of its piles on dry land looks stranded.
        let afloat = |x: i32, y: i32| (0..size * size).filter(|i| { let (tx, ty) = (x + i % size, y + i / size); self.map.inside(tx, ty) && self.map.terrain[self.map.idx(tx, ty)] == WATER }).count() >= 5;
        let start = match k { Farm | LumberCamp | MiningCamp | Mill => 1, Dock => 3, _ => 6 };
        // Of two spots equally near, the one towards the middle of the map, or towns in one half would be laid out better than in the other.
        let (sx, sy) = (if cx * 2 < self.map.n { -1 } else { 1 }, if cy * 2 < self.map.n { -1 } else { 1 });
        let mut best: Option<(i32, i32, i32)> = None;
        for r in start..if k == Dock { 45 } else { 24 } {
            for i in 0..r * 8 {
                let (side, o) = (i / (r * 2), i % (r * 2) - r);
                let (dx, dy) = match side { 0 => (o, -r), 1 => (r, o), 2 => (-o, r), _ => (-r, -o) };
                let (x, y) = (cx + dx * sx, cy + dy * sy);
                if (if k == Dock { afloat(x, y) } else { clear(x, y) }) && self.can_place(p, k, x, y) {
                    let d = dx * dx + dy * dy;
                    if best.is_none_or(|b| d < b.0) { best = Some((d, x, y)) }
                }
            }
            if let Some(b) = best { return Some((b.1, b.2)) }
        }
        None
    }

    fn command_army(&mut self, p: u8, ai: &mut AiState, army: &[u32], home: (i32, i32), threat: Option<(i32, i32)>, threat_value: i32) {
        let me = p as usize;
        let go = |x: i32, y: i32, attack: bool| Act::Move { x, y, fx: 0, fy: 0, attack, width: 0 };
        let land: Vec<u32> = army.iter().copied().filter(|&i| !self.get(i).unwrap().kind.is_ship()).collect();
        let ships: Vec<u32> = army.iter().copied().filter(|&i| self.get(i).unwrap().kind.is_ship()).collect();
        let centre = |w: &World, v: &[u32]| {
            let (mut x, mut y, mut n) = (0i64, 0i64, 0i64);
            for e in v.iter().filter_map(|&i| w.get(i)) { x += e.x as i64; y += e.y as i64; n += 1 }
            if n == 0 { home } else { ((x / n) as i32, (y / n) as i32) }
        };

        // Scouting: idle scouts look at what nobody has seen yet.
        let team = self.players[me].team as usize;
        if ai.phase == Phase::Gather {
            if let Some(&s) = land.iter().find(|&&i| matches!(self.get(i).unwrap().kind, Scout)) {
                if self.get(s).unwrap().order == Order::Idle && threat.is_none() {
                    let (x, y) = self.unseen_spot(p, s, 0);
                    self.run(p, Command::Order { ids: vec![s], act: go(x, y, false), queued: false });
                }
            }
        }

        // Closest known enemy building, preferring the focus player if one is named.
        let focus = ai.plan.focus;
        let targets: Vec<(i32, i32, i32, u8)> = self.iter()
            .filter(|b| b.kind.is_building() && !b.kind.is_wall() && b.kind != Farm && self.hostile(p, b.owner) && b.seen >> team & 1 == 1)
            .map(|b| (dist(b.x - home.0, b.y - home.1) - if focus == b.owner + 1 { 60 * FP } else { 0 }, b.x, b.y, b.owner)).collect();
        // Without siege, soldiers die under a town center or castle for nothing: outlying buildings and their workers come first.
        let siege = self.count(p, Ram) + self.count(p, Mangonel) + self.count(p, Trebuchet) >= 2;
        let forts: Vec<(i32, i32)> = if siege || ai.level < 2 { vec![] } else {
            self.iter().filter(|b| matches!(b.kind, TownCenter | Castle | Tower) && self.hostile(p, b.owner) && b.seen >> team & 1 == 1).map(|b| (b.x, b.y)).collect()
        };
        let guarded = |x: i32, y: i32| if forts.iter().any(|f| dist(f.0 - x, f.1 - y) < 9 * FP) { 40 * FP } else { 0 };

        if !ships.is_empty() && self.tick % 100 < 20 {
            let free: Vec<u32> = ships.iter().copied().filter(|&i| self.get(i).unwrap().order == Order::Idle).collect();
            let sea = self.iter().filter(|e| self.hostile(p, e.owner) && (e.kind.is_ship() || e.kind == Dock) && (self.sees(p, e) || e.seen >> team & 1 == 1)).map(|e| (dist(e.x - home.0, e.y - home.1), e.x, e.y)).min();
            if let (Some((_, x, y)), true) = (sea, free.len() >= 3) { self.run(p, Command::Order { ids: free, act: go(x, y, true), queued: false }) }
        }

        let fighting: Vec<u32> = land.iter().copied().filter(|&i| self.get(i).unwrap().kind != Scout || self.players[me].age >= 2 || land.len() > 8).collect();
        let power = self.strength(fighting.iter().filter_map(|&i| self.get(i)));

        // Defence comes first; an attack already under way only turns back for a serious threat.
        if let Some((x, y)) = threat {
            let away = ai.phase == Phase::Assault && threat_value * 3 < power;
            if !away {
                ai.phase = Phase::Gather;
                ai.raid.clear();
                let ids: Vec<u32> = fighting.iter().copied().filter(|&i| { let e = self.get(i).unwrap(); e.target == 0 && !matches!(e.order, Order::Attack(_)) }).collect();
                if !ids.is_empty() && self.tick % 40 < 10 { self.send(p, &ids, go(x, y, true)) }
                // Too many raiders for the soldiers at hand: into shelter, where the villagers shoot back.
                if threat_value >= MOB && power < threat_value / 2 && !self.players[me].bell && self.tick > ai.bell + WORK {
                    self.run(p, Command::Bell(true));
                    ai.bell = self.tick;
                }
                // Outnumbered with no army: villagers by the town center lend a hand against a handful of raiders.
                if power < threat_value / 2 && threat_value < MOB && self.tick % 60 < 10 {
                    let enemy = self.iter().filter(|e| self.hostile(p, e.owner) && e.kind.is_military() && self.sees(p, e)).map(|e| (dist(e.x - x, e.y - y), e.id)).min();
                    let mut near: Vec<(i32, u32)> = self.iter().filter(|e| e.owner == p && e.kind == Villager && e.inside == 0).map(|e| (dist(e.x - x, e.y - y), e.id)).filter(|e| e.0 < 7 * FP).collect();
                    near.sort_unstable();
                    let ids: Vec<u32> = near.iter().take(8).map(|n| n.1).collect();
                    if let (Some((_, foe)), true) = (enemy, ids.len() >= 4) { self.run(p, Command::Order { ids, act: Act::Target(foe), queued: false }) }
                }
                return;
            }
        }

        match ai.phase {
            Phase::Gather => {
                // Early raid: a few fast or cheap soldiers in capture mode go after villagers.
                let pl = &self.players[me];
                ai.raid.retain(|&i| self.get(i).is_some_and(|e| e.owner == p));
                if ai.level > 1 && pl.age <= 2 && ai.raid.is_empty() && pl.cap - pl.pop >= 3 && self.tick > ai.since + 1600 && fighting.len() >= 5 {
                    let prey = self.iter().filter(|e| e.kind == Villager && e.inside == 0 && self.hostile(p, e.owner) && self.vis[team][self.map.tile_at(e.x, e.y)] > 0).map(|e| (dist(e.x - home.0, e.y - home.1), e.x, e.y)).min()
                        .or_else(|| targets.iter().map(|t| (t.0, t.1, t.2)).min());
                    if let Some((_, x, y)) = prey {
                        let ids: Vec<u32> = fighting.iter().copied().filter(|&i| self.stat(self.get(i).unwrap()).range == 0).take(5).collect();
                        if ids.len() >= 3 {
                            self.run(p, Command::Order { ids: ids.clone(), act: Act::Capture(true), queued: false });
                            self.run(p, Command::Order { ids: ids.clone(), act: go(x, y, true), queued: false });
                            ai.raid = ids;
                            ai.since = self.tick;
                        }
                    }
                }
                if !ai.raid.is_empty() && self.tick > ai.since + 900 {
                    self.run(p, Command::Order { ids: std::mem::take(&mut ai.raid), act: go(home.0, home.1, false), queued: false });
                    ai.since = self.tick;
                }
                // Muster on the enemy's side of the base.
                let c = self.map.n * FP / 2;
                let l = dist(c - home.0, c - home.1).max(1);
                let post = (home.0 + ((c - home.0) as i64 * 9 * FP as i64 / l as i64) as i32, home.1 + ((c - home.1) as i64 * 9 * FP as i64 / l as i64) as i32);
                let stray: Vec<u32> = fighting.iter().copied().filter(|&i| { let e = self.get(i).unwrap(); !ai.raid.contains(&i) && e.kind != Scout && e.order == Order::Idle && dist(e.x - post.0, e.y - post.1) > 7 * FP }).collect();
                if !stray.is_empty() && self.tick % 80 < 10 { self.send(p, &stray, go(post.0, post.1, true)) }

                // Attack once we outweigh what we have seen of them.
                let foe: i32 = ai.seen.iter().enumerate().map(|(i, n)| n * value(&BASE[i].cost) / 16).sum();
                let eager = if ai.plan.aggression > 0 { 150 - ai.plan.aggression as i32 } else { 100 };
                let least = [700, 900, 2600, 5000][self.players[me].age as usize] * [120, 100, 90][ai.level as usize - 1] / 100;
                let full = self.players[me].pop >= self.pop_limit * 9 / 10;
                let need = (foe * ai.caution / 100).max(least) * eager / 100 * if ai.plan.defend { 3 } else { 2 } / 2;
                if (power > need || (full && power > least)) && fighting.len() >= 8 {
                    if let Some((_, x, y)) = targets.iter().map(|t| (t.0 + guarded(t.1, t.2), t.1, t.2)).min() { self.launch(p, ai, &fighting, (x, y)) } else {
                        // Nothing left that we know of: search the map in small parties.
                        let idle: Vec<u32> = fighting.iter().copied().filter(|&i| self.get(i).unwrap().order == Order::Idle).collect();
                        for (i, party) in idle.chunks(12).enumerate() {
                            if self.tick % 200 >= 10 { break }
                            let (x, y) = self.unseen_spot(p, party[0], i as u32);
                            self.run(p, Command::Order { ids: party.to_vec(), act: go(x, y, true), queued: false });
                        }
                    }
                }
            }
            Phase::Approach => {
                let mut ready = true;
                for (i, g) in ai.prongs.iter_mut().enumerate() {
                    g.retain(|&u| self.get(u).is_some_and(|e| e.owner == p));
                    if g.is_empty() { continue }
                    let c = centre(self, g);
                    ready &= dist(c.0 - ai.stage[i].0, c.1 - ai.stage[i].1) < 6 * FP;
                }
                // Both arms strike together, from different sides.
                if ready || self.tick > ai.since + 1500 {
                    ai.phase = Phase::Assault;
                    ai.since = self.tick;
                    for g in ai.prongs.clone() { self.send(p, &g, go(ai.target.0, ai.target.1, true)) }
                }
            }
            Phase::Assault => {
                let force: Vec<u32> = ai.prongs.concat().into_iter().filter(|&u| self.get(u).is_some_and(|e| e.owner == p)).collect();
                let c = centre(self, &force);
                let ours = self.strength(force.iter().filter_map(|&i| self.get(i)));
                let theirs = self.strength(self.iter().filter(|e| self.hostile(p, e.owner) && e.kind.is_military() && self.sees(p, e) && dist(e.x - c.0, e.y - c.1) < 14 * FP));
                let (won, lost) = (self.players[me].killed - ai.killed_mark, self.players[me].lost - ai.lost_mark);
                if force.len() < 4 || ours * 5 < theirs * 2 {
                    // Learn from the result: come back stronger after a defeat, sooner after a win.
                    ai.caution = if won < lost { (ai.caution + 25).min(220) } else { (ai.caution - 15).max(70) };
                    ai.phase = Phase::Gather;
                    ai.since = self.tick;
                    if !force.is_empty() { self.send(p, &force, go(home.0, home.1, false)) }
                    return;
                }
                if self.tick % 60 < 10 {
                    let next = targets.iter().map(|t| (dist(t.1 - c.0, t.2 - c.1) + guarded(t.1, t.2), t.1, t.2)).min();
                    let idle: Vec<u32> = force.iter().copied().filter(|&i| { let e = self.get(i).unwrap(); e.order == Order::Idle && e.target == 0 }).collect();
                    match next {
                        Some((_, x, y)) => if !idle.is_empty() { ai.target = (x, y); self.send(p, &idle, go(x, y, true)) },
                        None => ai.phase = Phase::Gather,
                    }
                    // Fresh troops join the push.
                    let extra: Vec<u32> = fighting.iter().copied().filter(|i| !force.contains(i) && self.get(*i).unwrap().order == Order::Idle).collect();
                    if extra.len() >= 8 {
                        ai.prongs[0].extend(&extra);
                        self.send(p, &extra, go(ai.target.0, ai.target.1, true));
                    }
                }
            }
        }
    }

    /// One order for an army of any size; a single command reaches at most `MAX_IDS` units.
    fn send(&mut self, p: u8, ids: &[u32], act: Act) {
        for ids in ids.chunks(MAX_IDS) { self.run(p, Command::Order { ids: ids.to_vec(), act, queued: false }) }
    }

    /// A place to look at next: close to the unit, unexplored if possible, otherwise at least out of sight.
    fn unseen_spot(&self, p: u8, unit: u32, salt: u32) -> (i32, i32) {
        let (n, e) = (self.map.n, self.get(unit).unwrap());
        let vis = &self.vis[self.players[p as usize].team as usize];
        (0..24u32).map(|i| {
            let mut r = Rng::new((self.tick + i * 977 + p as u32 * 31 + salt * 7919) as u64);
            let (x, y) = (r.below(n), r.below(n));
            (dist(x * FP - e.x, y * FP - e.y) + vis[self.map.idx(x, y)] as i32 * 60 * FP, x * FP, y * FP)
        }).min().map(|b| (b.1, b.2)).unwrap()
    }

    /// Splits the army and sends each half to its own flank of the target.
    fn launch(&mut self, p: u8, ai: &mut AiState, force: &[u32], target: (i32, i32)) {
        let c = self.get(force[0]).map(|e| (e.x, e.y)).unwrap();
        let (dx, dy) = (c.0 - target.0, c.1 - target.1);
        let from = (0..32).max_by_key(|&k| cos32(k) as i64 * dx as i64 + sin32(k) as i64 * dy as i64).unwrap();
        let lim = self.map.n * FP - FP;
        let team = self.players[p as usize].team;
        // Along each flank, take the highest ground on offer, and the nearest where it is level.
        let flank = |w: &World, turns: [i32; 3]| turns.iter().map(|t| {
            let k = from + t;
            let (x, y) = w.nearest_open((target.0 + 17 * cos32(k)).clamp(FP, lim), (target.1 + 17 * sin32(k)).clamp(FP, lim), team);
            (w.height_at(x, y), -dist(x - c.0, y - c.1), x, y)
        }).max().map(|b| (b.2, b.3)).unwrap();
        let split = force.len() >= 16 && ai.level > 1;
        let mut by_kind = force.to_vec();
        by_kind.sort_by_key(|&i| self.get(i).map(|e| e.kind));
        ai.prongs = [vec![], vec![]];
        for (i, u) in by_kind.into_iter().enumerate() { ai.prongs[if split { i % 2 } else { 0 }].push(u) }
        ai.stage = if split { [flank(self, [5, 6, 7]), flank(self, [-5, -6, -7])] } else { [flank(self, [-2, 0, 2]); 2] };
        for i in 0..2 {
            let (x, y) = ai.stage[i];
            let act = Act::Move { x, y, fx: target.0 - x, fy: target.1 - y, attack: true, width: 0 };
            self.send(p, &ai.prongs[i], act);
        }
        ai.target = target;
        ai.phase = Phase::Approach;
        ai.since = self.tick;
        ai.lost_mark = self.players[p as usize].lost;
        ai.killed_mark = self.players[p as usize].killed;
    }
}
