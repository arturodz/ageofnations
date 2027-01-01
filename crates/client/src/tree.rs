//! The technology tree: what every building trains and researches, age by age, laid out from the game's own tables.
use crate::{lang::{fixed, raw, tr}, art::*, civs::{self, Picked, Picker}, game::*, hud::*, ui::*, view::portrait};
use macroquad::prelude::*;
use sim::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Thing { Kind(Kind), Tech(usize) }

/// Lines no wider than `w`, except where a single word is: names under the icons stay whole.
fn whole(art: &Art, text: &str, size: f32, w: f32) -> Vec<String> {
    let mut lines = vec![raw("")];
    for word in tr(text).split(' ') {
        let cur = lines.last_mut().unwrap();
        if *cur == raw("") { cur.push_str(word); continue }
        let longer = format!("{cur} {word}");
        if art.width(&longer, size, false) > w { lines.push(raw(word)) } else { *cur = longer }
    }
    lines
}

impl Thing {
    fn age(self) -> usize { match self { Thing::Kind(k) => BASE[k as usize].age as usize, Thing::Tech(i) => TECHS[i].age as usize } }
    fn has(self, civ: usize) -> bool { match self { Thing::Kind(k) => civ_has(civ, k), Thing::Tech(i) => civ_tech(civ, i) } }
    fn name(self, civ: usize) -> String { match self { Thing::Kind(k) => called(civ, k).into(), Thing::Tech(i) => tech_name(civ, i) } }
    fn unique(self, civ: usize) -> bool { match self { Thing::Kind(k) => rare(k) || own_of(civ, k).is_some(), Thing::Tech(i) => i == ELITE || TECHS[i].civs.count_ones() == 1 } }
}

/// Units of one people or a few: those without them need not hear of it.
pub fn rare(k: Kind) -> bool { BASE[k as usize].class & (class::UNIQ | class::LOCAL) != 0 }

struct Node { what: Thing, parent: Option<usize>, lane: usize, depth: usize }
struct Group { head: Option<Kind>, lane: usize, lanes: usize, nodes: std::ops::Range<usize> }
/// `rows` holds the first row of each age, and the number of rows at the end.
struct Layout { nodes: Vec<Node>, groups: Vec<Group>, lanes: usize, rows: [usize; 5] }

/// What an entry hangs from inside its building's group; None is the building itself.
fn parent(civ: usize, i: usize) -> Option<Thing> {
    let t = &TECHS[i];
    if let Some(r) = t.req.filter(|r| TECHS[*r as usize].at == t.at) { return Some(Thing::Tech(r as usize)) }
    if (1..3).contains(&i) { return Some(Thing::Tech(i - 1)) }
    let unit = match t.fx.first() { Some((Who::Player, What::FishPct, _)) => Some(Kind::FishingShip), _ if i == ELITE => Some(CIVS[civ].unique), _ => line(i) };
    unit.filter(|k| trains(t.at).contains(k)).map(Thing::Kind)
}

/// Hangs the children of `under` below it, the first in its own lane and the others to the right. Returns the lanes used.
fn hang(todo: &[(Thing, Option<Thing>)], under: Option<usize>, lane: usize, nodes: &mut Vec<Node>) -> usize {
    let mut used = 0;
    let above = under.map(|u| nodes[u].what);
    for &(what, _) in todo.iter().filter(|x| x.1 == above) {
        let depth = under.filter(|&u| nodes[u].what.age() == what.age()).map_or(0, |u| nodes[u].depth + 1);
        nodes.push(Node { what, parent: under, lane: lane + used, depth });
        used += hang(todo, Some(nodes.len() - 1), lane + used, nodes).max(1);
    }
    used
}

