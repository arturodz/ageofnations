//! The computer player. It runs inside the simulation on every machine, sees only what its team can see,
//! and acts only through ordinary commands, so it cannot cheat. An optional `Directive` steers its strategy.
//! It decides by giving every option a score; how clearly it sees the scores is what sets the levels apart.
//! `plan` holds the strategy and what it knows of the peoples, `town` the economy, `host` the army.
use crate::{purse::SLOW, command::*, data::*, forecast::*, host::{Host, DEEDS}, overseas::Overseas, plan::*, ring::Ring, world::*};
use Kind::*;

pub struct AiState {
    /// 1 easy, 2 standard, 3 hard.
    pub level: u8,
    pub plan: Directive,
    /// Remembered enemy army by kind, scaled by 16 and fading over time.
    pub seen: [i32; KINDS],
    /// The way it means to win at the moment.
    pub course: Plan,
    pub temper: Temper,
    /// Small likes and dislikes for each plan, so that matches differ.
    pub(crate) whim: [i32; PLANS.len()],
    /// The same for men on foot, shooters and riders.
    pub(crate) taste: [i32; 3],
    /// Every enemy's people in each age from Feudal on.
    pub(crate) lore: Vec<Vec<Lore>>,
    /// How much better than theirs ours is in each of these ages; 0 is even.
    pub edge: [i32; 3],
    /// How often each choice about a fight was made: see `Deed`.
    pub deeds: [u32; DEEDS.len()],
    /// Percent of the map under water.
    pub(crate) wet: i32,
    /// The soldiers to raise next.
    pub(crate) levy: Vec<Kind>,
    /// What each resource is worth to us, 1600 being ordinary: see `purse`.
    pub prices: [i32; 4],
    /// The same over the last few minutes, times `SLOW`, for what pays off slowly.
    pub usual: [i32; 4],
    /// What we mean to spend in the next minutes.
    pub(crate) need: Cost,
    /// What the soldiers of the last minutes are made of, in parts of 16000.
    pub(crate) bill: Cost,
    /// The hands could pay for more soldiers than the buildings can train.
    pub(crate) full: bool,
    /// Value of the best soldier the store could pay for several times over if only there were a bed for him, 0 otherwise.
    pub(crate) heir: i32,
    /// Who goes to make room for him, once this pass is over: until then its lists must stay true.
    pub(crate) leavers: Vec<u32>,
    /// How the hands are divided among the resources, in small parts.
    pub(crate) split: [i32; 4],
    /// The price of a technology worth waiting for.
    pub(crate) save: Cost,
    /// Value of our own soldiers.
    pub(crate) worth: i32,
    /// Army sighting with the greatest remaining value for each player, and its tick.
    pub(crate) foe: Vec<(i32, u32)>,
    pub(crate) host: Host,
    pub(crate) sea: Overseas,
    pub(crate) ring: Ring,
    /// When the town bell last changed.
    pub(crate) bell: u32,
    said: u32,
}

impl AiState {
    pub fn new(level: u8) -> Self {
        AiState {
            level: level.clamp(1, 3), plan: Directive::default(), seen: [0; KINDS], course: Plan::Boom, temper: Temper::Steady, whim: [0; PLANS.len()], taste: [0; 3], lore: vec![], edge: [0; 3], deeds: [0; DEEDS.len()], wet: 0,
            levy: vec![], prices: [1600; 4], usual: [1600 * SLOW; 4], split: [0; 4], full: false, heir: 0, leavers: vec![], bill: [0; 4], need: [0; 4], save: [0; 4], worth: 0, foe: vec![], host: Host::default(), sea: Overseas::default(), ring: Ring::default(), bell: 0, said: 0,
        }
    }
    /// Remaining weight of a sighting, fading over the four-minute recruitment horizon.
    pub(crate) fn remembered((value, when): (i32, u32), tick: u32) -> i32 {
        let left = 4800u32.saturating_sub(tick.saturating_sub(when));
        (i64::from(value) * i64::from(left) / 4800) as i32
    }

    /// Ticks between two looks at the match.
    pub(crate) fn every(&self) -> u32 { [40, 20, 10][self.level as usize - 1] }
}

pub(crate) struct Site { pub id: u32, pub kind: Kind, pub x: i32, pub y: i32, pub done: bool, pub queue: usize, pub learns: bool, pub land: i16 }
#[derive(Clone, Copy)]
pub(crate) struct Man { pub id: u32, pub x: i32, pub y: i32, pub order: Order, pub land: i16 }
/// A soldier, ours or theirs, as seen this moment.
#[derive(Clone, Copy)]
pub(crate) struct Body { pub id: u32, pub kind: Kind, pub owner: u8, pub x: i32, pub y: i32, pub hp: i32, pub target: u32, pub order: Order }

