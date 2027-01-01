//! How a match is won and how it begins: relics, Wonders, kings, the hill, scores, and the truce.
use crate::{beasts::walk, data::*, map::*, units::*, world::*};
use serde::{Deserialize, Serialize};

/// What decides a match. Whoever is the last side left wins under any of them.
#[derive(Clone, Copy, Default, PartialEq, Debug, Serialize, Deserialize)]
pub enum Victory {
    /// Also by a Wonder that stands for a while, or by holding every relic for as long.
    #[default]
    Standard,
    Conquest,
    /// Everybody has a king, and is out without him.
    Regicide,
    /// The side that holds the middle of the map.
    Hill,
    /// The first side to an average score of so many points a player.
    Points(u16),
    /// The side with the best average score after so many minutes.
    Time(u8),
}
/// What can be chosen: a server takes nothing else.
pub const VICTORIES: [Victory; 11] = { use Victory::*; [Standard, Conquest, Regicide, Hill, Points(5_000), Points(10_000), Points(20_000), Time(20), Time(30), Time(45), Time(60)] };

#[derive(Clone, Copy, Default, PartialEq, Debug, Serialize, Deserialize)]
pub enum Start {
    #[default]
    Normal,
    /// Scattered villagers and no town center, but the price of one.
    Nomad,
    /// Full stores and every age reached.
    Rich,
    /// No blows between players for so many minutes.
    Treaty(u8),
}
pub const STARTS: [Start; 6] = { use Start::*; [Normal, Nomad, Rich, Treaty(10), Treaty(20), Treaty(30)] };

#[derive(Clone, Copy, Default, PartialEq, Debug, Serialize, Deserialize)]
pub struct Rules { pub victory: Victory, pub start: Start }
impl Rules {
    /// Whether these are among the choices there are, and not made up by a stranger.
    pub fn valid(&self) -> bool { VICTORIES.contains(&self.victory) && STARTS.contains(&self.start) }
}
impl Victory {
    pub fn name(self) -> String {
        match self { Victory::Standard => "Standard".into(), Victory::Conquest => "Conquest".into(), Victory::Regicide => "Regicide".into(), Victory::Hill => "Hold the Hill".into(), Victory::Points(n) => format!("{n} points"), Victory::Time(m) => format!("Score at {m}:00") }
    }
    pub fn about(self) -> &'static str {
        match self {
            Victory::Standard => "Defeat everybody, or keep a Wonder standing or every relic in your monasteries for ten minutes",
            Victory::Conquest => "Defeat everybody: no Wonders, and relics bring only gold",
            Victory::Regicide => "Everybody has a king. Whoever loses theirs is out",
            Victory::Hill => "Keep soldiers, and nobody else's, by the monument in the middle for eight minutes",
            Victory::Points(_) => "The first side whose players reach this score on average",
            Victory::Time(_) => "The side whose players have the best average score when time is up",
        }
    }
}
impl Start {
    pub fn name(self) -> String { match self { Start::Normal => "Normal".into(), Start::Nomad => "Nomad".into(), Start::Rich => "Full Stores".into(), Start::Treaty(m) => format!("Treaty, {m} min") } }
    pub fn about(self) -> &'static str {
        match self {
            Start::Normal => "A town center, a few villagers and a scout",
            Start::Nomad => "Scattered villagers who carry the price of a town center: settle where you like",
            Start::Rich => "Huge stores, and the Imperial Age from the first minute",
            Start::Treaty(_) => "Nobody can hurt another player until the truce ends",
        }
    }
}

/// What brought the victory.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum How { Conquest, Wonder, Relics, Regicide, Hill, Score }

/// A side on its way to winning, unless somebody does something about it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Clock {
    pub how: How,
    pub team: u8,
    /// The Wonder, or 0.
    pub of: u32,
    /// The tick it wins at.
    pub ends: u32,
    /// Stands still: the hill is empty or fought over.
    pub stays: bool,
}

/// A relic: on the ground, or with whoever `by` is: a monk, or a monastery.
#[derive(Clone, Copy, Debug)]
pub struct Relic {
    pub x: i32,
    pub y: i32,
    pub by: u32,
    /// Teams that have seen it lying there.
    pub seen: u8,
}

