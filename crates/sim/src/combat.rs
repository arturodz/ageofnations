//! Fighting: who to attack, how hard a blow lands, and the tactics that change it.
use crate::{data::*, map::*, units::body, world::*};

/// Hits older than this no longer count towards encirclement.
const PRESSURE: u32 = 60;
/// Distance a horseman must cover for a charge.
const CHARGE_RUN: i32 = 4 * FP;
/// Ticks a spearman must stand to brace.
const BRACE: i32 = 20;
/// Height difference that counts as high ground.
pub const HILL: i32 = 5;

/// Tactical damage percentage and the most notable reason for it.
pub fn tactics(w: &World, t: &Ent, prof: &Prof, now: u32) -> (i32, &'static str) {
    let (mut pct, mut label) = (100, "");
    let (dx, dy) = (prof.pos.0 - t.x, prof.pos.1 - t.y);
    if !t.kind.is_building() && !t.kind.is_ship() && t.kind.is_military() {
        // Cosine between where the target looks and where the blow comes from, in 1024ths.
        let cos = (t.face.0 as i64 * dx as i64 + t.face.1 as i64 * dy as i64) / dist(dx, dy).max(1) as i64;
        if cos < -500 { pct += 40; label = "Rear attack" } else if cos < 250 { pct += 20; label = "Flanked" }
    }
    let sides = t.hit_from.iter().filter(|&&h| h != 0 && h + PRESSURE > now).count();
    if sides >= 3 { pct += 20; label = "Surrounded" }
    if !prof.kind.is_ship() && !t.kind.is_ship() {
        let climb = w.height_at(prof.pos.0, prof.pos.1) - w.height_at(t.x, t.y);
        if climb >= HILL {
            pct += if climb >= 2 * HILL { 30 } else { 20 };
            if label.is_empty() { label = "High ground" }
        } else if climb <= -HILL { pct -= 20 }
    }
    if prof.pierce && !t.kind.is_building() && w.map.cover[w.map.tile_at(t.x, t.y)] >= 2 { pct -= 25 }
    (pct, label)
}

impl World {
    /// Gap between a unit's position and the edge of an entity.
    pub fn gap(&self, x: i32, y: i32, t: &Ent) -> i32 {
        let half = BASE[t.kind as usize].size * FP / 2;
        if half == 0 { return (dist(t.x - x, t.y - y) - FP / 4).max(0) }
        let (nx, ny) = self.nearest(x, y, t);
        dist(nx - x, ny - y)
    }

    /// How far `e` can strike at `t`. Shooting downhill carries a tile further, uphill half a tile less.
    pub fn reach(&self, e: &Ent, t: &Ent) -> i32 {
        let r = self.stat(e).range;
        if r == 0 {
            // An arm's length between bodies, however large they are.
            return if e.kind.is_ship() { FP } else if t.kind.is_building() { FP / 2 } else { body(e.kind) + body(t.kind) - FP / 12 }
        }
        let climb = if r < 20 || e.kind.is_ship() || t.kind.is_ship() || e.kind == Kind::Monk { 0 } else { self.height_at(e.x, e.y) - self.height_at(t.x, t.y) };
        r * FP / 10 + if climb >= HILL { FP } else if climb <= -HILL { -FP / 2 } else { 0 }
    }

    pub(crate) fn prof(&self, e: &Ent) -> Prof {
        let s = self.stat(e);
        Prof {
            kind: e.kind, owner: e.owner, src: e.id, atk: s.atk, pierce: s.pierce, bonus: s.bonus, splash: s.splash, pos: (e.x, e.y),
            charge: e.run >= CHARGE_RUN && s.class & class::MCAV != 0 && s.range == 0,
            // Only ground troops fighting hand to hand can take captives.
            capture: e.capture && s.range == 0 && s.class & (class::INF | class::MCAV) != 0,
        }
    }

