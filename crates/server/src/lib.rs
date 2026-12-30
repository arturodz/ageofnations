//! Match relay: lobbies, matchmaking, and turn ordering. It never simulates the game; it stamps commands with a
//! turn number every 50 ms and forwards them. It waits for nobody, so one bad connection cannot slow a match.
//! The full command log of each match is kept, which is all a player needs to reconnect.
use net::*;
use sim::{command::MAX_IDS, Command, MapKind, Seat, Setup, CIVS, MAP_KINDS};
use std::{
    collections::{hash_map::RandomState, BTreeMap, HashMap},
    hash::BuildHasher,
    io,
    net::{SocketAddr, UdpSocket},
    path::PathBuf,
    time::{Duration, Instant},
};

const TURN: Duration = Duration::from_millis(TURN_MS);
const OFFLINE: Duration = Duration::from_secs(5);
const FORGET: Duration = Duration::from_secs(120);
const ABANDONED: Duration = Duration::from_secs(300);
const FINISHED: Duration = Duration::from_secs(60);
const MAX_ROOMS: usize = 2000;
const MAX_SESSIONS: usize = 20_000;
/// Players from one address, so that no single machine can fill the server.
const MAX_PER_ADDRESS: usize = 500;
/// What a player may add to the match log, in bytes of memory: this much every turn, and this much saved up.
/// Beyond it commands wait. The log is kept for the whole match and sent to everyone.
const LOG_RATE: usize = 400;
const LOG_BURST: usize = 32_000;
/// Packets sent per turn to someone catching up.
const BURST: usize = 8;

struct Session {
    secret: u64,
    session: u64,
    name: String,
    addr: SocketAddr,
    heard: Instant,
    told: Instant,
    req_ack: u32,
    room: Option<String>,
    queue: Option<(Mode, u8, Instant)>,
    error: String,
    // Match progress
    cmd_ack: u32,
    entries: u32,
    turn: u32,
    clock: u32,
    budget: usize,
    winner: Option<u8>,
}

struct Slot { name: String, civ: u8, team: u8, ai: u8, token: Option<u64> }

struct Room {
    map: MapKind,
    pop: u16,
    slots: Vec<Slot>,
    /// Secret and team of each human at the start, for rating the result even if someone left.
    players: Vec<(u64, u8)>,
    host: u64,
    ranked: bool,
    chat: Vec<String>,
    game: Option<Setup>,
    turn: u32,
    log: Vec<(u32, u8, Command)>,
    hashes: BTreeMap<u32, u64>,
    desync: bool,
    active: Instant,
    finished: Option<Instant>,
}

pub struct Server {
    sock: UdpSocket,
    sessions: HashMap<u64, Session>,
    by_secret: HashMap<u64, u64>,
    rooms: HashMap<String, Room>,
    ratings: HashMap<u64, i32>,
    file: Option<PathBuf>,
    /// Turns addresses into cookies.
    key: RandomState,
    /// Lobby snapshots sent.
    seq: u32,
}

impl Server {
    pub fn new(sock: UdpSocket, file: Option<PathBuf>) -> Server {
        let ratings = file.as_ref().and_then(|f| std::fs::read(f).ok()).and_then(|b| decode(&b)).unwrap_or_default();
        Server { sock, sessions: HashMap::new(), by_secret: HashMap::new(), rooms: HashMap::new(), ratings, file, key: RandomState::new(), seq: 0 }
    }

    pub fn run(mut self) -> io::Result<()> {
        let mut buf = [0u8; 2048];
        let mut next = Instant::now() + TURN;
        let mut turns = 0u64;
        loop {
            let now = Instant::now();
            if now >= next {
                // After a long pause, do not replay every missed turn at once.
                next = if now - next > TURN * 10 { now + TURN } else { next + TURN };
                self.turn();
                turns += 1;
                if turns % 20 == 0 { self.matchmake(); self.sweep() }
                continue;
            }
            self.sock.set_read_timeout(Some((next - now).max(Duration::from_micros(200))))?;
            // Errors here are timeouts, or ICMP noise from clients that went away.
            if let Ok((n, from)) = self.sock.recv_from(&mut buf) {
                if let Some(m) = decode::<ToServer>(&buf[..n]) { self.receive(m, from) }
            }
        }
    }

