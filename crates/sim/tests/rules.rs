use sim::*;

fn world(ai: u8) -> World {
    World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 5, pop: 200, seats: vec![Seat { civ: 0, team: 0, ai, boost: 0 }, Seat { civ: 1, team: 1, ai, boost: 0 }] })
}
fn run(w: &mut World, n: u32) { for _ in 0..n { w.step(&[]) } }
fn home(w: &World, p: u8) -> (i32, i32) { w.iter().find(|e| e.owner == p && e.kind == Kind::TownCenter).map(|e| (e.x, e.y)).unwrap() }
/// Open ground halfway between the bases with nothing nearby.
fn arena(w: &mut World) -> (i32, i32) {
    w.tame();
    let c = w.map.n / 2;
    for t in 0..w.map.res.len() {
        let (x, y) = w.map.xy(t);
        if (x - c).abs() < 12 && (y - c).abs() < 12 { if w.map.res[t] != 0 { w.map.clear_res(t) } w.map.cover[t] = 0 }
    }
    w.map.height.fill(0);
    (c * FP, c * FP)
}

#[test]
fn identical_inputs_give_identical_worlds() {
    let (mut a, mut b) = (world(3), world(3));
    for _ in 0..6000 { a.step(&[]); b.step(&[]); }
    assert_eq!(a.hash(), b.hash());
}

#[test]
fn computer_builds_an_economy() {
    let mut w = world(3);
    run(&mut w, 9000);
    assert!(w.players.iter().any(|p| p.age >= 1), "nobody reached the Feudal Age");
    assert!(w.count(0, Kind::Villager) + w.count(1, Kind::Villager) > 25);
}

/// Two allies with nobody to fight: whatever holds them back is their own economy. One map alone swings by 30 people.
#[test]
fn computer_economy_grows_past_two_hundred() {
    let pops: Vec<i32> = std::thread::scope(|s| {
        let runs: Vec<_> = (5..9).map(|seed| s.spawn(move || {
            let mut w = World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed, pop: 300, seats: (0..2).map(|civ| Seat { civ, team: 0, ai: 3, boost: 0 }).collect() });
            run(&mut w, 28 * 60 * 20);
            for p in &w.players { assert!(p.res.iter().all(|&r| r < 4000), "hoarding {:?}", p.res) }
            w.players.iter().map(|p| p.pop as i32).collect::<Vec<_>>()
        })).collect();
        runs.into_iter().flat_map(|r| r.join().unwrap()).collect()
    });
    assert!(pops.iter().sum::<i32>() >= 200 * pops.len() as i32, "only {pops:?} people");
}

/// Whether `n` of one kind beat `n` of another in an open fight.
fn duel(att: Kind, n: i32, def: Kind) -> bool {
    let mut w = world(0);
    let (x, y) = arena(&mut w);
    let a: Vec<u32> = (0..n).map(|i| w.add_unit(0, att, x - 3 * FP, y + i * 500)).collect();
    let d: Vec<u32> = (0..n).map(|i| w.add_unit(1, def, x + 3 * FP, y + i * 500)).collect();
    let go = |ids: &Vec<u32>, x| Command::Order { ids: ids.clone(), act: Act::Move { x, y, fx: 0, fy: 0, attack: true, width: 0 }, queued: false };
    w.step(&[(0, go(&a, x + 3 * FP)), (1, go(&d, x - 3 * FP))]);
    run(&mut w, 1500);
    let alive = |v: &Vec<u32>| v.iter().filter(|i| w.get(**i).is_some()).count();
    alive(&a) > alive(&d)
}

#[test]
fn counters_hold() {
    assert!(duel(Kind::Spearman, 8, Kind::Scout), "spears beat light cavalry");
    assert!(duel(Kind::Skirmisher, 8, Kind::Archer), "skirmishers beat archers");
    assert!(duel(Kind::Knight, 8, Kind::Militia), "knights beat infantry");
    assert!(duel(Kind::Camel, 8, Kind::Knight), "camels beat knights");
    assert!(duel(Kind::Militia, 8, Kind::Spearman), "swords beat spears");
}

#[test]
fn position_changes_damage() {
    let mut w = world(0);
    let (x, y) = arena(&mut w);
    let id = w.add_unit(1, Kind::Militia, x, y);
    w.get_mut(id).unwrap().face = (1024, 0);
    let t = w.get(id).unwrap();
    let from = |dx: i32, dy: i32| Prof { kind: Kind::Militia, owner: 0, src: 0, atk: 4, pierce: false, home: 0, bonus: [(0, 0); 5], splash: 0, pos: (x + dx, y + dy), charge: false, capture: false };
    let front = combat::tactics(&w, t, &from(FP, 0), 1).0;
    let side = combat::tactics(&w, t, &from(0, FP), 1).0;
    let rear = combat::tactics(&w, t, &from(-FP, 0), 1).0;
    assert!(front < side && side < rear, "{front} {side} {rear}");
}

#[test]
fn capture_needs_melee_and_housing() {
    for (kind, housed, expect) in [(Kind::Militia, true, true), (Kind::Militia, false, false), (Kind::Archer, true, false)] {
        let mut w = world(0);
        let (x, y) = arena(&mut w);
        for _ in 0..if housed { 0 } else { 6 } { w.add_unit(0, Kind::Scout, 9 * FP, 9 * FP); }
        let s = w.add_unit(0, kind, x, y);
        let v = w.add_unit(1, Kind::Villager, x + FP, y);
        w.step(&[(0, Command::Order { ids: vec![s], act: Act::Capture(true), queued: false }), (0, Command::Order { ids: vec![s], act: Act::Target(v), queued: false })]);
        run(&mut w, 600);
        assert_eq!(w.get(v).is_some_and(|e| e.owner == 0 && e.captive == 2), expect, "{kind:?} housed {housed}");
    }
}

#[test]
fn monks_convert_ships_and_soldiers_outright() {
    let mut w = world(0);
    let (x, y) = arena(&mut w);
    let monk = w.add_unit(0, Kind::Monk, x, y);
    let foe = w.add_unit(1, Kind::Skirmisher, x + 6 * FP, y);
    w.get_mut(foe).unwrap().hp = 500;
    w.step(&[(0, Command::Order { ids: vec![monk], act: Act::Target(foe), queued: false })]);
    run(&mut w, 200);
    let e = w.get(foe).unwrap();
    assert_eq!((e.owner, e.captive), (0, 0));
}

