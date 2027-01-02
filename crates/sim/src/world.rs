//! World state and the tick loop.
use crate::{ai::AiState, command::Command, data::*, garrison::Work, beasts::{fauna, Fauna}, lands::{MapKind, Size}, map::*, market::Market, nav::Nav, victory::*};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

pub const NOBODY: u8 = 255;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Order {
    Idle,
    /// (gx, gy) is the shared destination whose path the group follows.
    Go { x: i32, y: i32, gx: i32, gy: i32, face: (i32, i32), cap: i32, attack: bool },
    Attack(u32),
    Gather { t: u32, r: u8 },
    Farm(u32),
    Build(u32),
    DropOff(u32),
    Butcher(u32),
    /// Take shelter in a building.
    Enter(u32),
    /// Carry goods between a market of one's own and an ally's; `back` on the way home.
    Trade { home: u32, far: u32, back: bool },
    /// Sail to a place by the shore and let everybody off.
    Land { x: i32, y: i32 },
    /// A monk goes to take up the relic of this number.
    Fetch(u8),
}
impl Order {
    /// A walk of one's own, outside any formation.
    pub fn go(x: i32, y: i32, attack: bool) -> Order { Order::Go { x, y, gx: x, gy: y, face: (0, 0), cap: 0, attack } }
}

/// What a soldier does about enemies nobody told it to fight.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Stance {
    Aggressive,
    /// Chases a short way, then returns to its post.
    Defensive,
    /// Fights what comes in reach but never chases.
    Hold,
    /// Fights only when told to.
    Passive,
}

/// How a group lines up on the march.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Shape { Line, Box, Loose }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Item { Unit(Kind), Tech(u8), DeepMine }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Anim { Idle, Walk, Fight, Work }

#[derive(Clone, Debug)]
pub struct Ent {
    pub id: u32,
    pub kind: Kind,
    pub owner: u8,
    pub x: i32,
    pub y: i32,
    /// Unit vector scaled by 1024.
    pub face: (i32, i32),
    pub hp: i32,
    pub order: Order,
    pub queue: VecDeque<Order>,
    /// Enemy picked automatically.
    pub target: u32,
    pub cooldown: i32,
    pub anim: Anim,
    pub stance: Stance,
    pub shape: Shape,
    /// Orders repeat from the start once they are done.
    pub patrol: bool,
    /// The building or ship this unit is in, or 0. `home` is then where it went in.
    pub inside: u32,
    /// What the town bell called a villager away from.
    pub left: Option<Box<Work>>,
    pub capture: bool,
    /// Original owner of a captive, plus one.
    pub captive: u8,
    /// Until this tick someone just taken captive or freed stands where they are.
    pub dazed: u32,
    // Villagers
    pub carry: i32,
    pub carry_res: u8,
    pub returning: bool,
    /// Last gathering order, resumed after building.
    pub job: Option<Order>,
    /// The place this gatherer works from, or 0: twice the tile, and one more for the second on it. A butcher's is a side of the animal, a guard's a tile.
    pub post: u32,
    /// Whether it has reached it since the last load, and whether somebody else worked on the same tile then.
    pub posted: bool,
    pub cramped: bool,
    // Movement
    pub wp: (i32, i32),
    pub wp_until: u32,
    pub mark: (i32, i32),
    pub stuck: i32,
    pub home: (i32, i32),
    /// Ground covered without stopping, for charges.
    pub run: i32,
    /// Ticks spent standing still, for bracing.
    pub still: i32,
    /// Last tick a hit landed from each quadrant.
    pub hit_from: [u32; 4],
    /// Who struck it last, and when it last struck a blow itself.
    pub felled: Kind,
    pub fought: u32,
    // Buildings
    pub done: bool,
    pub work: i32,
    pub need: i32,
    pub hands: i32,
    pub prod: VecDeque<Item>,
    pub prog: i32,
    pub rally: Option<(i32, i32)>,
    /// The resource at the rally point when it was set, so that work goes on nearby once that is used up.
    pub rally_for: u8,
    pub food: i32,
    pub worker: u32,
    /// Gates: direction (see `gate_tiles`), how far the door is open up to `SWING`, and whether it is kept shut.
    pub dir: u8,
    pub ajar: i32,
    pub locked: bool,
    /// Units inside, in order of arrival.
    pub guests: Vec<u32>,
    /// Teams that have ever seen this building or wild animal.
    pub seen: u8,
    /// Who struck this building, and when last.
    pub raid: Vec<(u8, u32)>,
    /// Embassies: the ally it was sent to, plus one.
    pub host: u8,
    /// Percent tougher for having been given away by a generous ally.
    pub gift: i32,
    /// Needs no housing before this tick; 0 if it was never given away that way.
    pub lodged: u32,
}

impl Ent {
    /// An animal that was brought down, or that somebody has begun to eat: it lies where it fell.
    pub fn carcass(&self) -> bool { self.kind.beast().is_some_and(|b| self.hp <= 0 || self.food < b.food * SC) }
    pub fn start(&mut self, o: Order) {
        if let Order::Gather { .. } | Order::Farm(_) | Order::Butcher(_) = o { self.job = Some(o) }
        self.order = o;
        self.target = 0;
        self.home = (self.x, self.y);
        self.wp_until = 0;
        self.stuck = 0;
        self.mark = (self.x, self.y);
        self.returning = false;
        self.posted = false;
    }
    pub fn next(&mut self) {
        if self.patrol && matches!(self.order, Order::Go { .. }) { self.queue.push_back(self.order) }
        let o = self.queue.pop_front().unwrap_or(Order::Idle);
        self.start(o);
    }
    /// Forgets everything but the current order.
    pub(crate) fn forget(&mut self) {
        self.queue.clear();
        self.patrol = false;
        self.left = None;
    }
}

