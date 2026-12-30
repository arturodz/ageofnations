//! A match in progress: runs the simulation in step with the server (or alone), and turns input into commands.
use crate::{art::*, keys::{self, ctrl, shift}, llm::Advisor, music::Mood, orders, sound::*, ui::*, view::*, Config};
use macroquad::prelude::*;
use net::Client;
use sim::{command::{wall_tiles, MAX_IDS}, *};
use std::collections::{HashMap, HashSet, VecDeque};

pub enum Link {
    Local { acc: f64, speed: f64, paused: bool, pending: Vec<Command> },
    Net { cursor: usize },
}

#[derive(Clone, Copy, PartialEq)]
pub enum Page { Main, Economy, Military }

pub struct Game {
    pub w: World,
    pub me: u8,
    pub names: Vec<String>,
    pub link: Link,
    pub view: View,
    pub mini: Mini,
    pub sel: HashSet<u32>,
    groups: [Vec<u32>; 10],
    pub page: Page,
    pub placing: Option<Kind>,
    wall_from: Option<(i32, i32)>,
    /// Direction for gates on open ground.
    gate_dir: u8,
    pub aiming: bool,
    drag: Option<Vec2>,
    line: Option<Vec2>,
    last_click: (f64, u32),
    last_group: (f64, usize),
    hover: u32,
    hover_res: Option<usize>,
    pub out: Vec<Command>,
    pub log: VecDeque<(f64, String, Color)>,
    pub alarm: Option<(f64, f32, f32)>,
    last_alarm: f64,
    pub market: bool,
    pub menu: bool,
    pub stats: bool,
    pub ended: Option<bool>,
    pub hide_end: bool,
    pub advisor: Option<Advisor>,
    pub alpha: f32,
    pub leave: bool,
    pub behind: u32,
    pub step_ms: f32,
    idle_at: usize,
    pub counts: ([i32; 4], i32),
    pub watch: bool,
    pub grid: bool,
    /// The shortcut screen, while open.
    pub shortcuts: Option<keys::Editor>,
    /// Last time and place an enemy hit something of ours.
    hit: (f64, f32, f32),
    /// Current mood, when to reconsider it, and when a fight counts as over.
    mood: (Mood, f64, f64),
}

impl Game {
    pub fn new(setup: &Setup, me: u8, names: Vec<String>, link: Link, llm: bool) -> Game {
        let w = World::new(setup);
        let mut view = View::new(&w);
        if let Some(tc) = w.iter().find(|e| e.owner == me && e.kind == Kind::TownCenter) {
            (view.cam.x, view.cam.y) = (tc.x as f32 / FP as f32, tc.y as f32 / FP as f32);
        }
        let mut g = Game {
            me, names, link, view, mini: Mini::new(), sel: HashSet::new(), groups: Default::default(), page: Page::Main, placing: None, wall_from: None, gate_dir: 0, aiming: false,
            drag: None, line: None, last_click: (0.0, 0), last_group: (0.0, 0), hover: 0, hover_res: None, out: vec![], log: VecDeque::new(), alarm: None, last_alarm: -99.0,
            market: false, menu: false, stats: false, ended: None, hide_end: false, advisor: if llm && w.players.iter().any(|p| p.ai.is_some()) { Advisor::start() } else { None },
            alpha: 0.0, leave: false, behind: 0, step_ms: 0.0, idle_at: 0, counts: ([0; 4], 0), w, watch: false, grid: false, shortcuts: None, hit: (-99.0, 0.0, 0.0), mood: (Mood::Dawn, 0.0, 0.0),
        };
        let c = &CIVS[g.w.players[me as usize].civ];
        g.say(format!("You lead the {}. {}.", c.name, c.bonuses[0]), GOLD_C);
        g
    }

    pub fn say(&mut self, s: String, c: Color) {
        self.log.push_back((get_time(), s, c));
        if self.log.len() > 7 { self.log.pop_front(); }
    }
    pub fn name(&self, p: u8) -> String { self.names.get(p as usize).cloned().unwrap_or_else(|| format!("Player {}", p + 1)) }
    pub fn mine(&self) -> &Player { &self.w.players[self.me as usize] }

    fn tick(&mut self, cmds: &[(u8, Command)], audio: &mut Audio, art: &Art, quiet: bool) {
        self.view.remember(&self.w);
        self.w.step(cmds);
        let events = std::mem::take(&mut self.w.events);
        for e in &events { self.react(e, audio, art, quiet) }
        self.w.events = events;
        if self.w.tick % 10 == 0 { self.counts = tally(&self.w, self.me) }
    }

