//! Who has played here: accounts and ratings, in one file.
use net::{account::{self, Key}, decode, encode, Best, ToClient, PAGE};
use sha2::{Digest, Sha256};
use serde::{Deserialize, Serialize};
use std::{collections::{HashMap, HashSet}, io::{self, Write}, path::PathBuf, thread::JoinHandle};

/// Files from before accounts hold nothing but ratings and do not begin with this.
const MARK: &[u8] = b"AGENATION2";
pub const NEW: i32 = 1000;
const MAX_ACCOUNTS: usize = 200_000;
/// Without I, L, O and U, which are taken for others.
const LETTERS: &str = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Player {
    pub name: String,
    pub rating: i32,
    pub games: u32,
    /// Only on servers with accounts.
    pub key: Option<Key>,
}

pub struct Store {
    file: Option<PathBuf>,
    /// Salts and invite codes come from this, so it must last as long as the accounts.
    pub seed: Key,
    pub players: HashMap<u64, Player>,
    /// Accounts by name, in the form in which two names are the same.
    names: HashMap<String, u64>,
    /// Numbers of the invite codes that made an account.
    used: HashSet<u64>,
    pub changed: bool,
    /// Everybody who has a place among the best, in order, and that place by number, from 0.
    board: Vec<u64>,
    place: HashMap<u64, u32>,
    writing: Option<JoinHandle<()>>,
}

impl Store {
    pub fn open(file: Option<PathBuf>) -> io::Result<Store> {
        let old = match file.as_ref().map(std::fs::read) {
            None => None,
            Some(Err(e)) if e.kind() == io::ErrorKind::NotFound => None,
            Some(r) => Some(r?),
        };
        let broken = || io::Error::new(io::ErrorKind::InvalidData, "the ratings file cannot be read; move it away to begin anew");
        // A new seed is written down at once, or codes made by `codes` would not fit it.
        let changed = old.as_ref().is_none_or(|b| !b.starts_with(MARK));
        let (seed, players, used): (Key, HashMap<u64, Player>, HashSet<u64>) = match old {
            None => (account::secure(), HashMap::new(), HashSet::new()),
            Some(b) => match b.strip_prefix(MARK) {
                Some(b) => decode(b).ok_or_else(broken)?,
                // Nobody counted matches then: they are treated as many.
                None => (account::secure(), decode::<HashMap<u64, i32>>(&b).ok_or_else(broken)?.into_iter().map(|(k, rating)| (k, Player { name: String::new(), rating, games: SETTLED, key: None })).collect(), HashSet::new()),
            },
        };
        let names = players.iter().filter(|(_, p)| p.key.is_some()).filter_map(|(k, p)| Some((account::same(&p.name)?, *k))).collect();
        let mut s = Store { file, seed, players, names, used, changed, board: vec![], place: HashMap::new(), writing: None };
        s.rank();
        Ok(s)
    }

    pub fn account(&self, name: &str) -> Option<(u64, &Player)> { let id = *self.names.get(&account::same(name)?)?; Some((id, self.players.get(&id)?)) }

