//! Real UDP matches on localhost with simulated bad networks.
use net::*;
use server::Server;
use sim::*;
use std::{net::UdpSocket, time::{Duration, Instant}};

fn serve() -> String { serve_with(Duration::from_secs(180)) }
fn serve_with(longest_pause: Duration) -> String { serve_late(longest_pause, 3600) }
/// Those who watch are `behind` turns late.
fn serve_late(longest_pause: Duration, behind: u32) -> String {
    let sock = UdpSocket::bind("127.0.0.1:0").unwrap();
    let addr = sock.local_addr().unwrap().to_string();
    let mut s = Server::new(sock, None).unwrap();
    (s.longest_pause, s.lead_in, s.behind) = (longest_pause, Duration::ZERO, behind);
    std::thread::spawn(|| s.run());
    addr
}

struct Peer { net: Client, world: Option<World>, at: usize, hashes: Vec<(u32, u64)>, hid: bool, rng: Rng }

impl Peer {
    fn new(addr: &str, secret: u64, chaos: Chaos) -> Peer {
        let mut net = Client::connect(addr, secret, &format!("p{secret}")).unwrap();
        net.chaos = chaos;
        Peer { net, world: None, at: 0, hashes: vec![], hid: false, rng: Rng::new(secret) }
    }
    fn update(&mut self) {
        self.net.poll();
        let Some(setup) = self.net.room.as_ref().and_then(|r| r.game.clone()) else { return };
        let w = self.world.get_or_insert_with(|| World::new(&setup));
        while w.tick < self.net.turns {
            let mut cmds = vec![];
            while let Some(e) = self.net.entries.get(self.at).filter(|e| e.0 == w.tick) { cmds.push((e.1, e.2.clone())); self.at += 1 }
            w.step(&cmds);
            self.hid |= w.iter().any(|e| e.inside != 0);
            if w.tick % 20 == 0 { self.net.hash = (w.tick, w.hash()); self.hashes.push(self.net.hash) }
        }
        let me = self.net.room.as_ref().unwrap().me;
        if self.rng.below(60) == 0 {
            let ids: Vec<u32> = w.iter().filter(|e| e.owner == me && !e.kind.is_building()).map(|e| e.id).collect();
            let lim = w.map.n * FP;
            let (x, y) = (self.rng.below(lim), self.rng.below(lim));
            let tc = w.iter().find(|e| e.owner == me && e.kind == Kind::TownCenter).map_or(0, |e| e.id);
            let act = match self.rng.below(13) {
                12 => Act::Scatter,
                0 | 1 => Act::Enter(tc),
                2 => Act::Patrol { x, y, side: 5000 },
                3 => Act::Stance([Stance::Aggressive, Stance::Defensive, Stance::Hold, Stance::Passive][self.rng.below(4) as usize]),
                4 => Act::Form([Shape::Line, Shape::Box, Shape::Loose][self.rng.below(3) as usize]),
                n @ 5..=7 => return self.net.command(Command::Bell(n < 7)),
                8 => return self.net.command(Command::Release { at: tc, who: 0 }),
                _ => Act::Move { x, y, fx: 0, fy: 0, attack: false, width: 0 },
            };
            self.net.command(Command::Order { ids, act, queued: false });
        }
    }
}

fn until(peers: &mut [&mut Peer], secs: u64, mut done: impl FnMut(&[&mut Peer]) -> bool) {
    let end = Instant::now() + Duration::from_secs(secs);
    while !done(peers) {
        assert!(Instant::now() < end, "timed out");
        for p in peers.iter_mut() { p.update() }
        std::thread::sleep(Duration::from_millis(3));
    }
}

fn agree(a: &Peer, b: &Peer, least: usize) {
    let common = a.hashes.iter().filter(|h| b.hashes.iter().any(|g| g.0 == h.0)).count();
    assert!(common >= least, "only {common} shared checkpoints");
    for h in &a.hashes { if let Some(g) = b.hashes.iter().find(|g| g.0 == h.0) { assert_eq!(h.1, g.1, "drifted apart at tick {}", h.0) } }
}

