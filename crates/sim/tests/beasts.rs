//! Animals: what every player gets of them, and how each sort behaves.
use sim::*;

fn world(map: MapKind, size: Size, players: u8, seed: u64, ai: u8) -> World {
    World::new(&Setup { map, size, rules: Default::default(), seed, pop: 200, seats: (0..players).map(|i| Seat { civ: i, team: i, ai, boost: 0 }).collect() })
}
fn run(w: &mut World, n: u32) { for _ in 0..n { w.step(&[]) } }
fn order(w: &mut World, ids: &[u32], act: Act) { w.step(&[(0, Command::Order { ids: ids.to_vec(), act, queued: false })]) }

/// Flat, empty ground far from everybody and without the animals of the map, and its middle.
fn field() -> (World, i32, i32) {
    let mut w = world(MapKind::Plains, Size::Standard, 2, 5, 0);
    w.tame();
    let c = w.map.n / 2;
    for t in 0..w.map.res.len() {
        let (x, y) = w.map.xy(t);
        if (x - c).abs() < 16 && (y - c).abs() < 16 { if w.map.res[t] != 0 { w.map.clear_res(t) } w.map.cover[t] = 0 }
    }
    w.map.height.fill(0);
    (w, c * FP, c * FP)
}

#[test]
fn everybody_gets_the_same_animals_equally_far_away_on_every_map() {
    let check = |map: MapKind| for size in SIZES { for (players, seeds) in [(2, 0..3), (3, 0..1), (4, 0..1), (8, 0..1)] { for seed in seeds {
        let (m, starts) = generate(map, size, players, seed);
        let what = format!("{map:?} {size:?} {players} {seed}");
        let dens = beasts::stock(&m, map, &starts, seed);
        let gap = |d: &beasts::Den, p: usize| dist(d.x - starts[p].0 - 2, d.y - starts[p].1 - 2);
        let of = |p: usize| dens.iter().filter(|d| d.of == p).collect::<Vec<_>>();
        let first = of(0);
        assert!(first.iter().any(|d| d.kind == fauna(map).prey[0]), "{what}: no game");
        for p in 0..players {
            let mine = of(p);
            assert_eq!(mine.iter().map(|d| d.kind).collect::<Vec<_>>(), first.iter().map(|d| d.kind).collect::<Vec<_>>(), "{what}");
            for (a, b) in mine.iter().zip(&first) {
                assert!((gap(a, p) - gap(b, 0)).abs() <= 5, "{what}: {a:?} {b:?}");
                assert!(m.open(m.idx(a.x, a.y), BEAST_DOM), "{what}");
                let hunts = a.kind.beast().unwrap().way == Way::Hunts;
                for q in 0..players { assert!(!hunts || gap(a, q) >= beasts::QUIET - 2, "{what}: {a:?} beside a town") }
            }
        }
    } } };
    std::thread::scope(|s| for part in MAP_KINDS.chunks(5) { s.spawn(move || part.iter().for_each(|&m| check(m))); });
}

#[test]
fn a_match_begins_with_the_breeds_of_its_map_and_pastures_offer_no_others() {
    for map in MAP_KINDS {
        let w = world(map, Size::Standard, 2, 3, 0);
        let f = fauna(map);
        for p in 0..2 {
            let food: i32 = w.iter().filter(|a| a.owner == p && a.kind.is_livestock()).map(|a| { assert_eq!(a.kind, f.herd[0]); a.food / SC }).sum();
            assert!((430..=455).contains(&food), "{map:?}: {food}");
        }
        for &k in trains(Kind::Pasture) { assert_eq!(w.may_train(0, k), f.herd.contains(&k), "{map:?} {k:?}") }
        assert!(f.herd.iter().all(|k| k.is_livestock()) && f.prey.iter().all(|k| !k.is_livestock()) && f.hunter.beast().unwrap().way == Way::Hunts);
    }
}

/// Villagers at a spot, ordered onto an animal a few tiles away.
fn hunt(kind: Kind, n: i32) -> (World, Vec<u32>, u32) {
    let (mut w, x, y) = field();
    let men: Vec<u32> = (0..n).map(|i| w.add_unit(0, Kind::Villager, x + i * FP / 2, y)).collect();
    let prey = w.add_unit(NOBODY, kind, x + 7 * FP, y);
    run(&mut w, 2);
    order(&mut w, &men, Act::Target(prey));
    (w, men, prey)
}

