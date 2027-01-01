//! Learn to play: the guided first match and the challenges, and the offer of it at the first start.
use crate::{art::*, guide, menu::Go, ui::*, Config};
use macroquad::prelude::*;

/// A tick, which says done without relying on its color.
pub fn tick(art: &mut Art, at: Vec2, size: f32, c: Color) {
    let (a, b, d) = (at + vec2(0.0, size * 0.55), at + vec2(size * 0.38, size * 0.9), at + vec2(size, size * 0.1));
    for (w, c) in [(size * 0.3, BLACK), (size * 0.17, c)] { art.line(a, b, w, c); art.line(b, d, w, c) }
}

pub fn draw(ui: &mut Ui, art: &mut Art, r: Rect, cfg: &Config) -> Go {
    let s = ui.s;
    let (x, w) = (r.x + 24.0 * s, 300.0 * s);
    art.text("Learn to play", x, r.y + 40.0 * s, 26.0 * s, GOLD_C, true);
    art.text("Your first match", x, r.y + 84.0 * s, 20.0 * s, GOLD_C, true);
    let mut y = r.y + 108.0 * s;
    for l in wrap(art, "A real match against an easy opponent, with a guide that shows each step and waits until it is done.", 16.0 * s, w) { art.text(&l, x, y, 16.0 * s, INK, false); y += 20.0 * s }
    for (i, t) in guide::titles().enumerate() { y += 21.0 * s; art.text(&format!("{}. {t}", i + 1), x + 6.0 * s, y, 15.0 * s, DIM, false); }
    y += 18.0 * s;
    if ui.toggle(art, Rect::new(x, y, w, 42.0 * s), if cfg.guided { "Play it again" } else { "Start the guided match" }, true, !cfg.guided) { return Go::Guide }
    if cfg.guided { tick(art, vec2(x + 2.0 * s, y + 54.0 * s), 15.0 * s, GOOD); art.text("You have been through it", x + 26.0 * s, y + 67.0 * s, 15.0 * s, GOOD, false); }
    let left = r.x + 360.0 * s;
    if let Some(i) = crate::trials::list(ui, art, Rect::new(left, r.y, r.x + r.w - 24.0 * s - left, r.h), cfg) { return Go::Trial(i) }
    Go::Stay
}

/// Once, at the first start.
pub fn offer(ui: &mut Ui, art: &mut Art, cfg: &mut Config) -> Go {
    let s = ui.s;
    let (w, h) = (560.0 * s, 226.0 * s);
    let r = Rect::new((screen_width() - w) / 2.0, 220.0 * s, w, h);
    ui.panel(art, r);
    art.text("Welcome", r.x + 24.0 * s, r.y + 46.0 * s, 30.0 * s, GOLD_C, true);
    for (i, l) in wrap(art, "Is this your first time here? A guide can take you through your first match, step by step. You can stop it at any moment, and you find it later under Learn to play.", 18.0 * s, w - 48.0 * s).iter().enumerate() { art.text(l, r.x + 24.0 * s, r.y + (80.0 + 23.0 * i as f32) * s, 18.0 * s, INK, false); }
    let b = |i: f32| Rect::new(r.x + (24.0 + 260.0 * i) * s, r.y + h - 62.0 * s, 252.0 * s, 42.0 * s);
    let (yes, no) = (ui.toggle(art, b(0.0), "Show me how to play", true, true), ui.button(art, b(1.0), "I know my way", true));
    if yes || no { cfg.offered = true; cfg.save() }
    if yes { Go::Guide } else { Go::Stay }
}
