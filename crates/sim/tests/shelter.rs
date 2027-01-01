//! Garrisons, the town bell, stances, patrols and formations.
use sim::*;

fn world() -> World {
    World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 5, pop: 200, seats: (0..2).map(|i| Seat { civ: i, team: i, ai: 0, boost: 0 }).collect() })
}
fn run(w: &mut World, n: u32) { for _ in 0..n { w.step(&[]) } }
/// Flat, empty ground in the middle of the map.
fn field(w: &mut World) -> (i32, i32) {
    let c = w.map.n / 2;
    for t in 0..w.map.res.len() {
        let (x, y) = w.map.xy(t);
        if (x - c).abs() < 14 && (y - c).abs() < 14 { if w.map.res[t] != 0 { w.map.clear_res(t) } w.map.cover[t] = 0 }
    }
    w.map.height.fill(0);
    (c * FP, c * FP)
}
fn order(p: u8, ids: &[u32], act: Act) -> (u8, Command) { (p, Command::Order { ids: ids.to_vec(), act, queued: false }) }
fn walk(x: i32, y: i32, attack: bool) -> Act { Act::Move { x, y, fx: 0, fy: 0, attack, width: 0 } }
fn guests(w: &World, b: u32) -> usize { w.get(b).unwrap().guests.len() }

#[test]
fn each_building_takes_in_its_own_sort_up_to_its_room() {
    let mut w = world();
    let (x, y) = field(&mut w);
    let at = (x / FP, y / FP);
    let (tower, castle) = (w.add_building(0, Kind::Tower, at.0, at.1 - 5, true), w.add_building(0, Kind::Castle, at.0, at.1 + 4, true));
    let theirs = w.add_building(1, Kind::Tower, at.0 + 9, at.1, true);
    let site = w.add_building(0, Kind::Tower, at.0 - 9, at.1, false);
    let mut add = |k| w.add_unit(0, k, x, y);
    let (foot, knight, ram) = ((0..7).map(|i| add([Kind::Villager, Kind::Archer, Kind::Militia, Kind::Monk][i % 4])).collect::<Vec<_>>(), add(Kind::Knight), add(Kind::Ram));
    let captive = add(Kind::Villager);
    w.get_mut(captive).unwrap().captive = 2;
    let all = [&foot[..], &[knight, ram, captive]].concat();
    w.step(&[order(0, &all, Act::Enter(theirs)), order(0, &all, Act::Enter(site)), order(0, &all, Act::Enter(99))]);
    assert!(all.iter().all(|i| w.get(*i).unwrap().order == Order::Idle), "only a finished building of one's own");
    w.step(&[order(0, &all, Act::Enter(tower))]);
    run(&mut w, 200);
    assert_eq!(guests(&w, tower), 5);
    assert!([knight, ram, captive].iter().all(|i| w.get(*i).unwrap().inside == 0));
    w.step(&[order(0, &[knight, ram], Act::Enter(castle))]);
    run(&mut w, 200);
    assert_eq!(w.get(castle).unwrap().guests, [knight]);
    // Out one by one, and nobody but the owner has a say. Those inside take no other orders.
    let first = w.get(tower).unwrap().guests[0];
    w.step(&[(1, Command::Release { at: tower, who: 0 }), (0, Command::Release { at: castle, who: first }), order(0, &[first], walk(x, y, false))]);
    assert_eq!((guests(&w, tower), guests(&w, castle)), (5, 1));
    w.step(&[(0, Command::Release { at: tower, who: first })]);
    assert!(guests(&w, tower) == 4 && w.get(first).unwrap().inside == 0);
    w.step(&[(0, Command::Release { at: tower, who: 0 })]);
    assert!(guests(&w, tower) == 0 && foot.iter().all(|i| w.get(*i).unwrap().inside == 0));
}

