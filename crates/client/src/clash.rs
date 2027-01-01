//! The noises of battle, modelled on what makes them: struck metal and wood, strings, hooves and throats. Each comes in
//! several takes, so that a fight does not sound like one blow repeated.
use crate::sound::{Sfx, RATE};
use sim::Rng;
use std::f32::consts::TAU;

/// Takes of each sound; 1 for everything that is not of battle.
pub fn takes(k: Sfx) -> usize {
    match k { Sfx::Clang | Sfx::Cry | Sfx::Shield => 7, Sfx::Flesh | Sfx::Arrow | Sfx::Hit | Sfx::Hoof => 6, Sfx::Spear | Sfx::Crossbow | Sfx::Neigh => 4, Sfx::Boom | Sfx::Gun | Sfx::Cannon | Sfx::Sling | Sfx::Crash | Sfx::Flame => 3, _ => 1 }
}

struct Take { rng: Rng, out: Vec<f32> }
impl Take {
    fn noise(&mut self) -> f32 { self.rng.below(20001) as f32 / 10000.0 - 1.0 }
    fn between(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.rng.below(10001) as f32 / 10000.0 }
    fn each(&mut self, from: f32, secs: f32, mut f: impl FnMut(&mut Self, f32) -> f32) {
        let (a, n) = ((from * RATE) as usize, (secs * RATE) as usize);
        if self.out.len() < a + n { self.out.resize(a + n, 0.0) }
        for i in 0..n { let v = f(self, i as f32 / RATE); self.out[a + i] += v }
    }
    /// A struck body: its tones die away, the high ones first.
    fn strike(&mut self, from: f32, gain: f32, base: f32, tones: &[f32], decay: f32) {
        for (i, &r) in tones.iter().enumerate() {
            let (f, d, g) = (base * r * self.between(0.97, 1.03), decay * (0.7 + r * 0.35) * self.between(0.8, 1.25), gain * self.between(0.35, 1.0) / (1.0 + i as f32 * 0.45));
            if f > RATE * 0.45 { continue }
            self.each(from, (6.0 / d).min(1.2), |_, t| (t * f * TAU).sin() * (-t * d).exp() * g);
        }
    }
    /// Noise around a pitch that may glide, with a rise and a fall in time.
    fn hiss(&mut self, from: f32, secs: f32, gain: f32, (f0, f1): (f32, f32), q: f32, rise: f32) {
        let mut band = Band::default();
        self.each(from, secs, |s, t| {
            let u = t / secs;
            let n = s.noise();
            band.run(n, f0 + (f1 - f0) * u, q) * gain * (u / rise).min(1.0) * ((1.0 - u) / (1.0 - rise)).min(1.0).powi(2)
        });
    }
    fn click(&mut self, from: f32, gain: f32, secs: f32) { self.each(from, secs, |s, t| s.noise() * (-t * 5.0 / secs).exp() * gain) }
    /// A voice: pulses from the throat through the resonances of a mouth.
    fn voice(&mut self, from: f32, secs: f32, pitch: impl Fn(f32) -> f32, vowel: [f32; 3], rough: f32) {
        let mut bands = [Band::default(), Band::default(), Band::default()];
        let (mut phase, mut jitter) = (0.0f32, 0.0f32);
        self.each(from, secs, |s, t| {
            let u = t / secs;
            jitter += (s.noise() * rough - jitter) * 0.02;
            phase = (phase + pitch(u) * (1.0 + jitter * 2.0) / RATE).fract();
            // The cords open slowly and shut at once.
            let pulse = if phase < 0.6 { (phase / 0.6 * TAU / 2.0).sin() * phase } else { 0.0 } - 0.19;
            let x = pulse + s.noise() * (0.05 + rough * 0.10);
            let mouth: f32 = bands.iter_mut().zip(vowel).zip([1.0, 0.7, 0.35]).map(|((b, f), g)| b.run(x, f, 7.0) * g).sum();
            mouth * (u * 14.0).min(1.0) * ((1.0 - u) * 2.2).min(1.0).powf(1.5)
        });
    }
}

#[derive(Default)]
struct Band { low: f32, mid: f32 }
impl Band {
    fn run(&mut self, x: f32, freq: f32, q: f32) -> f32 {
        let f = 2.0 * (std::f32::consts::PI * freq.min(RATE * 0.16) / RATE).sin();
        self.low += f * self.mid;
        self.mid += f * (x - self.low - self.mid / q);
        self.mid
    }
}

const STEEL: [f32; 7] = [1.0, 1.47, 2.09, 2.76, 3.52, 4.31, 5.40];
const PLANK: [f32; 5] = [1.0, 1.62, 2.41, 3.30, 4.55];

