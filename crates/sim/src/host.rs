//! The computer player's soldiers: scouting, raids, defence, attacks, and how a battle is fought.
//! What to send and whether to go at all is read off `forecast`, so an escort goes along when it is worth having.
use crate::{ai::*, combat::HILL, command::*, data::*, forecast::*, garrison::{admits, room}, plan::*, map::*, victory::{How, HOLD, WAIT}, world::*};
use Kind::*;

#[derive(PartialEq, Clone, Copy, Default)]
enum Phase { #[default] Muster, March, Embark, Cross, Assault }

/// The choices about a fight that are counted, for whoever studies matches.
#[derive(Clone, Copy, Debug)]
pub enum Deed { HomeGood, HomeCostly, Gather, Shelter, BaseTrade, FieldFight, FieldLeave, Raze, NothingPays, Landing }
pub const DEEDS: [Deed; 10] = { use Deed::*; [HomeGood, HomeCostly, Gather, Shelter, BaseTrade, FieldFight, FieldLeave, Raze, NothingPays, Landing] };

/// What to do about enemies in the town: meet them, gather under the walls first, stay out of their way, or strike at theirs.
#[derive(PartialEq, Clone, Copy, Debug)]
enum Stand { Meet, Gather, Shelter, Strike(u32) }

#[derive(Default)]
pub struct Host {
    phase: Phase,
    /// The attacking force; whoever is in neither list guards the town.
    main: Vec<u32>,
    raid: Vec<u32>,
    /// The scout.
    eyes: u32,
    /// Where the force and its riders form up, and what they are after.
    stage: [(i32, i32); 2],
    target: (i32, i32),
    /// The force has come together and set out, and when it should be there.
    formed: bool,
    due: u32,
    /// On the way to an ally under attack.
    aid: bool,
    since: u32,
    /// Grows after failed attacks and shrinks after good ones.
    wary: i32,
    lost_mark: i32,
    killed_mark: i32,
    raid_since: u32,
    raid_goal: (i32, i32),
    /// Until when the riders are on their way round the enemy.
    swing: u32,
    /// Where allies are asked to strike with us, and since when.
    call: Option<((i32, i32), u32)>,
    /// Waiting for the enemy under our own walls, and whether even there only behind them.
    holds: bool,
    hides: bool,
    /// Staking the town on an attack.
    gamble: bool,
    /// Places aboard wanted for an attack across the water.
    pub(crate) berths: usize,
    /// The best our soldiers were worth of late. Theirs do not grow fewer because ours have fallen.
    peak: i32,
    /// The transports of an attack, where they lie to let people off, and the ground beside it.
    fleet: Vec<u32>,
    port: (i32, i32),
    beach: (i32, i32),
}

impl Host {
    /// Whether a transport is taken up for an attack.
    pub(crate) fn needs(&self, ship: u32) -> bool { matches!(self.phase, Phase::Embark | Phase::Cross) && self.fleet.contains(&ship) }
    /// Whether somebody is with the attacking force.
    pub(crate) fn leads(&self, who: u32) -> bool { self.main.contains(&who) }
}

/// Longest the villagers stay in shelter, and shortest from the all-clear to the next alarm, in ticks.
const SHELTER: u32 = 20 * TICKS_PER_SEC;
const WORK: u32 = 60 * TICKS_PER_SEC;
/// Value of a raiding party that villagers do not fight by hand.
const MOB: i32 = 400;
/// Longest a force takes to go aboard, and to cross.
const BOARDING: u32 = 90 * TICKS_PER_SEC;
const CROSSING: u32 = 180 * TICKS_PER_SEC;
/// Longest a force waits for its allies before the attack.
const PATIENCE: u32 = 30 * TICKS_PER_SEC;

pub(crate) fn go(x: i32, y: i32, attack: bool) -> Act { Act::Move { x, y, fx: 0, fy: 0, attack, width: 0 } }
pub(crate) fn ids<'a>(v: impl IntoIterator<Item = &'a Body>) -> Vec<u32> { v.into_iter().map(|e| e.id).collect() }
pub(crate) fn centre<'a>(v: impl IntoIterator<Item = &'a Body>) -> Option<(i32, i32)> {
    let (x, y, n) = v.into_iter().fold((0i64, 0i64, 0i64), |a, e| (a.0 + e.x as i64, a.1 + e.y as i64, a.2 + 1));
    (n > 0).then(|| ((x / n) as i32, (y / n) as i32))
}
pub(crate) fn from(e: &Body, at: (i32, i32)) -> i32 { dist(e.x - at.0, e.y - at.1) }
pub(crate) fn apart(a: (i32, i32), b: (i32, i32)) -> i32 { dist(a.0 - b.0, a.1 - b.1) }
/// The point `d` tiles from `a` towards `b`.
pub(crate) fn towards(a: (i32, i32), b: (i32, i32), d: i32) -> (i32, i32) {
    let l = apart(a, b).max(1) as i64;
    (a.0 + ((b.0 - a.0) as i64 * (d * FP) as i64 / l) as i32, a.1 + ((b.1 - a.1) as i64 * (d * FP) as i64 / l) as i32)
}
fn class_of(e: &Body) -> u32 { BASE[e.kind as usize].class }
/// Engines are made for walls. Wagons and carts made against men fight in the line of the shooters.
pub(crate) fn siege(e: &Body) -> bool { class_of(e) & class::SIEGE != 0 && (BASE[e.kind as usize].atk == 0 || BASE[e.kind as usize].bonus.iter().any(|b| b.0 & class::BLD != 0)) }
fn charge(e: &Body) -> bool { BASE[e.kind as usize].once }
fn rider(e: &Body) -> bool { class_of(e) & class::MCAV != 0 && BASE[e.kind as usize].range == 0 }
pub(crate) fn shoots(e: &Body) -> bool { !siege(e) && BASE[e.kind as usize].range >= 20 }
/// Riders with bows: they raid and hit and run, and never stand in a line.
pub(crate) fn fleet(k: Kind) -> bool { let s = &BASE[k as usize]; s.class & class::ARCH != 0 && s.class & class::CAV != 0 && s.speed >= 1300 }
pub(crate) fn idle(e: &Body) -> bool { e.order == Order::Idle && e.target == 0 }
fn fort(k: Kind) -> bool { matches!(k, TownCenter | Castle | Stronghold | Tower | BombardTower) }

impl World {
    pub(crate) fn command_army(&mut self, p: u8, ai: &mut AiState, t: &Town) {
        let mut h = std::mem::take(&mut ai.host);
        self.lead_army(p, ai, &mut h, t);
        ai.host = h;
    }

