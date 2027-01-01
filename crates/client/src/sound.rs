//! Every sound is synthesised at start-up, so there are no audio files to ship.
use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
use crate::clash;
use sim::Rng;

pub const RATE: f32 = 22050.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sfx { Click, Clang, Thud, Arrow, Boom, Chop, Pick, Hammer, Alarm, Horn, Done, Coin, Chant, Capture, Win, Lose, Shield, Flesh, Spear, Hit, Crossbow, Sling, Crash, Hoof, Flame, Cry, Neigh, Gun, Cannon }
const ALL: [Sfx; 29] = [Sfx::Click, Sfx::Clang, Sfx::Thud, Sfx::Arrow, Sfx::Boom, Sfx::Chop, Sfx::Pick, Sfx::Hammer, Sfx::Alarm, Sfx::Horn, Sfx::Done, Sfx::Coin, Sfx::Chant, Sfx::Capture, Sfx::Win, Sfx::Lose, Sfx::Shield, Sfx::Flesh, Sfx::Spear, Sfx::Hit, Sfx::Crossbow, Sfx::Sling, Sfx::Crash, Sfx::Hoof, Sfx::Flame, Sfx::Cry, Sfx::Neigh, Sfx::Gun, Sfx::Cannon];

/// Every sound with its takes, when each was last played, and which take that was.
pub struct Audio { sounds: Vec<Vec<Sound>>, last: [(f64, usize); ALL.len()], volume: f32, alerts: f32 }

pub fn wav(samples: &[f32], rate: u32, channels: u16) -> Vec<u8> {
    let n = samples.len() as u32 * 2;
    let mut b = Vec::with_capacity(44 + n as usize);
    b.extend(b"RIFF"); b.extend((36 + n).to_le_bytes()); b.extend(b"WAVEfmt "); b.extend(16u32.to_le_bytes());
    b.extend(1u16.to_le_bytes()); b.extend(channels.to_le_bytes()); b.extend(rate.to_le_bytes()); b.extend((rate * 2 * channels as u32).to_le_bytes());
    b.extend((2 * channels).to_le_bytes()); b.extend(16u16.to_le_bytes()); b.extend(b"data"); b.extend(n.to_le_bytes());
    for s in samples { b.extend(((s.clamp(-1.0, 1.0) * 30000.0) as i16).to_le_bytes()) }
    b
}

fn synth(k: Sfx, take: usize) -> Vec<f32> {
    if let Some(s) = clash::synth(k, take) { return s }
    let mut rng = Rng::new(k as u64 + 77);
    let mut noise = move || rng.below(20001) as f32 / 10000.0 - 1.0;
    let mut low = 0.0f32;
    let secs = match k { Sfx::Horn | Sfx::Win | Sfx::Lose => 1.8, Sfx::Alarm | Sfx::Chant => 1.0, Sfx::Done | Sfx::Capture => 0.6, _ => 0.28 };
    (0..(secs * RATE) as usize).map(|i| {
        let t = i as f32 / RATE;
        let sin = |f: f32| (t * f * std::f32::consts::TAU).sin();
        let ring = |f: f32, d: f32| sin(f) * (-t * d).exp();
        // Bowed or blown note with a soft start and end.
        let note = |f: f32, from: f32, len: f32| {
            let u = t - from;
            if u < 0.0 || u > len { 0.0 } else { (sin(f) + 0.5 * sin(f * 2.0) + 0.3 * sin(f * 3.0) + 0.12 * sin(f * 4.0)) * 0.5 * (u * 14.0).min(1.0) * ((len - u) * 6.0).min(1.0) }
        };
        let n = noise();
        low += (n - low) * 0.12;
        match k {
            Sfx::Click => ring(900.0, 60.0) * 0.4,
            Sfx::Thud => low * (-t * 24.0).exp() * 2.4 + ring(110.0, 22.0) * 0.5,
            Sfx::Chop => n * (-t * 90.0).exp() * 0.7 + ring(310.0, 38.0) * 0.5,
            Sfx::Pick => ring(1850.0, 30.0) * 0.35 + n * (-t * 90.0).exp() * 0.5,
            Sfx::Hammer => ring(520.0, 45.0) * 0.5 + n * (-t * 100.0).exp() * 0.5,
            Sfx::Alarm => (ring(620.0, 4.0) + ring(931.0, 5.0) * 0.6 + ring(1560.0, 8.0) * 0.4) * 0.5,
            Sfx::Horn => note(196.0, 0.0, 0.7) * 0.6 + note(294.0, 0.6, 1.1) * 0.7,
            Sfx::Done => ring(660.0, 7.0) * 0.35 + if t > 0.12 { ((t - 0.12) * 990.0 * std::f32::consts::TAU).sin() * (-(t - 0.12) * 7.0).exp() * 0.35 } else { 0.0 },
            Sfx::Coin => (ring(2100.0, 18.0) + ring(2790.0, 14.0)) * 0.3,
            Sfx::Chant => (note(147.0, 0.0, 0.95) + note(220.0, 0.05, 0.9)) * 0.45,
            Sfx::Capture => note(233.0, 0.0, 0.25) * 0.6 + note(175.0, 0.22, 0.35) * 0.6,
            Sfx::Win => note(262.0, 0.0, 0.4) * 0.5 + note(330.0, 0.35, 0.4) * 0.5 + note(392.0, 0.7, 1.0) * 0.6 + note(523.0, 0.7, 1.0) * 0.4,
            Sfx::Lose => note(220.0, 0.0, 0.6) * 0.5 + note(196.0, 0.5, 0.6) * 0.5 + note(147.0, 1.0, 0.8) * 0.6,
            _ => unreachable!("{k:?} is made in clash.rs"),
        }
    }).collect()
}

