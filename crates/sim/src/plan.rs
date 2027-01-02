//! How a computer player means to win: plans and tempers, what it can read up about every people, and which soldiers and technologies pay.
use crate::{ai::*, data::*, forecast::*, host::fleet, map::*, world::*};
use Kind::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Plan {
    /// Soldiers and raids from the Feudal Age on.
    Raid,
    /// Grow behind towers and strike late.
    Boom,
    /// Gold from the market pays for a dear army.
    Trade,
    /// Hold the middle, with more towns and towers.
    Control,
    /// One big attack with engines in the Castle Age.
    Strike,
    Naval,
}
pub const PLANS: [Plan; 6] = [Plan::Raid, Plan::Boom, Plan::Trade, Plan::Control, Plan::Strike, Plan::Naval];

/// What sets one computer player apart from the next in the same seat.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Temper { Bold, Patient, Sly, Steady }
const TEMPERS: [Temper; 4] = [Temper::Bold, Temper::Patient, Temper::Sly, Temper::Steady];

/// What a plan asks of the town and the army.
pub struct Manner {
    /// Villagers before each new age.
    pub ready: [i32; 3],
    pub centres: i32,
    pub towers: i32,
    /// Soldiers in each age before the town has all its villagers.
    pub guard: [i32; 4],
    /// How well an attack must promise to go in each age, on the scale of `margin`.
    pub need: [i32; 4],
    /// Raiders, and ticks between raids.
    pub raiders: usize,
    pub rest: u32,
    pub fleet: i32,
}

impl Plan {
    pub fn manner(self) -> Manner {
        let m = Manner { ready: [21, 30, 72], centres: 3, towers: 0, guard: [2, 10, 50, 400], need: [900, 600, 300, 150], raiders: 5, rest: 3600, fleet: 2 };
        match self {
            Plan::Raid => Manner { ready: [20, 32, 70], centres: 2, guard: [3, 18, 60, 400], need: [800, 250, 200, 150], raiders: 6, rest: 1200, ..m },
            Plan::Boom => Manner { ready: [22, 29, 78], towers: 1, guard: [1, 8, 40, 400], need: [900, 800, 500, 150], rest: 4800, ..m },
            Plan::Trade => Manner { guard: [2, 10, 45, 400], need: [900, 700, 350, 150], ..m },
            Plan::Control => Manner { centres: 4, towers: 2, guard: [2, 12, 50, 400], need: [900, 450, 250, 100], rest: 2400, ..m },
            Plan::Strike => Manner { ready: [21, 29, 80], centres: 2, guard: [2, 8, 80, 400], need: [900, 700, 150, 100], rest: 4800, ..m },
            Plan::Naval => Manner { fleet: 8, ..m },
        }
    }
    pub fn says(self) -> &'static str {
        match self {
            Plan::Raid => "I will raid them early.",
            Plan::Boom => "I will grow first and strike late.",
            Plan::Trade => "I will build up our trade.",
            Plan::Control => "I will hold the middle of the map.",
            Plan::Strike => "I will prepare one big attack.",
            Plan::Naval => "I will take the water.",
        }
    }
}

impl Temper {
    /// Points out of about a hundred this temper adds to a plan.
    fn likes(self, p: Plan) -> i32 {
        match (self, p) {
            (Temper::Bold, Plan::Raid | Plan::Strike) | (Temper::Patient, Plan::Boom | Plan::Trade) | (Temper::Sly, Plan::Raid | Plan::Control) => 12,
            (Temper::Bold, Plan::Boom) | (Temper::Patient, Plan::Raid) | (Temper::Sly, Plan::Strike) => -8,
            _ => 0,
        }
    }
    /// What it adds to the `need` of an attack.
    pub fn care(self) -> i32 { match self { Temper::Bold => -100, Temper::Patient => 100, _ => 0 } }
}