#[test]
fn hunters_bring_game_down_and_carry_it_home() {
    for kind in [Kind::Deer, Kind::Ibex, Kind::Zebra, Kind::Ostrich] {
        let (mut w, men, prey) = hunt(kind, 2);
        let (x, y) = (w.get(men[0]).unwrap().x, w.get(men[0]).unwrap().y);
        w.add_building(0, Kind::Mill, x / FP, y / FP - 4, true);
        run(&mut w, 300);
        assert!(w.get(prey).is_none_or(|a| a.carcass()), "{kind:?} still runs");
        run(&mut w, 3200);
        let got = w.players[0].gathered[FOOD];
        let all = kind.beast().unwrap().food;
        assert!(got > all * 7 / 10 && got <= all * 11 / 10, "{kind:?}: {got} of {all}");
        assert!(w.get(prey).is_none() && men.iter().all(|&m| w.get(m).is_some()));
    }
}

#[test]
fn game_runs_when_one_of_it_is_struck() {
    let (mut w, men, prey) = hunt(Kind::Deer, 1);
    let (x, y) = { let a = w.get(prey).unwrap(); (a.x, a.y) };
    let mate = w.add_unit(NOBODY, Kind::Deer, x + FP, y + FP);
    for _ in 0..400 { w.step(&[]); if w.get(prey).unwrap().carcass() { break } }
    assert!(w.get(prey).unwrap().carcass());
    run(&mut w, 80);
    let (a, m) = (w.get(mate).unwrap(), w.get(men[0]).unwrap());
    assert!(dist(a.x - m.x, a.y - m.y) > 5 * FP, "the other one stayed");
}

#[test]
fn a_boar_is_too_much_for_one_and_easy_for_a_party() {
    for (kind, few, many) in [(Kind::Boar, 1, 4), (Kind::Elephant, 3, 14)] {
        let (mut w, men, _) = hunt(kind, few);
        run(&mut w, 1200);
        assert!(men.iter().any(|&m| w.get(m).is_none()), "{kind:?}: {few} came away unhurt");
        let (mut w, men, prey) = hunt(kind, many);
        run(&mut w, 500);
        assert!(w.get(prey).is_none_or(|a| a.carcass()), "{kind:?} still stands");
        assert!(men.iter().all(|&m| w.get(m).is_some()), "{kind:?} killed one of {many}");
    }
}

#[test]
fn a_boar_left_alone_leaves_people_alone_and_gives_up_the_chase() {
    let (mut w, x, y) = field();
    let boar = w.add_unit(NOBODY, Kind::Boar, x, y);
    let man = w.add_unit(0, Kind::Villager, x + 2 * FP, y);
    run(&mut w, 400);
    assert_eq!(w.get(man).unwrap().hp, 25);
    order(&mut w, &[man], Act::Target(boar));
    for _ in 0..200 { w.step(&[]); if w.get(boar).unwrap().target != 0 { break } }
    order(&mut w, &[man], Act::Move { x: x + 14 * FP, y, fx: 0, fy: 0, attack: false, width: 0 });
    run(&mut w, 500);
    let b = w.get(boar).unwrap();
    assert!(b.target == 0 && dist(b.x - x, b.y - y) < 9 * FP);
}

#[test]
fn hunters_of_people_come_only_so_far_and_lose_to_a_few() {
    for kind in [Kind::Wolf, Kind::Bear, Kind::Lion, Kind::Tiger, Kind::Panther] {
        let (mut w, x, y) = field();
        for i in 0..kind.beast().unwrap().group { w.add_unit(NOBODY, kind, x + i * FP, y); }
        let far = w.add_unit(0, Kind::Villager, x + 11 * FP, y);
        run(&mut w, 600);
        assert_eq!(w.get(far).unwrap().hp, 25, "{kind:?} came a long way");
        // Three at work nearby defend themselves, and then go on with it.
        let site = w.add_building(0, Kind::House, x / FP + 2, y / FP + 2, false);
        let men: Vec<u32> = (0..5).map(|i| w.add_unit(0, Kind::Villager, x + (2 + i) * FP, y + 4 * FP)).collect();
        order(&mut w, &men, Act::Target(site));
        run(&mut w, 900);
        let left = men.iter().filter(|&&m| w.get(m).is_some()).count();
        assert!(left >= 4, "{kind:?}: {left} of 5 left");
        assert!(w.iter().all(|a| a.kind != kind || a.target == 0), "{kind:?} still fights");
        assert!(w.get(site).unwrap().done, "{kind:?}: nobody went back to work");
    }
}

#[test]
fn soldiers_fight_what_hunts_them_and_leave_game_alone() {
    let (mut w, x, y) = field();
    let deer = w.add_unit(NOBODY, Kind::Deer, x + 3 * FP, y);
    let wolf = w.add_unit(NOBODY, Kind::Wolf, x - 3 * FP, y);
    let men: Vec<u32> = (0..3).map(|i| w.add_unit(0, Kind::Militia, x, y + i * FP)).collect();
    run(&mut w, 400);
    assert!(w.get(wolf).is_none() && w.get(deer).is_some_and(|d| d.hp > 0));
    order(&mut w, &men, Act::Target(deer));
    for _ in 0..3000 { w.step(&[]); if w.get(deer).is_none_or(|d| d.carcass()) { break } }
    run(&mut w, 30);
    assert!(men.iter().all(|&m| w.get(m).unwrap().order == Order::Idle), "somebody beats a dead deer");
}

