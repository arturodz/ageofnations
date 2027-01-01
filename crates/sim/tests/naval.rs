//! Transports: aboard, across and ashore again.
use sim::*;

fn run(w: &mut World, n: u32) { for _ in 0..n { w.step(&[]) } }
fn order(p: u8, ids: &[u32], act: Act) -> (u8, Command) { (p, Command::Order { ids: ids.to_vec(), act, queued: false }) }
fn walk(x: i32, y: i32, attack: bool) -> Act { Act::Move { x, y, fx: 0, fy: 0, attack, width: 0 } }

/// A bare map with a strait 12 tiles wide from top to bottom; gives the middle of it.
fn strait() -> (World, i32, i32) { strait_of(0) }
fn strait_of(ai: u8) -> (World, i32, i32) {
    let mut w = World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 5, pop: 200, seats: (0..2).map(|i| Seat { civ: i, team: i, ai: if i == 0 { ai } else { 0 }, boost: 0 }).collect() });
    let (n, c) = (w.map.n, w.map.n / 2);
    for t in 0..w.map.res.len() {
        let (x, y) = w.map.xy(t);
        if (x - c).abs() < 20 && (y - c).abs() < 14 || (x - c).abs() < 6 { if w.map.res[t] != 0 { w.map.clear_res(t) } w.map.cover[t] = 0 }
        if (x - c).abs() < 6 { w.map.terrain[t] = WATER }
    }
    w.map.height.fill(0);
    w.map.version += 1;
    w.isles = chart(&w.map);
    (w, n * FP / 2, n * FP / 2)
}

#[test]
fn a_transport_fetches_people_and_lands_them_across_the_water() {
    let (mut w, x, y) = strait();
    let ship = w.add_unit(0, Kind::Transport, x + 2 * FP, y - 8 * FP);
    let mut crew: Vec<u32> = (0..8).map(|i| w.add_unit(0, [Kind::Militia, Kind::Knight, Kind::Mangonel, Kind::Villager][i % 4], x - 10 * FP, y + i as i32 * 800)).collect();
    crew.push(w.add_unit(0, Kind::Sheep, x - 10 * FP, y));
    run(&mut w, 1);
    let pop = w.players[0].pop;
    // Neither somebody else's ship nor one that fights takes anybody in.
    let (galley, theirs) = (w.add_unit(0, Kind::Galley, x, y + 9 * FP), w.add_unit(1, Kind::Transport, x, y + 12 * FP));
    w.step(&[order(0, &crew, Act::Enter(galley)), order(0, &crew, Act::Enter(theirs))]);
    assert!(crew.iter().all(|i| w.get(*i).unwrap().order == Order::Idle));
    w.step(&[order(0, &crew, Act::Enter(ship))]);
    run(&mut w, 400);
    assert_eq!(w.get(ship).unwrap().guests.len(), 8, "everybody but the sheep");
    assert!(w.players[0].pop >= pop);
    w.step(&[order(0, &[ship], Act::Unload { x: x + 10 * FP, y })]);
    run(&mut w, 30);
    let (s, e) = (w.get(ship).unwrap(), w.get(crew[0]).unwrap());
    assert!(e.inside == ship && dist(e.x - s.x, e.y - s.y) < FP, "they travel with the ship");
    run(&mut w, 400);
    assert!(w.get(ship).unwrap().guests.is_empty());
    for i in &crew[..8] {
        let e = w.get(*i).unwrap();
        assert!(e.inside == 0 && e.x > x + 6 * FP && e.x < x + 12 * FP && w.map.open(w.map.tile_at(e.x, e.y), 0), "{:?}", ((e.x - x) / FP, (e.y - y) / FP));
    }
    // Once ashore they march on.
    w.step(&[order(0, &crew[..8], walk(x + 14 * FP, y, false))]);
    run(&mut w, 300);
    assert!(crew[..8].iter().all(|i| w.get(*i).unwrap().x > x + 10 * FP));
}

