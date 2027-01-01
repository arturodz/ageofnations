//! Engines, charges and siege towers against walls, towers, castles and whoever comes for them.
use sim::*;

/// Two Byzantines on flat, empty ground in the middle of the map, which is returned.
fn field() -> (World, i32, i32) {
    let mut w = World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 5, pop: 500, seats: (0..2).map(|i| Seat { civ: 2, team: i, ai: 0, boost: 0 }).collect() });
    w.tame();
    let c = w.map.n / 2;
    for t in 0..w.map.res.len() { let (x, y) = w.map.xy(t); if (x - c).abs() < 24 && (y - c).abs() < 24 { if w.map.res[t] != 0 { w.map.clear_res(t) } w.map.cover[t] = 0 } }
    w.map.height.fill(0);
    (w, c * FP, c * FP)
}
fn run(w: &mut World, n: u32) { for _ in 0..n { w.step(&[]) } }
fn target(ids: &[u32], at: u32) -> (u8, Command) { (0, Command::Order { ids: ids.to_vec(), act: Act::Target(at), queued: false }) }

#[test]
fn a_petard_is_gone_with_the_wall_and_never_goes_off_by_itself() {
    let (mut w, x, y) = field();
    let wall: Vec<u32> = (-2..=2).map(|i| w.add_building(1, Kind::Wall, x / FP + 4, y / FP + i, true)).collect();
    let men: Vec<u32> = (0..2).map(|i| w.add_unit(0, Kind::Petard, x, y + i * FP)).collect();
    let foe = w.add_unit(1, Kind::Militia, x + 2 * FP, y - 3 * FP);
    w.get_mut(foe).unwrap().stance = Stance::Passive;
    run(&mut w, 100);
    assert!(men.iter().all(|i| w.get(*i).is_some()), "nobody told them to");
    w.step(&[target(&men, wall[2])]);
    run(&mut w, 300);
    assert!(men.iter().all(|i| w.get(*i).is_none()) && w.get(wall[2]).is_none(), "two of them for a stone wall");
    let hurt = |i: usize| { let b = w.get(wall[i]).unwrap(); w.stat(b).hp - b.hp };
    assert!(hurt(1) > 0 && hurt(0) == 0, "the stones beside it are shaken, no others: {} {}", hurt(1), hurt(0));
}

#[test]
fn a_siege_tower_puts_people_down_behind_the_wall() {
    let (mut w, x, y) = field();
    let wall: Vec<u32> = (-20..=20).flat_map(|i| [4, 5].map(|d| (i, d))).map(|(i, d)| w.add_building(1, Kind::Wall, x / FP + d, y / FP + i, true)).collect();
    let tower = w.add_unit(0, Kind::SiegeTower, x, y);
    let (foot, rider): (Vec<u32>, u32) = ((0..11).map(|i| w.add_unit(0, [Kind::Militia, Kind::Archer][i as usize % 2], x - 3 * FP, y + (i - 5) * 500)).collect(), w.add_unit(0, Kind::Knight, x - 4 * FP, y));
    w.step(&[target(&[&foot[..], &[rider]].concat(), tower)]);
    run(&mut w, 200);
    let inside = |w: &World| foot.iter().filter(|i| w.get(**i).unwrap().inside == tower).count();
    assert_eq!((inside(&w), w.get(rider).unwrap().inside), (10, 0), "ten on foot, and nobody on horseback");
    // Those on board are where the tower is, and out of reach.
    w.step(&[(0, Command::Order { ids: vec![tower], act: Act::Move { x, y: y + 5 * FP, fx: 0, fy: 0, attack: false, width: 0 }, queued: false })]);
    run(&mut w, 120);
    let (t, g) = (w.get(tower).unwrap(), w.get(w.get(tower).unwrap().guests[0]).unwrap());
    assert!((t.x, t.y) == (g.x, g.y) && t.y > y + 4 * FP);
    w.step(&[target(&[tower], wall[40])]);
    run(&mut w, 300);
    assert_eq!(inside(&w), 0);
    assert_eq!(foot.iter().filter(|i| w.get(**i).unwrap().x >= x + 6 * FP).count(), 10, "over two rows of wall");
    assert!(w.get(tower).unwrap().x < x + 4 * FP && wall.iter().all(|i| w.get(*i).is_some()));
}

#[test]
fn whoever_is_in_a_siege_tower_gets_out_of_its_wreck_and_out_of_the_hands_of_monks() {
    let (mut w, x, y) = field();
    for how in 0..2 {
        let tower = w.add_unit(0, Kind::SiegeTower, x, y);
        let foot: Vec<u32> = (0..3).map(|i| w.add_unit(0, Kind::Militia, x - FP, y + i * 500)).collect();
        w.step(&[target(&foot, tower)]);
        run(&mut w, 100);
        assert_eq!(w.get(tower).unwrap().guests.len(), 3);
        if how == 0 { w.step(&[(0, Command::Delete { ids: vec![tower] })]) } else {
            w.players[1].res = [1000; 4];
            w.grant(1, TECHS.iter().position(|t| t.name == "Redemption").unwrap());
            let monk = w.add_unit(1, Kind::Monk, x + 6 * FP, y);
            w.step(&[(1, Command::Order { ids: vec![monk], act: Act::Target(tower), queued: false })]);
            for _ in 0..600 { w.step(&[]); if w.get(tower).unwrap().owner == 1 { break } }
            assert_eq!(w.get(tower).unwrap().owner, 1);
        }
        assert!(foot.iter().all(|i| w.get(*i).is_some_and(|e| e.inside == 0 && e.owner == 0)));
        for i in foot { w.step(&[(0, Command::Delete { ids: vec![i] })]) }
    }
}