/// Two players in a match that is under way.
/// Not those a room begins with.
const RULES: sim::Rules = sim::Rules { victory: sim::Victory::Conquest, start: sim::Start::Normal };
fn pair(addr: &str, chaos: Chaos) -> (Peer, Peer) {
    let (mut a, mut b) = (Peer::new(addr, 11, chaos), Peer::new(addr, 22, chaos));
    a.net.ask(LobbyReq::Create { map: MapKind::Plains, pop: 200 });
    until(&mut [&mut a, &mut b], 5, |p| p[0].net.room.is_some());
    b.net.ask(LobbyReq::Join(a.net.room.as_ref().unwrap().code.clone()));
    until(&mut [&mut a, &mut b], 5, |p| p[0].net.room.as_ref().unwrap().seats.len() == 2 && p[1].net.room.is_some());
    a.net.ask(LobbyReq::Rules { map: MapKind::Plains, size: Default::default(), pop: 200, rules: RULES });
    a.net.ask(LobbyReq::Start);
    until(&mut [&mut a, &mut b], 20, |p| p.iter().all(|p| p.hashes.len() >= 5));
    (a, b)
}
fn pause(p: &Peer) -> Option<Pause> { p.net.room.as_ref().and_then(|r| r.pause) }

#[test]
fn a_pause_stops_everyone_and_nobody_is_lost_in_it() {
    let addr = serve();
    let bad = Chaos { loss_pct: 10, dup_pct: 5, lag_ms: 40, jitter_ms: 40 };
    let (mut a, mut b) = pair(&addr, bad);
    a.net.ask(LobbyReq::Pause(true));
    until(&mut [&mut a, &mut b], 5, |p| p.iter().all(|p| pause(p).is_some_and(|x| x.seat == 0 && !x.resuming)));
    let began = Instant::now();
    b.net.ask(LobbyReq::Pause(false));
    until(&mut [&mut a, &mut b], 4, |p| p[1].net.error.contains("moment"));
    until(&mut [&mut a, &mut b], 5, |p| p[0].net.turns == p[1].net.turns);
    let at = a.net.turns;

    // Orders and chat go through while the match stands still.
    b.net.command(Command::AutoReseed(false));
    b.net.ask(LobbyReq::Chat { text: "phone".into(), allies: false });
    until(&mut [&mut a, &mut b], 5, |p| p.iter().all(|p| p.net.entries.contains(&(at, 1, Command::AutoReseed(false))) && p.net.room.as_ref().unwrap().chat.len() == 1));

    // B's program dies and starts again; the pause lasts longer than it takes to be thought offline.
    std::mem::forget(std::mem::replace(&mut b, Peer::new(&addr, 22, bad)));
    until(&mut [&mut a], 10, |p| p[0].net.online == 1);
    until(&mut [&mut a, &mut b], 10, |p| p[1].world.as_ref().is_some_and(|w| w.tick == at) && p[0].net.online == 3);
    let t = Instant::now();
    until(&mut [&mut a, &mut b], 5, |p| { assert!(p.iter().all(|p| p.net.connected() && p.net.turns == at && pause(p).is_some())); t.elapsed() > Duration::from_secs(1) });
    assert!(began.elapsed() > Duration::from_secs(5));

    // By now anyone may end it, after a count of three.
    b.net.ask(LobbyReq::Pause(false));
    until(&mut [&mut a, &mut b], 5, |p| p.iter().all(|p| pause(p).is_some_and(|x| x.resuming)));
    assert_eq!((a.net.turns, b.net.turns), (at, at));
    until(&mut [&mut a, &mut b], 10, |p| p.iter().all(|p| p.net.turns > at + 100 && pause(p).is_none()));
    // Turns are spread out again instead of being run as they come.
    assert!(a.net.playout.delay_ms() > 20.0 && a.net.playout.delay_ms() < 200.0, "{}", a.net.playout.delay_ms());
    agree(&a, &b, 10);
    assert!(a.hashes.iter().any(|h| h.0 > at) && !a.net.desync && !b.net.desync);
}