#[test]
fn nobody_gets_off_at_sea_and_all_go_down_with_the_ship() {
    let (mut w, x, y) = strait();
    let ship = w.add_unit(0, Kind::Transport, x - 5 * FP, y);
    let crew: Vec<u32> = (0..14).map(|i| w.add_unit(0, Kind::Archer, x - 8 * FP, y + (i - 7) * 500)).collect();
    w.step(&[order(0, &crew, Act::Enter(ship))]);
    run(&mut w, 300);
    assert_eq!(w.get(ship).unwrap().guests.len(), 10, "no more than there is room for");
    // By the shore one may step off.
    let first = w.get(ship).unwrap().guests[0];
    w.step(&[(1, Command::Release { at: ship, who: 0 }), (0, Command::Release { at: ship, who: first })]);
    assert!(w.get(ship).unwrap().guests.len() == 9 && w.get(first).unwrap().inside == 0);
    w.step(&[order(0, &[ship], walk(x, y, false))]);
    run(&mut w, 150);
    w.step(&[(0, Command::Release { at: ship, who: 0 })]);
    assert_eq!(w.get(ship).unwrap().guests.len(), 9);
    w.step(&[(0, Command::Delete { ids: vec![ship] })]);
    run(&mut w, 2);
    assert_eq!(crew.iter().filter(|i| w.get(**i).is_some()).count(), 5);
}

#[test]
fn dock_work_makes_room_aboard() {
    let (mut w, x, y) = strait();
    let ship = w.add_unit(0, Kind::Transport, x, y);
    assert_eq!(w.room(w.get(ship).unwrap()), 10);
    for name in ["Careening", "Dry Dock"] { w.grant(0, TECHS.iter().position(|t| t.name == name).unwrap()) }
    assert_eq!(w.room(w.get(ship).unwrap()), 20);
}

#[test]
fn computers_build_ships_and_land_an_army_on_the_other_island() {
    // Not every match sees an early landing, but some do.
    let lands = |seed: u64| {
        let mut w = World::new(&Setup { map: MapKind::Archipelago, size: Default::default(), rules: Default::default(), seed, pop: 200, seats: (0..2).map(|i| Seat { civ: i * 7 + 3, team: i, ai: 3, boost: 0 }).collect() });
        let sea = chart(&w.map);
        let home: Vec<i16> = (0..2).map(|p| w.iter().find(|e| e.owner == p && e.kind == Kind::TownCenter).map(|e| sea[w.map.tile_at(e.x, e.y)]).unwrap()).collect();
        while w.tick < 26 * 1200 && w.over.is_none() {
            w.step(&[]);
            if w.tick % 100 == 0 && (0..2).any(|p| w.iter().filter(|e| e.owner == p && e.kind.is_military() && e.inside == 0 && sea[w.map.tile_at(e.x, e.y)] == home[1 - p as usize]).count() >= 6) { return true }
        }
        false
    };
    assert!((1..5).any(lands));
}

/// A sea over the whole middle of the map, and two fleets of the same price on it, `gap` tiles apart; `back` has the first one keep
/// its distance between shots. Gives how much of each is left, in percent.
fn sea_fight(kinds: [Kind; 2], gap: i32, back: bool) -> [i32; 2] {
    let (mut w, c, _) = strait();
    for t in 0..w.map.res.len() {
        let (x, y) = w.map.xy(t);
        if (x * FP - c).abs() < 30 * FP && (y * FP - c).abs() < 22 * FP { if w.map.res[t] != 0 { w.map.clear_res(t) } w.map.cover[t] = 0; w.map.terrain[t] = WATER }
    }
    w.map.version += 1;
    let n = kinds.map(|k| 2400 / BASE[k as usize].cost.iter().sum::<i32>());
    for p in 0..2 { for i in 0..n[p] { w.add_unit(p as u8, kinds[p], c + (p as i32 * 2 - 1) * (gap * FP / 2 + i / 8 * FP * 3 / 2), c + (i % 8 - 4) * FP * 5 / 4); } }
    let fleet = |w: &World, p: u8| w.iter().filter(|e| e.owner == p && e.kind.is_ship()).map(|e| e.id).collect::<Vec<_>>();
    let left = |w: &World, p: u8| w.iter().filter(|e| e.owner == p && e.kind.is_ship()).map(|e| e.hp * 100 / w.stat(e).hp).sum::<i32>() / n[p as usize];
    w.step(&[0, 1].map(|p| order(p, &fleet(&w, p), walk(c - (p as i32 * 2 - 1) * 3 * FP, c, true))));
    for t in 0..3000 {
        let (us, them) = (fleet(&w, 0), fleet(&w, 1));
        if us.is_empty() || them.is_empty() { break }
        let at = w.get(them[0]).unwrap();
        let orders = match t % 36 { 0 if back && t > 100 => vec![order(0, &us, walk(at.x, at.y, true))], 10 if back && t > 100 => vec![order(0, &us, walk(c - 28 * FP, at.y, false))], _ => vec![] };
        w.step(&orders);
    }
    [left(&w, 0), left(&w, 1)]
}

