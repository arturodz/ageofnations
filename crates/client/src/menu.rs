//! Screens outside a match: single player setup, online lobby, civilizations, settings.
use crate::{art::*, civs::*, maps::{Chooser, Chosen}, saves::{Opened, Shelf}, scenes::Scenes, settings, sound::*, tree::{Pick, Tree}, ui::*, Config};
use macroquad::prelude::*;
use net::{Client, LobbyReq, Mode, Talk};
use sim::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Tab { Home, Solo, Saves, Online, Civs, Tree, Settings }

pub struct Menu {
    pub tab: Tab,
    pub setup: Setup,
    pub llm: bool,
    code: String,
    chat: String,
    /// For ranked games.
    civ: u8,
    pick: Option<(Picker, For)>,
    /// The window for choosing a map, open over a game being set up.
    pub maps: Option<Chooser>,
    pub note: String,
    pub settings: settings::Screen,
    /// When the server was last asked to answer.
    asked: f64,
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
            tab: Tab::Home, setup: Setup { map: MapKind::Plains, size: Default::default(), seed: 0, pop: 300, seats: vec![seat(0, 0, 0), seat(1, 1, 2)] }, llm: false,
            code: String::new(), chat: String::new(), civ: 0, pick: None, maps: None, note: String::new(), settings: Default::default(), asked: 0.0, shelf: Shelf::default(), tree: Tree::new(0, None),
        }
    }

    pub fn draw(&mut self, ui: &mut Ui, art: &mut Art, audio: &mut Audio, cfg: &mut Config, net: &mut Option<Client>, scenes: &mut Scenes) -> Go {
        let (sw, sh) = (screen_width(), screen_height());
        clear_background(BLACK);
        // Behind a panel the picture steps back.
        let home = self.tab == Tab::Home && self.pick.is_none() && self.maps.is_none();
        scenes.draw(Some(art), cfg.drift, if home { 0.38 } else { 0.0 }, if home { 0.0 } else { 0.42 });
        // Before anything on the screen has used the key for itself.
        let escape = is_key_pressed(KeyCode::Escape) && ui.focus == 0;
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
        if self.tab == Tab::Online && net.as_ref().is_none_or(|n| n.room.as_ref().is_none_or(|r| !r.host)) { self.maps = None }
        if let Some(mut m) = self.maps.take() {
            ui.s = ui.s.min(sw / 1080.0).min(sh / 600.0);
            match m.draw(ui, art) {
                Chosen::No => self.maps = Some(m),
                Chosen::Cancel => {}
                Chosen::Map(map, size) => if self.tab == Tab::Solo { (self.setup.map, self.setup.size) = (map, size) } else if let Some(n) = net.as_mut() { let pop = n.room.as_ref().map_or(300, |r| r.pop); n.ask(LobbyReq::Rules { map, size, pop }) }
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
            for (i, (label, tab)) in [("Single player", Tab::Solo), ("Play online", Tab::Online), ("Saved matches and replays", Tab::Saves), ("Civilizations", Tab::Civs), ("Settings", Tab::Settings)].into_iter().enumerate() {
                if ui.button(art, Rect::new((sw - 300.0 * s) / 2.0, (220.0 + i as f32 * 62.0) * s, 300.0 * s, 50.0 * s), label, true) {
                    audio.play(Sfx::Click, 0.6);
                    self.tab = tab;
                    if tab == Tab::Civs { self.choose(self.tree.civ as u8, For::Tree) }
                    if tab == Tab::Online { (go, self.asked) = (Go::Connect, get_time()) }
                    if tab == Tab::Saves { self.shelf.scan(&cfg.saves) }
                }
            }
            if ui.button(art, Rect::new((sw - 300.0 * s) / 2.0, 530.0 * s, 300.0 * s, 50.0 * s), "Quit", true) { go = Go::Quit }
            if !self.note.is_empty() { let w = art.width(&self.note, 18.0 * s, false); art.text(&self.note, (sw - w) / 2.0, 190.0 * s, 18.0 * s, BAD, false); }
        } else {
            let r = Rect::new((sw - 1060.0 * s) / 2.0, 72.0 * s, 1060.0 * s, sh - 92.0 * s);
            if self.tab != Tab::Settings { ui.panel(art, r) }
            match self.tab {
                Tab::Solo => go = self.solo(ui, art, r),
                Tab::Saves => if let Some(o) = self.shelf.draw(ui, art, r) { go = Go::Open(Box::new(o), self.llm) },
                Tab::Online => go = self.online(ui, art, r, cfg, net),
                _ => if self.settings.draw(ui, art, audio, cfg, r, false) || escape { cfg.save(); (self.tab, ui.focus) = (Tab::Home, 0) },
            }
            // The settings bring their own.
            if self.tab == Tab::Home || self.tab == Tab::Settings { return go }
            if ui.button(art, Rect::new(r.x + 24.0 * s, r.y + r.h - 54.0 * s, 130.0 * s, 38.0 * s), "Back", true) || escape {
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

    fn solo(&mut self, ui: &mut Ui, art: &mut Art, r: Rect) -> Go {
        let s = ui.s;
        art.text("Single player", r.x + 24.0 * s, r.y + 40.0 * s, 26.0 * s, GOLD_C, true);
        let n = self.setup.seats.len();
        let mut rules = (self.setup.map, self.setup.size, self.setup.pop);
        if rule_rows(ui, art, r, &mut rules, n, true) { self.maps = Some(Chooser::new(rules.0, rules.1, n)) }
        (self.setup.map, self.setup.size, self.setup.pop) = rules;
        let (mut drop, mut choose) = (None, None);
        for i in 0..n {
            let y = r.y + (120.0 + 44.0 * i as f32) * s;
            let name = if i == 0 { "You".to_string() } else { format!("Computer {i}") };
            let seat = &mut self.setup.seats[i];
            if seat_row(ui, art, r.x + 24.0 * s, y, i, &name, None, seat.civ, &mut seat.team, true) { choose = Some((seat.civ, For::Solo(i))) }
            if i > 0 {
                let b = Rect::new(r.x + 560.0 * s, y, 110.0 * s, 32.0 * s);
                if ui.button(art, b, LEVELS[seat.ai as usize], true) { seat.ai = seat.ai % 3 + 1 }
                ui.hint(b, [("How well this computer plays".to_string(), GOLD_C), ("Click for the next level".to_string(), INK)]);
                if n > 2 && ui.button(art, Rect::new(r.x + 680.0 * s, y, 34.0 * s, 32.0 * s), "X", true) { drop = Some(i) }
            }
        }
        if let Some((now, to)) = choose { self.choose(now, to) }
        if let Some(i) = drop { self.setup.seats.remove(i); }
        if n < 8 && ui.button(art, Rect::new(r.x + 24.0 * s, r.y + (124.0 + 44.0 * n as f32) * s, 200.0 * s, 32.0 * s), "Add a computer player", true) {
            self.setup.seats.push(Seat { civ: RANDOM, team: n as u8 % 8, ai: 2, boost: 0 });
        }
        card(ui, art, Rect::new(r.x + 740.0 * s, r.y + 58.0 * s, 296.0 * s, r.h - 130.0 * s), self.setup.seats[0].civ);
        let b = Rect::new(r.x + 180.0 * s, r.y + r.h - 54.0 * s, 330.0 * s, 38.0 * s);
        if ui.toggle(art, b, if self.llm { "Claude strategist: on" } else { "Claude strategist: off" }, true, self.llm) { self.llm = !self.llm }
        ui.hint(b, [("Computer strategy by Claude".to_string(), GOLD_C), ("Once a minute Claude studies what each computer team knows and adjusts its plans. The built-in AI still runs the troops. Needs Claude API credentials; each report is billed to that account.".to_string(), INK)]);
        let mixed = self.setup.seats.iter().any(|x| x.team != self.setup.seats[0].team);
        if ui.toggle(art, Rect::new(r.x + r.w - 260.0 * s, r.y + r.h - 54.0 * s, 236.0 * s, 38.0 * s), if mixed { "Start the match" } else { "Needs two teams" }, mixed, mixed) {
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
        // A name that cannot be found leaves no connection at all; a silent server leaves one that never answers.
        let waited = get_time() - self.asked;
        let Some(c) = net.as_mut().filter(|c| c.connected() || c.room.is_some()) else {
            let x = r.x + 24.0 * s;
            if net.is_some() && waited < 5.0 {
                art.text(&format!("Connecting to {}{}", cfg.server, ".".repeat(1 + (waited * 2.0) as usize % 3)), x, r.y + 96.0 * s, 20.0 * s, INK, false);
                return Go::Stay;
            }
            art.text(&format!("No answer from {}", cfg.server), x, r.y + 100.0 * s, 24.0 * s, BAD, true);
            for (i, l) in ["The server may be off, or the address may be wrong.", "To host your own, start the server program and enter that computer's address in Settings."].into_iter().enumerate() {
                art.text(l, x, r.y + (130.0 + 24.0 * i as f32) * s, 17.0 * s, INK, false);
            }
            if ui.toggle(art, Rect::new(x, r.y + 180.0 * s, 200.0 * s, 42.0 * s), "Try again", true, true) { self.asked = get_time(); return Go::Connect }
            if ui.button(art, Rect::new(x + 212.0 * s, r.y + 180.0 * s, 240.0 * s, 42.0 * s), "Change the address", true) { self.settings.page = settings::Page::Game; self.tab = Tab::Settings; return Go::Disconnect }
            return Go::Stay;
        };
        art.text(&format!("{}. Your rating: {}", cfg.server, c.rating), r.x + 200.0 * s, r.y + 38.0 * s, 16.0 * s, DIM, false);
        ping(ui, art, vec2(r.x + r.w - 24.0 * s, r.y + 38.0 * s), c.rtt_ms.clamp(0.0, 9999.0) as u16, true);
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
            card(ui, art, Rect::new(r.x + 740.0 * s, r.y + 58.0 * s, 296.0 * s, r.h - 130.0 * s), self.civ);
            return Go::Stay;
        };
        art.text(&format!("Code {}", room.code), r.x + 24.0 * s, r.y + 72.0 * s, 24.0 * s, INK, true);
        art.text(if room.host { "Friends join with this code. You set the rules." } else { "The host starts the match." }, r.x + 190.0 * s, r.y + 71.0 * s, 15.0 * s, DIM, false);
        let mut rules = (room.map, room.size, room.pop);
        if rule_rows(ui, art, Rect::new(r.x, r.y + 28.0 * s, r.w, r.h), &mut rules, room.seats.len(), room.host) { self.maps = Some(Chooser::new(rules.0, rules.1, room.seats.len())) }
        if rules != (room.map, room.size, room.pop) { c.ask(LobbyReq::Rules { map: rules.0, size: rules.1, pop: rules.2 }) }
        let mut choose = None;
        for (i, seat) in room.seats.iter().enumerate() {
            let y = r.y + (136.0 + 38.0 * i as f32) * s;
            let mine = i == room.me as usize;
            let edit = mine || (room.host && seat.ai > 0);
            let mut team = seat.team;
            let name = if seat.ai > 0 || seat.online { seat.name.clone() } else { format!("{} (away)", seat.name) };
            let pick = seat_row(ui, art, r.x + 24.0 * s, y, i, &name, (seat.ai == 0 && seat.online).then_some(seat.ping), seat.civ, &mut team, edit);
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
        if let Some(me) = room.seats.get(room.me as usize) { card(ui, art, Rect::new(r.x + 740.0 * s, r.y + 58.0 * s, 296.0 * s, r.h - 130.0 * s), me.civ) }
        // The chat stands below the last of eight seats.
        let (log, line) = (Rect::new(r.x + 24.0 * s, r.y + 456.0 * s, 694.0 * s, r.h - 568.0 * s), 21.0 * s);
        let write = Rect::new(log.x, log.y + log.h + 6.0 * s, log.w, 34.0 * s);
        art.rect(log.x, log.y, log.w, log.h, Color::new(0.05, 0.045, 0.04, 1.0));
        for (i, l) in room.chat.iter().rev().take(((log.h - 8.0 * s) / line).max(0.0) as usize).enumerate() {
            let Talk::Text(t) = &l.what else { continue };
            let mut l = format!("{}: {t}", l.name);
            while art.width(&l, 15.0 * s, false) > log.w - 16.0 * s { l.pop(); }
            art.text(&l, log.x + 8.0 * s, log.y + log.h - 10.0 * s - line * i as f32, 15.0 * s, INK, false);
        }
        if ui.field(art, write, 4, &mut self.chat, 80) && !self.chat.trim().is_empty() { c.ask(LobbyReq::Chat { text: std::mem::take(&mut self.chat), allies: false }) }
        if self.chat.is_empty() && ui.focus != 4 { art.text("Write to the other players", write.x + 8.0 * s, write.y + 22.0 * s, 16.0 * s, DIM, false); }
        if ui.button(art, Rect::new(r.x + 170.0 * s, r.y + r.h - 54.0 * s, 150.0 * s, 38.0 * s), "Leave the game", true) { c.ask(LobbyReq::Leave) }
        if let Some((now, to)) = choose { self.choose(now, to) }
        let ready = room.seats.iter().any(|x| x.team != room.seats[0].team);
        if room.host && ui.toggle(art, Rect::new(r.x + r.w - 260.0 * s, r.y + r.h - 54.0 * s, 236.0 * s, 38.0 * s), if ready { "Start the match" } else { "Needs two teams" }, ready, ready) { c.ask(LobbyReq::Start) }
        Go::Stay
    }
}

/// Map, size and population, as buttons in a row. Returns whether the player wants to see the maps.
fn rule_rows(ui: &mut Ui, art: &mut Art, r: Rect, v: &mut (MapKind, Size, u16), players: usize, on: bool) -> bool {
    let s = ui.s;
    let at = |x: f32, w: f32| Rect::new(r.x + x * s, r.y + 58.0 * s, w * s, 34.0 * s);
    let (map, size, pop) = (at(24.0, 260.0), at(292.0, 210.0), at(510.0, 208.0));
    let pick = ui.toggle(art, map, &format!("Map: {}", v.0.name()), on, on);
    ui.hint(map, [(v.0.name().to_string(), GOLD_C), (v.0.about().to_string(), INK)].into_iter().chain(on.then(|| ("Click to choose another".to_string(), DIM))));
    if ui.button(art, size, &format!("Size: {}", v.1.name()), on) { v.1 = SIZES[(v.1 as usize + 1) % SIZES.len()] }
    let n = v.1.tiles(players);
    ui.hint(size, [("Size of the map".to_string(), GOLD_C), (format!("{n} by {n} tiles for {players} players. It grows with every pair of players. Large and huge maps make long matches."), INK)]);
    if ui.button(art, pop, &format!("Population: {}", v.2), on) { v.2 = POPS[(POPS.iter().position(|p| *p == v.2).unwrap_or(0) + 1) % POPS.len()] }
    ui.hint(pop, [("Most people each player can have".to_string(), GOLD_C), ("Click for the next".to_string(), INK)]);
    pick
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
/// `link` is the ping of a person playing online.
#[allow(clippy::too_many_arguments)]
fn seat_row(ui: &mut Ui, art: &mut Art, x: f32, y: f32, i: usize, name: &str, link: Option<u16>, civ: u8, team: &mut u8, on: bool) -> bool {
    let s = ui.s;
    art.rect(x, y + 8.0 * s, 16.0 * s, 16.0 * s, TEAM[i % 8]);
    let room = if link.is_some() { 100.0 } else { 170.0 } * s;
    let size = (17.0 * s).min(17.0 * s * room / art.width(name, 17.0 * s, false).max(1.0));
    if let Some(ms) = link { ping(ui, art, vec2(x + 190.0 * s, y + 22.0 * s), ms, true) }
    art.text(name, x + 24.0 * s, y + 22.0 * s, size, INK, false);
    if ui.button(art, Rect::new(x + 436.0 * s, y, 86.0 * s, 32.0 * s), &format!("Team {}", *team + 1), on) { *team = (*team + 1) % 8 }
    civ_button(ui, art, Rect::new(x + 200.0 * s, y, 226.0 * s, 32.0 * s), civ, on)
}