#[test]
fn pauses_run_out_and_end_by_themselves() {
    let (mut a, mut b) = pair(&serve_with(Duration::from_secs(1)), Chaos::default());
    for left in [2, 1, 0] {
        let t = Instant::now();
        a.net.ask(LobbyReq::Pause(true));
        until(&mut [&mut a, &mut b], 2, |p| p.iter().all(|p| pause(p).is_some()));
        until(&mut [&mut a, &mut b], 6, |p| p.iter().all(|p| pause(p).is_none()));
        assert!(t.elapsed() > Duration::from_millis(3900) && a.net.room.as_ref().unwrap().pauses == left);
    }
    a.net.ask(LobbyReq::Pause(true));
    until(&mut [&mut a, &mut b], 2, |p| p[0].net.error.contains("no pauses"));
    assert!(pause(&b).is_none());
    // The other player still has his; whoever resigns has none.
    b.net.ask(LobbyReq::Pause(true));
    until(&mut [&mut a, &mut b], 2, |p| pause(p[0]).is_some_and(|x| x.seat == 1));
    b.net.command(Command::Resign);
    until(&mut [&mut a, &mut b], 10, |p| p[1].net.room.as_ref().unwrap().pauses == 0 && p.iter().all(|p| p.world.as_ref().unwrap().over.is_some()));
    agree(&a, &b, 5);
    assert!(!a.net.desync && !b.net.desync);
}

#[test]
fn stays_in_step_on_a_bad_network_and_survives_reconnecting() {
    let addr = serve();
    let bad = Chaos { loss_pct: 10, dup_pct: 5, lag_ms: 40, jitter_ms: 40 };
    let mut a = Peer::new(&addr, 11, bad);
    let mut b = Peer::new(&addr, 22, bad);
    a.net.ask(LobbyReq::Create { map: MapKind::Plains, pop: 200 });
    until(&mut [&mut a, &mut b], 5, |p| p[0].net.room.is_some());
    b.net.ask(LobbyReq::Join(a.net.room.as_ref().unwrap().code.to_lowercase()));
    until(&mut [&mut a, &mut b], 5, |p| p[0].net.room.as_ref().unwrap().seats.len() == 2 && p[1].net.room.is_some());
    a.net.ask(LobbyReq::Start);
    until(&mut [&mut a, &mut b], 20, |p| p.iter().all(|p| p.hashes.len() >= 5));

    a.net.ask(LobbyReq::Chat { text: "hold on".into(), allies: false });
    a.net.ask(LobbyReq::Signal { x: 30, y: 40 });

    // B's program dies without a goodbye, then starts again from nothing.
    let at = b.net.turns;
    std::mem::forget(std::mem::replace(&mut b, Peer::new(&addr, 22, bad)));
    until(&mut [&mut a], 10, |p| p[0].net.turns > at + 40);
    until(&mut [&mut a, &mut b], 20, |p| p[1].net.turns > at + 100 && p[1].at > 0);
    assert!(b.hashes[0].0 == 20, "the rejoined player replays from the start");
    let n = b.net.entries.iter().filter(|e| e.1 == 1).count();
    until(&mut [&mut a, &mut b], 20, |p| p[1].net.entries.iter().filter(|e| e.1 == 1).count() > n + 2);
    b.net.ask(LobbyReq::Chat { text: "back".into(), allies: false });
    let said = |p: &Peer, t: &str| p.net.room.as_ref().unwrap().chat.iter().any(|l| l.what == Talk::Text(t.into()));
    until(&mut [&mut a, &mut b], 10, |p| p.iter().all(|p| said(p, "hold on") && said(p, "back")));
    agree(&a, &b, 8);
    assert!(a.hid && b.hid, "somebody took shelter");
    assert!(!a.net.desync && !b.net.desync);
}