const MINUTE: u32 = 60 * TICKS_PER_SEC;
/// How long a Wonder stands or all relics are held to win, and how long the hill.
pub const WAIT: u32 = 10 * MINUTE;
pub const HOLD: u32 = 8 * MINUTE;
/// How far from the monument soldiers hold it.
pub const HILL_REACH: i32 = 6 * FP;
/// Tiles along each side of the monument.
pub const MONUMENT: i32 = 2;
/// Ticks a relic in a monastery takes to bring one gold: a little more than a villager mines.
pub const TITHE: u32 = 4 * GSEC as u32;

/// Ground with room for the monument near the middle of the map, and as far to walk for everybody as can be.
fn middle(m: &Map, steps: &[Vec<i32>]) -> Option<(i32, i32)> {
    let c = m.n / 2;
    let free = |x: i32, y: i32| (-1..=MONUMENT).all(|b| (-1..=MONUMENT).all(|a| m.inside(x + a, y + b) && steps.iter().all(|s| s[m.idx(x + a, y + b)] < i32::MAX)));
    let odds = |t: usize| { let far = steps.iter().map(|s| s[t]); far.clone().max().unwrap_or(0) - far.min().unwrap_or(0) };
    (0..m.terrain.len()).map(|t| (m.xy(t), t)).filter(|&((x, y), _)| free(x, y)).min_by_key(|&((x, y), t)| (odds(t) + dist(x - c, y - c), t)).map(|t| t.0)
}

/// Where relics lie: for every player as many as for the others and as far away, and one in the middle.
fn spread(m: &Map, starts: &[(i32, i32)], steps: &[Vec<i32>], mid: Option<(i32, i32)>, seed: u64) -> Vec<(i32, i32)> {
    let mut rng = Rng::new(seed ^ 0x5AC4ED);
    let mut v: Vec<(i32, i32)> = mid.into_iter().collect();
    let rings: &[(i32, i32)] = if starts.len() < 4 { &[(34, 24), (24, 14)] } else { &[(28, 14)] };
    for &(far, near) in rings {
        let turn = rng.below(32);
        let found = (near..=far).rev().find_map(|d| {
            let mut taken: Vec<(i32, i32)> = vec![];
            for (i, s) in starts.iter().enumerate() {
                let spot = (0..32).map(|a| (s.0 + 2 + d * cos32(a * 5 + turn) / 1024, s.1 + 2 + d * sin32(a * 5 + turn) / 1024)).find(|&(x, y)| {
                    let apart = |q: &(i32, i32), r: i32| (q.0 - x).pow(2) + (q.1 - y).pow(2) >= r * r;
                    x > 2 && y > 2 && x < m.n - 3 && y < m.n - 3 && steps[i][m.idx(x, y)] <= 2 * d && starts.iter().enumerate().all(|(j, t)| j == i || apart(t, d + 3)) && v.iter().chain(&taken).all(|q| apart(q, 8))
                });
                taken.push(spot?);
            }
            Some(taken)
        });
        v.extend(found.into_iter().flatten());
    }
    v
}

impl World {
    /// Lays out what the rules ask for, once towns and animals are in place.
    pub(crate) fn set_up(&mut self, starts: &[(i32, i32)], seed: u64) {
        let steps: Vec<Vec<i32>> = starts.iter().map(|&s| walk(&self.map, s)).collect();
        // Where nobody can walk to everybody, the middle is the island nearest to it, and everybody needs a ship.
        let land = |s: &(i32, i32)| self.isles[self.map.idx(s.0, s.1)];
        let mid = if starts.iter().all(|s| land(s) == land(&starts[0])) { middle(&self.map, &steps) } else { let c = self.nearest_open(self.map.n * FP / 2, self.map.n * FP / 2, BEAST_DOM); middle(&self.map, &[walk(&self.map, (c.0 / FP, c.1 / FP))]) };
        self.relics = spread(&self.map, starts, &steps, mid, seed).into_iter().map(|(x, y)| Relic { x: x * FP + FP / 2, y: y * FP + FP / 2, by: 0, seen: 0 }).collect();
        if self.rules.victory == Victory::Hill {
            if let Some((x, y)) = mid {
                // No entity: nobody owns it and nothing harms it. It only stands in the way.
                for i in 0..MONUMENT * MONUMENT { let t = self.map.idx(x + i % MONUMENT, y + i / MONUMENT); self.map.occ[t] = u32::MAX }
                self.map.version += 1;
                self.hill = Some((x * FP + MONUMENT * FP / 2, y * FP + MONUMENT * FP / 2));
                // The relic that would lie under it moves beside it.
                for i in 0..self.relics.len() { let r = self.relics[i]; (self.relics[i].x, self.relics[i].y) = self.nearest_open(r.x, r.y, BEAST_DOM) }
            }
        }
    }

