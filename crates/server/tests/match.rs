//! Real UDP matches on localhost with simulated bad networks.
use net::*;
use server::Server;
use sim::*;
use std::{net::UdpSocket, time::{Duration, Instant}};

fn serve() -> String {
    let sock = UdpSocket::bind("127.0.0.1:0").unwrap();
    let addr = sock.local_addr().unwrap().to_string();
    std::thread::spawn(|| Server::new(sock, None).run());
    addr
}

struct Peer { net: Client, world: Option<World>, at: usize, hashes: Vec<(u32, u64)>, rng: Rng }

impl Peer {
    fn new(addr: &str, secret: u64, chaos: Chaos) -> Peer {
        let mut net = Client::connect(addr, secret, &format!("p{secret}")).unwrap();
        net.chaos = chaos;
        Peer { net, world: None, at: 0, hashes: vec![], rng: Rng::new(secret) }
    }
    fn update(&mut self) {
        self.net.poll();
        let Some(setup) = self.net.room.as_ref().and_then(|r| r.game.clone()) else { return };
        let w = self.world.get_or_insert_with(|| World::new(&setup));
        while w.tick < self.net.turns {
            let mut cmds = vec![];
            while let Some(e) = self.net.entries.get(self.at).filter(|e| e.0 == w.tick) { cmds.push((e.1, e.2.clone())); self.at += 1 }
            w.step(&cmds);
            if w.tick % 20 == 0 { self.net.hash = (w.tick, w.hash()); self.hashes.push(self.net.hash) }
        }
        let me = self.net.room.as_ref().unwrap().me;
        if self.rng.below(60) == 0 {
            let ids: Vec<u32> = w.iter().filter(|e| e.owner == me && !e.kind.is_building()).map(|e| e.id).collect();
            let lim = w.map.n * FP;
            let act = Act::Move { x: self.rng.below(lim), y: self.rng.below(lim), fx: 0, fy: 0, attack: false, width: 0 };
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

    // B's program dies without a goodbye, then starts again from nothing.
    let at = b.net.turns;
    std::mem::forget(std::mem::replace(&mut b, Peer::new(&addr, 22, bad)));
    until(&mut [&mut a], 10, |p| p[0].net.turns > at + 40);
    until(&mut [&mut a, &mut b], 20, |p| p[1].net.turns > at + 100 && p[1].at > 0);
    assert!(b.hashes[0].0 == 20, "the rejoined player replays from the start");
    let n = b.net.entries.iter().filter(|e| e.1 == 1).count();
    until(&mut [&mut a, &mut b], 20, |p| p[1].net.entries.iter().filter(|e| e.1 == 1).count() > n + 2);
    agree(&a, &b, 8);
    assert!(!a.net.desync && !b.net.desync);
}

#[test]
fn matchmaking_pairs_players_and_leaving_resigns() {
    let addr = serve();
    let mut a = Peer::new(&addr, 1, Chaos::default());
    let mut b = Peer::new(&addr, 2, Chaos::default());
    for p in [&mut a, &mut b] { p.net.ask(LobbyReq::Quick { mode: Mode::Duel, civ: 255 }) }
    until(&mut [&mut a, &mut b], 10, |p| p.iter().all(|p| p.world.is_some()));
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
