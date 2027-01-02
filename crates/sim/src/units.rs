//! What every unit and building does each tick.
use crate::{beasts::THROW, command::takes, data::*, map::*, nav::Step, world::*};

#[derive(Clone, Copy)]
pub(crate) enum Goal { Pt { x: i32, y: i32, gx: i32, gy: i32 }, Ent(u32), Tile(usize) }
#[derive(PartialEq)]
pub(crate) enum Trip { There, Going, Lost }

/// How close a worker stands to what it works on.
pub(crate) const TOUCH: i32 = FP * 6 / 10;
/// Half the distance between people at work.
const ELBOW: i32 = 250;
/// What is left of the work of two who share a tile, in percent: they get in each other's way.
const CRAMPED: i32 = 80;
/// Where people stand around a carcass, in sixteenths of a tile. There is no room for more.
const SIDES: [(i32, i32); 7] = [(-7, 7), (7, -7), (-10, 0), (0, -10), (10, 2), (2, 10), (-7, -7)];
/// How far an idle soldier strays from its post.
const LEASH: i32 = 9 * FP;
/// The same on the defensive.
const SHORT_LEASH: i32 = 4 * FP;
/// Ticks a monk needs to convert a soldier.
const CONVERT: i32 = 7 * GSEC;
const FAITH: i32 = 55 * GSEC;

/// A unit as its neighbours see it when they make room; `body` is 0 for whatever nobody gives way to.
#[derive(Clone, Copy, Default)]
struct Mate { x: i32, y: i32, face: (i32, i32), body: i32, ship: bool, walks: bool, marches: bool }

/// Half the distance a unit keeps from others of its size.
pub fn body(k: Kind) -> i32 {
    if let Some(b) = k.beast() { return b.girth }
    let c = BASE[k as usize].class;
    if c & class::SHIP != 0 { 620 } else if c & class::SIEGE != 0 { 560 } else if c & class::CAV != 0 { 520 } else { 370 }
}

impl World {
    fn clear_line(&self, x0: i32, y0: i32, x1: i32, y1: i32, dom: u8) -> bool {
        let (dx, dy) = (x1 - x0, y1 - y0);
        let l = dist(dx, dy);
        if l < FP / 4 { return true }
        let n = l / (FP / 3) + 1;
        let (ox, oy) = (-dy * 200 / l, dx * 200 / l);
        (1..=n).all(|i| {
            let (x, y) = (x0 + (dx as i64 * i as i64 / n as i64) as i32, y0 + (dy as i64 * i as i64 / n as i64) as i32);
            self.map.open(self.map.tile_at(x + ox, y + oy), dom) && self.map.open(self.map.tile_at(x - ox, y - oy), dom)
        })
    }

    /// Whether two or more friendly soldiers are close by.
    fn company(&self, e: &Ent) -> bool {
        let (cx, cy) = (e.x / FP, e.y / FP);
        let mut n = 0;
        for (x, y) in (cy - 1..=cy + 1).flat_map(|y| (cx - 1..=cx + 1).map(move |x| (x, y))) {
            if !self.map.inside(x, y) { continue }
            let mut i = self.first[self.map.idx(x, y)];
            while i != 0 {
                let slot = i as usize - 1;
                i = self.after[slot];
                if self.ents[slot].as_ref().is_some_and(|o| o.id != e.id && o.kind.is_military() && !o.kind.is_ship() && !self.hostile(e.owner, o.owner)) { n += 1 }
            }
        }
        n > 1
    }

    pub fn pace(&self, e: &Ent) -> i32 {
        let s = self.stat(e);
        let more = self.guest(e.owner, e.x, e.y).map_or(0, |h| h.guest_speed) + if s.pack > 0 && self.company(e) { s.pack } else { 0 }
            + if e.kind == Kind::TradeCart && self.depot_near(e.owner, Kind::Caravanserai, e.x, e.y, ROAD_REACH) { 25 } else { 0 };
        let v = s.speed * (100 + more) / 100;
        (if e.captive > 0 { v * 7 / 10 } else { v }) * FP / 1000 / GSEC
    }

    /// Whether one of a player's stores or inns of this kind stands within `reach`.
    fn depot_near(&self, p: u8, k: Kind, x: i32, y: i32, reach: i32) -> bool {
        self.depots[p as usize].iter().filter_map(|&i| self.get(i)).any(|b| b.kind == k && dist(b.x - x, b.y - y) <= reach)
    }

    pub(crate) fn travel(&mut self, e: &mut Ent, goal: Goal, stop: i32, cap: i32) -> Trip {
        let now = self.tick;
        let dom = self.dom(e);
        // The goal as a box: centre and half size.
        let (cx, cy, half) = match goal {
            Goal::Pt { x, y, .. } => (x, y, 0),
            Goal::Tile(t) => { let (x, y) = self.map.xy(t); (x * FP + FP / 2, y * FP + FP / 2, FP / 2) }
            Goal::Ent(id) => { let Some(t) = self.get(id) else { return Trip::Lost }; (t.x, t.y, BASE[t.kind as usize].size * FP / 2) }
        };
        let (bx, by) = match goal {
            Goal::Ent(id) if half > 0 => self.nearest(e.x, e.y, self.get(id).unwrap()),
            _ => (e.x.clamp(cx - half, cx + half), e.y.clamp(cy - half, cy + half)),
        };
        let gap = dist(bx - e.x, by - e.y);
        if gap <= stop { return Trip::There }
        let mut speed = self.pace(e);
        if cap > 0 { speed = speed.min(cap * FP / 1000 / GSEC) }

        if (now + e.id) % 16 == 0 {
            if dist(e.x - e.mark.0, e.y - e.mark.1) < speed * 4 { e.stuck += 1; e.wp_until = 0 } else { e.stuck = 0 }
            e.mark = (e.x, e.y);
        }
        // Near is good enough in a crowd, but not for a gatherer: beside his place is somebody else's.
        let loose = matches!(goal, Goal::Pt { .. }) && !matches!(e.order, Order::Gather { .. });
        if loose && e.stuck >= 1 && gap < FP * 5 / 2 { return Trip::There }
        // On a march only a crowd stops us, such as at a gate: wait for our turn. Without a way through, the search says so.
        if e.stuck >= if loose { 40 } else { 5 } { return Trip::Lost }

        let here = self.map.tile_at(e.x, e.y);
        let free = self.map.open(here, dom);
        if now >= e.wp_until || dist(e.wp.0 - e.x, e.wp.1 - e.y) <= speed {
            e.wp_until = now + 6 + (e.id & 3);
            let push = if half > 0 { FP / 5 } else { 0 };
            let aim = (bx + (e.x - bx).signum() * push, by + (e.y - by).signum() * push);
            if !free {
                // Something was built on top of us: walk straight out.
                e.wp = self.nearest_open(e.x, e.y, dom);
            } else if gap < 9 * FP && self.clear_line(e.x, e.y, aim.0, aim.1, dom) {
                e.wp = aim;
            } else {
                let mut key = (0, false, dom);
                let mut seeds = vec![];
                match goal {
                    Goal::Pt { x, y, gx, gy } => key.0 = if gap > 8 * FP { self.map.tile_at(gx, gy) } else { self.map.tile_at(x, y) } as u32,
                    Goal::Tile(t) => key.0 = t as u32,
                    Goal::Ent(id) => {
                        let t = self.get(id).unwrap();
                        if t.kind.is_building() { key.0 = id; key.1 = true; seeds = self.footprint(t) } else { key.0 = self.map.tile_at(t.x, t.y) as u32 }
                    }
                }
                if seeds.is_empty() { seeds.push(key.0 as usize) }
                let mut nav = std::mem::take(&mut self.nav);
                let (mut t, mut lost) = (here, false);
                for i in 0..8 {
                    match nav.step(&self.map, key, t, now, || seeds.clone()) {
                        Step::To(u) => t = u,
                        Step::Here => { if i == 0 { e.wp = aim } break }
                        Step::Unreachable => { lost = i == 0; break }
                    }
                    let (x, y) = self.map.xy(t);
                    let c = (x * FP + FP / 2, y * FP + FP / 2);
                    if i == 0 { e.wp = c } else if i % 2 == 1 {
                        if !self.clear_line(e.x, e.y, c.0, c.1, dom) { break }
                        e.wp = c;
                    }
                }
                self.nav = nav;
                if lost { return Trip::Lost }
            }
        }
        let (dx, dy) = (e.wp.0 - e.x, e.wp.1 - e.y);
        let l = dist(dx, dy);
        if l == 0 { e.wp_until = 0; return Trip::Going }
        // Climbing is slow, going downhill a little quicker.
        let ahead = l.min(FP);
        let rise = self.height_at(e.x + dx * ahead / l, e.y + dy * ahead / l) - self.height_at(e.x, e.y);
        let speed = speed * (100 - rise.clamp(-2, 6) * 5) / 100;
        e.anim = Anim::Walk;
        e.face = (dx * 1024 / l, dy * 1024 / l);
        let (mx, my) = if l <= speed { (dx, dy) } else { (dx * speed / l, dy * speed / l) };
        let ok = |x: i32, y: i32| !free || self.map.pass(self.map.tile_at(x, y), dom);
        if ok(e.x + mx, e.y + my) { e.x += mx; e.y += my } else if mx != 0 && ok(e.x + mx, e.y) { e.x += mx } else if my != 0 && ok(e.x, e.y + my) { e.y += my } else { e.wp_until = 0; return Trip::Going }
        e.run += speed;
        Trip::Going
    }

