//! Age of Nations, the game client.
//!   ageofnations [--profile NAME] [--server HOST[:PORT]] [--low | --full]
//!   ageofnations --smoke --server HOST   plays, drops and rejoins a short online match
//!   ageofnations --bench            render benchmark, prints frame times
//!   ageofnations --shot FILE ...    see `shots` below
//! These three run without a window on macOS; add --window to watch.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod art;
mod civs;
mod clash;
mod fields;
mod fire;
mod fray;
mod game;
mod guide;
mod hues;
mod hud;
mod keys;
mod lang;
mod learn;
mod llm;
mod loading;
mod maps;
mod menu;
mod motion;
#[cfg(target_os = "macos")]
mod quiet;
mod relief;
mod film;
mod music;
mod orders;
mod pages;
mod pile;
mod saves;
mod scenes;
mod settings;
mod sound;
mod talk;
mod town;
mod tree;
mod trials;
mod ui;
mod update;
mod view;
mod walls;
mod water;

use art::*;
use game::*;
use macroquad::prelude::*;
use loading::Loading;
use menu::*;
use net::Client;
use serde::{Deserialize, Serialize};
use sim::*;
use std::{collections::BTreeMap, path::PathBuf};

/// A server on the player's list.
#[derive(Serialize, Deserialize, Clone)]
pub struct Saved {
    pub address: String,
    /// What the server calls itself.
    #[serde(default)]
    pub name: String,
    /// Tells this server who we are, which makes reconnecting automatic. Every server has its own,
    /// so that none can pass for us on another.
    secret: u64,
    /// Name and key of our account there.
    #[serde(default)]
    pub account: Option<(String, net::account::Key)>,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Config {
    pub name: String,
    /// The address of the server used last.
    pub server: String,
    pub servers: Vec<Saved>,
    /// From before there was a list of servers; the first one on it takes it over.
    secret: u64,
    /// Everything, battle and work, alerts and clicks, music.
    pub master: f32,
    pub volume: f32,
    pub alerts: f32,
    pub music: f32,
    pub ui_scale: f32,
    pub edge_scroll: bool,
    pub scroll: f32,
    pub zoom: f32,
    pub wheel_back: bool,
    /// Of single player matches when they begin.
    pub speed: f64,
    pub vsync: bool,
    pub bars: settings::Bars,
    pub shake: bool,
    /// Whether the pictures behind the menus move.
    pub drift: bool,
    pub borders: bool,
    pub stats: bool,
    pub fullscreen: bool,
    /// Size of the window when it was last left alone.
    window: (i32, i32),
    /// None decides from the machine.
    pub low: Option<bool>,
    /// Shortcuts the player changed, by action.
    pub keys: BTreeMap<String, String>,
    /// Command buttons use letters by name instead of the position grid.
    pub classic: bool,
    /// Always show the building grid.
    pub grid: bool,
    /// See the fields of the same names in `View`.
    pub small_trees: bool,
    pub ranges: bool,
    pub snowing: bool,
    /// Asks GitHub at the start for a newer version.
    pub updates: bool,
    /// The film before the menu.
    pub film: bool,
    /// Whether the guided match was played to its end, and whether it was offered; those who have played before need no offer.
    pub guided: bool,
    #[serde(default = "yes")]
    pub offered: bool,
    /// Colours that stay apart for the colour-blind, and only three: one's own, allies, enemies.
    pub safe: bool,
    pub sides: bool,
    /// Maps struck out for ranked matches, as bits for `net::POOL`.
    pub bans: u16,
    /// Best results of the challenges.
    pub best: BTreeMap<String, i32>,
    /// By its place in `lang::LANGUAGES`.
    pub language: usize,
    #[serde(skip)]
    path: PathBuf,
    /// Folder for saved matches and replays.
    #[serde(skip)]
    pub saves: PathBuf,
}

/// Where this system keeps a user's files of all programs; Linux tells settings from data.
fn folder(linux: &str, usual: &str) -> PathBuf {
    let env = |k: &str| std::env::var_os(k).map(PathBuf::from);
    if cfg!(windows) { env("APPDATA") } else if cfg!(target_os = "macos") { env("HOME").map(|h| h.join("Library/Application Support")) } else { env(linux).or(env("HOME").map(|h| h.join(usual))) }.unwrap_or_default().join("ageofnations")
}
const WINDOW: (i32, i32) = (1366, 768);
/// A size to open the window with: a minimized window has none, and a file can say anything.
fn sane(w: (i32, i32)) -> Option<(i32, i32)> { ((800..=7680).contains(&w.0) && (600..=4320).contains(&w.1)).then_some(w) }
fn yes() -> bool { true }
/// Alerts from before they had a volume of their own.
const OLD: f32 = -1.0;
impl Default for Config {
    fn default() -> Self {
        Config { name: "Player".into(), server: format!("127.0.0.1:{}", net::PORT), servers: vec![], secret: net::random(), master: 1.0, volume: 0.75, alerts: OLD, music: 0.5, ui_scale: 1.0, edge_scroll: true, scroll: 1.0, zoom: 1.0, wheel_back: false, speed: 1.0, vsync: true, bars: Default::default(), shake: true, drift: true, borders: true, stats: false, fullscreen: false, window: WINDOW, low: None, keys: BTreeMap::new(), classic: false, grid: false, small_trees: false, ranges: false, snowing: true, updates: true, film: true, guided: false, offered: false, safe: false, sides: false, bans: 0, best: BTreeMap::new(), language: 0, path: PathBuf::new(), saves: PathBuf::new() }
    }
}
impl Config {
    fn load(profile: &str) -> Config {
        // The profile becomes part of a file name.
        let profile: String = profile.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
        let path = folder("XDG_CONFIG_HOME", ".config").join(format!("settings{profile}.json"));
        let saves = folder("XDG_DATA_HOME", ".local/share").join(format!("matches{profile}"));
        let known = std::fs::read(&path).ok().and_then(|b| serde_json::from_slice::<Config>(&b).ok());
        let c = Config { path, saves, ..known.clone().unwrap_or_default().complete() };
        if known.is_none() { c.save() }
        c
    }
    /// Alerts were as loud as everything else before they could be set, and there was one server without a list.
    fn complete(mut self) -> Config {
        if self.alerts < 0.0 { self.alerts = self.volume }
        self.server = net::account::address(&self.server).unwrap_or_default();
        if self.servers.is_empty() && !self.server.is_empty() { self.servers.push(Saved { address: self.server.clone(), name: String::new(), secret: self.secret, account: None }) }
        self
    }
    /// The server used last, put on the list if it is not there.
    pub fn saved(&mut self) -> &mut Saved {
        let i = self.servers.iter().position(|s| s.address == self.server).unwrap_or_else(|| { self.servers.push(Saved { address: self.server.clone(), name: String::new(), secret: net::random(), account: None }); self.servers.len() - 1 });
        &mut self.servers[i]
    }
    /// Joins the server used last; `at` is where it was found, if it was looked for.
    fn connect(&mut self, at: Option<std::net::SocketAddr>) -> Option<Client> {
        let s = self.saved().clone();
        let mut c = Client::connect(&at.map_or(s.address.clone(), |a| a.to_string()), s.secret, &self.name).ok()?;
        c.address = s.address;
        if let Some((name, key)) = s.account { c.log_in(net::Login { name, pass: net::Pass::Key(key), new: false, invite: String::new() }) }
        Some(c)
    }
    pub fn save(&self) {
        if let Some(d) = self.path.parent() { let _ = std::fs::create_dir_all(d); }
        let put = || {
            let mut o = std::fs::OpenOptions::new();
            o.write(true).create(true).truncate(true);
            // Keys of accounts are in there. Windows keeps this folder private by itself.
            #[cfg(unix)]
            std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
            let mut f = o.open(&self.path)?;
            #[cfg(unix)]
            f.set_permissions(std::os::unix::fs::PermissionsExt::from_mode(0o600))?;
            std::io::Write::write_all(&mut f, &serde_json::to_vec_pretty(self).unwrap())
        };
        if let Err(e) = put() { eprintln!("Settings were not saved: {e}") }
    }
}

fn arg(name: &str) -> Option<String> { let a: Vec<String> = std::env::args().collect(); a.iter().position(|x| x == name).map(|i| a.get(i + 1).cloned().unwrap_or_default()) }
fn flag(name: &str) -> bool { std::env::args().any(|a| a == name) }

/// Light graphics unless the machine clearly has room: older laptops have few cores and share memory with the GPU.
fn is_low(cfg: &Config) -> bool {
    if flag("--low") { return true }
    if flag("--full") { return false }
    cfg.low.unwrap_or_else(|| std::thread::available_parallelism().map_or(true, |n| n.get() <= 4))
}

fn conf() -> macroquad::conf::Conf {
    #[cfg(target_os = "macos")]
    if ["--shot", "--bench", "--smoke"].into_iter().any(flag) && !flag("--window") { quiet::hide() }
    let cfg = Config::load(&arg("--profile").unwrap_or_default());
    // A size given by hand is meant in pixels of the screen.
    let (w, h) = arg("--size").and_then(|s| s.split_once('x').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)))).or(sane(cfg.window)).unwrap_or(WINDOW);
    // 16, 32 and 64 pixels wide, one after the other.
    let icon = include_bytes!("../../../packaging/icon.rgba");
    let (small, rest) = icon.split_at(16 * 16 * 4);
    let (medium, big) = rest.split_at(32 * 32 * 4);
    let icon = macroquad::miniquad::conf::Icon { small: small.try_into().unwrap(), medium: medium.try_into().unwrap(), big: big.try_into().unwrap() };
    macroquad::conf::Conf {
        miniquad_conf: Conf {
            // A Mac shows the sharper one of the app itself.
            icon: (!cfg!(target_os = "macos")).then_some(icon),
            window_title: "Age of Nations".into(), window_width: w, window_height: h, high_dpi: !is_low(&cfg) && arg("--size").is_none(), fullscreen: cfg.fullscreen,
            platform: macroquad::miniquad::conf::Platform { swap_interval: Some(if flag("--bench") || !cfg.vsync { 0 } else { 1 }), linux_wm_class: "ageofnations", ..Default::default() },
            ..Default::default()
        },
        draw_call_vertex_capacity: 6000, draw_call_index_capacity: 9000, ..Default::default()
    }
}