    fn send(&self, to: SocketAddr, m: &ToClient) { let _ = self.sock.send_to(&encode(m), to); }

    fn receive(&mut self, m: ToServer, from: SocketAddr) {
        let now = Instant::now();
        let token = match m {
            ToServer::Hello { version, cookie, secret, session, name } => {
                // Nothing is stored for, and only this is sent to, an address that has not proved it is real.
                let proof = self.key.hash_one(from);
                if cookie != proof { return self.send(from, &ToClient::Challenge { cookie: proof }) }
                if version != VERSION { return self.send(from, &ToClient::Reject("This version of the game does not match the server. Please update.".into())) }
                let token = match self.by_secret.get(&secret) {
                    Some(&t) if self.sessions[&t].session == session => t,
                    Some(&t) => self.restart(t, session),
                    None => {
                        let near = self.sessions.values().filter(|s| s.addr.ip() == from.ip()).count();
                        if self.sessions.len() >= MAX_SESSIONS || near >= MAX_PER_ADDRESS { return self.send(from, &ToClient::Reject("The server is full.".into())) }
                        let t = random().max(1);
                        self.by_secret.insert(secret, t);
                        self.sessions.insert(t, Session {
                            secret, session, name: String::new(), addr: from, heard: now, told: now - TURN * 100, req_ack: 0, room: None, queue: None,
                            error: String::new(), cmd_ack: 0, entries: 0, turn: 0, clock: 0, budget: LOG_BURST, winner: None,
                        });
                        t
                    }
                };
                let s = self.sessions.get_mut(&token).unwrap();
                (s.addr, s.heard) = (from, now);
                s.name = clean(&name, 20);
                if s.name.is_empty() { s.name = "Player".into() }
                return self.send(from, &ToClient::Welcome { token });
            }
            ToServer::Lobby { token, .. } | ToServer::Play { token, .. } | ToServer::Bye { token } => token,
        };
        // Unknown tokens get no answer, so forged packets cannot be bounced off this server.
        let Some(s) = self.sessions.get_mut(&token) else { return };
        // A player's address can change mid-match, but the new one has to prove itself like the first.
        if s.addr != from { return self.send(from, &ToClient::Challenge { cookie: self.key.hash_one(from) }) }
        s.heard = now;
        match m {
            ToServer::Lobby { reqs, .. } => {
                for (seq, r) in reqs.into_iter().take(8) {
                    let s = self.sessions.get_mut(&token).unwrap();
                    if seq <= s.req_ack { continue }
                    s.req_ack = seq;
                    s.error.clear();
                    if let Err(e) = self.lobby(token, r) { self.sessions.get_mut(&token).unwrap().error = e.into() }
                }
                self.tell(token);
            }
            ToServer::Play { entries, turn, cmds, clock, hash, winner, .. } => {
                (s.entries, s.turn, s.clock) = (entries, turn, clock);
                if winner.is_some() { s.winner = winner }
                let Some(room) = s.room.as_ref().and_then(|c| self.rooms.get_mut(c)) else { return };
                if room.game.is_none() { return }
                let Some(seat) = room.slots.iter().position(|x| x.token == Some(token)) else { return };
                let host = room.host == token;
                for (seq, c) in cmds {
                    if seq <= s.cmd_ack { continue }
                    let cost = weigh(&c);
                    if cost.is_some_and(|n| n > s.budget) { break }
                    s.cmd_ack = seq;
                    let Some(cost) = cost else { continue };
                    s.budget -= cost;
                    // Only the host's machine may advise computer players, and only computer players.
                    if let Command::Direct { player, .. } = c {
                        if !host || room.slots.get(player as usize).is_none_or(|x| x.ai == 0) { continue }
                    }
                    room.log.push((room.turn, seat as u8, c));
                }
                if (1..=room.turn).contains(&hash.0) {
                    if *room.hashes.entry(hash.0).or_insert(hash.1) != hash.1 && !room.desync {
                        room.desync = true;
                        eprintln!("desync at turn {} with seed {:?}", hash.0, room.game.as_ref().map(|g| g.seed));
                    }
                    while room.hashes.len() > 64 { room.hashes.pop_first(); }
                }
            }
            ToServer::Bye { .. } => {
                s.heard = now - OFFLINE;
                s.queue = None;
                if s.room.as_ref().is_some_and(|c| self.rooms.get(c).is_some_and(|r| r.game.is_none())) { self.leave(token) }
            }
            ToServer::Hello { .. } => {}
        }
    }

