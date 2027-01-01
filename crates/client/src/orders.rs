//! What the player's units have been told to do: the route on the map, the mark where an order lands, and a line in words.
use crate::{art::Art, sound::Sfx, ui::*, view::*};
use macroquad::prelude::*;
use sim::{map::*, *};
use std::collections::HashSet;

pub const WALK: &str = "i_flag";
pub const FIGHT: &str = "i_attack";
pub const TRADE: &str = "i_trade";
pub const ABOARD: &str = "i_pop";
pub const ASHORE: &str = "i_back";
pub const RELIC: &str = "i_cross_hand";

/// A place on somebody's way: where, the icon that says what for, and its colour.
type Stop = (Vec2, &'static str, Color);

fn tint(icon: &str) -> Color { match icon { WALK => GOOD, FIGHT => BAD, _ => GOLD_C } }
pub fn goods(r: u8) -> &'static str { ["i_food", "i_wood", "i_gold", "i_stone"][stock_of(r)] }

/// What a click on this unit or building makes the selected units do.
pub fn job_on(w: &World, me: u8, t: &Ent, villagers: bool) -> &'static str {
    if villagers && t.food > 0 && w.edible(me, t) { return "i_food" }
    if w.hostile(t.owner, me) { return FIGHT }
    if !villagers { return WALK }
    if t.kind == Kind::Farm && t.done && t.owner == me { "i_plough" }
    else if t.kind.is_building() && (!t.done || t.hp < w.stat(t).hp) { "i_build" }
    else { WALK }
}
pub fn sound(icon: &str) -> Sfx {
    match icon { "i_wood" => Sfx::Chop, "i_gold" | "i_stone" => Sfx::Pick, "i_build" => Sfx::Hammer, FIGHT => Sfx::Clang, _ => Sfx::Click }
}

fn stop(w: &World, me: u8, o: &Order) -> Option<Stop> {
    let of = |id: u32, icon| {
        // A target that slipped out of sight must not be given away.
        let t = w.get(id).filter(|t| t.owner == me || t.kind.is_building() || w.sees(me, t))?;
        Some((t.x, t.y, icon))
    };
    let (x, y, icon) = match *o {
        Order::Go { gx, gy, attack, .. } => (gx, gy, if attack { FIGHT } else { WALK }),
        Order::Attack(id) => of(id, FIGHT)?,
        Order::Gather { t, r } => { let (x, y) = w.map.xy(t as usize); (x * FP + FP / 2, y * FP + FP / 2, goods(r)) }
        Order::Farm(id) => of(id, "i_plough")?,
        Order::Build(id) => of(id, "i_build")?,
        Order::DropOff(id) => of(id, "i_barrow")?,
        Order::Butcher(id) => of(id, "i_food")?,
        Order::Enter(id) => of(id, if w.get(id).is_some_and(|b| b.kind.is_ship()) { ABOARD } else { WALK })?,
        Order::Land { x, y } => (x, y, ASHORE),
        Order::Trade { home, far, back } => of(if back { home } else { far }, TRADE)?,
        Order::Fetch(i) => { let r = w.relics.get(i as usize)?; (r.x, r.y, RELIC) }
        Order::Idle => return None,
    };
    Some((vec2(x as f32, y as f32) / FP as f32, icon, tint(icon)))
}

/// Everything a unit still has to do, in order.
fn route(w: &World, me: u8, e: &Ent) -> Vec<Stop> { std::iter::once(&e.order).chain(&e.queue).filter_map(|o| stop(w, me, o)).collect() }

