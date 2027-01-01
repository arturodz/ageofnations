//! Full matches on bad networks: every seat taken, everyone busy, players dropping out and coming back,
//! and every machine's world compared from the first turn to the last.
use net::*;
use server::Server;
use sim::*;
use std::{
    collections::{BTreeMap, VecDeque},
    net::UdpSocket,
    process::{Child, Command as Process},
    sync::{atomic::{AtomicU32, Ordering::Relaxed}, Mutex},
    time::{Duration, Instant},
};

fn serve() -> String {
    let sock = UdpSocket::bind("127.0.0.1:0").unwrap();
    let addr = sock.local_addr().unwrap().to_string();
    std::thread::spawn(|| { let mut s = Server::new(sock, None).unwrap(); s.lead_in = Duration::ZERO; s.run() });
    addr
}

/// The real server program, so that its memory and processor time can be measured.
struct Program(Child, String);
impl Program {
    fn start(port: u16) -> Program {
        let ratings = std::env::temp_dir().join(format!("aon-ratings-{port}-{}", std::process::id()));
        let _ = std::fs::remove_file(&ratings);
        let child = Process::new(env!("CARGO_BIN_EXE_server")).arg(port.to_string()).arg(ratings).spawn().unwrap();
        std::thread::sleep(Duration::from_millis(500));
        Program(child, format!("127.0.0.1:{port}"))
    }
    /// Resident memory in kB and processor time used so far, as `ps` prints them.
    fn usage(&self) -> String {
        let out = Process::new("ps").args(["-o", "rss=,time=", "-p", &self.0.id().to_string()]).output().unwrap();
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }
}
impl Drop for Program { fn drop(&mut self) { let _ = self.0.kill(); let _ = self.0.wait(); } }

/// Round trips of 60 to 200 ms and more, with 2 to 5% of packets lost, some doubled, and many out of order.
fn rough(i: u32) -> Chaos { Chaos { loss_pct: 2 + i % 4, dup_pct: 3, lag_ms: 30 + i * 8, jitter_ms: 10 + i * 3 } }

struct Outage { who: usize, at: f32, away: f32 }

#[derive(Default)]
struct Shared {
    /// World checksums by tick, and how many machines agreed.
    checks: Mutex<BTreeMap<u32, (u64, u32)>>,
    newest: AtomicU32,
    over: AtomicU32,
}

#[derive(Default)]
struct Report { delays: Vec<f64>, rejoins: Vec<String>, stall: f64, bytes: (u64, u64), secs: f64, rtt: f32, buffer: f64, tick: u32, entries: usize }

/// Seats `chaos.len()` people and some computers in one room and starts the match.
fn gather(addr: &str, first: u64, chaos: &[Chaos], computers: u8) -> Vec<Client> {
    let mut all: Vec<Client> = chaos.iter().enumerate().map(|(i, c)| {
        let mut n = Client::connect(addr, first + i as u64, &format!("p{i}")).unwrap();
        n.chaos = *c;
        n
    }).collect();
    let until = |all: &mut Vec<Client>, done: &dyn Fn(&[Client]) -> bool| {
        let end = Instant::now() + Duration::from_secs(20);
        while !done(all) {
            assert!(Instant::now() < end, "the lobby is stuck");
            for n in all.iter_mut() { n.poll() }
            std::thread::sleep(Duration::from_millis(2));
        }
    };
    all[0].ask(LobbyReq::Create { map: MapKind::Lake, pop: 200 });
    until(&mut all, &|a| a[0].room.is_some());
    let code = all[0].room.as_ref().unwrap().code.clone();
    for i in 1..all.len() {
        all[i].ask(LobbyReq::Join(code.clone()));
        until(&mut all, &|a| a[0].room.as_ref().unwrap().seats.len() == i + 1 && a[i].room.is_some());
    }
    for k in 0..computers { all[0].ask(LobbyReq::AddAi { level: 1 + k % 3 }) }
    for s in 0..chaos.len() as u8 + computers { all[0].ask(LobbyReq::SeatTeam { seat: s, team: s % 2 }) }
    all[0].ask(LobbyReq::Start);
    until(&mut all, &|a| a.iter().all(|n| n.in_game()));
    all
}