    /// The player's program was started again. A new token keeps packets of the old one, still on their way, out of the new numbering.
    fn restart(&mut self, old: u64, session: u64) -> u64 {
        let token = random().max(1);
        let mut s = self.sessions.remove(&old).unwrap();
        (s.session, s.req_ack, s.cmd_ack, s.entries, s.turn, s.winner) = (session, 0, 0, 0, 0, None);
        if let Some(room) = s.room.as_ref().and_then(|c| self.rooms.get_mut(c)) {
            for x in room.slots.iter_mut().filter(|x| x.token == Some(old)) { x.token = Some(token) }
            if room.host == old { room.host = token }
        }
        self.by_secret.insert(s.secret, token);
        self.sessions.insert(token, s);
        token
    }

    fn lobby(&mut self, token: u64, r: LobbyReq) -> Result<(), &'static str> {
        let s = &self.sessions[&token];
        let (name, code) = (s.name.clone(), s.room.clone());
        let new_slot = |civ: u8, team: u8| Slot { name: name.clone(), civ: civ.min(CIVS.len() as u8 - 1), team, ai: 0, token: Some(token) };
        match r {
            LobbyReq::Create { map, pop } => {
                self.leave(token);
                if self.rooms.len() >= MAX_ROOMS { return Err("The server is full.") }
                let mut room = Room::new(map, pop, token);
                room.slots.push(new_slot((random() % 8) as u8, 0));
                let code = self.new_code();
                self.rooms.insert(code.clone(), room);
                self.sessions.get_mut(&token).unwrap().room = Some(code);
                return Ok(());
            }
            LobbyReq::Join(c) => {
                let c = c.trim().to_uppercase();
                let room = self.rooms.get(&c).ok_or("No game has that code.")?;
                if room.game.is_some() { return Err("That game has already started.") }
                if code.as_ref() == Some(&c) { return Ok(()) }
                if room.slots.len() >= MAX_SEATS { return Err("That game is full.") }
                self.leave(token);
                let room = self.rooms.get_mut(&c).ok_or("No game has that code.")?;
                let team = (0..8).find(|t| room.slots.iter().all(|s| s.team != *t)).unwrap_or(0);
                room.slots.push(new_slot((random() % 8) as u8, team));
                self.sessions.get_mut(&token).unwrap().room = Some(c);
                return Ok(());
            }
            LobbyReq::Quick { mode, civ } => {
                self.leave(token);
                self.sessions.get_mut(&token).unwrap().queue = Some((mode, civ, Instant::now()));
                return Ok(());
            }
            LobbyReq::Leave => { self.leave(token); return Ok(()) }
            _ => {}
        }
        let room = code.and_then(|c| self.rooms.get_mut(&c)).ok_or("You are not in a game.")?;
        let me = room.slots.iter().position(|s| s.token == Some(token)).ok_or("You are not in a game.")?;
        if let LobbyReq::Chat(t) = r {
            let t = clean(&t, 120);
            if !t.is_empty() { room.chat.push(format!("{name}: {t}")) }
            if room.chat.len() > 5 { room.chat.remove(0); }
            return Ok(());
        }
        if room.game.is_some() { return Err("The game has already started.") }
        let civs = CIVS.len() as u8;
        let host = room.host == token;
        match r {
            LobbyReq::Civ(c) if c < civs => room.slots[me].civ = c,
            LobbyReq::Team(t) if (t as usize) < MAX_SEATS => room.slots[me].team = t,
            _ if !host => return Err("Only the host can do that."),
            LobbyReq::AddAi { level } => {
                if room.slots.len() >= MAX_SEATS { return Err("The game is full.") }
                let team = (0..8).find(|t| room.slots.iter().all(|s| s.team != *t)).unwrap_or(1);
                let level = level.clamp(1, 3);
                room.slots.push(Slot { name: ["Easy", "Standard", "Hard"][level as usize - 1].to_string() + " computer", civ: (random() % 8) as u8, team, ai: level, token: None });
            }
            LobbyReq::RemoveSeat(i) if (i as usize) < room.slots.len() && i as usize != me => {
                let gone = room.slots.remove(i as usize);
                if let Some(s) = gone.token.and_then(|t| self.sessions.get_mut(&t)) { s.room = None; s.error = "The host removed you from the game.".into() }
            }
            LobbyReq::SeatCiv { seat, civ } if civ < civs => if let Some(s) = room.slots.get_mut(seat as usize).filter(|s| s.ai > 0) { s.civ = civ },
            LobbyReq::SeatTeam { seat, team } if (team as usize) < MAX_SEATS => if let Some(s) = room.slots.get_mut(seat as usize) { s.team = team },
            LobbyReq::Rules { map, pop } => (room.map, room.pop) = (map, pop.clamp(50, sim::MAX_POP as u16)),
            LobbyReq::Start => {
                if room.slots.iter().all(|s| s.team == room.slots[0].team) { return Err("Put players on at least two teams.") }
                room.start();
                for t in room.slots.iter().filter_map(|s| s.token) { if let Some(s) = self.sessions.get_mut(&t) { s.begin() } }
            }
            _ => return Err("That is not possible."),
        }
        Ok(())
    }

    fn new_code(&self) -> String {
        const LETTERS: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
        loop {
            let mut r = random();
            let c: String = (0..5).map(|_| { let l = LETTERS[(r % 32) as usize] as char; r /= 32; l }).collect();
            if !self.rooms.contains_key(&c) { return c }
        }
    }

    fn leave(&mut self, token: u64) {
        let Some(s) = self.sessions.get_mut(&token) else { return };
        s.queue = None;
        let Some(code) = s.room.take() else { return };
        let Some(room) = self.rooms.get_mut(&code) else { return };
        if room.game.is_some() {
            // Walking out of a running match is a resignation.
            if let Some(i) = room.slots.iter().position(|x| x.token == Some(token)) {
                room.log.push((room.turn, i as u8, Command::Resign));
                room.slots[i].token = None;
            }
        } else {
            room.slots.retain(|x| x.token != Some(token));
        }
        match room.slots.iter().find_map(|x| x.token) {
            Some(t) => if room.host == token { room.host = t },
            None => { self.rooms.remove(&code); }
        }
    }

    /// Closes the current turn in every match and sends everyone what they are missing.
    fn turn(&mut self) {
        let now = Instant::now();
        for room in self.rooms.values_mut() {
            if room.game.is_none() { continue }
            room.turn += 1;
            let mut online = 0u8;
            for (i, s) in room.slots.iter().enumerate() {
                if s.ai > 0 || s.token.and_then(|t| self.sessions.get(&t)).is_some_and(|s| s.heard.elapsed() < OFFLINE) { online |= 1 << i }
                if s.token.is_some() && online >> i & 1 == 1 { room.active = now }
            }
            for t in room.slots.iter().filter_map(|s| s.token) {
                let Some(s) = self.sessions.get_mut(&t) else { continue };
                s.budget = (s.budget + LOG_RATE).min(LOG_BURST);
                if s.heard.elapsed() > OFFLINE { continue }
                let mut from = s.entries.min(room.log.len() as u32);
                for _ in 0..BURST {
                    let (m, next) = room.turns(from, s, online);
                    let _ = self.sock.send_to(&encode(&m), s.addr);
                    from = next;
                    if from as usize >= room.log.len() { break }
                }
            }
        }
        // Lobby views are complete snapshots, so repeating them twice a second is all the reliability they need.
        let stale: Vec<u64> = self.sessions.iter().filter(|(_, s)| s.told.elapsed() > TURN * 10 && s.heard.elapsed() < OFFLINE).map(|(t, _)| *t).collect();
        for t in stale { self.tell(t) }
    }

    fn tell(&mut self, token: u64) {
        self.seq += 1;
        let s = &self.sessions[&token];
        let room = s.room.as_ref().and_then(|c| Some((c, self.rooms.get(c)?))).map(|(code, r)| RoomView {
            code: code.clone(), map: r.map, pop: r.pop, ranked: r.ranked, host: r.host == token, chat: r.chat.clone(), game: r.game.clone(),
            me: r.slots.iter().position(|x| x.token == Some(token)).unwrap_or(0) as u8,
            seats: r.slots.iter().map(|x| SeatView {
                name: x.name.clone(), civ: x.civ, team: x.team, ai: x.ai,
                online: x.ai > 0 || x.token.and_then(|t| self.sessions.get(&t)).is_some_and(|s| s.heard.elapsed() < OFFLINE),
            }).collect(),
        });
        let mut m = ToClient::Lobby {
            seq: self.seq, ack: s.req_ack, rating: self.ratings.get(&s.secret).copied().unwrap_or(1000),
            waiting: s.queue.map_or(0, |q| q.2.elapsed().as_secs().min(9998) as u16 + 1), room, error: s.error.clone(),
        };
        // Old chat gives way: in some scripts five long lines would not fit in a packet.
        while encode(&m).len() > PACKET {
            let ToClient::Lobby { room: Some(RoomView { chat, .. }), .. } = &mut m else { break };
            if chat.is_empty() { break }
            chat.remove(0);
        }
        self.send(s.addr, &m);
        self.sessions.get_mut(&token).unwrap().told = Instant::now();
    }

    /// Pairs waiting players by rating; the acceptable gap widens the longer someone waits.
    fn matchmake(&mut self) {
        for (mode, need) in [(Mode::Duel, 2), (Mode::Teams, 4)] {
            loop {
                let mut q: Vec<(i32, u64, u8, u64)> = self.sessions.iter()
                    .filter(|(_, s)| s.heard.elapsed() < OFFLINE)
                    .filter_map(|(t, s)| s.queue.filter(|q| q.0 == mode).map(|q| (self.ratings.get(&s.secret).copied().unwrap_or(1000), *t, q.1, q.2.elapsed().as_secs())))
                    .collect();
                q.sort_unstable();
                let Some(g) = q.windows(need).find(|w| (w[need - 1].0 - w[0].0) as u64 <= 100 + 15 * w.iter().map(|p| p.3).max().unwrap_or(0)) else { break };
                let g = g.to_vec();
                let mut room = Room::new(MAP_KINDS[random() as usize % 3], 200, g[0].1);
                room.ranked = true;
                for (i, p) in g.iter().enumerate() {
                    // Strongest and weakest play together.
                    let team = if need == 2 { i as u8 } else { (i == 1 || i == 2) as u8 };
                    let civ = if p.2 as usize >= CIVS.len() { (random() % 8) as u8 } else { p.2 };
                    room.slots.push(Slot { name: self.sessions[&p.1].name.clone(), civ, team, ai: 0, token: Some(p.1) });
                }
                room.start();
                room.players = room.slots.iter().filter_map(|s| s.token).map(|t| self.sessions[&t].secret).zip(room.slots.iter().map(|s| s.team)).collect();
                let code = self.new_code();
                for p in &g {
                    let s = self.sessions.get_mut(&p.1).unwrap();
                    s.queue = None;
                    s.room = Some(code.clone());
                    s.begin();
                }
                self.rooms.insert(code, room);
                for p in g { self.tell(p.1) }
            }
        }
    }

    /// Settles finished matches and forgets what nobody needs.
    fn sweep(&mut self) {
        let mut changed = false;
        for room in self.rooms.values_mut().filter(|r| r.game.is_some() && r.finished.is_none()) {
            // Everyone still here has to agree on the winner.
            let votes: Vec<Option<u8>> = room.slots.iter().filter_map(|s| s.token).filter_map(|t| self.sessions.get(&t)).filter(|s| s.heard.elapsed() < OFFLINE).map(|s| s.winner).collect();
            let Some(&Some(win)) = votes.first() else { continue };
            if votes.iter().any(|v| *v != Some(win)) { continue }
            room.finished = Some(Instant::now());
            if !room.ranked || room.desync { continue }
            let mean = |won: bool, r: &HashMap<u64, i32>| {
                let v: Vec<i32> = room.players.iter().filter(|p| (p.1 == win) == won).map(|p| r.get(&p.0).copied().unwrap_or(1000)).collect();
                v.iter().sum::<i32>() as f64 / v.len().max(1) as f64
            };
            let (w, l) = (mean(true, &self.ratings), mean(false, &self.ratings));
            let gain = (32.0 * (1.0 - 1.0 / (1.0 + 10f64.powf((l - w) / 400.0)))).round() as i32;
            for (secret, team) in &room.players { *self.ratings.entry(*secret).or_insert(1000) += if *team == win { gain } else { -gain } }
            changed = true;
        }
        if changed { self.save() }
        let dead: Vec<String> = self.rooms.iter()
            .filter(|(_, r)| r.finished.is_some_and(|f| f.elapsed() > FINISHED) || (r.game.is_some() && r.active.elapsed() > ABANDONED))
            .map(|(c, _)| c.clone()).collect();
        for c in dead {
            self.rooms.remove(&c);
            for s in self.sessions.values_mut() { if s.room.as_ref() == Some(&c) { s.room = None } }
        }
        let gone: Vec<u64> = self.sessions.iter().filter(|(_, s)| {
            let playing = s.room.as_ref().and_then(|c| self.rooms.get(c)).is_some_and(|r| r.game.is_some());
            s.heard.elapsed() > FORGET && !playing
        }).map(|(t, _)| *t).collect();
        for t in gone {
            self.leave(t);
            if let Some(s) = self.sessions.remove(&t) { self.by_secret.remove(&s.secret); }
        }
    }

    fn save(&self) {
        let Some(f) = &self.file else { return };
        // Write beside and swap, so a crash cannot leave half a file.
        let tmp = f.with_extension("tmp");
        if let Err(e) = std::fs::write(&tmp, encode(&self.ratings)).and_then(|_| std::fs::rename(&tmp, f)) { eprintln!("could not save ratings: {e}") }
    }
}