#[test]
fn deep_mines_only_save_seams_that_are_left() {
    let mut w = world(0);
    // A fresh pair of seams on open ground, so the test does not depend on the map.
    let (x, y) = arena(&mut w);
    let spot = (x / FP, y / FP);
    for i in 0..2 { let t = w.map.idx(spot.0 + 3, spot.1 + i); w.map.res[t] = R_GOLD; w.map.amount[t] = full_amount(R_GOLD) }
    let camp = w.add_building(0, Kind::MiningCamp, spot.0, spot.1, true);
    w.players[0].res = [9000; 4];
    assert!(!w.can_deep_mine(0, camp), "needs the technology");
    w.grant(0, DEEP_MINING);
    let seams = w.deep_seams(camp);
    let lost = seams[0];
    w.step(&[(0, Command::DeepMine { at: camp })]);
    w.map.clear_res(lost);
    run(&mut w, (DEEP_TIME * GSEC) as u32 + 2);
    assert_eq!(w.map.res[lost], R_NONE);
    assert_eq!(w.map.amount[seams[1]], 3 * full_amount(w.map.res[seams[1]]));
    assert!(!w.can_deep_mine(0, camp), "only once");
}

#[test]
fn hoards_push_prices_down() {
    let price = |wood: i32| { let mut w = world(0); w.players[0].res[WOOD] = wood; run(&mut w, 1500); w.market.price[WOOD] };
    assert!(price(5000) * 2 < price(0), "{} vs {}", price(5000), price(0));
}

#[test]
fn trading_back_and_forth_never_profits() {
    let mut w = world(0);
    w.players[0].res = [2000; 4];
    let (hx, hy) = home(&w, 0);
    w.add_building(0, Kind::Market, hx / FP + 5, hy / FP - 6, true);
    run(&mut w, 1);
    for _ in 0..5 { w.step(&[(0, Command::Buy(FOOD as u8)), (0, Command::Sell(FOOD as u8))]) }
    assert_eq!(w.players[0].res[FOOD], 2000);
    assert!(w.players[0].res[GOLD] < 2000);
}

#[test]
fn commands_cannot_touch_other_players() {
    let mut w = world(0);
    let foe: Vec<u32> = w.iter().filter(|e| e.owner == 1).map(|e| e.id).collect();
    let n = foe.len();
    w.step(&[(0, Command::Delete { ids: foe }), (0, Command::Tribute { to: 1, res: 0, amount: 50 }), (9, Command::Resign), (0, Command::Train { at: 12345, kind: Kind::House, n: 255 }), (0, Command::Buy(200)), (0, Command::Ask(77)), (0, Command::Research { at: 1, tech: 255 }), (0, Command::WallLine { ids: vec![], kind: Kind::Wall, from: (i32::MIN, 0), to: (i32::MAX, 0), queued: false })]);
    assert_eq!(w.iter().filter(|e| e.owner == 1).count(), n);
    assert_eq!(w.players[1].res[FOOD], 350);
    assert!(!w.can_place(0, Kind::House, i32::MAX, 5) && !w.can_place(0, Kind::House, 5, i32::MAX), "off the map");
}

#[test]
fn right_click_on_a_camp_drops_off_and_gates_replace_walls() {
    let mut w = World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 5, pop: 200, seats: vec![Seat { civ: 0, team: 0, ai: 0, boost: 0 }, Seat { civ: 1, team: 1, ai: 0, boost: 0 }] });
    let (tc, v) = (w.iter().find(|e| e.owner == 0 && e.kind == Kind::TownCenter).unwrap().clone(), w.iter().find(|e| e.owner == 0 && e.kind == Kind::Villager).unwrap().id);
    let (x, y) = (tc.x / FP, tc.y / FP);
    let spot = (0..400).map(|i| (x - 10 + i % 20, y - 10 + i / 20)).find(|&(x, y)| w.can_place(0, Kind::LumberCamp, x, y)).unwrap();
    let camp = w.add_building(0, Kind::LumberCamp, spot.0, spot.1, true);
    let e = w.get_mut(v).unwrap();
    (e.carry, e.carry_res) = (5 * SC, R_TREE);
    w.step(&[(0, Command::Order { ids: vec![v], act: Act::Target(camp), queued: false })]);
    assert_eq!(w.get(v).unwrap().order, Order::DropOff(camp));

    w.grant(0, 0);
    let spot = (0..400).map(|i| (x - 10 + i % 20, y - 10 + i / 20)).find(|&(x, y)| w.can_place(0, Kind::Wall, x, y)).unwrap();
    let wall = w.add_building(0, Kind::Wall, spot.0, spot.1, true);
    w.step(&[(0, Command::Place { ids: vec![v], kind: Kind::Gate, x: spot.0, y: spot.1, queued: false })]);
    assert!(w.get(wall).is_none());
    assert_eq!(w.get(w.map.occ[w.map.idx(spot.0, spot.1)]).unwrap().kind, Kind::Gate);
}

#[test]
fn altitude_favours_the_higher_side() {
    let mut w = world(0);
    let (x, y) = arena(&mut w);
    // A slope falling along x, five steps of height per tile.
    let n = w.map.n;
    for i in 0..w.map.height.len() { let tx = i as i32 % (n + 1); w.map.height[i] = ((n / 2 + 3 - tx) * 5).clamp(0, 28) as u8 }
    let (up, down) = (w.add_unit(0, Kind::Archer, x - 2 * FP, y), w.add_unit(1, Kind::Archer, x + 2 * FP, y));
    let (u, d) = (w.get(up).unwrap(), w.get(down).unwrap());
    assert!(w.reach(u, d) > w.reach(d, u) + FP);
    let shot = |e: &Ent| Prof { kind: e.kind, owner: e.owner, src: e.id, atk: 4, pierce: true, home: 0, bonus: [(0, 0); 5], splash: 0, pos: (e.x, e.y), charge: false, capture: false };
    let face = |w: &mut World, id, f| w.get_mut(id).unwrap().face = f;
    let (a, b) = (shot(u), shot(d));
    face(&mut w, up, (1024, 0));
    face(&mut w, down, (-1024, 0));
    let high = combat::tactics(&w, w.get(down).unwrap(), &a, 1);
    let low = combat::tactics(&w, w.get(up).unwrap(), &b, 1);
    assert!(high.0 >= 120 && high.1 == "High ground" && low.0 <= 80, "{high:?} {low:?}");

    // Marching down is quicker than marching up.
    let walk = |w: &mut World, from: i32, to: i32| {
        let id = w.add_unit(0, Kind::Militia, from, y + 4 * FP);
        let go = Act::Move { x: to, y: y + 4 * FP, fx: 0, fy: 0, attack: false, width: 0 };
        w.step(&[(0, Command::Order { ids: vec![id], act: go, queued: false })]);
        run(w, 30);
        (w.get(id).unwrap().x - from).abs()
    };
    let (fall, climb) = (walk(&mut w, x - 2 * FP, x + 3 * FP), walk(&mut w, x + 3 * FP, x - 2 * FP));
    assert!(fall > climb * 5 / 4, "down {fall}, up {climb}");
}