fn layout(civ: usize) -> Layout {
    let (mut nodes, mut groups, mut lanes) = (vec![], vec![], 0);
    let host = |b: &Kind| !trains(*b).is_empty() || TECHS.iter().any(|t| t.at == *b);
    let order = || [Kind::TownCenter].into_iter().chain(MILITARY).chain(ECONOMY.into_iter().rev().filter(|k| *k != Kind::TownCenter));
    for head in order().filter(host).filter(|&b| civ_has(civ, b) || !rare(b)).map(Some).chain([None]) {
        let first = nodes.len();
        let used = match head {
            Some(b) => {
                // Two breeds stand for all: which ones a pasture has depends on the map.
                let units = trains(b).iter().filter(|k| !k.is_livestock() || matches!(k, Kind::Sheep | Kind::Cow)).filter(|&&k| civ_has(civ, k) || !rare(k)).map(|&k| (Thing::Kind(k), None));
                let techs = (0..TECHS.len()).filter(|&i| TECHS[i].at == b && (TECHS[i].civs.count_ones() > 1 && line(i).is_none_or(|k| !rare(k)) || civ_tech(civ, i))).map(|i| (Thing::Tech(i), parent(civ, i)));
                hang(&units.chain(techs).collect::<Vec<_>>(), None, lanes, &mut nodes)
            }
            // Buildings that offer nothing themselves, side by side in each age.
            None => {
                let mut n = [0; 4];
                for k in order().filter(|&b| !host(&b) && (civ_has(civ, b) || !rare(b))) {
                    let what = Thing::Kind(k);
                    nodes.push(Node { what, parent: None, lane: lanes + n[what.age()], depth: 0 });
                    n[what.age()] += 1;
                }
                n.into_iter().max().unwrap()
            }
        };
        groups.push(Group { head, lane: lanes, lanes: used, nodes: first..nodes.len() });
        lanes += used;
    }
    let mut rows = [0; 5];
    for a in 0..4 { rows[a + 1] = rows[a] + nodes.iter().filter(|n| n.what.age() == a).map(|n| n.depth + 1).max().unwrap_or(1) }
    Layout { nodes, groups, lanes, rows }
}

#[derive(Clone, Copy, PartialEq)]
enum State { Plain, Missing, Done, Working(f32), Ready, Locked }

/// A player whose progress may be shown, with the world it is in.
type Known<'a> = Option<(&'a World, u8)>;
/// What an opponent has researched, built or trained is nobody else's business: only `me` and allies are known, unless everything is revealed.
fn known(w: &World, me: u8, reveal: bool, who: Option<u8>) -> Known<'_> { who.filter(|&p| reveal || !w.hostile(me, p)).map(|p| (w, p)) }

/// How far the player is with an entry offered by the building `at`. Without a known player every entry is plain.
fn state(who: Known, civ: usize, what: Thing, at: Option<Kind>) -> State {
    if !what.has(civ) { return State::Missing }
    let Some((w, me)) = who else { return State::Plain };
    let p = &w.players[me as usize];
    let built = |k: Kind| w.count(me, k) > 0;
    let ready = match what {
        Thing::Kind(k) if k.is_building() => { if built(k) { return State::Done } !w.early(me, k) }
        Thing::Kind(k) => !w.early(me, k) && at.is_none_or(built),
        Thing::Tech(i) => {
            if p.done.has(i) { return State::Done }
            if p.pending.has(i) {
                let busy = w.iter().find(|e| e.owner == me && matches!(e.prod.front(), Some(Item::Tech(t)) if *t as usize == i));
                return State::Working(busy.map_or(0.0, |e| e.prog as f32 / (TECHS[i].time * GSEC) as f32));
            }
            w.can_research(me, i) && built(TECHS[i].at)
        }
    };
    if ready { State::Ready } else { State::Locked }
}

