//! What each resource is worth in computer matches: `cargo run --release -p sim --example worth`. Prints what a villager brings in per
//! minute, walking included, the market price, and how much of the map's supply is used up, by part of the match.
use sim::{map::{stock_of, SC}, *};

fn main() {
    let jobs: Vec<(u64, u8)> = (0..12).map(|s| (s, [2, 4, 6][s as usize % 3])).collect();
    // For each quarter of an hour: villager ticks, gathered, sum of prices and count, share of the first supply left and count.
    let parts: Vec<_> = std::thread::scope(|s| jobs.iter().map(|&(seed, n)| s.spawn(move || {
        let mut w = World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed, pop: 200, seats: (0..n).map(|i| Seat { civ: (seed as u8 * 5 + i * 7) % CIVS.len() as u8, team: i % 2, ai: 3, boost: 0 }).collect() });
        let supply = |w: &World| (0..w.map.res.len()).filter(|&t| w.map.res[t] != 0).fold([0i64; 4], |mut v, t| { v[stock_of(w.map.res[t])] += w.map.amount[t] as i64; v });
        let first = supply(&w);
        let mut out = [([0i64; 4], [0i64; 4], [0i64; 4], 0i64, [0i64; 4]); 4];
        let mut had = [0i64; 4];
        while w.over.is_none() && w.tick < 60 * 1200 {
            w.step(&[]);
            if w.tick % 20 != 0 { continue }
            let o = &mut out[(w.tick as usize / 18000).min(3)];
            for e in w.iter().filter(|e| e.kind == Kind::Villager) {
                match e.order { Order::Gather { r, .. } => o.0[stock_of(r)] += 1, Order::DropOff(_) => o.0[stock_of(e.carry_res)] += 1, Order::Farm(_) | Order::Butcher(_) => o.0[FOOD] += 1, _ => {} }
            }
            let got = w.players.iter().fold([0i64; 4], |mut v, p| { for r in 0..4 { v[r] += p.gathered[r] as i64 } v });
            for r in 0..4 { o.1[r] += got[r] - had[r]; o.2[r] += w.market.price[r] as i64 }
            had = got;
            o.3 += 1;
            if w.tick % 1200 == 0 { let now = supply(&w); for r in 0..4 { o.4[r] = 100 - now[r] * 100 / first[r].max(1) } }
        }
        (out, first.map(|v| v / SC as i64 / n as i64), w.tick / 1200)
    })).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
    println!("minutes played: {:?}", parts.iter().map(|p| p.2).collect::<Vec<_>>());
    println!("supply on the map per player [food, wood, gold, stone]: {:?}", (0..4).map(|r| parts.iter().map(|p| p.1[r]).sum::<i64>() / parts.len() as i64).collect::<Vec<_>>());
    for q in 0..4 {
        let sum = |f: &dyn Fn(&([i64; 4], [i64; 4], [i64; 4], i64, [i64; 4])) -> i64| parts.iter().map(|p| f(&p.0[q])).sum::<i64>();
        let secs = sum(&|o| o.3).max(1);
        let played = parts.iter().filter(|p| p.0[q].3 > 0).count().max(1) as i64;
        println!("from minute {:2}: per villager and minute {:?}, price {:?}, gathered {:?}, percent of the supply gone {:?}", q * 15,
            (0..4).map(|r| sum(&|o| o.1[r]) * 60 / sum(&|o| o.0[r]).max(1)).collect::<Vec<_>>(), (0..4).map(|r| sum(&|o| o.2[r]) / secs).collect::<Vec<_>>(),
            (0..4).map(|r| sum(&|o| o.1[r])).collect::<Vec<_>>(), (0..4).map(|r| sum(&|o| o.4[r]) / played).collect::<Vec<_>>());
    }
}
