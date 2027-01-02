//! The thirty-two peoples: everybody complete, playable, and no better informed than the tables say.
use sim::*;

fn world(seats: &[(u8, u8)], ai: u8) -> World {
    World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 5, pop: 200, seats: seats.iter().map(|&(civ, team)| Seat { civ, team, ai, boost: 0 }).collect() })
}
fn civ(name: &str) -> u8 { CIVS.iter().position(|c| c.name == name).unwrap() as u8 }
fn tech(name: &str) -> usize { TECHS.iter().position(|t| t.name == name).unwrap() }
fn home(w: &World, p: u8) -> (i32, i32) { w.iter().find(|e| e.owner == p && e.kind == Kind::TownCenter).map(|e| (e.x, e.y)).unwrap() }
/// Everybody stands still, far from the towns, with nothing alive around.
fn field(w: &World) -> (i32, i32) { let c = w.map.n * FP / 2; w.nearest_open(c, c, 0) }
fn quiet(w: &mut World, id: u32) { w.get_mut(id).unwrap().stance = Stance::Passive }
fn order(id: u32, act: Act) -> Command { Command::Order { ids: vec![id], act, queued: false } }

#[test]
fn every_people_is_complete() {
    use Kind::*;
    assert_eq!(CIVS.len(), 32);
    for (c, people) in CIVS.iter().enumerate() {
        let u = people.unique;
        assert!(CIVS[..c].iter().all(|o| o.unique != u && o.name != people.name));
        assert_eq!(ALL.iter().filter(|k| BASE[**k as usize].class & class::UNIQ != 0 && civ_has(c, **k) && **k != Eagle).count(), 1, "{}", people.name);
        for k in [Militia, Spearman, Archer, Skirmisher, Ram, Mangonel, Trebuchet, Monk, Galley, FireShip] { assert!(civ_has(c, k), "{} lack {k:?}", people.name) }
        // Its unit and its technology can really be had, by the ordinary orders.
        let mut w = world(&[(c as u8, 0), (0, 1)], 0);
        let (x, y) = home(&w, 0);
        for t in 0..3 { w.grant(0, t) }
        w.players[0].res = [5000; 4];
        let maker = *[Castle, Dock].iter().find(|b| trains(**b).contains(&u)).unwrap();
        let special: Vec<usize> = (0..TECHS.len()).filter(|&i| TECHS[i].civs == 1 << c).collect();
        assert_eq!(special.len(), 2, "{}", people.name);
        let own = special[0];
        let (a, b) = (w.add_building(0, maker, x / FP + 6, y / FP + 6, true), w.add_building(0, TECHS[own].at, x / FP + 6, y / FP - 10, true));
        let w_second = w.add_building(0, TECHS[special[1]].at, x / FP - 10, y / FP - 10, true);
        w.step(&[(0, Command::Train { at: a, kind: u, n: 1 }), (0, Command::Research { at: b, tech: own as u8 }), (0, Command::Research { at: w_second, tech: special[1] as u8 })]);
        for _ in 0..1200 { w.step(&[]) }
        assert!(w.count(0, u) == 1 && special.iter().all(|&i| w.players[0].done.has(i)), "{}: {} {}", people.name, w.count(0, u), TECHS[own].name);
    }
}

