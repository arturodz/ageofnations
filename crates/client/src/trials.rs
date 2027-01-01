//! Practice: short single tasks with a bronze, a silver and a gold mark.
use crate::{art::*, game::*, ui::*, Config};
use macroquad::prelude::*;
use sim::*;
use Kind::*;

pub struct Trial {
    /// The best result is kept in the settings under this name.
    pub id: &'static str,
    pub title: &'static str,
    pub goal: &'static str,
    pub how: &'static [&'static str],
    /// Bronze, silver, gold.
    pub marks: [i32; 3],
    pub count: Count,
    map: MapKind,
    set: fn(&mut World),
    /// Before every tick: what the enemy sends and orders.
    turn: fn(&mut World) -> Vec<(u8, Command)>,
    see: fn(&World) -> See,
}
/// What a result is measured in.
#[derive(Clone, Copy, PartialEq)]
pub enum Count { Ticks, Lost, Alive }
/// How far it is: what is to be done and whether it is, and the end, won or lost.
pub struct See { pub list: Vec<(String, bool)>, pub end: Option<bool> }

const MIN: i32 = 1200;

pub static TRIALS: [Trial; 6] = [
    Trial { id: "castle", title: "Swift to the Castle Age", goal: "Reach the Castle Age as fast as you can. Nobody attacks you.",
        how: &["Never let the town center stand idle: villagers first, and always a house ahead.", "Six on sheep and berries, then wood, and farms before the berries run out.", "Every new age asks for two different buildings of the age before."],
        marks: [17 * MIN, 14 * MIN, 23 * MIN / 2], count: Count::Ticks, map: MapKind::Plains, set: |_| {}, turn: |_| vec![],
        see: |w| { let age = w.players[0].age; See { list: vec![ask(w.count(0, Villager), 25, "villagers"), ("Reach the Feudal Age".into(), age > 0), ("Reach the Castle Age".into(), age > 1)], end: (age > 1).then_some(true) } } },
    Trial { id: "waters", title: "Land and sea", goal: "Build an economy on land and water: 25 villagers, 8 fishing ships and the Feudal Age.",
        how: &["A dock pays early: fish come in faster than berries, and ships need no farms.", "Ships cost wood, so put more people on trees than usual.", "Let the town center and the dock work at the same time."],
        marks: [13 * MIN, 10 * MIN, 8 * MIN], count: Count::Ticks, map: MapKind::Lake, set: |_| {}, turn: |_| vec![],
        see: |w| { let l = vec![ask(w.count(0, Villager), 25, "villagers"), ask(w.count(0, FishingShip), 8, "fishing ships"), ("Reach the Feudal Age".into(), w.players[0].age > 0)]; let end = l.iter().all(|x| x.1).then_some(true); See { list: l, end } } },
    Trial { id: "answer", title: "The right answer", goal: "Five waves come for your town, each of one kind. Train what beats it and lose as little as you can.",
        how: &["Spearmen beat horses, skirmishers beat archers, archers beat soldiers on foot.", "Every wave is named in time, and brings you fresh supplies. What is left over is taken away.", "Set where the soldiers gather, and meet the wave together."],
        marks: [2600, 1900, 1200], count: Count::Lost, map: MapKind::Plains, set: answer, turn: |w| waves(w, &ANSWER, ANSWER_EVERY, Some([700, 600, 500, 0]), false), see: |w| watch(w, &ANSWER, ANSWER_EVERY) },
    Trial { id: "rush", title: "Hold the town", goal: "You are attacked early. Keep the town center until all three waves are beaten, and lose as little as you can.",
        how: &["Ring the town bell, or send the villagers into the town center: from there they shoot.", "A few spearmen and archers beside the town center do more than many far away.", "A palisade or a tower gains time. Do not stop working between the waves."],
        marks: [900, 550, 250], count: Count::Lost, map: MapKind::Plains, set: rush, turn: |w| waves(w, &RUSH, RUSH_EVERY, None, false), see: |w| watch(w, &RUSH, RUSH_EVERY) },
    Trial { id: "siege", title: "Break the walls", goal: "A castle stands behind walls and towers. Bring it down as fast as you can.",
        how: &["Trebuchets reach further than the castle, but not if somebody rides them down.", "Rams take no harm from arrows. Soldiers inside reach of the castle do.", "Draw the defenders out first, or keep spearmen in front of the engines."],
        marks: [5 * MIN, 3 * MIN, 2 * MIN], count: Count::Ticks, map: MapKind::Plains, set: siege, turn: |_| vec![],
        see: |w| { let (own, down) = (army(w, 0), !w.iter().any(|e| e.owner == 1 && e.kind == Castle)); let engines = w.iter().filter(|e| e.owner == 0 && matches!(e.kind, Ram | Trebuchet)).count() as i32;
            See { list: vec![("Bring down the castle".into(), down), (format!("{engines} engines and {} soldiers left", own - engines), false)], end: if down { Some(true) } else { (own == 0).then_some(false) } } } },
    Trial { id: "hill", title: "High ground", goal: "Three waves come at your band. Use the hill, and keep as many alive as you can.",
        how: &["From above, your blows are harder and your arrows fly further; from below it is the other way round.", "Archers on top, spearmen in front of them on the slope.", "Hold ground keeps them from running down to the enemy."],
        marks: [5, 10, 15], count: Count::Alive, map: MapKind::Plains, set: hill, turn: |w| waves(w, &HILL, HILL_EVERY, None, true),
        see: |w| { let mut s = watch(w, &HILL, HILL_EVERY); let n = army(w, 0); s.list.push((format!("{n} of your soldiers are alive"), false)); if n == 0 { s.end = Some(false) } s } },
];