    // --- Relics ---

    pub fn carries(&self, id: u32) -> bool { self.relics.iter().any(|r| r.by == id) }
    /// A monk goes to where a relic lies, takes it up, and unless there is more to do carries it to the nearest monastery.
    pub(crate) fn fetch(&mut self, e: &mut Ent, i: usize) {
        let Some(r) = self.relics.get(i).copied().filter(|r| r.by == 0) else { return e.next() };
        if self.carries(e.id) { return e.next() }
        match self.travel(e, Goal::Pt { x: r.x, y: r.y, gx: r.x, gy: r.y }, TOUCH, 0) {
            Trip::Going => {}
            Trip::Lost => e.next(),
            Trip::There => {
                (self.relics[i].by, self.relics[i].seen) = (e.id, 0);
                self.events.push(Event::Relic { owner: e.owner, kept: false, x: e.x, y: e.y });
                match self.cloister(e) { Some(b) if e.queue.is_empty() => e.start(Order::Enter(b)), _ => e.next() }
            }
        }
    }
    /// The nearest monastery that would take in what a monk carries.
    pub fn cloister(&self, e: &Ent) -> Option<u32> {
        self.iter().filter(|b| self.keeps(e.owner, b)).map(|b| (b.owner != e.owner, self.gap(e.x, e.y, b), b.id)).min().map(|b| b.2)
    }
    pub fn keeps(&self, p: u8, b: &Ent) -> bool { b.kind == Kind::Monastery && b.done && !self.hostile(p, b.owner) }
    pub(crate) fn stow(&mut self, e: &mut Ent, b: u32) {
        if !self.get(b).is_some_and(|b| self.keeps(e.owner, b)) { return e.next() }
        match self.travel(e, Goal::Ent(b), TOUCH, 0) {
            Trip::Going => {}
            Trip::Lost => e.next(),
            Trip::There => {
                let owner = self.get(b).unwrap().owner;
                for r in self.relics.iter_mut().filter(|r| r.by == e.id) { r.by = b }
                self.events.push(Event::Relic { owner, kept: true, x: e.x, y: e.y });
                e.next();
            }
        }
    }
    /// Whoever had relics is gone: they lie where that was.
    pub(crate) fn let_fall(&mut self, e: &Ent) {
        for i in 0..self.relics.len() { if self.relics[i].by == e.id {
            let (x, y) = self.nearest_open(e.x, e.y, BEAST_DOM);
            self.relics[i] = Relic { x, y, by: 0, seen: 0 };
        } }
    }
    /// What relics in monasteries bring their keepers.
    pub(crate) fn tithe(&mut self) {
        if self.tick % TITHE != 0 { return }
        for i in 0..self.relics.len() {
            let Some(p) = self.get(self.relics[i].by).filter(|b| b.kind.is_building()).map(|b| b.owner as usize) else { continue };
            self.players[p].res[GOLD] += 1;
            self.players[p].gathered[GOLD] += 1;
        }
    }
    /// How many relics a player's monasteries keep.
    pub fn treasure(&self, p: u8) -> usize { self.relics.iter().filter(|r| self.get(r.by).is_some_and(|b| b.kind.is_building() && b.owner == p)).count() }

    // --- Truce ---

