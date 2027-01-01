use crate::{account::{self, Key, Salt}, *};
use std::{
    collections::VecDeque,
    io,
    net::{SocketAddr, ToSocketAddrs, UdpSocket},
    sync::mpsc::{channel, Receiver},
    time::{Duration, Instant},
};

/// Artificial network trouble, for testing.
#[derive(Clone, Copy, Default)]
pub struct Chaos { pub loss_pct: u32, pub dup_pct: u32, pub lag_ms: u32, pub jitter_ms: u32 }

#[derive(Clone)]
pub enum Pass {
    Word(String),
    /// Made from the password at an earlier login.
    Key(Key),
}

/// Who wants in, on a server with accounts.
#[derive(Clone)]
pub struct Login { pub name: String, pub pass: Pass, pub new: bool, pub invite: String }

pub struct Client {
    sock: UdpSocket,
    server: SocketAddr,
    secret: u64,
    session: u64,
    name: String,
    /// As the player wrote it; signed when logging in.
    pub address: String,
    /// The server wants an account.
    pub gate: bool,
    pub door: Door,
    /// Why it did not let us in.
    pub refused: String,
    login: Option<Login>,
    /// What the server gave to sign, and when.
    salt: Option<(Salt, Key, Instant)>,
    /// A key being made from the password.
    making: Option<Receiver<Key>>,
    /// A page of the best players, the place it begins at, how many there are, and one's own place.
    pub top: Vec<Best>,
    pub top_from: u32,
    pub top_all: u32,
    pub top_mine: u32,
    top_asked: Option<Instant>,
    /// Ranked matches that can be watched.
    pub matches: Vec<Running>,
    cookie: u64,
    token: u64,
    start: Instant,
    last_send: Option<Instant>,
    last_heard: Instant,
    // Lobby
    reqs: VecDeque<(u32, LobbyReq)>,
    next_req: u32,
    /// Newest lobby snapshot seen.
    seen: u32,
    pub room: Option<RoomView>,
    pub rating: i32,
    /// Seconds spent in the matchmaking queue, plus one; 0 when not queued.
    pub waiting: u16,
    pub error: String,
    // Match
    cmds: VecDeque<(u32, Command)>,
    next_cmd: u32,
    pub entries: Vec<(u32, u8, Command)>,
    /// Turns below this are complete.
    pub turns: u32,
    pub playout: Playout,
    /// There was a pause since the last turn arrived.
    held: bool,
    pub hash: (u32, u64),
    pub winner: Option<u8>,
    pub online: u8,
    pub desync: bool,
    pub rtt_ms: f32,
    /// Bytes sent and received, without IP and UDP headers.
    pub traffic: (u64, u64),
    pub chaos: Chaos,
    dice: u64,
    held_in: Vec<(Instant, Vec<u8>)>,
    held_out: Vec<(Instant, Vec<u8>)>,
}

/// Unpredictable number from the standard library's per-process random hash keys.
pub fn random() -> u64 {
    use std::hash::{BuildHasher, Hasher};
    std::collections::hash_map::RandomState::new().build_hasher().finish()
}

impl Client {
    pub fn connect(server: &str, secret: u64, name: &str) -> io::Result<Client> {
        let addr = server.to_socket_addrs().or_else(|_| (server, PORT).to_socket_addrs())?.next().ok_or(io::ErrorKind::NotFound)?;
        let sock = UdpSocket::bind(if addr.is_ipv4() { "0.0.0.0:0" } else { "[::]:0" })?;
        sock.set_nonblocking(true)?;
        let now = Instant::now();
        Ok(Client {
            sock, server: addr, secret, session: random(), name: name.chars().take(20).collect(), address: account::address(server).unwrap_or_else(|| server.into()), gate: false, door: Door::Open, refused: String::new(), login: None, salt: None, making: None, top: vec![], top_from: 0, top_all: 0, top_mine: 0, top_asked: None, matches: vec![], cookie: 0, token: 0, start: now, last_send: None, last_heard: now,
            reqs: VecDeque::new(), next_req: 1, seen: 0, room: None, rating: 1000, waiting: 0, error: String::new(), cmds: VecDeque::new(), next_cmd: 1,
            entries: vec![], turns: 0, playout: Playout::default(), held: false, hash: (0, 0), winner: None, online: 0, desync: false, rtt_ms: 0.0,
            traffic: (0, 0), chaos: Chaos::default(), dice: secret | 1, held_in: vec![], held_out: vec![],
        })
    }