    /// Best enemy within `r` tiles that this unit should fight on its own initiative.
    pub(crate) fn spot(&self, e: &Ent, r: i32, buildings: bool) -> u32 {
        let team = self.players[e.owner as usize].team as usize;
        let s = self.stat(e);
        let ram = e.kind == Kind::Ram;
        let (cx, cy) = (e.x / FP, e.y / FP);
        let mut best = (i32::MAX, 0);
        let min = s.min_range * FP / 10;
        if !ram {
            for y in (cy - r).max(0)..=(cy + r).min(self.map.n - 1) {
                for x in (cx - r).max(0)..=(cx + r).min(self.map.n - 1) {
                    let t = self.map.idx(x, y);
                    let mut i = self.first[t];
                    if i == 0 || self.vis[team][t] != 2 { continue }
                    while i != 0 {
                        let slot = i as usize - 1;
                        i = self.after[slot];
                        let Some(o) = &self.ents[slot] else { continue };
                        if !self.hostile(e.owner, o.owner) || o.kind.is_livestock() { continue }
                        // Melee soldiers cannot reach ships from land, nor the reverse.
                        if o.kind.is_ship() != e.kind.is_ship() && s.range < 20 { continue }
                        let d = dist(o.x - e.x, o.y - e.y);
                        if d > r * FP || d < min { continue }
                        let mut v = d;
                        let oc = BASE[o.kind as usize].class;
                        // Prefer the enemies this unit is made to beat.
                        if s.bonus.iter().any(|b| b.0 & oc != 0 && b.1 > 2) { v -= FP * 3 / 2 }
                        if o.kind == Kind::Villager { v += if e.capture { -FP } else { FP * 2 } }
                        if o.kind == Kind::Monk { v -= 2 * FP }
                        if v < best.0 { best = (v, o.id) }
                    }
                }
            }
        }
        if best.1 == 0 && buildings {
            for y in (cy - r).max(0)..=(cy + r).min(self.map.n - 1) {
                for x in (cx - r).max(0)..=(cx + r).min(self.map.n - 1) {
                    let t = self.map.idx(x, y);
                    if self.map.occ[t] == 0 || self.vis[team][t] != 2 { continue }
                    let Some(o) = self.get(self.map.occ[t]) else { continue };
                    if !self.hostile(e.owner, o.owner) { continue }
                    let d = self.gap(e.x, e.y, o);
                    if d < min { continue }
                    let v = d + if o.kind.is_wall() { 6 * FP } else if o.kind == Kind::Farm { 5 * FP } else if matches!(o.kind, Kind::Tower | Kind::Castle | Kind::TownCenter) { 0 } else { 2 * FP };
                    if v < best.0 { best = (v, o.id) }
                }
            }
        }
        best.1
    }

    /// Fights `id` if it is in reach. Returns false when the attacker has to get closer.
    pub(crate) fn strike(&mut self, e: &mut Ent, id: u32) -> bool {
        let Some(t) = self.get(id) else { return false };
        let reach = self.reach(e, t);
        let d = self.gap(e.x, e.y, t);
        if d > reach { return false }
        let (tx, ty, tb) = (t.x, t.y, t.kind.is_building());
        let s = *self.stat(e);
        if !e.kind.is_building() {
            let (dx, dy) = (tx - e.x, ty - e.y);
            let l = dist(dx, dy).max(1);
            e.face = ((dx as i64 * 1024 / l as i64) as i32, (dy as i64 * 1024 / l as i64) as i32);
        }
        e.anim = Anim::Fight;
        if e.cooldown > 0 { return true }
        if s.min_range > 0 && d < s.min_range * FP / 10 { return true }
        e.cooldown = (s.reload * GSEC / 10).max(4);
        let prof = self.prof(e);
        e.run = 0;
        if e.kind == Kind::DemoShip {
            e.hp = 0;
            self.splash(&prof, e.x, e.y, 0);
            return true;
        }
        if s.range >= 20 || s.pierce {
            // Boulders fly slowly enough to dodge; arrows always find their mark.
            let speed = if s.splash > 0 { FP * 4 / 10 } else { FP * 7 / 10 };
            for i in 0..s.arrows {
                let edge = if tb { FP / 3 } else { 0 };
                self.shots.push(Shot { from: (e.x, e.y), to: (tx + i * edge / 2, ty - i * edge / 3), launched: self.tick + i as u32 * 2, lands: self.tick + i as u32 * 2 + 1 + (d / speed) as u32, target: id, prof });
            }
            self.events.push(Event::Shoot { kind: e.kind, x: e.x, y: e.y });
        } else {
            self.events.push(Event::Strike { kind: e.kind, x: tx, y: ty });
            if self.hit(id, &prof, 100) { e.hp -= self.counter_charge(id, &prof) }
        }
        true
    }

    /// Damage a braced spearman deals back to a horseman charging into the points.
    fn counter_charge(&self, id: u32, prof: &Prof) -> i32 {
        let Some(t) = self.get(id) else { return 0 };
        let s = self.stat(t);
        damage(s.atk, false, &s.bonus, &self.players[prof.owner as usize].stats[prof.kind as usize])
    }

