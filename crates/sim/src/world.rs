//! World state and the tick loop.
use crate::{ai::AiState, command::Command, data::*, map::*, market::Market, nav::Nav};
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
}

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
    pub hold: bool,
    pub capture: bool,
    /// Original owner of a captive, plus one.
    pub captive: u8,
    // Villagers
    pub carry: i32,
    pub carry_res: u8,
    pub returning: bool,
    /// Last gathering order, resumed after building.
    pub job: Option<Order>,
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
    /// Teams that have ever seen this building.
    pub seen: u8,
}

impl Ent {
    /// Livestock somebody has begun to eat: it lies where it fell.
    pub fn carcass(&self) -> bool { self.kind.is_livestock() && self.food < meat(self.kind) * SC }
    pub fn start(&mut self, o: Order) {
        if let Order::Gather { .. } | Order::Farm(_) | Order::Butcher(_) = o { self.job = Some(o) }
        self.order = o;
        self.target = 0;
        self.home = (self.x, self.y);
        self.wp_until = 0;
        self.stuck = 0;
        self.mark = (self.x, self.y);
        self.returning = false;
    }
    pub fn next(&mut self) {
        let o = self.queue.pop_front().unwrap_or(Order::Idle);
        self.start(o);
    }
}

pub struct Player {
    pub civ: usize,
    pub team: u8,
    pub alive: bool,
    pub res: Cost,
    pub age: u8,
    pub done: u64,
    pub pending: u64,
    pub stats: [Stats; KINDS],
    pub eco: Eco,
    pub pop: i32,
    pub cap: i32,
    /// Farms replant themselves while there is wood.
    pub reseed: bool,
    pub ai: Option<Box<AiState>>,
    pub gathered: [i32; 4],
    /// Resource value of enemies destroyed and own units lost.
    pub killed: i32,
    pub lost: i32,
    /// Share of all land under control, in tenths of a percent.
    pub control: i32,
    /// Accumulates while land is held, so early map control counts.
    pub held: i32,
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
    pub bonus: [(u16, i32); 3],
    pub splash: i32,
    pub pos: (i32, i32),
    pub charge: bool,
    pub capture: bool,
}