/// Soldiers of the line that a people can have in an age, engines among them.
pub fn soldiers(civ: usize, age: u8) -> impl Iterator<Item = Kind> {
    ALL[..TownCenter as usize].iter().copied().filter(move |&k| k.is_military() && !k.is_ship() && BASE[k as usize].atk > 0 && civ_has(civ, k) && BASE[k as usize].age <= age)
}

/// What anyone can read up about a people: its numbers in an age with everything learnt, and the soldiers it does best with.
pub struct Lore { stats: Box<[Stats; KINDS]>, army: Vec<Kind>, work: i32 }
impl Lore {
    fn new(civ: usize, age: u8) -> Lore {
        let known = TECHS.iter().enumerate().filter(|(i, t)| t.age <= age && civ_tech(civ, *i)).map(|t| t.0).collect::<TechSet>();
        let (stats, eco) = derive(civ, age, known, 0);
        let plain = [Militia, Archer, Spearman, if age >= 2 { Knight } else { Scout }].map(|k| Squad { s: &BASE[k as usize], n: 60_000 / value(&BASE[k as usize].cost) });
        let mut v: Vec<(i32, Kind)> = soldiers(civ, age).filter(|&k| BASE[k as usize].class & class::SIEGE == 0)
            .map(|k| (margin([&[Squad { s: &stats[k as usize], n: 240_000 / value(&stats[k as usize].cost) }], &plain], [100; 2]), k)).collect();
        v.sort_unstable_by(|a, b| b.cmp(a));
        let army = v.iter().take(3).map(|v| v.1).collect();
        Lore { stats: Box::new(stats), army, work: (eco.gather[FOOD] * 4 + eco.farm * 2 + eco.gather[WOOD] * 3 + eco.gather[GOLD] * 3 + eco.carry) / 13 }
    }
    fn host(&self) -> Vec<Squad<'_>> { self.army.iter().map(|&k| Squad { s: &self.stats[k as usize], n: 100_000 / value(&self.stats[k as usize].cost) }).collect() }
}

impl World {
    /// Before the first move: whom we play, and in which ages we are better than they are.
    pub(crate) fn study(&mut self, p: u8, ai: &mut AiState) {
        ai.temper = TEMPERS[self.rng.below(4) as usize];
        for l in &mut ai.whim { *l = self.rng.range(-9, 9) }
        for l in &mut ai.taste { *l = self.rng.range(-40, 40) }
        let mine: Vec<Lore> = (1..4).map(|a| Lore::new(self.players[p as usize].civ, a)).collect();
        ai.lore = (0..self.players.len()).map(|q| if self.hostile(p, q as u8) { (1..4).map(|a| Lore::new(self.players[q].civ, a)).collect() } else { vec![] }).collect();
        for a in 0..3 {
            let v: Vec<i32> = ai.lore.iter().filter_map(|l| l.get(a)).map(|l| margin([&mine[a].host(), &l.host()], [100; 2]) / 20 + (mine[a].work - l.work) * 2).collect();
            ai.edge[a] = v.iter().sum::<i32>() / v.len().max(1) as i32;
        }
        ai.wet = self.map.terrain.iter().filter(|&&t| t == WATER).count() as i32 * 100 / self.map.terrain.len() as i32;
    }

    /// Our side's points against those of the strongest other side, in percent. Everybody can read the score.
    pub(crate) fn lead(&self, p: u8) -> i32 {
        let side = |t: u8| self.players.iter().enumerate().filter(|(_, q)| q.team == t).map(|(i, _)| self.score(i as u8)).sum::<i32>().max(1);
        let us = self.players[p as usize].team;
        let them = self.players.iter().filter(|q| q.alive && q.team != us).map(|q| side(q.team)).max().unwrap_or(1);
        (side(us) as i64 * 100 / them as i64) as i32
    }
    pub(crate) fn allies(&self, p: u8) -> impl Iterator<Item = u8> + '_ { (0..self.players.len() as u8).filter(move |&q| q != p && !self.hostile(p, q) && self.players[q as usize].alive) }