    /// Keeps units from standing inside each other, and lets those on the move slip round those who stand and fight.
    pub(crate) fn separate(&mut self) {
        // People at work stand closer than soldiers, or a crew would not fit around its tree; on the way they squeeze past each other.
        let busy = |e: &Ent| matches!(e.order, Order::Gather { .. } | Order::Farm(_) | Order::Build(_) | Order::Butcher(_) | Order::DropOff(_) | Order::Trade { .. });
        let room = |e: &Ent| if !busy(e) || e.kind.is_ship() { body(e.kind) } else if e.anim == Anim::Work { ELBOW } else { ELBOW / 2 };
        let column = |e: &Ent| e.anim == Anim::Walk && e.target == 0 && matches!(e.order, Order::Go { .. });
        // Everybody looks at all his neighbours, so what matters about them lies close together.
        let mut crowd: Vec<Mate> = self.ents.iter().map(|e| match e {
            Some(e) if !e.kind.is_building() && e.inside == 0 && !e.carcass() && !(busy(e) && e.kind.is_ship()) => Mate { x: e.x, y: e.y, face: e.face, body: room(e), ship: e.kind.is_ship(), walks: e.anim == Anim::Walk, marches: column(e) },
            _ => Mate::default(),
        }).collect();
        for i in 0..crowd.len() {
            let e = crowd[i];
            if e.body == 0 { continue }
            let (r, walks) = (e.body, e.walks);
            let (cx, cy) = (e.x / FP, e.y / FP);
            let (mut px, mut py) = (0, 0);
            for y in (cy - 1).max(0)..=(cy + 1).min(self.map.n - 1) {
                for x in (cx - 1).max(0)..=(cx + 1).min(self.map.n - 1) {
                    let mut j = self.first[self.map.idx(x, y)];
                    while j != 0 {
                        let slot = j as usize - 1;
                        j = self.after[slot];
                        if slot == i { continue }
                        let o = &crowd[slot];
                        if o.body == 0 || o.ship != e.ship { continue }
                        // A column closes up, or it would take all day at a gate.
                        let min = (r + o.body) * if e.marches && o.marches { 3 } else { 4 } / 4;
                        let (dx, dy) = (e.x - o.x, e.y - o.y);
                        if dx.abs() >= min || dy.abs() >= min { continue }
                        let d = dist(dx, dy);
                        if d >= min { continue }
                        // Whoever stands holds the ground against whoever arrives, so that a line stays a line.
                        let f = (min - d) / if walks { 2 } else if o.walks { 6 } else { 3 };
                        if d == 0 { px += if i > slot { f } else { -f }; py += if (i ^ slot) & 1 == 0 { f } else { -f }; continue }
                        px += dx * f / d;
                        py += dy * f / d;
                        // Someone standing in the way: step to the side we are already on. Someone coming the other way: keep right.
                        let meets = o.walks && e.face.0 * o.face.0 + e.face.1 * o.face.1 < 0;
                        if walks && (meets || !o.walks) && e.face.0 * dx + e.face.1 * dy < 0 {
                            let side = if meets || e.face.0 * dy - e.face.1 * dx >= 0 { f } else { -f };
                            px -= e.face.1 * side / 1024;
                            py += e.face.0 * side / 1024;
                        }
                    }
                }
            }
            if px == 0 && py == 0 { continue }
            let e = self.ents[i].as_ref().unwrap();
            let lim = if walks { self.pace(e).max(55) } else if e.anim == Anim::Fight { 32 } else { 55 };
            let (px, py) = (px.clamp(-lim, lim), py.clamp(-lim, lim));
            let (dom, edge) = (self.dom(e), self.map.n * FP - 1);
            // Nobody is pushed out of reach of his work.
            let work = if e.anim != Anim::Work { None } else { match e.order {
                Order::Gather { t, .. } => { let (x, y) = self.map.xy(t as usize); Some((x * FP + FP / 2, y * FP + FP / 2, FP / 2)) }
                Order::Build(b) | Order::Butcher(b) => self.get(b).map(|b| (b.x, b.y, BASE[b.kind as usize].size * FP / 2)),
                _ => None,
            } };
            let near = |x: i32, y: i32| work.is_none_or(|(a, b, half)| dist(x - x.clamp(a - half, a + half), y - y.clamp(b - half, b + half)) <= TOUCH);
            let ok = |x: i32, y: i32| x >= 0 && y >= 0 && x <= edge && y <= edge && near(x, y) && self.map.pass(self.map.tile_at(x, y), dom);
            // Along a wall or in a gateway only part of the push is possible.
            let Some((x, y)) = [(e.x + px, e.y + py), (e.x + px, e.y), (e.x, e.y + py)].into_iter().find(|&(x, y)| ok(x, y)) else { continue };
            let e = self.ents[i].as_mut().unwrap();
            e.x = x;
            e.y = y;
            (crowd[i].x, crowd[i].y) = (x, y);
        }
    }

