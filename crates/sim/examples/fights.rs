//! Which soldier wins for the same worth of resources: `cargo run --release -p sim --example fights`. Each cell is what the row has left, less what
//! the column has left, in percent of what was spent; both sides have every technology of the age. The last lines say how much must be
//! spent on a counter to stop knights worth 100.
use sim::*;

const KINDS: [Kind; 8] = [Kind::Militia, Kind::Spearman, Kind::Archer, Kind::Skirmisher, Kind::Scout, Kind::Knight, Kind::Camel, Kind::HorseArcher];

/// What 10 food, wood, gold and stone are worth in wood, by age. Work alone makes them nearly equal (see `worth`), but gold runs out:
/// later it is worth what trade and the market ask for it.
const WORTH: [[i32; 4]; 4] = [[15, 10, 10, 12], [15, 10, 12, 12], [15, 10, 20, 15], [15, 10, 35, 15]];
fn cost(k: Kind, age: u8) -> i32 { BASE[k as usize].cost.iter().zip(WORTH[age as usize]).map(|(c, w)| c * w).sum() }

fn fight(a: Kind, b: Kind, age: u8, [first, second]: [i32; 2], swap: bool) -> i32 {
    let mut w = World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 5, pop: 200, seats: (0..2).map(|i| Seat { civ: 0, team: i, ai: 0, boost: 0 }).collect() });
    // Traders have no bonus on land that would blur the picture.
    let traders = CIVS.iter().position(|c| c.name == "Venetians").unwrap();
    let known = (3..TECHS.len()).filter(|&i| TECHS[i].age <= age && !TECHS[i].fx.is_empty() && TECHS[i].at != Kind::Castle).collect::<TechSet>();
    for p in 0..2 { w.players[p].age = age; w.players[p].stats = derive(traders, age, known, 0).0 }
    let c = w.map.n / 2;
    for y in c - 14..c + 14 { for x in c - 14..c + 14 { let t = w.map.idx(x, y); w.map.res[t] = R_NONE; w.map.terrain[t] = GRASS; w.map.height[t] = 0; } }
    w.map.version += 1;
    let mut line = |p: u8, k: Kind, x: i32, budget: i32| -> (Vec<u32>, i32) {
        let n = (budget + cost(k, age) / 2) / cost(k, age);
        ((0..n).map(|i| w.add_unit(p, k, (c + x) * FP + x.signum() * (i / 8) * 1100, c * FP + (i % 8 - 4) * 1100)).collect(), n * w.players[p as usize].stats[k as usize].hp)
    };
    let (l, r) = if swap { (1, 0) } else { (0, 1) };
    let ((ua, ha), (ub, hb)) = (line(l, a, -5, first), line(r, b, 5, second));
    let go = |ids: &[u32], x: i32| Command::Order { ids: ids.to_vec(), act: Act::Move { x: (c + x) * FP, y: c * FP, fx: 0, fy: 0, attack: true, width: 0 }, queued: false };
    w.step(&[(l, go(&ua, 5)), (r, go(&ub, -5))]);
    for _ in 0..3000 { w.step(&[]) }
    let left = |ids: &[u32], all: i32| ids.iter().filter_map(|&i| w.get(i)).map(|e| e.hp).sum::<i32>() * 100 / all;
    left(&ua, ha) - left(&ub, hb)
}

fn main() {
    for age in 1..4 {
        let knights = |n: i32| n * cost(Kind::Knight, age);
        println!("\n{:12}{}", ["", "Feudal", "Castle", "Imperial"][age as usize], KINDS.map(|k| format!("{:>12}", format!("{k:?}"))).concat());
        for a in KINDS.into_iter().filter(|&k| BASE[k as usize].age <= age) {
            let row = KINDS.map(|b| if a == b || BASE[b as usize].age > age { None } else { Some((fight(a, b, age, [knights(12); 2], false) + fight(a, b, age, [knights(12); 2], true)) / 2) });
            let n = row.iter().flatten().count() as i32;
            println!("{:12}{}   mean {:+}", format!("{a:?}"), row.map(|v| format!("{:>12}", v.map_or("".into(), |v| format!("{v:+}")))).concat(), row.iter().flatten().sum::<i32>() / n);
        }
        for a in [Kind::Spearman, Kind::Camel, Kind::Militia, Kind::Archer].into_iter().filter(|_| age > 1) {
            let need = (30..400).step_by(10).find(|p| fight(a, Kind::Knight, age, [knights(15) * p / 100, knights(15)], false) + fight(a, Kind::Knight, age, [knights(15) * p / 100, knights(15)], true) > 0);
            // Buildings that must train without a pause against one stable of knights.
            let pace = |k: Kind| cost(k, age) as f32 / BASE[k as usize].time as f32;
            println!("{a:?} to stop knights worth 100: {need:?}, buildings per stable: {:?}", need.map(|n| (n as f32 / 10.0 * pace(Kind::Knight) / pace(a)).round() / 10.0));
        }
    }
}