#[macroquad::main(conf)]
async fn main() {
    let mut cfg = Config::load(&arg("--profile").unwrap_or_default());
    if flag("--spanish") { cfg.language = 1 }
    lang::choose(cfg.language);
    if let Some(s) = arg("--server") { cfg.server = net::account::address(&s).unwrap_or(s) }
    // A different picture each time, there before anything else is loaded.
    let mut scenes = scenes::Scenes::new(is_low(&cfg), arg("--scene").and_then(|n| n.parse().ok()).unwrap_or(macroquad::miniquad::date::now() as usize));
    if ["--bench", "--smoke", "--shot"].into_iter().all(|f| !flag(f)) { scenes.draw(None, false, 0.0, 0.25); next_frame().await }
    let mut art = Art::load(is_low(&cfg));
    let mut audio = sound::Audio::new().await;
    if !flag("--bench") && !flag("--shot") { audio.set(&cfg) }
    if flag("--smoke") { return smoke(&mut art, &mut audio, cfg).await }
    if flag("--bench") { return bench(&mut art, &mut audio, cfg).await }
    if let Some(f) = arg("--shot") { return shot(&mut art, &mut audio, cfg, &f, &mut scenes).await }
    if cfg.film && !flag("--watch") { film::play(&mut art, &cfg).await }
    let mut tunes = music::Music::default();
    let mut ui = ui::Ui::new(cfg.ui_scale);
    let mut menu = Menu::new();
    if cfg.updates { menu.update = update::Updater::look(folder("XDG_CACHE_HOME", ".cache").join("update")) }
    let mut net: Option<Client> = None;
    let mut loading: Option<Loading> = None;
    let mut game: Option<Game> = if flag("--watch") { Some(spectate(&mut art).await) } else { None };
    // Online matches already left on purpose, so the lobby does not pull the player straight back in.
    let mut left: Option<u64> = None;
    // Closing the window saves the match first.
    prevent_quit();
    let mut shape = (cfg.window, 0.0);
    loop {
        // Kept once it has rested for a second, so not while it is being dragged or leaves the full screen.
        let now = (screen_width() as i32, screen_height() as i32);
        if now != shape.0 { shape = (now, get_time()) } else if now != cfg.window && !cfg.fullscreen && arg("--size").is_none() && sane(now).is_some() && get_time() - shape.1 > 1.0 { cfg.window = now; cfg.save() }
        ui.begin();
        let dt = get_frame_time();
        if let Some(n) = &mut net { n.poll() }
        if game.is_none() {
            // A text field of the menu that was being typed in would keep the keys from the match.
            game = net.as_ref().and_then(|n| online_game(n, left, menu.llm));
            if game.is_some() { loading = Some(Loading::new()); ui.focus = 0 }
        }
        if let Some(g) = &mut game {
            if loading.is_none() && Loading::needed(g) { loading = Some(Loading::new()) }
            if let Some(l) = &mut loading {
                // An online match runs on, and is caught up with behind the picture.
                if matches!(g.link, Link::Net { .. }) { g.update(dt, net.as_mut(), &mut audio, &art) }
                clear_background(BLACK);
                if !l.draw(g, &mut ui, &mut art, &mut scenes, &cfg, net.as_ref()) { loading = None; scenes.next() }
            } else { frame(g, &mut ui, &mut art, &mut audio, &mut cfg, net.as_mut(), dt) }
            let online = matches!(g.link, Link::Net { .. });
            // The room opens again for a rematch. When it is closed after the end, the result stays until the player has seen enough.
            let gone = online && net.as_ref().is_some_and(|n| n.connected() && !n.in_game() && (g.ended.is_none() || n.room.is_some()));
            let quit = is_quit_requested();
            if let Err(e) = saves::keep(g, &cfg.saves, net.as_ref(), g.leave || gone || quit) { eprintln!("{e}"); (menu.note, menu.tab) = (e, Tab::Home) }
            if g.trial.as_ref().is_some_and(|t| t.again) { *g = trials::start(g.trial.as_ref().unwrap().at, &cfg); ui.focus = 0 }
            if g.leave || gone {
                if online && g.leave {
                    // A finished match is left for good; an unfinished one can be rejoined from the online screen.
                    if g.ended.is_some() || g.god { left = net.as_ref().and_then(|n| n.room.as_ref()?.game.as_ref().map(|s| s.seed)); if let Some(n) = &mut net { n.ask(net::LobbyReq::Leave) } } else { net = None; menu.tab = Tab::Home }
                }
                game = None;
                loading = None;
                ui.focus = 0;
            }
            if quit { drop(net); std::process::exit(0) }
        } else {
            match menu.draw(&mut ui, &mut art, &mut audio, &mut cfg, &mut net, &mut scenes) {
                Go::Solo(setup, llm) => {
                    menu.note.clear();
                    let names = setup.seats.iter().enumerate().map(|(i, s)| if i == 0 { cfg.name.clone() } else { format!("{} AI", CIVS[s.civ as usize].name) }).collect();
                    game = Some(Game::new(&setup, 0, names, Link::Local { acc: 0.0, speed: cfg.speed, paused: false, pending: vec![] }, llm));
                    loading = Some(Loading::new());
                }
                Go::Trial(i) => { game = Some(trials::start(i, &cfg)); loading = Some(Loading::new()) }
                Go::Guide => { game = Some(guided(&cfg)); loading = Some(Loading::new()) }
                Go::Open(o, llm) => { menu.note.clear(); game = Some(Game::open(*o, llm)); loading = Some(Loading::new()); menu.shelf = Default::default(); menu.tab = Tab::Home }
                Go::Connect(at) => { menu.note.clear(); net = cfg.connect(at) }
                Go::Disconnect => net = None,
                // Returning from `main` would leave the window open.
                Go::Quit => std::process::exit(0),
                Go::Stay => {}
            }
            if game.is_some() { ui.focus = 0 }
            if is_quit_requested() { drop(net); std::process::exit(0) }
            ui.draw_tip(&mut art);
        }
        art.layer();
        let (mood, civ) = game.as_mut().map_or((music::Mood::Menu, 0), |g| (g.mood(), g.w.players[g.me as usize].civ));
        tunes.update(mood, civ, cfg.master * cfg.music, dt).await;
        next_frame().await
    }
}

/// The first match, with its guide.
fn guided(cfg: &Config) -> Game {
    let setup = guide::setup();
    let names = vec![cfg.name.clone(), format!("{} AI", CIVS[setup.seats[1].civ as usize].name)];
    let mut g = Game::new(&setup, 0, names, Link::Local { acc: 0.0, speed: cfg.speed, paused: false, pending: vec![] }, false);
    g.guide = Some(guide::Guide::new(&g.w));
    g
}

/// `--watch` shows a match between four computer players, `--minutes` (25) after its start; with `--teams` two against two.
async fn spectate(art: &mut Art) -> Game {
    let seed = arg("--seed").and_then(|s| s.parse().ok()).unwrap_or_else(|| macroquad::miniquad::date::now() as u64);
    let seats: Vec<Seat> = (0..4u8).map(|i| Seat { civ: ((seed >> 3) + i as u64 * 11) as u8 % CIVS.len() as u8, team: if flag("--teams") { i % 2 } else { i }, ai: 3, boost: 0 }).collect();
    let names = seats.iter().map(|s| CIVS[s.civ as usize].name.to_string()).collect();
    let mut g = Game::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed, pop: 200, seats }, 0, names, Link::Local { acc: 0.0, speed: 1.0, paused: false, pending: vec![] }, false);
    (g.watch, g.god) = (true, true);
    g.log.clear();
    let ticks = arg("--minutes").and_then(|s| s.parse::<f32>().ok()).unwrap_or(25.0) as u32 * 60 * TICKS_PER_SEC as u32;
    while g.w.tick < ticks && g.w.over.is_none() {
        let t = get_time();
        while get_time() - t < 0.1 && g.w.tick < ticks { g.view.remember(&g.w); g.w.step(&[]) }
        clear_background(BLACK);
        art.layer();
        art.text(&format!("Playing the opening: minute {} of {}", g.w.tick / 1200, ticks / 1200), 40.0, 60.0, 28.0, WHITE, true);
        art.layer();
        next_frame().await;
    }
    g.counts = view::tally(&g.w, 0);
    // Where something is going on.
    let at = g.w.iter().filter(|e| e.kind.is_military()).max_by_key(|e| (e.anim == Anim::Fight, e.id)).map(|e| (e.x as f32 / FP as f32, e.y as f32 / FP as f32));
    if let Some((x, y)) = at { g.focus(x, y) }
    g
}

/// The match this client's room is playing, from its first turn; earlier turns are replayed.
fn online_game(n: &Client, left: Option<u64>, llm: bool) -> Option<Game> {
    let r = n.room.as_ref()?;
    let setup = r.game.as_ref().filter(|g| left != Some(g.seed))?;
    let mut g = Game::new(setup, r.me, r.seats.iter().map(|s| s.name.clone()).collect(), Link::Net { cursor: 0 }, r.host && llm && !r.watch);
    if r.watch { (g.watch, g.god) = (true, true); g.log.clear() }
    Some(g)
}