#[test]
fn gifts_to_allies_reach_allies_alone() {
    let of = |w: &World, p: usize| format!("{:?} {:?}", w.players[p].stats, w.players[p].eco);
    for (c, people) in CIVS.iter().enumerate() {
        // Two of the same people, a friend and an enemy; everything counts from the last age at the latest.
        let friend = if c == 0 { 1 } else { 0 };
        let mut w = world(&[(c as u8, 0), (c as u8, 0), (friend, 0), (friend, 1), (c as u8, 2)], 0);
        for p in 0..5 { for t in 0..3 { w.grant(p, t) } }
        assert_eq!(of(&w, 2) != of(&w, 3), !people.allies.is_empty(), "{}", people.name);
        assert_eq!(of(&w, 0) != of(&w, 4), !(people.allies.is_empty() && CIVS[friend as usize].allies.is_empty()), "{}", people.name);
        // Once, however many there are.
        let (stats, eco) = derive_among(friend as usize, &[c], 3, 0b111, 0);
        assert_eq!(of(&w, 2), format!("{stats:?} {eco:?}"));
        assert_eq!(of(&w, 3), { let (s, e) = derive(friend as usize, 3, 0b111, 0); format!("{s:?} {e:?}") });
    }
    // On its ground: Scots share in full, Georgians mend, the Vietnamese quicken.
    for (name, bonus) in [("Scots", 10), ("Byzantines", 2), ("Georgians", 2)] {
        let mut w = world(&[(civ(name), 0), (0, 0), (1, 1)], 0);
        let (x, y) = home(&w, 0);
        let id = w.add_unit(1, Kind::Militia, x + 4 * FP, y + 4 * FP);
        w.get_mut(id).unwrap().hp = 10;
        for _ in 0..200 { w.step(&[]) }
        let e = w.get(id).unwrap();
        assert_eq!((w.edge(e).hp, e.hp > 10), (bonus, name == "Georgians"), "{name}");
    }
    let mut w = world(&[(civ("Vietnamese"), 0), (0, 0), (0, 1)], 0);
    let ((x, y), (a, b)) = (home(&w, 0), home(&w, 2));
    for _ in 0..30 { w.step(&[]) }
    let pace = [(0, x, y), (1, x, y), (2, a, b)].map(|(p, x, y)| { let id = w.add_unit(p, Kind::Militia, x + 4 * FP, y + 4 * FP); w.pace(w.get(id).unwrap()) });
    assert!(pace[1] > pace[0] && pace[0] == pace[2], "{pace:?}");
}

/// Rich and in the last age, so that special units and technologies come into play within a short match.
#[test]
fn a_short_match_for_every_people() {
    let play = |c: u8| {
        let mut w = world(&[(c, 0), (c + 1, 1)], 3);
        for p in 0..2 { for t in 0..3 { w.grant(p, t) } w.players[p as usize].res = [6000; 4]; }
        for _ in 0..5000 { w.step(&[]) }
        // So rich, they research and build before they gather, and some are raided early.
        for p in 0..2 { assert!(w.players[p].gathered.iter().sum::<i32>() > 100 && w.players[p].pop > 10, "{} do not work: {:?}, {} people", CIVS[w.players[p].civ].name, w.players[p].gathered, w.players[p].pop) }
        w.hash()
    };
    std::thread::scope(|s| for t in 0..3u8 {
        s.spawn(move || for c in (0..CIVS.len() as u8).step_by(2).skip(t as usize).step_by(3) { assert_eq!(play(c), play(c), "{} drift apart", CIVS[c as usize].name) });
    });
}

#[test]
fn bolts_fly_on_and_whips_reach_around() {
    // Three in a row are hit by a bolt, only the first by an arrow; those beside the mark by a whip.
    for (k, all) in [(Kind::BallistaElephant, true), (Kind::Longbowman, false), (Kind::Urumi, true), (Kind::Samurai, false)] {
        let mut w = world(&[(0, 0), (1, 1)], 0);
        let (x, y) = field(&w);
        let whip = BASE[k as usize].range == 0;
        let a = w.add_unit(0, k, x, y);
        let foes: Vec<u32> = (0..3).map(|i| if whip { w.add_unit(1, Kind::Ram, x + FP, y + (i - 1) * FP * 9 / 10) } else { w.add_unit(1, Kind::Ram, x + (2 + i) * FP, y) }).collect();
        for &f in &foes { quiet(&mut w, f) }
        w.step(&[(0, order(a, Act::Target(foes[if whip { 1 } else { 0 }])))]);
        for _ in 0..200 { w.step(&[]) }
        let hurt = foes.iter().filter(|f| w.get(**f).is_none_or(|e| e.hp < BASE[Kind::Ram as usize].hp)).count();
        assert_eq!(hurt > 1, all, "{k:?} hurt {hurt}");
    }
}