/// `me` when the tree is the player's own.
fn tip(who: Known, me: Option<u8>, civ: usize, what: Thing, at: Option<Kind>, st: State) -> Vec<(String, Color)> {
    let own = who.map(|(w, p)| (w, p, &w.players[p as usize]));
    let mine = who.is_some() && who.map(|x| x.1) == me;
    let need = |met: Option<bool>, s: String| (s, match met { Some(true) => GOOD, Some(false) => BAD, None => INK });
    let age = |a: u8| need(own.map(|(_, _, p)| p.age >= a), format!("Needs the {}", AGES[a as usize]));
    let place = |b: Kind| need(own.map(|(w, p, _)| w.count(p, b) > 0), format!("Needs a building: {}", called(civ, b)));
    let secs = |t: i32| (format!("Takes {} seconds", t * GSEC / TICKS_PER_SEC as i32), DIM);
    let mut v;
    match what {
        Thing::Kind(k) => {
            let s = own.map_or_else(|| derive(civ, BASE[k as usize].age, 0, 0).0[k as usize], |(_, _, p)| p.stats[k as usize]);
            v = unit_tip(&s, if k.is_building() { "Build" } else { "Train" });
            v.push(secs(s.time));
            v.push((own_of(civ, k).map_or(counsel(k), |o| o.about).into(), INK));
            if k == Kind::TownCenter { v.push(("You start with one. More can be built from the Castle Age.".into(), DIM)) } else if s.age > 0 { v.push(age(s.age)) }
            if let Some(t) = key(k) { v.push(need(own.map(|(_, _, p)| p.done.has(t)), format!("Needs {}", tech_name(civ, t)))) }
            if let Some(b) = at.filter(|b| *b != k) { v.push(place(b)) }
        }
        Thing::Tech(i) => {
            let t = &TECHS[i];
            v = vec![(tech_name(civ, i), GOLD_C), (cost_text(&own.map_or(t.cost, |(_, _, p)| p.price(i))), INK), secs(t.time), (t.desc.into(), INK)];
            v.extend(crowned(i).map(|c| (c.1.replace("your people's", "this people's"), c.0)));
            if t.age > 0 { v.push(age(t.age)) }
            if i < 3 { v.push(need(own.map(|(w, n, p)| p.age as usize > i || w.age_buildings(n) >= 2), format!("Needs two different {} buildings{}", AGES[i], if i == 2 { "; a castle counts as two" } else { "" }))) }
            if let Some(r) = t.req { v.push(need(own.map(|(_, _, p)| p.done.has(r as usize)), format!("Needs {}", tech_name(civ, r as usize)))) }
            v.push(place(t.at));
        }
    }
    let building = matches!(what, Thing::Kind(k) if k.is_building());
    match st {
        State::Missing => v.push((format!("The {} never get this", CIVS[civ].name), BAD)),
        State::Done => v.push((if !building { "Researched" } else if mine { "You have this" } else { "Your ally has this" }.into(), GOOD)),
        State::Working(k) => v.push((if k > 0.0 { format!("In progress: {:.0}%", k * 100.0) } else { "Waiting in the queue".into() }, GOLD_C)),
        State::Ready if !mine => v.push(("Open to your ally now".into(), GOOD)),
        State::Ready if own.is_some_and(|(_, _, p)| { let cost = match what { Thing::Kind(k) => p.stats[k as usize].cost, Thing::Tech(i) => p.price(i) }; (0..4).any(|r| p.res[r] < cost[r]) }) => v.push(("Available, but you cannot pay for it yet".into(), GOLD_C)),
        State::Ready => v.push((if building { "You can build this now" } else if matches!(what, Thing::Kind(_)) { "You can train this now" } else { "You can research this now" }.into(), GOOD)),
        State::Locked => v.push(("Not available yet".into(), DIM)),
        State::Plain => {}
    }
    if mine && own.is_some_and(|(w, p, _)| at.is_some_and(|b| w.count(p, b) > 0)) { v.push((format!("Click to go to your {}", at.unwrap().name()), DIM)) }
    v
}

const UNIT: Color = Color::new(0.15, 0.22, 0.32, 1.0);
const TECH: Color = Color::new(0.16, 0.25, 0.14, 1.0);
const BUILDING: Color = Color::new(0.32, 0.21, 0.12, 1.0);
const UNIQUE: Color = Color::new(0.33, 0.17, 0.38, 1.0);

/// One framed picture with the mark of its state: a tick, a progress bar, a padlock or a cross.
fn tile(art: &mut Art, r: Rect, spr: Option<Spr>, back: Color, team: Color, st: State, s: f32) {
    let (a, light) = match st { State::Missing => (0.7, 0.62), State::Locked => (0.6, 0.6), _ => (1.0, 1.0) };
    art.rect(r.x, r.y, r.w, r.h, Color { r: back.r * light, g: back.g * light, b: back.b * light, a: 1.0 });
    if let Some(spr) = spr { art.icon(spr, Rect::new(r.x + 3.0 * s, r.y + 3.0 * s, r.w - 6.0 * s, r.h - 6.0 * s), Color { a, ..team }, light) }
    let (w, c) = match st { State::Ready => (3.0, GOLD_C), State::Working(_) => (2.0, GOLD_C), State::Done => (2.0, GOOD), State::Plain => (1.5, DIM), _ => (1.5, Color::new(0.33, 0.30, 0.26, 1.0)) };
    art.frame_rect(r, (w * s).max(1.0), c);
    let k = r.w / 46.0;
    match st {
        State::Missing => for (y0, y1) in [(r.y, r.y + r.h), (r.y + r.h, r.y)] {
            art.line(vec2(r.x, y0), vec2(r.x + r.w, y1), 4.0 * k, BLACK);
            art.line(vec2(r.x, y0), vec2(r.x + r.w, y1), 2.0 * k, BAD);
        },
        State::Done => {
            let b = vec2(r.x + r.w - 17.0 * k, r.y - 1.0 * k);
            art.rect(b.x, b.y, 18.0 * k, 16.0 * k, Color::new(0.05, 0.20, 0.05, 1.0));
            art.line(b + vec2(3.5, 8.0) * k, b + vec2(8.0, 12.5) * k, 2.8 * k, GOOD);
            art.line(b + vec2(7.0, 12.5) * k, b + vec2(15.0, 3.5) * k, 2.8 * k, GOOD);
        }
        State::Working(f) => {
            art.rect(r.x, r.y + r.h - 9.0 * k, r.w, 9.0 * k, BLACK);
            art.rect(r.x + 1.5 * k, r.y + r.h - 7.5 * k, (r.w - 3.0 * k) * f.clamp(0.06, 1.0), 6.0 * k, GOLD_C);
        }
        State::Locked => { let i = art.get("i_lock"); art.icon(i, Rect::new(r.x + r.w - 17.0 * k, r.y - 1.0 * k, 17.0 * k, 20.0 * k), WHITE, 1.0) }
        _ => {}
    }
}