#[test]
fn matchmaking_pairs_players_and_leaving_resigns() {
    let addr = serve();
    let mut a = Peer::new(&addr, 1, Chaos::default());
    let mut b = Peer::new(&addr, 2, Chaos::default());
    // More than three maps struck out, or one that is not on the list, is not a wish but a mistake.
    for bans in [0b1111, 1 << 9, u16::MAX] {
        a.net.ask(LobbyReq::Quick { mode: Mode::Duel, civ: 255, bans });
        until(&mut [&mut a], 5, |p| p[0].net.error.contains("three maps") && p[0].net.waiting == 0);
    }
    a.net.ask(LobbyReq::Quick { mode: Mode::Duel, civ: 255, bans: 0b000000111 });
    b.net.ask(LobbyReq::Quick { mode: Mode::Duel, civ: 255, bans: 0b000111000 });
    until(&mut [&mut a, &mut b], 10, |p| p.iter().all(|p| p.world.is_some()));
    assert!(POOL[6..].contains(&a.net.room.as_ref().unwrap().map));
    assert!(a.net.room.as_ref().unwrap().ranked);
    b.net.ask(LobbyReq::Leave);
    until(&mut [&mut a, &mut b], 10, |p| p[0].world.as_ref().unwrap().over.is_some());
    a.net.winner = a.world.as_ref().unwrap().over;
    until(&mut [&mut a], 10, |p| p[0].net.room.as_ref().is_none_or(|r| r.game.is_some()) && p[0].net.winner.is_some());
}

#[test]
fn only_the_host_controls_the_lobby() {
    let addr = serve();
    let mut a = Peer::new(&addr, 5, Chaos::default());
    let mut b = Peer::new(&addr, 6, Chaos::default());
    a.net.ask(LobbyReq::Create { map: MapKind::Lake, pop: 9999 });
    until(&mut [&mut a], 5, |p| p[0].net.room.is_some());
    assert_eq!(a.net.room.as_ref().unwrap().pop, 500);
    b.net.ask(LobbyReq::Join(a.net.room.as_ref().unwrap().code.clone()));
    until(&mut [&mut a, &mut b], 5, |p| p[1].net.room.is_some());
    b.net.ask(LobbyReq::Start);
    until(&mut [&mut a, &mut b], 5, |p| !p[1].net.error.is_empty());
    assert!(!b.net.in_game());
}

/// A router between a player and the server, which gives the player a new port when told to.
fn router(server: String, moved: std::sync::Arc<std::sync::atomic::AtomicBool>) -> String {
    let near = UdpSocket::bind("127.0.0.1:0").unwrap();
    let addr = near.local_addr().unwrap().to_string();
    let open = move || { let s = UdpSocket::bind("127.0.0.1:0").unwrap(); s.connect(&server).unwrap(); s.set_nonblocking(true).unwrap(); s };
    near.set_nonblocking(true).unwrap();
    std::thread::spawn(move || {
        let (mut far, mut player, mut b) = (open(), None, [0; 2048]);
        loop {
            if moved.swap(false, std::sync::atomic::Ordering::Relaxed) { far = open() }
            while let Ok((n, from)) = near.recv_from(&mut b) { player = Some(from); let _ = far.send(&b[..n]); }
            while let Ok(n) = far.recv(&mut b) { if let Some(p) = player { let _ = near.send_to(&b[..n], p); } }
            std::thread::sleep(Duration::from_millis(1));
        }
    });
    addr
}

#[test]
fn a_new_address_barely_interrupts_a_match() {
    let moved = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let mut a = Peer::new(&router(serve(), moved.clone()), 31, Chaos::default());
    for r in [LobbyReq::Create { map: MapKind::Plains, pop: 200 }, LobbyReq::AddAi { level: 1 }, LobbyReq::Start] { a.net.ask(r) }
    until(&mut [&mut a], 10, |p| p[0].net.turns > 40);
    let at = a.net.turns;
    moved.store(true, std::sync::atomic::Ordering::Relaxed);
    let t = Instant::now();
    until(&mut [&mut a], 10, |p| p[0].net.turns > at + 20);
    assert!(t.elapsed() < Duration::from_secs(3), "{:?}", t.elapsed());
}

