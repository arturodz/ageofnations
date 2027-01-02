//! The computer player's town: hands to work, buildings, technologies and recruits.
use crate::{ai::*, command::*, data::*, forecast::*, map::*, plan::*, purse::upkeep, ring::Ring, world::*};
use Kind::*;

impl World {
    pub(crate) fn run_town(&mut self, p: u8, ai: &mut AiState, t: &Town) {
        let me = p as usize;
        // Whoever works across the water or is on the way there has no part in what is done at home.
        let ground = self.land(t.home);
        let here: Vec<Man> = t.men.iter().copied().filter(|m| m.land == ground && !ai.sea.takes(m.id)).collect();
        let level = ai.level as usize - 1;
        let (age, limit) = (self.players[me].age, if self.exile(p) { self.players[me].eco.refuge } else { self.pop_limit });
        let (sites, men, home, n_vil) = (&t.sites, &here, t.home, t.villagers);
        let manner = ai.course.manner();
        let calm = t.threat.is_empty();

        let goal = [[18, 26, 45, 60], [23, 40, 75, 100], [26, 60, 110, 130]][level][age as usize].min(limit * 45 / 100);
        let goal = goal * (100 + (ai.plan.economy as i32 - 50) * (ai.plan.economy > 0) as i32 / 2) / 100;
        // Weaker players also grow more slowly, in villagers per ten minutes.
        let goal = goal.min(6 + (self.tick / 100) as i32 * [17, 24, 99][level] / 120);
        let ready = manner.ready.get(age as usize).map_or(999, |r| r * [80, 95, 100][level] / 100);
        let up_cost = if age < 3 { self.players[me].price(age as usize) } else { [0; 4] };
        let saving = age < 3 && n_vil >= ready && self.age_buildings(p) >= 2 && (0..3).all(|i| !self.players[me].pending.has(i)) && calm;
        if saving {
            if let Some(tc) = sites.iter().find(|s| s.kind == TownCenter && s.done && s.queue == 0) { self.run(p, Command::Research { at: tc.id, tech: age }) }
        }
        // The next age comes out of the stockpile, so its price is never traded away or outweighed by other needs.
        let keep = if n_vil >= ready * 9 / 10 { up_cost } else { [0; 4] };
        // More town centers come before more soldiers, unless there is no stone to build one with.
        let centre = self.players[me].stats[TownCenter as usize].cost;
        let expand = t.any(TownCenter) == 0 || age >= 2 && t.any(TownCenter) < manner.centres.min([1, 2, 9][level]);
        let first = if saving { up_cost } else if expand && calm && self.players[me].res[STONE] >= centre[STONE] { centre } else { [0; 4] };
        // What something does not cost cannot hold it up.
        let spare = |w: &World, c: &Cost, held: &Cost| (0..4).all(|r| c[r] == 0 || w.players[me].res[r] >= c[r] + held[r] + first[r]);
        let none = [0; 4];

        // With the enemy at the door and nobody to meet him, food is for soldiers.
        let pressed = n_vil > 12 && t.threat.iter().map(|e| self.price(e)).sum::<i32>() > ai.worth;
        for tc in sites.iter().filter(|s| matches!(s.kind, TownCenter | Camp) && s.done && s.queue == 0) {
            if n_vil < goal && !pressed { self.run(p, Command::Train { at: tc.id, kind: Villager, n: 1 }) }
        }
        // With no bed left, whoever is worth less than the soldier the store could pay for stands in his way.
        ai.heir = if self.players[me].pop < self.pop_limit { 0 } else {
            let pl = &self.players[me];
            let can = |k: Kind| makers(k).any(|b| t.has(b) > 0) && (0..4).all(|r| pl.res[r] >= pl.stats[k as usize].cost[r] * 5);
            ai.levy.iter().filter(|k| can(**k)).map(|k| value(&pl.stats[*k as usize].cost)).max().unwrap_or(0)
        };
        if ai.heir > 0 && calm && self.due(ai, 200) {
            let mut extra: Vec<(bool, u32)> = men.iter().map(|m| (m.order != Order::Idle, m.id)).collect();
            extra.sort_unstable();
            extra.truncate((n_vil - goal).clamp(0, 5) as usize);
            ai.leavers.extend(t.boats.iter().copied().take(5).chain(extra.into_iter().map(|m| m.1)));
        }
        // An army that has to cross needs its ships more than hands without work.
        if self.players[me].pop >= self.pop_limit && ai.host.berths > 0 && t.ferries.len() < 4 && self.due(ai, 200) {
            let weak = t.army.iter().filter(|e| e.order == Order::Idle && !e.kind.is_ship()).min_by_key(|e| (self.price(e), e.id)).map(|e| e.id);
            ai.leavers.extend(men.iter().filter(|m| m.order == Order::Idle).map(|m| m.id).chain(t.boats.iter().copied()).chain(weak).take(1))
        }
        // Villagers never wait for the price of a soldier.
        let brood = if n_vil < goal && !pressed { 50 * t.has(TownCenter) } else { 0 };

        // --- Work ---
        let mut on = [0; 4];
        let mut idle = vec![];
        let mut builders = 0;
        for m in men {
            match m.order {
                Order::Gather { r, .. } => on[stock_of(r)] += 1,
                // Nothing left to slaughter and nothing coming.
                Order::Butcher(a) if self.get(a).is_none() && t.herd * 3 < 5 * t.any(Pasture).max(1) && self.tick % 100 < 20 => idle.push(m),
                Order::Farm(_) | Order::Butcher(_) => on[FOOD] += 1,
                Order::Idle => idle.push(m),
                Order::Build(_) => builders += 1,
                _ => {}
            }
        }
        for m in t.men.iter().filter(|m| m.land != ground) { if let Order::Gather { r, .. } = m.order { on[stock_of(r)] += 1 } }
        self.work_abroad(p, ai, t, &mut on, expand && calm);
        // What comes first: villagers, the next age, a town center or castle, and the technology we save for.
        let young = if n_vil < goal && !pressed { (t.has(TownCenter) * 7).min(goal - n_vil) } else { 0 };
        let soon = if n_vil >= ready * 6 / 10 { up_cost } else { none };
        let fort = if age >= 2 && t.any(Castle) == 0 { self.players[me].stats[Castle as usize].cost } else { none };
        let house = if ai.full { [0, 350, 0, 0] } else if age > 0 { [0, 150, 0, 0] } else { [0, 60, 0, 0] };
        let hall = if expand && age >= 2 { centre } else { none };
        let want = self.appraise(p, ai, upkeep(young, &[soon, fort, house, hall, ai.save]), &on, t);
        if t.has(Market) > 0 && self.tick % 40 < 10 {
            let fee = self.players[me].eco.fee;
            for r in [FOOD, WOOD, STONE] {
                let (have, gold) = (self.players[me].res[r] - keep[r], self.players[me].res[GOLD] - keep[GOLD]);
                let (pay, get, bid) = (self.market.buy_cost(r, fee), self.market.sell_gain(r, fee), ai.bid(r));
                // A tenth to spare, or goods would go to and fro.
                if bid * 10 > pay * 11 && gold >= pay + 50 { self.run(p, Command::Buy(r as u8)) }
                else if get * 10 > bid * 11 && have + on[r] * self.yields(p)[r] >= 100 + ai.need[r] { self.run(p, Command::Sell(r as u8)) }
            }
        }
        let total: i32 = want.iter().sum();
        // Move a few hands when the balance is off.
        if idle.is_empty() && self.tick % 100 < 10 {
            let gap = |r: usize| want[r] * n_vil / total.max(1) - on[r];
            let (hi, lo) = ((0..4).max_by_key(|&r| gap(r)).unwrap(), (0..4).min_by_key(|&r| gap(r)).unwrap());
            if gap(hi) >= 3 && gap(lo) <= -3 {
                idle.extend(men.iter().filter(|m| match m.order { Order::Gather { r, .. } => stock_of(r) == lo, Order::Farm(_) => lo == FOOD, _ => false }).take((gap(hi).min(-gap(lo)) / 3).max(3) as usize));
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
            let free = self.within(at, team);
            let find = |w: &World, from: usize, k: u8, rad: i32| w.places(from, k, rad, team, m.id, 1, |t, post| w.vis[team as usize][t] > 0 && free[post]).first().map(|p| p.0);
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
                        // Whatever brings in the most, the way to the next store included.
                        let best = self.meals(p, m, home, sites, men, t).into_iter().max_by_key(|o| o.0);
                        farms_wanted |= best.as_ref().is_none_or(|o| o.3);
                        best.map(|(_, act, n, _)| {
                            if n > 1 {
                                let Act::Target(a) = act else { unreachable!() };
                                let at = self.get(a).map_or(home, |a| (a.x, a.y));
                                let mut crew: Vec<(i32, u32)> = men.iter().filter(|o| o.id != m.id && self.feeds(o)).map(|o| (dist(o.x - at.0, o.y - at.1), o.id)).collect();
                                crew.sort_unstable();
                                self.run(p, Command::Order { ids: crew.into_iter().take(n as usize - 1).map(|c| c.1).collect(), act: act.clone(), queued: false });
                            }
                            act
                        })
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
        for &b in &t.boats {
            let e = self.get(b).unwrap();
            if let Some(t) = self.find_res(self.map.tile_at(e.x, e.y), R_FISH, 40, SHIP_DOM, b) { self.run(p, Command::Order { ids: vec![b], act: Act::Gather(t as u32), queued: false }) }
        }

        // Core military and age-up buildings must not be starved of wood by the wall ring or surplus farms.
        let urgent = n_vil >= 14 && t.any(Barracks) == 0 || age == 1 && self.age_buildings(p) < 2;
        // A wall once the town can spare the hands, before the rest of the wood is spoken for; later passes mend it.
        if !urgent && ai.level > 1 && age >= 1 && n_vil >= if ai.ring.begun() { 15 } else { 28 } && calm && self.tick % 60 < 10 && (spare(self, &[0, 60, 0, 0], &none) || ai.ring.begun() && self.players[me].res[WOOD] >= 15) { self.wall_town(p, &mut ai.ring, home, men) }

        // --- Construction ---
        let (pop, cap) = (self.players[me].pop, self.players[me].cap);
        let pending = sites.iter().filter(|s| !s.done && !s.kind.is_wall()).count() as i32;
        let room = 5 + n_vil / 12 + sites.iter().filter(|s| !trains(s.kind).is_empty()).count() as i32 * 2;
        let homes = sites.iter().filter(|s| s.kind == House && !s.done).count() as i32;
        let mut wish: Vec<(Kind, (i32, i32), usize)> = vec![];
        if cap < limit && cap + homes * 5 - pop < room && homes < 1 + n_vil / 25 { wish.push((House, home, 1)) }
        // Drop-off points next to the resource that needs one.
        for (k, camp, share) in [(R_TREE, LumberCamp, WOOD), (R_GOLD, MiningCamp, GOLD), (R_STONE, MiningCamp, STONE), (R_BERRY, Mill, FOOD)] {
            if on[share] < 2 && !(camp == Mill && self.tick > 1500 && t.any(Mill) == 0) { continue }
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
        if t.any(Mill) == 0 && self.tick > 2400 { wish.push((Mill, home, 1)) }
        let outpost = |k: Kind| sites.iter().find(|s| s.kind == k && s.land == ground).map_or(home, |s| (s.x, s.y));
        let farms = t.any(Farm);
        // Hands that find nothing left to cut or mine go to the fields.
        let total = want[FOOD] + pick[WOOD] + pick[GOLD] + pick[STONE];
        let wild = men.iter().filter(|m| match m.order { Order::Gather { r, .. } => r == R_BERRY, Order::Butcher(a) => self.get(a).is_some_and(|a| a.owner == NOBODY), _ => false }).count() as i32;
        let farm_goal = want[FOOD] * n_vil / total.max(1) - wild - if t.any(Pasture) > 0 { 5 * t.any(Pasture) } else { 0 };
        if !(urgent && self.players[me].res[FOOD] >= 300) && (farms_wanted || self.players[me].res[FOOD] < 300 && age > 0) && farms < farm_goal && sites.iter().filter(|s| s.kind == Farm && !s.done).count() < 4 { wish.push((Farm, if self.players[me].eco.manor > 0 { outpost(Mill) } else { home }, 1)) }
        // Where the next soldiers come from.
        let mut yards: Vec<Kind> = vec![];
        for k in &ai.levy { let b = maker(*k); if !yards.contains(&b) { yards.push(b) } }
        if n_vil >= 14 && t.any(Barracks) == 0 { wish.push((Barracks, home, 2)) }
        if ai.wet >= 5 && n_vil >= 16 && t.any(Dock) < if ai.course == Plan::Naval && age > 0 { 2 } else { 1 } && self.tick % 200 < 10 { wish.push((Dock, home, 2)) }
        if age >= 1 {
            if t.any(Pasture) < age as i32 / 2 && n_vil > 20 { wish.push((Pasture, home, 2)) }
            if let Some(k) = yards.iter().find(|&&k| t.any(k) == 0 && BASE[k as usize].age <= age) { wish.push((*k, home, 2)) }
            for k in [Blacksmith, Market] { if t.any(k) == 0 { wish.push((k, home, 2)) } }
            let towers = manner.towers + if ai.plan.defend { 2 } else { 0 };
            // Whichever tower or small castle shoots most for its price.
            let stats = &self.players[me].stats;
            let fire = |k: Kind| { let s = &stats[k as usize]; s.atk * s.arrows * 1000 / s.reload.max(1) * 100 / ai.feels(&s.cost).max(1) };
            let best = [Tower, BombardTower, Stronghold].into_iter().filter(|&k| civ_has(self.players[me].civ, k) && !self.early(p, k)).max_by_key(|&k| fire(k)).unwrap_or(Tower);
            let have = t.any(Tower) + t.any(BombardTower) + t.any(Stronghold);
            if n_vil > 32 && have < towers * age as i32 { wish.push((best, outpost(if have % 2 == 0 { MiningCamp } else { LumberCamp }), 2)) }
            if calm { wish.extend(self.unguarded(p, t, best).into_iter().map(|at| (best, at, 2))) }
        }
        if expand && age < 2 { wish.push((TownCenter, home, 4)) }
        if age >= 2 {
            if expand { wish.push((TownCenter, outpost(LumberCamp), 4)) }
            if t.any(Castle) < 1 + (age as i32 - 2) { wish.push((Castle, home, 5)) }
            if n_vil > 40 && calm && self.due(ai, 400) { if let Some(at) = self.envoy(p, ai) { wish.push((Embassy, at, 2)) } }
            if t.any(Monastery) == 0 && n_vil > if self.lying(p).next().is_some() { 35 } else { 50 } { wish.push((Monastery, home, 2)) }
            // A university when its lessons are worth more than they and the house cost, or when the next age asks for one more building.
            if t.any(University) == 0 && calm && self.due(ai, 200) {
                let gain: i32 = (3..TECHS.len()).filter(|&i| TECHS[i].at == University && self.can_research(p, i)).map(|i| (self.gain(p, ai, i, &on) - ai.feels(&self.players[me].price(i))).max(0)).sum();
                if gain > ai.feels(&self.players[me].stats[University as usize].cost) || age == 2 && self.age_buildings(p) < 2 { wish.push((University, home, 2)) }
            }
            let may = |k: Kind| civ_has(self.players[me].civ, k) && !self.early(p, k);
            if may(Caravanserai) && t.any(Caravanserai) == 0 && n_vil > 40 { wish.push((Caravanserai, outpost(Market), 2)) }
            // Late, when seams run out and villagers would only be raided.
            if may(TradingPost) && n_vil >= goal * 8 / 10 && (t.any(TradingPost) + 1) * POST_POP * 5 < limit { wish.push((TradingPost, home, 3)) }
        }
        // Whoever can afford a Wonder without missing it, and need not fear for it, has won in the time it stands.
        if age == 3 && calm && t.any(Wonder) == 0 && self.lead(p) >= 90 { wish.insert(0, (Wonder, home, n_vil as usize / 4)) }
        // More production when there is more to spend than it can use.
        if age >= 1 && ai.full && pop < limit * 9 / 10 { for k in yards.iter().take(2) { if *k != Castle && t.any(*k) < [1, 2, 5, 9][age as usize] { wish.push((*k, home, 2)) } } }
        // Where there is no room at home, those who live across the water build there.
        let mut abroad: Vec<&Man> = t.men.iter().filter(|m| m.land != ground && !ai.sea.takes(m.id)).collect();
        abroad.sort_by_key(|m| (m.land, m.id));
        abroad.dedup_by_key(|m| m.land);
        let mut placed = 0;
        for (k, at, hands) in wish {
            if placed >= 2 || pending + placed >= 3 + n_vil / 10 || builders > n_vil / 3 { break }
            if self.early(p, k) { continue }
            let cost = self.players[me].stats[k as usize].cost;
            if !(if matches!(k, House | Farm | LumberCamp | MiningCamp | Mill) || k == TownCenter && !saving { (0..4).all(|r| self.players[me].res[r] >= cost[r]) } else { spare(self, &cost, &none) }) { continue }
            let camp = matches!(k, Farm | LumberCamp | MiningCamp | Mill);
            let over = self.land(at);
            let site = if over == ground { self.find_site(p, k, at, home, &ai.ring).map(|s| (ground, s)) } else { None };
            let Some((land, (x, y))) = site.or_else(|| abroad.iter().filter(|m| if over == ground { !camp } else { m.land == over }).find_map(|m| Some((m.land, self.find_site(p, k, if over == ground { (m.x, m.y) } else { at }, (m.x, m.y), &ai.ring)?)))) else { continue };
            let (cx, cy) = (x * FP, y * FP);
            // A camp that ends up away from its resource would only call for another one.
            if matches!(k, LumberCamp | MiningCamp) && dist(cx + FP - at.0, cy + FP - at.1) > 6 * FP { continue }
            let mut near: Vec<(i32, u32)> = if land == ground { men } else { &t.men }.iter().filter(|m| m.land == land && !ai.sea.takes(m.id) && !matches!(m.order, Order::Build(_))).map(|m| (dist(m.x - cx, m.y - cy), m.id)).collect();
            near.sort_unstable();
            let ids: Vec<u32> = near.iter().take(hands).map(|n| n.1).collect();
            if ids.is_empty() { break }
            self.run(p, Command::Place { ids, kind: k, x, y, queued: false });
            placed += 1;
        }
        // Someone must finish abandoned sites and mend what was damaged.
        if self.tick % 60 < 10 {
            if let Some(s) = sites.iter().filter(|s| s.done || !s.kind.is_wall()).find(|s| if s.done { calm && self.get(s.id).is_some_and(|b| b.hp < self.stat(b).hp * 3 / 4) } else { !t.men.iter().any(|m| m.order == Order::Build(s.id)) } && t.men.iter().any(|m| m.land == s.land)) {
                if let Some((_, id)) = t.men.iter().filter(|m| m.land == s.land && !ai.sea.takes(m.id) && !matches!(m.order, Order::Build(_))).map(|m| (dist(m.x - s.x, m.y - s.y), m.id)).min() {
                    self.run(p, Command::Order { ids: vec![id], act: Act::Target(s.id), queued: false });
                }
            }
        }

        // --- Research ---
        // Where soldiers are trained the queue is never empty, so there upgrades wait behind them, one at a time.
        let turn = |s: &Site| s.done && s.queue < if matches!(s.kind, TownCenter | Barracks | ArcheryRange | Stable | SiegeWorkshop | Castle | Stronghold) { 5 } else { 1 } && !s.learns;
        let mut save = [0; 4];
        if age > 0 && self.due(ai, 200) {
            for s in sites.iter().filter(|s| s.kind == MiningCamp && turn(s)) {
                if self.deep_seams(s.id).len() >= 3 && spare(self, &DEEP_COST, &none) { self.run(p, Command::DeepMine { at: s.id }) }
            }
            let mut options = vec![];
            for (i, tech) in TECHS.iter().enumerate().skip(3) {
                let Some(s) = sites.iter().find(|s| s.kind == tech.at && turn(s)) else { continue };
                if !self.can_research(p, i) { continue }
                // What it brings for every hundred it costs. That it holds up the villagers behind it in a town center is left out:
                // charged for, it brought more villagers and fewer victories.
                let fee = self.players[me].price(i);
                let v = self.gain(p, ai, i, &on) * 100 / ai.feels(&fee).max(1);
                // With money to burn even a small gain is worth having.
                if v > 100 || spare(self, &fee.map(|c| c * 8), &none) { options.push((v.min(900), (i, s.id))) }
            }
            // The best goes first even if it has to wait a little; the runners-up only if there is plenty.
            while !options.is_empty() {
                let list = options.iter().enumerate().map(|(n, o)| (o.0, n)).collect();
                let (v, (i, at)) = options.swap_remove(self.choose(ai.level, 200, list).unwrap());
                let fee = self.players[me].price(i);
                let held = std::array::from_fn(|r| save[r] + if r == FOOD { brood } else { 0 });
                if spare(self, &fee, &held) { self.run(p, Command::Research { at, tech: i as u8 }) } else if save == [0; 4] && v > 200 && calm { save = fee }
            }
            ai.save = save;
        }
        if !calm { ai.save = [0; 4] }
        let save = ai.save;

        // --- Training ---
        // A cart has to earn its price twice over in the next ten minutes.
        let carts = if ai.course == Plan::Trade { n_vil / 5 } else { n_vil / 10 };
        if age >= 1 && calm && self.due(ai, 200) && (t.carts.len() as i32) < carts {
            let price = self.players[me].stats[TradeCart as usize].cost;
            let from = sites.iter().find(|s| s.kind == Market && s.done && s.queue < 2 && self.get(s.id).is_some_and(|m| self.traffic(p, m, Market) * ai.prices[GOLD] / 1600 > ai.feels(&price) * 2));
            if let Some(m) = from.filter(|_| spare(self, &price, &none)) { self.run(p, Command::Train { at: m.id, kind: TradeCart, n: 1 }) }
        }
        let held = std::array::from_fn(|r| save[r] + if r == FOOD { brood } else { 0 });
        let spare = |w: &World, c: &Cost| spare(w, c, &held);
        let ships: i32 = warships().map(|k| ai.seen[k as usize]).sum();
        let guard = manner.guard[age as usize].min(limit) * [50, 75, 100][level] / 100 * if calm && self.rush(p, |_, _| true) == 0 { 1 } else { 3 };
        // Nor do we stay weaker than what they have shown.
        let shown = ai.foe.iter().map(|&f| AiState::remembered(f, self.tick)).max().unwrap_or(0);
        // The best soldiers first. If one can be paid within the minute, those after it must leave its price alone, or the cheap
        // ones would eat the food for the good ones for ever.
        let make = self.yields(p);
        let mut ranks: Vec<(Kind, Cost)> = vec![];
        let mut kept = none;
        for &k in &ai.levy {
            if ranks.iter().any(|r| r.0 == k) { continue }
            ranks.push((k, kept));
            let c = self.players[me].stats[k as usize].cost;
            let soon = (0..4).all(|r| self.players[me].res[r] - held[r] - first[r] + on[r] * make[r] >= c[r] + kept[r]);
            if soon && makers(k).any(|b| t.has(b) > 0) { for r in 0..4 { kept[r] += c[r] } }
        }
        let climbs = t.has(SiegeWorkshop) > 0 && self.due(ai, 200) && self.climbs(p, ai, t);
        let blasts = if self.due(ai, 100) { self.blasts(p, ai, t, Castle) } else { None };
        for s in sites.iter().filter(|s| s.done && s.queue < 2) {
            let stats = &self.players[me].stats;
            let price = |k: Kind| stats[k as usize].cost;
            let order = match s.kind {
                Dock => {
                    let fleet: i32 = warships().map(|k| self.count(p, k)).sum();
                    let (seats, carry) = (t.ferries.len() * (crate::garrison::room(Transport) + self.players[me].stats[Transport as usize].hold as usize), t.ferries.len() as i32);
                    let boats = self.count(p, FishingShip);
                    if t.boats.is_empty() && boats < if ai.course == Plan::Naval { 8 } else { 5 } { Some((FishingShip, 1)) }
                    // An army that has to cross comes in time with what escorts it.
                    else if seats < ai.host.berths && carry <= fleet + 2 { Some((Transport, 1)) }
                    // So do those who go to work elsewhere.
                    else if ai.sea.wants && s.queue == 0 { Some((Transport, 1)) }
                    // More water holds more fish.
                    else if t.boats.is_empty() && boats < ai.wet / 5 { Some((FishingShip, 1)) }
                    else if age >= 1 && fleet < manner.fleet * age as i32 + ai.wet / 10 * age as i32 / 2 + ships / 12 + ai.plan.navy as i32 / 8 { Some((self.warship(p, ai), 1)) }
                    else { (seats < ai.host.berths).then_some((Transport, 1)) }
                }
                Monastery => (self.count(p, Monk) < 2 + age as i32 && spare(self, &[0, 0, 200, 0])).then_some((Monk, 1)),
                SiegeWorkshop if climbs => Some((SiegeTower, 1)),
                Castle if blasts.is_some() => blasts.map(|k| (k, 1)),
                // Economy first: a small guard early, everything once established.
                _ if t.army.len() as i32 >= guard && ai.worth >= shown && n_vil < goal * 9 / 10 => None,
                _ => {
                    let first = ranks.iter().copied().find(|(k, held)| trains(s.kind).contains(k) && spare(self, &std::array::from_fn(|r| if price(*k)[r] > 0 { price(*k)[r] + held[r] } else { 0 }))).map(|r| r.0);
                    // With money to burn whatever this building can make to last is better than nothing: most for what is worth least to us.
                    let any = || trains(s.kind).iter().copied().filter(|&k| k.is_military() && stats[k as usize].atk > 0 && !stats[k as usize].once && !crate::host::fleet(k) && civ_has(self.players[me].civ, k) && !self.early(p, k) && spare(self, &price(k).map(|c| c * 8))).max_by_key(|&k| value(&price(k)) * 100 / ai.feels(&price(k)).max(1));
                    first.or_else(any).map(|k| (k, if spare(self, &price(k).map(|c| c * 4)) { 3 } else { 1 }))
                }
            };
            if let Some((kind, n)) = order { if spare(self, &price(kind)) { self.run(p, Command::Train { at: s.id, kind, n }) } }
        }
    }

    /// Nomads found their town together, where most of them are.
    pub(crate) fn settle(&mut self, p: u8, t: &Town) {
        let pl = &self.players[p as usize];
        if (0..4).any(|r| pl.res[r] < pl.stats[TownCenter as usize].cost[r]) { return self.fall(p) }
        let n = t.men.len().max(1) as i32;
        let at = t.men.iter().fold((0, 0), |a, m| (a.0 + m.x / n, a.1 + m.y / n));
        let Some((x, y)) = self.find_site(p, TownCenter, at, at, &Ring::default()) else { return };
        self.run(p, Command::Place { ids: t.men.iter().map(|m| m.id).collect(), kind: TownCenter, x, y, queued: false });
    }

    /// Nearest valid spot around a point, for somebody who stands at `from`, that leaves a lane free on every side, however far out if the town is full.
    pub(crate) fn find_site(&self, p: u8, k: Kind, at: (i32, i32), from: (i32, i32), ring: &Ring) -> Option<(i32, i32)> {
        let size = BASE[k as usize].size;
        let (cx, cy) = (at.0 / FP - size / 2, at.1 / FP - size / 2);
        let (land, free) = (self.land(from), if k == Dock { vec![] } else { self.roam(p, from) });
        let clear = |x: i32, y: i32| (y - 1..=y + size).all(|ty| (x - 1..=x + size).all(|tx| {
            if !self.map.inside(tx, ty) { return false }
            let t = self.map.idx(tx, ty);
            // One tile of it may lie next to the wall, none on its line.
            let edge = tx < x || ty < y || tx == x + size || ty == y + size;
            (edge || !ring.keeps(t)) && (self.map.occ[t] == 0 || self.map.gate[t] == ANYONE) && !matches!(self.map.res[t], R_GOLD | R_STONE | R_BERRY)
        }));
        // A dock with most of its piles on dry land looks stranded.
        let afloat = |x: i32, y: i32| (0..size * size).filter(|i| { let (tx, ty) = (x + i % size, y + i / size); self.map.inside(tx, ty) && self.map.terrain[self.map.idx(tx, ty)] == WATER }).count() >= 5;
        let start = match k { Farm | LumberCamp | MiningCamp | Mill => 1, Dock => 3, _ => 6 };
        // Of two spots equally near, the one towards the middle of the map, or towns in one half would be laid out better than in the other.
        let (sx, sy) = (if cx * 2 < self.map.n { -1 } else { 1 }, if cy * 2 < self.map.n { -1 } else { 1 });
        let mut best: Option<(i32, i32, i32)> = None;
        for r in start..match k { Dock => 45, Farm | LumberCamp | MiningCamp => 24, _ => self.map.n } {
            for i in 0..r * 8 {
                let (side, o) = (i / (r * 2), i % (r * 2) - r);
                let (dx, dy) = match side { 0 => (o, -r), 1 => (r, o), 2 => (-o, r), _ => (-r, -o) };
                let (x, y) = (cx + dx * sx, cy + dy * sy);
                if (if k == Dock { afloat(x, y) } else { clear(x, y) }) && self.can_place(p, k, x, y) && (if k == Dock { self.land((x * FP + FP * 3 / 2, y * FP + FP * 3 / 2)) == land } else { free[self.map.idx(x, y)] }) {
                    let d = dx * dx + dy * dy;
                    if best.is_none_or(|b| d < b.0) { best = Some((d, x, y)) }
                }
            }
            if let Some(b) = best { return Some((b.1, b.2)) }
        }
        None
    }

    /// Every tile somebody at `at` can walk to.
    pub(crate) fn within(&mut self, at: usize, team: u8) -> Vec<bool> { self.nav.known(&self.map, at, team).clone() }

    /// Whether somebody sees to our food, or has nothing to do.
    fn feeds(&self, m: &Man) -> bool { matches!(m.order, Order::Idle | Order::Farm(_) | Order::Butcher(_) | Order::Gather { r: R_BERRY, .. }) }

    /// Every way for a villager to get food: what it brings in over time, how many it takes, and whether fields should follow.
    fn meals(&self, p: u8, m: &Man, home: (i32, i32), sites: &[Site], men: &[Man], t: &Town) -> Vec<(i32, Act, i32, bool)> {
        let pl = &self.players[p as usize];
        let (eco, step) = (&pl.eco, pl.stats[Villager as usize].speed * FP / 1000 / GSEC);
        let brings = |rate: i32, load: i32, (x, y): (i32, i32)| {
            let way = sites.iter().filter(|s| s.done && s.kind != Dock && takes(s.kind, FOOD)).map(|s| (dist(s.x - x, s.y - y) - BASE[s.kind as usize].size * FP / 2).max(0)).min().unwrap_or(99 * FP);
            let load = load * SC / 100;
            load / (load / rate + 2 * way / step).max(1)
        };
        let mut v = vec![];
        let eaters = men.iter().filter(|m| matches!(m.order, Order::Butcher(_))).count() as i32;
        if t.herd > 0 && eaters < 5 + 2 * t.any(Pasture).min(t.herd) {
            let own = self.iter().filter(|a| a.owner == p && a.kind.is_livestock()).min_by_key(|a| (dist(a.x - home.0, a.y - home.1), a.id));
            if let Some(a) = own { v.push((brings(a.kind.beast().unwrap().rate, 10 * eco.carry, (a.x, a.y)), Act::Target(a.id), 1, false)) }
        }
        let team = pl.team as usize;
        if let Some(t) = self.find_res(self.map.tile_at(home.0, home.1), R_BERRY, 16, pl.team, m.id).filter(|&t| self.vis[team][t] > 0) {
            let (x, y) = self.map.xy(t);
            v.push((brings(258 * eco.gather[FOOD] / 100, 10 * eco.carry, (x * FP, y * FP)), Act::Gather(t as u32), 1, false));
        }
        if let Some(f) = self.free_farm(p, m.x, m.y, 30, m.id) {
            let at = self.get(f).map_or(home, |f| (f.x, f.y));
            v.push((brings(268 * eco.farm / 100, 10 * (eco.carry + eco.farm_carry), at), Act::Target(f), 1, false));
        }
        // Game we have seen, where it lives: three to an animal, or as many as it takes, if the town can spare them.
        if !t.threat.is_empty() { return v }
        let spare = men.iter().filter(|o| o.id == m.id || self.feeds(o)).count() as i32;
        for a in self.iter().filter(|a| a.owner == NOBODY && a.seen >> team & 1 == 1 && self.edible(p, a) && self.land(a.home) == self.land(home) && dist(a.home.0 - home.0, a.home.1 - home.1) < 24 * FP) {
            let (b, party) = (a.kind.beast().unwrap(), self.party(p, a));
            let on = men.iter().filter(|o| o.order == Order::Butcher(a.id)).count() as i32;
            if on >= party.max(3) || party - on > spare / 2 || b.way == Way::Hunts && !a.carcass() { continue }
            v.push((brings(b.rate * eco.gather[FOOD] / 100, 20 * eco.carry, a.home), Act::Target(a.id), party - on, true));
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_town_builds_further_out_but_not_where_nobody_can_walk() {
        let seats = (0..2).map(|i| Seat { civ: 5, team: i, ai: 0, boost: 0 }).collect();
        let mut w = World::new(&Setup { map: crate::MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 4, pop: 200, seats });
        let tc = w.iter().find(|e| e.owner == 0 && e.kind == TownCenter).map(|e| (e.x, e.y)).unwrap();
        w.vis[0].fill(2);
        // Rock on everything around the town but one lane out.
        for t in 0..w.map.res.len() {
            let (x, y) = w.map.xy(t);
            let d = (x - tc.0 / FP).abs().max((y - tc.1 / FP).abs());
            w.map.res[t] = if (4..30).contains(&d) && y != tc.1 / FP { R_ROCK } else { R_NONE };
        }
        let ring = Ring::default();
        let site = w.find_site(0, House, tc, tc, &ring).expect("there is room beyond the rock");
        assert!((site.0 - tc.0 / FP).abs().max((site.1 - tc.1 / FP).abs()) >= 28, "{site:?}");
        assert_eq!(w.find_site(0, Farm, tc, tc, &ring), None);
        for t in 0..w.map.res.len() { if w.map.xy(t).1 == tc.1 / FP && (w.map.xy(t).0 - tc.0 / FP).abs() == 10 { w.map.res[t] = R_ROCK } }
        assert_eq!(w.find_site(0, House, tc, tc, &ring), None);
    }
}
