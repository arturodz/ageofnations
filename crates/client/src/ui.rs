//! Immediate-mode widgets.
use crate::lang::{raw, tr};
use crate::art::*;
use macroquad::prelude::*;

pub const INK: Color = Color::new(0.93, 0.89, 0.80, 1.0);
pub const DIM: Color = Color::new(0.66, 0.62, 0.54, 1.0);
pub const SILVER_C: Color = Color::new(0.82, 0.85, 0.90, 1.0);
pub const GOLD_C: Color = Color::new(0.93, 0.76, 0.38, 1.0);
pub const BAD: Color = Color::new(1.0, 0.42, 0.34, 1.0);
pub const GOOD: Color = Color::new(0.50, 0.88, 0.45, 1.0);
const PANEL: Color = Color::new(0.085, 0.075, 0.065, 0.93);
const EDGE: Color = Color::new(0.50, 0.39, 0.21, 1.0);

pub struct Ui {
    pub mouse: Vec2,
    pub click: bool,
    /// Pixels per design unit.
    pub s: f32,
    pub user_scale: f32,
    hot: Vec<Rect>,
    old_hot: Vec<Rect>,
    pub tip: Vec<(String, Color)>,
    pub focus: u32,
    pub clicked_something: bool,
    /// Where the slider being dragged lies.
    slide: Option<(f32, f32)>,
}

/// The nearest whole number of steps, without the crumbs of adding up fractions.
fn snap(v: f32, step: f32) -> f32 { let n = (1.0 / step).round(); (v * n).round() / n }

/// A player's connection, ending at `at` on the baseline: bars for a glance, milliseconds for those who want to know.
pub fn ping(ui: &Ui, art: &mut Art, at: Vec2, ms: u16, online: bool) {
    let s = ui.s;
    let (text, bars, c) = match ms { _ if !online => ("away".to_string(), 0, BAD), 0 => ("...".to_string(), 0, DIM), 1..=89 => (format!("{ms} ms"), 3, GOOD), 90..=199 => (format!("{ms} ms"), 2, GOLD_C), _ => (format!("{ms} ms"), 1, BAD) };
    for i in 0..3 {
        let h = (5.0 + 4.0 * i as f32) * s;
        art.rect(at.x + (-14.0 + 5.0 * i as f32) * s, at.y - h, 3.5 * s, h, if i < bars { c } else { Color::new(0.35, 0.32, 0.28, 1.0) });
    }
    let w = art.width(&text, 14.0 * s, false);
    art.text(&text, at.x - 19.0 * s - w, at.y, 14.0 * s, c, false);
}

#[test]
fn sliders_stop_at_whole_steps() {
    assert_eq!((snap(0.8499, 0.05), snap(0.774, 0.05), snap(2.5, 0.05)), (0.85, 0.75, 2.5));
}

/// Splits text into lines no wider than `width`, inside a word where nothing else helps.
pub fn wrap(art: &Art, text: &str, size: f32, width: f32) -> Vec<String> {
    let mut lines = vec![String::new()];
    let wide = |t: &str| art.width(&raw(t), size, false);
    for word in tr(text).split(' ') {
        let cur = lines.last_mut().unwrap();
        if !cur.is_empty() && wide(&format!("{cur} {word}")) > width { lines.push(String::new()) }
        let cur = lines.last_mut().unwrap();
        if !cur.is_empty() { cur.push(' ') }
        cur.push_str(word);
        while wide(lines.last().unwrap()) > width {
            let (cur, mut rest) = (lines.last_mut().unwrap(), vec![]);
            while cur.chars().count() > 1 && wide(cur) > width { rest.extend(cur.pop()) }
            if rest.is_empty() { break }
            lines.push(rest.into_iter().rev().collect());
        }
    }
    lines.iter().map(|l| raw(l)).collect()
}

impl Ui {
    pub fn new(user_scale: f32) -> Ui {
        Ui { mouse: Vec2::ZERO, click: false, s: 1.0, user_scale, hot: vec![], old_hot: vec![], tip: vec![], focus: 0, clicked_something: false, slide: None }
    }
    pub fn begin(&mut self) {
        self.mouse = mouse_position().into();
        self.click = is_mouse_button_pressed(MouseButton::Left);
        self.s = (screen_height() / 800.0).min(screen_width() / 1280.0).clamp(0.72, 2.2) * self.user_scale;
        self.old_hot = std::mem::take(&mut self.hot);
        self.tip.clear();
        self.clicked_something = false;
        if !is_mouse_button_down(MouseButton::Left) { self.slide = None }
    }
    /// Whether the cursor is over an interface panel, judged by last frame's layout.
    pub fn covered(&self) -> bool { self.old_hot.iter().any(|r| r.contains(self.mouse)) }
    pub fn block(&mut self, r: Rect) { self.hot.push(r) }