    /// Advances the match by real time.
    pub fn update(&mut self, dt: f32, net: Option<&mut Client>, audio: &mut Audio, art: &Art) {
        if let Some(a) = &mut self.advisor { self.out.extend(a.poll(&self.w)) }
        let out = std::mem::take(&mut self.out);
        let t0 = get_time();
        let before = self.w.tick;
        match (&mut self.link, net) {
            (Link::Net { cursor }, Some(net)) => {
                for c in out { net.command(c) }
                let now = net.ms();
                let head = net.playout.advance(dt as f64 * 1000.0, now, net.turns);
                let mut at = *cursor;
                self.behind = (head as u32).saturating_sub(self.w.tick);
                // Catching up after a reconnect: spend most of each frame simulating, and with minutes to go nearly all of it.
                let slice = match self.behind { 0..=20 => 0.012, 21..=200 => 0.030, _ => 0.100 };
                while self.w.tick < head as u32 && get_time() - t0 < slice {
                    let mut cmds = vec![];
                    while let Some(e) = net.entries.get(at).filter(|e| e.0 == self.w.tick) { cmds.push((e.1, e.2.clone())); at += 1 }
                    let quiet = self.behind > 20;
                    self.tick(&cmds, audio, art, quiet);
                    if self.w.tick % 100 == 0 { net.hash = (self.w.tick, self.w.hash()) }
                }
                self.link = Link::Net { cursor: at };
                self.alpha = (head - self.w.tick as f64 + 0.0).clamp(0.0, 1.0) as f32;
                net.winner = self.w.over;
            }
            (Link::Local { acc, speed, paused, pending }, _) => {
                pending.extend(out);
                if !*paused && !self.menu { *acc += dt.min(0.25) as f64 * TICKS_PER_SEC as f64 * *speed }
                let me = self.me;
                let mut left = *acc;
                let mut cmds: Vec<(u8, Command)> = vec![];
                if left >= 1.0 { cmds = pending.drain(..).map(|c| (me, c)).collect() }
                while left >= 1.0 {
                    self.tick(&cmds, audio, art, false);
                    cmds.clear();
                    left -= 1.0;
                    // A machine that cannot keep up runs slower instead of freezing.
                    if get_time() - t0 > 0.040 { left = left.min(0.99) }
                }
                if let Link::Local { acc, .. } = &mut self.link { *acc = left }
                self.alpha = left as f32;
            }
            _ => {}
        }
        let n = self.w.tick - before;
        if n > 0 { self.step_ms = self.step_ms * 0.95 + (get_time() - t0) as f32 * 1000.0 / n as f32 * 0.05 }
        self.sel.retain(|id| self.w.get(*id).is_some());
        let lost = !self.mine().alive;
        if self.ended.is_none() && (lost || self.w.over.is_some()) {
            let won = !lost && self.w.over == Some(self.mine().team);
            self.ended = Some(won);
            self.placing = None;
            audio.play(if won { Sfx::Win } else { Sfx::Lose }, 1.0);
        }
    }

    /// Which music fits what the player is doing and how far the match has come.
    pub fn mood(&mut self) -> Mood {
        if self.ended.is_some() { return Mood::Menu }
        let now = self.view.time;
        if now < self.mood.1 { return self.mood.0 }
        let own = || self.w.iter().filter(|e| e.owner == self.me);
        let homes: Vec<Vec2> = own().filter(|e| matches!(e.kind, Kind::TownCenter | Kind::Castle)).map(|e| vec2(e.x as f32, e.y as f32) / FP as f32).collect();
        let home = |p: Vec2| homes.iter().map(|h| h.distance(p)).fold(f32::MAX, f32::min);
        let (mut fighting, mut marching, mut ships) = (0, 0, 0);
        for e in own() {
            if e.kind.is_ship() { ships += 1 }
            if !e.kind.is_military() { continue }
            if e.anim == Anim::Fight { fighting += 1 } else if e.anim == Anim::Walk && !e.kind.is_ship() && home(vec2(e.x as f32, e.y as f32) / FP as f32) > 22.0 { marching += 1 }
        }
        let hit = now - self.hit.0 < 8.0;
        let m = &self.w.map;
        let at_sea = m.is_water(m.tile_at((self.view.cam.x * FP as f32) as i32, (self.view.cam.y * FP as f32) as i32));
        let mut next = if hit && home(vec2(self.hit.1, self.hit.2)) < 16.0 { Mood::Siege }
            else if hit || fighting >= 3 { Mood::Battle }
            else if marching >= 8 { Mood::March }
            else if ships >= 3 && at_sea { Mood::Sea }
            else { [Mood::Dawn, Mood::Village, Mood::Realm, Mood::Empire][self.mine().age.min(3) as usize] };
        let mut calm = self.mood.2;
        // A lull between two clashes is still the same battle.
        if next >= Mood::Battle { calm = now + 12.0 } else if now < calm { next = self.mood.0 }
        self.mood = (next, now + 1.0, calm);
        next
    }

