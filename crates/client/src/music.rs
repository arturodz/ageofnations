//! The soundtrack: five songs for every part of the world, in `assets/music`. Where one is missing, a small
//! synthesiser performs the pieces written below as notes, in the civilization's own mode and on its own lead instrument.
use crate::sound::wav;
use macroquad::audio::*;
use sim::CIVS;
use std::{f32::consts::PI, path::Path, sync::mpsc::{channel, Receiver}};
use symphonia::core::{formats::{probe::Hint, TrackType}, io::MediaSourceStream};

/// What the music should express. From `Battle` on, a change interrupts the current song.
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub enum Mood { Menu, Dawn, Village, Realm, Empire, Sea, March, Battle, Siege }
pub const MOODS: [Mood; 9] = [Mood::Menu, Mood::Dawn, Mood::Village, Mood::Realm, Mood::Empire, Mood::Sea, Mood::March, Mood::Battle, Mood::Siege];

#[derive(Clone, Copy, PartialEq)]
enum Voice { Flute, Lute, Bow, Horn, Choir }
use Voice::*;

/// Two sections, A and B. In melodies a digit is a scale degree, `'` and `,` shift it an octave,
/// `-` holds and `.` rests; every character is one step. Chords are one degree per bar.
struct Song {
    title: &'static str,
    steps_per_minute: f32, bar: usize, tonic: i32,
    /// None uses the civilization's own instrument.
    lead: Option<Voice>,
    pad: Voice,
    melody: [&'static str; 2],
    chords: [&'static str; 2],
    /// Accompaniment over one bar: 1 root, 2 fifth, 3 octave, 4 the fifth above.
    arp: &'static str,
    /// One bar: O deep drum, o hand drum, x rattle.
    drums: &'static str,
    form: &'static str,
    /// Sections already behind us, so that urgent pieces start with the full ensemble.
    build: usize,
}

fn song(m: Mood) -> Song {
    match m {
        Mood::Menu => Song { title: "The Long Road", steps_per_minute: 176.0, bar: 8, tonic: 62, lead: None, pad: Choir,
            melody: ["1---5---|5-4-3-2-|4---2-4-|3-----1-|1---6---|6-5-4-3-|2-3-4-2-|5,-------", "6---1'---|5---3---|4-5-4-2-|3-------|6---1'---|2'-1'-6-5-|4-3-2-7,-|1-------"],
            chords: ["11416455", "41714151"], arp: "1.2.3.2.", drums: "O...o...", form: "AABAB", build: 0 },
        Mood::Dawn => Song { title: "First Fires", steps_per_minute: 150.0, bar: 8, tonic: 64, lead: None, pad: Choir,
            melody: ["5---3-2-|1-------|..2-3-5-|2-------|5---6-5-|3---1---|2-1-6,-1-|1-------", "1'---6---|5-6-3---|..5-6-1'-|5-------|6---5-3-|2-3-1---|..2-3-2-|1-------"],
            chords: ["11556411", "41154151"], arp: "1...2...", drums: "O.......", form: "AABA", build: 0 },
        Mood::Village => Song { title: "Mill and Furrow", steps_per_minute: 330.0, bar: 6, tonic: 67, lead: None, pad: Bow,
            melody: ["5-35-3|1-23--|4-24-6|5-----|5-35-3|1-23-5|4-32-1|2-----|5-35-3|1-23--|4-61'-6|5-3---|4-54-2|3-43-1|2-17,-2|1-----",
                "1'-1'6-5|6-54--|5-53-1|2-----|1'-1'6-5|6-54-6|5-32-3|1-----|3-34-5|6-65--|4-43-2|5-----|1'-71'-6|5-64-3|2-32-7,|1-----"],
            chords: ["1145114511451151", "4415441514451451"], arp: "1.23.2", drums: "O.xo.x", form: "AABABA", build: 1 },
        Mood::Realm => Song { title: "Banners over Stone", steps_per_minute: 208.0, bar: 8, tonic: 62, lead: None, pad: Bow,
            melody: ["1-1-5-4-|3-2-1---|2-2-4-3-|2---5,---|1-1-5-4-|3-4-5---|6-5-4-2-|1-------", "5-5-1'-7-|6-5-4---|4-4-6-5-|3---1---|5-5-1'-7-|6-7-1'---|6-4-3-2-|1-------"],
            chords: ["11441151", "14411451"], arp: "1.232.32", drums: "O.x.o.xx", form: "AABBAB", build: 1 },
        Mood::Empire => Song { title: "Crown and Ash", steps_per_minute: 168.0, bar: 8, tonic: 60, lead: Some(Horn), pad: Choir,
            melody: ["1---5---|5-4-5---|6---1'---|5-------|4---6---|5-3-1---|2---4-2-|5-------", "1'---7-1'-|6---5---|4-5-6-4-|5-------|1'---2'---|1'-6-5---|4-3-2---|1-------"],
            chords: ["11414155", "14414151"], arp: "1.2.3.4.", drums: "O..oO.o.", form: "AABAB", build: 1 },
        Mood::Sea => Song { title: "Salt and Sail", steps_per_minute: 264.0, bar: 6, tonic: 65, lead: Some(Flute), pad: Bow,
            melody: ["1--3--|5----4|3--2--|1-----|6,--1--|3----2|1--2--|2-----|1--3--|5----6|1'--6--|5-----|4--5-4|3--1--|2--7,--|1-----",
                "5--1'--|7--6--|5--6-5|3-----|4--6--|5--3--|2--3-2|5,-----|5--1'--|2'--1'--|6--5-6|1'-----|6--5--|4--2--|3--2--|1-----"],
            chords: ["1141661511415151", "1411451514414151"], arp: "123432", drums: "O..x..", form: "AABAB", build: 1 },
        Mood::March => Song { title: "The Column Moves", steps_per_minute: 216.0, bar: 8, tonic: 57, lead: Some(Horn), pad: Bow,
            melody: ["1-..1-2-|3-2-1---|1-..1-3-|5-------|5-..4-3-|4-3-2---|3-2-1-7,-|1-------", "5-..5-6-|5-4-3---|4-..4-5-|4-3-2---|1-..3-5-|6-5-3---|2-3-2-7,-|1-------"],
            chords: ["11154151", "15441451"], arp: "1.1.2.1.", drums: "O.ooO.o.", form: "AABA", build: 1 },
        Mood::Battle => Song { title: "Iron Answers", steps_per_minute: 296.0, bar: 8, tonic: 57, lead: Some(Bow), pad: Horn,
            melody: ["1-1-5---|4-3-2-1-|1-1-6---|5-4-5---|1-1-5---|4-3-2-4-|3-2-1-7,-|1-------", "1'---5-5-|6-5-4-3-|4---2-2-|5-------|1'---5-5-|6-7-1'---|6-5-4-2-|1-------"],
            chords: ["11441451", "14451451"], arp: "11.11.12", drums: "OxoxOoox", form: "AABABB", build: 3 },
        Mood::Siege => Song { title: "Hold the Wall", steps_per_minute: 264.0, bar: 8, tonic: 55, lead: Some(Choir), pad: Bow,
            melody: ["1-------|2---1---|3-------|2-------|4-------|3---2---|1---7,---|1-------", "5-------|6---5---|4---5---|3-------|4---3---|2---3---|1---2---|1-------"],
            chords: ["11331454", "14417151"], arp: "1111.111", drums: "O.oOO.oo", form: "AABAB", build: 3 },
    }
}

/// Semitones of the seven degrees and the lead instrument, in the order of `sim::CIVS`.
/// Five-note traditions repeat a pitch, so every melody fits every mode.
const MODES: [([i32; 7], Voice); sim::CIVS.len()] = [
    ([0, 2, 4, 5, 7, 9, 10], Flute),
    ([0, 2, 3, 5, 7, 9, 10], Lute),
    ([0, 1, 4, 5, 7, 8, 11], Choir),
    ([0, 2, 3, 5, 7, 7, 10], Bow),
    ([0, 2, 3, 5, 7, 8, 10], Horn),
    ([0, 1, 4, 5, 7, 8, 10], Lute),
    ([0, 1, 5, 5, 7, 8, 8], Flute),
    ([0, 2, 4, 4, 7, 9, 9], Lute),
    ([0, 2, 4, 5, 7, 9, 11], Horn),   // Germans
    ([0, 1, 4, 5, 7, 8, 10], Flute),
    ([0, 2, 3, 5, 7, 8, 11], Lute),
    ([0, 2, 4, 5, 7, 9, 11], Lute),
    ([0, 2, 4, 6, 7, 9, 10], Horn),
    ([0, 2, 4, 5, 7, 9, 10], Bow),
    ([0, 2, 3, 5, 7, 8, 10], Choir),  // Rus
    ([0, 2, 4, 6, 7, 9, 11], Bow),
    ([0, 2, 3, 6, 7, 8, 11], Bow),
    ([0, 2, 4, 5, 7, 9, 11], Flute),
    ([0, 1, 4, 5, 7, 8, 10], Horn),   // Ottomans
    ([0, 1, 4, 5, 7, 8, 11], Lute),
    ([0, 2, 3, 5, 7, 9, 10], Choir),
    ([0, 1, 3, 5, 7, 8, 10], Lute),   // Berbers
    ([0, 2, 4, 4, 7, 9, 9], Lute),
    ([0, 0, 4, 5, 7, 7, 11], Lute),
    ([0, 2, 4, 4, 7, 9, 9], Choir),
    ([0, 2, 4, 5, 7, 9, 10], Lute),   // Rajputs
    ([0, 1, 4, 5, 7, 8, 11], Flute),
    ([0, 2, 3, 5, 7, 9, 10], Flute),
    ([0, 2, 5, 5, 7, 9, 9], Lute),    // Vietnamese
    ([0, 2, 5, 5, 7, 9, 9], Bow),
    ([0, 3, 3, 5, 7, 10, 10], Horn),  // Aztecs
    ([0, 3, 3, 5, 7, 10, 10], Flute),
];

const RATE: usize = 22050;

/// (start step, length in steps, degree, octave)
fn notes(text: &str) -> (Vec<(usize, usize, usize, i32)>, usize) {
    let (mut out, mut at) = (vec![], 0);
    for c in text.chars() {
        match c {
            '1'..='7' => { out.push((at, 1, c as usize - '1' as usize, 0)); at += 1 }
            '\'' => out.last_mut().unwrap().3 += 1,
            ',' => out.last_mut().unwrap().3 -= 1,
            '-' => { out.last_mut().unwrap().1 += 1; at += 1 }
            '.' => at += 1,
            _ => {}
        }
    }
    (out, at)
}

struct Band { l: Vec<f32>, r: Vec<f32>, tables: Vec<[Vec<f32>; 2]> }
impl Band {
    fn new(len: usize) -> Band {
        // One period of each instrument, bright and mellow; plucked notes fade from one to the other.
        let table = |h: &[f32]| (0..1024).map(|i| h.iter().enumerate().map(|(k, a)| a * (i as f32 / 1024.0 * std::f32::consts::TAU * (k + 1) as f32).sin()).sum()).collect::<Vec<f32>>();
        let tables = [[1.0, 0.3, 0.1, 0.04, 0.0, 0.0, 0.0], [1.0, 0.6, 0.45, 0.3, 0.2, 0.12, 0.08], [1.0, 0.55, 0.42, 0.25, 0.18, 0.1, 0.06], [1.0, 0.75, 0.5, 0.32, 0.18, 0.08, 0.04], [1.0, 0.35, 0.45, 0.12, 0.05, 0.0, 0.0]]
            .map(|h| [table(&h), table(&[h[0], h[1] * 0.35, h[2] * 0.12])]).to_vec();
        Band { l: vec![0.0; len], r: vec![0.0; len], tables }
    }
    /// Notes that ring past the end continue at the start, which makes the loop seamless.
    fn add(&mut self, at: usize, i: usize, s: f32, pan: f32) {
        let n = (at + i) % self.l.len();
        self.l[n] += s * (1.0 - pan);
        self.r[n] += s * (1.0 + pan);
    }
    fn note(&mut self, v: Voice, midi: i32, at: usize, len: usize, gain: f32, pan: f32) {
        let f = 440.0 * 2f32.powf((midi - 69) as f32 / 12.0) / RATE as f32 * 1024.0;
        let (attack, decay, tail, vib) = match v { Flute => (0.06, 0.2, 0.12, 0.9), Lute => (0.004, 2.6, 0.5, 0.0), Bow => (0.09, 0.1, 0.18, 0.7), Horn => (0.05, 0.35, 0.15, 0.25), Choir => (0.22, 0.0, 0.45, 0.6) };
        let total = len + (tail * RATE as f32) as usize;
        let [bright, mellow] = self.tables[v as usize].clone();
        let mut phase = 0.0f32;
        for i in 0..total {
            let t = i as f32 / RATE as f32;
            let sway = (t * 5.2 * std::f32::consts::TAU).sin() * vib * (t * 2.0).min(1.0);
            phase = (phase + f * (1.0 + sway * 0.004)) % 1024.0;
            let k = phase as usize % 1024;
            let mix = if v == Lute { (-t * 7.0).exp() } else { 0.7 };
            let s = bright[k] * mix + mellow[k] * (1.0 - mix);
            let out = ((total - i) as f32 / (total - len) as f32).min(1.0);
            self.add(at, i, s * gain * (t / attack).min(1.0) * (-t * decay).exp() * out * out, pan);
        }
    }
    fn drum(&mut self, c: char, at: usize, gain: f32) {
        let (f, d, noise, g, pan) = match c { 'O' => (62.0, 7.0, 0.5, 1.0, 0.0), 'o' => (150.0, 14.0, 0.5, 0.5, 0.25), 'x' => (0.0, 38.0, 1.0, 0.16, -0.3), _ => return };
        let mut rng = sim::Rng::new(at as u64 + 5);
        let (mut low, mut phase) = (0.0f32, 0.0f32);
        for i in 0..(RATE as f32 * 5.0 / d) as usize {
            let t = i as f32 / RATE as f32;
            let n = rng.below(2001) as f32 / 1000.0 - 1.0;
            low += (n - low) * 0.15;
            phase += f * (1.0 + 0.9 * (-t * 30.0).exp()) / RATE as f32 * std::f32::consts::TAU;
            let skin = if f > 0.0 { phase.sin() + low * noise * (-t * 40.0).exp() * 2.0 } else { n - low };
            self.add(at, i, skin * (-t * d).exp() * g * gain, pan);
        }
    }
    fn hall(x: &mut [f32], delays: [usize; 4]) {
        let mut lines = delays.map(|d| (vec![0.0f32; d], 0, 0.0f32));
        // The first pass only fills the echoes, so the start of the loop carries the end's reverberation.
        for pass in 0..2 {
            let from = if pass == 0 { x.len().saturating_sub(RATE * 3) } else { 0 };
            for s in &mut x[from..] {
                let mut wet = 0.0;
                for (line, at, damp) in &mut lines {
                    let o = line[*at];
                    *damp += (o - *damp) * 0.45;
                    line[*at] = *s + *damp * 0.78;
                    *at = (*at + 1) % line.len();
                    wet += o;
                }
                if pass == 1 { *s += wet * 0.16 }
            }
        }
    }
}

/// Performs one song as interleaved stereo at `RATE`.
fn perform(mood: Mood, civ: usize) -> Vec<f32> {
    let s = song(mood);
    let (mode, own) = MODES[civ];
    let lead = s.lead.unwrap_or(own);
    let step = (60.0 / s.steps_per_minute * RATE as f32) as usize;
    let parsed = s.melody.map(notes);
    let total: usize = s.form.chars().map(|c| parsed[(c == 'B') as usize].1).sum();
    let mut b = Band::new(total * step);
    let pitch = |d: usize, oct: i32| s.tonic + mode[d] + 12 * oct;
    let mut at = 0;
    for (i, c) in s.form.chars().enumerate() {
        let k = (c == 'B') as usize;
        let full = i + s.build;
        for &(from, len, d, oct) in &parsed[k].0 {
            let (t, n) = ((at + from) * step, len * step);
            b.note(lead, pitch(d, oct), t, n * 9 / 10, 0.20, 0.12);
            // Later repeats are doubled an octave away.
            if full >= 3 { b.note(if lead == Bow { Horn } else { Bow }, pitch(d, oct - 1), t, n * 9 / 10, 0.10, -0.25) }
        }
        for (bar, d) in s.chords[k].bytes().enumerate() {
            let d = (d - b'1') as usize;
            // Roots above the fourth degree sound below the tonic, keeping the bass in one register.
            let root = pitch(d, if d > 3 { -2 } else { -1 });
            let t = (at + bar * s.bar) * step;
            let n = s.bar * step;
            b.note(Lute, root - 12, t, n, 0.20, 0.0);
            for (j, a) in s.arp.chars().enumerate() {
                if let Some(a) = a.to_digit(10) { b.note(Lute, root + [0, 7, 12, 19][a as usize - 1], t + j * step, step * 2, if j == 0 { 0.13 } else { 0.10 }, -0.3) }
            }
            if full >= 1 { for (up, pan) in [(0, -0.4), (7, 0.4)] { b.note(s.pad, root + up, t, n, 0.055, pan) } }
            if full >= 1 { for (j, h) in s.drums.chars().enumerate() { b.drum(h, t + j * step, if full >= 3 { 0.30 } else { 0.20 }) } }
        }
        at += parsed[k].1;
    }
    Band::hall(&mut b.l, [1116, 1356, 1557, 1277]);
    Band::hall(&mut b.r, [1139, 1379, 1580, 1300]);
    let rms = (b.l.iter().chain(&b.r).map(|x| x * x).sum::<f32>() / (b.l.len() * 2) as f32).sqrt();
    let g = 0.13 / rms.max(1e-6);
    b.l.iter().zip(&b.r).flat_map(|(l, r)| [(l * g).tanh(), (r * g).tanh()]).collect()
}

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
    let (n, out) = (x.len() / 2, 2 * RATE);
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
pub fn record(mood: Mood, civ: usize) -> Vec<u8> {
    if let Some(song) = decode(&crate::art::asset_dir().join("music").join(name(mood, civ) + ".mp3")) { return wav(&master(song), 2 * RATE as u32, 2) }
    let x = perform(mood, civ);
    let n = x.len();
    let out: Vec<f32> = (0..n / 2).flat_map(|i| {
        let (l, r) = (x[i * 2], x[i * 2 + 1]);
        [l, r, (l + x[(i * 2 + 2) % n]) / 2.0, (r + x[(i * 2 + 3) % n]) / 2.0]
    }).collect();
    wav(&out, 2 * RATE as u32, 2)
}

pub fn title(m: Mood) -> &'static str { song(m).title }

type Key = (Mood, usize);

/// Plays one song at a time and crossfades between them. Songs are read or performed on a background thread when needed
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
            // The moment may have passed while the song was being performed.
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
fn songs_are_complete_and_well_formed() {
    for m in MOODS {
        let s = song(m);
        for k in 0..2 {
            assert_eq!(notes(s.melody[k]).1, s.chords[k].len() * s.bar, "{m:?} section {k}");
            for (i, bar) in s.melody[k].split('|').enumerate() { assert_eq!(notes(bar.trim_start_matches('-')).1 + bar.len() - bar.trim_start_matches('-').len(), s.bar, "{m:?} section {k} bar {i}") }
        }
        assert_eq!((s.arp.len(), s.drums.len()), (s.bar, s.bar), "{m:?}");
        let x = perform(m, m as usize * 3);
        let secs = x.len() / 2 / RATE;
        assert!((45..160).contains(&secs), "{m:?} lasts {secs} s");
        let rms = (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt();
        assert!((0.09..0.15).contains(&rms), "{m:?} loudness {rms}");
        assert!((x[0] - x[x.len() - 2]).abs() < 0.2, "{m:?} clicks when it loops");
    }
    for (mode, _) in MODES { assert!(mode.windows(2).all(|w| w[0] <= w[1]) && mode[6] < 12) }
}

#[test]
fn every_part_of_the_world_has_a_song_for_every_mood() {
    let dir = crate::art::asset_dir().join("music");
    for (civ, m) in (0..CIVS.len()).flat_map(|c| MOODS.map(|m| (c, m))) { assert!(dir.join(name(m, civ) + ".mp3").exists(), "{}", name(m, civ)) }
    let (x, rate) = decode(&dir.join("menu.mp3")).unwrap();
    let secs = x.len() / 2 / rate;
    let out = master((x, rate));
    assert!(out.len() / 2 / (2 * RATE) >= secs - 8);
    let rms = (out.iter().map(|v| v * v).sum::<f32>() / out.len() as f32).sqrt();
    assert!((0.09..0.15).contains(&rms), "{rms}");
}

/// A tone keeps its pitch and strength when its rate is changed.
#[test]
fn a_tone_survives_the_change_of_rate() {
    let tone = |rate: usize| (0..rate).flat_map(|i| [(i as f32 / rate as f32 * 1000.0 * 2.0 * PI).sin() * 0.2; 2]).collect::<Vec<f32>>();
    let (x, y) = (master((tone(48000), 48000)), master((tone(2 * RATE), 2 * RATE)));
    assert!((x.len() as i64 - y.len() as i64).abs() < 20);
    let crossings = |x: &[f32]| x.chunks_exact(2).zip(x[2..].chunks_exact(2)).filter(|(a, b)| a[0] < 0.0 && b[0] >= 0.0).count() as i64;
    assert!((crossings(&x) - crossings(&y)).abs() <= 1 && (crossings(&x) - 1000).abs() <= 2);
}
