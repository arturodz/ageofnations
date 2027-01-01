//! Fighting: who to attack, how hard a blow lands, and the tactics that change it.
use crate::{beasts::THROW, data::*, forecast::{prize, value}, map::*, units::body, world::*};

/// Hits older than this no longer count towards encirclement.
const PRESSURE: u32 = 60;
/// Distance a horseman must cover for a charge.
const CHARGE_RUN: i32 = 4 * FP;
/// Ticks a spearman must stand to brace.
const BRACE: i32 = 20;
/// Ticks without a blow after which the next one opens a new fight.
const CALM: u32 = 15 * GSEC as u32;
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
        } else if climb <= -HILL && !w.levels(prof.owner) { pct -= 20 }
    }
    if prof.pierce && !t.kind.is_building() && w.map.cover[w.map.tile_at(t.x, t.y)] >= 2 { pct -= 25 }
    (pct, label)
}

/// Distance an arrow covers in a tick: slow enough that whoever keeps moving is hard to hit.
pub const ARROW: i32 = FP * 6 / 10;

/// Percent more health and attack, points of attack and armour, points in the first blow, and percent of a last one.
#[derive(Clone, Copy, Default, Debug)]
pub struct Edge { pub hp: i32, pub atk: i32, pub hit: i32, pub armor: [i32; 2], pub ambush: i32, pub parting: i32 }

