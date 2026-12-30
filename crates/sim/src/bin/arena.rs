//! Headless runs of the simulation.
//!   arena trace [seed] [map] [players] [pop]    one computer match, summarised every two minutes
//!   arena balance [rounds]       every civ against every other, win rates
//!   arena swing [rounds] [side]  how often the side that is ahead goes on to win, by minute and size of the lead
//!   arena levels [rounds]        each difficulty against the next on every map, both seat orders
//!   arena growth [rounds]        population over time with 8 hard computers and a limit of 400
//!   arena bench                  tick cost with 8 players of 500 units each
use sim::*;
use std::time::Instant;

fn setup(map: MapKind, seed: u64, pop: u16, seats: &[(u8, u8)]) -> Setup {
    Setup { map, seed, pop, seats: seats.iter().map(|&(civ, team)| Seat { civ, team, ai: 3, boost: 0 }).collect() }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let num = |i: usize, d: u64| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    match a.first().map(String::as_str) {
        Some("trace") => trace(num(1, 1), MAP_KINDS[num(2, 0) as usize % 3], num(3, 2).clamp(2, 8) as u8, num(4, 200) as u16),
        Some("balance") => balance(num(1, 2)),
        Some("swing") => swing(num(1, 1), num(2, 1).clamp(1, 4) as u8),
        Some("levels") => levels(num(1, 4)),
        Some("growth") => growth(num(1, 2)),
        Some("bench") => bench(),
        _ => eprintln!("usage: arena trace [seed] [map] [players] [pop] | balance [rounds] | swing [rounds] [side] | levels [rounds] | growth [rounds] | bench"),
    }
}

fn trace(seed: u64, map: MapKind, players: u8, pop: u16) {
    // Two players meet as different civs picked by the seed; more players split into two teams.
    let seats: Vec<(u8, u8)> = if players == 2 { vec![(seed as u8 % 8, 0), ((seed / 8 + 1) as u8 % 8, 1)] } else { (0..players).map(|i| (i, i % 2)).collect() };
    let mut w = World::new(&setup(map, seed, pop, &seats));
    let start = Instant::now();
    let mut log: std::collections::BTreeMap<String, i32> = Default::default();
    while w.over.is_none() && w.tick < 20 * 60 * 60 {
        w.step(&[]);
        for e in &w.events {
            let k = match e {
                Event::Captured { owner, .. } => format!("captured {owner}"),
                Event::Converted { owner, .. } => format!("converted {owner}"),
                Event::Tactic { label, .. } => label.to_string(),
                Event::DeepMine { seams, owner } => format!("deep mine {owner} x{seams}"),
                Event::Researched { tech, owner } if *tech < 3 => { println!("  {} player {owner}: {}", clock(w.tick), TECHS[*tech as usize].name); continue }
                _ => continue,
            };
            *log.entry(k).or_default() += 1;
        }
        if w.tick % 2400 == 0 {
            println!("{} price {:?}", clock(w.tick), w.market.price);
            for (i, p) in w.players.iter().enumerate() {
                let idle = w.iter().filter(|e| e.owner as usize == i && e.kind == Kind::Villager && e.order == Order::Idle).count();
                if !p.alive { continue }
                let made: Vec<String> = ALL[Kind::TownCenter as usize..].iter().filter(|k| w.count(i as u8, **k) > 0).map(|k| format!("{:?}{}", k, w.count(i as u8, *k))).collect();
                let mut jobs = [0; 4];
                for e in w.iter().filter(|e| e.owner as usize == i && e.kind == Kind::Villager) {
                    match e.order { Order::Gather { r, .. } => jobs[stock_of(r)] += 1, Order::Farm(_) | Order::Butcher(_) => jobs[FOOD] += 1, _ => {} }
                }
                let army: Vec<String> = ALL[1..24].iter().filter(|k| w.count(i as u8, **k) > 0).map(|k| format!("{:?}{}", k, w.count(i as u8, *k))).collect();
                println!("  {} {:10} age{} pop{}/{} vil{} (idle {idle}) on{jobs:?} res{:?} got{:?} land{} k{} l{} score{} | {} | {}", i, CIVS[p.civ].name, p.age, p.pop, p.cap, w.count(i as u8, Kind::Villager), p.res, p.gathered, p.control, p.killed, p.lost, w.score(i as u8), army.join(" "), made.join(" "));
            }
        }
    }
    println!("winner {:?} at {}, {:.0} ticks/s, {} searches", w.over, clock(w.tick), w.tick as f64 / start.elapsed().as_secs_f64(), w.nav.searches);
    println!("{log:?}");
}

