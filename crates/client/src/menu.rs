//! Screens outside a match: single player setup, online lobby, civilizations, settings.
use crate::{art::*, civs::*, hud::settings_rows, keys::Editor, saves::{Opened, Shelf}, sound::*, tree::{Pick, Tree}, ui::*, Config};
use macroquad::prelude::*;
use net::{Client, LobbyReq, Mode, Talk};
use sim::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Tab { Home, Solo, Saves, Online, Civs, Tree, Settings, Keys }

pub struct Menu {
    pub tab: Tab,
    pub setup: Setup,
    pub llm: bool,
    code: String,
    chat: String,
    /// For ranked games.
    civ: u8,
    pick: Option<(Picker, For)>,
    pub note: String,
    pub editor: Editor,
    pub shelf: Shelf,
    pub tree: Tree,
}

/// Who the civilization being chosen is for.
enum For { Tree, Ranked, Solo(usize), Me, Computer(u8) }

pub enum Go { Stay, Solo(Setup, bool), Open(Box<Opened>, bool), Connect, Disconnect, Quit }

const LEVELS: [&str; 4] = ["Open", "Easy", "Standard", "Hard"];
const POPS: [u16; 5] = [100, 200, 300, 400, 500];

impl Menu {
    pub fn new() -> Menu {
        let seat = |civ, team, ai| Seat { civ, team, ai, boost: 0 };
        Menu {
            tab: Tab::Home, setup: Setup { map: MapKind::Plains, seed: 0, pop: 300, seats: vec![seat(0, 0, 0), seat(1, 1, 2)] }, llm: false,
            code: String::new(), chat: String::new(), civ: 0, pick: None, note: String::new(), editor: Editor::default(), shelf: Shelf::default(), tree: Tree::new(0, None),
        }
    }