    /// The tick the truce of a treaty ends, or 0.
    pub fn truce(&self) -> u32 { if let Start::Treaty(m) = self.rules.start { m as u32 * MINUTE } else { 0 } }
    /// Whether enemies may not touch each other yet.
    pub fn peace(&self, a: u8, b: u8) -> bool { self.tick < self.truce() && a != NOBODY && b != NOBODY && self.hostile(a, b) }

    // --- Who wins ---

    /// A side's score, which a lone player can match.
    pub fn standing(&self, team: u8) -> i32 {
        let side: Vec<i32> = (0..self.players.len() as u8).filter(|&p| self.players[p as usize].team == team).map(|p| self.score(p)).collect();
        side.iter().sum::<i32>() / side.len().max(1) as i32
    }

    /// Winning by other means than outliving everybody. Called every second.
    pub(crate) fn tally(&mut self) {
        match self.rules.victory {
            Victory::Standard => {
                let team = |p: u8| self.players[p as usize].team;
                let mut now: Vec<(How, u8, u32)> = self.iter().filter(|e| e.kind == Kind::Wonder && e.done).map(|e| (How::Wonder, team(e.owner), e.id)).collect();
                let keepers: Option<Vec<u8>> = self.relics.iter().map(|r| self.get(r.by).filter(|b| b.kind.is_building()).map(|b| team(b.owner))).collect();
                if let Some(t) = keepers.and_then(|k| k.first().copied().filter(|t| k.iter().all(|o| o == t))) { now.push((How::Relics, t, 0)) }
                for c in std::mem::take(&mut self.clocks) { if now.contains(&(c.how, c.team, c.of)) { self.clocks.push(c) } else { self.events.push(Event::Clock { how: c.how, team: c.team, on: false }) } }
                for (how, team, of) in now { if !self.clocks.iter().any(|c| (c.how, c.team, c.of) == (how, team, of)) { self.set_clock(Clock { how, team, of, ends: self.tick + WAIT, stays: false }) } }
            }
            Victory::Hill => if let Some((x, y)) = self.hill {
                let mut here: Vec<u8> = self.iter().filter(|e| e.owner != NOBODY && e.kind.is_military() && !e.kind.is_ship() && e.inside == 0 && dist(e.x - x, e.y - y) < HILL_REACH).map(|e| self.players[e.owner as usize].team).collect();
                here.sort_unstable();
                here.dedup();
                match (here.as_slice(), self.clocks.first_mut()) {
                    (&[t], Some(c)) if c.team == t => c.stays = false,
                    (&[t], _) => { self.clocks.clear(); self.set_clock(Clock { how: How::Hill, team: t, of: 0, ends: self.tick + HOLD, stays: false }) }
                    (_, Some(c)) => { c.ends += TICKS_PER_SEC; c.stays = true }
                    _ => {}
                }
            },
            Victory::Points(_) | Victory::Time(_) => {
                let mut sides: Vec<(i32, u8)> = self.players.iter().filter(|p| p.alive).map(|p| (self.standing(p.team), p.team)).collect();
                sides.sort_unstable();
                sides.dedup();
                let Some(&(best, team)) = sides.last() else { return };
                let reached = match self.rules.victory { Victory::Points(n) => best >= n as i32, Victory::Time(m) => self.tick >= m as u32 * MINUTE, _ => false };
                // Level at the top: the next point decides.
                if reached && sides.iter().rev().nth(1).is_none_or(|s| s.0 < best) { (self.over, self.won) = (Some(team), How::Score) }
            }
            _ => {}
        }
        if let Some(c) = self.clocks.iter().filter(|c| self.tick >= c.ends).min_by_key(|c| c.ends) { (self.over, self.won) = (Some(c.team), c.how) }
    }
    /// Everybody hears of it, and sees what there is to attack.
    fn set_clock(&mut self, c: Clock) {
        self.events.push(Event::Clock { how: c.how, team: c.team, on: true });
        let kept: Vec<u32> = if c.how == How::Relics { self.relics.iter().map(|r| r.by).collect() } else { vec![c.of] };
        for id in kept { if let Some(b) = self.get_mut(id) { b.seen = u8::MAX } }
        self.clocks.push(c);
    }
}
