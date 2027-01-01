// Miners sent to one outcrop with a camp on one side: how close they stand and what they bring in.
use sim::*;
fn main() {
    for n in [8, 12, 17] {
        let (mut near, mut all, mut gold, mut sides) = (0i32, 0, 0, 0);
        for seed in 0..10u64 {
            let mut w = World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed, pop: 200, seats: (0..2).map(|i| Seat { civ: i, team: i, ai: 0, boost: 0 }).collect() });
            let (hx, hy) = w.iter().find(|e| e.owner == 0 && e.kind == Kind::TownCenter).map(|e| (e.x, e.y)).unwrap();
            let t = (0..w.map.res.len()).filter(|t| w.map.res[*t] == sim::map::R_GOLD).min_by_key(|t| { let p = w.map.xy(*t); dist(p.0 * FP - hx, p.1 * FP - hy) }).unwrap();
            let (tx, ty) = w.map.xy(t);
            let ids: Vec<u32> = (0..n).map(|i| w.add_unit(0, Kind::Villager, hx + 3 * FP, hy + (i - n / 2) * 300)).collect();
            // The camp on the side of the town, as a player would put it.
            let camp = (-5..=4).flat_map(|y| (-5..=4).map(move |x| (tx + x, ty + y))).filter(|c| w.can_place(0, Kind::MiningCamp, c.0, c.1)).min_by_key(|c| { let (x, y) = (c.0 * FP + FP - tx * FP - FP / 2, c.1 * FP + FP - ty * FP - FP / 2); dist(x, y) * 3 + dist(c.0 * FP + FP - hx, c.1 * FP + FP - hy) }).unwrap();
            w.add_building(0, Kind::MiningCamp, camp.0, camp.1, true);
            w.step(&[(0, Command::Order { ids: ids.clone(), act: Act::Gather(t as u32), queued: false })]);
            let g = w.players[0].gathered[2];
            for k in 0..3000 {
                w.step(&[]);
                if k % 100 == 99 {
                    let v: Vec<(i32, i32)> = ids.iter().filter_map(|i| w.get(*i)).filter(|e| e.anim == Anim::Work).map(|e| (e.x, e.y)).collect();
                    all += v.len();
                    near += v.iter().enumerate().map(|(i, a)| v.iter().enumerate().filter(|(j, _)| i != *j).map(|(_, b)| dist(a.0 - b.0, a.1 - b.1)).min().unwrap_or(1024).min(1024)).sum::<i32>();
                    let mut c: Vec<_> = v.iter().map(|p| (p.0 / FP, p.1 / FP)).collect(); c.sort(); c.dedup(); sides += c.len();
                }
            }
            gold += w.players[0].gathered[2] - g;
        }
        println!("{n} miners: nearest neighbour {:.2} tile, on {:.1} tiles for {:.1} working, gold {}", near as f64 / 1024.0 / all as f64, sides as f64 / 300.0, all as f64 / 300.0, gold / 10);
    }
}
