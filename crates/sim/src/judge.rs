//! How well `forecast` foresees real fights: `cargo test --release -p sim judge -- --ignored --nocapture`.
use crate::{ai::*, data::*, forecast::*, map::*, world::*, Act, Command};
use std::sync::{atomic::{AtomicUsize, Ordering}, Mutex};

const CIV: usize = 11;

/// Thousandths of their value the first side has left less what the second has, both handled by a good player.
fn fight(army: [&[(Kind, i32)]; 2], stats: &[Stats; KINDS], age: u8, seed: u64, swap: bool) -> i32 {
    let mut w = World::new(&Setup { map: crate::MapKind::Plains, size: Default::default(), rules: Default::default(), seed, pop: 200, seats: (0..2).map(|i| Seat { civ: CIV as u8, team: i, ai: 0, boost: 0 }).collect() });
    for p in 0..2 { w.players[p].age = age; w.players[p].stats = *stats }
    let c = w.map.n / 2;
    for y in c - 20..c + 20 { for x in c - 20..c + 20 { let t = w.map.idx(x, y); w.map.res[t] = R_NONE; w.map.terrain[t] = GRASS; w.map.height[t] = 0; } }
    w.map.version += 1;
    let sides = if swap { [1usize, 0] } else { [0, 1] };
    let mut ids: [Vec<u32>; 2] = Default::default();
    for (i, &p) in sides.iter().enumerate() {
        let dir = if p == 0 { -1 } else { 1 };
        // Men at arms in front, shooters behind.
        let mut men: Vec<Kind> = army[i].iter().flat_map(|&(k, n)| (0..(n + 50) / 100).map(move |_| k)).collect();
        men.sort_by_key(|&k| stats[k as usize].range);
        for (j, k) in men.into_iter().enumerate() { let j = j as i32; ids[i].push(w.add_unit(p as u8, k, c * FP + dir * (5 * FP + j / 10 * 900), c * FP + (j % 10 - 5) * 900)) }
    }
    let ai = AiState::new(3);
    let go = |ids: &[u32], x: i32| Command::Order { ids: ids.to_vec(), act: Act::Move { x: c * FP + x * FP, y: c * FP, fx: 0, fy: 0, attack: true, width: 0 }, queued: false };
    let orders: Vec<(u8, Command)> = sides.iter().enumerate().map(|(i, &p)| (p as u8, go(&ids[i], if p == 0 { 5 } else { -5 }))).collect();
    w.step(&orders);
    for t in 0..960 {
        w.step(&[]);
        if t % 10 != 0 { continue }
        let now = |i: usize| -> Vec<Body> { ids[i].iter().filter_map(|&u| w.get(u)).map(body).collect() };
        let men = [now(0), now(1)];
        if men.iter().any(|m| m.is_empty()) { break }
        for i in 0..2 {
            let p = sides[i] as u8;
            w.skirmish(p, &ai, &men[i], &men[1 - i]);
            w.harry(p, &ai, &men[i], &men[1 - i]);
            w.duck(p, &ai, &men[i]);
            let idle: Vec<u32> = men[i].iter().filter(|m| m.order == Order::Idle).map(|m| m.id).collect();
            if !idle.is_empty() { let f = men[1 - i][0]; w.run(p, Command::Order { ids: idle, act: Act::Move { x: f.x, y: f.y, fx: 0, fy: 0, attack: true, width: 0 }, queued: false }) }
        }
    }
    let left = |i: usize| -> i32 { let v = |u: u32| w.get(u).map_or(0, |e| value(&stats[e.kind as usize].cost) * e.hp / stats[e.kind as usize].hp); let all: i32 = army[i].iter().map(|&(k, n)| value(&stats[k as usize].cost) * ((n + 50) / 100)).sum(); ids[i].iter().map(|&u| v(u)).sum::<i32>() * 1000 / all.max(1) };
    left(0) - left(1)
}