#[test]
fn meat_nobody_eats_spoils() {
    let (mut w, men, prey) = hunt(Kind::Deer, 1);
    for _ in 0..400 { w.step(&[]); if w.get(prey).unwrap().carcass() { break } }
    order(&mut w, &men, Act::Stop);
    run(&mut w, 1200);
    let left = w.get(prey).unwrap().food / SC;
    assert!((80..110).contains(&left), "{left}");
    run(&mut w, 2600);
    assert!(w.get(prey).is_none());
}

#[test]
fn computers_hunt_and_everybody_computes_the_same_match() {
    for map in [MapKind::Plains, MapKind::Rift, MapKind::Ganges] {
        let (mut a, mut b) = (world(map, Size::Standard, 2, 9, 3), world(map, Size::Standard, 2, 9, 3));
        let mut ate = 0;
        for _ in 0..9000 {
            a.step(&[]);
            b.step(&[]);
            ate += a.iter().filter(|e| e.carry_res == R_GAME && e.returning).count();
        }
        assert_eq!(a.hash(), b.hash());
        assert!(ate > 0, "{map:?}: nobody hunted");
    }
}

/// A saved match is its setup and every order since; loading plays them again.
#[test]
fn a_match_saved_in_the_middle_of_a_hunt_goes_on_the_same() {
    let setup = Setup { map: MapKind::Rift, size: Size::Standard, rules: Default::default(), seed: 4, pop: 200, seats: (0..2).map(|i| Seat { civ: i, team: i, ai: i * 3, boost: 0 }).collect() };
    let mut w = World::new(&setup);
    let men: Vec<u32> = w.iter().filter(|e| e.owner == 0 && e.kind == Kind::Villager).map(|e| e.id).collect();
    let home = w.get(men[0]).map(|e| (e.x, e.y)).unwrap();
    let zebra = w.iter().filter(|e| e.kind == Kind::Zebra).min_by_key(|e| dist(e.x - home.0, e.y - home.1)).unwrap().id;
    let mut log = vec![];
    while !w.iter().any(|e| e.owner == NOBODY && e.carcass()) {
        assert!(w.tick < 4000, "nothing was brought down");
        let cmds = if w.tick == 20 { vec![(0, Command::Order { ids: men.clone(), act: Act::Target(zebra), queued: false })] } else { vec![] };
        log.extend(cmds.iter().map(|c| (w.tick, c.clone())));
        w.step(&cmds);
    }
    let mut again = World::new(&setup);
    while again.tick < w.tick { let now: Vec<_> = log.iter().filter(|l| l.0 == again.tick).map(|l| l.1.clone()).collect(); again.step(&now) }
    for w in [&mut w, &mut again] { run(w, 1500) }
    assert_eq!(w.hash(), again.hash());
}

#[test]
fn whoever_rides_past_strays_takes_them_along() {
    let (mut w, x, y) = field();
    let stray = w.add_unit(NOBODY, Kind::Sheep, x, y + 4 * FP);
    let far = w.add_unit(NOBODY, Kind::Sheep, x, y + 12 * FP);
    let scout = w.add_unit(0, Kind::Scout, x - 10 * FP, y);
    order(&mut w, &[scout], Act::Move { x: x + 10 * FP, y, fx: 0, fy: 0, attack: false, width: 0 });
    run(&mut w, 300);
    assert!(w.get(scout).unwrap().x > x + 8 * FP, "he never stopped for it");
    assert_eq!((w.get(stray).unwrap().owner, w.get(far).unwrap().owner), (0, NOBODY));
}

/// The ways through the ring of trees lie alike for both: what opens towards the enemy for one does so for the other.
#[test]
fn hideouts_open_alike_towards_the_enemy() {
    use sim::map::{cos32, generate, sin32, R_TREE};
    let (mut same, mut all) = (0, 0);
    for seed in 0..32 {
        let (m, starts) = generate(MapKind::Hideout, Size::default(), 2, seed);
        let open = |p: usize, k: i32| !(13..26).any(|d| {
            let (x, y) = (starts[p].0 + 2 + d * cos32(k) / 1024, starts[p].1 + 2 + d * sin32(k) / 1024);
            m.inside(x, y) && m.res[m.idx(x, y)] == R_TREE
        });
        for k in 0..32 { let (a, b) = (open(0, k), open(1, k + 16)); if a || b { all += 1; same += (a && b) as i32 } }
    }
    assert!(all > 32 * 3 && same * 10 > all * 7, "{same} of {all} openings have their like");
}