    pub fn draw(&mut self, ui: &mut Ui, art: &mut Art, audio: &mut Audio, cfg: &mut Config, net: &mut Option<Client>) -> Go {
        let (sw, sh, s) = (screen_width(), screen_height(), ui.s);
        clear_background(Color::new(0.10, 0.085, 0.065, 1.0));
        self.backdrop(art, sw, sh, s);
        if self.tab == Tab::Tree {
            let picking = self.tree.pick.is_some();
            if !matches!(self.tree.draw(ui, art, None), Pick::Stay) || (is_key_pressed(KeyCode::Escape) && !picking) { self.tab = Tab::Home }
            return Go::Stay;
        }
        if self.pick.as_ref().is_some_and(|p| matches!(p.1, For::Me | For::Computer(_)) && net.as_ref().is_none_or(|n| n.room.is_none())) { (self.pick, ui.focus) = (None, 0) }
        if let Some((mut p, to)) = self.pick.take() {
            match (p.draw(ui, art), to) {
                (Picked::No, to) => self.pick = Some((p, to)),
                (Picked::Cancel, For::Tree) => self.tab = Tab::Home,
                (Picked::Cancel, _) => {}
                (Picked::Civ(c), For::Tree) => (self.tree, self.tab) = (Tree::new(c as usize, None), Tab::Tree),
                (Picked::Civ(c), For::Ranked) => self.civ = c,
                (Picked::Civ(c), For::Solo(i)) => self.setup.seats[i].civ = c,
                // A private game has no word for "random": the lot is drawn here.
                (Picked::Civ(c), to) => if let Some(n) = net.as_mut() { let civ = if c == RANDOM { draw_lot() } else { c }; n.ask(if let For::Computer(seat) = to { LobbyReq::SeatCiv { seat, civ } } else { LobbyReq::Civ(civ) }) }
            }
            return Go::Stay;
        }
        // Everything has to fit across, whatever size the player likes.
        ui.s = ui.s.min(sw / 1080.0).min(sh / 600.0);
        let s = ui.s;
        let mut go = Go::Stay;
        let t = "Age of Nations";
        let size = if self.tab == Tab::Home { 76.0 } else { 40.0 } * s;
        let w = art.width(t, size, true);
        let ty = if self.tab == Tab::Home { 150.0 } else { 52.0 } * s;
        art.text(t, (sw - w) / 2.0 + 3.0 * s, ty + 3.0 * s, size, BLACK, true);
        art.text(t, (sw - w) / 2.0, ty, size, GOLD_C, true);
        if self.tab == Tab::Home {
            for (i, (label, tab)) in [("Single player", Tab::Solo), ("Saved matches and replays", Tab::Saves), ("Play online", Tab::Online), ("Civilizations", Tab::Civs), ("Settings", Tab::Settings)].into_iter().enumerate() {
                if ui.button(art, Rect::new((sw - 300.0 * s) / 2.0, (220.0 + i as f32 * 62.0) * s, 300.0 * s, 50.0 * s), label, true) {
                    audio.play(Sfx::Click, 0.6);
                    self.tab = tab;
                    if tab == Tab::Civs { self.choose(self.tree.civ as u8, For::Tree) }
                    if tab == Tab::Online { go = Go::Connect }
                    if tab == Tab::Saves { self.shelf.scan(&cfg.saves) }
                }
            }
            if ui.button(art, Rect::new((sw - 300.0 * s) / 2.0, 530.0 * s, 300.0 * s, 50.0 * s), "Quit", true) { go = Go::Quit }
            if !self.note.is_empty() { let w = art.width(&self.note, 18.0 * s, false); art.text(&self.note, (sw - w) / 2.0, 190.0 * s, 18.0 * s, BAD, false); }
        } else {
            let r = Rect::new((sw - 1060.0 * s) / 2.0, 72.0 * s, 1060.0 * s, sh - 92.0 * s);
            ui.panel(art, r);
            match self.tab {
                Tab::Solo => go = self.solo(ui, art, r),
                Tab::Saves => if let Some(o) = self.shelf.draw(ui, art, r) { go = Go::Open(Box::new(o), self.llm) },
                Tab::Online => go = self.online(ui, art, r, cfg, net),
                Tab::Keys => self.editor.draw(ui, art, cfg, Rect::new(r.x + 24.0 * s, r.y + 20.0 * s, r.w - 48.0 * s, r.h - 90.0 * s)),
                _ => {
                    art.text("Settings", r.x + 30.0 * s, r.y + 44.0 * s, 28.0 * s, GOLD_C, true);
                    let row = |i: usize| Rect::new(r.x + 30.0 * s, r.y + (70.0 + 50.0 * i as f32) * s, 420.0 * s, 40.0 * s);
                    settings_rows(ui, art, audio, cfg, row);
                    if ui.button(art, Rect::new(r.x + 500.0 * s, r.y + 70.0 * s, 300.0 * s, 40.0 * s), "Keyboard shortcuts", true) { self.tab = Tab::Keys }
                    let label = match cfg.low { None => "Graphics: automatic", Some(true) => "Graphics: light (older computers)", _ => "Graphics: full" };
                    if ui.button(art, row(5), label, true) { cfg.low = match cfg.low { None => Some(true), Some(true) => Some(false), _ => None }; cfg.save() }
                    art.text("Graphics changes apply the next time the game starts.", r.x + 30.0 * s, r.y + 388.0 * s, 15.0 * s, DIM, false);
                    art.text("Your name", r.x + 30.0 * s, r.y + 428.0 * s, 17.0 * s, INK, false);
                    ui.field(art, Rect::new(r.x + 150.0 * s, r.y + 406.0 * s, 300.0 * s, 34.0 * s), 1, &mut cfg.name, 18);
                    art.text("Server", r.x + 30.0 * s, r.y + 472.0 * s, 17.0 * s, INK, false);
                    ui.field(art, Rect::new(r.x + 150.0 * s, r.y + 450.0 * s, 300.0 * s, 34.0 * s), 2, &mut cfg.server, 60);
                }
            }
            if ui.button(art, Rect::new(r.x + 24.0 * s, r.y + r.h - 54.0 * s, 130.0 * s, 38.0 * s), "Back", true) || (is_key_pressed(KeyCode::Escape) && ui.focus == 0) {
                if self.tab == Tab::Online { go = Go::Disconnect }
                self.shelf = Shelf::default();
                cfg.save();
                ui.focus = 0;
                self.tab = Tab::Home;
            }
        }
        go
    }

