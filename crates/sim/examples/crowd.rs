use sim::*;
fn main() {
    let (mut close, mut n, mut res, mut vil, mut ms) = ([0u64; 2], [0u64; 2], [[0i64; 4]; 3], 0, 0.0);
    let runs = 12u64;
    for seed in 0..runs {
        let mut w = World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed, pop: 200, seats: (0..2).map(|i| Seat { civ: (seed as u8 + i) % 8, team: i, ai: 3, boost: 0 }).collect() });
        let t = std::time::Instant::now();
        for tick in 1..=24000u32 {
            w.step(&[]);
            if tick % 8000 == 0 { for p in &w.players { for r in 0..4 { res[tick as usize / 8000 - 1][r] += p.gathered[r] as i64 } } }
            if tick % 400 == 0 {
                let all: Vec<&Ent> = w.iter().filter(|e| !e.kind.is_building() && !e.kind.is_ship() && !e.kind.is_livestock()).collect();
                for e in &all {
                    let k = (e.kind != Kind::Villager) as usize;
                    n[k] += 1;
                    let near = all.iter().filter(|o| o.id != e.id && o.owner == e.owner).map(|o| dist(o.x - e.x, o.y - e.y)).min().unwrap_or(i32::MAX);
                    if near < [330, 560][k] { close[k] += 1 }
                }
            }
        }
        ms += t.elapsed().as_secs_f64() * 1000.0 / 24000.0;
        vil += w.iter().filter(|e| e.kind == Kind::Villager).count();
    }
    println!("villagers with another within 0.32 tile: {:.1}%   soldiers within 0.55 tile: {:.1}%", close[0] as f64 * 100.0 / n[0] as f64, close[1] as f64 * 100.0 / n[1] as f64);
    println!("gathered per player at 6:40, 13:20, 20:00: {:?}", res.map(|r| r.map(|x| x / (2 * runs as i64))));
    println!("villagers at 20 min {:.1}, {:.2} ms per tick", vil as f64 / (2 * runs) as f64, ms / runs as f64);
}
