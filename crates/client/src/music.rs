//! The soundtrack: five songs for every part of the world and one for the menu, in `assets/music`.
use crate::sound::wav;
use macroquad::audio::*;
use sim::CIVS;
use std::{f32::consts::PI, path::Path, sync::mpsc::{channel, Receiver}};
use symphonia::core::{formats::{probe::Hint, TrackType}, io::MediaSourceStream};

/// What the music should express. From `Battle` on, a change interrupts the current song.
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub enum Mood { Menu, Dawn, Village, Realm, Empire, Sea, March, Battle, Siege }
#[cfg(test)]
const MOODS: [Mood; 9] = [Mood::Menu, Mood::Dawn, Mood::Village, Mood::Realm, Mood::Empire, Mood::Sea, Mood::March, Mood::Battle, Mood::Siege];

const RATE: usize = 44100;

fn name(mood: Mood, civ: usize) -> String {
    let kind = match mood {
        Mood::Menu => return "menu".into(),
        Mood::Dawn | Mood::Sea => "peace",
        Mood::Village | Mood::Realm => "rise",
        Mood::Empire | Mood::March => "power",
        Mood::Battle => "war",
        Mood::Siege => "siege",
    };
    format!("{}_{kind}", CIVS[civ].set)
}

/// A recorded song as interleaved stereo with its rate, if there is one.
fn decode(path: &Path) -> Option<(Vec<f32>, usize)> {
    let src = MediaSourceStream::new(Box::new(std::fs::File::open(path).ok()?), Default::default());
    let mut file = symphonia::default::get_probe().probe(Hint::new().with_extension("mp3"), src, Default::default(), Default::default()).ok()?;
    let track = file.default_track(TrackType::Audio)?;
    let id = track.id;
    let mut decoder = symphonia::default::get_codecs().make_audio_decoder(track.codec_params.as_ref()?.audio()?, &Default::default()).ok()?;
    let (mut out, mut part, mut rate) = (vec![], vec![], 0);
    while let Ok(Some(p)) = file.next_packet() {
        if p.track_id != id { continue }
        // A damaged moment is skipped, the rest still plays.
        let Ok(x) = decoder.decode(&p) else { continue };
        if x.spec().channels().count() != 2 { return None }
        rate = x.spec().rate() as usize;
        x.copy_to_vec_interleaved(&mut part);
        out.extend_from_slice(&part);
    }
    (out.len() > rate * 2).then_some((out, rate))
}

