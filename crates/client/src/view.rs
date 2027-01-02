//! Draws the world: ground, sprites, effects. Reads the simulation and never changes it.
use crate::{relief::Relief, art::*, fire, hues, fray::{self, Matter, Sort}, orders, motion::*, town::{self, Part, RAY, UP}, walls::{self, Ground, Walls}, water};
use macroquad::{models::Vertex, prelude::*};
use sim::*;
use std::collections::{HashMap, HashSet};

/// Size of a tile on screen at zoom 1, and pixels per step of ground height.
pub const TW: f32 = 96.0;
pub const TH: f32 = 48.0;
pub const RISE: f32 = 4.0;
/// Atlas pixels per tile of width.
pub const ART: f32 = 128.0;
/// In tiles: where the shadow of something one atlas pixel tall falls, and the direction across it.
pub const SUN: Vec2 = vec2(RAY.x / UP, RAY.y / UP);
pub const ACROSS: Vec2 = vec2(0.3889 / 0.8382 / 90.51, 0.7425 / 0.8382 / 90.51);

/// Zoom at the start of a match: a town with its fields fits on the screen.
pub const ZOOM: f32 = 0.58;
/// Seconds a floating label stays.
pub const FLOAT: f64 = 1.2;

pub struct Camera {
    pub x: f32, pub y: f32, pub zoom: f32,
    /// Ground height at tile corners as drawn: the map's own, levelled under buildings.
    ground: Vec<f32>,
    /// Middle of the window. Asking for its size takes a lock, too slow for every point of every frame.
    mid: Vec2,
}

fn middle() -> Vec2 { vec2(screen_width(), screen_height()) / 2.0 }

impl Camera {
    /// Tile coordinates to screen.
    pub fn project(&self, m: &Map, x: f32, y: f32) -> Vec2 { self.flat(x, y) - vec2(0.0, self.height(m, x, y) * RISE * self.zoom) }
    /// The same as if there were no hills.
    pub fn flat(&self, x: f32, y: f32) -> Vec2 {
        let (dx, dy) = (x - self.x, y - self.y);
        vec2((dx - dy) * TW / 2.0 * self.zoom + self.mid.x, (dx + dy) * TH / 2.0 * self.zoom + self.mid.y)
    }
    pub fn unflat(&self, s: Vec2) -> Vec2 {
        let a = (s.x - self.mid.x) / (TW / 2.0 * self.zoom);
        let b = (s.y - self.mid.y) / (TH / 2.0 * self.zoom);
        vec2((a + b) / 2.0 + self.x, (b - a) / 2.0 + self.y)
    }
    /// Screen to tile coordinates, allowing for hills.
    pub fn pick(&self, m: &Map, s: Vec2) -> Vec2 {
        let mut p = self.unflat(s);
        for _ in 0..14 { p = self.unflat(s + vec2(0.0, self.height(m, p.x, p.y) * RISE * self.zoom)) }
        let lim = m.n as f32 - 0.01;
        vec2(p.x.clamp(0.0, lim), p.y.clamp(0.0, lim))
    }
    pub fn height(&self, m: &Map, x: f32, y: f32) -> f32 {
        let n = m.n as f32;
        let (x, y) = (x.clamp(0.0, n - 0.001), y.clamp(0.0, n - 0.001));
        let (ix, iy, w) = (x as usize, y as usize, m.n as usize + 1);
        let (fx, fy) = (x.fract(), y.fract());
        let h = |x: usize, y: usize| self.ground[y * w + x];
        (h(ix, iy) * (1.0 - fx) + h(ix + 1, iy) * fx) * (1.0 - fy) + (h(ix, iy + 1) * (1.0 - fx) + h(ix + 1, iy + 1) * fx) * fy
    }
}

/// What is left of the dead: a unit falls (`fall`: its sheet and direction), a `ship` sinks (its kind and direction), a building becomes `rubble` of its size.
/// `push` is how far, in tiles, the last blow throws the fallen.
pub struct Body { spr: Spr, x: f32, y: f32, ship: Option<(Kind, &'static str, i32)>, team: Color, born: f64, until: f64, rubble: f32, fall: Option<(&'static str, i32)>, push: Vec2, charge: bool }
/// A shot in the air: its place and direction on screen, the ground under it and its shadow in tiles, and how many tiles up it is.
struct Flight { at: Vec2, way: Vec2, over: Vec2, shade: Vec2, high: f32 }
impl Body {
    /// Its place decides its details; its index would change whenever an older body disappears.
    fn seed(&self) -> u32 { (self.x * 64.0) as u32 ^ (self.y * 911.0) as u32 }
    /// How a fallen unit is seen: picture, place and size. The blow carries it off its feet while it drops.
    fn lying(&self, art: &Art, name: &str, dir: i32, now: f64) -> (Spr, Vec2, f32) {
        let (u, age) = (&art.units[name], (now - self.born) as f32);
        // Livestock and game are gone when they are eaten up: their bones stay for a while.
        if u.len(Clip::Carcass) > 1 { return (u.at(dir, Clip::Carcass, 99), vec2(self.x, self.y), u.scale) }
        (u.at(dir, Clip::Die, (age / 0.05) as usize), vec2(self.x, self.y) + self.push * (1.0 - (1.0 - (age / 0.5).min(1.0)).powi(2)), u.scale)
    }
}
/// An animal falls over to one side; it is drawn where the simulation has it, among those who cut it up.
fn centred(art: &Art, spr: Spr, p: Vec2, scale: f32) -> Vec2 { let c = art.bounds(spr, p, scale, false).center(); vec2(2.0 * p.x - c.x, p.y.min(2.0 * p.y - c.y)) }
/// The way someone faces as he falls: a step round towards the blow if he drops on his back, away from it if on his face.
fn topple(sheet: &str, dir: i32, push: Vec2) -> i32 {
    // Horses do not turn, they go down where they stand.
    let sheet = sheet.trim_start_matches("elite_");
    let on_face = matches!(sheet, "militia" | "man_at_arms" | "long_swordsman" | "berserk" | "axe_thrower" | "skirmisher" | "villager_f" | "captive_f" | "eagle_warrior");
    if push == Vec2::ZERO || !(on_face || matches!(sheet, "champion" | "spearman" | "pikeman" | "halberdier" | "archer" | "crossbowman" | "arbalester" | "longbowman" | "samurai" | "repeater" | "monk" | "villager_m" | "captive_m" | "hand_cannoneer")) { return dir }
    let to = if on_face { push } else { -push } * 1024.0;
    let want = (bearing((to.x as i32, to.y as i32)) / std::f32::consts::FRAC_PI_8).round() as i32;
    (dir + ((want - dir + 8).rem_euclid(16) - 8).clamp(-2, 2)) & 15
}
/// Seconds that the mark of an order stays.
const PING: f32 = 1.4;
pub struct Float { pub text: String, pub x: f32, pub y: f32, pub born: f64, pub color: Color }
/// Where an order landed; one with an icon stays longer and says what the units will do there.
pub struct Ping { pub x: f32, pub y: f32, pub born: f64, pub color: Color, pub icon: Option<&'static str>, pub size: f32 }

pub struct View {
    pub cam: Camera,
    weights: Texture2D,
    /// Forest floor, meadow, paving and shade.
    extra: Texture2D,
    /// Meadow strength per tile, and the plant or stone that decorates it.
    meadow: Vec<u8>,
    /// Dirt, sand and water with softened borders, so that shores curve instead of stepping along the tiles.
    soft: Vec<u8>,
    deco: Vec<Option<Deco>>,
    fog_tex: Texture2D,
    /// Eased brightness per tile.
    fog: Vec<f32>,
    pixels: Vec<u8>,
    weights_at: u32,
    weights_due: f64,
    /// Food last seen on each farm, and when it was last sown.
    fields: HashMap<u32, (i32, f64)>,
    pub motion: Motion,
    /// Units already painted this frame, for the silhouettes of those behind buildings.
    painted: Vec<(Rect, Spr, Color)>,
    /// Tiles under paving, where nothing grows.
    paved: Vec<bool>,
    wakes: water::Wakes,
    pub fray: fray::Fray,
    pub bodies: Vec<Body>,
    pub floats: Vec<Float>,
    pub pings: Vec<Ping>,
    list: Vec<(i32, Thing)>,
    walls: Walls,
    relief: Relief,
    /// Screen boxes of this frame's entities, front to back order last.
    pub boxes: Vec<(Rect, u32)>,
    pub borders: bool,
    /// Whether heavy blows shake the view, and when health bars show.
    pub shakes: bool,
    pub bars: crate::settings::Bars,
    /// Trees at half their height, so that nothing hides behind them.
    pub small_trees: bool,
    /// Rings as far as buildings shoot.
    pub ranges: bool,
    /// Whether snow falls where it lies.
    pub snowing: bool,
    pub time: f64,
}

#[derive(Clone, Copy, PartialEq)]
enum Thing { Ent(u32), Grazing(u32, u8), Fence(u32), Wall(usize), Res(usize), Body(usize), Deco(usize), Crop(u32, u8), Prop(u32, u8), Tuft(u32, u8), Spent(usize), Rock(usize), Relic(usize), Monument }

/// Decoration only: never blocks, never simulated. `fine` pieces are left out when zoomed out or in light graphics.
#[derive(Clone, Copy)]
struct Deco { name: &'static str, dx: f32, dy: f32, k: f32, fine: bool, light: f32 }

/// Smooth noise from 0 to 1 with features about `size` tiles wide.
pub fn noise(x: f32, y: f32, size: f32, seed: u32) -> f32 {
    let (x, y) = (x / size, y / size);
    let (ix, iy) = (x.floor(), y.floor());
    let at = |a: f32, b: f32| scatter(a as i32, b as i32, seed) as f32 / 4095.0;
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (s(x - ix), s(y - iy));
    (at(ix, iy) * (1.0 - u) + at(ix + 1.0, iy) * u) * (1.0 - v) + (at(ix, iy + 1.0) * (1.0 - u) + at(ix + 1.0, iy + 1.0) * u) * v
}
/// A repeatable random number below 4096 for a tile.
fn scatter(x: i32, y: i32, seed: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ seed.wrapping_mul(0xC2B2_AE3D);
    h = (h ^ h >> 15).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ h >> 12).wrapping_mul(0x297A_2D39);
    (h ^ h >> 15) & 4095
}

/// Fog, snow, dry country and jungle by tile, the last three with soft borders.
fn weather(m: &Map) -> Vec<u8> {
    let mut out = vec![0; m.terrain.len() * 4];
    for (t, px) in out.chunks_exact_mut(4).enumerate() {
        let ((x, y), mut n) = (m.xy(t), 0);
        let mut sum = [0u32; 4];
        for (a, b) in (-2..=2).flat_map(|b| (-2..=2).map(move |a| (a, b))) { if m.inside(x + a, y + b) { sum[m.climate[m.idx(x + a, y + b)] as usize] += 255; n += 1 } }
        for c in [SNOW, DRY, LUSH] { px[c as usize] = (sum[c as usize] / n) as u8 }
    }
    out
}

/// What grows on a tile: every climate has a common wood, and patches of another.
fn tree(art: &Art, m: &Map, x: i32, y: i32) -> Spr {
    let kinds = &art.woods[m.climate[m.idx(x, y)] as usize][(noise(x as f32, y as f32, 11.0, 71) > 0.60) as usize];
    kinds[(x as usize * 7349 ^ y as usize * 9151) % 997 % kinds.len()]
}

/// The map's heights with a flat place under each plot (first tile and size) and a bank around it. Only drawn, never simulated.
fn level(m: &Map, plots: &[(i32, i32, i32)]) -> Vec<f32> {
    let w = m.n + 1;
    let mut out: Vec<f32> = m.height.iter().map(|h| *h as f32).collect();
    for &(x0, y0, s) in plots {
        let at = |x: i32, y: i32| (y.clamp(0, m.n) * w + x.clamp(0, m.n)) as usize;
        let mean = (0..=s).flat_map(|b| (0..=s).map(move |a| (a, b))).map(|(a, b)| m.height[at(x0 + a, y0 + b)] as f32).sum::<f32>() / ((s + 1) * (s + 1)) as f32;
        for (a, b) in (-1..=s + 1).flat_map(|b| (-1..=s + 1).map(move |a| (a, b))) {
            if x0 + a < 0 || y0 + b < 0 || x0 + a > m.n || y0 + b > m.n { continue }
            let h = &mut out[at(x0 + a, y0 + b)];
            *h += (mean - *h) * if a < 0 || b < 0 || a > s || b > s { 0.5 } else { 1.0 };
        }
    }
    out
}

fn soften(m: &Map) -> Vec<u8> {
    let raw: Vec<[i32; 3]> = m.terrain.iter().map(|t| match *t { DIRT => [215, 0, 0], SAND => [0, 255, 0], WATER => [0, 40, 255], SHALLOW => [0, 150, 128], _ => [0; 3] }).collect();
    // Water deepens over the first tiles from the shore.
    let depth = |x: i32, y: i32| (1..5).find(|r| (-r..=*r).any(|k| [(k, -r), (k, *r), (-r, k), (*r, k)].iter().any(|(a, b)| m.inside(x + a, y + b) && m.terrain[m.idx(x + a, y + b)] != WATER))).unwrap_or(5);
    let raw: Vec<[i32; 3]> = raw.into_iter().enumerate().map(|(t, c)| if m.terrain[t] == WATER { let (x, y) = m.xy(t); [0, c[1], [130, 165, 200, 230, 255][depth(x, y) as usize - 1]] } else { c }).collect();
    (0..raw.len()).flat_map(|t| {
        let (x, y) = m.xy(t);
        let (mut sum, mut n) = ([0; 3], 0);
        for (a, b) in (-1..=1).flat_map(|b| (-1..=1).map(move |a| (a, b))) {
            if !m.inside(x + a, y + b) { continue }
            let k = [4, 2, 1][(a.abs() + b.abs()) as usize];
            n += k;
            for c in 0..3 { sum[c] += raw[m.idx(x + a, y + b)][c] * k }
        }
        // Bare earth comes in blots and streaks, not in one round patch.
        let bare = (noise(x as f32, y as f32, 2.6, 42) * 2.0 + noise(x as f32, y as f32, 9.0, 43) * 0.8 - 0.72).clamp(0.0, 1.0);
        [((sum[0] / n) as f32 * bare) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8, 0]
    }).collect()
}

fn decorate(m: &Map) -> Vec<Option<Deco>> {
    let near = |x: i32, y: i32, r: i32, f: &dyn Fn(usize) -> bool| (y - r..=y + r).any(|b| (x - r..=x + r).any(|a| m.inside(a, b) && f(m.idx(a, b))));
    (0..m.terrain.len()).map(|t| {
        let (x, y) = m.xy(t);
        let (roll, pick) = (scatter(x, y, 1), scatter(x, y, 2) as usize);
        // Growth comes in drifts with bare ground between them.
        let lush = noise(x as f32, y as f32, 7.0, 11) * 0.65 + noise(x as f32, y as f32, 2.5, 12) * 0.35;
        let one = |odds: u32, names: &[&'static str]| (roll < odds).then(|| names[pick % names.len()]);
        let wood = near(x, y, 2, &|i| m.forest[i]);
        let w = m.n as usize + 1;
        let c = [0, 1, w, w + 1].map(|o| m.height[y as usize * w + x as usize + o] as i32);
        let steep = c.iter().max().unwrap() - c.iter().min().unwrap();
        let name = match m.terrain[t] {
            WATER => if near(x, y, 1, &|i| m.terrain[i] != WATER) { one(650, &["reeds", "reeds", "lilies"]) } else { None },
            SHALLOW => one(500, &["reeds", "lilies", "pebbles"]),
            SAND => one(330, &["pebbles", "driftwood", "tuft1", "rock0", "pebbles"]),
            _ if near(x, y, 1, &|i| m.res[i] >= R_ROCK) => one(1900, &["rock0", "crag1", "rock1", "pebbles", "rock0", "pebbles"]),
            _ if steep >= 7 => one(420, &["crag1", "rock1", "rock0", "shrub1"]),
            _ if wood => one(1500, &["fern", "shrub0", "shrub0", "mushrooms", "fern", "branch", "shrub1", "fern", "tuft0", "fern", "log", "tuft0", "mushrooms"]),
            DIRT => one(((lush - 0.45) * 1500.0).max(80.0) as u32, &["pebbles", "tuft1", "pebbles", "branch", "tuft1", "snag", "tuft1", "rock0", "tuft0", "pebbles"]),
            // Flowers grow in drifts.
            _ if noise(x as f32, y as f32, 9.0, 5) > 0.68 => one(((lush - 0.48) * 3000.0).max(0.0) as u32, &["daisies", "buttercups", "poppies", "daisies"]),
            _ => one(((lush - 0.66) * 1800.0).max(12.0) as u32, &["tuft0", "tuft1", "shrub0", "tuft0", "shrub1", "tuft0", "tuft1", "rock0", "fern", "mushrooms", "tuft0"]),
        }?;
        let off = |s| scatter(x, y, s) as f32 / 4096.0 * 0.7 + 0.15;
        let name = match (m.climate[t], name) {
            _ if m.terrain[t] >= WATER || steep >= 7 => name,
            (SNOW, "fern" | "shrub0" | "shrub1" | "mushrooms" | "daisies" | "buttercups" | "poppies" | "tuft0") => if pick % 4 == 0 { ["snag", "rock0", "branch"][pick / 4 % 3] } else { return None },
            (DRY, "fern" | "shrub0" | "mushrooms" | "daisies" | "buttercups" | "tuft0") => ["tuft1", "tuft1", "rock0", "pebbles", "snag"][pick % 5],
            (LUSH, "tuft1" | "daisies" | "tuft0" | "snag") => ["fern", "shrub0"][pick % 2],
            _ => name,
        };
        Some(Deco { name, dx: off(3), dy: off(4), k: 0.62 + scatter(x, y, 6) as f32 / 9000.0, fine: !matches!(name, "crag1" | "rock1" | "shrub0" | "shrub1" | "log" | "snag"), light: match name { "shrub1" => 0.70, "tuft0" | "tuft1" => 0.82, _ => 0.92 } })
    }).collect()
}

/// Tells copies of a building apart by where they stand, which is also known when one has just fallen.
fn plot(x: i32, y: i32) -> u32 { scatter(x / FP, y / FP, 51) }
/// The finished building.
pub fn front(art: &Art, w: &World, kind: Kind, owner: u8, x: i32, y: i32) -> Spr {
    let p = &w.players[owner as usize];
    if kind == Kind::Tower && p.done.has(KEEP) { return art.keeps[p.civ] }
    art.building(p.civ, kind, p.age, plot(x, y))
}
/// How a building looks now, finished or not.
fn facade(art: &Art, w: &World, e: &Ent) -> Spr {
    if e.done { front(art, w, e.kind, e.owner, e.x, e.y) } else { art.get(if BASE[e.kind as usize].size > 2 { "foundation1" } else { "foundation" }) }
}
/// Everyday objects standing around a finished building.
fn props(k: Kind) -> &'static [&'static str] {
    match k {
        Kind::TownCenter => &["handcart", "crates"], Kind::Market => &["handcart", "crates", "barrels"], Kind::House => &["woodpile", "barrels", "cabbages", "fence", "haystack"],
        Kind::Mill | Kind::Pasture => &["haystack", "handcart", "cabbages"], Kind::Stable => &["haystack", "fence"], Kind::LumberCamp => &["woodpile", "branch"], Kind::Barracks | Kind::ArcheryRange => &["campfire", "crates"],
        Kind::SiegeWorkshop | Kind::Blacksmith => &["woodpile", "barrels"], Kind::Dock => &["crates", "barrels"], Kind::Castle | Kind::Camp => &["campfire", "barrels", "crates"], Kind::Embassy => &["fence"], _ => &[],
    }
}

/// The picture, place and scale of a relic on the ground or of the monument.
fn landmark(art: &Art, w: &World, thing: Thing) -> Option<(Spr, Vec2, f32)> {
    let (name, size, (x, y)) = match thing { Thing::Relic(i) => ("relic", 0.8, w.relics.get(i).map(|r| (r.x, r.y))?), _ => ("monument", sim::victory::MONUMENT as f32, w.hill?) };
    let spr = art.get(name);
    Some((spr, vec2(x as f32, y as f32) / FP as f32, art.fit(spr, size)))
}

/// What the renderer needs to know about the player's interaction.
pub struct Scene<'a> {
    pub w: &'a World,
    pub me: u8,
    /// Fraction of the current tick already elapsed.
    pub alpha: f32,
    pub sel: &'a HashSet<u32>,
    pub hover: u32,
    /// Trees and seams under the cursor or selected, which stand out.
    pub lit: [Option<usize>; 2],
    pub ghost: Option<(Kind, Vec<(i32, i32)>)>,
    /// Direction of the gate being placed.
    pub ghost_dir: u8,
    pub reveal: bool,
    /// Draw the building grid everywhere, not only while placing.
    pub grid: bool,
}

