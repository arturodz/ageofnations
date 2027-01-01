//! Matches as files: the settings and the command log, from which the whole match can be played again, just as after
//! reconnecting. A file may come from anybody, so everything read from one is bounded and checked.
use crate::*;
use sim::{World, CIVS, MAX_POP, TICKS_PER_SEC};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

pub type Entry = (u32, u8, Command);

const MAGIC: &[u8; 8] = b"AONMATCH";
/// Magic, version, checksum.
const FRONT: usize = 18;
pub const MAX_FILE: u64 = 64 << 20;
/// No more than this is needed to `peek`.
pub const HEAD: usize = 4096;
const MAX_ENTRIES: u32 = 2_000_000;
const MAX_TICKS: u32 = 24 * 60 * 60 * TICKS_PER_SEC;
const NAME: usize = 40;

const DAMAGED: &str = "This file is damaged.";
const OTHER: &str = "This file was made by another version of the game.";

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Head {
    pub setup: Setup,
    pub me: u8,
    pub names: Vec<String>,
    /// Seconds since 1970.
    pub date: u64,
    pub ticks: u32,
    /// The world's fingerprint after the last tick.
    pub hash: u64,
    pub online: bool,
    /// A finished match can be watched; any other can be continued.
    pub finished: bool,
}

fn checksum(b: &[u8]) -> u64 { b.iter().fold(0xcbf2_9ce4_8422_2325, |h, v| (h ^ *v as u64).wrapping_mul(0x100_0000_01b3)) }

pub fn write(head: &Head, log: &[Entry]) -> Vec<u8> {
    let names = head.names.iter().map(|n| clean(n, NAME)).collect();
    let mut body = encode(&Head { names, ..head.clone() });
    body.extend(encode(&log));
    [&MAGIC[..], &VERSION.to_le_bytes(), &checksum(&body).to_le_bytes(), &body].concat()
}

/// Reads what the list shows, from the beginning of a file.
pub fn peek(b: &[u8]) -> Result<Head, &'static str> { Ok(head(b)?.0) }

fn head(b: &[u8]) -> Result<(Head, &[u8]), &'static str> {
    if b.len() < FRONT || b[..8] != MAGIC[..] { return Err("This is not a match of Age of Nations.") }
    if b[8..10] != VERSION.to_le_bytes() { return Err(OTHER) }
    let (mut h, rest) = postcard::take_from_bytes::<Head>(&b[FRONT..]).map_err(|_| DAMAGED)?;
    let seats = &h.setup.seats;
    let fine = (2..=MAX_SEATS).contains(&seats.len()) && h.names.len() == seats.len() && (h.me as usize) < seats.len() && h.ticks <= MAX_TICKS
        && (50..=MAX_POP as u16).contains(&h.setup.pop) && h.setup.rules.valid() && seats.iter().all(|s| (s.civ as usize) < CIVS.len() && (s.team as usize) < MAX_SEATS && s.ai <= 3);
    if !fine { return Err(DAMAGED) }
    for n in &mut h.names { *n = clean(n, NAME) }
    Ok((h, rest))
}

pub fn read(b: &[u8]) -> Result<(Head, Vec<Entry>), &'static str> {
    let (h, rest) = head(b)?;
    if checksum(&b[FRONT..]).to_le_bytes() != b[10..FRONT] { return Err(DAMAGED) }
    let (n, mut rest) = postcard::take_from_bytes::<u32>(rest).map_err(|_| DAMAGED)?;
    if n > MAX_ENTRIES { return Err(DAMAGED) }
    let mut log: Vec<Entry> = vec![];
    for _ in 0..n {
        let (e, r) = postcard::take_from_bytes::<Entry>(rest).map_err(|_| DAMAGED)?;
        let late = log.last().is_some_and(|l| e.0 < l.0);
        if late || e.0 >= h.ticks || e.1 as usize >= h.names.len() || weigh(&e.2).is_none() { return Err(DAMAGED) }
        log.push(e);
        rest = r;
    }
    if rest.is_empty() { Ok((h, log)) } else { Err(DAMAGED) }
}

/// The commands of one tick; `at` is the first entry not yet played.
pub fn due(log: &[Entry], at: &mut usize, tick: u32) -> Vec<(u8, Command)> {
    let v: Vec<_> = log[(*at).min(log.len())..].iter().take_while(|e| e.0 == tick).map(|e| (e.1, e.2.clone())).collect();
    *at += v.len();
    v
}

