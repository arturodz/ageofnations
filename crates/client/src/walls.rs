//! Draws walls, palisades and gates. Each tile holds one piece of a run: a low stretch between the middles of the edges it
//! shares with its neighbours, so that a staircase of tiles becomes a straight diagonal. Corners, ends and junctions,
//! and long stretches at intervals, carry a taller post.
use crate::{art::*, town::UP, view::{Camera, ACROSS, ART, RISE, SUN, TW}};
use macroquad::prelude::*;
use sim::*;
use std::collections::HashMap;

/// Steps to the four neighbours: right-down, left-up, left-down and right-up on screen.
const DIRS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
/// Tiles between two posts of a long stretch.
const STRETCH: f32 = 7.0;
/// How high a gate's opening is, in atlas pixels.
const OPENING: f32 = 1.4 * UP;
/// How far a post reaches from its middle, in tiles.
const REACH: f32 = 0.32;

/// How a stretch lies: along x, along y, level across the screen, or straight down it.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Way { X, Y, Level, Down }

/// The kit of palisades. After it comes one for each people.
const TIMBER: usize = 0;

/// The sprites of one style of wall.
struct Kit { wall: [Spr; 4], hurt: [Spr; 4], alt: [Spr; 4], arm: [Spr; 4], post: [[Spr; 2]; 2], pier: [[Spr; 2]; 2], arch: [Spr; 4], door: Spr }

/// One tile of wall, as far as its looks depend on it.
#[derive(Clone, Copy, PartialEq)]
struct Site { x: i32, y: i32, id: u32, kit: usize, owner: u8, gate: Option<(u8, usize)>, tower: bool }

impl Site {
    /// Gate tiles that carry a pier, or None for the passage and anything that is no gate.
    fn pier(&self) -> bool { self.gate.is_some_and(|(d, i)| i == 0 || i == last(d)) }
    fn passage(&self) -> bool { self.gate.is_some() && !self.pier() }
    fn mid(&self) -> Vec2 { vec2(self.x as f32 + 0.5, self.y as f32 + 0.5) }
}
fn last(dir: u8) -> usize { if dir < 2 { 3 } else { 4 } }

#[derive(Clone, Copy, PartialEq, Debug)]
enum Part { Wall(Way), Arm(usize), Post(bool), Pier(bool), Arch(Way, u8) }

/// A piece of wall, from `a` to `b` in tiles.
#[derive(Clone, Copy)]
struct Piece { id: u32, kit: usize, owner: u8, part: Part, at: Vec2, a: Vec2, b: Vec2, key: f32 }