/// Things that happened this tick, for sound, effects and messages. Never read by the simulation.
#[derive(Clone, Debug)]
pub enum Event {
    Shoot { kind: Kind, x: i32, y: i32 },
    Strike { kind: Kind, x: i32, y: i32 },
    Tactic { label: &'static str, x: i32, y: i32, owner: u8, victim: u8 },
    Death { kind: Kind, owner: u8, x: i32, y: i32, face: (i32, i32) },
    Attacked { owner: u8, x: i32, y: i32 },
    Work { r: u8, x: i32, y: i32 },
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
    Defeat { player: u8 },
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Seat {
    pub civ: u8,
    pub team: u8,
    /// 0 for a human, otherwise computer difficulty 1..=3.
    pub ai: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Setup {
    pub map: MapKind,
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
    free: Vec<u32>,
    pub shots: Vec<Shot>,
    pub nav: Nav,
    /// First unit on each tile, then linked through `after`; stores index + 1.
    pub(crate) first: Vec<u32>,
    pub(crate) after: Vec<u32>,
    /// Fog per team: 0 unknown, 1 explored, 2 in sight.
    pub vis: Vec<Vec<u8>>,
    pub events: Vec<Event>,
    pub over: Option<u8>,
    pub pop_limit: i32,
    /// Player index + 1 whose buildings dominate each tile, or 0.
    pub control: Vec<u8>,
    /// Every player's share of the land in tenths of a percent, sampled every 20 game seconds.
    pub control_history: Vec<Vec<i32>>,
    counts: Vec<[i32; KINDS]>,
    rng: Rng,
    /// Finished buildings of each player that accept resources.
    pub(crate) depots: Vec<Vec<u32>>,
}

pub fn dist(dx: i32, dy: i32) -> i32 { isqrt(dx as i64 * dx as i64 + dy as i64 * dy as i64) }

impl World {
    pub fn new(setup: &Setup) -> World {
        // Allies start next to each other.
        let mut by_team: Vec<usize> = (0..setup.seats.len()).collect();
        by_team.sort_by_key(|&i| setup.seats[i].team);
        let (map, starts) = generate(setup.map, setup.seats.len(), setup.seed);
        let teams = setup.seats.iter().map(|s| s.team as usize + 1).max().unwrap_or(1);
        let nn = map.terrain.len();
        let players = setup.seats.iter().map(|s| {
            let civ = (s.civ as usize).min(CIVS.len() - 1);
            let (stats, eco) = derive(civ, 0, 0);
            let base = [350, 250, 100, 200];
            let mut res = [0; 4];
            for r in 0..4 { res[r] = base[r] + CIVS[civ].start[r] }
            Player {
                civ, team: s.team, alive: true, res, age: 0, done: 0, pending: 0, stats, eco, pop: 0, cap: 0, reseed: true,
                ai: (s.ai > 0).then(|| Box::new(AiState::new(s.ai))), gathered: [0; 4], killed: 0, lost: 0, control: 0, held: 0,
            }
        }).collect::<Vec<_>>();
        let n = players.len();
        let mut w = World {
            tick: 0, map, market: Market::new(n as i32), ents: vec![], gens: vec![], free: vec![], shots: vec![], nav: Nav::default(),
            first: vec![0; nn], after: vec![], vis: vec![vec![0; nn]; teams], events: vec![], over: None, pop_limit: (setup.pop as i32).clamp(50, MAX_POP), control: vec![0; nn], control_history: vec![], counts: vec![[0; KINDS]; n], players, depots: vec![vec![]; n], rng: Rng::new(setup.seed ^ 0xB10_0D),
        };
        for (slot, &p) in by_team.iter().enumerate() {
            let (x, y) = starts[slot];
            w.add_building(p as u8, Kind::TownCenter, x, y, true);
            for i in 0..CIVS[w.players[p].civ].villagers + 2 {
                w.add_unit(p as u8, Kind::Villager, (x + i) * FP, (y + 5) * FP);
            }
            w.add_unit(p as u8, Kind::Scout, (x + 5) * FP, (y + 1) * FP);
            for i in 0..4 { w.add_unit(p as u8, Kind::Sheep, (x + i) * FP, (y - 1) * FP); }
        }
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
    pub fn stat(&self, e: &Ent) -> &Stats { &self.players[e.owner as usize].stats[e.kind as usize] }
    pub fn dom(&self, e: &Ent) -> u8 { if e.kind.is_ship() { SHIP_DOM } else { self.players[e.owner as usize].team } }
    pub fn hostile(&self, a: u8, b: u8) -> bool { self.players[a as usize].team != self.players[b as usize].team }
    pub fn sees(&self, p: u8, e: &Ent) -> bool { self.vis[self.players[p as usize].team as usize][self.map.tile_at(e.x, e.y)] == 2 }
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
        let s = &self.players[owner as usize].stats[kind as usize];
        let food = if kind.is_livestock() { meat(kind) * SC } else { 0 };
        self.ents[i as usize] = Some(Ent {
            id, kind, owner, x, y, face: (724, 724), hp: s.hp, order: Order::Idle, queue: VecDeque::new(), target: 0, cooldown: 0,
            anim: Anim::Idle, hold: false, capture: false, captive: 0, carry: 0, carry_res: 0, returning: false, job: None, wp: (x, y), wp_until: 0,
            mark: (x, y), stuck: 0, home: (x, y), run: 0, still: 0, hit_from: [0; 4], done: true, work: 0, need: 0, hands: 0,
            prod: VecDeque::new(), prog: 0, rally: None, rally_for: R_NONE, food, worker: 0, dir: 0, ajar: 0, locked: false, seen: 0,
        });
        id
    }

    pub fn add_unit(&mut self, p: u8, kind: Kind, x: i32, y: i32) -> u32 {
        let dom = if kind.is_ship() { SHIP_DOM } else { self.players[p as usize].team };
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
        let Some(e) = self.ents[(id & 0xffff) as usize].take_if(|e| e.id == id) else { return };
        self.bury(e, by);
    }
    /// The rest of `kill`, for an entity already lifted out of the table.
    pub(crate) fn bury(&mut self, e: Ent, by: u8) {
        let i = e.id & 0xffff;
        self.free.push(i);
        self.events.push(Event::Death { kind: e.kind, owner: e.owner, x: e.x, y: e.y, face: e.face });
        if e.kind.is_building() {
            for t in self.footprint(&e) {
                self.map.occ[t] = 0;
                self.map.gate[t] = 0;
            }
            self.map.version += 1;
            for item in e.prod { if let Item::Tech(t) = item { self.players[e.owner as usize].pending &= !(1 << t) } }
        }
        if by != NOBODY && self.hostile(by, e.owner) {
            let v: i32 = self.players[e.owner as usize].stats[e.kind as usize].cost.iter().sum();
            self.players[by as usize].killed += v;
            self.players[e.owner as usize].lost += v;
        }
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
        pl.done |= 1 << tech;
        pl.pending &= !(1 << tech);
        if tech < 3 { pl.age = pl.age.max(tech as u8 + 1) }
        let old = pl.stats;
        (pl.stats, pl.eco) = derive(pl.civ, pl.age, pl.done);
        let new = pl.stats;
        for e in self.ents.iter_mut().flatten().filter(|e| e.owner == p && e.done) {
            e.hp = (e.hp + new[e.kind as usize].hp - old[e.kind as usize].hp).max(1);
        }
    }

    pub fn nearest_open(&self, x: i32, y: i32, dom: u8) -> (i32, i32) {
        let t = self.map.tile_at(x, y);
        if self.map.open(t, dom) { return (x, y) }
        let (cx, cy) = self.map.xy(t);
        for r in 1..self.map.n {
            let mut best = (i32::MAX, 0, 0);
            for ty in cy - r..=cy + r {
                for tx in cx - r..=cx + r {
                    if (tx - cx).abs().max((ty - cy).abs()) != r || !self.map.inside(tx, ty) || !self.map.open(self.map.idx(tx, ty), dom) { continue }
                    let (px, py) = (tx * FP + FP / 2, ty * FP + FP / 2);
                    let d = dist(px - x, py - y);
                    if d < best.0 { best = (d, px, py) }
                }
            }
            if best.0 != i32::MAX { return (best.1, best.2) }
        }
        (x, y)
    }

    /// Recounts units, buildings and housing.
    fn census(&mut self) {
        self.counts.iter_mut().for_each(|c| *c = [0; KINDS]);
        self.depots.iter_mut().for_each(Vec::clear);
        let mut pop = vec![0; self.players.len()];
        let mut cap = vec![0; self.players.len()];
        for e in self.ents.iter().flatten() {
            let p = e.owner as usize;
            if !e.done { continue }
            self.counts[p][e.kind as usize] += 1;
            if matches!(e.kind, Kind::TownCenter | Kind::Mill | Kind::LumberCamp | Kind::MiningCamp | Kind::Dock) { self.depots[p].push(e.id) }
            if !e.kind.is_building() && !e.kind.is_livestock() { pop[p] += 1 }
            cap[p] += match e.kind { Kind::House => 5, Kind::TownCenter => 10, Kind::Castle => 20, _ => 0 };
            if e.prog > 0 && matches!(e.prod.front(), Some(Item::Unit(k)) if !k.is_livestock()) { pop[p] += 1 }
        }
        for (i, p) in self.players.iter_mut().enumerate() {
            p.pop = pop[i];
            p.cap = cap[i].min(self.pop_limit);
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
        if self.tick % GSEC as u32 == 0 { self.market_tick(); self.nature() }
        if self.tick % (2 * GSEC as u32) == 0 { self.survey() }
        if self.tick % 64 == 0 { self.nav.prune(self.tick) }
        if self.tick % 20 == 0 { self.judge() }
        self.tick += 1;
    }

    fn regrid(&mut self) {
        self.first.iter_mut().for_each(|f| *f = 0);
        for i in 0..self.ents.len() {
            let Some(e) = &self.ents[i] else { continue };
            if e.kind.is_building() { continue }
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
        for e in self.ents.iter().flatten() {
            let pl = &self.players[e.owner as usize];
            if pl.team != team { continue }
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
            if e.kind.is_building() && e.seen >> team & 1 == 0 && v[self.map.tile_at(e.x, e.y)] == 2 { e.seen |= 1 << team }
        }
        self.vis[team as usize] = v;
    }

    /// Regrowth, once per game second. Living stock breeds more, so overfishing and overhunting cost you later.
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
        let (mut sea, mut fish, mut game) = (0, vec![], 0);
        for t in 0..self.map.res.len() {
            if self.map.terrain[t] == WATER { sea += 1 }
            match self.map.res[t] { R_FISH => fish.push(t), R_GAME => game += 1, _ => {} }
        }
        // Logistic growth: fastest at half of what the water can hold, slow when nearly empty.
        let (cap, have) = (sea / 28, fish.len() as i32);
        if sea > 0 && have < cap && self.rng.below(cap * cap) < 4 * (have + 1) * (cap - have) {
            // Usually near an existing shoal, sometimes anywhere.
            let near = if fish.is_empty() || self.rng.below(4) == 0 { self.rng.below(n * n) as usize } else { fish[self.rng.below(have) as usize] };
            let (x, y) = self.map.xy(near);
            let (dx, dy) = (self.rng.range(-5, 5), self.rng.range(-5, 5));
            self.map.wildlife(x + dx, y + dy, R_FISH);
        }
        // Game keeps to woodland edges nobody has settled.
        if game < n / 3 {
            for _ in 0..6 {
                let t = self.rng.below(n * n) as usize;
                if self.control[t] == 0 && self.map.cover[t] > 0 && self.map.res[t] == R_NONE && self.first[t] == 0 {
                    let (x, y) = self.map.xy(t);
                    self.map.wildlife(x, y, R_GAME);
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
            let hope = self.iter().any(|e| e.owner == p && (e.kind == Kind::Villager || matches!(e.kind, Kind::TownCenter | Kind::Barracks | Kind::ArcheryRange | Kind::Stable | Kind::SiegeWorkshop | Kind::Castle | Kind::Dock)));
            if !hope { self.defeat(p) }
        }
        let mut left: Vec<u8> = self.players.iter().filter(|p| p.alive).map(|p| p.team).collect();
        left.sort_unstable();
        left.dedup();
        if left.len() == 1 && self.vis.len() > 1 { self.over = Some(left[0]) }
    }

    /// Fingerprint for detecting machines that have drifted apart.
    pub fn hash(&self) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        let mut mix = |v: i64| h = (h ^ v as u64).wrapping_mul(0x100_0000_01b3);
        mix(self.tick as i64);
        for e in self.iter() {
            for v in [e.id as i64, e.x as i64, e.y as i64, e.hp as i64, e.owner as i64, e.carry as i64] { mix(v) }
            if e.kind.is_gate() { mix(e.ajar as i64 * 2 + e.locked as i64) }
        }
        for p in &self.players { p.res.iter().for_each(|r| mix(*r as i64)) }
        self.market.price.iter().for_each(|r| mix(*r as i64));
        h
    }
}