/// One take of a sound of battle, or None for the other sounds.
pub fn synth(k: Sfx, take: usize) -> Option<Vec<f32>> {
    let mut s = Take { rng: Rng::new(k as u64 * 131 + take as u64 * 7919 + 5), out: vec![] };
    match k {
        // Blade on blade: two pieces of steel, sometimes glancing off again, sometimes sliding along each other.
        Sfx::Clang => {
            let (a, b) = (s.between(620.0, 1150.0), s.between(1250.0, 2100.0));
            s.click(0.0, 0.9, 0.012);
            s.strike(0.0, 0.50, a, &STEEL, 7.0);
            s.strike(0.002, 0.40, b, &STEEL[..5], 9.0);
            s.strike(0.0, 0.5, 190.0, &PLANK[..3], 45.0);
            if take % 3 == 1 { let at = s.between(0.06, 0.12); s.click(at, 0.4, 0.008); s.strike(at, 0.30, a * 1.31, &STEEL, 11.0) }
            if take % 3 == 2 { let to = s.between(3000.0, 3500.0); s.hiss(0.01, 0.24, 0.35, (2100.0, to), 5.0, 0.15) }
        }
        // A blow caught on a shield: boards, the hollow behind them and a loose rim.
        Sfx::Shield => {
            let base = s.between(150.0, 260.0);
            s.click(0.0, 0.8, 0.010);
            s.strike(0.0, 1.0, base, &PLANK, 20.0);
            s.strike(0.0, 0.8, base * 0.52, &[1.0], 16.0);
            if take % 2 == 0 { let f = s.between(1500.0, 2400.0); s.strike(0.004, 0.14, f, &STEEL[..4], 16.0) }
        }
        // A blow that goes home: the weight of it, cloth and rings of mail.
        Sfx::Flesh => {
            let f = s.between(75.0, 120.0);
            s.each(0.0, 0.22, |_, t| ((t * f - t * t * f * 1.2) * TAU).sin() * (-t * 22.0).exp() * 1.1);
            s.hiss(0.0, 0.11, 1.2, (900.0, 350.0), 0.9, 0.05);
            for _ in 0..4 + take * 2 { let (at, f) = (s.between(0.0, 0.10), s.between(3200.0, 6500.0)); s.strike(at, 0.10, f, &[1.0, 1.37], 60.0) }
        }
        Sfx::Spear => {
            let (a, b) = (s.between(900.0, 1300.0), s.between(2200.0, 3000.0));
            s.hiss(0.0, 0.10, 0.8, (a, b), 2.5, 0.7);
            let f = s.between(260.0, 380.0);
            s.strike(0.085, 0.7, f, &PLANK, 32.0);
            s.hiss(0.085, 0.09, 1.1, (700.0, 300.0), 1.0, 0.05);
        }
        // String and limbs first, then the shaft on its way.
        Sfx::Arrow => {
            let f = s.between(120.0, 190.0);
            s.strike(0.0, 0.5, f, &[1.0, 2.0, 3.02, 4.05], 26.0);
            s.click(0.0, 0.35, 0.010);
            let (from, len) = (s.between(2600.0, 3400.0), s.between(0.18, 0.32));
            s.hiss(0.015, len, 0.55, (from, 1100.0), 2.2, 0.25);
        }
        // An arrow or a stone coming in.
        Sfx::Hit => {
            let f = s.between(240.0, 520.0);
            s.hiss(0.0, 0.06, 0.45, (1500.0, 2700.0), 2.5, 0.85);
            s.click(0.055, 0.6, 0.006);
            s.strike(0.055, 0.8, f, &PLANK[..4], 34.0);
            // The shaft quivers.
            if take % 2 == 0 { let q = s.between(55.0, 80.0); s.each(0.06, 0.20, |_, t| (t * f * 1.5 * TAU).sin() * (0.5 + 0.5 * (t * q * TAU).sin()) * (-t * 18.0).exp() * 0.35) }
        }
        Sfx::Crossbow => {
            let f = s.between(330.0, 460.0);
            s.click(0.0, 0.5, 0.005);
            s.strike(0.0, 0.25, f * 5.0, &STEEL[..3], 40.0);
            s.strike(0.022, 0.9, f, &PLANK, 36.0);
            s.hiss(0.03, 0.14, 0.4, (3200.0, 1500.0), 2.5, 0.2);
        }
        // The powder cracks, and the report rolls off over the field.
        Sfx::Gun => {
            s.click(0.0, 1.0, 0.018);
            let f = s.between(140.0, 190.0);
            s.strike(0.0, 0.7, f, &[1.0, 1.7], 24.0);
            s.hiss(0.004, 0.32, 1.2, (1300.0, 320.0), 0.8, 0.03);
        }
        Sfx::Cannon => {
            let f = s.between(44.0, 58.0);
            s.click(0.0, 1.0, 0.03);
            s.each(0.0, 0.7, |_, t| ((t * f - t * t * f * 0.35) * TAU).sin() * (-t * 6.0).exp() * 1.3);
            s.hiss(0.005, 0.9, 1.5, (620.0, 110.0), 0.7, 0.03);
        }
        // A timber arm creaks, slams into its rest and lets go of a stone.
        Sfx::Sling => {
            let (f, slam) = (s.between(65.0, 100.0), 0.22);
            for i in 0..9 { let at = i as f32 * 0.022 + s.between(0.0, 0.008); s.strike(at, 0.10 + i as f32 * 0.012, 480.0 + i as f32 * 22.0, &PLANK[..3], 70.0) }
            s.click(slam, 0.6, 0.02);
            s.strike(slam, 1.2, f, &[1.0, 1.7, 2.6, 4.1, 6.3], 9.0);
            s.hiss(slam, 0.55, 0.9, (900.0, 260.0), 1.6, 0.25);
        }
        // Stone or a ram against timber: a deep knock and splinters.
        Sfx::Boom => {
            let f = s.between(42.0, 62.0);
            s.each(0.0, 0.8, |_, t| ((t * f + 0.35 * (1.0 - (-t * 30.0).exp())) * TAU).sin() * (-t * 7.0).exp() * 1.2);
            s.click(0.0, 0.7, 0.03);
            s.strike(0.0, 0.7, f * 3.1, &PLANK, 16.0);
            for _ in 0..14 { let u = s.between(0.0, 1.0); let (at, f) = (0.03 + u * u * 0.45, s.between(500.0, 2200.0)); s.strike(at, 0.22 * (1.1 - u), f, &PLANK[..3], 75.0) }
        }
        // A building or an engine coming down.
        Sfx::Crash => {
            s.hiss(0.0, 1.6, 2.2, (240.0, 90.0), 0.8, 0.08);
            for _ in 0..70 {
                let u = s.between(0.0, 1.0);
                let (at, f, g) = (u * u * 1.35, s.between(90.0, 1500.0), s.between(0.10, 0.45) * (1.15 - u));
                s.strike(at, g, f, &PLANK[..3], 38.0);
            }
        }
        Sfx::Hoof => {
            // A few steps of a gallop.
            let beat = s.between(0.075, 0.10);
            for i in 0..3 {
                let (at, f, g) = (i as f32 * beat + s.between(0.0, 0.012), s.between(85.0, 130.0), s.between(0.6, 1.0));
                s.strike(at, g, f, &[1.0, 1.8, 3.1], 42.0);
                s.hiss(at, 0.05, 0.9 * g, (520.0, 260.0), 1.1, 0.08);
            }
        }
        Sfx::Flame => {
            s.hiss(0.0, 0.8, 1.5, (260.0, 700.0), 0.7, 0.2);
            for _ in 0..16 { let at = s.between(0.05, 0.65); s.click(at, 0.25, 0.004) }
        }
        // Grunts, shouts and the cries of the falling, men's and women's.
        Sfx::Cry => {
            let high = take % 7 >= 5;
            let (top, len) = (if high { s.between(300.0, 380.0) } else { s.between(150.0, 235.0) }, if take < 3 { s.between(0.16, 0.24) } else { s.between(0.38, 0.62) });
            let drop = s.between(0.35, 0.55);
            let k = if high { 1.17 } else { s.between(0.94, 1.04) };
            let vowel = [[730.0, 1090.0, 2440.0], [640.0, 1190.0, 2390.0], [570.0, 840.0, 2410.0]][take % 3].map(|f: f32| f * k);
            s.voice(0.0, len, |u| top * (1.0 + 0.18 * (u * 5.0).min(1.0) - drop * u * u), vowel, if take < 3 { 0.9 } else { 0.55 });
        }
        Sfx::Neigh => {
            let (top, len) = (s.between(820.0, 1050.0), s.between(0.75, 1.0));
            let shake = s.between(11.0, 15.0);
            s.voice(0.0, len, |u| top * (0.75 + 0.4 * (u * 6.0).min(1.0) - 0.62 * u) * (1.0 + 0.09 * (u * len * shake * TAU).sin()), [1150.0, 2050.0, 3100.0], 0.7);
            s.hiss(len * 0.8, 0.25, 0.10, (700.0, 400.0), 1.0, 0.3);
        }
        _ => return None,
    }
    // Every take equally loud, and faded out so that none ends in a click.
    let (peak, n) = (s.out.iter().fold(0.01f32, |a, b| a.max(b.abs())), s.out.len());
    let fade = (RATE * 0.03) as usize;
    Some(s.out.iter().enumerate().map(|(i, v)| (v / peak * 1.25).tanh() * 0.95 * ((n - i) as f32 / fade as f32).min(1.0)).collect())
}