/// Works out the pieces for a set of wall tiles.
fn plan(sites: &[Site]) -> Vec<Piece> {
    let at: HashMap<(i32, i32), usize> = sites.iter().enumerate().map(|(i, s)| ((s.x, s.y), i)).collect();
    let next = |i: usize, d: usize| -> Option<usize> {
        let (s, j) = (&sites[i], *at.get(&(sites[i].x + DIRS[d].0, sites[i].y + DIRS[d].1))?);
        let o = &sites[j];
        let same = s.gate.is_some() && o.gate.is_some() && s.id == o.id;
        (s.owner == o.owner && !s.passage() && !o.passage() && !same && !(s.tower && o.tower)).then_some(j)
    };
    let links: Vec<Vec<usize>> = (0..sites.len()).map(|i| (0..4).filter(|&d| next(i, d).is_some()).collect()).collect();
    let fixed = |i: usize| sites[i].tower || sites[i].gate.is_some();
    let bent = |i: usize| links[i].len() == 2 && links[i][0] / 2 != links[i][1] / 2;
    let dir = |d: usize| vec2(DIRS[d].0 as f32, DIRS[d].1 as f32);
    let onward = |i: usize, back: usize| links[i].iter().copied().find(|&d| d != back);
    // Where the wall leads within four tiles, and how many of them there are.
    let walk = |i: usize, d: usize| {
        let (mut j, mut d, mut n) = (i, d, 0);
        while let Some(k) = next(j, d) {
            (j, n) = (k, n + 1);
            if n == 4 || fixed(k) || links[k].len() != 2 { break }
            d = onward(k, d ^ 1).unwrap();
        }
        (sites[j].mid() - sites[i].mid(), n)
    };

    // Posts, and whether they stand turned by 45 degrees. The strongest reasons come first; none stands right beside another.
    let mut post: Vec<Option<bool>> = vec![None; sites.len()];
    let mut wish: Vec<(i32, usize, bool)> = vec![];
    for i in (0..sites.len()).filter(|&i| !fixed(i)) {
        if links[i].len() != 2 { wish.push((-180, i, false)); continue }
        if links[i].iter().any(|&d| sites[next(i, d).unwrap()].kit != sites[i].kit) { wish.push((-90, i, false)); continue }
        let ((a, n), (b, m)) = (walk(i, links[i][0]), walk(i, links[i][1]));
        let turn = (-a).angle_between(b).abs().to_degrees();
        if n > 1 && m > 1 && turn > 35.0 { wish.push((-turn as i32, i, bent(i) && turn < 60.0)) }
    }
    wish.sort_unstable();
    for (why, i, turned) in wish {
        let r = if why == -180 { 1 } else { 2 };
        let near = (-r..=r).flat_map(|y| (-r..=r).map(move |x| (x, y))).filter_map(|(x, y)| at.get(&(sites[i].x + x, sites[i].y + y)));
        let busy = near.clone().any(|&j| post[j].is_some()) && near.count() > 1;
        if !busy { post[i] = Some(turned) }
    }
    let mut seen = vec![false; sites.len()];
    for i in 0..sites.len() {
        if !fixed(i) && post[i].is_none() { continue }
        for &d in &links[i] {
            let (mut run, mut j, mut d) = (vec![], next(i, d).unwrap(), d);
            while !fixed(j) && post[j].is_none() && links[j].len() == 2 && !seen[j] {
                seen[j] = true;
                run.push(j);
                d = onward(j, d ^ 1).unwrap();
                j = next(j, d).unwrap();
            }
            let parts = ((run.len() + 1) as f32 / STRETCH).round() as usize;
            for p in 1..parts { let j = run[p * (run.len() + 1) / parts - 1]; post[j] = Some(bent(j)) }
        }
    }

    let mut out = vec![];
    for (i, s) in sites.iter().enumerate() {
        let c = s.mid();
        let mut add = |part, at: Vec2, a: Vec2, b: Vec2, key: f32| out.push(Piece { id: s.id, kit: s.kit, owner: s.owner, part, at, a, b, key });
        // A tower has no wall of its own: the neighbour's reaches to it.
        let arm = |add: &mut dyn FnMut(Part, Vec2, Vec2, Vec2, f32), d: usize, tile: Vec2| add(Part::Arm(d), tile, tile + dir(d) * REACH, tile + dir(d) * 0.5, (tile + dir(d) * 0.42).element_sum());
        for &d in &links[i] { let o = &sites[next(i, d).unwrap()]; if o.tower && !s.tower { arm(&mut add, d ^ 1, o.mid()) } }
        if s.tower || s.passage() { continue }
        if let Some((way, n)) = s.gate {
            let t = gate_tiles(way, 0, 0);
            let step = |i: usize| vec2((t[i + 1].0 - t[i].0) as f32, (t[i + 1].1 - t[i].1) as f32);
            // The middle of the wall runs beside the middles of a diagonal gate's tiles.
            let off = if way < 2 { Vec2::ZERO } else { (step(0) - step(1)) * 0.25 };
            add(Part::Pier(way > 1), c + off, c + off, c + off, (c + off).element_sum());
            for &d in &links[i] {
                let onward = if n == 0 { -step(1) } else { step(0) };
                if way < 2 || dir(d) != onward { arm(&mut add, d, c) }
            }
            if n > 0 { continue }
            let l = last(way);
            let end = c + off + vec2((t[l].0 - t[0].0) as f32, (t[l].1 - t[0].1) as f32);
            let along = [Way::X, Way::Y, Way::Down, Way::Down, Way::Level, Way::Level][way as usize];
            let clear = (end - c - off).normalize() * 0.34;
            let (a, b) = (c + off + clear, end - clear);
            for q in 0..4 {
                let key = if along == Way::Down { b.element_sum() } else { a.lerp(b, (q as f32 + 0.5) / 4.0).element_sum() };
                add(Part::Arch(along, q), (a + b) / 2.0, a, b, key);
            }
            continue;
        }
        let l = &links[i];
        if bent(i) && post[i] != Some(false) {
            let (d, e) = (dir(l[0]), dir(l[1]));
            let level = (d + e).x * (d + e).y > 0.0;
            let (mut a, mut b) = (c + d * 0.5, c + e * 0.5);
            if if level { a.x > b.x } else { a.y > b.y } { std::mem::swap(&mut a, &mut b) }
            let mid = c + (d + e) * 0.25;
            add(Part::Wall(if level { Way::Level } else { Way::Down }), mid, a, b, mid.element_sum());
            if post[i].is_some() { add(Part::Post(true), mid, mid, mid, mid.element_sum() + 0.01) }
        } else if post[i].is_some() {
            add(Part::Post(false), c, c, c, c.element_sum());
            for &d in l { arm(&mut add, d, c) }
        } else {
            for (w, d) in [(Way::X, dir(0)), (Way::Y, dir(2))] {
                if l.iter().any(|d| d / 2 == w as usize) { add(Part::Wall(w), c, c - d * 0.5, c + d * 0.5, c.element_sum()) }
            }
        }
    }
    out
}

