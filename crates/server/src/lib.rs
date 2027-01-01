//! Match relay: lobbies, matchmaking, and turn ordering. It never simulates the game; it stamps commands with a
//! turn number every 50 ms and forwards them. It waits for nobody, so one bad connection cannot slow a match.
//! The full command log of each match is kept, which is all a player needs to reconnect.
mod store;

use net::{account::Key, *};
use sim::{Command, MapKind, Rules, Seat, Setup, Size, CIVS};
use std::{
    collections::{hash_map::RandomState, BTreeMap, HashMap},
    hash::{BuildHasher, Hash},
    io,
    net::{IpAddr, Ipv6Addr, SocketAddr, UdpSocket},
    path::PathBuf,
    time::{Duration, Instant},
};

/// A people for whoever has not chosen one.
fn draw_lot() -> u8 { (random() % CIVS.len() as u64) as u8 }

/// One of the maps that the fewest players have struck out.
fn draw_map(bans: &[u16], lot: u64) -> MapKind {
    let against = |i: usize| bans.iter().filter(|b| **b >> i & 1 == 1).count();
    let least = (0..POOL.len()).map(against).min().unwrap();
    let left: Vec<usize> = (0..POOL.len()).filter(|i| against(*i) == least).collect();
    POOL[left[lot as usize % left.len()]]
}

const TURN: Duration = Duration::from_millis(TURN_MS);
const SLOWER: &str = "Too many tries. Wait a minute, then try again.";
const OFFLINE: Duration = Duration::from_secs(5);
const FORGET: Duration = Duration::from_secs(120);
const ABANDONED: Duration = Duration::from_secs(300);
/// How long a finished match stays, for talk and a rematch; those who watch it late see its end as well.
const FINISHED: Duration = Duration::from_secs(120);
/// How far behind a match those who watch it are, in turns. They see everything, and this is what makes it useless to a player.
const BEHIND: u32 = 3600;
/// Who may watch: in one match, from one home, and on the whole server. Each one costs as much traffic as a player.
const MAX_WATCHERS: usize = 20;
const MAX_WATCHERS_PER_HOME: usize = 8;
const MAX_WATCHING: usize = 200;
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
/// Chat and signals: one line per this long, with a few saved up.
const TALK_EVERY: Duration = Duration::from_secs(1);
const TALK_BURST: u32 = 5;
/// A signal older than this no longer means anything.
const SIGNAL: Duration = Duration::from_secs(5);
/// Pauses each player has in a match, how long one lasts at most, when others may end it, and the warning before play goes on.
const PAUSES: u8 = 3;
const LONGEST_PAUSE: Duration = Duration::from_secs(180);
const PAUSER_ONLY: Duration = Duration::from_secs(5);
const COUNTDOWN: Duration = Duration::from_secs(3);
/// How long a new match stands still, so that slow machines have loaded it before anything happens.
const LEAD_IN: Duration = Duration::from_secs(6);

/// How long what the server gave to sign stays good.
const FRESH: Duration = Duration::from_secs(60);
const MAX_ENTERING: usize = 10_000;

/// Lets each of its keys do something so often and no more.
struct Meter<K> { every: Duration, burst: u32, paid: HashMap<K, Instant> }
impl<K: Hash + Eq> Meter<K> {
    fn new(every: Duration, burst: u32) -> Meter<K> { Meter { every, burst, paid: HashMap::new() } }
    fn open(&self, k: &K) -> bool { self.paid.get(k).is_none_or(|t| *t + self.every <= Instant::now() + self.every * self.burst) }
    fn take(&mut self, k: K) -> bool {
        let now = Instant::now();
        if !self.open(&k) { return false }
        if self.paid.len() >= 50_000 && !self.paid.contains_key(&k) {
            self.paid.retain(|_, t| *t > now);
            if self.paid.len() >= 50_000 { return false }
        }
        let t = self.paid.entry(k).or_insert(now);
        *t = (*t).max(now) + self.every;
        true
    }
}
/// The network someone is in: a home with IPv6 has more addresses than anyone could count.
fn home(a: SocketAddr) -> IpAddr {
    match a.ip().to_canonical() { IpAddr::V6(v) => IpAddr::V6(Ipv6Addr::from(u128::from(v) >> 64 << 64)), v => v }
}

/// Someone about to log in.
struct Entering { nonce: Key, since: Instant, refused: Option<String> }

/// Everything about getting in on a server with accounts.
struct Gate {
    /// How players reach this server. A login meant for another address is refused; with none given, any will do.
    known_as: Vec<String>,
    door: Door,
    entering: HashMap<SocketAddr, Entering>,
    asked: Meter<IpAddr>,
    failed: Meter<IpAddr>,
    failed_name: Meter<String>,
    made: Meter<IpAddr>,
    /// Where each account was last let in from: strangers guessing at a name cannot lock its owner out.
    last: HashMap<u64, IpAddr>,
    /// Tokens of sessions that another computer took over, and since when.
    ousted: HashMap<u64, (SocketAddr, Instant)>,
}

struct Session {
    /// The secret of the player's program, or on a server with accounts the number of the account.
    who: u64,
    session: u64,
    name: String,
    addr: SocketAddr,
    heard: Instant,
    told: Instant,
    req_ack: u32,
    room: Option<String>,
    queue: Option<(Mode, u8, u16, Instant)>,
    error: String,
    /// When everything this player said is paid for.
    talk: Instant,
    // Match progress
    cmd_ack: u32,
    entries: u32,
    turn: u32,
    clock: u32,
    ping: u16,
    budget: usize,
    winner: Option<u8>,
}

