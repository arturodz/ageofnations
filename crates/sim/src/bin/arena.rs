//! Headless runs of the simulation.
//!   arena trace [seed] [map] [players] [pop]    one computer match on any map by its number, summarised every two minutes
//! Uses all cores, or as many as ARENA_THREADS says.
//! Every match of the commands below is also written to a file as a line of JSON with `--log FILE`.
//!   arena balance [rounds] [first] [civ]   every civ (or one) against every other, win rates with standard errors; other maps for each round from `first` on
//!   arena teams [side] [rounds] [first]  mixed teams of 2 or 3 against each other, win rates of civs and pairs
//!   arena mix [value]            armies of equal cost against each other, plain and mixed, fought out and foretold
//!   arena even [value]          each kind of soldier against each other at equal cost, by age, plain and with every upgrade, shooters standing or stepping back
//!   arena swing [rounds] [side]  how often the side that is ahead goes on to win, by minute and size of the lead
//!   arena levels [rounds]        each difficulty against the next on every map, both seat orders
//!   arena growth [rounds]        population over time with 8 hard computers and a limit of 400
//!   arena lands [rounds] [players]  whether two sides come to a decision on every map there is
//!   arena modes [rounds] [players]  every way to win and to begin: how matches end, when, and how many hands stand idle
//!   arena bench                  tick cost with 8 players of 500 units each
use sim::*;
use std::time::Instant;

fn setup(map: MapKind, seed: u64, pop: u16, seats: &[(u8, u8)]) -> Setup {
    Setup { map, size: Default::default(), rules: Default::default(), seed, pop, seats: seats.iter().map(|&(civ, team)| Seat { civ, team, ai: 3, boost: 0 }).collect() }
}

fn main() {
    let mut a: Vec<String> = std::env::args().skip(1).collect();
    if let Some(i) = a.iter().position(|x| x == "--log").filter(|i| i + 1 < a.len()) {
        *LOG.lock().unwrap() = Some(std::fs::OpenOptions::new().create(true).append(true).open(&a[i + 1]).expect("the log can be opened"));
        a.drain(i..i + 2);
    }
    let num = |i: usize, d: u64| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    match a.first().map(String::as_str) {
        Some("trace") => trace(num(1, 1), MAP_KINDS[num(2, 0) as usize % MAP_KINDS.len()], num(3, 2).clamp(2, 8) as u8, num(4, 200) as u16),
        Some("balance") => balance(num(1, 2), num(2, 0), a.get(3).map_or("", String::as_str)),
        Some("teams") => teams(num(1, 2).clamp(2, 4) as u8, num(2, 4), num(3, 0)),
        Some("swing") => swing(num(1, 1), num(2, 1).clamp(1, 4) as u8),
        Some("levels") => levels(num(1, 4)),
        Some("lands") => lands(num(1, 1), num(2, 4).clamp(2, 8) as usize, a.get(3).map_or("", |s| s)),
        Some("modes") => modes(num(1, 1), num(2, 2).clamp(2, 8) as u8),
        Some("growth") => growth(num(1, 2)),
        Some("mix") => mix(num(1, 2000)),
        Some("even") => even(num(1, 1500)),
        Some("bench") => bench(),
        _ => eprintln!("usage: arena trace [seed] [map] [players] [pop] | balance [rounds] [first] [civ] | teams [side] [rounds] [first] | mix [value] | even [value] | swing [rounds] [side] | levels [rounds] | growth [rounds] | lands [rounds] [players] [names] | modes [rounds] [players] | bench"),
    }
}