/// Something for a busy player to do.
fn whim(w: &World, me: u8, r: &mut Rng) -> Option<Command> {
    let mine = |f: &dyn Fn(&Ent) -> bool| -> Vec<u32> { w.iter().filter(|e| e.owner == me && f(e)).map(|e| e.id).collect() };
    let home = w.iter().find(|e| e.owner == me && e.kind == Kind::TownCenter)?;
    let (hx, hy) = (home.x / FP, home.y / FP);
    let mut idle = mine(&|e| e.kind == Kind::Villager && e.order == Order::Idle);
    idle.truncate(4);
    let queued = r.below(4) == 0;
    Some(match r.below(12) {
        0..=3 if !idle.is_empty() => {
            let want = [R_TREE, R_BERRY, R_GOLD, R_TREE][r.below(4) as usize];
            let t = (0..w.map.res.len()).filter(|&t| w.map.res[t] == want).min_by_key(|&t| { let (x, y) = w.map.xy(t); (x - hx).pow(2) + (y - hy).pow(2) })?;
            Command::Order { ids: idle, act: Act::Gather(t as u32), queued }
        }
        0..=2 => Command::Train { at: home.id, kind: Kind::Villager, n: 1 },
        3 | 4 => {
            let mut ids = mine(&|e| e.kind == Kind::Villager);
            ids.truncate(3);
            let kind = [Kind::House, Kind::House, Kind::Barracks, Kind::Farm, Kind::Market, Kind::LumberCamp][r.below(6) as usize];
            Command::Place { ids, kind, x: hx + r.range(-9, 10), y: hy + r.range(-9, 10), queued }
        }
        5 | 6 => {
            let at = *mine(&|e| e.kind.is_building() && e.done && !e.kind.is_wall()).last()?;
            Command::Train { at, kind: [Kind::Militia, Kind::Spearman, Kind::Scout][r.below(3) as usize], n: 2 }
        }
        7 => Command::Research { at: home.id, tech: r.below(4) as u8 },
        8 => if queued { Command::Buy(r.below(2) as u8) } else { Command::Sell(r.below(2) as u8) },
        9 => Command::Tribute { to: r.below(8) as u8, res: r.below(4) as u8, amount: 20 },
        _ => {
            let ids = mine(&|e| e.kind.is_military());
            Command::Order { ids, queued, act: Act::Move { x: r.below(w.map.n) * FP, y: r.below(w.map.n) * FP, fx: 0, fy: 0, attack: r.below(2) == 0, width: r.below(9) * FP } }
        }
    })
}