impl Trial {
    pub fn setup(&self) -> Setup { Setup { map: self.map, size: Size::Small, rules: Rules { victory: Victory::Conquest, ..Default::default() }, seed: 11, pop: 200, seats: (0..2).map(|i| Seat { civ: i, team: i, ai: 0, boost: 0 }).collect() } }
    pub fn world(&self) -> World { let mut w = World::new(&self.setup()); (self.set)(&mut w);
        // So that the first picture shows what is in sight.
        w.step(&[]); w.tick = 0; w }
    pub fn turn(&self, w: &mut World) -> Vec<(u8, Command)> { (self.turn)(w) }
    pub fn see(&self, w: &World) -> See { (self.see)(w) }
    pub fn score(&self, w: &World) -> i32 { match self.count { Count::Ticks => w.tick as i32, Count::Lost => w.players[0].lost, Count::Alive => army(w, 0) } }
    pub fn better(&self, a: i32, b: i32) -> bool { if self.count == Count::Alive { a > b } else { a < b } }
    /// 0 for none up to 3 for gold.
    pub fn medal(&self, score: i32) -> usize { self.marks.iter().filter(|&&m| !self.better(m, score)).count() }
    pub fn say(&self, n: i32) -> String { match self.count { Count::Ticks => format!("{}:{:02}", n / 1200, n / 20 % 60), Count::Lost => format!("{n} lost"), Count::Alive => format!("{n} alive") } }
}

fn ask(have: i32, need: i32, what: &str) -> (String, bool) { (format!("{} of {need} {what}", have.min(need)), have >= need) }
fn army(w: &World, p: u8) -> i32 { w.iter().filter(|e| e.owner == p && e.kind.is_military() && e.kind != Scout).count() as i32 }
fn home(w: &World) -> Option<(i32, i32)> { town(w, 0) }
fn town(w: &World, p: u8) -> Option<(i32, i32)> { w.iter().find(|e| e.owner == p && e.kind == TownCenter).map(|e| (e.x, e.y)) }

type Wave = &'static [(Kind, i32)];
const ANSWER: [Wave; 5] = [&[(Knight, 8)], &[(Archer, 14)], &[(Militia, 14)], &[(Spearman, 16)], &[(Knight, 6), (Archer, 10)]];
const ANSWER_EVERY: u32 = 2400;
const RUSH: [Wave; 3] = [&[(Militia, 4)], &[(Spearman, 4), (Archer, 4)], &[(Militia, 8), (Archer, 6)]];
const RUSH_EVERY: u32 = 3000;
const HILL: [Wave; 3] = [&[(Militia, 8)], &[(Spearman, 10), (Archer, 4)], &[(Militia, 12)]];
const HILL_EVERY: u32 = 1200;

