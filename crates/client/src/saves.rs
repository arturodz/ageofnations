//! Saved matches and replays: writing them, the list in the menu, and loading them without stopping the window.
use crate::{art::*, game::*, hud::clock, ui::*};
use macroquad::prelude::*;
use net::{record::{self, Entry, Head}, Client};
use sim::*;
use std::{
    fs, io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::{atomic::{AtomicBool, AtomicU32, Ordering::Relaxed}, Arc},
    thread::JoinHandle,
    time::{SystemTime, UNIX_EPOCH},
};

pub type Opened = (Head, Vec<Entry>, World);

const EVERY: u32 = 3 * 60 * TICKS_PER_SEC;
const AUTO: &str = "auto-";
/// Automatic saves kept; older ones make room. What the player saved and replays stay until deleted.
const KEEP: usize = 10;

pub fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()) }

/// Saves what is due: the match when the player asks, every few minutes and when he leaves, and a finished one as a replay.
/// Only an error met while `leaving` is returned; others appear in the match.
pub fn keep(g: &mut Game, dir: &Path, net: Option<&Client>, leaving: bool) -> Result<(), String> {
    let r = save_due(g, dir, net, leaving);
    if leaving { return r }
    if let Err(e) = r { g.say(e, BAD) }
    Ok(())
}

fn save_due(g: &mut Game, dir: &Path, net: Option<&Client>, leaving: bool) -> Result<(), String> {
    if g.saving.as_ref().is_some_and(|t| t.is_finished()) { settle(g)? }
    let ask = std::mem::take(&mut g.save_now);
    // A challenge sends its own enemies, which a log of commands does not know.
    if g.replay.is_some() || g.trial.is_some() { return Ok(()) }
    let (online, log) = match (&g.link, net) {
        // The log is gone once the server has closed the room.
        (Link::Net { cursor }, Some(n)) if n.entries.len() >= *cursor => (true, &n.entries[..*cursor]),
        (Link::Net { .. }, _) => return if leaving { settle(g) } else { Ok(()) },
        _ => (false, &g.past[..]),
    };
    let ask = ask && !online && g.ended.is_none();
    let replay = g.ended.is_some() && !g.filed && (g.w.over.is_some() || leaving);
    let auto = !online && g.ended.is_none() && (g.w.tick >= g.saved + EVERY || (leaving && g.w.tick > g.saved));
    if !(ask || replay || auto) { return if leaving { settle(g) } else { Ok(()) } }
    // Coming back to the same online match must not make a second file.
    let name = if replay && online { format!("replay-{:016x}.aon", g.setup.seed) } else if replay { format!("replay-{}.aon", g.began) } else if ask { format!("save-{}.aon", now()) } else { format!("{AUTO}{}.aon", g.began) };
    let head = Head { setup: g.setup.clone(), me: g.me, names: (0..g.w.players.len() as u8).map(|p| g.called(p)).collect(), date: now(), ticks: g.w.tick, hash: g.w.hash(), online, finished: replay };
    let bytes = record::write(&head, log);
    g.filed = replay && g.w.over.is_some();
    g.saved = g.w.tick;
    // One at a time; if the last one failed, this one takes its place.
    let _ = settle(g);
    let path = dir.join(name);
    // Disks can take their time, so the writing happens beside the game.
    g.saving = Some(std::thread::spawn(move || { store(&path, &bytes)?; prune(path.parent().unwrap()); Ok(()) }));
    if ask || leaving { settle(g)? }
    if ask { g.say("The match is saved".into(), GOOD) }
    Ok(())
}

/// Waits for a save under way.
fn settle(g: &mut Game) -> Result<(), String> {
    let r = g.saving.take().map_or(Ok(()), |t| t.join().unwrap_or_else(|_| Err(io::Error::other("the program failed"))));
    r.map_err(|e| format!("The match could not be saved: {e}"))
}

/// Writes beside and swaps, so a crash cannot leave half a file or spoil the old one.
fn store(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if bytes.len() as u64 > record::MAX_FILE { return Err(io::Error::other("it has become too long")) }
    fs::create_dir_all(path.parent().unwrap())?;
    let tmp = path.with_extension("tmp");
    let mut f = fs::File::create(&tmp)?;
    f.write_all(bytes)?;
    f.sync_all()?;
    drop(f);
    fs::rename(tmp, path)
}

