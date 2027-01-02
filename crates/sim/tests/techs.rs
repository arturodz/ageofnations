//! Technologies with a rule of their own.
use sim::*;

fn world(civs: [u8; 2], team: u8) -> World {
    World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 5, pop: 200, seats: vec![Seat { civ: civs[0], team: 0, ai: 0, boost: 0 }, Seat { civ: civs[1], team, ai: 0, boost: 0 }] })
}
fn run(w: &mut World, n: u32) { for _ in 0..n { w.step(&[]) } }
fn open(w: &mut World) -> (i32, i32) {
    w.tame();
    let c = w.map.n / 2;
    for t in 0..w.map.res.len() { let (x, y) = w.map.xy(t); if (x - c).abs() < 12 && (y - c).abs() < 12 { if w.map.res[t] != 0 { w.map.clear_res(t) } w.map.cover[t] = 0 } }
    w.map.height.fill(0);
    (c * FP, c * FP)
}
fn tech(name: &str) -> usize { TECHS.iter().position(|t| t.name == name).unwrap() }
fn go(ids: Vec<u32>, at: u32) -> Command { Command::Order { ids, act: Act::Target(at), queued: false } }
const BYZANTINES: u8 = 2;

/// Who owns something after monks have sung at it for a while, with these technologies on each side.
fn sung(kind: Kind, monks: usize, ours: &[&str], theirs: &[&str], ticks: u32) -> (Option<u8>, World, Vec<u32>) {
    let mut w = world([BYZANTINES; 2], 1);
    let (x, y) = open(&mut w);
    for (p, v) in [(0, ours), (1, theirs)] { for t in v { w.grant(p, tech(t)) } }
    let ids: Vec<u32> = (0..monks).map(|i| w.add_unit(0, Kind::Monk, x, y + i as i32 * FP)).collect();
    let foe = if kind.is_building() { w.add_building(1, kind, x / FP + 5, y / FP, true) } else { w.add_unit(1, kind, x + 5 * FP, y) };
    w.get_mut(foe).unwrap().stance = Stance::Passive;
    w.step(&[(0, go(ids.clone(), foe))]);
    for _ in 0..ticks { w.step(&[]); if w.get(foe).is_none_or(|e| e.owner == 0) { break } }
    (w.get(foe).map(|e| e.owner), w, ids)
}

#[test]
fn monks_learn_to_convert_engines_buildings_and_monks() {
    for (kind, need) in [(Kind::Ram, "Redemption"), (Kind::Barracks, "Redemption"), (Kind::Monk, "Atonement")] {
        assert_eq!(sung(kind, 1, &[], &[], 600).0, Some(1), "{kind:?} without {need}");
        assert_eq!(sung(kind, 1, &[need], &[], 600).0, Some(0), "{kind:?} with {need}");
    }
    assert_eq!(sung(Kind::Castle, 1, &["Redemption"], &[], 900).0, Some(1), "nobody gets a castle that way");
}

#[test]
fn faith_holds_out_and_heresy_leaves_nothing_to_win() {
    let long = |theirs: &[&str]| sung(Kind::Militia, 1, &[], theirs, 2000).1.tick;
    let (plain, devout, faithful) = (long(&[]), long(&["Devotion"]), long(&["Devotion", "Faith"]));
    assert!(plain < devout && devout < faithful, "{plain} {devout} {faithful}");
    assert_eq!(sung(Kind::Militia, 1, &[], &["Heresy"], 2000).0, None);
}

#[test]
fn under_theocracy_only_one_monk_rests() {
    let tired = |v: &[&str]| { let (who, w, ids) = sung(Kind::Militia, 3, v, &[], 2000); assert_eq!(who, Some(0)); ids.iter().filter(|i| w.get(**i).unwrap().cooldown > 20).count() };
    assert_eq!((tired(&[]), tired(&["Theocracy"])), (3, 1));
}

#[test]
fn murder_holes_reach_the_foot_of_the_wall() {
    let hurt = |v: &[&str]| {
        let mut w = world([BYZANTINES; 2], 1);
        let (x, y) = open(&mut w);
        for t in v { w.grant(0, tech(t)) }
        let t = w.add_building(0, Kind::Tower, x / FP, y / FP, true);
        let foe = w.add_unit(1, Kind::Militia, x + FP, y + FP / 2);
        w.step(&[(1, go(vec![foe], t))]);
        run(&mut w, 300);
        w.get(foe).is_none_or(|e| e.hp < w.stat(e).hp)
    };
    assert!(!hurt(&[]) && hurt(&["Murder Holes"]));
}

#[test]
fn spies_open_the_enemys_eyes_and_cost_by_his_villagers() {
    let mut w = world([BYZANTINES; 2], 1);
    w.step(&[]);
    run(&mut w, 20);
    assert_eq!(w.players[0].price(SPIES), [0, 0, 200 * w.count(1, Kind::Villager), 0]);
    let foe = w.iter().find(|e| e.owner == 1 && e.kind == Kind::TownCenter).map(|e| w.map.tile_at(e.x, e.y)).unwrap();
    assert_ne!(w.vis[0][foe], 2);
    w.grant(0, SPIES);
    run(&mut w, 40);
    assert_eq!(w.vis[0][foe], 2);
}