    fn choose(&mut self, now: u8, to: For) {
        let title = match to { For::Tree => "Civilizations", For::Computer(_) => "Civilization for this computer player", For::Solo(i) if i > 0 => "Civilization for this computer player", For::Ranked => "Civilization for ranked games", _ => "Choose your civilization" };
        self.pick = Some((Picker::new(title, now, !matches!(to, For::Tree)), to));
    }
    /// For pictures: the window with the list `copies` times over, and `find` already typed.
    pub fn show_picker(&mut self, now: u8, copies: usize, find: String) {
        self.choose(now, For::Tree);
        let p = &mut self.pick.as_mut().unwrap().0;
        (p.copies, p.text) = (copies, find);
    }

    fn backdrop(&self, art: &mut Art, sw: f32, sh: f32, s: f32) {
        art.begin(s);
        for (i, k) in [Kind::Castle, Kind::TownCenter, Kind::Castle].into_iter().enumerate() {
            let spr = art.buildings[art.civs[i % art.civs.len()]][&k];
            art.put(spr, vec2(sw * (0.14 + 0.36 * i as f32), sh * 1.02), s * 0.95, false, Color { a: 0.55, ..TEAM[i] }, 0.55);
        }
    }

    fn solo(&mut self, ui: &mut Ui, art: &mut Art, r: Rect) -> Go {
        let s = ui.s;
        art.text("Single player", r.x + 24.0 * s, r.y + 40.0 * s, 26.0 * s, GOLD_C, true);
        let mut rules = (self.setup.map, self.setup.pop);
        rule_rows(ui, art, r, &mut rules, true);
        (self.setup.map, self.setup.pop) = rules;
        let n = self.setup.seats.len();
        let (mut drop, mut choose) = (None, None);
        for i in 0..n {
            let y = r.y + (120.0 + 44.0 * i as f32) * s;
            let name = if i == 0 { "You".to_string() } else { format!("Computer {i}") };
            let seat = &mut self.setup.seats[i];
            if seat_row(ui, art, r.x + 24.0 * s, y, i, &name, seat.civ, &mut seat.team, true) { choose = Some((seat.civ, For::Solo(i))) }
            if i > 0 {
                if ui.button(art, Rect::new(r.x + 560.0 * s, y, 110.0 * s, 34.0 * s), LEVELS[seat.ai as usize], true) { seat.ai = seat.ai % 3 + 1 }
                if n > 2 && ui.button(art, Rect::new(r.x + 680.0 * s, y, 34.0 * s, 34.0 * s), "X", true) { drop = Some(i) }
            }
        }
        if let Some((now, to)) = choose { self.choose(now, to) }
        if let Some(i) = drop { self.setup.seats.remove(i); }
        if n < 8 && ui.button(art, Rect::new(r.x + 24.0 * s, r.y + (124.0 + 44.0 * n as f32) * s, 200.0 * s, 32.0 * s), "Add a computer player", true) {
            self.setup.seats.push(Seat { civ: RANDOM, team: n as u8 % 8, ai: 2, boost: 0 });
        }
        card(ui, art, Rect::new(r.x + 740.0 * s, r.y + 60.0 * s, 300.0 * s, 380.0 * s), self.setup.seats[0].civ);
        let b = Rect::new(r.x + 180.0 * s, r.y + r.h - 54.0 * s, 330.0 * s, 38.0 * s);
        if ui.toggle(art, b, if self.llm { "Claude strategist: on" } else { "Claude strategist: off" }, true, self.llm) { self.llm = !self.llm }
        ui.hint(b, [("Computer strategy by Claude".to_string(), GOLD_C), ("Once a minute Claude studies what each computer team knows and adjusts its plans. The built-in AI still runs the troops. Needs Claude API credentials; each report is billed to that account.".to_string(), INK)]);
        let mixed = self.setup.seats.iter().any(|x| x.team != self.setup.seats[0].team);
        if ui.button(art, Rect::new(r.x + r.w - 260.0 * s, r.y + r.h - 58.0 * s, 236.0 * s, 44.0 * s), if mixed { "Start the match" } else { "Needs two teams" }, mixed) {
            self.setup.seed = net::random();
            let mut setup = self.setup.clone();
            for x in &mut setup.seats { if x.civ == RANDOM { x.civ = draw_lot() } }
            return Go::Solo(setup, self.llm);
        }
        Go::Stay
    }

