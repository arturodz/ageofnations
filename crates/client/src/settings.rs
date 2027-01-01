//! The settings screen, the same before and during a match. Every change counts and is saved at once.
use crate::{lang::LANGUAGES, art::*, keys::Editor, sound::*, ui::*, Config};
use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Page { #[default] Graphics, Sound, Controls, Hotkeys, Game }
const PAGES: [(Page, &str); 5] = [(Page::Graphics, "Graphics"), (Page::Sound, "Sound"), (Page::Controls, "Mouse and camera"), (Page::Hotkeys, "Hotkeys"), (Page::Game, "Game")];

#[derive(Default)]
pub struct Screen {
    pub page: Page,
    pub keys: Editor,
    /// Lines on this page when it was last drawn.
    lines: usize,
}

/// When health bars are drawn, besides under the cursor.
#[derive(Clone, Copy, PartialEq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub enum Bars { #[default] Hurt, Always, Picked }

/// Lays the lines of a page out: what a setting is on the left, its control on the right, an explanation under the cursor.
struct Lines<'a> { ui: &'a mut Ui, art: &'a mut Art, r: Rect, at: usize, step: f32 }
impl Lines<'_> {
    fn line(&mut self, name: &str, help: &str) -> Rect {
        let s = self.ui.s;
        let y = self.r.y + self.at as f32 * self.step;
        self.at += 1;
        self.art.text(name, self.r.x, y + self.step * 0.52, 18.0 * s, INK, false);
        if !help.is_empty() { self.ui.hint(Rect::new(self.r.x, y, 750.0 * s, self.step - 8.0 * s), [(name.to_string(), GOLD_C), (help.to_string(), INK)]) }
        Rect::new(self.r.x + 330.0 * s, y, 420.0 * s, self.step - 10.0 * s)
    }
    /// One of a few choices, all in sight.
    fn choice<T: PartialEq + Copy>(&mut self, name: &str, help: &str, v: &mut T, all: &[(T, &str)]) -> bool {
        let r = self.line(name, help);
        let (w, mut hit) = (r.w / all.len() as f32, false);
        for (i, (k, label)) in all.iter().enumerate() {
            if self.ui.toggle(self.art, Rect::new(r.x + i as f32 * w, r.y, w - 4.0 * self.ui.s, r.h), label, true, *v == *k) && *v != *k { (*v, hit) = (*k, true) }
        }
        hit
    }
    fn switch(&mut self, name: &str, help: &str, v: &mut bool) -> bool { self.choice(name, help, v, &[(true, "On"), (false, "Off")]) }
    /// `v` in steps of 5%, shown as percent.
    fn share(&mut self, name: &str, help: &str, v: &mut f32, low: f32, high: f32) -> bool {
        let r = self.line(name, help);
        let bar = Rect { w: r.w - 70.0 * self.ui.s, ..r };
        let hit = self.ui.slider(self.art, bar, v, low, high, 0.05);
        self.art.text(&format!("{:.0}%", *v * 100.0), bar.x + bar.w + 12.0 * self.ui.s, r.y + self.step * 0.52, 18.0 * self.ui.s, GOLD_C, false);
        hit
    }
    fn words(&mut self, name: &str, help: &str, id: u32, text: &mut String, max: usize) {
        let r = self.line(name, help);
        self.ui.field(self.art, r, id, text, max);
    }
}

