//! What someone with their own program could send. Raw packets, always to a server started here.
use net::*;
use server::Server;
use sim::*;
use std::{net::{SocketAddr, UdpSocket}, time::{Duration, Instant}};

fn serve() -> SocketAddr {
    let sock = UdpSocket::bind("127.0.0.1:0").unwrap();
    let addr = sock.local_addr().unwrap();
    std::thread::spawn(|| { let mut s = Server::new(sock, None).unwrap(); s.lead_in = Duration::ZERO; s.run() });
    addr
}

struct Raw { sock: UdpSocket, cookie: u64, token: u64, log: Vec<(u32, u8, Command)>, ack: u32, turn: u32, desync: bool, view: usize, chat: usize, code: String }

impl Raw {
    fn new(server: SocketAddr) -> Raw {
        let sock = UdpSocket::bind("127.0.0.1:0").unwrap();
        sock.connect(server).unwrap();
        sock.set_read_timeout(Some(Duration::from_millis(20))).unwrap();
        Raw { sock, cookie: 0, token: 0, log: vec![], ack: 0, turn: 0, desync: false, view: 0, chat: 0, code: String::new() }
    }
    fn send(&self, m: &ToServer) -> usize { self.sock.send(&encode(m)).unwrap() }
    fn hello(&self, secret: u64, session: u64) -> usize { self.send(&ToServer::Hello { version: VERSION, cookie: self.cookie, secret, session, name: "x".into() }) }
    fn ask(&self, seq: u32, r: LobbyReq) { self.send(&ToServer::Lobby { token: self.token, reqs: vec![(seq, r)], clock: 0, ping: 0 }); }
    fn play(&self, cmds: Vec<(u32, Command)>) -> usize { self.send(&ToServer::Play { token: self.token, entries: self.log.len() as u32, turn: 0, cmds, clock: 0, ping: 0, hash: (0, 0), winner: None }) }
    /// Listens for a while; returns packets and bytes heard.
    fn hear(&mut self, ms: u64) -> (usize, usize) {
        let (t, mut b, mut packets, mut bytes) = (Instant::now(), [0; 65_000], 0, 0);
        while t.elapsed() < Duration::from_millis(ms) {
            let Ok(n) = self.sock.recv(&mut b) else { continue };
            (packets, bytes) = (packets + 1, bytes + n);
            match decode(&b[..n]).unwrap() {
                ToClient::Challenge { cookie } => self.cookie = cookie,
                ToClient::Welcome { token } => self.token = token,
                ToClient::Lobby { room, .. } => { self.code = room.as_ref().map_or(String::new(), |r| r.code.clone()); (self.view, self.chat) = (n, room.map_or(0, |r| r.chat.len())) }
                ToClient::Turns { first, entries, ack, turn, desync, .. } => {
                    let have = self.log.len() as u32;
                    if first <= have { self.log.extend(entries.into_iter().skip((have - first) as usize)) }
                    (self.ack, self.turn, self.desync) = (ack, turn, self.desync | desync);
                }
                _ => {}
            }
        }
        (packets, bytes)
    }
    fn login(server: SocketAddr, secret: u64) -> Raw {
        let mut r = Raw::new(server);
        while r.token == 0 { r.hello(secret, 1); r.hear(30); }
        r
    }
    fn host(server: SocketAddr) -> Raw {
        let mut r = Raw::login(server, 7);
        // Together and until it works, like the game itself: single packets can be lost or overtake each other.
        let reqs: Vec<_> = (1..).zip([LobbyReq::Create { map: MapKind::Plains, pop: 200 }, LobbyReq::AddAi { level: 1 }, LobbyReq::Start]).collect();
        let t = Instant::now();
        while r.turn == 0 {
            assert!(t.elapsed() < Duration::from_secs(10), "the match never began");
            r.send(&ToServer::Lobby { token: r.token, reqs: reqs.clone(), clock: 0, ping: 0 });
            r.hear(30);
        }
        r
    }
}

#[test]
fn nobody_can_aim_the_server_at_someone_else() {
    let server = serve();
    // To the server, a forged sender is an address that never returns its cookie.
    let mut victim = Raw::new(server);
    let sent = victim.hello(5, 1) + 28;
    let (packets, bytes) = victim.hear(1500);
    assert!(packets == 1 && bytes + 28 <= sent * 3 / 2, "{sent} bytes became {packets} packets, {bytes} bytes");

    // A real player with much to be sent, who then claims to be somewhere else.
    let mut a = Raw::host(server);
    for i in 1..=30 { a.play(vec![(i, Command::Order { ids: vec![1 << 20; 200], act: Act::Stop, queued: false })]); a.hear(5); }
    let mut victim = Raw::new(server);
    victim.token = a.token;
    victim.play(vec![]);
    assert_eq!(victim.hear(1000).0, 1, "only a challenge goes to an unproven address");
    assert!(a.hear(300).0 > 0, "the player is still served");
    // With the cookie the same player really has moved, as when a router hands out a new port.
    victim.hello(7, 1);
    victim.hear(200);
    assert_eq!(victim.token, a.token);
    // Again and again, like the game itself: one packet can be lost on a busy machine. Only silence fails.
    let mut heard = 0;
    for _ in 0..50 { if heard <= 3 { victim.play(vec![]); heard += victim.hear(100).0 } }
    assert!(heard > 3, "{heard} packets");
}

