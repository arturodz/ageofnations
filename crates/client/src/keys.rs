//! Keyboard shortcuts: Age of Empires II style defaults, all of which the player can change.
use crate::{art::*, ui::*, Config};
use macroquad::prelude::*;

/// A key with its modifiers, saved as text such as "Ctrl+B". Empty means unbound.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Chord { key: KeyCode, ctrl: bool, shift: bool }

const NAMED: [(KeyCode, &str); 36] = [
    (KeyCode::Space, "Space"), (KeyCode::Comma, ","), (KeyCode::Period, "."), (KeyCode::Slash, "/"), (KeyCode::Semicolon, ";"), (KeyCode::Apostrophe, "'"), (KeyCode::LeftBracket, "["), (KeyCode::RightBracket, "]"),
    (KeyCode::Backslash, "\\"), (KeyCode::GraveAccent, "`"), (KeyCode::Minus, "-"), (KeyCode::Equal, "="), (KeyCode::Tab, "Tab"), (KeyCode::Enter, "Enter"), (KeyCode::Backspace, "Bksp"), (KeyCode::Delete, "Delete"),
    (KeyCode::Insert, "Insert"), (KeyCode::Home, "Home"), (KeyCode::End, "End"), (KeyCode::PageUp, "PageUp"), (KeyCode::PageDown, "PageDown"), (KeyCode::Left, "Left"), (KeyCode::Right, "Right"), (KeyCode::Up, "Up"), (KeyCode::Down, "Down"),
    (KeyCode::KpAdd, "Pad+"), (KeyCode::KpSubtract, "Pad-"), (KeyCode::KpMultiply, "Pad*"), (KeyCode::KpDivide, "Pad/"), (KeyCode::KpEnter, "PadEnter"), (KeyCode::KpDecimal, "Pad."),
    (KeyCode::Kp0, "Pad0"), (KeyCode::Kp1, "Pad1"), (KeyCode::Kp3, "Pad3"), (KeyCode::Kp7, "Pad7"), (KeyCode::Kp9, "Pad9"),
];
const PLAIN: [KeyCode; 38] = [
    KeyCode::A, KeyCode::B, KeyCode::C, KeyCode::D, KeyCode::E, KeyCode::F, KeyCode::G, KeyCode::H, KeyCode::I, KeyCode::J, KeyCode::K, KeyCode::L, KeyCode::M, KeyCode::N, KeyCode::O, KeyCode::P, KeyCode::Q, KeyCode::R, KeyCode::S,
    KeyCode::T, KeyCode::U, KeyCode::V, KeyCode::W, KeyCode::X, KeyCode::Y, KeyCode::Z, KeyCode::F1, KeyCode::F2, KeyCode::F3, KeyCode::F4, KeyCode::F5, KeyCode::F6, KeyCode::F7, KeyCode::F8, KeyCode::F9, KeyCode::F10, KeyCode::F11, KeyCode::F12,
];

fn name(k: KeyCode) -> Option<String> {
    NAMED.iter().find(|n| n.0 == k).map(|n| n.1.to_string()).or_else(|| PLAIN.contains(&k).then(|| format!("{k:?}")))
}
impl Chord {
    fn parse(s: &str) -> Option<Chord> {
        let (ctrl, s) = s.strip_prefix("Ctrl+").map_or((false, s), |r| (true, r));
        let (shift, s) = s.strip_prefix("Shift+").map_or((false, s), |r| (true, r));
        let key = NAMED.iter().map(|n| n.0).chain(PLAIN).find(|k| name(*k).as_deref() == Some(s))?;
        Some(Chord { key, ctrl, shift })
    }
    fn text(self) -> String { format!("{}{}{}", if self.ctrl { "Ctrl+" } else { "" }, if self.shift { "Shift+" } else { "" }, name(self.key).unwrap_or_default()) }
}