/// One player's machine from the start of the match to `secs` later, run the way the game runs it.
fn play(mut net: Client, who: usize, addr: &str, secret: u64, secs: f32, drops: &[Outage], shared: &Shared) -> Report {
    let (chaos, start, mut out, mut rng) = (net.chaos, Instant::now(), Report::default(), Rng::new(secret));
    let mut plan: VecDeque<&Outage> = drops.iter().filter(|d| d.who == who).collect();
    let mut back = false;
    loop {
        let (joined, mut last, mut stepped) = (Instant::now(), Instant::now(), Instant::now());
        let (mut world, mut at, mut loaded, mut ready): (Option<World>, usize, f64, bool) = (None, 0, 0.0, !back);
        let (mut issued, mut click): (VecDeque<Instant>, _) = (VecDeque::new(), Instant::now());
        let quit = loop {
            let t = start.elapsed().as_secs_f32();
            if let Some(d) = plan.front().filter(|d| t > d.at) { break Some(d.away) }
            if t > secs && ready { break None }
            assert!(t < secs + 120.0, "player {who} never caught up");
            net.poll();
            assert!(!net.desync, "the server saw machines drift apart");
            let dt = last.elapsed().as_secs_f64() * 1000.0;
            last = Instant::now();
            shared.newest.fetch_max(net.turns, Relaxed);
            let (now, turns) = (net.ms(), net.turns);
            let head = net.playout.advance(dt, now, turns) as u32;
            if let Some(room) = net.room.as_ref().filter(|r| r.game.is_some()) {
                let me = room.me;
                let w = world.get_or_insert_with(|| World::new(room.game.as_ref().unwrap()));
                let behind = head.saturating_sub(w.tick);
                while w.tick < head && last.elapsed() < Duration::from_millis(if behind > 20 { 30 } else { 12 }) {
                    let mut cmds = vec![];
                    while let Some(e) = net.entries.get(at).filter(|e| e.0 == w.tick) {
                        if e.1 == me { if let Some(i) = issued.pop_front() { out.delays.push(i.elapsed().as_secs_f64() * 1000.0) } }
                        cmds.push((e.1, e.2.clone()));
                        at += 1;
                    }
                    w.step(&cmds);
                    if ready { out.stall = out.stall.max(stepped.elapsed().as_secs_f64()) }
                    stepped = Instant::now();
                    if w.tick % 20 == 0 {
                        let h = w.hash();
                        let mut all = shared.checks.lock().unwrap();
                        let c = all.entry(w.tick).or_insert((h, 0));
                        assert_eq!(c.0, h, "player {who} drifted apart at tick {}", w.tick);
                        c.1 += 1;
                        if w.tick % 100 == 0 { net.hash = (w.tick, h) }
                    }
                    if w.over.is_some() { shared.over.fetch_min(w.tick, Relaxed); }
                }
                // Hands do not keep time with the turns.
                if ready && Instant::now() > click {
                    click = Instant::now() + Duration::from_millis(100 + rng.below(500) as u64);
                    if let Some(c) = whim(w, me, &mut rng) { net.command(c); issued.push_back(Instant::now()) }
                }
                if back && loaded == 0.0 && net.turns > 0 && net.turns + 10 > shared.newest.load(Relaxed) { loaded = joined.elapsed().as_secs_f64() }
                if !ready && net.turns > 0 && net.turns + 10 > shared.newest.load(Relaxed) && w.tick + 3 > head {
                    ready = true;
                    out.rejoins.push(format!("player {who} at turn {}: {} commands and {} kB in {loaded:.1} s, in play after {:.1} s", w.tick, net.entries.len(), net.traffic.1 / 1024, joined.elapsed().as_secs_f64()));
                }
            }
            std::thread::sleep(Duration::from_millis(3));
        };
        (out.bytes.0, out.bytes.1, out.secs) = (out.bytes.0 + net.traffic.0, out.bytes.1 + net.traffic.1, out.secs + joined.elapsed().as_secs_f64());
        let Some(away) = quit else {
            (out.rtt, out.buffer, out.tick, out.entries) = (net.rtt_ms, net.playout.delay_ms(), world.unwrap().tick, net.entries.len());
            return out;
        };
        plan.pop_front();
        // A crash says nothing; closing the window says goodbye. Both have to work.
        if who % 2 == 0 { std::mem::forget(net) } else { drop(net) }
        std::thread::sleep(Duration::from_secs_f32(away));
        net = Client::connect(addr, secret, &format!("p{who}")).unwrap();
        net.chaos = chaos;
        back = true;
    }
}