pub struct Player {
    pub civ: usize,
    /// Peoples of the allies, each once.
    pub allies: Vec<usize>,
    pub team: u8,
    pub alive: bool,
    pub res: Cost,
    pub age: u8,
    pub done: TechSet,
    pub pending: TechSet,
    /// What spies cost: the enemy's villagers counted, and kept while the order runs.
    pub spy_fee: i32,
    /// The technology that cost nothing, see `Eco::free`.
    pub gift: Option<u8>,
    pub stats: [Stats; KINDS],
    pub eco: Eco,
    pub pop: i32,
    pub cap: i32,
    /// Farms replant themselves while there is wood.
    pub reseed: bool,
    /// The town bell has rung and nobody has called the villagers back yet.
    pub bell: bool,
    pub ai: Option<Box<AiState>>,
    pub gathered: [i32; 4],
    /// Resource value of enemies destroyed and own units lost.
    pub killed: i32,
    pub lost: i32,
    pub looted: i32,
    /// Blows struck at soldiers: all of them, from the side, from behind, and from high ground.
    pub blows: [i32; 4],
    pub boost: u8,
    /// Share of all land under control, in tenths of a percent.
    pub control: i32,
    /// Accumulates while land is held, so early map control counts.
    pub held: i32,
    /// Lost its town and moved in with an ally, which happens only once a match.
    pub fled: bool,
    /// Has had a town center: nomads begin without one.
    pub settled: bool,
    /// Allies who host an embassy of this player, one bit each, and what they know.
    pub hosts: u32,
    pub taught: TechSet,
}

impl Player {
    /// What a technology costs this player, and what it would without a gift.
    pub fn price(&self, i: usize) -> Cost {
        if self.eco.free > 0 && TECHS[i].age == 1 && i > 2 && self.gift.is_none_or(|g| g as usize == i) { [0; 4] } else { self.full_price(i) }
    }
    pub(crate) fn full_price(&self, i: usize) -> Cost { if i == SPIES { [0, 0, self.spy_fee, 0] } else { let learn = if self.taught.has(i) { self.eco.learn } else { 0 }; TECHS[i].cost.map(|c| c * self.eco.techs[TECHS[i].at as usize] / 100 * (100 - learn) / 100) } }
}

/// A projectile in flight.
#[derive(Clone, Debug)]
pub struct Shot {
    pub from: (i32, i32),
    pub to: (i32, i32),
    pub launched: u32,
    pub lands: u32,
    pub target: u32,
    pub prof: Prof,
}

/// Snapshot of an attacker at the moment it struck.
#[derive(Clone, Copy, Debug)]
pub struct Prof {
    pub kind: Kind,
    pub owner: u8,
    pub src: u32,
    pub atk: i32,
    pub pierce: bool,
    /// Percent more attack for standing on friendly ground.
    pub home: i32,
    pub bonus: Bonuses,
    pub splash: i32,
    pub pos: (i32, i32),
    pub charge: bool,
    pub capture: bool,
}

