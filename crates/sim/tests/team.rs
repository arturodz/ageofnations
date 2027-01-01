//! What allies do together.
use sim::*;

/// Two allies (0 and 1) of different peoples against a third player.
fn world() -> World {
    let mut w = World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 5, pop: 200, seats: [0, 0, 1].iter().enumerate().map(|(i, &team)| Seat { civ: i as u8, team, ai: 0, boost: 0 }).collect() });
    w.vis.iter_mut().for_each(|v| v.fill(1));
    run(&mut w, 30);
    for p in &mut w.players { p.res = [5000; 4]; p.age = 2 }
    w
}
fn run(w: &mut World, n: u32) { for _ in 0..n { w.step(&[]) } }
fn town(w: &World, p: u8) -> (u32, i32, i32) { w.iter().find(|e| e.owner == p && e.kind == Kind::TownCenter).map(|e| (e.id, e.x, e.y)).unwrap() }
/// A finished building beside a player's town center.
fn beside(w: &mut World, p: u8, kind: Kind, near: u8) -> u32 {
    let (_, x, y) = town(w, near);
    let (cx, cy) = (x / FP, y / FP);
    let (_, x, y) = (cy - 20..cy + 20).flat_map(|y| (cx - 20..cx + 20).map(move |x| ((x - cx).pow(2) + (y - cy).pow(2), x, y))).filter(|s| w.can_place(near, Kind::Castle, s.1, s.2)).min().unwrap();
    w.add_building(p, kind, x + 1, y + 1, true)
}
fn target(ids: Vec<u32>, at: u32) -> Command { Command::Order { ids, act: Act::Target(at), queued: false } }
fn destroy(w: &mut World, p: u8) {
    let ids: Vec<u32> = w.iter().filter(|e| e.owner == p).map(|e| e.id).collect();
    w.step(&[(p, Command::Delete { ids })]);
}

#[test]
fn a_trade_cart_earns_for_both_sides_and_its_load_can_be_taken() {
    let mut w = world();
    let (a, b) = (beside(&mut w, 0, Kind::Market, 0), beside(&mut w, 1, Kind::Market, 1));
    let near = beside(&mut w, 1, Kind::Market, 0);
    let worth = w.worth(0, w.get(a).unwrap(), w.get(b).unwrap());
    assert!(worth > 20, "{worth}");
    assert_eq!(w.worth(0, w.get(a).unwrap(), w.get(near).unwrap()), 0, "neighbours have nothing to trade");
    w.step(&[(0, Command::Train { at: a, kind: Kind::TradeCart, n: 1 })]);
    let before = [w.players[0].res[GOLD], w.players[1].res[GOLD]];
    let mut trips = 0;
    for _ in 0..6000 { w.step(&[]); trips += w.events.iter().filter(|e| matches!(e, Event::Trade { owner: 0, .. })).count() as i32; if trips == 2 { break } }
    assert_eq!(trips, 2, "it goes back and forth by itself");
    assert_eq!([w.players[0].res[GOLD], w.players[1].res[GOLD]], [before[0] + 2 * worth, before[1] + 2 * (worth / 10)]);

    // Loaded, on the way home, it is worth a robbery.
    let cart = w.iter().find(|e| e.kind == Kind::TradeCart).unwrap().id;
    while w.get(cart).unwrap().carry == 0 { w.step(&[]) }
    let (x, y, gold) = { let c = w.get(cart).unwrap(); (c.x, c.y, w.players[2].res[GOLD]) };
    w.get_mut(cart).unwrap().hp = 1;
    let thief = w.add_unit(2, Kind::Knight, x + FP / 2, y);
    w.step(&[(2, target(vec![thief], cart))]);
    run(&mut w, 60);
    assert!(w.get(cart).is_none() && w.players[2].res[GOLD] >= gold + worth);
}