    pub fn ms(&self) -> f64 { self.start.elapsed().as_secs_f64() * 1000.0 }
    pub fn connected(&self) -> bool { self.token != 0 && self.last_heard.elapsed() < Duration::from_secs(3) }
    /// Whether the server answers at all, let in or not.
    pub fn answered(&self) -> bool { self.cookie != 0 && self.last_heard.elapsed() < Duration::from_secs(3) }
    /// Tries to get in; `gate`, `refused` and `connected` tell how it goes.
    pub fn log_in(&mut self, l: Login) {
        (self.login, self.salt, self.making, self.last_send) = (Some(l), None, None, None);
        self.refused.clear();
    }
    /// Waiting for the server, or for the key to be made.
    pub fn entering(&self) -> bool { self.gate && self.login.is_some() }
    /// For the next time, once inside: the name and the key, never the password.
    pub fn key(&self) -> Option<(&str, Key)> { match &self.login { Some(Login { name, pass: Pass::Key(k), .. }) if self.token != 0 => Some((name, *k)), _ => None } }
    pub fn in_game(&self) -> bool { self.room.as_ref().is_some_and(|r| r.game.is_some()) }

    pub fn ask(&mut self, r: LobbyReq) {
        self.reqs.push_back((self.next_req, r));
        self.next_req += 1;
        self.last_send = None;
    }
    /// Turns the list of the best players to the page that begins with this place.
    pub fn page(&mut self, from: u32) { (self.top_from, self.top_asked, self.last_send) = (from, None, None) }
    pub fn command(&mut self, c: Command) {
        self.cmds.push_back((self.next_cmd, c));
        self.next_cmd += 1;
        // Send straight away: waiting for the next interval would add up to 50 ms of input lag.
        self.last_send = None;
    }

    /// Call every frame.
    pub fn poll(&mut self) {
        let mut buf = [0u8; 2048];
        while let Ok((n, from)) = self.sock.recv_from(&mut buf) {
            if from != self.server { continue }
            self.traffic.1 += n as u64;
            for due in self.trouble() { self.held_in.push((due, buf[..n].to_vec())) }
        }
        let now = Instant::now();
        let (due, wait): (Vec<_>, Vec<_>) = std::mem::take(&mut self.held_in).into_iter().partition(|h| h.0 <= now);
        self.held_in = wait;
        for (_, b) in due { if let Some(m) = decode(&b) { self.receive(m) } }

        if let Some(k) = self.making.as_ref().and_then(|m| m.try_recv().ok()) {
            self.making = None;
            if let Some(l) = &mut self.login { l.pass = Pass::Key(k) }
        }
        // Nothing is in a hurry while the player types a password.
        let every = if self.token == 0 && self.gate && self.login.is_none() { 1000 } else { TURN_MS };
        if self.last_send.is_none_or(|t| t.elapsed() >= Duration::from_millis(every)) {
            self.last_send = Some(now);
            // An unanswered session may have been dropped by a server restart; greet again.
            if self.last_heard.elapsed() > Duration::from_secs(4) { self.token = 0 }
            for m in self.outgoing() {
                let b = encode(&m);
                self.traffic.0 += b.len() as u64;
                for due in self.trouble() { self.held_out.push((due, b.clone())) }
            }
        }
        // Asked again, or a packet made just above would wait for the next frame.
        let now = Instant::now();
        let (due, wait): (Vec<_>, Vec<_>) = std::mem::take(&mut self.held_out).into_iter().partition(|h| h.0 <= now);
        self.held_out = wait;
        for (_, b) in due { let _ = self.sock.send_to(&b, self.server); }
    }