/// Wave after wave, `every` ticks apart, to where the player is. Each brings the player `gift` when it is announced.
fn waves(w: &mut World, list: &[Wave], every: u32, gift: Option<Cost>, band: bool) -> Vec<(u8, Command)> {
    let (t, mid) = (w.tick, w.map.n / 2 * FP);
    // A band in the open is attacked across the field, a town from the other town.
    let Some((fx, fy)) = (if band { Some((mid + 8 * FP, mid - 16 * FP)) } else { town(w, 1).map(|h| (h.0, h.1 + 5 * FP)) }) else { return vec![] };
    if let Some(g) = gift.filter(|_| t % every == 0 && ((t / every) as usize) < list.len()) { w.players[0].res = g }
    if let Some(wave) = (t > 0 && t % every == 0).then(|| list.get((t / every) as usize - 1)).flatten() {
        for (i, k) in wave.iter().flat_map(|(k, n)| (0..*n).map(move |_| *k)).enumerate() { w.add_unit(1, k, fx + (i as i32 % 6 - 3) * FP, fy + (i as i32 / 6) * FP); }
    }
    // Whoever has nothing to do goes on towards the town, or whoever is left of the band.
    let goal = if band { w.iter().find(|e| e.owner == 0 && e.kind.is_military() && e.kind != Scout).map(|e| (e.x, e.y)) } else { home(w).map(|h| w.nearest_open(h.0, h.1 + 4 * FP, 1)) };
    let ids: Vec<u32> = w.iter().filter(|e| e.owner == 1 && e.kind.is_military() && e.kind != Scout && e.order == Order::Idle && e.target == 0).map(|e| e.id).collect();
    match goal { Some((x, y)) if t % 20 == 1 && !ids.is_empty() => vec![(1, Command::Order { ids, act: Act::Move { x, y, fx: 0, fy: 0, attack: true, width: 0 }, queued: false })], _ => vec![] }
}

/// Which wave is next, and how many are beaten.
fn watch(w: &World, list: &[Wave], every: u32) -> See {
    let (next, foes) = ((w.tick / every) as usize, army(w, 1));
    let mut l = vec![];
    if let Some(wave) = list.get(next) {
        let left = (every - w.tick % every) / 20;
        for (k, n) in *wave { l.push((format!("Wave {} of {}: {n} {}", next + 1, list.len(), many(*k)), false)) }
        l.push((format!("They come in {left} seconds"), false));
    }
    if foes > 0 { l.push((format!("{foes} enemies are in the field"), false)) }
    See { list: l, end: if home(w).is_none() { Some(false) } else { (next >= list.len() && foes == 0 && w.tick % every > 20).then_some(true) } }
}
fn many(k: Kind) -> &'static str { match k { Knight => "knights", Archer => "archers", Militia => "swordsmen", Spearman => "spearmen", _ => "soldiers" } }

/// Opens up the middle of the map: grass without anything on it, and as high as `high` says.
fn open(w: &mut World, high: fn(i32, i32) -> i32) {
    w.tame();
    let (c, row) = (w.map.n / 2, w.map.n as usize + 1);
    for (x, y) in (-24..=24).flat_map(|y| (-24..=24).map(move |x| (x, y))) {
        let t = w.map.idx(c + x, c + y);
        if w.map.occ[t] != 0 { continue }
        (w.map.terrain[t], w.map.res[t], w.map.forest[t]) = (GRASS, R_NONE, false);
        w.map.height[(c + y) as usize * row + (c + x) as usize] = high(x, y) as u8;
    }
}
/// Puts buildings where there is room near the player's town.
fn found(w: &mut World, list: &[Kind]) {
    let (hx, hy) = home(w).map(|h| (h.0 / FP, h.1 / FP)).unwrap();
    for &k in list {
        let mut spots: Vec<(i32, i32)> = (-16..16).flat_map(|y| (-16..16).map(move |x| (hx + x, hy + y))).filter(|p| dist((p.0 - hx) * FP, (p.1 - hy) * FP) > 6 * FP).collect();
        spots.sort_by_key(|p| dist((p.0 - hx) * FP, (p.1 - hy) * FP));
        // With a lane around each, so that nobody is walled in.
        let size = BASE[k as usize].size;
        if let Some((x, y)) = spots.into_iter().find(|&(x, y)| (-1..=size).all(|a| (-1..=size).all(|b| w.map.inside(x + a, y + b) && { let t = w.map.idx(x + a, y + b); w.map.occ[t] == 0 && w.map.res[t] == R_NONE && w.map.terrain[t] != WATER && w.map.terrain[t] != SHALLOW }))) { w.add_building(0, k, x, y, true); }
    }
}

