//! Decides when to run each turn. Holding turns back a little hides network jitter; holding them back too long
//! is felt as input lag. The delay follows the jitter actually measured, so good connections get quick commands.
use crate::TURN_MS;
use std::collections::VecDeque;

const WINDOW: usize = 200;
const MARGIN: f64 = 8.0;

#[derive(Default)]
pub struct Playout {
    /// Arrival time minus nominal time of recent turns, in ms.
    late: VecDeque<f64>,
    delay: f64,
    /// Turns that should have been run by now, with fraction.
    head: f64,
    started: bool,
}

impl Playout {
    pub fn arrived(&mut self, turn: u32, now_ms: f64) {
        if self.late.len() == WINDOW { self.late.pop_front(); }
        self.late.push_back(now_ms - turn as f64 * TURN_MS as f64);
        // Turns this late were caught up on after an outage. They say nothing about jitter.
        let best = self.late.iter().copied().fold(f64::MAX, f64::min);
        self.late.retain(|l| l - best < 1000.0);
        let mut v: Vec<f64> = self.late.iter().copied().collect();
        v.sort_by(f64::total_cmp);
        self.delay = (v[(v.len() - 1) * 97 / 100] - v[0] + MARGIN).min(400.0);
    }

    /// After a pause every turn comes later than the clock before it foretold: measure afresh.
    pub fn resumed(&mut self) { self.late.clear() }

    /// Advances the playhead and returns it: run turns below its integer part, draw with its fraction.
    pub fn advance(&mut self, dt_ms: f64, now_ms: f64, available: u32) -> f64 {
        let Some(base) = self.late.iter().copied().min_by(f64::total_cmp) else { return self.head };
        let ideal = (now_ms - base - self.delay) / TURN_MS as f64;
        if !self.started { self.started = true; self.head = ideal.clamp(0.0, available as f64) }
        let gap = ideal - self.head;
        // Small corrections are made by playing slightly fast or slow, which is invisible.
        let rate = if gap > 20.0 { 0.0 } else { 1.0 + (gap * 0.08).clamp(-0.15, 0.3) };
        self.head += dt_ms / TURN_MS as f64 * rate;
        // Far behind, such as after reconnecting: jump, and let the game fast-forward.
        if gap > 20.0 { self.head = ideal }
        // The fraction only blends towards the last turn run, so it may go on while the next turn is on its way.
        self.head = self.head.min(available as f64 + 0.999);
        self.head
    }

    pub fn delay_ms(&self) -> f64 { self.delay }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settle(jitter: impl Fn(u32) -> f64) -> f64 {
        let mut p = Playout::default();
        for t in 0..400 { p.arrived(t, t as f64 * 50.0 + 40.0 + jitter(t)) }
        p.delay_ms()
    }

    #[test]
    fn delay_follows_jitter() {
        assert!(settle(|_| 0.0) < 10.0);
        let rough = settle(|t| (t * 7919 % 60) as f64);
        assert!((55.0..75.0).contains(&rough), "{rough}");
    }

    #[test]
    fn commands_are_quick_again_right_after_catching_up() {
        let mut p = Playout::default();
        // A long log arrives in pieces, then turns come one by one.
        for i in 1..=20 { p.arrived(i * 100, 100_000.0 + i as f64) }
        for t in 2001..2005 { p.arrived(t, 100_020.0 + (t - 2000) as f64 * 50.0) }
        assert!(p.delay_ms() < 20.0, "{}", p.delay_ms());
    }

    #[test]
    fn a_turn_runs_as_soon_as_the_buffer_allows() {
        let mut p = Playout::default();
        let mut waited: f64 = 0.0;
        for t in 1..200 {
            let arrival = t as f64 * 50.0;
            p.arrived(t, arrival);
            let late = (0..10).filter(|i| (p.advance(5.0, arrival + *i as f64 * 5.0, t) as u32) < t).count();
            if t > 100 { waited = waited.max(late as f64 * 5.0) }
        }
        assert!(waited <= p.delay_ms() + 5.0, "{waited} ms");
    }

    #[test]
    fn play_is_as_smooth_after_a_pause_as_before() {
        let mut p = Playout::default();
        let play = |p: &mut Playout, turns: std::ops::Range<u32>, from: f64| for t in turns {
            let now = from + t as f64 * 50.0;
            p.arrived(t, now + (t * 7919 % 30) as f64);
            for i in 0..10 { p.advance(5.0, now + i as f64 * 5.0, t); }
        };
        play(&mut p, 1..300, 0.0);
        let before = p.delay_ms();
        for i in 0..12_000 { p.advance(5.0, 15_000.0 + i as f64 * 5.0, 299); }
        p.resumed();
        play(&mut p, 300..400, 60_000.0);
        assert!((p.delay_ms() - before).abs() < 5.0, "{} after {before}", p.delay_ms());
        assert!(p.head < 399.9, "waits for late turns again: {}", p.head);
    }

    #[test]
    fn never_runs_turns_it_does_not_have() {
        let mut p = Playout::default();
        p.arrived(10, 500.0);
        for i in 0..100 { assert!(p.advance(50.0, 500.0 + i as f64 * 50.0, 10) < 11.0) }
    }
}
