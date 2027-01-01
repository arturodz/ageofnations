//! What players tell each other during a match: chat and signals on the map. Neither touches the simulation.
use crate::{art::*, game::*, hud::clock, keys, sound::*, ui::*, Config};
use macroquad::prelude::*;
use net::{Client, LobbyReq, Talk, MAX_CHAT};

/// Focus number of the text field.
const FIELD: u32 = 50;
/// How long a signal shows, in seconds.
const SHOWN: f64 = 6.0;

#[derive(Default)]
pub struct Chatter {
    /// Newest line taken from the server.
    heard: u32,
    lines: Vec<(String, Color)>,
    draft: String,
    allies: bool,
    /// One bit per player.
    muted: u8,
    error: String,
    pub out: Vec<LobbyReq>,
    signals: Vec<(f64, Vec2, Color)>,
    /// Waiting for a click that places a signal.
    pub aiming: bool,
    /// Who wants a rematch, one bit per player.
    again: u8,
}

impl Game {
    /// Exchanges chat and signals with the server.
    pub fn listen(&mut self, link: &mut Client, audio: &mut Audio) {
        for r in self.talk.out.drain(..) { link.ask(r) }
        if link.error != self.talk.error {
            self.talk.error = link.error.clone();
            if !link.error.is_empty() { self.say(link.error.clone(), BAD) }
        }
        let Some(room) = &link.room else { return };
        (self.pause, self.pauses) = (room.pause.filter(|p| p.seat != net::START), room.pauses);
        for (i, s) in room.seats.iter().enumerate().take(8) {
            if s.again && self.talk.again >> i & 1 == 0 && i != self.me as usize && !self.viewer() { self.hide_end = false; self.say(format!("{} wants a rematch", s.name), GOLD_C); audio.play(Sfx::Click, 0.6) }
            self.talk.again = self.talk.again & !(1 << i) | (s.again as u8) << i;
        }
        for l in room.chat.iter().filter(|l| l.n > self.talk.heard).cloned().collect::<Vec<_>>() {
            self.talk.heard = l.n;
            if l.seat as usize >= self.w.players.len() || self.talk.muted >> l.seat & 1 == 1 { continue }
            let (who, c) = (self.called(l.seat), TEAM[l.seat as usize % 8]);
            match l.what {
                Talk::Text(t) => {
                    let s = crate::lang::raw(&format!("{}{who}: {}", if l.allies { crate::lang::tr("[Allies] ") } else { "".into() }, net::clean(&t, MAX_CHAT)));
                    self.talk.lines.push((format!("{}  {s}", clock(self.w.tick)), c));
                    if self.talk.lines.len() > 100 { self.talk.lines.remove(0); }
                    self.say(s, c);
                    if l.seat != self.me { audio.play(Sfx::Click, 0.6) }
                }
                Talk::Signal(x, y) => self.flash(l.seat, vec2(x as f32 + 0.5, y as f32 + 0.5), audio),
            }
        }
    }

    /// Points allies to a place, given in tiles.
    pub fn signal(&mut self, at: Vec2, audio: &mut Audio) {
        self.talk.aiming = false;
        match self.link {
            Link::Net { .. } => self.talk.out.push(LobbyReq::Signal { x: at.x as u16, y: at.y as u16 }),
            Link::Local { .. } => self.flash(self.me, at, audio),
        }
    }
    fn flash(&mut self, from: u8, at: Vec2, audio: &mut Audio) {
        let n = self.w.map.n as f32;
        if at.max_element() >= n { return }
        self.talk.signals.push((self.view.time, at, TEAM[from as usize % 8]));
        audio.play(Sfx::Horn, 0.6);
        // The key for the last alert leads here; the shift in time keeps the red ring of an attack away.
        self.alarm = Some((self.view.time - 5.0, at.x, at.y));
        if from != self.me { self.say(format!("{} signals a place", self.name(from)), TEAM[from as usize % 8]) }
    }
    /// When, where and in which colour signals are showing.
    pub fn signals(&self) -> Vec<(f64, Vec2, Color)> { self.talk.signals.iter().copied().filter(|s| self.view.time - s.0 < SHOWN).collect() }
}