fn answer(w: &mut World) {
    w.tame();
    for p in 0..2 { for a in 0..2 { w.grant(p, a) } }
    found(w, &[Barracks, Barracks, Barracks, ArcheryRange, ArcheryRange, ArcheryRange, Stable, House, House, House, House, House, House, House, House]);
}
fn rush(w: &mut World) {
    w.tame();
    for p in 0..2 { w.grant(p, 0) }
    found(w, &[Barracks, ArcheryRange, LumberCamp, House, House, House]);
    let (x, y) = home(w).unwrap();
    for i in 0..9 { w.add_unit(0, Villager, x + (i - 4) * FP, y + 4 * FP); }
    w.players[0].res = [400, 400, 150, 200];
}
fn siege(w: &mut World) {
    open(w, |_, _| 0);
    for p in 0..2 { for a in 0..3 { w.grant(p, a) } }
    let c = w.map.n / 2;
    w.add_building(1, Castle, c - 2, c - 2, true);
    for (x, y) in [(-8, 6), (6, -8)] { w.add_building(1, Tower, c + x, c + y, true); }
    w.add_gate(1, Gate, 0, c, c + 10, true);
    for (a, b) in [((-10, -10), (10, -10)), ((-10, 10), (10, 10)), ((-10, -10), (-10, 10)), ((10, -10), (10, 10))] {
        for (x, y) in command::wall_tiles((c + a.0, c + a.1), (c + b.0, c + b.1)) { if w.map.occ[w.map.idx(x, y)] == 0 { w.add_building(1, Wall, x, y, true); } }
    }
    for (k, n, y) in [(Archer, 8, 7), (Spearman, 8, 5), (Knight, 8, 4)] { for i in 0..n { let id = w.add_unit(1, k, (c - 4 + i) * FP, (c + y) * FP); w.get_mut(id).unwrap().stance = world::Stance::Defensive; } }
    for (k, n, y) in [(Spearman, 10, 17), (Archer, 10, 19), (Ram, 3, 21), (Trebuchet, 2, 23)] { for i in 0..n { w.add_unit(0, k, (c - n / 2 + i) * FP, (c + y) * FP); } }
}
fn hill(w: &mut World) {
    // A round hill west of where the band stands.
    open(w, |x, y| (14 - dist((x + 9) * FP, (y - 8) * FP) / FP * 2).clamp(0, 12));
    for p in 0..2 { w.grant(p, 0) }
    let c = w.map.n / 2;
    for (k, n, y) in [(Spearman, 10, 14), (Archer, 12, 16)] { for i in 0..n { w.add_unit(0, k, (c + 4 + i) * FP, (c + y) * FP); } }
}

/// A challenge being played: which, how it ended, and the best result before.
pub struct Run { pub at: usize, pub end: Option<(bool, i32)>, best: Option<i32>, pub again: bool }