#[test]
fn inside_is_safe_restful_and_counted_until_the_building_falls() {
    let mut w = world();
    let (x, y) = field(&mut w);
    let tower = w.add_building(0, Kind::Tower, x / FP, y / FP, true);
    let vs: Vec<u32> = (0..3).map(|i| w.add_unit(0, Kind::Villager, x - 2 * FP, y + i * 600)).collect();
    run(&mut w, 1);
    let pop = w.players[0].pop;
    w.step(&[order(0, &vs, Act::Enter(tower))]);
    run(&mut w, 100);
    w.get_mut(vs[0]).unwrap().hp = 5;
    let foes: Vec<u32> = [Kind::Militia, Kind::Mangonel, Kind::Monk].map(|k| w.add_unit(1, k, x + 5 * FP, y)).to_vec();
    for f in &foes { w.get_mut(*f).unwrap().hp = 100_000 }
    let mut cmds: Vec<_> = vs.iter().map(|v| order(1, &foes, Act::Target(*v))).collect();
    cmds.push(order(1, &foes[..1], Act::Capture(true)));
    w.step(&cmds);
    run(&mut w, 240);
    assert!(vs.iter().all(|v| w.get(*v).is_some_and(|e| e.owner == 0 && e.inside == tower)));
    assert!(w.get(vs[0]).unwrap().hp >= 14 && w.players[0].pop == pop);
    assert_eq!(w.volley(w.get(tower).unwrap()), 4);
    // Somebody let go in there leaves no ghost behind.
    w.step(&[(0, Command::Delete { ids: vec![vs[2]] })]);
    assert_eq!(guests(&w, tower), 2);
    w.step(&[(0, Command::Delete { ids: vec![tower] })]);
    for v in &vs[..2] {
        let e = w.get(*v).unwrap();
        assert!(e.inside == 0 && dist(e.x - x, e.y - y) < 4 * FP);
    }
    // In the open again, they can be carried off.
    w.step(&[(1, Command::Delete { ids: foes[1..].to_vec() }), order(1, &foes[..1], Act::Target(vs[0]))]);
    run(&mut w, 300);
    assert!(w.get(vs[0]).is_some_and(|e| e.owner == 1 && e.captive == 1));
}

#[test]
fn a_tower_in_a_wall_is_no_way_through_it() {
    let mut w = world();
    let (x, y) = field(&mut w);
    let tower = w.add_building(0, Kind::Tower, x / FP, y / FP, true);
    for i in 0..w.map.n { if w.map.occ[w.map.idx(x / FP, i)] == 0 { w.add_building(0, Kind::Wall, x / FP, i, true); } }
    let u = w.add_unit(0, Kind::Militia, x - 4 * FP, y);
    w.step(&[order(0, &[u], Act::Enter(tower)), (0, Command::Rally { at: tower, x: x + 6 * FP, y })]);
    run(&mut w, 200);
    assert_eq!(w.get(u).unwrap().inside, tower);
    w.step(&[(0, Command::Release { at: tower, who: u })]);
    run(&mut w, 300);
    assert!(w.get(u).unwrap().x < x);
}

#[test]
fn a_side_with_villagers_only_inside_is_not_beaten() {
    let mut w = world();
    let (x, y) = field(&mut w);
    let tower = w.add_building(0, Kind::Tower, x / FP, y / FP, true);
    let v = w.add_unit(0, Kind::Villager, x - FP, y);
    w.step(&[order(0, &[v], Act::Enter(tower))]);
    run(&mut w, 60);
    let rest: Vec<u32> = w.iter().filter(|e| e.owner == 0 && e.id != v && e.id != tower).map(|e| e.id).collect();
    w.step(&[(0, Command::Delete { ids: rest })]);
    run(&mut w, 60);
    assert!(w.players[0].alive);
    w.step(&[(0, Command::Delete { ids: vec![v] })]);
    run(&mut w, 60);
    assert!(!w.players[0].alive);
}

#[test]
fn new_units_can_gather_inside() {
    let mut w = world();
    let tc = w.iter().find(|e| e.owner == 0 && e.kind == Kind::TownCenter).map(|e| (e.id, e.x, e.y)).unwrap();
    w.step(&[(0, Command::Rally { at: tc.0, x: tc.1, y: tc.2 }), (0, Command::Train { at: tc.0, kind: Kind::Villager, n: 2 })]);
    run(&mut w, 2 * 25 * GSEC as u32 + 5);
    assert_eq!(guests(&w, tc.0), 2);
    // Let out, they do not walk straight back in.
    w.step(&[(0, Command::Release { at: tc.0, who: 0 })]);
    run(&mut w, 60);
    assert_eq!(guests(&w, tc.0), 0);
}