fn clock(t: u32) -> String { format!("{:02}:{:02}", t / 1200, t / 20 % 60) }

/// Plays every job on all cores and returns the results in job order.
fn play_all<J: Sync, R: Send>(jobs: &[J], play: impl Fn(&J) -> R + Sync) -> Vec<R> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::Mutex::new(vec![]);
    std::thread::scope(|s| for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()) {
        s.spawn(|| loop {
            let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let Some(j) = jobs.get(i) else { break };
            let r = play(j);
            done.lock().unwrap().push((i, r));
        });
    });
    let mut v = done.into_inner().unwrap();
    v.sort_by_key(|r| r.0);
    v.into_iter().map(|r| r.1).collect()
}

fn balance(rounds: u64) {
    let mut jobs = vec![];
    for r in 0..rounds {
        for a in 0..8u8 { for b in 0..a { jobs.push((a, b, r)) } }
    }
    let results = play_all(&jobs, |&(a, b, r)| {
        let flip = r % 2 == 1;
        let seats = if flip { [(b, 0), (a, 1)] } else { [(a, 0), (b, 1)] };
        let mut w = World::new(&setup(MAP_KINDS[r as usize % 3], 1000 + r * 97 + a as u64 * 8 + b as u64, 200, &seats));
        while w.over.is_none() && w.tick < 20 * 60 * 50 { w.step(&[]) }
        // An unfinished match goes to whoever is clearly ahead on points.
        let first = match w.over { Some(t) => (t == 0) as i32 as f32, None => { let (x, y) = (w.score(0), w.score(1)); if x > y * 5 / 4 { 1.0 } else if y > x * 5 / 4 { 0.0 } else { 0.5 } } };
        (if flip { 1.0 - first } else { first }, w.tick as u64, w.over.is_none())
    });
    let mut wins = vec![[0f32; 8]; 8];
    for (&(a, b, _), r) in jobs.iter().zip(&results) {
        wins[a as usize][b as usize] += r.0;
        wins[b as usize][a as usize] += 1.0 - r.0;
    }
    let total = jobs.len();
    println!("{total} matches, average length {}, {} undecided", clock((results.iter().map(|r| r.1).sum::<u64>() / total as u64) as u32), results.iter().filter(|r| r.2).count());
    for (i, row) in wins.iter().enumerate() {
        println!("{:11} {:5.1}%  {}", CIVS[i].name, row.iter().sum::<f32>() * 100.0 / (rounds * 7) as f32, row.iter().map(|w| format!("{w:4.1}")).collect::<Vec<_>>().join(" "));
    }
}

/// Both seats play the same civ, so only the difficulty differs.
fn levels(rounds: u64) {
    let mut jobs = vec![];
    for low in 1..3u8 { for map in MAP_KINDS { for r in 0..rounds { for flip in [false, true] { jobs.push((low, map, r, flip)) } } } }
    let results = play_all(&jobs, |&(low, map, r, flip)| {
        let civ = (r % 8) as u8;
        let mut s = setup(map, 500 + r, 300, &[(civ, 0), (civ, 1)]);
        for (i, seat) in s.seats.iter_mut().enumerate() { seat.ai = low + ((i == 0) == flip) as u8 }
        let mut w = World::new(&s);
        while w.over.is_none() && w.tick < 20 * 60 * 60 { w.step(&[]) }
        (w.over.map(|t| (t == 0) == flip), w.tick)
    });
    for (jobs, results) in jobs.chunks(rounds as usize * 2).zip(results.chunks(rounds as usize * 2)) {
        let count = |x| results.iter().filter(|r| r.0 == x).count();
        let mut ends: Vec<u32> = results.iter().map(|r| r.1).collect();
        ends.sort_unstable();
        println!("level {} against {} on {:14} {:3} won {:3} lost {:3} undecided after 60:00, median length {}", jobs[0].0 + 1, jobs[0].0, jobs[0].1.name(), count(Some(true)), count(Some(false)), count(None), clock(ends[ends.len() / 2]));
    }
}