    /// Weighs all plans again. The one under way has a head start, because changing horses costs time.
    pub(crate) fn weigh(&mut self, p: u8, ai: &mut AiState) {
        let pl = &self.players[p as usize];
        let (age, eco) = (pl.age, pl.eco);
        let [early, mid, late] = ai.edge;
        let lead = (self.lead(p) - 100).clamp(-30, 30);
        // Above zero, waiting helps us: we are the stronger people late, or the ones ahead who only have to keep growing.
        let time = (late - early).clamp(-40, 40) / 2 + lead / 2;
        let home = eco.home_hp + eco.home_atk;
        let ship = |k: Kind| { let (s, b) = (&pl.stats[k as usize], &BASE[k as usize]); s.hp * 100 / b.hp - s.reload * 100 / b.reload + 100 - value(&s.cost) * 100 / value(&b.cost) };
        let options: Vec<(i32, Plan)> = PLANS.into_iter().map(|plan| {
            let s = match plan {
                Plan::Raid => 100 + early / 2 - time / 2 + (eco.loot - 10) * 2 - if age >= 2 { 25 } else { 0 },
                Plan::Boom => 100 + time / 2 + home / 2 - if age >= 3 { 20 } else { 0 },
                Plan::Trade => 84 + (eco.gather[GOLD] - 100) / 2 + self.trade_worth(p) ,
                Plan::Control => 96 + lead / 3 + home / 3 + mid / 4,
                Plan::Strike => 100 + (mid - early.max(late)) / 2 - time.min(0) / 2,
                Plan::Naval => if ai.wet < 6 { 0 } else { 72 + ai.wet.min(30) + (ship(Galley) + ship(FireShip) + ship(DemoShip)) / 4 },
            };
            (s + ai.temper.likes(plan) + ai.whim[plan as usize] + if plan == ai.course && self.tick > 20 { 14 } else { 0 } + if ai.plan.defend && plan == Plan::Boom { 40 } else { 0 }, plan)
        }).collect();
        let Some(best) = self.choose(ai.level, 60, options) else { return };
        if ai.course != best || self.tick < 20 { ai.course = best; self.tell(p, ai, best.says()) }
    }

    /// Points that the way to our allies adds to the plan to trade.
    fn trade_worth(&self, p: u8) -> i32 { self.iter().find(|e| e.owner == p && e.kind == TownCenter).map_or(0, |c| self.traffic(p, c, TownCenter) / 25) }