impl View {
    pub fn new(w: &World) -> View {
        let n = w.map.n as u16;
        let tex = || { let t = Texture2D::from_image(&Image::gen_image_color(n, n, BLANK)); t.set_filter(FilterMode::Linear); t };
        View {
            cam: Camera { x: 0.0, y: 0.0, zoom: ZOOM * (screen_height() / 1080.0).clamp(1.0, 2.0), ground: level(&w.map, &[]), mid: middle() }, weights: tex(), extra: tex(), soft: soften(&w.map), deco: decorate(&w.map),
            meadow: (0..w.map.terrain.len()).map(|t| { let (x, y) = w.map.xy(t); let v = noise(x as f32, y as f32, 13.0, 8) * 0.7 + noise(x as f32, y as f32, 5.0, 9) * 0.3; ((v - 0.5) * 900.0).clamp(0.0, 210.0) as u8 }).collect(),
            fog_tex: tex(), fog: vec![0.0; w.map.terrain.len()], pixels: weather(&w.map),
            weights_at: 0, weights_due: 0.0, fields: HashMap::new(), motion: Motion::default(), wakes: Default::default(), fray: Default::default(), bodies: vec![], floats: vec![], pings: vec![], list: vec![], walls: Walls::default(), relief: Relief::new(&w.map), painted: vec![], paved: vec![false; w.map.terrain.len()], boxes: vec![], borders: true, shakes: true, bars: Default::default(), small_trees: false, ranges: false, snowing: true, time: 0.0,
        }
    }

    /// Where a unit is drawn, between two ticks.
    pub fn spot(&self, e: &Ent) -> Vec2 { self.motion.at(e) }
    /// Call before each simulation tick.
    pub fn remember(&mut self, w: &World) {
        self.motion.remember(w);
        self.fray.landed.clear();
        for s in w.shots.iter().filter(|s| s.lands <= w.tick) {
            let end = self.end(w, s, true);
            if self.light(&w.map, end.at.x, end.at.y) < 0.8 { continue }
            let from = vec2(s.from.0 as f32, s.from.1 as f32) / FP as f32;
            self.fray.landed.push((end.at, (end.at - from).normalize_or_zero()));
            if s.prof.kind == Kind::FireShip { continue }
            let (no, way) = (s.prof.src ^ s.launched << 8, self.flight(&w.map, s, end, 1.0).way);
            let foe = w.get(s.target).filter(|t| t.kind.is_building() || !end.stays);
            let on = match foe { Some(t) if !(fray::heavy(&s.prof) && !t.kind.is_building()) => fray::matter(t.kind, no), _ if ground_kind(&w.map, end.at.x, end.at.y) == 3.0 => Matter::Water, _ => Matter::Earth };
            if fray::heavy(&s.prof) {
                let house = foe.filter(|t| t.kind.is_building());
                let (mid, half) = house.map_or((end.at, 0.0), |t| (vec2(t.x as f32, t.y as f32) / FP as f32, BASE[t.kind as usize].size as f32 / 2.0));
                self.fray.crash(fray::Crash { at: end.at, high: end.high, on, mid, half, way: (end.at - from).normalize_or_zero(), force: if s.prof.kind == Kind::Trebuchet { 1.6 } else { 1.0 }, born: self.time });
                continue;
            }
            if self.fray.hits.len() < 60 { self.fray.hits.push(fray::Hit { at: end.at, high: end.high, way, on, born: self.time, no }) }
            if end.stays && on != Matter::Water {
                // Spent arrows stand in the ground more steeply than they flew.
                let way = (way + vec2(0.0, if end.high > 0.0 { 0.2 } else { 0.8 + 0.8 * trait_of(no, 44) })).normalize_or(Vec2::Y);
                self.fray.stick(fray::Spent { at: end.at, high: end.high, way, kind: s.prof.kind, born: self.time, who: 0 });
            } else if let (Some(t), Matter::Cloth) = (foe, on) {
                self.fray.stick(fray::Spent { at: Vec2::ZERO, high: 0.35 + 0.25 * trait_of(no, 45), way, kind: s.prof.kind, born: self.time, who: t.id });
            }
        }
    }
    /// A ram has struck a building that stands here.
    pub fn rammed(&mut self, w: &World, on: Kind, x: i32, y: i32) {
        let (mid, half) = (vec2(x as f32, y as f32) / FP as f32, BASE[on as usize].size as f32 / 2.0);
        let near = |e: &&Ent| (vec2(e.x as f32, e.y as f32) / FP as f32).distance(mid) < half + 2.0;
        let Some(ram) = w.iter().filter(|e| e.kind == Kind::Ram && e.anim == Anim::Fight && Blow::of(w, e, 0.0).since <= 0.0).find(near) else { return };
        let (p, way) = (vec2(ram.x as f32, ram.y as f32) / FP as f32, vec2(ram.face.0 as f32, ram.face.1 as f32) / 1024.0);
        self.fray.crash(fray::Crash { at: p + way * 0.95, high: 0.35, on: fray::matter(on, 0), mid, half, way, force: 0.6, born: self.time });
    }
    /// Where a spent arrow is; None once whoever carried it is gone.
    fn stuck_at(&self, w: &World, a: &fray::Spent) -> Option<Vec2> {
        if a.who == 0 { return Some(a.at) }
        w.get(a.who).map(|e| self.motion.at(e) + self.motion.poise(e).0)
    }
    /// Where a shot will be seen to end. A target out of sight does not give itself away.
    fn end(&self, w: &World, s: &Shot, down: bool) -> fray::End {
        let mark = w.get(s.target).filter(|t| !t.kind.is_building()).map(|t| self.motion.at(t)).filter(|p| self.light(&w.map, p.x, p.y) >= 0.8);
        fray::end(w, s, mark, down)
    }
    /// A shot `k` of the way along.
    fn flight(&self, m: &Map, s: &Shot, end: fray::End, k: f32) -> Flight {
        let mut from = vec2(s.from.0 as f32, s.from.1 as f32) / FP as f32;
        // The siphon sticks out over the bow.
        // Barrels and troughs reach ahead as well.
        let ahead = match s.prof.kind { Kind::FireShip => 1.2, Kind::BombardCannon => 0.7, Kind::Scorpion => 0.4, _ => 0.0 };
        from += (end.at - from).clamp_length_max(ahead);
        let (far, kind) = ((end.at - from).length(), s.prof.kind);
        let arc = match kind { Kind::FireShip => 4.0, Kind::Trebuchet => 30.0, _ if BASE[kind as usize].class & class::POWDER != 0 => 2.0, _ if fray::heavy(&s.prof) => 26.0, Kind::Scorpion => 4.0, Kind::AxeThrower | Kind::Mameluke => 7.0, Kind::Repeater | Kind::Galley => 6.0, _ => 13.0 } * far;
        // From the battlements, from the saddle, or from the shoulder.
        let high = match kind { Kind::Castle => 118.0, Kind::Tower => 104.0, Kind::BombardTower => 84.0, Kind::TownCenter => 64.0, Kind::ElephantArcher => 48.0, Kind::CamelArcher => 42.0, Kind::Scorpion => 20.0, Kind::BombardCannon => 16.0, _ if BASE[kind as usize].class & class::CAV != 0 => 36.0, _ => 24.0 };
        if kind.is_building() { let r = |n| trait_of(s.launched ^ s.prof.src << 7, n) - 0.5; from += vec2(r(46), r(47)) * BASE[kind as usize].size as f32 * 0.5 }
        let low = if kind == Kind::FireShip { 24.0 } else { end.high * UP * TW / ART };
        let at = |k: f32| { let d = from.lerp(end.at, k); let h = high + (low - high) * k + arc * 4.0 * k * (1.0 - k); (self.cam.project(m, d.x, d.y) - vec2(0.0, h * self.cam.zoom), d, h) };
        let ((here, d, h), back) = (at(k), at(k - 0.05).0);
        // Its shadow lies where the sun puts it, and meets it as it lands.
        Flight { at: here, way: (here - back).normalize_or_zero(), over: d, shade: d + SUN * h * ART / TW, high: h * ART / TW / UP }
    }

    /// Leaves a corpse or rubble behind.
    pub fn fell(&mut self, art: &Art, w: &World, kind: Kind, owner: u8, x: i32, y: i32, face: (i32, i32)) {
        let (mut px, mut py) = (x as f32 / FP as f32, y as f32 / FP as f32);
        let size = if kind.is_gate() { 3.0 } else { BASE[kind as usize].size as f32 };
        if kind == Kind::Farm { return }
        let dir = sector(bearing(face), sectors(kind));
        let (mut fall, mut ship, mut push) = (None, None, Vec2::ZERO);
        if size == 0.0 {
            let (sheet, dir, at) = self.motion.fallen(kind, x, y).unwrap_or((sheet_at(kind, w.players.get(owner as usize).map_or(TechSet::default(), |p| p.done)), dir, vec2(px, py)));
            // Ships are drawn clear of the beach, and go down there.
            if kind.is_ship() { ship = Some((kind, sheet, dir)); (px, py) = at.into() } else {
                push = self.blow_at(w, owner, vec2(px, py));
                (px, py) = at.into();
                fall = Some((sheet, if art.units[sheet].len(Clip::Carcass) > 1 { dir } else { topple(sheet, dir, push) }));
            }
        }
        let spr = if size > 0.0 { front(art, w, kind, owner, x, y) } else { art.white };
        // What breaks into pieces: buildings, and engines.
        if size > 0.0 || BASE[kind as usize].class & class::SIEGE != 0 {
            let at = vec2(px, py);
            self.fray.crash(fray::Crash { at, high: 0.4, on: fray::matter(kind, 0), mid: at, half: size / 2.0, way: Vec2::ZERO, force: if size > 1.0 { 1.4 + 0.6 * size } else { 0.9 }, born: self.time });
        }
        if self.bodies.len() > 400 { self.bodies.remove(0); }
        self.bodies.push(Body { spr, x: px, y: py, ship, team: tint(owner), born: self.time, until: self.time + if kind.is_ship() { water::WRECK } else if size > 0.0 { fire::RUBBLE } else { 14.0 }, rubble: size, fall, push, charge: BASE[kind as usize].once });
    }

    /// How far the blow that has just killed someone of `owner`'s at `p` throws him, in tiles.
    fn blow_at(&self, w: &World, owner: u8, p: Vec2) -> Vec2 {
        if let Some((_, way)) = self.fray.landed.iter().find(|l| l.0.distance(p) < 1.0) { return *way * 0.22 }
        let hits = |e: &&Ent| e.anim == Anim::Fight && w.hostile(e.owner, owner) && Blow::of(w, e, 0.0).since <= 0.0 && !e.kind.is_building();
        let near = |e: &Ent| (vec2(e.x as f32, e.y as f32) / FP as f32).distance(p);
        w.iter().filter(hits).filter(|e| near(e) < 1.7).min_by(|a, b| near(a).total_cmp(&near(b)))
            .map_or(Vec2::ZERO, |e| vec2(e.face.0 as f32, e.face.1 as f32) / 1024.0 * if BASE[e.kind as usize].class & class::CAV != 0 { 0.45 } else { 0.28 })
    }

