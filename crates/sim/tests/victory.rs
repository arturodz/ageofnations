//! The ways to win and to begin.
use sim::*;

fn world(rules: Rules, players: u8, ai: u8) -> World {
    World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules, seed: 3, pop: 200, seats: (0..players).map(|i| Seat { civ: i, team: i, ai, boost: 0 }).collect() })
}
fn win(victory: Victory) -> Rules { Rules { victory, ..Default::default() } }
fn begin(start: Start) -> Rules { Rules { start, ..Default::default() } }
fn steps(w: &mut World, n: u32) { for _ in 0..n { w.step(&[]) } }
fn home(w: &World, p: u8) -> (i32, i32) { w.iter().find(|e| e.owner == p && e.kind == Kind::TownCenter).map(|e| (e.x / FP, e.y / FP)).unwrap() }
/// A finished building a little way from the town, on cleared ground.
fn build(w: &mut World, p: u8, k: Kind, dx: i32, dy: i32) -> u32 {
    let (x, y) = home(w, p);
    for b in 0..6 { for a in 0..6 { let t = w.map.idx(x + dx + a, y + dy + b); if w.map.res[t] != R_NONE { w.map.clear_res(t) } } }
    w.add_building(p, k, x + dx, y + dy, true)
}
fn order(p: u8, id: u32, act: Act) -> [(u8, Command); 1] { [(p, Command::Order { ids: vec![id], act, queued: false })] }

#[test]
fn every_player_has_relics_as_near_as_everybody_else() {
    for map in RANKED { for (players, seed) in [(2u8, 1), (4, 2), (8, 3)] {
        let w = World::new(&Setup { map, size: Default::default(), rules: Default::default(), seed, pop: 200, seats: (0..players).map(|i| Seat { civ: i, team: i, ai: 0, boost: 0 }).collect() });
        assert!(w.relics.len() > players as usize, "{map:?} with {players}: {} relics", w.relics.len());
        // The first lies in the middle, as far for everybody to walk as the ground allows.
        let near: Vec<i32> = (0..players).map(|p| { let h = home(&w, p); w.relics[1..].iter().map(|r| dist(r.x / FP - h.0, r.y / FP - h.1)).min().unwrap() }).collect();
        assert!(near.iter().max().unwrap() - near.iter().min().unwrap() <= 2, "{map:?} with {players}: {near:?}");
    } }
}

#[test]
fn nobody_buries_a_relic() {
    let mut w = world(Rules::default(), 2, 0);
    let (x, y) = home(&w, 0);
    (w.relics[0].x, w.relics[0].y) = ((x + 8) * FP, (y - 5) * FP);
    let house = build(&mut w, 0, Kind::House, 7, -6);
    let r = w.relics[0];
    assert!(w.map.occ[w.map.tile_at(r.x, r.y)] != house && dist(r.x / FP - x - 8, r.y / FP - y + 5) <= 3, "{r:?}");
}

#[test]
fn relics_are_carried_kept_and_win() {
    let mut w = world(Rules::default(), 2, 0);
    w.tame();
    let abbey = build(&mut w, 0, Kind::Monastery, 6, -2);
    let (x, y) = home(&w, 0);
    let monk = w.add_unit(0, Kind::Monk, (x + 5) * FP, (y + 4) * FP);
    w.relics.truncate(2);
    for (i, r) in w.relics.iter_mut().enumerate() { (r.x, r.y) = ((x + 8 + i as i32) * FP, (y + 5) * FP) }
    steps(&mut w, 12);
    w.step(&order(0, monk, Act::Relic(0)));
    for _ in 0..600 { w.step(&[]); if w.carries(monk) { break } }
    assert!(w.carries(monk));
    // Falls with the monk.
    w.get_mut(monk).unwrap().hp = 0;
    steps(&mut w, 8);
    assert!(w.relics[0].by == 0 && w.get(monk).is_none());
    // Another brings both in, one after the other, without being told where.
    let monk = w.add_unit(0, Kind::Monk, (x + 5) * FP, (y + 4) * FP);
    for i in 0..2 { w.step(&order(0, monk, Act::Relic(i))); steps(&mut w, 700) }
    assert_eq!(w.treasure(0), 2);
    let gold = w.players[0].res[GOLD];
    steps(&mut w, 480);
    assert_eq!(w.players[0].res[GOLD] - gold, 20);
    assert!(w.clocks.len() == 1 && w.clocks[0].how == How::Relics && w.clocks[0].team == 0);
    // Without the monastery they lie there again, and nobody is winning.
    w.step(&[(0, Command::Delete { ids: vec![abbey] })]);
    steps(&mut w, 21);
    assert!(w.relics.iter().all(|r| r.by == 0) && w.clocks.is_empty() && w.over.is_none());
    let abbey = build(&mut w, 0, Kind::Monastery, 6, -2);
    for r in &mut w.relics { r.by = abbey }
    steps(&mut w, WAIT + 40);
    assert_eq!((w.over, w.won), (Some(0), How::Relics));
}