impl Session {
    fn begin(&mut self) { (self.entries, self.turn, self.winner) = (0, 0, None) }
}

impl Room {
    fn new(map: MapKind, pop: u16, host: u64) -> Room {
        Room {
            map, pop: pop.clamp(50, sim::MAX_POP as u16), slots: vec![], players: vec![], host, ranked: false, chat: vec![], game: None, turn: 0, log: vec![],
            hashes: BTreeMap::new(), desync: false, active: Instant::now(), finished: None,
        }
    }

    fn start(&mut self) {
        // Teams are renumbered without gaps, because each one costs the simulation a fog map.
        let mut teams: Vec<u8> = self.slots.iter().map(|s| s.team).collect();
        teams.sort_unstable();
        teams.dedup();
        self.game = Some(Setup {
            map: self.map, seed: random() >> 1, pop: self.pop,
            seats: self.slots.iter().map(|s| Seat { civ: s.civ, team: teams.iter().position(|t| *t == s.team).unwrap() as u8, ai: s.ai }).collect(),
        });
        self.active = Instant::now();
    }

    /// One packet of the log from entry `from`, and where the next one starts.
    fn turns(&self, from: u32, s: &Session, online: u8) -> (ToClient, u32) {
        let mut size = 40;
        let mut entries = vec![];
        for e in &self.log[from as usize..] {
            size += encode(e).len();
            if size > PACKET && !entries.is_empty() { break }
            entries.push(e.clone());
        }
        let next = from + entries.len() as u32;
        // Cut short: only turns before the first missing entry are known to be complete.
        let turn = self.log.get(next as usize).map_or(self.turn, |e| e.0);
        (ToClient::Turns { first: from, entries, upto: next, turn, ack: s.cmd_ack, clock: s.clock, online, desync: self.desync }, next)
    }
}