/// What is needed to paint on the ground of a match.
pub struct Ground<'a> { pub cam: &'a Camera, pub map: &'a Map }
impl Ground<'_> {
    fn on(&self, p: Vec2) -> Vec2 { self.cam.project(self.map, p.x, p.y) }
}

#[derive(Default)]
pub struct Walls {
    kits: Vec<Kit>,
    sites: Vec<Site>,
    pieces: Vec<Piece>,
    /// How far each door has opened, from 0 to 1, eased between ticks.
    doors: HashMap<u32, f32>,
}

fn kit(w: &World, owner: u8, kind: Kind) -> usize {
    if matches!(kind, Kind::Palisade | Kind::PalisadeGate) { TIMBER } else { 1 + w.players[owner as usize].civ }
}
fn sites_of(w: &World, e: &Ent, out: &mut Vec<Site>) {
    let site = Site { x: e.x / FP, y: e.y / FP, id: e.id, kit: kit(w, e.owner, e.kind), owner: e.owner, gate: None, tower: e.kind == Kind::Tower };
    if e.kind.is_gate() { out.extend(e.gate_tiles().into_iter().enumerate().map(|(i, (x, y))| Site { x, y, gate: Some((e.dir, i)), ..site })) } else { out.push(site) }
}

impl Walls {
    /// Takes in every wall and tower the player knows of.
    pub fn update<'a>(&mut self, art: &Art, w: &World, known: impl Iterator<Item = &'a Ent>, dt: f32) {
        if self.kits.is_empty() {
            self.kits = std::iter::once("wood").chain(CIVS.iter().map(style)).map(|s| {
                let g = |n: &str| art.get(&format!("{s}_{n}"));
                let four = |a: &str, b: &str| ["x", "y", "h", "v"].map(|w| g(&format!("{a}_{w}{b}")));
                let two = |a: &str| ["s", "d"].map(|w| ["", "_hurt"].map(|h| g(&format!("{a}_{w}{h}"))));
                Kit { wall: four("wall", ""), hurt: four("wall", "_hurt"), alt: four("wallb", ""), arm: ["e", "w", "s", "n"].map(|d| g(&format!("arm_{d}"))), post: two("post"), pier: two("pier"), arch: four("arch", ""), door: g("door") }
            }).collect();
        }
        let mut now = Vec::with_capacity(self.sites.len());
        let old = std::mem::take(&mut self.doors);
        for e in known {
            sites_of(w, e, &mut now);
            if e.kind.is_gate() {
                let goal = e.ajar as f32 / SWING as f32;
                let open = old.get(&e.id).copied().unwrap_or(goal);
                self.doors.insert(e.id, open + (goal - open).clamp(-2.4 * dt, 2.4 * dt));
            }
        }
        if now != self.sites { self.pieces = plan(&now); self.sites = now }
    }

    /// Every piece with its tile and its place in the painting order.
    pub fn list(&self) -> impl Iterator<Item = (usize, Vec2, i32)> + '_ { self.pieces.iter().enumerate().map(|(i, p)| (i, p.at, (p.key * FP as f32) as i32)) }

    pub fn at(&self, i: usize) -> Vec2 { self.pieces[i].at }

    /// Worn earth around a piece: its corners in tiles.
    pub fn bed(&self, i: usize) -> Option<[Vec2; 4]> { let p = &self.pieces[i]; (!matches!(p.part, Part::Arm(_)) && !matches!(p.part, Part::Arch(_, q) if q > 0)).then(|| p.around(0.52)) }

    /// Cast shadow, into the shadow buffer.
    pub fn shade(&self, art: &mut Art, g: &Ground, w: &World, i: usize, light: f32) {
        let p = &self.pieces[i];
        let Some(e) = w.get(p.id) else { return };
        let built = p.built(e);
        let timber = p.kit == TIMBER;
        let (low, high, half) = match p.part {
            Part::Wall(_) | Part::Arm(_) => (0.0, if timber { 78.0 } else { 88.0 }, if timber { 0.07 } else { 0.19 }),
            Part::Post(_) => (0.0, if timber { 102.0 } else { 126.0 }, 0.33),
            Part::Pier(_) => (0.0, if timber { 150.0 } else { 168.0 }, 0.36),
            // The light falls through an open gate.
            Part::Arch(_, q) => { if q > 0 { return } (if e.done { self.doors.get(&p.id).copied().unwrap_or(0.0) * OPENING } else { OPENING }, if e.done { 145.0 } else { 0.0 }, 0.16) }
        };
        if high * built <= low { return }
        let (near, far) = (SUN * low, SUN * high * built);
        let run = p.b - p.a;
        let q = if run.x.abs() < 0.01 || run.y.abs() > 0.01 { [p.a + near, p.b + near, p.b + far, p.a + far] } else { [vec2(0.0, -half); 4] };
        // Along the light a wall's shadow is as wide as the wall is thick.
        let q = if run.length() < 0.01 || q[0] == q[1] { let s = ACROSS.normalize() * half; [p.a + near + s, p.a + near - s, p.b + far - s, p.b + far + s] } else { q };
        let (n, f) = (low / UP, high * built / UP);
        art.mask(q.map(|p| g.on(p)), art.white, false, light, [n, n, f, f]);
    }
    /// Contact shade, into the shadow buffer.
    pub fn touch(&self, art: &mut Art, g: &Ground, i: usize, light: f32) {
        let p = &self.pieces[i];
        let half = match p.part { Part::Arch(..) => return, Part::Wall(_) | Part::Arm(_) => if p.kit == TIMBER { 0.07 } else { 0.19 }, _ => 0.35 };
        art.soft(p.around(half + 0.2).map(|p| g.on(p)), 6.0, 0.35, light);
    }

    /// Paints a piece and returns the sprite and the box it fills, or None if it has nothing standing yet.
    pub fn draw(&self, art: &mut Art, g: &Ground, w: &World, i: usize, light: f32, earth: f32) -> Option<(u32, Spr, Rect)> {
        let p = self.pieces[i];
        let e = w.get(p.id)?;
        let max = w.stat(e).hp;
        let hurt = if !e.done || e.hp * 2 >= max { 0 } else if e.hp * 4 >= max { 1 } else { 2 };
        self.paint(art, g, &p, p.built(e), hurt, self.doors.get(&p.id).copied().unwrap_or(0.0), TEAM[p.owner as usize % 8], light, earth).map(|(s, r)| (p.id, s, r))
    }

    /// A wall or gate about to be placed, joined to what already stands.
    pub fn ghost(&self, art: &mut Art, g: &Ground, w: &World, me: u8, kind: Kind, dir: u8, spots: &[(i32, i32)], color: Color, light: f32) {
        let tiles = if kind.is_gate() { spots.iter().flat_map(|&(x, y)| gate_tiles(dir, x, y).into_iter().enumerate()).map(|(i, t)| (t, Some((dir, i)))).collect() } else { spots.iter().map(|t| (*t, None)).collect::<Vec<_>>() };
        let mut all: Vec<Site> = self.sites.iter().filter(|s| !tiles.iter().any(|t| t.0 == (s.x, s.y))).copied().collect();
        all.extend(tiles.iter().map(|&((x, y), gate)| Site { x, y, id: 0, kit: kit(w, me, kind), owner: me, gate, tower: false }));
        let mut pieces = plan(&all);
        pieces.retain(|p| p.id == 0);
        pieces.sort_by(|a, b| a.key.total_cmp(&b.key));
        for p in &pieces { self.paint(art, g, p, 1.0, 0, 0.0, color, light, 0.0); }
    }

    #[allow(clippy::too_many_arguments)]
    fn paint(&self, art: &mut Art, g: &Ground, p: &Piece, built: f32, hurt: usize, open: f32, color: Color, light: f32, earth: f32) -> Option<(Spr, Rect)> {
        let kit = &self.kits[p.kit];
        // Neighbours differ: other courses, and only every second one broken while a wall is not yet close to falling.
        let odd = match p.part { Part::Wall(Way::Level | Way::Down) => (p.at.x * 2.0) as i32, _ => p.at.x as i32 + p.at.y as i32 } & 1 == 1;
        let (spr, way) = match p.part {
            Part::Wall(v) => (if hurt > 1 || (hurt == 1 && !odd) { kit.hurt[v as usize] } else if odd { kit.alt[v as usize] } else { kit.wall[v as usize] }, Some(v)),
            Part::Arm(d) => (kit.arm[d], Some(if d < 2 { Way::X } else { Way::Y })),
            Part::Post(t) => (kit.post[t as usize][hurt.min(1)], None),
            Part::Pier(t) => (kit.pier[t as usize][hurt.min(1)], None),
            Part::Arch(v, q) => {
                // Nothing spans the piers until they are finished.
                if built < 1.0 { return None }
                self.door(art, g, p, v, q, open, color, light, earth);
                if v == Way::Down && q > 0 { return None }
                (kit.arch[v as usize], Some(v))
            }
        };
        let k = TW / ART * g.cam.zoom;
        let f = art.frame(spr);
        let base = g.cam.flat(p.at.x, p.at.y);
        // Offsets from the ground point in atlas pixels; the ground under the piece runs down the screen by `slope`.
        let (mut l, mut r, t, b) = (-f.ax, f.w - f.ax, -f.ay, f.h - f.ay);
        let slope = match way { Some(Way::X) => 0.5, Some(Way::Y) => -0.5, _ => 0.0 };
        let (pa, pb) = ((g.cam.flat(p.a.x, p.a.y) - base) / k, (g.cam.flat(p.b.x, p.b.y) - base) / k);
        if let (Part::Arch(v, q), true) = (p.part, way != Some(Way::Down)) {
            // Cut where the door is cut, or a stake of the next quarter shows on this one.
            let q = if v == Way::Y { 3 - q } else { q };
            let (from, step) = (pa.x.min(pb.x), (pb.x - pa.x).abs() / 4.0);
            (l, r) = (if q == 0 { l } else { from + step * q as f32 }, if q == 3 { r } else { from + step * (q + 1) as f32 });
        }
        // An unfinished piece is a lower one: its lower part is still to come, so it is cut off along the foot. A square
        // post has two sides to the front.
        let down = (1.0 - built) * (-t - 24.0).max(40.0);
        let timber = p.kit == TIMBER;
        let front = match way { Some(Way::X | Way::Y) => if timber { 7.0 } else { 15.0 }, Some(Way::Level) => if timber { 5.0 } else { 11.0 }, _ => b };
        let split = built < 1.0 && matches!(p.part, Part::Post(false) | Part::Pier(false));
        // A stretch that runs toward the viewer shows its end, where the foot turns back up.
        let turn = f32::copysign(if timber { 28.0 } else { 20.0 }, slope);
        let shapes = match p.part {
            _ if split => vec![(l, 0.0, 0.5, front), (0.0, r, -0.5, front)],
            Part::Wall(Way::X) | Part::Arm(0) if built < 1.0 => vec![(l, turn, slope, front), (turn, r, -slope, front + turn)],
            Part::Wall(Way::Y) | Part::Arm(2) if built < 1.0 => vec![(l, turn, -slope, front - turn), (turn, r, slope, front)],
            _ => vec![(l, r, slope, front)],
        };
        // The ground rises differently at the two ends.
        let (ha, hb) = (g.cam.height(g.map, p.a.x, p.a.y), g.cam.height(g.map, p.b.x, p.b.y));
        let lift = |v: Vec2| if way == Some(Way::Down) { ha + (hb - ha) * ((v.y - t) / (b - t)).clamp(0.0, 1.0) } else if (pb.x - pa.x).abs() > 1.0 { ha + (hb - ha) * (v.x - pa.x) / (pb.x - pa.x) } else { ha };
        let mut all: Option<Rect> = None;
        for (l, r, slope, front) in shapes {
            let low = |x: f32| if built < 1.0 { (x * slope + front - down).min(b) } else { b };
            let q = [vec2(l, t), vec2(r, t), vec2(r, low(r)), vec2(l, low(l))];
            let to = q.map(|v| base + (v + vec2(0.0, down)) * k - vec2(0.0, lift(v) * RISE * g.cam.zoom));
            art.piece(spr, q, to, color, light, earth, q.map(|v| 1.0 - (v.x * slope + front.min(24.0) - v.y - down) / 16.0));
            let (y0, y1) = (to[0].y.min(to[1].y), to[2].y.max(to[3].y));
            let box_ = Rect::new(to[0].x, y0, to[1].x - to[0].x, y1 - y0);
            all = Some(all.map_or(box_, |a| a.combine_with(box_)));
        }
        all.map(|r| (spr, r))
    }

    /// A quarter of the door: a portcullis that slides up into the arch, or for a palisade two leaves that swing back.
    #[allow(clippy::too_many_arguments)]
    fn door(&self, art: &mut Art, g: &Ground, p: &Piece, way: Way, part: u8, open: f32, color: Color, light: f32, earth: f32) {
        let k = TW / ART * g.cam.zoom;
        let spr = self.kits[p.kit].door;
        let f = art.frame(spr);
        let (mut u0, mut u1) = (part as f32 / 4.0, (part + 1) as f32 / 4.0);
        let (mut a, mut b, mut up) = (p.a.lerp(p.b, u0), p.a.lerp(p.b, u1), open * 0.90);
        if p.kit == TIMBER {
            let half = (p.b - p.a) / 2.0;
            let mut back = half.perp();
            if back.x + back.y > 0.01 || (way == Way::Down && back.x > 0.0) { back = -back }
            // Straight out they would hide each other where the wall runs down the screen, so there they fold right back.
            let (s, c) = (open * if way == Way::Down { 2.75 } else { 1.35 }).sin_cos();
            let (hinge, leaf) = if part < 2 { (p.a, half * c + back * s) } else { (p.b, -half * c + back * s) };
            let (n, m) = if part < 2 { (part as f32 / 2.0, (part + 1) as f32 / 2.0) } else { ((4 - part) as f32 / 2.0, (3 - part) as f32 / 2.0) };
            (a, b, up) = (hinge + leaf * n, hinge + leaf * m, 0.0);
        }
        let (mut a, mut b) = (g.on(a), g.on(b));
        if a.x > b.x { std::mem::swap(&mut a, &mut b); std::mem::swap(&mut u0, &mut u1) }
        let (top, foot) = (vec2(0.0, -OPENING * k), vec2(0.0, -OPENING * k * up));
        let mut to = [a + top, b + top, b + foot, a + foot];
        if b.x - a.x < 3.0 * k {
            // Seen edge on, a door still has some thickness.
            if a.y > b.y { std::mem::swap(&mut a, &mut b) }
            let s = vec2(3.5 * k, 0.0);
            to = [a + top - s, a + top + s, b + foot + s, b + foot - s];
            (u0, u1) = (0.45, 0.50);
        }
        let at = |u: f32, v: f32| vec2(u * f.w - f.ax, v * f.h - f.ay);
        // It hangs in the shade of the arch.
        art.piece(spr, [at(u0, up), at(u1, up), at(u1, 1.0), at(u0, 1.0)], to, color, light * 0.78, earth, [-9.0, -9.0, if up > 0.0 { -1.0 } else { 1.0 }, if up > 0.0 { -1.0 } else { 1.0 }]);
    }

    /// Where the sign of a gate hangs, over the middle of its arch.
    pub fn sign(g: &Ground, e: &Ent) -> Vec2 { g.on(vec2(e.x as f32, e.y as f32) / FP as f32) - vec2(0.0, 158.0 * TW / ART * g.cam.zoom) }
}