pub fn start(at: usize, cfg: &Config) -> Game {
    let t = &TRIALS[at];
    let names = vec![cfg.name.clone(), "The enemy".into()];
    let mut g = Game::with(t.world(), &t.setup(), 0, names, Link::Local { acc: 0.0, speed: cfg.speed, paused: true, pending: vec![] }, false);
    // Where the band stands, if there is one.
    let band: Vec<Vec2> = g.w.iter().filter(|e| e.owner == 0 && e.kind.is_military() && e.kind != Scout).map(|e| vec2(e.x as f32, e.y as f32) / FP as f32).collect();
    if !band.is_empty() { let p = band.iter().sum::<Vec2>() / band.len() as f32; g.focus(p.x, p.y) }
    g.log.clear();
    g.trial = Some(Run { at, end: None, best: cfg.best.get(t.id).copied(), again: false });
    g
}

const METAL: [Color; 3] = [Color::new(0.72, 0.45, 0.24, 1.0), SILVER_C, GOLD_C];
const NAMES: [&str; 4] = ["No medal yet", "Bronze", "Silver", "Gold"];
fn disc(art: &mut Art, at: Vec2, r: f32, c: Color) {
    let p = |i: usize| at + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 24.0) * r;
    for i in (0..24).step_by(2) { art.poly([at, p(i), p(i + 1), p(i + 2)], c) }
}
/// The place on the podium stands on it, for those who do not see the metal.
fn medal(art: &mut Art, c: Vec2, r: f32, m: usize) {
    if m == 0 { for (k, d) in [(1.0, DIM), (0.86, Color::new(0.1, 0.09, 0.08, 1.0))] { disc(art, c, r * k, d) } return }
    for (k, d) in [(1.0, 0.45), (0.84, 1.0)] { let n = METAL[m - 1]; disc(art, c, r * k, Color::new(n.r * d, n.g * d, n.b * d, 1.0)) }
    let t = ["3", "2", "1"][m - 1];
    let w = art.width(t, r * 1.3, true);
    art.text(t, c.x - w / 2.0, c.y + r * 0.44, r * 1.3, BLACK, true);
}
fn marks(art: &mut Art, t: &Trial, x: f32, y: f32, step: f32, s: f32) {
    for m in 1..=3 { let x = x + step * (m - 1) as f32; medal(art, vec2(x + 9.0 * s, y - 5.0 * s), 9.0 * s, m); art.text(&t.say(t.marks[m - 1]), x + 24.0 * s, y, 15.0 * s, INK, false); }
}

/// The list in the menu.
pub fn list(ui: &mut Ui, art: &mut Art, r: Rect, cfg: &Config) -> Option<usize> {
    let s = ui.s;
    art.text("Challenges", r.x, r.y + 84.0 * s, 20.0 * s, GOLD_C, true);
    let (top, n) = (r.y + 100.0 * s, TRIALS.len() as f32);
    let step = ((r.h - 120.0 * s) / n).min(92.0 * s);
    let mut go = None;
    for (i, t) in TRIALS.iter().enumerate() {
        let b = Rect::new(r.x, top + step * i as f32, r.w, step - 8.0 * s);
        art.rect(b.x, b.y, b.w, b.h, Color::new(0.0, 0.0, 0.0, 0.28));
        let best = cfg.best.get(t.id).copied();
        medal(art, vec2(b.x + 30.0 * s, b.y + b.h / 2.0), 17.0 * s, best.map_or(0, |n| t.medal(n)));
        art.text(t.title, b.x + 60.0 * s, b.y + 22.0 * s, 18.0 * s, INK, true);
        for (j, l) in wrap(art, t.goal, 14.0 * s, b.w - 190.0 * s).iter().take(2).enumerate() { art.text(l, b.x + 60.0 * s, b.y + (40.0 + 16.0 * j as f32) * s, 14.0 * s, DIM, false); }
        if let Some(n) = best { let l = format!("Best: {}", t.say(n)); let w = art.width(&l, 14.0 * s, false); art.text(&l, b.x + b.w - 130.0 * s - w, b.y + 21.0 * s, 14.0 * s, GOLD_C, false); }
        let p = Rect::new(b.x + b.w - 116.0 * s, b.y + b.h / 2.0 - 17.0 * s, 104.0 * s, 34.0 * s);
        ui.hint(b, (1..=3).map(|m| (format!("{}: {}", NAMES[m], t.say(t.marks[m - 1])), METAL[m - 1])));
        if ui.button(art, p, "Play", true) { go = Some(i) }
    }
    go
}