/// Everything of ours, sorted once for all the thinking that follows.
#[derive(Default)]
pub(crate) struct Town {
    pub sites: Vec<Site>,
    /// Villagers at large; those sheltering cannot be given work.
    pub men: Vec<Man>,
    pub army: Vec<Body>,
    pub boats: Vec<u32>,
    /// Transports that do not carry people to work, and the soldiers aboard any.
    pub ferries: Vec<Body>,
    pub aboard: Vec<Body>,
    pub herd: i32,
    pub carts: Vec<(i32, i32)>,
    pub villagers: i32,
    pub home: (i32, i32),
    /// Enemy soldiers in sight, and the ships that may bring some.
    pub foes: Vec<Body>,
    /// Those of them close to our buildings: nearest first.
    pub threat: Vec<Body>,
    pub king: Option<u32>,
}
pub(crate) fn body(e: &Ent) -> Body { Body { id: e.id, kind: e.kind, owner: e.owner, x: e.x, y: e.y, hp: e.hp, target: e.target, order: e.order } }
impl Town {
    pub fn has(&self, k: Kind) -> i32 { self.sites.iter().filter(|s| s.kind == k && s.done).count() as i32 }
    pub fn any(&self, k: Kind) -> i32 { self.sites.iter().filter(|s| s.kind == k).count() as i32 }
}

impl World {
    pub(crate) fn think(&mut self, p: u8) {
        let mut ai = self.players[p as usize].ai.take().unwrap();
        if ai.lore.is_empty() { self.study(p, &mut ai) }
        if self.tick / 10 % (ai.every() / 10) == 0 {
            self.play(p, &mut ai);
            let ids = std::mem::take(&mut ai.leavers);
            if !ids.is_empty() { self.run(p, Command::Delete { ids }) }
        }
        self.players[p as usize].ai = Some(ai);
    }

    /// How far a score is misjudged; `scale` is how far apart good and bad options usually lie.
    pub(crate) fn error(&mut self, level: u8, scale: i32) -> i32 {
        let e = scale * [90, 35, 4][level as usize - 1] / 100;
        (self.rng.range(-e, e) + self.rng.range(-e, e)) / 2
    }
    /// The option that looks best to a player of this level.
    pub(crate) fn choose<T>(&mut self, level: u8, scale: i32, options: Vec<(i32, T)>) -> Option<T> {
        let mut best: Option<(i32, T)> = None;
        for (s, o) in options {
            let s = s + self.error(level, scale);
            if best.as_ref().is_none_or(|b| s > b.0) { best = Some((s, o)) }
        }
        best.map(|b| b.1)
    }
    /// True once every `n` ticks, for multiples of 40.
    pub(crate) fn due(&self, ai: &AiState, n: u32) -> bool { self.tick / 10 * 10 % n < ai.every() }

    /// A line for the allies, not too often.
    pub(crate) fn tell(&mut self, p: u8, ai: &mut AiState, text: &'static str) {
        if self.allies(p).next().is_none() || ai.said > 0 && self.tick < ai.said + 400 { return }
        ai.said = self.tick.max(1);
        self.events.push(Event::Say { from: p, text });
    }

    fn play(&mut self, p: u8, ai: &mut AiState) {
        let Some(town) = self.look_round(p, ai) else { return };
        if ai.level > 1 { self.mark_ring(&mut ai.ring, town.home) }
        if self.tick < 20 || self.due(ai, 1200) { self.weigh(p, ai) }
        if ai.levy.is_empty() || self.due(ai, 400) { ai.levy = self.draft(p, ai) }
        self.run_town(p, ai, &town);
        self.voyages(p, ai, &town);
        self.help(p, ai);
        self.reinforce(p, ai, &town);
        self.command_army(p, ai, &town);
    }

