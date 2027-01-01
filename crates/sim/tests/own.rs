//! Buildings only some peoples have.
use sim::*;

fn world(civ: &str, foe: u8) -> (World, i32, i32) {
    let c = CIVS.iter().position(|c| c.name == civ).unwrap() as u8;
    let seats = [(c, 0), (foe, 1)].map(|(civ, team)| Seat { civ, team, ai: 0, boost: 0 }).to_vec();
    let mut w = World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 4, pop: 200, seats });
    for t in 0..3 { w.grant(0, t) }
    let (x, y) = w.iter().find(|e| e.owner == 0 && e.kind == Kind::TownCenter).map(|e| (e.x / FP, e.y / FP)).unwrap();
    // Nothing in the way around the town.
    for t in 0..w.map.res.len() { let (a, b) = w.map.xy(t); if (a - x).abs() < 20 && (b - y).abs() < 20 { w.map.res[t] = R_NONE } }
    w.step(&[]);
    (w, x, y)
}

#[test]
fn every_special_building_belongs_to_somebody_who_can_have_it() {
    for o in &OWN {
        assert!(civ_has(o.civ, o.kind), "{}", o.name);
        assert_eq!(derive(o.civ, 3, 0, 0).0[o.kind as usize].name, o.name);
    }
    for k in [Kind::Stronghold, Kind::TradingPost, Kind::Caravanserai] {
        for c in 0..CIVS.len() { assert_eq!(civ_has(c, k), own_of(c, k).is_some(), "{} {k:?}", CIVS[c].name) }
    }
    for c in 0..CIVS.len() { if civ_has(c, Kind::Stronghold) { assert!(trains(Kind::Stronghold).contains(&CIVS[c].unique), "{}", CIVS[c].name) } }
}

#[test]
fn a_small_castle_trains_shelters_shoots_and_learns_with_the_castle() {
    let (mut w, x, y) = world("Rus", 0);
    w.players[0].res = [5000; 4];
    let at = w.add_building(0, Kind::Stronghold, x + 8, y, true);
    w.add_building(0, Kind::House, x + 14, y, true);
    w.add_building(0, Kind::House, x + 14, y + 3, true);
    let foe = w.add_unit(1, Kind::Ram, (x + 9) * FP, (y + 7) * FP);
    w.step(&[(0, Command::Train { at, kind: Kind::Druzhina, n: 1 }), (0, Command::Train { at, kind: Kind::Trebuchet, n: 1 })]);
    for _ in 0..1000 { w.step(&[]) }
    assert_eq!((w.count(0, Kind::Druzhina), w.count(0, Kind::Trebuchet)), (1, 0));
    assert!(w.get(foe).is_none_or(|e| e.hp < w.stat(e).hp));
    assert!(room(Kind::Stronghold) == 10 && admits(Kind::Stronghold, Kind::Knight));
    let rus = w.players[0].civ;
    let atk = |t: u128| derive(rus, 3, t, 0).0[Kind::Stronghold as usize].atk;
    assert_eq!(atk(1 << 17), atk(0) + 1, "fletching");
}

#[test]
fn a_feitoria_pays_and_takes_room() {
    let (mut w, x, y) = world("Portuguese", 0);
    for p in 0..2 { w.players[p].res = [0; 4] }
    let pop = w.players[0].pop;
    w.add_building(0, Kind::TradingPost, x + 8, y, true);
    for _ in 0..30 * GSEC { w.step(&[]) }
    assert_eq!(w.players[0].pop, pop + POST_POP);
    assert_eq!(w.players[0].res, [20, 20, 20, 10]);
    // No room under the limit, no feitoria.
    let spot = (0..400).map(|i| (x - 10 + i % 20, y - 10 + i / 20)).find(|s| w.can_place(0, Kind::TradingPost, s.0, s.1)).expect("room for a second one");
    w.pop_limit = pop + POST_POP + 5;
    assert!(!w.can_place(0, Kind::TradingPost, spot.0, spot.1));
}

#[test]
fn a_caravanserai_heals_friends_and_hurries_carts() {
    let (mut w, x, y) = world("Persians", 0);
    w.add_building(0, Kind::Caravanserai, x + 8, y, true);
    let man = |w: &mut World, p, k, dx: i32| { let id = w.add_unit(p, k, (x + 9 + dx) * FP, (y + 4) * FP); w.get_mut(id).unwrap().hp = 20; id };
    let (near, far) = (man(&mut w, 0, Kind::Militia, 0), man(&mut w, 0, Kind::Militia, 9));
    let (here, there) = (man(&mut w, 0, Kind::TradeCart, 1), man(&mut w, 0, Kind::TradeCart, -25));
    for _ in 0..10 * GSEC { w.step(&[]) }
    assert_eq!([near, far].map(|i| w.get(i).unwrap().hp), [25, 20]);
    let pace = |i: u32| w.pace(w.get(i).unwrap());
    assert!(pace(here) * 100 / pace(there) >= 124, "{} {}", pace(here), pace(there));
}

#[test]
fn fields_by_a_folwark_give_more() {
    let crop = |civ: &str| {
        let (mut w, x, y) = world(civ, 0);
        // The same hands everywhere; only the manor counts.
        w.players[0].eco.farm = 100;
        w.add_building(0, Kind::Mill, x + 8, y, true);
        let farm = w.add_building(0, Kind::Farm, x + 11, y, true);
        let man = w.iter().find(|e| e.owner == 0 && e.kind == Kind::Villager).unwrap().id;
        let (fx, fy) = w.get(farm).map(|f| (f.x, f.y)).unwrap();
        { let m = w.get_mut(man).unwrap(); m.x = fx; m.y = fy; }
        w.step(&[(0, Command::Order { ids: vec![man], act: Act::Target(farm), queued: false })]);
        for _ in 0..50 { w.step(&[]) }
        let full = w.get(farm).unwrap().food;
        for _ in 0..60 { w.step(&[]) }
        full - w.get(farm).unwrap().food
    };
    let (poles, rus) = (crop("Poles"), crop("Rus"));
    assert!(rus > 0 && (poles * 100 / rus - 112).abs() <= 2, "{poles} {rus}");
}

#[test]
fn harbours_and_walled_churches_shoot_from_the_castle_age() {
    for (civ, k) in [("Swahili", Kind::Dock), ("Cholas", Kind::Dock), ("Georgians", Kind::Monastery)] {
        let c = CIVS.iter().position(|c| c.name == civ).unwrap();
        assert!(derive(c, 1, 0, 0).0[k as usize].atk == 0 && derive(c, 2, 0, 0).0[k as usize].atk > 0, "{civ}");
    }
    assert_eq!(derive(0, 3, 0, 0).0[Kind::Dock as usize].atk, 0);
}