    fn update_ground(&mut self, w: &World, me: u8, reveal: bool, dt: f32) {
        let vis = &w.vis[w.players[me as usize].team as usize];
        let step = (dt * 5.0).min(1.0);
        for (f, (&v, px)) in self.fog.iter_mut().zip(vis.iter().zip(self.pixels.chunks_exact_mut(4))) {
            let goal = if reveal || v == 2 { 1.0 } else if v == 1 { 0.52 } else { 0.0 };
            *f += (goal - *f) * step;
            px[0] = (*f * 255.0) as u8;
        }
        let n = w.map.n as u32;
        self.fog_tex.update_from_bytes(n, n, &self.pixels);
        // Trees fall and farms change many times a second in a big match; half a second's delay is not visible.
        if self.time >= self.weights_due && (self.weights_at != w.map.version || w.iter().any(|e| e.kind == Kind::Farm && !e.done && e.work > 0)) {
            self.weights_at = w.map.version;
            self.weights_due = self.time + 0.5;
            let mut b = self.soft.clone();
            let team = w.players[me as usize].team;
            for (t, px) in b.chunks_exact_mut(4).enumerate() {
                if w.map.cover[t] >= 2 && w.map.terrain[t] == GRASS { px[0] = px[0].max(70) }
                if w.map.res[t] == R_ROCK { px[0] = 235 }
                if let Some(e) = w.get(w.map.occ[t]) {
                    let known = reveal || !w.hostile(me, e.owner) || e.seen >> team & 1 == 1;
                    if known && e.kind == Kind::Farm { let (x, y) = w.map.xy(t); px[3] = (tilled(e, vec2(x as f32, y as f32) + 0.5, 0.0) * 255.0) as u8 } else if known && e.kind.is_wall() { px[0] = px[0].max(150) }
                }
            }
            let mut dirt = b;
            let mut b = vec![0; dirt.len()];
            let m = &w.map;
            let raise = |b: &mut Vec<u8>, x: i32, y: i32, c: usize, v: u8| if m.inside(x, y) { let i = m.idx(x, y) * 4 + c; b[i] = b[i].max(v) };
            for t in 0..m.terrain.len() {
                let (x, y) = m.xy(t);
                if m.terrain[t] == GRASS { b[t * 4 + 1] = self.meadow[t] }
                if m.res[t] == R_TREE {
                    for (a, c) in (-1..=1).flat_map(|c| (-1..=1).map(move |a| (a, c))) { raise(&mut b, x + a, y + c, 0, if a == 0 && c == 0 { 255 } else { 150 }); raise(&mut b, x + a, y + c, 3, if a == 0 && c == 0 { 150 } else { 45 }) }
                }
            }
            let mut towns: Vec<&Ent> = w.iter().filter(|e| e.kind.is_building() && e.kind != Kind::Farm && (reveal || !w.hostile(me, e.owner) || e.seen >> team & 1 == 1)).collect();
            let ground = |e: &Ent| { let s = BASE[e.kind as usize].size; (e.x / FP - s / 2, e.y / FP - s / 2, s) };
            self.cam.ground = level(m, &towns.iter().filter(|e| BASE[e.kind as usize].size > 1 && e.kind != Kind::Dock).map(|e| ground(e)).collect::<Vec<_>>());
            // Feet and wheels wear the ground unevenly.
            let worn = |x: i32, y: i32| 0.25 + noise(x as f32, y as f32, 2.3, 41);
            for e in &towns {
                if e.kind.is_gate() { for (x, y) in e.gate_tiles() { raise(&mut b, x, y, 3, 70) } continue }
                let (x0, y0, s) = ground(e);
                if e.kind.is_wall() { raise(&mut b, x0, y0, 3, 110); continue }
                // The plot itself is worn as its picture says. Around the busiest places the grass is trodden thin.
                if !e.done || !matches!(e.kind, Kind::TownCenter | Kind::Market) { continue }
                for y in y0 - 1..=y0 + s { for x in x0 - 1..=x0 + s {
                    if m.inside(x, y) && m.terrain[m.idx(x, y)] < SAND { raise(&mut dirt, x, y, 0, (170.0 * worn(x, y)) as u8) }
                } }
            }
            // Streets: every building is joined to the nearest one that lies closer to its town centre.
            let heart: Vec<Option<(i32, i32)>> = (0..w.players.len()).map(|p| towns.iter().find(|e| e.owner as usize == p && e.kind == Kind::TownCenter).map(|e| (e.x, e.y))).collect();
            towns.retain(|e| e.done && !e.kind.is_wall() && !matches!(e.kind, Kind::Dock | Kind::Tower | Kind::BombardTower) && heart[e.owner as usize].is_some());
            let far = |a: (i32, i32), b: (i32, i32)| (((a.0 - b.0) as f32).hypot((a.1 - b.1) as f32)) / FP as f32;
            for e in &towns {
                let h = heart[e.owner as usize].unwrap();
                let from = far((e.x, e.y), h);
                let next = towns.iter().filter(|o| o.owner == e.owner && far((o.x, o.y), h) < from).map(|o| (far((o.x, o.y), (e.x, e.y)), o)).min_by(|a, b| a.0.total_cmp(&b.0));
                let Some((d, o)) = next.filter(|n| n.0 < 14.0) else { continue };
                for i in 0..=(d * 2.0) as i32 {
                    let p = vec2(e.x as f32, e.y as f32).lerp(vec2(o.x as f32, o.y as f32), i as f32 / (d * 2.0)) / FP as f32;
                    for (a, c, v) in [(0.0, 0.0, 215), (0.6, 0.0, 130), (-0.6, 0.0, 130), (0.0, 0.6, 130), (0.0, -0.6, 130)] {
                        let (x, y) = ((p.x + a) as i32, (p.y + c) as i32);
                        if m.inside(x, y) && m.terrain[m.idx(x, y)] < SAND && m.res[m.idx(x, y)] == R_NONE {
                            raise(&mut dirt, x, y, 0, v);
                            raise(&mut b, x, y, 2, (v as f32 * worn(x, y).min(1.0)) as u8);
                        }
                    }
                }
            }
            for (p, px) in self.paved.iter_mut().zip(b.chunks_exact(4)) { *p = px[2] >= 120 }
            // Ragged earth shows along every edge of the paving.
            for t in 0..m.terrain.len() {
                if b[t * 4 + 2] < 100 { continue }
                let (x, y) = m.xy(t);
                for (a, c) in (-1..=1).flat_map(|c| (-1..=1).map(move |a| (a, c))) { if m.inside(x + a, y + c) { let i = m.idx(x + a, y + c) * 4; dirt[i] = dirt[i].max(165) } }
            }
            self.weights.update_from_bytes(n, n, &dirt);
            self.extra.update_from_bytes(n, n, &b);
        }
    }

