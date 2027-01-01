//! Screens outside a match: single player setup, online lobby, civilizations, settings.
use crate::{art::*, civs::*, maps::{Chooser, Chosen}, saves::{Opened, Shelf}, scenes::Scenes, settings, sound::*, tree::{Pick, Tree}, ui::*, Config};
use macroquad::prelude::*;
use net::{account, look, Client, Door, LobbyReq, Login, Mode, Pass, Seen, Talk};
use sim::*;
use std::{collections::HashMap, net::SocketAddr, sync::mpsc::Receiver};

#[derive(Clone, Copy, PartialEq)]
pub enum Tab { Home, Solo, Saves, Online, Civs, Tree, Settings, Learn }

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
    pub update: crate::update::Updater,
    pub settings: settings::Screen,
    /// When the server was last asked to answer.
    asked: f64,
    pub shelf: Shelf,
    pub tree: Tree,
    looks: HashMap<String, Look>,
    /// First server shown, when there are more than fit.
    top: usize,
    form: Form,
    /// The online screen lists matches to watch instead of the best players.
    pub matches: bool,
}

/// What is known about a server on the list.
#[derive(Default)]
struct Look { at: f64, wait: Option<Receiver<Option<Seen>>>, seen: Option<Seen> }

/// What the player is typing to add a server or to log in.
#[derive(Default)]
struct Form { address: String, name: String, word: String, again: String, invite: String, new: bool, forget: bool, wrong: String }

/// Who the civilization being chosen is for.
enum For { Tree, Ranked, Solo(usize), Me, Computer(u8) }

pub enum Go { Stay, Solo(Setup, bool), Open(Box<Opened>, bool), Connect(Option<SocketAddr>), Disconnect, Quit, Guide, Trial(usize) }

const LEVELS: [&str; 4] = ["Open", "Easy", "Standard", "Hard"];
const POPS: [u16; 5] = [100, 200, 300, 400, 500];