/// `--smoke` plays a short online match against a computer through the given server, drops the connection midway,
/// rejoins, and checks that the rebuilt world is the one that was left.
async fn smoke(art: &mut Art, audio: &mut sound::Audio, mut cfg: Config) {
    let mut ui = ui::Ui::new(1.0);
    cfg.edge_scroll = false;
    cfg.saves = std::env::temp_dir().join(format!("aon-smoke-{:x}", net::random()));
    let (mut before, mut heard, mut stood): (Option<(u32, usize)>, bool, u32) = (None, false, 0);
    for round in 0..2 {
        let mut n = cfg.connect(None).expect("no such server");
        let (mut game, mut asked, t0): (Option<Game>, u32, f64) = (None, 0, get_time());
        loop {
            ui.begin();
            n.poll();
            if game.is_none() { game = online_game(&n, None, false) }
            if n.connected() && game.is_none() && round == 0 {
                let seats = n.room.as_ref().map_or(0, |r| r.seats.len());
                // One request per step; each waits for the room to show the last one.
                if asked == 0 { n.ask(net::LobbyReq::Create { map: MapKind::Lake, pop: 200 }); asked = 1 }
                else if asked == 1 && seats == 1 { n.ask(net::LobbyReq::AddAi { level: 3 }); asked = 2 }
                else if asked == 2 && seats == 2 { n.ask(net::LobbyReq::Start); asked = 3 }
            }
            if let Some(g) = &mut game {
                if round == 0 && g.w.tick == 40 {
                    let (tc, v) = (g.own_kind(Kind::TownCenter), g.own_kind(Kind::Villager));
                    g.out.push(Command::Train { at: tc[0], kind: Kind::Villager, n: 2 });
                    let tree = g.w.map.res.iter().position(|r| *r == R_TREE).unwrap();
                    g.out.push(Command::Order { ids: v, act: Act::Gather(tree as u32), queued: false });
                    g.out.push(Command::Bell(true));
                    g.talk.out.push(net::LobbyReq::Chat { text: "hello".into(), allies: true });
                    g.signal(vec2(20.0, 30.0), audio);
                }
                if round == 0 && g.w.tick >= 200 && g.pauses == 3 && g.talk.out.is_empty() { g.ask_pause() }
                if g.pause.is_some_and(|p| !p.resuming && p.left < 179) { g.ask_pause() }
                if g.pause.is_some_and(|p| p.resuming) { if stood == 0 { stood = g.w.tick } assert_eq!(g.w.tick, stood, "nothing moves during a pause") }
                heard |= g.signals().len() == 1 && g.log.iter().any(|l| l.1.ends_with(": hello"));
                frame(g, &mut ui, art, audio, &mut cfg, Some(&mut n), get_frame_time());
                assert!(!n.desync, "the server reported a desync");
                if round == 0 && g.w.tick > 400 {
                    assert!(heard, "chat and signals come back");
                    assert!(stood >= 200, "the match was paused");
                    before = Some((g.w.tick, g.own_kind(Kind::Villager).len()));
                    println!("left at tick {} with {} villagers, round trip {:.1} ms, delay {:.0} ms", g.w.tick, before.unwrap().1, n.rtt_ms, n.playout.delay_ms());
                    break;
                }
                if round == 1 && g.behind < 3 && g.w.tick > before.unwrap().0 + 200 {
                    println!("rejoined at tick {} with {} villagers after {:.1} s", g.w.tick, g.own_kind(Kind::Villager).len(), get_time() - t0);
                    assert!(g.own_kind(Kind::Villager).len() >= before.unwrap().1);
                    println!("online match and rejoin: OK");
                    g.out.push(Command::Resign);
                    while g.w.over.is_none() { next_frame().await; ui.begin(); n.poll(); frame(g, &mut ui, art, audio, &mut cfg, Some(&mut n), get_frame_time()) }
                    return files(art, audio, cfg, &mut n, g).await;
                }
            }
            if get_time() - t0 > 60.0 { println!("timed out: connected {}, room {}, error {:?}", n.connected(), n.room.is_some(), n.error); std::process::exit(1) }
            next_frame().await;
        }
        drop(n);
        std::thread::sleep(std::time::Duration::from_secs(3));
    }
}

/// The rest of `--smoke`: the finished online match as a replay, then a match on this machine saved, left and continued.
async fn files(art: &mut Art, audio: &mut sound::Audio, mut cfg: Config, n: &mut Client, g: &mut Game) {
    let mut ui = ui::Ui::new(1.0);
    let only = |dir: &std::path::Path, start: &str| std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).find(|p| p.file_name().unwrap().to_string_lossy().starts_with(start)).unwrap();
    saves::keep(g, &cfg.saves, Some(n), true).unwrap();
    let (code, t0) = (n.room.as_ref().unwrap().code.clone(), get_time());
    n.ask(net::LobbyReq::Rematch(true));
    while !n.room.as_ref().is_some_and(|r| r.game.is_none() && r.code == code && r.seats.len() == 2) { assert!(get_time() - t0 < 10.0, "no rematch: {}", n.error); n.poll(); next_frame().await }
    println!("rematch: OK");
    let mut r = Game::open(saves::load_now(&only(&cfg.saves, "replay-")).unwrap(), false);
    if let Link::Local { speed, .. } = &mut r.link { *speed = 8.0 }
    while r.ended.is_none() { next_frame().await; ui.begin(); frame(&mut r, &mut ui, art, audio, &mut cfg, None, 0.1) }
    assert_eq!((r.w.tick, r.w.hash()), (g.w.tick, g.w.hash()));
    println!("replay of the online match: OK, {} ticks", r.w.tick);

    let mut a = demo(2, 200, MapKind::Lake, 4);
    a.setup.seats[0].ai = 0;
    let setup = a.setup.clone();
    a = Game::new(&setup, 0, a.names, a.link, false);
    let tc = a.own_kind(Kind::TownCenter)[0];
    a.out.push(Command::Train { at: tc, kind: Kind::Villager, n: 3 });
    a.out.push(Command::Bell(true));
    while a.w.tick < 700 { next_frame().await; ui.begin(); frame(&mut a, &mut ui, art, audio, &mut cfg, None, 0.25) }
    saves::keep(&mut a, &cfg.saves, None, true).unwrap();
    let mut b = Game::open(saves::load_now(&only(&cfg.saves, "auto-")).unwrap(), false);
    assert_eq!((b.w.tick, b.w.hash(), b.past.len()), (a.w.tick, a.w.hash(), 2));
    assert!(b.w.iter().any(|e| e.inside != 0), "the bell rang");
    for w in [&mut a.w, &mut b.w] { for _ in 0..500 { w.step(&[]) } }
    assert_eq!(a.w.hash(), b.w.hash());
    println!("saved, left and continued: OK");
    let _ = std::fs::remove_dir_all(&cfg.saves);
    std::process::exit(0)
}

fn frame(g: &mut Game, ui: &mut ui::Ui, art: &mut Art, audio: &mut sound::Audio, cfg: &mut Config, mut net: Option<&mut Client>, dt: f32) {
    g.heed(cfg);
    // The tree may show a people that is not in the match.
    art.equip(g.w.players.iter().map(|p| p.civ).chain(g.tree.iter().map(|t| t.civ)), &g.w.fauna.kinds());
    if g.ended.is_some() && !g.hide_end && g.tree.take().is_some_and(|t| t.pick.is_some()) { ui.focus = 0 }
    if let Some(t) = &g.tree { if t.pick.is_none() && (is_key_pressed(KeyCode::Escape) || keys::pressed(cfg, "tree")) { g.tree = None } } else if g.menu || (g.ended.is_some() && !g.hide_end) { if is_key_pressed(KeyCode::Escape) && ui.focus == 0 { if g.settings.take().is_none() { g.menu = !g.menu } } } else { g.input(ui, cfg, audio) }
    g.update(dt, net.as_deref_mut(), audio, art);
    clear_background(BLACK);
    g.draw(art, dt, ui.mouse);
    art.begin(1.0);
    if !flag("--bare") { hud::hud(g, ui, art, audio, cfg, net.as_deref()) }
    ui.draw_tip(art);
    art.layer();
}

fn demo(seats: usize, pop: u16, map: MapKind, seed: u64) -> Game {
    let civ = |i: usize| arg(["--civ", "--rival"].get(i).unwrap_or(&"")).and_then(|c| c.parse().ok()).unwrap_or(i) % CIVS.len();
    let nth = |n: &str| arg(n).and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
    let rules = Rules { victory: VICTORIES[nth("--victory") % VICTORIES.len()], start: STARTS[nth("--start") % STARTS.len()] };
    let s = Setup { map, size: Default::default(), rules, seed, pop, seats: (0..seats).map(|i| Seat { civ: civ(i) as u8, team: (i % 2) as u8, ai: 3, boost: 0 }).collect() };
    let names = s.seats.iter().map(|x| format!("{} AI", CIVS[x.civ as usize].name)).collect();
    let mut g = Game::new(&s, 0, names, Link::Local { acc: 0.0, speed: 1.0, paused: false, pending: vec![] }, false);
    g.watch = true;
    g
}

/// What wins a match, side by side: a Wonder being built and one that stands, a king, a monk with a relic and a relic on the ground.
fn glory(g: &mut Game) {
    let w = &mut g.w;
    let (x, y) = w.iter().find(|e| e.owner == 0 && e.kind == Kind::TownCenter).map(|e| (e.x / FP, e.y / FP)).unwrap();
    for p in 0..w.players.len() { w.players[p].ai = None }
    for dy in -12..14 { for dx in -14..14 { let t = w.map.idx(x + dx, y + dy); w.map.res[t] = R_NONE } }
    w.add_building(0, Kind::Wonder, x + 4, y - 9, true);
    w.add_building(1, Kind::Wonder, x - 9, y + 4, false);
    w.add_building(0, Kind::Monastery, x + 4, y + 2, true);
    w.add_unit(0, Kind::King, (x + 4) * FP, y * FP);
    let m = w.add_unit(0, Kind::Monk, (x + 3) * FP, (y + 7) * FP);
    w.relics.truncate(4);
    for (r, (a, b)) in w.relics.iter_mut().zip([(6, 8), (0, 6), (0, 0), (0, 0)]) { (r.x, r.y, r.seen) = ((x + a) * FP, (y + b) * FP, 1) }
    let home = w.iter().find(|e| e.owner == 0 && e.kind == Kind::Monastery).map(|e| e.id).unwrap();
    if let [_, a, b, c] = &mut w.relics[..] { (a.by, b.by, c.by) = (m, home, home) }
    for _ in 0..40 { g.view.remember(&g.w); let w = &mut g.w; w.step(&[]) }
    g.focus(x as f32, y as f32);
}