#[test]
fn tribute_pays_a_toll_until_there_are_bankers() {
    let sent = |v: &[&str]| {
        let mut w = world([BYZANTINES; 2], 0);
        for t in v { w.grant(0, tech(t)) }
        for p in &mut w.players { p.res = [1000; 4] }
        w.step(&[(0, Command::Tribute { to: 1, res: GOLD as u8, amount: 500 })]);
        (w.players[0].res[GOLD], w.players[1].res[GOLD])
    };
    assert_eq!([sent(&[]), sent(&["Coinage"]), sent(&["Coinage", "Banking"])], [(500, 1400), (500, 1450), (500, 1500)]);
}

#[test]
fn guns_wait_for_chemistry() {
    let mut w = world([BYZANTINES; 2], 1);
    for t in 0..3 { w.grant(0, t) }
    assert!(w.early(0, Kind::HandCannoneer) && w.early(0, Kind::BombardCannon) && w.early(0, Kind::BombardTower));
    w.grant(0, CHEMISTRY);
    assert!(!w.early(0, Kind::HandCannoneer) && !w.early(0, Kind::BombardCannon) && w.early(0, Kind::BombardTower));
    w.grant(0, tech("Bombard Towers"));
    assert!(!w.early(0, Kind::BombardTower));
}

/// A unit has five places for bonuses. One more would be lost without a word.
#[test]
fn no_bonus_is_lost_for_want_of_room() {
    for civ in 0..CIVS.len() {
        let known: TechSet = (0..TECHS.len()).filter(|&i| civ_tech(civ, i)).collect();
        let now = derive(civ, 3, known, 0).0;
        for &k in ALL.iter().filter(|&&k| civ_has(civ, k)) {
            let class = BASE[k as usize].class;
            let mine = |who: &Who| match *who { Who::Kind(x) => x == k, Who::Class(m) => class & m != 0, Who::Both(a, b) => class & a != 0 && class & b != 0, Who::From(b) => trains(b).contains(&k), _ => false };
            let gifts = CIVS[civ].fx.iter().map(|f| &f.1).chain((0..TECHS.len()).filter(|i| known.has(*i)).flat_map(|i| TECHS[i].fx));
            for (_, what, _) in gifts.filter(|f| mine(&f.0)) {
                if let What::Bonus(against) = what { assert!(now[k as usize].bonus.iter().any(|b| b.0 == *against && b.1 > 0), "{} {k:?} against {against}", CIVS[civ].name) }
            }
        }
    }
}

#[test]
fn burning_ships_take_others_with_them() {
    let hurt = |v: &[&str]| {
        let mut w = world([BYZANTINES; 2], 1);
        let (x, y) = open(&mut w);
        w.map.terrain.fill(WATER);
        for t in v { w.grant(0, tech(t)) }
        let fire = w.add_unit(0, Kind::FireShip, x, y);
        let foe = w.add_unit(1, Kind::Galley, x + FP, y);
        for id in [fire, foe] { w.get_mut(id).unwrap().stance = Stance::Passive }
        let before = w.get(foe).unwrap().hp;
        w.get_mut(fire).unwrap().hp = 1;
        run(&mut w, 30);
        w.step(&[(1, go(vec![foe], fire))]);
        for _ in 0..2000 { w.step(&[]); if w.get(fire).is_none() { break } }
        run(&mut w, 3);
        assert!(w.get(fire).is_none(), "{:?} {:?}", w.get(foe).map(|e| (e.order, e.hp, e.x - x, e.y - y)), w.get(fire).map(|e| (e.order, e.hp, e.x - x, e.y - y)));
        w.get(foe).is_none_or(|e| e.hp < before)
    };
    assert!(!hurt(&[]) && hurt(&["Siphons", "Incendiaries"]));
}

#[test]
fn better_herds_feed_more_and_leave_hides() {
    let eaten = |v: &[&str]| {
        let mut w = world([BYZANTINES; 2], 1);
        let (x, y) = open(&mut w);
        for t in v { w.grant(0, tech(t)) }
        w.add_building(0, Kind::Mill, x / FP, y / FP, true);
        let man = w.add_unit(0, Kind::Villager, x + 3 * FP, y);
        let sheep = w.add_unit(0, Kind::Sheep, x + 4 * FP, y);
        let (food, gold) = (w.players[0].gathered[FOOD], w.players[0].gathered[GOLD]);
        w.step(&[(0, go(vec![man], sheep))]);
        let mut ticks = 0;
        while w.get(sheep).is_some_and(|s| s.food > 0) && ticks < 9000 { w.step(&[]); ticks += 1 }
        run(&mut w, 300);
        (w.players[0].gathered[FOOD] - food, w.players[0].gathered[GOLD] - gold, ticks)
    };
    let (plain, rich, quick) = (eaten(&[]), eaten(&["Selective Breeding", "Tanning"]), eaten(&["Butchers"]));
    println!("{plain:?} {rich:?} {quick:?}");
    assert!(rich.0 * 100 > plain.0 * 112 && plain.1 == 0 && rich.1 == 11 && quick.2 * 100 < plain.2 * 92, "{plain:?} {rich:?} {quick:?}");
}