#[test]
fn the_bell_sends_villagers_in_and_back_to_the_same_work() {
    let mut w = world();
    let tc = w.iter().find(|e| e.owner == 0 && e.kind == Kind::TownCenter).map(|e| (e.id, e.x, e.y)).unwrap();
    let vs: Vec<u32> = w.iter().filter(|e| e.owner == 0 && e.kind == Kind::Villager).map(|e| e.id).collect();
    let tree = w.find_res(w.map.tile_at(tc.1, tc.2), R_TREE, 30, 0, 0).unwrap() as u32;
    let queued = |id, act| (0, Command::Order { ids: vec![id], act, queued: true });
    w.step(&[order(0, &vs[..2], Act::Gather(tree)), queued(vs[1], walk(tc.1 + 9 * FP, tc.2, false))]);
    run(&mut w, 260);
    let work = |w: &World| vs.iter().map(|v| { let e = w.get(*v).unwrap(); (e.order, e.queue.clone(), e.returning) }).collect::<Vec<_>>();
    let (before, idle) = (work(&w), w.get(vs[2]).map(|e| (e.x, e.y)).unwrap());
    w.step(&[(0, Command::Bell(true))]);
    run(&mut w, 400);
    assert!(guests(&w, tc.0) == vs.len() && w.players[0].bell);
    w.step(&[(0, Command::Bell(true)), (1, Command::Bell(false))]);
    assert_eq!(guests(&w, tc.0), vs.len());
    w.step(&[(0, Command::Bell(false))]);
    assert_eq!(work(&w)[..2], before[..2]);
    run(&mut w, 200);
    let e = w.get(vs[2]).unwrap();
    assert!(e.order == Order::Idle && dist(e.x - idle.0, e.y - idle.1) < FP, "back to where he stood");
    // An order of the player's own beats the bell.
    w.step(&[(0, Command::Bell(true)), order(0, &vs[..1], Act::Stop)]);
    run(&mut w, 5);
    assert_eq!(w.get(vs[0]).unwrap().order, Order::Idle);
}

#[test]
fn only_as_many_run_as_there_is_room_and_they_change_shelter_when_one_falls() {
    let mut w = world();
    let (x, y) = field(&mut w);
    let old: Vec<u32> = w.iter().filter(|e| e.owner == 0).map(|e| e.id).collect();
    let towers = [-4, 4].map(|d| w.add_building(0, Kind::Tower, x / FP + d, y / FP, true));
    let vs: Vec<u32> = (0..8).map(|i| w.add_unit(0, Kind::Villager, x - 2 * FP, y + (i - 4) * 700)).collect();
    w.step(&[(0, Command::Delete { ids: old })]);
    w.step(&[(0, Command::Bell(true))]);
    run(&mut w, 300);
    assert_eq!(towers.map(|t| guests(&w, t)), [5, 3]);
    w.step(&[(0, Command::Delete { ids: vec![towers[0]] })]);
    run(&mut w, 300);
    assert_eq!(guests(&w, towers[1]), 5);
    assert!(vs.iter().filter(|v| w.get(**v).unwrap().inside == 0).count() == 3);
}

/// Where a soldier on guard ends up, and whether he fought, after an enemy passed by and led him away.
fn guard(stance: Stance) -> (i32, bool) {
    let mut w = world();
    let (x, y) = field(&mut w);
    let u = w.add_unit(0, Kind::Militia, x, y);
    w.step(&[order(0, &[u], Act::Stance(stance))]);
    let foe = w.add_unit(1, Kind::Scout, x + 3 * FP, y);
    w.get_mut(foe).unwrap().hp = 100_000;
    w.step(&[order(1, &[foe], Act::Stance(Stance::Passive)), order(1, &[foe], Act::Stop)]);
    let mut far = 0;
    let mut fought = false;
    for i in 0..500 {
        // Always just out of reach.
        let e = w.get(u).unwrap().clone();
        let f = w.get_mut(foe).unwrap();
        if i < 300 { f.x = f.x.max(e.x + 2 * FP).min(x + 12 * FP) } else { f.x = x + 13 * FP }
        run(&mut w, 1);
        let e = w.get(u).unwrap();
        far = far.max((e.x - x).abs());
        fought |= e.target != 0;
    }
    if stance != Stance::Aggressive { assert!((w.get(u).unwrap().x - x).abs() < FP * 3 / 2, "{stance:?} left his post") }
    (far, fought)
}