/// Shift, Ctrl (or Command) and Alt as the keyboard has them now. The window library counts presses and releases, and misses the
/// release when another window takes the keyboard meanwhile, as in switching programs or taking a picture of the screen; the key
/// then seemed held for ever, so that every order was queued and no shortcut worked.
#[cfg(target_os = "macos")]
fn modifiers() -> [bool; 3] {
    use std::ffi::{c_char, c_void};
    #[link(name = "objc")]
    #[link(name = "AppKit", kind = "framework")]
    extern "C" {
        fn objc_getClass(name: *const c_char) -> *mut c_void;
        fn sel_registerName(name: *const c_char) -> *mut c_void;
        fn objc_msgSend();
    }
    let flags = unsafe {
        let ask: extern "C" fn(*mut c_void, *mut c_void) -> usize = std::mem::transmute(objc_msgSend as *const c_void);
        ask(objc_getClass(c"NSEvent".as_ptr()), sel_registerName(c"modifierFlags".as_ptr()))
    };
    [1 << 17, 1 << 18 | 1 << 20, 1 << 19].map(|bits| flags & bits != 0)
}
#[cfg(windows)]
fn modifiers() -> [bool; 3] {
    #[link(name = "user32")]
    extern "system" { fn GetAsyncKeyState(key: i32) -> i16; }
    [0x10, 0x11, 0x12].map(|k| unsafe { GetAsyncKeyState(k) } < 0)
}
// shortcut: counts presses and releases and can miss one, ask X11 or Wayland when somebody meets it
#[cfg(not(any(target_os = "macos", windows)))]
fn modifiers() -> [bool; 3] {
    [[KeyCode::LeftShift, KeyCode::RightShift], [KeyCode::LeftControl, KeyCode::RightControl], [KeyCode::LeftAlt, KeyCode::RightAlt]].map(|k| k.into_iter().any(is_key_down))
}
pub fn shift() -> bool { modifiers()[0] }
pub fn ctrl() -> bool { modifiers()[1] }
pub fn alt() -> bool { modifiers()[2] }