#[test]
#[ignore = "takes a minute and only prints"]
fn judge() {
    let kinds: Vec<Kind> = ALL[..TOWN].iter().copied().filter(|&k| k.is_military() && !k.is_ship() && k != Kind::Monk && k != Kind::Ram && k != Kind::Trebuchet).collect();
    let mut jobs: Vec<(u8, [Vec<(Kind, i32)>; 2], bool)> = vec![];
    let known = |age: u8| TECHS.iter().enumerate().filter(|(_, t)| t.age <= age && t.at != Kind::Castle && !t.fx.is_empty()).map(|t| t.0).collect::<TechSet>();
    let stats: Vec<Box<[Stats; KINDS]>> = (0..4).map(|a| Box::new(derive(CIV, a, known(a), 0).0)).collect();
    for age in 1..4u8 {
        let of = |k: Kind, v: i32| (k, v * 100 / value(&stats[age as usize][k as usize].cost));
        let can: Vec<Kind> = kinds.iter().copied().filter(|&k| BASE[k as usize].age <= age).collect();
        for (i, &a) in can.iter().enumerate() { for &b in &can[i + 1..] { jobs.push((age, [vec![of(a, 2000)], vec![of(b, 2000)]], false)) } }
        let mut r = 12345u64 + age as u64;
        let mut next = |n: usize| { r = r.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (r >> 33) as usize % n };
        for _ in 0..1500 { let (one, two) = { let a = 1200 + next(12) as i32 * 300; (a, a * [25, 35, 50, 60, 70, 80, 90, 100, 110, 120, 140, 160, 200, 280, 400][next(15)] / 100) }; let mut mix = |worth: i32| { let v = [next(8), next(8), next(8)].map(|n| n as i32 + 1); let s: i32 = v.iter().sum(); v.iter().map(|n| of(can[next(can.len())], worth * n / s)).filter(|q| q.1 >= 50).collect::<Vec<_>>() }; let m = [mix(one), mix(two)]; jobs.push((age, m, true)) }
    }
    let (at, out) = (AtomicUsize::new(0), Mutex::new(vec![]));
    std::thread::scope(|s| for _ in 0..10 { s.spawn(|| loop {
        let i = at.fetch_add(1, Ordering::Relaxed);
        let Some((age, a, _)) = jobs.get(i) else { return };
        let st = &stats[*age as usize];
        let real = (fight([&a[0], &a[1]], st, *age, 5, false) + fight([&a[0], &a[1]], st, *age, 6, true)) / 2;
        let q = |v: &[(Kind, i32)]| v.iter().map(|&(k, n)| Squad { s: &st[k as usize], n: (n + 50) / 100 * 100 }).collect::<Vec<_>>();
        out.lock().unwrap().push((i, real, margin([&q(&a[0]), &q(&a[1])], [100; 2])));
    }); });
    let v = out.into_inner().unwrap();
    for mixed in [false, true] { for age in 1..4 {
        let u: Vec<(f64, f64)> = v.iter().filter(|x| jobs[x.0].0 == age && jobs[x.0].2 == mixed).map(|x| (x.1 as f64, x.2 as f64)).collect();
        let n = u.len() as f64;
        let (mx, my) = (u.iter().map(|x| x.0).sum::<f64>() / n, u.iter().map(|x| x.1).sum::<f64>() / n);
        let c = |f: &dyn Fn(&(f64, f64)) -> f64| u.iter().map(f).sum::<f64>();
        let r = c(&|x| (x.0 - mx) * (x.1 - my)) / (c(&|x| (x.0 - mx).powi(2)) * c(&|x| (x.1 - my).powi(2))).sqrt();
        println!("{} age {age}: {} fights, correlation {r:.2}, mean miss {:.0}, wrong winner {:.0}%", if mixed { "mixed" } else { "plain" }, u.len(), c(&|x| (x.0 - x.1).abs()) / n, c(&|x| (x.0 * x.1 < 0.0 && x.0.abs() > 100.0) as i32 as f64) * 100.0 / n);
    } }
    for age in 2..4 {
        println!("age {age}: kind, real mean, foreseen mean over all plain fights");
        let mut rows: Vec<(i32, i32, Kind)> = kinds.iter().map(|&k| {
            let of = |f: &dyn Fn(&(usize, i32, i32)) -> i32| { let u: Vec<i32> = v.iter().filter(|x| jobs[x.0].0 == age && !jobs[x.0].2).filter_map(|x| if jobs[x.0].1[0][0].0 == k { Some(f(x)) } else if jobs[x.0].1[1][0].0 == k { Some(-f(x)) } else { None }).collect(); u.iter().sum::<i32>() / u.len().max(1) as i32 };
            (of(&|x| x.1), of(&|x| x.2), k)
        }).collect();
        rows.sort_by_key(|r| r.1 - r.0);
        for (a, b, k) in rows { println!("  {:16} {a:+5} {b:+5}  {:+5}", format!("{k:?}"), b - a) }
    }
}

const TOWN: usize = Kind::TownCenter as usize;

/// The common soldiers against each other for the same money, gold at what it is worth in that age: percent left, row less column.
#[test]
#[ignore = "only prints"]
fn core() {
    use Kind::*;
    let kinds = [Militia, Spearman, Archer, Skirmisher, Scout, Knight, Camel, HorseArcher];
    for (age, gold) in [(1u8, 125), (2, 150), (3, 200)] {
        let known = TECHS.iter().enumerate().filter(|(_, t)| t.age <= age && t.at != Castle && !t.fx.is_empty()).map(|t| t.0).collect::<TechSet>();
        let st = derive(CIV, age, known, 0).0;
        let n = |k: Kind| { let c = st[k as usize].cost; 240_000 / (c[0] + c[1] + c[2] * gold / 100) };
        println!("age {age}   {}", kinds.map(|k| format!("{:>12}", format!("{k:?}"))).concat());
        for a in kinds.into_iter().filter(|&k| BASE[k as usize].age <= age) {
            let row = kinds.map(|b| (a != b && BASE[b as usize].age <= age).then(|| (0..4).map(|s| fight([&[(a, n(a))], &[(b, n(b))]], &st, age, 5 + s, s % 2 == 1)).sum::<i32>() / 40));
            println!("{:12}{}  mean {:+}", format!("{a:?}"), row.map(|v| format!("{:>12}", v.map_or("".into(), |v| format!("{v:+}")))).concat(), row.iter().flatten().sum::<i32>() / row.iter().flatten().count() as i32);
        }
    }
}
