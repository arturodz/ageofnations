//! The small moves of a fight: shooters that step away while they reload, aim together without wasting arrows, and
//! nobody standing where a stone is about to land. All of it through orders a person could give, and no faster.
use crate::{ai::*, combat::ARROW, command::*, data::*, host::*, map::*, world::*};

/// How often in a hundred a player notices the chance in time, by level, and how many orders he gets out at one look.
const EYE: [i32; 3] = [6, 45, 97];
const HANDS: [usize; 3] = [1, 2, 4];
/// Ticks of reloading that are worth using for a step.
const PAUSE: i32 = 8;

fn stepping(o: Order) -> bool { matches!(o, Order::Go { attack: false, .. }) }

impl World {
    pub(crate) fn skirmish(&mut self, p: u8, ai: &AiState, men: &[Body], foes: &[Body]) {
        let level = ai.level as usize - 1;
        if self.rng.below(100) >= EYE[level] { return }
        let Some(f) = centre(foes) else { return };
        let mut hands = HANDS[level];
        let near: Vec<Body> = men.iter().copied().filter(|e| from(e, f) < 14 * FP).collect();
        let mut kinds: Vec<Kind> = near.iter().filter(|e| shoots(e) && !fleet(e.kind)).map(|e| e.kind).collect();
        kinds.sort_unstable();
        kinds.dedup();
        let line: Vec<Body> = near.iter().copied().filter(|e| !shoots(e) && !siege(e) && e.kind != Kind::Monk).collect();
        for k in kinds {
            if hands == 0 { break }
            let group: Vec<Body> = near.iter().copied().filter(|e| e.kind == k).collect();
            if self.step_and_shoot(p, ai, &group, &line, foes, hands) { hands -= 1 }
        }
    }

    /// Riders with bows, wherever they are: each band shoots and is gone before anybody reaches it.
    pub(crate) fn harry(&mut self, p: u8, ai: &AiState, men: &[Body], foes: &[Body]) {
        let mut bows: Vec<Body> = men.iter().copied().filter(|e| fleet(e.kind)).collect();
        if bows.is_empty() || self.rng.below(100) >= EYE[ai.level as usize - 1] { return }
        let mut hands = HANDS[ai.level as usize - 1];
        while let Some(&b) = bows.first().filter(|_| hands > 0) {
            let (band, rest): (Vec<Body>, Vec<Body>) = bows.into_iter().partition(|e| e.kind == b.kind && from(e, (b.x, b.y)) < 4 * FP);
            bows = rest;
            let c = centre(&band).unwrap();
            let near: Vec<Body> = foes.iter().copied().filter(|e| from(e, c) < 9 * FP).collect();
            if !near.is_empty() && self.step_and_shoot(p, ai, &band, &[], &near, 1) { hands -= 1 }
        }
    }

    /// Out from under falling stones, those who would lose more by standing still than by a moment away from the fight, and
    /// then at whoever throws them, seen or not.
    pub(crate) fn duck(&mut self, p: u8, ai: &AiState, men: &[Body]) {
        let mut under: Vec<u32> = vec![];
        let mut from_where = None;
        for s in self.shots.iter().filter(|s| s.prof.splash > 0 && self.hostile(p, s.prof.owner) && s.lands > self.tick + 3) {
            let r = s.prof.splash * FP / 10 + FP / 2;
            let hit: Vec<u32> = men.iter().filter(|e| from(e, s.to) < r && !stepping(e.order)).map(|e| e.id).collect();
            if hit.len() >= 2 { under.extend(hit); from_where = Some(s.from) }
        }
        let Some((x, y)) = from_where else { return };
        if self.rng.below(100) >= EYE[ai.level as usize - 1] { return }
        under.sort_unstable();
        under.dedup();
        self.send(p, &under, Act::Scatter);
        for v in under.chunks(MAX_IDS) { self.run(p, Command::Order { ids: v.to_vec(), act: go(x, y, true), queued: true }) }
    }