/// The ways of the selected units. A group on one errand gets one line.
pub fn draw(art: &mut Art, v: &View, w: &World, me: u8, sel: &HashSet<u32>) {
    let mut units: Vec<&Ent> = sel.iter().filter_map(|i| w.get(*i)).filter(|e| e.owner == me && !e.kind.is_building()).collect();
    units.sort_unstable_by_key(|e| e.id);
    let mut ways: Vec<(Vec<Stop>, Vec2, f32)> = vec![];
    for e in units {
        let r = route(w, me, e);
        if r.is_empty() { continue }
        let at = v.spot(e);
        if let Some(o) = ways.iter_mut().find(|o| o.0 == r) { o.1 += at; o.2 += 1.0 }
        // shortcut: twelve different errands at most, more would hide the map
        else if ways.len() < 12 { ways.push((r, at, 1.0)) }
    }
    let (cam, m) = (&v.cam, &w.map);
    let screen = Rect::new(-20.0, -20.0, screen_width() + 40.0, screen_height() + 40.0);
    for (r, sum, n) in &ways {
        let mut from = *sum / *n;
        for (i, &(to, _, c)) in r.iter().enumerate() {
            let long = from.distance(to);
            // Somebody already at work needs no line.
            if i > 0 || long > 1.6 {
                // Dashes run towards the goal, so the direction shows without arrow heads.
                let step = 0.42;
                let mut d = (v.time * 0.9 % step as f64) as f32 - step;
                while d < long {
                    let [a, b] = [d.max(0.0), (d + step * 0.6).min(long)].map(|k| { let q = from.lerp(to, k / long); cam.project(m, q.x, q.y) });
                    if d + step * 0.6 > 0.0 && screen.contains(a) {
                        art.line(a, b, 4.5, Color::new(0.0, 0.0, 0.0, 0.4));
                        art.line(a, b, 2.5, Color { a: if i == 0 { 0.95 } else { 0.7 }, ..c });
                    }
                    d += step;
                }
            }
            from = to;
        }
    }
    let mut seen: Vec<(Vec2, usize)> = vec![];
    for (r, ..) in &ways {
        for (i, &(to, icon, c)) in r.iter().enumerate() {
            let p = cam.project(m, to.x, to.y);
            // Ways that share a stop share its sign.
            if !screen.contains(p) || seen.contains(&(to, i)) { continue }
            seen.push((to, i));
            let t = w.map.idx(to.x as i32, to.y as i32);
            if gathers(w.map.res[t]) && icon == goods(w.map.res[t]) { plot(art, v, w, t, c) } else { art.ring(p, 9.0, 2.0, Color { a: 0.95, ..c }) }
            sign(art, p - vec2(0.0, 24.0), icon, c, 1.0, (r.len() > 1).then_some(i + 1));
        }
    }
}

/// What villagers and fishing ships can be sent to gather.
pub fn gathers(r: u8) -> bool { !matches!(r, R_NONE | R_ROCK | R_CLIFF) }

/// The outline of one tile, over whatever grows on it.
pub fn plot(art: &mut Art, v: &View, w: &World, t: usize, c: Color) {
    let (x, y) = w.map.xy(t);
    let q = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(a, b)| v.cam.project(&w.map, (x + a) as f32, (y + b) as f32));
    for (wide, c) in [(6.0, Color::new(0.0, 0.0, 0.0, 0.5 * c.a)), (3.0, c)] { for i in 0..4 { art.line(q[i], q[(i + 1) % 4], wide, c) } }
}

/// The tree, seam, bush or shoal under the cursor or selected: its outline and, if somebody could be sent there, the job.
pub fn goal(art: &mut Art, v: &View, w: &World, t: usize, picked: bool, job: bool) {
    plot(art, v, w, t, Color { a: if picked || job { 0.95 } else { 0.6 }, ..if job { GOLD_C } else { WHITE } });
    if job {
        let (x, y) = w.map.xy(t);
        let p = v.cam.project(&w.map, x as f32 + 0.5, y as f32 + 0.5) - vec2(0.0, 30.0 + 40.0 * v.cam.zoom);
        sign(art, p, goods(w.map.res[t]), GOLD_C, 1.0, None);
    }
}

/// A dark disc with the icon of the job, and its number on a longer way.
pub fn sign(art: &mut Art, at: Vec2, icon: &str, c: Color, a: f32, number: Option<usize>) {
    for (r, c) in [(16.5, Color { a, ..c }), (14.5, Color::new(0.07, 0.06, 0.05, a))] {
        let p = |i: usize| at + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 24.0) * r;
        for i in (0..24).step_by(2) { art.poly([at, p(i), p(i + 1), p(i + 2)], c) }
    }
    if let (Some(n), WALK) = (number, icon) { return digits(art, at + vec2(0.0, 6.5), n, 20.0, a) }
    art.icon(art.get(icon), Rect::new(at.x - 11.0, at.y - 11.0, 22.0, 22.0), Color { a, ..if icon == WALK { c } else { WHITE } }, 1.0);
    if let Some(n) = number { digits(art, at + vec2(14.0, 17.0), n, 17.0, a) }
}
pub fn digits(art: &mut Art, at: Vec2, n: usize, size: f32, a: f32) { label(art, at, &n.to_string(), size, Color { a, ..WHITE }) }
/// Outlined text, centred.
pub fn label(art: &mut Art, at: Vec2, s: &str, size: f32, c: Color) {
    let x = at.x - art.width(s, size, true) / 2.0;
    for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] { art.text(s, x + dx, at.y + dy, size, Color::new(0.0, 0.0, 0.0, c.a), true); }
    art.text(s, x, at.y, size, c, true);
}