fn growth(rounds: u64) {
    let jobs: Vec<(MapKind, u64)> = (0..rounds).flat_map(|r| MAP_KINDS.map(|m| (m, r))).collect();
    let results = play_all(&jobs, |&(map, r)| {
        let seats: Vec<(u8, u8)> = (0..8).map(|i| ((i + r as u8) % 8, i % 2)).collect();
        let mut w = World::new(&setup(map, 300 + r, 400, &seats));
        let mut pops = vec![];
        while w.over.is_none() && w.tick < 20 * 60 * 50 {
            w.step(&[]);
            if w.tick % (20 * 60 * 5) == 0 { pops.push(w.players.iter().filter(|p| p.alive).map(|p| p.pop).collect::<Vec<_>>()) }
        }
        (pops, w.tick)
    });
    for ((map, r), (pops, end)) in jobs.iter().zip(&results) {
        println!("{} seed {}, ended {}", map.name(), 300 + r, clock(*end));
        for (i, p) in pops.iter().enumerate() { println!("  {:02}:00 total {:5}  each {p:?}", (i + 1) * 5, p.iter().sum::<i32>()) }
    }
}

/// Worst case on purpose: 4,000 units alive at once, first marching across the map, then all fighting.
fn bench() {
    let seats: Vec<(u8, u8)> = (0..8).map(|i| (i, i % 2)).collect();
    let mut s = setup(MapKind::River, 7, 500, &seats);
    s.seats.iter_mut().for_each(|s| s.ai = 0);
    let mut w = World::new(&s);
    let kinds = [Kind::Militia, Kind::Spearman, Kind::Archer, Kind::Knight, Kind::Skirmisher, Kind::HorseArcher];
    let homes: Vec<(i32, i32)> = (0..8).map(|p| w.iter().find(|e| e.owner == p && e.kind == Kind::TownCenter).map(|e| (e.x, e.y)).unwrap()).collect();
    for p in 0..8u8 {
        for i in 0..200 { w.add_unit(p, Kind::Villager, homes[p as usize].0 + i % 20 * 700, homes[p as usize].1 + 3 * FP + i / 20 * 700); }
        for i in 0..294 { w.add_unit(p, kinds[i as usize % 6], homes[p as usize].0 + i % 20 * 800 - 6 * FP, homes[p as usize].1 - 4 * FP - i / 20 * 800); }
        w.players[p as usize].res = [100_000; 4];
    }
    let c = w.map.n * FP / 2;
    let units: Vec<Vec<u32>> = (0..8).map(|p| w.iter().filter(|e| e.owner == p && e.kind.is_military()).map(|e| e.id).collect()).collect();
    let vills: Vec<Vec<u32>> = (0..8).map(|p| w.iter().filter(|e| e.owner == p && e.kind == Kind::Villager).map(|e| e.id).collect()).collect();
    let mut cmds = vec![];
    for p in 0..8u8 {
        for ids in units[p as usize].chunks(60) { cmds.push((p, Command::Order { ids: ids.to_vec(), act: Act::Move { x: c, y: c, fx: 0, fy: 0, attack: true, width: 0 }, queued: false })) }
        for (i, id) in vills[p as usize].iter().enumerate() {
            let r = [R_TREE, R_GOLD, R_BERRY, R_STONE][i % 4];
            let t = w.map.tile_at(homes[p as usize].0, homes[p as usize].1);
            if let Some(t) = w.find_res(t, r, 25, p % 2, i as u32) { cmds.push((p, Command::Order { ids: vec![*id], act: Act::Gather(t as u32), queued: false })) }
        }
    }
    println!("{} entities, map {}x{}", w.iter().count(), w.map.n, w.map.n);
    let mut next = cmds;
    for (label, ticks) in [("march", 600), ("battle", 1200), ("aftermath", 1200)] {
        let mut times: Vec<f64> = vec![];
        for _ in 0..ticks {
            let t = Instant::now();
            w.step(&next);
            next.clear();
            times.push(t.elapsed().as_secs_f64() * 1000.0);
        }
        times.sort_by(f64::total_cmp);
        let at = |q: f64| times[((times.len() - 1) as f64 * q) as usize];
        println!("{label:10} alive {:5}  avg {:.2} ms  p99 {:.2} ms  worst {:.2} ms  (budget 50 ms)", w.iter().filter(|e| !e.kind.is_building()).count(), times.iter().sum::<f64>() / times.len() as f64, at(0.99), at(1.0));
    }

    // A full computer match with the same limits, played out for real.
    let mut w = World::new(&setup(MapKind::Lake, 3, 500, &seats));
    let mut worst = (0.0f64, 0);
    let mut peak = 0;
    let t0 = Instant::now();
    while w.over.is_none() && w.tick < 20 * 60 * 40 {
        let t = Instant::now();
        w.step(&[]);
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        if ms > worst.0 { worst = (ms, w.tick) }
        peak = peak.max(w.iter().filter(|e| !e.kind.is_building()).count());
    }
    println!("8 computer players: {} played in {:.1} s ({:.2} ms/tick), peak {peak} units, worst tick {:.1} ms at {}", clock(w.tick), t0.elapsed().as_secs_f64(), t0.elapsed().as_secs_f64() * 1000.0 / w.tick as f64, worst.0, clock(worst.1));
}

