//! A fight thought through before it is fought: two whole groups against each other, with who screens whom,
//! who reaches whom and what each blow is worth. What a mixed army gains over a plain one comes out of this alone.
//! The bare numbers below were fitted to thousands of real fights; `judge` shows how well they foresee them.
use crate::data::*;

/// Soldiers or buildings of one kind on one side.
#[derive(Clone, Copy)]
pub struct Squad<'a> {
    pub s: &'a Stats,
    /// In hundredths, so that a small share of a small army still counts.
    pub n: i32,
}

/// Game seconds a step covers, and how many are looked at.
const STEP: i64 = 2;
const STEPS: i64 = 40;
/// Milli-tiles between the sides when they notice each other.
const APART: i64 = 13520;

pub fn value(c: &Cost) -> i32 { c[0] + c[1] + c[2] * 5 / 4 + c[3] }
pub fn worth(v: &[Squad]) -> i32 { v.iter().map(|q| value(&q.s.cost) * q.n / 100).sum() }

const fn shoots(s: &Stats) -> bool { s.range >= 20 }
const fn fleet(s: &Stats) -> bool { s.class & class::ARCH != 0 && s.class & class::CAV != 0 && s.speed >= 1300 }
const fn fixed(s: &Stats) -> bool { s.size > 0 }