impl World {
    /// Whether height does not work against this player's units.
    fn levels(&self, p: u8) -> bool { self.players.get(p as usize).is_some_and(|p| p.eco.uphill > 0) }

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
        if e.kind == Kind::Villager && t.owner == NOBODY { return THROW }
        if r == 0 {
            // An arm's length between bodies, however large they are.
            return if e.kind.is_ship() { FP } else if t.kind.is_building() { FP / 2 } else { body(e.kind) + body(t.kind) - FP / 12 }
        }
        let climb = if r < 20 || e.kind.is_ship() || t.kind.is_ship() || e.kind == Kind::Monk { 0 } else { self.height_at(e.x, e.y) - self.height_at(t.x, t.y) };
        r * FP / 10 + if climb >= HILL { FP } else if climb <= -HILL && !self.levels(e.owner) { -FP / 2 } else { 0 }
    }

    /// What the ground under a unit does for it. Buildings get nothing.
    pub fn edge(&self, e: &Ent) -> Edge {
        let Some((h, share)) = self.home(e.owner, e.x, e.y).filter(|_| !e.kind.is_building()) else { return Edge::default() };
        let own = &self.players[self.control[self.map.tile_at(e.x, e.y)] as usize - 1].stats[e.kind as usize].home;
        let of = |n: i32| n * share / 100;
        let g = Edge { hp: of(h.home_hp + own[0]), atk: of(h.home_atk), hit: of(own[1] + if e.kind == Kind::Villager { h.home_vill } else { 0 }), armor: [of(own[2]), of(own[3])], ambush: of(h.ambush), parting: of(h.parting) };
        // One Realm: our own ground goes as far as our embassies.
        let (us, mine) = (&self.players[e.owner as usize], &self.stat(e).home);
        if us.eco.abroad == 0 || us.hosts >> (self.control[self.map.tile_at(e.x, e.y)] - 1) & 1 == 0 { return g }
        let vill = if e.kind == Kind::Villager { us.eco.home_vill } else { 0 };
        Edge { hp: g.hp + us.eco.home_hp + mine[0], atk: g.atk + us.eco.home_atk, hit: g.hit + mine[1] + vill, armor: [g.armor[0] + mine[2], g.armor[1] + mine[3]], ambush: g.ambush + us.eco.ambush, parting: g.parting + us.eco.parting }
    }

    pub(crate) fn prof(&self, e: &Ent) -> Prof {
        let s = self.stat(e);
        let edge = self.edge(e);
        let still = if e.still >= BRACE { s.still[0] } else { 0 };
        let fury = s.fury * (s.hp - e.hp).clamp(0, s.hp) / s.hp.max(1);
        let fresh = e.fought == 0 || self.tick > e.fought + CALM;
        Prof {
            kind: e.kind, owner: e.owner, src: e.id, atk: s.atk + edge.hit + if fresh { edge.ambush + s.first } else { 0 }, home: edge.atk + still + fury, pierce: s.pierce, bonus: s.bonus, splash: s.splash, pos: (e.x, e.y),
            charge: e.run >= CHARGE_RUN && s.class & class::MCAV != 0 && s.range == 0,
            // Only ground troops fighting hand to hand can take captives.
            capture: e.capture && s.range == 0 && s.class & (class::INF | class::MCAV) != 0,
        }
    }

    /// Best enemy within `r` tiles that this unit should fight on its own initiative.
    pub(crate) fn spot(&self, e: &Ent, r: i32, buildings: bool) -> u32 {
        let (foe, mates) = self.spot_foe(e, r);
        if foe != 0 || !buildings { foe } else { self.spot_building(e, r, mates, false) }
    }
    /// The same when the way is blocked: then any building will do.
    pub(crate) fn breach(&self, e: &Ent) -> u32 {
        let (foe, mates) = self.spot_foe(e, 14);
        if foe != 0 { foe } else { self.spot_building(e, 14, mates, true) }
    }

    /// What a soldier gives and takes a second by going for a building, in hundredths of a resource, with so many to share the arrows.
    fn profit(&self, e: &Ent, b: &Ent, mates: i32) -> i32 {
        let (s, t) = (self.stat(e), self.stat(b));
        let given = damage(s.atk, s.pierce, &s.bonus, t) as i64 * s.arrows as i64 * 1000 / s.reload.max(1) as i64 * prize(b.kind, t) as i64 / b.hp.max(1) as i64;
        let taken = if t.atk == 0 { 0 } else { damage(t.atk, t.pierce, &t.bonus, s) as i64 * self.volley(b) as i64 * t.aim as i64 * 10 / t.reload.max(1) as i64 * value(&s.cost) as i64 / (s.hp.max(1) * mates.max(1)) as i64 };
        (given - taken) as i32
    }

    /// The best enemy soldier or villager in sight, and how many of our own soldiers are about.
    fn spot_foe(&self, e: &Ent, r: i32) -> (u32, i32) {
        let mut mates = 1;
        let team = self.players[e.owner as usize].team as usize;
        let s = self.stat(e);
        let ram = matches!(e.kind, Kind::Ram | Kind::Petard);
        let (cx, cy) = (e.x / FP, e.y / FP);
        let mut best = (i32::MAX, 0);
        // From the middle of a building to the foot of its wall is not yet any distance.
        let min = if s.min_range > 0 { s.min_range * FP / 10 + s.size * FP / 2 } else { 0 };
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
                        if !self.hostile(e.owner, o.owner) { mates += o.kind.is_military() as i32; continue }
                        if o.kind.is_livestock() || o.inside != 0 || self.peace(e.owner, o.owner) { continue }
                        // Game is left in peace, and no sermon tames a wolf.
                        if o.owner == NOBODY && (o.kind.beast().is_some_and(|b| b.way != Way::Hunts) || o.carcass()) || e.kind == Kind::Monk && !self.converts(e.owner, o) { continue }
                        // Melee soldiers cannot reach ships from land, nor the reverse.
                        if o.kind.is_ship() != e.kind.is_ship() && s.range < 20 { continue }
                        let d = dist(o.x - e.x, o.y - e.y);
                        if d > r * FP || d < min { continue }
                        let mut v = d;
                        let oc = BASE[o.kind as usize].class;
                        // Prefer the enemies this unit is made to beat.
                        if s.bonus.iter().filter(|b| b.0 & oc != 0).map(|b| b.1).sum::<i32>() > 2 { v -= FP * 3 / 2 }
                        // People first.
                        if o.owner == NOBODY { v += 3 * FP }
                        if o.kind == Kind::Villager { v += if e.capture { -FP } else { FP * 2 } }
                        if matches!(o.kind, Kind::Monk | Kind::King) { v -= 2 * FP }
                        if v < best.0 { best = (v, o.id) }
                    }
                }
            }
        }
        (best.1, mates)
    }

    /// The building in sight that pays best for the way there; none that costs more than it brings, unless `any` will do.
    fn spot_building(&self, e: &Ent, r: i32, mates: i32, any: bool) -> u32 {
        let team = self.players[e.owner as usize].team as usize;
        let (cx, cy, min) = (e.x / FP, e.y / FP, self.stat(e).min_range * FP / 10);
        let mut best = (i32::MAX, 0);
        for y in (cy - r).max(0)..=(cy + r).min(self.map.n - 1) {
            for x in (cx - r).max(0)..=(cx + r).min(self.map.n - 1) {
                let t = self.map.idx(x, y);
                if self.map.occ[t] == 0 || self.vis[team][t] != 2 { continue }
                let Some(o) = self.get(self.map.occ[t]) else { continue };
                if !self.hostile(e.owner, o.owner) || self.peace(e.owner, o.owner) { continue }
                let d = self.gap(e.x, e.y, o);
                if d < min { continue }
                let pays = self.profit(e, o, mates);
                if pays < 0 && !any { continue }
                let v = d + if o.kind.is_wall() { 6 * FP } else if o.kind == Kind::Farm { 5 * FP } else { 2 * FP } - pays.clamp(-800, 800) * FP / 100;
                if v < best.0 { best = (v, o.id) }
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
        let (tx, ty, tb, on) = (t.x, t.y, t.kind.is_building(), t.kind);
        let s = *self.stat(e);
        if !e.kind.is_building() {
            let (dx, dy) = (tx - e.x, ty - e.y);
            let l = dist(dx, dy).max(1);
            e.face = ((dx as i64 * 1024 / l as i64) as i32, (dy as i64 * 1024 / l as i64) as i32);
        }
        e.anim = Anim::Fight;
        if e.cooldown > 0 { return true }
        if s.min_range > 0 && d < s.min_range * FP / 10 { return true }
        e.cooldown = ((s.reload * GSEC + 5) / 10).max(4);
        let prof = self.prof(e);
        e.run = 0;
        e.fought = self.tick.max(1);
        if s.once {
            e.hp = 0;
            // A ship bursts where it is, a charge in the wall it was set against.
            if e.kind.is_ship() { self.splash(&prof, e.x, e.y, 0) } else { self.splash(&prof, tx, ty, id) }
            return true;
        }
        if s.range >= 20 || s.pierce || reach == THROW && e.kind == Kind::Villager {
            let chance = self.chance(e, self.get(id).unwrap(), d, reach);
            let speed = if s.splash > 0 { FP * 4 / 10 } else { ARROW };
            let lim = self.map.n * FP - 1;
            let (mut tx, mut ty, mut d) = (tx, ty, d);
            if s.lead > 0 && !tb {
                let (ax, ay) = self.ahead(self.get(id).unwrap(), d / speed + 1);
                (tx, ty) = ((tx + (ax - tx) * s.lead / 100).clamp(0, lim), (ty + (ay - ty) * s.lead / 100).clamp(0, lim));
                d = dist(tx - e.x, ty - e.y);
            }
            for i in 0..if e.guests.is_empty() { s.arrows } else { self.volley(e) } {
                let edge = if tb { FP / 3 } else { 0 };
                if self.rng.below(100) >= chance {
                    // Beside the mark; whoever stands there may still be unlucky.
                    let a = self.rng.below(32);
                    let off = if s.splash > 0 { self.rng.range(FP * 4 / 10, FP * 14 / 10) } else { self.rng.range(FP * 4 / 10, FP) };
                    let to = ((tx + off * cos32(a) / 1024).clamp(0, lim), (ty + off * sin32(a) / 1024).clamp(0, lim));
                    self.shots.push(Shot { from: (e.x, e.y), to, launched: self.tick + i as u32 * 2, lands: self.tick + i as u32 * 2 + 1 + (d / speed) as u32, target: 0, prof });
                    continue;
                }
                self.shots.push(Shot { from: (e.x, e.y), to: (tx + i * edge / 2, ty - i * edge / 3), launched: self.tick + i as u32 * 2, lands: self.tick + i as u32 * 2 + 1 + (d / speed) as u32, target: id, prof });
            }
            self.events.push(Event::Shoot { kind: e.kind, x: e.x, y: e.y });
        } else {
            self.events.push(Event::Strike { kind: e.kind, on, x: tx, y: ty });
            let last = self.get(id).and_then(|t| { let share = self.edge(t).parting; (share > 0).then(|| (share, self.prof(t))) });
            if s.splash > 0 { self.splash(&prof, tx, ty, id) } else if self.hit(id, &prof, 100) { e.hp -= self.counter_charge(id, &prof) }
            if let Some((share, p)) = last.filter(|_| self.get(id).is_none()) { e.hp -= damage(p.atk, p.pierce, &p.bonus, &s) * share / 100 }
        }
        true
    }

    /// Chance in percent that a shot from `d` away finds its mark. Nobody misses a building with an arrow, but a boulder can go wide.
    pub fn chance(&self, e: &Ent, t: &Ent, d: i32, reach: i32) -> i32 {
        let s = self.stat(e);
        if BASE[e.kind as usize].aim >= 100 || (t.kind.is_building() && s.splash == 0) { return 100 }
        let climb = if e.kind.is_ship() || t.kind.is_ship() { 0 } else { self.height_at(e.x, e.y) - self.height_at(t.x, t.y) };
        let hill = if climb >= HILL { 10 } else if climb <= -HILL && !self.levels(e.owner) { -10 } else { 0 };
        (100 - (100 - s.aim) * d.min(reach) / reach.max(1) + hill).clamp(20, 100)
    }

    /// Where a unit will be in `n` ticks if it keeps walking as it does.
    pub fn ahead(&self, t: &Ent, n: i32) -> (i32, i32) {
        if t.anim != Anim::Walk { return (t.x, t.y) }
        let way = self.pace(t) * n;
        (t.x + t.face.0 * way / 1024, t.y + t.face.1 * way / 1024)
    }

    /// Whether a shot coming down finds the one it was meant for: whoever left its path in time has dodged it.
    pub fn finds(&self, s: &Shot) -> bool {
        let Some(t) = self.get(s.target).filter(|t| t.inside == 0) else { return false };
        if t.kind.is_building() || BASE[s.prof.kind as usize].aim >= 100 { return true }
        let ((vx, vy), (px, py)) = ((s.to.0 - s.from.0, s.to.1 - s.from.1), (t.x - s.from.0, t.y - s.from.1));
        let l = (vx as i64 * vx as i64 + vy as i64 * vy as i64).max(1);
        let k = (vx as i64 * px as i64 + vy as i64 * py as i64).clamp(0, l);
        dist(px - (vx as i64 * k / l) as i32, py - (vy as i64 * k / l) as i32) <= body(t.kind) * 7 / 10 + FP / 10
    }

    /// Someone hostile to `p` standing where a stray arrow comes down.
    fn unlucky(&self, p: u8, x: i32, y: i32) -> Option<u32> {
        let (cx, cy) = (x / FP, y / FP);
        for (a, b) in (cy - 1..=cy + 1).flat_map(|b| (cx - 1..=cx + 1).map(move |a| (a, b))) {
            if !self.map.inside(a, b) { continue }
            let mut i = self.first[self.map.idx(a, b)];
            while i != 0 {
                let slot = i as usize - 1;
                i = self.after[slot];
                let Some(o) = &self.ents[slot] else { continue };
                if o.inside == 0 && self.hostile(p, o.owner) && dist(o.x - x, o.y - y) < FP * 4 / 10 { return Some(o.id) }
            }
        }
        None
    }

    /// Damage a braced spearman deals back to a horseman charging into the points.
    fn counter_charge(&self, id: u32, prof: &Prof) -> i32 {
        let Some(t) = self.get(id) else { return 0 };
        let s = self.stat(t);
        damage(s.atk, false, &s.bonus, self.stat_of(prof.owner, prof.kind))
    }

    /// Lands one blow. Returns true if a charge broke on braced spears.
    pub(crate) fn hit(&mut self, id: u32, prof: &Prof, share: i32) -> bool {
        let now = self.tick;
        // Arrows already in the air when someone gets inside hit the door.
        let Some(t) = self.get(id).filter(|t| t.inside == 0 && t.hp > 0 && !self.peace(prof.owner, t.owner)) else { return false };
        let mut ts = *self.stat(t);
        let edge = self.edge(t);
        for i in 0..2 { ts.armor[i] += edge.armor[i] + if t.still >= BRACE { ts.still[i + 1] } else { 0 } }
        let (dx, dy) = (prof.pos.0 - t.x, prof.pos.1 - t.y);
        let side = if dx.abs() > dy.abs() { (dx > 0) as usize } else { 2 + (dy > 0) as usize };
        let t = self.get_mut(id).unwrap();
        (t.hit_from[side], t.felled) = (now.max(1), prof.kind);
        let t = self.get(id).unwrap();
        let (mut pct, mut label) = tactics(self, t, prof, now);
        let front = (t.face.0 as i64 * dx as i64 + t.face.1 as i64 * dy as i64) > 0;
        let man = t.kind.is_military() && !t.kind.is_ship();
        let joint = t.kind.is_building() || self.players.get(prof.owner as usize).is_some_and(|p| p.eco.hunt > 0) && BASE[prof.kind as usize].class & (class::CAV | class::MCAV | class::CAMEL) != 0;
        if man && prof.owner != NOBODY {
            let n = match label { "Flanked" => 1, "Rear attack" => 2, "High ground" => 3, _ => 0 };
            let tally = &mut self.players[prof.owner as usize].blows;
            tally[0] += 1;
            if n > 0 { tally[n] += 1 }
        }
        if joint { pct += self.join(id, prof.owner) }
        let t = self.get(id).unwrap();
        let braced = prof.charge && ts.class & class::SPEAR != 0 && t.still >= BRACE && front;
        if braced { label = "Braced!" } else if prof.charge && !t.kind.is_building() {
            // Momentum: a charge downhill hits far harder than one uphill.
            pct += 60 + BASE[prof.kind as usize].lance + (self.height_at(prof.pos.0, prof.pos.1) - self.height_at(t.x, t.y)).clamp(-HILL, HILL) * 6;
            if label.is_empty() || label == "High ground" { label = "Charge" }
        }
        let dmg = (damage(prof.atk, prof.pierce, &prof.bonus, &ts) * (pct + prof.home) / 100 * share / (100 + edge.hp + t.gift)).max(1);
        let (owner, kind, x, y) = (t.owner, t.kind, t.x, t.y);
        if !label.is_empty() && !t.kind.is_building() && owner != NOBODY && prof.owner != NOBODY { self.events.push(Event::Tactic { label, x, y, owner: prof.owner, victim: owner }) }
        if owner != NOBODY { self.events.push(Event::Attacked { owner, x, y }) }
        let src_alive = self.get(prof.src).is_some() || prof.src != 0;
        let t = self.get_mut(id).unwrap();
        t.hp -= dmg;
        // Idle soldiers answer whoever struck them.
        if src_alive && t.target == 0 && matches!(t.order, Order::Idle) && kind.is_military() && ts.atk > 0 && t.stance != Stance::Passive { t.target = prof.src }
        if owner == NOBODY || prof.owner == NOBODY { self.provoke(id, prof) }
        let Some(t) = self.get(id) else { return braced };
        if t.hp <= 0 {
            if kind == Kind::Villager && prof.capture && self.capture(id, prof.owner) { return braced }
            self.kill(id, prof.owner);
        }
        braced
    }

    /// A bolt that goes on through whoever stands between the shooter and a little behind the mark.
    fn skewer(&mut self, s: &Shot, share: i32) {
        let (vx, vy) = ((s.to.0 - s.from.0) as i64, (s.to.1 - s.from.1) as i64);
        let l = (dist(vx as i32, vy as i32) as i64).max(1);
        let on = |o: &Ent| {
            let (px, py) = ((o.x - s.from.0) as i64, (o.y - s.from.1) as i64);
            let (along, off) = ((px * vx + py * vy) / l, (px * vy - py * vx) / l);
            along > 0 && along < l + 3 * FP as i64 / 2 && off.abs() < FP as i64 * 4 / 10
        };
        let hit: Vec<u32> = self.iter().filter(|o| o.id != s.target && o.inside == 0 && !o.kind.is_building() && self.hostile(s.prof.owner, o.owner) && on(o)).map(|o| o.id).collect();
        for id in hit { self.hit(id, &s.prof, share); }
    }

    pub(crate) fn splash(&mut self, prof: &Prof, x: i32, y: i32, main: u32) {
        let r = prof.splash * FP / 10;
        let near: Vec<(u32, i32)> = self.iter()
            .filter(|o| o.id != prof.src && o.inside == 0 && self.hostile(prof.owner, o.owner))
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
            self.events.push(Event::Land { kind: s.prof.kind, x: s.to.0, y: s.to.1 });
            if s.prof.splash > 0 { self.splash(&s.prof, s.to.0, s.to.1, 0) }
            else if self.finds(s) { self.hit(s.target, &s.prof, 100); }
            else if let Some(id) = self.unlucky(s.prof.owner, s.to.0, s.to.1) { self.hit(id, &s.prof, 50); }
            let through = BASE[s.prof.kind as usize].through;
            if through > 0 { self.skewer(s, through) }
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
        let ransom = pl.eco.ransom;
        if ransom > 0 {
            let (e, cost) = (self.get(id).unwrap().clone(), self.stat(self.get(id).unwrap()).cost);
            self.plunder(&e, by, cost.map(|c| c * ransom / 100), 1);
        }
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
        let dazed = self.tick + 38;
        let e = self.get_mut(id).unwrap();
        let (x, y, load, what) = (e.x, e.y, e.carry / SC, stock_of(e.carry_res));
        e.captive = if freed { 0 } else if home > 0 { home } else { from + 1 };
        e.hp = full / 2;
        e.dazed = dazed;
        self.players[by as usize].res[what] += load;
        self.transfer(id, by);
        self.events.push(Event::Captured { owner: by, from, x, y });
        true
    }

    /// Whether the monks of `p` can win this over: no game, and engines, buildings and other monks only once they have learnt how.
    pub fn converts(&self, p: u8, t: &Ent) -> bool {
        let (eco, class) = (&self.players[p as usize].eco, BASE[t.kind as usize].class);
        if t.owner == NOBODY || t.kind == Kind::King { false }
        else if t.kind.is_building() { eco.redeem > 0 && t.done && !t.kind.is_wall() && !matches!(t.kind, Kind::TownCenter | Kind::Castle | Kind::Stronghold | Kind::Monastery | Kind::Farm | Kind::Embassy | Kind::Camp | Kind::Wonder) }
        else { (class & class::SIEGE == 0 || eco.redeem > 0) && (class & class::HOLY == 0 || eco.atone > 0) }
    }

    /// Hands an entity to another player with a clean slate.
    pub(crate) fn transfer(&mut self, id: u32, to: u8) {
        let Some(e) = self.get(id) else { return };
        // Nobody stays with the new owner, and what was ordered is lost.
        if e.kind == Kind::SiegeTower { self.release(id, 0) }
        let Some(e) = self.get(id) else { return };
        if e.kind.is_building() {
            let from = e.owner as usize;
            for item in e.prod.clone() { if let Item::Tech(t) = item { self.players[from].pending.drop(t as usize) } }
            self.release(id, 0);
            let full = self.players[to as usize].stats[self.get(id).unwrap().kind as usize].hp;
            let e = self.get_mut(id).unwrap();
            e.prod.clear();
            e.rally = None;
            e.raid.clear();
            e.hp = e.hp.min(full);
        }
        else { for g in e.guests.clone() { self.transfer(g, to) } }
        let e = self.get_mut(id).unwrap();
        e.owner = to;
        e.forget();
        e.stance = Stance::Aggressive;
        e.start(Order::Idle);
        e.job = None;
        e.carry = 0;
        e.capture = false;
        e.cooldown = 0;
        e.prog = 0;
    }
}