    /// Returns false once the unit is dead.
    pub(crate) fn run_unit(&mut self, e: &mut Ent) -> bool {
        if e.owner == NOBODY { return self.live(e) }
        if e.hp <= 0 { return false }
        e.cooldown = (e.cooldown - 1).max(0);
        e.anim = Anim::Idle;
        let s = *self.stat(e);
        if s.regen > 0 && e.hp < s.hp && self.tick % (10 * GSEC / s.regen) as u32 == 0 { e.hp += 1 }
        if self.tick % (5 * GSEC as u32) == 0 && s.class & (class::SIEGE | class::SHIP) == 0 { if let Some(h) = self.guest(e.owner, e.x, e.y) { e.hp = (e.hp + h.guest_heal).min(s.hp.max(e.hp)) } }
        if e.inside != 0 {
            if let Some(s) = self.get(e.inside).filter(|s| s.kind.is_ship()) { (e.x, e.y) = (s.x, s.y) } else { self.rest(e) }
            return true;
        }
        let at = (e.x, e.y);
        if e.carcass() { return self.rot(e) }
        if e.dazed > self.tick { return true }
        if e.kind.is_livestock() { self.graze(e) }
        match e.order {
            Order::Idle => {
                if e.kind == Kind::Monk { if !self.carries(e.id) { self.pray(e) } } else if s.atk > 0 && !matches!(e.kind, Kind::Villager | Kind::Petard) { self.watch(e, e.kind == Kind::Ram); }
            }
            Order::Go { x, y, gx, gy, face, cap, attack } => {
                // A charge goes off only where it is told to, or where the way is barred.
                if attack && s.atk > 0 && e.kind != Kind::Petard && self.watch(e, true) { return e.hp > 0 }
                // On the way up to a target nobody can stand at: as soon as it is in reach.
                if cap < 0 && matches!(e.queue.front(), Some(&Order::Attack(id)) if self.get(id).is_some_and(|t| self.gap(e.x, e.y, t) <= self.reach(e, t) * 9 / 10)) { e.next(); return e.hp > 0 }
                match self.travel(e, Goal::Pt { x, y, gx, gy }, FP / 12, cap) {
                    Trip::There => { if face != (0, 0) { e.face = face } e.next() }
                    Trip::Lost => self.detour(e, x, y, cap, attack && s.atk > 0),
                    Trip::Going => {}
                }
            }
            Order::Attack(id) => {
                // Nobody at work goes after a beast that has had enough.
                let ok = self.get(id).is_some_and(|t| t.hp > 0 && self.hostile(e.owner, t.owner) && !self.peace(e.owner, t.owner) && !(e.kind == Kind::Monk && self.carries(e.id)) && (self.sees(e.owner, t) || t.kind.is_building()) && (e.kind != Kind::Villager || t.owner != NOBODY || t.target != 0 || e.queue.is_empty()));
                if !ok { e.next() } else if e.kind == Kind::Monk { self.convert(e, id) } else if e.kind == Kind::SiegeTower { self.scale(e, id) } else if !self.strike(e, id) {
                    let stop = self.get(id).map_or(0, |t| self.reach(e, t)) * 9 / 10;
                    if self.travel(e, Goal::Ent(id), stop, 0) == Trip::Lost {
                        // Nothing that a ship could break down opens its way to what stands on land.
                        let wall = if e.kind.is_ship() { 0 } else { self.breach(e) };
                        if wall != 0 && wall != id { let o = e.order; e.queue.push_front(o); e.order = Order::Attack(wall); e.stuck = 0 } else if wall != 0 || !self.near_up(e, id) { e.next() }
                    }
                }
            }
            Order::Trade { home, far, back } => self.carry_on(e, home, far, back),
            Order::Gather { t, r } => self.gather(e, t as usize, r),
            Order::Farm(id) => self.farm(e, id),
            Order::Butcher(id) => self.butcher(e, id),
            Order::Build(id) => self.build(e, id),
            Order::Fetch(i) => self.fetch(e, i as usize),
            Order::Enter(id) if self.carries(e.id) && !self.get(id).is_some_and(|b| b.kind.is_ship()) => self.stow(e, id),
            Order::Enter(id) => {
                let trip = match self.get(id).filter(|b| self.welcomes(b, e)) { Some(b) if b.kind.is_ship() => self.board(e, id), Some(b) => { let reach = if b.kind.is_building() { TOUCH } else { FP * 5 / 4 }; self.travel(e, Goal::Ent(id), reach, 0) }, None => Trip::Lost };
                match trip {
                    Trip::There => e.shelter(self.get_mut(id).unwrap()),
                    Trip::Lost => e.resume(),
                    Trip::Going => {}
                }
            }
            Order::Land { x, y } => if self.travel(e, Goal::Pt { x, y, gx: x, gy: y }, FP / 3, 0) != Trip::Going { self.disembark(e, 0); e.next() },
            Order::DropOff(id) => match self.travel(e, Goal::Ent(id), TOUCH, 0) {
                Trip::There => { self.deposit(e); let job = e.job; if let (true, Some(j)) = (e.queue.is_empty(), job) { e.start(j) } else { e.next() } }
                Trip::Lost => e.next(),
                Trip::Going => {}
            },
        }
        if (e.x, e.y) == at { e.still += 1; e.run = 0 } else { e.still = 0 }
        // Those on board come along, and would step out here.
        for &g in &e.guests { if let Some(g) = self.get_mut(g) { (g.x, g.y, g.home) = (e.x, e.y, (e.x, e.y)) } }
        e.hp > 0
    }

    /// A siege tower at a wall: those in it climb over, one after the other.
    fn scale(&mut self, e: &mut Ent, id: u32) {
        match self.travel(e, Goal::Ent(id), FP / 2, 0) { Trip::Going => return, Trip::Lost => return e.next(), Trip::There => {} }
        if e.cooldown > 0 { return }
        let (Some(to), false) = (self.beyond(e, id), e.guests.is_empty()) else { return e.next() };
        e.cooldown = GSEC / 2;
        let who = e.guests.remove(0);
        if let Some(g) = self.get_mut(who) { g.home = to }
        self.emerge(who, 0, None);
    }

    /// The first open ground straight across a wall from `e`, with nothing but wall in between.
    fn beyond(&self, e: &Ent, id: u32) -> Option<(i32, i32)> {
        let (d, x, y) = self.footprint(self.get(id)?).into_iter().map(|t| { let (x, y) = self.map.xy(t); let (x, y) = (x * FP + FP / 2, y * FP + FP / 2); (dist(x - e.x, y - e.y), x, y) }).min()?;
        for i in 0..24 {
            let (x, y) = (x + (x - e.x) * i / 4 * FP / d.max(1), y + (y - e.y) * i / 4 * FP / d.max(1));
            if !self.map.inside(x / FP, y / FP) { return None }
            let t = self.map.tile_at(x, y);
            if self.map.open(t, self.dom(e)) { return Some((x / FP * FP + FP / 2, y / FP * FP + FP / 2)) }
            if !self.get(self.map.occ[t]).is_some_and(|b| b.kind.is_wall()) { return None }
        }
        None
    }

    /// No way to a target and nothing in sight that bars it, as with a slow engine far from a wall: goes as near as possible to
    /// look again from there. False if it stands there already.
    fn near_up(&mut self, e: &mut Ent, id: u32) -> bool {
        let Some((x, y)) = self.get(id).map(|t| (t.x / FP, t.y / FP)) else { return false };
        let best = self.nav.closest(&self.map, self.map.tile_at(e.x, e.y), self.dom(e), x, y);
        let (tx, ty) = self.map.xy(best);
        let (x, y) = (tx * FP + FP / 2, ty * FP + FP / 2);
        if dist(x - e.x, y - e.y) < 3 * FP { return false }
        let order = e.order;
        e.queue.push_front(order);
        // Without a glance aside: an engine would take the whole wall down piece by piece.
        e.order = Order::Go { x, y, gx: x, gy: y, face: (0, 0), cap: -1, attack: false };
        e.stuck = 0;
        true
    }

