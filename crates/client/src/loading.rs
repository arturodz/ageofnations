//! What is shown between the menu and the match: who plays against whom, how good their connections are, and what one's
//! own people can do. Also covers catching up with a match that went on without us.
use crate::{art::*, game::{Game, Link}, scenes::Scenes, ui::*, view::portrait, Config};
use macroquad::prelude::*;
use net::{Client, START};
use sim::CIVS;

/// Ticks behind from which it is better to wait here than to watch the match race.
const FAR: u32 = 600;
/// How long a match on this machine shows the screen; a click or key goes on at once.
const LOOK: f64 = 4.0;

pub struct Loading { since: f64, drawn: u8, most: u32 }

impl Loading {
    pub fn new() -> Loading { Loading { since: get_time(), drawn: 0, most: 1 } }

    /// Draws the screen, loads what the match needs, and says whether to stay on it.
    pub fn draw(&mut self, g: &mut Game, ui: &mut Ui, art: &mut Art, scenes: &mut Scenes, cfg: &Config, net: Option<&Client>) -> bool {
        g.heed(cfg);
        // Loading stops the picture, so it is put on the window first.
        if self.drawn == 2 { art.equip(g.w.players.iter().map(|p| p.civ), &g.w.fauna.kinds()) }
        self.drawn = self.drawn.saturating_add(1);
        let (sw, sh) = (screen_width(), screen_height());
        let old = ui.s;
        ui.s = ui.s.min(sw / 1080.0).min(sh / 740.0);
        let s = ui.s;
        scenes.draw(Some(art), cfg.drift, 0.30, 0.10);
        let room = net.and_then(|n| n.room.as_ref());
        let start = room.and_then(|r| r.pause).filter(|p| p.seat == START);
        self.most = self.most.max(g.behind);

        let np = g.w.players.len();
        let mut teams: Vec<u8> = g.w.players.iter().map(|p| p.team).collect();
        teams.sort_unstable();
        teams.dedup();
        // Everybody for himself needs no headings.
        let headed = teams.len() < np;
        let row = 46.0 * s;
        let tall = row * np as f32 + if headed { 34.0 * s * teams.len() as f32 } else { 0.0 };
        let w = 620.0 * s;
        let (x, h) = ((sw - w) / 2.0, tall + 278.0 * s);
        let r = Rect::new(x, ((sh - h) / 2.0).max(8.0 * s), w, h);
        ui.panel(art, r);
        let centre = |art: &mut Art, t: &str, y: f32, size: f32, c: Color, title: bool| { let tw = art.width(t, size, title); let (tw, size) = if tw > w - 24.0 * s { (w - 24.0 * s, size * (w - 24.0 * s) / tw) } else { (tw, size) }; art.text(t, r.x + (w - tw) / 2.0, y, size, c, title); };
        centre(art, g.setup.map.name(), r.y + 48.0 * s, 36.0 * s, GOLD_C, true);
        centre(art, g.setup.map.about(), r.y + 74.0 * s, 16.0 * s, DIM, false);
        centre(art, &format!("{np} players, up to {} people each. Victory: {}. Start: {}", g.setup.pop, g.setup.rules.victory.name(), g.setup.rules.start.name()), r.y + 94.0 * s, 16.0 * s, DIM, false);
        let mut y = r.y + 112.0 * s;
        for t in teams {
            if headed {
                art.text(&if t == g.mine().team { "Your team".to_string() } else { format!("Team {}", t + 1) }, r.x + 28.0 * s, y + 24.0 * s, 18.0 * s, GOLD_C, true);
                y += 34.0 * s;
            }
            for i in (0..np).filter(|&i| g.w.players[i].team == t) {
                let (civ, ai) = (g.w.players[i].civ, g.w.players[i].ai.is_some());
                let b = Rect::new(r.x + 20.0 * s, y, w - 40.0 * s, row - 4.0 * s);
                art.rect(b.x, b.y, b.w, b.h, if i == g.me as usize { Color::new(0.33, 0.25, 0.10, 0.75) } else { Color::new(1.0, 1.0, 1.0, 0.045) });
                art.rect(b.x + 10.0 * s, b.y + 13.0 * s, 16.0 * s, 16.0 * s, TEAM[i % 8]);
                let k = CIVS[civ].unique;
                art.icon(portrait(art, sheet(k), k), Rect::new(b.x + 34.0 * s, b.y + 1.0 * s, 40.0 * s, 40.0 * s), TEAM[i % 8], 1.0);
                let name = g.name(i as u8);
                let size = (19.0 * s).min(19.0 * s * 210.0 * s / art.width(&name, 19.0 * s, false).max(1.0));
                art.text(&name, b.x + 84.0 * s, b.y + 27.0 * s, size, INK, false);
                art.text(CIVS[civ].name, b.x + 310.0 * s, b.y + 27.0 * s, 18.0 * s, GOLD_C, false);
                let right = b.x + b.w - 14.0 * s;
                match room.and_then(|r| r.seats.get(i)) {
                    Some(seat) if !ai => ping(ui, art, vec2(right, b.y + 27.0 * s), seat.ping, seat.online),
                    _ => { let t = if ai { "Computer" } else { "Ready" }; let tw = art.width(t, 16.0 * s, false); art.text(t, right - tw, b.y + 27.0 * s, 16.0 * s, DIM, false); }
                }
                y += row;
            }
        }
        let mine = &CIVS[g.mine().civ];
        y += 26.0 * s;
        if !g.viewer() { for l in wrap(art, &format!("{}: {}", mine.name, mine.play), 17.0 * s, w - 56.0 * s) { centre(art, &l, y, 17.0 * s, INK, false); y += 21.0 * s } }

        // How far it is, on a line along the foot of the panel.
        let lost = net.is_some_and(|n| !n.connected());
        let past = get_time() - self.since;
        let (text, done) = if lost { ("Connection lost. Reconnecting...".to_string(), 0.0) }
            else if let Some(p) = start { (format!("The match begins for everybody in {}", p.left.max(1)), 1.0 - (p.left as f32 / 6.0).min(1.0)) }
            else if g.behind > 20 { (format!("Catching up with the match: {} to go", crate::hud::clock(g.behind)), 1.0 - g.behind as f32 / self.most as f32) }
            else if net.is_some() { ("Waiting for the server...".to_string(), 0.0) }
            else { ("Click or press a key to begin".to_string(), (past / LOOK).min(1.0) as f32) };
        let foot = r.y + r.h;
        centre(art, &text, foot - 48.0 * s, 19.0 * s, if lost { BAD } else { GOLD_C }, false);
        let bar = Rect::new(r.x + 28.0 * s, foot - 30.0 * s, w - 56.0 * s, 6.0 * s);
        art.rect(bar.x, bar.y, bar.w, bar.h, Color::new(0.0, 0.0, 0.0, 0.7));
        art.rect(bar.x, bar.y, bar.w * done, bar.h, GOLD_C);
        if net.is_some() && ui.button(art, Rect::new(20.0 * s, sh - 58.0 * s, 130.0 * s, 38.0 * s), "Leave", true) { g.leave = true }
        ui.s = old;

        let ready = self.drawn > 3;
        match g.link {
            Link::Net { .. } => !ready || lost || start.is_some() || g.w.tick == 0 || g.behind > 40,
            _ => !(ready && (past > LOOK || ui.click || get_last_key_pressed().is_some())),
        }
    }
    /// Whether a match has fallen so far behind that this screen should come back.
    pub fn needed(g: &Game) -> bool { matches!(g.link, Link::Net { .. }) && g.behind > FAR }
}