#[test]
fn standing_wounds_and_company_count() {
    let mut w = world(&[(civ("Bohemians"), 0), (1, 1)], 0);
    let (x, y) = field(&w);
    let hurt = |w: &mut World, still: i32| {
        let id = w.add_unit(0, Kind::WarWagon, x, y);
        quiet(w, id);
        w.get_mut(id).unwrap().still = still;
        w.shots.push(Shot { from: (x, y), to: (x, y), launched: w.tick, lands: w.tick, target: id, prof: Prof { kind: Kind::Knight, owner: 1, src: 0, atk: 20, pierce: true, home: 0, bonus: [(0, 0); 5], splash: 0, pos: (x, y), charge: false, capture: false } });
        w.step(&[]);
        let lost = w.stat(w.get(id).unwrap()).hp - w.get(id).unwrap().hp;
        w.step(&[(0, Command::Delete { ids: vec![id] })]);
        lost
    };
    let before = hurt(&mut w, 100);
    w.grant(0, tech("Wagon Fort"));
    let (standing, rolling) = (hurt(&mut w, 100), hurt(&mut w, 0));
    assert!(standing < before && rolling == before && before > 0, "{standing} {rolling} {before}");
    // Pikemen walk faster together.
    let one = w.add_unit(0, Kind::Reislaufer, x, y);
    w.step(&[]);
    let alone = w.pace(w.get(one).unwrap());
    for i in 1..3 { w.add_unit(0, Kind::Reislaufer, x + i * 300, y); }
    w.step(&[]);
    assert!(w.pace(w.get(one).unwrap()) > alone);
}

#[test]
fn prices_and_gifts() {
    let mut w = world(&[(civ("Ethiopians"), 0), (civ("Bohemians"), 1)], 0);
    let (x, y) = home(&w, 0);
    let b = w.add_building(0, Kind::Blacksmith, x / FP + 6, y / FP, true);
    for p in 0..2 { for t in 0..2 { w.grant(p, t) } }
    let ram = tech("Covered Ram");
    assert_eq!(w.players[1].price(ram), TECHS[ram].cost.map(|c| c * 70 / 100));
    let (free, paid) = (tech("Forging"), tech("Scale Mail"));
    let ask = |w: &mut World, c: Vec<Command>| for c in c { w.step(&[(0, c)]) };
    w.players[0].res = [1000; 4];
    ask(&mut w, vec![Command::Research { at: b, tech: free as u8 }]);
    assert_eq!(w.players[0].res, [1000; 4], "the first is free");
    ask(&mut w, vec![Command::Research { at: b, tech: paid as u8 }]);
    assert_eq!(w.players[0].res[FOOD], 1000 - TECHS[paid].cost[FOOD], "the second is not");
    // Calling them off, in the worse order, neither makes nor loses anything.
    ask(&mut w, vec![Command::Cancel { at: b, slot: 0 }, Command::Cancel { at: b, slot: 0 }]);
    assert_eq!((w.players[0].res, w.players[0].price(free)), ([1000; 4], [0; 4]));
    // Fees.
    let m = &w.market;
    assert!(m.buy_cost(WOOD, 7) < m.buy_cost(WOOD, 15) && m.sell_gain(WOOD, 7) > m.sell_gain(WOOD, 15));
}

#[test]
fn home_ground_and_plunder_of_the_new_peoples() {
    // A last blow from whoever is cut down at home, and only there.
    let fall = |at_home: bool, known: bool| {
        let mut w = world(&[(civ("Rajputs"), 0), (1, 1)], 0);
        for _ in 0..30 { w.step(&[]) }
        let others: Vec<u32> = w.iter().filter(|e| e.owner == 0 && !e.kind.is_building()).map(|e| e.id).collect();
        w.step(&[(0, Command::Delete { ids: others })]);
        if known { w.grant(0, tech("Last Charge")) }
        let (x, y) = if at_home { let h = home(&w, 0); (h.0 + 8 * FP, h.1) } else { field(&w) };
        let (a, b) = (w.add_unit(0, Kind::Militia, x, y), w.add_unit(1, Kind::Knight, x + FP / 2, y));
        w.players[0].stats[Kind::TownCenter as usize].atk = 0;
        w.get_mut(a).unwrap().hp = 1;
        quiet(&mut w, a);
        w.step(&[(1, order(b, Act::Target(a)))]);
        for _ in 0..40 { w.step(&[]) }
        assert!(w.get(a).is_none());
        w.get(b).unwrap().hp < w.stat(w.get(b).unwrap()).hp
    };
    assert_eq!([fall(true, true), fall(false, true), fall(true, false)], [true, false, false]);
    // Infantry carries off twice as much once the technology is known, and riders do not.
    let loot = |k: Kind, known: bool| {
        let mut w = world(&[(civ("Aztecs"), 0), (1, 1)], 0);
        if known { w.grant(0, tech("Flower Wars")) }
        let (x, y) = field(&w);
        let (a, b) = (w.add_unit(0, k, x, y), w.add_unit(1, Kind::Ram, x + FP, y));
        w.get_mut(b).unwrap().hp = 1;
        w.step(&[(0, order(a, Act::Target(b)))]);
        for _ in 0..60 { w.step(&[]) }
        w.players[0].looted
    };
    assert_eq!(loot(Kind::Jaguar, true) / 2, loot(Kind::Jaguar, false));
    assert_eq!(loot(Kind::Knight, true), loot(Kind::Knight, false));
}