struct Slot { name: String, civ: u8, team: u8, ai: u8, boost: u8, token: Option<u64>, again: bool }

struct Halt { seat: u8, since: Instant, resume: Option<Instant> }

struct Room {
    map: MapKind,
    size: Size,
    pop: u16,
    rules: Rules,
    slots: Vec<Slot>,
    /// Who each human is, with team and name, for rating the result even if someone left.
    players: Vec<(u64, u8, String)>,
    host: u64,
    ranked: bool,
    /// When and by which team each line was said.
    chat: Vec<(Instant, u8, Line)>,
    said: u32,
    game: Option<Setup>,
    turn: u32,
    pause: Option<Halt>,
    /// Pauses used, by seat.
    pauses: [u8; MAX_SEATS],
    log: Vec<(u32, u8, Command)>,
    hashes: BTreeMap<u32, u64>,
    desync: bool,
    active: Instant,
    finished: Option<Instant>,
    watchers: Vec<u64>,
}

pub struct Server {
    sock: UdpSocket,
    sessions: HashMap<u64, Session>,
    by_who: HashMap<u64, u64>,
    rooms: HashMap<String, Room>,
    store: store::Store,
    /// Ranked matches far enough on to be watched.
    running: Vec<Running>,
    gate: Option<Gate>,
    /// What the list of servers shows.
    name: String,
    online: u16,
    infos: Meter<IpAddr>,
    /// Turns addresses into cookies.
    key: RandomState,
    /// Lobby snapshots sent.
    seq: u32,
    pub longest_pause: Duration,
    pub lead_in: Duration,
    pub behind: u32,
}

/// New invite codes for the server that keeps this file, which may be running: nothing is written.
pub fn codes(file: PathBuf, n: usize) -> io::Result<Vec<String>> {
    if !file.exists() { return Err(io::Error::new(io::ErrorKind::NotFound, format!("there is no {}; start the server once before making codes", file.display()))) }
    let store = store::Store::open(Some(file))?;
    if store.changed { return Err(io::Error::new(io::ErrorKind::InvalidData, "this file is from an older version; start the server once before making codes")) }
    Ok((0..n).map(|_| store.code()).collect())
}