/// Memory a command takes in the log, or None if no honest game would send it.
fn weigh(c: &Command) -> Option<usize> {
    let on = |x: i32, y: i32| (-1024..1024).contains(&x) && (-1024..1024).contains(&y);
    let ids = match c {
        Command::Order { ids, .. } | Command::Delete { ids } => ids,
        // Far enough off the map, tile arithmetic would wrap around and stop everyone's game.
        Command::Place { ids, x, y, .. } if on(*x, *y) => ids,
        Command::WallLine { ids, from, to, .. } if on(from.0, from.1) && on(to.0, to.1) => ids,
        Command::Place { .. } | Command::WallLine { .. } => return None,
        _ => return Some(std::mem::size_of::<(u32, u8, Command)>()),
    };
    (ids.len() <= MAX_IDS).then(|| std::mem::size_of::<(u32, u8, Command)>() + ids.len() * 4)
}

fn clean(s: &str, max: usize) -> String { s.chars().filter(|c| !c.is_control()).take(max).collect::<String>().trim().to_string() }

#[cfg(test)]
mod tests {
    use super::*;
    use sim::{Act, Kind, Rng, World, ALL};

    /// Every player's machine runs what the server lets through, so one bad command would end the match for all.
    #[test]
    fn no_relayed_command_can_crash_a_game() {
        for seed in 1..=6 {
            let mut w = World::new(&Setup { map: MAP_KINDS[seed as usize % 3], seed, pop: 200, seats: (0..4).map(|i| Seat { civ: i, team: i % 2, ai: i / 2 }).collect() });
            let mut r = Rng::new(seed);
            for p in &mut w.players { p.res = [100_000; 4]; p.age = 3 }
            for _ in 0..4000 {
                let near: Vec<(u32, i32, i32)> = w.iter().map(|e| (e.id, e.x / 1024, e.y / 1024)).collect();
                let any = |r: &mut Rng| match r.below(6) { 0 => i32::MAX, 1 => i32::MIN, 2 => -1, 3 => r.below(2000) - 1000, _ => r.below(200) };
                let mut cmds = vec![];
                for _ in 0..3 {
                    let (id, x, y) = near[r.below(near.len() as i32) as usize];
                    let ids: Vec<u32> = (0..r.below(12)).map(|_| near[r.below(near.len() as i32) as usize].0).collect();
                    let kind: Kind = ALL[r.below(ALL.len() as i32) as usize];
                    let at = if r.below(2) == 0 { (x + r.range(-6, 6), y + r.range(-6, 6)) } else { (any(&mut r), any(&mut r)) };
                    let byte = if r.below(2) == 0 { r.below(8) } else { r.below(256) } as u8;
                    let queued = r.below(2) == 0;
                    let c = match r.below(16) {
                        0..=3 => Command::Order { ids, queued, act: match r.below(6) {
                            0 => Act::Move { x: at.0.saturating_mul(1024), y: at.1.saturating_mul(1024), fx: any(&mut r), fy: any(&mut r), attack: queued, width: any(&mut r) },
                            1 => Act::Target(id), 2 => Act::Gather(any(&mut r) as u32), 3 => Act::Stop, 4 => Act::Hold, _ => Act::Capture(queued),
                        } },
                        4 | 5 => Command::Place { ids, kind, x: at.0, y: at.1, queued },
                        6 => Command::WallLine { ids, kind: Kind::Wall, from: at, to: (any(&mut r), any(&mut r)), queued },
                        7 => Command::Train { at: id, kind, n: byte },
                        8 => Command::Research { at: id, tech: byte },
                        9 => Command::DeepMine { at: id },
                        10 => Command::Cancel { at: id, slot: byte },
                        11 => Command::Rally { at: id, x: at.0, y: at.1 },
                        12 => if r.below(20) == 0 { Command::Delete { ids: vec![id] } } else { Command::Ask(byte) },
                        13 => if queued { Command::Buy(byte) } else { Command::Sell(byte) },
                        14 => Command::Tribute { to: byte, res: byte, amount: any(&mut r) as u16 },
                        _ => Command::Direct { player: 2 + byte % 2, plan: sim::Directive { economy: byte, navy: byte, siege: byte, aggression: byte, focus: byte, ..Default::default() } },
                    };
                    if weigh(&c).is_some() { cmds.push((r.below(8) as u8, c)) }
                }
                w.step(&cmds);
            }
        }
    }
}