/// Line pieces around the outside of a set of tiles, as pairs of tile corners.
pub fn outline(tiles: &[(i32, i32)]) -> Vec<(Vec2, Vec2)> {
    let v = |x: i32, y: i32| vec2(x as f32, y as f32);
    tiles.iter().flat_map(|&(x, y)| [((0, -1), v(x, y), v(x + 1, y)), ((1, 0), v(x + 1, y), v(x + 1, y + 1)), ((0, 1), v(x + 1, y + 1), v(x, y + 1)), ((-1, 0), v(x, y + 1), v(x, y))].into_iter().filter(move |(d, ..)| !tiles.contains(&(x + d.0, y + d.1))).map(|(_, a, b)| (a, b))).collect()
}

impl Piece {
    /// Share of its height a piece has reached.
    fn built(&self, e: &Ent) -> f32 { if e.done { 1.0 } else { 0.14 + 0.82 * e.work as f32 / e.need.max(1) as f32 } }
    /// The ground within `r` tiles of its middle line.
    fn around(&self, r: f32) -> [Vec2; 4] {
        let d = (self.b - self.a).try_normalize().unwrap_or(if matches!(self.part, Part::Post(true) | Part::Pier(true)) { vec2(0.707, 0.707) } else { Vec2::X }) * r;
        [self.a - d - d.perp(), self.b + d - d.perp(), self.b + d + d.perp(), self.a - d + d.perp()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn wall(tiles: &[(i32, i32)]) -> Vec<Site> { tiles.iter().enumerate().map(|(i, &(x, y))| Site { x, y, id: i as u32 + 1, kit: 0, owner: 0, gate: None, tower: false }).collect() }
    fn posts(p: &[Piece]) -> Vec<(u32, bool)> { p.iter().filter_map(|p| if let Part::Post(t) = p.part { Some((p.id, t)) } else { None }).collect() }

    /// Every stretch must end where another one starts, or at a post, pier or tower.
    fn sealed(p: &[Piece]) {
        let ends = |p: &Piece| if matches!(p.part, Part::Arm(_)) { vec![p.b] } else { vec![p.a, p.b] };
        for (i, q) in p.iter().enumerate().filter(|(_, q)| matches!(q.part, Part::Wall(_) | Part::Arm(_))) {
            for e in ends(q) {
                let meets = p.iter().enumerate().any(|(j, o)| i != j && match o.part { Part::Pier(true) => (o.at - e).length() < 0.36, Part::Arch(..) | Part::Post(_) | Part::Pier(false) => false, _ => ends(o).iter().any(|f| (*f - e).length() < 0.01) });
                assert!(meets, "{:?} of {} ends in the open at {e}", q.part, q.id);
            }
        }
    }

    #[test]
    fn posts_stand_at_corners_and_ends_and_every_stretch_joins_the_next() {
        // An L, then a diagonal that turns into a straight run.
        let l: Vec<_> = (0..5).map(|x| (x, 0)).chain((1..5).map(|y| (4, y))).collect();
        let p = plan(&wall(&l));
        assert_eq!(posts(&p), [(1, false), (5, false), (9, false)]);
        sealed(&p);
        let d: Vec<_> = sim::command::wall_tiles((0, 0), (5, 5)).into_iter().chain((6..11).map(|x| (x, 5))).collect();
        let p = plan(&wall(&d));
        assert!(posts(&p).len() >= 3 && p.iter().filter(|p| p.part == Part::Wall(Way::Down)).count() >= 6);
        sealed(&p);
        // A long run gets posts in between.
        let long: Vec<_> = (0..22).map(|x| (x, 0)).collect();
        assert_eq!(posts(&plan(&wall(&long))).len(), 4);
    }
    #[test]
    fn a_gate_in_any_direction_joins_the_wall_on_both_sides() {
        for dir in 0..GATE_DIRS {
            let g = gate_tiles(dir, 20, 20);
            let ((x0, y0), (x1, y1)) = (g[0], *g.last().unwrap());
            // Carries on past both ends the way the wall under it ran.
            let out = |(x, y): (i32, i32), s: i32| (1..5).map(move |i| {
                let (a, b) = if (dir % 2 == 0) == (s > 0) { ((i + 1) / 2, i / 2) } else { (i / 2, (i + 1) / 2) };
                match dir { 0 => (x + s * i, y), 1 => (x, y + s * i), 2 | 3 => (x + s * a, y + s * b), _ => (x + s * a, y - s * b) }
            });
            let mut s = wall(&out((x0, y0), -1).chain(out((x1, y1), 1)).collect::<Vec<_>>());
            s.extend(g.iter().enumerate().map(|(i, &(x, y))| Site { x, y, id: 99, kit: 0, owner: 0, gate: Some((dir, i)), tower: false }));
            let p = plan(&s);
            assert_eq!(p.iter().filter(|p| matches!(p.part, Part::Pier(_))).count(), 2);
            sealed(&p);
        }
    }
}