    pub fn panel(&mut self, art: &mut Art, r: Rect) {
        self.hot.push(r);
        art.rect(r.x, r.y, r.w, r.h, PANEL);
        art.frame_rect(r, 2.0 * self.s.max(0.5), EDGE);
        art.frame_rect(Rect::new(r.x + 3.0 * self.s, r.y + 3.0 * self.s, r.w - 6.0 * self.s, r.h - 6.0 * self.s), 1.0, Color { a: 0.35, ..EDGE });
    }

    pub fn over(&self, r: Rect) -> bool { r.contains(self.mouse) }

    fn face(&mut self, art: &mut Art, r: Rect, on: bool, lit: bool) -> bool {
        let over = self.over(r);
        let c = if !on { Color::new(0.13, 0.12, 0.11, 0.95) } else if over { Color::new(0.38, 0.29, 0.16, 1.0) } else if lit { Color::new(0.33, 0.25, 0.10, 1.0) } else { Color::new(0.21, 0.175, 0.13, 1.0) };
        art.rect(r.x, r.y, r.w, r.h, c);
        art.frame_rect(r, (1.5 * self.s).max(1.0), if lit { GOLD_C } else { Color { a: if on { 1.0 } else { 0.4 }, ..EDGE } });
        let hit = on && over && self.click;
        if hit { self.clicked_something = true; self.click = false }
        hit
    }

    pub fn button(&mut self, art: &mut Art, r: Rect, label: &str, on: bool) -> bool { self.toggle(art, r, label, on, false) }
    pub fn toggle(&mut self, art: &mut Art, r: Rect, label: &str, on: bool, lit: bool) -> bool {
        let hit = self.face(art, r, on, lit);
        let mut size = (r.h * 0.52).min(22.0 * self.s);
        let mut w = art.width(label, size, false);
        if w > r.w - 8.0 { size *= (r.w - 8.0) / w; w = art.width(label, size, false) }
        art.text(label, r.x + (r.w - w) / 2.0, r.y + r.h / 2.0 + size * 0.32, size, if on { INK } else { DIM }, false);
        hit
    }

    pub fn icon(&mut self, art: &mut Art, r: Rect, spr: Spr, team: Color, on: bool, lit: bool) -> bool {
        let hit = self.face(art, r, on, lit);
        let m = r.w * 0.07;
        art.icon(spr, Rect::new(r.x + m, r.y + m, r.w - 2.0 * m, r.h - 2.0 * m), Color { a: if on { 1.0 } else { 0.45 }, ..team }, if on { 1.0 } else { 0.6 });
        hit
    }

    pub fn dragging(&self) -> bool { self.slide.is_some() }
    /// Moves `v` in steps between `low` and `high`, by a click or by dragging. Tells whether it changed.
    pub fn slider(&mut self, art: &mut Art, r: Rect, v: &mut f32, low: f32, high: f32, step: f32) -> bool {
        let (s, over) = (self.s, self.over(r));
        let track = Rect::new(r.x + 9.0 * s, r.y + r.h / 2.0 - 3.0 * s, r.w - 18.0 * s, 6.0 * s);
        let mut on = self.slide == Some((r.x, r.y));
        if over && self.click { (self.slide, self.click, self.clicked_something, on) = (Some((r.x, r.y)), false, true, true) }
        let old = *v;
        if on { *v = snap(low + (high - low) * ((self.mouse.x - track.x) / track.w).clamp(0.0, 1.0), step) }
        let k = ((*v - low) / (high - low)).clamp(0.0, 1.0);
        art.rect(track.x, track.y, track.w, track.h, Color::new(0.05, 0.045, 0.04, 1.0));
        art.rect(track.x, track.y, track.w * k, track.h, Color::new(0.62, 0.48, 0.22, 1.0));
        art.frame_rect(track, 1.0, EDGE);
        let knob = Rect::new(track.x + track.w * k - 7.0 * s, r.y + r.h / 2.0 - 12.0 * s, 14.0 * s, 24.0 * s);
        art.rect(knob.x, knob.y, knob.w, knob.h, if on || over { GOLD_C } else { Color::new(0.72, 0.58, 0.30, 1.0) });
        art.frame_rect(knob, 1.0, Color::new(0.12, 0.09, 0.05, 1.0));
        *v != old
    }