#[test]
fn a_wonder_wins_while_it_stands() {
    let mut w = world(Rules::default(), 2, 0);
    w.players[0].res = [5000; 4];
    assert!(w.early(0, Kind::Wonder));
    for age in 0..3 { w.grant(0, age) }
    assert!(!w.early(0, Kind::Wonder));
    let id = build(&mut w, 0, Kind::Wonder, -10, -10);
    steps(&mut w, 40);
    assert!(w.clocks.len() == 1 && w.get(id).unwrap().seen == u8::MAX, "everybody is told and shown");
    w.step(&[(0, Command::Delete { ids: vec![id] })]);
    steps(&mut w, 21);
    assert!(w.clocks.is_empty());
    build(&mut w, 0, Kind::Wonder, -10, -10);
    steps(&mut w, WAIT + 40);
    assert_eq!((w.over, w.won), (Some(0), How::Wonder));
    // Where it would not win nobody can build one.
    let mut w = world(win(Victory::Conquest), 2, 0);
    for age in 0..3 { w.grant(0, age) }
    assert!(w.early(0, Kind::Wonder));
}

#[test]
fn whoever_loses_their_king_is_out() {
    let mut w = world(win(Victory::Regicide), 3, 0);
    let king = |w: &World, p: u8| w.iter().find(|e| e.owner == p && e.kind == Kind::King).map(|e| e.id);
    let k = king(&w, 1).unwrap();
    w.step(&[(1, Command::Delete { ids: vec![k] })]);
    assert!(king(&w, 1).is_some() && !w.converts(0, w.get(k).unwrap()), "no king leaves of his own accord");
    let castle = build(&mut w, 1, Kind::Castle, 7, -2);
    w.step(&order(1, k, Act::Enter(castle)));
    steps(&mut w, 400);
    assert_eq!(w.get(k).unwrap().inside, castle);
    w.step(&[(1, Command::Release { at: castle, who: 0 })]);
    w.get_mut(k).unwrap().hp = 0;
    steps(&mut w, 25);
    assert!(!w.players[1].alive && w.over.is_none());
    let k = king(&w, 2).unwrap();
    w.get_mut(k).unwrap().hp = 0;
    steps(&mut w, 25);
    assert_eq!((w.over, w.won), (Some(0), How::Regicide));
}

#[test]
fn the_hill_is_won_by_whoever_is_alone_there() {
    let mut w = world(win(Victory::Hill), 2, 0);
    w.tame();
    let (x, y) = w.hill.unwrap();
    assert!(!w.map.open(w.map.tile_at(x, y), 0), "the monument stands in the way");
    let ours = w.add_unit(0, Kind::Knight, x + 3 * FP, y);
    w.get_mut(ours).unwrap().stance = Stance::Passive;
    steps(&mut w, 21);
    let ends = w.clocks[0].ends;
    let theirs = w.add_unit(1, Kind::Villager, x - 4 * FP, y);
    steps(&mut w, 40);
    assert_eq!(w.clocks[0].ends, ends, "villagers hold nothing");
    let knight = w.add_unit(1, Kind::Knight, x - 4 * FP, y);
    w.get_mut(knight).unwrap().stance = Stance::Passive;
    steps(&mut w, 100);
    assert!(w.clocks[0].stays && w.clocks[0].ends >= ends + 80);
    w.step(&[(0, Command::Delete { ids: vec![ours] }), (1, Command::Delete { ids: vec![theirs] })]);
    steps(&mut w, 21);
    assert_eq!(w.clocks[0].team, 1);
    steps(&mut w, HOLD + 40);
    assert_eq!((w.over, w.won), (Some(1), How::Hill));
}

#[test]
fn scores_decide_by_time_or_by_points() {
    for (v, ticks) in [(Victory::Time(20), 20 * 1200), (Victory::Points(5_000), 21)] {
        let mut w = world(win(v), 2, 0);
        w.players[1].killed = if ticks > 21 { 500 } else { 24_990 };
        if ticks > 21 { steps(&mut w, ticks - 1); assert!(w.over.is_none()) }
        w.players[1].killed += 20_000;
        steps(&mut w, 22);
        assert_eq!((w.over, w.won), (Some(1), How::Score));
    }
}

#[test]
fn a_treaty_keeps_the_peace_for_its_time() {
    let mut w = world(begin(Start::Treaty(10)), 2, 0);
    w.tame();
    let (x, y) = home(&w, 1);
    let man = w.add_unit(0, Kind::Knight, (x + 6) * FP, (y + 6) * FP);
    let prey = w.iter().find(|e| e.owner == 1 && e.kind == Kind::Villager).unwrap().id;
    w.step(&order(0, man, Act::Target(prey)));
    steps(&mut w, 1200);
    assert!(w.get(prey).is_some() && w.get(man).unwrap().hp == w.stat(w.get(man).unwrap()).hp, "neither he nor the town center struck a blow");
    w.tick = w.truce();
    w.step(&order(0, man, Act::Target(prey)));
    steps(&mut w, 600);
    assert!(w.get(prey).is_none() || w.get(man).is_none_or(|m| m.hp < w.stat(m).hp));
}

#[test]
fn nomads_settle_and_full_stores_are_full() {
    let mut w = world(begin(Start::Nomad), 2, 3);
    assert_eq!(w.count(0, Kind::TownCenter), 0);
    steps(&mut w, 6 * 1200);
    for p in 0..2 { assert!(w.players[p].alive && w.players[p].settled && w.count(p as u8, Kind::Villager) > 8, "player {p} has {} villagers", w.count(p as u8, Kind::Villager)) }
    let w = world(begin(Start::Rich), 2, 0);
    assert!(w.players.iter().all(|p| p.age == 3 && p.res[WOOD] >= 20_000));
}

#[test]
fn only_what_is_on_the_list_is_a_rule() {
    assert!(Rules::default().valid() && begin(Start::Treaty(20)).valid());
    assert!(!win(Victory::Time(0)).valid() && !win(Victory::Points(1)).valid() && !begin(Start::Treaty(255)).valid());
}