impl Server {
    /// Fails if there is a file that cannot be read: starting without it would write over everyone's ratings.
    pub fn new(sock: UdpSocket, file: Option<PathBuf>) -> io::Result<Server> {
        let store = store::Store::open(file)?;
        Ok(Server { sock, sessions: HashMap::new(), by_who: HashMap::new(), rooms: HashMap::new(), store, running: vec![], gate: None, name: String::new(), online: 0, infos: Meter::new(Duration::from_millis(100), 50), key: RandomState::new(), seq: 0, longest_pause: LONGEST_PAUSE, lead_in: LEAD_IN, behind: BEHIND })
    }
    pub fn named(mut self, name: &str) -> Server { self.name = clean(name, 24); self }
    /// Only people with an account get in, and with `invited` making one takes a code. `known_as`: see `Gate`.
    pub fn with_accounts(mut self, known_as: Vec<String>, invited: bool) -> Server {
        let s = Duration::from_secs;
        self.gate = Some(Gate { known_as, door: if invited { Door::Invited } else { Door::Accounts }, entering: HashMap::new(), asked: Meter::new(s(1), 60), failed: Meter::new(s(6), 10), failed_name: Meter::new(s(30), 30), made: Meter::new(s(600), 10), last: HashMap::new(), ousted: HashMap::new() });
        self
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
                if let Some(m) = decode::<ToServer>(&buf[..n]) { self.receive(m, from, n) }
            }
        }
    }

    fn send(&self, to: SocketAddr, m: &ToClient) { let _ = self.sock.send_to(&encode(m), to); }

    fn door(&self) -> Door { self.gate.as_ref().map_or(Door::Open, |g| g.door) }
    fn refuse(&self, to: SocketAddr, why: &str, nonce: Option<Key>) { self.send(to, &ToClient::Login { why: why.into(), door: self.door(), nonce }) }

    fn receive(&mut self, m: ToServer, from: SocketAddr, size: usize) {
        let now = Instant::now();
        let token = match m {
            ToServer::Hello { version, cookie, secret, session, name } => {
                // Nothing is stored for, and only this is sent to, an address that has not proved it is real.
                let proof = self.key.hash_one(from);
                if cookie != proof { return self.send(from, &ToClient::Challenge { cookie: proof }) }
                if version != VERSION { return self.send(from, &ToClient::Reject("This version of the game does not match the server. Please update.".into())) }
                if self.gate.is_some() { return self.refuse(from, "", None) }
                return self.admit(secret, session, &name, from);
            }
            ToServer::Info { nonce } => {
                if size < INFO || !self.infos.take(home(from)) { return }
                let m = encode(&ToClient::Info { nonce, version: VERSION, name: self.name.clone(), players: self.online, door: self.door() });
                debug_assert!(m.len() <= INFO);
                let _ = self.sock.send_to(&m, from);
                return;
            }
            ToServer::Salt { version, cookie, name } => {
                if cookie != self.key.hash_one(from) || version != VERSION { return }
                let Some(g) = &mut self.gate else { return };
                if g.entering.get(&from).is_none_or(|e| e.refused.is_some() || e.since.elapsed() > FRESH) {
                    if !g.asked.take(home(from)) { return self.refuse(from, SLOWER, None) }
                    if g.entering.len() >= MAX_ENTERING { g.entering.retain(|_, e| e.since.elapsed() < FRESH) }
                    if g.entering.len() >= MAX_ENTERING { return }
                    g.entering.insert(from, Entering { nonce: account::secure(), since: now, refused: None });
                }
                let nonce = g.entering[&from].nonce;
                return self.send(from, &ToClient::Salt { salt: account::salt(&self.store.seed, &name), nonce });
            }
            ToServer::Enter { cookie, session, name, address, nonce, new, invite, sig } => {
                if cookie != self.key.hash_one(from) { return }
                return self.enter(from, session, &name, &address, nonce, new, &invite, &sig);
            }
            ToServer::Lobby { token, .. } | ToServer::Play { token, .. } | ToServer::Bye { token } | ToServer::Top { token, .. } | ToServer::Matches { token } => token,
        };
        // Unknown tokens get no answer, so forged packets cannot be bounced off this server.
        let Some(s) = self.sessions.get_mut(&token) else {
            // Told for as long as they ask, because one answer may get lost, and then they would log in again.
            if self.gate.as_ref().is_some_and(|g| g.ousted.get(&token).is_some_and(|o| o.0 == from)) { self.refuse(from, "Your account is now used on another computer.", None) }
            return;
        };
        // A player's address can change mid-match, but the new one has to prove itself like the first.
        if s.addr != from { return self.send(from, &ToClient::Challenge { cookie: self.key.hash_one(from) }) }
        s.heard = now;
        match m {
            ToServer::Lobby { reqs, clock, ping, .. } => {
                (s.clock, s.ping) = (clock, ping.min(9999));
                for (seq, r) in reqs.into_iter().take(8) {
                    let s = self.sessions.get_mut(&token).unwrap();
                    if seq <= s.req_ack { continue }
                    s.req_ack = seq;
                    s.error.clear();
                    if let Err(e) = self.lobby(token, r) { self.sessions.get_mut(&token).unwrap().error = e.into() }
                }
                self.tell(token);
            }
            ToServer::Play { entries, turn, cmds, clock, ping, hash, winner, .. } => {
                (s.entries, s.turn, s.clock, s.ping) = (entries, turn, clock, ping.min(9999));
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
                    if c == Command::Resign { room.pauses[seat] = PAUSES }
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
            ToServer::Top { from: place, .. } => { let who = s.who; self.send(from, &self.store.best(place, who)) }
            ToServer::Matches { .. } => self.send(from, &ToClient::Matches(self.running.clone())),
            ToServer::Hello { .. } | ToServer::Info { .. } | ToServer::Salt { .. } | ToServer::Enter { .. } => {}
        }
    }

    /// Lets someone in whose address and identity are certain.
    fn admit(&mut self, who: u64, session: u64, name: &str, from: SocketAddr) {
        let now = Instant::now();
        let token = match self.by_who.get(&who) {
            Some(&t) if self.sessions[&t].session == session => t,
            Some(&t) => {
                // Or two computers would take the account from each other for ever.
                if let (Some(g), true) = (&mut self.gate, self.sessions[&t].addr != from) { g.ousted.insert(t, (self.sessions[&t].addr, now)); }
                self.restart(t, session)
            }
            None => {
                let near = self.sessions.values().filter(|s| s.addr.ip() == from.ip()).count();
                if self.sessions.len() >= MAX_SESSIONS || near >= MAX_PER_ADDRESS { return self.send(from, &ToClient::Reject("The server is full.".into())) }
                let t = random().max(1);
                self.by_who.insert(who, t);
                self.sessions.insert(t, Session {
                    who, session, name: String::new(), addr: from, heard: now, told: now - TURN * 100, req_ack: 0, room: None, queue: None,
                    error: String::new(), talk: now, cmd_ack: 0, entries: 0, turn: 0, clock: 0, ping: 0, budget: LOG_BURST, winner: None,
                });
                t
            }
        };
        let s = self.sessions.get_mut(&token).unwrap();
        (s.addr, s.heard) = (from, now);
        s.name = clean(name, 20);
        if s.name.is_empty() { s.name = "Player".into() }
        self.send(from, &ToClient::Welcome { token });
    }

    #[allow(clippy::too_many_arguments)]
    fn enter(&mut self, from: SocketAddr, session: u64, name: &str, address: &str, nonce: Key, new: Option<Key>, invite: &str, sig: &[u8]) {
        let Some(g) = &mut self.gate else { return };
        let Some(e) = g.entering.get(&from).filter(|e| e.nonce == nonce && e.since.elapsed() < FRESH) else {
            // Already in, but the welcome was lost on the way.
            let token = self.store.account(name).and_then(|a| self.by_who.get(&a.0)).filter(|t| self.sessions.get(t).is_some_and(|s| s.addr == from && s.session == session));
            if let Some(&token) = token { self.send(from, &ToClient::Welcome { token }) }
            return;
        };
        if let Some(why) = e.refused.clone() { return self.refuse(from, &why, Some(nonce)) }
        let near = home(from);
        let known = self.store.account(name).map(|(id, p)| (id, p.key));
        let friend = known.is_some_and(|k| g.last.get(&k.0) == Some(&near));
        let same = name.to_lowercase();
        let mut try_it = || -> Result<u64, String> {
            if !g.known_as.is_empty() && !g.known_as.iter().any(|a| a == address) { return Err(format!("This server is called {}. Use that address.", g.known_as[0])) }
            if !g.failed.open(&near) || (!friend && !g.failed_name.open(&same)) { return Err(SLOWER.into()) }
            let key = if let Some(k) = new { Some(k) } else { known.and_then(|k| k.1) };
            if !key.is_some_and(|k| account::signed(&k, sig, &nonce, session, name, address, &new)) {
                g.failed.take(near);
                if account::same(name).is_some() { g.failed_name.take(same.clone()); }
                return Err("Wrong name or password.".into());
            }
            match (new, known) {
                (Some(k), _) => {
                    // Counts also when the name is taken, or a program could try out every name.
                    if !g.made.take(near) { return Err("Too many new accounts from your address. Try again later.".into()) }
                    if g.door != Door::Invited { return Ok(self.store.register(name, k)?) }
                    if invite.is_empty() { return Err("You need an invite code to make an account here.".into()) }
                    let invite = self.store.invite(invite).ok_or("That invite code is wrong or already used.")?;
                    let id = self.store.register(name, k)?;
                    self.store.spend(invite);
                    Ok(id)
                }
                (None, Some((id, _))) => Ok(id),
                _ => Err("Wrong name or password.".into()),
            }
        };
        match try_it() {
            Ok(id) => {
                g.entering.remove(&from);
                g.last.insert(id, near);
                let name = self.store.players[&id].name.clone();
                self.admit(id, session, &name, from);
            }
            Err(why) => {
                // Kept, so that the answer can be repeated if it gets lost.
                if let Some(e) = g.entering.get_mut(&from) { e.refused = Some(why.clone()) }
                self.refuse(from, &why, Some(nonce));
            }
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
            for w in room.watchers.iter_mut().filter(|w| **w == old) { *w = token }
        }
        self.by_who.insert(s.who, token);
        self.sessions.insert(token, s);
        token
    }

    fn lobby(&mut self, token: u64, r: LobbyReq) -> Result<(), &'static str> {
        let s = &self.sessions[&token];
        let (name, code) = (s.name.clone(), s.room.clone());
        let new_slot = |civ: u8, team: u8| Slot { name: name.clone(), civ: civ.min(CIVS.len() as u8 - 1), team, ai: 0, boost: 0, token: Some(token), again: false };
        match r {
            LobbyReq::Create { map, pop } => {
                self.leave(token);
                if self.rooms.len() >= MAX_ROOMS { return Err("The server is full.") }
                let mut room = Room::new(map, pop, token);
                room.slots.push(new_slot(draw_lot(), 0));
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
                room.slots.push(new_slot(draw_lot(), team));
                self.sessions.get_mut(&token).unwrap().room = Some(c);
                return Ok(());
            }
            LobbyReq::Quick { mode, civ, bans } => {
                if bans >> POOL.len() != 0 || bans.count_ones() > BANS { return Err("You can strike out three maps at most.") }
                self.leave(token);
                self.sessions.get_mut(&token).unwrap().queue = Some((mode, civ, bans, Instant::now()));
                return Ok(());
            }
            LobbyReq::Leave => { self.leave(token); return Ok(()) }
            LobbyReq::Watch(c) => {
                let c = c.trim().to_uppercase();
                let room = self.rooms.get(&c).filter(|r| r.game.is_some()).ok_or("No match under way has that code.")?;
                if code.as_ref() == Some(&c) { return if room.watchers.contains(&token) { Ok(()) } else { Err("You are playing in that match.") } }
                if room.turn < self.behind { return Err("A match can be watched from its third minute on.") }
                let near = home(s.addr);
                let all = self.rooms.values().flat_map(|r| &r.watchers);
                if room.watchers.len() >= MAX_WATCHERS || all.clone().count() >= MAX_WATCHING || all.filter(|t| self.sessions.get(t).is_some_and(|s| home(s.addr) == near)).count() >= MAX_WATCHERS_PER_HOME { return Err("Too many are watching already.") }
                self.leave(token);
                self.rooms.get_mut(&c).ok_or("No match under way has that code.")?.watchers.push(token);
                let s = self.sessions.get_mut(&token).unwrap();
                s.room = Some(c);
                s.begin();
                return Ok(());
            }
            _ => {}
        }
        let room = code.and_then(|c| self.rooms.get_mut(&c)).ok_or("You are not in a game.")?;
        let me = room.slots.iter().position(|s| s.token == Some(token)).ok_or("You are not in a game.")?;
        let playing = room.game.is_some();
        let said = match &r {
            LobbyReq::Chat { text, allies } => {
                let mut t = clean(text, MAX_CHAT);
                // Some scripts take four bytes a letter, and the newest line always has to fit in a packet.
                while t.len() > 2 * MAX_CHAT { t.pop(); }
                if t.is_empty() { return Ok(()) }
                Some((*allies && playing, Talk::Text(t)))
            }
            LobbyReq::Signal { x, y } if playing && *x.max(y) < 1024 => Some((true, Talk::Signal(*x, *y))),
            _ => None,
        };
        if let Some((allies, what)) = said {
            let now = Instant::now();
            let s = self.sessions.get_mut(&token).unwrap();
            let paid = s.talk.max(now) + TALK_EVERY;
            if paid > now + TALK_EVERY * TALK_BURST { return Err("Not so fast. Wait a moment before you say more.") }
            s.talk = paid;
            room.said += 1;
            room.chat.push((now, room.slots[me].team, Line { n: room.said, seat: me as u8, name, allies, what }));
            if room.chat.len() > 40 { room.chat.remove(0); }
            self.tell_others(token);
            return Ok(());
        }
        if let (LobbyReq::Pause(on), true) = (&r, playing) {
            // Only a change is told to everyone, so asking again and again reaches nobody.
            if room.halt(me, *on)? { self.tell_others(token) }
            return Ok(());
        }
        if let (LobbyReq::Rematch(on), true) = (&r, playing) {
            if self.sessions[&token].winner.is_none() { return Err("The match is not over yet.") }
            // The others hear of it with their next snapshot: told at once, going back and forth would have the server send without end.
            room.slots[me].again = *on;
            return Ok(());
        }
        if playing { return Err("The game has already started.") }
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
                room.slots.push(Slot { name: ["Easy", "Standard", "Hard"][level as usize - 1].to_string() + " computer", civ: draw_lot(), team, ai: level, boost: 0, token: None, again: false });
            }
            LobbyReq::RemoveSeat(i) if (i as usize) < room.slots.len() && i as usize != me => {
                let gone = room.slots.remove(i as usize);
                if let Some(s) = gone.token.and_then(|t| self.sessions.get_mut(&t)) { s.room = None; s.error = "The host removed you from the game.".into() }
            }
            LobbyReq::SeatCiv { seat, civ } if civ < civs => if let Some(s) = room.slots.get_mut(seat as usize).filter(|s| s.ai > 0) { s.civ = civ },
            LobbyReq::SeatTeam { seat, team } if (team as usize) < MAX_SEATS => if let Some(s) = room.slots.get_mut(seat as usize) { s.team = team },
            LobbyReq::SeatBoost { seat, boost } if boost <= sim::data::BOOST && boost % 5 == 0 => if let Some(s) = room.slots.get_mut(seat as usize) { s.boost = boost },
            LobbyReq::Rules { map, size, pop, rules } if rules.valid() => (room.map, room.size, room.pop, room.rules) = (map, size, pop.clamp(50, sim::MAX_POP as u16), rules),
            LobbyReq::Start => {
                if room.slots.iter().all(|s| s.team == room.slots[0].team) { return Err("Put players on at least two teams.") }
                room.start(self.lead_in);
                for t in room.slots.iter().filter_map(|s| s.token) { if let Some(s) = self.sessions.get_mut(&t) { s.begin() } }
            }
            _ => return Err("That is not possible."),
        }
        Ok(())
    }

    fn tell_others(&mut self, token: u64) {
        let Some(room) = self.sessions[&token].room.as_ref().and_then(|c| self.rooms.get(c)) else { return };
        let others: Vec<u64> = room.slots.iter().filter_map(|x| x.token).filter(|t| *t != token && self.sessions.get(t).is_some_and(|s| s.heard.elapsed() < OFFLINE)).collect();
        for t in others { self.tell(t) }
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
        room.watchers.retain(|w| *w != token);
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
            // Those who watch are still on their way to the end.
            None => if room.watchers.is_empty() { self.rooms.remove(&code); },
        }
    }

    /// Closes the current turn in every match that is not paused and sends everyone what they are missing.
    fn turn(&mut self) {
        let now = Instant::now();
        for room in self.rooms.values_mut() {
            if room.game.is_none() { continue }
            if let Some(p) = &mut room.pause {
                if p.since.elapsed() >= self.longest_pause { p.resume.get_or_insert(now + COUNTDOWN); }
                if p.resume.is_some_and(|t| now >= t) {
                    room.pause = None;
                    // Everyone hears of it below, in this same turn.
                    for t in room.slots.iter().filter_map(|s| s.token) { if let Some(s) = self.sessions.get_mut(&t) { s.told = now - TURN * 100 } }
                }
            }
            let paused = room.pause.is_some();
            if !paused { room.turn += 1 }
            let mut online = 0u8;
            for (i, s) in room.slots.iter().enumerate() {
                if s.ai > 0 || s.token.and_then(|t| self.sessions.get(&t)).is_some_and(|s| s.heard.elapsed() < OFFLINE) { online |= 1 << i }
                if s.token.is_some() && online >> i & 1 == 1 { room.active = now }
            }
            for t in room.slots.iter().filter_map(|s| s.token) {
                let Some(s) = self.sessions.get_mut(&t) else { continue };
                // Orders given during a pause all belong to one turn, which must not grow without end.
                if !paused { s.budget = (s.budget + LOG_RATE).min(LOG_BURST) }
                if s.heard.elapsed() > OFFLINE { continue }
                let mut from = s.entries.min(room.log.len() as u32);
                for _ in 0..BURST {
                    let (m, next) = room.turns(from, s, online, room.turn, room.log.len());
                    let _ = self.sock.send_to(&encode(&m), s.addr);
                    from = next;
                    if from as usize >= room.log.len() { break }
                }
            }
            // The same for who watches, but only of what is long past.
            let past = room.turn.saturating_sub(self.behind);
            let end = room.log.partition_point(|e| e.0 < past);
            for s in room.watchers.iter().filter_map(|t| self.sessions.get(t)).filter(|s| s.heard.elapsed() < OFFLINE) {
                let mut from = s.entries.min(end as u32);
                for _ in 0..2 {
                    let (m, next) = room.turns(from, s, online, past, end);
                    let _ = self.sock.send_to(&encode(&m), s.addr);
                    from = next;
                    if from as usize >= end { break }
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
            code: code.clone(), map: r.map, size: r.size, pop: r.pop, rules: r.rules, ranked: r.ranked, host: r.host == token, chat: if r.watchers.contains(&token) { vec![] } else { r.heard_by(token) }, watch: r.watchers.contains(&token), game: r.game.clone(),
            me: r.slots.iter().position(|x| x.token == Some(token)).unwrap_or(0) as u8,
            seats: r.slots.iter().map(|x| SeatView {
                name: x.name.clone(), civ: x.civ, team: x.team, ai: x.ai, boost: x.boost,
                online: x.ai > 0 || x.token.and_then(|t| self.sessions.get(&t)).is_some_and(|s| s.heard.elapsed() < OFFLINE),
                ping: x.token.and_then(|t| self.sessions.get(&t)).map_or(0, |s| s.ping), again: x.again,
            }).collect(),
            pauses: r.slots.iter().position(|x| x.token == Some(token)).map_or(0, |i| PAUSES - r.pauses[i]),
            pause: r.pause.as_ref().map(|p| Pause {
                seat: p.seat, resuming: p.resume.is_some(),
                left: p.resume.map_or(self.longest_pause.saturating_sub(p.since.elapsed()), |t| t.saturating_duration_since(Instant::now())).as_secs_f32().ceil() as u16,
            }),
        });
        let mut m = ToClient::Lobby {
            seq: self.seq, ack: s.req_ack, clock: s.echo(), rating: self.store.rating(s.who),
            waiting: s.queue.map_or(0, |q| q.3.elapsed().as_secs().min(9998) as u16 + 1), room, error: s.error.clone(),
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
                let mut q: Vec<(i32, u64, u8, u64, u16)> = self.sessions.iter()
                    .filter(|(_, s)| s.heard.elapsed() < OFFLINE)
                    .filter_map(|(t, s)| s.queue.filter(|q| q.0 == mode).map(|q| (self.store.rating(s.who), *t, q.1, q.3.elapsed().as_secs(), q.2)))
                    .collect();
                q.sort_unstable();
                let Some(g) = q.windows(need).find(|w| (w[need - 1].0 - w[0].0) as u64 <= 100 + 15 * w.iter().map(|p| p.3).max().unwrap_or(0)) else { break };
                let g = g.to_vec();
                let mut room = Room::new(draw_map(&g.iter().map(|p| p.4).collect::<Vec<_>>(), random()), 200, g[0].1);
                room.ranked = true;
                for (i, p) in g.iter().enumerate() {
                    // Strongest and weakest play together.
                    let team = if need == 2 { i as u8 } else { (i == 1 || i == 2) as u8 };
                    let civ = if p.2 as usize >= CIVS.len() { draw_lot() } else { p.2 };
                    room.slots.push(Slot { name: self.sessions[&p.1].name.clone(), civ, team, ai: 0, boost: 0, token: Some(p.1), again: false });
                }
                room.start(self.lead_in);
                room.players = room.slots.iter().filter_map(|s| Some((self.sessions[&s.token?].who, s.team, s.name.clone()))).collect();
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
        let mut settled = false;
        for room in self.rooms.values_mut().filter(|r| r.game.is_some() && r.finished.is_none()) {
            // Everyone still here has to agree on the winner.
            let votes: Vec<Option<u8>> = room.slots.iter().filter_map(|s| s.token).filter_map(|t| self.sessions.get(&t)).filter(|s| s.heard.elapsed() < OFFLINE).map(|s| s.winner).collect();
            let Some(&Some(win)) = votes.first() else { continue };
            if votes.iter().any(|v| *v != Some(win)) { continue }
            room.finished = Some(Instant::now());
            if !room.ranked || room.desync { continue }
            self.store.settle(&room.players, win);
            settled = true;
        }
        if settled { self.store.rank() }
        self.rematch();
        self.list();
        // A day: the other computer may have been asleep.
        if let Some(g) = &mut self.gate { g.ousted.retain(|_, o| o.1.elapsed() < Duration::from_secs(86_400)) }
        self.store.save();
        self.online = self.sessions.values().filter(|s| s.heard.elapsed() < OFFLINE).count() as u16;
        let dead: Vec<String> = self.rooms.iter()
            .filter(|(_, r)| r.finished.is_some_and(|f| f.elapsed() > FINISHED + if r.watchers.is_empty() { Duration::ZERO } else { TURN * self.behind }) || (r.game.is_some() && r.active.elapsed() > ABANDONED))
            .map(|(c, _)| c.clone()).collect();
        for c in dead {
            self.rooms.remove(&c);
            for s in self.sessions.values_mut() { if s.room.as_ref() == Some(&c) { s.room = None } }
        }
        let gone: Vec<u64> = self.sessions.iter().filter(|(t, s)| {
            let playing = s.room.as_ref().and_then(|c| self.rooms.get(c)).is_some_and(|r| r.game.is_some() && r.slots.iter().any(|x| x.token == Some(**t)));
            s.heard.elapsed() > FORGET && !playing
        }).map(|(t, _)| *t).collect();
        for t in gone {
            self.leave(t);
            if let Some(s) = self.sessions.remove(&t) { self.by_who.remove(&s.who); }
        }
    }

    /// Opens the lobby again for those who have all agreed to another match. It is no longer a ranked one, or two friends could pass rating to each other.
    fn rematch(&mut self) {
        let here = |x: &Slot| x.ai > 0 || x.token.and_then(|t| self.sessions.get(&t)).is_some_and(|s| s.heard.elapsed() < OFFLINE);
        let ready: Vec<String> = self.rooms.iter().filter(|(_, r)| {
            let mut stay = r.slots.iter().filter(|x| here(x));
            r.finished.is_some() && stay.clone().any(|x| x.again) && stay.clone().count() > 1 && stay.all(|x| x.again || x.ai > 0)
        }).map(|(c, _)| c.clone()).collect();
        for code in ready {
            let mut old = self.rooms.remove(&code).unwrap();
            let (stay, gone): (Vec<Slot>, Vec<Slot>) = std::mem::take(&mut old.slots).into_iter().partition(|x| x.ai > 0 || x.token.and_then(|t| self.sessions.get(&t)).is_some_and(|s| s.heard.elapsed() < OFFLINE));
            for t in gone.iter().filter_map(|x| x.token) { if let Some(s) = self.sessions.get_mut(&t) { s.room = None } }
            let host = stay.iter().filter_map(|x| x.token).find(|t| *t == old.host).or(stay.iter().find_map(|x| x.token)).unwrap();
            let mut room = Room::new(old.map, old.pop, host);
            (room.size, room.rules, room.chat, room.said) = (old.size, old.rules, std::mem::take(&mut old.chat), old.said);
            room.slots = stay.into_iter().map(|x| Slot { again: false, ..x }).collect();
            // Seats may have moved up, and only what everybody heard goes on being read.
            room.chat.retain(|c| !c.2.allies);
            self.rooms.insert(code, room);
            if old.watchers.is_empty() { continue }
            let code = self.new_code();
            for w in &old.watchers { if let Some(s) = self.sessions.get_mut(w) { s.room = Some(code.clone()) } }
            self.rooms.insert(code, old);
        }
    }

    /// The matches anybody may watch, the best players first, as many as fit in a packet.
    fn list(&mut self) {
        let mut all: Vec<Running> = self.rooms.iter().filter(|(_, r)| r.ranked && r.game.is_some() && r.finished.is_none() && r.turn >= self.behind).map(|(c, r)| Running {
            code: c.clone(), map: r.map, minutes: (r.turn / 1200).min(9999) as u16, players: r.players.iter().map(|(who, team, name)| (name.clone(), self.store.rating(*who), *team)).collect(),
        }).collect();
        all.sort_by_key(|r| (-r.players.iter().map(|p| p.1).sum::<i32>() / r.players.len().max(1) as i32, r.code.clone()));
        all.truncate(8);
        while encode(&ToClient::Matches(all.clone())).len() > PACKET { all.pop(); }
        self.running = all;
    }
}

impl Session {
    fn begin(&mut self) { (self.entries, self.turn, self.winner) = (0, 0, None) }
    /// The client's clock as it must read by now, but for the way to here and back.
    fn echo(&self) -> u32 { if self.clock == 0 { 0 } else { self.clock.saturating_add(self.heard.elapsed().as_millis() as u32) } }
}

impl Room {
    fn new(map: MapKind, pop: u16, host: u64) -> Room {
        Room {
            map, size: Size::Standard, pop: pop.clamp(50, sim::MAX_POP as u16), rules: Rules::default(), slots: vec![], players: vec![], host, ranked: false, chat: vec![], said: 0, game: None, turn: 0, pause: None, pauses: [0; MAX_SEATS], log: vec![],
            hashes: BTreeMap::new(), desync: false, active: Instant::now(), finished: None, watchers: vec![],
        }
    }

    fn start(&mut self, lead_in: Duration) {
        // Teams are renumbered without gaps, because each one costs the simulation a fog map.
        let mut teams: Vec<u8> = self.slots.iter().map(|s| s.team).collect();
        teams.sort_unstable();
        teams.dedup();
        self.game = Some(Setup {
            map: self.map, size: self.size, rules: if self.ranked { Rules::default() } else { self.rules }, seed: random() >> 1, pop: self.pop,
            seats: self.slots.iter().map(|s| Seat { civ: s.civ, team: teams.iter().position(|t| *t == s.team).unwrap() as u8, ai: s.ai, boost: s.boost }).collect(),
        });
        let now = Instant::now();
        self.pause = Some(Halt { seat: START, since: now, resume: Some(now + lead_in) });
        self.active = now;
        self.chat.clear();
    }

    /// Pauses or resumes for a player; tells whether that changed anything.
    fn halt(&mut self, me: usize, on: bool) -> Result<bool, &'static str> {
        match &mut self.pause {
            None if on => {
                if self.pauses[me] >= PAUSES { return Err("You have no pauses left.") }
                self.pauses[me] += 1;
                self.pause = Some(Halt { seat: me as u8, since: Instant::now(), resume: None });
            }
            Some(p) if !on && p.resume.is_none() => {
                if p.seat as usize != me && p.since.elapsed() < PAUSER_ONLY { return Err("Give them a moment: others can resume after five seconds.") }
                p.resume = Some(Instant::now() + COUNTDOWN);
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// The newest lines a player may read, as many as fit in a packet beside everything else.
    fn heard_by(&self, token: u64) -> Vec<Line> {
        let team = self.slots.iter().find(|s| s.token == Some(token)).map(|s| s.team);
        let mut size = 0;
        let mut v: Vec<Line> = self.chat.iter().rev()
            .filter(|(at, from, l)| (!l.allies || team == Some(*from)) && (matches!(l.what, Talk::Text(_)) || at.elapsed() < SIGNAL))
            .take_while(|(_, _, l)| { let first = size == 0; size += encode(l).len(); first || size < PACKET / 2 }).map(|c| c.2.clone()).collect();
        v.reverse();
        v
    }

    /// One packet of the log from entry `from`, and where the next one starts. `now` and `end` are how far the match and its log are to be told.
    fn turns(&self, from: u32, s: &Session, online: u8, now: u32, end: usize) -> (ToClient, u32) {
        let mut size = 40;
        let mut entries = vec![];
        for e in &self.log[from as usize..end] {
            size += encode(e).len();
            if size > PACKET && !entries.is_empty() { break }
            entries.push(e.clone());
        }
        let next = from + entries.len() as u32;
        // Cut short: only turns before the first missing entry are known to be complete.
        let turn = self.log[..end].get(next as usize).map_or(now, |e| e.0);
        (ToClient::Turns { first: from, entries, upto: next, turn, ack: s.cmd_ack, clock: s.echo(), online, desync: self.desync }, next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::{Act, Kind, Rng, Shape, Stance, World, ALL, RANKED};

    #[test]
    fn the_list_of_matches_fits_in_a_packet_and_shows_only_what_may_be_watched() {
        let mut s = Server::new(UdpSocket::bind("127.0.0.1:0").unwrap(), None).unwrap();
        for i in 0..30u64 {
            let mut r = Room::new(MapKind::Plains, 200, 1);
            for p in 0..4 { r.slots.push(Slot { name: "x".into(), civ: 0, team: p % 2, ai: 0, boost: 0, token: None, again: false }) }
            r.start(Duration::ZERO);
            r.players = (0..4).map(|p| (i * 4 + p, p as u8 % 2, "\u{10000}".repeat(20))).collect();
            (r.ranked, r.turn) = (i % 3 > 0, if i % 3 == 1 { BEHIND } else { BEHIND - 1 });
            s.rooms.insert(format!("R{i:04}"), r);
        }
        s.list();
        assert!(!s.running.is_empty() && encode(&ToClient::Matches(s.running.clone())).len() <= PACKET);
        assert!(s.running.iter().all(|r| s.rooms[&r.code].ranked && s.rooms[&r.code].turn >= BEHIND));
    }

    #[test]
    fn maps_are_drawn_from_what_is_left() {
        let drawn = |bans: &[u16]| -> Vec<usize> { let mut v: Vec<usize> = (0..900).map(|i| POOL.iter().position(|m| *m == draw_map(bans, i)).unwrap()).collect(); v.sort(); v.dedup(); v };
        assert_eq!(drawn(&[0, 0]), (0..9).collect::<Vec<_>>());
        assert_eq!(drawn(&[0b111, 0b111000]), [6, 7, 8]);
        // Four players can strike out everything; then the least unwanted are left.
        assert_eq!(drawn(&[0b111, 0b111000, 0b111000000, 0b11]), [2, 3, 4, 5, 6, 7, 8]);
    }

    /// Every player's machine runs what the server lets through, so one bad command would end the match for all.
    #[test]
    fn no_relayed_command_can_crash_a_game() {
        for seed in 1..=6 {
            let mut w = World::new(&Setup { map: RANKED[seed as usize % 3], size: Default::default(), rules: Rules { victory: sim::VICTORIES[seed as usize % 4], start: sim::STARTS[seed as usize % 6] }, seed, pop: 200, seats: (0..4).map(|i| Seat { civ: i, team: i % 2, ai: i / 2, boost: 0 }).collect() });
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
                    let c = match r.below(19) {
                        0..=3 => Command::Order { ids, queued, act: match r.below(12) {
                            9 => Act::Scatter, 10 => Act::Unload { x: at.0.saturating_mul(1024), y: at.1.saturating_mul(1024) }, 11 => Act::Relic(byte),
                            0 => Act::Move { x: at.0.saturating_mul(1024), y: at.1.saturating_mul(1024), fx: any(&mut r), fy: any(&mut r), attack: queued, width: any(&mut r) },
                            1 => Act::Target(id), 2 => Act::Gather(any(&mut r) as u32), 3 => Act::Stop, 4 => Act::Stance([Stance::Aggressive, Stance::Defensive, Stance::Hold, Stance::Passive][byte as usize % 4]), 5 => Act::Enter(id),
                            6 => Act::Patrol { x: at.0.saturating_mul(1024), y: at.1.saturating_mul(1024), side: at.0.saturating_mul(1024) }, 7 => Act::Form([Shape::Line, Shape::Box, Shape::Loose][byte as usize % 3]), _ => Act::Capture(queued),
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
                        15 => Command::Release { at: id, who: near[r.below(near.len() as i32) as usize].0 * queued as u32 },
                        16 => Command::Bell(queued),
                        17 => Command::Donate { ids, to: byte },
                        _ => Command::Direct { player: 2 + byte % 2, plan: sim::Directive { economy: byte, navy: byte, siege: byte, aggression: byte, focus: byte, ..Default::default() } },
                    };
                    if weigh(&c).is_some() { cmds.push((r.below(8) as u8, c)) }
                }
                w.step(&cmds);
            }
        }
    }
}