    /// Takes in one more round trip, given our clock as the server sent it back.
    fn time(&mut self, clock: u32) {
        if clock == 0 { return }
        let rtt = (self.ms() as u32).saturating_sub(clock) as f32;
        self.rtt_ms = if self.rtt_ms == 0.0 { rtt } else { self.rtt_ms * 0.9 + rtt * 0.1 };
    }
    fn ping(&self) -> u16 { if self.rtt_ms == 0.0 { 0 } else { self.rtt_ms.clamp(1.0, 9999.0) as u16 } }

    /// The next step of getting in on a server with accounts.
    fn knock(&mut self) -> Option<ToServer> {
        let l = self.login.as_ref().filter(|_| self.gate)?;
        // An answer may have been lost, and what there is to sign grows old.
        if self.salt.is_some_and(|s| s.2.elapsed() > Duration::from_secs(5)) && self.making.is_none() { self.salt = None }
        let Some((salt, nonce, _)) = self.salt else { return Some(ToServer::Salt { version: VERSION, cookie: self.cookie, name: l.name.clone() }) };
        match &l.pass {
            Pass::Key(k) => {
                let new = l.new.then(|| account::public(k));
                Some(ToServer::Enter { cookie: self.cookie, session: self.session, name: l.name.clone(), address: self.address.clone(), nonce, new, invite: if l.new { l.invite.clone() } else { String::new() }, sig: account::sign(k, &nonce, self.session, &l.name, &self.address, &new) })
            }
            Pass::Word(w) if self.making.is_none() => {
                let (w, name, (tell, hear)) = (w.clone(), l.name.clone(), channel());
                std::thread::spawn(move || { let _ = tell.send(account::derive(&w, &salt, &name)); });
                self.making = Some(hear);
                None
            }
            _ => None,
        }
    }

    fn outgoing(&mut self) -> Vec<ToServer> {
        if self.token == 0 && self.cookie != 0 && self.entering() {
            // Keeps the connection known to be alive while the key is being made.
            if let Some(m) = self.knock() { return vec![m] }
        }
        if self.token == 0 { return vec![ToServer::Hello { version: VERSION, cookie: self.cookie, secret: self.secret, session: self.session, name: self.name.clone() }] }
        let mut out = vec![];
        if self.room.is_none() && self.top_asked.is_none_or(|t| t.elapsed() > Duration::from_secs(if self.top.is_empty() { 2 } else { 20 })) {
            self.top_asked = Some(Instant::now());
            out.push(ToServer::Top { token: self.token, from: self.top_from });
            out.push(ToServer::Matches { token: self.token });
        }
        if self.in_game() {
            let mut size = 60;
            let cmds = self.cmds.iter().take_while(|c| { size += encode(*c).len(); size < PACKET }).cloned().collect();
            out.push(ToServer::Play { token: self.token, entries: self.entries.len() as u32, turn: self.turns, cmds, clock: self.ms() as u32, ping: self.ping(), hash: self.hash, winner: self.winner });
        }
        // Beside the commands during a match: a chat message must not hold them up.
        if !self.in_game() || !self.reqs.is_empty() { out.push(ToServer::Lobby { token: self.token, reqs: self.reqs.iter().take(4).cloned().collect(), clock: self.ms() as u32, ping: self.ping() }) }
        out
    }