/// Thousandths of its value that each side has left. `tilt` is the percentage each side's blows are worth, for height and home ground.
pub fn forecast(sides: [&[Squad]; 2], tilt: [i32; 2]) -> [i32; 2] {
    // Health left, in hundredths of a point.
    let mut hp = sides.map(|v| v.iter().map(|q| q.n as i64 * q.s.hp as i64).collect::<Vec<_>>());
    let gait = sides.map(|v| v.iter().filter(|q| !fixed(q.s)).map(|q| q.s.speed as i64).max().unwrap_or(0));
    // What one soldier takes off another in a step, and when he comes into reach.
    let rates = [0, 1].map(|i| sides[i].iter().map(|x| sides[1 - i].iter().map(|y| {
        let s = x.s;
        if s.atk == 0 { return 0 }
        let crowd = if fixed(y.s) { 100 } else if s.splash >= 10 { 221 } else { 100 + s.splash as i64 * 15 + s.through as i64 };
        // Some of them are always on the move, and those only fall to shots aimed ahead.
        let hit = if fixed(y.s) { 100 } else { 100 - (100 - s.aim) as i64 * 13 / 100 - if shoots(s) { (100 - s.lead) as i64 * 1 / 100 } else { 0 } };
        // Men at arms lose time walking from one fallen enemy to the next.
        let busy = if fixed(y.s) { 100 } else if shoots(s) { 99 } else { 133 };
        // Fast shooters keep away from men on foot: some of the blows never land.
        let chase = if shoots(y.s) && !fixed(y.s) && !shoots(s) { 100 - ((y.s.speed as i64 * 100 / s.speed.max(1) as i64 - 105) * 306 / 100).clamp(0, if fleet(y.s) { 90 } else { 17 }) } else { 100 };
        // Nobody can use the part of the last blow that is more than was needed.
        let d = damage(s.atk, s.pierce, &s.bonus, y.s) as i64;
        let hp = y.s.hp as i64;
        let whole = if fixed(y.s) { 100 } else { 100 - (100 - hp * 100 / ((hp + d - 1) / d.max(1) * d).max(1)) * 2 / 100 };
        chase * d * whole / 100 * (300 + s.fury + s.still[0]) as i64 / 300 * s.arrows as i64 * hit * busy / 10_000 * crowd / 100 * tilt[i] as i64 / 100 * STEP * 10 / if s.once { STEP * 10 } else { s.reload.max(1) as i64 }
    }).collect::<Vec<i64>>()).collect::<Vec<_>>());
    let start = [0, 1].map(|i| sides[i].iter().map(|x| (APART - x.s.range as i64 * 100).max(0) / (x.s.speed as i64 + if fixed(x.s) { gait[1 - i] } else { gait[1 - i] / 2 }).max(1)).collect::<Vec<_>>());
    for step in 0..STEPS {
        let count = |i: usize, f: &dyn Fn(&Stats) -> bool| sides[i].iter().zip(&hp[i]).filter(|(q, _)| f(q.s)).map(|(q, h)| h / q.s.hp as i64).sum::<i64>();
        let mut hurt = [vec![0; sides[0].len()], vec![0; sides[1].len()]];
        for i in 0..2 {
            let o = 1 - i;
            let men = count(o, &|s| !fixed(s));
            let front = count(o, &|s| !fixed(s) && !shoots(s) && s.class & class::SIEGE == 0);
            // Their men at arms have come up to ours.
            let met = men > 0 && sides[o].iter().zip(&hp[o]).zip(&start[o]).any(|((q, h), s)| *h > 0 && !fixed(q.s) && !shoots(q.s) && step * STEP >= *s);
            let own = count(i, &|s| !fixed(s) && !shoots(s));
            let blades = own.max(1);
            for (a, x) in sides[i].iter().enumerate() {
                let n = hp[i][a] / x.s.hp as i64;
                if n == 0 || step * STEP < start[i][a] { continue }
                let ram = x.s.class & class::SIEGE != 0 && !shoots(x.s);
                let weigh = |b: usize| -> i64 {
                    let y = sides[o][b].s;
                    let m = hp[o][b] / y.hp as i64;
                    // Nobody turns on a building while there are soldiers about; a ram does nothing else.
                    if m == 0 || rates[i][a][b] == 0 || fixed(y) != (ram || men == 0) { return 0 }
                    let rear = !fixed(y) && (shoots(y) || y.class & class::SIEGE != 0);
                    let open = if !rear || front == 0 { 100 } else if shoots(x.s) { 26 } else {
                        // Whoever finds nobody left to fight in the line goes on to those behind it, and riders ride round it.
                        (100 - front * 100 / blades).clamp(5, 100) + if x.s.class & class::CAV != 0 { 20 } else { 0 }
                    };
                    let liked = x.s.bonus.iter().filter(|b| b.0 & y.class != 0).map(|b| b.1).sum::<i32>() > 2;
                    m * open * if liked { 520 } else { 100 }
                };
                // The first blow of riders comes with a run-up.
                let charge = if step * STEP < start[i][a] + STEP && x.s.class & class::MCAV != 0 && !shoots(x.s) { 166 + x.s.lance as i64 } else { 100 };
                let charge = if x.s.first > 0 && step * STEP < start[i][a] + STEP { charge + x.s.first as i64 * 100 / x.s.atk.max(1) as i64 * x.s.reload as i64 / (STEP * 10) } else { charge };
                let free = if !met || !shoots(x.s) { 100 } else if x.s.min_range > 10 { if own > 0 { 100 } else { 48 } } else if fleet(x.s) { 96 } else { 119 };
                let total: i64 = (0..sides[o].len()).map(weigh).sum();
                if total == 0 { continue }
                for b in 0..sides[o].len() {
                    let w = weigh(b);
                    if w == 0 { continue }
                    // Not everybody finds room around the same man, but the last ones are surrounded.
                    let room = if shoots(x.s) || fixed(sides[o][b].s) { i64::MAX } else { hp[o][b] / sides[o][b].s.hp as i64 * 8 / 10 + 400 };
                    let dealt = (n * w / total).min(room) * rates[i][a][b] / 100 * if fixed(sides[o][b].s) { 100 } else { charge } / 100 * free / 100;
                    hurt[o][b] += dealt;
                    // Charges are gone with their blow, as many as it takes.
                    if x.s.once { hurt[i][a] += (n * w / total).min(room) * x.s.hp as i64 * (hp[o][b] * 100 / dealt.max(1)).min(100) / 100 }
                }
            }
        }
        for i in 0..2 { for (h, d) in hp[i].iter_mut().zip(&hurt[i]) { *h = (*h - d).max(0) }
            for (q, h) in sides[i].iter().zip(&mut hp[i]) { if q.s.regen > 0 { *h = (*h + *h / q.s.hp as i64 * q.s.regen as i64 * STEP / 10).min(q.n as i64 * q.s.hp as i64) } } }
        if hp.iter().any(|h| h.iter().all(|h| *h == 0)) { break }
    }
    [0, 1].map(|i| {
        let left: i64 = sides[i].iter().zip(&hp[i]).map(|(q, h)| value(&q.s.cost) as i64 * h / (q.s.hp as i64 * 100)).sum();
        (left * 1000 / (worth(sides[i]) as i64).max(1)) as i32
    })
}