#[test]
fn stances_decide_how_far_a_soldier_goes() {
    let (bold, careful) = (guard(Stance::Aggressive).0, guard(Stance::Defensive).0);
    assert!(bold > 7 * FP && (2 * FP..6 * FP).contains(&careful), "{bold} {careful}");
    assert!(guard(Stance::Hold).0 < FP / 4);
    assert_eq!(guard(Stance::Passive), (0, false));
}

#[test]
fn a_stance_lasts_and_passive_units_still_obey() {
    let mut w = world();
    let (x, y) = field(&mut w);
    let u = w.add_unit(0, Kind::Knight, x, y);
    let foe = w.add_unit(1, Kind::Villager, x + 4 * FP, y);
    w.step(&[order(0, &[u], Act::Stance(Stance::Passive)), order(0, &[u], walk(x + FP, y, true))]);
    run(&mut w, 150);
    assert!(w.get(foe).is_some() && w.get(u).unwrap().stance == Stance::Passive);
    w.step(&[order(0, &[u], Act::Target(foe))]);
    run(&mut w, 200);
    assert!(w.get(foe).is_none());
}

#[test]
fn a_patrol_walks_to_and_fro_and_fights_on_the_way() {
    let mut w = world();
    let (x, y) = field(&mut w);
    let ids: Vec<u32> = (0..6).map(|i| w.add_unit(0, Kind::Militia, x - 6 * FP, y + (i - 3) * 700)).collect();
    w.step(&[order(0, &ids, Act::Patrol { x: x + 6 * FP, y, side: 0 })]);
    let (mut east, mut west, mut side) = (0, 0, -1);
    for i in 0..2400 {
        if i == 1200 { w.add_unit(1, Kind::Villager, x, y); }
        run(&mut w, 1);
        let at = w.get(ids[0]).unwrap().x - x;
        if at > 5 * FP && side < 0 { side = 1; east += 1 }
        if at < -5 * FP && side > 0 { side = -1; west += 1 }
    }
    assert!(east >= 3 && west >= 3, "{east} {west}");
    assert!(!w.iter().any(|e| e.owner == 1 && e.kind == Kind::Villager && dist(e.x - x, e.y - y) < 9 * FP));
    w.step(&[order(0, &ids, Act::Stop)]);
    run(&mut w, 100);
    assert!(ids.iter().all(|i| w.get(*i).unwrap().order == Order::Idle));
}

#[test]
fn blocks_of_a_huge_army_patrol_side_by_side() {
    let mut w = world();
    let (x, y) = field(&mut w);
    let ids: Vec<u32> = (0..24).map(|i| w.add_unit(0, Kind::Militia, x - 6 * FP, y + (i - 12) * 300)).collect();
    let halves: Vec<Vec<u32>> = (0..2).map(|k| ids.iter().copied().skip(k).step_by(2).collect()).collect();
    w.step(&[order(0, &halves[0], Act::Patrol { x: x + 6 * FP, y, side: -6 * FP }), order(0, &halves[1], Act::Patrol { x: x + 6 * FP, y, side: 6 * FP })]);
    let mean = |w: &World, k: usize| { let v = &halves[k]; (v.iter().map(|i| w.get(*i).unwrap().x).sum::<i32>() / v.len() as i32 - x, v.iter().map(|i| w.get(*i).unwrap().y).sum::<i32>() / v.len() as i32 - y) };
    let (mut east, mut west) = (false, false);
    for _ in 0..2400 {
        run(&mut w, 1);
        let (a, b) = (mean(&w, 0), mean(&w, 1));
        let apart = (a.1 - b.1).abs() > 9 * FP;
        east |= apart && a.0 > 4 * FP;
        west |= east && apart && a.0 < -4 * FP;
    }
    assert!(east && west, "apart at both ends: {east} {west}");
}

const MIXED: [Kind; 4] = [Kind::Militia, Kind::Archer, Kind::Knight, Kind::Mangonel];