fn is_auto(p: &Path) -> bool { p.file_name().is_some_and(|n| n.to_string_lossy().starts_with(AUTO)) }

fn files(dir: &Path) -> Vec<PathBuf> {
    let it = fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path());
    it.filter(|p| p.extension().is_some_and(|x| x == "aon") && p.is_file()).take(1000).collect()
}

fn prune(dir: &Path) {
    let mut v: Vec<(SystemTime, PathBuf)> = files(dir).into_iter().filter(|p| is_auto(p)).filter_map(|p| Some((fs::metadata(&p).ok()?.modified().ok()?, p))).collect();
    v.sort();
    let extra = v.len().saturating_sub(KEEP);
    for (_, p) in &v[..extra] { let _ = fs::remove_file(p); }
}

fn peek(p: &Path) -> Result<Head, &'static str> {
    let mut b = vec![];
    fs::File::open(p).and_then(|f| f.take(record::HEAD as u64).read_to_end(&mut b)).map_err(|_| "This file cannot be read.")?;
    record::peek(&b)
}

struct Load { ticks: u32, done: Arc<AtomicU32>, stop: Arc<AtomicBool>, work: JoinHandle<Result<Opened, &'static str>> }

impl Load {
    fn start(path: PathBuf, ticks: u32) -> Load {
        let (done, stop) = (Arc::new(AtomicU32::new(0)), Arc::new(AtomicBool::new(false)));
        let (d, s) = (done.clone(), stop.clone());
        let work = std::thread::spawn(move || {
            let mut b = vec![];
            fs::File::open(path).and_then(|f| f.take(record::MAX_FILE + 1).read_to_end(&mut b)).map_err(|_| "This file cannot be read.")?;
            if b.len() as u64 > record::MAX_FILE { return Err("This file is too big for a match.") }
            let (head, log) = record::read(&b)?;
            // A replay starts from the beginning; a saved match is played again up to where it stopped.
            let w = if head.finished { World::new(&head.setup) } else { record::rebuild(&head, &log, &d, &s)? };
            Ok((head, log, w))
        });
        Load { ticks, done, stop, work }
    }
    /// The commands in a file can be made up. Whatever they break stays in the thread.
    fn finish(self) -> Result<Opened, &'static str> { self.work.join().unwrap_or(Err("This file is damaged.")) }
}
impl Drop for Shelf { fn drop(&mut self) { if let Some(l) = &self.load { l.stop.store(true, Relaxed) } } }

struct Item { path: PathBuf, head: Result<Head, &'static str>, date: String }

/// The list of files in the menu, and the one being loaded.
#[derive(Default)]
pub struct Shelf { items: Vec<Item>, replays: bool, first: usize, load: Option<Load>, note: String, sure: Option<PathBuf> }

impl Shelf {
    pub fn scan(&mut self, dir: &Path) {
        let mut v: Vec<(u64, Item)> = files(dir).into_iter().map(|path| {
            let head = peek(&path);
            let changed = || fs::metadata(&path).ok()?.modified().ok()?.duration_since(UNIX_EPOCH).ok().map(|d| d.as_secs());
            let at = head.as_ref().map_or_else(|_| changed().unwrap_or(0), |h| h.date);
            (at, Item { path, head, date: date(at) })
        }).collect();
        v.sort_by_key(|i| std::cmp::Reverse(i.0));
        (self.items, self.first, self.sure) = (v.into_iter().map(|i| i.1).collect(), 0, None);
    }