/// What a unit is doing, for its panel.
pub fn words(w: &World, me: u8, e: &Ent) -> (String, Color) {
    let name = |id: u32| w.get(id).filter(|t| t.owner == me || t.kind.is_building() || w.sees(me, t)).map_or("target", |t| t.kind.name());
    let s = match e.order {
        _ if e.returning => format!("Bringing {} in", ["food", "wood", "gold", "stone"][stock_of(e.carry_res)]),
        Order::Idle | Order::Go { .. } if e.target != 0 => format!("Fighting: {}", name(e.target)),
        Order::Idle if w.carries(e.id) => return ("Carries a relic: right-click a monastery".into(), GOLD_C),
        Order::Idle => return if e.kind == Kind::Villager { ("Idle: right-click something to work on".into(), BAD) } else { ("Waiting for orders".into(), DIM) },
        Order::Go { .. } if e.patrol => "On patrol".into(),
        Order::Go { attack, .. } => if attack { "Marching to attack" } else { "On the way" }.into(),
        Order::Attack(id) if e.kind == Kind::SiegeTower => format!("Going over: {}", name(id)),
        Order::Attack(id) => format!("Attacking: {}", name(id)),
        Order::Gather { r, .. } => match r { R_TREE => "Cutting wood", R_GOLD => "Mining gold", R_STONE => "Mining stone", R_BERRY => "Picking berries", R_FISH => "Fishing", _ => "Hunting" }.into(),
        Order::Farm(_) => "Farming".into(),
        Order::Build(id) if w.get(id).is_some_and(|b| b.kind == Kind::Farm && !b.done) => "Laying out a farm".into(),
        Order::Build(id) => format!("{}: {}", if w.get(id).is_some_and(|b| b.done) { "Repairing" } else { "Building" }, name(id)),
        Order::DropOff(_) => "Bringing goods in".into(),
        Order::Butcher(_) => "Butchering".into(),
        Order::Enter(id) if w.get(id).is_some_and(|b| b.kind.is_ship()) => "Going aboard".into(),
        Order::Enter(id) if w.get(id).is_some_and(|b| !b.kind.is_building()) => "Going on board".into(),
        Order::Fetch(_) => "Fetching a relic".into(),
        Order::Enter(id) if w.carries(e.id) => format!("Carrying a relic to: {}", name(id)),
        Order::Enter(id) => format!("Taking shelter: {}", name(id)),
        Order::Land { .. } => "Sailing to land the passengers".into(),
        Order::Trade { home, far, .. } => match (w.get(home), w.get(far)) { (Some(a), Some(b)) => format!("Trading: {} gold a trip", w.worth(me, a, b)), _ => "Looking for a market".into() },
    };
    let c = if e.target != 0 || matches!(e.order, Order::Attack(_)) { BAD } else { GOOD };
    (match e.queue.len() { 0 => s, 1 => format!("{s}, then 1 more order"), n => format!("{s}, then {n} more orders") }, c)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_route_lists_every_stop_and_hides_lost_targets() {
        let mut w = World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 1, pop: 50, seats: (0..2).map(|i| Seat { civ: 0, team: i, ai: 0, boost: 0 }).collect() });
        let id = w.iter().find(|e| e.owner == 0 && e.kind == Kind::Villager).unwrap().id;
        let foe = w.iter().find(|e| e.owner == 1 && e.kind == Kind::Villager).unwrap().id;
        let tree = w.map.res.iter().position(|r| *r == R_TREE).unwrap();
        let e = w.get(id).unwrap();
        let (x, y) = (e.x, e.y);
        assert!(words(&w, 0, e).0.starts_with("Idle"));
        let go = |d: i32| Act::Move { x: x + d * FP, y, fx: 0, fy: 0, attack: false, width: 0 };
        let all: Vec<_> = [go(3), go(5), Act::Gather(tree as u32), Act::Target(foe)].into_iter().enumerate().map(|(i, act)| (0, Command::Order { ids: vec![id], act, queued: i > 0 })).collect();
        w.step(&all);
        let e = w.get(id).unwrap();
        assert_eq!(route(&w, 0, e).iter().map(|s| s.1).collect::<Vec<_>>(), [WALK, WALK, "i_wood"], "the enemy is out of sight");
        assert_eq!(words(&w, 0, e).0, "On the way, then 3 more orders");
    }
}