#[test]
fn a_survey_holds_more_land() {
    let held = |v: &[&str]| { let mut w = world([BYZANTINES; 2], 1); for t in v { w.grant(0, tech(t)) } run(&mut w, 60); w.players[0].control };
    assert!(held(&["Land Survey"]) > held(&[]), "{} {}", held(&["Land Survey"]), held(&[]));
}

#[test]
fn geometry_takes_the_sting_out_of_a_hill() {
    let try_ = |v: &[&str]| {
        let mut w = world([BYZANTINES; 2], 1);
        let (x, y) = open(&mut w);
        for t in v { w.grant(0, tech(t)) }
        let (a, b) = (w.add_unit(0, Kind::Archer, x, y), w.add_unit(1, Kind::Militia, x + 4 * FP, y));
        let n = w.map.n;
        for (i, h) in w.map.height.iter_mut().enumerate() { if i as i32 % (n + 1) > x / FP + 2 { *h = 20 } }
        let (a, b) = (w.get(a).unwrap(), w.get(b).unwrap());
        (w.reach(a, b), w.chance(a, b, 2 * FP, 4 * FP))
    };
    let ((near, poor), (far, good)) = (try_(&[]), try_(&["Geometry"]));
    assert!(far == near + FP / 2 && good == poor + 10, "{near} {far}, {poor} {good}");
}

#[test]
fn good_books_trade_quietly_and_drains_reach_deeper() {
    let moved = |v: &[&str]| {
        let mut w = world([BYZANTINES; 2], 1);
        open(&mut w);
        for t in v { w.grant(0, tech(t)) }
        w.add_building(0, Kind::Market, w.map.n / 2, w.map.n / 2, true);
        w.market.price[FOOD] = 90;
        w.players[0].res[GOLD] = 10_000;
        w.step(&[]);
        let was = w.market.price[FOOD];
        w.step(&[(0, Command::Buy(FOOD as u8)), (0, Command::Buy(FOOD as u8))]);
        w.market.price[FOOD] - was
    };
    let (loud, quiet) = (moved(&[]), moved(&["Double-Entry Books"]));
    assert!(quiet > 0 && quiet < loud, "{quiet} {loud}");
    let seam = |v: &[&str]| {
        let mut w = world([BYZANTINES; 2], 1);
        open(&mut w);
        let n = w.map.n / 2;
        for t in v { w.grant(0, tech(t)) }
        let camp = w.add_building(0, Kind::MiningCamp, n, n, true);
        w.players[0].res = [1000; 4];
        let t = w.map.idx(n + 4, n);
        (w.map.res[t], w.map.amount[t]) = (R_GOLD, 800);
        let was = w.map.amount[t];
        w.step(&[(0, Command::DeepMine { at: camp })]);
        run(&mut w, (DEEP_TIME * GSEC) as u32 + 5);
        w.map.amount[t] - was
    };
    // On top of the ore that is there: twice as much, and three times.
    assert_eq!(seam(&["Deep Mining"]) * 3, seam(&["Deep Mining", "Mine Drainage"]) * 2);
}

#[test]
fn the_byzantines_have_no_siege_engineers() {
    assert_eq!(TECHS[sim::data::SIEGE_ENGINEERS].name, "Siege Engineers");
    assert!(CIVS.iter().find(|c| c.name == "Byzantines").unwrap().missing_tech.contains(&sim::data::SIEGE_ENGINEERS));
}

#[test]
fn gold_and_stone_are_learnt_apart() {
    let gather = |known: &[&str]| derive(0, 3, known.iter().map(|n| tech(n)).collect::<TechSet>(), 0).1.gather;
    let (none, gold, stone) = (gather(&[]), gather(&["Gold Mining", "Gold Shaft Mining"]), gather(&["Stone Mining", "Stone Shaft Mining"]));
    assert!(gold[GOLD] > none[GOLD] && gold[STONE] == none[STONE] && stone[STONE] > none[STONE] && stone[GOLD] == none[GOLD]);
}

#[test]
fn the_elite_cannon_galleon_needs_chemistry_and_is_stronger() {
    let t = &TECHS[tech("Elite Cannon Galleon")];
    assert_eq!(t.req, Some(CHEMISTRY as u8));
    let ship = |known: TechSet| derive(0, 3, known, 0).0[Kind::CannonGalleon as usize];
    let (plain, elite) = (ship(TechSet::default()), ship(TechSet::default().with(tech("Elite Cannon Galleon"))));
    assert!(elite.hp > plain.hp && elite.range > plain.range);
}