/// What is to be done and how far it is, in the upper right corner; in the middle the task before it begins and the result after.
pub fn panel(g: &mut Game, ui: &mut Ui, art: &mut Art, cfg: &mut Config, top: f32) {
    let Some(mut run) = g.trial.take() else { return };
    let (s, t, tick) = (ui.s, &TRIALS[run.at], g.w.tick);
    if let Some((true, n)) = run.end { if cfg.best.get(t.id).is_none_or(|b| t.better(n, *b)) { cfg.best.insert(t.id.into(), n); cfg.save() } }
    if tick > 0 && run.end.is_none() {
        let (see, n, w) = (t.see(&g.w), t.score(&g.w), 350.0 * s);
        let r = Rect::new(screen_width() - w - 8.0 * s, top + 8.0 * s, w, (112.0 + 21.0 * see.list.len() as f32) * s);
        ui.panel(art, r);
        art.text(t.title, r.x + 14.0 * s, r.y + 28.0 * s, 20.0 * s, GOLD_C, true);
        for (i, (l, done)) in see.list.iter().enumerate() {
            let y = r.y + (52.0 + 21.0 * i as f32) * s;
            if *done { crate::learn::tick(art, vec2(r.x + 15.0 * s, y - 12.0 * s), 12.0 * s, GOOD) } else { disc(art, vec2(r.x + 20.0 * s, y - 5.0 * s), 2.5 * s, INK) }
            art.text(l, r.x + 36.0 * s, y, 16.0 * s, if *done { GOOD } else { INK }, false);
        }
        // The best that can still be reached; who starts with everybody alive has it until somebody falls.
        let (m, y) = (t.medal(n), r.y + r.h - 50.0 * s);
        medal(art, vec2(r.x + 23.0 * s, y - 5.0 * s), 9.0 * s, m);
        let l = if m > 0 { format!("{}, {} until {}", t.say(n), NAMES[m], t.say(t.marks[m - 1])) } else { format!("{}, no medal any more", t.say(n)) };
        art.text(&l, r.x + 40.0 * s, y, 16.0 * s, INK, false);
        let b = |i: f32| Rect::new(r.x + (14.0 + 164.0 * i) * s, r.y + r.h - 40.0 * s, 158.0 * s, 30.0 * s);
        ui.hint(b(0.0), t.how.iter().map(|h| (h.to_string(), INK)));
        ui.button(art, b(0.0), "Advice", true);
        run.again = ui.button(art, b(1.0), "Start again", true);
    } else if run.end.is_some() || matches!(g.link, Link::Local { paused: true, .. }) {
        let w = 600.0 * s;
        let text: Vec<Vec<String>> = if run.end.is_none() { std::iter::once(&t.goal).chain(t.how).map(|l| wrap(art, l, 17.0 * s, w - 76.0 * s)).collect() } else { vec![] };
        let h = if run.end.is_none() { 182.0 + text.iter().map(|l| l.len() as f32 * 21.0 + 8.0).sum::<f32>() } else { 250.0 } * s;
        let r = Rect::new((screen_width() - w) / 2.0, (screen_height() - h) / 2.0 - 40.0 * s, w, h);
        ui.panel(art, r);
        let mut y = r.y + 44.0 * s;
        art.text(t.title, r.x + 24.0 * s, y, 28.0 * s, GOLD_C, true);
        y += 36.0 * s;
        let b = |i: f32| Rect::new(r.x + (24.0 + 280.0 * i) * s, r.y + r.h - 58.0 * s, 272.0 * s, 42.0 * s);
        if let Some((won, n)) = run.end {
            let m = if won { t.medal(n) } else { 0 };
            medal(art, vec2(r.x + 58.0 * s, y + 26.0 * s), 34.0 * s, m);
            art.text(if !won { "Not this time" } else if m == 0 { "Done, but no medal this time" } else { NAMES[m] }, r.x + 112.0 * s, y + 18.0 * s, 26.0 * s, if won { INK } else { BAD }, true);
            let note = if !won { String::new() } else if run.best.is_none_or(|b| t.better(n, b)) { format!("{}. Your best so far!", t.say(n)) } else { format!("{}. Your best is {}", t.say(n), t.say(run.best.unwrap())) };
            art.text(&note, r.x + 112.0 * s, y + 44.0 * s, 18.0 * s, INK, false);
            marks(art, t, r.x + 24.0 * s, y + 92.0 * s, 180.0 * s, s);
            run.again = ui.toggle(art, b(0.0), "Try again", true, m < 3);
            if ui.toggle(art, b(1.0), "Back to the challenges", true, m == 3) { g.leave = true }
        } else {
            for (i, p) in text.iter().enumerate() {
                if i > 0 { disc(art, vec2(r.x + 32.0 * s, y - 6.0 * s), 2.5 * s, GOLD_C) }
                for l in p { art.text(l, r.x + if i == 0 { 24.0 } else { 44.0 } * s, y, 17.0 * s, INK, false); y += 21.0 * s }
                y += 8.0 * s;
            }
            marks(art, t, r.x + 24.0 * s, y + 10.0 * s, 180.0 * s, s);
            if ui.toggle(art, b(0.0), "Begin", true, true) { if let Link::Local { paused, .. } = &mut g.link { *paused = false } }
            if ui.button(art, b(1.0), "Back to the challenges", true) { g.leave = true }
        }
    }
    g.trial = Some(run);
}