#[test]
fn chat_and_signals_reach_only_those_they_are_for_and_never_the_match() {
    let addr = serve();
    let bad = Chaos { loss_pct: 10, dup_pct: 10, lag_ms: 10, jitter_ms: 30 };
    let mut p: Vec<Peer> = (41..44).map(|s| Peer::new(&addr, s, bad)).collect();
    p[0].net.ask(LobbyReq::Create { map: MapKind::Plains, pop: 200 });
    fn all(p: &mut [Peer], done: impl FnMut(&[&mut Peer]) -> bool) { until(&mut p.iter_mut().collect::<Vec<_>>(), 20, done) }
    all(&mut p, |p| p[0].net.room.is_some());
    let code = p[0].net.room.as_ref().unwrap().code.clone();
    for q in &mut p[1..] { q.net.ask(LobbyReq::Join(code.clone())) }
    all(&mut p, |p| p[0].net.room.as_ref().unwrap().seats.len() == 3 && p[1].net.room.is_some() && p[2].net.room.is_some());
    // The order of joining is up to the network; teams are set by seat.
    p.sort_by_key(|p| p.net.room.as_ref().unwrap().me);
    for (seat, team) in [(0, 0), (1, 0), (2, 1)] { p[0].net.ask(LobbyReq::SeatTeam { seat, team }) }
    p[0].net.ask(LobbyReq::Chat { text: "in the lobby".into(), allies: true });
    all(&mut p, |p| p[2].net.room.as_ref().unwrap().chat.len() == 1);
    p[0].net.ask(LobbyReq::Start);
    all(&mut p, |p| p.iter().all(|p| p.net.turns > 5));

    p[0].net.ask(LobbyReq::Chat { text: "  to\n all\u{7} ".into(), allies: false });
    p[0].net.ask(LobbyReq::Chat { text: "secret".into(), allies: true });
    p[0].net.ask(LobbyReq::Signal { x: 30, y: 40 });
    p[0].net.ask(LobbyReq::Signal { x: 60_000, y: 40 });
    let heard = |p: &Peer| -> Vec<(u8, bool, Talk)> { p.net.room.as_ref().unwrap().chat.iter().map(|l| (l.seat, l.allies, l.what.clone())).collect() };
    all(&mut p, |p| heard(p[0]).len() == 3 && heard(p[1]).len() == 3 && !heard(p[2]).is_empty());
    let everything = [(0, false, Talk::Text("to all".into())), (0, true, Talk::Text("secret".into())), (0, true, Talk::Signal(30, 40))];
    assert_eq!((heard(&p[1]), heard(&p[2])), (everything.to_vec(), everything[..1].to_vec()));

    // A flood stops after a few lines, and the speaker is told.
    for i in 0..30 { p[2].net.ask(LobbyReq::Chat { text: format!("spam {i}"), allies: false }) }
    all(&mut p, |p| !p[2].net.error.is_empty());
    assert!(heard(&p[0]).iter().filter(|l| l.0 == 2).count() <= 8);
    // An old signal is not shown to someone who comes back.
    all(&mut p, |p| heard(p[1]).iter().all(|l| matches!(l.2, Talk::Text(_))));
    assert!(p[0].net.entries.iter().all(|e| matches!(e.2, Command::Order { .. } | Command::Bell(_) | Command::Release { .. })), "talk never enters the log");
    agree(&p[0], &p[2], 1);
}

/// Everybody sees everybody's ping, in the lobby and in the match, and it is the way alone: not how long an answer lay around.
#[test]
fn pings_are_shared_and_true() {
    let addr = serve();
    let slow = Chaos { lag_ms: 60, ..Chaos::default() };
    let (mut a, mut b) = (Peer::new(&addr, 11, Chaos::default()), Peer::new(&addr, 22, slow));
    a.net.ask(LobbyReq::Create { map: MapKind::Plains, pop: 200 });
    until(&mut [&mut a, &mut b], 5, |p| p[0].net.room.is_some());
    let code = a.net.room.as_ref().unwrap().code.clone();
    b.net.ask(LobbyReq::Join(code));
    let told = |p: &Peer| p.net.room.as_ref().map(|r| r.seats.iter().map(|s| s.ping).collect::<Vec<_>>()).unwrap_or_default();
    let true_ = |v: &[u16]| v.len() == 2 && (1..50).contains(&v[0]) && (100..190).contains(&v[1]);
    until(&mut [&mut a, &mut b], 10, |p| true_(&told(p[0])) && true_(&told(p[1])));
    b.net.ask(LobbyReq::Team(1));
    until(&mut [&mut a, &mut b], 5, |p| p[0].net.room.as_ref().unwrap().seats[1].team == 1);
    a.net.ask(LobbyReq::Start);
    until(&mut [&mut a, &mut b], 20, |p| p.iter().all(|p| p.net.turns > 60));
    assert!(true_(&told(&a)) && true_(&told(&b)), "{:?} {:?}", told(&a), told(&b));
}