    pub fn register(&mut self, name: &str, key: Key) -> Result<u64, &'static str> {
        let same = account::same(name).ok_or("Names have 3 to 16 letters, digits, - or _.")?;
        if self.names.contains_key(&same) { return Err("That name is taken.") }
        if self.names.len() >= MAX_ACCOUNTS { return Err("This server takes no more accounts.") }
        let id = loop { let id = net::random(); if !self.players.contains_key(&id) { break id } };
        self.names.insert(same, id);
        self.players.insert(id, Player { name: name.into(), rating: NEW, games: 0, key: Some(key) });
        self.changed = true;
        Ok(id)
    }

    /// The number in an invite code made by this server and not used yet.
    pub fn invite(&self, code: &str) -> Option<u64> {
        let mut v = 0u128;
        let mut n = 0;
        for c in code.chars().filter(|c| !c.is_whitespace() && *c != '-') {
            // Read from a screen or heard over the phone.
            let c = match c.to_ascii_uppercase() { 'O' => '0', 'I' | 'L' => '1', c => c };
            (v, n) = (v << 5 | LETTERS.find(c)? as u128, n + 1);
            if n > 16 { return None }
        }
        let (number, proof) = ((v >> 40) as u64, v as u64 & 0xff_ffff_ffff);
        (n == 16 && proof == self.proof(number) && !self.used.contains(&number)).then_some(number)
    }
    pub fn spend(&mut self, invite: u64) { self.used.insert(invite); self.changed = true }
    /// A new invite code. Nothing is written down: the code itself proves that it came from here.
    pub fn code(&self) -> String {
        let number = net::random() >> 24;
        let v = (number as u128) << 40 | self.proof(number) as u128;
        let c: Vec<char> = (0..16).map(|i| LETTERS.as_bytes()[(v >> (75 - 5 * i)) as usize & 31] as char).collect();
        c.chunks(4).map(|c| c.iter().collect::<String>()).collect::<Vec<_>>().join("-")
    }
    /// Begins otherwise than what salts are made from, or asking for the salt of a clever name would give a code away.
    fn proof(&self, number: u64) -> u64 {
        let h = Sha256::new().chain_update(b"invite code").chain_update(self.seed).chain_update(number.to_le_bytes()).finalize();
        u64::from_le_bytes(h[..8].try_into().unwrap()) >> 24
    }

    pub fn rating(&self, id: u64) -> i32 { self.players.get(&id).map_or(NEW, |p| p.rating) }

    /// Settles a match: players as (id, team, name).
    pub fn settle(&mut self, all: &[(u64, u8, String)], win: u8) {
        let now: Vec<(i32, u32)> = all.iter().map(|p| self.players.get(&p.0).map_or((NEW, 0), |x| (x.rating, x.games))).collect();
        let mean = |won: bool| { let v: Vec<i32> = all.iter().zip(&now).filter(|(p, _)| (p.1 == win) == won).map(|(_, n)| n.0).collect(); v.iter().sum::<i32>() as f64 / v.len().max(1) as f64 };
        let (w, l) = (mean(true), mean(false));
        for ((id, team, name), (_, games)) in all.iter().zip(now) {
            let p = self.players.entry(*id).or_insert(Player { name: String::new(), rating: NEW, games: 0, key: None });
            p.rating += if *team == win { change(w, l, 1.0, games) } else { change(l, w, 0.0, games) };
            p.games += 1;
            if p.key.is_none() { p.name.clone_from(name) }
        }
        self.changed = true;
    }

    /// Puts everybody in order. Sorts them all, so once for all matches that end in the same second.
    pub fn rank(&mut self) {
        // Old ratings have no name until their owner plays again.
        let mut v: Vec<(&u64, &Player)> = self.players.iter().filter(|(_, p)| p.games > 0 && !p.name.is_empty()).collect();
        v.sort_by(|(i, a), (j, b)| (b.rating, &a.name, i).cmp(&(a.rating, &b.name, j)));
        self.board = v.into_iter().map(|(i, _)| *i).collect();
        self.place = self.board.iter().enumerate().map(|(n, i)| (*i, n as u32)).collect();
    }
    /// A page of the best players for somebody, from any place on.
    pub fn best(&self, from: u32, who: u64) -> ToClient {
        let list = self.board.iter().skip(from as usize).take(PAGE).filter_map(|i| self.players.get(i)).map(|p| Best { name: p.name.clone(), rating: p.rating, games: p.games }).collect();
        ToClient::Top { from, all: self.board.len() as u32, mine: self.place.get(&who).map_or(0, |p| p + 1), list }
    }

    /// Writes what has changed, on another thread: a slow disk must not hold up the matches.
    pub fn save(&mut self) {
        let Some(f) = self.file.clone().filter(|_| self.changed) else { return };
        if self.writing.as_ref().is_some_and(|w| !w.is_finished()) { return }
        self.changed = false;
        let b = [MARK, &encode(&(&self.seed, &self.players, &self.used))].concat();
        self.writing = Some(std::thread::spawn(move || {
            // Beside it, down to the disk, and then swapped: whenever the power fails there is a whole file.
            let tmp = f.with_extension("tmp");
            let put = || { let mut o = std::fs::OpenOptions::new(); o.write(true).create(true).truncate(true); #[cfg(unix)] std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600); let mut h = o.open(&tmp)?; h.write_all(&b)?; h.sync_all()?; std::fs::rename(&tmp, &f) };
            if let Err(e) = put() { eprintln!("could not save ratings: {e}") }
        }));
    }
}