/// What the later peoples add to trade, joint sieges, embassies and exile.
#[test]
fn team_rules_know_the_later_peoples() {
    let beside = |c: &str| derive_among(0, &[civ(c) as usize], 3, 0b111, 0).1;
    let alone = derive(0, 3, 0b111, 0).1;
    for (name, more) in [("Venetians", 20), ("Malians", 15), ("Persians", 10)] { assert_eq!(beside(name).trade - alone.trade, more) }
    assert_eq!((beside("Ottomans").joint - alone.joint, beside("Aztecs").joint_loot - alone.joint_loot, beside("Rajputs").refuge - alone.refuge), (5, 2, 10));
    let taught = |c: &str, t: &str| { let own = derive(civ(c) as usize, 3, 0b111, 0); (own, derive(civ(c) as usize, 3, 0b111 | 1 << tech(t), 0)) };
    let (a, b) = taught("Portuguese", "Trading Posts");
    assert_eq!((b.1.partner - a.1.partner, b.1.fee - a.1.fee), (15, -5));
    let (a, b) = taught("Swiss", "Pay of the Cantons");
    assert_eq!(b.1.gift - a.1.gift, 10);
    let (a, b) = taught("Persians", "Royal Road");
    assert!(b.0[Kind::TradeCart as usize].speed > a.0[Kind::TradeCart as usize].speed);

    // An embassy with the Incas is free, and one with the Swahili teaches the docks their ship.
    let mut w = world(&[(civ("Swahili"), 0), (civ("Incas"), 0), (1, 1)], 0);
    for p in 0..2 { for t in 0..3 { w.grant(p, t) } }
    assert_eq!(w.players[0].stats[Kind::Embassy as usize].cost, [0; 4]);
    assert_ne!(w.players[1].stats[Kind::Embassy as usize].cost, [0; 4]);
    let (x, y) = home(&w, 0);
    let e = w.add_building(1, Kind::Embassy, x / FP + 6, y / FP + 6, true);
    let d = w.add_building(1, Kind::Dock, x / FP + 6, y / FP - 10, true);
    let train = |w: &mut World| { w.players[1].res = [5000; 4]; w.step(&[(1, Command::Train { at: d, kind: Kind::Dhow, n: 1 })]); w.get(d).unwrap().prod.len() };
    assert_eq!(train(&mut w), 0);
    w.get_mut(e).unwrap().host = 1;
    assert_eq!(train(&mut w), 1);
}

#[test]
fn swiss_gifts_are_lodged_for_a_while_and_only_once() {
    for (giver, free) in [("Swiss", true), ("Germans", false)] {
        let mut w = world(&[(civ(giver), 0), (0, 0), (1, 1)], 0);
        let (x, y) = home(&w, 1);
        // No room left in the ally's houses.
        for i in 0..12 { w.add_unit(1, Kind::Militia, x + i * 300, y + 6 * FP); }
        let u = w.add_unit(0, Kind::Knight, x, y - 6 * FP);
        w.step(&[]);
        let full = w.players[1].pop;
        assert!(full >= w.players[1].cap);
        w.step(&[(0, Command::Donate { ids: vec![u], to: 1 })]);
        assert_eq!(w.get(u).unwrap().owner == 1, free, "{giver}");
        if !free { continue }
        w.step(&[]);
        assert_eq!(w.players[1].pop, full);
        for _ in 0..120 * GSEC { w.step(&[]) }
        assert_eq!(w.players[1].pop, full + 1);
        assert!(!w.may_donate(1, w.get(u).unwrap(), 2));
        // Back and out again does not start the time anew.
        w.step(&[(1, Command::Donate { ids: vec![u], to: 0 })]);
        assert!(w.get(u).unwrap().owner == 0 && !w.may_donate(0, w.get(u).unwrap(), 1));
    }
}