/// Brings a recording to 44.1 kHz and to the loudness of the others, without the silence at both ends.
fn master((x, rate): (Vec<f32>, usize)) -> Vec<f32> {
    const TAPS: isize = 16;
    let loud = |f: &[f32]| f[0].abs().max(f[1].abs()) > 0.004;
    let from = x.chunks_exact(2).position(loud).unwrap_or(0);
    let to = x.chunks_exact(2).rposition(loud).unwrap_or(0) + 1;
    let x = &x[from * 2..to.max(from + 1) * 2];
    let (n, out) = (x.len() / 2, RATE);
    let rms = (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt();
    let gain = 0.13 / rms.max(1e-6);
    // One set of weights for each position between two samples that ever comes up.
    let steps = out / gcd(out, rate);
    let weights: Vec<[f32; 2 * TAPS as usize]> = (0..steps).map(|p| {
        let frac = (p * rate % out) as f32 / out as f32;
        let w: [f32; 2 * TAPS as usize] = std::array::from_fn(|i| {
            let d = (i as isize - TAPS + 1) as f32 - frac;
            let cut = (out as f32 / rate as f32).min(1.0) * 0.96;
            let sinc = if d.abs() < 1e-4 { cut } else { (PI * d * cut).sin() / (PI * d) };
            sinc * (0.5 + 0.5 * (PI * d / (TAPS + 1) as f32).cos())
        });
        let sum: f32 = w.iter().sum();
        w.map(|v| v / sum)
    }).collect();
    (0..n * out / rate).flat_map(|i| {
        let at = (i * rate / out) as isize - TAPS + 1;
        let w = &weights[i % steps];
        let mut s = [0.0; 2];
        for (j, w) in w.iter().enumerate() {
            let k = (at + j as isize).clamp(0, n as isize - 1) as usize * 2;
            s[0] += x[k] * w;
            s[1] += x[k + 1] * w;
        }
        s.map(|v| (v * gain).tanh())
    }).collect()
}
fn gcd(a: usize, b: usize) -> usize { if b == 0 { a } else { gcd(b, a % b) } }

/// A song as a 44.1 kHz file. The audio library's own conversion from other rates is harsh, so it is done here.
fn record(mood: Mood, civ: usize) -> Vec<u8> {
    // Without its file a song is silence, or it would be looked for again in every frame.
    let x = decode(&crate::art::asset_dir().join("music").join(name(mood, civ) + ".mp3")).map_or_else(|| vec![0.0; 2 * RATE], master);
    wav(&x, RATE as u32, 2)
}

type Key = (Mood, usize);

/// Plays one song at a time and crossfades between them. Songs are read on a background thread when needed
/// and dropped once silent, because each takes about 40 MB while loaded.
#[derive(Default)]
pub struct Music { on: Vec<(Key, Sound, f32)>, job: Option<(Key, Receiver<Vec<u8>>)>, hold: f64 }

const FADE: f32 = 3.0;

impl Music {
    pub async fn update(&mut self, mood: Mood, civ: usize, volume: f32, dt: f32) {
        if volume <= 0.0 { self.on.clear(); self.job = None; return }
        let now = macroquad::time::get_time();
        let want = (mood, civ);
        let current = self.on.last().map(|s| s.0);
        // Moods that share a song let it play on.
        let want = current.filter(|c| name(c.0, c.1) == name(mood, civ)).unwrap_or(want);
        let free = current.is_none_or(|c| now >= self.hold || mood >= Mood::Battle && c.0 < Mood::Battle || (mood == Mood::Menu) != (c.0 == Mood::Menu));
        if current != Some(want) && free {
            if let Some(i) = self.on.iter().position(|s| s.0 == want) {
                let s = self.on.remove(i);
                self.on.push(s);
                self.hold = now + 25.0;
            } else if self.job.is_none() {
                let (tx, rx) = channel();
                std::thread::spawn(move || tx.send(record(want.0, want.1)));
                self.job = Some((want, rx));
            }
        }
        if let Some((key, wav)) = self.job.as_ref().and_then(|(k, rx)| Some((*k, rx.try_recv().ok()?))) {
            self.job = None;
            // The moment may have passed while the song was being read.
            if key == want || self.on.is_empty() {
                if let Ok(s) = load_sound_from_bytes(&wav).await {
                    play_sound(&s, PlaySoundParams { looped: true, volume: 0.0 });
                    if self.on.len() > 1 { self.on.remove(0); }
                    self.on.push((key, s, 0.0));
                    self.hold = now + 25.0;
                }
            }
        }
        let last = self.on.len().saturating_sub(1);
        for (i, (_, s, level)) in self.on.iter_mut().enumerate() {
            *level = (*level + if i == last { dt } else { -dt } / FADE).clamp(0.0, 1.0);
            set_sound_volume(s, *level * volume);
        }
        let mut i = 0;
        self.on.retain(|s| { i += 1; i > last || s.2 > 0.0 });
    }
}

#[test]
fn every_part_of_the_world_has_a_song_for_every_mood() {
    let dir = crate::art::asset_dir().join("music");
    for (civ, m) in (0..CIVS.len()).flat_map(|c| MOODS.map(|m| (c, m))) { assert!(dir.join(name(m, civ) + ".mp3").exists(), "{}", name(m, civ)) }
    let (x, rate) = decode(&dir.join("menu.mp3")).unwrap();
    let secs = x.len() / 2 / rate;
    let out = master((x, rate));
    assert!(out.len() / 2 / RATE >= secs - 8);
    let rms = (out.iter().map(|v| v * v).sum::<f32>() / out.len() as f32).sqrt();
    assert!((0.09..0.15).contains(&rms), "{rms}");
}

/// A tone keeps its pitch and strength when its rate is changed.
#[test]
fn a_tone_survives_the_change_of_rate() {
    let tone = |rate: usize| (0..rate).flat_map(|i| [(i as f32 / rate as f32 * 1000.0 * 2.0 * PI).sin() * 0.2; 2]).collect::<Vec<f32>>();
    let (x, y) = (master((tone(48000), 48000)), master((tone(RATE), RATE)));
    assert!((x.len() as i64 - y.len() as i64).abs() < 20);
    let crossings = |x: &[f32]| x.chunks_exact(2).zip(x[2..].chunks_exact(2)).filter(|(a, b)| a[0] < 0.0 && b[0] >= 0.0).count() as i64;
    assert!((crossings(&x) - crossings(&y)).abs() <= 1 && (crossings(&x) - 1000).abs() <= 2);
}
