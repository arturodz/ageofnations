//! The window for choosing a map: a small picture of each, drawn by the same code that will make the real one.
use crate::{art::*, ui::*, view::charted};
use macroquad::prelude::*;
use sim::{MapKind, Size, MAP_KINDS, SIZES};
use std::thread::JoinHandle;

pub enum Chosen { No, Cancel, Map(MapKind, Size) }

/// Pictures across in the texture.
const SHEET: usize = 8;

pub struct Chooser { map: MapKind, size: Size, players: usize, coming: Option<JoinHandle<Image>>, sheet: Option<Texture2D>, top: usize }

/// All maps side by side, as this many players may find them.
fn survey(players: usize) -> Image {
    let n = Size::Standard.tiles(players) as usize;
    let mut img = Image::gen_image_color((n * SHEET) as u16, (n * MAP_KINDS.len().div_ceil(SHEET)) as u16, BLACK);
    let across = img.width as usize;
    let px = img.get_image_data_mut();
    for (i, k) in MAP_KINDS.into_iter().enumerate() {
        let (m, _) = sim::generate(k, Size::Standard, players, 1);
        for t in 0..n * n {
            let c = charted(&m, t);
            // Hills catch the light, as they do in the game.
            let h = m.high(t) as u32;
            px[(i / SHEET * n + t / n) * across + i % SHEET * n + t % n] = [0, 1, 2, 3].map(|j| if j < 3 { (c[j] as u32 * (100 + h) / 100).min(255) as u8 } else { 255 });
        }
    }
    img
}

impl Chooser {
    pub fn new(map: MapKind, size: Size, players: usize) -> Chooser {
        let players = players.clamp(2, 8);
        Chooser { map, size, players, coming: Some(std::thread::spawn(move || survey(players))), sheet: None, top: map as usize / 4 }
    }

    /// Whether the pictures are there: they come from a thread of their own.
    pub fn ready(&self) -> bool { self.coming.is_none() }

    /// The map lying like the ground in a match, north up, in a box twice as wide as high.
    fn picture(&self, art: &mut Art, map: MapKind, r: Rect) {
        let mid = vec2(r.x + r.w / 2.0, r.y + r.h / 2.0);
        let to = [vec2(mid.x, r.y), vec2(r.x + r.w, mid.y), vec2(mid.x, r.y + r.h), vec2(r.x, mid.y)];
        let Some(t) = &self.sheet else { art.poly(to, Color::new(0.10, 0.09, 0.08, 1.0)); return };
        let (i, rows) = (map as usize, MAP_KINDS.len().div_ceil(SHEET));
        let (u, v, w, h) = ((i % SHEET) as f32 / SHEET as f32, (i / SHEET) as f32 / rows as f32, 1.0 / SHEET as f32, 1.0 / rows as f32);
        art.flush();
        let at = |p: Vec2, a: f32, b: f32| Vertex::new(p.x, p.y, 0.0, u + a * w, v + b * h, WHITE);
        draw_mesh(&Mesh { vertices: vec![at(to[0], 0.0, 0.0), at(to[1], 1.0, 0.0), at(to[2], 1.0, 1.0), at(to[3], 0.0, 1.0)], indices: vec![0, 1, 2, 0, 2, 3], texture: Some(t.weak_clone()) });
    }