    fn receive(&mut self, m: ToClient) {
        self.last_heard = Instant::now();
        match m {
            // Also sent when our address changed under us; greeting again takes one round trip.
            ToClient::Challenge { cookie } => if cookie != self.cookie { (self.cookie, self.token, self.last_send) = (cookie, 0, None) },
            ToClient::Welcome { token } => {
                (self.token, self.seen, self.last_send) = (token, 0, None);
                self.refused.clear();
                // A connection lost later must not try to make the account again.
                if let Some(l) = &mut self.login { l.new = false }
            }
            ToClient::Login { why, door, nonce } => {
                // An answer to a greeting sent before we were let in, or to an earlier try.
                if if why.is_empty() { self.token != 0 } else { self.entering() && self.salt.is_none_or(|s| nonce.is_some_and(|n| n != s.1)) } { return }
                (self.gate, self.door, self.token) = (true, door, 0);
                if !why.is_empty() { (self.login, self.salt, self.making, self.refused) = (None, None, None, why) }
            }
            ToClient::Salt { salt, nonce } => if self.entering() && self.salt.is_none() { (self.salt, self.last_send) = (Some((salt, nonce, Instant::now())), None) },
            // An answer about a page already turned over is late.
            ToClient::Top { from, all, mine, list } => if from == self.top_from { (self.top_all, self.top_mine, self.top) = (all, mine, list) },
            ToClient::Matches(m) => self.matches = m,
            ToClient::Info { .. } => {}
            ToClient::Reject(why) => { self.error = why; if self.token != 0 { self.token = 0 } }
            ToClient::Lobby { seq, ack, clock, rating, waiting, room, error } => {
                if seq <= self.seen { return }
                self.seen = seq;
                self.time(clock);
                while self.reqs.front().is_some_and(|r| r.0 <= ack) { self.reqs.pop_front(); }
                // A new match (or none) means the old log is meaningless.
                let game = |r: &Option<RoomView>| r.as_ref().and_then(|r| r.game.as_ref().map(|g| g.seed));
                if game(&room) != game(&self.room) {
                    self.entries.clear();
                    self.turns = 0;
                    self.playout = Playout::default();
                    self.cmds.clear();
                    self.hash = (0, 0);
                    self.winner = None;
                    self.desync = false;
                }
                self.held |= room.as_ref().is_some_and(|r| r.pause.is_some());
                (self.rating, self.waiting, self.room, self.error) = (rating, waiting, room, error);
            }
            ToClient::Turns { first, entries, upto, turn, ack, clock, online, desync } => {
                let have = self.entries.len() as u32;
                if first <= have { self.entries.extend(entries.into_iter().skip((have - first) as usize)) }
                if self.entries.len() as u32 >= upto && turn > self.turns {
                    self.turns = turn;
                    let now = self.ms();
                    if std::mem::take(&mut self.held) { self.playout.resumed() }
                    self.playout.arrived(turn, now);
                }
                while self.cmds.front().is_some_and(|c| c.0 <= ack) { self.cmds.pop_front(); }
                self.time(clock);
                self.online = online;
                self.desync |= desync;
            }
        }
    }

    /// When a packet should get through: never if it is lost, twice if the network copies it.
    fn trouble(&mut self) -> Vec<Instant> {
        let c = self.chaos;
        let mut roll = |n: u32| { self.dice ^= self.dice << 13; self.dice ^= self.dice >> 7; self.dice ^= self.dice << 17; (self.dice >> 20) as u32 % n.max(1) };
        let copies = if roll(100) < c.loss_pct { 0 } else { 1 + (roll(100) < c.dup_pct) as usize };
        (0..copies).map(|_| Instant::now() + Duration::from_millis((c.lag_ms + roll(c.jitter_ms + 1)) as u64)).collect()
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        if self.token != 0 { let _ = self.sock.send_to(&encode(&ToServer::Bye { token: self.token }), self.server); }
    }
}

#[test]
fn a_late_refusal_does_not_end_the_next_try() {
    let mut c = Client::connect("127.0.0.1:9", 1, "x").unwrap();
    let no = |n: u8| ToClient::Login { why: "no".into(), door: Door::Accounts, nonce: Some([n; 32]) };
    c.gate = true;
    c.log_in(Login { name: "Ann".into(), pass: Pass::Word("right this time".into()), new: false, invite: String::new() });
    c.receive(no(1));
    c.receive(ToClient::Salt { salt: [0; 16], nonce: [2; 32] });
    c.receive(no(1));
    assert!(c.entering() && c.refused.is_empty());
    c.receive(no(2));
    assert!(!c.entering() && c.refused == "no");
}
