//! Pathfinding with shared distance fields: everyone heading for the same place reuses one search.
use crate::map::Map;
use std::collections::BTreeMap;

pub const FAR: u16 = u16::MAX;
/// Extra search depth beyond the unit that asked, so its companions are covered too.
const SLACK: u16 = 60;

pub struct Field {
    dist: Vec<u16>,
    full: bool,
    version: u32,
    born: u32,
    used: u32,
}

/// (goal tile or building id, is building, domain)
pub type Key = (u32, bool, u8);

#[derive(Default)]
pub struct Nav {
    fields: BTreeMap<Key, Field>,
    spare: Vec<Vec<u16>>,
    /// Tiles to visit as y << 16 | x, which saves dividing, by distance modulo 8.
    buckets: Vec<Vec<u32>>,
    /// Connected areas walked so far, by domain, for the map version beside them. When a gate shuts, a whole army asks at once.
    areas: (u32, Vec<(u8, Vec<bool>)>),
    pub searches: u64,
}

pub enum Step { To(usize), Here, Unreachable }

const DIRS: [(i32, i32); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];

/// Tiles reachable in one step, with cost. Diagonals may not cut corners.
fn neighbours(m: &Map, t: usize, dom: u8, mut f: impl FnMut(usize, u16)) {
    let (x, y) = m.xy(t);
    let mut ok = [false; 4];
    for (i, (dx, dy)) in DIRS.iter().enumerate() {
        let (nx, ny) = (x + dx, y + dy);
        if !m.inside(nx, ny) { continue }
        let u = m.idx(nx, ny);
        if i < 4 {
            ok[i] = m.open(u, dom);
            if ok[i] { f(u, 5) }
        } else if ok[if *dx > 0 { 0 } else { 1 }] && ok[if *dy > 0 { 2 } else { 3 }] && m.open(u, dom) {
            f(u, 7);
        }
    }
}

/// Every tile connected to `start`, which need not be open itself.
fn area(m: &Map, start: usize, dom: u8) -> Vec<bool> {
    let mut seen = vec![false; m.terrain.len()];
    let mut stack = vec![m.xy(start)];
    seen[start] = true;
    while let Some((x, y)) = stack.pop() {
        for (dx, dy) in &DIRS[..4] {
            let (x, y) = (x + dx, y + dy);
            if !m.inside(x, y) { continue }
            let u = m.idx(x, y);
            if !seen[u] && m.open(u, dom) { seen[u] = true; stack.push((x, y)) }
        }
    }
    seen
}

impl Nav {
    fn build(&mut self, m: &Map, key: Key, goals: &[usize], from: Option<usize>, tick: u32) {
        self.searches += 1;
        let mut dist = match self.fields.remove(&key) {
            Some(f) => f.dist,
            None => self.spare.pop().unwrap_or_default(),
        };
        dist.clear();
        dist.resize(m.terrain.len(), FAR);
        self.buckets.resize(8, vec![]);
        self.buckets.iter_mut().for_each(Vec::clear);
        for &g in goals {
            dist[g] = 0;
            let (x, y) = m.xy(g);
            self.buckets[0].push((y as u32) << 16 | x as u32);
        }
        let (mut d, mut idle, mut limit, mut full) = (0u16, 0, FAR - 8, true);
        while idle < 8 {
            let b = d as usize % 8;
            if self.buckets[b].is_empty() {
                idle += 1;
                d += 1;
                continue;
            }
            idle = 0;
            if d > limit { full = false; break }
            let mut list = std::mem::take(&mut self.buckets[b]);
            for &p in &list {
                let (x, y) = ((p & 0xffff) as i32, (p >> 16) as i32);
                let t = m.idx(x, y);
                if dist[t] != d { continue }
                if from == Some(t) { limit = limit.min(d + SLACK) }
                let mut ok = [false; 4];
                for (i, (dx, dy)) in DIRS.iter().enumerate() {
                    let (nx, ny) = (x + dx, y + dy);
                    if !m.inside(nx, ny) || (i > 3 && !(ok[(*dx < 0) as usize] && ok[2 + (*dy < 0) as usize])) { continue }
                    let (u, c) = (m.idx(nx, ny), d + if i < 4 { 5 } else { 7 });
                    let old = dist[u];
                    // Whatever has been reached is open, except the goals themselves; a diagonal that gains nothing needs no look.
                    if i > 3 && old <= c { continue }
                    if !(old != FAR && old != 0 || m.open(u, key.2)) { continue }
                    if i < 4 { ok[i] = true }
                    if c < old {
                        dist[u] = c;
                        self.buckets[c as usize % 8].push((ny as u32) << 16 | nx as u32);
                    }
                }
            }
            list.clear();
            self.buckets[b] = list;
            d += 1;
        }
        self.fields.insert(key, Field { dist, full, version: m.version, born: tick, used: tick });
    }