    /// One look at the shooters of a kind: a step back or aside while they reload, or a volley at one mark. Returns whether orders were given.
    fn step_and_shoot(&mut self, p: u8, ai: &AiState, group: &[Body], line: &[Body], foes: &[Body], hands: usize) -> bool {
        let Some(c) = centre(group) else { return false };
        let s = self.players[p as usize].stats[group[0].kind as usize];
        let reach = s.range * FP / 10;
        let wait = |w: &World, e: &Body| w.get(e.id).map_or(0, |e| e.cooldown);
        let fleet = fleet(group[0].kind);
        let blades: Vec<&Body> = foes.iter().filter(|e| !shoots(e) && !siege(e) && e.kind != Kind::Monk).collect();
        let after = |e: &Body| group.iter().any(|g| g.id == e.target);
        // Those who come for us and are not held up by the line.
        // Riders with bows keep clear of everybody.
        let hunters: Vec<Body> = if fleet { foes.iter().copied().filter(|e| from(e, c) < reach + 2 * FP).collect() } else { blades.iter().copied().copied().filter(|e| from(e, c) < reach && (after(e) || line.len() < blades.len() && !line.iter().any(|l| l.id == e.target))).collect() };
        // Whoever has just shot has time for a step if somebody is upon him or arrows are in the air; the others go on shooting.
        let fast = hunters.iter().map(|e| self.players[e.owner as usize].stats[e.kind as usize].speed).max().unwrap_or(1);
        let gap = |e: &Body| hunters.iter().map(|h| from(h, (e.x, e.y))).min().unwrap_or(i32::MAX);
        let slow: Vec<Body> = group.iter().copied().filter(|e| wait(self, e) >= PAUSE && !stepping(e.order)).collect();
        let pressed: Vec<Body> = slow.iter().copied().filter(|e| gap(e) < if fleet { reach + 2 * FP } else { reach * 3 / 4 }).collect();
        let slow = if pressed.is_empty() { slow } else { pressed };
        if slow.len() >= if fleet { 1 } else { 2 } {
            let c = centre(&slow).unwrap();
            let pause = slow.iter().map(|e| wait(self, e)).sum::<i32>() / slow.len() as i32;
            let arrows: Vec<(i32, i32)> = self.shots.iter().filter(|q| q.target != 0 && q.prof.splash == 0 && q.lands > self.tick + 4 && slow.iter().any(|g| g.id == q.target)).map(|q| (q.from.0 - q.to.0, q.from.1 - q.to.1)).collect();
            let (team, lim) = (self.players[p as usize].team, self.map.n * FP - 1);
            let clear = |w: &World, q: (i32, i32)| q.0 >= 0 && q.1 >= 0 && q.0 <= lim && q.1 <= lim && w.map.open(w.map.tile_at(q.0, q.1), team);
            let mut options = vec![(if fleet { -500 } else { 100 }, None)];
            if let Some(h) = centre(&hunters) {
                // Whoever is faster catches us anyway, and then strikes at our backs.
                let worth = 100 + (s.speed * 100 / fast - 92) * 4;
                // As far as the reloading lets us, and a little further when the legs are good enough to get clear.
                let d = (s.speed * pause / GSEC / 1000).clamp(if fleet { 2 } else { 1 }, 4) + (s.speed * 10 > fast * 13) as i32 * 2;
                // Behind the line, if there is one, or straight away from them, or wherever there is room.
                let behind = centre(line).filter(|_| line.len() >= 4).map(|l| towards(l, h, -3)).filter(|b| apart(*b, c) < 5 * FP);
                let away = towards(c, behind.unwrap_or((c.0 * 2 - h.0, c.1 * 2 - h.1)), d);
                let (vx, vy) = (away.0 - c.0, away.1 - c.1);
                for turn in [0, 4, -4, 8, -8] {
                    let v = ((vx * cos32(turn) - vy * sin32(turn)) / 1024, (vx * sin32(turn) + vy * cos32(turn)) / 1024);
                    let room = hunters.iter().map(|e| from(e, (c.0 + v.0, c.1 + v.1))).min().unwrap();
                    if [1, 2].iter().all(|n| clear(self, (c.0 + v.0 * n / 2, c.1 + v.1 * n / 2))) { options.push((worth + room * 10 / FP - turn.abs() * 3, Some(v))) }
                }
            }
            if let Some(&(x, y)) = arrows.first() {
                let l = dist(x, y).max(1);
                let side = if self.tick / 40 % 2 == 0 { 1 } else { -1 };
                // An arrow dodged is a wound less; the step itself costs a little order.
                let v = (-y * side * FP / l, x * side * FP / l);
                if clear(self, (c.0 + v.0, c.1 + v.1)) { options.push((70 + arrows.len() as i32 * 100 / slow.len() as i32, Some(v))) }
            }
            let Some(Some((dx, dy))) = self.choose(ai.level, 60, options) else { return self.aim(p, group, foes, &s, hands) };
            let to = (c.0 + dx, c.1 + dy);
            let ids = ids(&slow);
            // Everybody keeps his place in the ranks, or half of them would run across each other; then round to shoot.
            let front = centre(&hunters).unwrap_or(centre(foes).unwrap());
            self.send(p, &ids, Act::Move { x: to.0, y: to.1, fx: front.0 - to.0, fy: front.1 - to.1, attack: false, width: 0 });
            for v in ids.chunks(MAX_IDS) { self.run(p, Command::Order { ids: v.to_vec(), act: go(to.0, to.1, true), queued: true }) }
            if slow.len() * 2 > group.len() { return true }
        }
        self.aim(p, group, foes, &s, hands)
    }