    /// The way is blocked: breach it if attacking, otherwise get as close as possible.
    fn detour(&mut self, e: &mut Ent, x: i32, y: i32, cap: i32, attack: bool) {
        if attack {
            let wall = self.breach(e);
            if wall != 0 { let o = e.order; e.queue.push_front(o); e.order = Order::Attack(wall); e.stuck = 0; return }
        }
        let (start, dom) = (self.map.tile_at(e.x, e.y), self.dom(e));
        let best = self.nav.closest(&self.map, start, dom, x / FP, y / FP);
        let (tx, ty) = self.map.xy(best);
        let (nx, ny) = (tx * FP + FP / 2, ty * FP + FP / 2);
        // A patrol shut in for good stops looking for a way out.
        if best == start { e.patrol = false }
        if best == start || (nx, ny) == (x, y) || e.stuck >= 5 { e.next() } else { e.order = Order::Go { x: nx, y: ny, gx: nx, gy: ny, face: (0, 0), cap, attack } }
    }

    /// Finds and fights enemies near a soldier. Returns whether it is busy fighting.
    fn watch(&mut self, e: &mut Ent, buildings: bool) -> bool {
        if e.stance == Stance::Passive { e.target = 0; return false }
        let (guard, astray) = (e.stance == Stance::Defensive, if matches!(e.order, Order::Idle) { dist(e.x - e.home.0, e.y - e.home.1) } else { 0 });
        if e.target != 0 {
            let ok = self.get(e.target).is_some_and(|t| self.hostile(e.owner, t.owner) && !t.kind.is_livestock() && self.sees(e.owner, t));
            let strayed = astray > if guard { SHORT_LEASH } else { LEASH };
            if !ok || strayed {
                e.target = 0;
                if strayed {
                    e.start(Order::go(e.home.0, e.home.1, false));
                    return false;
                }
            }
        }
        let look = (self.tick + (e.id & 0xffff)) % if e.target == 0 { 8 } else { 24 } == 0;
        if look && e.anim != Anim::Fight {
            let near = e.target != 0 && self.get(e.target).is_some_and(|t| self.gap(e.x, e.y, t) <= self.reach(e, t));
            if !near {
                let r = self.stat(e).los.min(if guard { SHORT_LEASH / FP } else { 10 }).max(self.stat(e).range / 10);
                let found = self.spot(e, r, buildings);
                if found != 0 { e.target = found }
            }
        }
        if e.target == 0 {
            if guard && look && astray > FP * 3 / 2 { e.start(Order::go(e.home.0, e.home.1, false)) }
            return false;
        }
        let id = e.target;
        if self.strike(e, id) { return true }
        if e.stance == Stance::Hold { e.target = 0; return false }
        let stop = self.get(id).map_or(0, |t| self.reach(e, t)) * 9 / 10;
        if self.travel(e, Goal::Ent(id), stop, 0) == Trip::Lost { e.target = 0; e.stuck = 0; return false }
        true
    }

    // --- Monks and animals ---

    fn pray(&mut self, e: &mut Ent) {
        if e.target != 0 {
            if self.get(e.target).is_some_and(|t| self.hostile(e.owner, t.owner) && self.sees(e.owner, t) && self.gap(e.x, e.y, t) < 10 * FP) && e.cooldown == 0 {
                let id = e.target;
                return self.convert(e, id);
            }
            e.target = 0;
            e.prog = 0;
        }
        if (self.tick + (e.id & 0xffff)) % 12 != 0 { return }
        let hurt = self.iter()
            .filter(|o| !o.kind.is_building() && !o.kind.is_ship() && o.inside == 0 && !self.hostile(e.owner, o.owner) && o.hp < self.stat(o).hp)
            .map(|o| (dist(o.x - e.x, o.y - e.y), o.id))
            .filter(|h| h.0 < 5 * FP)
            .min();
        if let Some((_, id)) = hurt {
            let max = self.stat(self.get(id).unwrap()).hp;
            let o = self.get_mut(id).unwrap();
            o.hp = (o.hp + 3).min(max);
            e.anim = Anim::Work;
        } else if e.cooldown == 0 && matches!(e.stance, Stance::Aggressive | Stance::Defensive) {
            e.target = self.spot(e, 9, false);
        }
    }

    /// Chants at an enemy unit until it changes sides for good, ships included.
    fn convert(&mut self, e: &mut Ent, id: u32) {
        let Some(t) = self.get(id) else { return };
        if !self.converts(e.owner, t) { return e.next() }
        let (kind, from, x, y) = (t.kind, t.owner, t.x, t.y);
        if self.gap(e.x, e.y, t) > self.reach(e, t) {
            e.prog = 0;
            if self.travel(e, Goal::Ent(id), self.stat(e).range * FP * 8 / 100, 0) == Trip::Lost { e.next() }
            return;
        }
        if e.cooldown > 0 { return }
        let l = dist(x - e.x, y - e.y).max(1);
        e.face = ((x - e.x) * 1024 / l, (y - e.y) * 1024 / l);
        e.anim = Anim::Fight;
        if e.prog % 24 == 0 { self.events.push(Event::Chant { x: e.x, y: e.y }) }
        e.prog += 1;
        let heavy = if kind.is_building() { 200 } else if BASE[kind as usize].class & (class::SHIP | class::SIEGE) != 0 { 150 } else { 100 };
        if e.prog >= CONVERT * heavy / 100 * (100 + self.players[from as usize].eco.resist) / 100 {
            let eco = &self.players[e.owner as usize].eco;
            let (rest, pious) = (FAITH * (100 - eco.rested) / 100, eco.pious > 0);
            e.prog = 0;
            e.cooldown = rest;
            // Everybody who sang along is as tired.
            if !pious { for o in self.ents.iter_mut().flatten().filter(|o| o.kind == Kind::Monk && o.owner == e.owner && o.prog > 0 && (o.target == id || o.order == Order::Attack(id))) { (o.prog, o.cooldown) = (0, rest) } }
            if self.players[from as usize].eco.heresy > 0 && !kind.is_building() { self.kill(id, NOBODY) } else {
                self.transfer(id, e.owner);
                self.get_mut(id).unwrap().captive = 0;
            }
            self.events.push(Event::Converted { kind, owner: e.owner, from, x, y });
            e.target = 0;
            e.next();
        }
    }

    /// Unguarded livestock follows whoever finds it: strays as soon as somebody sees them from near, a rival's when he walks up to them.
    pub(crate) fn graze(&mut self, e: &mut Ent) {
        if (self.tick + (e.id & 0xffff)) % 10 != 0 { return }
        let (cx, cy) = (e.x / FP, e.y / FP);
        let (mut thief, r) = (None, if e.owner == NOBODY { 5 } else { 3 });
        for y in (cy - r).max(0)..=(cy + r).min(self.map.n - 1) {
            for x in (cx - r).max(0)..=(cx + r).min(self.map.n - 1) {
                let mut i = self.first[self.map.idx(x, y)];
                while i != 0 {
                    let slot = i as usize - 1;
                    i = self.after[slot];
                    let Some(o) = &self.ents[slot] else { continue };
                    if o.kind.beast().is_some() || o.kind.is_ship() { continue }
                    if !self.hostile(e.owner, o.owner) { return }
                    thief = Some(o.owner);
                }
            }
        }
        if let Some(p) = thief {
            e.owner = p;
            e.queue.clear();
            e.start(Order::Idle);
        }
    }

    // --- Work ---