    /// Lands one blow. Returns true if a charge broke on braced spears.
    pub(crate) fn hit(&mut self, id: u32, prof: &Prof, share: i32) -> bool {
        let now = self.tick;
        let Some(t) = self.get(id) else { return false };
        let ts = *self.stat(t);
        let (dx, dy) = (prof.pos.0 - t.x, prof.pos.1 - t.y);
        let side = if dx.abs() > dy.abs() { (dx > 0) as usize } else { 2 + (dy > 0) as usize };
        self.get_mut(id).unwrap().hit_from[side] = now.max(1);
        let t = self.get(id).unwrap();
        let (mut pct, mut label) = tactics(self, t, prof, now);
        let front = (t.face.0 as i64 * dx as i64 + t.face.1 as i64 * dy as i64) > 0;
        let braced = prof.charge && ts.class & class::SPEAR != 0 && t.still >= BRACE && front;
        if braced { label = "Braced!" } else if prof.charge && !t.kind.is_building() {
            // Momentum: a charge downhill hits far harder than one uphill.
            pct += 60 + (self.height_at(prof.pos.0, prof.pos.1) - self.height_at(t.x, t.y)).clamp(-HILL, HILL) * 6;
            if label.is_empty() || label == "High ground" { label = "Charge" }
        }
        let dmg = (damage(prof.atk, prof.pierce, &prof.bonus, &ts) * pct / 100 * share / 100).max(1);
        let (owner, kind, x, y) = (t.owner, t.kind, t.x, t.y);
        if !label.is_empty() && !t.kind.is_building() { self.events.push(Event::Tactic { label, x, y, owner: prof.owner, victim: owner }) }
        self.events.push(Event::Attacked { owner, x, y });
        let src_alive = self.get(prof.src).is_some() || prof.src != 0;
        let t = self.get_mut(id).unwrap();
        t.hp -= dmg;
        // Idle soldiers answer whoever struck them.
        if src_alive && t.target == 0 && matches!(t.order, Order::Idle) && kind.is_military() && ts.atk > 0 { t.target = prof.src }
        if t.hp <= 0 {
            if kind == Kind::Villager && prof.capture && self.capture(id, prof.owner) { return braced }
            self.kill(id, prof.owner);
        }
        braced
    }

    pub(crate) fn splash(&mut self, prof: &Prof, x: i32, y: i32, main: u32) {
        let r = prof.splash * FP / 10;
        let near: Vec<(u32, i32)> = self.iter()
            .filter(|o| o.id != prof.src && self.hostile(prof.owner, o.owner))
            .map(|o| (o.id, self.gap(x, y, o)))
            .filter(|h| h.1 <= r)
            .collect();
        for (id, d) in near {
            let share = if id == main || d < r / 3 { 100 } else { 100 - 60 * d / r.max(1) };
            self.hit(id, prof, share);
        }
    }

    pub(crate) fn land_shots(&mut self) {
        let mut shots = std::mem::take(&mut self.shots);
        let now = self.tick;
        shots.retain(|s| {
            if s.lands > now { return true }
            if s.prof.splash > 0 { self.splash(&s.prof, s.to.0, s.to.1, 0) } else { self.hit(s.target, &s.prof, 100); }
            false
        });
        // Anything fired while landing (nothing today) would be kept.
        shots.append(&mut self.shots);
        self.shots = shots;
    }

    /// Turns a beaten villager into a captive if there is housing. Freed captives return to full strength.
    fn capture(&mut self, id: u32, by: u8) -> bool {
        let pl = &self.players[by as usize];
        if pl.pop >= pl.cap { return false }
        let from = self.get(id).unwrap().owner;
        // Loot: what the villager carried and a little of what the owner has stored.
        for r in [FOOD, WOOD, GOLD] {
            let n = self.players[from as usize].res[r].clamp(0, 15);
            self.players[from as usize].res[r] -= n;
            self.players[by as usize].res[r] += n;
        }
        self.players[by as usize].pop += 1;
        let full = self.players[by as usize].stats[Kind::Villager as usize].hp;
        let team = self.players[by as usize].team;
        let home = self.get(id).unwrap().captive;
        let freed = home > 0 && self.players[home as usize - 1].team == team;
        let e = self.get_mut(id).unwrap();
        let (x, y, load, what) = (e.x, e.y, e.carry / SC, stock_of(e.carry_res));
        e.captive = if freed { 0 } else if home > 0 { home } else { from + 1 };
        e.hp = full / 2;
        self.players[by as usize].res[what] += load;
        self.transfer(id, by);
        self.events.push(Event::Captured { owner: by, from, x, y });
        true
    }

    /// Hands an entity to another player with a clean slate.
    pub(crate) fn transfer(&mut self, id: u32, to: u8) {
        let Some(e) = self.get_mut(id) else { return };
        e.owner = to;
        e.queue.clear();
        e.start(Order::Idle);
        e.job = None;
        e.carry = 0;
        e.capture = false;
        e.cooldown = 0;
        e.prog = 0;
    }
}