/// Things that happened this tick, for sound, effects and messages. Never read by the simulation.
#[derive(Clone, Debug)]
pub enum Event {
    Shoot { kind: Kind, x: i32, y: i32 },
    Strike { kind: Kind, on: Kind, x: i32, y: i32 },
    /// A shot of this unit comes down.
    Land { kind: Kind, x: i32, y: i32 },
    Tactic { label: &'static str, x: i32, y: i32, owner: u8, victim: u8 },
    Death { kind: Kind, owner: u8, x: i32, y: i32, face: (i32, i32) },
    Attacked { owner: u8, x: i32, y: i32 },
    Work { r: u8, x: i32, y: i32 },
    /// Somebody found every place beside a resource taken, and none free nearby.
    Crowded { owner: u8, x: i32, y: i32 },
    Built { kind: Kind, owner: u8, x: i32, y: i32 },
    Trained { kind: Kind, owner: u8 },
    Researched { tech: u8, owner: u8 },
    Captured { owner: u8, from: u8, x: i32, y: i32 },
    Converted { kind: Kind, owner: u8, from: u8, x: i32, y: i32 },
    Chant { x: i32, y: i32 },
    DeepMine { owner: u8, seams: i32 },
    Tribute { from: u8, to: u8, res: u8, amount: i32 },
    Ask { from: u8, res: u8 },
    Say { from: u8, text: &'static str },
    /// Plunder carried off.
    Loot { owner: u8, got: Cost, x: i32, y: i32 },
    /// An ally joined in against a building.
    Joint { by: u8, owner: u8, x: i32, y: i32 },
    /// Gold earned by a trade cart, or left with the ally it traded with.
    Trade { owner: u8, gold: i32, x: i32, y: i32 },
    Donate { from: u8, to: u8, n: i32, x: i32, y: i32 },
    /// A player without a town moves in with an ally.
    Refuge { player: u8, host: u8, x: i32, y: i32 },
    Defeat { player: u8 },
    /// A monk took up a relic, or with `kept` brought it into a monastery of `owner`.
    Relic { owner: u8, kept: bool, x: i32, y: i32 },
    /// Somebody has begun to build a Wonder.
    Wonder { owner: u8, x: i32, y: i32 },
    /// A side is on its way to winning, or no longer.
    Clock { how: How, team: u8, on: bool },
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Seat {
    pub civ: u8,
    pub team: u8,
    /// 0 for a human, otherwise computer difficulty 1..=3.
    pub ai: u8,
    /// Handicap: percent added to this player's work, see `derive`.
    pub boost: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Setup {
    pub map: MapKind,
    pub size: Size,
    pub rules: Rules,
    pub seed: u64,
    /// Population limit per player.
    pub pop: u16,
    pub seats: Vec<Seat>,
}

pub struct World {
    pub tick: u32,
    pub map: Map,
    pub players: Vec<Player>,
    pub market: Market,
    pub(crate) ents: Vec<Option<Ent>>,
    gens: Vec<u16>,
    pub(crate) free: Vec<u32>,
    pub shots: Vec<Shot>,
    pub nav: Nav,
    /// First unit on each tile, then linked through `after`; stores index + 1.
    pub(crate) first: Vec<u32>,
    pub(crate) after: Vec<u32>,
    /// Fog per team: 0 unknown, 1 explored, 2 in sight.
    pub vis: Vec<Vec<u8>>,
    /// The land or sea every tile belongs to, as `map::chart` numbers them.
    pub isles: Vec<i16>,
    pub events: Vec<Event>,
    pub over: Option<u8>,
    /// What decided it, once it is over.
    pub won: How,
    pub rules: Rules,
    pub relics: Vec<Relic>,
    /// The monument in the middle, if the rules have one.
    pub hill: Option<(i32, i32)>,
    pub clocks: Vec<Clock>,
    pub pop_limit: i32,
    /// Player index + 1 whose buildings dominate each tile, or 0.
    pub control: Vec<u8>,
    /// Every player's share of the land in tenths of a percent, sampled every 20 game seconds.
    pub control_history: Vec<Vec<i32>>,
    counts: Vec<[i32; KINDS]>,
    pub(crate) rng: Rng,
    /// Finished buildings of each player that accept resources.
    pub(crate) depots: Vec<Vec<u32>>,
    /// The animals of this map, and how much food its game grows back to.
    pub fauna: Fauna,
    pub(crate) game: i32,
}

pub fn dist(dx: i32, dy: i32) -> i32 { isqrt(dx as i64 * dx as i64 + dy as i64 * dy as i64) }

impl World {
    pub fn new(setup: &Setup) -> World {
        // Allies start next to each other.
        let mut by_team: Vec<usize> = (0..setup.seats.len()).collect();
        by_team.sort_by_key(|&i| setup.seats[i].team);
        let (map, starts) = generate(setup.map, setup.size, setup.seats.len(), setup.seed);
        let teams = setup.seats.iter().map(|s| s.team as usize + 1).max().unwrap_or(1);
        let nn = map.terrain.len();
        let civ_of = |s: &Seat| (s.civ as usize).min(CIVS.len() - 1);
        let players = setup.seats.iter().enumerate().map(|(i, s)| {
            let civ = civ_of(s);
            let mut allies: Vec<usize> = setup.seats.iter().enumerate().filter(|(j, o)| *j != i && o.team == s.team).map(|o| civ_of(o.1)).collect();
            allies.sort_unstable();
            allies.dedup();
            let (stats, eco) = derive_among(civ, &allies, 0, 0, s.boost);
            let base = [350, 250, 100, 200];
            let mut res = [0; 4];
            for r in 0..4 { res[r] = match setup.rules.start { Start::Nomad => base[r] + stats[Kind::TownCenter as usize].cost[r], Start::Rich => [20_000, 20_000, 10_000, 5_000][r], _ => base[r] } + CIVS[civ].start[r] }
            Player {
                civ, allies, team: s.team, alive: true, res, age: 0, done: 0.into(), pending: 0.into(), spy_fee: 200, gift: None, stats, eco, pop: 0, cap: 0, reseed: true, bell: false,
                ai: (s.ai > 0).then(|| Box::new(AiState::new(s.ai))), gathered: [0; 4], killed: 0, lost: 0, looted: 0, blows: [0; 4], boost: s.boost, control: 0, held: 0, fled: false, settled: setup.rules.start != Start::Nomad, hosts: 0, taught: 0.into(),
            }
        }).collect::<Vec<_>>();
        let n = players.len();
        let wild = crate::beasts::stock(&map, setup.map, &starts, setup.seed);
        let mut w = World {
            tick: 0, isles: chart(&map), map, market: Market::new(n as i32), ents: vec![], gens: vec![], free: vec![], shots: vec![], nav: Nav::default(),
            first: vec![0; nn], after: vec![], vis: vec![vec![0; nn]; teams], events: vec![], over: None, won: How::Conquest, rules: setup.rules, relics: vec![], hill: None, clocks: vec![], pop_limit: (setup.pop as i32).clamp(50, MAX_POP), control: vec![0; nn], control_history: vec![], counts: vec![[0; KINDS]; n], players, depots: vec![vec![]; n], fauna: fauna(setup.map), game: 0, rng: Rng::new(setup.seed ^ 0xB10_0D),
        };
        for (slot, &p) in by_team.iter().enumerate() {
            let (x, y) = starts[slot];
            let nomad = setup.rules.start == Start::Nomad;
            if !nomad { w.add_building(p as u8, Kind::TownCenter, x, y, true); }
            let steps = if nomad { crate::beasts::walk(&w.map, (x, y)) } else { vec![] };
            for i in 0..CIVS[w.players[p].civ].villagers + 2 {
                let (a, b) = if nomad { (0..40).map(|_| (x + w.rng.range(-11, 11), y + w.rng.range(-11, 11))).find(|&(a, b)| w.map.inside(a, b) && steps[w.map.idx(a, b)] < 30).unwrap_or((x + i, y)) } else { (x + i, y + 5) };
                w.add_unit(p as u8, Kind::Villager, a * FP, b * FP);
            }
            if setup.rules.victory == Victory::Regicide { w.add_unit(p as u8, Kind::King, (x - 1) * FP, (y + 5) * FP); }
            if setup.rules.start == Start::Rich { for age in 0..3 { w.grant(p as u8, age) } }
            if !nomad { w.add_unit(p as u8, if civ_has(w.players[p].civ, Kind::Scout) { Kind::Scout } else if civ_has(w.players[p].civ, Kind::Eagle) { Kind::Eagle } else { Kind::Militia }, (x + 5) * FP, (y + 1) * FP); }
            let breed = w.fauna.herd[0];
            for i in 0..breed.beast().unwrap().group { w.add_unit(p as u8, breed, (x + i) * FP, (y - 1) * FP); }
        }
        for a in wild { w.add_unit(NOBODY, a.kind, a.x * FP + FP / 2, a.y * FP + FP / 2); }
        w.game = w.wild_food();
        if setup.map == MapKind::Arena { w.fortify() }
        w.set_up(&starts, setup.seed);
        w.census();
        for t in 0..teams { w.look(t as u8) }
        w
    }

    pub fn get(&self, id: u32) -> Option<&Ent> {
        self.ents.get((id & 0xffff) as usize)?.as_ref().filter(|e| e.id == id)
    }
    pub fn get_mut(&mut self, id: u32) -> Option<&mut Ent> {
        self.ents.get_mut((id & 0xffff) as usize)?.as_mut().filter(|e| e.id == id)
    }
    pub fn iter(&self) -> impl Iterator<Item = &Ent> { self.ents.iter().flatten() }
    pub fn count(&self, p: u8, k: Kind) -> i32 { self.counts[p as usize][k as usize] }
    pub fn stat(&self, e: &Ent) -> &Stats { self.stat_of(e.owner, e.kind) }
    /// Wild animals are as the table has them.
    pub(crate) fn stat_of(&self, owner: u8, kind: Kind) -> &Stats { self.players.get(owner as usize).map_or(&BASE[kind as usize], |p| &p.stats[kind as usize]) }
    pub fn dom(&self, e: &Ent) -> u8 { self.dom_of(e.owner, e.kind) }
    fn dom_of(&self, owner: u8, kind: Kind) -> u8 { if kind.is_ship() { SHIP_DOM } else { self.players.get(owner as usize).map_or(BEAST_DOM, |p| p.team) } }
    /// Animals are nobody's friends, but leave each other alone.
    pub fn hostile(&self, a: u8, b: u8) -> bool { a != b && (a == NOBODY || b == NOBODY || self.players[a as usize].team != self.players[b as usize].team) }
    /// Nobody outside the team can tell who is inside a building.
    pub fn sees(&self, p: u8, e: &Ent) -> bool { (e.inside == 0 || !self.hostile(p, e.owner)) && self.vis[self.players[p as usize].team as usize][self.map.tile_at(e.x, e.y)] == 2 }
    pub fn height_at(&self, x: i32, y: i32) -> i32 { self.map.high(self.map.tile_at(x, y)) }

    fn insert(&mut self, kind: Kind, owner: u8, x: i32, y: i32) -> u32 {
        let i = self.free.pop().unwrap_or_else(|| {
            self.ents.push(None);
            self.gens.push(0);
            self.after.push(0);
            self.ents.len() as u32 - 1
        });
        self.gens[i as usize] = self.gens[i as usize].wrapping_add(1).max(1);
        let id = (self.gens[i as usize] as u32) << 16 | i;
        let s = self.stat_of(owner, kind);
        let food = kind.beast().map_or(0, |b| b.food * SC);
        self.ents[i as usize] = Some(Ent {
            id, kind, owner, x, y, face: (724, 724), hp: s.hp, order: Order::Idle, queue: VecDeque::new(), target: 0, cooldown: 0,
            anim: Anim::Idle, stance: Stance::Aggressive, shape: Shape::Line, patrol: false, inside: 0, left: None, capture: false, captive: 0, dazed: 0, carry: 0, carry_res: 0, returning: false, job: None, post: 0, posted: false, cramped: false, wp: (x, y), wp_until: 0,
            mark: (x, y), stuck: 0, home: (x, y), run: 0, still: 0, hit_from: [0; 4], felled: Kind::Villager, fought: 0, done: true, work: 0, need: 0, hands: 0,
            prod: VecDeque::new(), prog: 0, rally: None, rally_for: R_NONE, food, worker: 0, dir: 0, ajar: 0, locked: false, guests: vec![], seen: 0, raid: vec![], host: 0, gift: 0, lodged: 0,
        });
        id
    }

    pub fn add_unit(&mut self, p: u8, kind: Kind, x: i32, y: i32) -> u32 {
        let dom = self.dom_of(p, kind);
        let (x, y) = self.nearest_open(x, y, dom);
        self.insert(kind, p, x, y)
    }

    pub fn add_building(&mut self, p: u8, kind: Kind, tx: i32, ty: i32, done: bool) -> u32 {
        if kind.is_gate() { return self.add_gate(p, kind, 0, tx, ty, done) }
        let half = BASE[kind as usize].size * FP / 2;
        let id = self.found(p, kind, (tx * FP + half, ty * FP + half), done);
        self.stamp(id);
        id
    }
    /// Creates a building around a point without claiming its tiles yet.
    pub(crate) fn found(&mut self, p: u8, kind: Kind, (x, y): (i32, i32), done: bool) -> u32 {
        let s = self.players[p as usize].stats[kind as usize];
        let id = self.insert(kind, p, x, y);
        let e = self.get_mut(id).unwrap();
        e.done = done;
        e.need = s.time * GSEC * 3;
        if !done { e.hp = 1 }
        id
    }
    pub(crate) fn stamp(&mut self, id: u32) {
        let e = self.get(id).unwrap();
        let (kind, tiles) = (e.kind, self.footprint(e));
        let ends = tiles.len() - 1;
        let team = self.players[e.owner as usize].team + 1;
        for (i, t) in tiles.into_iter().enumerate() {
            self.map.occ[t] = id;
            if self.map.res[t] != R_NONE { self.map.clear_res(t) }
            match kind {
                Kind::Gate | Kind::PalisadeGate if i > 0 && i < ends => self.map.gate[t] = team,
                Kind::Farm => self.map.gate[t] = ANYONE,
                _ => {}
            }
        }
        self.map.version += 1;
        // Nobody buries a relic: it lies beside what was built.
        for i in 0..self.relics.len() { let r = self.relics[i]; if r.by == 0 { (self.relics[i].x, self.relics[i].y) = self.nearest_open(r.x, r.y, crate::map::BEAST_DOM) } }
    }

    pub fn corner(&self, e: &Ent) -> (i32, i32) {
        let half = BASE[e.kind as usize].size * FP / 2;
        ((e.x - half) / FP, (e.y - half) / FP)
    }
    pub fn footprint(&self, e: &Ent) -> Vec<usize> {
        if e.kind.is_gate() { return e.gate_tiles().into_iter().map(|(x, y)| self.map.idx(x, y)).collect() }
        let ((x, y), n) = (self.corner(e), BASE[e.kind as usize].size);
        (0..n * n).map(|i| self.map.idx(x + i % n, y + i / n)).collect()
    }

    /// Removes an entity, crediting `by`.
    pub(crate) fn kill(&mut self, id: u32, by: u8) {
        if self.fell(id) { return }
        let Some(e) = self.ents[(id & 0xffff) as usize].take_if(|e| e.id == id) else { return };
        self.bury(e, by);
    }
    /// The rest of `kill`, for an entity already lifted out of the table.
    pub(crate) fn bury(&mut self, e: Ent, by: u8) {
        let i = e.id & 0xffff;
        self.free.push(i);
        if e.inside == 0 { self.events.push(Event::Death { kind: e.kind, owner: e.owner, x: e.x, y: e.y, face: e.face }) }
        if e.kind.is_building() {
            for t in self.footprint(&e) {
                self.map.occ[t] = 0;
                self.map.gate[t] = 0;
            }
            self.map.version += 1;
            for item in &e.prod { if let Item::Tech(t) = *item { self.players[e.owner as usize].pending.drop(t as usize) } }
        }
        if e.kind.is_ship() { for &g in &e.guests { self.kill(g, by) } } else { self.turn_out(&e) }
        self.let_fall(&e);
        if e.inside != 0 { if let Some(b) = self.get_mut(e.inside) { b.guests.retain(|g| *g != e.id) } }
        let s = *self.stat(&e);
        if s.blast > 0 && by != NOBODY {
            let prof = Prof { atk: s.blast, home: 0, pierce: false, bonus: [(0, 0); 5], splash: 15, ..self.prof(&e) };
            self.splash(&prof, e.x, e.y, 0);
        }
        if by != NOBODY && e.owner != NOBODY && self.hostile(by, e.owner) {
            let cost = self.players[e.owner as usize].stats[e.kind as usize].cost;
            let v: i32 = cost.iter().sum();
            self.players[by as usize].killed += v;
            self.players[e.owner as usize].lost += v;
            if !e.kind.is_livestock() {
                let sharers: Vec<u8> = self.besiegers(&e, by).collect();
                if sharers.len() < 2 { self.plunder(&e, by, cost, 1) } else { for &q in &sharers { self.plunder(&e, q, cost, sharers.len() as i32) } }
            }
        }
    }

    /// Part of the cost of what fell goes to whoever brought it down: more from a side that is ahead, less from one that is behind.
    /// `n` allies who did it together share it.
    pub(crate) fn plunder(&mut self, e: &Ent, by: u8, cost: Cost, n: i32) {
        let side = |p: u8| { let t = self.players[p as usize].team; (0..self.players.len() as u8).filter(|&q| self.players[q as usize].team == t).map(|q| self.score(q)).sum::<i32>().max(1) as i64 };
        let odds = (side(e.owner) * 100 / side(by)).clamp(50, 150) as i32;
        let raised = if e.done { 100 } else { (e.work as i64 * 100 / e.need.max(1) as i64) as i32 };
        let pl = &mut self.players[by as usize];
        let loot = pl.eco.loot + if n > 1 { pl.eco.joint_loot } else { 0 };
        let loot = loot * (100 + pl.stats[e.felled as usize].loot) / 100;
        let mut got = cost.map(|c| c * raised / 100 * loot * odds / 10_000 / n);
        // A trader's takings go with him.
        if e.kind == Kind::TradeCart { got[GOLD] += e.carry / SC }
        for r in 0..4 { pl.res[r] += got[r] }
        pl.looted += got.iter().sum::<i32>();
        if got != [0; 4] { self.events.push(Event::Loot { owner: by, got, x: e.x, y: e.y }) }
    }

    /// Whose ground this is, if it is friendly to `p`, and how much of that player's home bonus counts for `p` there.
    pub fn home(&self, p: u8, x: i32, y: i32) -> Option<(&Eco, i32)> {
        let o = self.control[self.map.tile_at(x, y)].checked_sub(1)?;
        if o == p { Some((&self.players[o as usize].eco, 100)) } else if !self.hostile(p, o) { let (h, us) = (&self.players[o as usize].eco, &self.players[p as usize]); Some((h, if us.eco.concord > 0 && us.hosts >> o & 1 == 1 { h.home_share.max(100) } else { h.home_share })) } else { None }
    }

    /// The ally whose guest `p` is here.
    pub fn guest(&self, p: u8, x: i32, y: i32) -> Option<&Eco> {
        let o = self.control[self.map.tile_at(x, y)].checked_sub(1)?;
        (o != p && !self.hostile(p, o)).then(|| &self.players[o as usize].eco)
    }

    pub(crate) fn defeat(&mut self, p: u8) {
        if !self.players[p as usize].alive { return }
        self.players[p as usize].alive = false;
        self.events.push(Event::Defeat { player: p });
        let all: Vec<u32> = self.iter().filter(|e| e.owner == p).map(|e| e.id).collect();
        for id in all { self.kill(id, NOBODY) }
    }

    /// Applies a finished technology and the health it adds to living units.
    pub fn grant(&mut self, p: u8, tech: usize) {
        let pl = &mut self.players[p as usize];
        pl.done.add(tech);
        pl.pending.drop(tech);
        if tech < 3 { pl.age = pl.age.max(tech as u8 + 1) }
        let old = pl.stats;
        (pl.stats, pl.eco) = derive_among(pl.civ, &pl.allies, pl.age, pl.done, pl.boost);
        let new = pl.stats;
        for e in self.ents.iter_mut().flatten().filter(|e| e.owner == p && e.done) {
            e.hp = (e.hp + new[e.kind as usize].hp - old[e.kind as usize].hp).max(1);
        }
    }

    pub fn nearest_open(&self, x: i32, y: i32, dom: u8) -> (i32, i32) { self.nearest_within(x, y, dom, self.map.n).unwrap_or((x, y)) }
    /// The same, looking no farther than some tiles.
    pub fn nearest_within(&self, x: i32, y: i32, dom: u8, reach: i32) -> Option<(i32, i32)> {
        let t = self.map.tile_at(x, y);
        if self.map.open(t, dom) { return Some((x, y)) }
        let (cx, cy) = self.map.xy(t);
        (1..=reach).find_map(|r| {
            let mut best = (i32::MAX, 0, 0);
            for ty in cy - r..=cy + r {
                // Between the first and the last row only the ends belong to the ring.
                for tx in (cx - r..=cx + r).step_by(if (ty - cy).abs() == r { 1 } else { 2 * r as usize }) {
                    if !self.map.inside(tx, ty) || !self.map.open(self.map.idx(tx, ty), dom) { continue }
                    let (px, py) = (tx * FP + FP / 2, ty * FP + FP / 2);
                    let d = dist(px - x, py - y);
                    if d < best.0 { best = (d, px, py) }
                }
            }
            (best.0 != i32::MAX).then_some((best.1, best.2))
        })
    }

    /// Recounts units, buildings and housing.
    fn census(&mut self) {
        self.counts.iter_mut().for_each(|c| *c = [0; KINDS]);
        self.depots.iter_mut().for_each(Vec::clear);
        let mut pop = vec![0; self.players.len()];
        let mut cap = vec![0; self.players.len()];
        let mut hosts = vec![0u32; self.players.len()];
        for e in self.ents.iter().flatten() {
            let p = e.owner as usize;
            if !e.done || e.owner == NOBODY { continue }
            self.counts[p][e.kind as usize] += 1;
            if matches!(e.kind, Kind::TownCenter | Kind::Mill | Kind::LumberCamp | Kind::MiningCamp | Kind::Dock | Kind::Camp | Kind::Caravanserai) { self.depots[p].push(e.id) }
            if !e.kind.is_building() && !e.kind.is_livestock() && e.lodged <= self.tick { pop[p] += 1 }
            if e.kind == Kind::TradingPost { pop[p] += POST_POP }
            if e.kind == Kind::Embassy && e.host > 0 { hosts[p] |= 1 << (e.host - 1) }
            cap[p] += match e.kind { Kind::House => 5, Kind::TownCenter => 10, Kind::Castle => 20, Kind::Camp => self.players[p].eco.refuge, _ => 0 };
            if e.prog > 0 && matches!(e.prod.front(), Some(Item::Unit(k)) if !k.is_livestock()) { pop[p] += 1 }
        }
        for p in 0..hosts.len() {
            self.players[p].hosts = hosts[p];
            self.players[p].taught = (0..TECHS.len()).filter(|&i| self.players[p].eco.learn > 0 && (0..hosts.len()).any(|q| hosts[p] >> q & 1 == 1 && self.players[q].done.has(i))).collect();
        }
        let folk: Vec<i32> = (0..self.players.len()).map(|p| (0..self.players.len()).filter(|&q| self.hostile(p as u8, q as u8)).map(|q| self.counts[q][Kind::Villager as usize]).sum()).collect();
        for (i, p) in self.players.iter_mut().enumerate() {
            if !p.pending.has(SPIES) { p.spy_fee = 200 * folk[i].max(1) }
            p.pop = pop[i];
            p.cap = cap[i].min(self.pop_limit);
            p.settled |= self.counts[i][Kind::TownCenter as usize] > 0;
            // Guests cannot house an army.
            if p.fled && self.counts[i][Kind::TownCenter as usize] == 0 { p.cap = p.cap.min(p.eco.refuge) }
        }
    }

    /// Advances one tick. Commands must arrive in the same order on every machine.
    pub fn step(&mut self, cmds: &[(u8, Command)]) {
        self.events.clear();
        self.census();
        self.regrid();
        if self.over.is_none() {
            for p in 0..self.players.len() {
                if self.players[p].ai.is_some() && self.players[p].alive && (self.tick as usize + p * 3) % 10 == 0 { self.think(p as u8) }
            }
        }
        for (p, c) in cmds { self.run(*p, c.clone()) }
        for i in 0..self.ents.len() {
            // Half of a late match is houses, fields and walls with nothing to do.
            if self.ents[i].as_ref().is_none_or(|e| self.dormant(e)) { continue }
            let Some(mut e) = self.ents[i].take() else { continue };
            let alive = if e.kind.is_building() { self.run_building(&mut e) } else { self.run_unit(&mut e) };
            if alive { self.ents[i] = Some(e) } else { self.bury(e, NOBODY) }
        }
        self.separate();
        self.land_shots();
        let teams = self.vis.len() as u32;
        for t in 0..teams { if self.tick % 6 == t % 6 { self.look(t as u8) } }
        if self.tick % GSEC as u32 == 0 { self.market_tick(); self.nature(); self.tithe() }
        if self.tick % (2 * GSEC as u32) == 0 { self.survey() }
        if self.tick % 64 == 0 { self.nav.prune(self.tick) }
        if self.tick % 20 == 0 { self.judge() }
        self.tick += 1;
    }

    fn regrid(&mut self) {
        self.first.iter_mut().for_each(|f| *f = 0);
        for i in 0..self.ents.len() {
            let Some(e) = &self.ents[i] else { continue };
            if e.kind.is_building() || e.inside != 0 { continue }
            let t = self.map.tile_at(e.x, e.y);
            self.after[i] = self.first[t];
            self.first[t] = i as u32 + 1;
        }
    }

    /// Recomputes what a team can see.
    fn look(&mut self, team: u8) {
        let mut v = std::mem::take(&mut self.vis[team as usize]);
        for c in v.iter_mut() { if *c == 2 { *c = 1 } }
        let n = self.map.n;
        // Spies lend the eyes of everybody on the other sides.
        let spy = self.players.iter().any(|p| p.team == team && p.alive && p.eco.spy > 0);
        for e in self.ents.iter().flatten() {
            let Some(pl) = self.players.get(e.owner as usize) else { continue };
            if pl.team != team && !spy || e.inside != 0 { continue }
            let t = self.map.tile_at(e.x, e.y);
            let mut r = if e.done { pl.stats[e.kind as usize].los } else { 1 };
            if self.map.high(t) >= 10 { r += 2 }
            let (cx, cy) = self.map.xy(t);
            for y in (cy - r).max(0)..=(cy + r).min(n - 1) {
                let half = isqrt((r * r + r - (y - cy) * (y - cy)) as i64);
                let row = (y * n) as usize;
                v[row + (cx - half).max(0) as usize..=row + (cx + half).min(n - 1) as usize].fill(2);
            }
        }
        for e in self.ents.iter_mut().flatten() {
            if (e.kind.is_building() || e.owner == NOBODY) && e.seen >> team & 1 == 0 && v[self.map.tile_at(e.x, e.y)] == 2 { e.seen |= 1 << team }
        }
        for r in self.relics.iter_mut().filter(|r| r.by == 0) { if v[self.map.tile_at(r.x, r.y)] == 2 { r.seen |= 1 << team } }
        self.vis[team as usize] = v;
    }

    /// Regrowth, once per game second. Living stock breeds more, so overfishing costs you later.
    fn nature(&mut self) {
        let n = self.map.n;
        // Trees: only on original forest ground, and only beside a tree that still stands.
        for _ in 0..n * n / 900 {
            let t = self.rng.below(n * n) as usize;
            if self.map.forest[t] && self.map.cover[t] > 0 && self.first[t] == 0 {
                let (x, y) = self.map.xy(t);
                if self.rng.below(4) == 0 && self.map.put(x, y, R_TREE) { self.map.version += 1 }
            }
        }
        if (self.tick / GSEC as u32) % 6 != 0 { return }
        let (mut sea, mut fish) = (0, vec![]);
        for t in 0..self.map.res.len() {
            if self.map.terrain[t] == WATER { sea += 1 }
            if self.map.res[t] == R_FISH { fish.push(t) }
        }
        // Logistic growth: fastest at half of what the water can hold, slow when nearly empty.
        let (cap, have) = (sea / 28, fish.len() as i32);
        if sea > 0 && have < cap && self.rng.below(cap * cap) < 4 * (have + 1) * (cap - have) {
            // Usually near an existing shoal, sometimes anywhere.
            let near = if fish.is_empty() || self.rng.below(4) == 0 { self.rng.below(n * n) as usize } else { fish[self.rng.below(have) as usize] };
            let (x, y) = self.map.xy(near);
            let (dx, dy) = (self.rng.range(-5, 5), self.rng.range(-5, 5));
            self.map.shoal(x + dx, y + dy);
        }
        // Game keeps to woodland edges nobody has settled.
        let kind = self.fauna.prey[self.rng.below(2) as usize];
        if self.wild_food() + kind.beast().unwrap().food <= self.game {
            for _ in 0..6 {
                let t = self.rng.below(n * n) as usize;
                if self.control[t] == 0 && self.map.cover[t] > 0 && self.map.res[t] == R_NONE && self.first[t] == 0 {
                    let (x, y) = self.map.xy(t);
                    self.add_unit(NOBODY, kind, x * FP + FP / 2, y * FP + FP / 2);
                    break;
                }
            }
        }
    }

    /// Works out who controls the land: each tile goes to the building with the strongest claim on it.
    fn survey(&mut self) {
        let n = self.map.n;
        let mut claim = vec![0i32; self.control.len()];
        self.control.fill(0);
        for e in self.ents.iter().flatten() {
            if !e.kind.is_building() || !e.done { continue }
            let r = influence(e.kind);
            let r = if r > 2 { r + self.players[e.owner as usize].eco.claim } else { r };
            let (cx, cy) = (e.x / FP, e.y / FP);
            for y in (cy - r).max(0)..=(cy + r).min(n - 1) {
                for x in (cx - r).max(0)..=(cx + r).min(n - 1) {
                    let d2 = (x - cx).pow(2) + (y - cy).pow(2);
                    let t = (y * n + x) as usize;
                    let s = r * r - d2;
                    if s > claim[t] { claim[t] = s; self.control[t] = e.owner + 1 }
                }
            }
        }
        let mut tiles = vec![0; self.players.len()];
        for &c in &self.control { if c > 0 { tiles[c as usize - 1] += 1 } }
        for (p, t) in self.players.iter_mut().zip(tiles) {
            p.control = t * 1000 / (n * n);
            p.held += p.control;
        }
        if self.tick % (20 * GSEC as u32) == 0 {
            self.control_history.push(self.players.iter().map(|p| p.control).collect());
        }
    }

    /// Points: land held over time, economy, and damage done.
    pub fn score(&self, p: u8) -> i32 {
        let pl = &self.players[p as usize];
        pl.held / 40 + pl.control * 5 + pl.gathered.iter().sum::<i32>() / 20 + pl.killed / 5 + pl.age as i32 * 200
    }

    fn judge(&mut self) {
        if self.over.is_some() { return }
        for p in 0..self.players.len() as u8 {
            if !self.players[p as usize].alive { continue }
            let town = self.iter().any(|e| e.owner == p && matches!(e.kind, Kind::TownCenter | Kind::Barracks | Kind::ArcheryRange | Kind::Stable | Kind::SiegeWorkshop | Kind::Castle | Kind::Stronghold | Kind::Dock));
            if self.rules.victory == Victory::Regicide && !self.iter().any(|e| e.owner == p && e.kind == Kind::King) { self.defeat(p); continue }
            let folk = self.iter().any(|e| e.owner == p && matches!(e.kind, Kind::Villager | Kind::Camp));
            if town || folk && !self.players[p as usize].settled || self.flee(p) { continue }
            if !folk { self.defeat(p) }
        }
        // Guests hold out only as long as somebody on their side still has a town.
        for p in 0..self.players.len() as u8 {
            if self.exile(p) && !(0..self.players.len() as u8).any(|q| !self.hostile(p, q) && self.players[q as usize].alive && !self.exile(q)) { self.defeat(p) }
        }
        let mut left: Vec<u8> = self.players.iter().filter(|p| p.alive).map(|p| p.team).collect();
        left.sort_unstable();
        left.dedup();
        if left.len() == 1 && self.vis.len() > 1 { (self.over, self.won) = (Some(left[0]), if self.rules.victory == Victory::Regicide { How::Regicide } else { How::Conquest }) } else { self.tally() }
    }

    /// Fingerprint for detecting machines that have drifted apart.
    pub fn hash(&self) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        let mut mix = |v: i64| h = (h ^ v as u64).wrapping_mul(0x100_0000_01b3);
        mix(self.tick as i64);
        for e in self.iter() {
            for v in [e.id as i64, e.x as i64, e.y as i64, e.hp as i64, e.owner as i64, e.carry as i64, (e.inside as i64) << 4 | (e.stance as i64) << 2 | e.shape as i64] { mix(v) }
            if e.kind.is_gate() { mix(e.ajar as i64 * 2 + e.locked as i64) }
        }
        for p in &self.players { p.res.iter().for_each(|r| mix(*r as i64)) }
        self.market.price.iter().for_each(|r| mix(*r as i64));
        for r in &self.relics { for v in [r.x, r.y, r.by as i32] { mix(v as i64) } }
        for c in &self.clocks { mix(c.ends as i64) }
        h
    }
}