#[cfg(test)]
mod tests {
    use super::*;
    type Script<'a> = &'a mut dyn FnMut(&mut World) -> Vec<(u8, Command)>;
    fn play(id: &str, limit: i32, script: Script) -> (Option<bool>, i32, usize) {
        let t = TRIALS.iter().find(|t| t.id == id).unwrap();
        let mut w = t.world();
        assert!(t.see(&w).end.is_none(), "{id} is over before it began");
        let mut r = (None, 0, 0);
        while (w.tick as i32) < limit {
            let mut cmds = script(&mut w);
            cmds.extend(t.turn(&mut w));
            w.step(&cmds);
            r = (t.see(&w).end, t.score(&w), t.medal(t.score(&w)));
            if r.0.is_some() { break }
        }
        r
    }
    fn ids(w: &World, k: &[Kind]) -> Vec<u32> { w.iter().filter(|e| e.owner == 0 && k.contains(&e.kind)).map(|e| e.id).collect() }
    fn go(ids: Vec<u32>, x: i32, y: i32, attack: bool) -> (u8, Command) { (0, Command::Order { ids, act: Act::Move { x, y, fx: 0, fy: 0, attack, width: 0 }, queued: false }) }

    /// The computer player in the player's place.
    fn mind(w: &mut World) -> Vec<(u8, Command)> { if w.tick == 0 { w.players[0].ai = Some(Box::new(ai::AiState::new(3))) } vec![] }

    #[test]
    fn towns_can_be_grown_and_held() {
        let (end, score, medal) = play("castle", 20 * MIN, &mut mind);
        assert!(end == Some(true) && medal == 1, "castle {score}");
        let (end, score, medal) = play("rush", 20 * MIN, &mut mind);
        assert!(end == Some(true) && medal == 2, "rush {score}");
        let (_, score, medal) = play("rush", 20 * MIN, &mut |_| vec![]);
        assert_eq!(medal, 0, "nothing done against the rush: {score}");
        // The computer player, with somebody who looks after a dock.
        let (end, score, medal) = play("waters", 20 * MIN, &mut |w| {
            mind(w);
            if w.tick % 100 != 50 { return vec![] }
            if let Some(d) = w.iter().find(|e| e.owner == 0 && e.kind == Dock) { return (d.done && d.prod.len() < 2).then_some((0, Command::Train { at: d.id, kind: FishingShip, n: 1 })).into_iter().collect() }
            let h = home(w).unwrap();
            let site = (0..w.map.n * w.map.n).map(|t| (t % w.map.n, t / w.map.n)).filter(|p| w.can_place(0, Dock, p.0, p.1)).min_by_key(|p| dist(p.0 * FP - h.0, p.1 * FP - h.1));
            site.map(|(x, y)| (0, Command::Place { ids: ids(w, &[Villager])[..2].to_vec(), kind: Dock, x, y, queued: false })).into_iter().collect()
        });
        assert!(end == Some(true) && medal >= 1, "waters {score}");
    }