fn storm(label: &str, addr: &str, first: u64, chaos: &[Chaos], computers: u8, secs: f32, drops: &[Outage]) {
    let shared = Shared { over: AtomicU32::new(u32::MAX), ..Default::default() };
    let all = gather(addr, first, chaos, computers);
    let mut reports: Vec<Report> = std::thread::scope(|s| {
        let hands: Vec<_> = all.into_iter().enumerate().map(|(i, n)| { let shared = &shared; s.spawn(move || play(n, i, addr, first + i as u64, secs, drops, shared)) }).collect();
        hands.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let newest = shared.newest.load(Relaxed);
    let checks = shared.checks.lock().unwrap();
    let shared_checks = checks.values().filter(|c| c.1 > 1).count();
    println!("{label}: {} players, {computers} computers, {newest} turns, {} commands, {shared_checks} checkpoints agreed; match decided at {:?}", chaos.len(), reports[0].entries, Some(shared.over.load(Relaxed)).filter(|t| *t != u32::MAX));
    for (i, r) in reports.iter_mut().enumerate() {
        r.delays.sort_by(f64::total_cmp);
        let at = |q: f64| r.delays.get(((r.delays.len().max(1) - 1) as f64 * q) as usize).copied().unwrap_or(0.0);
        println!("  {i}: loss {}% lag {}+0..{} ms, round trip {:.0} ms, buffer {:.0} ms | command delay {:.0} / {:.0} / {:.0} ms (median, 95th, 99th of {}) | longest stop {:.2} s | up {:.1} kB/s, down {:.1} kB/s",
            chaos[i].loss_pct, chaos[i].lag_ms, chaos[i].jitter_ms, r.rtt, r.buffer, at(0.5), at(0.95), at(0.99), r.delays.len(), r.stall, r.bytes.0 as f64 / 1024.0 / r.secs, r.bytes.1 as f64 / 1024.0 / r.secs);
        for j in &r.rejoins { println!("     back: {j}") }
        assert_eq!(r.rejoins.len(), drops.iter().filter(|d| d.who == i).count());
        assert!(r.tick + 100 > newest, "player {i} was left behind at {} of {newest}", r.tick);
        assert!(r.delays.len() as f32 > secs / 4.0, "player {i}'s commands did not arrive");
    }
    assert!(shared_checks as u32 >= newest / 20 - 5);
}

/// The host, then others, some of them away at the same time.
const DROPS: [(usize, f32, f32); 5] = [(0, 0.2, 2.0), (3, 0.22, 3.0), (1, 0.5, 1.0), (2, 0.52, 6.0), (0, 0.93, 0.1)];

fn both(addr: &str, secs: f32) {
    let drops: Vec<Outage> = DROPS.iter().map(|d| Outage { who: d.0, at: d.1 * secs, away: d.2 }).collect();
    let chaos: Vec<Chaos> = (0..8).map(rough).collect();
    std::thread::scope(|s| {
        s.spawn(|| storm("people", addr, 100, &chaos, 0, secs, &drops));
        s.spawn(|| storm("mixed", addr, 200, &chaos[..4], 4, secs, &drops));
    });
}

#[test]
fn full_rooms_stay_in_step_while_players_come_and_go() { both(&serve(), 18.0) }

#[test]
#[ignore = "takes 32 minutes; run with --ignored --nocapture"]
fn long_match() {
    let server = Program::start(4711);
    println!("server before: {}", server.usage());
    both(&server.1, 32.0 * 60.0);
    println!("server after: {}", server.usage());
}

#[test]
#[ignore = "measures; run with --ignored --nocapture"]
fn command_delay() {
    let addr = serve();
    std::thread::scope(|s| for (i, (loss_pct, dup_pct, lag_ms, jitter_ms)) in [(0, 0, 0, 0), (0, 0, 15, 5), (2, 2, 30, 10), (2, 2, 30, 40), (5, 2, 30, 40), (2, 2, 60, 30), (5, 2, 100, 20), (5, 2, 100, 60)].into_iter().enumerate() {
        let addr = &addr;
        s.spawn(move || storm(&format!("line {i}"), addr, 1000 + 10 * i as u64, &[Chaos { loss_pct, dup_pct, lag_ms, jitter_ms }; 2], 0, 60.0, &[]));
    });
}

#[test]
#[ignore = "measures; run with --ignored --nocapture"]
fn many_rooms() {
    for (port, rooms) in [(4721, 1u64), (4722, 50)] {
        let server = Program::start(port);
        let (addr, idle, secs) = (&server.1, server.usage(), 120);
        // Players without a world: the server cannot tell, and this machine could not run 400 of them.
        std::thread::scope(|s| {
            for part in 0..rooms.min(5) {
                s.spawn(move || {
                    let mut all: Vec<Client> = (part..rooms).step_by(5).flat_map(|r| gather(addr, 10_000 + r * 8, &(0..8).map(rough).collect::<Vec<_>>(), 0)).collect();
                    let (mut rng, t) = (Rng::new(part), Instant::now());
                    let before: Vec<_> = all.iter().map(|n| n.traffic).collect();
                    let mut next = Instant::now();
                    while t.elapsed().as_secs() < secs {
                        for n in &mut all { n.poll() }
                        if Instant::now() > next {
                            next += Duration::from_millis(50);
                            // Two orders a second each, for groups of up to 60.
                            for n in &mut all { if rng.below(10) == 0 { n.command(Command::Order { ids: (0..rng.below(60) as u32).map(|i| 1 << 16 | i).collect(), act: Act::Move { x: 50_000, y: 60_000, fx: 0, fy: 0, attack: true, width: 0 }, queued: false }) } }
                        }
                        std::thread::sleep(Duration::from_millis(4));
                    }
                    let (up, down) = all.iter().zip(&before).fold((0, 0), |a, (n, b)| (a.0 + n.traffic.0 - b.0, a.1 + n.traffic.1 - b.1));
                    let per = |b: u64| b as f64 / 1024.0 / secs as f64 / all.len() as f64;
                    let newest = all.iter().map(|n| n.turns).max().unwrap();
                    if part == 0 { println!("  each player: up {:.1} kB/s, down {:.1} kB/s; {newest} turns, {} commands in the first room", per(up), per(down), all[0].entries.len()) }
                    assert!(all.iter().all(|n| n.connected() && n.in_game() && n.turns > secs as u32 * 18));
                });
            }
        });
        println!("{rooms} rooms, {secs} s: server (kB, processor time) {idle} -> {}", server.usage());
    }
}