/// Renders the worst case, 8 players at 500 population brawling mid-screen, and reports frame times.
async fn bench(art: &mut Art, audio: &mut sound::Audio, mut cfg: Config) {
    cfg.edge_scroll = false;
    let mut ui = ui::Ui::new(1.0);
    let mut g = demo(8, 500, MapKind::River, 7);
    let homes: Vec<(i32, i32)> = (0..8).map(|p| g.w.iter().find(|e| e.owner == p && e.kind == Kind::TownCenter).map(|e| (e.x, e.y)).unwrap()).collect();
    let kinds = [Kind::Militia, Kind::Spearman, Kind::Archer, Kind::Knight, Kind::Skirmisher, Kind::HorseArcher];
    let c = g.w.map.n * FP / 2;
    for (p, h) in homes.iter().enumerate() {
        let p = p as u8;
        for i in 0..200 { g.w.add_unit(p, Kind::Villager, h.0 + i % 20 * 700, h.1 + 3 * FP + i / 20 * 700); }
        let at = |v: i32| c + (v - c) / 5;
        let ids: Vec<u32> = (0..290).map(|i| g.w.add_unit(p, kinds[i as usize % 6], at(h.0) + i % 20 * 800, at(h.1) + i / 20 * 800)).collect();
        g.w.step(&ids.chunks(60).map(|x| (p, Command::Order { ids: x.to_vec(), act: Act::Move { x: c, y: c, fx: 0, fy: 0, attack: true, width: 0 }, queued: false })).collect::<Vec<_>>());
    }
    let t = std::time::Instant::now();
    art.equip(g.w.players.iter().map(|p| p.civ), &g.w.fauna.kinds());
    println!("pictures of {} peoples loaded in {:.0} ms, {:.0} MB of textures", art.civs.len(), t.elapsed().as_secs_f64() * 1000.0, art.weight() / 1e6);
    println!("rows of the pages of units, and looks left out: {:?}", art.depths());
    println!("{} entities, {}x{} window, light graphics: {}", g.w.iter().count(), screen_width(), screen_height(), is_low(&cfg));
    for (label, zoom) in [("close", 0.8), ("far", 0.34)] {
        g.focus(c as f32 / FP as f32, c as f32 / FP as f32);
        g.view.cam.zoom = zoom;
        let (mut cpu, mut all) = (vec![], vec![]);
        for i in 0..420 {
            ui.begin();
            let t = std::time::Instant::now();
            // Wall time drives the simulation, exactly as in play.
            frame(&mut g, &mut ui, art, audio, &mut cfg, None, get_frame_time());
            cpu.push(t.elapsed().as_secs_f64() * 1000.0);
            let _ = i;
            next_frame().await;
            all.push(t.elapsed().as_secs_f64() * 1000.0);
            if i < 20 { cpu.clear(); all.clear() }
        }
        for v in [&mut cpu, &mut all] { v.sort_by(f64::total_cmp) }
        let at = |v: &[f64], q: f64| v[((v.len() - 1) as f64 * q) as usize];
        let avg = all.iter().sum::<f64>() / all.len() as f64;
        println!("{label:6} {:.0} fps average; frame median {:.1} ms, 99th percentile {:.1} ms; game code {:.1} ms median, {:.1} ms 99th; tick {:.1} ms", 1000.0 / avg, at(&all, 0.5), at(&all, 0.99), at(&cpu, 0.5), at(&cpu, 0.99), g.step_ms);
    }
    std::process::exit(0)
}

/// The animals of the map in rows: at rest in all directions above, and below each hunted or eaten by villagers for `ticks`.
fn wildlife(g: &mut Game, ticks: u32) {
    let c = g.w.map.n / 2;
    let w = &mut g.w;
    w.tame();
    for p in &mut w.players { p.ai = None }
    for (x, y) in (-14..14).flat_map(|y| (-14..14).map(move |x| (c + x, c + y))) { let t = w.map.idx(x, y); if w.map.occ[t] == 0 { w.map.clear_res(t); w.map.cover[t] = 0 } }
    for (i, k) in w.fauna.kinds().into_iter().enumerate() {
        let (owner, way) = (if k.is_livestock() { 0 } else { NOBODY }, i as i32 * 3 - 6);
        // Along a row of the screen from left to right, and rows below each other.
        let at = |col: i32, row: i32| ((c + way + col + row) * FP, (c - way - col + row) * FP);
        for (j, f) in [(0, 1024), (1024, 0), (-724, 724), (724, 724), (-1024, 0), (0, -1024)].into_iter().enumerate() {
            let (x, y) = at(j as i32 % 2, j as i32 / 2 * 2 - 7);
            let id = w.add_unit(owner, k, x, y);
            w.get_mut(id).unwrap().face = f;
        }
        let (x, y) = at(0, 4);
        let prey = w.add_unit(owner, k, x, y);
        let men: Vec<u32> = (0..4).map(|j| w.add_unit(0, Kind::Villager, x + (j - 2) * FP / 2, y + 2 * FP + j % 2 * FP / 2)).collect();
        w.step(&[(0, Command::Order { ids: men, act: Act::Target(prey), queued: false })]);
    }
    w.add_building(0, Kind::Pasture, c + 9, c + 9, true);
    w.players[0].age = 2;
    for _ in 0..ticks { g.view.remember(&g.w); g.w.step(&[]) }
    g.focus(c as f32, c as f32);
}

/// A fixed scene for judging the art: the same things on grass, sand and earth, a walled town, a fire and a fight.
fn stage(g: &mut Game) {
    let c = g.w.map.n / 2;
    let w = &mut g.w;
    for (x, y) in (-24..24).flat_map(|y| (-24..24).map(move |x| (x, y))) {
        let t = w.map.idx(c + x, c + y);
        if w.map.occ[t] != 0 { continue }
        w.map.res[t] = match (x, y) { (-9 | 0 | 9, 11) => R_TREE, (-7 | 2 | 11, 11) => R_GOLD, (-5 | 4 | 13, 11) => R_BERRY, _ => R_NONE };
        if w.map.res[t] != R_NONE { w.map.amount[t] = w.map.fill(t) }
        w.map.terrain[t] = if y < 4 || x - y / 2 < -7 { GRASS } else if x - y / 2 < 2 { SAND } else { DIRT };
    }
    for (i, x) in [-10, -1, 8].into_iter().enumerate() {
        w.add_building(0, Kind::House, c + x, c + 7, true);
        for (j, k) in [Kind::Villager, Kind::Spearman, Kind::Knight, Kind::Archer].into_iter().enumerate() {
            let id = w.add_unit(0, k, (c + x + 3) * FP, (c + 6 + j as i32) * FP);
            // Every facing, mirrored ones included.
            w.get_mut(id).unwrap().face = [(1024, 0), (0, 1024), (724, -724), (-724, 724), (0, -1024), (-1024, 0)][(i + j) % 6];
        }
    }
    // A walled town with a tower, a damaged stretch, one gate open to friends and one locked, and diagonals beside it.
    let lay = |w: &mut World, p: u8, k: Kind, a: (i32, i32), b: (i32, i32)| for (x, y) in command::wall_tiles((c + a.0, c + a.1), (c + b.0, c + b.1)) {
        let t = w.map.idx(x, y);
        if w.map.occ[t] == 0 && w.map.terrain[t] != WATER { w.add_building(p, k, x, y, true); }
    };
    w.add_building(0, Kind::Tower, c + 9, c - 15, true);
    w.add_gate(0, Kind::Gate, 0, c, c + 1, true);
    let locked = w.add_gate(0, Kind::Gate, 1, c - 9, c - 7, true);
    w.get_mut(locked).unwrap().locked = true;
    for (a, b) in [((-9, -15), (9, -15)), ((-9, 1), (9, 1)), ((-9, -15), (-9, 1)), ((9, -15), (9, 1))] { lay(w, 0, Kind::Wall, a, b) }
    for (k, gate, dir, x, y) in [(Kind::Wall, Kind::Gate, 5, 15, -4), (Kind::Palisade, Kind::PalisadeGate, 0, 15, -14), (Kind::Palisade, Kind::PalisadeGate, 3, -16, -8)] {
        w.add_gate(0, gate, dir, c + x, c + y, true);
        let (from, to) = match dir { 0 => ((x - 5, y), (x + 5, y)), 3 => ((x - 4, y - 4), (x + 5, y + 5)), _ => ((x - 5, y + 5), (x + 5, y - 5)) };
        lay(w, 0, k, from, to);
    }
    // The other players' styles, for games with more of them.
    for p in 1..w.players.len() as i32 {
        let (x, y) = (-22 + p % 3 * 12, 15 + p / 3 * 4);
        w.add_gate(p as u8, Kind::Gate, 0, c + x + 5, c + y, true);
        lay(w, p as u8, Kind::Wall, (x, y), (x + 10, y));
    }
    let spoilt: Vec<u32> = w.iter().filter(|e| e.kind.is_wall() && !e.kind.is_gate() && ((e.y / FP == c + 1 && (3..7).contains(&(e.x / FP - c))) || (e.x / FP - e.y / FP == -8 && e.x / FP > c - 14))).map(|e| e.id).collect();
    for id in spoilt { let e = w.get_mut(id).unwrap(); e.hp /= 4 }
    for (i, x) in (10..15).enumerate() {
        let id = w.add_building(0, Kind::Wall, c + x, c + 1, false);
        let e = w.get_mut(id).unwrap();
        e.work = e.need * i as i32 / 5;
    }
    for (k, x, y) in [(Kind::Castle, -7, -12), (Kind::Monastery, 0, -12), (Kind::Market, 4, -8), (Kind::Barracks, -3, -6), (Kind::House, -7, -5), (Kind::House, 5, -12), (Kind::House, 2, -3), (Kind::House, -6, -2)] { w.add_building(0, k, c + x, c + y, true); }
    let burning: Vec<u32> = w.iter().filter(|e| matches!(e.kind, Kind::Barracks | Kind::Market)).map(|e| e.id).collect();
    for id in burning { let e = w.get_mut(id).unwrap(); e.hp /= 4 }
    for i in 0..60 {
        w.add_unit((i % 2) as u8, [Kind::Militia, Kind::Knight, Kind::Archer][i as usize % 3], (c - 5) * FP + i % 10 * 900, (c + 3) * FP + i / 10 * 500);
    }
    for i in 0..9 { w.add_unit(0, Kind::Spearman, (c - 6 + i % 3 * 5) * FP, (c - 13 + i / 3 * 5) * FP); }
    g.view = view::View::new(&g.w);
    for _ in 0..30 { g.view.remember(&g.w); g.w.step(&[]) }
    // Someone on his way through every gate that is not locked.
    let walks = [((1, -2), (1, 5)), ((13, -6), (18, -1)), ((16, -16), (16, -11)), ((-14, -10), (-19, -5))].map(|(a, b)| {
        let id = g.w.add_unit(0, Kind::Villager, (c + a.0) * FP, (c + a.1) * FP);
        (0, Command::Order { ids: vec![id], act: Act::Move { x: (c + b.0) * FP, y: (c + b.1) * FP, fx: 0, fy: 0, attack: false, width: 0 }, queued: false })
    });
    g.view.remember(&g.w);
    g.w.step(&walks);
    g.focus(c as f32, c as f32);
}

