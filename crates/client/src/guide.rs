//! The first match, step by step. Every step sees for itself when it is done, and points at the next thing to click.
use crate::{art::*, game::*, ui::*, Config};
use macroquad::prelude::*;
use sim::*;
use std::collections::HashSet;

/// What a step points at.
pub enum Spot {
    Nothing,
    /// A place on the map, in tiles.
    Place(Vec2),
    /// A command button by its name in `keys`, or the next age.
    Button(&'static str),
}
pub const AGE_UP: &str = "age";

struct Step { title: &'static str, text: &'static str, done: fn(&Now, i32) -> bool, spot: fn(&Now) -> Spot }

/// What the steps look at.
pub struct Now<'a> { w: &'a World, me: u8, sel: &'a HashSet<u32>, page: Page, placing: bool }
impl<'a> Now<'a> { pub fn of(g: &'a Game) -> Now<'a> { Now { w: &g.w, me: g.me, sel: &g.sel, page: g.page, placing: g.placing.is_some() } } }

const STEPS: [Step; 11] = [
    Step { title: "Your villagers", text: "Villagers gather, build and repair: everything begins with them. Hold the left mouse button and draw a box around them.",
        done: |g, _| picked(g, Kind::Villager), spot: |g| own(g, Kind::Villager) },
    Step { title: "Food", text: "Now right-click the berry bushes. Your villagers pick them and carry the food to the nearest drop-off by themselves. Sheep are food as well.",
        done: |g, _| work(g, |r| r == R_BERRY) > 0, spot: |g| near(g, R_BERRY) },
    Step { title: "More villagers", text: "Click the town center and train villagers, three at least. Hold Shift for five at once. Never let it stand idle in the first minutes.",
        done: |g, had| g.w.iter().filter(|e| e.owner == g.me).map(|e| if e.kind == Kind::Villager { 1 } else { e.prod.iter().filter(|i| **i == Item::Unit(Kind::Villager)).count() as i32 }).sum::<i32>() >= had + 3,
        spot: |g| if picked(g, Kind::TownCenter) { Spot::Button("cmd:Villager") } else { own(g, Kind::TownCenter) } },
    Step { title: "Wood", text: "Select two or three villagers and right-click a tree. Houses, farms and ships all take wood.",
        done: |g, _| work(g, |r| r == R_TREE) > 1, spot: |g| near(g, R_TREE) },
    Step { title: "Houses", text: "Everybody needs a roof. The number beside the heads above shows your people and how many have room. Select a villager and build a house.",
        done: |g, _| built(g, Kind::House), spot: |g| site(g, Page::Economy, "cmd:House") },
    Step { title: "Look around", text: "Find out where things are. Select your scout and right-click far away, also on the small map. Hold Shift to give it several places in a row.",
        done: |g, _| g.w.iter().any(|e| e.owner == g.me && e.kind == Kind::Scout && matches!(e.order, Order::Go { gx, gy, .. } if dist(gx - e.x, gy - e.y) > 8 * FP)),
        spot: |g| if picked(g, Kind::Scout) { Spot::Nothing } else { own(g, Kind::Scout) } },
    Step { title: "Barracks", text: "Soldiers need a place to train. Select a villager, open the military buildings and place a barracks.",
        done: |g, _| built(g, Kind::Barracks), spot: |g| site(g, Page::Military, "cmd:Barracks") },
    Step { title: "Soldiers", text: "Once the barracks stands, click it and train three militia. Right-click the ground to choose where they gather.",
        done: |g, _| troops(g).count() >= 3, spot: |g| if picked(g, Kind::Barracks) { Spot::Button("cmd:Militia") } else { own(g, Kind::Barracks) } },
    Step { title: "The Feudal Age", text: "A new age brings archers, riders and better tools. It takes two different buildings of this age, so add a lumber camp beside the trees. With 500 food, click the town center and its golden button.",
        done: |g, _| g.w.players[g.me as usize].age > 0, spot: |g| if g.w.age_buildings(g.me) < 2 && !built(g, Kind::LumberCamp) { site(g, Page::Economy, "cmd:Lumber Camp") } else if picked(g, Kind::TownCenter) { Spot::Button(AGE_UP) } else { own(g, Kind::TownCenter) } },
    Step { title: "Attack", text: "The ring on the small map shows where your opponent lives. Bring ten soldiers or more, select them and right-click an enemy. Spears beat horses, horses beat archers, archers beat soldiers on foot.",
        done: |g, _| g.w.players[g.me as usize].killed > 0 || troops(g).any(|e| e.anim == Anim::Fight), spot: |g| foe(g) },
    Step { title: "Well done", text: "That is how every match goes: gather, grow, scout, fight. Go on and take the enemy town. The technology tree above shows what comes next, and the menu has challenges to practise.",
        done: |_, _| false, spot: |_| Spot::Nothing },
];

pub struct Guide { at: usize, had: i32, passed: Option<f64> }

fn tile(e: &Ent) -> Vec2 { vec2(e.x as f32, e.y as f32) / FP as f32 }
fn picked(g: &Now, k: Kind) -> bool { g.sel.iter().filter_map(|i| g.w.get(*i)).any(|e| e.owner == g.me && e.kind == k) }
fn built(g: &Now, k: Kind) -> bool { g.w.iter().any(|e| e.owner == g.me && e.kind == k) }
fn troops<'a>(g: &'a Now<'_>) -> impl Iterator<Item = &'a Ent> { g.w.iter().filter(|e| e.owner == g.me && e.kind.is_military() && e.kind != Kind::Scout) }
/// Villagers gathering something, also while they carry it home.
fn work(g: &Now, what: fn(u8) -> bool) -> usize { g.w.iter().filter(|e| e.owner == g.me && e.kind == Kind::Villager && [Some(e.order), e.job].into_iter().flatten().any(|o| matches!(o, Order::Gather { r, .. } if what(r)) || what(R_BERRY) && matches!(o, Order::Butcher(_) | Order::Farm(_)))).count() }
fn home(g: &Now) -> Vec2 { g.w.iter().find(|e| e.owner == g.me && e.kind == Kind::TownCenter).map_or(Vec2::ZERO, tile) }
fn own(g: &Now, k: Kind) -> Spot {
    let h = home(g);
    g.w.iter().filter(|e| e.owner == g.me && e.kind == k && e.inside == 0).min_by(|a, b| tile(a).distance(h).total_cmp(&tile(b).distance(h))).map_or(Spot::Nothing, |e| Spot::Place(tile(e)))
}
fn near(g: &Now, r: u8) -> Spot {
    let h = home(g);
    (0..g.w.map.res.len()).filter(|&t| g.w.map.res[t] == r).map(|t| { let (x, y) = g.w.map.xy(t); vec2(x as f32 + 0.5, y as f32 + 0.5) }).min_by(|a, b| a.distance(h).total_cmp(&b.distance(h))).map_or(Spot::Nothing, Spot::Place)
}
fn foe(g: &Now) -> Spot { g.w.iter().filter(|e| g.w.hostile(e.owner, g.me) && e.owner != sim::world::NOBODY && e.kind.is_building()).max_by_key(|e| e.kind == Kind::TownCenter).map_or(Spot::Nothing, |e| Spot::Place(tile(e))) }
/// The way to a building that is to be placed.
fn site(g: &Now, page: Page, name: &'static str) -> Spot {
    if g.placing { Spot::Nothing } else if !picked(g, Kind::Villager) { own(g, Kind::Villager) } else if g.page == page { Spot::Button(name) } else if g.page != Page::Main { Spot::Button("cmd:back") } else { Spot::Button(if page == Page::Economy { "cmd:economy" } else { "cmd:military" }) }
}

/// A small standard match against an easy computer player.
pub fn setup() -> Setup { Setup { map: MapKind::Plains, size: Size::Small, rules: Default::default(), seed: 11, pop: 200, seats: (0..2).map(|i| Seat { civ: i, team: i, ai: i, boost: 0 }).collect() } }

impl Guide {
    pub fn new(w: &World) -> Guide { Guide { at: 0, had: w.iter().filter(|e| e.owner == 0 && e.kind == Kind::Villager).count() as i32, passed: None } }
    pub fn spot(&self, g: &Game) -> Spot { if self.passed.is_some() { Spot::Nothing } else { (STEPS[self.at].spot)(&Now::of(g)) } }
    fn next(&mut self, g: &Game) {
        if self.passed.is_none() && (STEPS[self.at].done)(&Now::of(g), self.had) { self.passed = Some(get_time()) }
        // Long enough to see that it worked.
        if self.passed.is_some_and(|t| get_time() - t > 1.2) { (self.at, self.passed) = (self.at + 1, None) }
    }
    /// For pictures.
    pub fn jump(&mut self, to: usize) { self.at = to.min(STEPS.len() - 1) }
}

/// The names of the steps, for the menu.
pub fn titles() -> impl Iterator<Item = &'static str> { STEPS[..STEPS.len() - 1].iter().map(|s| s.title) }

/// Shows on the ground where to look, or at the edge of the picture which way.
pub fn point(art: &mut Art, g: &Game, at: Vec2, s: f32) {
    let p = g.view.cam.project(&g.w.map, at.x, at.y);
    let inner = Rect::new(60.0 * s, 90.0 * s, screen_width() - 120.0 * s, screen_height() - 320.0 * s);
    let q = p.clamp(vec2(inner.x, inner.y), vec2(inner.x + inner.w, inner.y + inner.h));
    let bob = (get_time() * 5.0).sin() as f32 * 5.0 * s;
    let (tip, d) = if q == p {
        for (w, c) in [(6.0, Color::new(0.0, 0.0, 0.0, 0.45)), (3.0, GOLD_C)] { art.ring(p, 34.0 * g.view.cam.zoom.max(0.6) + bob * 0.5, w, c) }
        (p - vec2(0.0, 46.0 * g.view.cam.zoom.max(0.6) - bob), vec2(0.0, 1.0))
    } else { let d = (p - q).normalize(); (q + d * bob, d) };
    for (k, c) in [(1.3, BLACK), (1.0, GOLD_C)] {
        let (side, o) = (d.perp() * 15.0 * s * k, tip + d * (k - 1.0) * 14.0 * s);
        art.poly([o, o - d * 20.0 * s * k + side, o - d * 20.0 * s * k, o - d * 20.0 * s * k - side], c);
        art.line(o - d * 18.0 * s * k, o - d * (40.0 * s + (k - 1.0) * 30.0 * s), 11.0 * s * k, c);
    }
}

/// The panel in the upper right corner.
pub fn panel(g: &mut Game, ui: &mut Ui, art: &mut Art, cfg: &mut Config, top: f32) {
    let Some(mut u) = g.guide.take() else { return };
    u.next(g);
    let (s, step, last) = (ui.s, &STEPS[u.at], u.at + 1 == STEPS.len());
    if last && !cfg.guided { cfg.guided = true; cfg.save() }
    let w = 350.0 * s;
    let lines = wrap(art, step.text, 16.0 * s, w - 28.0 * s);
    let r = Rect::new(screen_width() - w - 8.0 * s, top + 8.0 * s, w, (98.0 + 20.0 * lines.len() as f32) * s);
    ui.panel(art, r);
    art.text(step.title, r.x + 14.0 * s, r.y + 28.0 * s, 21.0 * s, GOLD_C, true);
    if !last { let t = format!("{} of {}", u.at + 1, STEPS.len() - 1); let tw = art.width(&t, 15.0 * s, false); art.text(&t, r.x + w - 14.0 * s - tw, r.y + 27.0 * s, 15.0 * s, DIM, false); }
    for (i, l) in lines.iter().enumerate() { art.text(l, r.x + 14.0 * s, r.y + (52.0 + 20.0 * i as f32) * s, 16.0 * s, if u.passed.is_some() { DIM } else { INK }, false); }
    let b = |i: f32, n: f32| Rect::new(r.x + (14.0 + i * 109.0) * s, r.y + r.h - 42.0 * s, (109.0 * n - 6.0) * s, 30.0 * s);
    if last {
        if ui.toggle(art, b(0.0, 3.0), "Play on without the guide", true, true) { return }
    } else if u.passed.is_some() {
        crate::learn::tick(art, vec2(r.x + 16.0 * s, r.y + r.h - 38.0 * s), 22.0 * s, GOOD);
        art.text("Done!", r.x + 48.0 * s, r.y + r.h - 20.0 * s, 20.0 * s, GOOD, true);
    } else {
        let place = match u.spot(g) { Spot::Place(p) => Some(p), _ => None };
        if ui.button(art, b(0.0, 1.0), "Show me", place.is_some()) { if let Some(p) = place { g.focus(p.x, p.y) } }
        if ui.button(art, b(1.0, 1.0), "Next step", true) { (u.at, u.passed) = (u.at + 1, None) }
        let e = b(2.0, 1.0);
        ui.hint(e, [("The match goes on without the guide".to_string(), GOLD_C), ("You find it again in the menu under Learn to play".to_string(), INK)]);
        if ui.button(art, e, "End guide", true) { return }
    }
    g.guide = Some(u);
}

/// Plays the guided match as the guide says, with the commands a player would give.
#[test]
fn every_step_sees_that_it_is_done() {
    let mut w = World::new(&setup());
    let had = Guide::new(&w).had;
    let mut sel = HashSet::new();
    let ids = |w: &World, k: Kind| w.iter().filter(|e| e.owner == 0 && e.kind == k).map(|e| e.id).collect::<Vec<_>>();
    let men = ids(&w, Kind::Villager);
    let order = |ids: &[u32], act| (0, Command::Order { ids: ids.to_vec(), act, queued: false });
    for (i, step) in STEPS[..STEPS.len() - 1].iter().enumerate() {
        let now = Now { w: &w, me: 0, sel: &sel, page: Page::Main, placing: false };
        assert!(!(step.done)(&now, had), "{} is done before it began", step.title);
        assert!(!matches!((step.spot)(&now), Spot::Nothing), "{} points at nothing", step.title);
        let near = |r| match near(&now, r) { Spot::Place(p) => Act::Gather(w.map.idx(p.x as i32, p.y as i32) as u32), _ => unreachable!() };
        let tc = ids(&w, Kind::TownCenter)[0];
        let foe = w.iter().find(|e| e.owner == 1 && e.kind == Kind::TownCenter).map(|e| (e.id, e.x, e.y)).unwrap();
        // Room for a building, near the town.
        let site = |k: Kind| { let h = home(&now); let (x, y) = (-12..12).flat_map(|y| (-12..12).map(move |x| (h.x as i32 + x, h.y as i32 + y))).find(|p| w.can_place(0, k, p.0, p.1)).unwrap(); Command::Place { ids: men.clone(), kind: k, x, y, queued: false } };
        let cmds: Vec<(u8, Command)> = match i {
            0 => { sel.extend(&men); vec![] }
            1 => vec![order(&men, near(R_BERRY))],
            2 => vec![(0, Command::Train { at: tc, kind: Kind::Villager, n: 3 })],
            3 => vec![order(&men[..2], near(R_TREE))],
            4 => vec![(0, site(Kind::House))],
            5 => vec![order(&ids(&w, Kind::Scout), Act::Move { x: foe.1 + 6 * FP, y: foe.2, fx: 0, fy: 0, attack: false, width: 0 })],
            6 => vec![(0, site(Kind::Barracks))],
            7 => { for j in 0..3 { w.add_unit(0, Kind::Militia, foe.1 + (4 + j) * FP, foe.2 + 4 * FP); } vec![] }
            8 => { w.players[0].age = 1; vec![] }
            _ => vec![order(&ids(&w, Kind::Militia), Act::Target(foe.0))],
        };
        if i == 4 || i == 6 { w.players[0].res = [900; 4] }
        w.step(&cmds);
        for _ in 0..400 { if (step.done)(&Now { w: &w, me: 0, sel: &sel, page: Page::Main, placing: false }, had) { break } w.step(&[]) }
        assert!((step.done)(&Now { w: &w, me: 0, sel: &sel, page: Page::Main, placing: false }, had), "{} is never done", step.title);
    }
}