    /// Next tile from `t` towards the goals. `goals` is only called when a new search is needed.
    pub fn step(&mut self, m: &Map, key: Key, t: usize, tick: u32, goals: impl Fn() -> Vec<usize>) -> Step {
        for attempt in 0..3 {
            let stale = match self.fields.get(&key) {
                None => { self.build(m, key, &goals(), Some(t), tick); continue }
                Some(f) => f.version != m.version,
            };
            let f = self.fields.get_mut(&key).unwrap();
            f.used = tick;
            if f.dist[t] == FAR {
                if f.full && !stale { return Step::Unreachable }
                // A partial field simply may not have reached us yet.
                if f.full && f.born + 40 > tick { return Step::Unreachable }
                self.build(m, key, &goals(), None, tick);
                continue;
            }
            if f.dist[t] == 0 { return Step::Here }
            if stale && f.born + 200 < tick {
                self.build(m, key, &goals(), Some(t), tick);
                continue;
            }
            let here = f.dist[t];
            let (mut best, mut to) = (here, None);
            neighbours(m, t, key.2, |u, _| if f.dist[u] < best { best = f.dist[u]; to = Some(u) });
            match to {
                Some(u) => return Step::To(u),
                // Next to a building or resource goal, which is itself not walkable.
                None if here <= 7 => return Step::Here,
                None if attempt < 2 && stale => self.build(m, key, &goals(), Some(t), tick),
                None => return Step::Unreachable,
            }
        }
        Step::Unreachable
    }

    /// The tile nearest to (gx, gy) among those that can be reached from `start` without diagonal steps.
    pub fn closest(&mut self, m: &Map, start: usize, dom: u8, gx: i32, gy: i32) -> usize {
        // Somebody built over may be standing between two areas; what is reached from there holds for nobody else.
        let own = (!m.open(start, dom)).then(|| area(m, start, dom));
        let seen = own.as_ref().unwrap_or_else(|| self.known(m, start, dom));
        let mut best = (i32::MAX, start);
        // Rings around the goal, until the next one is farther than what was found.
        for r in 0..m.n {
            if r * r > best.0 { break }
            for y in (gy - r).max(0)..=(gy + r).min(m.n - 1) {
                let edge = (y - gy).abs() == r;
                for x in (gx - r..=gx + r).step_by(if edge || r == 0 { 1 } else { 2 * r as usize }) {
                    if x < 0 || x >= m.n || !seen[m.idx(x, y)] { continue }
                    best = best.min(((x - gx).pow(2) + (y - gy).pow(2), m.idx(x, y)));
                }
            }
        }
        best.1
    }

    /// Everything connected to an open tile.
    pub(crate) fn known(&mut self, m: &Map, start: usize, dom: u8) -> &Vec<bool> {
        if self.areas.0 != m.version { self.areas = (m.version, vec![]) }
        let i = self.areas.1.iter().position(|a| a.0 == dom && a.1[start]).unwrap_or_else(|| {
            self.areas.1.push((dom, area(m, start, dom)));
            self.areas.1.len() - 1
        });
        &self.areas.1[i].1
    }

    /// Drops every search, for when the way changes and nobody should follow an old one.
    pub fn forget(&mut self) { self.fields.clear() }

    pub fn prune(&mut self, tick: u32) {
        let old: Vec<Key> = self.fields.iter().filter(|(_, f)| f.used + 200 < tick).map(|(k, _)| *k).collect();
        for k in old {
            if let Some(f) = self.fields.remove(&k) {
                if self.spare.len() < 32 { self.spare.push(f.dist) }
            }
        }
    }
}

/// The shared floods and the ring search find what a search over every connected tile would, also from a closed tile.
#[test]
fn closest_tile_matches_a_full_search() {
    let mut m = crate::map::generate(crate::lands::MapKind::River, Default::default(), 4, 5).0;
    for i in 0..m.n { let t = m.idx(i, m.n / 3); m.occ[t] = 1 }
    let (mut nav, mut rng) = (Nav::default(), crate::map::Rng::new(9));
    for _ in 0..60 {
        let (start, gx, gy) = (rng.below(m.n * m.n) as usize, rng.below(m.n), rng.below(m.n));
        let all = area(&m, start, 0);
        let want = (0..all.len()).filter(|&t| all[t]).min_by_key(|&t| { let (x, y) = m.xy(t); ((x - gx).pow(2) + (y - gy).pow(2), t) });
        assert_eq!(Some(nav.closest(&m, start, 0, gx, gy)), want);
    }
}