/// How close the closest pair stands, as a percentage of the distance their sizes ask for, and the average of each unit's closest.
fn crowding(w: &World) -> (i32, i32) {
    let v: Vec<&Ent> = w.iter().filter(|e| e.kind.is_military()).collect();
    let near: Vec<i32> = v.iter().map(|a| v.iter().filter(|b| b.id != a.id).map(|b| dist(a.x - b.x, a.y - b.y) * 100 / (units::body(a.kind) + units::body(b.kind))).min().unwrap()).collect();
    (*near.iter().min().unwrap(), near.iter().map(|n| *n.min(&100)).sum::<i32>() / near.len() as i32)
}
const MIXED: [Kind; 5] = [Kind::Militia, Kind::Knight, Kind::Archer, Kind::Spearman, Kind::Mangonel];

#[test]
fn settled_groups_do_not_overlap_or_jitter() {
    let mut w = world(0);
    let (x, y) = arena(&mut w);
    // All on one spot, the worst start there is, and nobody told to move.
    for i in 0..40 { w.add_unit(0, MIXED[i % 5], x, y); }
    run(&mut w, 400);
    let (worst, _) = crowding(&w);
    assert!(worst >= 90, "closest pair at {worst}% of its distance");
    let at = |w: &World| w.iter().filter(|e| e.kind.is_military()).map(|e| (e.x, e.y)).collect::<Vec<_>>();
    let before = at(&w);
    run(&mut w, 100);
    let moved = before.iter().zip(at(&w)).map(|(a, b)| dist(a.0 - b.0, a.1 - b.1)).max().unwrap();
    assert!(moved < FP / 8, "still drifting: {moved}");
}

/// A wall from one edge of the map to the other along x, with one gate of player 0 at y.
fn wall_off(w: &mut World, x: i32, y: i32) -> u32 {
    let gate = w.add_gate(0, Kind::Gate, 1, x, y, true);
    for i in 0..w.map.n { if w.map.occ[w.map.idx(x, i)] == 0 { w.add_building(0, Kind::Wall, x, i, true); } }
    gate
}
fn send(w: &mut World, p: u8, id: u32, x: i32, y: i32) { w.step(&[(p, Command::Order { ids: vec![id], act: Act::Move { x, y, fx: 0, fy: 0, attack: false, width: 0 }, queued: false })]) }

#[test]
fn a_gate_opens_for_friends_and_closes_behind_them() {
    let mut w = world(0);
    let (x, y) = arena(&mut w);
    let gate = wall_off(&mut w, x / FP, y / FP);
    let (friend, foe) = (w.add_unit(0, Kind::Villager, x - 5 * FP, y), w.add_unit(1, Kind::Villager, x - 5 * FP, y + 6 * FP));
    send(&mut w, 1, foe, x + 5 * FP, y);
    run(&mut w, 500);
    assert!(w.get(foe).unwrap().x < x && w.get(gate).unwrap().ajar == 0, "a shut gate stops an enemy");
    send(&mut w, 1, foe, x - 9 * FP, y + 9 * FP);
    run(&mut w, 200);
    send(&mut w, 0, friend, x + 5 * FP, y);
    let mut open = false;
    for _ in 0..300 {
        run(&mut w, 1);
        let t = w.map.tile_at(w.get(friend).unwrap().x, y);
        if w.map.occ[t] == gate { assert_eq!(w.get(gate).unwrap().ajar, SWING, "nobody walks through a shut door"); open = true }
    }
    assert!(open && w.get(friend).unwrap().x > x + 4 * FP);
    assert_eq!(w.get(gate).unwrap().ajar, 0, "closes again");
}

#[test]
fn a_locked_gate_stops_its_owner_and_an_unlocked_one_lets_him_through_again() {
    let mut w = world(0);
    let (x, y) = arena(&mut w);
    let gate = wall_off(&mut w, x / FP, y / FP);
    let u = w.add_unit(0, Kind::Knight, x - 8 * FP, y);
    send(&mut w, 0, u, x + 8 * FP, y);
    // Locked while he is already on his way.
    run(&mut w, 20);
    w.step(&[(1, Command::Lock { ids: vec![gate], on: true })]);
    assert!(!w.get(gate).unwrap().locked, "only the owner has the key");
    w.step(&[(0, Command::Lock { ids: vec![gate], on: true })]);
    run(&mut w, 600);
    assert!(w.get(u).unwrap().x < x && w.get(gate).unwrap().ajar == 0);
    w.step(&[(0, Command::Lock { ids: vec![gate], on: false })]);
    send(&mut w, 0, u, x + 8 * FP, y);
    run(&mut w, 600);
    assert!(w.get(u).unwrap().x > x + 6 * FP);
}

#[test]
fn an_enemy_can_slip_in_while_the_gate_is_open() {
    let mut w = world(0);
    let (x, y) = arena(&mut w);
    let gate = wall_off(&mut w, x / FP, y / FP);
    let (friend, foe) = (w.add_unit(0, Kind::Villager, x - 3 * FP, y), w.add_unit(1, Kind::Villager, x - 3 * FP, y + FP));
    send(&mut w, 0, friend, x + 6 * FP, y);
    while w.get(gate).unwrap().ajar < SWING { run(&mut w, 1) }
    send(&mut w, 1, foe, x + 5 * FP, y + 3 * FP);
    run(&mut w, 400);
    assert!(w.get(foe).unwrap().x > x + FP);
}