pub fn open(g: &mut Game, ui: &mut Ui, allies: bool) {
    g.talk.allies = allies;
    ui.focus = FIELD;
    // The letters of shortcuts pressed so far are still waiting to be read.
    while get_char_pressed().is_some() {}
}

/// The line being written, with what was said before and whom to mute. `bottom` is where the command panels begin.
pub fn panel(g: &mut Game, ui: &mut Ui, art: &mut Art, cfg: &Config, bottom: f32) {
    if g.menu { if ui.focus == FIELD { ui.focus = 0 } return }
    if ui.focus != FIELD {
        if ui.focus == 0 && matches!(g.link, Link::Net { .. }) && !g.viewer() {
            if keys::pressed(cfg, "chat") { open(g, ui, false) } else if keys::pressed(cfg, "chat_allies") { open(g, ui, true) }
        }
        return;
    }
    let s = ui.s;
    let others: Vec<u8> = (0..g.w.players.len() as u8).filter(|&p| p != g.me && g.w.players[p as usize].ai.is_none()).collect();
    let mute_h = others.len().div_ceil(4) as f32 * 30.0 * s;
    let (w, h) = (600.0 * s, 262.0 * s + mute_h);
    let r = Rect::new(8.0 * s, bottom - h - 6.0 * s, w, h);
    art.layer();
    ui.panel(art, r);
    let size = 16.0 * s;
    let lines: Vec<(String, Color)> = g.talk.lines.iter().rev().take(10).rev().flat_map(|(t, c)| wrap(art, t, size, w - 28.0 * s).into_iter().map(|l| (l, *c)).collect::<Vec<_>>()).collect();
    if lines.is_empty() { art.text("Nobody has said anything yet", r.x + 14.0 * s, r.y + 26.0 * s, size, DIM, false); }
    for (i, (t, c)) in lines.iter().skip(lines.len().saturating_sub(10)).enumerate() { art.text(t, r.x + 14.0 * s, r.y + (26.0 + 20.0 * i as f32) * s, size, *c, false); }
    for (i, p) in others.into_iter().enumerate() {
        let b = Rect::new(r.x + (12.0 + 145.0 * (i % 4) as f32) * s, r.y + (218.0 + 30.0 * (i / 4) as f32) * s, 140.0 * s, 26.0 * s);
        let muted = g.talk.muted >> p & 1 == 1;
        if ui.toggle(art, b, &format!("{} {}", if muted { "Muted:" } else { "Mute" }, g.name(p)), true, muted) { g.talk.muted ^= 1 << p }
        ui.hint(b, [("Hides this player's messages and signals from you".to_string(), INK)]);
    }
    let y = r.y + h - 42.0 * s;
    let b = Rect::new(r.x + 12.0 * s, y, 118.0 * s, 32.0 * s);
    if ui.toggle(art, b, if g.talk.allies { "To allies" } else { "To everyone" }, true, g.talk.allies) || is_key_pressed(KeyCode::Tab) { g.talk.allies = !g.talk.allies }
    ui.hint(b, [("Who can read this  (Tab)".to_string(), GOLD_C)]);
    let sent = ui.field(art, Rect::new(b.x + b.w + 8.0 * s, y, w - b.w - 32.0 * s, b.h), FIELD, &mut g.talk.draft, MAX_CHAT);
    if sent {
        let text = std::mem::take(&mut g.talk.draft);
        if !text.trim().is_empty() { g.talk.out.push(LobbyReq::Chat { text, allies: g.talk.allies }) }
    }
    if sent || is_key_pressed(KeyCode::Escape) { ui.focus = 0 }
    art.layer();
}

/// Fills the panel for a picture of it.
pub fn example(g: &mut Game, ui: &mut Ui) {
    for (p, t) in [(0, "Hello everyone, good luck"), (1, "[Allies] I am going for knights, can you send me some food before the castle is done? Otherwise we will lose the northern gold as well"), (2, "gg")] {
        g.talk.lines.push((format!("3:0{p}  {}: {t}", g.name(p)), TEAM[p as usize]));
        g.say(format!("{}: {t}", g.name(p)), TEAM[p as usize]);
    }
    let at = vec2(g.view.cam.x + 6.0, g.view.cam.y);
    g.talk.signals.push((g.view.time, at, TEAM[1]));
    ui.focus = FIELD;
    g.talk.draft = "On my way".into();
}