    /// Fixed-point resources gathered per tick.
    fn rate(&self, e: &Ent, r: u8) -> i32 {
        let eco = &self.players[e.owner as usize].eco;
        let v = match r {
            R_BERRY => 258 * eco.gather[FOOD] / 100,
            R_TREE => 325 * eco.gather[WOOD] / 100,
            R_GOLD => 221 * eco.gather[GOLD] / 100,
            R_STONE => 300 * eco.gather[STONE] / 100,
            _ => 390 * eco.fish / 100,
        };
        v * if e.cramped { CRAMPED } else { 100 } / 100 * if e.captive > 0 { 7 } else { 10 } / 10
    }
    fn capacity(&self, e: &Ent, r: u8) -> i32 {
        let base = match r { R_FISH => 18, R_GAME => 20, _ => 10 };
        let eco = &self.players[e.owner as usize].eco;
        base * (eco.carry + if matches!(e.order, Order::Farm(_)) { eco.farm_carry } else { 0 }) / 100 * SC
    }

    fn deposit(&mut self, e: &mut Ent) {
        let (r, n) = (stock_of(e.carry_res), (e.carry + SC / 2) / SC);
        let p = &mut self.players[e.owner as usize];
        p.res[r] += n;
        p.gathered[r] += n;
        e.carry = 0;
    }

    /// Walks the load home. Returns true while still busy with that.
    fn haul(&mut self, e: &mut Ent) -> bool {
        let r = stock_of(e.carry_res);
        let usable = |w: &World, id: u32| w.get(id).is_some_and(|b| b.owner == e.owner && b.done && takes(b.kind, r) && (b.kind == Kind::Dock) >= e.kind.is_ship() && (e.kind.is_ship() || w.land((b.x, b.y)) == w.land((e.x, e.y))));
        if !usable(self, e.worker) {
            let best = self.depots[e.owner as usize].iter().filter(|&&d| usable(self, d)).map(|&d| (self.gap(e.x, e.y, self.get(d).unwrap()), d)).min();
            let Some((_, d)) = best else { return true };
            e.worker = d;
        }
        let depot = e.worker;
        match self.travel(e, Goal::Ent(depot), if e.kind.is_ship() { FP } else { TOUCH }, 0) {
            Trip::There => { self.deposit(e); e.returning = false; e.posted = false; e.worker = 0; e.wp_until = 0; false }
            Trip::Going => true,
            Trip::Lost => { e.worker = 0; e.stuck = 0; e.wp_until = 0; true }
        }
    }