#[test]
fn allies_who_attack_a_building_together_hit_harder_and_share_the_plunder() {
    let raid = |both: bool, skill: i32| {
        let mut w = world();
        w.players[1].eco.joint += skill;
        let house = beside(&mut w, 2, Kind::Barracks, 0);
        let (x, y) = { let h = w.get(house).unwrap(); (h.x, h.y) };
        let rams = [w.add_unit(0, Kind::Ram, x + 3 * FP, y), w.add_unit(both as u8, Kind::Ram, x - 3 * FP, y)];
        w.step(&[(0, target(rams.to_vec(), house)), (1, target(rams.to_vec(), house))]);
        let (mut joint, mut looted) = (0, [0; 2]);
        for t in 0..2000 {
            w.step(&[]);
            for e in &w.events { match e { Event::Joint { .. } => joint += 1, Event::Loot { owner, got, .. } => looted[*owner as usize] += got[WOOD], _ => {} } }
            if w.get(house).is_none() { return (t, joint, looted) }
        }
        panic!("still standing")
    };
    let ((t, none, single), (faster, joint, shared)) = (raid(false, 0), raid(true, 0));
    assert!(faster < t && none == 0 && joint >= 1, "{t} {faster} {none} {joint}");
    assert!(raid(true, 100).0 * 2 < faster + faster / 4, "what one of them is good at helps both");
    assert!(single[1] == 0 && shared[0] > 0 && shared[1] > 0 && shared[0] + shared[1] <= single[0], "{single:?} {shared:?}");
}

#[test]
fn troops_given_away_need_housing_and_keep_their_wounds() {
    let mut w = world();
    let (_, x, y) = town(&w, 0);
    let ids: Vec<u32> = (0..20).map(|i| w.add_unit(0, Kind::Knight, x + 6 * FP, y + i * 400)).collect();
    let foe = w.add_unit(2, Kind::Knight, x + 9 * FP, y + 9 * FP);
    w.step(&[]);
    let full = w.players[0].stats[Kind::Knight as usize].hp;
    let e = w.get_mut(ids[0]).unwrap();
    (e.hp, e.cooldown) = (full / 2, 500);
    let room = (w.players[1].cap - w.players[1].pop) as usize;
    assert!(room > 0 && room < ids.len());
    w.step(&[(0, Command::Donate { ids: ids.clone(), to: 2 }), (2, Command::Donate { ids: vec![foe], to: 0 }), (1, Command::Donate { ids: ids.clone(), to: 1 })]);
    assert!(w.get(ids[0]).unwrap().owner == 0 && w.get(foe).unwrap().owner == 2, "only to allies, and only one's own");
    w.step(&[(0, Command::Donate { ids: ids.clone(), to: 1 })]);
    assert_eq!(ids.iter().filter(|i| w.get(**i).unwrap().owner == 1).count(), room);
    let e = w.get(ids[0]).unwrap();
    // Franks have tougher knights; half of that is still half.
    assert!(e.hp == w.players[1].stats[Kind::Knight as usize].hp / 2 && e.cooldown > 400, "{} {}", e.hp, e.cooldown);
}

#[test]
fn an_embassy_lets_ten_of_the_allys_special_units_be_trained() {
    let mut w = world();
    for _ in 0..8 { beside(&mut w, 0, Kind::House, 0); }
    let castle = beside(&mut w, 0, Kind::Castle, 0);
    run(&mut w, 24);
    let man = w.iter().find(|e| e.owner == 0 && e.kind == Kind::Villager).unwrap().id;
    let (_, hx, hy) = town(&w, 0);
    let (_, ax, ay) = town(&w, 1);
    let spot = |w: &World, x: i32, y: i32| (y / FP - 9..y / FP + 9).flat_map(|b| (x / FP - 9..x / FP + 9).map(move |a| (a, b))).find(|s| w.can_place(0, Kind::Embassy, s.0, s.1));
    assert!(spot(&w, hx, hy).is_none(), "not at home");
    let (x, y) = spot(&w, ax, ay).unwrap();
    let train = |n: u8| (0, Command::Train { at: castle, kind: Kind::AxeThrower, n });
    w.step(&[train(1), (0, Command::Place { ids: vec![man], kind: Kind::Embassy, x, y, queued: false })]);
    assert!(w.get(castle).unwrap().prod.is_empty() && spot(&w, ax, ay).is_none(), "one for each ally");
    let id = w.iter().find(|e| e.kind == Kind::Embassy).unwrap().id;
    let e = w.get_mut(id).unwrap();
    (e.done, e.hp) = (true, 900);
    w.step(&[train(15)]);
    assert_eq!(w.get(castle).unwrap().prod.len(), 10);
    run(&mut w, 17 * GSEC as u32 * 2 + 20);
    assert_eq!(w.count(0, Kind::AxeThrower), 2);
    // Without the embassy the rest is called off and paid back.
    w.step(&[(0, Command::Delete { ids: vec![id] })]);
    let food = w.players[0].res[FOOD];
    run(&mut w, 20);
    assert!(w.get(castle).unwrap().prod.is_empty() && w.players[0].res[FOOD] > food);
}