    fn react(&mut self, e: &Event, audio: &mut Audio, art: &Art, quiet: bool) {
        let me = self.me;
        let tile = |v: i32| v as f32 / FP as f32;
        let now = self.view.time;
        if quiet { return }
        let seen = |g: &Game, x: i32, y: i32| g.watch || g.w.vis[g.mine().team as usize][g.w.map.tile_at(x, y)] == 2;
        let near = |g: &Game, x: i32, y: i32| {
            let d = vec2(tile(x) - g.view.cam.x, tile(y) - g.view.cam.y).length() * g.view.cam.zoom;
            if seen(g, x, y) { (1.0 - d / 16.0).clamp(0.0, 1.0) } else { 0.0 }
        };
        match e {
            Event::Shoot { kind, x, y } => audio.play(if matches!(kind, Kind::Mangonel | Kind::Trebuchet) { Sfx::Boom } else { Sfx::Arrow }, near(self, *x, *y) * 0.5),
            Event::Strike { kind, x, y } => audio.play(if *kind == Kind::Ram { Sfx::Boom } else if *kind == Kind::Villager { Sfx::Thud } else { Sfx::Clang }, near(self, *x, *y) * 0.5),
            Event::Work { r, x, y } => audio.play(match *r { R_TREE => Sfx::Chop, R_GOLD | R_STONE => Sfx::Pick, _ => Sfx::Hammer }, near(self, *x, *y) * 0.22),
            Event::Chant { x, y } => audio.play(Sfx::Chant, near(self, *x, *y) * 0.5),
            Event::Tactic { label, x, y, owner, victim } if (*owner == me || *victim == me) && seen(self, *x, *y) => {
                let c = if *owner == me { GOLD_C } else { Color::new(0.95, 0.7, 0.6, 1.0) };
                let v = &self.view;
                let p = v.cam.project(&self.w.map, tile(*x), tile(*y));
                // One label speaks for every blow of its sort in the fight, and stays quiet for a while afterwards.
                let said = v.floats.iter().any(|f| f.text == *label && f.color == c && now - f.born < 5.0);
                let shown: Vec<Vec2> = v.floats.iter().filter(|f| now - f.born < FLOAT).map(|f| (v.cam.project(&self.w.map, f.x, f.y) - p).abs()).collect();
                let room = shown.len() < 3 && shown.iter().all(|d| d.x > 90.0 || d.y > 50.0);
                if !said && room && Rect::new(0.0, 0.0, screen_width(), screen_height()).contains(p) {
                    self.view.floats.push(Float { text: label.to_string(), x: tile(*x), y: tile(*y), born: now, color: c });
                }
            }
            Event::Death { kind, owner, x, y, face } if seen(self, *x, *y) => {
                if kind.is_building() { audio.play(Sfx::Fall, near(self, *x, *y)) } else if *kind == Kind::DemoShip { audio.play(Sfx::Boom, near(self, *x, *y)) } else { audio.play(Sfx::Thud, near(self, *x, *y) * 0.4) }
                self.view.fell(art, &self.w, *kind, *owner, *x, *y, *face);
            }
            Event::Attacked { owner, x, y } if *owner == me => {
                self.hit = (now, tile(*x), tile(*y));
                self.alarm = Some((now, tile(*x), tile(*y)));
                if now - self.last_alarm > 12.0 {
                    self.last_alarm = now;
                    audio.play(Sfx::Alarm, 0.8);
                    self.say("You are under attack!".into(), BAD);
                }
            }
            Event::Built { kind, owner, x, y } if *owner == me && !kind.is_wall() => {
                audio.play(Sfx::Done, 0.5);
                if *kind != Kind::Farm && *kind != Kind::House { self.say(format!("{} finished", kind.name()), INK) }
                self.alarm = Some((now - 5.0, tile(*x), tile(*y)));
            }
            Event::Trained { owner, kind } if *owner == me && *kind != Kind::Villager => audio.play(Sfx::Done, 0.25),
            Event::Researched { tech, owner } => {
                let t = &TECHS[*tech as usize];
                if *owner == me { audio.play(if *tech < 3 { Sfx::Horn } else { Sfx::Done }, 0.8); self.say(format!("{} complete", t.name), GOLD_C) }
                else if *tech < 3 { let n = self.name(*owner); self.say(format!("{n} reached the {}", t.name), TEAM[*owner as usize % 8]) }
            }
            Event::Captured { owner, from, x, y } if *owner == me || *from == me => {
                audio.play(Sfx::Capture, 0.8);
                self.view.floats.push(Float { text: "Captured".into(), x: tile(*x), y: tile(*y), born: now, color: GOLD_C });
                self.say(if *owner == me { "Villager captured: they now work for you".into() } else { "A villager was carried off!".into() }, if *owner == me { GOOD } else { BAD });
            }
            Event::Converted { kind, owner, from, x, y } if *owner == me || *from == me => {
                self.view.floats.push(Float { text: "Converted".into(), x: tile(*x), y: tile(*y), born: now, color: GOLD_C });
                self.say(format!("{} {}", kind.name(), if *owner == me { "converted to your side" } else { "lost to conversion" }), if *owner == me { GOOD } else { BAD });
            }
            Event::DeepMine { owner, seams } if *owner == me => { audio.play(Sfx::Done, 0.7); self.say(format!("Deep mine opened under {seams} seams"), GOLD_C) }
            Event::Tribute { from, to, res, amount } if *to == me || *from == me => {
                audio.play(Sfx::Coin, 0.8);
                let what = ["food", "wood", "gold", "stone"][*res as usize];
                let s = if *to == me { format!("{} sent you {amount} {what}", self.name(*from)) } else { format!("Sent {amount} {what} to {}", self.name(*to)) };
                self.say(s, GOOD);
            }
            Event::Ask { from, res } if *from != me && !self.w.hostile(*from, me) => {
                audio.play(Sfx::Coin, 0.6);
                let s = format!("{} asks for {}", self.name(*from), ["food", "wood", "gold", "stone"][*res as usize]);
                self.say(s, GOLD_C);
            }
            Event::Say { from, text } if *from != me && !self.w.hostile(*from, me) => { let s = format!("{}: {text}", self.name(*from)); self.say(s, INK) }
            Event::Defeat { player } => { let s = format!("{} has been defeated", self.name(*player)); self.say(s, TEAM[*player as usize % 8]) }
            _ => {}
        }
    }