    pub fn draw(&mut self, art: &mut Art, s: &Scene, dt: f32) {
        self.time += dt as f64;
        // Heavy blows near the middle of the screen are felt.
        let shake = if self.shakes && self.cam.zoom > 0.42 { self.fray.shake(self.time, |p| if self.light(&s.w.map, p.x, p.y) < 0.6 { 0.0 } else { let d = (self.cam.flat(p.x, p.y) - middle()).abs() / middle(); (1.0 - d.max_element() * 0.8).max(0.0) * (d.max_element() < 1.0) as u8 as f32 }) } else { Vec2::ZERO };
        self.cam.mid = middle() + shake;
        self.update_ground(s.w, s.me, s.reveal, dt);
        self.fray.begin(self.time);
        self.motion.advance(s.w, s.alpha, dt, self.time, |n| art.units.get(n).map_or(1.0, |u| u.stride));
        let (map, z) = (&s.w.map, self.cam.zoom);
        let n = map.n;
        // Rows of the diamond that can touch the screen, with room for hills and tall sprites.
        let (sw, sh) = (screen_width(), screen_height());
        let top = self.cam.unflat(vec2(sw / 2.0, 0.0));
        let bottom = self.cam.unflat(vec2(sw / 2.0, sh + 90.0 * z));
        let (d0, d1) = ((top.x + top.y) as i32 - 1, (bottom.x + bottom.y) as i32 + 2);
        let mid = self.cam.x - self.cam.y;
        let half = sw / (TW * z) + 1.5;
        let (e0, e1) = ((mid - half).floor() as i32, (mid + half).ceil() as i32);
        let tiles = move |pad: i32| (d0 - pad..=d1 + pad).flat_map(move |d| {
            (e0 - pad..=e1 + pad).filter(move |e| (d + e) & 1 == 0).map(move |e| ((d + e) / 2, (d - e) / 2))
        }).filter(move |&(x, y)| x >= 0 && y >= 0 && x < n && y < n);

        // Ground
        art.ground.set_uniform("size", n as f32);
        art.ground.set_uniform("time", self.time as f32);
        art.ground.set_texture("weights", self.weights.weak_clone());
        art.ground.set_texture("extra", self.extra.weak_clone());
        art.ground.set_texture("fog", self.fog_tex.weak_clone());
        gl_use_material(&art.ground);
        let gl = unsafe { get_internal_gl() }.quad_gl;
        gl.texture(Some(&art.grass));
        gl.draw_mode(DrawMode::Triangles);
        let (mut verts, mut idx): (Vec<Vertex>, Vec<u16>) = (Vec::with_capacity(5900), Vec::with_capacity(8900));
        let w1 = n as usize + 1;
        for (x, y) in tiles(0) {
            if self.fog[map.idx(x, y)] < 0.01 && self.dark_around(n, x, y) { continue }
            if verts.len() > 5890 { gl.geometry(&verts, &idx); verts.clear(); idx.clear() }
            let h = |x: i32, y: i32| self.cam.ground[y as usize * w1 + x as usize];
            let b = verts.len() as u16;
            for (cx, cy) in [(x, y), (x + 1, y), (x + 1, y + 1), (x, y + 1)] {
                let p = self.cam.flat(cx as f32, cy as f32) - vec2(0.0, h(cx, cy) * RISE * z);
                // Light comes from the upper left; higher ground is a little brighter, so that a hilltop reads at a glance.
                let slope = (h((cx + 1).min(n), cy) - h((cx - 1).max(0), cy)) * 0.042 + (h(cx, (cy - 1).max(0)) - h(cx, (cy + 1).min(n))) * 0.012;
                let l = (1.0 + slope + h(cx, cy) * 0.005).clamp(0.5, 1.3) * 196.0;
                verts.push(Vertex { position: vec3(p.x, p.y, 0.0), uv: vec2(cx as f32, cy as f32) / n as f32, color: [l as u8, l as u8, (l * 0.97) as u8, 255], normal: Vec4::ZERO });
            }
            idx.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
        }
        gl.geometry(&verts, &idx);
        gl_use_default_material();

        art.set_time(self.time as f32);
        let scale = TW / ART * z;
        // Collect what is visible, then paint back to front.
        let fine = !art.low() && z > 0.42;
        let mut list = std::mem::take(&mut self.list);
        list.clear();
        for (x, y) in tiles(2) {
            let t = map.idx(x, y);
            if self.fog[t] <= 0.02 { continue }
            self.relief.shade(art, t, (x, y), scale, |p| self.cam.project(map, p.x, p.y));
            // The foot of a mountain gives way to buildings.
            if self.relief.fold(t).is_some() && map.occ[t] == 0 { list.push((((x + y) as f32 * FP as f32) as i32 + if map.res[t] >= R_ROCK { FP } else { FP / 5 }, Thing::Rock(t))) }
            if map.res[t] >= R_ROCK { continue }
            if map.res[t] != R_NONE { let j = if map.res[t] == R_TREE { jitter(x, y).element_sum() } else { 0.0 }; list.push((((x + y + 1) as f32 * FP as f32 + j * FP as f32) as i32, Thing::Res(t))) } else if map.occ[t] == 0 {
                if let Some(d) = self.deco[t].filter(|d| (!d.fine || fine) && (!self.paved[t] || d.name == "pebbles")) { list.push(((((x + y) as f32 + d.dx + d.dy) * FP as f32) as i32, Thing::Deco(t))) }
            }
        }
        let team = s.w.players[s.me as usize].team;
        let screen = Rect::new(-260.0 * z, -120.0 * z, sw + 520.0 * z, sh + 520.0 * z);
        let shown = |e: &Ent| e.inside == 0 && (s.reveal || s.w.sees(s.me, e) || !s.w.hostile(s.me, e.owner) || (e.kind.is_building() && e.seen >> team & 1 == 1));
        self.walls.update(art, s.w, s.w.iter().filter(|e| (e.kind.is_wall() || matches!(e.kind, Kind::Tower | Kind::BombardTower)) && shown(e)), dt);
        for (i, p, key) in self.walls.list() {
            if self.light(map, p.x, p.y) > 0.02 && screen.contains(self.cam.flat(p.x, p.y)) { list.push((key, Thing::Wall(i))) }
        }
        let mut taken: Vec<Vec2> = vec![];
        for e in s.w.iter() {
            let shown = shown(e);
            if shown && e.kind.is_wall() && screen.contains(self.cam.flat(e.x as f32 / FP as f32, e.y as f32 / FP as f32)) {
                if e.done && fine && !e.kind.is_gate() { for i in 0..TUFTS { if let Some((_, p, _)) = tuft(map, e, i) { list.push((((p.x + p.y) * FP as f32) as i32, Thing::Tuft(e.id, i))) } } }
                continue;
            }
            if shown && screen.contains(self.cam.flat(e.x as f32 / FP as f32, e.y as f32 / FP as f32)) { list.push((e.x + e.y, Thing::Ent(e.id))) } else { continue }
            if !e.kind.is_building() { continue }
            if !e.done && e.kind != Kind::Farm { if z > 0.42 && prop(map, e, 0).is_some() { let p = prop(map, e, 0).unwrap().1; list.push((((p.x + p.y) * FP as f32) as i32, Thing::Prop(e.id, 0))) } continue }
            if e.kind == Kind::Pasture { for i in 0..HERD.len() as u8 { list.push((e.x + e.y + 1 + i as i32, Thing::Grazing(e.id, i))) } list.push((e.x + e.y + 9, Thing::Fence(e.id))) }
            if e.kind == Kind::Farm {
                let f = self.fields.entry(e.id).or_insert((e.food, f64::MIN));
                if !e.done || e.food > f.0 { f.1 = self.time }
                f.0 = e.food;
                // Standing wheat would hide the grid.
                if fine && s.ghost.is_none() { for i in 0..CROPS.0 * CROPS.1 { if let Some((p, ..)) = crop(e, i, 1.0, 1.0) { list.push((((p.x + p.y) * FP as f32) as i32, Thing::Crop(e.id, i))) } } }
            } else if z > 0.42 {
                for i in 0..2 { if let Some((_, p)) = prop(map, e, i) { taken.push(p); list.push((((p.x + p.y) * FP as f32) as i32, Thing::Prop(e.id, i))) } }
                if fine { for i in 0..TUFTS { if let Some((_, p, _)) = tuft(map, e, i) { list.push((((p.x + p.y) * FP as f32) as i32, Thing::Tuft(e.id, i))) } } }
            }
        }
        list.retain(|l| {
            let Thing::Deco(t) = l.1 else { return true };
            let ((x, y), d) = (map.xy(t), self.deco[t].unwrap());
            let p = vec2(x as f32 + d.dx, y as f32 + d.dy);
            !taken.iter().any(|q| q.distance(p) < CLEAR)
        });
        let now = self.time;
        self.bodies.retain(|b| b.until > now);
        for (i, b) in self.bodies.iter().enumerate().filter(|(_, b)| screen.contains(self.cam.flat(b.x, b.y))) { list.push((((b.x + b.y - 0.5) * FP as f32) as i32, Thing::Body(i))) }
        if fine || (art.low() && z > 0.42) {
            let every = if art.low() { 3 } else { 1 };
            for (i, a) in self.fray.spent.iter().enumerate().step_by(every) {
                let Some(p) = self.stuck_at(s.w, a) else { continue };
                if screen.contains(self.cam.flat(p.x, p.y)) { list.push((((p.x + p.y) * FP as f32) as i32 + (a.who != 0) as i32, Thing::Spent(i))) }
            }
        }
        for (i, r) in s.w.relics.iter().enumerate().filter(|(_, r)| r.by == 0 && (s.reveal || r.seen >> team & 1 == 1)) {
            if screen.contains(self.cam.flat(r.x as f32 / FP as f32, r.y as f32 / FP as f32)) { list.push((r.x + r.y, Thing::Relic(i))) }
        }
        if let Some((x, y)) = s.w.hill.filter(|h| self.light(map, h.0 as f32 / FP as f32, h.1 as f32 / FP as f32) > 0.02) { list.push((x + y, Thing::Monument)) }
        list.sort_unstable_by_key(|l| l.0);
        self.settle(art, s, &list, scale);
        // What lies on the ground but belongs to the interface, above shadows and below everything standing.
        art.begin(scale);
        if self.borders { self.draw_borders(art, s.w, tiles(0)) }
        if s.grid || s.ghost.is_some() { self.draw_grid(art, s, tiles(0)) }
        self.draw_ranges(art, s, &list);

        self.under(art, s, &list, scale);
        let above = |p: Vec2, high: f32| self.cam.project(map, p.x, p.y) - vec2(0.0, high * UP * scale);
        for c in self.fray.crashes.iter().filter(|c| c.born <= now && screen.contains(self.cam.flat(c.at.x, c.at.y))) {
            let light = self.light(map, c.at.x, c.at.y);
            if light < 0.6 { continue }
            if c.on == Matter::Earth { fray::scar(art, above(c.at, 0.0), now - c.born, z, light) }
            fray::draw_crash(art, c, now, z, light, ground_kind(map, c.at.x, c.at.y), true, above);
        }

        // Selection rings under everything.
        for id in s.sel.iter().chain([&s.hover]) {
            let Some(e) = s.w.get(*id) else { continue };
            let p = self.motion.at(e);
            let c = if e.owner == s.me { WHITE } else if s.w.hostile(e.owner, s.me) { Color::new(1.0, 0.25, 0.2, 1.0) } else { Color::new(1.0, 0.95, 0.4, 1.0) };
            let c = Color { a: if s.sel.contains(id) { 0.95 } else { 0.45 }, ..c };
            let size = BASE[e.kind as usize].size as f32 / 2.0;
            if e.kind.is_gate() {
                for (a, b) in walls::outline(&e.gate_tiles()) { art.line(self.cam.project(map, a.x, a.y), self.cam.project(map, b.x, b.y), 2.0, c) }
            } else if size > 0.0 {
                let q = [(-size, -size), (size, -size), (size, size), (-size, size)].map(|(a, b)| self.cam.project(map, p.x + a, p.y + b));
                for i in 0..4 { art.line(q[i], q[(i + 1) % 4], 2.0, c) }
            } else if e.kind.is_ship() {
                self.ship(art, s.w, e, self.cam.project(map, p.x, p.y), scale, 1.0).ring(art, if z > 0.42 { 1.8 } else { 1.2 }, c);
            } else {
                art.ring(self.cam.project(map, p.x, p.y), TW * z * units::body(e.kind) as f32 / FP as f32 * 0.7, if z > 0.42 { 1.8 } else { 1.2 }, c);
            }
        }

        // Fire lights the ground now and whatever stands near it at the end.
        let fires = self.fires(s, &list);
        for &(p, r, a) in &fires { art.puff(p, r, r * 0.55, Color::new(1.0, 0.50, 0.16, a), 0.0) }

        self.painted.clear();
        self.boxes.clear();
        let mut behind: Vec<(Rect, Spr, Color)> = vec![];
        for &(_, thing) in &list {
            art.snow = self.snow_on(s, thing);
            match thing {
                Thing::Res(t) => self.draw_res(art, s.w, t, scale, if s.lit.contains(&Some(t)) { 1.45 } else { 1.0 }),
                Thing::Relic(_) | Thing::Monument => if let Some((spr, p, k)) = landmark(art, s.w, thing) {
                    let (at, light) = (self.cam.project(map, p.x, p.y), self.light(map, p.x, p.y).max(0.35));
                    if thing != Thing::Monument { art.ring(at, 30.0 * z, 2.2, Color { a: 0.75 + 0.2 * (self.time as f32 * 2.4).sin(), ..crate::ui::GOLD_C }) }
                    if art.plot(spr).is_some() { art.block(spr, at, scale * k, WHITE, light, 0.0, Part::Whole) } else { art.stand(spr, at, scale * k, false, WHITE, light, ground_kind(map, p.x, p.y)) }
                },
                Thing::Rock(t) => self.relief.draw(art, map, t, scale, |p| self.cam.project(map, p.x, p.y), |p| self.dimmed(map, p), self.pixels[t * 4 + SNOW as usize] as f32 / 255.0),
                Thing::Deco(t) => { let (spr, p, k) = self.deco_pose(art, map, t); let (x, y) = map.xy(t); if map.terrain[t] >= WATER { self.plant(t, spr, p, scale * k, |a| a.draw(art)); continue } set(art, spr, p, scale * k, self.fog[t] * self.deco[t].unwrap().light, ground_kind(map, x as f32, y as f32)) }
                Thing::Crop(id, i) => {
                    let e = s.w.get(id).unwrap();
                    let age = self.fields.get(&id).map_or(1.0, |f| ((self.time - f.1) / RIPE) as f32);
                    let left = e.food as f32 / (s.w.players[e.owner as usize].eco.farm_food * SC).max(1) as f32;
                    let Some((p, stage, k)) = crop(e, i, age, left) else { continue };
                    let sway = (self.time as f32 * 1.4 + p.x * 0.9 + p.y * 0.5).sin() * 0.04;
                    let spr = art.crops[stage];
                    let shade = if stage == 0 { 0.66 } else { 0.80 } + scatter(i as i32, id as i32, 21) as f32 / 4096.0 * 0.14;
                    art.stand(spr, self.cam.project(map, p.x + sway, p.y - sway), scale * k, false, WHITE, shade * self.light(map, p.x, p.y), 1.0);
                }
                Thing::Prop(id, i) => if let Some((n, p)) = prop(map, s.w.get(id).unwrap(), i) { let spr = art.get(n); let at = self.cam.project(map, p.x, p.y); if art.plot(spr).is_some() { art.block(spr, at, scale * SMALL, WHITE, self.light(map, p.x, p.y), 0.0, Part::Whole) } else { art.stand(spr, at, scale * 0.85, false, WHITE, self.light(map, p.x, p.y), ground_kind(map, p.x, p.y)) } if n == "campfire" { fire::flame(art, at - vec2(0.0, 11.0 * scale), 1, 26.0 * scale, id & 8 == 0, now + id as f64 * 0.7, Color { a: 0.95, ..WHITE }) } },
                Thing::Tuft(id, i) => if let Some((n, p, k)) = tuft(map, s.w.get(id).unwrap(), i) { let spr = art.get(n); set(art, spr, self.cam.project(map, p.x, p.y), scale * k, 0.85 * self.light(map, p.x, p.y), 1.0) },
                Thing::Ent(id) => {
                    let e = s.w.get(id).unwrap();
                    self.draw_ent(art, s, e, scale);
                    if e.kind == Kind::Monk && s.w.carries(id) { let p = self.motion.at(e); art.icon(art.get("relic"), { let (c, k) = (self.cam.project(map, p.x, p.y), 30.0 * z.max(0.6)); Rect::new(c.x - k / 2.0, c.y - 56.0 * z - k, k, k) }, WHITE, 1.0) }
                    if !e.kind.is_building() && self.relief.hides(self.motion.at(e)) {
                        let ((spr, k), p) = (self.pose(art, s, e), self.motion.at(e));
                        behind.push((art.bounds(spr, self.cam.project(map, p.x, p.y), scale * k, false), spr, tint(e.owner)));
                    }
                }
                Thing::Grazing(id, i) => {
                    let (spr, p, k) = self.grazing(art, s.w, s.w.get(id).unwrap(), i);
                    art.stand(spr, self.cam.project(map, p.x, p.y), scale * k, false, tint(s.w.get(id).unwrap().owner), self.light(map, p.x, p.y).max(0.35), 0.0);
                }
                Thing::Fence(id) => {
                    let e = s.w.get(id).unwrap();
                    let p = vec2(e.x as f32, e.y as f32) / FP as f32;
                    art.block(facade(art, s.w, e), self.cam.project(map, p.x, p.y), scale, tint(e.owner), self.light(map, p.x, p.y).max(0.35), fire::harm(e.hp, s.w.stat(e).hp), Part::Front);
                }
                Thing::Wall(i) => {
                    let p = self.walls.at(i);
                    let light = self.light(map, p.x, p.y).max(0.35);
                    let (mid, jolt) = (self.cam.mid, self.fray.jolt(p, 0.5, now) * z);
                    self.cam.mid += jolt;
                    let drawn = self.walls.draw(art, &Ground { cam: &self.cam, map }, s.w, i, light, ground_kind(map, p.x, p.y));
                    self.cam.mid = mid;
                    let Some((id, spr, r)) = drawn else { continue };
                    for &(u, unit, c) in &self.painted { if u.overlaps(&r) { art.silhouette(unit, u, spr, r, Color { a: 1.0, ..c }) } }
                    self.boxes.push((r, id));
                }
                Thing::Spent(i) => {
                    let a = &self.fray.spent[i];
                    let (at, last) = (self.stuck_at(s.w, a).unwrap(), if a.who != 0 { fray::CARRIED } else { fray::SPENT });
                    let (light, left) = (self.light(map, at.x, at.y), (last - (now - a.born)) as f32);
                    if light < 0.6 { continue }
                    let p = self.cam.project(map, at.x, at.y) - vec2(0.0, a.high * UP * scale);
                    // The shaft quivers as it strikes, and its head is buried.
                    let shake = (left - last as f32 + 0.35).max(0.0);
                    let way = Vec2::from_angle((left * 70.0).sin() * shake * 0.5).rotate(a.way);
                    fray::missile(art, a.kind, p + way * 4.0 * z, way, z, light * 0.9, left.min(1.0), None);
                }
                Thing::Body(i) => {
                    let b = &self.bodies[i];
                    let light = self.light(map, b.x, b.y);
                    let a = ((b.until - now) as f32).min(1.0);
                    let p = self.cam.project(map, b.x, b.y);
                    if light < 0.6 { continue }
                    if let Some((kind, sheet, dir)) = b.ship {
                        let (k, q) = (((now - b.born) / water::SINKS) as f32, vec2(b.x, b.y));
                        water::wreck(art, b.seed(), p, scale, (now - b.born) as f32, now, light);
                        let color = Color { a: (1.6 - k * 1.6).clamp(0.0, 1.0), ..b.team };
                        if k < 1.0 { water::Ship { harm: 1.0, kind, id: b.seed(), spr: art.ships[sheet][dir as usize], dir, at: p, scale, color, light }.sink(art, k, q) }
                        // Barrels of powder go up whatever set them off.
                        if b.charge { fire::blast(art, b.seed(), p, z, (now - b.born) as f32, now, light) }
                        continue;
                    }
                    if b.rubble > 0.0 {
                        let (age, seed) = ((now - b.born) as f32, b.seed());
                        let size = art.bounds(b.spr, Vec2::ZERO, 1.0, false);
                        let slim = (1.6 * (size.h / size.w - 1.0)).clamp(0.0, 0.85);
                        let gone = |x: f32| fire::fallen(seed, x, age, slim);
                        // The heap grows as the building comes down on it.
                        let grown = (age / fire::FALL).min(1.0);
                        for (name, o, k, flip) in fire::heap(seed, b.rubble) {
                            let q = self.cam.project(map, b.x + o.x, b.y + o.y);
                            if grown <= 0.3 { continue }
                            let (spr, c, k) = (art.get(name), Color { a, ..WHITE }, scale * k * (0.55 + 0.45 * grown));
                            if art.plot(spr).is_some() { art.block(spr, q, k, c, light, 0.2, Part::Whole) } else { art.stand_charred(spr, q, k, flip, c, light * 0.9, 1.0, 0.35, 0.0) }
                        }
                        if age < fire::FALL {
                            let shudder = vec2((age * 55.0).sin() * 1.6, 0.0) * z * (1.0 - grown);
                            art.sink(b.spr, p + shudder, scale * art.fit(b.spr, b.rubble), b.rubble * TW * z / 2.0, gone, b.team, light)
                        }
                    } else if let Some((name, dir)) = b.fall {
                        let (spr, d, k) = b.lying(art, name, dir, now);
                        let kind = ground_kind(map, d.x, d.y);
                        let p = self.cam.project(map, d.x, d.y);
                        let p = if art.units[name].len(Clip::Carcass) > 1 { centred(art, spr, p, scale * k) } else { p };
                        // The dead lie in the shade of the living, so that these stand out.
                        let shade = 0.92 - 0.10 * (((now - b.born) as f32 - 0.6) / 2.0).clamp(0.0, 1.0);
                        art.stand(spr, p, scale * k, false, Color { a, ..b.team }, light * shade, kind);
                        if b.charge { fire::blast(art, b.seed(), p, z, (now - b.born) as f32, now, light) }
                        if fine && art.units[name].len(Clip::Carcass) == 1 { fray::thud(art, b.seed(), p, (now - b.born) as f32, art.frame(spr).w > 95.0, z, light, kind) }
                    }
                }
            }
        }
        art.snow = 0.0;
        // Whoever walks behind a mountain shows as an outline.
        for &(r, unit, c) in &behind { art.silhouette(unit, r, art.white, r, Color { a: 1.0, ..c }) }
        // Smoke rises above whatever stands in front.
        for &(_, thing) in &list {
            match thing {
                Thing::Ent(id) => {
                    let e = s.w.get(id).unwrap();
                    if e.kind.is_ship() { let q = self.motion.at(e); self.ship(art, s.w, e, self.cam.project(map, q.x, q.y), scale, self.light(map, q.x, q.y)).smoke(art, now); continue }
                    let Some((spr, foot, k, size)) = self.burning(art, s, e, scale) else { continue };
                    let light = self.light(map, e.x as f32 / FP as f32, e.y as f32 / FP as f32);
                    fire::smoke(art, id, spr, foot, k, size, fire::harm(e.hp, s.w.stat(e).hp), now, light);
                }
                Thing::Body(i) if self.bodies[i].rubble > 0.0 => {
                    let b = &self.bodies[i];
                    let light = self.light(map, b.x, b.y);
                    if light >= 0.6 { fire::ruin(art, b.seed(), self.cam.project(map, b.x, b.y), b.rubble.max(1.5) * TW * z / 2.0, z, fire::RUBBLE as f32 - (b.until - now) as f32, now, light) }
                }
                _ => {}
            }
        }
        self.wakes.tidy(now);
        self.list = list;
        for (p, r, a) in fires { art.puff(p - vec2(0.0, r * 0.35), r * 0.8, r * 0.7, Color::new(1.0, 0.46, 0.14, a * 0.45), 0.0) }
        let above = |p: Vec2, high: f32| self.cam.project(map, p.x, p.y) - vec2(0.0, high * UP * scale);
        for c in &self.fray.clashes { fray::draw_clash(art, c, z) }
        if z > 0.42 {
            for h in self.fray.hits.iter().take(if art.low() { 16 } else { 40 }) {
                let c = fray::Clash { at: above(h.at, h.high), way: h.way, age: (now - h.born) as f32 * TICKS_PER_SEC as f32, no: h.no, on: h.on, light: self.light(map, h.at.x, h.at.y), size: if h.on == Matter::Water { 1.0 } else { 0.62 } };
                if c.light > 0.6 && screen.contains(c.at) { fray::draw_clash(art, &c, z) }
            }
        }
        for c in self.fray.crashes.iter().filter(|c| c.born <= now && screen.contains(self.cam.flat(c.at.x, c.at.y))) {
            let light = self.light(map, c.at.x, c.at.y);
            if light > 0.6 { fray::draw_crash(art, c, now, z, light, ground_kind(map, c.at.x, c.at.y), false, above) }
        }
        self.draw_shots(art, s, scale);
        self.snowfall(art, map);
        self.draw_signs(art, s);

        let mut taken = vec![];
        if let Some((kind, spots)) = s.ghost.as_ref().filter(|g| g.0.is_wall()) {
            // The tiles say what is free; the picture on top, what will stand there.
            let tiles: Vec<(i32, i32)> = if kind.is_gate() { spots.iter().flat_map(|&(x, y)| gate_tiles(s.ghost_dir, x, y)).collect() } else { spots.clone() };
            let free = |x: i32, y: i32| if kind.is_gate() { s.w.gate_ground(s.me, *kind, x, y) } else { s.w.can_place(s.me, *kind, x, y) };
            for &(x, y) in &tiles {
                let t = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(i, j)| self.cam.project(map, (x + i) as f32, (y + j) as f32));
                art.poly(t, Color { a: if free(x, y) { 0.32 } else { taken.push(t); 0.48 }, ..hues::mark(if free(x, y) { 0 } else { 2 }) });
            }
            let ok = tiles.iter().all(|&(x, y)| free(x, y));
            if kind.is_gate() { for (a, b) in walls::outline(&tiles) { art.line(self.cam.project(map, a.x, a.y), self.cam.project(map, b.x, b.y), 2.0, hues::mark(if ok { 0 } else { 2 })) } }
            // A line of wall leaves out the tiles that are taken.
            let spots: Vec<(i32, i32)> = if kind.is_gate() { spots.clone() } else { spots.iter().copied().filter(|&(x, y)| free(x, y)).collect() };
            self.walls.ghost(art, &Ground { cam: &self.cam, map }, s.w, s.me, *kind, s.ghost_dir, &spots, Color { a: 0.7, ..TEAM[s.me as usize % 8] }, if ok { 1.0 } else { 0.75 });
        } else if let Some((kind, spots)) = &s.ghost {
            let size = BASE[*kind as usize].size;
            for &(x, y) in spots {
                let ok = s.w.can_place(s.me, *kind, x, y);
                // Tile by tile, so it is clear which corner is in the way.
                for (a, b) in (0..size).flat_map(|b| (0..size).map(move |a| (a, b))) {
                    let free = ok || (*kind != Kind::Dock && map.inside(x + a, y + b) && s.w.can_place(s.me, Kind::Palisade, x + a, y + b));
                    let t = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(i, j)| self.cam.project(map, (x + a + i) as f32, (y + b + j) as f32));
                    art.poly(t, Color { a: if free { 0.32 } else { taken.push(t); 0.48 }, ..hues::mark(if free { 0 } else { 2 }) });
                }
                let q = [(0, 0), (size, 0), (size, size), (0, size)].map(|(a, b)| self.cam.project(map, (x + a) as f32, (y + b) as f32));
                for i in 0..4 { art.line(q[i], q[(i + 1) % 4], 2.0, hues::mark(if ok { 0 } else { 2 })) }
                if *kind == Kind::Farm {
                    for (a, b) in (0..5).flat_map(|b| (0..5).map(move |a| (a, b))) { art.put(art.crops[0], self.cam.project(map, x as f32 + 0.3 + a as f32 * 0.6, y as f32 + 0.3 + b as f32 * 0.6), scale * 0.8, false, Color { a: 0.6, ..WHITE }, if ok { 1.0 } else { 0.6 }) }
                } else {
                    let p = &s.w.players[s.me as usize];
                    let spr = art.building(p.civ, *kind, p.age, 0);
                    let half = size as f32 / 2.0;
                    art.put(spr, self.cam.project(map, x as f32 + half, y as f32 + half), scale, false, Color { a: 0.65, ..TEAM[s.me as usize % 8] }, if ok { 1.0 } else { 0.6 });
                }
            }
        }
        for t in taken { cross(art, t) }
        for p in &self.pings {
            let at = self.cam.project(map, p.x, p.y);
            let Some(icon) = p.icon else {
                let k = (now - p.born) as f32 / 0.6;
                if k < 1.0 { art.ring(at, (1.0 - k) * 26.0 * z + 4.0, 2.5, Color { a: 1.0 - k, ..p.color }) }
                continue;
            };
            // The target blinks three times while the sign rises out of it.
            let k = (now - p.born) as f32 / PING;
            let a = (2.5 - k * 2.5).min(1.0);
            if k * 6.0 % 2.0 < 1.3 { for w in [6.0, 3.0] { art.ring(at, p.size * TW * z * 0.5 + 6.0, w, if w > 5.0 { Color::new(0.0, 0.0, 0.0, 0.45 * a) } else { Color { a, ..p.color } }) } }
            orders::sign(art, at - vec2(0.0, 24.0 + 26.0 * (k * 5.0).min(1.0)), icon, p.color, a, None);
        }
        self.pings.retain(|p| now - p.born < PING as f64);
        // Kept a little longer than shown, so that repeats can be told.
        self.floats.retain(|f| now - f.born < 5.0);
        for f in self.floats.iter().filter(|f| now - f.born < FLOAT) {
            let k = ((now - f.born) / FLOAT) as f32;
            let p = self.cam.project(map, f.x, f.y) - vec2(0.0, 60.0 * z + k * 34.0);
            let size = 17.0;
            let w = art.width(&f.text, size, false);
            art.text(&f.text, p.x - w / 2.0 + 1.0, p.y + 1.0, size, Color::new(0.0, 0.0, 0.0, 0.8 * (1.0 - k)), false);
            art.text(&f.text, p.x - w / 2.0, p.y, size, Color { a: 1.0 - k * k, ..f.color }, false);
        }
        art.layer();
    }

    /// The buildings, rocks and props of a thing that have a plot: picture, place and scale.
    fn plots(&self, art: &Art, w: &World, thing: Thing) -> Vec<(Spr, Vec2, f32)> {
        match thing {
            Thing::Ent(id) => {
                let e = w.get(id).unwrap();
                if !e.kind.is_building() || e.kind.is_wall() || e.kind == Kind::Farm { return vec![] }
                let spr = facade(art, w, e);
                vec![(spr, vec2(e.x as f32, e.y as f32) / FP as f32, art.fit(spr, BASE[e.kind as usize].size as f32))]
            }
            Thing::Relic(_) | Thing::Monument => landmark(art, w, thing).filter(|p| art.plot(p.0).is_some()).into_iter().collect(),
            Thing::Prop(id, i) => prop(&w.map, w.get(id).unwrap(), i).map(|(n, p)| (art.get(n), p, SMALL)).filter(|p| art.plot(p.0).is_some()).into_iter().collect(),
            Thing::Body(i) if self.bodies[i].rubble > 0.0 && self.light(&w.map, self.bodies[i].x, self.bodies[i].y) >= 0.6 => { let b = &self.bodies[i]; fire::heap(b.seed(), b.rubble).into_iter().map(|(n, o, k, _)| (art.get(n), vec2(b.x, b.y) + o, k)).filter(|p| art.plot(p.0).is_some()).collect() }
            Thing::Tuft(id, i) => tuft(&w.map, w.get(id).unwrap(), i).map(|(n, p, k)| (art.get(n), p, k)).filter(|p| art.plot(p.0).is_some()).into_iter().collect(),
            Thing::Res(t) if matches!(w.map.res[t], R_GOLD | R_STONE) => { let (x, y) = w.map.xy(t); self.res_pose(art, w, t).map(|(spr, _, k, _)| (spr, vec2(x as f32 + 0.5, y as f32 + 0.5), k)).into_iter().collect() }
            Thing::Deco(t) if w.map.terrain[t] < WATER => {
                let ((x, y), d) = (w.map.xy(t), self.deco[t].unwrap());
                Some((art.get(d.name), vec2(x as f32 + d.dx, y as f32 + d.dy), d.k)).filter(|p| art.plot(p.0).is_some()).into_iter().collect()
            }
            _ => vec![],
        }
    }
    /// Into how many pieces a plot is cut to follow the hills.
    fn folds(&self, m: &Map, c: Vec2, r: f32) -> usize {
        let h = |a: f32, b: f32| self.cam.height(m, c.x + a * r, c.y + b * r);
        let here = h(0.0, 0.0);
        if [(-1.0, -1.0), (0.0, -1.0), (1.0, -1.0), (-1.0, 0.0), (1.0, 0.0), (-1.0, 1.0), (0.0, 1.0), (1.0, 1.0), (1.6, -0.9)].iter().all(|&(a, b)| (h(a, b) - here).abs() < 0.1) { 1 } else { 7 }
    }

    /// Everything that ties objects to the ground: worn earth, then all shadows in one buffer.
    fn settle(&self, art: &mut Art, s: &Scene, list: &[(i32, Thing)], scale: f32) {
        let map = &s.w.map;
        // Screen corners of a rectangle of ground around a point.
        let area = |x: f32, y: f32, rx: f32, ry: f32| [(-rx, -ry), (rx, -ry), (rx, ry), (-rx, ry)].map(|(a, b)| vec2(x + a, y + b));
        let on = |q: [Vec2; 4]| q.map(|p| self.cam.project(map, p.x, p.y));
        // Pieces of a plot as places relative to its middle, and their corners on screen. The pictures of small things do not
        // bend with a slope, so their ground may not either: they would hover over their own shadow.
        let laid = |art: &Art, p: town::Plot, c: Vec2, k: f32| -> Vec<([Vec2; 4], [Vec2; 4], [Vec2; 4])> {
            let size = p.tiles * k;
            let (small, foot) = (size < 1.5, self.cam.project(map, c.x, c.y) - self.cam.flat(c.x, c.y));
            let n = if small { 1 } else { self.folds(map, c, size / 2.0 + 0.6) };
            art.spread(p, k, n).map(|(q, uv)| (q, uv, q.map(|d| if small { foot + self.cam.flat(c.x + d.x, c.y + d.y) } else { self.cam.project(map, c.x + d.x, c.y + d.y) }))).collect()
        };
        let earth = |x: f32, y: f32| match ground_kind(map, x, y) as i32 { 2 => Color::new(0.98, 0.98, 1.0, 0.7), _ => Color::new(0.88, 0.90, 0.92, 0.85) };
        let plots: Vec<(Spr, Vec2, f32)> = list.iter().flat_map(|l| self.plots(art, s.w, l.1)).collect();
        art.begin_decals();
        for &(spr, c, k) in &plots {
            let (p, light) = (art.plot(spr).unwrap(), self.light(map, c.x, c.y));
            if ground_kind(map, c.x, c.y) == 3.0 { continue }
            for (q, uv, to) in laid(art, p, c, k) { art.wear(to, uv, q.map(|d| (c + d) / 6.0), earth(c.x, c.y), light) }
        }
        for &(_, thing) in list {
            if let Thing::Wall(i) = thing {
                let (Some(q), p) = (self.walls.bed(i), self.walls.at(i)) else { continue };
                if ground_kind(map, p.x, p.y) < 3.0 { art.patch(on(q), q.map(|p| p / 6.0), 3.0, Color::new(0.88, 0.90, 0.92, 0.8), self.light(map, p.x, p.y)) }
                continue;
            }
            let (x, y, r, round) = match thing {
                Thing::Res(t) if map.climate[t] != SNOW && (map.res[t] == R_BERRY || (map.res[t] == R_TREE && !art.low())) => {
                    let (x, y) = map.xy(t);
                    let j = if map.res[t] == R_TREE { jitter(x, y) } else { vec2(0.15, 0.15) };
                    (x as f32 + 0.5 + j.x, y as f32 + 0.5 + j.y, if map.res[t] == R_TREE { 0.6 } else { 0.85 }, 2.0)
                }
                Thing::Prop(id, i) => { let Some((_, p)) = prop(map, s.w.get(id).unwrap(), i) else { continue }; (p.x, p.y, 0.45, 2.0) }
                _ => continue,
            };
            let q = area(x, y, r, r);
            // Earth takes its colour from the ground around it.
            if ground_kind(map, x, y) == 3.0 { continue }
            let c = if matches!(thing, Thing::Res(t) if map.res[t] == R_TREE) && ground_kind(map, x, y) < 2.0 { Color::new(0.68, 0.70, 0.70, 0.75) } else { earth(x, y) };
            art.patch(on(q), q.map(|p| p / 6.0), round, c, self.light(map, x, y));
        }

        art.begin_shadows(scale);
        // What throws a shadow of its outline: sprite, ground point, size, mirroring.
        let caster = |art: &Art, thing: Thing| Some(match thing {
            Thing::Res(t) if matches!(map.res[t], R_TREE | R_BERRY) => {
                let (spr, _, k, flip) = self.res_pose(art, s.w, t)?;
                let (x, y) = map.xy(t);
                let j = match map.res[t] { R_TREE => jitter(x, y), R_BERRY => vec2(0.2, 0.2), _ => Vec2::ZERO };
                (spr, vec2(x as f32 + 0.5, y as f32 + 0.5) + j, k, flip)
            }
            Thing::Deco(t) if !art.low() && map.terrain[t] < WATER => {
                let ((x, y), d) = (map.xy(t), self.deco[t].unwrap());
                (art.get(d.name), vec2(x as f32 + d.dx, y as f32 + d.dy), d.k, false)
            }
            Thing::Prop(id, i) => { let (n, p) = prop(map, s.w.get(id).unwrap(), i)?; (art.get(n), p, 0.85, false) }
            Thing::Relic(_) => { let (spr, p, k) = landmark(art, s.w, thing)?; (spr, p, k, false) }
            Thing::Grazing(id, i) => { let (spr, p, k) = self.grazing(art, s.w, s.w.get(id).unwrap(), i); (spr, p, k, false) }
            Thing::Ent(id) => {
                let e = s.w.get(id).unwrap();
                let p = self.motion.at(e);
                // What floats has a reflection instead.
                if e.kind.is_building() || e.kind.is_ship() || wading(map, p) { return None }
                let (spr, k) = self.pose(art, s, e);
                (spr, p + self.motion.poise(e).0, k, false)
            }
            // The shadow shrinks as a unit falls, and goes when the body fades.
            Thing::Body(i) => {
                let b = &self.bodies[i];
                let (name, dir) = b.fall?;
                if wading(map, vec2(b.x, b.y)) || self.light(map, b.x, b.y) < 0.6 || b.until - self.time < 1.0 { return None }
                let (spr, d, k) = b.lying(art, name, dir, self.time);
                (spr, d, k, false)
            }
            _ => return None,
        }).filter(|c: &(Spr, Vec2, f32, bool)| art.plot(c.0).is_none());
        enum Cast { Plot(Spr, Vec2, f32), Outline(Spr, Vec2, f32, bool), Wall(usize) }
        let g = Ground { cam: &self.cam, map };
        let mut casts: Vec<(f32, Cast)> = plots.into_iter().map(|(spr, c, k)| (c.dot(RAY), Cast::Plot(spr, c, k))).collect();
        for &(_, thing) in list {
            if let Thing::Wall(i) = thing {
                let p = self.walls.at(i);
                self.walls.touch(art, &g, i, self.light(map, p.x, p.y).min(1.0));
                casts.push((p.dot(RAY), Cast::Wall(i)));
            } else if let Some((spr, p, k, flip)) = caster(art, thing) {
                let f = art.frame(spr);
                // Low, wide things are not as deep as they are broad; starting a little behind the foot leaves no gap.
                let c = p - ACROSS * (f.w * 0.5 - if flip { f.w - f.ax } else { f.ax }) * k * 0.5 - vec2(0.09, 0.05) * k;
                // A raised sword does not widen the shade underfoot.
                let r = if f.ay == f.h { f.w * k / ART * 0.45 } else { (f.w * k / ART * 0.30).min(0.42) }.clamp(0.16, 0.6);
                art.soft(on(area(c.x, c.y, r, r)), 2.0, 0.3, self.light(map, p.x, p.y).min(1.0));
                casts.push((p.dot(RAY), Cast::Outline(spr, c, k, flip)));
            }
        }
        // Up the light: where shadows overlap, the one that reaches highest comes last.
        casts.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
        for (_, cast) in casts {
            match cast {
                Cast::Plot(spr, c, k) => {
                    let (p, light) = (art.plot(spr).unwrap(), self.light(map, c.x, c.y).min(1.0));
                    let size = p.tiles * k;
                    // Water swallows part of a shadow.
                    let dim = if ground_kind(map, c.x, c.y) == 3.0 { 0.6 } else { 1.0 };
                    for (q, uv, to) in laid(art, p, c, k) { art.lay(to, uv, q.map(|d| town::reach(d, size)), light, dim) }
                }
                Cast::Outline(spr, c, k, flip) => {
                    let f = art.frame(spr);
                    let side = ACROSS * (f.w * 0.5).min(f.h * 0.42) * k;
                    let (top, low) = (c + SUN * f.ay * k, c - SUN * (f.h - f.ay) * k);
                    let (high, foot) = (f.ay * k / UP, (f.ay - f.h) * k / UP);
                    art.mask(on([top + side, top - side, low - side, low + side]), spr, flip, self.light(map, c.x, c.y).min(1.0), [high, high, foot, foot]);
                }
                Cast::Wall(i) => { let p = self.walls.at(i); self.walls.shade(art, &g, s.w, i, self.light(map, p.x, p.y).min(1.0)) }
            }
        }
        art.lay_shadows();
    }

    /// An animal in the yard of a pasture: they only show what the place is for. Picture, place and scale.
    fn grazing(&self, art: &Art, w: &World, e: &Ent, i: u8) -> (Spr, Vec2, f32) {
        let u = &art.units[sheet(w.fauna.herd[(e.food == 1) as usize])];
        let own = self.time * 0.6 + (e.id * 3 + i as u32) as f64 * 1.7;
        (u.at(scatter(e.id as i32, i as i32, 61) as i32, Clip::Idle, (own * 8.0) as usize % u.len(Clip::Idle)), vec2(e.x as f32, e.y as f32) / FP as f32 + HERD[i as usize], u.scale)
    }

    /// Screen position, reach and strength of every fire: burning buildings and camp fires.
    fn fires(&self, s: &Scene, list: &[(i32, Thing)]) -> Vec<(Vec2, f32, f32)> {
        let z = self.cam.zoom;
        list.iter().filter_map(|&(_, thing)| {
            let (id, x, y, r, a) = match thing {
                Thing::Ent(id) => {
                    let e = s.w.get(id)?;
                    let size = BASE[e.kind as usize].size as f32;
                    let burn = fire::blaze(fire::harm(e.hp, s.w.stat(e).hp));
                    if size == 0.0 || !e.done || burn == 0.0 || e.kind.is_wall() || e.kind == Kind::Farm { return None }
                    (id, e.x as f32 / FP as f32 + size * 0.55, e.y as f32 / FP as f32 + size * 0.55, size * (52.0 + 26.0 * burn), 0.14 + 0.20 * burn)
                }
                Thing::Prop(id, i) => { let (n, p) = prop(&s.w.map, s.w.get(id)?, i)?; if n != "campfire" { return None } (id, p.x, p.y, 70.0, 0.5) }
                _ => return None,
            };
            let flicker = 0.85 + 0.15 * (self.time * 9.0 + id as f64).sin() as f32 * (self.time * 5.3 + id as f64 * 1.7).sin() as f32;
            Some((self.cam.project(&s.w.map, x, y), r * z, a * flicker * self.light(&s.w.map, x, y)))
        }).collect()
    }

    /// How deep snow lies on a thing, 0 to 9.
    fn snow_on(&self, s: &Scene, thing: Thing) -> f32 {
        let m = &s.w.map;
        let of = |e: &Ent| if e.kind.is_building() && (e.done || e.kind != Kind::Farm) { (m.tile_at(e.x, e.y), 1.0) } else { (0, 0.0) };
        let (t, part) = match thing {
            // Winter trees are painted with their snow, and ore must stay in sight.
            Thing::Res(t) => (t, match m.res[t] { R_GOLD | R_STONE => 0.6, R_BERRY => 1.0, _ => 0.0 }),
            Thing::Deco(t) => (t, 1.0),
            Thing::Ent(id) | Thing::Prop(id, _) | Thing::Tuft(id, _) | Thing::Fence(id) => s.w.get(id).map_or((0, 0.0), of),
            Thing::Wall(i) => { let p = self.walls.at(i); (m.tile_at((p.x * FP as f32) as i32, (p.y * FP as f32) as i32), 1.0) }
            _ => return 0.0,
        };
        (self.pixels[t * 4 + SNOW as usize] as f32 / 255.0 * 9.0 * part).round()
    }

    /// Flakes between the viewer and the land, fixed to the world so that they stay behind when the view moves.
    fn snowfall(&self, art: &mut Art, m: &Map) {
        if !self.snowing || self.cam.zoom < 0.3 { return }
        let (size, z) = (vec2(screen_width(), screen_height()) + 40.0, self.cam.zoom);
        let origin = self.cam.flat(0.0, 0.0);
        for i in 0..if art.low() { 90 } else { 320 } {
            let r = |n| trait_of(i, n);
            let near = 0.6 + 0.9 * r(81);
            let drift = vec2(26.0 + 18.0 * (self.time * 0.6 + i as f64).sin() as f32, 58.0) * near * self.time as f32;
            let p = (origin * near.min(1.0) + vec2(r(82) * 9000.0, r(83) * 7000.0) + drift).rem_euclid(size) - 20.0;
            let g = self.cam.unflat(p);
            let (x, y) = (g.x as i32, g.y as i32);
            if g.x < 0.0 || g.y < 0.0 || !m.inside(x, y) { continue }
            let t = m.idx(x, y);
            let a = self.pixels[t * 4 + SNOW as usize] as f32 / 255.0 * self.fog[t];
            if a > 0.1 { let r = 1.9 * near * z.clamp(0.6, 1.3); art.puff(p, r, r, Color::new(0.95, 0.97, 1.0, 0.85 * a), 0.9) }
        }
    }

    /// How far the buildings in sight shoot, and the one about to be placed. The ring follows the land.
    fn draw_ranges(&self, art: &mut Art, s: &Scene, list: &[(i32, Thing)]) {
        let ring = |art: &mut Art, c: Vec2, r: f32, color: Color| {
            const N: usize = 72;
            let p: [Vec2; N] = std::array::from_fn(|i| { let q = c + Vec2::from_angle(i as f32 / N as f32 * std::f32::consts::TAU) * r; self.cam.project(&s.w.map, q.x, q.y) });
            for i in 0..N { art.line(p[i], p[(i + 1) % N], 3.4, Color::new(0.0, 0.0, 0.0, 0.25)); art.line(p[i], p[(i + 1) % N], 1.6, color) }
        };
        if self.ranges {
            for e in list.iter().filter_map(|l| if let Thing::Ent(id) = l.1 { s.w.get(id) } else { None }).filter(|e| e.kind.is_building() && e.done) {
                let r = s.w.stat(e).range as f32 / 10.0;
                if r > 0.0 { ring(art, vec2(e.x as f32, e.y as f32) / FP as f32, r, Color { a: 0.65, ..tint(e.owner) }) }
            }
        }
        // Who stands in here holds the hill.
        if let Some((x, y)) = s.w.hill.filter(|_| list.iter().any(|l| l.1 == Thing::Monument)) {
            let c = s.w.clocks.first().and_then(|c| s.w.players.iter().position(|p| p.team == c.team)).map_or(WHITE, |p| TEAM[p % 8]);
            ring(art, vec2(x as f32, y as f32) / FP as f32, sim::victory::HILL_REACH as f32 / FP as f32, Color { a: 0.8, ..c });
        }
        if let Some((kind, spots)) = &s.ghost {
            let (r, half) = (s.w.players[s.me as usize].stats[*kind as usize].range as f32 / 10.0, BASE[*kind as usize].size as f32 / 2.0);
            if r > 0.0 { for &(x, y) in spots { ring(art, vec2(x as f32, y as f32) + half, r, Color::new(1.0, 1.0, 0.92, 0.8)) } }
        }
    }

    fn dark_around(&self, n: i32, x: i32, y: i32) -> bool {
        [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (1, -1), (-1, 1)].iter().all(|(a, b)| {
            let (x, y) = (x + a, y + b);
            x < 0 || y < 0 || x >= n || y >= n || self.fog[(y * n + x) as usize] < 0.01
        })
    }
    /// The same without steps from tile to tile.
    fn dimmed(&self, m: &Map, p: Vec2) -> f32 {
        let (x, y) = (p.x - 0.5, p.y - 0.5);
        let (i, j, u, v) = (x.floor(), y.floor(), x - x.floor(), y - y.floor());
        let at = |a: f32, b: f32| self.fog[m.idx((i + a).clamp(0.0, m.n as f32 - 1.0) as i32, (j + b).clamp(0.0, m.n as f32 - 1.0) as i32)];
        (at(0.0, 0.0) * (1.0 - u) + at(1.0, 0.0) * u) * (1.0 - v) + (at(0.0, 1.0) * (1.0 - u) + at(1.0, 1.0) * u) * v
    }
    fn light(&self, m: &Map, x: f32, y: f32) -> f32 { self.fog[m.tile_at((x * FP as f32) as i32, (y * FP as f32) as i32)] }

    fn draw_borders(&self, art: &mut Art, w: &World, tiles: impl Iterator<Item = (i32, i32)>) {
        let m = &w.map;
        for (x, y) in tiles {
            let t = m.idx(x, y);
            let c = w.control[t];
            if x + 1 >= m.n || y + 1 >= m.n || self.fog[t] < 0.3 { continue }
            for (o, a, b) in [(w.control[t + 1], (x + 1, y), (x + 1, y + 1)), (w.control[t + m.n as usize], (x, y + 1), (x + 1, y + 1))] {
                if o == c { continue }
                let (p, q) = (self.cam.project(m, a.0 as f32, a.1 as f32), self.cam.project(m, b.0 as f32, b.1 as f32));
                // Dashes; two colours where realms touch.
                for (who, f) in [(c, 0.05), (o, 0.55)] {
                    if who > 0 { art.line(p.lerp(q, f), p.lerp(q, f + 0.38), 2.2, Color { a: 0.55, ..TEAM[(who - 1) as usize % 8] }) }
                }
            }
        }
    }

    /// Tile lines following the terrain: near the cursor while placing a building, or everywhere if switched on.
    fn draw_grid(&self, art: &mut Art, s: &Scene, tiles: impl Iterator<Item = (i32, i32)>) {
        let m = &s.w.map;
        let ghost = s.ghost.as_ref().and_then(|(k, v)| v.last().map(|p| (*k, *p)));
        // Lines closer together than this turn into haze.
        if ghost.is_none() && self.cam.zoom < 0.45 { return }
        const R: f32 = 11.0;
        for (x, y) in tiles {
            let t = m.idx(x, y);
            if self.fog[t] < 0.1 { continue }
            let mut a = if s.grid { 0.16 } else { 0.0 };
            if let Some((k, (gx, gy))) = ghost {
                let half = BASE[k as usize].size as f32 / 2.0;
                let d = vec2(x as f32 + 0.5 - gx as f32 - half, y as f32 + 0.5 - gy as f32 - half).length();
                a = (0.42 * (1.0 - d / R)).max(a);
                if d < R && (m.occ[t] != 0 || !matches!(m.res[t], R_NONE | R_FISH)) {
                    art.poly([(0, 0), (1, 0), (1, 1), (0, 1)].map(|(i, j)| self.cam.project(m, (x + i) as f32, (y + j) as f32)), Color::new(1.0, 0.25, 0.15, 0.22 * (1.0 - d / R)));
                }
            }
            if a < 0.02 { continue }
            let p = |i, j| self.cam.project(m, (x + i) as f32, (y + j) as f32);
            let c = Color::new(1.0, 1.0, 0.92, a);
            art.line(p(0, 0), p(1, 0), 1.0, c);
            art.line(p(0, 0), p(0, 1), 1.0, c);
        }
    }

    fn deco_pose(&self, art: &Art, m: &Map, t: usize) -> (Spr, Vec2, f32) {
        let (x, y) = m.xy(t);
        let d = self.deco[t].unwrap();
        (art.get(d.name), self.cam.project(m, x as f32 + d.dx, y as f32 + d.dy), d.k)
    }

    /// Sprite, ground point, size and mirroring of a natural resource, or None while it is hidden.
    fn res_pose(&self, art: &Art, w: &World, t: usize) -> Option<(Spr, Vec2, f32, bool)> {
        let m = &w.map;
        let (x, y) = m.xy(t);
        let r = m.res[t];
        let salt = (x as usize * 7349 ^ y as usize * 9151) % 997;
        let (mut px, mut py) = (x as f32 + 0.5, y as f32 + 0.5);
        let mut k = 1.0;
        let spr = match r {
            R_TREE => {
                (px, py) = (px + jitter(x, y).x, py + jitter(x, y).y);
                k = (1.15 + (salt % 9) as f32 * 0.05) * if self.small_trees { 0.5 } else { 1.0 };
                tree(art, m, x, y)
            }
            R_ROCK | R_CLIFF => return None,
            // Three rocks, each full, half dug and nearly spent on the same foot, so a mine sinks without shifting.
            R_GOLD | R_STONE => {
                let stage = match m.amount[t] as f32 / full_amount(r) as f32 { a if a > 0.6 => 0, a if a > 0.25 => 1, _ => 2 };
                art.get(MINES[(r == R_STONE) as usize][scatter(x, y, 7) as usize % 3][stage])
            }
            R_BERRY => art.get(["berries", "berries1"][salt / 2 % 2]),
            _ => { k = 0.8; art.fish[m.species(t)] }
        };
        if r == R_FISH && self.fog[t] < 0.6 { return None }
        // Bushes shrink as they run out.
        if r == R_BERRY { k = 0.72 + 0.33 * (m.amount[t] as f32 / full_amount(r) as f32).min(1.0) }
        let sink = if r == R_BERRY { 0.4 } else { 0.0 };
        // Only animals are mirrored: trees, bushes and rocks are clearly painted with light from the left.
        Some((spr, self.cam.project(m, px + sink, py + sink), k, salt % 2 == 1 && r == R_FISH))
    }

    fn draw_res(&self, art: &mut Art, w: &World, t: usize, scale: f32, glow: f32) {
        let (m, r) = (&w.map, w.map.res[t]);
        let Some((spr, p, k, flip)) = self.res_pose(art, w, t) else { return };
        let (x, y) = m.xy(t);
        if r == R_FISH { self.shoal(m, t, p, scale, glow).leap(art, spr); return }
        if matches!(r, R_GOLD | R_STONE) { art.block(spr, p, scale * k, WHITE, self.fog[t].max(0.02) * glow, 0.0, Part::Whole) } else { art.stand(spr, p, scale * k, flip, WHITE, self.fog[t].max(0.02) * glow, ground_kind(m, x as f32, y as f32)) }
        if m.deep[t] && matches!(r, R_GOLD | R_STONE) { art.ring(p, 30.0 * self.cam.zoom, 2.0, Color::new(1.0, 0.8, 0.3, 0.7)) }
    }

    /// Reeds and lilies: reeds bend in the wind with their feet in the water, pads lie flat and drift.
    fn plant(&self, t: usize, spr: Spr, p: Vec2, k: f32, then: impl FnOnce(&water::Afloat)) {
        let d = self.deco[t].unwrap();
        let own = self.time as f32 + t as f32 * 0.37;
        let light = self.fog[t] * d.light;
        let (at, lean, sink) = match d.name {
            "reeds" => (p, (own * 1.1).sin() * 0.035 + (own * 2.3).sin() * 0.012, 6.0),
            // Never reached by the water: flat things float on it.
            "lilies" => (p + vec2((own * 0.6).sin() * 1.6, (own * 0.9).sin() * 0.9) * k, 0.0, -1.0),
            // Stones on the bottom.
            _ => (p, 0.0, 60.0),
        };
        let half = 26.0 * k;
        then(&water::Afloat { spr, at, scale: k, flip: false, color: WHITE, light, lean, charred: 0.0, cuts: 2, line: &|x| Some(at.y - (sink - 3.0 * (1.0 - (x / half).powi(2)).max(0.0)) * k) });
    }

    fn shoal(&self, m: &Map, t: usize, at: Vec2, scale: f32, glow: f32) -> water::Shoal {
        water::Shoal { id: t as u32, sort: m.species(t), at, scale, left: (m.amount[t] as f32 / m.fill(t) as f32).min(1.0), light: self.fog[t].max(0.02) * glow, time: self.time }
    }

    /// Sprite, middle of the plan, scale and width of a building that can burn.
    fn burning(&self, art: &Art, s: &Scene, e: &Ent, scale: f32) -> Option<(Spr, Vec2, f32, f32)> {
        let size = BASE[e.kind as usize].size as f32;
        if size == 0.0 || !e.done || e.kind.is_wall() || e.kind == Kind::Farm { return None }
        let spr = facade(art, s.w, e);
        Some((spr, self.cam.project(&s.w.map, e.x as f32 / FP as f32, e.y as f32 / FP as f32), scale * art.fit(spr, size), size))
    }

    /// Wakes, foam and reflections: all that lies in the surface of the water.
    fn under(&mut self, art: &mut Art, s: &Scene, list: &[(i32, Thing)], scale: f32) {
        let map = &s.w.map;
        let cam = Camera { ground: vec![], ..self.cam };
        // Water has no height, so the way back from the screen is direct.
        let sea = |p: Vec2| { let q = cam.unflat(p); water::wet(map, q.x, q.y) };
        for &(_, thing) in list {
            match thing {
                Thing::Ent(id) => {
                    let e = s.w.get(id).unwrap();
                    let pos = self.motion.at(e);
                    let light = self.light(map, pos.x, pos.y).max(0.35);
                    let color = tint(e.owner);
                    if e.kind.is_ship() {
                        let speed = self.wakes.note(id, pos, self.time);
                        let p = self.cam.project(map, pos.x, pos.y);
                        self.wakes.draw(art, id, pos, self.time, light, |q| self.cam.project(map, q.x, q.y));
                        self.ship(art, s.w, e, p, scale, light).under(art, self.time, speed, pos, sea);
                    } else if wading(map, pos) && !e.kind.is_building() {
                        let (spr, k) = self.pose(art, s, e);
                        let (p, r) = (self.cam.project(map, pos.x, pos.y), units::body(e.kind) as f32 / FP as f32 * 62.0 * scale);
                        wader(spr, p, scale * k, scale, color, light, |a| a.reflect(art, sea));
                        water::around(art, p - vec2(0.0, 7.0 * scale), vec2(r, 0.0), vec2(0.0, r * 0.5), pos, 0.35, light, 0.7);
                    } else if e.kind == Kind::Dock && e.done {
                        let Some((spr, mid, k, size)) = self.burning(art, s, e, scale) else { continue };
                        let foot = mid + vec2(0.0, size * TH * self.cam.zoom / 2.0);
                        let line = water::block_line(map, pos + size / 2.0, foot, TW * self.cam.zoom, 9.0 * scale);
                        water::Afloat { spr, at: mid, scale: k, flip: false, color, light, lean: 0.0, charred: 0.0, cuts: 16, line: &line }.reflect(art, sea);
                    }
                }
                Thing::Deco(t) if map.terrain[t] >= WATER => {
                    let (spr, p, k) = self.deco_pose(art, map, t);
                    let d = self.deco[t].unwrap();
                    if d.name == "pebbles" { continue }
                    let k = scale * k;
                    let (x, y) = map.xy(t);
                    if d.name == "reeds" { self.plant(t, spr, p, k, |a| a.reflect(art, sea)) }
                    let (r, up) = if d.name == "reeds" { (17.0, 6.0) } else { (27.0, 13.0) };
                    water::around(art, p - vec2(0.0, up * k), vec2(r * k, 0.0), vec2(0.0, r * k * 0.5), vec2(x as f32 + d.dx, y as f32 + d.dy), 0.0, self.fog[t], if d.name == "reeds" { 0.7 } else { 0.5 });
                }
                Thing::Res(t) if map.res[t] == R_FISH => {
                    let Some((_, p, ..)) = self.res_pose(art, s.w, t) else { continue };
                    // Broken water shows from afar where they are.
                    let ((x, y), r) = (map.xy(t), 34.0 * scale);
                    water::around(art, p, vec2(r, 0.0), vec2(0.0, r * 0.5), vec2(x as f32, y as f32), 0.25, self.fog[t], 0.5);
                    self.shoal(map, t, p, scale, if s.lit.contains(&Some(t)) { 1.45 } else { 1.0 }).swim(art);
                }
                _ => {}
            }
        }
    }

    fn draw_ent(&mut self, art: &mut Art, s: &Scene, e: &Ent, scale: f32) {
        let screen = Rect::new(0.0, 0.0, screen_width(), screen_height());
        let map = &s.w.map;
        let z = self.cam.zoom;
        let pos = self.motion.at(e);
        let p = self.cam.project(map, pos.x, pos.y);
        let color = tint(e.owner);
        let light = self.light(map, pos.x, pos.y).max(0.35);
        let st = s.w.stat(e);
        let size = BASE[e.kind as usize].size;
        let bounds;
        if size > 0 {
            let spr = facade(art, s.w, e);
            let k = scale * art.fit(spr, size as f32);
            let p = p + self.fray.jolt(pos, size as f32 / 2.0, self.time) * z;
            bounds = art.bounds(spr, p, k, false);
            if e.kind != Kind::Farm {
                let harm = if e.done && !e.kind.is_wall() { fire::harm(e.hp, st.hp) } else { 0.0 };
                art.block(spr, p, k, color, light, harm, match e.kind { Kind::Dock if e.done => Part::Wet, Kind::Pasture if e.done => Part::Back, _ => Part::Whole });
                let built = e.work as f32 / e.need.max(1) as f32;
                // First the ground is laid out.
                if !e.done && built > 0.08 && (!e.kind.is_wall() || matches!(e.kind, Kind::Tower | Kind::BombardTower)) {
                    let whole = front(art, s.w, e.kind, e.owner, e.x, e.y);
                    art.rising(whole, p, scale * art.fit(whole, size as f32), color, light, (built - 0.08) / 0.92);
                }
                if e.done && !e.kind.is_wall() { fire::flames(art, e.id, spr, p, k, size as f32, fire::blaze(harm), self.time, light) }
                for &(r, unit, c) in &self.painted { if r.overlaps(&bounds) { art.silhouette(unit, r, spr, bounds, Color { a: 1.0, ..c }) } }
            }
        } else {
            let (spr, k) = self.pose(art, s, e);
            let base = scale;
            let scale = scale * k;
            let p = if e.carcass() { centred(art, spr, p, scale) } else { p };
            if e.kind.is_ship() {
                let speed = self.wakes.note(e.id, pos, self.time);
                self.ship(art, s.w, e, p, scale, light).draw(art, self.time, speed);
            } else if wading(map, pos) { wader(spr, p, scale, base, color, light, |a| a.draw(art)) } else {
                let ((shift, lean), kind) = (self.motion.poise(e), ground_kind(map, pos.x, pos.y));
                let (feet, face) = (pos + shift, vec2(e.face.0 as f32, e.face.1 as f32) / 1024.0);
                let on = |q: Vec2, high: f32| self.cam.project(map, q.x, q.y) - vec2(0.0, high * UP * base);
                let fine = z > 0.42 && screen.contains(p);
                let (rider, speed) = (BASE[e.kind as usize].class & class::CAV != 0, self.motion.speed(e));
                if fine && !art.low() && rider && speed > 0.8 && self.fray.room(Sort::Hooves, e.id) { fray::hooves(art, e.id, self.time, speed, z, light, kind, |back, side| on(feet - face * back + face.perp() * side, 0.0)) }
                art.stand_charred(spr, if e.carcass() { p } else { on(feet, 0.0) }, scale, false, color, light, kind, 0.0, lean);
                if fine && e.anim == Anim::Fight && e.kind.is_military() && st.range == 0 {
                    let b = Blow::of(s.w, e, s.alpha);
                    let (t, no) = if b.left < 2.0 { (-b.left, b.no.wrapping_add((b.since + b.left).round() as u32)) } else { (b.since, b.no) };
                    if t < 2.4 && !art.low() && cuts(e.kind) && self.fray.room(Sort::Sweep, e.id ^ no << 8) { fray::sweep(art, face, t, backhand(e, no), rider, light, |q, high| on(feet + q, high)) }
                    let no = e.id ^ no << 8;
                    if (0.0..fray::CLASH).contains(&t) && self.fray.room(Sort::Clash, no) {
                        let foe = s.w.get(if let Order::Attack(id) = e.order { id } else { e.target });
                        let on_what = foe.map_or(Matter::Steel, |f| fray::matter(f.kind, no));
                        let high = if e.kind == Kind::Ram { 0.35 } else if rider { 0.68 } else { 0.55 } + 0.25 * trait_of(no, 43);
                        let ahead = match e.kind { Kind::Ram => 0.95, _ if rider => 0.65, _ => 0.45 };
                        let way = (on(feet + face, 0.0) - on(feet, 0.0)).normalize_or_zero();
                        let spot = match foe { Some(f) if !f.kind.is_building() => pos.lerp(self.motion.at(f), 0.6), _ => pos + face * ahead };
                        self.fray.clashes.push(fray::Clash { at: on(spot, high), way, age: t, no, on: on_what, light, size: 1.0 });
                    }
                }
            }
            // Workers crowd on one spot; their outlines would add up to a solid block. Neighbours are drawn in succession.
            let b = art.bounds(spr, p, scale, false);
            if !self.painted.iter().rev().take(12).any(|q| q.0.center().distance_squared(b.center()) < 60.0 * z * z) { self.painted.push((b, spr, color)) }
            if e.kind.is_livestock() && e.owner != NOBODY && !e.carcass() {
                // Shepherds mark the fleece with dye, and a ring spreads when an animal is found or stolen.
                let back = p - vec2(0.0, b.h * 0.62);
                art.puff(back, 12.0 * scale, 8.0 * scale, Color { r: color.r * light, g: color.g * light, b: color.b * light, a: 0.8 }, 1.0);
                if let Some(t) = self.motion.claimed(e, self.time) { art.ring(p, (12.0 + 26.0 * t) * z, 2.5, Color { a: 1.0 - t, ..color }) }
            }
            bounds = if e.kind.is_ship() { Rect { h: p.y + 26.0 * scale - b.y, ..b } } else {
                // From the standing figure, so that health bars and clicks do not follow every swing of a weapon. What lies is clicked where it lies.
                if e.carcass() { b } else { art.bounds(art.units[look(s.w, e)].at(self.motion.dir(e), Clip::Idle, 0), p, scale, false) }
            };
            if e.capture && e.owner == s.me { art.ring(p, 15.0 * z, 1.5, Color::new(1.0, 0.6, 0.1, 0.9)) }
        }
        if s.w.sees(s.me, e) || s.reveal || e.owner == s.me { self.boxes.push((bounds, e.id)) }
        let (picked, health) = (s.sel.contains(&e.id), e.hp as f32 / st.hp.max(1) as f32);
        let since = e.hit_from.iter().max().filter(|h| **h > 0).map_or(u32::MAX, |h| s.w.tick.saturating_sub(*h));
        use crate::settings::Bars;
        let (always, hurt) = (self.bars == Bars::Always, self.bars != Bars::Picked);
        if size > 0 {
            if picked || s.hover == e.id || (e.done && (always || (hurt && health < 1.0 && since < 80))) {
                let w = (size as f32 * 24.0 * z).max(16.0);
                bar(art, p.x - w / 2.0, bounds.y - 6.0, w, health, None);
            }
        } else if s.hover == e.id || always || if z > 0.42 { picked || (hurt && health < 1.0 && since < 30) } else { health < if picked { 1.0 } else { 0.35 } && (picked || (hurt && since < 30)) } {
            // Thin, so that a battle shows soldiers and not bars. From afar only the wounded matter.
            let w = (24.0 * z).max(12.0);
            strip(art, bounds.x + bounds.w / 2.0 - w / 2.0, bounds.y - 3.0, w, 2.0, 0.5, health, None);
        }
        if !e.done && size > 0 && !e.kind.is_wall() {
            let w = size as f32 * 24.0 * z;
            bar(art, p.x - w / 2.0, bounds.y - 6.0, w, e.work as f32 / e.need.max(1) as f32, Some(Color::new(0.95, 0.75, 0.25, 1.0)));
        }
    }

    /// Health of walls worth showing, and the padlocks of the player's gates.
    fn draw_signs(&self, art: &mut Art, s: &Scene) {
        let z = self.cam.zoom;
        for e in s.w.iter().filter(|e| e.kind.is_wall() && (e.owner == s.me || s.reveal || s.w.sees(s.me, e))) {
            let near = s.sel.contains(&e.id) || s.hover == e.id;
            let hit = e.hit_from.iter().any(|h| *h > 0 && s.w.tick.saturating_sub(*h) < 80);
            let locked = e.kind.is_gate() && e.locked && !s.w.hostile(e.owner, s.me);
            if !near && !locked && !(hit && e.done) { continue }
            let p = Walls::sign(&Ground { cam: &self.cam, map: &s.w.map }, e);
            let r = (30.0 * z).max(15.0);
            if e.done && (locked || (near && e.kind.is_gate() && !s.w.hostile(e.owner, s.me))) {
                art.puff(p, r * 0.9, r * 0.9, Color::new(0.05, 0.04, 0.03, 0.9), 1.0);
                art.icon(art.get(if e.locked { "i_lock" } else { "i_unlock" }), Rect::new(p.x - r * 0.62, p.y - r * 0.62, r * 1.24, r * 1.24), WHITE, 1.0);
            }
            if near || (hit && e.done) {
                let (w, max) = ((if e.kind.is_gate() { 72.0 } else { 26.0 } * z).max(16.0), s.w.stat(e).hp.max(1));
                let y = p.y + if e.kind.is_gate() { r * 0.8 } else { 62.0 * z };
                if e.done { bar(art, p.x - w / 2.0, y, w, e.hp as f32 / max as f32, None) } else { bar(art, p.x - w / 2.0, y, w, e.work as f32 / e.need.max(1) as f32, Some(Color::new(0.95, 0.75, 0.25, 1.0))) }
            }
        }
    }

    fn ship(&self, art: &Art, w: &World, e: &Ent, at: Vec2, scale: f32, light: f32) -> water::Ship {
        let dir = self.motion.dir(e);
        water::Ship { harm: fire::harm(e.hp, w.stat(e).hp), kind: e.kind, id: e.id, spr: art.ships[look(w, e)][dir as usize], dir, at, scale, color: tint(e.owner), light }
    }

    /// Sprite and size for what a unit is doing.
    fn pose(&self, art: &Art, s: &Scene, e: &Ent) -> (Spr, f32) {
        let dir = self.motion.dir(e);
        if e.kind.is_ship() { return (art.ships[look(s.w, e)][dir as usize].0, 1.0) }
        let u = &art.units[look(s.w, e)];
        let (clip, i) = self.motion.pose(s.w, e, s.alpha, self.time, |c| u.len(c));
        // No two quite the same height.
        (u.at(dir, clip, i), u.scale * (0.96 + 0.08 * trait_of(e.id, 6)))
    }

    fn draw_shots(&self, art: &mut Art, s: &Scene, scale: f32) {
        let (map, z) = (&s.w.map, self.cam.zoom);
        for a in &s.w.shots {
            let span = (a.lands - a.launched).max(1) as f32;
            // Those who loose together do not let go in the same instant, but all arrive in time.
            let late = (trait_of(a.prof.src ^ a.launched << 8, 48) * 2.0).min(span * 0.3);
            let t = (s.w.tick as f32 - 1.0 + s.alpha - a.launched as f32 - late) / (span - late);
            // The arrows of a volley leave one after another.
            if t < 0.0 { continue }
            let end = self.end(s.w, a, false);
            let f = self.flight(map, a, end, t.min(1.0));
            let light = self.light(map, f.over.x, f.over.y);
            if light < 0.8 { continue }
            let (here, way, kind) = (f.at, f.way, a.prof.kind);
            let heavy = fray::heavy(&a.prof);
            let size = if kind == Kind::Trebuchet { 15.0 } else if heavy { 10.5 } else { 2.0 };
            if kind != Kind::FireShip && (heavy || (z > 0.42 && !art.low())) {
                let q = self.flight(map, a, end, (t - 0.05).max(0.0)).shade;
                let spot = self.cam.project(map, f.shade.x, f.shade.y);
                fray::shade(art, spot, (spot - self.cam.project(map, q.x, q.y)).normalize_or_zero(), size, f.high, z);
            }
            let ago = |ticks: f32| self.flight(map, a, end, (t - ticks / span).clamp(0.0, 1.0)).at;
            if heavy {
                fray::trail(art, a.prof.src ^ a.launched, z, light, size, ago);
                fire::piece(art, fire::Piece::Stone, here, size * z, t * span * if kind == Kind::Trebuchet { 0.22 } else { 0.38 }, Color::new(0.80 * light, 0.77 * light, 0.72 * light, 1.0));
                // Takes the edge off its dark side, which flickers as it turns.
                art.puff(here, size * 0.95 * z, size * 0.95 * z, Color::new(0.52 * light, 0.49 * light, 0.44 * light, 0.55), 1.0);
            } else if a.prof.kind == Kind::FireShip {
                let mouth = self.flight(map, a, end, 0.0).at;
                for i in 0..8 { fire::flame(art, mouth.lerp(here, i as f32 / 7.0) + vec2(0.0, 8.0 * scale), i % 2, (24.0 + 5.0 * i as f32) * scale, i % 2 == 0, self.time * 1.6 + i as f64 * 2.3, WHITE) }
            } else {
                if z > 0.42 && !art.low() { fray::streak(art, here - way * 12.0 * z, ago(1.6), z, light) }
                fray::missile(art, kind, here, way, z, light, 1.0, Some(t * span * 0.11));
            }
        }
    }
}