    fn online(&mut self, ui: &mut Ui, art: &mut Art, r: Rect, cfg: &mut Config, net: &mut Option<Client>) -> Go {
        let s = ui.s;
        art.text("Play online", r.x + 24.0 * s, r.y + 40.0 * s, 26.0 * s, GOLD_C, true);
        let Some(c) = net.as_mut() else {
            art.text(&format!("Could not reach {}. Check the server address in Settings.", cfg.server), r.x + 24.0 * s, r.y + 90.0 * s, 18.0 * s, BAD, false);
            return Go::Stay;
        };
        let status = if c.connected() { format!("Connected to {}, {:.0} ms. Rating {}", cfg.server, c.rtt_ms, c.rating) } else { format!("Connecting to {}...", cfg.server) };
        art.text(&status, r.x + 200.0 * s, r.y + 38.0 * s, 16.0 * s, if c.connected() { DIM } else { BAD }, false);
        if !c.error.is_empty() { art.text(&c.error.clone(), r.x + 24.0 * s, r.y + r.h - 70.0 * s, 17.0 * s, BAD, false); }
        let Some(room) = c.room.clone() else {
            let bw = 320.0 * s;
            let x = r.x + 24.0 * s;
            if c.waiting > 0 {
                art.text(&format!("Looking for an opponent... {} s", c.waiting - 1), x, r.y + 110.0 * s, 24.0 * s, INK, true);
                if ui.button(art, Rect::new(x, r.y + 130.0 * s, bw, 42.0 * s), "Stop looking", true) { c.ask(LobbyReq::Leave) }
                return Go::Stay;
            }
            art.text("Matchmaking", x, r.y + 90.0 * s, 20.0 * s, GOLD_C, true);
            for (i, (label, mode)) in [("Ranked 1 against 1", Mode::Duel), ("Ranked 2 against 2", Mode::Teams)].into_iter().enumerate() {
                if ui.button(art, Rect::new(x, r.y + (104.0 + 50.0 * i as f32) * s, bw, 42.0 * s), label, c.connected()) { c.ask(LobbyReq::Quick { mode, civ: self.civ }) }
            }
            art.text("Private game", x, r.y + 240.0 * s, 20.0 * s, GOLD_C, true);
            if ui.button(art, Rect::new(x, r.y + 254.0 * s, bw, 42.0 * s), "Create a game", c.connected()) { c.ask(LobbyReq::Create { map: MapKind::Plains, pop: 300 }) }
            let entered = ui.field(art, Rect::new(x, r.y + 306.0 * s, 190.0 * s, 42.0 * s), 3, &mut self.code, 8);
            if (ui.button(art, Rect::new(x + 200.0 * s, r.y + 306.0 * s, 120.0 * s, 42.0 * s), "Join code", c.connected() && !self.code.is_empty()) || entered) && !self.code.is_empty() { c.ask(LobbyReq::Join(self.code.trim().to_uppercase())) }
            art.text("Civilization for ranked games", r.x + 420.0 * s, r.y + 90.0 * s, 20.0 * s, GOLD_C, true);
            if civ_button(ui, art, Rect::new(r.x + 420.0 * s, r.y + 104.0 * s, 280.0 * s, 42.0 * s), self.civ, true) { self.choose(self.civ, For::Ranked) }
            card(ui, art, Rect::new(r.x + 740.0 * s, r.y + 72.0 * s, 300.0 * s, 380.0 * s), self.civ);
            return Go::Stay;
        };
        art.text(&format!("Code {}", room.code), r.x + 24.0 * s, r.y + 72.0 * s, 24.0 * s, INK, true);
        art.text(if room.host { "Friends join with this code. You set the rules." } else { "The host starts the match." }, r.x + 190.0 * s, r.y + 71.0 * s, 15.0 * s, DIM, false);
        let mut rules = (room.map, room.pop);
        rule_rows(ui, art, Rect::new(r.x, r.y + 28.0 * s, r.w, r.h), &mut rules, room.host);
        if rules != (room.map, room.pop) { c.ask(LobbyReq::Rules { map: rules.0, pop: rules.1 }) }
        let mut choose = None;
        for (i, seat) in room.seats.iter().enumerate() {
            let y = r.y + (136.0 + 38.0 * i as f32) * s;
            let mine = i == room.me as usize;
            let edit = mine || (room.host && seat.ai > 0);
            let mut team = seat.team;
            let name = if seat.ai > 0 || seat.online { seat.name.clone() } else { format!("{} (away)", seat.name) };
            let pick = seat_row(ui, art, r.x + 24.0 * s, y, i, &name, seat.civ, &mut team, edit);
            let i = i as u8;
            if pick { choose = Some((seat.civ, if mine { For::Me } else { For::Computer(i) })) }
            if team != seat.team { c.ask(if mine { LobbyReq::Team(team) } else { LobbyReq::SeatTeam { seat: i, team } }) }
            let b = Rect::new(r.x + 600.0 * s, y, 118.0 * s, 32.0 * s);
            if room.host {
                if ui.button(art, Rect::new(b.x, y, 28.0 * s, b.h), "-", seat.boost > 0) { c.ask(LobbyReq::SeatBoost { seat: i, boost: seat.boost - 5 }) }
                if ui.button(art, Rect::new(b.x + 90.0 * s, y, 28.0 * s, b.h), "+", seat.boost < BOOST) { c.ask(LobbyReq::SeatBoost { seat: i, boost: seat.boost + 5 }) }
            }
            if room.host || seat.boost > 0 { let t = format!("+{}%", seat.boost); art.text(&t, b.x + 59.0 * s - art.width(&t, 16.0 * s, false) / 2.0, y + 22.0 * s, 16.0 * s, if seat.boost > 0 { GOLD_C } else { DIM }, false); }
            ui.hint(b, [("Handicap".to_string(), GOLD_C), ("Helps a weaker player: this much faster gathering, building and training, and half as much more health and attack.".to_string(), INK)]);
            if room.host && !mine && ui.button(art, Rect::new(r.x + 560.0 * s, y, 34.0 * s, 32.0 * s), "X", true) { c.ask(LobbyReq::RemoveSeat(i)) }
        }
        if room.host && room.seats.len() < 8 {
            for l in 1..=3u8 {
                let b = Rect::new(r.x + (24.0 + 180.0 * (l - 1) as f32) * s, r.y + (142.0 + 38.0 * room.seats.len() as f32) * s, 172.0 * s, 30.0 * s);
                if ui.button(art, b, &format!("Add {} computer", LEVELS[l as usize].to_lowercase()), true) { c.ask(LobbyReq::AddAi { level: l }) }
            }
        }
        // Chat
        let cx = r.x + 740.0 * s;
        art.rect(cx, r.y + 116.0 * s, 300.0 * s, 270.0 * s, Color::new(0.05, 0.045, 0.04, 1.0));
        for (i, l) in room.chat.iter().rev().take(12).enumerate() {
            let Talk::Text(t) = &l.what else { continue };
            let mut l = format!("{}: {t}", l.name);
            while art.width(&l, 15.0 * s, false) > 284.0 * s { l.pop(); }
            art.text(&l, cx + 8.0 * s, r.y + (374.0 - 21.0 * i as f32) * s, 15.0 * s, INK, false);
        }
        if ui.field(art, Rect::new(cx, r.y + 392.0 * s, 300.0 * s, 34.0 * s), 4, &mut self.chat, 80) && !self.chat.trim().is_empty() { c.ask(LobbyReq::Chat { text: std::mem::take(&mut self.chat), allies: false }) }
        if ui.button(art, Rect::new(r.x + 170.0 * s, r.y + r.h - 54.0 * s, 150.0 * s, 38.0 * s), "Leave the game", true) { c.ask(LobbyReq::Leave) }
        if let Some((now, to)) = choose { self.choose(now, to) }
        let ready = room.seats.iter().any(|x| x.team != room.seats[0].team);
        if room.host && ui.button(art, Rect::new(r.x + r.w - 260.0 * s, r.y + r.h - 58.0 * s, 236.0 * s, 44.0 * s), if ready { "Start the match" } else { "Needs two teams" }, ready) { c.ask(LobbyReq::Start) }
        Go::Stay
    }
}