/// (id, what it does, default). Holding Shift with a "go to" key selects every building of that kind.
pub const GENERAL: [(&str, &str, &str); 42] = [
    ("idle", "Next idle villager", "."), ("idle_army", "Next idle soldier", ","), ("go_selected", "Go to selection", "Space"), ("go_alert", "Go to last alert", "Home"), ("delete", "Delete selected", "Delete"),
    ("go:Town Center", "Go to town center", "H"), ("go:Barracks", "Go to barracks", "Ctrl+B"), ("go:Archery Range", "Go to archery range", "Ctrl+A"), ("go:Stable", "Go to stable", "Ctrl+L"), ("go:Siege Workshop", "Go to siege workshop", "Ctrl+K"),
    ("go:Castle", "Go to castle", "Ctrl+V"), ("go:Monastery", "Go to monastery", "Ctrl+Y"), ("go:Dock", "Go to dock", "Ctrl+D"), ("go:Market", "Go to market", "Ctrl+M"), ("go:Blacksmith", "Go to blacksmith", "Ctrl+S"), ("go:Mill", "Go to mill", "Ctrl+I"),
    ("go:Lumber Camp", "Go to lumber camp", "Ctrl+Z"), ("go:Mining Camp", "Go to mining camp", "Ctrl+G"), ("go:Pasture", "Go to pasture", "Ctrl+P"), ("go:University", "Go to university", "Ctrl+U"),
    ("army", "Select all soldiers", "Ctrl+Shift+A"), ("trade", "Trade panel", "F2"), ("tree", "Technology tree", "Ctrl+T"), ("pause", "Pause", "Shift+P"), ("faster", "Faster (single player)", "="), ("slower", "Slower (single player)", "-"),
    ("borders", "Show borders", "F6"), ("grid", "Show building grid", "F7"), ("small_trees", "Small trees", "F4"), ("ranges", "Range of buildings", "F8"), ("stats", "Performance numbers", "F9"), ("menu", "Game menu", "F10"),
    ("chat", "Chat to everyone", "Enter"), ("chat_allies", "Chat to allies", "Shift+Enter"), ("signal", "Signal a place to allies", "Ctrl+F"),
    ("rotate", "Turn a gate while placing it", "Tab"),
    ("left", "Scroll left", "Left"), ("right", "Scroll right", "Right"), ("up", "Scroll up", "Up"), ("down", "Scroll down", "Down"), ("zoom_in", "Zoom in", "PageUp"), ("zoom_out", "Zoom out", "PageDown"),
];
/// The fifteen command buttons, by position.
pub const GRID: [(&str, &str, &str); 15] = [
    ("slot0", "Top row 1", "Q"), ("slot1", "Top row 2", "W"), ("slot2", "Top row 3", "E"), ("slot3", "Top row 4", "R"), ("slot4", "Top row 5", "T"),
    ("slot5", "Middle row 1", "A"), ("slot6", "Middle row 2", "S"), ("slot7", "Middle row 3", "D"), ("slot8", "Middle row 4", "F"), ("slot9", "Middle row 5", "G"),
    ("slot10", "Bottom row 1", "Z"), ("slot11", "Bottom row 2", "X"), ("slot12", "Bottom row 3", "C"), ("slot13", "Bottom row 4", "V"), ("slot14", "Bottom row 5", "B"),
];
/// Letters by command. Commands never shown together may share one. Those not listed keep their grid key if it is free.
pub const CLASSIC: [(&str, &str, &str); 89] = [
    ("cmd:economy", "Economic buildings", "B"), ("cmd:military", "Military buildings", "V"), ("cmd:back", "Back", "Bksp"),
    ("cmd:attack", "Attack-move", "A"), ("cmd:stop", "Stop", "S"), ("cmd:capture", "Capture villagers", "C"), ("cmd:patrol", "Patrol", "Z"), ("cmd:garrison", "Garrison", "G"), ("cmd:donate", "Give to an ally", "D"), ("cmd:unload", "Land the passengers", "U"),
    ("cmd:aggressive", "Aggressive", "Q"), ("cmd:defensive", "Defensive", "W"), ("cmd:hold", "Hold ground", "E"), ("cmd:passive", "Passive", "R"), ("cmd:line", "Line formation", "J"), ("cmd:box", "Box formation", "K"), ("cmd:loose", "Loose formation", "L"), ("cmd:scatter", "Scatter", "X"),
    ("cmd:bell", "Town bell", "B"), ("cmd:release", "Let everybody out", "V"), ("cmd:muster", "New units gather inside", "N"),
    ("cmd:House", "Build house", "E"), ("cmd:Mill", "Build mill", "I"), ("cmd:Lumber Camp", "Build lumber camp", "Z"), ("cmd:Mining Camp", "Build mining camp", "G"), ("cmd:Farm", "Build farm", "F"), ("cmd:Pasture", "Build pasture", "P"),
    ("cmd:Dock", "Build dock", "D"), ("cmd:Market", "Build market", "M"), ("cmd:Blacksmith", "Build blacksmith", "S"), ("cmd:Town Center", "Build town center", "N"), ("cmd:Embassy", "Build embassy", "Y"), ("cmd:University", "Build university", "U"), ("cmd:Feitoria", "Build feitoria", "T"), ("cmd:Caravanserai", "Build caravanserai", "C"), ("cmd:Stronghold", "Build small castle", "S"),
    ("cmd:Barracks", "Build barracks", "B"), ("cmd:Archery Range", "Build archery range", "A"), ("cmd:Stable", "Build stable", "L"), ("cmd:Siege Workshop", "Build siege workshop", "K"), ("cmd:Monastery", "Build monastery", "Y"),
    ("cmd:Watch Tower", "Build tower", "T"), ("cmd:Castle", "Build castle", "C"), ("cmd:Palisade Wall", "Build palisade", "P"), ("cmd:Stone Wall", "Build stone wall", "W"), ("cmd:Gate", "Build gate", "G"), ("cmd:Palisade Gate", "Build palisade gate", "E"), ("cmd:Bombard Tower", "Build bombard tower", "O"), ("cmd:lock", "Lock or unlock gate", "L"), ("cmd:Wonder", "Build Wonder", "N"),
    ("cmd:Villager", "Train villager", "C"), ("cmd:Militia", "Train militia", "S"), ("cmd:Spearman", "Train spearman", "E"), ("cmd:Archer", "Train archer", "A"), ("cmd:Skirmisher", "Train skirmisher", "S"), ("cmd:Horse Archer", "Train horse archer", "C"),
    ("cmd:Scout Cavalry", "Train scout", "S"), ("cmd:Knight", "Train knight", "T"), ("cmd:Camel Rider", "Train camel rider", "E"), ("cmd:Battering Ram", "Build ram", "R"), ("cmd:Mangonel", "Build mangonel", "G"), ("cmd:Trebuchet", "Build trebuchet", "T"), ("cmd:Scorpion", "Build scorpion", "C"), ("cmd:Bombard Cannon", "Build bombard cannon", "B"), ("cmd:Petard", "Train petard", "P"), ("cmd:Siege Tower", "Build siege tower", "T"), ("cmd:Hand Cannoneer", "Train hand cannoneer", "G"), ("cmd:Eagle Warrior", "Train eagle warrior", "G"), ("cmd:Steppe Lancer", "Train steppe lancer", "L"), ("cmd:Camel Archer", "Train camel archer", "M"), ("cmd:Battle Elephant", "Train battle elephant", "P"), ("cmd:Elephant Archer", "Train elephant archer", "P"), ("cmd:unique", "Train unique unit", "U"),
    ("cmd:Monk", "Train monk", "T"), ("cmd:Sheep", "Breed sheep", "S"), ("cmd:Goat", "Breed goat", "G"), ("cmd:Pig", "Breed pig", "P"), ("cmd:Turkey", "Breed turkey", "T"), ("cmd:Llama", "Breed llama", "L"), ("cmd:Cattle", "Breed cow", "C"), ("cmd:Water Buffalo", "Breed water buffalo", "B"), ("cmd:Fishing Ship", "Build fishing ship", "F"), ("cmd:Galley", "Build galley", "G"), ("cmd:Fire Ship", "Build fire ship", "E"), ("cmd:Demolition Ship", "Build demolition ship", "D"), ("cmd:Transport Ship", "Build transport ship", "T"), ("cmd:Cannon Galleon", "Build cannon galleon", "C"),
    ("cmd:Trade Cart", "Build trade cart", "C"), ("cmd:reseed", "Automatic replanting", "R"),
];