    // ---- Commands ----

    /// The player's own selected entities, sorted so that orders are stable.
    pub fn own(&self, f: impl Fn(&Ent) -> bool) -> Vec<u32> {
        let mut v: Vec<u32> = self.sel.iter().copied().filter(|id| self.w.get(*id).is_some_and(|e| e.owner == self.me && f(e))).collect();
        v.sort_unstable();
        v
    }
    pub fn own_kind(&self, k: Kind) -> Vec<u32> { self.w.iter().filter(|e| e.owner == self.me && e.kind == k).map(|e| e.id).collect() }
    pub fn order(&mut self, act: Act, queued: bool) {
        let ids = self.own(|e| !e.kind.is_building());
        if ids.is_empty() { return }
        // Orders are limited in size, so a huge army marches as several blocks side by side.
        let k = ids.len().div_ceil(MAX_IDS) as i32;
        for (i, part) in ids.chunks(MAX_IDS).enumerate() {
            let mut a = act;
            if let (Act::Move { x, y, fx, fy, width, .. }, true) = (&mut a, k > 1) {
                let block = if *width > 0 { *width / k } else { 20 * FP };
                if *fx == 0 && *fy == 0 {
                    let c = self.centre(&ids);
                    (*fx, *fy) = (*x - (c.x * FP as f32) as i32, *y - (c.y * FP as f32) as i32);
                }
                let len = dist(*fx, *fy).max(1) as i64;
                let off = (2 * i as i64 - (k as i64 - 1)) * block as i64 / 2;
                *x += (-(*fy as i64) * off / len) as i32;
                *y += (*fx as i64 * off / len) as i32;
                *width = block;
            }
            self.out.push(Command::Order { ids: part.to_vec(), act: a, queued });
        }
    }
    fn centre(&self, ids: &[u32]) -> Vec2 {
        let s = ids.iter().filter_map(|i| self.w.get(*i)).fold(Vec2::ZERO, |a, e| a + vec2(e.x as f32, e.y as f32));
        s / (ids.len().max(1) as f32 * FP as f32)
    }
    pub fn afford(&self, c: &Cost) -> bool { (0..4).all(|r| self.mine().res[r] >= c[r]) }
    pub fn focus(&mut self, x: f32, y: f32) { (self.view.cam.x, self.view.cam.y) = (x, y) }