#[test]
fn a_ring_with_a_gate_in_any_direction_is_no_dead_end() {
    for dir in 0..GATE_DIRS {
        for locked in [false, true] {
            let mut w = world(0);
            let (x, y) = arena(&mut w);
            let (cx, cy) = (x / FP, y / FP);
            w.grant(0, 0);
            w.players[0].res = [9000; 4];
            // A closed diamond of stairs, or a closed square for the gates along an axis.
            let c = if dir < 2 { [(-7, -7), (7, -7), (7, 7), (-7, 7)] } else { [(0, -8), (8, 0), (0, 8), (-8, 0)] };
            for i in 0..4 { for (a, b) in command::wall_tiles((cx + c[i].0, cy + c[i].1), (cx + c[(i + 1) % 4].0, cy + c[(i + 1) % 4].1)) { if w.map.occ[w.map.idx(a, b)] == 0 { w.add_building(0, Kind::Wall, a, b, true); } } }
            let v = w.add_unit(0, Kind::Villager, x, y);
            run(&mut w, 6);
            // Wherever this direction replaces nothing but wall.
            let spot = (-9..=9).flat_map(|b| (-9..=9).map(move |a| (cx + a, cy + b))).find(|&(a, b)| {
                w.can_gate(0, Kind::Gate, dir, a, b) && gate_tiles(dir, a, b).iter().all(|&(a, b)| w.map.occ[w.map.idx(a, b)] != 0)
            }).unwrap_or_else(|| panic!("no wall runs in direction {dir}"));
            assert_eq!(w.fit_gate(0, Kind::Gate, spot.0, spot.1), Some(dir));
            w.step(&[(0, Command::Place { ids: vec![v], kind: Kind::Gate, x: spot.0, y: spot.1, queued: false })]);
            let gate = w.map.occ[w.map.idx(spot.0, spot.1)];
            run(&mut w, 700);
            assert!(w.get(gate).is_some_and(|g| g.done && g.dir == dir), "built over the wall");
            w.step(&[(0, Command::Lock { ids: vec![gate], on: locked })]);
            send(&mut w, 0, v, x + 11 * FP, y - 11 * FP);
            run(&mut w, 900);
            let e = w.get(v).unwrap();
            assert_eq!((e.x - x).abs().max((e.y - y).abs()) > 9 * FP, !locked, "direction {dir}, locked {locked}");
        }
    }
}

#[test]
fn a_gate_can_be_battered_down() {
    let mut w = world(0);
    let (x, y) = arena(&mut w);
    let gate = wall_off(&mut w, x / FP, y / FP);
    let ram = w.add_unit(1, Kind::Ram, x - 4 * FP, y);
    w.step(&[(1, Command::Order { ids: vec![ram], act: Act::Target(gate), queued: false })]);
    run(&mut w, 1500);
    assert!(w.get(gate).is_none() && !w.map.occ.contains(&gate));
    send(&mut w, 1, ram, x + 5 * FP, y);
    run(&mut w, 600);
    assert!(w.get(ram).unwrap().x > x);
}

#[test]
fn the_computer_walls_its_town_and_can_still_leave_it() {
    let mut w = world(3);
    run(&mut w, 24000);
    let p = (0..2).max_by_key(|&p| w.count(p, Kind::Palisade) + w.count(p, Kind::Wall)).unwrap();
    assert!(w.count(p, Kind::Palisade) + w.count(p, Kind::Wall) > 20 && w.count(p, Kind::Gate) + w.count(p, Kind::PalisadeGate) > 1, "{} {} {:?}", w.count(p, Kind::Palisade), w.count(p, Kind::PalisadeGate), w.players[p as usize].res);
    let team = w.players[p as usize].team;
    let ((hx, hy), c) = (home(&w, p), w.map.n * FP / 2);
    let (from, to) = (w.nearest_open(hx, hy, team), w.nearest_open(c, c, team));
    let goal = w.map.tile_at(to.0, to.1);
    let mut nav = nav::Nav::default();
    assert!(matches!(nav.step(&w.map, (goal as u32, false, team), w.map.tile_at(from.0, from.1), 0, || vec![goal]), nav::Step::To(_)));
}

#[test]
fn groups_pass_a_gate_in_both_directions_and_reform() {
    for both in [false, true] {
        let mut w = world(0);
        let (x, y) = arena(&mut w);
        // A wall from one edge of the map to the other, with one gate.
        let (cx, cy) = (x / FP, y / FP);
        wall_off(&mut w, cx, cy);
        let mut go = |side: i32| -> Vec<u32> {
            let ids: Vec<u32> = (0..40).map(|i| w.add_unit(0, MIXED[i % 5], x + side * (9 * FP - i as i32 % 6 * 900), y - 3 * FP + i as i32 / 6 * 900)).collect();
            w.step(&[(0, Command::Order { ids: ids.clone(), act: Act::Move { x: x - side * 7 * FP, y, fx: 0, fy: 0, attack: false, width: 0 }, queued: false })]);
            ids
        };
        let (east, west) = (go(-1), if both { go(1) } else { vec![] });
        run(&mut w, 1000);
        let through = east.iter().filter(|i| w.get(**i).unwrap().x > x + FP).count() + west.iter().filter(|i| w.get(**i).unwrap().x < x).count();
        assert_eq!(through, east.len() + west.len(), "still waiting, both ways: {both}");
        assert!(crowding(&w).0 >= 90, "{:?}", crowding(&w));
    }
}

#[test]
fn melee_keeps_its_distance() {
    for kind in [Kind::Militia, Kind::Knight] {
        let mut w = world(0);
        let (x, y) = arena(&mut w);
        let mut go = |p: u8, side: i32| {
            let ids = (0..24).map(|i| w.add_unit(p, kind, x + side * (4 + i % 4) * FP, y + (i / 4 - 3) * FP)).collect();
            w.step(&[(p, Command::Order { ids, act: Act::Move { x: x - side * 4 * FP, y, fx: 0, fy: 0, attack: true, width: 0 }, queued: false })]);
        };
        go(0, -1);
        go(1, 1);
        let (mut n, mut sum) = (0, 0);
        for _ in 0..300 {
            run(&mut w, 1);
            if w.iter().any(|e| e.kind == kind && e.anim == Anim::Fight) { n += 1; sum += crowding(&w).1 }
        }
        assert!(sum / n >= 85, "{kind:?}: {}% of the proper distance on average", sum / n);
    }
}