fn all() -> impl Iterator<Item = &'static (&'static str, &'static str, &'static str)> { GENERAL.iter().chain(&GRID).chain(&CLASSIC) }

/// The shortcut for an action as text, or empty.
pub fn label(cfg: &Config, id: &str) -> String {
    cfg.keys.get(id).cloned().or_else(|| all().find(|a| a.0 == id).map(|a| a.2.to_string())).unwrap_or_default()
}
/// Shift only has to match where a shortcut names it, because Shift also means "queue" and "five at once".
fn matches(c: Chord, wants_plain: bool) -> bool { c.ctrl == ctrl() && (!c.shift || shift()) && !(wants_plain && shift()) }
pub fn pressed(cfg: &Config, id: &str) -> bool {
    Chord::parse(&label(cfg, id)).is_some_and(|c| {
        // Ctrl+A with Shift held must not also trigger when Ctrl+Shift+A is something else.
        let taken = !c.shift && shift() && GENERAL.iter().any(|a| Chord::parse(&label(cfg, a.0)) == Some(Chord { shift: true, ..c }));
        is_key_pressed(c.key) && matches(c, taken)
    })
}
pub fn held(cfg: &Config, id: &str) -> bool { Chord::parse(&label(cfg, id)).is_some_and(|c| is_key_down(c.key) && matches(c, false)) }