    /// Text entry. `id` tells fields apart.
    pub fn field(&mut self, art: &mut Art, r: Rect, id: u32, text: &mut String, max: usize) -> bool { self.entry(art, r, id, text, max, false) }
    /// With `hide`, for passwords, only dots are seen.
    pub fn entry(&mut self, art: &mut Art, r: Rect, id: u32, text: &mut String, max: usize, hide: bool) -> bool {
        if self.click { if self.over(r) { self.focus = id; while get_char_pressed().is_some() {} } else if self.focus == id { self.focus = 0 } }
        let on = self.focus == id;
        let mut entered = false;
        if on {
            let mut add = |c: char| if !c.is_control() && (c as u32) < 0x250 && text.chars().count() < max { text.push(c) };
            let command = crate::keys::ctrl() && !is_key_down(KeyCode::RightAlt);
            while let Some(c) = get_char_pressed() { if !command { add(c) } }
            if command && is_key_pressed(KeyCode::V) { macroquad::miniquad::window::clipboard_get().unwrap_or_default().trim().chars().for_each(add) }
            if is_key_pressed(KeyCode::Backspace) { text.pop(); }
            if is_key_pressed(KeyCode::Enter) { entered = true }
        }
        art.rect(r.x, r.y, r.w, r.h, Color::new(0.05, 0.045, 0.04, 1.0));
        art.frame_rect(r, 1.5, if on { GOLD_C } else { EDGE });
        let size = (r.h * 0.5).min(20.0 * self.s);
        let blink = on && get_time().fract() < 0.55;
        // The end of a long text is where the writing goes on.
        let dots = if hide { "*".repeat(text.chars().count()) } else { String::new() };
        let mut seen = if hide { dots.as_str() } else { text.as_str() };
        while art.width(&raw(seen), size, false) > r.w - 20.0 * self.s { let mut c = seen.chars(); c.next(); seen = c.as_str() }
        art.text(&raw(&format!("{seen}{}", if blink { "|" } else { "" })), r.x + 8.0 * self.s, r.y + r.h / 2.0 + size * 0.32, size, INK, false);
        entered
    }

    pub fn hint(&mut self, r: Rect, lines: impl IntoIterator<Item = (String, Color)>) {
        if self.over(r) { self.tip = lines.into_iter().collect() }
    }

    pub fn draw_tip(&mut self, art: &mut Art) {
        if self.tip.is_empty() { return }
        let size = 16.0 * self.s;
        // Wrap long lines.
        let mut lines: Vec<(String, Color)> = vec![];
        for (t, c) in &self.tip {
            let mut cur = String::new();
            for word in tr(t).split(' ') {
                if !cur.is_empty() && art.width(&raw(&format!("{cur} {word}")), size, false) > 330.0 * self.s { lines.push((raw(&std::mem::take(&mut cur)), *c)) }
                if !cur.is_empty() { cur.push(' ') }
                cur.push_str(word);
            }
            lines.push((raw(&cur), *c));
        }
        let w = lines.iter().enumerate().map(|(i, l)| art.width(&l.0, size, i == 0)).fold(0.0, f32::max) + 20.0 * self.s;
        let h = lines.len() as f32 * size * 1.22 + 14.0 * self.s;
        let x = (self.mouse.x + 14.0).min(screen_width() - w - 4.0).max(4.0);
        let y = if self.mouse.y - h - 10.0 > 0.0 { self.mouse.y - h - 10.0 } else { (self.mouse.y + 24.0).min(screen_height() - h) };
        art.layer();
        art.rect(x, y, w, h, Color::new(0.06, 0.05, 0.045, 0.97));
        art.frame_rect(Rect::new(x, y, w, h), 1.5, EDGE);
        for (i, (t, c)) in lines.iter().enumerate() { art.text(t, x + 10.0 * self.s, y + 6.0 * self.s + (i as f32 + 0.85) * size * 1.22, size, *c, i == 0); }
        art.layer();
    }
}