#[test]
fn polish_allies_ride_units_down_together() {
    // Health the target loses to one blow each of two allies' units, the second a moment after the first.
    let hurt = |people: &str, k: Kind| {
        let mut w = world(&[(civ(people), 0), (0, 0), (1, 1)], 0);
        let (x, y) = field(&w);
        let t = w.add_unit(2, Kind::Ram, x, y);
        w.players[2].stats[Kind::Ram as usize].hp = 5000;
        w.players[2].stats[Kind::Ram as usize].armor = [0; 2];
        for p in 0..2 { w.players[p].stats[k as usize].atk = 100 }
        w.get_mut(t).unwrap().hp = 5000;
        quiet(&mut w, t);
        let (a, b) = (w.add_unit(0, k, x - FP, y), w.add_unit(1, k, x + FP, y));
        w.step(&[(0, order(a, Act::Target(t))), (1, order(b, Act::Target(t)))]);
        for _ in 0..200 { w.step(&[]) }
        assert!(!w.events.iter().any(|e| matches!(e, Event::Joint { .. })));
        5000 - w.get(t).unwrap().hp
    };
    assert!(hurt("Poles", Kind::Knight) > hurt("Germans", Kind::Knight) * 105 / 100);
    assert_eq!(hurt("Poles", Kind::Militia), hurt("Germans", Kind::Militia));
}

/// Archers hit swordsmen for one more than plain damage, and spearmen for three more as before.
#[test]
fn archers_have_a_bonus_against_infantry() {
    let (a, armor) = (&BASE[Kind::Archer as usize], |k: Kind| BASE[k as usize].armor[1]);
    let hit = |k: Kind| damage(a.atk, a.pierce, &a.bonus, &BASE[k as usize]) - (a.atk - armor(k));
    assert_eq!((hit(Kind::Militia), hit(Kind::Spearman), hit(Kind::Scout)), (1, 3, 0));
}

/// Attack and training times are whole numbers, so a small bonus can vanish or double: each must stay near its text.
#[test]
fn percentages_do_what_they_say() {
    let mut off = vec![];
    for (c, civ) in CIVS.iter().enumerate() {
        for age in 0..4u8 {
            let (s, _) = derive(c, age, 0, 0);
            for &k in ALL.iter().filter(|&&k| civ_has(c, k) && BASE[k as usize].age <= age) {
                let b = &BASE[k as usize];
                for (what, base, now) in [("health", b.hp, s[k as usize].hp), ("attack time", b.reload, s[k as usize].reload), ("training time", b.time, s[k as usize].time)] {
                    let told: f64 = civ.fx.iter().filter(|f| f.0 <= age).filter(|f| match f.1.0 {
                        Who::Kind(x) => x == k, Who::Class(m) => b.class & m != 0, Who::Both(m, n) => b.class & m != 0 && b.class & n != 0, Who::Player => false,
                        Who::From(h) => trains(h).contains(&k), Who::Paid(r) => b.cost[r] > 0 && !k.is_building(),
                    }).filter(|f| matches!((what, f.1.1), ("health", What::HpPct) | ("attack time", What::ReloadPct) | ("training time", What::TimePct))).map(|f| 1.0 + f.1.2 as f64 / 100.0).product();
                    let real = now as f64 / base as f64;
                    if (real - told).abs() > 0.025 { off.push(format!("{} {k:?} age {age} {what}: told {:+.1}% real {:+.1}%", civ.name, told * 100.0 - 100.0, real * 100.0 - 100.0)) }
                }
            }
        }
    }
    assert!(off.is_empty(), "{}", off.join("\n"));
}