#[test]
fn shapes_differ_but_all_keep_the_ranks() {
    let size = |shape: Shape| {
        let mut w = world();
        let (x, y) = field(&mut w);
        let ids: Vec<u32> = (0..36).map(|i| w.add_unit(0, MIXED[i % 4], x - 9 * FP + i as i32 % 6 * 900, y + (i as i32 / 6 - 3) * 900)).collect();
        w.step(&[order(0, &ids, Act::Form(shape)), order(0, &ids, Act::Move { x: x + 5 * FP, y, fx: 1024, fy: 0, attack: false, width: 0 })]);
        run(&mut w, 700);
        let mean = |k: Kind| ids.iter().map(|i| w.get(*i).unwrap()).filter(|e| e.kind == k).map(|e| e.x).sum::<i32>() / 9;
        assert!(mean(Kind::Militia).min(mean(Kind::Knight)) > mean(Kind::Archer) && mean(Kind::Archer) > mean(Kind::Mangonel), "{shape:?}");
        let ys: Vec<i32> = ids.iter().map(|i| w.get(*i).unwrap().y).collect();
        ys.iter().max().unwrap() - ys.iter().min().unwrap()
    };
    let (line, square, loose) = (size(Shape::Line), size(Shape::Box), size(Shape::Loose));
    assert!(square * 5 < line * 4 && line * 5 < loose * 4, "{line} {square} {loose}");
}

#[test]
fn every_shape_gets_through_a_gate_and_over_a_ford() {
    for shape in [Shape::Line, Shape::Box, Shape::Loose] {
        for ford in [false, true] {
            let mut w = world();
            let (x, y) = field(&mut w);
            let (cx, cy, n) = (x / FP, y / FP, w.map.n);
            if ford {
                for (i, d) in (0..n).flat_map(|i| (-2..=2).map(move |d| (i, d))) { let t = w.map.idx(cx + d, i); w.map.terrain[t] = if (cy - 1..=cy + 1).contains(&i) { SHALLOW } else { WATER } }
                w.map.version += 1;
            } else {
                w.add_gate(0, Kind::Gate, 1, cx, cy, true);
                for i in 0..n { if w.map.occ[w.map.idx(cx, i)] == 0 { w.add_building(0, Kind::Wall, cx, i, true); } }
            }
            let ids: Vec<u32> = (0..60).map(|i| w.add_unit(0, MIXED[i % 4], x - 11 * FP + i as i32 % 8 * 900, y + (i as i32 / 8 - 4) * 900)).collect();
            w.step(&[order(0, &ids, Act::Form(shape)), order(0, &ids, walk(x + 11 * FP, y, false))]);
            run(&mut w, 1400);
            let over = ids.iter().filter(|i| w.get(**i).unwrap().x > x + 2 * FP).count();
            assert_eq!(over, ids.len(), "{shape:?}, ford {ford}");
        }
    }
}

#[test]
fn the_computer_rings_the_bell_under_a_raid_and_goes_back_to_work() {
    let mut w = World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 5, pop: 200, seats: vec![Seat { civ: 0, team: 0, ai: 3, boost: 0 }, Seat { civ: 1, team: 1, ai: 0, boost: 0 }] });
    run(&mut w, 1500);
    let (hx, hy) = w.iter().find(|e| e.owner == 0 && e.kind == Kind::TownCenter).map(|e| (e.x, e.y)).unwrap();
    let raid: Vec<u32> = (0..8).map(|i| w.add_unit(1, Kind::Knight, hx + 9 * FP, hy + i * 900)).collect();
    w.step(&[order(1, &raid, Act::Stance(Stance::Hold))]);
    let inside = |w: &World| w.iter().filter(|e| e.owner == 0 && e.inside != 0).count();
    let mut most = 0;
    for _ in 0..600 { run(&mut w, 1); most = most.max(inside(&w)) }
    assert!(most >= 8, "only {most} hid");
    // The raiders stay, the villagers do not hide for ever.
    run(&mut w, 700);
    // One or two may step in again when a knight comes by.
    assert!(inside(&w) <= 2 && !w.players[0].bell);
    let busy = w.iter().filter(|e| e.owner == 0 && e.kind == Kind::Villager && e.order != Order::Idle).count();
    assert!(busy >= 6, "{busy} at work");
}