    /// Takes stock. Nothing to go on with means giving up.
    pub(crate) fn look_round(&mut self, p: u8, ai: &mut AiState) -> Option<Town> {
        let me = p as usize;
        let mut t = Town::default();
        for e in self.iter() {
            if e.owner == p {
                if e.kind.is_building() { t.sites.push(Site { id: e.id, kind: e.kind, x: e.x, y: e.y, done: e.done, queue: e.prod.len(), learns: e.prod.iter().any(|i| matches!(i, Item::Tech(_))), land: self.land((e.x, e.y)) }) }
                else if e.kind == Villager { t.villagers += 1; if e.inside == 0 && e.left.is_none() { t.men.push(Man { id: e.id, x: e.x, y: e.y, order: e.order, land: self.land((e.x, e.y)) }) } }
                else if e.kind == FishingShip { if e.order == Order::Idle { t.boats.push(e.id) } }
                else if e.kind.is_livestock() { t.herd += 1 }
                else if e.kind == TradeCart { t.carts.push((e.x, e.y)) }
                else if e.kind == Transport { if !ai.sea.sails(e.id) { t.ferries.push(body(e)) } }
                else if e.kind == King { t.king = Some(e.id) }
                // Those in a siege tower are still with the army.
                else if e.inside == 0 || self.get(e.inside).is_some_and(|b| b.kind == SiegeTower) { t.army.push(body(e)) }
                else if self.get(e.inside).is_some_and(|b| b.kind.is_ship()) { t.aboard.push(body(e)) }
            } else if (e.kind.is_military() || e.kind == Transport) && self.hostile(p, e.owner) && self.sees(p, e) { t.foes.push(body(e)) }
        }
        // Home is where most of the town stands, not whichever town center comes first.
        let built = |l: i16| t.sites.iter().filter(|s| s.land == l).count();
        let Some(home) = t.sites.iter().filter(|s| s.kind == TownCenter && s.done).rev().max_by_key(|s| built(s.land)).or(t.sites.first()).map(|s| (s.x, s.y)) else {
            if t.villagers == 0 { self.fall(p) } else if !self.players[me].settled { self.settle(p, &t) }
            return None;
        };
        t.home = home;
        // A handful of people who cannot found a new town have lost; nobody should have to hunt them down.
        let lost = (0..4).any(|r| self.players[me].res[r] < self.players[me].stats[TownCenter as usize].cost[r]) && t.villagers + ((t.army.len() + t.aboard.len()) as i32) < 12;
        if t.any(TownCenter) == 0 && t.army.len() + t.aboard.len() < 4 && (t.villagers < 3 || lost) && !self.exile(p) { self.fall(p); return None }

        if self.due(ai, 200) { ai.seen.iter_mut().for_each(|s| *s = *s * 15 / 16) }
        let mut now = [0; KINDS];
        ai.foe.resize(self.players.len(), (0, 0));
        let mut shown = vec![0; self.players.len()];
        let mut near: Vec<(i32, Body)> = vec![];
        // Camps across the water are seen to by `voyages`.
        let ground = self.land(t.home);
        let truce = self.tick < self.truce();
        for e in &t.foes {
            now[e.kind as usize] += 16;
            shown[e.owner as usize] += self.price(e);
            let d = t.sites.iter().filter(|s| s.kind != Farm && !s.kind.is_wall() && s.land == ground).map(|s| dist(s.x - e.x, s.y - e.y)).min().unwrap_or(i32::MAX);
            if d < 13 * FP { near.push((d, *e)) }
        }
        near.sort_by_key(|n| (n.0, n.1.id));
        t.threat = near.into_iter().map(|n| n.1).collect();
        for (s, n) in ai.seen.iter_mut().zip(now) { *s = (*s).max(n) }
        for (f, n) in ai.foe.iter_mut().zip(shown) {
            if n > 0 && n >= AiState::remembered(*f, self.tick) { *f = (n, self.tick) }
        }
        // Nobody can do anything to anybody yet.
        if truce { (t.foes, t.threat) = (vec![], vec![]) }
        ai.worth = t.army.iter().chain(&t.aboard).filter(|e| !e.kind.is_ship()).map(|e| self.price(e)).sum();
        Some(t)
    }

    /// Value of a soldier, less for wounds.
    pub(crate) fn price(&self, e: &Body) -> i32 {
        let s = &self.players[e.owner as usize].stats[e.kind as usize];
        value(&s.cost) * (e.hp * 100 / s.hp.max(1) + 30) / 130
    }
    /// A group as `forecast` wants it.
    pub(crate) fn squads<'a>(&self, v: impl Iterator<Item = &'a Body>) -> Vec<Squad<'_>> {
        let mut sum: Vec<(u8, Kind, i32)> = vec![];
        for e in v.filter(|e| e.kind != Monk) {
            let n = e.hp * 100 / self.players[e.owner as usize].stats[e.kind as usize].hp.max(1);
            match sum.iter_mut().find(|s| (s.0, s.1) == (e.owner, e.kind)) { Some(s) => s.2 += n, None => sum.push((e.owner, e.kind, n)) }
        }
        sum.into_iter().map(|(o, k, n)| Squad { s: &self.players[o as usize].stats[k as usize], n }).collect()
    }

    /// Shares what we can spare with whoever on our side needs it most.
    fn help(&mut self, p: u8, ai: &mut AiState) {
        if !self.due(ai, 600) { return }
        let rich = if self.lead(p) < 100 { 900 } else { 1500 };
        for r in 0..4 {
            let have = self.players[p as usize].res[r];
            let Some((least, q)) = self.allies(p).map(|q| (self.players[q as usize].res[r], q)).min() else { return };
            if have < rich || least > have / 6 { continue }
            self.run(p, Command::Tribute { to: q, res: r as u8, amount: (have / 4) as u16 });
            self.tell(p, ai, "This should help you.");
        }
    }
}