/// What a fight brings the first side in resources: what the others lose less what it loses, and the thousandths each side has left.
pub fn trade(sides: [&[Squad]; 2], tilt: [i32; 2]) -> (i32, [i32; 2]) {
    let left = forecast(sides, tilt);
    let lost = |i: usize| (worth(sides[i]) as i64 * (1000 - left[i]) as i64 / 1000) as i32;
    (lost(1) - lost(0), left)
}

/// Game seconds over which taking a building down is thought through, and in what steps.
const SIEGE: i32 = 180;
const LOOK: i32 = 5;

/// What the fall of a building is worth to its enemies: its price, the arrows that stop, and what it trains.
pub fn prize(k: Kind, s: &Stats) -> i32 {
    if k.is_wall() { return value(&s.cost) }
    value(&s.cost) + 50 + s.atk * s.arrows * 200 / s.reload.max(1) + match k { Kind::TownCenter => 400, Kind::Castle | Kind::Stronghold | Kind::Barracks | Kind::ArcheryRange | Kind::Stable | Kind::SiegeWorkshop => 150, _ => 0 }
}

/// What taking a building down brings a group, in resources, and the game seconds it takes. `fire` are the buildings that shoot
/// at them meanwhile, each with its arrows, and `zeal` what the building counts for in percent of its worth. Most of what stops short of the fall is mended again.
pub fn raze(men: &[Squad], (k, b): (Kind, &Stats), hp: i32, fire: &[(&Stats, i32)], zeal: i32) -> (i32, i32) {
    let all: i64 = men.iter().map(|q| q.n as i64).sum::<i64>().max(1);
    let total = (worth(men) as i64).max(1);
    // Damage a second in hundredths; hand to hand, only so many find room along the walls, and the best go first.
    let mut hands: Vec<(i64, i64, bool)> = men.iter().filter(|q| q.s.atk > 0 && !q.s.once).map(|q| (damage(q.s.atk, q.s.pierce, &q.s.bonus, b) as i64 * q.s.arrows as i64 * if q.s.splash > 0 { q.s.aim as i64 } else { 100 } * 10 / q.s.reload.max(1) as i64, q.n as i64, shoots(q.s))).collect();
    hands.sort_unstable();
    let mut room = b.size as i64 * 600;
    let given: i64 = hands.iter().rev().map(|&(d, n, far)| { let n = if far { n } else { let m = n.min(room); room -= m; m }; d * n / 100 }).sum();
    // Worth lost a second in hundredths, when the arrows fall on everybody alike.
    let taken: i64 = fire.iter().map(|(s, arrows)| men.iter().map(|q| damage(s.atk, s.pierce, &s.bonus, q.s) as i64 * value(&q.s.cost) as i64 * q.n as i64 / q.s.hp.max(1) as i64).sum::<i64>() / all * *arrows as i64 * s.aim as i64 * 10 / s.reload.max(1) as i64).sum();
    let (mut left, mut lost, mut t) = (hp.max(1) as i64 * 100, 0, 0);
    // Charges go off first, as many as it takes, and do not come back.
    for q in men.iter().filter(|q| q.s.once && q.n > 0) {
        let blow = damage(q.s.atk, q.s.pierce, &q.s.bonus, b) as i64;
        let used = (((left + blow * 100 - 1) / (blow * 100)).max(0) * 100).min(q.n as i64);
        (left, lost, t) = (left - blow * used, lost + value(&q.s.cost) as i64 * used, LOOK);
    }
    while left > 0 && t < SIEGE && lost < total * 100 {
        left -= given * LOOK as i64 * (total * 100 - lost) / (total * 100);
        lost += taken * LOOK as i64;
        t += LOOK;
    }
    let gain = prize(k, b) as i64 * zeal as i64 / 100;
    let gain = if left <= 0 { gain } else { gain * (hp as i64 * 100 - left) / (hp.max(1) as i64 * 400) };
    ((gain - lost.min(total * 100) / 100) as i32, t)
}

/// How the first side comes out of it: 1000 wins without a scratch, -1000 loses everything for nothing.
pub fn margin(sides: [&[Squad]; 2], tilt: [i32; 2]) -> i32 { let [a, b] = forecast(sides, tilt); a - b }