/// Matches after which a rating is taken to be about right.
const SETTLED: u32 = 20;
/// Elo: what a result adds to the rating of someone on a side with the average `mine` against one with `theirs`.
fn change(mine: f64, theirs: f64, score: f64, games: u32) -> i32 {
    let expected = 1.0 / (1.0 + 10f64.powf((theirs - mine) / 400.0));
    ((if games < SETTLED { 40.0 } else { 20.0 }) * (score - expected)).round() as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    fn all(n: &[(u64, u8)]) -> Vec<(u64, u8, String)> { n.iter().map(|(i, t)| (*i, *t, format!("p{i}"))).collect() }
    fn put(s: &mut Store, id: u64, rating: i32, games: u32) { s.players.insert(id, Player { name: String::new(), rating, games, key: None }); }

    #[test]
    fn ratings_follow_elo() {
        // The expected score of someone 400 points ahead is 10/11.
        assert_eq!((change(1400.0, 1000.0, 1.0, 20), change(1000.0, 1400.0, 1.0, 20), change(1000.0, 1000.0, 1.0, 20), change(1000.0, 1000.0, 0.0, 0)), (2, 18, 10, -20));
        let mut s = Store::open(None).unwrap();
        for (id, r, g) in [(1, 1300, 50), (2, 1100, 50), (3, 1250, 50), (4, 1150, 50)] { put(&mut s, id, r, g) }
        // Sides of the same average: everyone moves as much, and what one side wins the other loses.
        s.settle(&all(&[(1, 0), (2, 0), (3, 1), (4, 1)]), 1);
        assert_eq!([1, 2, 3, 4].map(|i| s.rating(i)), [1290, 1090, 1260, 1160]);
        // Beginners move twice as fast, and start at the same place.
        s.settle(&all(&[(8, 0), (9, 1)]), 0);
        assert_eq!((s.rating(8), s.rating(9)), (1020, 980));
        s.rank();
        let page = |from, who| match s.best(from, who) { ToClient::Top { all, mine, list, .. } => (all, mine, list.iter().map(|b| b.name.clone()).collect::<Vec<_>>()), _ => unreachable!() };
        assert_eq!(page(0, 9), (6, 6, ["p1", "p3", "p4", "p2", "p8", "p9"].map(String::from).to_vec()));
        // Any place may be asked for, and who has none is told so.
        assert_eq!((page(4, 7), page(6, 1).2.len(), page(u32::MAX, 1).2.len()), ((6, 0, vec!["p8".into(), "p9".into()]), 0, 0));
    }

    #[test]
    fn files_survive_a_restart_an_interrupted_write_and_the_old_form() {
        let dir = std::env::temp_dir().join(format!("aon-store-{:x}", net::random()));
        std::fs::create_dir(&dir).unwrap();
        let f = dir.join("ratings.bin");
        std::fs::write(&f, encode(&HashMap::from([(7u64, 1234i32), (8, 900)]))).unwrap();
        let mut s = Store::open(Some(f.clone())).unwrap();
        assert_eq!((s.rating(7), s.rating(8), s.players[&7].games), (1234, 900, SETTLED));
        let id = s.register("Ann", [5; 32]).unwrap();
        assert_eq!(s.register("ANN", [6; 32]), Err("That name is taken."));
        let (one, two) = (s.code(), s.code());
        s.spend(s.invite(&one.to_lowercase().replace('0', "o").replace('1', "l").replace('-', " ")).unwrap());
        s.save();
        s.writing.take().unwrap().join().unwrap();
        // Cut off in the middle of the next write.
        std::fs::write(f.with_extension("tmp"), b"AGENA").unwrap();
        let t = Store::open(Some(f.clone())).unwrap();
        assert_eq!((t.seed, &t.players), (s.seed, &s.players));
        assert_eq!(t.account("ann").map(|a| a.0), Some(id));
        // A code works once, also after a restart, and only where it was made.
        assert!(t.invite(&one).is_none() && t.invite(&two).is_some() && Store::open(None).unwrap().invite(&two).is_none());
        let wrong = two[..18].to_string() + if two.ends_with('7') { "8" } else { "7" };
        for w in ["", "0000-0000-0000-0000", &wrong, &two[..18], &format!("{two}0"), &format!("0{two}"), "ÄÄÄÄ-ÄÄÄÄ-ÄÄÄÄ-ÄÄÄÄ"] { assert!(t.invite(w).is_none(), "{w}") }
        // A damaged file is never taken for an empty one, which would then be written over it.
        std::fs::write(&f, &std::fs::read(&f).unwrap()[..30]).unwrap();
        assert!(Store::open(Some(f)).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