/// A new match stands still while everybody loads, and then begins for all at once.
#[test]
fn a_match_waits_for_everybody_to_load() {
    let sock = UdpSocket::bind("127.0.0.1:0").unwrap();
    let addr = sock.local_addr().unwrap().to_string();
    let mut s = Server::new(sock, None).unwrap();
    s.lead_in = Duration::from_secs(2);
    std::thread::spawn(|| s.run());
    let t = Instant::now();
    let mut a = Peer::new(&addr, 11, Chaos::default());
    a.net.ask(LobbyReq::Create { map: MapKind::Plains, pop: 200 });
    a.net.ask(LobbyReq::AddAi { level: 1 });
    a.net.ask(LobbyReq::Start);
    until(&mut [&mut a], 5, |p| p[0].net.in_game());
    assert_eq!(a.net.room.as_ref().unwrap().pause.map(|p| (p.seat, p.resuming)), Some((START, true)));
    until(&mut [&mut a], 10, |p| p[0].net.turns > 20);
    assert!(t.elapsed() > Duration::from_secs(2));
    until(&mut [&mut a], 5, |p| p[0].net.room.as_ref().unwrap().pause.is_none());
}

#[test]
fn who_watches_sees_everything_late_and_changes_nothing() {
    let addr = serve_late(Duration::from_secs(180), 200);
    let bad = Chaos { loss_pct: 10, dup_pct: 5, lag_ms: 20, jitter_ms: 30 };
    let (mut a, mut b) = pair(&addr, bad);
    let code = a.net.room.as_ref().unwrap().code.clone();
    let mut c = Peer::new(&addr, 33, bad);
    c.net.ask(LobbyReq::Watch(code.clone()));
    until(&mut [&mut a, &mut b, &mut c], 5, |p| p[2].net.error.contains("third minute") && p[2].net.room.is_none());
    a.net.ask(LobbyReq::Watch(code.clone()));
    until(&mut [&mut a, &mut b, &mut c], 5, |p| p[0].net.error.contains("playing"));
    until(&mut [&mut a, &mut b, &mut c], 20, |p| p[0].net.turns > 260);
    c.net.ask(LobbyReq::Watch(code));
    until(&mut [&mut a, &mut b, &mut c], 5, |p| p[2].net.room.as_ref().is_some_and(|r| r.watch && r.game.as_ref().is_some_and(|g| g.rules == RULES)));
    // Peers give orders all the time; this one's reach nobody, nor do its words, its pauses or its idea of the world.
    c.net.ask(LobbyReq::Chat { text: "behind you".into(), allies: false });
    c.net.ask(LobbyReq::Pause(true));
    c.net.command(Command::Resign);
    (c.net.winner, c.net.hash) = (Some(0), (1, 1));
    until(&mut [&mut a, &mut b, &mut c], 30, |p| {
        assert!(p[2].net.turns + 200 <= p[0].net.turns.max(p[1].net.turns) + 20, "{} against {}", p[2].net.turns, p[0].net.turns);
        assert!(p[2].net.entries.last().is_none_or(|e| e.0 < p[2].net.turns.max(1)), "nothing of a later turn is told");
        p[2].hashes.len() > 10
    });
    agree(&a, &c, 8);
    assert!(a.net.room.as_ref().unwrap().chat.is_empty() && pause(&a).is_none() && !a.net.desync && a.world.as_ref().unwrap().over.is_none());
    assert_eq!(a.net.room.as_ref().unwrap().seats.len(), 2);
    // The program of who watches starts again, and then both players go: the end is still shown, as late as the rest.
    std::mem::forget(std::mem::replace(&mut c, Peer::new(&addr, 33, bad)));
    until(&mut [&mut a, &mut b, &mut c], 10, |p| p[2].hashes.len() > 5);
    a.net.ask(LobbyReq::Leave);
    until(&mut [&mut a, &mut b, &mut c], 10, |p| p[1].world.as_ref().unwrap().over == Some(1));
    b.net.ask(LobbyReq::Leave);
    assert!(c.world.as_ref().unwrap().over.is_none());
    until(&mut [&mut a, &mut b, &mut c], 20, |p| p[2].world.as_ref().unwrap().over == Some(1));
    c.net.ask(LobbyReq::Leave);
    until(&mut [&mut c], 5, |p| p[0].net.room.is_none());
}