/// A scout on a round of five places, a villager with three jobs in a row, and soldiers sent at an enemy.
fn errands(g: &mut Game) {
    for p in &mut g.w.players { p.ai = None }
    let c = g.w.map.n / 2;
    let foe = g.w.add_unit(1, Kind::Militia, (c + 7) * FP, (c - 3) * FP);
    let tree = (0..g.w.map.res.len()).filter(|t| g.w.map.res[*t] == sim::map::R_TREE).min_by_key(|t| { let (x, y) = g.w.map.xy(*t); (x - c).abs() + (y - c).abs() }).unwrap();
    let (scout, man) = (g.w.add_unit(0, Kind::Scout, (c - 3) * FP, c * FP), g.w.add_unit(0, Kind::Villager, c * FP, (c + 3) * FP));
    let troop: Vec<u32> = (0..6).map(|i| g.w.add_unit(0, Kind::Spearman, (c + 1) * FP + i * 500, (c - 6) * FP)).collect();
    let order = |ids: &[u32], act, queued| (0, Command::Order { ids: ids.to_vec(), act, queued });
    let mut all: Vec<_> = [(-7, -3), (-4, -8), (3, -9), (9, 1), (4, 7)].iter().enumerate().map(|(i, p)| order(&[scout], Act::Move { x: (c + p.0) * FP, y: (c + p.1) * FP, fx: 0, fy: 0, attack: false, width: 0 }, i > 0)).collect();
    all.push(order(&[man], Act::Gather(tree as u32), false));
    all.push(order(&troop, Act::Target(foe), false));
    g.view.remember(&g.w);
    g.w.step(&all);
    g.sel = [scout, man].into_iter().chain(troop).collect();
    if let Some(i) = arg("--errand").and_then(|s| s.parse::<usize>().ok()) { g.sel = [scout, man, foe].get(i).copied().into_iter().collect() }
    // Nobody, but the tree itself.
    if g.sel.is_empty() { g.sel_res = Some(tree) }
    let (x, y) = g.w.map.xy(tree);
    g.view.pings.push(view::Ping { x: x as f32 + 0.5, y: y as f32 + 0.5, born: g.view.time + 2.6, color: ui::GOLD_C, icon: Some("i_wood"), size: 0.9 });
    g.focus(c as f32, c as f32);
}

/// The buildings that single peoples have, and the units of few of them; wants `--players 8`, and `--skip 2` for the last ones.
fn own(g: &mut Game, skip: usize) {
    for p in &mut g.w.players { p.ai = None }
    let c = g.w.map.n / 2;
    for t in 0..g.w.map.res.len() { let (x, y) = g.w.map.xy(t); if (x - c).abs() < 20 && (y - c).abs() < 20 && g.w.map.occ[t] == 0 { g.w.map.res[t] = sim::map::R_NONE; g.w.map.terrain[t] = GRASS } }
    g.w.map.height.fill(0);
    g.w.tame();
    use Kind::*;
    for (i, o) in OWN.iter().skip(skip).take(8).enumerate() {
        g.w.players[i].civ = o.civ;
        let (x, y) = (c - 10 + i as i32 % 4 * 6, c - 6 + i as i32 / 4 * 7);
        g.w.add_building(i as u8, o.kind, x, y, true);
        let k = [Scorpion, HandCannoneer, BombardCannon, Eagle, SteppeLancer, CamelArcher, BattleElephant, ElephantArcher][i];
        for j in 0..3 { let id = g.w.add_unit(i as u8, k, (x - 1 + j * 2) * FP, (y + 4) * FP); g.w.get_mut(id).unwrap().face = [(1024, 0), (724, 724), (0, 1024)][j as usize]; }
    }
    g.view = view::View::new(&g.w);
    g.view.remember(&g.w);
    g.focus(c as f32, c as f32);
}

/// Sheep: strays, some that a scout has just ridden past, and one being cut up.
fn flock(g: &mut Game) {
    for p in &mut g.w.players { p.ai = None }
    let c = g.w.map.n / 2;
    for t in 0..g.w.map.res.len() { let (x, y) = g.w.map.xy(t); if (x - c).abs() < 13 && (y - c).abs() < 13 && g.w.map.occ[t] == 0 { g.w.map.res[t] = sim::map::R_NONE; g.w.map.terrain[t] = GRASS } }
    g.w.tame();
    for (x, y) in [(-8, 8), (-7, 9), (3, -5), (4, -4), (5, -5)] { g.w.add_unit(NOBODY, Kind::Sheep, (c + x) * FP, (c + y) * FP); }
    let scout = g.w.add_unit(0, Kind::Scout, (c - 4) * FP, (c - 4) * FP);
    let own = g.w.add_unit(0, Kind::Sheep, c * FP, (c + 1) * FP);
    g.w.add_unit(1, Kind::Sheep, (c + 8) * FP, (c + 2) * FP);
    let ids: Vec<u32> = (0..4).map(|i| g.w.add_unit(0, Kind::Villager, (c - 2 + i) * FP, (c + 4) * FP)).collect();
    g.view.remember(&g.w);
    g.w.step(&[(0, Command::Order { ids: ids.clone(), act: Act::Target(own), queued: false }), (0, Command::Order { ids: vec![scout], act: Act::Move { x: (c + 1) * FP, y: (c - 7) * FP, fx: 0, fy: 0, attack: false, width: 0 }, queued: false })]);
    for _ in 0..arg("--ticks").and_then(|s| s.parse().ok()).unwrap_or(160) { g.view.remember(&g.w); g.w.step(&[]) }
    g.sel = ids.into_iter().collect();
    g.focus(c as f32, c as f32);
}

/// The same for farms: a mill with villagers sent to lay out fields around it, `--ticks` later, and what the next click would do.
/// Far more people than there is room for, sent to one gold mine.
fn mine(g: &mut Game) {
    use sim::map::{R_GOLD, R_NONE};
    let c = g.w.map.n / 2;
    for t in 0..g.w.map.res.len() { let (x, y) = g.w.map.xy(t); if (x - c).abs() < 13 && (y - c).abs() < 13 && g.w.map.occ[t] == 0 { g.w.map.res[t] = R_NONE; g.w.map.terrain[t] = GRASS } }
    g.w.players[0].ai = None;
    let seams: Vec<usize> = [(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1), (1, 2)].iter().map(|d| g.w.map.idx(c + d.0, c + d.1)).collect();
    for &t in &seams { (g.w.map.res[t], g.w.map.amount[t]) = (R_GOLD, i32::MAX / 2) }
    g.w.add_building(0, Kind::MiningCamp, c - 4, c, true);
    let ids: Vec<u32> = (0..28).map(|i| g.w.add_unit(0, Kind::Villager, (c - 4 + i % 7) * FP, (c - 5 - i / 7) * FP)).collect();
    g.view.remember(&g.w);
    g.w.step(&[(0, Command::Order { ids, act: Act::Gather(seams[4] as u32), queued: false })]);
    for _ in 0..arg("--ticks").and_then(|s| s.parse().ok()).unwrap_or(1500) { g.view.remember(&g.w); g.w.step(&[]) }
    println!("{} gold", g.w.players[0].gathered[2]);
    g.focus(c as f32 + 0.5, c as f32 + 0.5);
}

fn farming(g: &mut Game) {
    let c = g.w.map.n / 2;
    for t in 0..g.w.map.res.len() { let (x, y) = g.w.map.xy(t); if (x - c).abs() < 13 && (y - c).abs() < 13 && g.w.map.occ[t] == 0 { g.w.map.res[t] = sim::map::R_NONE; g.w.map.terrain[t] = GRASS } }
    g.w.add_building(0, Kind::Mill, c, c, true);
    let ids: Vec<u32> = (0..6).map(|i| g.w.add_unit(0, Kind::Villager, (c - 1 + i) * FP, (c + 3) * FP)).collect();
    g.w.players[0].res = [2000; 4];
    g.view.remember(&g.w);
    g.w.step(&[]);
    let sites = fields::lay(&g.w, 0, vec2(c as f32 + 4.0, c as f32 + 1.0), 4);
    let all: Vec<_> = sites.iter().zip(&ids).map(|(s, id)| (0, Command::Place { ids: vec![*id], kind: Kind::Farm, x: s.0, y: s.1, queued: false })).collect();
    g.w.step(&all);
    // The fields are at different stages.
    for i in 0..arg("--ticks").and_then(|s| s.parse().ok()).unwrap_or(200) {
        g.view.remember(&g.w);
        g.w.step(&[]);
        if i == 60 { let f: Vec<u32> = g.w.iter().filter(|e| e.kind == Kind::Farm && !e.done).map(|e| e.id).collect(); for (i, id) in f.into_iter().enumerate() { g.w.get_mut(id).unwrap().work += i as i32 * 90 } }
    }
    g.sel = ids.iter().copied().collect();
    g.group(1, false);
    g.sel = ids[4..].iter().copied().collect();
    g.focus(c as f32 + 1.0, c as f32 + 1.0);
}

/// The same for water and fire: a harbour on a beach, ships under way in every heading, and buildings at every stage of ruin.
fn harbour(g: &mut Game) {
    let c = g.w.map.n / 2;
    let w = &mut g.w;
    for (x, y) in (-24..24).flat_map(|y| (-24..24).map(move |x| (x, y))) {
        let t = w.map.idx(c + x, c + y);
        // The shore bends, with a ford in the far corner.
        let d = x + [0, 1, 1, 2, 2, 1, 0, -1, -2, -2, -1, 0][(y + 24) as usize / 2 % 12];
        w.map.terrain[t] = if d < -4 { GRASS } else if d < -2 { SAND } else if y < -13 && x < 9 { SHALLOW } else { WATER };
        if w.map.occ[t] == 0 { w.map.res[t] = match (x, y) { (5, 9) | (9, -4) | (3, 1) => R_FISH, _ => R_NONE } }
        if w.map.res[t] != R_NONE { w.map.amount[t] = w.map.fill(t) }
    }
    for y in [-8, 6] { w.add_building(0, Kind::Dock, c - 4, c + y, true); }
    for (i, k) in [Kind::House, Kind::House, Kind::Barracks, Kind::Market, Kind::Castle, Kind::House, Kind::Stable, Kind::Mill].into_iter().enumerate() {
        let id = w.add_building(0, k, c - if i % 2 == 0 { 9 } else { 14 }, c - 12 + i as i32 * 3, true);
        let e = w.get_mut(id).unwrap();
        e.hp = e.hp * [90, 60, 40, 22, 55, 12, 30, 100][i] / 100;
    }
    let kinds = [Kind::FishingShip, Kind::Galley, Kind::FireShip, Kind::DemoShip];
    let ids: Vec<(u32, (i32, i32))> = (0..16).map(|i| {
        let (x, y) = (3 + i % 4 * 4, -10 + i / 4 * 5);
        let to = [(9, 0), (0, 9), (6, 6), (6, -6), (0, -9), (-7, 5), (-9, 0), (-5, -7)][i as usize % 8];
        (w.add_unit(0, kinds[(i / 4 + i) as usize % 4], (c + x) * FP, (c + y) * FP), ((c + x + to.0) * FP, (c + y + to.1) * FP))
    }).collect();
    for (i, k) in [Kind::Spearman, Kind::Knight, Kind::Villager, Kind::Archer].into_iter().enumerate() { w.add_unit(0, k, (c + i as i32 * 2) * FP, (c - 18 + i as i32 % 2) * FP); }
    // A company goes aboard at the quay.
    let ship = w.add_unit(0, Kind::Transport, c * FP, (c + 14) * FP);
    let crew = (0..7).map(|i| w.add_unit(0, [Kind::Spearman, Kind::Knight, Kind::Mangonel][i % 3], (c - 7) * FP, (c + 12) * FP + i as i32 * 700)).collect();
    g.view = view::View::new(&g.w);
    // Every fourth ship lies at anchor.
    let orders: Vec<_> = ids.iter().enumerate().filter(|(i, _)| i % 4 != 3).map(|(_, &(id, (x, y)))| (0, Command::Order { ids: vec![id], act: Act::Move { x, y, fx: 0, fy: 0, attack: false, width: 0 }, queued: false })).chain([(0, Command::Order { ids: crew, act: Act::Enter(ship), queued: false })]).collect();
    g.view.remember(&g.w);
    g.w.step(&orders);
    g.focus(c as f32, c as f32);
}