/// `side` players a side. A match that should be open is won by the side ahead often, but far from always.
fn swing(rounds: u64, side: u8) {
    const LEADS: [i32; 5] = [0, 10, 20, 35, 60];
    let jobs: Vec<u64> = (0..rounds * 60).collect();
    let games = play_all(&jobs, |&seed| {
        // A different set of civs every match, spread evenly.
        let seats: Vec<(u8, u8)> = (0..side * 2).map(|i| (((seed * 3 + seed / 8 + i as u64 * 5) % CIVS.len() as u64) as u8, i % 2)).collect();
        let mut w = World::new(&setup(MAP_KINDS[seed as usize % 3], seed, 200, &seats));
        let mut course = vec![];
        while w.over.is_none() && w.tick < 60 * 1200 {
            w.step(&[]);
            if w.tick % 6000 == 0 { course.push([0, 1].map(|t| (0..side * 2).filter(|p| p % 2 == t).map(|p| w.score(p)).sum::<i32>())) }
        }
        (w.over, course)
    });
    let ended: Vec<_> = games.iter().filter_map(|g| g.0.map(|t| (t as usize, &g.1))).collect();
    println!("{} of {} matches decided. How often the side ahead won, by its lead in score:", ended.len(), games.len());
    println!("minute  {}", LEADS.iter().enumerate().map(|(i, l)| format!("{:>14}", LEADS.get(i + 1).map_or(format!("over {l}%"), |n| format!("{l}-{n}%")))).collect::<String>());
    for m in 0..8 {
        let mut cell = [(0, 0); LEADS.len()];
        for (won, course) in &ended {
            let Some(s) = course.get(m) else { continue };
            let ahead = (s[1] > s[0]) as usize;
            let lead = (s[ahead] - s[1 - ahead]) * 100 / s[1 - ahead].max(1);
            let c = &mut cell[LEADS.iter().rposition(|l| lead >= *l).unwrap()];
            c.0 += (ahead == *won) as i32;
            c.1 += 1;
        }
        println!("{:>4}    {}", m * 5 + 5, cell.iter().map(|c| if c.1 == 0 { format!("{:>14}", "-") } else { format!("{:>14}", format!("{}% of {}", c.0 * 100 / c.1, c.1)) }).collect::<String>());
    }
    let turns = ended.iter().map(|(_, c)| c.windows(2).filter(|w| (w[0][0] > w[0][1]) != (w[1][0] > w[1][1])).count()).sum::<usize>();
    println!("the lead changed hands {:.1} times a match", turns as f64 / ended.len().max(1) as f64);
}