/// Ten people sent to one tree spread out over the wood and do not stand inside each other.
#[test]
fn a_crew_spreads_out_at_work() {
    let mut w = World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 3, pop: 100, seats: (0..2).map(|i| Seat { civ: i, team: i, ai: 0, boost: 0 }).collect() });
    let (hx, hy) = w.iter().find(|e| e.owner == 0 && e.kind == Kind::TownCenter).map(|e| (e.x, e.y)).unwrap();
    let at = |w: &World, t: usize| { let (x, y) = w.map.xy(t); (x * FP + FP / 2, y * FP + FP / 2) };
    let tree = (0..w.map.res.len()).filter(|t| w.map.res[*t] == sim::map::R_TREE).min_by_key(|t| { let p = at(&w, *t); dist(p.0 - hx, p.1 - hy) }).unwrap();
    let ids: Vec<u32> = (0..10).map(|i| w.add_unit(0, Kind::Villager, hx + 3 * FP, hy + (i - 5) * 300)).collect();
    w.step(&[(0, Command::Order { ids: ids.clone(), act: Act::Gather(tree as u32), queued: false })]);
    let mut working = 0;
    for _ in 0..600 {
        w.step(&[]);
        let at_work: Vec<&Ent> = ids.iter().filter_map(|i| w.get(*i)).filter(|e| e.anim == Anim::Work).collect();
        working = working.max(at_work.len());
    }
    let spots: Vec<(i32, i32)> = ids.iter().filter_map(|i| w.get(*i)).filter(|e| e.anim == Anim::Work).map(|e| (e.x, e.y)).collect();
    assert!(working >= 7, "{working} at work");
    for (i, a) in spots.iter().enumerate() { for b in &spots[..i] { assert!(dist(a.0 - b.0, a.1 - b.1) > 250, "{spots:?}") } }
}

/// A crew closes round an outcrop instead of packing the side it came from.
#[test]
fn miners_stand_all_round_an_outcrop() {
    let mut w = world(0);
    let (hx, hy) = home(&w, 0);
    let seam = (0..w.map.res.len()).filter(|t| w.map.res[*t] == sim::map::R_GOLD).min_by_key(|t| { let (x, y) = w.map.xy(*t); dist(x * FP - hx, y * FP - hy) }).unwrap();
    let ids: Vec<u32> = (0..8).map(|i| w.add_unit(0, Kind::Villager, hx + 3 * FP, hy + (i - 4) * 300)).collect();
    w.step(&[(0, Command::Order { ids: ids.clone(), act: Act::Gather(seam as u32), queued: false })]);
    let mut tiles = 0;
    for _ in 0..600 {
        w.step(&[]);
        let mut on: Vec<usize> = ids.iter().filter_map(|i| w.get(*i)).filter(|e| e.anim == Anim::Work).map(|e| w.map.tile_at(e.x, e.y)).collect();
        on.sort_unstable();
        on.dedup();
        tiles = tiles.max(on.len());
    }
    assert!(tiles >= 6, "eight miners stood on {tiles} tiles");
}

/// However many are sent, two work side by side on a tile and nobody in a second row; the rest go elsewhere or say that there is no room.
#[test]
fn no_second_row_at_any_resource() {
    use sim::map::*;
    for (r, what) in [(R_TREE, "tree"), (R_GOLD, "gold"), (R_STONE, "stone"), (R_BERRY, "berries")] {
        let mut w = world(0);
        let (x, y) = arena(&mut w);
        // One alone in the open.
        let lone = w.map.tile_at(x, y);
        w.map.res[lone] = r;
        w.map.amount[lone] = i32::MAX / 2;
        let camp = w.add_building(0, Kind::TownCenter, x / FP + 5, y / FP, true);
        assert!(w.get(camp).is_some());
        let ids: Vec<u32> = (0..20).map(|i| w.add_unit(0, Kind::Villager, x - 4 * FP, y + (i - 10) * 300)).collect();
        w.step(&[(0, Command::Order { ids: ids.clone(), act: Act::Gather(lone as u32), queued: false })]);
        let mut most = 0;
        for _ in 0..1500 {
            w.step(&[]);
            let at: Vec<(i32, i32)> = ids.iter().filter_map(|i| w.get(*i)).filter(|e| e.anim == Anim::Work && matches!(e.order, Order::Gather { t, .. } if t as usize == lone)).map(|e| (e.x, e.y)).collect();
            most = most.max(at.len());
            let mut tiles: Vec<usize> = at.iter().map(|p| w.map.tile_at(p.0, p.1)).collect();
            tiles.sort_unstable();
            assert!(tiles.windows(3).all(|t| t[0] != t[2]), "{what}: three on a tile");
            for p in &at { assert!(dist(p.0 - x - FP / 2, p.1 - y - FP / 2) < FP * 3 / 2, "{what}: too far to work") }
        }
        assert_eq!(most, 8, "{what}: at work on one in the open");
    }
}

/// A carcass has seven sides; an eighth finds no place at it, and no two share one.
#[test]
fn everybody_has_a_side_of_the_sheep() {
    let mut w = world(0);
    let (x, y) = arena(&mut w);
    w.add_building(0, Kind::TownCenter, x / FP + 6, y / FP, true);
    let sheep = w.add_unit(0, Kind::Sheep, x, y);
    let ids: Vec<u32> = (0..12).map(|i| w.add_unit(0, Kind::Villager, x - 3 * FP, y + (i - 6) * 300)).collect();
    w.step(&[(0, Command::Order { ids: ids.clone(), act: Act::Target(sheep), queued: false })]);
    let mut most = 0;
    for _ in 0..1200 {
        w.step(&[]);
        let at: Vec<(i32, i32)> = ids.iter().filter_map(|i| w.get(*i)).filter(|e| e.anim == Anim::Work).map(|e| (e.x, e.y)).collect();
        most = most.max(at.len());
    }
    assert!((5..=7).contains(&most), "{most} at one sheep");
}

