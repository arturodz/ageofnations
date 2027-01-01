//! What the computer player understands: which soldiers fit which enemy, small moves in a fight, and what an ally needs.
use sim::{forecast::*, *};

fn world(seed: u64, seats: &[(u8, u8, u8)]) -> World {
    World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed, pop: 200, seats: seats.iter().map(|&(civ, team, ai)| Seat { civ, team, ai, boost: 0 }).collect() })
}
fn town(w: &World, p: u8) -> (i32, i32) { w.iter().find(|e| e.owner == p && e.kind == Kind::TownCenter).map(|e| (e.x, e.y)).unwrap() }
fn squad(w: &mut World, p: u8, k: Kind, n: i32, at: (i32, i32)) -> Vec<u32> { (0..n).map(|i| w.add_unit(p, k, at.0 + i % 6 * 700, at.1 + i / 6 * 700)).collect() }
/// A point so many tiles from a town on the way to the middle of the map.
fn before(w: &World, p: u8, d: i32) -> (i32, i32) {
    let (t, c) = (town(w, p), w.map.n * FP / 2);
    let l = dist(c - t.0, c - t.1) / FP;
    (t.0 + (c - t.0) / l * d, t.1 + (c - t.1) / l * d)
}
fn attack(ids: &[u32], at: (i32, i32)) -> Command { Command::Order { ids: ids.to_vec(), act: Act::Move { x: at.0, y: at.1, fx: 0, fy: 0, attack: true, width: 0 }, queued: false } }

#[test]
fn a_fight_is_foreseen_and_spears_are_worth_it_only_against_riders() {
    let s = |k: Kind, value: i32| Squad { s: &BASE[k as usize], n: value * 100 / forecast::value(&BASE[k as usize].cost) };
    let even = |k: Kind| margin([&[s(k, 1000)], &[s(k, 1000)]], [100; 2]);
    assert_eq!(even(Kind::Militia), 0);
    assert!(margin([&[s(Kind::Militia, 2000)], &[s(Kind::Militia, 1000)]], [100; 2]) > 500);
    // Half of the archers' price spent on spears: right against knights, wrong against archers.
    let gain = |foe: Kind| margin([&[s(Kind::Archer, 500), s(Kind::Spearman, 500)], &[s(foe, 1000)]], [100; 2]) - margin([&[s(Kind::Archer, 1000)], &[s(foe, 1000)]], [100; 2]);
    assert!(gain(Kind::Knight) > 150 && gain(Kind::Archer) < 0, "{} {}", gain(Kind::Knight), gain(Kind::Archer));
}

/// Health the horse archers of a player keep against slower men at arms, in percent.
fn hit_and_run(ai: u8) -> i32 {
    (0..6).map(|seed| {
        let mut w = world(40 + seed, &[(6, 0, ai), (6, 1, 0)]);
        for p in 0..2 { w.players[p].res = [0; 4] }
        let (post, far) = (before(&w, 0, 11), before(&w, 0, 26));
        let (us, them) = (squad(&mut w, 0, Kind::HorseArcher, 14, post), squad(&mut w, 1, Kind::Militia, 30, far));
        w.step(&[(1, attack(&them, post))]);
        if ai == 0 { w.step(&[(0, attack(&us, far))]) }
        for _ in 0..1200 { w.step(&[]) }
        let hp = |ids: &[u32], k: Kind| ids.iter().filter_map(|&i| w.get(i)).map(|e| e.hp).sum::<i32>() * 100 / (ids.len() as i32 * BASE[k as usize].hp);
        hp(&us, Kind::HorseArcher) - hp(&them, Kind::Militia)
    }).sum::<i32>() / 6
}
#[test]
fn shooters_that_step_back_while_reloading_beat_slower_men() {
    let (plain, moving) = (hit_and_run(0), hit_and_run(3));
    assert!(moving > plain + 10, "{moving} moving, {plain} standing");
}

/// Of those a stone was about to land on, how many in a hundred it still found there.
fn caught(ai: u8) -> i32 {
    let (mut under, mut hit) = (0, 0);
    for seed in 0..16 {
        let mut w = world(60 + seed, &[(0, 0, ai), (1, 1, 0)]);
        let (post, far) = (before(&w, 0, 10), before(&w, 0, 17));
        squad(&mut w, 0, Kind::Archer, 14, post);
        let engines = squad(&mut w, 1, Kind::Mangonel, 3, far);
        w.step(&[(1, attack(&engines, post))]);
        let mut aimed: Vec<(u32, u32, (i32, i32), i32)> = vec![];
        for _ in 0..500 {
            w.step(&[]);
            let near = |to: (i32, i32), r: i32| w.iter().filter(|e| e.owner == 0 && e.kind == Kind::Archer && dist(e.x - to.0, e.y - to.1) < r).count() as i32;
            for s in w.shots.iter().filter(|s| s.prof.splash > 0 && s.launched + 1 == w.tick) { aimed.push((s.lands, 0, s.to, near(s.to, s.prof.splash * FP / 10))) }
            for a in aimed.iter().filter(|a| a.0 == w.tick + 1) { under += a.3; hit += near(a.2, FP).min(a.3) }
        }
    }
    assert!(under > 20, "{under}");
    hit * 100 / under
}
#[test]
fn a_good_player_steps_out_from_under_stones_more_often_than_a_weak_one() {
    let (easy, hard) = (caught(1), caught(3));
    assert!(hard < 60 && easy > hard, "{easy} of a hundred caught on easy, {hard} on hard");
}

#[test]
fn a_full_house_gives_troops_to_an_ally_who_wins_with_them() {
    let mut w = world(5, &[(0, 0, 3), (1, 0, 0), (2, 1, 0)]);
    for _ in 0..30 { w.step(&[]) }
    let (at, far) = (before(&w, 1, 9), before(&w, 1, 15));
    let back = before(&w, 1, -7);
    squad(&mut w, 0, Kind::Knight, 24, back);
    squad(&mut w, 1, Kind::Militia, 3, at);
    let foes = squad(&mut w, 2, Kind::Militia, 10, far);
    for i in 0..4 { w.add_building(1, Kind::House, far.0 / FP - 6 + i * 3, far.1 / FP + 6, true); }
    w.pop_limit = 40;
    w.step(&[(2, attack(&foes, at))]);
    let mut given = 0;
    for _ in 0..400 { w.step(&[]); given += w.events.iter().map(|e| if let Event::Donate { from: 0, to: 1, n, .. } = e { *n as i32 } else { 0 }).sum::<i32>() }
    assert!(given >= 3 && given <= 12, "{given}");
}

#[test]
fn an_embassy_goes_up_where_the_ally_has_the_better_soldiers() {
    let civ = |n: &str| CIVS.iter().position(|c| c.name == n).unwrap() as u8;
    let mut w = world(5, &[(civ("Venetians"), 0, 3), (civ("Byzantines"), 0, 0), (civ("Vikings"), 1, 0)]);
    let home = before(&w, 0, 6);
    squad(&mut w, 0, Kind::Villager, 45, home);
    w.players[0].age = 2;
    w.players[0].res = [4000; 4];
    assert!((0..6000).any(|_| { w.players[0].res = [4000; 4]; w.step(&[]); w.iter().any(|e| e.owner == 0 && e.kind == Kind::Embassy && e.host == 2) }));
}