/// Shortcut texts for the buttons of one command panel, given each button's position and command.
pub fn card(cfg: &Config, buttons: &[(usize, String)]) -> Vec<String> {
    let grid = |at: usize| label(cfg, GRID[at].0);
    if !cfg.classic { return buttons.iter().map(|b| grid(b.0)).collect() }
    let own: Vec<String> = buttons.iter().map(|b| label(cfg, &b.1)).collect();
    let mut used = own.clone();
    buttons.iter().zip(own).map(|(b, k)| {
        if !k.is_empty() { return k }
        // Upgrades have no letter of their own: their grid key, or the next free one.
        let k = (0..15).map(|i| grid((b.0 + i) % 15)).find(|k| !used.contains(k)).unwrap_or_default();
        used.push(k.clone());
        k
    }).collect()
}
pub fn pressed_text(text: &str) -> bool { Chord::parse(text).is_some_and(|c| is_key_pressed(c.key) && matches(c, false)) }

/// Which list a shortcut belongs to; within `GENERAL` and `GRID` a key can do only one thing.
fn page(i: usize) -> &'static [(&'static str, &'static str, &'static str)] { match i { 0 => &GENERAL, 1 => &GRID, _ => &CLASSIC } }

fn assign(cfg: &mut Config, p: usize, id: &str, key: String) {
    if p < 2 && !key.is_empty() {
        let clash = page(p).iter().find(|a| a.0 != id && label(cfg, a.0) == key).map(|a| a.0);
        if let Some(c) = clash { cfg.keys.insert(c.into(), String::new()); }
    }
    cfg.keys.insert(id.into(), key);
    cfg.save();
}

const LISTEN: u32 = 900;