pub enum Pick { Stay, Close, Show(Kind) }

/// `who` is the player of the match it is about, if any; `pick` is the choice of another people, while open.
pub struct Tree { pub civ: usize, pub who: Option<u8>, pub scroll: Vec2, pub drag: Option<(Vec2, Vec2)>, pub pick: Option<Picker> }

impl Tree {
    pub fn new(civ: usize, who: Option<u8>) -> Tree { Tree { civ, who, scroll: Vec2::ZERO, drag: None, pick: None } }
    pub fn of(g: &Game, p: u8) -> Tree { Tree::new(g.w.players[p as usize].civ, Some(p)) }

    /// Fills the window. In a match, `g` tells what the player has.
    pub fn draw(&mut self, ui: &mut Ui, art: &mut Art, g: Option<&Game>) -> Pick {
        if let Some(p) = &mut self.pick {
            match p.draw(ui, art) {
                Picked::No => return Pick::Stay,
                Picked::Cancel => self.pick = None,
                Picked::Civ(c) => *self = Tree::new(c as usize, g.filter(|g| g.mine().civ == c as usize).map(|g| g.me)),
            }
        }
        let (sw, sh, s, civ) = (screen_width(), screen_height(), ui.s, self.civ);
        if g.is_none() { art.equip([civ], &[]) }
        let c = &CIVS[civ];
        let team = TEAM[self.who.or(g.map(|g| g.me)).unwrap_or(0) as usize % 8];
        let who = g.and_then(|g| known(&g.w, g.me, g.watch, self.who));
        let foe = g.is_some_and(|g| self.who.is_some_and(|p| g.w.hostile(g.me, p)));
        let own = who.is_some();
        let mine = own && g.map(|g| g.me) == self.who;
        let l = layout(civ);
        ui.block(Rect::new(0.0, 0.0, sw, sh));

        // ---- What this people is about, in four columns ----
        let (px, bar) = (78.0 * s, 47.0 * s);
        let col = (sw - px - 10.0 * s) / 4.0;
        let (send, against) = if foe { civs::counters(civ, g.unwrap().mine().civ) } else { (vec![], vec![]) };
        let peak = civs::PEAKS[c.peak.min(2) as usize].to_string();
        let parts: [Vec<(String, String)>; 4] = [
            vec![(civs::good_at(civ), c.bonuses.join(". ") + ".")],
            vec![("Special".into(), civs::specials(civ))],
            vec![(peak, c.play.into()), ("Lacks".into(), civs::lacks(civ))],
            if foe { vec![("Against them".into(), against.join(" "))] } else { vec![("For the team".into(), c.team.into())] },
        ];
        // Each line with its height below the last one.
        let brief: Vec<Vec<(f32, String, Color, bool)>> = parts.iter().map(|p| {
            let mut y = 0.0;
            p.iter().enumerate().flat_map(|(i, (label, text))| {
                y += if i > 0 { 5.0 * s } else { 0.0 };
                let mut v = vec![(label, GOLD_C, true)].into_iter().map(|(t, c, b)| { y += 17.0 * s; (y, t.clone(), c, b) }).collect::<Vec<_>>();
                if foe && label == "Against them" { y += 17.0 * s }
                v.extend(wrap(art, text, 14.0 * s, col - 16.0 * s).into_iter().map(|t| { y += 16.0 * s; (y, t, INK, false) }));
                v
            }).collect()
        }).collect();
        let head = bar + brief.iter().map(|b| b.last().unwrap().0).fold(80.0 * s, f32::max) + 8.0 * s;

        // ---- Measures ----
        let (left, foot) = (86.0 * s, 46.0 * s);
        let view = Rect::new(left, head, sw - left, sh - head - foot);
        let (cw, gap, top, rows) = (70.0 * s, 16.0 * s, 100.0 * s, l.rows[4]);
        let ch = ((view.h - top) / rows as f32).clamp(88.0 * s, 112.0 * s);
        let size = vec2(l.lanes as f32 * cw + l.groups.len() as f32 * gap, top + rows as f32 * ch);

        // ---- Scrolling ----
        let most = (size - vec2(view.w, view.h)).max(Vec2::ZERO);
        let wheel = vec2(mouse_wheel().0, mouse_wheel().1).clamp(Vec2::splat(-3.0), Vec2::splat(3.0)) * 40.0 * s;
        // A plain wheel moves along the longer way when everything fits in height.
        self.scroll -= if most.y > 0.0 { wheel } else { vec2(wheel.x + wheel.y, 0.0) };
        let key = |a, b| (is_key_down(b) as i32 - is_key_down(a) as i32) as f32;
        self.scroll += vec2(key(KeyCode::Left, KeyCode::Right), key(KeyCode::Up, KeyCode::Down)) * 1100.0 * s * get_frame_time().min(0.1);
        let track = Rect::new(left, sh - foot, view.w, 12.0 * s);
        let mut picked = false;
        if ui.click && ui.over(view) { self.drag = Some((ui.mouse, self.scroll)) }
        if let Some((from, was)) = self.drag {
            self.scroll = was - (ui.mouse - from);
            if !is_mouse_button_down(MouseButton::Left) { self.drag = None; picked = (ui.mouse - from).length() < 6.0 }
        } else if is_mouse_button_down(MouseButton::Left) && ui.over(track) { self.scroll.x = (ui.mouse.x - track.x) / track.w * size.x - view.w / 2.0 }
        self.scroll = self.scroll.clamp(Vec2::ZERO, most);
        let at = vec2(view.x, view.y) - self.scroll;

        // ---- Ages and groups ----
        art.rect(0.0, 0.0, sw, sh, Color::new(0.075, 0.065, 0.055, 1.0));
        let y_of = |row: usize| at.y + top + row as f32 * ch;
        for a in 0..4 {
            let (y0, y1) = (y_of(l.rows[a]), if a == 3 { sh } else { y_of(l.rows[a + 1]) });
            if a % 2 == 0 { art.rect(view.x, y0, view.w, y1 - y0, Color::new(1.0, 0.9, 0.7, 0.045)) }
            art.rect(view.x, y0, view.w, 1.0, Color { a: 0.35, ..DIM });
        }
        let mut result = Pick::Stay;
        let wire = |on: bool| if on { GOLD_C } else { Color::new(0.56, 0.50, 0.40, 1.0) };
        let width = 2.0 * s;
        for (gi, group) in l.groups.iter().enumerate() {
            let x0 = at.x + group.lane as f32 * cw + (gi as f32 + 0.5) * gap;
            let gw = group.lanes as f32 * cw;
            if x0 > sw || x0 + gw < view.x { continue }
            if gi > 0 { art.rect(x0 - gap / 2.0, view.y, 1.0, view.h, Color { a: 0.5, ..DIM }) }
            let x_of = |lane: usize| x0 + ((lane - group.lane) as f32 + 0.5) * cw;
            let icon = |x: f32, y: f32| Rect::new(x - 23.0 * s, y + 5.0 * s, 46.0 * s, 46.0 * s);
            // An entry with its label; returns where the label ends.
            let mut entry = |what: Thing, x: f32, y: f32, wide: f32, ui: &mut Ui, art: &mut Art| -> f32 {
                let st = state(who, civ, what, group.head);
                let step = matches!(what, Thing::Tech(i) if TECHS[i].icon == "i_upgrade" && (i == ELITE || line(i).is_some()));
                let (spr, kind) = match what {
                    Thing::Kind(Kind::Farm) => (art.get("i_plough"), BUILDING),
                    Thing::Kind(k) if k.is_building() => (art.buildings[civ][&k], BUILDING),
                    Thing::Kind(k) => (portrait(art, sheet(k), k), UNIT),
                    // A step in a unit's line shows the unit.
                    Thing::Tech(i) => (if step { let k = line(i).unwrap_or(c.unique); portrait(art, sheet_at(k, TechSet::default().with(i)), k) } else { art.get(TECHS[i].icon) }, TECH),
                };
                let r = icon(x, y);
                tile(art, r, Some(spr), if what.unique(civ) { UNIQUE } else { kind }, team, st, s);
                if step { let i = art.get("i_upgrade"); art.icon(i, Rect::new(r.x + 1.0 * s, r.y + 23.0 * s, 17.0 * s, 21.0 * s), WHITE, if matches!(st, State::Missing | State::Locked) { 0.6 } else { 1.0 }) }
                if let Thing::Tech(i) = what { crown(art, r, i) }
                let faint = matches!(st, State::Missing | State::Locked);
                let mut ty = r.y + r.h + 12.5 * s;
                let mut lines: Vec<(String, Color)> = whole(art, &what.name(civ), 13.0 * s, wide).into_iter().map(|t| (t, if faint { DIM } else { INK })).collect();
                if let (Thing::Kind(k), Some(_), true) = (what, group.head, group.head.map(Thing::Kind) == Some(what)) {
                    let a = BASE[k as usize].age as usize;
                    if a > 0 && k != Kind::TownCenter { lines.push((AGES[a].into(), DIM)) }
                }
                for (t, c) in lines {
                    // Long words shrink to their lane.
                    let mut z = 13.0 * s;
                    let w = art.width(&t, z, false);
                    if w > wide { z *= wide / w }
                    let w = art.width(&t, z, false);
                    art.text(&t, x - w / 2.0, ty, z, c, false);
                    ty += 12.5 * s;
                }
                let hit = Rect::new(r.x, r.y, r.w, ty - 12.5 * s - r.y);
                if ui.over(view) && ui.over(hit) {
                    art.frame_rect(r, 1.5 * s, WHITE);
                    ui.tip = tip(who, g.map(|g| g.me), civ, what, group.head, st);
                    if let (true, true, Some(b)) = (picked, mine, group.head) { if g.is_some_and(|g| g.w.count(g.me, b) > 0) { result = Pick::Show(b) } }
                }
                ty - 8.0 * s
            };
            let hy = at.y;
            let from = match group.head {
                Some(b) => entry(Thing::Kind(b), x0 + gw / 2.0, hy, gw - 2.0 * s, ui, art),
                None => {
                    let w = art.width("Town and walls", 17.0 * s, true);
                    art.text("Town and walls", x0 + (gw - w) / 2.0, hy + 34.0 * s, 17.0 * s, GOLD_C, true);
                    hy
                }
            };
            let mut ends = vec![];
            for n in &l.nodes[group.nodes.clone()] { ends.push(entry(n.what, x_of(n.lane), y_of(l.rows[n.what.age()] + n.depth), cw - 5.0 * s, ui, art)) }
            if group.head.is_none() { continue }
            // Down from the parent, across in the gap below its row, down the empty lane to the child.
            for n in &l.nodes[group.nodes.clone()] {
                let (px, py, bar) = match n.parent {
                    Some(p) => { let q = &l.nodes[p]; (x_of(q.lane), ends[p - group.nodes.start], y_of(l.rows[q.what.age()] + q.depth) + ch - 4.0 * s) }
                    None => (x0 + gw / 2.0, from, hy + top - 4.0 * s),
                };
                let (x, y) = (x_of(n.lane), y_of(l.rows[n.what.age()] + n.depth) + 5.0 * s);
                let col = wire(state(who, civ, n.what, group.head) == State::Done);
                let bar = bar.max(py);
                art.rect(px - width / 2.0, py, width, bar - py, col);
                art.rect(px.min(x) - width / 2.0, bar - width / 2.0, (px - x).abs() + width, width, col);
                art.rect(x - width / 2.0, bar, width, y - bar, col);
            }
        }
        art.layer();

        // ---- Everything that stays put ----
        let solid = Color::new(0.11, 0.095, 0.08, 1.0);
        art.rect(0.0, head, left, view.h, solid);
        for a in 0..4 {
            let (y0, y1) = (y_of(l.rows[a]), if a == 3 { sh } else { y_of(l.rows[a + 1]) });
            let now = who.is_some_and(|(w, p)| w.players[p as usize].age as usize == a);
            if now { art.rect(0.0, y0, 5.0 * s, y1 - y0, GOLD_C) }
            art.rect(0.0, y0, left, 1.0, Color { a: 0.35, ..DIM });
            for (i, t) in tr(AGES[a]).split(' ').enumerate() { art.text(&raw(t), 11.0 * s, y0 + (26.0 + 18.0 * i as f32) * s, 17.0 * s, if now { GOLD_C } else { INK }, true); }
            if now { art.text("Now", 11.0 * s, y0 + 62.0 * s, 14.0 * s, DIM, false); }
        }
        art.layer();
        art.rect(0.0, 0.0, sw, head, solid);
        art.rect(0.0, head - 1.0, sw, 1.0, DIM);
        art.rect(0.0, sh - foot, sw, foot, solid);
        let close = 84.0 * s;
        if ui.button(art, Rect::new(sw - close - 10.0 * s, 8.0 * s, close, 32.0 * s), "Close", true) { result = Pick::Close }
        // In a match a tab for everyone in it: the player, allies, then opponents.
        let choose = Rect::new(sw - close - 142.0 * s, 8.0 * s, 124.0 * s, 32.0 * s);
        if ui.button(art, choose, "All civilizations", true) { self.pick = Some(Picker::new("Civilizations", civ as u8, false)) }
        if let Some(g) = g {
            let mut all: Vec<u8> = (0..g.w.players.len() as u8).collect();
            all.sort_by_key(|&p| (p != g.me, g.w.hostile(g.me, p), p));
            let w = ((choose.x - 16.0 * s) / all.len() as f32).min(150.0 * s);
            for (i, p) in all.into_iter().enumerate() {
                let (b, theirs) = (Rect::new(10.0 * s + i as f32 * w, 5.0 * s, w - 4.0 * s, 37.0 * s), g.w.players[p as usize].civ);
                if ui.toggle(art, b, "", true, self.who == Some(p)) { *self = Tree::of(g, p) }
                art.rect(b.x, b.y, 5.0 * s, b.h, TEAM[p as usize % 8]);
                let mut name = fixed(&g.name(p));
                while art.width(&name, 14.0 * s, false) > b.w - 14.0 * s { name.pop(); }
                art.text(&name, b.x + 10.0 * s, b.y + 15.0 * s, 14.0 * s, TEAM[p as usize % 8], false);
                art.text(CIVS[theirs].name, b.x + 10.0 * s, b.y + 30.0 * s, 13.0 * s, INK, false);
                let (role, note) = if p == g.me { ("You", "What you have and what comes next") } else if g.w.hostile(g.me, p) { ("Opponent", "What they can develop, not what they have") } else { ("Ally", "What your ally has and what comes next") };
                ui.hint(b, [(format!("{role}: {}, {}", g.name(p), CIVS[theirs].name), GOLD_C), (note.to_string(), INK)]);
            }
        } else {
            let x = 14.0 * s + art.text(c.name, 14.0 * s, 32.0 * s, 25.0 * s, GOLD_C, true) + 14.0 * s;
            art.text("Technology tree", x, 31.0 * s, 17.0 * s, DIM, true);
        }
        art.icon(portrait(art, sheet(c.unique), c.unique), Rect::new(8.0 * s, bar + 2.0 * s, px - 16.0 * s, 74.0 * s), team, 1.0);
        for (i, lines) in brief.iter().enumerate() {
            let x = px + i as f32 * col;
            for (y, t, c, title) in lines { {
                let size = if *title { (16.0 * s).min(16.0 * s * (col - 16.0 * s) / art.width(t, 16.0 * s, true)) } else { 14.0 * s };
                art.text(t, x, bar + y, size, *c, *title);
            } }
        }
        let label = art.width("Against them", 16.0 * s, true) + 10.0 * s;
        for (i, k) in send.into_iter().enumerate() {
            let b = Rect::new(px + 3.0 * col + label + i as f32 * 36.0 * s, bar + 1.0 * s, 32.0 * s, 32.0 * s);
            tile(art, b, Some(portrait(art, sheet(k), k)), UNIT, TEAM[g.unwrap().me as usize % 8], State::Plain, s);
            ui.hint(b, [(format!("{} against the {}", k.name(), c.unique.name()), GOLD_C), (counsel(k).to_string(), INK)]);
        }

        art.rect(track.x, track.y, track.w, track.h, Color::new(0.04, 0.035, 0.03, 1.0));
        if most.x > 0.0 { art.rect(track.x + track.w * self.scroll.x / size.x, track.y + 2.0 * s, track.w * view.w / size.x, track.h - 4.0 * s, GOLD_C) }
        if most.y > 0.0 { art.rect(sw - 8.0 * s, head + view.h * self.scroll.y / size.y, 5.0 * s, view.h * view.h / size.y, GOLD_C) }
        let mut key = vec![("Unit", UNIT, State::Plain), ("Technology", TECH, State::Plain), ("Building", BUILDING, State::Plain), ("Unique", UNIQUE, State::Plain), ("Never available", UNIT, State::Missing)];
        if own { key.extend([("Done", TECH, State::Done), ("In progress", TECH, State::Working(0.5)), ("Available now", TECH, State::Ready), ("Locked", TECH, State::Locked)]) }
        let (mut x, y) = (14.0 * s, sh - 28.0 * s);
        for (t, back, st) in key {
            tile(art, Rect::new(x, y, 22.0 * s, 22.0 * s), None, back, team, st, s * 0.7);
            x += 28.0 * s;
            x += art.text(t, x, y + 16.0 * s, 14.0 * s, INK, false) + 16.0 * s;
        }
        let t = if foe { "This is what they can develop, not what they have" } else { "Scroll with the wheel, by dragging or with the arrow keys" };
        let w = art.width(t, 14.0 * s, false);
        if x + w < sw - 12.0 * s { art.text(t, sw - w - 12.0 * s, y + 16.0 * s, 14.0 * s, DIM, false); }
        result
    }
}