impl Menu {
    pub fn new() -> Menu {
        let seat = |civ, team, ai| Seat { civ, team, ai, boost: 0 };
        Menu {
            tab: Tab::Home, setup: Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 0, pop: 300, seats: vec![seat(0, 0, 0), seat(1, 1, 2)] }, llm: false,
            code: String::new(), chat: String::new(), civ: 0, pick: None, maps: None, note: String::new(), update: Default::default(), settings: Default::default(), asked: 0.0, shelf: Shelf::default(), tree: Tree::new(0, None), looks: HashMap::new(), top: 0, form: Form::default(), matches: false,
        }
    }

    pub fn draw(&mut self, ui: &mut Ui, art: &mut Art, audio: &mut Audio, cfg: &mut Config, net: &mut Option<Client>, scenes: &mut Scenes) -> Go {
        let (sw, sh) = (screen_width(), screen_height());
        clear_background(BLACK);
        crate::hues::choose(cfg.safe, []);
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
                Chosen::Map(map, size) => if self.tab == Tab::Solo { (self.setup.map, self.setup.size) = (map, size) } else if let Some(n) = net.as_mut() { let (pop, rules) = n.room.as_ref().map_or((300, Default::default()), |r| (r.pop, r.rules)); n.ask(LobbyReq::Rules { map, size, pop, rules }) }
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
            if !cfg.offered { return crate::learn::offer(ui, art, cfg) }
            for (i, (label, tab)) in [("Learn to play", Tab::Learn), ("Single player", Tab::Solo), ("Play online", Tab::Online), ("Saved matches and replays", Tab::Saves), ("Civilizations", Tab::Civs), ("Settings", Tab::Settings)].into_iter().enumerate() {
                if ui.button(art, Rect::new((sw - 300.0 * s) / 2.0, (208.0 + i as f32 * 54.0) * s, 300.0 * s, 46.0 * s), label, true) {
                    audio.play(Sfx::Click, 0.6);
                    self.tab = tab;
                    if tab == Tab::Civs { self.choose(self.tree.civ as u8, For::Tree) }
                    if tab == Tab::Saves { self.shelf.scan(&cfg.saves) }
                }
            }
            if ui.button(art, Rect::new((sw - 300.0 * s) / 2.0, 532.0 * s, 300.0 * s, 46.0 * s), "Quit", true) { go = Go::Quit }
            if self.update.draw(ui, art) { go = Go::Quit }
            if !self.note.is_empty() { let w = art.width(&self.note, 18.0 * s, false); art.text(&self.note, (sw - w) / 2.0, 190.0 * s, 18.0 * s, BAD, false); }
        } else {
            let r = Rect::new((sw - 1060.0 * s) / 2.0, 72.0 * s, 1060.0 * s, sh - 92.0 * s);
            if self.tab != Tab::Settings { ui.panel(art, r) }
            match self.tab {
                Tab::Solo => go = self.solo(ui, art, r),
                Tab::Saves => if let Some(o) = self.shelf.draw(ui, art, r) { go = Go::Open(Box::new(o), self.llm) },
                Tab::Online => go = self.online(ui, art, r, cfg, net),
                Tab::Learn => go = crate::learn::draw(ui, art, r, cfg),
                _ => if self.settings.draw(ui, art, audio, cfg, r, false) || escape { cfg.save(); (self.tab, ui.focus) = (Tab::Home, 0) },
            }
            // The settings bring their own.
            if self.tab == Tab::Home || self.tab == Tab::Settings { return go }
            if ui.button(art, Rect::new(r.x + 24.0 * s, r.y + r.h - 54.0 * s, 130.0 * s, 38.0 * s), "Back", true) || escape {
                cfg.save();
                ui.focus = 0;
                // From a server back to the list of them.
                if self.tab == Tab::Online && net.is_some() { (self.form, self.looks) = Default::default(); return Go::Disconnect }
                self.shelf = Shelf::default();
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
        let mut rules = (self.setup.map, self.setup.size, self.setup.pop, self.setup.rules);
        if rule_rows(ui, art, r, &mut rules, n, true) { self.maps = Some(Chooser::new(rules.0, rules.1, n)) }
        (self.setup.map, self.setup.size, self.setup.pop, self.setup.rules) = rules;
        let (mut drop, mut choose) = (None, None);
        for i in 0..n {
            let y = r.y + (158.0 + 38.0 * i as f32) * s;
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
        if n < 8 && ui.button(art, Rect::new(r.x + 24.0 * s, r.y + (162.0 + 38.0 * n as f32) * s, 200.0 * s, 32.0 * s), "Add a computer player", true) {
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

    /// The list of servers, with what each says about itself.
    fn servers(&mut self, ui: &mut Ui, art: &mut Art, r: Rect, cfg: &mut Config) -> Go {
        let (s, now) = (ui.s, get_time());
        let x = r.x + 24.0 * s;
        art.text("Play online", x, r.y + 40.0 * s, 26.0 * s, GOLD_C, true);
        art.text("Choose a server", r.x + 200.0 * s, r.y + 38.0 * s, 16.0 * s, DIM, false);
        for v in &mut cfg.servers {
            let l = self.looks.entry(v.address.clone()).or_default();
            if let Some(a) = l.wait.as_ref().and_then(|w| w.try_recv().ok()) {
                (l.wait, l.at, l.seen) = (None, now, a);
                if let Some(a) = l.seen.as_ref().filter(|a| !a.name.is_empty()) { v.name.clone_from(&a.name) }
            } else if l.wait.is_none() && (l.at == 0.0 || now - l.at > 8.0) { l.wait = Some(look(v.address.clone())) }
        }
        let (row, mut join, mut drop) = (62.0 * s, None, None);
        let fit = (((r.h - 200.0 * s) / row) as usize).max(1);
        if ui.over(Rect::new(r.x, r.y, 730.0 * s, r.h)) { let w = mouse_wheel().1; if w < 0.0 { self.top += 1 } else if w > 0.0 { self.top = self.top.saturating_sub(1) } }
        self.top = self.top.min(cfg.servers.len().saturating_sub(fit));
        if cfg.servers.is_empty() { art.text("No servers yet. Add one below.", x, r.y + 96.0 * s, 20.0 * s, INK, false); }
        for (i, v) in cfg.servers.iter().enumerate().skip(self.top).take(fit) {
            let b = Rect::new(x, r.y + 62.0 * s + (i - self.top) as f32 * row, 694.0 * s, row - 8.0 * s);
            let (l, last) = (&self.looks[&v.address], v.address == cfg.server);
            art.rect(b.x, b.y, b.w, b.h, Color::new(0.05, 0.045, 0.04, 0.9));
            art.frame_rect(b, 1.0, if last { GOLD_C } else { Color::new(0.30, 0.24, 0.15, 1.0) });
            let fits = |art: &Art, t: &str, size: f32, w: f32| { let mut t = crate::lang::fixed(t); while art.width(&t, size, false) > w { t.pop(); } t };
            let t = fits(art, &crate::lang::raw(if v.name.is_empty() { &v.address } else { &v.name }), 19.0 * s, 290.0 * s);
            art.text(&t, b.x + 12.0 * s, b.y + 23.0 * s, 19.0 * s, INK, false);
            let t = if v.name.is_empty() { String::new() } else { format!("{}   ", v.address) } + &v.account.as_ref().map_or(String::new(), |a| format!("as {}", a.0));
            let t = fits(art, &t, 14.0 * s, 290.0 * s);
            art.text(&t, b.x + 12.0 * s, b.y + 43.0 * s, 14.0 * s, DIM, false);
            let mid = b.x + 314.0 * s;
            match &l.seen {
                Some(a) => {
                    let fine = a.version == net::VERSION;
                    art.text(if !fine { "Other version of the game" } else { match a.door { Door::Open => "Open to everyone", Door::Accounts => "With accounts", Door::Invited => "By invitation" } }, mid, b.y + 23.0 * s, 16.0 * s, if fine { INK } else { BAD }, false);
                    art.text(&if a.players == 1 { "1 player online".into() } else { format!("{} players online", a.players) }, mid, b.y + 43.0 * s, 14.0 * s, DIM, false);
                    ping(ui, art, vec2(b.x + 554.0 * s, b.y + 33.0 * s), a.ping, true);
                }
                None => { art.text(if l.at == 0.0 { "Looking..." } else { "No answer" }, mid, b.y + 33.0 * s, 16.0 * s, if l.at == 0.0 { DIM } else { BAD }, false); }
            }
            let on = l.seen.as_ref().is_none_or(|a| a.version == net::VERSION);
            if ui.toggle(art, Rect::new(b.x + 568.0 * s, b.y + 10.0 * s, 78.0 * s, 34.0 * s), "Join", on, last) || (last && on && ui.focus == 0 && is_key_pressed(KeyCode::Enter)) { join = Some((v.address.clone(), l.seen.as_ref().map(|a| a.at))) }
            let c = Rect::new(b.x + 652.0 * s, b.y + 10.0 * s, 32.0 * s, 34.0 * s);
            if ui.button(art, c, "X", true) { drop = Some(i) }
            ui.hint(c, [("Take it off the list".to_string(), GOLD_C)]);
        }
        let more = cfg.servers.len().saturating_sub(self.top + fit);
        if more > 0 { art.text(&format!("{more} more below"), x, r.y + 62.0 * s + fit as f32 * row + 10.0 * s, 14.0 * s, DIM, false); }
        let y = r.y + r.h - 112.0 * s;
        let field = Rect::new(x, y, 560.0 * s, 38.0 * s);
        let entered = ui.field(art, field, 5, &mut self.form.address, 120);
        if self.form.address.is_empty() && ui.focus != 5 { art.text("Address of a server, or an invitation", field.x + 10.0 * s, field.y + 25.0 * s, 16.0 * s, DIM, false); }
        if (ui.button(art, Rect::new(x + 568.0 * s, y, 126.0 * s, 38.0 * s), "Add server", !self.form.address.is_empty()) || entered) && !self.form.address.is_empty() {
            if let Some((a, code)) = account::invitation(&self.form.address) {
                // Straight to making the account, with the code filled in.
                cfg.server = a; cfg.saved(); cfg.save();
                (self.asked, self.form, ui.focus) = (now, Form { invite: code, new: true, ..Form::default() }, 0);
                return Go::Connect(None);
            }
            match account::address(&self.form.address) {
                Some(a) => { cfg.server = a; cfg.saved(); cfg.save(); self.form = Form::default(); ui.focus = 0; self.top = usize::MAX }
                None => self.form.wrong = "That is not an address. It looks like play.example.org or 203.0.113.7:4655.".into(),
            }
        }
        if !self.form.wrong.is_empty() { art.text(&self.form.wrong, x + 146.0 * s, r.y + r.h - 29.0 * s, 15.0 * s, BAD, false); }
        let (x, w) = (r.x + 748.0 * s, 284.0 * s);
        art.text("Your name", x, r.y + 78.0 * s, 20.0 * s, GOLD_C, true);
        ui.field(art, Rect::new(x, r.y + 90.0 * s, w, 38.0 * s), 1, &mut cfg.name, 18);
        let mut y = r.y + 150.0 * s;
        for (t, c) in [("Others see it on servers that are open to everyone. Where there are accounts, you go by the name of your account.", INK), ("You can also host a server yourself: the page where you got the game tells how.", DIM)] {
            for l in wrap(art, t, 15.0 * s, w) { art.text(&l, x, y, 15.0 * s, c, false); y += 20.0 * s }
            y += 12.0 * s;
        }
        if let Some(i) = drop {
            let v = cfg.servers.remove(i);
            if v.address == cfg.server { cfg.server = cfg.servers.first().map_or(String::new(), |v| v.address.clone()) }
            cfg.save();
        }
        let Some((address, at)) = join else { return Go::Stay };
        (cfg.server, self.asked, self.form, ui.focus) = (address, now, Form::default(), 0);
        cfg.save();
        Go::Connect(at)
    }

    fn log_in(&mut self, ui: &mut Ui, art: &mut Art, r: Rect, c: &mut Client, title: &str) {
        let (s, f) = (ui.s, &mut self.form);
        let x = r.x + 24.0 * s;
        art.text(title, x, r.y + 40.0 * s, 26.0 * s, GOLD_C, true);
        if c.entering() {
            art.text(&format!("Logging in{}", ".".repeat(1 + (get_time() * 2.0) as usize % 3)), x, r.y + 96.0 * s, 20.0 * s, INK, false);
            return;
        }
        for (i, (label, new)) in [("I have an account", false), ("Make an account", true)].into_iter().enumerate() {
            if ui.toggle(art, Rect::new(x + 214.0 * i as f32 * s, r.y + 66.0 * s, 206.0 * s, 38.0 * s), label, true, f.new == new) { f.new = new; f.wrong.clear(); c.refused.clear() }
        }
        let fields = if !f.new { 2 } else if c.door == Door::Invited { 4 } else { 3 };
        if is_key_pressed(KeyCode::Tab) { ui.focus = 10 + (ui.focus.max(9) - 9) % fields }
        let mut done = false;
        for (i, (label, text, max)) in [("Name", &mut f.name, *account::NAME.end()), ("Password", &mut f.word, *account::PASSWORD.end()), ("Password again", &mut f.again, *account::PASSWORD.end()), ("Invite code", &mut f.invite, 24)].into_iter().take(fields as usize).enumerate() {
            let y = r.y + (126.0 + 50.0 * i as f32) * s;
            art.text(label, x, y + 25.0 * s, 18.0 * s, INK, false);
            done |= ui.entry(art, Rect::new(x + 150.0 * s, y, 270.0 * s, 38.0 * s), 10 + i as u32, text, max, i == 1 || i == 2);
        }
        let y = r.y + (126.0 + 50.0 * fields as f32) * s;
        art.text("Remember me", x, y + 25.0 * s, 18.0 * s, INK, false);
        for (i, (label, forget)) in [("On", false), ("Off", true)].into_iter().enumerate() {
            if ui.toggle(art, Rect::new(x + (150.0 + 137.0 * i as f32) * s, y, 133.0 * s, 38.0 * s), label, true, f.forget == forget) { f.forget = forget }
        }
        done |= ui.toggle(art, Rect::new(x + 150.0 * s, y + 54.0 * s, 270.0 * s, 42.0 * s), if f.new { "Make the account" } else { "Log in" }, true, true);
        if done {
            c.refused.clear();
            f.wrong = if account::same(&f.name).is_none() { "Names have 3 to 16 letters, digits, - or _." }
                else if f.word.is_empty() { "Type your password." }
                else if f.new && f.word.chars().count() < *account::PASSWORD.start() { "That password is too short. It needs at least 8 characters." }
                else if f.new && f.word != f.again { "The two passwords are not the same." }
                else if fields == 4 && f.invite.trim().is_empty() { "Making an account here takes an invite code." } else { "" }.into();
            if f.wrong.is_empty() {
                f.again.clear();
                c.log_in(Login { name: f.name.clone(), pass: Pass::Word(std::mem::take(&mut f.word)), new: f.new, invite: f.invite.clone() });
                ui.focus = 0;
            }
        }
        let why = if c.refused.is_empty() { &f.wrong } else { &c.refused };
        art.text(why, x + 150.0 * s, y + 124.0 * s, 17.0 * s, BAD, false);
        let mut y = r.y + 84.0 * s;
        art.text("Accounts on this server", r.x + 540.0 * s, y, 20.0 * s, GOLD_C, true);
        for (t, c) in [("An account holds your name and your rating. All it takes is a name and a password.", INK), ("Your password never leaves this computer: the server only gets a key that can check it.", INK), (if c.door == Door::Invited { "This server is by invitation: ask whoever runs it for a code. Each code makes one account." } else { "" }, INK), ("Nobody can look up or reset a forgotten password, so keep it somewhere safe.", DIM)] {
            y += 10.0 * s;
            for l in wrap(art, t, 16.0 * s, 470.0 * s) { y += 21.0 * s; art.text(&l, r.x + 540.0 * s, y, 16.0 * s, c, false); }
        }
    }

    fn online(&mut self, ui: &mut Ui, art: &mut Art, r: Rect, cfg: &mut Config, net: &mut Option<Client>) -> Go {
        let s = ui.s;
        // A name that cannot be found leaves no connection at all; a silent server leaves one that never answers.
        let waited = get_time() - self.asked;
        let Some(c) = net.as_mut() else { return self.servers(ui, art, r, cfg) };
        let title = if cfg.saved().name.is_empty() { c.address.clone() } else { crate::lang::named(&cfg.saved().name) };
        if c.gate && !c.connected() && (c.answered() || waited < 5.0) && (!c.entering() || c.room.is_none()) { self.log_in(ui, art, r, c, &title); return Go::Stay }
        if !c.connected() && c.room.is_none() {
            let x = r.x + 24.0 * s;
            art.text("Play online", x, r.y + 40.0 * s, 26.0 * s, GOLD_C, true);
            if waited < 5.0 && c.error.is_empty() {
                art.text(&format!("Connecting to {title}{}", ".".repeat(1 + (waited * 2.0) as usize % 3)), x, r.y + 96.0 * s, 20.0 * s, INK, false);
                return Go::Stay;
            }
            art.text(&if c.error.is_empty() { format!("No answer from {title}") } else { c.error.clone() }, x, r.y + 100.0 * s, 24.0 * s, BAD, true);
            if c.error.is_empty() { art.text("The server may be off, or the address may be wrong.", x, r.y + 130.0 * s, 17.0 * s, INK, false); }
            if ui.toggle(art, Rect::new(x, r.y + 156.0 * s, 200.0 * s, 42.0 * s), "Try again", true, true) { self.asked = get_time(); return Go::Connect(None) }
            return Go::Stay;
        }
        if let (true, Some((name, key))) = (c.connected(), c.key()) {
            let known = (!self.form.forget).then(|| (name.to_string(), key));
            if cfg.saved().account != known { cfg.saved().account = known; cfg.save() }
        }
        art.text("Play online", r.x + 24.0 * s, r.y + 40.0 * s, 26.0 * s, GOLD_C, true);
        art.text(&format!("{title}. {}our rating: {}", c.key().map_or("Y".into(), |k| format!("{}, y", k.0)), c.rating), r.x + 200.0 * s, r.y + 38.0 * s, 16.0 * s, DIM, false);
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
            art.text("Matchmaking", x, r.y + 84.0 * s, 20.0 * s, GOLD_C, true);
            for (i, (label, mode)) in [("Ranked 1 against 1", Mode::Duel), ("Ranked 2 against 2", Mode::Teams)].into_iter().enumerate() {
                if ui.button(art, Rect::new(x + 162.0 * i as f32 * s, r.y + 94.0 * s, 158.0 * s, 38.0 * s), label, c.connected()) { c.ask(LobbyReq::Quick { mode, civ: self.civ, bans: cfg.bans }) }
            }
            let b = Rect::new(x, r.y + 138.0 * s, bw, 36.0 * s);
            if civ_button(ui, art, b, self.civ, true) { self.choose(self.civ, For::Ranked) }
            art.text("Maps you do not want", x, r.y + 198.0 * s, 16.0 * s, INK, false);
            for (i, m) in net::POOL.iter().enumerate() {
                let b = Rect::new(x + 108.0 * (i % 3) as f32 * s, r.y + (206.0 + 32.0 * (i / 3) as f32) * s, 104.0 * s, 28.0 * s);
                let out = cfg.bans >> i & 1 == 1;
                if ui.toggle(art, b, m.name(), out || cfg.bans.count_ones() < net::BANS, out) { cfg.bans ^= 1 << i; cfg.save() }
                if out { for (a, z) in [(b.point(), b.point() + b.size()), (vec2(b.x + b.w, b.y), vec2(b.x, b.y + b.h))] { art.line(a.lerp(z, 0.08), a.lerp(z, 0.92), 1.5 * s, Color { a: 0.55, ..BAD }) } }
                ui.hint(b, [(m.name().to_string(), GOLD_C), (m.about().to_string(), INK), (if out { "Struck out. Click to allow it again" } else { "Click to strike it out; each player can strike out three" }.to_string(), DIM)]);
            }
            art.text("Private game", x, r.y + 328.0 * s, 20.0 * s, GOLD_C, true);
            if ui.button(art, Rect::new(x, r.y + 338.0 * s, bw, 36.0 * s), "Create a game", c.connected()) { c.ask(LobbyReq::Create { map: MapKind::Plains, pop: 300 }) }
            let field = Rect::new(x, r.y + 380.0 * s, 136.0 * s, 36.0 * s);
            let entered = ui.field(art, field, 3, &mut self.code, 8);
            if self.code.is_empty() && ui.focus != 3 { art.text("Code", field.x + 10.0 * s, field.y + 24.0 * s, 16.0 * s, DIM, false); }
            let on = c.connected() && !self.code.trim().is_empty();
            let b = |i: f32| Rect::new(x + (142.0 + 90.0 * i) * s, field.y, 88.0 * s, field.h);
            if (ui.button(art, b(0.0), "Join", on) || entered) && on { c.ask(LobbyReq::Join(self.code.trim().to_uppercase())) }
            if ui.button(art, b(1.0), "Watch", on) { c.ask(LobbyReq::Watch(self.code.trim().to_uppercase())) }
            ui.hint(b(1.0), [("Watch the match with this code".to_string(), GOLD_C), ("You see everything, three minutes after it happened, so that nobody can be helped with it.".to_string(), INK)]);
            card(ui, art, Rect::new(r.x + 740.0 * s, r.y + 58.0 * s, 296.0 * s, r.h - 130.0 * s), self.civ);
            let (x, y) = (r.x + 384.0 * s, r.y + 126.0 * s);
            for (i, (label, on)) in [("Best players", false), ("Matches to watch", true)].into_iter().enumerate() {
                if ui.toggle(art, Rect::new(x + 168.0 * i as f32 * s, r.y + 66.0 * s, 164.0 * s, 34.0 * s), label, true, self.matches == on) { self.matches = on }
            }
            if self.matches { watchable(ui, art, Rect::new(x, r.y + 110.0 * s, 332.0 * s, r.h - 180.0 * s), c) } else { ladder(ui, art, vec2(x, y), c) }
            if c.gate && ui.button(art, Rect::new(r.x + 166.0 * s, r.y + r.h - 54.0 * s, 130.0 * s, 38.0 * s), "Log out", true) { cfg.saved().account = None; cfg.save(); self.looks.clear(); return Go::Disconnect }
            return Go::Stay;
        };
        art.text(&format!("Code {}", room.code), r.x + 24.0 * s, r.y + 72.0 * s, 24.0 * s, INK, true);
        art.text(if room.host { "Friends join with this code. You set the rules." } else { "The host starts the match." }, r.x + 190.0 * s, r.y + 71.0 * s, 15.0 * s, DIM, false);
        let mut rules = (room.map, room.size, room.pop, room.rules);
        if rule_rows(ui, art, Rect::new(r.x, r.y + 28.0 * s, r.w, r.h), &mut rules, room.seats.len(), room.host) { self.maps = Some(Chooser::new(rules.0, rules.1, room.seats.len())) }
        if rules != (room.map, room.size, room.pop, room.rules) { c.ask(LobbyReq::Rules { map: rules.0, size: rules.1, pop: rules.2, rules: rules.3 }) }
        let mut choose = None;
        for (i, seat) in room.seats.iter().enumerate() {
            let y = r.y + (166.0 + 35.0 * i as f32) * s;
            let mine = i == room.me as usize;
            let edit = mine || (room.host && seat.ai > 0);
            let mut team = seat.team;
            let name = if seat.ai > 0 { seat.name.clone() } else if seat.online { crate::lang::named(&seat.name) } else { format!("{} (away)", crate::lang::named(&seat.name)) };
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
                let b = Rect::new(r.x + (24.0 + 180.0 * (l - 1) as f32) * s, r.y + (168.0 + 35.0 * room.seats.len() as f32) * s, 172.0 * s, 30.0 * s);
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
            let mut l = crate::lang::raw(&format!("{}: {t}", l.name));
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

/// A page of the best players here.
fn ladder(ui: &mut Ui, art: &mut Art, at: Vec2, c: &mut Client) {
    let (s, x) = (ui.s, at.x);
    if c.top.is_empty() { art.text("Nobody has finished a ranked match yet.", x, at.y, 15.0 * s, DIM, false); }
    for (i, p) in c.top.iter().enumerate() {
        let (n, y) = (c.top_from + i as u32 + 1, at.y + 24.0 * i as f32 * s);
        let color = if n == c.top_mine { GOLD_C } else { INK };
        let right = |art: &mut Art, t: &str, x: f32, c: Color| { let w = art.width(t, 16.0 * s, false); art.text(t, x - w, y, 16.0 * s, c, false); };
        right(art, &format!("{n}."), x + 40.0 * s, DIM);
        art.text(&crate::lang::raw(&net::clean(&p.name, 20)), x + 48.0 * s, y, 16.0 * s, color, false);
        right(art, &p.rating.to_string(), x + 250.0 * s, color);
        right(art, &if p.games == 1 { "1 match".to_string() } else { format!("{} matches", p.games) }, x + 332.0 * s, DIM);
    }
    let (size, from, all) = (net::PAGE as u32, c.top_from, c.top_all);
    if all <= size { return }
    let b = |x0: f32, w: f32| Rect::new(x + x0 * s, at.y + 230.0 * s, w * s, 30.0 * s);
    if ui.button(art, b(0.0, 40.0), "<", from > 0) { c.page(from.saturating_sub(size)) }
    if ui.button(art, b(44.0, 40.0), ">", from + size < all) { c.page(from + size) }
    if ui.button(art, b(90.0, 104.0), "My place", c.top_mine > 0) { c.page((c.top_mine - 1) / size * size) }
    let t = format!("{} to {} of {all}", from + 1, (from + size).min(all));
    art.text(&t, x + 332.0 * s - art.width(&t, 15.0 * s, false), at.y + 250.0 * s, 15.0 * s, DIM, false);
}

/// Ranked matches under way, each with a button to watch it.
fn watchable(ui: &mut Ui, art: &mut Art, r: Rect, c: &mut Client) {
    let s = ui.s;
    if c.matches.is_empty() { for (i, l) in wrap(art, "No ranked match to watch right now. They appear here three minutes after they have begun.", 15.0 * s, r.w).iter().enumerate() { art.text(l, r.x, r.y + (16.0 + 20.0 * i as f32) * s, 15.0 * s, DIM, false); } }
    let mut go = None;
    for (i, m) in c.matches.iter().enumerate().take((r.h / (52.0 * s)) as usize) {
        let b = Rect::new(r.x, r.y + 52.0 * i as f32 * s, r.w, 48.0 * s);
        art.rect(b.x, b.y, b.w, b.h, Color::new(0.05, 0.045, 0.04, 0.9));
        let side = |t: u8| m.players.iter().filter(|p| p.2 == t).map(|p| format!("{} ({})", net::clean(&p.0, 20), p.1)).collect::<Vec<_>>().join(", ");
        for (k, t) in [side(0), side(1)].map(|t| crate::lang::raw(&t)).into_iter().enumerate() {
            let size = (14.0 * s).min(14.0 * s * 158.0 * s / art.width(&t, 14.0 * s, false).max(1.0));
            art.text(&t, b.x + 8.0 * s, b.y + (19.0 + 20.0 * k as f32) * s, size, INK, false);
        }
        art.text(m.map.name(), b.x + 176.0 * s, b.y + 19.0 * s, 14.0 * s, DIM, false);
        art.text(&format!("{} minutes", m.minutes), b.x + 176.0 * s, b.y + 39.0 * s, 14.0 * s, DIM, false);
        if ui.button(art, Rect::new(b.x + b.w - 74.0 * s, b.y + 8.0 * s, 68.0 * s, 32.0 * s), "Watch", c.connected()) { go = Some(m.code.clone()) }
    }
    if let Some(code) = go { c.ask(LobbyReq::Watch(code)) }
}

/// Map, size and population, as buttons in a row, and below them how to win and to begin. Returns whether the player wants to see the maps.
fn rule_rows(ui: &mut Ui, art: &mut Art, r: Rect, v: &mut (MapKind, Size, u16, Rules), players: usize, on: bool) -> bool {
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
    for (i, (what, name, about)) in [("Victory", v.3.victory.name(), v.3.victory.about()), ("Start", v.3.start.name(), v.3.start.about())].into_iter().enumerate() {
        let b = Rect::new(r.x + (24.0 + 351.0 * i as f32) * s, r.y + 96.0 * s, 343.0 * s, 34.0 * s);
        let next = ui.button(art, b, &format!("{what}: {name}"), on);
        ui.hint(b, [(name, GOLD_C), (about.to_string(), INK)].into_iter().chain(on.then(|| ("Click for the next, right-click for the one before".to_string(), DIM))));
        let step = if next { 1 } else if on && ui.over(b) && is_mouse_button_pressed(MouseButton::Right) { -1 } else { continue };
        if i == 0 { v.3.victory = turn(&VICTORIES, v.3.victory, step) } else { v.3.start = turn(&STARTS, v.3.start, step) }
    }
    pick
}
/// The choice so many places after this one, in a circle.
fn turn<T: Copy + PartialEq>(all: &[T], now: T, step: i32) -> T { all[(all.iter().position(|x| *x == now).unwrap_or(0) as i32 + step).rem_euclid(all.len() as i32) as usize] }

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