/// Two on a tile get in each other's way.
#[test]
fn sharing_a_tile_slows_the_work() {
    use sim::map::*;
    let mined = |n: i32| {
        let mut w = world(0);
        let (x, y) = arena(&mut w);
        let seam = w.map.tile_at(x, y);
        w.map.res[seam] = R_GOLD;
        w.map.amount[seam] = i32::MAX / 2;
        w.add_building(0, Kind::TownCenter, x / FP + 5, y / FP, true);
        let ids: Vec<u32> = (0..n).map(|i| w.add_unit(0, Kind::Villager, x - 3 * FP, y + (i - n / 2) * 400)).collect();
        w.step(&[(0, Command::Order { ids, act: Act::Gather(seam as u32), queued: false })]);
        for _ in 0..6000 { w.step(&[]) }
        w.players[0].gathered[GOLD]
    };
    let (four, eight) = (mined(4), mined(8));
    assert!(eight > four * 13 / 10 && eight < four * 19 / 10, "four bring {four}, eight {eight}");
}

/// New villagers take up the work at the rally point, also when the tree there is gone, and eat what stands there.
#[test]
fn new_villagers_work_at_the_rally_point() {
    for what in 0..3 {
        let mut w = World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 3, pop: 100, seats: (0..2).map(|i| Seat { civ: i, team: i, ai: 0, boost: 0 }).collect() });
        let tc = w.iter().find(|e| e.owner == 0 && e.kind == Kind::TownCenter).unwrap();
        let (tc, hx, hy) = (tc.id, tc.x, tc.y);
        let tree = (0..w.map.res.len()).filter(|t| w.map.res[*t] == sim::map::R_TREE).min_by_key(|t| { let (x, y) = w.map.xy(*t); dist(x * FP - hx, y * FP - hy) }).unwrap();
        let (tx, ty) = w.map.xy(tree);
        let sheep = w.add_unit(0, Kind::Sheep, hx + 4 * FP, hy);
        let (x, y) = if what == 2 { (hx + 4 * FP, hy) } else { (tx * FP + FP / 2, ty * FP + FP / 2) };
        let old: Vec<u32> = w.iter().map(|e| e.id).collect();
        w.step(&[(0, Command::Rally { at: tc, x, y }), (0, Command::Train { at: tc, kind: Kind::Villager, n: 1 })]);
        if what == 1 { w.map.clear_res(tree) }
        for _ in 0..1200 { w.step(&[]) }
        let new = w.iter().find(|e| e.owner == 0 && e.kind == Kind::Villager && !old.contains(&e.id)).expect("trained");
        if what == 2 {
            assert!(new.order == Order::Butcher(sheep), "{:?}", new.order);
            assert!(w.get(sheep).unwrap().carcass());
            let place = (w.get(sheep).unwrap().x, w.get(sheep).unwrap().y);
            w.step(&[(0, Command::Order { ids: vec![sheep], act: Act::Move { x: hx, y: hy, fx: 0, fy: 0, attack: false, width: 0 }, queued: false })]);
            for _ in 0..40 { w.step(&[]) }
            assert!(w.get(sheep).is_none_or(|s| (s.x, s.y) == place), "dead sheep do not walk");
        } else { assert!(matches!(new.order, Order::Gather { r: sim::map::R_TREE, .. }), "{what}: {:?}", new.order) }
    }
}

#[test]
fn a_farm_is_laid_out_on_foot_and_then_worked() {
    let mut w = world(0);
    let (x, y) = arena(&mut w);
    let id = w.add_building(0, Kind::Farm, x / FP, y / FP, false);
    let v = w.add_unit(0, Kind::Villager, x - FP, y - FP);
    w.step(&[(0, Command::Order { ids: vec![v], act: Act::Target(id), queued: false })]);
    let (mut spots, mut ticks) = (std::collections::BTreeSet::new(), 0);
    while !w.get(id).unwrap().done {
        run(&mut w, 1);
        ticks += 1;
        let (f, e) = (w.get(id).unwrap(), w.get(v).unwrap());
        if e.anim == Anim::Work { spots.insert(((e.x - f.x + 3 * FP / 2) / FP, e.y > f.y)); }
        assert!(ticks < 1000);
    }
    assert_eq!(spots.len(), 6, "up and down three furrows: {spots:?}");
    // Walking the furrows costs no time: one villager alone adds 3 a tick.
    assert!(ticks < w.get(id).unwrap().need / 3 + 60, "{ticks} ticks");
    run(&mut w, 40);
    assert_eq!(w.get(v).unwrap().order, Order::Farm(id));
}

#[test]
fn the_tech_table_is_a_tree() {
    assert!(TECHS.len() <= 256, "players keep one bit for each");
    for (i, t) in TECHS.iter().enumerate() {
        // A chain that does not end within a few steps goes round in a circle.
        assert!(std::iter::successors(Some(i), |&i| TECHS[i].req.map(usize::from)).take(9).count() < 9, "{}", t.name);
        if let Some(r) = t.req.map(|r| r as usize) { assert!(TECHS[r].age <= t.age && (TECHS[r].at == t.at || r == CHEMISTRY || r == DEEP_MINING), "{}", t.name) }
        assert!(BASE[t.at as usize].age <= t.age || t.at == Kind::TownCenter, "{} comes before its building", t.name);
        if let Some(k) = line(i) { assert!(BASE[k as usize].age <= t.age, "{} comes before its unit", t.name) }
        assert!((0..CIVS.len()).any(|c| civ_tech(c, i)), "nobody gets {}", t.name);
    }
    for (c, civ) in CIVS.iter().enumerate() {
        let mut own: Vec<(u8, Kind)> = (0..TECHS.len()).filter(|&i| TECHS[i].civs == 1 << c && civ_tech(c, i)).map(|i| (TECHS[i].age, TECHS[i].at)).collect();
        own.sort_by_key(|t| t.0);
        assert_eq!(own, [(2, Kind::Castle), (3, Kind::Castle)], "{} need one technology of their own in the Castle Age and one in the Imperial Age", civ.name);
        assert!(civ_tech(c, ELITE));
        assert!(civ.missing_tech.iter().all(|&i| TECHS[i].civs >> c & 1 == 1), "{} lack something twice", civ.name);
    }
    assert_eq!(tech_name(0, ELITE), "Elite Longbowman");
    let first = TECHS.iter().filter(|t| t.at == Kind::University && t.req.is_none_or(|r| TECHS[r as usize].at != t.at)).count();
    assert!(first <= 14, "{first} technologies at once in fourteen cells");
}