impl Screen {
    /// `playing` leaves out what only counts before a match. Returns whether it was closed.
    pub fn draw(&mut self, ui: &mut Ui, art: &mut Art, audio: &mut Audio, cfg: &mut Config, r: Rect, playing: bool) -> bool {
        let s = ui.s;
        ui.panel(art, r);
        art.text("Settings", r.x + 24.0 * s, r.y + 42.0 * s, 28.0 * s, GOLD_C, true);
        for (i, (p, name)) in PAGES.into_iter().enumerate() {
            if ui.toggle(art, Rect::new(r.x + (180.0 + 170.0 * i as f32) * s, r.y + 16.0 * s, 162.0 * s, 36.0 * s), name, true, self.page == p) && self.page != p {
                *self = Screen { page: p, ..Default::default() };
                ui.focus = 0;
                audio.play(Sfx::Click, 0.5);
            }
        }
        let inner = Rect::new(r.x + 24.0 * s, r.y + 76.0 * s, r.w - 48.0 * s, r.h - 140.0 * s);
        let mut hit = false;
        // Closer together where a low window or a large interface leaves no room.
        let mut l = Lines { ui, art, r: inner, at: 0, step: (inner.h / self.lines.max(1) as f32).min(48.0 * s) };
        match self.page {
            Page::Graphics => {
                hit |= l.choice("Detail", "Light suits older computers: smaller pictures and fewer particles. Automatic decides from this machine. Counts from the next start.", &mut cfg.low, &[(None, "Automatic"), (Some(true), "Light"), (Some(false), "Full")]);
                if l.switch("Fullscreen", "", &mut cfg.fullscreen) { set_fullscreen(cfg.fullscreen); hit = true }
                hit |= l.switch("Vertical sync", "Keeps the picture from tearing. Off can feel quicker but works the graphics chip harder. Counts from the next start.", &mut cfg.vsync);
                hit |= l.share("Interface size", "Takes effect when you let go.", &mut cfg.ui_scale, 0.8, 1.4);
                hit |= l.choice("Health bars", "When damaged: for a moment after each blow. Selected only: also under the cursor.", &mut cfg.bars, &[(Bars::Hurt, "When damaged"), (Bars::Always, "Always"), (Bars::Picked, "Selected only")]);
                hit |= l.choice("Colours of the players", "The second set stays apart for the colour-blind, whatever colours they cannot tell. Health bars and building places then go from blue over yellow to dark red.", &mut cfg.safe, &[(false, "Usual"), (true, "For the colour-blind")]);
                hit |= l.switch("Friend and foe colours", "You are blue, allies are yellow and enemies are red, whoever they are.", &mut cfg.sides);
                hit |= l.switch("Screen shake", "Heavy blows and falling buildings are felt.", &mut cfg.shake);
                hit |= l.switch("Falling snow", "In lands where snow lies.", &mut cfg.snowing);
                hit |= l.switch("Moving menu pictures", "The pictures behind the menus drift slowly. Off keeps them still.", &mut cfg.drift);
            }
            Page::Sound => {
                let all = [("Everything", "", &mut cfg.master), ("Battle and work", "Weapons, hooves, axes and hammers.", &mut cfg.volume), ("Alerts and interface", "Horns, bells and clicks: attacks on you, finished research, new ages.", &mut cfg.alerts), ("Music", "", &mut cfg.music)];
                for (name, help, v) in all { hit |= l.share(name, help, v, 0.0, 1.0) }
                if hit { audio.set(cfg) }
                let y = l.line("", "");
                if l.ui.button(l.art, Rect { w: 200.0 * s, ..y }, "Test battle", true) { audio.play(Sfx::Clang, 0.7) }
                if l.ui.button(l.art, Rect { x: y.x + 216.0 * s, w: 200.0 * s, ..y }, "Test alert", true) { audio.play(Sfx::Horn, 0.8) }
            }
            Page::Controls => {
                hit |= l.switch("Scroll at screen edges", "Moving the mouse to the edge moves the view.", &mut cfg.edge_scroll);
                hit |= l.share("Scroll speed", "For the edges and the scroll keys.", &mut cfg.scroll, 0.25, 2.5);
                hit |= l.share("Zoom speed", "For the wheel and the zoom keys.", &mut cfg.zoom, 0.25, 2.5);
                hit |= l.switch("Turn the wheel around", "Rolling towards you zooms in.", &mut cfg.wheel_back);
            }
            Page::Hotkeys => self.keys.draw(l.ui, l.art, cfg, Rect { h: inner.h - 4.0 * s, ..inner }),
            Page::Game => {
                if l.choice("Language", "The texts of the game. Names and messages of players stay as they are.", &mut cfg.language, &[(0, LANGUAGES[0]), (1, LANGUAGES[1])]) { crate::lang::choose(cfg.language); hit = true }
                if !playing {
                    l.words("Your name", "What other players see, except on servers with accounts.", 1, &mut cfg.name, 18);
                    hit |= l.choice("Starting speed", "Of single player matches; - and = change it while playing.", &mut cfg.speed, &[(0.75, "Slow"), (1.0, "Normal"), (1.5, "Fast"), (2.0, "Very fast")]);
                }
                hit |= l.switch("Grid on the ground", "Shows the tiles everywhere, not only while placing a building.", &mut cfg.grid);
                hit |= l.switch("Small trees", "Woods at half their height, so that nothing hides behind them.", &mut cfg.small_trees);
                hit |= l.switch("Range of buildings", "A ring as far as towers, castles and town centers in sight can shoot.", &mut cfg.ranges);
                hit |= l.switch("Show borders", "Which land belongs to whom, also on the small map.", &mut cfg.borders);
                if !playing { hit |= l.switch("Film at the start", "Any key skips it.", &mut cfg.film) }
                if !playing { hit |= l.switch("Look for updates", "Asks GitHub at each start whether there is a newer version. Nothing about you is sent, and nothing is installed without your click.", &mut cfg.updates) }
                hit |= l.switch("Performance numbers", "Pictures per second and time per step, in a corner.", &mut cfg.stats);
            }
        }
        self.lines = l.at;
        // While the size is being dragged the slider must not run away from the cursor.
        if !ui.dragging() { ui.user_scale = cfg.ui_scale }
        let y = r.y + r.h - 52.0 * s;
        if self.page != Page::Hotkeys && ui.button(art, Rect::new(r.x + r.w - 224.0 * s, y, 200.0 * s, 36.0 * s), "Defaults for this page", true) {
            self.page.reset(cfg);
            audio.set(cfg);
            set_fullscreen(cfg.fullscreen);
            hit = true;
        }
        let back = ui.button(art, Rect::new(r.x + 24.0 * s, y, 130.0 * s, 36.0 * s), "Back", true);
        if back { ui.focus = 0 }
        if hit || back { cfg.save() }
        back
    }
}