fn trace(seed: u64, map: MapKind, players: u8, pop: u16) {
    // Two players meet as different civs picked by the seed; more players split into two teams.
    let seats: Vec<(u8, u8)> = if players == 2 { vec![((seed % CIVS.len() as u64) as u8, 0), (((seed / CIVS.len() as u64 + 1) % CIVS.len() as u64) as u8, 1)] } else { (0..players).map(|i| (i, i % 2)).collect() };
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
                let army: Vec<String> = ALL[1..Kind::TownCenter as usize].iter().filter(|k| w.count(i as u8, **k) > 0).map(|k| format!("{:?}{}", k, w.count(i as u8, *k))).collect();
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
    let cores = std::env::var("ARENA_THREADS").ok().and_then(|v| v.parse().ok()).unwrap_or(std::thread::available_parallelism().map_or(4, |n| n.get()));
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::Mutex::new(vec![]);
    std::thread::scope(|s| for _ in 0..cores {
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

/// One match played out, and all that is worth keeping of it.
struct Match { over: Option<u8>, tick: u32, seats: Vec<Record>, world: World }
#[derive(Default)]
struct Record {
    /// Plans in the order they were taken up, by second.
    plans: Vec<(u32, String)>,
    score: Vec<i32>,
    villagers: Vec<i32>,
    techs: Vec<(u32, usize)>,
    /// By kind.
    made: Vec<i32>,
    lost: Vec<i32>,
    /// `made` as it stood every five minutes.
    by_then: Vec<Vec<i32>>,
    /// Villagers with nothing to do, in percent of all, summed up every ten seconds.
    idle: i32,
    captured: i32,
    converted: i32,
    /// Engines lost with fewer than three soldiers within ten tiles.
    alone: i32,
}

static LOG: std::sync::Mutex<Option<std::fs::File>> = std::sync::Mutex::new(None);

/// Plays a match of at most `limit` ticks and writes its line to the log.
fn play(s: &Setup, limit: u32) -> Match {
    let mut w = World::new(s);
    let mut seats: Vec<Record> = s.seats.iter().map(|_| Record { made: vec![0; KINDS], lost: vec![0; KINDS], ..Record::default() }).collect();
    while w.over.is_none() && w.tick < limit {
        w.step(&[]);
        for e in &w.events {
            match *e {
                Event::Trained { kind, owner } => seats[owner as usize].made[kind as usize] += 1,
                Event::Death { kind, owner, x, y, .. } if owner != NOBODY => {
                    let r = &mut seats[owner as usize];
                    r.lost[kind as usize] += 1;
                    if BASE[kind as usize].class & class::SIEGE != 0 && w.iter().filter(|o| o.owner == owner && o.kind.is_military() && BASE[o.kind as usize].class & class::SIEGE == 0 && dist(o.x - x, o.y - y) < 10 * FP).count() < 3 { r.alone += 1 }
                }
                Event::Researched { tech, owner } => seats[owner as usize].techs.push((w.tick / 20, tech as usize)),
                Event::Captured { owner, .. } => seats[owner as usize].captured += 1,
                Event::Converted { owner, .. } => seats[owner as usize].converted += 1,
                _ => {}
            }
        }
        for (i, r) in seats.iter_mut().enumerate() {
            if w.tick % 200 == 1 { if let Some(ai) = &w.players[i].ai { let plan = format!("{:?}", ai.course); if r.plans.last().is_none_or(|p| p.1 != plan) { r.plans.push((w.tick / 20, plan)) } } }
            if w.tick % 200 == 0 && w.count(i as u8, Kind::Villager) > 0 { r.idle += w.iter().filter(|e| e.owner as usize == i && e.kind == Kind::Villager && e.order == Order::Idle && e.inside == 0).count() as i32 * 100 / w.count(i as u8, Kind::Villager) }
            if w.tick % 6000 == 0 { r.score.push(w.score(i as u8)); r.villagers.push(w.count(i as u8, Kind::Villager)); r.by_then.push(r.made.clone()) }
        }
    }
    let m = Match { over: w.over, tick: w.tick, seats, world: w };
    if let Some(f) = LOG.lock().unwrap().as_mut() { use std::io::Write; writeln!(f, "{}", m.line(s)).expect("the log can be written") }
    m
}

impl Match {
    /// A side's part of the result: 1 for a win; an unfinished match goes to whoever is clearly ahead on points.
    fn share(&self, team: u8) -> f64 {
        if let Some(t) = self.over { return (t == team) as i32 as f64 }
        let side = |own: bool| self.world.players.iter().enumerate().filter(|(_, p)| (p.team == team) == own).map(|(i, _)| self.world.score(i as u8)).sum::<i32>();
        let (x, y) = (side(true), side(false));
        if x > y * 5 / 4 { 1.0 } else if y > x * 5 / 4 { 0.0 } else { 0.5 }
    }

    /// The match as a line of JSON.
    fn line(&self, s: &Setup) -> String {
        let kinds = |v: &[i32]| v.iter().enumerate().filter(|k| *k.1 > 0).map(|(k, n)| format!("\"{:?}\":{n}", ALL[k])).collect::<Vec<_>>().join(",");
        let seats: Vec<String> = self.seats.iter().enumerate().map(|(i, r)| {
            let (p, seat) = (&self.world.players[i], &s.seats[i]);
            let plans: Vec<String> = r.plans.iter().map(|(t, n)| format!("[{t},\"{n}\"]")).collect();
            // Soldiers trained in each stretch of five minutes.
            let army: Vec<String> = (0..r.by_then.len()).map(|t| format!("{{{}}}", kinds(&(0..KINDS).map(|k| if ALL[k].is_military() { r.by_then[t][k] - if t > 0 { r.by_then[t - 1][k] } else { 0 } } else { 0 }).collect::<Vec<_>>()))).collect();
            let techs: Vec<String> = r.techs.iter().map(|&(t, n)| format!("[{t},\"{}\"]", TECHS[n].name)).collect();
            let [all, side, rear, high] = p.blows;
            format!("{{\"civ\":\"{}\",\"team\":{},\"level\":{},\"boost\":{},\"temper\":\"{}\",\"edge\":{:?},\"plans\":[{}],\"score\":{:?},\"villagers\":{:?},\"made\":{{{}}},\"army\":[{}],\"lost\":{{{}}},\"techs\":[{}],\"killed\":{},\"loss\":{},\"loot\":{},\"captured\":{},\"converted\":{},\"blows\":{all},\"side\":{side},\"rear\":{rear},\"high\":{high},\"engines_alone\":{},\"deeds\":{{{}}}}}",
                CIVS[p.civ].name, seat.team, seat.ai, seat.boost, p.ai.as_ref().map_or(String::new(), |a| format!("{:?}", a.temper)), p.ai.as_ref().map_or([0; 3], |a| a.edge), plans.join(","), r.score, r.villagers, kinds(&r.made), army.join(","), kinds(&r.lost), techs.join(","), p.killed, p.lost, p.looted, r.captured, r.converted, r.alone,
                p.ai.iter().flat_map(|a| host::DEEDS.iter().zip(a.deeds)).map(|(d, n)| format!("\"{d:?}\":{n}")).collect::<Vec<_>>().join(","))
        }).collect();
        format!("{{\"map\":\"{}\",\"seed\":{},\"pop\":{},\"winner\":{},\"how\":\"{:?}\",\"relics\":{:?},\"seconds\":{},\"seats\":[{}]}}", s.map.name(), s.seed, s.pop, self.over.map_or("null".into(), |t| t.to_string()), self.world.won, (0..s.seats.len() as u8).map(|p| self.world.treasure(p)).collect::<Vec<_>>(), self.tick / 20, seats.join(","))
    }
}

/// Mean and standard error of shares of matches won, in percent.
fn rate(v: &[f64]) -> (f64, f64) {
    let n = v.len().max(1) as f64;
    let m = v.iter().sum::<f64>() / n;
    (m * 100.0, (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0).max(1.0) / n).sqrt() * 100.0)
}

/// The maps peoples are balanced on: an open one, one behind trees with three ways in, a walled one, and one where ships rule.
const BALANCE: [MapKind; 4] = [MapKind::Arabia, MapKind::Hideout, MapKind::Arena, MapKind::Islands];

/// Every people against every other, each pair twice on the same map with the seats swapped. Every round has all of `BALANCE` in it.
fn balance(rounds: u64, first: u64, only: &str) {
    let n = CIVS.len();
    let mut jobs = vec![];
    for r in first..first + rounds { for a in 0..n { for b in 0..a { if only.is_empty() || [a, b].iter().any(|&c| CIVS[c].name == only) { for flip in [false, true] { jobs.push((a, b, r, flip)) } } } } }
    let results = play_all(&jobs, |&(a, b, r, flip)| {
        let seats = if flip { [(b as u8, 0), (a as u8, 1)] } else { [(a as u8, 0), (b as u8, 1)] };
        let m = play(&setup(BALANCE[(r as usize + a + b) % 4], 1000 + r * 9973 + (a * n + b) as u64, 200, &seats), 20 * 60 * 60);
        (m.share(flip as u8), m.tick, m.over.is_none())
    });
    let mut wins = vec![vec![vec![]; n]; n];
    for (&(a, b, ..), r) in jobs.iter().zip(&results) {
        wins[a][b].push(r.0);
        wins[b][a].push(1.0 - r.0);
    }
    println!("{} matches, average length {}, {} undecided", jobs.len(), clock((results.iter().map(|r| r.1 as u64).sum::<u64>() / jobs.len().max(1) as u64) as u32), results.iter().filter(|r| r.2).count());
    for (i, row) in wins.iter().enumerate() {
        let (m, e) = rate(&row.concat());
        println!("{:11} {m:5.1}% +-{e:3.1}  {}", CIVS[i].name, row.iter().map(|w| if w.is_empty() { "   -".into() } else { format!("{:4.0}", rate(w).0) }).collect::<Vec<_>>().join(" "));
    }
}

/// `side` against `side`, a different mix of peoples every time, each twice with the seats swapped.
fn teams(side: u8, rounds: u64, first: u64) {
    let n = CIVS.len() as u64;
    let jobs: Vec<(u64, bool)> = (first * n..(first + rounds) * n).flat_map(|r| [(r, false), (r, true)]).collect();
    let lineup = |r: u64| -> Vec<u8> {
        // Dealt like cards, so that no people meets itself while there are enough of them.
        let mut deck: Vec<u8> = (0..n as u8).collect();
        let mut rng = Rng::new(r * 7 + 5);
        for i in (1..deck.len()).rev() { deck.swap(i, rng.below(i as i32 + 1) as usize) }
        (0..side as usize * 2).map(|i| deck[i % deck.len()]).collect()
    };
    let results = play_all(&jobs, |&(r, flip)| {
        let seats: Vec<(u8, u8)> = lineup(r).into_iter().enumerate().map(|(i, c)| (c, (i as u8 % 2) ^ flip as u8)).collect();
        let m = play(&setup(BALANCE[r as usize % 4], 5000 + r, 200, &seats), 20 * 60 * 60);
        (m.share(flip as u8), m.tick)
    });
    let mut own = vec![vec![]; n as usize];
    let mut pair: std::collections::BTreeMap<(u8, u8), Vec<f64>> = Default::default();
    for (&(r, _), &(won, _)) in jobs.iter().zip(&results) {
        let cards = lineup(r);
        for (i, &c) in cards.iter().enumerate() {
            let s = if i % 2 == 0 { won } else { 1.0 - won };
            own[c as usize].push(s);
            for &d in cards[i + 1..].iter().skip(1).step_by(2) { pair.entry((c.min(d), c.max(d))).or_default().push(s) }
        }
    }
    println!("{} matches {side} against {side}, average length {}", jobs.len(), clock((results.iter().map(|r| r.1 as u64).sum::<u64>() / jobs.len().max(1) as u64) as u32));
    for (i, v) in own.iter().enumerate() { let (m, e) = rate(v); println!("{:11} {m:5.1}% +-{e:3.1} of {}", CIVS[i].name, v.len()) }
    let mut pairs: Vec<_> = pair.iter().filter(|p| p.1.len() >= 4).map(|(k, v)| (rate(v), k, v.len())).collect();
    pairs.sort_by(|a, b| b.0.0.total_cmp(&a.0.0));
    let show = |p: &((f64, f64), &(u8, u8), usize)| println!("  {:24} {:5.1}% +-{:4.1} of {}", format!("{} + {}", CIVS[p.1.0 as usize].name, CIVS[p.1.1 as usize].name), p.0.0, p.0.1, p.2);
    println!("strongest and weakest pairs:");
    pairs.iter().take(5).for_each(show);
    pairs.iter().rev().take(5).rev().for_each(show);
}

/// Both seats play the same civ, so only the difficulty differs.
fn levels(rounds: u64) {
    let mut jobs = vec![];
    for low in 1..3u8 { for map in RANKED { for r in 0..rounds { for flip in [false, true] { jobs.push((low, map, r, flip)) } } } }
    let results = play_all(&jobs, |&(low, map, r, flip)| {
        let civ = (r % CIVS.len() as u64) as u8;
        let mut s = setup(map, 500 + r, 300, &[(civ, 0), (civ, 1)]);
        for (i, seat) in s.seats.iter_mut().enumerate() { seat.ai = low + ((i == 0) == flip) as u8 }
        let m = play(&s, 20 * 60 * 60);
        (m.over.map(|t| (t == 0) == flip), m.tick)
    });
    for (jobs, results) in jobs.chunks(rounds as usize * 2).zip(results.chunks(rounds as usize * 2)) {
        let count = |x| results.iter().filter(|r| r.0 == x).count();
        let mut ends: Vec<u32> = results.iter().map(|r| r.1).collect();
        ends.sort_unstable();
        println!("level {} against {} on {:14} {:3} won {:3} lost {:3} undecided after 60:00, median length {}", jobs[0].0 + 1, jobs[0].0, jobs[0].1.name(), count(Some(true)), count(Some(false)), count(None), clock(ends[ends.len() / 2]));
    }
}

/// Two sides of computers on every map: how long it takes, how much they fight and build, and who wins.
/// `names`: parts of the names of the maps to play, with commas between them; none plays all.
fn lands(rounds: u64, players: usize, names: &str) {
    let jobs: Vec<(MapKind, u64)> = MAP_KINDS.into_iter().filter(|m| names.split(',').any(|n| m.name().contains(n))).flat_map(|m| (0..rounds).map(move |r| (m, r))).collect();
    let results = play_all(&jobs, |&(map, r)| {
        let seats: Vec<(u8, u8)> = (0..players).map(|i| (((i as u64 * 7 + r * 5) % CIVS.len() as u64) as u8, (i >= players / 2) as u8)).collect();
        let m = play(&setup(map, 700 + r, 200, &seats), 20 * 60 * 70);
        let p = &m.world.players;
        (m.over, m.tick, p.iter().map(|p| p.lost).sum::<i32>(), p.iter().map(|p| p.gathered.iter().sum::<i32>()).sum::<i32>() / players as i32 / (m.tick / 1200).max(1) as i32)
    });
    for ((map, r), (over, tick, lost, got)) in jobs.iter().zip(results) { println!("{:16} seed {} {} at {}  {lost:5} fell, {got:4} gathered a minute each", map.name(), 700 + r, over.map_or("UNDECIDED".into(), |t| format!("side {t} won")), clock(tick)) }
}

/// Every choice of victory from a normal start, and every start under the standard rules.
fn modes(rounds: u64, players: u8) {
    let all: Vec<Rules> = VICTORIES.map(|victory| Rules { victory, ..Default::default() }).into_iter().chain(STARTS[1..].iter().map(|&start| Rules { start, ..Default::default() })).collect();
    let jobs: Vec<(Rules, u64)> = all.into_iter().flat_map(|m| (0..rounds).map(move |r| (m, r))).collect();
    let results = play_all(&jobs, |&(rules, r)| {
        let seats: Vec<(u8, u8)> = (0..players).map(|i| (((i as u64 * 7 + r * 5) % CIVS.len() as u64) as u8, i % 2)).collect();
        play(&Setup { rules, ..setup(RANKED[r as usize % 3], 900 + r, 200, &seats) }, 20 * 60 * 70)
    });
    for ((rules, r), m) in jobs.iter().zip(results) {
        let of = |f: &dyn Fn(u8) -> i32| (0..players).map(f).collect::<Vec<_>>();
        println!("{:14} {:16} seed {} {:28} at {}  idle {:?}%, scores {:?}, relics {:?}, wonders {:?}", rules.victory.name(), rules.start.name(), 900 + r, m.over.map_or("UNDECIDED".into(), |t| format!("side {t} won by {:?}", m.world.won)), clock(m.tick),
            of(&|p| m.seats[p as usize].idle / (m.tick / 200).max(1) as i32), of(&|p| m.world.score(p)), of(&|p| m.world.treasure(p) as i32), of(&|p| m.world.count(p, Kind::Wonder)));
    }
}

fn growth(rounds: u64) {
    let jobs: Vec<(MapKind, u64)> = (0..rounds).flat_map(|r| RANKED.map(|m| (m, r))).collect();
    let results = play_all(&jobs, |&(map, r)| {
        let seats: Vec<(u8, u8)> = (0..8).map(|i| ((i + r as u8 * 8) % CIVS.len() as u8, i % 2)).collect();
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
        let m = play(&setup(RANKED[seed as usize % 3], seed, 200, &seats), 60 * 1200);
        let course: Vec<[i32; 2]> = (0..m.seats[0].score.len()).map(|t| [0, 1].map(|s| m.seats.iter().skip(s).step_by(2).map(|r| r.score[t]).sum::<i32>())).collect();
        (m.over, course)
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

/// Fights of equal cost on open ground, plain armies and mixed ones, fought out and foretold.
fn mix(value: u64) {
    use forecast::{margin, value as price, Squad};
    let armies: Vec<(&str, Vec<(Kind, i32)>)> = [
        ("swords", vec![(Kind::Militia, 1)]), ("spears", vec![(Kind::Spearman, 1)]), ("archers", vec![(Kind::Archer, 1)]), ("skirmishers", vec![(Kind::Skirmisher, 1)]),
        ("knights", vec![(Kind::Knight, 1)]), ("camels", vec![(Kind::Camel, 1)]), ("horse archers", vec![(Kind::HorseArcher, 1)]), ("mangonels", vec![(Kind::Mangonel, 1)]),
        ("archers+spears", vec![(Kind::Archer, 2), (Kind::Spearman, 1)]), ("archers+swords", vec![(Kind::Archer, 1), (Kind::Militia, 1)]), ("archers+knights", vec![(Kind::Archer, 1), (Kind::Knight, 1)]),
        ("skirms+spears", vec![(Kind::Skirmisher, 1), (Kind::Spearman, 1)]), ("skirms+knights", vec![(Kind::Skirmisher, 1), (Kind::Knight, 1)]), ("swords+mangonels", vec![(Kind::Militia, 2), (Kind::Mangonel, 1)]),
        ("knights+mangonels", vec![(Kind::Knight, 2), (Kind::Mangonel, 1)]), ("spears+archers+knights", vec![(Kind::Spearman, 1), (Kind::Archer, 1), (Kind::Knight, 1)]),
    ].into_iter().collect();
    let count = |s: &Stats, share: i32, all: i32| value as i32 * share / all / price(&s.cost);
    let fight = |a: &Vec<(Kind, i32)>, b: &Vec<(Kind, i32)>, flip: bool| {
        let mut s = setup(MapKind::Plains, 11, 400, &[(6, 0), (6, 1)]);
        s.seats.iter_mut().for_each(|s| s.ai = 0);
        let mut w = World::new(&s);
        for i in 0..w.map.res.len() { if w.map.res[i] != R_NONE { w.map.clear_res(i) } }
        w.map.terrain.fill(GRASS);
        w.map.height.fill(0);
        for t in [3, 4] { for p in 0..2 { w.grant(p, t - 3) } }
        let mid = w.map.n * FP / 2;
        let mut cmds = vec![];
        let mut paid = [0; 2];
        for (p, army) in [if flip { b } else { a }, if flip { a } else { b }].into_iter().enumerate() {
            let side = if p == 0 { -1 } else { 1 };
            let all = army.iter().map(|k| k.1).sum::<i32>();
            let mut ids = vec![];
            for &(k, share) in army { let n = count(&w.players[p].stats[k as usize], share, all); paid[p] += n * price(&BASE[k as usize].cost); for i in 0..n { ids.push(w.add_unit(p as u8, k, mid + side * 9 * FP + i % 8 * 500, mid + i / 8 * 700)) } }
            cmds.push((p as u8, Command::Order { ids, act: Act::Move { x: mid + side * -2 * FP, y: mid, fx: 0, fy: 0, attack: true, width: 0 }, queued: false }));
        }
        w.step(&cmds);
        for _ in 0..80 * GSEC { w.step(&[]) }
        let left = [0, 1].map(|p| w.iter().filter(|e| e.owner == p && e.kind.is_military() && e.kind != Kind::Scout).map(|e| price(&BASE[e.kind as usize].cost) * e.hp / w.stat(e).hp).sum::<i32>() * 100 / paid[p as usize].max(1));
        if flip { left[1] - left[0] } else { left[0] - left[1] }
    };
    let jobs: Vec<(usize, usize)> = (0..armies.len()).flat_map(|a| (0..a).map(move |b| (a, b))).collect();
    let stats = derive(6, 2, 0, 0).0;
    let squads = |v: &Vec<(Kind, i32)>| { let all = v.iter().map(|k| k.1).sum(); v.iter().map(|&(k, n)| Squad { s: &stats[k as usize], n: count(&stats[k as usize], n, all) * 100 }).collect::<Vec<_>>() };
    let real = play_all(&jobs, |&(a, b)| (fight(&armies[a].1, &armies[b].1, false) + fight(&armies[a].1, &armies[b].1, true)) / 2);
    let told: Vec<i32> = jobs.iter().map(|&(a, b)| margin([&squads(&armies[a].1), &squads(&armies[b].1)], [100; 2]) / 10).collect();
    let rank = |v: &[i32]| -> Vec<f64> { v.iter().map(|x| v.iter().filter(|y| *y < x).count() as f64 + v.iter().filter(|y| *y == x).count() as f64 / 2.0).collect() };
    let (r, t) = (rank(&real), rank(&told));
    let mean = r.iter().sum::<f64>() / r.len() as f64;
    let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| (x - mean) * (y - mean)).sum::<f64>();
    let clear: Vec<usize> = (0..jobs.len()).filter(|&i| real[i].abs() >= 10).collect();
    println!("{} fights of {value} resources a side; {} with a clear winner, foretold {}%; rank correlation {:.2}", jobs.len(), clear.len(), clear.iter().filter(|&&i| (real[i] > 0) == (told[i] > 0)).count() * 100 / clear.len().max(1), dot(&r, &t) / (dot(&r, &r) * dot(&t, &t)).sqrt());
    println!("each army against all others: value left over theirs, fought and (foretold)");
    for (i, (name, _)) in armies.iter().enumerate() {
        let row: Vec<(i32, i32)> = (0..armies.len()).filter(|&o| o != i).map(|o| { let (a, b, s) = if o < i { (i, o, 1) } else { (o, i, -1) }; let j = a * (a - 1) / 2 + b; (real[j] * s, told[j] * s) }).collect();
        println!("{name:24}{:5}  {}", row.iter().map(|r| r.0).sum::<i32>() / row.len() as i32, row.iter().map(|r| format!("{:4}({:4})", r.0, r.1)).collect::<String>());
    }
}

/// One kind of soldier against another at equal cost in the open. Percent of its value the first has left, less that of the second.
fn bout(a: Kind, b: Kind, value: i32, age: u8, learnt: bool, kite: bool) -> i32 {
    use forecast::value as price;
    // Byzantines: they lack nothing, and what they have cheaper is not counted here.
    let mut s = setup(MapKind::Plains, 11, 400, &[(2, 0), (2, 1)]);
    s.seats.iter_mut().for_each(|s| s.ai = 0);
    let mut w = World::new(&s);
    for i in 0..w.map.res.len() { if w.map.res[i] != R_NONE { w.map.clear_res(i) } }
    w.map.terrain.fill(GRASS);
    w.map.height.fill(0);
    for p in 0..2 { for (i, t) in TECHS.iter().enumerate() { if i < age as usize || learnt && i > 2 && t.age <= age && civ_tech(2, i) { w.grant(p, i) } } }
    let mid = w.map.n * FP / 2;
    let ids = [(a, -1), (b, 1)].map(|(k, side)| (0..value / price(&BASE[k as usize].cost)).map(|i| w.add_unit((side > 0) as u8, k, mid + side * (5 * FP + i / 8 * 600), mid + (i % 8 * 2 - 7) * 350)).collect::<Vec<_>>());
    let act = |x: i32| Act::Move { x, y: mid, fx: 0, fy: 0, attack: true, width: 0 };
    w.step(&[(0, Command::Order { ids: ids[0].clone(), act: act(mid + 2 * FP), queued: false }), (1, Command::Order { ids: ids[1].clone(), act: act(mid - 2 * FP), queued: false })]);
    for t in 0..2400 {
        let mut cmds = vec![];
        // Each steps away while he reloads and somebody is close, and turns round to shoot.
        if kite && t % 5 == 0 {
            for p in 0..2 {
                if BASE[[a, b][p] as usize].range < 30 { continue }
                for e in ids[p].iter().filter_map(|&i| w.get(i)) {
                    let Some(f) = ids[1 - p].iter().filter_map(|&i| w.get(i)).min_by_key(|f| (dist(f.x - e.x, f.y - e.y), f.id)) else { continue };
                    let d = dist(f.x - e.x, f.y - e.y).max(1);
                    let away = matches!(e.order, Order::Go { attack: false, .. });
                    if e.cooldown > 6 && d < 3 * FP { cmds.push((p as u8, Command::Order { ids: vec![e.id], act: Act::Move { x: e.x + (e.x - f.x) * 2 * FP / d, y: e.y + (e.y - f.y) * 2 * FP / d, fx: 0, fy: 0, attack: false, width: 0 }, queued: false })) }
                    else if e.cooldown <= 6 && away { cmds.push((p as u8, Command::Order { ids: vec![e.id], act: Act::Target(f.id), queued: false })) }
                }
            }
        }
        w.step(&cmds);
    }
    let left = [0, 1].map(|p| ids[p].iter().filter_map(|&i| w.get(i)).map(|e| e.hp * 100 / w.stat(e).hp).sum::<i32>() / ids[p].len().max(1) as i32);
    left[0] - left[1]
}

fn even(value: u64) {
    let kinds = [Kind::Militia, Kind::Spearman, Kind::Archer, Kind::Skirmisher, Kind::Scout, Kind::Knight, Kind::Camel, Kind::HorseArcher, Kind::Mangonel, Kind::Eagle, Kind::SteppeLancer, Kind::CamelArcher, Kind::BattleElephant, Kind::ElephantArcher, Kind::Scorpion, Kind::HandCannoneer, Kind::BombardCannon];
    for (age, name) in [(1, "Feudal"), (2, "Castle"), (3, "Imperial")] { for learnt in [false, true] { for kite in [false, true] {
        let kinds: Vec<Kind> = kinds.into_iter().filter(|&k| BASE[k as usize].age <= age).collect();
        let jobs: Vec<(Kind, Kind)> = kinds.iter().flat_map(|&a| kinds.iter().map(move |&b| (a, b))).collect();
        let res = play_all(&jobs, |&(a, b)| if a == b { 0 } else { (bout(a, b, value as i32, age, learnt, kite) - bout(b, a, value as i32, age, learnt, kite)) / 2 });
        println!("{name}, {}, shooters {}: percent left, row less column", if learnt { "every upgrade" } else { "no upgrades" }, if kite { "stepping back" } else { "standing" });
        println!("{:14}{}   mean", "", kinds.iter().map(|k| format!("{:>8.7}", format!("{k:?}"))).collect::<String>());
        for (k, row) in kinds.iter().zip(res.chunks(kinds.len())) { println!("{:14}{}  {:5}", format!("{k:?}"), row.iter().map(|v| format!("{v:8}")).collect::<String>(), row.iter().sum::<i32>() / (kinds.len() as i32 - 1)) }
    } } }
}
