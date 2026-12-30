//! Which soldier wins for the same money: `cargo run --release -p sim --example fights`. Each cell is what the row has left, less what
//! the column has left, in percent of what was spent; both sides have every technology of the age.
use sim::*;

const KINDS: [Kind; 8] = [Kind::Militia, Kind::Spearman, Kind::Archer, Kind::Skirmisher, Kind::Scout, Kind::Knight, Kind::Camel, Kind::HorseArcher];

fn fight(a: Kind, b: Kind, age: u8, budget: i32, swap: bool) -> i32 {
    let mut w = World::new(&Setup { map: MapKind::Plains, seed: 5, pop: 200, seats: (0..2).map(|i| Seat { civ: 0, team: i, ai: 0, boost: 0 }).collect() });
    // Traders have no bonus on land that would blur the picture.
    let traders = CIVS.iter().position(|c| c.name == "Venetians").unwrap();
    let known = (3..TECHS.len()).filter(|&i| TECHS[i].age <= age && !TECHS[i].fx.is_empty() && TECHS[i].at != Kind::Castle).fold(0u128, |m, i| m | 1 << i);
    for p in 0..2 { w.players[p].age = age; w.players[p].stats = derive(traders, age, known, 0).0 }
    let c = w.map.n / 2;
    for y in c - 14..c + 14 { for x in c - 14..c + 14 { let t = w.map.idx(x, y); w.map.res[t] = R_NONE; w.map.terrain[t] = GRASS; w.map.height[t] = 0; } }
    w.map.version += 1;
    let cost = |k: Kind| BASE[k as usize].cost.iter().sum::<i32>();
    let mut line = |p: u8, k: Kind, x: i32| -> (Vec<u32>, i32) {
        let n = (budget + cost(k) / 2) / cost(k);
        ((0..n).map(|i| w.add_unit(p, k, (c + x) * FP + x.signum() * (i / 8) * 1100, c * FP + (i % 8 - 4) * 1100)).collect(), n * w.players[p as usize].stats[k as usize].hp)
    };
    let (l, r) = if swap { (1, 0) } else { (0, 1) };
    let ((ua, ha), (ub, hb)) = (line(l, a, -5), line(r, b, 5));
    let go = |ids: &[u32], x: i32| Command::Order { ids: ids.to_vec(), act: Act::Move { x: (c + x) * FP, y: c * FP, fx: 0, fy: 0, attack: true, width: 0 }, queued: false };
    w.step(&[(l, go(&ua, 5)), (r, go(&ub, -5))]);
    for _ in 0..3000 { w.step(&[]) }
    let left = |ids: &[u32], all: i32| ids.iter().filter_map(|&i| w.get(i)).map(|e| e.hp).sum::<i32>() * 100 / all;
    left(&ua, ha) - left(&ub, hb)
}

fn main() {
    for age in 1..4 {
        println!("\n{:12}{}", ["", "Feudal", "Castle", "Imperial"][age as usize], KINDS.map(|k| format!("{:>12}", format!("{k:?}"))).concat());
        for a in KINDS.into_iter().filter(|&k| BASE[k as usize].age <= age) {
            let row = KINDS.map(|b| if a == b || BASE[b as usize].age > age { None } else { Some((fight(a, b, age, 1600, false) + fight(a, b, age, 1600, true)) / 2) });
            let n = row.iter().flatten().count() as i32;
            println!("{:12}{}   mean {:+}", format!("{a:?}"), row.map(|v| format!("{:>12}", v.map_or("".into(), |v| format!("{v:+}")))).concat(), row.iter().flatten().sum::<i32>() / n);
        }
    }
}