/// Every building of the first player's people beside trees and neighbours that shade it, a slope, building sites and a ruin.
fn quarter(g: &mut Game) {
    let c = g.w.map.n / 2;
    let w = &mut g.w;
    let row = w.map.n as usize + 1;
    for (x, y) in (-24..24).flat_map(|y| (-24..24).map(move |x| (x, y))) {
        let t = w.map.idx(c + x, c + y);
        (w.map.terrain[t], w.map.height[(c + y) as usize * row + (c + x) as usize]) = (GRASS, (x - 9).max(0) as u8 * 2);
        if w.map.occ[t] == 0 { w.map.res[t] = R_NONE; w.map.forest[t] = false }
    }
    use Kind::*;
    // `--built 30`: everything is being built, and about that far.
    let phase = arg("--built").and_then(|n| n.parse::<i32>().ok());
    let rows: [&[Kind]; 6] = [&[TownCenter, Castle, Market, House, House], &[Barracks, ArcheryRange, Stable, SiegeWorkshop, House], &[Pasture, Blacksmith, Monastery, University, Tower, Mill], &[House, House, House, House, LumberCamp, MiningCamp], &[House, Barracks, TownCenter, Tower], &[House, Tower, House, Castle]];
    for (j, kinds) in rows.into_iter().enumerate() {
        let (mut x, y) = (-13, -13 + [0, 5, 9, 13, 16, 21][j]);
        for (i, &k) in kinds.iter().enumerate() {
            let size = BASE[k as usize].size;
            // Trees stand up the light: to the upper left of what they shade.
            for (a, b) in [(-1, size - 1), (0, size)] { let t = w.map.idx(c + x + a, c + y + b); if i % 2 == 0 && w.map.occ[t] == 0 { (w.map.res[t], w.map.amount[t]) = (R_TREE, 100) } }
            let id = w.add_building(0, k, c + x, c + y, j != 4);
            let e = w.get_mut(id).unwrap();
            if let Some(n) = phase { (e.done, e.work) = (false, e.need * (n + 6 * i as i32) / 100) } else if j == 4 { e.work = e.need * [15, 40, 65, 90][i % 4] / 100 }
            x += size + if i % 2 == 0 { 1 } else { 2 };
        }
    }
    // Two walls between the houses, each piece a little further along than the one before.
    if phase.is_some() { for (k, y) in [(Wall, 2), (Palisade, 4)] { for i in 0..20 {
        let t = w.map.idx(c - 8 + i, c - 18 + y); w.map.res[t] = R_NONE;
        let id = w.add_building(0, k, c - 8 + i, c - 18 + y, false); let e = w.get_mut(id).unwrap(); e.work = e.need * (i * 5 + 3) / 100;
    } } }
    for i in 0..14 { w.add_unit(0, [Villager, Spearman, Knight, Archer][i as usize % 4], (c - 13) * FP + i * 2100, (c + 2) * FP - i % 3 * 300); }
    g.view = view::View::new(&g.w);
    g.view.remember(&g.w);
    g.w.step(&[]);
    if phase.is_some() && flag("--walls") { g.focus(c as f32 + 1.5, c as f32 - 15.0) } else { g.focus(c as f32, c as f32) }
}

/// Open sea: every ship in every heading at anchor, and below them fishing, a fire ship and a powder ship at their work.
fn fleet(g: &mut Game) {
    let c = g.w.map.n / 2;
    let w = &mut g.w;
    // A computer player would send them about its own business.
    for p in &mut w.players { p.ai = None }
    for (x, y) in (-24..24).flat_map(|y| (-24..24).map(move |x| (x, y))) {
        let t = w.map.idx(c + x, c + y);
        w.map.terrain[t] = WATER;
        if w.map.occ[t] == 0 { w.map.res[t] = R_NONE }
    }
    // Rows and columns of the screen, not of the map.
    let at = |col: i32, row: i32| ((c * 2 + row + col) * FP / 2, (c * 2 + row - col) * FP / 2);
    let kinds = [Kind::FishingShip, Kind::Galley, Kind::FireShip, Kind::DemoShip];
    for (i, k) in kinds.into_iter().enumerate() {
        for d in 0..8 {
            let (x, y) = at(d * 4 - 14, i as i32 * 7 - 18);
            let id = w.add_unit(0, k, x, y);
            let e = w.get_mut(id).unwrap();
            e.stance = Stance::Hold;
            e.face = [(724, 724), (0, 1024), (-724, 724), (-1024, 0), (-724, -724), (0, -1024), (724, -724), (1024, 0)][d as usize];
        }
    }
    // Before and after their upgrades, seen with `--guns`.
    for t in ["War Galley", "Fast Fire Ship", "Heavy Demolition Ship", "Elite Cannon Galleon"] { w.grant(1, TECHS.iter().position(|x| x.name == t).unwrap()) }
    if flag("--galleon") { w.grant(1, TECHS.iter().position(|x| x.name == "Galleon").unwrap()) }
    for (i, k) in [Kind::Galley, Kind::FireShip, Kind::DemoShip, Kind::CannonGalleon].into_iter().enumerate() {
        for d in 0..4 {
            let (x, y) = at(d * 7 - 13 + (i as i32 % 2) * 2, 24 + i as i32 * 5);
            let id = w.add_unit(d as u8 % 2, k, x, y);
            let e = w.get_mut(id).unwrap();
            (e.stance, e.face) = (Stance::Passive, [(0, 1024), (-724, 724)][d as usize / 2]);
        }
    }
    let ship = { let (x, y) = at(-22, 0); w.add_unit(0, Kind::Transport, x, y) };
    for k in [Kind::Militia, Kind::Archer, Kind::Knight, Kind::Villager, Kind::Ram] {
        let e = w.get(ship).unwrap();
        let id = w.add_unit(0, k, e.x, e.y);
        w.get_mut(id).unwrap().inside = ship;
        w.get_mut(ship).unwrap().guests.push(id);
    }
    // One of each species beside the ships at work, and one that is nearly fished out.
    for (k, left) in [(0, 1), (1, 1), (2, 1), (2, 5)].into_iter().enumerate() {
        let (x, y) = at(-16 + 4 * k as i32, 19);
        let t = (0..40).map(|i| w.map.tile_at(x + i % 7 * FP, y + i / 7 * FP)).find(|&t| w.map.species(t) == left.0 && w.map.res[t] == R_NONE).unwrap();
        (w.map.res[t], w.map.amount[t]) = (R_FISH, w.map.fill(t) / left.1);
    }
    let shoal = at(-10, 14);
    let t = w.map.tile_at(shoal.0, shoal.1);
    (w.map.res[t], w.map.amount[t]) = (R_FISH, w.map.fill(t));
    let mut orders = vec![];
    for (k, a, b) in [(Kind::FishingShip, (-14, 12), None), (Kind::FishingShip, (-6, 14), None), (Kind::FireShip, (-2, 12), Some((3, 14))), (Kind::Galley, (3, 10), Some((3, 14))), (Kind::DemoShip, (13, 16), Some((9, 14)))] {
        let (from, to) = (at(a.0, a.1), b.map(|b| at(b.0, b.1)));
        let id = w.add_unit(0, k, from.0, from.1);
        let act = match to {
            Some(to) => {
                let there = w.iter().find(|e| e.owner == 1 && (e.x, e.y) == to).map(|e| e.id);
                Act::Target(there.unwrap_or_else(|| w.add_unit(1, Kind::Galley, to.0, to.1)))
            }
            None => Act::Gather(t as u32),
        };
        orders.push((0, Command::Order { ids: vec![id], act, queued: false }));
    }
    g.view = view::View::new(&g.w);
    g.view.remember(&g.w);
    g.w.step(&orders);
    let (x, y) = if flag("--guns") { at(-2, 32) } else { at(0, 0) };
    g.focus(x as f32 / FP as f32, y as f32 / FP as f32);
}

/// Every unit that upgrades change, and the special unit of each player's people: a row for each player, who has one step more than the last.
fn ranks(g: &mut Game) {
    clear(g);
    let (c, w) = (g.w.map.n / 2 * FP, &mut g.w);
    for p in 0..w.players.len() {
        let common = sim::ALL.into_iter().filter(|k| BASE[*k as usize].class & class::UNIQ == 0);
        for (i, k) in common.chain([CIVS[w.players[p].civ].unique]).filter(|k| !art::steps(*k).is_empty()).enumerate() {
            let (col, row) = (i as i32 * 1500 - 7500, p as i32 * 1900 - 2800);
            for s in art::steps(k).iter().rev().take(p) { w.players[p].done.add(s.0) }
            let id = w.add_unit(p as u8, k, c + row + col, c + row - col);
            w.get_mut(id).unwrap().face = (724, 724);
        }
        w.players[p].team = w.players[0].team;
    }
    // With a single side nobody has won yet.
    w.vis.truncate(1);
    g.view.remember(&g.w);
    g.focus(c as f32 / FP as f32, c as f32 / FP as f32);
}