/// Crosses out a tile that is taken, so that the colour is not all there is to see.
fn cross(art: &mut Art, t: [Vec2; 4]) { for i in 0..2 { for (w, c) in [(3.5, Color::new(0.0, 0.0, 0.0, 0.6)), (2.0, hues::mark(2))] { art.line(t[i].lerp(t[i + 2], 0.25), t[i].lerp(t[i + 2], 0.75), w, c) } } }

pub fn bar(art: &mut Art, x: f32, y: f32, w: f32, k: f32, c: Option<Color>) { strip(art, x, y, w, 4.0, 1.0, k, c) }
pub fn strip(art: &mut Art, x: f32, y: f32, w: f32, h: f32, edge: f32, k: f32, c: Option<Color>) {
    let k = k.clamp(0.0, 1.0);
    art.rect(x - edge, y - edge, w + 2.0 * edge, h + 2.0 * edge, Color::new(0.0, 0.0, 0.0, 0.75));
    let c = c.unwrap_or_else(|| hues::mark(if k > 0.6 { 0 } else if k > 0.3 { 1 } else { 2 }));
    art.rect(x, y, w * k, h, c);
}

/// A unit's picture for buttons and panels.
pub fn portrait(art: &Art, name: &str, kind: Kind) -> Spr { if kind.is_ship() { art.ships[name][1].0 } else { art.units[name].at(2, Clip::Idle, 0) } }