#[test]
fn every_people_has_a_whole_tree() {
    for civ in 0..CIVS.len() {
        let l = layout(civ);
        // Everything it can have is there once, and nothing that belongs to another people alone.
        let times = |t: Thing| l.nodes.iter().filter(|n| n.what == t).count() + l.groups.iter().filter(|g| g.head.map(Thing::Kind) == Some(t)).count();
        // A camp comes to those who lost their town; nobody orders one. Of the animals two stand for all.
        for t in ALL.into_iter().filter(|k| !matches!(k, Kind::Camp | Kind::King) && (k.beast().is_none() || matches!(k, Kind::Sheep | Kind::Cow))).map(Thing::Kind).chain((0..TECHS.len()).map(Thing::Tech)) {
            let n = times(t);
            let hidden = t.unique(civ) || matches!(t, Thing::Tech(i) if line(i).is_some_and(rare));
            // A stronghold trains what the castle does.
            let places = match t { Thing::Kind(k) => ALL.into_iter().filter(|b| *b != Kind::Camp && civ_has(civ, *b) && trains(*b).contains(&k)).count().max(1), _ => 1 };
            assert!(if t.has(civ) { n == places } else { n == !hidden as usize }, "{t:?} shown {n} times for {}", CIVS[civ].name);
        }
        let place = |n: &Node| (n.lane, l.rows[n.what.age()] + n.depth);
        for (i, n) in l.nodes.iter().enumerate() {
            assert!(l.nodes[..i].iter().all(|m| place(m) != place(n)), "{:?} covers another entry", n.what);
            let Some(p) = n.parent.map(|p| &l.nodes[p]) else { continue };
            assert!(place(p).1 < place(n).1, "{:?} stands above {:?}", n.what, p.what);
            assert!(p.what.has(civ) || !n.what.has(civ), "{} get {:?} without {:?}", CIVS[civ].name, n.what, p.what);
            // The line to it runs down a lane that is empty on the way.
            assert!(l.nodes.iter().all(|m| m.lane != n.lane || place(m).1 >= place(n).1 || place(m).1 <= place(p).1), "the line to {:?} is blocked", n.what);
        }
    }
}