/// The screen for changing shortcuts. Remembers its page and the action waiting for a key.
#[derive(Default)]
pub struct Editor { pub page: usize, wait: Option<&'static str> }

impl Editor {
    pub fn draw(&mut self, ui: &mut Ui, art: &mut Art, cfg: &mut Config, r: Rect) {
        let s = ui.s;
        for (i, t) in ["General", "Command grid", "Classic letters"].into_iter().enumerate() {
            if ui.toggle(art, Rect::new(r.x + 172.0 * s * i as f32, r.y, 164.0 * s, 32.0 * s), t, true, self.page == i) { self.page = i; self.wait = None; ui.focus = 0 }
        }
        let b = Rect::new(r.x + r.w - 330.0 * s, r.y, 200.0 * s, 32.0 * s);
        if ui.button(art, b, if cfg.classic { "Buttons use: letters" } else { "Buttons use: grid" }, true) { cfg.classic = !cfg.classic; cfg.save() }
        ui.hint(b, [("Command buttons".to_string(), GOLD_C), ("Grid: the key matches the button's position. Letters: each building and unit has its own key.".to_string(), INK)]);
        if ui.button(art, Rect::new(r.x + r.w - 122.0 * s, r.y, 122.0 * s, 32.0 * s), "Reset all", true) { cfg.keys.clear(); cfg.save(); self.wait = None; ui.focus = 0 }

        if let Some(id) = self.wait {
            ui.focus = LISTEN;
            let k = get_last_key_pressed();
            if k == Some(KeyCode::Escape) { self.wait = None; ui.focus = 0 } else if let Some(key) = k.filter(|k| name(*k).is_some()) {
                assign(cfg, self.page, id, Chord { key, ctrl: ctrl(), shift: shift() }.text());
                self.wait = None;
                ui.focus = 0;
            }
        }
        let list = page(self.page);
        let rows = list.len().div_ceil(3).max(12);
        let (w, h) = (r.w / 3.0, ((r.h - 70.0 * s) / rows as f32).min(34.0 * s));
        for (i, (id, what, _)) in list.iter().enumerate() {
            let (x, y) = (r.x + (i / rows) as f32 * w, r.y + 46.0 * s + (i % rows) as f32 * h);
            art.text(what, x, y + h * 0.62, 15.5 * s, INK, false);
            let b = Rect::new(x + w - 142.0 * s, y + 1.0, 126.0 * s, h - 4.0);
            let waiting = self.wait == Some(id);
            let t = label(cfg, id);
            if ui.toggle(art, b, if waiting { "Press a key" } else if t.is_empty() { "None" } else { &t }, true, waiting) { self.wait = Some(id); }
        }
        art.text(if self.wait.is_some() { "Press the new key, with Ctrl or Shift if you like. Escape cancels." } else { "Click a key to change it. Ctrl+0-9 makes a group, 0-9 selects it. Hold Shift with a \"Go to\" key to select them all." }, r.x, r.y + r.h - 4.0 * s, 15.0 * s, DIM, false);
    }
}

#[test]
fn defaults_are_valid_and_unambiguous() {
    for (id, _, key) in all() { assert_eq!(Chord::parse(key).map(Chord::text).as_deref(), Some(*key), "{id}") }
    for p in 0..2 {
        let mut k: Vec<&str> = page(p).iter().map(|a| a.2).collect();
        k.sort_unstable();
        let n = k.len();
        k.dedup();
        assert_eq!(k.len(), n, "page {p} uses a key twice");
    }
    // No plain-letter general shortcut may fire along with a command button.
    let general: Vec<&str> = GENERAL.iter().map(|a| a.2).collect();
    for (id, _, k) in GRID.iter().chain(&CLASSIC) { assert!(!general.contains(k), "{id} shares {k} with a general shortcut") }
    // Commands shown on one panel never share a letter, and every command refers to something real.
    use sim::*;
    let letter = |k: Kind| CLASSIC.iter().find(|c| c.0 == crate::hud::command_name(k)).unwrap_or_else(|| panic!("no letter for {}", k.name())).2;
    let mut panels: Vec<Vec<Kind>> = vec![crate::hud::ECONOMY.to_vec(), crate::hud::MILITARY.to_vec()];
    for b in crate::hud::MILITARY.iter().chain(&crate::hud::ECONOMY) { panels.push(trains(*b).iter().copied().filter(|k| civ_has(0, *k) || !k.is_military()).collect()) }
    for p in panels {
        let mut l: Vec<&str> = p.iter().map(|k| letter(*k)).collect();
        l.sort_unstable();
        l.dedup();
        assert_eq!(l.len(), p.len(), "{p:?}");
    }
    // The same for the buttons of soldiers, and of town centers and castles.
    for ids in [&["attack", "stop", "hold", "capture", "patrol", "garrison", "aggressive", "defensive", "passive", "line", "box", "loose", "scatter", "donate", "unload", "release"][..], &["economy", "military", "stop", "garrison", "donate"], &["bell", "release", "muster", "Villager", "unique", "Trebuchet", "Petard"]] {
        let mut l: Vec<&str> = ids.iter().map(|i| CLASSIC.iter().find(|c| c.0.strip_prefix("cmd:") == Some(i)).unwrap().2).collect();
        l.sort_unstable();
        l.dedup();
        assert_eq!(l.len(), ids.len(), "{ids:?}");
    }
    for g in GENERAL.iter().filter_map(|a| a.0.strip_prefix("go:")) { assert!(crate::hud::MILITARY.iter().chain(&crate::hud::ECONOMY).any(|k| k.name() == g), "{g}") }
}

#[test]
fn rebinding_moves_a_key_instead_of_doubling_it() {
    let mut cfg = Config::default();
    assign(&mut cfg, 0, "idle", "H".into());
    assert_eq!((label(&cfg, "idle"), label(&cfg, "go:Town Center")), ("H".into(), String::new()));
    let c = card(&Config { classic: true, ..Config::default() }, &[(0, "cmd:Militia".into()), (1, "tech".into()), (6, "tech".into())]);
    assert_eq!(c, ["S", "W", "D"]);
}