#[test]
fn a_rematch_takes_everybody_and_keeps_the_lobby() {
    let addr = serve_late(Duration::from_secs(180), 40);
    let (mut a, mut b) = pair(&addr, Chaos::default());
    let code = a.net.room.as_ref().unwrap().code.clone();
    let mut c = Peer::new(&addr, 33, Chaos::default());
    c.net.ask(LobbyReq::Watch(code.clone()));
    until(&mut [&mut a, &mut b, &mut c], 5, |p| p[2].world.is_some());
    a.net.ask(LobbyReq::Rematch(true));
    until(&mut [&mut a, &mut b, &mut c], 5, |p| p[0].net.error.contains("not over"));
    b.net.command(Command::Resign);
    until(&mut [&mut a, &mut b, &mut c], 10, |p| p[..2].iter().all(|p| p.world.as_ref().unwrap().over.is_some()));
    for p in [&mut a, &mut b] { p.net.winner = p.world.as_ref().unwrap().over }
    // The word about the winner may be on its way still.
    let t = Instant::now();
    until(&mut [&mut a, &mut b, &mut c], 3, |_| t.elapsed() > Duration::from_millis(300));
    a.net.ask(LobbyReq::Rematch(true));
    until(&mut [&mut a, &mut b, &mut c], 5, |p| p[1].net.room.as_ref().is_some_and(|r| r.seats[0].again && !r.seats[1].again));
    let t = Instant::now();
    until(&mut [&mut a, &mut b, &mut c], 5, |p| { assert!(p[0].net.in_game(), "one alone cannot begin again"); t.elapsed() > Duration::from_millis(2500) });
    b.net.ask(LobbyReq::Rematch(true));
    until(&mut [&mut a, &mut b, &mut c], 5, |p| p[..2].iter().all(|p| p.net.room.as_ref().is_some_and(|r| r.game.is_none() && r.code == code && r.rules == RULES && r.seats.len() == 2 && !r.ranked && r.seats.iter().all(|s| !s.again))));
    // Who watched the first match goes on with that one, to its end.
    until(&mut [&mut a, &mut b, &mut c], 10, |p| p[2].world.as_ref().unwrap().over.is_some());
    assert!(c.net.room.as_ref().unwrap().watch && c.net.room.as_ref().unwrap().code != code);
    for p in [&mut a, &mut b] { (p.world, p.at) = (None, 0); p.hashes.clear() }
    a.net.ask(LobbyReq::Start);
    until(&mut [&mut a, &mut b], 20, |p| p.iter().all(|p| p.hashes.len() >= 5));
    agree(&a, &b, 4);
}

#[test]
fn the_host_picks_how_to_win_from_what_there_is() {
    let addr = serve();
    let mut a = Peer::new(&addr, 7, Chaos::default());
    a.net.ask(LobbyReq::Create { map: MapKind::Lake, pop: 200 });
    until(&mut [&mut a], 5, |p| p[0].net.room.is_some());
    let fair = sim::Rules { victory: sim::Victory::Hill, start: sim::Start::Treaty(10) };
    let ask = |rules| LobbyReq::Rules { map: MapKind::Lake, size: Default::default(), pop: 200, rules };
    a.net.ask(ask(fair));
    until(&mut [&mut a], 5, |p| p[0].net.room.as_ref().unwrap().rules == fair);
    a.net.ask(ask(sim::Rules { victory: sim::Victory::Time(0), ..fair }));
    for r in [LobbyReq::AddAi { level: 1 }, LobbyReq::Start] { a.net.ask(r) }
    until(&mut [&mut a], 5, |p| p[0].net.room.as_ref().is_some_and(|r| r.game.is_some()));
    assert_eq!(a.net.room.as_ref().unwrap().game.as_ref().unwrap().rules, fair);
}