/// A technology's picture, and whether it is a step in a unit's line, which shows the unit it leads to.
pub fn tech_picture(art: &Art, civ: usize, i: usize) -> (Spr, bool) {
    let unit = if i == ELITE { Some(CIVS[civ].unique) } else { line(i).filter(|k| steps(*k).iter().any(|s| s.0 == i)) };
    match unit { Some(k) => (portrait(art, sheet_at(k, TechSet::default().with(i)), k), true), None => (art.get(&painting(i)), false) }
}

/// Screen-space minimap helper: a diamond map with north at the top.
/// The colour of a tile on the small map.
pub fn charted(m: &Map, t: usize) -> [u8; 3] {
    let kind = m.climate[t] as usize;
    match m.res[t] {
        R_TREE => return [[38, 66, 30], [112, 134, 132], [92, 92, 48], [22, 66, 34]][kind],
        R_GOLD => return [240, 200, 60], R_STONE => return [176, 176, 180], R_BERRY => return [190, 70, 90],
        R_ROCK | R_CLIFF => { let k = 100 + ((t * 7 + t / 13) % 6) as u32 * 6; return if kind == SNOW as usize { [186, 196, 214] } else { [94, 84, 76] }.map(|c: u32| (c * k / 115).min(255) as u8) }
        _ => {}
    }
    match m.terrain[t] {
        WATER => [44, 86, 130], SHALLOW => [86, 130, 150], SAND => [186, 168, 116],
        DIRT => [[116, 100, 66], [180, 180, 176], [150, 122, 78], [98, 92, 54]][kind],
        _ => [[82, 108, 52], [206, 212, 218], [172, 148, 98], [54, 106, 50]][kind],
    }
}