    /// Enemy buildings we know of.
    pub(crate) fn known(&self, p: u8) -> impl Iterator<Item = &Ent> + '_ {
        let team = self.players[p as usize].team;
        self.iter().filter(move |b| b.kind.is_building() && !b.kind.is_wall() && b.seen >> team & 1 == 1 && self.hostile(p, b.owner))
    }

    fn lead_army(&mut self, p: u8, ai: &mut AiState, h: &mut Host, t: &Town) {
        let (ships, land): (Vec<Body>, Vec<Body>) = t.army.iter().partition(|e| e.kind.is_ship());
        self.sail(p, ai, h, &ships, t);
        self.ferry(p, ai, h, t, &land);
        let here = |v: &mut Vec<u32>| v.retain(|i| land.iter().chain(&t.aboard).any(|e| e.id == *i));
        here(&mut h.main);
        here(&mut h.raid);
        // Whoever is taken alive works for us.
        let fresh: Vec<u32> = land.iter().filter(|e| BASE[e.kind as usize].range == 0 && !siege(e) && !self.get(e.id).unwrap().capture).map(|e| e.id).collect();
        if !fresh.is_empty() { self.send(p, &fresh, Act::Capture(true)) }
        self.duck(p, ai, &land);
        self.harry(p, ai, &land, &t.foes);
        self.guard_king(p, ai, t);
        let monks = self.pilgrims(p, ai, t, &land);
        let land: Vec<Body> = land.into_iter().filter(|e| !monks.contains(&e.id)).collect();
        self.scout(p, ai, h, &land);
        let land: Vec<Body> = land.into_iter().filter(|e| e.id != h.eyes).collect();
        self.raid(p, ai, h, t, &land);

        // The raid has passed, or has gone on for so long that hiding costs more than it saves.
        if self.players[p as usize].bell && (t.threat.is_empty() || self.tick > ai.bell + SHELTER) {
            self.run(p, Command::Bell(false));
            ai.bell = self.tick;
        }
        if t.threat.is_empty() && self.due(ai, 40) {
            for s in t.sites.iter().filter(|s| fort(s.kind)) {
                let out: Vec<u32> = self.get(s.id).map_or(vec![], |b| b.guests.iter().copied().filter(|g| Some(*g) != t.king).collect());
                for who in out { self.run(p, Command::Release { at: s.id, who }) }
            }
        }
        // What comes near the army drawn up outside the town is as good as at the door.
        let drawn = centre(land.iter().filter(|e| !h.raid.contains(&e.id))).filter(|_| h.phase == Phase::Muster && t.threat.is_empty());
        let mut threat: Vec<Body> = drawn.map_or(vec![], |c| t.foes.iter().copied().filter(|e| from(e, c) < 13 * FP).collect());
        if let Some(c) = drawn { threat.sort_by_key(|e| (from(e, c), e.id)) } else { threat.clone_from(&t.threat) }
        // Ships that shell the shore are for our own ships, unless we have the bows to answer. Those that bring people are met on the beach.
        let warship = |e: &Body| e.kind.is_ship() && e.kind != Transport;
        let bows: i32 = land.iter().filter(|e| shoots(e)).map(|e| self.price(e)).sum();
        if threat.iter().filter(|e| warship(e)).map(|e| self.price(e)).sum::<i32>() > bows { threat.retain(|e| !warship(e)) }
        let danger: i32 = threat.iter().map(|e| self.price(e)).sum();
        let force: Vec<Body> = land.iter().copied().filter(|e| h.main.contains(&e.id)).collect();
        let power: i32 = force.iter().map(|e| self.price(e)).sum();
        // Defence comes first; an attack already under way only turns back for a serious threat.
        if danger > 0 && !(h.phase != Phase::Muster && (h.gamble || danger * 3 < power)) {
            // Nobody comes back across the water in time: whoever is there fights on, and the others defend.
            let at = self.land((threat[0].x, threat[0].y));
            let away = h.phase == Phase::Cross || force.first().is_some_and(|e| self.land((e.x, e.y)) != at);
            let men: Vec<Body> = land.iter().copied().filter(|e| self.land((e.x, e.y)) == at && !(away && h.main.contains(&e.id))).collect();
            self.defend(p, ai, h, t, &men, &threat, danger);
            if !away { return }
        }
        h.holds = false;
        match h.phase {
            Phase::Muster => self.muster(p, ai, h, t, &land),
            Phase::March => {
                let Some(c) = self.bulk(&force) else { h.phase = Phase::Muster; return };
                let ambush: i32 = t.foes.iter().filter(|e| from(e, c) < 9 * FP).map(|e| self.price(e)).sum();
                let ready = [false, true].into_iter().enumerate().all(|(i, r)| centre(force.iter().filter(|e| rider(e) == r)).is_none_or(|c| apart(c, h.stage[i]) < 7 * FP));
                if !h.formed && ambush * 5 <= power {
                    // Those who come from all over the town set out together, or the enemy meets them one by one.
                    let late: Vec<Body> = force.iter().copied().filter(|e| from(e, c) > 9 * FP).collect();
                    if late.iter().map(|e| self.price(e)).sum::<i32>() * 8 < power || self.tick > h.since + 800 { self.depart(p, h, &force) }
                    else if self.due(ai, 80) { self.send(p, &ids(&late), go(c.0, c.1, false)) }
                    return;
                }
                // Both arms strike together, and with them whoever of our side is on the way to the same place.
                let friends = || self.allies(p).filter_map(|q| self.players[q as usize].ai.as_ref()).any(|o| o.host.phase == Phase::March && apart(o.host.target, h.target) < 25 * FP && self.tick < o.host.since + PATIENCE);
                if ambush * 5 > power || self.tick > h.due || ready && (self.tick > h.since + PATIENCE * 2 || !friends()) {
                    h.phase = Phase::Assault;
                    h.since = self.tick;
                }
            }
            Phase::Embark => self.embarking(p, ai, h, t, &force),
            Phase::Cross => self.crossing(p, ai, h, t, &force),
            Phase::Assault => self.assault(p, ai, h, t, &land, &force),
        }
    }

    /// The king lives in the strongest house there is, and moves only when all is quiet.
    fn guard_king(&mut self, p: u8, ai: &AiState, t: &Town) {
        let Some(k) = t.king.filter(|_| self.due(ai, 100)).and_then(|k| self.get(k)) else { return };
        let (id, inside, at) = (k.id, k.inside, (k.x, k.y));
        if matches!(k.order, Order::Enter(b) if self.get(b).is_some()) { return }
        let Some((hp, _, b)) = t.sites.iter().filter(|s| s.id == inside || self.get(s.id).is_some_and(|b| self.welcomes(b, k))).map(|s| (self.get(s.id).map_or(0, |b| b.hp), -apart((s.x, s.y), at), s.id)).max() else { return };
        if b == inside || inside != 0 && (!t.threat.is_empty() || self.get(inside).is_some_and(|i| i.hp * 3 > hp * 2)) { return }
        if inside != 0 { self.run(p, Command::Release { at: inside, who: id }) }
        self.run(p, Command::Order { ids: vec![id], act: Act::Enter(b), queued: false });
    }

    /// Relics we know of that nobody has.
    pub(crate) fn lying(&self, p: u8) -> impl Iterator<Item = usize> + '_ {
        let team = self.players[p as usize].team;
        (0..self.relics.len()).filter(move |&i| self.relics[i].by == 0 && self.relics[i].seen >> team & 1 == 1)
    }
    /// Sends monks with nothing to do for relics nobody guards. Returns those who are on such an errand, whom the army leaves alone.
    fn pilgrims(&mut self, p: u8, ai: &AiState, t: &Town, land: &[Body]) -> Vec<u32> {
        let due = self.due(ai, 40);
        let mut away = vec![];
        for m in land.iter().filter(|e| e.kind == Monk) {
            let e = self.get(m.id).unwrap();
            if ai.sea.takes(m.id) { away.push(m.id); continue }
            if self.carries(m.id) {
                away.push(m.id);
                if let Some(b) = self.cloister(e).filter(|b| due && idle(m) && self.get(*b).is_some_and(|b| self.land((b.x, b.y)) == self.land((m.x, m.y)))) { self.run(p, Command::Order { ids: vec![m.id], act: Act::Enter(b), queued: false }) }
                continue;
            }
            let safe = |at: (i32, i32)| self.safe(p, t, at);
            if let Order::Fetch(i) = m.order {
                let r = self.relics[i as usize];
                if safe((r.x, r.y)) && safe((m.x, m.y)) { away.push(m.id) } else { self.run(p, Command::Order { ids: vec![m.id], act: go(t.home.0, t.home.1, false), queued: false }) }
                continue;
            }
            if !due || !idle(m) || self.cloister(e).is_none() { continue }
            let taken: Vec<u8> = self.iter().filter(|o| o.kind == Monk && o.owner != NOBODY && !self.hostile(p, o.owner)).filter_map(|o| if let Order::Fetch(i) = o.order { Some(i) } else { None }).collect();
            let Some((_, i)) = self.lying(p).filter(|&i| !taken.contains(&(i as u8)) && self.land((self.relics[i].x, self.relics[i].y)) == self.land((m.x, m.y)) && safe((self.relics[i].x, self.relics[i].y))).map(|i| (from(m, (self.relics[i].x, self.relics[i].y)), i)).min() else { continue };
            self.run(p, Command::Order { ids: vec![m.id], act: Act::Relic(i as u8), queued: false });
            away.push(m.id);
        }
        away
    }

    /// What it is worth to stop those who are about to win, in resources: more with every minute. Everybody is told of it.
    pub(crate) fn rush(&self, p: u8, of: impl Fn(How, u32) -> bool) -> i32 {
        let team = self.players[p as usize].team;
        self.clocks.iter().filter(|c| c.team != team && of(c.how, c.of)).map(|c| { let all = if c.how == How::Hill { HOLD } else { WAIT } as i32; 3000 + 12_000 * (all - (c.ends - self.tick.min(c.ends)) as i32).max(0) / all }).max().unwrap_or(0)
    }
    /// The same for what hangs on one building.
    fn stake(&self, p: u8, b: &Ent) -> i32 { self.rush(p, |how, of| of == b.id || how == How::Relics && self.relics.iter().any(|r| r.by == b.id)) }

    fn sail(&mut self, p: u8, ai: &AiState, h: &Host, ships: &[Body], t: &Town) {
        self.burst(p, ai, t);
        if !self.due(ai, 120) { return }
        let mut ships: Vec<Body> = ships.iter().copied().filter(|e| !charge(e)).collect();
        // While nobody has found their town, one ship goes to look for it.
        if let Some(i) = ships.iter().position(|e| !gunship(e.kind)).filter(|_| !self.known(p).any(|b| b.kind == TownCenter)) {
            let e = ships.remove(i);
            if idle(&e) { let (x, y) = self.unseen_spot(p, e.id, 7); self.run(p, Command::Order { ids: vec![e.id], act: go(x, y, false), queued: false }) }
        }
        // An escort clears the way for those who cross, and stays until they are ashore.
        if matches!(h.phase, Phase::Embark | Phase::Cross) {
            let at = if h.phase == Phase::Cross { Some(h.port) } else { t.ferries.iter().find(|f| h.fleet.contains(&f.id)).map(|f| (f.x, f.y)) };
            let Some(at) = at else { return };
            let late = ids(ships.iter().filter(|e| idle(e) && from(e, at) > 6 * FP));
            return self.send(p, &late, go(at.0, at.1, true));
        }
        let team = self.players[p as usize].team;
        // The big guns open up on the shore when no enemy ship is in sight, and the others lie beside them.
        let guns = ids(ships.iter().filter(|e| idle(e) && gunship(e.kind)));
        ships.retain(|e| !gunship(e.kind));
        let free: Vec<u32> = ids(ships.iter().filter(|e| idle(e)));
        if let Some(g) = guns.first().filter(|_| !t.foes.iter().any(|e| e.kind.is_ship()) && ships.len() >= guns.len()) {
            let (from, k) = self.get(*g).map(|e| ((e.x, e.y), e.kind)).unwrap();
            if let Some((_, b, at)) = self.broadside(p, k) {
                self.send(p, &guns, Act::Target(b));
                let at = towards(at, from, self.players[p as usize].stats[k as usize].range / 10);
                let at = self.nearest_open(at.0, at.1, SHIP_DOM);
                return self.send(p, &free, go(at.0, at.1, true));
            }
        }
        if free.is_empty() { return }
        // Ships and docks first; with the water ours, whatever stands near the shore.
        let near = |x: i32, y: i32| apart((x, y), t.home);
        let sea = self.iter().filter(|e| self.hostile(p, e.owner) && (e.kind.is_ship() && self.sees(p, e) || e.kind == Dock && e.seen >> team & 1 == 1)).map(|e| (near(e.x, e.y), e.x, e.y)).min()
            .or_else(|| self.known(p).filter(|b| b.kind != Castle).filter(|b| self.nearest_within(b.x, b.y, SHIP_DOM, 7).is_some_and(|at| apart(at, (b.x, b.y)) < 6 * FP)).map(|b| (near(b.x, b.y), b.x, b.y)).min());
        let Some((d, x, y)) = sea else { return };
        // Near home a few are enough against a few; nobody goes far out without company, nor against a fleet that is too strong.
        if d > 25 * FP && free.len() < if ai.course == Plan::Naval { 5 } else { 3 } { return }
        let theirs: Vec<&Body> = t.foes.iter().filter(|e| e.kind.is_ship() && from(e, (x, y)) < 12 * FP).collect();
        if !theirs.is_empty() && margin([&self.squads(ships.iter().filter(|e| free.contains(&e.id))), &self.squads(theirs.into_iter())], [100; 2]) + self.error(ai.level, 400) < if d > 25 * FP { -100 } else { -400 } { return }
        let (x, y) = self.nearest_open(x, y, SHIP_DOM);
        self.send(p, &free, go(x, y, true))
    }

    /// What a broadside of one kind of ship is worth against the building of theirs that it pays most to shell from our waters,
    /// that building, and where it stands. Forts it outranges do not count against it.
    pub(crate) fn broadside(&self, p: u8, k: Kind) -> Option<(i32, u32, (i32, i32))> {
        let dock = self.iter().find(|e| e.owner == p && e.kind == Dock)?;
        let sea = |at: (i32, i32)| self.isles[self.map.tile_at(at.0, at.1)];
        let home = self.nearest_open(dock.x, dock.y, SHIP_DOM);
        let s = &self.players[p as usize].stats[k as usize];
        let men = [Squad { s, n: 120_000 / value(&s.cost) }];
        self.known(p).filter_map(|b| {
            let at = self.nearest_within(b.x, b.y, SHIP_DOM, s.range / 10 + 1)?;
            if apart(at, (b.x, b.y)) > s.range * FP / 10 || sea(at) != sea(home) { return None }
            let fire: Vec<_> = self.fire(p, at, 9).into_iter().filter(|f| f.0.range >= s.range).collect();
            Some((raze(&men, (b.kind, &BASE[b.kind as usize]), b.hp, &fire, 100).0 - apart(at, home) / FP, b.id, (b.x, b.y)))
        }).filter(|s| s.0 > 0).max()
    }

    // --- Across the water ---

    /// The land a point lies on, or the nearest within three tiles of it; 0 at sea.
    pub(crate) fn land(&self, at: (i32, i32)) -> i16 {
        let (x, y) = (at.0 / FP, at.1 / FP);
        (0..=3i32).find_map(|r| (-r..=r).flat_map(|b| (-r..=r).map(move |a| (a, b))).filter(|(a, b)| a.abs().max(b.abs()) == r && self.map.inside(x + a, y + b)).map(|(a, b)| self.isles[self.map.idx(x + a, y + b)]).find(|&l| l > 0)).unwrap_or(0)
    }

    /// As many of a party as there are places aboard, of every kind its share.
    fn aboard(party: &[Body], seats: usize) -> Vec<Body> { if party.len() <= seats { party.to_vec() } else { (0..seats).map(|i| party[i * party.len() / seats]).collect() } }

    /// Ships that can take people over, and how many each.
    pub(crate) fn ferries(&self, t: &Town) -> Vec<(Body, usize)> { t.ferries.iter().filter(|f| idle(f)).map(|f| { let e = self.get(f.id).unwrap(); (*f, self.room(e).saturating_sub(e.guests.len())) }).filter(|f| f.1 > 0).collect() }

    /// Where to land for an attack: near the target, out of reach of the forts and soldiers we know of, and not too far from the ships.
    fn beach(&mut self, p: u8, ai: &AiState, t: &Town, ship: (i32, i32), target: (i32, i32)) -> Option<((i32, i32), (i32, i32))> {
        let (sea, land, m, team) = (self.isles[self.map.tile_at(ship.0, ship.1)], self.land(target), &self.map, self.players[p as usize].team);
        let forts: Vec<(i32, i32)> = self.known(p).filter(|b| fort(b.kind) && b.done).map(|b| (b.x, b.y)).collect();
        let mid = |t: usize| { let (x, y) = m.xy(t); (x * FP + FP / 2, y * FP + FP / 2) };
        // A beach behind thick woods or a wall is a trap.
        let way = self.roam(p, target);
        let mut options = vec![];
        for s in (0..self.isles.len()).filter(|&s| self.isles[s] == sea && m.open(s, SHIP_DOM)) {
            let (x, y) = m.xy(s);
            let Some(l) = [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)].into_iter().filter(|q| m.inside(q.0, q.1)).map(|q| m.idx(q.0, q.1)).find(|&l| self.isles[l] == land && m.open(l, team)) else { continue };
            let (port, at) = (mid(s), mid(l));
            let guards: i32 = t.foes.iter().filter(|e| from(e, at) < 9 * FP).map(|e| self.price(e)).sum();
            options.push((-apart(at, target) / FP - apart(port, ship) / FP / 4 - forts.iter().filter(|f| apart(**f, at) < 10 * FP).count() as i32 * 40 - guards / 20 - !way[l] as i32 * 100, (port, at)));
        }
        self.choose(ai.level, 30, options)
    }

    /// Calls the force aboard for an attack across the water.
    fn embark_all(&mut self, p: u8, ai: &mut AiState, h: &mut Host, t: &Town, party: &[Body], target: (i32, i32)) {
        let c = centre(party).unwrap();
        let mut ferries = self.ferries(t);
        ferries.sort_by_key(|f| (from(&f.0, c), f.0.id));
        let Some((port, beach)) = ferries.first().and_then(|f| self.beach(p, ai, t, (f.0.x, f.0.y), target)) else { h.since = self.tick; return };
        h.fleet.clear();
        let mut rest = ids(party);
        for (f, n) in ferries {
            if rest.is_empty() { break }
            let crew = rest.split_off(rest.len().saturating_sub(n));
            h.fleet.push(f.id);
            self.run(p, Command::Order { ids: crew, act: Act::Enter(f.id), queued: false });
        }
        let pl = &self.players[p as usize];
        (h.lost_mark, h.killed_mark) = (pl.lost, pl.killed);
        (h.phase, h.main, h.aid, h.target, h.since, h.call, h.port, h.beach) = (Phase::Embark, ids(party), false, target, self.tick, Some((target, self.tick)), port, beach);
        ai.deeds[Deed::Landing as usize] += 1;
        self.tell(p, ai, "I am crossing the water to attack them. Join me!");
    }

    fn embarking(&mut self, p: u8, ai: &AiState, h: &mut Host, t: &Town, late: &[Body]) {
        if !self.due(ai, 40) { return }
        let there: Vec<Body> = t.aboard.iter().copied().filter(|e| h.main.contains(&e.id)).collect();
        if late.is_empty() || self.tick > h.since + BOARDING {
            let sum = |v: &[Body]| v.iter().map(|e| self.price(e)).sum::<i32>();
            if there.len() < 4 || sum(&there) < sum(late) { return self.stand_down(p, h) }
            h.main = ids(&there);
            h.fleet.retain(|f| self.get(*f).is_some_and(|f| !f.guests.is_empty()));
            (h.phase, h.since) = (Phase::Cross, self.tick);
            return self.send(p, &h.fleet.clone(), Act::Unload { x: h.beach.0, y: h.beach.1 });
        }
        // Whoever found a ship full or gone takes another.
        for e in late.iter().filter(|e| idle(e)) {
            let ship = h.fleet.iter().filter_map(|f| self.get(*f)).filter(|f| f.guests.len() < self.room(f)).map(|f| (from(e, (f.x, f.y)), f.id)).min();
            if let Some((_, f)) = ship { self.run(p, Command::Order { ids: vec![e.id], act: Act::Enter(f), queued: false }) }
        }
    }

    fn crossing(&mut self, p: u8, ai: &mut AiState, h: &mut Host, t: &Town, ashore: &[Body]) {
        let afloat = t.aboard.iter().any(|e| h.main.contains(&e.id));
        if let Some(c) = centre(ashore) {
            let near: Vec<Body> = t.foes.iter().copied().filter(|e| from(e, c) < 10 * FP).collect();
            if !near.is_empty() { self.battle(p, ai, h, ashore, &near) }
        }
        if !afloat { (h.phase, h.since) = (Phase::Assault, self.tick); return }
        if self.tick > h.since + CROSSING { return self.stand_down(p, h) }
        if !self.due(ai, 80) { return }
        let stuck = ids(t.ferries.iter().filter(|f| h.fleet.contains(&f.id) && idle(f) && self.get(f.id).is_some_and(|f| !f.guests.is_empty())));
        if !stuck.is_empty() { self.send(p, &stuck, Act::Unload { x: h.beach.0, y: h.beach.1 }) }
    }

    /// Transports that are not on their way to an attack: they bring more people after one, fetch those left abroad, and wait by the dock.
    fn ferry(&mut self, p: u8, ai: &AiState, h: &Host, t: &Town, land: &[Body]) {
        if t.ferries.is_empty() || !self.due(ai, 120) { return }
        let home = self.land(t.home);
        let over = h.phase == Phase::Assault && land.iter().any(|e| h.main.contains(&e.id) && self.land((e.x, e.y)) != home);
        let mut free = self.ferries(t);
        free.retain(|f| !(matches!(h.phase, Phase::Embark | Phase::Cross) && h.fleet.contains(&f.0.id)));
        // Nobody is left behind on the gangway.
        free.retain(|f| !land.iter().any(|e| e.order == Order::Enter(f.0.id)));
        for f in t.ferries.iter().filter(|f| idle(f) && !(matches!(h.phase, Phase::Embark | Phase::Cross) && h.fleet.contains(&f.id)) && !land.iter().any(|e| e.order == Order::Enter(f.id))) {
            if self.get(f.id).unwrap().guests.is_empty() { continue }
            free.retain(|o| o.0.id != f.id);
            let (x, y) = if over { h.beach } else { t.home };
            self.run(p, Command::Order { ids: vec![f.id], act: Act::Unload { x, y }, queued: false });
        }
        let mut wait: Vec<Body> = land.iter().copied().filter(|e| idle(e) && !fleet(e.kind) && e.kind != Monk && !h.main.contains(&e.id) && !h.raid.contains(&e.id)).collect();
        if over && t.threat.is_empty() { wait.retain(|e| self.land((e.x, e.y)) == home); if wait.len() < 6 { wait.clear() } }
        else if !over && h.phase == Phase::Muster && self.tick > h.since + 1800 { wait.retain(|e| self.land((e.x, e.y)) != home) }
        else { wait.clear() }
        let dock = t.sites.iter().find(|s| s.kind == Dock && s.done).map(|s| (s.x, s.y));
        for (f, n) in free {
            let Some(first) = wait.iter().min_by_key(|e| (from(e, (f.x, f.y)), e.id)).map(|e| self.land((e.x, e.y))) else {
                if let Some(d) = dock.filter(|d| from(&f, *d) > 8 * FP) { self.run(p, Command::Order { ids: vec![f.id], act: go(d.0, d.1, false), queued: false }) }
                continue;
            };
            let crew: Vec<u32> = ids(wait.iter().filter(|e| self.land((e.x, e.y)) == first).take(n));
            wait.retain(|e| !crew.contains(&e.id));
            self.run(p, Command::Order { ids: crew, act: Act::Enter(f.id), queued: false });
        }
    }

    /// One rider looks at what nobody has seen yet, and later at what the enemy is up to.
    fn scout(&mut self, p: u8, ai: &AiState, h: &mut Host, land: &[Body]) {
        // A people without horses sends the man who came with the settlers.
        let kind = if civ_has(self.players[p as usize].civ, Scout) { Scout } else { Militia };
        if !land.iter().any(|e| e.id == h.eyes) && (kind == Scout || self.tick < 600) { h.eyes = land.iter().filter(|e| e.kind == kind && !h.raid.contains(&e.id) && !h.main.contains(&e.id)).map(|e| e.id).next().unwrap_or(0) }
        let Some(e) = land.iter().find(|e| e.id == h.eyes && e.order == Order::Idle) else { return };
        let stale = self.known(p).filter(|b| b.kind == TownCenter && self.tick > ai.foe[b.owner as usize].1 + 1800).map(|b| (from(e, (b.x, b.y)), b.x, b.y)).min();
        let (x, y) = match stale.filter(|_| self.tick % 40 < 20) { Some((_, x, y)) => towards((x, y), (e.x, e.y), 10), None => self.unseen_spot(p, e.id, 0) };
        self.run(p, Command::Order { ids: vec![e.id], act: go(x, y, false), queued: false });
    }

    /// Fortified buildings of the enemy within reach of a point.
    pub(crate) fn walls_near(&self, p: u8, at: (i32, i32), r: i32) -> Vec<Squad<'_>> {
        self.known(p).filter(|b| fort(b.kind) && b.done && apart(at, (b.x, b.y)) < r * FP).map(|b| Squad { s: &BASE[b.kind as usize], n: 100 }).collect()
    }
    fn our_walls(&self, t: &Town, p: u8, at: (i32, i32)) -> Vec<Squad<'_>> {
        t.sites.iter().filter(|b| b.done && fort(b.kind) && apart(at, (b.x, b.y)) < 9 * FP).map(|b| Squad { s: &self.players[p as usize].stats[b.kind as usize], n: 100 }).collect()
    }
    /// What the ground adds to each side's blows, in percent.
    fn ground(&self, p: u8, us: (i32, i32), them: (i32, i32)) -> [i32; 2] {
        let climb = self.height_at(us.0, us.1) - self.height_at(them.0, them.1);
        let home = self.home(p, us.0, us.1).map_or(0, |(e, share)| (e.home_hp + e.home_atk) * share / 100);
        [100 + home + if climb >= HILL { 15 } else { 0 }, 100 + if climb <= -HILL { 15 } else { 0 }]
    }
    /// The value of the army a player probably has by now: the last one seen, or what his score suggests.
    fn guess(&self, p: u8, ai: &AiState, q: u8) -> i32 {
        let like = (ai.worth.max(300) as i64 * self.score(q) as i64 * 9 / (self.score(p).max(1) as i64 * 10)) as i32;
        like.max(AiState::remembered(ai.foe[q as usize], self.tick))
    }

    // --- What pays ---

    /// Where soldiers can walk from here without breaking anything, as far as we know: walls nobody has seen do not count.
    pub(crate) fn roam(&self, p: u8, from: (i32, i32)) -> Vec<bool> {
        let (n, team) = (self.map.n, self.players[p as usize].team);
        let mut free = vec![false; (n * n) as usize];
        let at = self.nearest_open(from.0, from.1, team);
        let mut todo = vec![self.map.tile_at(at.0, at.1)];
        free[todo[0]] = true;
        while let Some(t) = todo.pop() {
            let (x, y) = self.map.xy(t);
            for (a, b) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if !self.map.inside(a, b) { continue }
                let q = self.map.idx(a, b);
                // A door that stands open for its owner will be shut by the time we are there.
                let shut = |b: &Ent| b.kind.is_gate() && self.hostile(p, b.owner) || !self.map.open(q, team);
                let way = match self.get(self.map.occ[q]) { Some(b) => b.seen >> team & 1 == 0 || !shut(b), None => self.map.open(q, team) };
                if !free[q] && way { free[q] = true; todo.push(q) }
            }
        }
        free
    }
    /// Whether a point or its surroundings lie on ground that can be walked to.
    fn walkable(&self, free: &[bool], at: (i32, i32)) -> bool {
        let (x, y) = (at.0 / FP, at.1 / FP);
        (-3..=3).any(|b| (-3..=3).any(|a| self.map.inside(x + a, y + b) && free[self.map.idx(x + a, y + b)]))
    }

    /// Buildings that shoot at whoever comes near a point, with their arrows: counted if in sight, guessed otherwise.
    fn fire(&self, p: u8, at: (i32, i32), r: i32) -> Vec<(&Stats, i32)> {
        self.known(p).filter(|b| fort(b.kind) && b.done && apart(at, (b.x, b.y)) < r * FP).map(|b| { let s = &BASE[b.kind as usize]; (s, if self.sees(p, b) { self.volley(b) } else { s.arrows + 2 }) }).collect()
    }

    /// What enemy buildings count for, in percent: an army nobody can match is worth little at home, and one at the limit cannot grow.
    fn zeal(&self, p: u8, ai: &AiState) -> i32 {
        let them = (0..self.players.len() as u8).filter(|&q| self.hostile(p, q) && self.players[q as usize].alive).map(|q| self.guess(p, ai, q)).max().unwrap_or(0);
        let full = self.players[p as usize].pop >= self.pop_limit * 9 / 10;
        ((ai.worth as i64 * 150 / them.max(300) as i64) as i32).clamp(100, 400) + full as i32 * 100
    }

    /// Taking down a building with the best part of a group for it, those who shield it from the defenders in sight included:
    /// resources gained, the seconds it takes with the way there, and who goes.
    fn venture(&self, p: u8, men: &[Body], b: &Ent, foes: &[Body], zeal: i32) -> (i32, i32, Vec<u32>) {
        let at = (b.x, b.y);
        let way = centre(men).map_or(0, |c| apart(c, at)) / FP;
        let fire = self.fire(p, at, 9);
        let s = &BASE[b.kind as usize];
        let own = prize(b.kind, s) as i64;
        let zeal = (zeal as i64 * (own + self.stake(p, b) as i64) / own.max(1)) as i32;
        let guards: Vec<Body> = foes.iter().copied().filter(|e| from(e, at) < 10 * FP).collect();
        let (fight, left) = if guards.is_empty() { (0, 1000) } else {
            let mut theirs = self.squads(guards.iter());
            theirs.extend(self.walls_near(p, at, 9));
            let t = trade([&self.squads(men.iter()), &theirs], [100; 2]);
            (t.0, t.1[0])
        };
        let (mut best, mut parts): (Option<(i32, i32, Vec<u32>)>, i32) = (None, 0);
        // Charges are spent where nothing else does as well.
        let charges = men.iter().any(charge);
        for part in [&|_: &Body| true, &|e: &Body| !shoots(e), &siege, &charge, &|e: &Body| !charge(e)] as [&dyn Fn(&Body) -> bool; 5] {
            if best.is_some() && !charges && parts == 3 { break }
            parts += 1;
            let crew: Vec<Body> = men.iter().copied().filter(|e| e.kind != Monk && part(e)).collect();
            if crew.is_empty() { continue }
            let mut force = self.squads(crew.iter());
            for q in &mut force { q.n = q.n * left / 1000 }
            let (net, secs) = raze(&force, (b.kind, s), b.hp, &fire, zeal);
            if best.as_ref().is_none_or(|b| net * (b.1 + 20) > b.0 * (secs + 20)) { best = Some((net, secs, ids(&crew))) }
        }
        let (net, secs, crew) = best.unwrap_or((0, 0, vec![]));
        ((net + fight) * (100 + self.besiegers(b, p).any(|q| q != p) as i32 * self.players[p as usize].eco.joint) / 100, secs + way, crew)
    }

    /// What enemies will destroy around a point in the time it takes to do something about them, with the people at large or in shelter.
    fn harm(&self, p: u8, t: &Town, at: (i32, i32), foes: &[Body], sheltered: bool) -> i32 {
        let people: Vec<&Man> = t.men.iter().filter(|m| apart((m.x, m.y), at) < 9 * FP).collect();
        let all = people.len() as i32;
        // Whoever has them at his heels does not reach the door any more, and there are only so many beds behind it.
        let caught = if !sheltered { all } else {
            let beds: i32 = t.sites.iter().filter(|s| s.done && fort(s.kind) && apart((s.x, s.y), at) < 14 * FP).map(|s| room(s.kind) as i32 - self.get(s.id).map_or(0, |b| b.guests.len() as i32)).sum();
            (people.iter().filter(|m| foes.iter().any(|e| from(e, (m.x, m.y)) < 3 * FP)).count() as i32).max(all - beds)
        };
        // A villager is his price and the work he would have done; in shelter only some work is lost.
        let lost = caught.min(foes.len() as i32) * 110 + caught * 15 + (all - caught) * 25;
        let force = self.squads(foes.iter());
        let towns = t.has(TownCenter);
        lost + t.sites.iter().filter(|s| !s.kind.is_wall() && apart((s.x, s.y), at) < 12 * FP).filter_map(|s| {
            let b = self.get(s.id)?;
            let stats = &self.players[p as usize].stats;
            let fire: Vec<(&Stats, i32)> = t.sites.iter().filter(|f| f.done && fort(f.kind) && apart((f.x, f.y), (s.x, s.y)) < 9 * FP).map(|f| (&stats[f.kind as usize], self.get(f.id).map_or(0, |b| self.volley(b)))).collect();
            let (net, _) = raze(&force, (s.kind, &stats[s.kind as usize]), b.hp, &fire, 100);
            // Whoever loses the last town center has lost most of the match.
            Some(net.max(0) + if net > 0 && s.kind == TownCenter && s.done && towns == 1 { 2000 } else { 0 })
        }).max().unwrap_or(0)
    }

    // --- Raids ---

    /// Who is worth raiding for.
    fn prey(k: Kind) -> bool { matches!(k, Villager | TradeCart | King) }

    fn raid(&mut self, p: u8, ai: &mut AiState, h: &mut Host, t: &Town, land: &[Body]) {
        let manner = ai.course.manner();
        let age = self.players[p as usize].age;
        if h.raid.is_empty() {
            let rest = if ai.temper == Temper::Sly { manner.rest * 2 / 3 } else { manner.rest };
            if !t.threat.is_empty() || self.tick < self.truce() || self.tick < h.raid_since + rest || !self.due(ai, 120) { return }
            let quick = |e: &Body| self.stat(self.get(e.id).unwrap()).speed;
            let mut free: Vec<Body> = land.iter().copied().filter(|e| !h.main.contains(&e.id) && self.land((e.x, e.y)) == self.land(t.home) && (fleet(e.kind) || BASE[e.kind as usize].range == 0 && !siege(e) && (quick(e) >= 1500 || age < 2))).collect();
            free.sort_by_key(|e| (!fleet(e.kind), -quick(e), e.id));
            free.truncate(manner.raiders + age as usize);
            if free.len() < 4 { return }
            let party = self.squads(free.iter());
            let c = centre(&free).unwrap();
            let people = Squad { s: &BASE[Villager as usize], n: 500 };
            // A captive is a hand less for them and one more for us, if there is a bed for him.
            let beds = (self.players[p as usize].cap - self.players[p as usize].pop).clamp(0, 6);
            let mut options = vec![(150 - beds * 40, None)];
            // People we see, and places where some are bound to be.
            let paths = self.roam(p, c);
            let folk: Vec<(i32, i32)> = self.iter().filter(|e| Self::prey(e.kind) && self.hostile(p, e.owner) && self.sees(p, e)).map(|e| (e.x, e.y)).collect();
            let places: Vec<((i32, i32), u8)> = self.iter().filter(|e| Self::prey(e.kind) && self.hostile(p, e.owner) && self.sees(p, e)).map(|e| ((e.x, e.y), e.owner))
                .chain(self.known(p).filter(|b| matches!(b.kind, LumberCamp | MiningCamp | Mill | Farm | Market | TownCenter)).map(|b| ((b.x, b.y), b.owner))).collect();
            for (at, owner) in places {
                if options.len() > 12 { break }
                if self.land(at) != self.land(c) { continue }
                if options.iter().any(|o| o.1.is_some_and(|g| apart(g, at) < 8 * FP)) { continue }
                let mut guards = self.expected(ai, age, self.guess(p, ai, owner) / 4);
                guards.push(people);
                guards.extend(self.walls_near(p, at, 9));
                // Riders do not get through a wall; a gap in it, or none at all, leads straight to them.
                let shut = if self.walkable(&paths, at) { 0 } else { 500 };
                let crowd = folk.iter().filter(|q| apart(**q, at) < 6 * FP).count().min(8) as i32 * 25;
                options.push((margin([&party, &guards], [100; 2]) + crowd - shut - apart(c, at) / FP - if apart(at, h.raid_goal) < 10 * FP { 150 } else { 0 }, Some(at)));
            }
            let Some(Some(goal)) = self.choose(ai.level, 300, options) else { h.raid_since += 400; return };
            h.raid = ids(&free);
            h.raid_goal = goal;
            h.raid_since = self.tick;
            // Round the outside, not through the middle where their army stands.
            let half = ((c.0 + goal.0) / 2, (c.1 + goal.1) / 2);
            let mid = self.map.n * FP / 2;
            let way = if apart(half, (mid, mid)) < FP { half } else { towards(half, (mid, mid), -(self.map.n / 6)) };
            let (x, y) = self.nearest_open(way.0, way.1, self.players[p as usize].team);
            self.run(p, Command::Order { ids: h.raid.clone(), act: go(x, y, false), queued: false });
            self.run(p, Command::Order { ids: h.raid.clone(), act: go(goal.0, goal.1, false), queued: true });
            return self.tell(p, ai, "Raiding their villagers.");
        }
        let party: Vec<Body> = land.iter().copied().filter(|e| h.raid.contains(&e.id)).collect();
        let c = centre(&party).unwrap();
        let near: Vec<&Body> = t.foes.iter().filter(|e| from(e, c) < 10 * FP).collect();
        let mut theirs = self.squads(near.iter().copied());
        theirs.extend(self.walls_near(p, c, 8));
        let bad = !near.is_empty() && margin([&self.squads(party.iter()), &theirs], self.ground(p, c, h.raid_goal)) + self.error(ai.level, 400) < -100;
        let prey: Vec<(u32, i32, i32)> = self.iter().filter(|e| Self::prey(e.kind) && self.hostile(p, e.owner) && dist(e.x - c.0, e.y - c.1) < 11 * FP && self.sees(p, e)).map(|e| (e.id, e.x, e.y)).collect();
        let there = apart(c, h.raid_goal) < 6 * FP;
        // Nobody to be had, too many soldiers, or no way in.
        let over = bad || self.tick > h.raid_since + 3000 || prey.is_empty() && (there || party.iter().all(idle)) && self.tick > h.raid_since + 200;
        if over || party.len() < 2 {
            self.run(p, Command::Order { ids: std::mem::take(&mut h.raid), act: go(t.home.0, t.home.1, false), queued: false });
            h.raid_since = self.tick;
            return;
        }
        // Riders with bows are busy with guards who come close, and the others go for the people.
        for e in party.iter().filter(|e| !fleet(e.kind) || !near.iter().any(|q| from(q, (e.x, e.y)) < 7 * FP)) {
            if matches!(e.order, Order::Attack(q) if self.get(q).is_some()) { continue }
            if let Some((_, q)) = prey.iter().map(|q| (from(e, (q.1, q.2)), q.0)).min() { self.run(p, Command::Order { ids: vec![e.id], act: Act::Target(q), queued: false }) }
        }
    }

    // --- Defence ---

    fn defend(&mut self, p: u8, ai: &mut AiState, h: &mut Host, t: &Town, land: &[Body], threat: &[Body], danger: i32) {
        let first = threat[0];
        let at = (first.x, first.y);
        let men: Vec<Body> = land.iter().copied().filter(|e| !h.raid.contains(&e.id)).collect();
        let near: Vec<Body> = t.foes.iter().copied().filter(|e| from(e, at) < 12 * FP).collect();
        if h.phase != Phase::Muster && men.iter().any(|e| h.main.contains(&e.id)) || h.phase == Phase::Embark { self.stand_down(p, h) }
        let refuge = t.sites.iter().filter(|s| s.done && matches!(s.kind, TownCenter | Castle | Stronghold)).map(|s| (apart((s.x, s.y), at), (s.x, s.y))).min().map_or(t.home, |s| s.1);
        if self.due(ai, 80) {
            let stand = self.stance(p, ai, t, &men, &near, at, refuge);
            (h.holds, h.hides) = (stand.0 != Stand::Meet, stand.0 == Stand::Shelter);
            ai.deeds[match stand { (Stand::Meet, n) => if n < 0 { Deed::HomeCostly } else { Deed::HomeGood }, (Stand::Gather, _) => Deed::Gather, (Stand::Shelter, _) => Deed::Shelter, _ => Deed::BaseTrade } as usize] += 1;
            if let (Stand::Strike(b), Phase::Muster) = (stand.0, h.phase) {
                let b = self.get(b).unwrap();
                self.launch(p, ai, h, &men, (b.x, b.y));
                h.gamble = true;
                return;
            }
        }
        if h.holds {
            // Behind the walls, or in front of them to receive whoever comes.
            let post = if h.hides { towards(refuge, at, -5) } else if apart(at, refuge) < 8 * FP { refuge } else { towards(refuge, at, 4) };
            let late = ids(men.iter().filter(|e| from(e, post) > 5 * FP && !matches!(e.order, Order::Go { gx, gy, .. } if apart((gx, gy), post) < 5 * FP)));
            if !late.is_empty() && self.due(ai, 40) { self.send(p, &late, go(post.0, post.1, false)) }
        }
        let close: Vec<Body> = near.iter().copied().filter(|e| from(e, refuge) < 9 * FP).collect();
        if !h.holds { self.battle(p, ai, h, &men, &near) } else if !h.hides && !close.is_empty() { self.battle(p, ai, h, &men, &close) }

        // A town center does not fall to raiders, but neither does it save the people outside.
        let bare = margin([&self.squads(men.iter()), &self.squads(near.iter())], self.ground(p, at, at));
        let hopeless = bare < -300 || h.hides;
        // Whoever stands in the way of raiders we cannot stop steps inside, where he helps to shoot; the rest work on.
        if bare < 0 && danger >= MOB / 3 && self.due(ai, 20) {
            for s in t.sites.iter().filter(|s| s.done && fort(s.kind)) {
                let free = room(s.kind) - self.get(s.id).map_or(0, |b| b.guests.len());
                let run: Vec<u32> = t.men.iter().filter(|m| apart((m.x, m.y), (s.x, s.y)) < 14 * FP && !matches!(m.order, Order::Enter(_)) && near.iter().any(|e| from(e, (m.x, m.y)) < 5 * FP)).take(free).map(|m| m.id).collect();
                if !run.is_empty() { self.run(p, Command::Order { ids: run, act: Act::Enter(s.id), queued: false }) }
            }
        }
        // An army at the door: everybody inside.
        if hopeless && danger >= MOB * 2 && !self.players[p as usize].bell && self.tick > ai.bell + WORK {
            self.run(p, Command::Bell(true));
            ai.bell = self.tick;
            self.tell(p, ai, "They are in my town, I need help!");
        }
        // Outnumbered with no army: villagers lend a hand against a handful of raiders.
        if hopeless && danger < MOB && self.due(ai, 80) {
            let mut near: Vec<(i32, u32)> = t.men.iter().map(|m| (apart((m.x, m.y), at), m.id)).filter(|m| m.0 < 7 * FP).collect();
            near.sort_unstable();
            let ids: Vec<u32> = near.iter().take(8).map(|n| n.1).collect();
            if ids.len() >= 4 { self.run(p, Command::Order { ids, act: Act::Target(first.id), queued: false }) }
        }
    }

    /// The best of what can be done about enemies in the town, and what a fight now would bring by itself. Not to fight has its
    /// price as well: what they destroy meanwhile.
    #[allow(clippy::too_many_arguments)]
    fn stance(&mut self, p: u8, ai: &AiState, t: &Town, men: &[Body], near: &[Body], at: (i32, i32), refuge: (i32, i32)) -> (Stand, i32) {
        let theirs = self.squads(near.iter());
        let (open, shut) = (self.harm(p, t, at, near, false), self.harm(p, t, at, near, true));
        // Those who come out of the barracks in the meantime.
        let fresh = t.sites.iter().filter(|s| s.done && s.queue > 0 && !s.learns && matches!(s.kind, Barracks | ArcheryRange | Stable | Castle | Stronghold)).count() as i32 * 80;
        let fight = |w: &World, at: (i32, i32), from: (i32, i32), more: i32| {
            let mut ours = w.squads(men.iter());
            let have = worth(&ours).max(1);
            for q in &mut ours { q.n = (q.n as i64 * (have + more.min(have)) as i64 / have as i64) as i32 }
            ours.extend(w.our_walls(t, p, at));
            trade([&ours, &theirs], w.ground(p, from, at))
        };
        let ((now, left), (later, rest)) = (fight(self, at, towards(at, refuge, 3), 0), fight(self, refuge, refuge, fresh));
        // Waiting for people who shoot further than we do is waiting to be shot.
        let bows = |v: &[Body]| v.iter().filter(|e| shoots(e)).count() as i32 * 100 / v.len().max(1) as i32;
        let shot = (bows(near) - bows(men)).max(0) * worth(&theirs) / 400;
        // What the buildings shoot down they shoot down without us.
        let walls = self.our_walls(t, p, at);
        let alone = if walls.is_empty() { 0 } else { trade([&walls, &theirs], self.ground(p, towards(at, refuge, 3), at)).0 };
        // Whoever hides still has them in the town afterwards.
        let mut options = vec![(alone - shut - open / 2, Stand::Shelter)];
        if !men.is_empty() {
            options.push((now - (open as i64 * 3 / 2 * left[1] as i64 / 1000) as i32, Stand::Meet));
            if apart(at, refuge) > 9 * FP { options.push((later - open / 2 - (shut as i64 * rest[1] as i64 / 1000) as i32 - shot, Stand::Gather)) }
        }
        // With their army here, theirs may be the better town to fight in.
        if men.len() >= 8 {
            let zeal = self.zeal(p, ai);
            let goal = self.known(p).filter(|b| b.kind == TownCenter && self.land((b.x, b.y)) == self.land(at)).min_by_key(|b| (apart((b.x, b.y), t.home), b.id));
            if let Some((b, v)) = goal.map(|b| (b.id, self.venture(p, men, b, &[], zeal))) { options.push((v.0 - open - v.1 * 5, Stand::Strike(b))) }
        }
        let scale = (worth(&theirs) / 2).max(100);
        (self.choose(ai.level, scale, options).unwrap(), now - alone)
    }

    // --- Attack ---

    fn stand_down(&mut self, p: u8, h: &mut Host) {
        // Learn from the result: come back stronger after a defeat, sooner after a win.
        let pl = &self.players[p as usize];
        if !h.aid { h.wary = if pl.killed - h.killed_mark < pl.lost - h.lost_mark { (h.wary + 80).min(320) } else { (h.wary - 60).max(-120) } }
        h.phase = Phase::Muster;
        h.since = self.tick;
        h.main.clear();
        h.call = None;
        h.gamble = false;
    }

    fn muster(&mut self, p: u8, ai: &mut AiState, h: &mut Host, t: &Town, land: &[Body]) {
        let me = p as usize;
        let age = self.players[me].age;
        let mut men: Vec<Body> = land.iter().copied().filter(|e| !h.raid.contains(&e.id)).collect();
        // The plans are made for the land where most of them stand.
        let home = self.land(t.home);
        let mut lands: Vec<(i32, i16)> = vec![];
        for e in &men { let (l, v) = (self.land((e.x, e.y)), self.price(e)); match lands.iter_mut().find(|q| q.1 == l) { Some(q) => q.0 += v, None => lands.push((v, l)) } }
        let base = lands.iter().max_by_key(|q| (q.0, q.1 == home)).map_or(home, |q| q.1);
        men.retain(|e| self.land((e.x, e.y)) == base);
        let camp = if base == home { t.home } else { centre(&men).unwrap_or(t.home) };
        // An ally or a trade cart under attack comes before plans of our own.
        if men.len() >= 5 && self.due(ai, 80) {
            let on = |e: &Body| self.control[self.map.tile_at(e.x, e.y)].checked_sub(1).filter(|&o| o != p && !self.hostile(p, o));
            let foes: Vec<Body> = t.foes.iter().copied().filter(|e| self.land((e.x, e.y)) == base).filter(|e| on(e).is_some() || t.carts.iter().any(|c| from(e, *c) < 7 * FP)).collect();
            let worth: i32 = foes.iter().map(|e| self.price(e)).sum();
            if worth > if t.carts.is_empty() { 250 } else { 50 } {
                let at = centre(&foes).unwrap();
                let first = foes.iter().min_by_key(|e| (from(e, at), e.id)).unwrap();
                let m = trade([&self.squads(men.iter()), &self.squads(foes.iter())], [115, 100]).0;
                // What our side would lose there: their work, and buildings if nobody comes.
                let people = self.iter().filter(|e| Self::prey(e.kind) && !self.hostile(p, e.owner) && from(first, (e.x, e.y)) < 10 * FP).count() as i32;
                let stake = people.min(foes.len() as i32) * 110 + worth / 4;
                if m + stake + self.error(ai.level, worth / 2) > 0 {
                    (h.phase, h.main, h.aid, h.target, h.since) = (Phase::Assault, ids(&men), true, (first.x, first.y), self.tick);
                    self.send(p, &h.main.clone(), go(first.x, first.y, true));
                    return self.tell(p, ai, "Coming to help!");
                }
            }
        }
        // Form up on the enemy's side of the town, on a rise if there is one; whoever holds the middle stands further out.
        let c = self.map.n * FP / 2;
        let side = self.players[me].team;
        // The hill is the place to be, until somebody else has it: then only a whole army goes there.
        let hill = self.hill.filter(|_| age > 0 && men.len() > 3);
        let post = match hill.filter(|&at| self.land(at) == base && !self.clocks.iter().any(|c| c.team != side)) {
            Some(at) => { let (x, y) = self.nearest_open(at.0, at.1, side); (x, y) }
            None if base != home => camp,
            None => self.perch(p, towards(t.home, (c, c), if ai.course == Plan::Control && age > 0 { 15 } else { 9 }), 3),
        };
        let stray = ids(men.iter().filter(|e| idle(e) && from(e, post) > 7 * FP));
        if !stray.is_empty() && self.due(ai, 80) { self.send(p, &stray, go(post.0, post.1, true)) }
        if !self.due(ai, 80) || men.len() < if self.rush(p, |_, _| true) > 0 { 4 } else { 6 } || age == 0 || self.tick < self.truce() { return }

        // No attack has been worth it for a while: the weakest make room for better ones at home.
        if ai.heir > 0 && self.tick > h.since + 2400 && t.threat.is_empty() && self.due(ai, 200) {
            let mut weak: Vec<(i32, u32)> = men.iter().filter(|e| idle(e) && !siege(e) && e.kind != Monk).map(|e| (self.price(e), e.id)).filter(|e| e.0 * 3 < ai.heir * 2).collect();
            weak.sort_unstable();
            weak.truncate(5);
            ai.leavers.extend(weak.into_iter().map(|e| e.1));
        }

        // --- To go or to wait, with whom and where ---
        let manner = ai.course.manner();
        // Nobody sets out before those who came back from the last attack stand together again.
        if self.tick < h.since + 1200 {
            let sum = |r: i32| men.iter().filter(|e| from(e, post) < r).map(|e| self.price(e)).sum::<i32>();
            if sum(12 * FP) * 4 < sum(i32::MAX) * 3 { return }
        }
        let full = self.players[me].pop >= self.pop_limit * 9 / 10;
        let mut need = manner.need[age as usize] + ai.temper.care() + h.wary - ((self.tick - h.since) / 60) as i32 - if full { 250 } else { 0 } - if ai.heir > 0 { 200 } else { 0 };
        // Waiting is only worth something to those it makes stronger.
        need -= (100 - self.lead(p)).clamp(-40, 40) * if ai.edge[2] < ai.edge[1] { 2 } else { -1 };
        // Far behind, a risk is the best chance left; far ahead there is no reason for one.
        need += (self.lead(p) - 130).clamp(0, 50) * 2 - (70 - self.lead(p)).clamp(0, 50) * 6;
        if ai.plan.defend { need += 200 }
        // Time is on our side.
        if self.clocks.iter().any(|c| c.team == side) { need += 300 }
        if ai.plan.aggression > 0 { need += (50 - ai.plan.aggression as i32) * 4 }
        let call = self.allies(p).filter_map(|q| self.players[q as usize].ai.as_ref()?.host.call).filter(|c| self.tick < c.1 + 1200).map(|c| c.0).next();
        let spots: Vec<(i32, (i32, i32), u8, Kind, bool, u32)> = {
            let forts: Vec<(i32, i32)> = self.known(p).filter(|b| fort(b.kind)).map(|b| (b.x, b.y)).collect();
            self.known(p).filter(|b| b.kind != Farm).map(|b| { let at = (b.x, b.y); (apart(at, camp) - if ai.plan.focus == b.owner + 1 { 60 * FP } else { 0 }, at, b.owner, b.kind, forts.iter().any(|f| apart(*f, at) < 9 * FP), b.id) }).collect()
        };
        // Abroad, what one cannot walk to is taken from the sea as well.
        let free = if base != home { self.roam(p, camp) } else { vec![] };
        let over = |w: &World, at: (i32, i32)| w.land(at) != base || base != home && !w.walkable(&free, at);
        // Left on a land where nothing of theirs is known any more, they look for the rest of it.
        // So does one across the water, whoever has it.
        let taken = hill.filter(|&at| self.rush(p, |how, _| how == How::Hill) > 0 || self.land(at) != base);
        if taken.is_none() && (spots.is_empty() || base != home && self.tick < h.since + 1200 && spots.iter().all(|s| over(self, s.1))) {
            // Nothing that we know of: search the map in small parties.
            if self.due(ai, 200) && (age >= 2 || men.len() >= 12) {
                for (i, party) in ids(men.iter().filter(|e| idle(e))).chunks(12).enumerate() {
                    let (x, y) = self.unseen_spot(p, party[0], i as u32);
                    self.run(p, Command::Order { ids: party.to_vec(), act: go(x, y, true), queued: false });
                }
            }
            return;
        }
        // The nearest building, the nearest one no fort covers, the nearest that matters, and where an ally strikes.
        let mut places = vec![spots.iter().min(), spots.iter().filter(|s| !s.4).min(), spots.iter().filter(|s| matches!(s.3, TownCenter | Castle | Stronghold | Barracks | Stable | ArcheryRange)).min()];
        places.push(call.and_then(|c| spots.iter().min_by_key(|s| (apart(s.1, c), s.1))));
        places.push(spots.iter().filter(|s| self.get(s.5).is_some_and(|b| self.stake(p, b) > 0)).min());
        let mut places: Vec<_> = places.into_iter().flatten().collect();
        places.sort_unstable();
        places.dedup();
        h.peak = ai.worth.max(h.peak * 997 / 1000);
        let seats: usize = self.ferries(t).iter().map(|f| f.1).sum();
        // Who rules the sea between here and there, as far as we have seen.
        let sea: Vec<Squad> = warships().map(|k| Squad { s: &BASE[k as usize], n: ai.seen[k as usize] * 100 / 16 }).filter(|q| q.n > 0).collect();
        let risk = if sea.is_empty() { 0 } else { margin([&self.squads(t.army.iter().filter(|e| e.kind.is_ship())), &sea], [100; 2]).min(0) / 3 };
        let bodies: Vec<Body> = men.iter().copied().filter(|e| e.kind != Monk && !fleet(e.kind)).collect();
        h.berths = if places.iter().map(|s| s.1).chain(taken).any(|at| over(self, at)) { bodies.len().clamp(10, 80) } else { 0 };
        // Monks only go along, and riders with bows raid by themselves.
        if bodies.is_empty() { return }
        let mut parties: Vec<Vec<Body>> = vec![bodies.clone()];
        for part in [bodies.iter().copied().filter(|e| !siege(e)).collect::<Vec<_>>(), bodies.iter().copied().filter(rider).collect(), bodies.iter().copied().filter(siege).collect()] {
            if part.len() >= 3 && part.len() < bodies.len() { parties.push(part) }
        }
        let mut options = vec![(need, None)];
        let zeal = self.zeal(p, ai);
        for (i, party) in parties.iter().enumerate() {
            for s in &places {
                let far = over(self, s.1);
                let crew = if far { Self::aboard(party, seats) } else { party.clone() };
                // Nobody comes back from there: most of them go together, or none.
                if far && crew.len() < 6.max(party.len().min(80) * 3 / 4) { continue }
                let (party, ours) = (&crew, self.squads(crew.iter()));
                let others: i32 = (0..self.players.len() as u8).filter(|&q| q != s.2 && self.hostile(p, q) && self.players[q as usize].alive).map(|q| self.guess(p, ai, q)).sum();
                // A force that cannot turn back wants to be sure of them.
                let sure = |v: i32| if far { (v as i64 * h.peak.max(1) as i64 / ai.worth.max(1) as i64) as i32 } else { v };
                let mut theirs = self.expected(ai, age, sure(self.guess(p, ai, s.2) + others / 4));
                theirs.extend(self.walls_near(p, s.1, 9));
                let gain = margin([&ours, &theirs], [100; 2]) - apart(s.1, camp) / FP + if far { risk - 50 } else { 0 };
                let brings = self.get(s.5).map_or(0, |b| self.venture(p, party, b, &[], zeal).0);
                let prize = (brings as i64 * 500 / worth(&ours).max(1) as i64).clamp(-400, 150) as i32 + if call.is_some_and(|c| apart(c, s.1) < 20 * FP) { 250 } else { 0 };
                let rush = self.get(s.5).map_or(0, |b| self.stake(p, b)) / 10;
                options.push((gain + prize + rush, Some((i, s.1))));
            }
            if let Some(at) = taken {
                let crew = if over(self, at) { Self::aboard(party, seats) } else { party.clone() };
                if crew.len() < 6.max(party.len().min(80) * 3 / 4) && over(self, at) { continue }
                let ours = self.squads(crew.iter());
                let them = (0..self.players.len() as u8).filter(|&q| self.clocks.iter().any(|c| c.team == self.players[q as usize].team) && self.players[q as usize].alive).map(|q| self.guess(p, ai, q)).sum();
                options.push((margin([&ours, &self.expected(ai, age, them)], [100; 2]) + self.rush(p, |how, _| how == How::Hill) / 10, Some((i, at))));
            }
        }
        let Some(Some((i, target))) = self.choose(ai.level, 400, options) else { return };
        let mut party = std::mem::take(&mut parties[i]);
        // Monks go where the army goes.
        if i == 0 { party.extend(men.iter().filter(|e| e.kind == Monk)) }
        if over(self, target) { let party = Self::aboard(&party, seats); return self.embark_all(p, ai, h, t, &party, target) }
        self.launch(p, ai, h, &party, target);
    }

    /// The highest ground around a point, and the nearest where it is level.
    fn perch(&self, p: u8, at: (i32, i32), r: i32) -> (i32, i32) {
        let lim = self.map.n * FP - FP;
        let team = self.players[p as usize].team;
        let at = self.nearest_open(at.0.clamp(FP, lim), at.1.clamp(FP, lim), team);
        let mut best = (self.height_at(at.0, at.1), 0, at);
        for y in -r..=r { for x in -r..=r {
            let q = (at.0 + x * FP, at.1 + y * FP);
            if q.0 < FP || q.1 < FP || q.0 > lim || q.1 > lim || !self.map.open(self.map.tile_at(q.0, q.1), team) { continue }
            best = best.max((self.height_at(q.0, q.1), -apart(q, at), q));
        } }
        best.2
    }

    /// Calls the force together and picks where it will form up before the target, riders on one flank.
    fn launch(&mut self, p: u8, ai: &mut AiState, h: &mut Host, party: &[Body], target: (i32, i32)) {
        let c = centre(party).unwrap();
        let (dx, dy) = (c.0 - target.0, c.1 - target.1);
        let k = (0..32).max_by_key(|&k| cos32(k) as i64 * dx as i64 + sin32(k) as i64 * dy as i64).unwrap();
        let at = |w: &World, k: i32, d: i32| w.perch(p, (target.0 + d * cos32(k), target.1 + d * sin32(k)), 2);
        let sides: Vec<(i32, i32)> = [6, -6, 9, -9].map(|o| { let q = at(self, k + o, 16); (100 + self.height_at(q.0, q.1) * 4 - apart(q, c) / FP - (o as i32).abs() + 9, o) }).to_vec();
        let side = self.choose(ai.level, 60, sides).unwrap();
        h.stage = [at(self, k, 16), at(self, k + side, 16)];
        let pl = &self.players[p as usize];
        (h.lost_mark, h.killed_mark) = (pl.lost, pl.killed);
        (h.phase, h.main, h.aid, h.target, h.since, h.call) = (Phase::March, ids(party), false, target, self.tick, Some((target, self.tick)));
        h.formed = false;
        self.tell(p, ai, "Marching on them now. Join me!");
    }

    /// Sets out for there, and reckons when the slowest should have arrived.
    fn depart(&mut self, p: u8, h: &mut Host, party: &[Body]) {
        let (horse, foot): (Vec<Body>, Vec<Body>) = party.iter().partition(|e| rider(e));
        let mut way = 0;
        for (v, at) in [(&foot, h.stage[0]), (&horse, h.stage[1])] {
            let Some(c) = centre(v) else { continue };
            self.send(p, &ids(v), Act::Move { x: at.0, y: at.1, fx: h.target.0 - at.0, fy: h.target.1 - at.1, attack: true, width: 0 });
            let pace = v.iter().map(|e| self.players[p as usize].stats[e.kind as usize].speed).min().unwrap();
            way = way.max(apart(c, at) / pace.max(1) * GSEC);
        }
        // Half as long again for the turns of the road.
        (h.formed, h.due) = (true, self.tick + way as u32 * 3 / 2 + 600);
    }

    /// The middle of the main body: an army strung out over the map stands nowhere near its mean.
    fn bulk(&self, v: &[Body]) -> Option<(i32, i32)> {
        let side = self.map.n / 8 + 1;
        let cell = |e: &Body| (e.y / (8 * FP) * side + e.x / (8 * FP)) as usize;
        let mut sum = vec![0; (side * side) as usize];
        for e in v { sum[cell(e)] += self.price(e) }
        let most = (0..sum.len()).max_by_key(|&i| sum[i])?;
        let at = centre(v.iter().filter(|e| cell(e) == most))?;
        centre(v.iter().filter(|e| from(e, at) < 10 * FP))
    }

    /// Everybody runs at his own pace, not at that of the slowest, to the nearest fort of ours; enemies about one make it that much further.
    fn fall_back(&mut self, p: u8, t: &Town, force: &[Body], c: (i32, i32)) {
        let land = self.land(c);
        let to = t.sites.iter().filter(|s| s.done && fort(s.kind) && self.land((s.x, s.y)) == land)
            .map(|s| (apart((s.x, s.y), c) + t.foes.iter().filter(|e| from(e, (s.x, s.y)) < 12 * FP).count() as i32 * 3 * FP, s.id, (s.x, s.y))).min().map_or(t.home, |s| s.2);
        let mut kinds: Vec<Kind> = force.iter().map(|e| e.kind).collect();
        kinds.sort_unstable();
        kinds.dedup();
        for k in kinds { self.send(p, &ids(force.iter().filter(|e| e.kind == k)), go(to.0, to.1, false)) }
    }

    fn assault(&mut self, p: u8, ai: &mut AiState, h: &mut Host, t: &Town, land: &[Body], all: &[Body]) {
        let Some(c) = self.bulk(all) else { return self.stand_down(p, h) };
        let force = &all.iter().copied().filter(|e| from(e, c) < 13 * FP).collect::<Vec<Body>>()[..];
        // The town is out of danger, and nothing is at stake any more.
        if t.threat.is_empty() { h.gamble = false }
        let near: Vec<Body> = t.foes.iter().copied().filter(|e| from(e, c) < 13 * FP).collect();
        if self.due(ai, 40) {
            let ours = self.squads(force.iter());
            let mut theirs = self.squads(near.iter());
            theirs.extend(self.walls_near(p, c, 8));
            // Turning back costs those whom faster enemies catch, and what was won so far.
            let have = worth(&ours);
            let legs = |v: &[Body]| v.iter().map(|e| self.players[e.owner as usize].stats[e.kind as usize].speed).sum::<i32>() / v.len().max(1) as i32;
            // Across the water there is nowhere to go.
            let away = if self.land(c) != self.land(t.home) { have } else { have / if legs(&near) > legs(force) { 3 } else { 5 } };
            let m = if theirs.is_empty() || near.is_empty() { 0 } else { trade([&ours, &theirs], self.ground(p, c, centre(&near).unwrap_or(c))).0 };
            // Those who fall make room for better ones.
            let away = if ai.heir > 0 { away * 2 } else { away };
            let floor = if ai.temper == Temper::Bold { -away * 3 / 2 } else { -away };
            let leave = m + self.error(ai.level, have / 2) < floor;
            if !near.is_empty() && self.due(ai, 80) { ai.deeds[if leave { Deed::FieldLeave } else { Deed::FieldFight } as usize] += 1 }
            if all.len() < 4 || leave {
                self.stand_down(p, h);
                self.fall_back(p, t, all, c);
                if leave { self.tell(p, ai, "Falling back.") }
                return;
            }
        }
        if !near.is_empty() { self.battle(p, ai, h, force, &near) }
        if !self.due(ai, 80) { return }
        // Whoever is on his own joins the main body.
        let lost = ids(all.iter().filter(|e| from(e, c) >= 13 * FP && idle(e)));
        if !lost.is_empty() { self.send(p, &lost, go(c.0, c.1, true)) }
        // Engines whose cover has gone fall back on the main body.
        let engines: Vec<Body> = force.iter().copied().filter(siege).collect();
        if let Some(s) = centre(&engines) {
            let foes: Vec<Body> = near.iter().copied().filter(|e| from(e, s) < 8 * FP).collect();
            let cover: Vec<Body> = force.iter().copied().filter(|e| from(e, s) < 9 * FP).collect();
            if !foes.is_empty() && margin([&self.squads(cover.iter()), &self.squads(foes.iter())], [100; 2]) + self.error(ai.level, 400) < -200 {
                let back = if apart(s, c) > 5 * FP { c } else { towards(s, t.home, 7) };
                self.send(p, &ids(&engines), go(back.0, back.1, false));
            }
        }
        let rest: Vec<Body> = force.iter().copied().filter(idle).collect();
        if h.aid {
            if near.is_empty() && apart(c, h.target) < 8 * FP { self.stand_down(p, h) }
            else if near.is_empty() { self.send(p, &ids(&rest), go(h.target.0, h.target.1, true)) }
            return;
        }
        // Soldiers who were at a wall turn to whoever comes for them; the engines go on.
        if let Some(f) = centre(&near) {
            let busy = ids(force.iter().filter(|e| !siege(e) && matches!(e.order, Order::Attack(b) if self.get(b).is_some_and(|b| b.kind.is_building()))));
            if !busy.is_empty() { self.send(p, &busy, go(f.0, f.1, true)) }
        }
        // Everything that could be done next, by what it brings in the time it takes; to go home brings nothing.
        let zeal = self.zeal(p, ai);
        let rate = |net: i32, secs: i32| net * 60 / (secs + 20);
        let mut close: Vec<(i32, u32)> = self.known(p).filter(|b| b.kind != Farm && self.land((b.x, b.y)) == self.land(c)).map(|b| (apart((b.x, b.y), c), b.id)).collect();
        close.sort_unstable();
        close.truncate(10);
        let mut options: Vec<(i32, Option<(u32, Vec<u32>)>)> = close.iter().map(|&(_, id)| {
            let b = self.get(id).unwrap();
            let (net, secs, crew) = self.venture(p, force, b, &near, zeal);
            let v = rate(net, secs);
            (if v > 0 && (b.x, b.y) == h.target { v * 5 / 4 } else { v }, Some((id, crew)))
        }).collect();
        // Villagers at work, if there is a way to them, for as long as the arrows there leave us.
        let free = self.roam(p, c);
        let mut cut = 0;
        for o in options.iter_mut() { if let Some((id, _)) = &o.1 { let b = self.get(*id).unwrap(); if !self.walkable(&free, (b.x, b.y)) { o.0 = o.0.min(o.0 * 2 / 3); cut += 1 } } }
        let cut = cut == close.len();
        let mut prey: Vec<(i32, u32, (i32, i32))> = self.iter().filter(|e| Self::prey(e.kind) && self.hostile(p, e.owner) && dist(e.x - c.0, e.y - c.1) < 24 * FP && self.sees(p, e)).map(|e| (dist(e.x - c.0, e.y - c.1), e.id, (e.x, e.y))).collect();
        prey.sort_unstable();
        let mut herds: Vec<(i32, i32)> = vec![];
        for &(d, id, at) in &prey {
            if herds.len() == 4 { break }
            if herds.iter().any(|q| apart(*q, at) < 6 * FP) || !self.walkable(&free, at) { continue }
            herds.push(at);
            // A king is the whole match.
            let king = prey.iter().any(|q| apart(q.2, at) < 6 * FP && self.get(q.1).is_some_and(|e| e.kind == King));
            let n = prey.iter().filter(|q| apart(q.2, at) < 6 * FP).count().min(8) as i32 + king as i32 * 40;
            let (hit, _) = raze(&self.squads(force.iter()), (House, &BASE[House as usize]), i32::MAX / 200, &self.fire(p, at, 8), 0);
            // Two villagers a man at best, in some fifteen seconds.
            options.push((rate(n * 110 + hit * 15 / 180, d / FP + 15), Some((id, vec![]))));
        }
        // Across the water there is no going home: they take what costs least, and look for the rest of the town when nothing is left in sight.
        let over = self.land(c) != self.land(t.home);
        if over && options.is_empty() {
            let (x, y) = self.unseen_spot(p, force[0].id, 3);
            if self.tick < h.since + 6000 { if rest.len() * 2 > force.len() { self.send(p, &ids(force), go(x, y, true)) } return }
        }
        // Woods or walls all around the beach: back aboard, and ashore somewhere else.
        if over && cut { options.clear() }
        if !over || options.is_empty() { options.push((0, None)) }
        let scale = (force.iter().map(|e| self.price(e)).sum::<i32>() / 10).max(60);
        let Some((id, crew)) = self.choose(ai.level, scale, options).unwrap() else {
            ai.deeds[Deed::NothingPays as usize] += 1;
            self.stand_down(p, h);
            return self.send(p, &ids(all), go(t.home.0, t.home.1, false));
        };
        let b = self.get(id).unwrap();
        let (at, wall) = ((b.x, b.y), b.kind.is_building());
        // A long way is gone together, at the pace of the slowest.
        if wall && near.is_empty() && apart(c, at) > 16 * FP && force.iter().any(siege) {
            let to = towards(at, c, 12);
            let late = ids(force.iter().filter(|e| !matches!(e.order, Order::Go { gx, gy, .. } if apart((gx, gy), to) < 4 * FP)));
            if late.len() * 4 > force.len() { self.send(p, &ids(force), go(to.0, to.1, true)) }
            h.target = at;
            return;
        }
        let climbing = if wall { self.storm(p, force, &near, id, zeal) } else { vec![] };
        if wall { h.target = at; ai.deeds[Deed::Raze as usize] += 1 }
        let on = |e: &Body| wall && crew.contains(&e.id);
        let hands = ids(force.iter().filter(|e| !climbing.contains(&e.id) && on(e) && e.order != Order::Attack(id) && (near.is_empty() || siege(e))));
        if !hands.is_empty() { self.send(p, &hands, Act::Target(id)) }
        // The others stand between it and home, out of reach of its arrows, or go for the people.
        let post = if wall { towards(at, c, self.screen(p, at, c)) } else { at };
        let rest = ids(force.iter().filter(|e| !climbing.contains(&e.id) && !on(e) && near.is_empty() && from(e, post) > 4 * FP && !matches!(e.order, Order::Go { gx, gy, .. } if apart((gx, gy), post) < 3 * FP)));
        if !rest.is_empty() { self.send(p, &rest, go(post.0, post.1, !wall)) }
        // Fresh troops join in a body once they are worth the trip.
        let here = self.land(c);
        let fresh: Vec<Body> = land.iter().copied().filter(|e| idle(e) && self.land((e.x, e.y)) == here && !fleet(e.kind) && !h.main.contains(&e.id) && !h.raid.contains(&e.id)).collect();
        let (more, now): (i32, i32) = (fresh.iter().map(|e| self.price(e)).sum(), force.iter().map(|e| self.price(e)).sum());
        if fresh.len() >= 6 && more * 4 > now || !fresh.is_empty() && here != self.land(t.home) {
            h.main.extend(ids(&fresh));
            self.send(p, &ids(&fresh), go(c.0, c.1, true));
        }
    }

    /// How many tiles from a building the rest stand who do not work on it: as near as no arrow comes.
    fn screen(&self, p: u8, at: (i32, i32), c: (i32, i32)) -> i32 {
        let reach: Vec<((i32, i32), i32)> = self.known(p).filter(|b| b.done && fort(b.kind)).map(|b| { let s = &BASE[b.kind as usize]; ((b.x, b.y), s.range * FP / 10 + s.size * FP / 2 + 2 * FP) }).collect();
        (5..12).find(|&d| { let q = towards(at, c, d); reach.iter().all(|f| apart(f.0, q) > f.1) }).unwrap_or(12)
    }

    /// Over the wall in siege towers, if there are some, the way to the goal is barred and those who fit in could do something there.
    /// Returns who is busy with that.
    fn storm(&mut self, p: u8, force: &[Body], near: &[Body], goal: u32, zeal: i32) -> Vec<u32> {
        let towers: Vec<Body> = force.iter().copied().filter(|e| e.kind == SiegeTower).collect();
        let Some(first) = towers.first() else { return vec![] };
        let (b, free) = (self.get(goal).unwrap(), self.roam(p, (first.x, first.y)));
        if self.walkable(&free, (b.x, b.y)) { return vec![] }
        let at = (b.x, b.y);
        let mut foot: Vec<Body> = force.iter().copied().filter(|e| admits(SiegeTower, e.kind) && e.kind != Monk && free[self.map.tile_at(e.x, e.y)]).collect();
        if self.venture(p, &foot, b, near, zeal).0 <= 0 { return vec![] }
        let mut busy = vec![];
        for t in &towers {
            let aboard = self.get(t.id).unwrap().guests.clone();
            foot.retain(|e| !aboard.contains(&e.id));
            let (mut crew, rest): (Vec<Body>, Vec<Body>) = foot.iter().partition(|e| e.order == Order::Enter(t.id));
            foot = rest;
            busy.extend(aboard.iter().chain(&[t.id]));
            let places = room(SiegeTower) - aboard.len() - crew.len().min(room(SiegeTower) - aboard.len());
            if aboard.is_empty() && crew.is_empty() {
                foot.sort_by_key(|e| (from(e, (t.x, t.y)), e.id));
                crew = foot.drain(..places.min(foot.len())).collect();
                self.send(p, &ids(&crew), Act::Enter(t.id));
            } else if crew.is_empty() && t.order == Order::Idle {
                let team = self.players[p as usize].team;
                let wall = self.iter().filter(|w| w.kind.is_wall() && w.seen >> team & 1 == 1 && self.hostile(p, w.owner)).map(|w| (from(t, (w.x, w.y)) + apart((w.x, w.y), at), w.id)).min();
                if let Some((_, w)) = wall { self.send(p, &[t.id], Act::Target(w)) }
            }
            busy.extend(ids(&crew));
        }
        busy
    }

    /// Whether another siege tower is worth its price: the way to their town is barred, and to break through would cost the army more.
    pub(crate) fn climbs(&self, p: u8, ai: &AiState, t: &Town) -> bool {
        let team = self.players[p as usize].team;
        let foot: Vec<Body> = t.army.iter().copied().filter(|e| admits(SiegeTower, e.kind) && e.kind != Monk).collect();
        let towers = self.count(p, SiegeTower) + t.sites.iter().filter(|s| s.kind == SiegeWorkshop).map(|s| self.get(s.id).map_or(0, |b| b.prod.iter().filter(|i| matches!(i, Item::Unit(SiegeTower))).count() as i32)).sum::<i32>();
        if (foot.len() as i32) < towers * room(SiegeTower) as i32 + 6 { return false }
        let Some(b) = self.known(p).filter(|b| b.kind == TownCenter).min_by_key(|b| (apart((b.x, b.y), t.home), b.id)) else { return false };
        if self.walkable(&self.roam(p, t.home), (b.x, b.y)) { return false }
        let Some((_, w)) = self.iter().filter(|w| w.kind.is_wall() && w.seen >> team & 1 == 1 && self.hostile(p, w.owner)).map(|w| (apart((w.x, w.y), (b.x, b.y)) + apart((w.x, w.y), t.home), w.id)).min() else { return false };
        let w = self.get(w).unwrap();
        let men: Vec<Body> = t.army.iter().copied().filter(|e| !e.kind.is_ship() && e.kind != Monk).collect();
        let (gain, secs) = raze(&self.squads(men.iter()), (w.kind, &BASE[w.kind as usize]), w.hp, &self.fire(p, (w.x, w.y), 9), 100);
        // An army earns its own price in about ten minutes, and a second saved is a second earned.
        let saved = -gain + secs * ai.worth / 600;
        saved > ai.feels(&self.players[p as usize].stats[SiegeTower as usize].cost) && self.venture(p, &foot, b, &[], self.zeal(p, ai)).0 > 0
    }

    /// A charge worth its price: with a few more the army at their town would bring down what it is after for less than without.
    /// Nobody keeps them in store: until they go off they are soldiers who cannot fight.
    pub(crate) fn blasts(&self, p: u8, ai: &AiState, t: &Town, at: Kind) -> Option<Kind> {
        let stats = &self.players[p as usize].stats;
        let k = trains(at).iter().copied().find(|&k| stats[k as usize].once && self.may_train(p, k) && !self.early(p, k))?;
        let men: Vec<Body> = t.army.iter().copied().filter(|e| !e.kind.is_ship() && e.kind != Monk && !charge(e)).collect();
        if ai.host.phase != Phase::Assault { return None }
        let b = self.known(p).filter(|b| fort(b.kind) && apart((b.x, b.y), ai.host.target) < 12 * FP).min_by_key(|b| (apart((b.x, b.y), ai.host.target), b.id))?;
        let coming = t.sites.iter().filter(|s| s.kind == at).map(|s| self.get(s.id).map_or(0, |b| b.prod.iter().filter(|i| matches!(i, Item::Unit(u) if *u == k)).count() as i32)).sum::<i32>();
        let (fire, n) = (self.fire(p, (b.x, b.y), 9), self.count(p, k) + coming);
        let with = |n: i32| { let mut q = self.squads(men.iter()); q.push(Squad { s: &stats[k as usize], n: n * 100 }); raze(&q, (b.kind, &BASE[b.kind as usize]), b.hp, &fire, 100) };
        // One may do nothing where several bring it down; half of them, at a guess, fall on the way, so they have to pay twice.
        let (gain, secs) = with(n);
        let price = ai.feels(&stats[k as usize].cost);
        [1, 2, 4, 6].iter().map(|m| (m, with(n + m))).any(|(m, (more, sooner))| more - gain + (secs - sooner) * ai.worth / 600 > price * m).then_some(k)
    }

    // --- Battle ---

    /// Fights the enemies at hand: the line pins them from the front, riders go round, spears brace, shooters keep their distance.
    fn battle(&mut self, p: u8, ai: &AiState, h: &mut Host, men: &[Body], foes: &[Body]) {
        let Some(f) = centre(foes) else { return };
        let (horse, foot): (Vec<Body>, Vec<Body>) = men.iter().partition(|e| rider(e));
        let line: Vec<Body> = foot.iter().copied().filter(|e| !shoots(e) && !siege(e) && e.kind != Monk).collect();
        let rear: Vec<Body> = foes.iter().copied().filter(|e| shoots(e) || siege(e)).collect();
        let calm = self.tick >= h.swing;

        // Riders strike the side or the back of whoever is busy with our line.
        let wing = &horse;
        let ready: Vec<Body> = wing.iter().copied().filter(|e| from(e, f) > 4 * FP && from(e, f) < 18 * FP && !matches!(e.order, Order::Go { attack: false, .. })).collect();
        if calm && ready.len() * 2 > wing.len() && ready.len() >= 3 {
            h.swing = self.tick + 160;
            let n = foes.len() as i32;
            // Their shooters and engines, if our own line keeps the others busy and the spears are not in the way.
            let spears = foes.iter().filter(|e| class_of(e) & class::SPEAR != 0).count() as i32;
            let worth = 60 + (80 * (line.len() as i32).min(n) + 60 * rear.len() as i32 - 90 * spears) / n;
            if !rear.is_empty() && self.choose(ai.level, 80, vec![(100, false), (worth, true)]) == Some(true) {
                let mut marks = rear.clone();
                marks.sort_by_key(|e| (from(e, centre(&ready).unwrap()), e.id));
                for (i, v) in ids(&ready).chunks(4).enumerate() { self.run(p, Command::Order { ids: v.to_vec(), act: Act::Target(marks[i % marks.len()].id), queued: false }) }
                return;
            }
        }

        // Spears stand still to receive riders and move again once they are among them.
        let spears: Vec<Body> = line.iter().copied().filter(|e| class_of(e) & class::SPEAR != 0).collect();
        let riders: Vec<Body> = foes.iter().copied().filter(rider).collect();
        let mut braced = vec![];
        if ai.level > 1 && spears.len() >= 3 && riders.len() * 3 >= foes.len() {
            let s = centre(&spears).unwrap();
            let d = riders.iter().map(|e| from(e, s)).min().unwrap();
            if d > 3 * FP && d < 9 * FP { braced = ids(&spears) }
        }
        let held = |w: &World, id: u32| w.get(id).is_some_and(|e| e.stance == Stance::Hold);
        let brace: Vec<u32> = braced.iter().copied().filter(|&i| !held(self, i)).collect();
        let loose: Vec<u32> = ids(&spears).into_iter().filter(|i| !braced.contains(i) && held(self, *i)).collect();
        if !brace.is_empty() { self.run(p, Command::Order { ids: brace, act: Act::Stance(Stance::Hold), queued: false }) }
        if !loose.is_empty() { self.run(p, Command::Order { ids: loose, act: Act::Stance(Stance::Aggressive), queued: false }) }

        self.skirmish(p, ai, men, foes);
        let rest = ids(men.iter().filter(|e| idle(e) && !braced.contains(&e.id) && !siege(e) && e.kind != Monk && from(e, f) > FP * 3));
        if !rest.is_empty() && self.due(ai, 40) { self.send(p, &rest, go(f.0, f.1, true)) }
    }

    /// One order for an army of any size; a single command reaches at most `MAX_IDS` units.
    pub(crate) fn send(&mut self, p: u8, ids: &[u32], act: Act) {
        for ids in ids.chunks(MAX_IDS) { self.run(p, Command::Order { ids: ids.to_vec(), act, queued: false }) }
    }

    /// A place to look at next: close to the unit, unexplored if possible, otherwise at least out of sight.
    fn unseen_spot(&self, p: u8, unit: u32, salt: u32) -> (i32, i32) {
        let (n, e) = (self.map.n, self.get(unit).unwrap());
        let vis = &self.vis[self.players[p as usize].team as usize];
        (0..24u32).map(|i| {
            let mut r = Rng::new((self.tick + i * 977 + p as u32 * 31 + salt * 7919) as u64);
            let (x, y) = (r.below(n), r.below(n));
            // Nobody walks to another land.
            let (from, to) = (self.isles[self.map.tile_at(e.x, e.y)], self.isles[self.map.idx(x, y)]);
            (dist(x * FP - e.x, y * FP - e.y) + vis[self.map.idx(x, y)] as i32 * 60 * FP + if from > 0 && to > 0 && from != to { 300 * FP } else { 0 }, x * FP, y * FP)
        }).min().map(|b| (b.1, b.2)).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world(ai: u8) -> (World, (i32, i32)) {
        let mut w = World::new(&Setup { map: crate::MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 4, pop: 200, seats: (0..2).map(|i| Seat { civ: 5, team: i, ai: if i == 0 { ai } else { 0 }, boost: 0 }).collect() });
        for _ in 0..20 { w.step(&[]) }
        let c = w.map.n * FP / 2;
        let at = w.nearest_open(c, c, 0);
        (w, at)
    }
    fn squad(w: &mut World, p: u8, k: Kind, n: i32, at: (i32, i32)) -> Vec<Body> { (0..n).map(|i| { let id = w.add_unit(p, k, at.0 + i % 6 * 600, at.1 + i / 6 * 600); body(w.get(id).unwrap()) }).collect() }

    #[test]
    fn a_castle_is_left_alone_until_it_is_nearly_down_or_the_rams_are_there() {
        let (mut w, at) = world(3);
        let far = (at.0 / FP + 12, at.1 / FP);
        let castle = w.add_building(1, Castle, far.0, far.1, true);
        w.get_mut(castle).unwrap().seen = 1;
        let archers = squad(&mut w, 0, Archer, 20, at);
        let brings = |w: &World, men: &[Body]| w.venture(0, men, w.get(castle).unwrap(), &[], 100);
        assert!(brings(&w, &archers).0 < 0, "{:?}", brings(&w, &archers));
        w.get_mut(castle).unwrap().hp = 150;
        assert!(brings(&w, &archers).0 > 0, "{:?}", brings(&w, &archers));
        w.get_mut(castle).unwrap().hp = BASE[Castle as usize].hp;
        let mut both = archers.clone();
        both.extend(squad(&mut w, 0, Ram, 5, at));
        let (net, _, crew) = brings(&w, &both);
        assert!(net > 0 && crew.len() == 5, "{net} by {}", crew.len());
        // Nor do soldiers take it up by themselves, unless they were told to.
        let e = w.get(archers[0].id).unwrap().clone();
        assert_eq!(w.spot(&e, 14, true), 0);
        w.step(&[(0, Command::Order { ids: ids(&archers), act: Act::Target(castle), queued: false })]);
        assert!(w.get(archers[0].id).unwrap().order == Order::Attack(castle));
    }

    #[test]
    fn a_bad_trade_is_taken_at_home_only_to_save_people() {
        // Enough men to hurt them, not to win.
        let stand = |foes: i32, people: i32, d: i32| {
            let (mut w, _) = world(3);
            let home = w.iter().find(|e| e.owner == 0 && e.kind == TownCenter).map(|e| (e.x, e.y)).unwrap();
            let c = w.map.n * FP / 2;
            let at = towards(home, (c, c), d);
            let men = squad(&mut w, 0, Militia, 10, towards(home, (c, c), d - 4));
            let near = squad(&mut w, 1, Militia, foes, at);
            squad(&mut w, 0, Villager, people, at);
            let mut ai = w.players[0].ai.take().unwrap();
            let t = w.look_round(0, &mut ai).unwrap();
            w.stance(0, &ai, &t, &men, &near, at, home)
        };
        // Ten against ten far out: worth it only for the people there, who would not get away.
        assert!(stand(10, 12, 14).0 == Stand::Meet && stand(10, 0, 14).0 == Stand::Gather, "{:?} {:?}", stand(10, 12, 14), stand(10, 0, 14));
        // At the door, under our own arrows, even a small loss is taken for the people's sake, and nobody goes out for a loss alone.
        let (costly, idle) = (stand(100, 12, 8), stand(100, 0, 8));
        assert!(costly.1 < 0 && costly.0 == Stand::Meet && idle.0 == Stand::Shelter, "{costly:?} {idle:?}");
    }

    /// A town behind a closed stone wall and an army before it, with the goal and the corner tile of the ring and its side.
    fn siege_of(towers: i32) -> (World, Vec<Body>, (i32, i32), (i32, i32, i32)) {
        let (mut w, _) = world(3);
        for p in 0..2 { for (i, t) in TECHS.iter().enumerate() { if t.age < 3 && i != 2 && t.at != Castle && p == 0 || i < 2 { w.grant(p, i) } } }
        let town = w.iter().find(|e| e.owner == 1 && e.kind == TownCenter).map(|e| (e.x, e.y)).unwrap();
        let (r, x, y) = (11, town.0 / FP, town.1 / FP);
        for t in 0..w.map.res.len() { let (a, b) = w.map.xy(t); if (a - x).abs() < 26 && (b - y).abs() < 26 && w.map.res[t] != 0 { w.map.clear_res(t) } }
        for i in -r..=r { for (a, b) in [(i, -r), (i, r), (-r, i), (r, i)] { if w.map.occ[w.map.idx(x + a, y + b)] == 0 { w.add_building(1, Wall, x + a, y + b, true); } } }
        w.add_building(1, Barracks, x - 8, y - 8, true);
        for e in w.ents.iter_mut().flatten() { e.seen = 3 }
        let c = w.map.n * FP / 2;
        let at = towards(town, (c, c), 20);
        let mut men = squad(&mut w, 0, Militia, 30, at);
        men.extend(squad(&mut w, 0, SiegeTower, towers, (at.0, at.1 - FP)));
        (w, men, town, (x, y, r))
    }

    #[test]
    fn the_computer_climbs_a_wall_it_would_take_long_to_break() {
        let (mut w, men, town, (x, y, r)) = siege_of(2);
        let h = &mut w.players[0].ai.as_mut().unwrap().host;
        (h.phase, h.main, h.target, h.gamble) = (Phase::Assault, ids(&men), town, true);
        let over = (0..1200).any(|_| { w.step(&[]); men.iter().filter(|e| w.get(e.id).is_some_and(|e| e.inside == 0 && (e.x / FP - x).abs() < r && (e.y / FP - y).abs() < r)).count() >= 8 });
        assert!(over && w.iter().filter(|e| e.kind == Wall).count() as i32 >= 8 * r, "nobody has come over the wall");
    }

    #[test]
    fn a_siege_tower_is_bought_for_closed_towns_only_and_not_where_rams_do() {
        let (mut w, _, _, (_, y, r)) = siege_of(0);
        w.players[0].res = [5000; 4];
        let climbs = |w: &mut World| { let mut ai = w.players[0].ai.take().unwrap(); let t = w.look_round(0, &mut ai).unwrap(); ai.worth = t.army.iter().map(|e| w.price(e)).sum(); let v = w.climbs(0, &ai, &t); w.players[0].ai = Some(ai); v };
        assert!(climbs(&mut w));
        let at = w.iter().find(|e| e.owner == 0 && e.kind == Militia).map(|e| (e.x, e.y)).unwrap();
        let rams = squad(&mut w, 0, Ram, 8, at);
        assert!(!climbs(&mut w), "eight rams are through at once");
        for e in rams { w.kill(e.id, NOBODY) }
        let gap: Vec<u32> = w.iter().filter(|e| e.kind == Wall && e.y / FP == y - r).map(|e| e.id).collect();
        for id in gap { w.kill(id, NOBODY) }
        assert!(!climbs(&mut w), "there is a gap");
    }

    #[test]
    fn charges_are_spent_where_they_pay() {
        let (mut w, at) = world(3);
        let far = (at.0 / FP + 12, at.1 / FP);
        let (house, tower) = (w.add_building(1, House, far.0, far.1, true), w.add_building(1, Castle, far.0, far.1 + 13, true));
        for b in [house, tower] { w.get_mut(b).unwrap().seen = 1 }
        let mut men = squad(&mut w, 0, Militia, 15, at);
        men.extend(squad(&mut w, 0, Petard, 15, at));
        let goes = |w: &World, b: u32| { let v = w.venture(0, &men, w.get(b).unwrap(), &[], 150); (v.0, v.1, v.2.iter().filter(|i| w.get(**i).unwrap().kind == Petard).count()) };
        let (small, great) = (goes(&w, house), goes(&w, tower));
        assert!(small.2 == 0 && great.0 > 0 && great.2 > 0, "{small:?} {great:?}");
    }

    #[test]
    fn charges_are_bought_during_a_siege_and_for_want_of_engines() {
        let (mut w, at) = world(3);
        let tower = w.add_building(1, Tower, at.0 / FP + 15, at.1 / FP, true);
        w.get_mut(tower).unwrap().seen = 1;
        w.players[0].age = 2;
        squad(&mut w, 0, Archer, 20, at);
        let buys = |w: &mut World, phase: Phase| { let mut ai = w.players[0].ai.take().unwrap(); let t = w.look_round(0, &mut ai).unwrap(); ai.worth = t.army.iter().map(|e| w.price(e)).sum(); (ai.host.phase, ai.host.target) = (phase, (at.0 + 15 * FP, at.1)); let v = w.blasts(0, &ai, &t, Castle); w.players[0].ai = Some(ai); v };
        assert_eq!((buys(&mut w, Phase::Assault), buys(&mut w, Phase::Muster)), (Some(Petard), None));
        squad(&mut w, 0, Ram, 10, at);
        assert_eq!(buys(&mut w, Phase::Assault), None, "ten rams do it as well");
    }
    #[test]
    fn monks_or_riders_with_bows_alone_march_nowhere() {
        for k in [Monk, HorseArcher] {
            let (mut w, at) = world(3);
            let house = w.add_building(1, House, at.0 / FP + 12, at.1 / FP, true);
            w.get_mut(house).unwrap().seen = 1;
            w.players[0].age = 2;
            squad(&mut w, 0, k, 8, at);
            w.tick = 200_000;
            for _ in 0..200 {
                w.tick += 1;
                let mut ai = w.players[0].ai.take().unwrap();
                let t = w.look_round(0, &mut ai).unwrap();
                let mut h = std::mem::take(&mut ai.host);
                let land: Vec<Body> = t.army.iter().copied().filter(|e| e.kind == k).collect();
                w.muster(0, &mut ai, &mut h, &t, &land);
                assert!(h.phase == Phase::Muster);
                ai.host = h;
                w.players[0].ai = Some(ai);
            }
        }
    }

    #[test]
    fn a_lost_attack_is_broken_off_even_with_the_town_at_stake_and_nobody_waits_for_the_slow() {
        let (mut w, at) = world(3);
        let mut men = squad(&mut w, 0, Militia, 10, at);
        men.extend(squad(&mut w, 0, Scout, 4, at));
        squad(&mut w, 1, Knight, 30, (at.0 + 6 * FP, at.1));
        let mut ai = w.players[0].ai.take().unwrap();
        // So that they are seen.
        for _ in 0..10 { w.step(&[]) }
        let mut h = Host { phase: Phase::Assault, main: ids(&men), gamble: true, ..Host::default() };
        let t = w.look_round(0, &mut ai).unwrap();
        w.tick = 200_000;
        w.assault(0, &mut ai, &mut h, &t, &men, &men);
        assert!(h.phase == Phase::Muster && h.main.is_empty());
        let pace = |e: &Body| match w.get(e.id).unwrap().order { Order::Go { cap, attack: false, gx, gy, .. } => { assert!(apart((gx, gy), t.home) < 6 * FP); cap } _ => panic!("he stays") };
        assert!(pace(&men[13]) > pace(&men[0]), "riders at the pace of men on foot");
    }

    #[test]
    fn an_army_is_where_most_of_it_is_and_sets_out_together() {
        let (mut w, at) = world(3);
        let far = towards(at, (0, 0), 25);
        let (mut men, late) = (squad(&mut w, 0, Militia, 16, at), squad(&mut w, 0, Ram, 4, far));
        men.extend(&late);
        assert!(apart(w.bulk(&men).unwrap(), at) < 4 * FP);
        let mut ai = w.players[0].ai.take().unwrap();
        let mut h = Host::default();
        w.tick = 8000;
        w.launch(0, &mut ai, &mut h, &men, (at.0 + 40 * FP, at.1));
        let t = w.look_round(0, &mut ai).unwrap();
        w.lead_army(0, &mut ai, &mut h, &t);
        assert!(!h.formed && w.get(men[0].id).unwrap().order == Order::Idle, "the others wait for the rams");
        for e in &late { let b = w.get_mut(e.id).unwrap(); (b.x, b.y) = at }
        let t = w.look_round(0, &mut ai).unwrap();
        w.lead_army(0, &mut ai, &mut h, &t);
        assert!(h.formed && matches!(w.get(men[0].id).unwrap().order, Order::Go { .. }));
    }

    #[test]
    fn the_escort_stands_close_to_the_engines_but_out_of_reach_of_a_castle() {
        let (mut w, at) = world(3);
        let house = w.add_building(1, House, at.0 / FP + 12, at.1 / FP, true);
        w.get_mut(house).unwrap().seen = 1;
        let goal = { let b = w.get(house).unwrap(); (b.x, b.y) };
        assert_eq!(w.screen(0, goal, at), 5);
        let castle = w.add_building(1, Castle, at.0 / FP + 12, at.1 / FP + 3, true);
        w.get_mut(castle).unwrap().seen = 1;
        assert!(w.screen(0, goal, at) >= 11);
    }
}