#[test]
fn the_computer_uses_the_whole_tree() {
    // Late and rich, with something of everything in the field.
    let mut w = world(3);
    let (x, y) = home(&w, 0);
    // The old lines of the smithy and the range are known already, because one building would not get through them in time.
    for t in (0..3).chain(14..29).chain(34..37) { w.grant(0, t) }
    for (i, k) in [Kind::Castle, Kind::SiegeWorkshop, Kind::Monastery, Kind::Market, Kind::Tower, Kind::ArcheryRange, Kind::Blacksmith, Kind::Barracks, Kind::University].into_iter().enumerate() { w.add_building(0, k, x / FP - 12 + i as i32 % 5 * 5, y / FP + 5 + i as i32 / 5 * 5, true); }
    for k in [Kind::Ram, Kind::Mangonel, Kind::Monk, Kind::Longbowman, Kind::Archer] { for i in 0..5 { w.add_unit(0, k, x + i * 700, y - 5 * FP); } }
    // Research goes on after the match is won.
    for _ in 0..32_000 { w.players[0].res = [20_000; 4]; w.over = None; w.step(&[]) }
    let got = w.players[0].done;
    let left: Vec<&str> = TECHS.iter().enumerate().skip(50).filter(|(i, t)| civ_tech(0, *i) && !matches!(t.at, Kind::Dock | Kind::Pasture | Kind::Embassy) && !got.has(*i)).map(|(_, t)| t.name).collect();
    assert!(left.is_empty(), "never researched: {left:?} {:?} {}", w.over, w.tick);
}

/// Full range is hard, close up is easy, a target on the move harder, and a technology takes that away again.
#[test]
fn accuracy_depends_on_distance() {
    let mut w = world(0);
    let (x, y) = arena(&mut w);
    let (a, b) = (w.add_unit(0, Kind::Archer, x, y), w.add_unit(1, Kind::Militia, x + 2 * FP, y));
    let c = |w: &World, d: i32| w.chance(w.get(a).unwrap(), w.get(b).unwrap(), d, 4 * FP);
    assert_eq!((c(&w, 0), c(&w, 4 * FP)), (100, 80));
}

/// Hits out of a hundred on somebody four tiles away: 0 stands, 1 walks past, 2 turns round whenever an arrow is loosed.
fn hits(how: i32, ballistics: bool) -> i32 {
    let mut w = world(0);
    let (x, y) = arena(&mut w);
    if ballistics { w.grant(0, TECHS.iter().position(|t| t.name == "Ballistics").unwrap()) }
    w.players[0].stats[Kind::Archer as usize].aim = 100;
    let (a, b) = (w.add_unit(0, Kind::Archer, x - 2 * FP, y), w.add_unit(1, Kind::Militia, x + 2 * FP, y));
    let (mut shots, mut hit, mut side) = (0, 0, 3 * FP);
    for i in 0..600 {
        let full = 1_000_000;
        w.get_mut(b).unwrap().hp = full;
        w.get_mut(b).unwrap().stance = Stance::Passive;
        let mut cmds = vec![(0, Command::Order { ids: vec![a], act: Act::Target(b), queued: false })];
        if i > 0 { cmds.clear() }
        if (how > 0 && i % 60 == 0) || (how == 2 && w.shots.iter().any(|s| s.launched + 1 == w.tick)) {
            side = -side;
            cmds.push((1, Command::Order { ids: vec![b], act: Act::Move { x: x + 2 * FP, y: y + side, fx: 0, fy: 0, attack: false, width: 0 }, queued: false }));
        }
        w.step(&cmds);
        shots += w.events.iter().filter(|e| matches!(e, Event::Land { .. })).count() as i32;
        hit += (w.get(b).unwrap().hp < full) as i32;
    }
    assert!(shots >= 10, "{shots}");
    hit * 100 / shots
}

/// Whoever keeps moving is missed, unless the archers know how to aim ahead; turning round fools them too.
#[test]
fn arrows_can_be_dodged() {
    let (stand, walk, led, turn) = (hits(0, false), hits(1, false), hits(1, true), hits(2, true));
    assert!(stand >= 95 && walk <= 35 && led >= 70 && turn <= led - 20, "{stand} {walk} {led} {turn}");
}

#[test]
fn a_group_scatters_from_under_a_boulder() {
    let lost = |run: bool| {
        let mut w = world(0);
        let (x, y) = arena(&mut w);
        let ids: Vec<u32> = (0..9).map(|i| w.add_unit(1, Kind::Archer, x + i % 3 * 700, y + i / 3 * 700)).collect();
        let all = |w: &World| ids.iter().filter_map(|&i| w.get(i)).map(|e| e.hp).sum::<i32>();
        let before = all(&w);
        let prof = Prof { kind: Kind::Mangonel, owner: 0, src: 0, atk: 30, pierce: false, home: 0, bonus: [(0, 0); 5], splash: 10, pos: (x, y), charge: false, capture: false };
        w.shots.push(Shot { from: (x - 7 * FP, y), to: (x + 700, y + 700), launched: w.tick, lands: w.tick + 18, target: 0, prof });
        if run { w.step(&[(1, Command::Order { ids: ids.clone(), act: Act::Scatter, queued: false })]) }
        for _ in 0..20 { w.step(&[]) }
        before - all(&w)
    };
    let (stood, ran) = (lost(false), lost(true));
    assert!(ran * 2 < stood, "{ran} against {stood}");
}