impl Audio {
    pub async fn new() -> Audio {
        let mut sounds = vec![];
        for k in ALL {
            let mut all = vec![];
            for take in 0..clash::takes(k) { if let Ok(s) = load_sound_from_bytes(&wav(&synth(k, take), RATE as u32, 1)).await { all.push(s) } }
            sounds.push(all);
        }
        Audio { sounds, last: [(0.0, 0); ALL.len()], volume: 0.0, alerts: 0.0 }
    }
    pub fn set(&mut self, cfg: &crate::Config) { (self.volume, self.alerts) = (cfg.master * cfg.volume, cfg.master * cfg.alerts) }
    /// `gain` falls with distance from the camera; the same sound never stacks up more than about 14 times a second.
    pub fn play(&mut self, k: Sfx, gain: f32) {
        let now = macroquad::time::get_time();
        let (at, before) = self.last[k as usize];
        let all = &self.sounds[k as usize];
        // What tells the player something, not what happens on the field.
        let volume = if matches!(k, Sfx::Click | Sfx::Alarm | Sfx::Horn | Sfx::Done | Sfx::Coin | Sfx::Capture | Sfx::Win | Sfx::Lose) { self.alerts } else { self.volume };
        if all.is_empty() || gain * volume < 0.02 || now - at < 0.07 { return }
        // Any take but the last one, and never quite as loud.
        let dice = macroquad::rand::rand() as usize;
        let take = if all.len() > 1 { (before + 1 + dice % (all.len() - 1)) % all.len() } else { 0 };
        let level = if all.len() > 1 { 0.75 + (dice / 64 % 256) as f32 / 1024.0 } else { 1.0 };
        self.last[k as usize] = (now, take);
        play_sound(&all[take], PlaySoundParams { looped: false, volume: (gain * level * volume).min(1.0) });
    }
}

#[test]
fn sounds_are_audible_and_do_not_clip_badly() {
    for (i, k) in ALL.into_iter().enumerate() {
        assert_eq!(k as usize, i);
        let all: Vec<_> = (0..clash::takes(k)).map(|t| synth(k, t)).collect();
        for s in &all {
            let peak = s.iter().fold(0.0f32, |a, b| a.max(b.abs()));
            assert!((0.1..2.0).contains(&peak), "{k:?} peaks at {peak}");
            assert_eq!(&wav(s, RATE as u32, 1)[..4], b"RIFF");
        }
        for (a, b) in all.iter().zip(all.iter().skip(1)) { assert!(a != b, "{k:?} repeats itself") }
        if all.len() > 1 { assert!(all.iter().all(|s| s.last().unwrap().abs() < 0.02 && s.len() < 2 * RATE as usize), "{k:?} ends in a click or never") }
    }
    // For listening: AON_SOUNDS=folder cargo test -p client sounds_are
    if let Ok(dir) = std::env::var("AON_SOUNDS") {
        for k in ALL { if clash::takes(k) > 1 { let all: Vec<f32> = (0..clash::takes(k)).flat_map(|t| [synth(k, t), vec![0.0; RATE as usize / 3]].concat()).collect(); std::fs::write(format!("{dir}/{k:?}.wav"), wav(&all, RATE as u32, 1)).unwrap() } }
    }
}