#[test]
fn opponents_show_only_what_is_possible() {
    let seat = |team| Seat { civ: 0, team, ai: 0, boost: 0 };
    let mut w = World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 1, pop: 200, seats: vec![seat(0), seat(0), seat(1)] });
    // Everybody is ahead of where they began, on the same civilization as the one looking.
    for p in &mut w.players { (p.age, p.done, p.pending) = (3, 0b1111.into(), (1 << 5).into()) }
    let all: Vec<Thing> = ALL.into_iter().filter(|k| !matches!(k, Kind::Camp | Kind::King)).map(Thing::Kind).chain((0..TECHS.len()).map(Thing::Tech)).collect();
    let foe = known(&w, 0, false, Some(2));
    assert!(foe.is_none());
    for &t in &all {
        let st = state(foe, 0, t, None);
        assert!(st == State::Plain || st == State::Missing && !t.has(0), "{t:?}");
        assert_eq!(tip(foe, Some(0), 0, t, None, st), tip(None, None, 0, t, None, st), "{t:?} says more than the tables do");
    }
    for p in [0, 1] { assert!(state(known(&w, 0, false, Some(p)), 0, Thing::Tech(3), None) == State::Done) }
    assert!(known(&w, 0, true, Some(2)).is_some() && known(&w, 0, false, None).is_none());
}