/// Plays a match again up to the moment it was saved, counting the ticks in `done`.
pub fn rebuild(h: &Head, log: &[Entry], done: &AtomicU32, stop: &AtomicBool) -> Result<World, &'static str> {
    let mut w = World::new(&h.setup);
    let mut at = 0;
    while w.tick < h.ticks {
        if stop.load(Relaxed) { return Err("Stopped.") }
        w.step(&due(log, &mut at, w.tick));
        done.store(w.tick, Relaxed);
    }
    // The rules changed although the version number did not.
    if w.hash() != h.hash { return Err(OTHER) }
    Ok(w)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::{Act, Kind, MapKind, Rng, Seat, Shape, Stance, FP};

    fn played(ticks: u32) -> (Head, Vec<Entry>, World) {
        let setup = Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 5, pop: 200, seats: (0..3).map(|i| Seat { civ: i, team: i % 2, ai: [0, 2, 3][i as usize], boost: 0 }).collect() };
        let (mut w, mut log, mut r) = (World::new(&setup), vec![], Rng::new(1));
        while w.tick < ticks {
            let mut cmds = vec![];
            if w.tick % 50 == 7 && w.tick % 600 < 200 {
                let ids: Vec<u32> = w.iter().filter(|e| e.owner == 0 && !e.kind.is_building()).map(|e| e.id).collect();
                let tc = w.iter().find(|e| e.owner == 0 && e.kind == Kind::TownCenter).unwrap().id;
                let act = Act::Move { x: r.below(100) * FP, y: r.below(100) * FP, fx: 0, fy: 0, attack: false, width: 0 };
                cmds = vec![(0, Command::Order { ids, act, queued: false }), (0, Command::Train { at: tc, kind: Kind::Villager, n: 1 })];
            }
            // Every kind of order whose effect outlives the tick it was given in.
            if w.tick % 100 == 32 {
                let own = |f: fn(Kind) -> bool| w.iter().filter(|e| e.owner == 0 && f(e.kind)).map(|e| e.id).collect::<Vec<u32>>();
                let (tc, men) = (own(|k| k == Kind::TownCenter)[0], own(|k| !k.is_building()));
                let (x, y) = (r.below(100) * FP, r.below(100) * FP);
                let act = |act| Command::Order { ids: men.clone(), act, queued: false };
                cmds = match w.tick / 100 % 6 {
                    0 => vec![act(Act::Stance([Stance::Defensive, Stance::Hold, Stance::Passive][r.below(3) as usize])), act(Act::Form(Shape::Box))],
                    1 => vec![act(Act::Patrol { x, y, side: 0 })],
                    2 => vec![Command::Bell(true)],
                    3 => vec![act(Act::Enter(tc))],
                    4 => vec![Command::Release { at: tc, who: 0 }],
                    _ => vec![Command::Bell(false)],
                }.into_iter().map(|c| (0, c)).collect();
            }
            log.extend(cmds.iter().map(|c| (w.tick, c.0, c.1.clone())));
            w.step(&cmds);
        }
        let names = vec!["Ana\n".into(), "B".into(), "C".into()];
        (Head { setup, me: 0, names, date: 1, ticks, hash: w.hash(), online: false, finished: false }, log, w)
    }

    #[test]
    fn a_saved_match_goes_on_exactly_as_the_one_that_was_left() {
        // Saved with people in shelter, whose work the bell interrupted.
        let (h, log, mut w) = played(3425);
        assert!(w.iter().any(|e| e.inside != 0) && w.players[0].bell);
        let (h2, log2) = read(&write(&h, &log)).unwrap();
        assert_eq!((h2.names[0].as_str(), &log2), ("Ana", &log));
        assert_eq!(peek(&write(&h, &log)[..200]).unwrap(), h2);
        let mut again = rebuild(&h2, &log2, &AtomicU32::new(0), &AtomicBool::new(false)).unwrap();
        // The all-clear has to send everybody back to the same work.
        for w in [&mut w, &mut again] { w.step(&[(0, Command::Bell(false))]); for _ in 0..1000 { w.step(&[]) } }
        assert_eq!(w.hash(), again.hash());
        let wrong = Head { hash: 1, ..h2 };
        assert_eq!(rebuild(&wrong, &log2, &AtomicU32::new(0), &AtomicBool::new(false)).err(), Some(OTHER));
        assert!(rebuild(&wrong, &log2, &AtomicU32::new(0), &AtomicBool::new(true)).is_err());
    }

    #[test]
    fn other_versions_and_damaged_files_are_refused() {
        let (h, log, _) = played(200);
        let good = write(&h, &log);
        assert!(read(b"").is_err() && read(&[0; 64]).is_err());
        let mut b = good.clone();
        b[8] ^= 1;
        assert_eq!(read(&b).err(), Some(OTHER));
        for i in 10..good.len() { let mut b = good.clone(); b[i] ^= 0x10; assert!(read(&b).is_err(), "byte {i}") }
        for i in 0..good.len() { assert!(read(&good[..i]).is_err()) }
        assert!(read(&[&good[..], &[0]].concat()).is_err());
    }

    /// Somebody who knows the format can make the checksum right.
    #[test]
    fn hostile_files_are_refused_or_harmless() {
        let (h, log, _) = played(200);
        let bad = |f: &dyn Fn(&mut Head, &mut Vec<Entry>)| { let (mut h, mut l) = (h.clone(), log.clone()); f(&mut h, &mut l); assert_eq!(read(&write(&h, &l)).err(), Some(DAMAGED)) };
        bad(&|h, _| h.setup.seats.clear());
        bad(&|h, _| h.setup.seats[0].team = 200);
        bad(&|h, _| h.setup.seats[0].civ = 99);
        bad(&|h, _| h.setup.pop = 60_000);
        bad(&|h, _| h.setup.rules.start = sim::Start::Treaty(255));
        bad(&|h, _| h.me = 3);
        bad(&|h, _| h.ticks = u32::MAX);
        bad(&|h, _| { h.names.pop(); });
        bad(&|_, l| l.swap(0, 3));
        bad(&|_, l| l[0].1 = 8);
        bad(&|_, l| l.push((200, 0, Command::Resign)));
        bad(&|_, l| l[0].2 = Command::Delete { ids: vec![1; 201] });
        bad(&|_, l| l[0].2 = Command::Place { ids: vec![], kind: Kind::House, x: i32::MAX, y: 0, queued: false });
        // Lengths that promise more than the file holds, and plain noise, with a checksum that fits.
        let seal = |body: &[u8]| [&MAGIC[..], &VERSION.to_le_bytes(), &checksum(body).to_le_bytes(), body].concat();
        let mut long = encode(&h);
        long.extend([0xff, 0xff, 0xff, 0xff, 0x0f]);
        assert!(read(&seal(&long)).is_err());
        let (good, mut r) = (write(&h, &log)[FRONT..].to_vec(), Rng::new(9));
        for _ in 0..20_000 {
            let mut b = good.clone();
            for _ in 0..=r.below(4) { let i = r.below(b.len() as i32) as usize; b[i] = r.below(256) as u8 }
            let _ = read(&seal(&b));
        }
    }

    /// How long loading takes: `cargo test --release -p net -- --ignored --nocapture an_hour`.
    #[test]
    #[ignore]
    fn an_hour_with_eight_players_loads_in_time() {
        let setup = |seed| Setup { map: sim::MAP_KINDS[seed as usize % 3], size: Default::default(), rules: Default::default(), seed, pop: 500, seats: (0..8).map(|i| Seat { civ: i, team: i % 4, ai: 3, boost: 0 }).collect() };
        for seed in 1..=40 {
            let t = std::time::Instant::now();
            let mut w = World::new(&setup(seed));
            while w.over.is_none() && w.tick < 72_000 { w.step(&[]) }
            println!("seed {seed}: {} minutes, {:.1} s", w.tick / 1200, t.elapsed().as_secs_f64());
            if w.tick < 72_000 { continue }
            let h = Head { setup: setup(seed), me: 0, names: vec![String::new(); 8], date: 0, ticks: w.tick, hash: w.hash(), online: false, finished: false };
            let t = std::time::Instant::now();
            assert!(rebuild(&h, &[], &AtomicU32::new(0), &AtomicBool::new(false)).is_ok());
            println!("60 minutes rebuilt in {:.1} s", t.elapsed().as_secs_f64());
            return;
        }
        panic!("no match lasted an hour");
    }
}