pub struct Mini { tex: Option<Texture2D>, at: u32, bytes: Vec<u8> }
impl Mini {
    pub fn new() -> Mini { Mini { tex: None, at: u32::MAX, bytes: vec![] } }
    pub fn draw(&mut self, w: &World, me: u8, reveal: bool, control: bool, c: Vec2, r: f32) {
        let n = w.map.n as usize;
        if self.at == u32::MAX || w.tick / 10 != self.at {
            self.at = w.tick / 10;
            self.bytes.resize(n * n * 4, 255);
            let team = w.players[me as usize].team;
            let vis = &w.vis[team as usize];
            for (t, px) in self.bytes.chunks_exact_mut(4).enumerate() {
                let mut c = charted(&w.map, t);
                if control && w.control[t] > 0 {
                    let k = TEAM[(w.control[t] - 1) as usize % 8];
                    c = [(c[0] as f32 * 0.5 + k.r * 127.0) as u8, (c[1] as f32 * 0.5 + k.g * 127.0) as u8, (c[2] as f32 * 0.5 + k.b * 127.0) as u8];
                }
                let l = if reveal || vis[t] == 2 { 100 } else if vis[t] == 1 { 62 } else { 0 };
                for i in 0..3 { px[i] = (c[i] as u32 * l / 100) as u8 }
            }
            for e in w.iter() {
                let mine = !w.hostile(me, e.owner);
                if !(reveal || mine || w.sees(me, e) || (e.kind.is_building() && e.seen >> team & 1 == 1)) || e.kind == Kind::Farm { continue }
                let k = tint(e.owner);
                if e.kind.is_gate() { for i in w.footprint(e) { self.bytes[i * 4..i * 4 + 3].copy_from_slice(&[(k.r * 255.0) as u8, (k.g * 255.0) as u8, (k.b * 255.0) as u8]) } continue }
                let (x, y) = (e.x / FP, e.y / FP);
                let h = (BASE[e.kind as usize].size / 2).max(if e.kind.is_building() { 0 } else { 1 });
                for ty in y - h..=y + h - (h > 0) as i32 { for tx in x - h..=x + h - (h > 0) as i32 {
                    if w.map.inside(tx, ty) { let i = w.map.idx(tx, ty) * 4; self.bytes[i..i + 3].copy_from_slice(&[(k.r * 255.0) as u8, (k.g * 255.0) as u8, (k.b * 255.0) as u8]) }
                } }
            }
            let gold = w.relics.iter().filter(|r| r.by == 0 && (reveal || r.seen >> team & 1 == 1)).map(|r| (r.x, r.y)).chain(w.hill.filter(|h| reveal || vis[w.map.tile_at(h.0, h.1)] > 0));
            for (x, y) in gold { for (a, b) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] { if w.map.inside(x / FP + a, y / FP + b) { let i = w.map.idx(x / FP + a, y / FP + b) * 4; self.bytes[i..i + 3].copy_from_slice(&[255, 236, 140]) } } }
            match &self.tex {
                Some(t) => t.update_from_bytes(n as u32, n as u32, &self.bytes),
                None => self.tex = Some(Texture2D::from_rgba8(n as u16, n as u16, &self.bytes)),
            }
        }
        let v = |x: f32, y: f32, u: f32, w: f32| Vertex::new(x, y, 0.0, u, w, WHITE);
        draw_mesh(&Mesh {
            vertices: vec![v(c.x, c.y - r / 2.0, 0.0, 0.0), v(c.x + r, c.y, 1.0, 0.0), v(c.x, c.y + r / 2.0, 1.0, 1.0), v(c.x - r, c.y, 0.0, 1.0)],
            indices: vec![0, 1, 2, 0, 2, 3], texture: self.tex.as_ref().map(|t| t.weak_clone()),
        });
    }
}