#[test]
fn packets_of_a_closed_program_do_not_count_for_the_next() {
    let server = serve();
    let mut a = Raw::host(server);
    a.hear(100);
    let old = a.token;
    while a.token == old { a.hello(7, 2); a.hear(50); }
    let new = std::mem::replace(&mut a.token, old);
    a.play(vec![(50, Command::AutoReseed(true))]);
    a.token = new;
    a.play(vec![(1, Command::AutoReseed(false))]);
    a.hear(200);
    assert_eq!((a.ack, a.log.len()), (1, 1));
    assert_eq!(a.log[0].2, Command::AutoReseed(false));
}

#[test]
fn only_sane_commands_for_yourself_are_relayed() {
    let server = serve();
    let mut a = Raw::login(server, 7);
    a.ask(1, LobbyReq::Create { map: MapKind::Plains, pop: 200 });
    a.ask(2, LobbyReq::AddAi { level: 1 });
    let mut code = String::new();
    let mut b = [0; 2048];
    while code.is_empty() { if let Some(ToClient::Lobby { room: Some(r), .. }) = a.sock.recv(&mut b).ok().and_then(|n| decode(&b[..n])) { code = r.code } }
    let mut g = Raw::login(server, 8);
    g.ask(1, LobbyReq::Join(code));
    g.hear(100);
    a.ask(3, LobbyReq::Start);
    a.hear(100);
    let direct = |player| Command::Direct { player, plan: Directive::default() };
    let house = |x, y| Command::Place { ids: vec![1], kind: Kind::House, x, y, queued: false };
    let wall = Command::WallLine { ids: vec![1], kind: Kind::Wall, from: (5, 5), to: (5, i32::MAX), queued: false };
    let crowd = Command::Delete { ids: vec![1; 201] };
    // The guest may not advise the computer; the host may not advise the guest; the rest would hurt everyone.
    for (i, c) in [direct(1), house(5, i32::MAX), wall, crowd, house(5, 5)].into_iter().enumerate() { g.play(vec![(i as u32 + 1, c)]); }
    for (i, c) in [direct(2), direct(200), direct(1)].into_iter().enumerate() { a.play(vec![(i as u32 + 1, c)]); }
    g.hear(300);
    let mut seen: Vec<_> = g.log.iter().map(|e| (e.1, e.2.clone())).collect();
    seen.sort_by_key(|e| e.0);
    assert_eq!(seen, [(0, direct(1)), (2, house(5, 5))]);
    assert_eq!(g.ack, 5, "refused commands are confirmed, or they would be sent forever");

    // Checksums of turns that have not happened would push the real ones out.
    for h in [1, 2] { a.send(&ToServer::Play { token: a.token, entries: 0, turn: 0, cmds: vec![], clock: 0, ping: 0, hash: (4_000_000_000, h), winner: None }); }
    a.hear(200);
    assert!(!a.desync);
}

#[test]
fn one_player_cannot_flood_the_log() {
    let server = serve();
    let mut a = Raw::host(server);
    let big = Command::Order { ids: vec![1 << 20; 200], act: Act::Stop, queued: false };
    let (t, mut n) = (Instant::now(), 0);
    while t.elapsed() < Duration::from_secs(3) { for _ in 0..20 { n += 1; a.play(vec![(n, big.clone())]); } a.hear(2); }
    a.hear(500);
    // 32 kB at once and 8 kB a second, at about 900 bytes each; far beyond what hands can order.
    assert!((20..90).contains(&a.log.len()), "{} of {n} got through", a.log.len());
}

#[test]
fn nobody_can_hold_a_match_by_pausing_again_and_again() {
    let server = serve();
    let mut a = Raw::login(server, 7);
    a.ask(1, LobbyReq::Create { map: MapKind::Plains, pop: 200 });
    let (mut code, mut b) = (String::new(), [0; 2048]);
    while code.is_empty() { if let Some(ToClient::Lobby { room: Some(r), .. }) = a.sock.recv(&mut b).ok().and_then(|n| decode(&b[..n])) { code = r.code } }
    let mut g = Raw::login(server, 8);
    // Before the match there is nothing to pause.
    g.ask(1, LobbyReq::Join(code));
    g.ask(2, LobbyReq::Pause(true));
    g.hear(100);
    a.ask(2, LobbyReq::Start);
    a.hear(300);
    assert!(a.turn > 2);

    // Pausing and resuming as fast as packets go, with as many orders as fit.
    let big = Command::Order { ids: vec![1 << 20; 200], act: Act::Stop, queued: false };
    let (start, from, mut seq, mut heard, mut most) = (Instant::now(), a.turn, 2, 0, 0);
    while start.elapsed() < Duration::from_secs(13) {
        for on in [true, false, true, false] { seq += 1; g.ask(seq, LobbyReq::Pause(on)); }
        g.play(vec![(g.ack + 1, big.clone())]);
        g.hear(1);
        a.play(vec![]);
        heard += a.hear(5).0;
        most = most.max(a.log.iter().rev().take_while(|e| e.0 == a.turn).count());
    }
    // Three pauses of three seconds each, and then no more.
    let turns = a.turn - from;
    assert!((60..100).contains(&turns), "{turns} turns in 13 seconds");
    assert!(heard < 13 * 30, "{heard} packets to the other player");
    assert!(most < 60, "{most} orders in one turn");
}

