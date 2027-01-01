//! The colours that tell players apart, and those that say yes and no.
use macroquad::prelude::Color;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

const fn c(r: f32, g: f32, b: f32) -> Color { Color::new(r, g, b, 1.0) }
static USUAL: [Color; 8] = [c(0.16, 0.36, 0.95), c(0.88, 0.12, 0.10), c(0.10, 0.68, 0.18), c(0.96, 0.82, 0.12), c(0.10, 0.78, 0.80), c(0.68, 0.22, 0.80), c(0.62, 0.62, 0.64), c(0.98, 0.52, 0.08)];
/// Found by search: of all sets tried, the one whose closest two colours are furthest apart for every kind of sight.
static APART: [Color; 8] = [c(0.23, 0.34, 0.98), c(0.96, 0.25, 0.04), c(0.23, 0.98, 0.54), c(0.98, 0.90, 0.02), c(0.81, 0.96, 0.97), c(0.97, 0.51, 0.98), c(0.54, 0.36, 0.52), c(0.69, 0.29, 0.27)];
/// One's own, allies, enemies.
static SIDES: [Color; 3] = [c(0.16, 0.40, 0.98), c(0.98, 0.86, 0.25), c(0.86, 0.18, 0.05)];
/// Good, middling, bad.
static MARKS: [[Color; 3]; 2] = [[c(0.25, 0.85, 0.3), c(0.95, 0.75, 0.2), c(0.95, 0.25, 0.2)], [c(0.25, 0.6, 1.0), c(1.0, 0.9, 0.3), c(0.85, 0.2, 0.05)]];

/// Two bits for the side of each player, 0 where sides do not count.
static SIDE: AtomicU32 = AtomicU32::new(0);
/// Whether the colours are to stay apart for everybody.
static SAFE: AtomicU32 = AtomicU32::new(0);

/// The colours of the players, by number.
pub struct Team;
pub static TEAM: Team = Team;
impl std::ops::Index<usize> for Team {
    type Output = Color;
    fn index(&self, i: usize) -> &Color {
        match SIDE.load(Relaxed) >> (i % 8 * 2) & 3 { 0 => if SAFE.load(Relaxed) > 0 { &APART[i % 8] } else { &USUAL[i % 8] }, s => &SIDES[s as usize - 1] }
    }
}

/// Chooses the colours for what is drawn next. `sides` has 1 for oneself, 2 for an ally and 3 for an enemy, or nothing.
pub fn choose(safe: bool, sides: impl IntoIterator<Item = u32>) {
    SAFE.store(safe as u32, Relaxed);
    SIDE.store(sides.into_iter().take(8).enumerate().fold(0, |a, (i, s)| a | s << (i * 2)), Relaxed);
}
/// For health and for what can or cannot be: 0 good, 1 middling, 2 bad.
pub fn mark(i: usize) -> Color { MARKS[SAFE.load(Relaxed) as usize][i] }

/// How far apart the closest two of some colours are for those who see all colours, and with protanopia, deuteranopia and
/// tritanopia, as simulated by Machado, Oliveira and Fernandes (2009). Below 10 takes a close look.
#[cfg(test)]
fn closest(all: &[Color]) -> [f32; 4] {
    const SIGHT: [[[f32; 3]; 3]; 4] = [[[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        [[0.152286, 1.052583, -0.204868], [0.114503, 0.786281, 0.099216], [-0.003882, -0.048116, 1.051998]],
        [[0.367322, 0.860646, -0.227968], [0.280085, 0.672501, 0.047413], [-0.011820, 0.042940, 0.968881]],
        [[1.255528, -0.076749, -0.178779], [-0.078411, 0.930809, 0.147602], [0.004733, 0.691367, 0.303900]]];
    SIGHT.map(|m| {
        let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let lab = |c: &Color| {
            let light = [c.r, c.g, c.b].map(|v| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) });
            let seen = m.map(|r| dot(r, light).clamp(0.0, 1.0));
            let f = [([0.4124, 0.3576, 0.1805], 0.9505), ([0.2126, 0.7152, 0.0722], 1.0), ([0.0193, 0.1192, 0.9505], 1.089)].map(|(r, white)| { let v = dot(r, seen) / white; if v > 0.008856 { v.cbrt() } else { 7.787 * v + 16.0 / 116.0 } });
            [116.0 * f[1] - 16.0, 500.0 * (f[0] - f[1]), 200.0 * (f[1] - f[2])]
        };
        let all: Vec<_> = all.iter().map(lab).collect();
        (0..all.len()).flat_map(|i| (0..i).map(move |j| (i, j))).map(|(i, j)| { let d = [0, 1, 2].map(|k| all[i][k] - all[j][k]); dot(d, d).sqrt() }).fold(f32::MAX, f32::min)
    })
}

#[test]
fn colours_stay_apart_for_every_kind_of_sight() {
    for (what, all, far) in [("players", &APART[..], 33.0), ("sides", &SIDES, 35.0), ("marks", &MARKS[1], 35.0)] {
        let d = closest(all);
        assert!(d.iter().all(|d| *d > far), "{what}: {d:?}");
    }
    // Why there is a choice: two of the usual ones are all but the same without the cones for red.
    assert!(closest(&USUAL)[1] < 5.0);
}

#[test]
fn sides_take_the_place_of_the_players_colours() {
    choose(true, [1, 3, 2]);
    assert_eq!((TEAM[0], TEAM[1], TEAM[2], TEAM[3]), (SIDES[0], SIDES[2], SIDES[1], APART[3]));
    choose(false, []);
    assert_eq!((TEAM[1], mark(2)), (USUAL[1], MARKS[0][2]));
}