fn rule_rows(ui: &mut Ui, art: &mut Art, r: Rect, v: &mut (MapKind, u16), on: bool) {
    let s = ui.s;
    let y = r.y + 58.0 * s;
    for (i, m) in MAP_KINDS.into_iter().enumerate() {
        if ui.toggle(art, Rect::new(r.x + (24.0 + 104.0 * i as f32) * s, y, 98.0 * s, 34.0 * s), m.name(), on, v.0 == m) { v.0 = m }
    }
    art.text("Population each", r.x + 350.0 * s, y + 22.0 * s, 16.0 * s, INK, false);
    for (i, p) in POPS.into_iter().enumerate() {
        if ui.toggle(art, Rect::new(r.x + (466.0 + 54.0 * i as f32) * s, y, 50.0 * s, 34.0 * s), &p.to_string(), on, v.1 == p) { v.1 = p }
    }
}

/// The civilization as a button that opens the choice.
fn civ_button(ui: &mut Ui, art: &mut Art, r: Rect, civ: u8, on: bool) -> bool {
    let c = CIVS.get(civ as usize);
    let hit = ui.button(art, r, c.map_or("Random", |c| c.name), on);
    if let Some(c) = c { let m = 2.0 * ui.s; art.icon(crate::view::portrait(art, sheet(c.unique), c.unique), Rect::new(r.x + m, r.y + m, r.h, r.h - 2.0 * m), TEAM[0], 1.0) }
    if on { ui.hint(r, [("Click to choose a civilization".to_string(), GOLD_C)]) }
    hit
}

/// Returns whether the player wants to choose the civilization.
#[allow(clippy::too_many_arguments)]
fn seat_row(ui: &mut Ui, art: &mut Art, x: f32, y: f32, i: usize, name: &str, civ: u8, team: &mut u8, on: bool) -> bool {
    let s = ui.s;
    art.rect(x, y + 8.0 * s, 16.0 * s, 16.0 * s, TEAM[i % 8]);
    let size = (17.0 * s).min(17.0 * s * 170.0 * s / art.width(name, 17.0 * s, false).max(1.0));
    art.text(name, x + 24.0 * s, y + 22.0 * s, size, INK, false);
    if ui.button(art, Rect::new(x + 436.0 * s, y, 86.0 * s, 32.0 * s), &format!("Team {}", *team + 1), on) { *team = (*team + 1) % 8 }
    civ_button(ui, art, Rect::new(x + 200.0 * s, y, 226.0 * s, 32.0 * s), civ, on)
}