/// Finds the thing under the cursor: units first, then whatever building or resource stands there. Where several overlap, the
/// one whose middle is nearest; for `workers`, the animal they crowd around before any of them.
pub fn under(v: &View, w: &World, me: u8, mouse: Vec2, workers: bool) -> (u32, Option<usize>) {
    let best = v.boxes.iter().filter(|b| b.0.contains(mouse)).filter_map(|(r, id)| {
        let e = w.get(*id).filter(|e| !e.kind.is_building())?;
        Some((!(workers && e.carcass()), (mouse - r.center()).length() / r.w.max(r.h), *id))
    }).min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))).map(|x| x.2);
    if let Some(id) = best { return (id, None) }
    let g = v.cam.pick(&w.map, mouse);
    let t = w.map.idx(g.x as i32, g.y as i32);
    let team = w.players[me as usize].team;
    let known = |id: u32| w.get(id).is_some_and(|e| !w.hostile(me, e.owner) || e.seen >> team & 1 == 1);
    if known(w.map.occ[t]) { return (w.map.occ[t], None) }
    if v.fog[t] > 0.02 && !matches!(w.map.res[t], R_NONE | R_ROCK | R_CLIFF) { return (0, Some(t)) }
    // Tall sprites cover the tiles behind them.
    for (r, id) in v.boxes.iter().rev() {
        let core = Rect::new(r.x + r.w * 0.15, r.y + r.h * 0.12, r.w * 0.7, r.h * 0.85);
        if core.contains(mouse) && w.get(*id).is_some_and(|e| e.kind.is_building() && e.kind != Kind::Farm) { return (*id, None) }
    }
    let (x, y) = w.map.xy(t);
    for d in 1..=2 {
        if w.map.inside(x + d, y + d) {
            let u = w.map.idx(x + d, y + d);
            if v.fog[u] > 0.02 && (w.map.res[u] == R_TREE || (d == 1 && matches!(w.map.res[u], R_GOLD | R_STONE | R_BERRY))) { return (0, Some(u)) }
        }
    }
    (0, None)
}

/// Counts used by several panels.
pub fn tally(w: &World, me: u8) -> ([i32; 4], i32) {
    let mut by: HashMap<usize, i32> = HashMap::new();
    let mut idle = 0;
    for e in w.iter().filter(|e| e.owner == me && matches!(e.kind, Kind::Villager | Kind::FishingShip)) {
        match e.order {
            Order::Gather { r, .. } => *by.entry(stock_of(r)).or_default() += 1,
            Order::Farm(_) | Order::Butcher(_) => *by.entry(FOOD).or_default() += 1,
            Order::Idle if e.kind == Kind::Villager && e.inside == 0 => idle += 1,
            _ => {}
        }
    }
    (std::array::from_fn(|i| by.get(&i).copied().unwrap_or(0)), idle)
}

/// How far a tree stands from the middle of its tile.
fn jitter(x: i32, y: i32) -> Vec2 { let s = scatter(x, y, 7); vec2((s % 64) as f32 / 150.0 - 0.21, (s / 64) as f32 / 160.0 - 0.2) }

/// What a sprite's foot stands on, for the light the ground throws back: grass, earth, sand or water.
fn ground_kind(m: &Map, x: f32, y: f32) -> f32 {
    let t = m.tile_at((x * FP as f32) as i32, (y * FP as f32) as i32);
    // Snow is as pale and as loose as sand.
    match m.terrain[t] { WATER | SHALLOW => 3.0, SAND => 2.0, _ if m.climate[t] == SNOW => 2.0, GRASS if m.cover[t] < 2 && m.climate[t] != DRY => 0.0, _ => 1.0 }
}

fn wading(m: &Map, p: Vec2) -> bool { m.terrain[m.tile_at((p.x * FP as f32) as i32, (p.y * FP as f32) as i32)] == SHALLOW }
/// Somebody crossing a ford, up to the shins in water. `tile` is the scale of the common atlas.
fn wader(spr: Spr, at: Vec2, scale: f32, tile: f32, color: Color, light: f32, then: impl FnOnce(&water::Afloat)) {
    then(&water::Afloat { spr, at, scale, flip: false, color, light, lean: 0.0, charred: 0.0, cuts: 1, line: &|_| Some(at.y - 9.0 * tile) })
}

/// Where animals stand in a pasture, in tiles from its middle, back to front.
const HERD: [Vec2; 3] = [vec2(0.85, -0.35), vec2(-0.25, 0.80), vec2(0.80, 0.55)];
/// Scale of props that come as buildings of one tile.
const SMALL: f32 = 0.72;
/// Pictures of gold and of stone by shape and by how far they are dug away.
const MINES: [[[&str; 3]; 3]; 2] = [
    [["gold0a", "gold0b", "gold0c"], ["gold1a", "gold1b", "gold1c"], ["gold2a", "gold2b", "gold2c"]],
    [["stone0a", "stone0b", "stone0c"], ["stone1a", "stone1b", "stone1c"], ["stone2a", "stone2b", "stone2c"]],
];
/// Stones and weeds: rocks have heights and a plot as buildings do, plants are flat.
fn set(art: &mut Art, spr: Spr, at: Vec2, scale: f32, light: f32, kind: f32) {
    if art.plot(spr).is_some() { art.block(spr, at, scale, WHITE, light, 0.0, Part::Whole) } else { art.stand(spr, at, scale, false, WHITE, light, kind) }
}

/// Rows of wheat on a farm, with earth between them, and clumps in each row.
const CROPS: (u8, u8) = (5, 7);

/// Where the `i`th clump of a farm stands, its stage of growth and its size. Fields differ, ripen in patches and thin out
/// towards their edges.
/// `age` runs from 0, just sown, to 1, full height; `left` is the share not yet harvested.
fn crop(e: &Ent, i: u8, age: f32, left: f32) -> Option<(Vec2, usize, f32)> {
    let s = BASE[e.kind as usize].size as f32;
    let (row, n) = (i % CROPS.0, i / CROPS.0);
    let roll = |seed| scatter(e.id as i32, i as i32, seed) as f32 / 4096.0;
    let edge = row == 0 || row == CROPS.0 - 1 || n == 0 || n == CROPS.1 - 1;
    if roll(22) < if edge { 0.30 } else { 0.05 } { return None }
    let at = vec2((row as f32 + 0.5 + (roll(23) - 0.5) * 0.16) / CROPS.0 as f32, (n as f32 + 0.5 + (roll(24) - 0.5) * 0.7) / CROPS.1 as f32);
    let p = vec2(e.x as f32, e.y as f32) / FP as f32 + (at - 0.5) * s;
    // Seed goes in some way behind the hoe.
    if tilled(e, p, 1.5) < 0.5 { return None }
    let field = scatter(e.id as i32, 0, 25) as f32 / 4096.0;
    let stage = (field * 4.6 + noise(p.x, p.y, 1.6, 26) * 1.5 - 0.3).clamp(0.0, 4.0) as usize;
    let grown = (age.clamp(0.0, 1.0) * 5.0 + roll(29) * 0.6) as usize;
    // Here and there a clump is already cut, and more and more as the farm is used up.
    let stage = if grown >= 4 && (stage == 4 && roll(27) < 0.2 || roll(27) > left * 1.05) { 5 } else { stage.min(grown) };
    let size = 0.74 + roll(28) * 0.26;
    Some((p, stage, if age < 0.2 { size * (0.55 + age.max(0.0) * 2.0) } else { size }))
}

/// Seconds from sowing to standing wheat.
const RIPE: f64 = 40.0;

/// How far the ground at `p` is worked, 0 to 1. The hoe goes up one furrow and down the next, as `World::build` walks them;
/// `behind` looks that many tiles back along its way.
fn tilled(e: &Ent, p: Vec2, behind: f32) -> f32 {
    if e.done { return 1.0 }
    let s = BASE[e.kind as usize].size as f32;
    let at = p - vec2(e.x as f32, e.y as f32) / FP as f32 + s / 2.0;
    let lane = at.x.clamp(0.0, s - 0.01).floor();
    let along = if lane as i32 % 2 == 0 { at.y } else { s - at.y };
    let done = e.work as f32 / e.need.max(1) as f32 * (s * s + 2.5);
    (done - lane * s - along - behind + 0.5).clamp(0.0, 1.0)
}

/// Tiles around the middle of a prop that plants leave free.
const CLEAR: f32 = 0.6;
/// Stones and weeds along the foot of a building.
const TUFTS: u8 = 7;

/// The `i`th of them: what, where and how large. Nothing green grows out of sand.
fn tuft(m: &Map, e: &Ent, i: u8) -> Option<(&'static str, Vec2, f32)> {
    let roll = |n: u32| scatter(e.id as i32, i as i32, n) as f32 / 4096.0;
    let s = BASE[e.kind as usize].size as f32 / 2.0;
    if roll(31) > if e.kind.is_wall() { 0.12 } else { 0.35 + s * 0.2 } { return None }
    // Only the two sides that face the viewer.
    let (along, off) = ((roll(32) * 2.0 - 1.0) * s, s + 0.04 + roll(33) * 0.12);
    let p = vec2(e.x as f32, e.y as f32) / FP as f32 + if i % 2 == 0 { vec2(off, along) } else { vec2(along, off) };
    let (x, y) = (p.x as i32, p.y as i32);
    if !m.inside(x, y) || m.occ[m.idx(x, y)] != 0 { return None }
    // Nothing grows through a cart or a camp fire.
    if (0..2).any(|i| prop(m, e, i).is_some_and(|q| q.1.distance(p) < CLEAR)) { return None }
    let names: &[&'static str] = match m.terrain[m.idx(x, y)] { SAND => &["pebbles", "rock0"], WATER | SHALLOW => return None, _ => &["pebbles", "tuft1", "fern", "tuft0", "mushrooms", "rock0"] };
    Some((names[(roll(34) * names.len() as f32) as usize], p, 0.42 + roll(35) * 0.28))
}

/// The `i`th object beside a building, if its spot is free.
fn prop(m: &Map, e: &Ent, i: u8) -> Option<(&'static str, Vec2)> {
    let list = if e.done { props(e.kind) } else if e.kind.is_wall() || e.kind == Kind::Dock { &[][..] } else { &["materials"] };
    let name = *list.get((e.id as usize >> 3).wrapping_add(i as usize + 1) % list.len().max(1))?;
    let s = BASE[e.kind as usize].size as f32 / 2.0;
    let c = vec2(e.x as f32, e.y as f32) / FP as f32;
    let p = c + if i == 0 { vec2(s + 0.35, s * 0.1) } else { vec2(-s * 0.2, s + 0.35) };
    let (x, y) = (p.x as i32, p.y as i32);
    (m.inside(x, y) && m.occ[m.idx(x, y)] == 0 && m.res[m.idx(x, y)] == R_NONE && m.terrain[m.idx(x, y)] < WATER).then_some((name, p))
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A name that is not in the atlas would be drawn as a white square.
    #[test]
    fn rocks_have_pictures_and_plots() {
        let text = std::fs::read_to_string(asset_dir().join("town/common.txt")).unwrap();
        // One line for the picture and one, with the size in tiles, for the ground.
        for n in MINES.iter().flatten().flatten().chain(&["rock0", "rock1", "crag1", "pebbles"]) { assert_eq!(text.lines().filter(|l| l.split(' ').next() == Some(*n)).count(), 2, "{n}") }
    }
    #[test]
    fn everything_around_a_building_has_a_picture() {
        let index = std::fs::read_to_string(asset_dir().join("atlas.txt")).unwrap();
        let names: HashSet<&str> = index.lines().filter_map(|l| l.split(' ').next()).collect();
        for k in crate::hud::ECONOMY.iter().chain(&crate::hud::MILITARY) { for p in props(*k) { assert!(names.contains(p), "{p} of {k:?}") } }
    }
    #[test]
    fn a_building_has_two_different_props_and_no_weeds_in_them() {
        let mut w = World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 1, pop: 50, seats: (0..2).map(|i| Seat { civ: 0, team: i, ai: 0, boost: 0 }).collect() });
        let c = w.map.n / 2;
        for (x, y) in (-6..6).flat_map(|y| (-6..6).map(move |x| (c + x, c + y))) { let t = w.map.idx(x, y); (w.map.terrain[t], w.map.res[t]) = (GRASS, R_NONE) }
        let first = w.add_building(0, Kind::Barracks, c, c, true);
        for id in 0..64 {
            let mut e = w.get(first).unwrap().clone();
            e.id = id;
            let two = [0, 1].map(|i| prop(&w.map, &e, i).unwrap());
            assert_ne!(two[0].0, two[1].0);
            for (_, p, _) in (0..TUFTS).filter_map(|i| tuft(&w.map, &e, i)) { assert!(two.iter().all(|q| q.1.distance(p) >= CLEAR)) }
        }
    }
    #[test]
    fn fields_differ_and_stay_inside_their_farm() {
        let mut w = World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 1, pop: 50, seats: (0..2).map(|i| Seat { civ: 0, team: i, ai: 0, boost: 0 }).collect() });
        let mut seen = HashSet::new();
        for i in 0..12 {
            let id = w.add_building(0, Kind::Farm, 10 + i * 4, 10, true);
            let e = w.get(id).unwrap();
            let (c, half) = (vec2(e.x as f32, e.y as f32) / FP as f32, BASE[Kind::Farm as usize].size as f32 / 2.0);
            let field: Vec<_> = (0..CROPS.0 * CROPS.1).filter_map(|i| crop(e, i, 1.0, 1.0)).collect();
            assert!(field.len() > 20 && field.iter().all(|(p, ..)| (*p - c).abs().max_element() < half));
            seen.extend(field.iter().map(|f| f.1));
        }
        assert_eq!(seen.len(), 6);
    }
    #[test]
    fn the_dying_turn_a_step_with_the_blow() {
        // Pushed towards the viewer, who is at bearing 0.
        let push = vec2(0.3, 0.3);
        assert_eq!((topple("militia", 4, push), topple("militia", 0, push), topple("archer", 4, push), topple("archer", 8, push)), (2, 0, 6, 8));
        assert_eq!((topple("knight", 4, push), topple("archer", 4, Vec2::ZERO), topple("elite_skirmisher", 4, push)), (4, 4, 2));
    }
    #[test]
    fn ground_is_level_under_buildings_only() {
        let w = World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 1, pop: 50, seats: (0..2).map(|i| Seat { civ: 0, team: i, ai: 0, boost: 0 }).collect() });
        let (m, row) = (&w.map, w.map.n as usize + 1);
        let i = (0..m.height.len()).find(|i| i % row + 6 < row && i / row + 6 < row && m.height[*i] != m.height[i + 3]).unwrap();
        let (x, y) = (i % row, i / row);
        // Plots at the corner of the map must not reach outside it.
        let out = level(m, &[(x as i32, y as i32, 3), (0, 0, 2), (m.n - 2, m.n - 2, 2)]);
        for b in 0..=3 { for a in 0..=3 { assert_eq!(out[(y + b) * row + x + a], out[i]) } }
        assert_eq!(out[i + 5], m.height[i + 5] as f32);
    }
    /// Sorting by the middle of the footprint is only right if everything in front of a building has a larger key.
    #[test]
    fn middle_of_a_footprint_sorts_correctly() {
        for size in 1..=5 {
            let h = size as f32 / 2.0;
            for i in -80..80 { for j in -80..80 {
                let (x, y) = (i as f32 * 0.1 + 0.05, j as f32 * 0.1 + 0.05);
                let (front, behind) = (x > h || y > h, x < -h || y < -h);
                if front && !behind { assert!(x + y > 0.0) }
                if behind && !front { assert!(x + y < 0.0) }
            } }
        }
    }
}