#[test]
fn long_chat_still_fits_in_a_packet() {
    let server = serve();
    let mut a = Raw::login(server, 7);
    a.ask(1, LobbyReq::Create { map: MapKind::Plains, pop: 200 });
    for i in 2..9 { a.ask(i, LobbyReq::Chat { text: "\u{1F600}".repeat(120), allies: false }) }
    a.hear(200);
    assert!(a.view <= PACKET && a.chat > 0, "{} bytes, {} lines", a.view, a.chat);
}

#[test]
fn rubbish_and_crowds_leave_room_for_players() {
    let server = serve();
    let mut a = Raw::host(server);
    a.hear(100);
    let mut rng = Rng::new(3);
    let whole = encode(&ToServer::Play { token: a.token, entries: 1, turn: 1, cmds: vec![(1, Command::Delete { ids: vec![9; 50] })], clock: 1, ping: 0, hash: (1, 1), winner: Some(1) });
    let junk = UdpSocket::bind("127.0.0.1:0").unwrap();
    junk.connect(server).unwrap();
    for i in 0..30_000 {
        let mut b = match i % 4 {
            0 => (0..rng.below(1500)).map(|_| rng.below(256) as u8).collect(),
            1 => whole[..rng.below(whole.len() as i32) as usize].to_vec(),
            2 => vec![rng.below(5) as u8; 9000],
            _ => { let mut w = whole.clone(); let k = rng.below(w.len() as i32) as usize; w[k] = rng.below(256) as u8; w }
        };
        // Lists that claim to be enormous.
        if i % 40 == 0 { b = [&whole[..12], &[255, 255, 255, 255, 15]].concat() }
        let _ = junk.send(&b);
        if i % 100 == 0 { a.play(vec![]); a.hear(1); }
    }
    assert!(a.hear(500).0 >= 5, "the match goes on");

    // One machine making up players stops at its share, and known players are not affected.
    let mut crowd = Raw::new(server);
    crowd.hello(100, 1);
    crowd.hear(100);
    let mut full = 0;
    let mut b = [0; 2048];
    for i in 0..600 {
        crowd.hello(1000 + i, 1);
        loop {
            match crowd.sock.recv(&mut b).ok().and_then(|n| decode(&b[..n])) {
                Some(ToClient::Welcome { .. }) => break,
                Some(ToClient::Reject(_)) => { full += 1; break }
                Some(_) => {}
                None => { crowd.hello(1000 + i, 1); }
            }
        }
    }
    assert!((90..=110).contains(&full), "{full} refused");
    a.play(vec![]);
    assert!(a.hear(300).0 > 0);
}

#[test]
fn watching_has_limits_and_gives_nothing_away_early() {
    let sock = UdpSocket::bind("127.0.0.1:0").unwrap();
    let addr = sock.local_addr().unwrap();
    std::thread::spawn(|| { let mut s = Server::new(sock, None).unwrap(); (s.lead_in, s.behind) = (Duration::ZERO, 60); s.run() });
    let mut host = Raw::host(addr);
    host.play(vec![(1, Command::Bell(true))]);
    host.hear(100);
    let code = host.code.clone();
    let mut spies: Vec<Raw> = (100..112).map(|i| Raw::login(addr, i)).collect();
    // Codes that are none, and a match too young: no turn of it gets out, however often somebody asks.
    for (i, c) in [String::new(), "\u{1F600}".repeat(50), "ABCDE".into(), code.clone()].into_iter().enumerate() { spies[0].ask(i as u32 + 1, LobbyReq::Watch(c)) }
    spies[0].hear(200);
    assert_eq!((spies[0].turn, spies[0].log.len()), (0, 0));
    while host.turn < 70 { host.play(vec![]); host.hear(50); }
    for s in &mut spies { for _ in 0..3 { s.ask(9, LobbyReq::Watch(code.clone())); s.hear(20); } }
    for s in &mut spies { s.play(vec![(1, Command::Resign)]); s.hear(60); }
    // Eight from one home, and not one more.
    assert_eq!(spies.iter().filter(|s| s.turn > 0).count(), 8);
    host.play(vec![]);
    host.hear(100);
    assert!(spies.iter().all(|s| s.turn + 50 <= host.turn), "{} against {:?}", host.turn, spies.iter().map(|s| s.turn).collect::<Vec<_>>());
    assert!(host.log.iter().all(|e| e.2 != Command::Resign));
}