    pub fn draw(&mut self, ui: &mut Ui, art: &mut Art) -> Chosen {
        if self.coming.as_ref().is_some_and(|c| c.is_finished()) { if let Ok(img) = self.coming.take().unwrap().join() { self.sheet = Some(smooth(&img)) } }
        let (sw, sh, s) = (screen_width(), screen_height(), ui.s);
        // Large pictures in four columns that scroll, more of them where there is room.
        let across = if sw > 1480.0 * s { 6 } else { 4 };
        let list = if across == 6 { 1060.0 } else { 700.0 } * s;
        let wide = list + 360.0 * s;
        let r = Rect::new((sw - wide) / 2.0, 14.0 * s, wide, sh - 28.0 * s);
        ui.panel(art, r);
        art.text("Choose a map", r.x + 24.0 * s, r.y + 38.0 * s, 26.0 * s, GOLD_C, true);
        let mut out = Chosen::No;

        let step = [(KeyCode::Left, MAP_KINDS.len() - 1), (KeyCode::Right, 1), (KeyCode::Up, MAP_KINDS.len() - across), (KeyCode::Down, across)].into_iter().find(|k| is_key_pressed(k.0));
        let rows = MAP_KINDS.len().div_ceil(across);
        let field = Rect::new(r.x + 18.0 * s, r.y + 52.0 * s, list - 16.0 * s, r.h - 66.0 * s);
        let tw = field.w / across as f32;
        let shown = ((field.h / (tw / 2.0 + 26.0 * s)) as usize).clamp(1, rows);
        let th = field.h / shown as f32;
        let wheel = mouse_wheel().1;
        if wheel != 0.0 && ui.over(field) { self.top = if wheel > 0.0 { self.top.saturating_sub(1) } else { self.top + 1 } }
        if let Some((_, by)) = step {
            self.map = MAP_KINDS[(self.map as usize + by) % MAP_KINDS.len()];
            let row = self.map as usize / across;
            self.top = self.top.clamp((row + 1).saturating_sub(shown), row);
        }
        self.top = self.top.min(rows - shown);
        if shown < rows {
            let bar = Rect::new(field.x + field.w + 5.0 * s, field.y, 7.0 * s, field.h);
            art.rect(bar.x, bar.y, bar.w, bar.h, Color::new(0.20, 0.17, 0.13, 1.0));
            art.rect(bar.x, bar.y + bar.h * self.top as f32 / rows as f32, bar.w, bar.h * shown as f32 / rows as f32, GOLD_C);
            if is_mouse_button_down(MouseButton::Left) && ui.over(Rect { x: bar.x - 4.0 * s, w: bar.w + 8.0 * s, ..bar }) { self.top = (((ui.mouse.y - bar.y) / bar.h * rows as f32 - shown as f32 / 2.0).round().max(0.0) as usize).min(rows - shown) }
        }
        for (i, &k) in MAP_KINDS.iter().enumerate().skip(self.top * across).take(shown * across) {
            let t = Rect::new(field.x + (i % across) as f32 * tw + 2.0 * s, field.y + (i / across - self.top) as f32 * th + 2.0 * s, tw - 4.0 * s, th - 4.0 * s);
            let (on, over) = (self.map == k, ui.over(t));
            if on || over { art.rect(t.x, t.y, t.w, t.h, if on { Color::new(0.33, 0.24, 0.09, 1.0) } else { Color::new(0.20, 0.17, 0.13, 1.0) }) }
            if on { art.frame_rect(t, 1.5 * s, GOLD_C) }
            let w = (t.w - 10.0 * s).min((t.h - 28.0 * s) * 2.0);
            let (size, y) = (15.0 * s, t.y + (t.h - w / 2.0 - 24.0 * s) / 2.0);
            self.picture(art, k, Rect::new(t.x + (t.w - w) / 2.0, y, w, w / 2.0));
            let name = k.name();
            art.text(name, t.x + (t.w - art.width(name, size, false)) / 2.0, y + w / 2.0 + 19.0 * s, size, if on { GOLD_C } else { INK }, false);
            if over && ui.click { if on { out = Chosen::Map(k, self.size) } self.map = k }
        }

        // The one that is marked, large.
        let x = r.x + list + 40.0 * s;
        let w = 296.0 * s;
        self.picture(art, self.map, Rect::new(x, r.y + 58.0 * s, w, w / 2.0));
        art.text(self.map.name(), x, r.y + 240.0 * s, 26.0 * s, GOLD_C, true);
        let mut y = r.y + 266.0 * s;
        for l in wrap(art, self.map.about(), 17.0 * s, w) { art.text(&l, x, y, 17.0 * s, INK, false); y += 22.0 * s }
        let y = r.y + 352.0 * s;
        art.text("Size", x, y, 18.0 * s, GOLD_C, true);
        for (i, z) in SIZES.into_iter().enumerate() {
            if ui.toggle(art, Rect::new(x + (i % 2) as f32 * w / 2.0, y + (10.0 + 38.0 * (i / 2) as f32) * s, w / 2.0 - 6.0 * s, 34.0 * s), z.name(), true, self.size == z) { self.size = z }
        }
        let n = self.size.tiles(self.players);
        art.text(&format!("{n} by {n} tiles for {} players", self.players), x, y + 106.0 * s, 15.0 * s, DIM, false);
        let b = r.y + r.h;
        if ui.button(art, Rect::new(x, b - 98.0 * s, w - 6.0 * s, 36.0 * s), "Surprise me", true) { self.map = MAP_KINDS[(self.map as usize + 1 + net::random() as usize % (MAP_KINDS.len() - 1)) % MAP_KINDS.len()]; self.top = (self.map as usize / across).saturating_sub(shown / 2) }
        if ui.button(art, Rect::new(x, b - 54.0 * s, 100.0 * s, 38.0 * s), "Back", true) || is_key_pressed(KeyCode::Escape) { out = Chosen::Cancel }
        if ui.toggle(art, Rect::new(x + 108.0 * s, b - 54.0 * s, w - 114.0 * s, 38.0 * s), "Play here", true, true) || is_key_pressed(KeyCode::Enter) { out = Chosen::Map(self.map, self.size) }
        out
    }
}