    /// The army the enemy probably has, scaled to a value: what he has shown, and the less that is, the more of what his people is known for.
    pub(crate) fn expected<'a>(&self, ai: &'a AiState, age: u8, worth: i32) -> Vec<Squad<'a>> {
        let mut v: Vec<(&Stats, i32)> = vec![];
        for (i, n) in ai.seen.iter().enumerate() { if *n > 0 && !ALL[i].is_ship() && ALL[i] != Monk { v.push((&BASE[i], n * value(&BASE[i].cost) / 16)) } }
        for l in ai.lore.iter().filter_map(|l| l.get(age.max(1) as usize - 1)) { for (i, k) in l.army.iter().enumerate() { v.push((&l.stats[*k as usize], [200, 130, 80][i])) } }
        for k in [Militia, Spearman, Archer] { v.push((&BASE[k as usize], 60)) }
        let all: i32 = v.iter().map(|s| s.1).sum();
        v.into_iter().map(|(s, w)| Squad { s, n: (w as i64 * worth as i64 * 100 / all.max(1) as i64 / value(&s.cost) as i64) as i32 }).filter(|s| s.n > 0).collect()
    }

    /// How an army would do against one of theirs that is worth `cost`, in the open and, once there are engines, under a town center.
    fn trial(&self, ai: &AiState, age: u8, army: &[Squad], cost: i32) -> i32 {
        let open = margin([army, &self.expected(ai, age, cost)], [100; 2]);
        if age < 2 { return open }
        let mut town = self.expected(ai, age, cost / 2);
        town.push(Squad { s: &BASE[if age > 2 { Castle } else { TownCenter } as usize], n: 100 });
        town.push(Squad { s: &BASE[TownCenter as usize], n: 100 });
        (open * 3 + margin([army, &town], [100; 2]) * 2) / 5
    }

    /// The next soldiers to raise: each time, those whose price adds most to the army we would then have.
    pub(crate) fn draft(&mut self, p: u8, ai: &AiState) -> Vec<Kind> {
        let pl = &self.players[p as usize];
        let (age, civ) = (pl.age, pl.civ);
        let stats = pl.stats;
        let mut kinds: Vec<Kind> = soldiers(civ, age).filter(|&k| !self.early(p, k)).collect();
        // An embassy lends us the best an ally has.
        for q in self.allies(p) { let k = CIVS[self.players[q as usize].civ].unique; if age >= 2 && !kinds.contains(&k) && self.may_train(p, k) { kinds.push(k) } }
        let mut have: Vec<i32> = kinds.iter().map(|&k| self.count(p, k) * 100).collect();
        let army = |have: &[i32]| -> Vec<Squad> { kinds.iter().zip(have).filter(|h| *h.1 > 0).map(|(k, n)| Squad { s: &stats[*k as usize], n: *n }).collect() };
        // At what the resources are worth to us, and the room a soldier takes: a house at first, a place in a full army later.
        let room = 6 + (pl.pop * 100 / self.pop_limit.max(1) - 70).max(0) * 3;
        let price = |c: &Cost| ai.feels(c).max(20) + room;
        let mut out = vec![];
        for _ in 0..4 {
            let base = worth(&army(&have));
            let chunk = (base / 5).max(300);
            // Bows on horseback are for raids and hit and run: no more of them than ride out together.
            let bands = (ai.course.manner().raiders + age as usize) as i32 * 100;
            let options: Vec<(i32, usize)> = kinds.iter().enumerate().filter(|(i, k)| !fleet(**k) || have[*i] < bands).map(|(i, &k)| {
                let s = &stats[k as usize];
                let mut then = have.clone();
                then[i] += chunk * 100 / price(&s.cost);
                let lean = if s.class & class::SIEGE != 0 { ai.plan.siege } else if s.class & class::ARCH != 0 { ai.plan.archers } else if s.class & class::CAV != 0 { ai.plan.cavalry } else { ai.plan.infantry } as i32;
                let taste = ai.taste[if s.class & class::ARCH != 0 { 1 } else if s.class & class::MCAV != 0 { 2 } else { 0 }];
                let raids = if fleet(k) { 400_000 / ai.course.manner().rest as i32 } else { 0 };
                (self.trial(ai, age, &army(&then), base + chunk) + raids + lean * 2 + taste - if makers(k).all(|b| self.count(p, b) == 0) { 40 } else { 0 }, i)
            }).collect();
            let Some(i) = self.choose(ai.level, 250, options) else { break };
            have[i] += chunk * 100 / price(&stats[kinds[i] as usize].cost);
            out.push(kinds[i]);
        }
        out
    }

    /// The best ship against those they have shown, and against galleys as long as they have shown none.
    pub(crate) fn warship(&self, p: u8, ai: &AiState) -> Kind {
        let pl = &self.players[p as usize];
        // One in three may be for their shore, if something stands there that it brings down from where nothing reaches it.
        let fleet: i32 = warships().map(|k| self.count(p, k)).sum();
        let gun = warships().filter(|&k| gunship(k) && pl.stats[k as usize].age <= pl.age && self.count(p, k) * 3 < fleet).filter_map(|k| Some((self.broadside(p, k)?.0, k))).max_by_key(|g| g.0);
        if let Some((_, k)) = gun { return k }
        if let Some(k) = self.burster(p) { return k }
        let foe: Vec<Squad> = warships().map(|k| Squad { s: &BASE[k as usize], n: ai.seen[k as usize] * 100 / 16 + if k == Galley { 100 } else { 0 } }).filter(|q| q.n > 0).collect();
        let cost = worth(&foe);
        warships().filter(|&k| !BASE[k as usize].once && !gunship(k) && civ_has(pl.civ, k) && pl.stats[k as usize].age <= pl.age)
            .max_by_key(|&k| margin([&[Squad { s: &pl.stats[k as usize], n: cost * 100 / value(&pl.stats[k as usize].cost).max(1) }], &foe], [100; 2])).unwrap_or(Galley)
    }

    /// What a technology is worth to us in resources, over the next ten minutes or so.
    pub(crate) fn gain(&self, p: u8, ai: &AiState, i: usize, on: &[i32; 4]) -> i32 {
        let (pl, t) = (&self.players[p as usize], &TECHS[i]);
        let hands: i32 = on.iter().sum();
        // What it brings comes in over minutes, so at the prices of this part of the match and not those of the moment.
        let at = |r: usize, n: i32| (n as i64 * ai.usual[r] as i64 / (1600 * crate::purse::SLOW) as i64) as i32;
        let work: i32 = (0..4).map(|r| at(r, on[r])).sum();
        let count = |k: Kind| self.count(p, k);
        let mut sum = 0;
        let mut fights = false;
        for &(who, what, n) in t.fx {
            sum += match (who, what) {
                // A villager brings in about 200 in that time.
                (_, What::GatherPct(r)) => at(r, on[r] * 2 * n),
                (_, What::CarryPct) => work * n / 2,
                (Who::Kind(Villager), What::SpeedPct) => work * n / 2,
                (_, What::FarmPct) => at(FOOD, count(Farm) * 2 * n),
                (_, What::FarmFood) => at(WOOD, count(Farm) * n / 5),
                // A field that lasts saves the wood for the next one.
                (_, What::FarmFoodPct) => at(WOOD, count(Farm) * n / 3),
                (_, What::FarmCarry) => at(FOOD, count(Farm) * n / 3),
                (_, What::Seam) => at(GOLD, on[GOLD] * n / 2),
                (_, What::TechPct(_)) => -n * 8,
                (_, What::TradePct) => at(GOLD, count(TradeCart) * n * 4),
                (_, What::FishPct) => at(FOOD, count(FishingShip) * 3 * n),
                (_, What::BuildPct) => hands * n / 8,
                // Room for five is half a ship for every one that is wanted.
                (_, What::Hold) => ai.host.berths as i32 * n,
                (_, What::Loot) => ai.worth / 10 * n / 5,
                (_, What::HomeHp | What::HomeAtk) => ai.worth * n / 200,
                (_, What::HomeVill) => hands,
                // A last blow for each of ours who falls at home is about one more in eight.
                (_, What::Parting) => ai.worth * n / 1600,
                (_, What::Ambush) => ai.worth * n / 150,
                (_, What::Ransom) => n * 2,
                (Who::Kind(Villager), What::Hp | What::ArmorM | What::ArmorP | What::Bonus(_)) => hands * 3,
                (_, What::Herd) => at(FOOD, count(Pasture) * n * 20),
                (_, What::Fee) => -n * 15,
                (_, What::Toll) => -n * 8 * self.allies(p).count() as i32,
                // Their monks as far as we have seen them, and ours.
                (_, What::Resist) => ai.seen[Monk as usize] / 16 * n,
                (_, What::Heresy) => ai.seen[Monk as usize] / 16 * 100,
                (_, What::Rested | What::Pious | What::Atone | What::Redeem) => count(Monk) * 50,
                (_, What::Mend) => ai.worth / 40,
                // A herd feeds about two villagers a pasture.
                (_, What::Meat) => at(FOOD, count(Pasture) * n * 4),
                (_, What::Fat) => at(FOOD, count(Pasture) * n * 6),
                (_, What::Hides) => at(GOLD, count(Pasture) * n * 6),
                (_, What::Legion) => count(Embassy) * n * 20,
                (_, What::Joint) => ai.worth * n / 400,
                // About half of what the hosts know will be wanted some day.
                (_, What::Learn) => (0..self.players.len()).filter(|q| pl.hosts >> q & 1 == 1).map(|q| (3..TECHS.len()).filter(|&i| self.players[q].done.has(i) && self.can_research(p, i)).map(|i| value(&TECHS[i].cost)).sum::<i32>()).max().unwrap_or(0) * n / 200,
                // Half the fights of a team are on an ally's ground at most.
                (_, What::Concord) => (0..self.players.len()).filter(|q| pl.hosts >> q & 1 == 1).map(|q| { let h = &self.players[q].eco; (h.home_hp + h.home_atk) * (100 - h.home_share).max(0) / 100 }).sum::<i32>() * ai.worth / 400,
                (_, What::Abroad) => (pl.eco.home_hp + pl.eco.home_atk) * ai.worth / 400,
                (_, What::Claim) => n * 10 + (pl.eco.home_hp + pl.eco.home_atk) * ai.worth * n / 1000,
                // As much as there are hills in the land we know.
                (_, What::Uphill | What::Terrace) => {
                    let known: Vec<usize> = (0..self.map.res.len()).step_by(7).filter(|&t| self.vis[pl.team as usize][t] > 0).collect();
                    (if what == What::Uphill { ai.worth / 4 } else { at(WOOD, count(Farm) * n / 3) }) * known.iter().filter(|&&t| self.map.high(t) >= crate::combat::HILL).count() as i32 / known.len().max(1) as i32
                }
                (_, What::Steady) => n * 2,
                (_, What::Drain) => (at(GOLD, on[GOLD]) + at(STONE, on[STONE])) * 30 * n,
                (_, What::Spy) => ai.worth / 8,
                // Sight is worth something, but no more walls.
                (Who::Class(class::BLD), What::Los) => 30 + count(Tower) * 15,
                (Who::Class(class::BLD), What::ArmorM | What::ArmorP) => (count(Castle) + count(TownCenter)) * 20 + count(Tower) * 10,
                // A palisade is soon put up again, a tower is not.
                (Who::Kind(k), _) if k.is_building() => count(k) * (value(&pl.stats[k as usize].cost) / 4).min(40),
                (Who::Class(c), _) if c == class::BLD => (count(Castle) + count(TownCenter)) * 60 + count(Tower) * 30,
                (Who::Kind(k), What::Opens) if k.is_ship() => self.broadside(p, k).map_or(0, |s| s.0 / 2),
                (Who::Kind(k), _) if k.is_ship() => count(k) * 25,
                (Who::Class(c), _) if c == class::SHIP => warships().map(count).sum::<i32>() * 40,
                (Who::Kind(Monk), _) => count(Monk) * 40,
                (Who::Kind(_) | Who::Class(_) | Who::From(_), _) => { fights = true; 0 }
                _ => 0,
            };
        }
        if i == DEEP_MINING { sum += at(GOLD, on[GOLD] * 60) }
        if !fights { return sum }
        // Cheaper and quicker soldiers: what is saved on as many as we have now, and time at a fifth of its share of the price.
        let fresh = derive_among(pl.civ, &pl.allies, pl.age, pl.done.with(i), pl.boost).0;
        sum += soldiers(pl.civ, pl.age).map(|k| {
            let (a, b) = (&pl.stats[k as usize], &fresh[k as usize]);
            let cost = |s: &Stats| (0..4).map(|r| at(r, s.cost[r])).sum::<i32>();
            let plunder = cost(a) * (b.loot - a.loot) / 100 * pl.eco.loot / 50;
            count(k) * (cost(a) - cost(b) + cost(a) * (a.time - b.time) / a.time.max(1) / 5 + plunder)
        }).sum::<i32>();
        // Soldiers: the same trial with and without it, and what the difference would cost in more soldiers.
        let better = fresh;
        let kinds: Vec<(Kind, i32)> = soldiers(pl.civ, pl.age).map(|k| (k, count(k) * 100 + ai.levy.iter().filter(|l| **l == k).count() as i32 * 300)).filter(|k| k.1 > 0).collect();
        // About half the fights are on our own ground, and half the time a soldier stands.
        let usual = |mut s: Stats| {
            for i in 0..2 { s.armor[i] += (s.home[i + 2] + s.still[i + 1] + 1) / 2 }
            (s.hp, s.atk) = (s.hp + s.hp * s.home[0] / 200, s.atk + (s.home[1] + 1) / 2);
            s
        };
        let army = |s: &[Stats; KINDS], more: i32| kinds.iter().map(|&(k, n)| (usual(s[k as usize]), n * more / 100)).collect::<Vec<_>>();
        let test = |v: Vec<(Stats, i32)>| margin([&v.iter().map(|(s, n)| Squad { s, n: *n }).collect::<Vec<_>>(), &self.expected(ai, pl.age, kinds.iter().map(|&(k, n)| value(&pl.stats[k as usize].cost) * n / 100).sum())], [100; 2]);
        let now = test(army(&pl.stats, 100));
        let (tech, men) = (test(army(&better, 100)) - now, (test(army(&pl.stats, 120)) - now).max(20));
        let own: i32 = kinds.iter().map(|&(k, n)| value(&pl.stats[k as usize].cost) * n / 100).sum();
        // What it opens: a fifth of the army's price in the new kind instead of in more of the same.
        let opened = t.fx.iter().filter_map(|f| match f { (Who::Kind(k), What::Opens, _) if civ_has(pl.civ, *k) && k.is_military() && !k.is_ship() => Some(*k), _ => None }).map(|k| {
            let mut v = army(&better, 100);
            v.push((better[k as usize], own * 20 / value(&better[k as usize].cost).max(1)));
            test(v) - test(army(&better, 120))
        }).max().unwrap_or(0);
        let tech = tech + opened.max(0);
        // It serves those who come after as well.
        let price: i32 = kinds.iter().map(|&(k, n)| (0..4).map(|r| at(r, pl.stats[k as usize].cost[r])).sum::<i32>() * n / 100).sum();
        sum + tech.max(0) * price / 5 / men * 2
    }
}