/// Two small armies that run into each other: foot in the middle, riders on the wing, archers behind, and engines at a house.
fn clash(g: &mut Game) {
    clear(g);
    let c = g.w.map.n / 2;
    let w = &mut g.w;
    // Rows and columns of the screen, not of the map.
    let at = |col: f32, row: f32| (((c as f32 * 2.0 + row + col) * FP as f32 / 2.0) as i32, ((c as f32 * 2.0 + row - col) * FP as f32 / 2.0) as i32);
    use Kind::*;
    let mut orders = vec![];
    let act = |ids, to: (i32, i32)| Command::Order { ids, act: Act::Move { x: to.0, y: to.1, fx: 0, fy: 0, attack: true, width: 0 }, queued: false };
    for (p, side) in [(0u8, -1.0f32), (1, 1.0)] {
        for (kinds, col, row, step) in [(&[Militia, Spearman, Militia, Samurai, Militia, Spearman][..], 3.4, -1.6, 0.95), (&[Knight, Scout, Knight], 9.0, -4.6, 1.1), (&[Archer, AxeThrower, Archer, Skirmisher, Archer], 5.4, -1.4, 1.1)] {
            for (i, &k) in kinds.iter().enumerate() {
                let row = row + i as f32 * step;
                let (x, y) = at(side * col, row);
                let id = w.add_unit(p, k, x, y);
                orders.push((p, act(vec![id], at(-side * 2.0, row))));
            }
        }
    }
    let (x, y) = at(4.0, 6.5);
    let house = w.add_building(1, House, x / FP, y / FP, true);
    for (k, col, row) in [(Ram, 0.6, 6.2), (Mangonel, -4.6, 5.2), (Archer, -2.4, 6.6), (Archer, -1.6, 7.4), (Militia, 2.0, 4.6)] {
        let (x, y) = at(col, row);
        let id = w.add_unit(0, k, x, y);
        orders.push((0, Command::Order { ids: vec![id], act: Act::Target(house), queued: false }));
    }
    g.view = view::View::new(&g.w);
    g.view.remember(&g.w);
    g.w.step(&orders);
    g.focus(c as f32, c as f32);
}

/// Two fleets that meet before a castle on the shore.
fn seafight(g: &mut Game) {
    clear(g);
    let c = g.w.map.n / 2;
    let w = &mut g.w;
    for (x, y) in (-24..24).flat_map(|y| (-24..24).map(move |x| (x, y))) { if y - x > -16 { let t = w.map.idx(c + x, c + y); w.map.terrain[t] = WATER } }
    // Rows and columns of the screen, not of the map.
    let at = |col: i32, row: i32| ((c * 4 + row + col) * FP / 4, (c * 4 + row - col) * FP / 4);
    use Kind::*;
    let castle = at(40, -14);
    let castle = w.add_building(1, Castle, castle.0 / FP, castle.1 / FP, true);
    let mut orders = vec![];
    for (p, side, ships) in [(0u8, -1, [(Galley, 12, -12), (Galley, 15, -5), (Galleass, 12, 3), (Galley, 15, 11), (FireShip, 8, -2), (FireShip, 8, 8), (CannonGalleon, 20, -14), (CannonGalleon, 22, 0)]), (1, 1, [(Galley, 12, -7), (Galley, 14, 0), (Galley, 12, 7), (Galley, 16, 12), (FireShip, 8, 4), (Galley, 20, -1), (Galley, 19, 6), (DemoShip, 20, 2)])] {
        for (k, col, row) in ships {
            let ((x, y), to) = (at(side * col, row), at(-side * 2, row));
            let id = w.add_unit(p, k, x, y);
            orders.push((p, Command::Order { ids: vec![id], act: if k == CannonGalleon { Act::Target(castle) } else { Act::Move { x: to.0, y: to.1, fx: 0, fy: 0, attack: true, width: 0 } }, queued: false }));
        }
    }
    g.view = view::View::new(&g.w);
    g.view.remember(&g.w);
    g.w.step(&orders);
    g.focus(c as f32, c as f32);
}

/// Bare ground in the middle of the map, and nobody who thinks for himself.
fn clear(g: &mut Game) {
    let c = g.w.map.n / 2;
    let w = &mut g.w;
    for p in &mut w.players { p.ai = None }
    for (x, y) in (-24..24).flat_map(|y| (-24..24).map(move |x| (x, y))) {
        let t = w.map.idx(c + x, c + y);
        w.map.terrain[t] = if x + y > 5 { DIRT } else { GRASS };
        if w.map.occ[t] == 0 { w.map.res[t] = R_NONE }
    }
}

/// What allies share, with `--players 4`: carts between two markets, an embassy, a camp, and an enemy house both are attacking.
fn allied(g: &mut Game) {
    clear(g);
    let c = g.w.map.n / 2;
    let w = &mut g.w;
    let at = |col: f32, row: f32| (((c as f32 * 2.0 + row + col) * FP as f32 / 2.0) as i32, ((c as f32 * 2.0 + row - col) * FP as f32 / 2.0) as i32);
    use Kind::*;
    let mut built = vec![];
    for (p, kind, col, row) in [(0, Market, -11.0, 2.0), (2, Market, 11.0, 2.0), (0, Castle, -9.0, -5.0), (2, House, 7.0, -5.0), (0, Embassy, 4.0, -4.0), (2, Camp, 0.5, -6.0), (1, Barracks, 0.0, 9.0)] {
        let (x, y) = at(col, row);
        built.push(w.add_building(p, kind, x / FP, y / FP, true));
    }
    w.get_mut(built[4]).unwrap().host = 3;
    for p in &mut w.players { p.age = 2; p.res = [900; 4]; }
    let mut orders = vec![];
    for i in 0..5 {
        let (x, y) = at(-7.0 + i as f32 * 3.0, 2.0);
        let id = w.add_unit(0, TradeCart, x, y);
        orders.push((0, Command::Order { ids: vec![id], act: Act::Target(built[1]), queued: false }));
    }
    for (p, k, col, row) in [(0, Ram, -3.0, 9.0), (2, Mangonel, 6.0, 9.0), (0, Longbowman, -4.0, 7.5), (0, Longbowman, -4.5, 8.5), (2, Archer, 5.0, 7.5)] {
        let (x, y) = at(col, row);
        let id = w.add_unit(p, k, x, y);
        orders.push((p, Command::Order { ids: vec![id], act: Act::Target(built[6]), queued: false }));
    }
    g.view = view::View::new(&g.w);
    g.view.remember(&g.w);
    g.w.step(&orders);
    g.focus(c as f32 + 0.5, c as f32 + 0.5);
}

/// Stones, arrows and a ram against a tower, a wall and houses, some of them about to fall, for judging impacts and ruins.
fn siege(g: &mut Game) {
    clear(g);
    let c = g.w.map.n / 2;
    let w = &mut g.w;
    let at = |col: f32, row: f32| (((c as f32 * 2.0 + row + col) * FP as f32 / 2.0) as i32, ((c as f32 * 2.0 + row - col) * FP as f32 / 2.0) as i32);
    use Kind::*;
    let mut orders = vec![];
    for (kind, col, row, hp, foes) in [
        (Tower, 5.0, -4.0, 60, &[(Trebuchet, -7.0, -4.0)][..]),
        (Barracks, 6.0, 4.5, 90, &[(Mangonel, -3.5, 3.6), (Mangonel, -3.0, 5.2)]),
        (House, 1.0, 7.5, 2000, &[(Ram, -1.6, 7.4), (Archer, -4.0, 7.0), (Archer, -4.6, 7.8), (Archer, -3.6, 8.4)]),
        (House, 9.0, 0.5, 2000, &[(Petard, 6.9, 0.4), (Petard, 6.0, 1.2)]),
        (Wall, -3.0, -1.0, 2000, &[(SiegeTower, -5.0, -1.0)]),
    ] {
        let (x, y) = at(col, row);
        let to = w.add_building(1, kind, x / FP, y / FP, true);
        w.get_mut(to).unwrap().hp = hp;
        for &(k, col, row) in foes { let (x, y) = at(col, row); let id = w.add_unit(0, k, x, y); orders.push((0, Command::Order { ids: vec![id], act: Act::Target(to), queued: false })) }
    }
    g.view = view::View::new(&g.w);
    g.view.remember(&g.w);
    g.w.step(&orders);
    g.focus(c as f32, c as f32);
}