    /// Right click: the obvious thing for whatever is selected.
    fn smart(&mut self, queued: bool, audio: &mut Audio) {
        let mouse: Vec2 = mouse_position().into();
        let g = self.view.cam.pick(&self.w.map, mouse);
        let (x, y) = ((g.x * FP as f32) as i32, (g.y * FP as f32) as i32);
        let blds = self.own(|e| e.kind.is_building());
        if self.own(|e| !e.kind.is_building()).is_empty() {
            // The thing clicked on counts, not the ground that shows behind it: a tree is tall.
            let on = self.w.get(self.hover).filter(|e| !self.sel.contains(&e.id));
            let (to, icon) = if let Some(e) = on { (vec2(e.x as f32, e.y as f32) / FP as f32, orders::job_on(&self.w, self.me, e, true)) }
                else if let Some(t) = self.hover_res { let (a, b) = self.w.map.xy(t); (vec2(a as f32 + 0.5, b as f32 + 0.5), orders::goods(self.w.map.res[t])) }
                else { (g, orders::WALK) };
            let (x, y) = ((to.x * FP as f32) as i32, (to.y * FP as f32) as i32);
            for at in blds { self.out.push(Command::Rally { at, x, y }) }
            audio.play(orders::sound(icon), 0.35);
            return self.mark(to, GOLD_C, Some(icon), 0.9);
        }
        if self.hover != 0 && !self.sel.contains(&self.hover) { return self.target(queued, audio) }
        let workers = self.own(|e| matches!(e.kind, Kind::Villager | Kind::FishingShip));
        if let (Some(t), false) = (self.hover_res, workers.is_empty()) {
            self.out.push(Command::Order { ids: workers, act: Act::Gather(t as u32), queued });
            let rest = self.own(|e| !e.kind.is_building() && !matches!(e.kind, Kind::Villager | Kind::FishingShip));
            if !rest.is_empty() { self.out.push(Command::Order { ids: rest, act: Act::Move { x, y, fx: 0, fy: 0, attack: false, width: 0 }, queued }) }
            let icon = orders::goods(self.w.map.res[t]);
            audio.play(orders::sound(icon), 0.4);
            let (tx, ty) = self.w.map.xy(t);
            return self.mark(vec2(tx as f32 + 0.5, ty as f32 + 0.5), GOLD_C, Some(icon), 0.9);
        }
        self.order(Act::Move { x, y, fx: 0, fy: 0, attack: false, width: 0 }, queued);
        audio.play(Sfx::Click, 0.35);
        self.mark(g, GOOD, None, 0.0);
    }
    fn mark(&mut self, at: Vec2, color: Color, icon: Option<&'static str>, size: f32) { self.view.pings.push(Ping { x: at.x, y: at.y, born: self.view.time, color, icon, size }) }
    /// Sends the selection at whatever is under the cursor, and shows there what it will do.
    fn target(&mut self, queued: bool, audio: &mut Audio) {
        let workers = !self.own(|e| e.kind == Kind::Villager).is_empty();
        let Some(t) = self.w.get(self.hover) else { return };
        let (icon, at) = (orders::job_on(&self.w, self.me, t, workers), self.view.spot(t));
        let size = BASE[t.kind as usize].size.max(1) as f32;
        self.order(Act::Target(self.hover), queued);
        audio.play(orders::sound(icon), 0.4);
        self.mark(at, match icon { orders::FIGHT => BAD, orders::WALK => GOOD, _ => GOLD_C }, Some(icon), size);
    }

    fn select(&mut self, ids: impl IntoIterator<Item = u32>, add: bool) {
        if !add { self.sel.clear() }
        self.sel.extend(ids);
        self.page = Page::Main;
        self.placing = None;
        self.aiming = false;
        self.market = false;
    }

    fn box_select(&mut self, a: Vec2, b: Vec2, add: bool) {
        let r = Rect::new(a.x.min(b.x), a.y.min(b.y), (a.x - b.x).abs(), (a.y - b.y).abs());
        let hit: Vec<&Ent> = self.view.boxes.iter().filter(|(bx, _)| r.overlaps(&Rect::new(bx.x + bx.w * 0.3, bx.y + bx.h * 0.4, bx.w * 0.4, bx.h * 0.55)))
            .filter_map(|(_, id)| self.w.get(*id)).filter(|e| e.owner == self.me).collect();
        // Soldiers first, then workers, then animals, then buildings, as players expect.
        let pick = |f: &dyn Fn(&Ent) -> bool| hit.iter().filter(|e| f(e)).map(|e| e.id).collect::<Vec<_>>();
        let mut ids = pick(&|e| e.kind.is_military());
        if ids.is_empty() { ids = pick(&|e| matches!(e.kind, Kind::Villager | Kind::FishingShip)) }
        if ids.is_empty() { ids = pick(&|e| e.kind.is_livestock()) }
        if ids.is_empty() { ids = pick(&|e| e.kind.is_building()); ids.truncate(1) }
        if !ids.is_empty() || !add { self.select(ids, add) }
    }

    fn tile_for(&self, kind: Kind, mouse: Vec2) -> (i32, i32) {
        let g = self.view.cam.pick(&self.w.map, mouse);
        let half = BASE[kind as usize].size as f32 / 2.0;
        ((g.x - half + 0.5).floor() as i32, (g.y - half + 0.5).floor() as i32)
    }

    fn ghost(&self, mouse: Vec2) -> Option<(Kind, Vec<(i32, i32)>)> {
        let k = self.placing?;
        if k.is_gate() { return Some((k, vec![self.gate_at(k, mouse).1])) }
        let to = self.tile_for(k, mouse);
        Some((k, match self.wall_from { Some(a) => wall_tiles(a, to), None => vec![to] }))
    }

    /// Direction and place of the gate under the cursor: in line with the player's own wall, along the dragged line, or as
    /// last turned.
    fn gate_at(&self, kind: Kind, mouse: Vec2) -> (u8, (i32, i32)) {
        let to = self.tile_for(kind, mouse);
        let at = self.wall_from.unwrap_or(to);
        let (dx, dy) = (to.0 - at.0, to.1 - at.1);
        let walled = |(x, y): (i32, i32)| self.w.map.inside(x, y) && self.w.get(self.w.map.occ[self.w.map.idx(x, y)]).is_some_and(|e| e.owner == self.me && e.kind.is_wall());
        let dir = if dx.abs() + dy.abs() >= 2 {
            let pair = if dx.abs() > 2 * dy.abs() { [0; 2] } else if dy.abs() > 2 * dx.abs() { [1; 2] } else if dx * dy > 0 { [2, 3] } else { [4, 5] };
            pair.into_iter().rev().max_by_key(|&d| gate_tiles(d, at.0, at.1).into_iter().filter(|t| walled(*t)).count()).unwrap()
        } else if walled(at) { self.w.fit_gate(self.me, kind, at.0, at.1).unwrap_or(self.gate_dir) } else { self.gate_dir };
        (dir, at)
    }

    /// Selects and shows the next unit of a sort that has nothing to do.
    pub fn idle(&mut self, sort: impl Fn(&Ent) -> bool) {
        let idle: Vec<u32> = self.w.iter().filter(|e| e.owner == self.me && sort(e) && e.order == Order::Idle).map(|e| e.id).collect();
        if idle.is_empty() { return }
        self.idle_at = (self.idle_at + 1) % idle.len();
        let id = idle[self.idle_at];
        let e = self.w.get(id).unwrap();
        let (x, y) = (e.x as f32 / FP as f32, e.y as f32 / FP as f32);
        self.select([id], false);
        self.focus(x, y);
    }

    /// Selects the next building of a kind and shows it, or all of them.
    fn go_to(&mut self, kind: &str, every: bool) {
        let mut at: Vec<u32> = self.w.iter().filter(|e| e.owner == self.me && e.kind.is_building() && e.kind.name() == kind && e.done).map(|e| e.id).collect();
        at.sort_unstable();
        let now = at.iter().position(|i| self.sel.contains(i)).map_or(0, |i| i + 1);
        let Some(&id) = at.get(now % at.len().max(1)) else { return };
        if every { return self.select(at, false) }
        let e = self.w.get(id).unwrap();
        let (x, y) = (e.x as f32 / FP as f32, e.y as f32 / FP as f32);
        self.select([id], false);
        self.focus(x, y);
    }

    fn keys(&mut self, ui: &Ui, cfg: &mut Config) {
        let hit = |id: &str| keys::pressed(cfg, id);
        if is_key_pressed(KeyCode::Escape) {
            if self.placing.is_some() || self.aiming { self.placing = None; self.wall_from = None; self.aiming = false } else if self.page != Page::Main { self.page = Page::Main } else if self.market { self.market = false } else { self.menu = !self.menu }
        }
        if hit("menu") { self.menu = true }
        if hit("rotate") && self.placing.is_some_and(Kind::is_gate) { self.gate_dir = [4, 2, 1, 5, 0, 0][self.gate_dir as usize] }
        if hit("idle") { self.idle(|e| e.kind == Kind::Villager) }
        if hit("idle_army") { self.idle(|e| e.kind.is_military()) }
        for (id, ..) in keys::GENERAL { if let Some(kind) = id.strip_prefix("go:") { if hit(id) { self.go_to(kind, shift()) } } }
        if hit("go_selected") { let ids: Vec<u32> = self.sel.iter().copied().collect(); if !ids.is_empty() { let c = self.centre(&ids); self.focus(c.x, c.y) } }
        if hit("go_alert") { if let Some((_, x, y)) = self.alarm { self.focus(x, y) } }
        if hit("army") { let ids: Vec<u32> = self.w.iter().filter(|e| e.owner == self.me && e.kind.is_military()).map(|e| e.id).collect(); self.select(ids, false) }
        if hit("delete") || (is_key_pressed(KeyCode::Backspace) && self.page == Page::Main && keys::label(cfg, "delete") == "Delete") {
            let mut ids = self.own(|_| true);
            // Mac keyboards label Backspace "delete". Deleting is deliberate: one building at a time.
            if ids.iter().any(|i| self.w.get(*i).unwrap().kind.is_building()) { ids.truncate(1) }
            if !ids.is_empty() { self.out.push(Command::Delete { ids: ids.into_iter().take(MAX_IDS).collect() }) }
        }
        if hit("trade") { self.market = !self.market }
        if hit("borders") { self.view.borders = !self.view.borders }
        if hit("stats") { self.stats = !self.stats }
        if let Link::Local { paused, speed, .. } = &mut self.link {
            if hit("pause") { *paused = !*paused }
            if hit("faster") { *speed = (*speed + 0.25).min(4.0) }
            if hit("slower") { *speed = (*speed - 0.25).max(0.5) }
        }
        let zoom = keys::held(cfg, "zoom_in") as i32 - keys::held(cfg, "zoom_out") as i32;
        self.view.cam.zoom = (self.view.cam.zoom * (1.0 + zoom as f32 * get_frame_time().min(0.1) * 1.5)).clamp(0.34, 1.7);
        if hit("grid") { cfg.grid = !cfg.grid; cfg.save() }
        self.grid = cfg.grid;
        let digits = [KeyCode::Key0, KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5, KeyCode::Key6, KeyCode::Key7, KeyCode::Key8, KeyCode::Key9];
        for (i, k) in digits.into_iter().enumerate() {
            if !is_key_pressed(k) { continue }
            if ctrl() { self.groups[i] = self.own(|_| true); continue }
            let g: Vec<u32> = self.groups[i].iter().copied().filter(|id| self.w.get(*id).is_some_and(|e| e.owner == self.me)).collect();
            if g.is_empty() { continue }
            let again = self.last_group.1 == i && get_time() - self.last_group.0 < 0.4;
            self.last_group = (get_time(), i);
            if again { let c = self.centre(&g); self.focus(c.x, c.y) }
            self.select(g, shift());
        }
        // Camera
        let mut d = Vec2::ZERO;
        for (k, v) in [("left", vec2(-1.0, 0.0)), ("right", vec2(1.0, 0.0)), ("up", vec2(0.0, -1.0)), ("down", vec2(0.0, 1.0))] { if keys::held(cfg, k) { d += v } }
        if cfg.edge_scroll && self.drag.is_none() && self.line.is_none() {
            let (m, e) = (ui.mouse, 3.0);
            if m.x <= e { d.x -= 1.0 } else if m.x >= screen_width() - e { d.x += 1.0 }
            if m.y <= e { d.y -= 1.0 } else if m.y >= screen_height() - e { d.y += 1.0 }
        }
        let cam = &mut self.view.cam;
        if d != Vec2::ZERO {
            let d = d * 1100.0 * get_frame_time().min(0.1) / cam.zoom;
            cam.x += d.x / TW + d.y / TH;
            cam.y += d.y / TH - d.x / TW;
        }
    }

    /// Handles everything the mouse does over the battlefield.
    pub fn input(&mut self, ui: &mut Ui, cfg: &mut Config, audio: &mut Audio) {
        let mouse = ui.mouse;
        if ui.focus == 0 { self.keys(ui, cfg) }
        let shift = shift();
        let covered = ui.covered();
        if is_mouse_button_down(MouseButton::Middle) {
            let d = mouse_delta_position() * vec2(screen_width(), screen_height()) / 2.0 / self.view.cam.zoom;
            self.view.cam.x += d.x / TW + d.y / TH;
            self.view.cam.y += d.y / TH - d.x / TW;
        }
        let wheel = mouse_wheel().1;
        if wheel != 0.0 && !covered {
            let before = self.view.cam.pick(&self.w.map, mouse);
            self.view.cam.zoom = (self.view.cam.zoom * (1.0 + wheel.clamp(-3.0, 3.0) * 0.07)).clamp(0.34, 1.7);
            let after = self.view.cam.pick(&self.w.map, mouse);
            self.view.cam.x += before.x - after.x;
            self.view.cam.y += before.y - after.y;
        }
        let n = self.w.map.n as f32;
        self.view.cam.x = self.view.cam.x.clamp(0.0, n);
        self.view.cam.y = self.view.cam.y.clamp(0.0, n);
        (self.hover, self.hover_res) = if covered { (0, None) } else { under(&self.view, &self.w, self.me, mouse) };
        if self.ended.is_some() && !self.mine().alive { return }

        if is_mouse_button_pressed(MouseButton::Left) && !covered && ui.click {
            if let Some(kind) = self.placing {
                let to = self.tile_for(kind, mouse);
                if kind.is_wall() { self.wall_from = Some(to) } else { self.build(kind, (0, to), shift, audio) }
            } else if self.aiming {
                let g = self.view.cam.pick(&self.w.map, mouse);
                if self.hover != 0 && self.w.get(self.hover).is_some_and(|e| self.w.hostile(e.owner, self.me)) { self.target(shift, audio) }
                else { self.mark(g, BAD, Some(orders::FIGHT), 0.6); self.order(Act::Move { x: (g.x * FP as f32) as i32, y: (g.y * FP as f32) as i32, fx: 0, fy: 0, attack: true, width: 0 }, shift) }
                self.aiming = shift;
            } else {
                self.drag = Some(mouse);
            }
        }
        if is_mouse_button_released(MouseButton::Left) {
            if let Some(kind) = self.placing.filter(|k| k.is_gate() && self.wall_from.is_some()) {
                let at = self.gate_at(kind, mouse);
                self.wall_from = None;
                self.build(kind, at, shift, audio);
            }
            if let (Some(kind), Some(from)) = (self.placing, self.wall_from.take()) {
                let to = self.tile_for(kind, mouse);
                let ids = self.own(|e| e.kind == Kind::Villager);
                self.out.push(Command::WallLine { ids, kind, from, to, queued: shift });
                audio.play(Sfx::Hammer, 0.5);
                if !shift { self.placing = None }
            }
            if let Some(a) = self.drag.take() {
                if (a - mouse).length() > 6.0 { self.box_select(a, mouse, shift) } else {
                    let id = self.hover;
                    let again = id != 0 && self.last_click.1 != 0 && get_time() - self.last_click.0 < 0.35;
                    let kind = |i: u32| self.w.get(i).filter(|e| e.owner == self.me).map(|e| (e.kind, e.captive > 0));
                    if again && kind(id).is_some() && kind(id) == kind(self.last_click.1) {
                        let k = kind(id);
                        let ids: Vec<u32> = self.view.boxes.iter().filter(|b| b.0.x < screen_width() && b.0.x + b.0.w > 0.0 && b.0.y < screen_height() && b.0.y + b.0.h > 0.0).map(|b| b.1).filter(|i| kind(*i) == k).collect();
                        self.select(ids, shift);
                    } else if shift && self.sel.contains(&id) {
                        self.sel.remove(&id);
                    } else {
                        let own = kind(id).is_some();
                        self.select((id != 0).then_some(id), shift && own);
                    }
                    self.last_click = (get_time(), id);
                }
            }
        }
        // Right button: click for the obvious order, drag to draw the battle line the troops form.
        if is_mouse_button_pressed(MouseButton::Right) && !covered {
            if self.placing.is_some() || self.aiming { self.placing = None; self.wall_from = None; self.aiming = false } else { self.line = Some(mouse) }
        }
        if is_mouse_button_released(MouseButton::Right) {
            if let Some(a) = self.line.take() {
                match self.battle_line(a, mouse) {
                    Some((mid, f, width)) => {
                        self.order(Act::Move { x: (mid.x * FP as f32) as i32, y: (mid.y * FP as f32) as i32, fx: (f.x * 1024.0) as i32, fy: (f.y * 1024.0) as i32, attack: false, width: (width * FP as f32) as i32 }, shift);
                        audio.play(Sfx::Click, 0.4);
                    }
                    None => self.smart(shift, audio),
                }
            }
        }
    }

    /// Middle, facing and width of a dragged line; the army faces away from where it now stands.
    fn battle_line(&self, a: Vec2, b: Vec2) -> Option<(Vec2, Vec2, f32)> {
        let ids = self.own(|e| !e.kind.is_building());
        if (a - b).length() < 24.0 || ids.len() < 2 { return None }
        let (p, q) = (self.view.cam.pick(&self.w.map, a), self.view.cam.pick(&self.w.map, b));
        let mid = (p + q) / 2.0;
        let mut f = (q - p).normalize_or_zero().perp();
        if f.dot(mid - self.centre(&ids)) < 0.0 { f = -f }
        Some((mid, f, (q - p).length()))
    }

    fn build(&mut self, kind: Kind, (dir, at): (u8, (i32, i32)), shift: bool, audio: &mut Audio) {
        let gate = kind.is_gate();
        if gate && !self.w.can_gate(self.me, kind, dir, at.0, at.1) { return self.say("A gate needs free ground or your own finished wall under all of it".into(), BAD) }
        if !gate && !self.w.can_place(self.me, kind, at.0, at.1) { return self.say(if kind == Kind::Dock { "A dock must straddle the shoreline".into() } else { "Cannot build there".into() }, BAD) }
        if !self.afford(&self.mine().stats[kind as usize].cost) { return self.say(format!("Not enough resources for a {}", kind.name()), BAD) }
        let ids = self.own(|e| e.kind == Kind::Villager);
        let ((x, y), queued) = (at, shift);
        self.out.push(if gate { Command::Gate { ids, kind, dir, x, y, queued } } else { Command::Place { ids, kind, x, y, queued } });
        audio.play(Sfx::Hammer, 0.5);
        if !shift { self.placing = None; self.page = Page::Main }
    }

    pub fn draw(&mut self, art: &mut Art, dt: f32, mouse: Vec2) {
        let ghost = self.ghost(mouse);
        let ghost_dir = self.placing.filter(|k| k.is_gate()).map_or(0, |k| self.gate_at(k, mouse).0);
        let scene = Scene { ghost_dir, w: &self.w, me: self.me, alpha: self.alpha, sel: &self.sel, hover: self.hover, ghost, reveal: self.watch || (self.ended.is_some() && self.hide_end), grid: self.grid };
        self.view.draw(art, &scene, dt);
        orders::draw(art, &self.view, &self.w, self.me, &self.sel);
        // Rally points of selected buildings.
        let (cam, m) = (&self.view.cam, &self.w.map);
        for e in self.sel.iter().filter_map(|i| self.w.get(*i)).filter(|e| e.owner == self.me) {
            if let Some((x, y)) = e.rally {
                let p = cam.project(m, x as f32 / FP as f32, y as f32 / FP as f32);
                art.line(cam.project(m, e.x as f32 / FP as f32, e.y as f32 / FP as f32), p, 1.5, Color::new(1.0, 1.0, 1.0, 0.35));
                let f = art.get("i_flag");
                art.icon(f, Rect::new(p.x - 12.0, p.y - 30.0, 30.0, 32.0), TEAM[self.me as usize % 8], 1.0);
                if e.rally_for != sim::map::R_NONE { orders::sign(art, p + vec2(26.0, -18.0), orders::goods(e.rally_for), GOLD_C, 1.0, None) }
            }
        }
        if let Some(a) = self.drag {
            if (a - mouse).length() > 6.0 { art.frame_rect(Rect::new(a.x.min(mouse.x), a.y.min(mouse.y), (a.x - mouse.x).abs(), (a.y - mouse.y).abs()), 1.5, WHITE) }
        }
        if let Some((mid, f, width)) = self.line.and_then(|a| self.battle_line(a, mouse)) {
            let side = f.perp() * width / 2.0;
            let p = |v: Vec2| self.view.cam.project(&self.w.map, v.x, v.y);
            let c = Color::new(1.0, 0.9, 0.4, 0.95);
            art.line(p(mid - side), p(mid + side), 3.0, c);
            let tip = p(mid + f * 2.0);
            art.line(p(mid), tip, 2.5, c);
            art.line(p(mid + f * 1.4 + f.perp() * 0.45), tip, 2.5, c);
            art.line(p(mid + f * 1.4 - f.perp() * 0.45), tip, 2.5, c);
        }
        art.layer();
    }
}

/// Groups the selection by kind, strongest first.
pub fn by_kind(g: &Game) -> Vec<(Kind, Vec<u32>)> {
    let mut m: HashMap<Kind, Vec<u32>> = HashMap::new();
    for e in g.sel.iter().filter_map(|i| g.w.get(*i)) { m.entry(e.kind).or_default().push(e.id) }
    let mut v: Vec<_> = m.into_iter().collect();
    v.iter_mut().for_each(|x| x.1.sort_unstable());
    v.sort_by_key(|x| (std::cmp::Reverse(x.0.is_military()), x.0));
    v
}