impl Page {
    /// Name and hotkeys are the player's own work and stay.
    fn reset(self, cfg: &mut Config) {
        let d = Config::default();
        match self {
            Page::Graphics => (cfg.low, cfg.fullscreen, cfg.vsync, cfg.ui_scale, cfg.bars, cfg.shake, cfg.snowing, cfg.drift, cfg.safe, cfg.sides) = (d.low, d.fullscreen, d.vsync, d.ui_scale, d.bars, d.shake, d.snowing, d.drift, d.safe, d.sides),
            Page::Sound => (cfg.master, cfg.volume, cfg.alerts, cfg.music) = (d.master, d.volume, d.volume, d.music),
            Page::Controls => (cfg.edge_scroll, cfg.scroll, cfg.zoom, cfg.wheel_back) = (d.edge_scroll, d.scroll, d.zoom, d.wheel_back),
            Page::Game => (cfg.speed, cfg.grid, cfg.small_trees, cfg.ranges, cfg.borders, cfg.stats, cfg.updates, cfg.film) = (d.speed, d.grid, d.small_trees, d.ranges, d.borders, d.stats, d.updates, d.film),
            Page::Hotkeys => {}
        }
    }
}

#[test]
fn defaults_leave_the_players_own_work_alone() {
    let mut c = Config { name: "Ann".into(), volume: 0.0, alerts: 0.0, scroll: 2.0, stats: true, shake: false, ..Config::default() };
    c.keys.insert("idle".into(), "H".into());
    for (p, _) in PAGES { p.reset(&mut c) }
    assert_eq!((c.name.as_str(), c.keys.len()), ("Ann", 1));
    assert_eq!((c.volume, c.alerts, c.scroll, c.stats, c.shake), (0.75, 0.75, 1.0, false, true));
}

#[test]
fn files_from_before_the_list_of_servers_keep_their_server() {
    let c: Config = serde_json::from_str(r#"{"server":"Play.example.org","secret":77}"#).unwrap();
    let mut c = c.complete();
    assert_eq!((c.server.as_str(), c.servers.len()), ("play.example.org:4655", 1));
    // The old identity stays with the old server and goes to no other.
    assert_eq!(c.saved().secret, 77);
    c.server = "other.example.org:4655".into();
    assert!(c.saved().secret != 77 && c.servers.len() == 2);
}

#[test]
fn files_from_older_versions_keep_their_volume() {
    let c: Config = serde_json::from_str(r#"{"name":"Ann","volume":0.0}"#).unwrap();
    let c = c.complete();
    assert_eq!((c.volume, c.alerts, c.master, c.scroll), (0.0, 0.0, 1.0, 1.0));
}