/// Saves a picture of a computer match for checking the art and interface:
/// `--shot FILE [--minutes N] [--players N] [--map 0..31] [--zoom Z] [--select KIND | army] [--menu TAB] [--open SAVED] [--chat] [--paused | --paused-online] [--game-menu] [--loading] [--scene N] [--tree [PLAYER]] [--copies N] [--find TEXT] [--clicks "X,Y X,Y"] [--server HOST] [--right PIXELS] [--ui SCALE] [--mx X --my Y] [--stage | --ranks | --harbour | --fleet [--guns [--galleon]] | --quarter | --clash | --siege | --allied] [--glory] [--victory N] [--start N] [--bell] [--civ N] [--rival N] [--fight SOLDIERS] [--bare] [--update] [--film SECONDS] [--age N] [--warm N] [--frames N] [--guide STEP] [--trial N [--won N]] [--offer] [--spanish] [--safe] [--sides]`.
/// `--bare` leaves the interface out. With `--frames` the last N of them, a twentieth of a second apart, go to FILE with a number before the extension.
async fn shot(art: &mut Art, audio: &mut sound::Audio, mut cfg: Config, file: &str, scenes: &mut scenes::Scenes) {
    cfg.edge_scroll = false;
    let num = |n: &str, d: f32| arg(n).and_then(|s| s.parse().ok()).unwrap_or(d);
    let mut ui = ui::Ui::new(num("--ui", 1.0));
    // Places to click on, one after the other, half a second apart; then the mouse rests at --mx, --my.
    let clicks: Vec<Vec2> = arg("--clicks").unwrap_or_default().split(' ').filter_map(|p| p.split_once(',').and_then(|(x, y)| Some(vec2(x.parse().ok()?, y.parse().ok()?)))).collect();
    let point = |ui: &mut ui::Ui, i: usize, x: f32, y: f32| match clicks.get(i / 30) { Some(p) => (ui.mouse, ui.click) = (*p, i % 30 == 5), None => ui.mouse = vec2(num("--mx", x), num("--my", y)) };
    let tree = || tree::Tree { scroll: vec2(num("--right", 0.0), 0.0), ..tree::Tree::new(num("--civ", 0.0) as usize % CIVS.len(), None) };
    if arg("--film").is_some() { film::still(art, num("--film", 0.0)); get_screen_data().export_png(file); std::process::exit(0) }
    if let Some(tab) = arg("--menu") {
        let mut m = Menu::new();
        cfg.offered = !flag("--offer");
        if flag("--update") { m.update = update::Updater::example() }
        m.tab = match tab.as_str() { "solo" => Tab::Solo, "saves" => { m.shelf.scan(&cfg.saves); Tab::Saves } "civs" => { m.show_picker(num("--civ", 0.0) as u8, num("--copies", 1.0) as usize, arg("--find").unwrap_or_default()); Tab::Civs } "tree" => Tab::Tree, "learn" => Tab::Learn, "settings" | "keys" | "letters" => Tab::Settings, "online" | "servers" | "login" | "ranked" | "matches" => Tab::Online, _ => Tab::Home };
        m.settings.page = if tab == "settings" { [settings::Page::Graphics, settings::Page::Sound, settings::Page::Controls, settings::Page::Game][num("--page", 0.0) as usize % 4] } else { settings::Page::Hotkeys };
        if tab == "letters" { m.settings.keys.page = 2 }
        if tab == "maps" { (m.tab, m.maps) = (Tab::Solo, Some(maps::Chooser::new(MAP_KINDS[num("--map", 4.0) as usize % MAP_KINDS.len()], Default::default(), 4))) }
        m.tree = tree();
        m.matches = tab == "matches";
        // With a server given, a private game with a computer player in it.
        let mut net = if arg("--server").is_some() && tab != "servers" { cfg.connect(None) } else { None };
        let t0 = get_time();
        // The list waits for the servers on it, the others for what they show.
        while get_time() - t0 < 5.0 && match &net { None => tab == "servers" && get_time() - t0 < 2.5 || m.maps.as_ref().is_some_and(|c| !c.ready()), Some(n) => tab == "login" && !n.gate || (tab == "ranked" || tab == "matches") && n.top.is_empty() } {
            if let Some(n) = &mut net { n.poll() }
            ui.begin(); m.draw(&mut ui, art, audio, &mut cfg, &mut net, scenes); art.layer();
            next_frame().await
        }
        while let Some(n) = net.as_mut().filter(|n| tab == "online" && n.room.as_ref().is_none_or(|r| r.seats.len() < 2)) {
            n.poll();
            if n.connected() { let room = n.room.is_some(); n.ask(if room { net::LobbyReq::AddAi { level: 2 } } else { net::LobbyReq::Create { map: MapKind::Plains, pop: 300 } }); for _ in 0..30 { n.poll(); next_frame().await } }
            next_frame().await
        }
        for i in 0..num("--warm", 3.0) as usize + clicks.len() * 30 { next_frame().await; if let Some(n) = &mut net { n.poll() } ui.begin(); point(&mut ui, i, -1.0, -1.0); m.draw(&mut ui, art, audio, &mut cfg, &mut net, scenes); ui.draw_tip(art); art.layer() }
    } else {
        let open = arg("--open").map(|f| Game::open(saves::load_now(std::path::Path::new(&f)).unwrap(), false));
        let opened = open.is_some();
        let mut g = open.unwrap_or_else(|| if let Some(i) = arg("--guide") { let mut g = guided(&cfg); g.guide.as_mut().unwrap().jump(i.parse().unwrap_or(0)); g } else if let Some(i) = arg("--trial") { trials::start(i.parse::<usize>().unwrap_or(0) % trials::TRIALS.len(), &cfg) } else { demo(num("--players", 2.0) as usize, 300, MAP_KINDS[num("--map", 0.0) as usize % MAP_KINDS.len()], num("--seed", 1.0) as u64) });
        if !opened { (g.watch, g.god) = (flag("--reveal"), flag("--god")) }
        for _ in 0..(num("--minutes", 0.0) * 1200.0) as u32 { g.view.remember(&g.w); let c = g.trial.as_ref().map_or(vec![], |t| trials::TRIALS[t.at].turn(&mut g.w)); g.w.step(&c) }
        if let (Some(t), Some(n)) = (&mut g.trial, arg("--won")) { t.end = n.parse().ok().map(|n: i32| (n > 0, n)) }
        // Plays on, half an hour at most, until this many soldiers of both sides are in one fight, and goes there.
        if let Some(n) = arg("--fight").and_then(|n| n.parse::<usize>().ok()) {
            for t in 0..36_000 {
                g.view.remember(&g.w);
                g.w.step(&[]);
                if t % 40 > 0 { continue }
                let all: Vec<_> = g.w.iter().filter(|e| e.kind.is_military() && (e.owner as usize) < g.w.players.len()).map(|e| (e.owner, e.x, e.y)).collect();
                let near = |o: u8, x: i32, y: i32| all.iter().filter(|e| (e.0 == o) && (e.1 - x).abs() < 7 * FP && (e.2 - y).abs() < 7 * FP).count();
                if let Some(&(_, x, y)) = all.iter().find(|e| e.0 == 0 && near(0, e.1, e.2).min(near(1, e.1, e.2)) * 2 >= n) { g.focus(x as f32 / FP as f32, y as f32 / FP as f32); break }
            }
        }
        // Villagers in shelter.
        if flag("--bell") { g.w.players[0].ai = None; for i in 0..300 { g.view.remember(&g.w); g.w.step(if i == 0 { &[(0, Command::Bell(true))] } else { &[] }) } }
        if flag("--stage") { stage(&mut g) }
        if flag("--quarter") { quarter(&mut g) }
        if flag("--fleet") { fleet(&mut g) }
        if flag("--clash") { clash(&mut g) }
        if flag("--seafight") { seafight(&mut g) }
        if flag("--ranks") { ranks(&mut g) }
        if flag("--siege") { siege(&mut g) }
        if flag("--allied") { allied(&mut g) }
        if flag("--harbour") {
            harbour(&mut g);
            // Two buildings and a ship come down as the picture starts.
            if flag("--fall") { let c = g.w.map.n / 2 * FP; for (k, x, y) in [(Kind::House, 18, -6), (Kind::TownCenter, 18, 4), (Kind::Galley, -4, 9)] { g.view.fell(art, &g.w, k, 0, c - x * FP, c + y * FP, (1024, 0)) } }
        }
        if flag("--farming") { farming(&mut g) }
        if flag("--mine") { mine(&mut g) }
        if flag("--flock") { flock(&mut g) }
        if flag("--own") { own(&mut g, num("--skip", 0.0) as usize) }
        if flag("--glory") { glory(&mut g) }
        if flag("--orders") { errands(&mut g) }
        if flag("--wild") { wildlife(&mut g, num("--ticks", 60.0) as u32) }
        if let (true, game::Link::Local { paused, .. }) = (flag("--paused"), &mut g.link) { *paused = true }
        if let Some(a) = arg("--age") { g.w.players[0].age = a.parse().unwrap() }
        g.counts = view::tally(&g.w, 0);
        g.view.cam.zoom = num("--zoom", view::ZOOM);
        cfg.stats = flag("--stats");
        if let Some(k) = arg("--select") {
            let hit = |e: &&Ent| matches!(e.owner, 0 | NOBODY) && if k == "army" { e.kind.is_military() } else { e.kind.name().eq_ignore_ascii_case(&k) };
            let ids: Vec<u32> = g.w.iter().filter(hit).map(|e| e.id).collect();
            let ids = if k == "army" || flag("--all") { ids } else { ids.into_iter().take(1).collect() };
            if let Some(e) = ids.first().and_then(|i| g.w.get(*i)) { let (x, y) = (e.x as f32 / FP as f32, e.y as f32 / FP as f32); g.focus(x, y) }
            g.sel = ids.into_iter().collect();
            g.market = k.eq_ignore_ascii_case("market");
        }
        if let Some(k) = arg("--place") { g.placing = hud::ECONOMY.iter().chain(&hud::MILITARY).find(|b| b.name() == k).copied(); g.page = Page::Economy }
        (cfg.grid, cfg.small_trees, cfg.ranges) = (flag("--grid"), flag("--small-trees"), flag("--ranges"));
        cfg.classic = flag("--classic");
        (cfg.safe, cfg.sides) = (flag("--safe"), flag("--sides"));
        if flag("--page") { g.page = Page::Military }
        if flag("--ally") { let id = g.w.iter().find(|e| e.owner == 2 && e.kind.is_building()).map(|e| e.id); g.sel = id.into_iter().collect() }
        if let Some(p) = arg("--tree") { g.tree = Some(p.parse().map_or_else(|_| tree(), |p| tree::Tree { scroll: tree().scroll, ..tree::Tree::of(&g, p) })) }
        if flag("--end") { (g.ended, g.w.over) = (Some(true), Some(g.mine().team)) }
        if let (Some(x), Some(y)) = (arg("--x"), arg("--y")) { g.focus(x.parse().unwrap(), y.parse().unwrap()) }
        if flag("--chat") { talk::example(&mut g, &mut ui) }
        if flag("--game-menu") { g.menu = true }
        if flag("--paused-online") { (g.link, g.pause, g.pauses) = (Link::Net { cursor: 0 }, Some(net::Pause { seat: 1, left: 161, resuming: false }), 2) }
        if flag("--loading") {
            let mut l = Loading::new();
            for _ in 0..num("--warm", 40.0) as usize { next_frame().await; ui.begin(); point(&mut ui, 0, -1.0, -1.0); l.draw(&mut g, &mut ui, art, scenes, &cfg, None); art.layer() }
            get_screen_data().export_png(file);
            std::process::exit(0)
        }
        let (frames, warm) = (num("--frames", 0.0) as usize, num("--warm", 40.0) as usize);
        for i in 0..warm + frames {
            if i >= warm { get_screen_data().export_png(&file.replace(".png", &format!("{:02}.png", i - warm))) }
            next_frame().await; ui.begin(); point(&mut ui, i, 640.0, 360.0); frame(&mut g, &mut ui, art, audio, &mut cfg, None, 0.05)
        }
    }
    get_screen_data().export_png(file);
    std::process::exit(0)
}

#[test]
fn a_window_opens_at_a_size_that_can_be_used() {
    for bad in [(0, 0), (-5, 700), (1366, 20), (100_000, 768)] { assert_eq!(sane(bad), None) }
    assert_eq!(sane((1920, 1080)), Some((1920, 1080)));
    let c: Config = serde_json::from_str("{}").unwrap();
    assert!(c.window == WINDOW && c.offered, "files of earlier versions");
    assert!(!Config::default().offered);
}