    /// Returns a match once it is loaded.
    pub fn draw(&mut self, ui: &mut Ui, art: &mut Art, r: Rect) -> Option<Opened> {
        let s = ui.s;
        let x = r.x + 24.0 * s;
        if let Some(l) = &self.load {
            let done = l.done.load(Relaxed);
            art.text("Loading the match", x, r.y + 60.0 * s, 26.0 * s, GOLD_C, true);
            art.text(&format!("{} of {} played again", clock(done), clock(l.ticks)), x, r.y + 100.0 * s, 18.0 * s, INK, false);
            crate::view::bar(art, x, r.y + 116.0 * s, r.w - 48.0 * s, done as f32 / l.ticks.max(1) as f32, Some(GOLD_C));
            if ui.button(art, Rect::new(x, r.y + 140.0 * s, 160.0 * s, 38.0 * s), "Cancel", true) { l.stop.store(true, Relaxed); self.load = None; return None }
            if !l.work.is_finished() { return None }
            match self.load.take().unwrap().finish() {
                Ok(o) => return Some(o),
                Err(e) => self.note = e.into(),
            }
            return None;
        }
        for (i, t) in ["Saved matches", "Replays"].into_iter().enumerate() {
            if ui.toggle(art, Rect::new(x + 190.0 * s * i as f32, r.y + 16.0 * s, 180.0 * s, 36.0 * s), t, true, self.replays == (i == 1)) { (self.replays, self.first, self.sure) = (i == 1, 0, None); self.note.clear() }
        }
        art.text(&self.note, x + 400.0 * s, r.y + 40.0 * s, 17.0 * s, BAD, false);
        let shown: Vec<usize> = (0..self.items.len()).filter(|&i| self.items[i].head.as_ref().map_or_else(|_| self.items[i].path.file_name().is_some_and(|n| n.to_string_lossy().starts_with("replay-")), |h| h.finished) == self.replays).collect();
        if shown.is_empty() {
            let (title, lines) = if self.replays { ("No replays yet", ["Every finished match can be watched again from here,", "those against the computer and those played online."]) } else { ("No saved matches yet", ["Save a match from its menu. Matches against the computer", "are also saved every three minutes and when you leave."]) };
            let mid = |art: &mut Art, t: &str, size: f32, fancy: bool| r.x + (r.w - art.width(t, size, fancy)) / 2.0;
            let y = r.y + r.h * 0.42;
            let x = mid(art, title, 26.0 * s, true);
            art.text(title, x, y, 26.0 * s, GOLD_C, true);
            for (i, t) in lines.into_iter().enumerate() { let x = mid(art, t, 17.0 * s, false); art.text(t, x, y + (34.0 + 24.0 * i as f32) * s, 17.0 * s, INK, false); }
        }
        let (top, row) = (r.y + 88.0 * s, 40.0 * s);
        let page = ((r.y + r.h - 64.0 * s - top) / row).max(1.0) as usize;
        let last = shown.len().saturating_sub(page);
        let wheel = mouse_wheel().1;
        if wheel < 0.0 { self.first += 1 } else if wheel > 0.0 { self.first = self.first.saturating_sub(1) }
        if shown.len() > page {
            for (i, (t, on)) in [("Newer", self.first > 0), ("Older", self.first < last)].into_iter().enumerate() {
                if ui.button(art, Rect::new(r.x + r.w - (230.0 - 106.0 * i as f32) * s, r.y + r.h - 54.0 * s, 100.0 * s, 38.0 * s), t, on) { self.first = if i == 0 { self.first.saturating_sub(page) } else { self.first + page } }
            }
        }
        self.first = self.first.min(last);
        if !shown.is_empty() { for (at, t) in [(0.0, "Date"), (190.0, "Map"), (330.0, "Played"), (420.0, "Players")] { art.text(t, x + at * s, r.y + 76.0 * s, 14.0 * s, DIM, false); } }
        let (mut open, mut gone) = (None, None);
        for (k, &i) in shown.iter().skip(self.first).take(page).enumerate() {
            let (it, y) = (&self.items[i], top + row * k as f32);
            art.text(&it.date, x, y + 22.0 * s, 16.0 * s, INK, false);
            match &it.head {
                Ok(h) => {
                    art.text(h.setup.map.name(), x + 190.0 * s, y + 22.0 * s, 16.0 * s, INK, false);
                    art.text(&clock(h.ticks), x + 330.0 * s, y + 22.0 * s, 16.0 * s, GOLD_C, false);
                    let kind = if h.online { "Online: " } else if is_auto(&it.path) { "Automatic: " } else { "" };
                    let mut who = crate::lang::fixed(&format!("{kind}{}", h.names.join(", ")));
                    if art.width(&who, 15.0 * s, false) > 350.0 * s { while !who.is_empty() && art.width(&format!("{who}..."), 15.0 * s, false) > 350.0 * s { who.pop(); } who += "..." }
                    art.text(&who, x + 420.0 * s, y + 22.0 * s, 15.0 * s, DIM, false);
                    if ui.button(art, Rect::new(x + 784.0 * s, y, 120.0 * s, 32.0 * s), if h.finished { "Watch" } else { "Continue" }, true) { open = Some((it.path.clone(), h.ticks)) }
                }
                Err(e) => { art.text(e, x + 190.0 * s, y + 22.0 * s, 16.0 * s, BAD, false); }
            }
            let sure = self.sure.as_ref() == Some(&it.path);
            if ui.toggle(art, Rect::new(x + 912.0 * s, y, 100.0 * s, 32.0 * s), if sure { "Really?" } else { "Delete" }, true, sure) { gone = Some((i, sure)) }
        }
        if let Some((path, ticks)) = open { self.note.clear(); self.load = Some(Load::start(path, ticks)) }
        match gone {
            Some((i, true)) => {
                match fs::remove_file(&self.items[i].path) { Ok(()) => { self.items.remove(i); } Err(e) => self.note = format!("Not deleted: {e}") }
                self.sure = None;
            }
            Some((i, false)) => self.sure = Some(self.items[i].path.clone()),
            None => {}
        }
        None
    }
}

/// Year, month, day, hour and minute on the player's own clock. The standard library knows no time zones.
fn date(secs: u64) -> String {
    /// The C structure begins with these numbers on every system; some add a zone behind them.
    #[repr(C)]
    #[derive(Default)]
    struct Tm { v: [i32; 9], more: [u64; 4] }
    extern "C" {
        #[cfg(unix)]
        fn localtime_r(t: *const i64, tm: *mut Tm) -> *mut Tm;
        #[cfg(windows)]
        fn _localtime64_s(tm: *mut Tm, t: *const i64) -> i32;
    }
    let (t, mut tm) = (secs.min(1 << 36) as i64, Tm::default());
    #[cfg(unix)]
    unsafe { localtime_r(&t, &mut tm); }
    #[cfg(windows)]
    unsafe { _localtime64_s(&mut tm, &t); }
    let [_, min, hour, day, month, year, ..] = tm.v;
    format!("{}-{:02}-{:02} {hour:02}:{min:02}", year + 1900, month + 1, day)
}

/// Loads a file while drawing nothing, for the automated modes.
pub fn load_now(path: &Path) -> Result<Opened, &'static str> { let h = peek(path)?; Load::start(path.into(), h.ticks).finish() }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_are_listed_loaded_pruned_and_refused() {
        let dir = std::env::temp_dir().join(format!("aon-saves-{:x}", net::random()));
        let setup = Setup { map: MapKind::Lake, size: Default::default(), rules: Default::default(), seed: 3, pop: 200, seats: (0..2).map(|i| Seat { civ: i, team: i, ai: 2, boost: 0 }).collect() };
        let mut w = World::new(&setup);
        for _ in 0..300 { w.step(&[]) }
        let head = Head { setup, me: 0, names: vec!["A".into(), "B".into()], date: 1_700_000_000, ticks: 300, hash: w.hash(), online: false, finished: false };
        let good = record::write(&head, &[]);
        for i in 0..KEEP + 3 { store(&dir.join(format!("{AUTO}{i}.aon")), &good).unwrap(); prune(&dir) }
        store(&dir.join("save-1.aon"), &good).unwrap();
        fs::write(dir.join("broken.aon"), b"what is this").unwrap();
        fs::write(dir.join("half.aon"), &good[..good.len() - 1]).unwrap();
        fs::write(dir.join("notes.txt"), b"").unwrap();
        let mut shelf = Shelf::default();
        shelf.scan(&dir);
        assert_eq!(shelf.items.len(), KEEP + 3);
        assert_eq!(shelf.items.iter().filter(|i| i.head.is_err()).count(), 1);
        assert!(!dir.join(format!("{AUTO}0.aon")).exists() && dir.join(format!("{AUTO}{}.aon", KEEP + 2)).exists());
        let (h, _, again) = load_now(&dir.join("save-1.aon")).unwrap();
        assert_eq!((h, again.hash()), (head, w.hash()));
        assert!(load_now(&dir.join("half.aon")).is_err() && load_now(&dir.join("nothing.aon")).is_err());
        fs::remove_dir_all(dir).unwrap();
        assert!(date(1_700_000_000).starts_with("2023-11-1"), "{}", date(1_700_000_000));
    }
}