    /// Where `n` more people find work on resource `r` around `t`: what they work on and the place beside it, see `Ent::post`.
    /// `may` says which are allowed, by resource and open tile beside it. Two fit on a tile, side by side; one to oneself is worth a short walk.
    /// Nobody stands in a second row: whoever finds no place has to look further away, so the answer can be shorter than `n`.
    pub(crate) fn places(&self, t: usize, r: u8, radius: i32, dom: u8, me: u32, n: usize, may: impl Fn(usize, usize) -> bool) -> Vec<(usize, u32)> {
        let (cx, cy) = self.map.xy(t);
        let mut spots = vec![];
        for y in (cy - radius).max(0)..=(cy + radius).min(self.map.n - 1) {
            for x in (cx - radius).max(0)..=(cx + radius).min(self.map.n - 1) {
                let u = self.map.idx(x, y);
                if self.map.res[u] != r { continue }
                for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    if !self.map.inside(x + d.0, y + d.1) { continue }
                    let post = self.map.idx(x + d.0, y + d.1);
                    if self.isles[post] == self.isles[t] && self.map.open(post, dom) && may(u, post) { spots.push((((x - cx).pow(2) + (y - cy).pow(2)) * 4 + ((post as u32 ^ me) % 7) as i32, u, post as u32)) }
                }
            }
        }
        if spots.is_empty() { return vec![] }
        let mut taken: Vec<u32> = self.iter().filter(|o| o.id != me && o.post != 0 && matches!(o.order, Order::Gather { r: s, .. } if s == r)).map(|o| o.post).collect();
        let halves = if r == R_FISH { 1 } else { 2 };
        (0..n).map_while(|_| {
            let (_, u, place) = spots.iter().filter_map(|s| {
                let free = |h: u32| !taken.contains(&(s.2 * 2 + h));
                let h = (0..halves).find(|&h| free(h))?;
                Some((s.0 + if halves == 2 && !(free(0) && free(1)) { 24 } else { 0 }, s.1, s.2 * 2 + h))
            }).min()?;
            taken.push(place);
            Some((u, place))
        }).collect()
    }

    /// Closest gatherable tile of the same resource around `t` with room beside it.
    pub fn find_res(&self, t: usize, r: u8, radius: i32, dom: u8, me: u32) -> Option<usize> {
        self.places(t, r, radius, dom, me, 1, |_, _| true).first().map(|p| p.0)
    }

    /// Used up, or every place beside it taken: on to the next, with what he carries.
    fn move_on(&mut self, e: &mut Ent, t: usize, r: u8) {
        let fish = r == R_FISH;
        // Shoals come back somewhere else, so ships wait and range further.
        if fish && (self.tick + e.id) % 10 != 0 { return }
        match self.places(t, r, if fish { 30 } else { 12 }, self.dom(e), e.id, 1, |_, _| true).first() {
            Some(&(u, post)) => { let back = e.worker; e.start(Order::Gather { t: u as u32, r }); (e.worker, e.post) = (back, post) }
            None if e.carry > 0 => e.returning = true,
            None if fish => {}
            None => {
                if self.map.res[t] == r { self.events.push(Event::Crowded { owner: e.owner, x: e.x, y: e.y }) }
                e.job = None;
                e.next()
            }
        }
    }

    fn gather(&mut self, e: &mut Ent, t: usize, r: u8) {
        if e.carry > 0 && stock_of(e.carry_res) != stock_of(r) { e.returning = true }
        if e.returning && self.haul(e) { return }
        let dom = self.dom(e);
        if self.map.res[t] != r { return self.move_on(e, t, r) }
        if !e.posted {
            // Everybody keeps his own place beside the resource until it is built over or used up.
            let (tx, ty) = self.map.xy(t);
            let beside = |p: u32| p != 0 && { let (x, y) = self.map.xy(p as usize / 2); (x - tx).abs() + (y - ty).abs() == 1 };
            let me = e.id;
            let holds = |w: &World, p: u32| w.iter().any(|o| o.id != me && o.post == p && matches!(o.order, Order::Gather { r: s, .. } if s == r));
            if !beside(e.post) || !self.map.open(e.post as usize / 2, dom) || (self.tick + e.id) % 8 == 0 && holds(self, e.post) {
                let Some(&(_, post)) = self.places(t, r, 0, dom, e.id, 1, |_, _| true).first() else { return self.move_on(e, t, r) };
                e.post = post;
            }
            // Side by side along the edge of the seam.
            let (x, y) = self.map.xy(e.post as usize / 2);
            let off = if r == R_FISH { 0 } else if e.post & 1 == 0 { -FP / 4 } else { FP / 4 };
            let (x, y) = (x * FP + FP / 2 + (y - ty).abs() * off, y * FP + FP / 2 + (x - tx).abs() * off);
            match self.travel(e, Goal::Pt { x, y, gx: x, gy: y }, FP / 10, 0) {
                Trip::Going => return,
                Trip::There => {}
                // No way there: another place, if only on the other side.
                Trip::Lost => return match self.places(t, r, 12, dom, me, 1, |_, post| post != e.post as usize / 2).first() {
                    Some(&(u, post)) => { e.start(Order::Gather { t: u as u32, r }); e.post = post }
                    None => { e.job = None; e.next() }
                },
            }
            e.cramped = holds(self, e.post ^ 1);
            e.posted = true;
            e.wp_until = 0;
        }
        match self.travel(e, Goal::Tile(t), if r == R_FISH { FP } else { TOUCH }, 0) {
            Trip::Going => {}
            Trip::Lost => match self.places(t, r, 12, dom, e.id, 1, |u, _| u != t).first() {
                Some(&(u, post)) if e.stuck < 5 => { e.start(Order::Gather { t: u as u32, r }); e.post = post }
                _ => { e.job = None; e.next() }
            },
            Trip::There => {
                let (tx, ty) = self.map.xy(t);
                let (dx, dy) = (tx * FP + FP / 2 - e.x, ty * FP + FP / 2 - e.y);
                let l = dist(dx, dy).max(1);
                e.face = (dx * 1024 / l, dy * 1024 / l);
                e.anim = Anim::Work;
                e.carry_res = r;
                let n = self.rate(e, r).min(self.map.amount[t]);
                e.carry += n;
                // Careful miners get more out of the same seam.
                self.map.amount[t] -= if r == R_GOLD { (n * 100 / (100 + self.players[e.owner as usize].eco.seam)).max(1) } else { n };
                if (self.tick + e.id) % 20 == 0 { self.events.push(Event::Work { r, x: e.x, y: e.y }) }
                if self.map.amount[t] <= 0 { self.map.clear_res(t) }
                if e.carry >= self.capacity(e, r) { e.returning = true; e.worker = 0; e.wp_until = 0 }
            }
        }
    }

    /// What a new crop on a farm here yields.
    fn crop(&self, p: u8, x: i32, y: i32) -> i32 {
        let eco = &self.players[p as usize].eco;
        eco.farm_food * (100 + if self.height_at(x, y) >= crate::combat::HILL { eco.terrace } else { 0 }) / 100 * SC
    }

    fn farm(&mut self, e: &mut Ent, id: u32) {
        if e.carry > 0 && stock_of(e.carry_res) != FOOD { e.returning = true }
        if e.returning && self.haul(e) { return }
        let ours = |w: &World, f: &Ent| f.owner == e.owner && f.kind == Kind::Farm && f.done && (f.worker == e.id || !w.get(f.worker).is_some_and(|o| o.owner == e.owner && o.order == Order::Farm(f.id)));
        if !self.get(id).is_some_and(|f| ours(self, f)) {
            let other = self.free_farm(e.owner, e.x, e.y, 12, e.id);
            match other { Some(f) => e.start(Order::Farm(f)), None => { e.job = None; e.next() } }
            return;
        }
        let f = self.get(id).unwrap();
        let (fx, fy, food) = (f.x, f.y, f.food);
        self.get_mut(id).unwrap().worker = e.id;
        // Farmers work their way around the field.
        let spot = (self.tick / 90 + e.id) % 4;
        let (x, y) = (fx + [-700, 700, 700, -700][spot as usize], fy + [-700, -700, 700, 700][spot as usize]);
        if self.travel(e, Goal::Pt { x, y, gx: x, gy: y }, FP / 4, 0) == Trip::Lost { e.next(); return }
        if self.gap(e.x, e.y, self.get(id).unwrap()) > 0 { return }
        if food <= 0 {
            // Replant automatically, or wait for wood.
            let cost = self.players[e.owner as usize].stats[Kind::Farm as usize].cost;
            if self.players[e.owner as usize].reseed && self.pay(e.owner, cost) {
                let full = self.crop(e.owner, fx, fy);
                self.get_mut(id).unwrap().food = full;
            } else if e.carry > 0 { e.returning = true }
            return;
        }
        e.anim = Anim::Work;
        e.carry_res = R_NONE;
        let eco = &self.players[e.owner as usize].eco;
        let manor = if eco.manor > 0 && self.depot_near(e.owner, Kind::Mill, e.x, e.y, MANOR_REACH) { eco.manor } else { 0 };
        let mut n = 268 * (eco.farm + manor) / 100;
        if e.captive > 0 { n = n * 7 / 10 }
        let n = n.min(food);
        e.carry += n;
        self.get_mut(id).unwrap().food -= n;
        if e.carry >= self.capacity(e, R_NONE) { e.returning = true; e.worker = 0; e.wp_until = 0 }
    }

    pub fn free_farm(&self, p: u8, x: i32, y: i32, radius: i32, me: u32) -> Option<u32> {
        self.iter()
            .filter(|f| f.kind == Kind::Farm && f.owner == p && f.done && !self.get(f.worker).is_some_and(|o| o.id != me && o.owner == p && o.order == Order::Farm(f.id)))
            .map(|f| (dist(f.x - x, f.y - y), f.id))
            .filter(|f| f.0 < radius * FP)
            .min().map(|f| f.1)
    }

    /// Eats an animal: one's own, or a wild one, which has to be brought down first.
    /// A free side of an animal for somebody, his own if he has one, counted from 1.
    fn side(&self, animal: u32, e: &Ent) -> Option<u32> {
        let taken: Vec<u32> = self.iter().filter(|o| o.id != e.id && o.order == Order::Butcher(animal)).map(|o| o.post).collect();
        let n = SIDES.len() as u32;
        (if e.order == Order::Butcher(animal) { Some(e.post) } else { None }).into_iter().chain((0..n).map(|i| (e.id + i) % n + 1)).find(|p| (1..=n).contains(p) && !taken.contains(p))
    }

    fn butcher(&mut self, e: &mut Ent, id: u32) {
        if e.carry > 0 && stock_of(e.carry_res) != FOOD { e.returning = true }
        if e.returning && self.haul(e) { return }
        let full = !e.posted && self.get(id).is_some_and(|a| a.carcass() || a.owner != NOBODY) && self.side(id, e).is_none();
        let Some(a) = self.get(id).filter(|a| !full && self.edible(e.owner, a)) else {
            if (self.tick + e.id) % 10 != 0 { return }
            // Hunters go on with what lies or runs nearby, but pick no fight of their own accord.
            let game = e.carry_res == R_GAME && id != 0;
            // Eat the one already cut into before slaughtering another.
            let next = self.iter()
                .filter(|a| a.id != id && self.side(a.id, e).is_some() && self.edible(e.owner, a) && (a.owner == NOBODY) == game && (!game || self.sees(e.owner, a) && (a.carcass() || a.kind.beast().unwrap().way == Way::Flees)))
                .map(|a| (dist(a.x - e.x, a.y - e.y) - if a.carcass() { 4 * FP } else { 0 }, a.id))
                .filter(|a| a.0 < 12 * FP)
                .min();
            match next {
                Some((_, a)) => e.start(Order::Butcher(a)),
                None if e.carry > 0 => e.returning = true,
                None if game || full => {
                    if full { self.events.push(Event::Crowded { owner: e.owner, x: e.x, y: e.y }) }
                    e.job = None;
                    e.next()
                }
                // Nothing yet: wait for the next delivery.
                None => {}
            }
            return;
        };
        let (game, alive, beast) = (a.owner == NOBODY, a.hp > 0, a.kind.beast().unwrap());
        e.carry_res = if game { R_GAME } else { R_NONE };
        if game && alive {
            if !self.strike(e, id) && self.travel(e, Goal::Ent(id), THROW * 9 / 10, 0) == Trip::Lost { e.job = None; e.next() }
            return;
        }
        // Each has a side of his own; a side that is built over does not keep him from it.
        let (ax, ay) = (a.x, a.y);
        if !e.posted { (e.post, e.posted) = (self.side(id, e).unwrap_or(1), true) }
        let side = SIDES[(e.post as usize - 1) % SIDES.len()];
        let (x, y) = (ax + side.0 * FP / 16, ay + side.1 * FP / 16);
        let goal = if self.map.open(self.map.tile_at(x, y), self.dom(e)) { Goal::Pt { x, y, gx: x, gy: y } } else { Goal::Ent(id) };
        let trip = self.travel(e, goal, if matches!(goal, Goal::Ent(_)) { TOUCH } else { FP / 5 }, 0);
        match trip {
            Trip::Going => {}
            Trip::Lost => e.next(),
            Trip::There => {
                let l = dist(ax - e.x, ay - e.y).max(1);
                e.face = ((ax - e.x) * 1024 / l, (ay - e.y) * 1024 / l);
                e.anim = Anim::Work;
                let eco = &self.players[e.owner as usize].eco;
                let (skill, fat, hides) = if game { (eco.gather[FOOD], 0, 0) } else { (100 + eco.meat, eco.fat, eco.hides) };
                let rate = beast.rate * skill / 100 * if e.captive > 0 { 7 } else { 10 } / 10;
                let now = self.tick;
                let a = self.get_mut(id).unwrap();
                a.queue.clear();
                a.order = Order::Idle;
                a.fought = now;
                let n = rate.min(a.food);
                a.food -= n;
                let empty = a.food <= 0;
                e.carry += n * (100 + fat) / 100;
                if empty {
                    self.kill(id, NOBODY);
                    self.earn(e.owner, beast.food * hides / 100, (e.x, e.y));
                }
                if e.carry >= self.capacity(e, e.carry_res) { e.returning = true; e.worker = 0; e.wp_until = 0 }
            }
        }
    }

    fn build(&mut self, e: &mut Ent, id: u32) {
        let site = self.get(id).filter(|b| b.kind.is_building() && !self.hostile(e.owner, b.owner));
        let Some(b) = site else { return self.after_building(e, None) };
        let max = self.stat(b).hp;
        if b.done && b.hp >= max { let k = b.kind; return self.after_building(e, Some((k, id))) }
        let field = b.kind == Kind::Farm && !b.done;
        // A field is laid out furrow by furrow, up one and down the next.
        let trip = if field {
            let n = b.work as i64 * 6 / b.need.max(1) as i64;
            let along = if (n + 1) / 2 % 2 == 0 { -700 } else { 700 };
            let (x, y) = (b.x + (n as i32 / 2 - 1) * FP + (e.id as i32 % 3 - 1) * 250, b.y + along);
            self.travel(e, Goal::Pt { x, y, gx: x, gy: y }, FP / 4, 0)
        } else { self.travel(e, Goal::Ent(id), TOUCH, 0) };
        match trip {
            // Walking on to the next furrow takes nothing off the work.
            Trip::Going => { if field && self.gap(e.x, e.y, self.get(id).unwrap()) == 0 { self.get_mut(id).unwrap().hands += 1 } return }
            Trip::Lost => return e.next(),
            Trip::There => {}
        }
        e.anim = Anim::Work;
        let b = self.get(id).unwrap();
        let (dx, dy) = (b.x - e.x, b.y - e.y);
        let (l, unfinished) = (dist(dx, dy).max(1), !b.done);
        let slow = e.captive > 0 && self.tick % 10 >= 7;
        e.face = (dx * 1024 / l, dy * 1024 / l);
        if (self.tick + e.id) % 20 == 0 && unfinished && !field { self.events.push(Event::Work { r: R_NONE, x: e.x, y: e.y }) }
        let b = self.get(id).unwrap();
        if !b.done {
            if !slow { self.get_mut(id).unwrap().hands += 1 }
        } else if self.tick % 10 == 0 && !slow {
            // Repairs cost half the price of the damage undone.
            let (cost, time) = (self.stat(b).cost, self.stat(b).time * GSEC);
            let heal = (max * 10 / (time * 2)).max(1);
            let owed: Cost = cost.map(|c| if c > 0 { (c * heal / max / 2).max((self.tick % 40 == 0) as i32) } else { 0 });
            if self.pay(e.owner, owed) { let b = self.get_mut(id).unwrap(); b.hp = (b.hp + heal).min(max) }
        }
    }

    /// Finds the obvious next job for a builder with nothing queued.
    fn after_building(&mut self, e: &mut Ent, built: Option<(Kind, u32)>) {
        if !e.queue.is_empty() { return e.next() }
        let here = self.map.tile_at(e.x, e.y);
        let dom = self.dom(e);
        let find = |w: &World, r: u8| w.find_res(here, r, 9, dom, e.id).map(|t| Order::Gather { t: t as u32, r });
        let job = match built {
            Some((Kind::Farm, id)) => Some(Order::Farm(id)),
            Some((Kind::LumberCamp, _)) => find(self, R_TREE),
            Some((Kind::MiningCamp, _)) => find(self, R_GOLD).or_else(|| find(self, R_STONE)),
            Some((Kind::Mill, _)) => find(self, R_BERRY).or_else(|| {
                let game = self.iter().filter(|a| a.owner == NOBODY && self.edible(e.owner, a) && self.sees(e.owner, a) && (a.carcass() || a.kind.beast().unwrap().way == Way::Flees));
                game.map(|a| (dist(a.x - e.x, a.y - e.y), a.id)).filter(|a| a.0 < 9 * FP).min().map(|a| Order::Butcher(a.1))
            }),
            Some((Kind::Pasture, _)) => Some(Order::Butcher(0)),
            _ => None,
        };
        let site = || self.iter()
            .filter(|b| b.owner == e.owner && b.kind.is_building() && !b.done)
            .map(|b| (dist(b.x - e.x, b.y - e.y), b.id))
            .filter(|b| b.0 < 10 * FP)
            .min().map(|b| Order::Build(b.1));
        let next = job.or_else(site).or(e.job);
        match next { Some(o) => e.start(o), None => e.next() }
    }

    // --- Buildings ---

    /// Whether `run_building` would change nothing.
    pub(crate) fn dormant(&self, e: &Ent) -> bool {
        e.done && e.hp > 0 && e.cooldown == 0 && e.prod.is_empty() && e.kind.is_building() && !e.kind.is_gate() && !matches!(e.kind, Kind::Pasture | Kind::TradingPost | Kind::Caravanserai) && self.stat(e).atk == 0
    }

    pub(crate) fn run_building(&mut self, e: &mut Ent) -> bool {
        if e.hp <= 0 { return false }
        let p = e.owner;
        let s = *self.stat(e);
        if e.kind.is_gate() { self.swing(e) }
        if !e.done {
            if e.hands > 0 {
                let old = e.work;
                e.work = (e.work + (e.hands + 2) * self.players[p as usize].eco.build / 100).min(e.need);
                e.hp = (e.hp + (s.hp as i64 * e.work as i64 / e.need as i64) as i32 - (s.hp as i64 * old as i64 / e.need as i64) as i32).min(s.hp);
                e.hands = 0;
                if e.work >= e.need {
                    e.done = true;
                    if e.kind == Kind::Farm { e.food = self.crop(p, e.x, e.y) }
                    self.events.push(Event::Built { kind: e.kind, owner: p, x: e.x, y: e.y });
                }
            }
            return true;
        }
        let second = (self.tick + (e.id & 0xffff)) / GSEC as u32;
        if (self.tick + (e.id & 0xffff)) % GSEC as u32 == 0 {
            if e.kind == Kind::TradingPost {
                let pl = &mut self.players[p as usize];
                for r in 0..4 { let n = (second % 3 == 0) as i32 ^ (r != STONE) as i32; pl.res[r] += n; pl.gathered[r] += n }
            }
            if e.kind == Kind::Caravanserai && second % 2 == 0 {
                let near: Vec<u32> = self.ents.iter().flatten().filter(|u| !u.kind.is_building() && u.hp > 0 && u.owner != NOBODY && !self.hostile(p, u.owner) && dist(u.x - e.x, u.y - e.y) <= INN_REACH && u.hp < self.stat(u).hp).map(|u| u.id).collect();
                for id in near { self.get_mut(id).unwrap().hp += 1 }
            }
        }
        e.cooldown = (e.cooldown - 1).max(0);
        if s.atk > 0 {
            if (self.tick + (e.id & 0xffff)) % 6 == 0 { e.target = self.spot(e, s.range / 10 + s.size / 2 + 1, false) }
            if e.target != 0 { let id = e.target; self.strike(e, id); }
        }
        if e.kind == Kind::Pasture && e.prod.is_empty() && self.players[p as usize].reseed && self.tick % 10 == 0 {
            let herd = ALL.iter().filter(|k| k.is_livestock()).map(|&k| self.count(p, k)).sum::<i32>();
            let kind = self.fauna.herd[(e.food == 1 && self.players[p as usize].age >= 2) as usize];
            let cost = self.players[p as usize].stats[kind as usize].cost;
            if herd < (HERD + self.players[p as usize].eco.herd) * self.count(p, Kind::Pasture) && self.players[p as usize].res[FOOD] >= cost[FOOD] && self.pay(p, cost) { e.prod.push_back(Item::Unit(kind)) }
        }
        let Some(&item) = e.prod.front() else { return true };
        if let Item::Unit(k) = item {
            // The embassy that allowed it is gone.
            if !civ_has(self.players[p as usize].civ, k) && self.embassies(p, k) == 0 {
                e.prod.pop_front();
                e.prog = 0;
                self.refund(p, item);
                return true;
            }
        }
        let time = match item {
            Item::Unit(k) => {
                let pl = &mut self.players[p as usize];
                if e.prog == 0 && !k.is_livestock() {
                    if pl.pop >= pl.cap { return true }
                    pl.pop += 1;
                }
                pl.stats[k as usize].time
            }
            Item::Tech(t) => TECHS[t as usize].time,
            Item::DeepMine => DEEP_TIME,
        };
        e.prog += 1;
        if e.prog < time * GSEC { return true }
        e.prog = 0;
        e.prod.pop_front();
        match item {
            Item::Unit(k) => self.spawn(e, k),
            Item::Tech(t) => { self.grant(p, t as usize); self.events.push(Event::Researched { tech: t, owner: p }) }
            Item::DeepMine => {
                // Only seams still being worked can be followed deeper.
                let (cx, cy) = (e.x / FP, e.y / FP);
                let mut seams = 0;
                for y in (cy - DEEP_REACH).max(0)..=(cy + DEEP_REACH).min(self.map.n - 1) {
                    for x in (cx - DEEP_REACH).max(0)..=(cx + DEEP_REACH).min(self.map.n - 1) {
                        let t = self.map.idx(x, y);
                        if matches!(self.map.res[t], R_GOLD | R_STONE) && !self.map.deep[t] {
                            self.map.deep[t] = true;
                            self.map.amount[t] += (2 + self.players[p as usize].eco.drain) * full_amount(self.map.res[t]);
                            seams += 1;
                        }
                    }
                }
                self.events.push(Event::DeepMine { owner: p, seams });
            }
        }
        true
    }

    fn spawn(&mut self, e: &mut Ent, k: Kind) {
        if e.kind == Kind::Pasture { e.food = (k == self.fauna.herd[1]) as i32 }
        let half = BASE[e.kind as usize].size * FP / 2 + FP / 3;
        // Out by the front corner, where a player sees them; the computer's by the corner away from the middle of the
        // map, or its towns in one half would send new soldiers out behind the building and the others into the siege.
        let mid = self.map.n * FP / 2;
        let out = |v: i32| if self.players[e.owner as usize].ai.is_some() && v < mid { v - half } else { v + half };
        let (rx, ry) = e.rally.unwrap_or((out(e.x), out(e.y)));
        let (dx, dy) = (rx - e.x, ry - e.y);
        let m = dx.abs().max(dy.abs()).max(1);
        let id = self.add_unit(e.owner, k, e.x + (dx as i64 * half as i64 / m as i64) as i32, e.y + (dy as i64 * half as i64 / m as i64) as i32);
        self.events.push(Event::Trained { kind: k, owner: e.owner });
        let Some(at) = e.rally else {
            // Finds its own partner.
            if k == Kind::TradeCart { self.get_mut(id).unwrap().start(Order::Trade { home: e.id, far: 0, back: false }) }
            return;
        };
        if self.map.occ[self.map.tile_at(at.0, at.1)] != e.id { return self.follow(id, at, e.rally_for) }
        // The flag is on this very building: gather inside.
        let slot = (id & 0xffff) as usize;
        let mut u = self.ents[slot].take().unwrap();
        if self.welcomes(e, &u) { u.shelter(e) }
        self.ents[slot] = Some(u);
    }

    /// Sends a unit to a rally point, to do there whatever suits it; `r` is the resource that was there when the flag was set.
    pub(crate) fn follow(&mut self, id: u32, (x, y): (i32, i32), r: u8) {
        let e = self.get(id).unwrap();
        let (k, dom) = (e.kind, self.dom(e));
        let mut t = self.map.tile_at(x, y);
        let works = (k == Kind::Villager && !matches!(r, R_NONE | R_FISH | R_ROCK | R_CLIFF)) || (k == Kind::FishingShip && r == R_FISH);
        if works && self.map.res[t] != r { t = self.find_res(t, r, 12, dom, 0).unwrap_or(t) }
        // A new building there wants hands, an animal wants eating.
        let house = self.get(self.map.occ[t]).filter(|b| b.owner == e.owner).map(|b| (b.id, b.kind, b.done));
        let shelter = self.get(self.map.occ[t]).filter(|b| self.welcomes(b, e)).map(|b| b.id);
        // Game strays while the flag stays, but a flag beside something dangerous is no order to fight it.
        let animal = self.iter().filter(|a| self.edible(e.owner, a) && (a.owner != NOBODY || self.sees(e.owner, a) && (a.carcass() || a.kind.beast().unwrap().way == Way::Flees)))
            .map(|a| (dist(a.x - x, a.y - y), a.id, a.owner)).filter(|a| a.0 < if a.2 == NOBODY { 4 * FP } else { FP * 3 / 2 }).min();
        let order = if k == Kind::TradeCart && self.get(self.map.occ[t]).is_some_and(|m| m.kind == Kind::Market) {
            Order::Trade { home: 0, far: self.map.occ[t], back: false }
        } else if works && self.map.res[t] == r {
            Order::Gather { t: self.find_res(t, r, 4, dom, id).unwrap_or(t) as u32, r }
        } else if let (Kind::Villager, Some((b, Kind::Farm, true))) = (k, house) {
            Order::Farm(b)
        } else if let (Kind::Villager, Some((b, _, false))) = (k, house) {
            Order::Build(b)
        } else if let Some(b) = shelter {
            Order::Enter(b)
        } else if let (Kind::Villager, Some((_, a))) = (k, animal.map(|a| (a.0, a.1))) {
            Order::Butcher(a)
        } else {
            let (x, y) = self.nearest_open(x, y, self.dom(e));
            Order::go(x, y, k.is_military() && k != Kind::Monk)
        };
        self.get_mut(id).unwrap().start(order);
    }
}