/// The building that trains a kind; a stronghold may stand in for the castle, see `makers`.
pub fn maker(k: Kind) -> Kind { [Barracks, ArcheryRange, Stable, Castle, SiegeWorkshop].into_iter().find(|&b| trains(b).contains(&k)).unwrap_or(Barracks) }
/// Every building that trains a kind.
pub fn makers(k: Kind) -> impl Iterator<Item = Kind> { [Barracks, ArcheryRange, Stable, Castle, Stronghold, SiegeWorkshop].into_iter().filter(move |&b| trains(b).contains(&k)) }

#[cfg(test)]
mod tests {
    use super::*;

    /// How the money for the next soldiers is shared out, in percent, for a good player who has seen these.
    fn answer(seen: &[(Kind, i32)]) -> [i32; KINDS] {
        let mut sum = [0; KINDS];
        for seed in 0..20 {
            let mut w = World::new(&Setup { map: crate::MapKind::Plains, size: Default::default(), rules: Default::default(), seed, pop: 200, seats: (0..2).map(|i| Seat { civ: 5, team: i, ai: 3, boost: 0 }).collect() });
            for _ in 0..30 { w.step(&[]) }
            w.players[0].age = 2;
            let mut ai = w.players[0].ai.take().unwrap();
            for &(k, n) in seen { ai.seen[k as usize] = n * 16 }
            for k in w.draft(0, &ai) { sum[k as usize] += 100 }
        }
        sum.map(|n| n / 80)
    }
    #[test]
    fn scouted_knights_are_answered_with_spears_and_camels() {
        let counter = |v: [i32; KINDS]| v[Spearman as usize] + v[Camel as usize] + v[Mameluke as usize];
        // Camel archers are good against both.
        let knights = answer(&[(Knight, 20)]);
        let (knights, foot) = (counter(knights) + knights[CamelArcher as usize], counter(answer(&[(Militia, 40)])));
        println!("{knights} {foot}");
        assert!(knights >= 60 && foot <= knights / 2, "{knights} of a hundred against knights, {foot} against swordsmen");
    }
}