/// Over many volleys about as many arrows go astray as promised.
#[test]
fn some_arrows_miss() {
    let mut w = world(0);
    let (x, y) = arena(&mut w);
    let (a, b) = (w.add_unit(0, Kind::Archer, x - 2 * FP, y), w.add_unit(1, Kind::Militia, x + 2 * FP, y));
    w.players[1].stats[Kind::Militia as usize].atk = 0;
    w.get_mut(b).unwrap().hp = 1_000_000;
    w.get_mut(b).unwrap().stance = Stance::Hold;
    w.step(&[(0, Command::Order { ids: vec![a], act: Act::Target(b), queued: false })]);
    let (mut shot, mut astray) = (0, 0);
    for _ in 0..12_000 {
        w.step(&[]);
        for s in w.shots.iter().filter(|s| s.launched + 1 == w.tick && s.prof.owner == 0) { shot += 1; astray += (s.target == 0) as i32 }
    }
    assert!(shot > 300 && (8..=30).contains(&(astray * 100 / shot)), "{astray} of {shot} astray");
}

#[test]
fn a_kill_yields_plunder_and_more_from_whoever_is_ahead() {
    let take = |lead: i32| {
        let mut w = world(0);
        w.players[1].gathered[0] = lead;
        w.players[0].gathered[0] = 4000;
        let (x, y) = arena(&mut w);
        let (a, b) = (w.add_unit(0, Kind::Knight, x, y), w.add_unit(1, Kind::Knight, x + FP / 2, y));
        w.get_mut(b).unwrap().hp = 1;
        w.step(&[(0, Command::Order { ids: vec![a], act: Act::Target(b), queued: false })]);
        run(&mut w, 100);
        assert!(w.get(b).is_none());
        w.players[0].looted
    };
    let (even, ahead, behind) = (take(4000), take(40_000), take(0));
    assert!(even > 0 && ahead > even && behind < even, "{behind} {even} {ahead}");
}

/// A Byzantine takes less harm in front of his own town than far away.
#[test]
fn home_ground_protects_its_people() {
    let hurt = |near: bool| {
        let mut w = World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 3, pop: 100, seats: vec![Seat { civ: 2, team: 0, ai: 0, boost: 0 }, Seat { civ: 1, team: 1, ai: 0, boost: 0 }] });
        let (x, y) = if near { let (x, y) = home(&w, 0); (x + 4 * FP, y) } else { arena(&mut w) };
        let u = w.add_unit(0, Kind::Knight, x, y);
        let e = w.get(u).unwrap();
        let (x, y, hp) = (e.x, e.y, e.hp);
        run(&mut w, 30);
        w.shots.push(Shot { from: (x, y), to: (x, y), launched: w.tick, lands: w.tick, target: u, prof: Prof { kind: Kind::Knight, owner: 1, src: 0, atk: 42, pierce: false, home: 0, bonus: [(0, 0); 5], splash: 0, pos: (x, y), charge: false, capture: false } });
        run(&mut w, 1);
        hp - w.get(u).unwrap().hp
    };
    let (home, away) = (hurt(true), hurt(false));
    assert!(home > 0 && home < away, "{home} at home, {away} away");
}

#[test]
fn a_handicap_helps_the_weaker_player() {
    let of = |boost| { let w = World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 3, pop: 100, seats: (0..2).map(|i| Seat { civ: 0, team: i, ai: 0, boost }).collect() }); (w.players[0].eco.gather[1], w.players[0].stats[Kind::Knight as usize].hp) };
    let (plain, helped) = (of(0), of(50));
    assert_eq!((helped.0, helped.1), (plain.0 * 3 / 2, plain.1 * 5 / 4));
}

#[test]
fn a_ram_sent_at_a_building_behind_walls_out_of_its_sight_breaks_in() {
    let mut w = world(0);
    let (x, y) = arena(&mut w);
    wall_off(&mut w, x / FP, y / FP);
    let house = w.add_building(0, Kind::House, x / FP + 4, y / FP, true);
    let ram = w.add_unit(1, Kind::Ram, x - 20 * FP, y);
    w.step(&[(1, Command::Order { ids: vec![ram], act: Act::Target(house), queued: false })]);
    run(&mut w, 6000);
    assert!(w.get(house).is_none(), "{:?} at {:?}", w.get(ram).map(|e| e.order), w.get(ram).map(|e| (e.x / FP, e.y / FP)));
}

#[test]
fn the_computer_makes_room_for_soldiers_when_captives_fill_its_town() {
    let mut w = world(3);
    w.pop_limit = 60;
    let (x, y) = home(&w, 0);
    for i in 0..60 { w.add_unit(0, Kind::Villager, x + (i % 10 - 5) * FP / 2, y + 4 * FP + i / 10 * FP / 2); }
    // Idle boats go as well, in a pass that still has plans for them.
    for i in 0..3 { w.add_unit(0, Kind::FishingShip, x + i * FP, y + 6 * FP); }
    run(&mut w, 200);
    assert!(w.count(0, Kind::Villager) > 60);
    w.players[0].age = 2;
    w.add_building(0, Kind::Barracks, x / FP + 8, y / FP + 8, true);
    for _ in 0..6000 { w.players[0].res = [3000; 4]; w.step(&[]) }
    assert!(w.count(0, Kind::Villager) < 40 && w.iter().filter(|e| e.owner == 0 && e.kind.is_military()).count() > 15, "{}", w.count(0, Kind::Villager));
}

#[test]
fn whoever_is_sent_onto_a_castle_stands_before_it() {
    let mut w = World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 3, pop: 200, seats: (0..2).map(|i| Seat { civ: i, team: i, ai: 0, boost: 0 }).collect() });
    w.tame();
    for t in 0..w.map.res.len() { if w.map.res[t] != R_NONE { w.map.clear_res(t) } }
    let c = w.map.n / 2;
    w.add_building(0, Kind::Castle, c, c, true);
    let ids: Vec<u32> = (0..6).map(|i| w.add_unit(0, Kind::Militia, (c - 15) * FP, (c - 2 + i) * FP)).collect();
    w.step(&[(0, Command::Order { ids: ids.clone(), act: Act::Move { x: (c + 2) * FP, y: (c + 2) * FP, fx: 0, fy: 0, attack: false, width: 0 }, queued: false })]);
    for _ in 0..800 { w.step(&[]) }
    for e in ids.iter().map(|&i| w.get(i).unwrap()) { assert!((c - 4..=c).contains(&(e.x / FP)) && (e.y / FP - c - 1).abs() <= 3, "{:?}", (e.x / FP - c, e.y / FP - c)) }
}