#[test]
fn a_player_without_a_town_lives_on_with_an_ally_but_only_once() {
    let mut w = world();
    destroy(&mut w, 0);
    run(&mut w, 20);
    assert!(w.players[0].alive && w.exile(0) && w.over.is_none());
    let camp = w.iter().find(|e| e.owner == 0 && e.kind == Kind::Camp).unwrap().clone();
    let (_, x, y) = town(&w, 1);
    assert!(w.count(0, Kind::Villager) == 4 && w.players[0].cap == 20 && dist(camp.x - x, camp.y - y) < 16 * FP);
    // A new town ends the exile, even in the Dark Age.
    w.players[0].age = 0;
    let (cx, cy) = (camp.x / FP, camp.y / FP);
    let man = w.iter().find(|e| e.owner == 0 && e.kind == Kind::Villager).unwrap().id;
    let (bx, by) = (cy - 12..cy + 12).flat_map(|b| (cx - 12..cx + 12).map(move |a| (a, b))).find(|s| w.can_place(0, Kind::TownCenter, s.0, s.1)).unwrap();
    w.step(&[(0, Command::Place { ids: vec![man], kind: Kind::TownCenter, x: bx, y: by, queued: false })]);
    let tc = town(&w, 0).0;
    w.get_mut(tc).unwrap().done = true;
    w.step(&[]);
    assert!(!w.exile(0));
    destroy(&mut w, 0);
    run(&mut w, 20);
    assert!(!w.players[0].alive, "there is no second camp");
}

#[test]
fn a_side_of_guests_has_lost() {
    let mut w = world();
    destroy(&mut w, 0);
    run(&mut w, 20);
    destroy(&mut w, 1);
    run(&mut w, 20);
    assert!(!w.players[0].alive && !w.players[1].alive && w.over == Some(1), "{:?}", w.over);
}

#[test]
fn embassies_share_ground_and_learning() {
    let mut w = world();
    let tech = |n: &str| TECHS.iter().position(|t| t.name == n).unwrap();
    beside(&mut w, 0, Kind::Embassy, 1);
    let id = w.iter().find(|e| e.kind == Kind::Embassy).unwrap().id;
    w.get_mut(id).unwrap().host = 2;
    (w.players[0].eco.home_atk, w.players[1].eco.home_hp) = (8, 10);
    let (_, x, y) = town(&w, 1);
    let man = w.add_unit(0, Kind::Militia, x + 4 * FP, y);
    run(&mut w, 1);
    let edge = |w: &World| { let e = w.edge(w.get(man).unwrap()); (e.hp, e.atk) };
    assert_eq!(edge(&w), (5, 0), "a guest gets half");
    w.players[0].eco.concord = 1;
    assert_eq!(edge(&w), (10, 0));
    w.players[0].eco.abroad = 1;
    assert_eq!(edge(&w), (10, 8));
    let (loom, full) = (tech("Double-Bit Axe"), w.players[0].price(tech("Double-Bit Axe")));
    w.grant(0, tech("Exchange of Scholars"));
    w.players[1].done.add(loom);
    run(&mut w, 1);
    assert_eq!(w.players[0].price(loom), full.map(|c| c * 80 / 100));
    // All of it ends with the embassy.
    w.step(&[(0, Command::Delete { ids: vec![id] })]);
    run(&mut w, 2);
    assert_eq!(w.players[0].price(loom), full);
}