    #[test]
    fn the_lesson_is_what_earns_the_medal() {
        let run = |id, script: fn(&World, bool) -> Vec<(u8, Command)>, right| play(id, 20 * MIN, &mut |w| script(w, right));
        for (id, script) in [("answer", answers as fn(&World, bool) -> _), ("hill", stand), ("siege", storm)] {
            let (good, bad) = (run(id, script, true), run(id, script, false));
            assert!(good.0 == Some(true) && good.2 >= 2, "{id}, done right: {good:?}");
            assert!(bad.0 != Some(true) || bad.2 == 0, "{id}, done wrong: {bad:?}");
        }
        assert_eq!(play("answer", 20 * MIN, &mut |_| vec![]).0, Some(false));
    }

    #[test]
    fn marks_are_in_order_and_names_are_unique() {
        for (i, t) in TRIALS.iter().enumerate() {
            assert!(t.better(t.marks[2], t.marks[1]) && t.better(t.marks[1], t.marks[0]), "{}", t.id);
            assert_eq!(t.marks.map(|m| t.medal(m)), [1, 2, 3]);
            assert!(!TRIALS[..i].iter().any(|o| o.id == t.id));
        }
    }

    fn answers(w: &World, right: bool) -> Vec<(u8, Command)> {
        let t = w.tick % ANSWER_EVERY;
        let i = (w.tick / ANSWER_EVERY) as usize;
        if t == 1 && i < 5 {
            let want: &[Kind] = if right { [&[Spearman][..], &[Skirmisher], &[Archer], &[Archer], &[Spearman, Skirmisher]][i] } else { [&[Archer][..], &[Spearman], &[Spearman], &[Skirmisher], &[Militia]][i] };
            return want.iter().flat_map(|k| { let at = if matches!(k, Spearman | Militia) { Barracks } else { ArcheryRange }; ids(w, &[at]).into_iter().map(move |at| (0, Command::Train { at, kind: *k, n: 7 })) }).collect();
        }
        // They meet the wave beside the town center.
        let (h, c) = (home(w).unwrap(), w.map.n / 2 * FP);
        let all: Vec<u32> = w.iter().filter(|e| e.owner == 0 && e.kind.is_military() && e.kind != Scout && e.order == Order::Idle && e.target == 0).map(|e| e.id).collect();
        if t % 100 == 50 && !all.is_empty() { vec![go(all, h.0 + (c - h.0) / 5, h.1 + (c - h.1) / 5, true)] } else { vec![] }
    }
    fn stand(w: &World, high: bool) -> Vec<(u8, Command)> {
        let c = w.map.n / 2;
        let (x, y) = if high { (c - 9, c + 8) } else { (c + 12, c + 12) };
        match w.tick { 0 => vec![go(ids(w, &[Archer]), x * FP, y * FP, false), go(ids(w, &[Spearman]), (x + 2) * FP, (y - 2) * FP, false)], 500 => vec![(0, Command::Order { ids: ids(w, &[Archer, Spearman]), act: Act::Stance(world::Stance::Hold), queued: false })], _ => vec![] }
    }
    fn storm(w: &World, engines: bool) -> Vec<(u8, Command)> {
        let c = w.map.n / 2 * FP;
        let castle = w.iter().find(|e| e.owner == 1 && e.kind == Castle).unwrap().id;
        if w.tick % 200 != 0 { return vec![] }
        if !engines { return vec![go(ids(w, &[Archer, Spearman, Ram, Trebuchet]), c, c, true)] }
        vec![(0, Command::Order { ids: ids(w, &[Trebuchet]), act: Act::Target(castle), queued: false }), (0, Command::Order { ids: ids(w, &[Ram]), act: Act::Target(castle), queued: false }), go(ids(w, &[Archer, Spearman]), c, c + 13 * FP, true)]
    }
}