    /// Aim together, but not a whole company at one man.
    fn aim(&mut self, p: u8, group: &[Body], foes: &[Body], s: &Stats, hands: usize) -> bool {
        let c = centre(group).unwrap();
        let mut free: Vec<Body> = group.iter().copied().filter(|e| !stepping(self.get(e.id).unwrap().order) && !matches!(e.order, Order::Attack(q) if self.get(q).is_some())).collect();
        if free.len() < 2 { return false }
        let mut left = foes.to_vec();
        for _ in 0..hands {
            if free.is_empty() { break }
            let Some((q, n)) = self.mark(&free, &left, s, c) else { break };
            let mark = left.iter().position(|e| e.id == q).unwrap();
            let at = left.swap_remove(mark);
            free.sort_by_key(|e| (from(e, (at.x, at.y)), e.id));
            let crew: Vec<u32> = ids(&free.split_off(0)[..]);
            let (crew, rest) = crew.split_at(n.min(crew.len()));
            free = group.iter().copied().filter(|e| rest.contains(&e.id)).collect();
            self.run(p, Command::Order { ids: crew.to_vec(), act: Act::Target(q), queued: false });
        }
        true
    }

    /// The best mark in reach of a group of shooters, and how many of them it takes.
    fn mark(&self, group: &[Body], foes: &[Body], s: &Stats, c: (i32, i32)) -> Option<(u32, usize)> {
        let reach = s.range * FP / 10;
        foes.iter().filter(|e| from(e, c) < reach + FP).map(|e| {
            let them = &self.players[e.owner as usize].stats[e.kind as usize];
            let hit = damage(s.atk, s.pierce, &s.bonus, them);
            let need = (e.hp * 115 / 100 + hit - 1) / hit;
            let u = self.get(e.id).unwrap();
            // Without Ballistics, arrows at someone walking past are wasted; one coming straight at us runs into them.
            let (dx, dy) = (c.0 - u.x, c.1 - u.y);
            let l = dist(dx, dy).max(1) as i64;
            let passing = u.anim == Anim::Walk && s.lead < 50 && l > ARROW as i64 * 2 && (u.face.0 as i64 * dx as i64 + u.face.1 as i64 * dy as i64) / l < 900;
            let worth = self.price(e) * 100 / need.max(3) * if passing { 25 } else { 100 } / 100 - from(e, c) * 3 / FP * 20;
            (worth, e.id, need.max(1) as usize)
        }).max().map(|m| (m.1, m.2.min(group.len())))
    }
}