#[test]
fn every_warship_has_its_match() {
    use Kind::*;
    let wins = |a, b, gap, back| { let [x, y] = sea_fight([a, b], gap, back); assert!(x > y + 10, "{a:?} {x}% against {b:?} {y}%, {gap} tiles apart") };
    wins(FireShip, Galley, 3, false);
    // Galleys that keep away from the flames wear them down.
    wins(Galley, FireShip, 16, true);
    for fast in [Galley, FireShip, DemoShip] { wins(fast, CannonGalleon, 16, false) }
    // One demolition ship among a crowd takes more than its price with it, and a lone galley is not worth one.
    let blast = |n: i32| {
        let (mut w, x, y) = strait();
        let crowd: Vec<u32> = (0..n).map(|i| w.add_unit(1, Galley, x + i % 3 * FP, y + i / 3 * FP)).collect();
        let demo = w.add_unit(0, DemoShip, x - 3 * FP, y);
        w.step(&[order(0, &[demo], Act::Target(crowd[0]))]);
        run(&mut w, 100);
        n * BASE[Galley as usize].hp - crowd.iter().filter_map(|&g| w.get(g)).map(|e| e.hp).sum::<i32>()
    };
    let (one, many) = (blast(1), blast(6));
    assert!(one < BASE[Galley as usize].hp && many >= BASE[Galley as usize].hp * 2, "{one} {many}");
}

#[test]
fn cannon_galleons_bring_a_castle_down_from_beyond_its_reach() {
    for ai in [0, 3] {
        let (mut w, x, y) = strait_of(ai);
        w.players[0].age = 3;
        let castle = w.add_building(1, Kind::Castle, x / FP + 8, y / FP - 2, true);
        w.add_building(0, Kind::Dock, x / FP - 6, y / FP + 6, true);
        let guns: Vec<u32> = (0..3).map(|i| w.add_unit(0, Kind::CannonGalleon, x - 3 * FP, y + (i + 5) * 2 * FP)).collect();
        for i in 0..5 { w.add_unit(0, Kind::Galley, x - FP, y + (i - 1) * 2 * FP); }
        if ai == 0 { w.step(&[order(0, &guns, Act::Target(castle))]) }
        run(&mut w, 2400);
        assert!(w.get(castle).is_none_or(|c| c.hp < w.stat(c).hp / 4), "ai {ai}: {:?}", w.get(castle).map(|c| c.hp));
        assert!(guns.iter().all(|&g| w.get(g).is_some_and(|g| g.hp == w.stat(g).hp)), "ai {ai}");
    }
}

#[test]
fn the_hill_of_an_island_map_is_an_island_for_all() {
    for map in MAP_KINDS.into_iter().filter(|m| m.isles()) { for seed in 1..5 {
        let w = World::new(&Setup { map, size: Default::default(), rules: Rules { victory: Victory::Hill, ..Default::default() }, seed, pop: 200, seats: (0..4).map(|i| Seat { civ: i, team: i, ai: 0, boost: 0 }).collect() });
        let (x, y) = w.hill.unwrap();
        let land = |x: i32, y: i32| w.isles[w.map.tile_at(x, y)];
        assert!(land(x, y) > 0 && w.iter().filter(|e| e.kind == Kind::TownCenter).all(|e| land(e.x, e.y) != land(x, y)), "{map:?} {seed}");
    } }
}