const VALUE: i32 = 2000;
fn many(k: Kind, value: i32) -> i32 { (value / forecast::value(&BASE[k as usize].cost)).max(1) }
/// Health left of a group, in percent of what it began with.
fn left(w: &World, ids: &[u32]) -> i32 { ids.iter().filter_map(|i| w.get(*i)).map(|e| e.hp * 100 / w.stat(e).hp).sum::<i32>() / ids.len() as i32 }
/// Engines worth `VALUE` sent at a building from sixteen tiles away: game seconds until it is down, and how much of their value is lost by then.
fn breaks(k: Kind, b: Kind, late: bool) -> Option<(i32, i32)> {
    let (mut w, x, y) = field();
    if late { for p in 0..2 { for (i, t) in TECHS.iter().enumerate() { if t.at != Kind::Castle && !t.fx.is_empty() && civ_tech(2, i) { w.grant(p, i) } } } }
    let at = w.add_building(1, b, x / FP + 8, y / FP, true);
    let n = many(k, VALUE);
    let ids: Vec<u32> = (0..n).map(|i| w.add_unit(0, k, x - 8 * FP - i / 8 * FP, y + (i % 8 - 4) * FP)).collect();
    w.step(&[target(&ids, at)]);
    let end = (0..9000).find(|_| { w.step(&[]); w.get(at).is_none() })?;
    Some((end / GSEC, 100 - left(&w, &ids)))
}
/// What is left of both sides, in percent, when engines meet soldiers of the same value who come straight at them.
fn meets(k: Kind, foe: Kind) -> [i32; 2] {
    let (mut w, x, y) = field();
    let (n, m) = (many(k, VALUE), many(foe, VALUE));
    let mut line = |p: u8, k: Kind, n: i32, s: i32| -> Vec<u32> { (0..n).map(|i| w.add_unit(p, k, x + s * (8 * FP + i / 10 * FP), y + (i % 10 - 5) * FP)).collect() };
    let (a, b) = (line(0, k, n, -1), line(1, foe, m, 1));
    let go = |p: u8, ids: &[u32], to: i32| (p, Command::Order { ids: ids.to_vec(), act: Act::Move { x: to, y, fx: 0, fy: 0, attack: true, width: 0 }, queued: false });
    w.step(&[go(0, &a, x + 8 * FP), go(1, &b, x - 8 * FP)]);
    for _ in 0..1500 { w.step(&[]); if [&a, &b].iter().any(|v| v.iter().all(|i| w.get(*i).is_none())) { break } }
    [left(&w, &a), left(&w, &b)]
}
const ENGINES: [Kind; 6] = [Kind::Ram, Kind::Mangonel, Kind::Scorpion, Kind::Trebuchet, Kind::BombardCannon, Kind::Petard];

/// `cargo test --release -p sim --test siege review -- --ignored --nocapture`
#[test]
#[ignore = "only prints"]
fn review() {
    for late in [false, true] {
        println!("{VALUE} of each against buildings{}: seconds to bring it down, percent lost", if late { ", everything learnt" } else { "" });
        for k in ENGINES { println!("{:16} {}", k.name(), [Kind::Palisade, Kind::Wall, Kind::Gate, Kind::House, Kind::Tower, Kind::TownCenter, Kind::Castle].map(|b| format!("{} {}", b.name(), breaks(k, b, late).map_or("-".into(), |(t, l)| format!("{t}s {l}%")))).join("  ")) }
    }
    println!("{VALUE} against {VALUE}: percent left of each");
    for k in ENGINES { println!("{:16} {}", k.name(), [Kind::Militia, Kind::Spearman, Kind::Archer, Kind::Knight, Kind::Scout, Kind::Mangonel, Kind::BombardCannon].map(|f| format!("{} {:?}", f.name(), meets(k, f))).join("  ")) }
}

#[test]
fn engines_do_what_they_are_for() {
    for k in [Kind::Ram, Kind::Trebuchet, Kind::BombardCannon] {
        let (wall, castle) = (breaks(k, Kind::Wall, false).unwrap(), breaks(k, Kind::Castle, false).unwrap());
        assert!(wall.1 < 5 && castle.1 < 30 && castle.0 < 120, "{k:?} {wall:?} {castle:?}");
    }
    let (ram, petard, dear) = (breaks(Kind::Ram, Kind::Wall, false).unwrap(), breaks(Kind::Petard, Kind::Wall, false).unwrap(), breaks(Kind::Petard, Kind::Castle, false).unwrap());
    assert!(petard.0 < ram.0 && petard.1 < 15 && dear.1 > 50, "a charge is quick at a wall and dear at a castle: {ram:?} {petard:?} {dear:?}");
    assert!(breaks(Kind::Mangonel, Kind::Castle, false).is_none_or(|b| b.1 > 20), "a castle reaches mangonels");
    for k in ENGINES { for foe in [Kind::Militia, Kind::Knight] { let [us, them] = meets(k, foe); assert!(us == 0 && them > 0, "{k:?} alone against {foe:?}: {us} {them}") } }
    for k in [Kind::Mangonel, Kind::Scorpion] { let [us, them] = meets(k, Kind::Archer); assert!(us > 50 && them == 0, "{k:?} {us} {them}") }
}
