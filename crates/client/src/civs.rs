//! Choosing among the civilizations, and what each is about, read from the game's own tables.
use crate::{art::*, ui::*, view::portrait};
use macroquad::prelude::*;
use sim::*;

/// Stands for "any of them" where a match settles it at its start.
pub const RANDOM: u8 = u8::MAX;
pub fn draw_lot() -> u8 { (net::random() % CIVS.len() as u64) as u8 }

pub const TRAITS: [&str; 9] = ["Infantry", "Cavalry", "Archers", "Siege", "Naval", "Defence", "Economy", "Trade", "Plunder"];
pub const PERIODS: [&str; 3] = ["Early", "Middle", "Late"];
pub const PEAKS: [&str; 3] = ["Strongest early", "Strongest midway", "Strongest late"];
const INFANTRY: usize = 0; const CAVALRY: usize = 1; const ARCHERS: usize = 2; const ENGINES: usize = 3; const NAVAL: usize = 4;
const DEFENCE: usize = 5; const ECONOMY: usize = 6; const TRADE: usize = 7; const PLUNDER: usize = 8;
/// Dark behind a special unit's picture.
const BACK: Color = Color::new(0.20, 0.15, 0.20, 1.0);

/// The technologies only this people gets, the earlier age first.
pub fn special(civ: usize) -> Vec<usize> { let mut v: Vec<usize> = (0..TECHS.len()).filter(|&i| TECHS[i].civs == 1 << civ).collect(); v.sort_by_key(|&i| TECHS[i].age); v }

/// Indexes of `TRAITS`, the greatest first: what its bonuses, its special unit and its own technologies improve.
pub fn strengths(civ: usize) -> Vec<usize> {
    use Kind::*;
    let c = &CIVS[civ];
    let of_class = |m: u32| [(class::INF, INFANTRY), (class::CAV | class::MCAV | class::CAMEL, CAVALRY), (class::ARCH, ARCHERS), (class::SIEGE, ENGINES), (class::SHIP, NAVAL), (class::BLD, DEFENCE)].into_iter().filter(move |x| x.0 & m != 0).map(|x| x.1);
    let of_kind = |k: Kind| match k {
        Villager | FishingShip | TownCenter | House | Mill | LumberCamp | MiningCamp | Farm | Pasture => vec![ECONOMY],
        k if k.beast().is_some() => vec![ECONOMY],
        Market => vec![TRADE],
        Dock => vec![NAVAL],
        Barracks => vec![INFANTRY],
        ArcheryRange => vec![ARCHERS],
        Stable => vec![CAVALRY],
        SiegeWorkshop => vec![ENGINES],
        _ => of_class(BASE[k as usize].class).collect(),
    };
    let mut score = [0; TRAITS.len()];
    of_kind(c.unique).into_iter().for_each(|t| score[t] += 3);
    if c.villagers > 3 { score[ECONOMY] += 2 }
    for &(who, what, n) in c.fx.iter().map(|f| &f.1).chain(special(civ).iter().flat_map(|&i| TECHS[i].fx)) {
        // Less is better for these.
        if (n > 0) == matches!(what, What::CostPct | What::CostOf(_) | What::TimePct | What::ReloadPct | What::TechPct(_) | What::Fee) { continue }
        match who {
            Who::Kind(k) => of_kind(k).into_iter().for_each(|t| score[t] += if t == NAVAL { 2 } else { 1 }),
            _ if matches!(what, What::LootPct) => score[PLUNDER] += 3,
            Who::Class(m) if m == class::MEN => score[DEFENCE] += 2,
            Who::Class(m) | Who::Both(m, _) => of_class(m).for_each(|t| score[t] += 2),
            Who::From(b) => of_kind(b).into_iter().for_each(|t| score[t] += 2),
            Who::Paid(_) => (0..NAVAL).for_each(|t| score[t] += 1),
            Who::Player => match what {
                What::GatherPct(_) | What::FarmPct | What::CarryPct | What::FarmFood | What::BuildPct | What::FishPct | What::FarmFoodPct | What::FarmCarry | What::Terrace | What::Seam | What::Free | What::Herd => score[ECONOMY] += 2,
                What::Fee | What::Toll => score[TRADE] += 2,
                What::Ransom => score[PLUNDER] += 1,
                What::HomeHp | What::HomeAtk | What::HomeVill | What::HomeShare | What::Ambush | What::Parting | What::GuestHeal | What::GuestSpeed => score[DEFENCE] += 2,
                What::TechPct(b) => of_kind(b).into_iter().for_each(|t| score[t] += 2),
                What::Loot => score[PLUNDER] += 3,
                _ => {}
            },
        }
    }
    // Rules without an effect of their own in the tables are known by their words.
    if c.bonuses.iter().chain([&c.team]).any(|t| ["trade", "market", "tribute"].iter().any(|w| t.to_lowercase().contains(w))) { score[TRADE] += 3 }
    let mut all: Vec<usize> = (0..TRAITS.len()).filter(|&t| score[t] > 1).collect();
    all.sort_by_key(|&t| -score[t]);
    all.truncate(4);
    all
}

/// Units it never gets, then upgrades others have; its own gaps come before those it shares.
pub fn lacks(civ: usize) -> String {
    let c = &CIVS[civ];
    let gap = |i: &usize| !civ_tech(civ, *i) && TECHS[*i].civs.count_ones() > 1 && line(*i).is_none_or(|k| civ_has(civ, k));
    let techs = c.missing_tech.iter().copied().chain((0..TECHS.len()).filter(|i| !c.missing_tech.contains(i))).filter(gap);
    let mut v: Vec<&str> = c.missing.iter().map(|k| k.name()).chain(techs.map(|i| TECHS[i].name)).collect();
    let more = v.len().saturating_sub(5);
    if more > 1 { v.truncate(5) }
    if v.is_empty() { "Nothing".into() } else { v.join(", ") + &if more > 1 { format!(" and {more} more") } else { String::new() } }
}

/// What to send against a people's special unit, out of what `mine` can train, and how to fight the rest of it.
pub fn counters(civ: usize, mine: usize) -> (Vec<Kind>, Vec<String>) {
    use Kind::*;
    let (c, s) = (&CIVS[civ], &BASE[CIVS[civ].unique as usize]);
    let is = |m: u32| s.class & m != 0;
    let foes = if is(class::SHIP) { &[FireShip, Galley, DemoShip, Tower][..] } else if is(class::SIEGE) { &[Knight, Scout, Militia, Spearman, Mangonel][..] } else if is(class::ARCH) && is(class::CAV) { &[Skirmisher, Camel, Spearman, Archer][..] }
        else if is(class::ARCH) { &[Skirmisher, Knight, Mangonel, Scout][..] } else if is(class::CAMEL) { &[Spearman, Archer, Militia, Skirmisher][..] } else if is(class::CAV) { &[Spearman, Camel, Monk, Archer][..] } else { &[Archer, Knight, Mangonel, HorseArcher][..] };
    let good = |k: &Kind| civ_has(mine, *k) && (is(class::SHIP) || !s.bonus.iter().any(|b| b.1 > 0 && b.0 & BASE[*k as usize].class != 0));
    let mut say = vec![["Strongest early: wall in and hit back from the Castle Age.", "Strongest in the Castle Age: strike before it, or hold until the Imperial Age.", "Strongest late: attack before the Imperial Age."][c.peak.min(2) as usize].to_string()];
    let advice = |t: usize| Some(match t {
        DEFENCE => "Do not storm their towns: use trebuchets, or fight on other ground.",
        NAVAL => "Meet it with fire ships, or settle the war on land.",
        PLUNDER => "They live off raids: guard villagers and far camps.",
        TRADE => "Cut their trade routes.",
        ECONOMY => "Raid their villagers before they outgrow you.",
        ENGINES => "Ride at their engines before they are set up.",
        _ => return None,
    });
    say.extend(strengths(civ).into_iter().find_map(advice).map(String::from));
    if s.bonus.iter().any(|b| b.0 == class::UNIQ && b.1 > 0) { say.push(format!("Keep your own special units away from the {}.", s.name)) }
    if !civ_has(civ, Camel) && civ_has(mine, Knight) { say.push("They have no camels, so your knights are safer.".into()) }
    (foes.iter().copied().filter(good).take(3).collect(), say)
}

pub fn good_at(civ: usize) -> String { strengths(civ).into_iter().map(|t| TRAITS[t]).collect::<Vec<_>>().join(", ") }
/// The special unit and technologies, and what they do.
pub fn specials(civ: usize) -> String {
    let u = CIVS[civ].unique;
    format!("{}: {}{}", u.name(), crate::hud::counsel(u), special(civ).into_iter().map(|i| format!(" {} ({} crown): {}.", TECHS[i].name, if TECHS[i].age < 3 { "silver" } else { "gold" }, TECHS[i].desc)).collect::<String>())
        + &OWN.iter().filter(|o| o.civ == civ).map(|o| format!(" {}: {}", o.name, o.about)).collect::<String>()
}

/// Everything short about one people, as far as there is room.
pub fn card(ui: &mut Ui, art: &mut Art, r: Rect, civ: u8) {
    let s = ui.s;
    art.rect(r.x, r.y, r.w, r.h, Color::new(0.05, 0.045, 0.04, 0.9));
    let (x, w) = (r.x + 14.0 * s, r.w - 28.0 * s);
    let para = |art: &mut Art, text: &str, y: &mut f32, c: Color| for l in wrap(art, text, 15.0 * s, w) { art.text(&l, x, *y, 15.0 * s, c, false); *y += 17.5 * s };
    let Some(c) = CIVS.get(civ as usize) else {
        art.text("Random", x, r.y + 34.0 * s, 25.0 * s, GOLD_C, true);
        return para(art, &format!("Any of the {} peoples, each as likely as the others.", CIVS.len()), &mut (r.y + 60.0 * s), INK);
    };
    let civ = civ as usize;
    art.icon(portrait(art, sheet(c.unique), c.unique), Rect::new(r.x + r.w - 82.0 * s, r.y + 6.0 * s, 76.0 * s, 70.0 * s), TEAM[0], 1.0);
    art.text(c.name, x, r.y + 32.0 * s, 25.0 * s, GOLD_C, true);
    let mut y = r.y + 53.0 * s;
    for l in wrap(art, &good_at(civ), 16.0 * s, w - 72.0 * s) { art.text(&l, x, y, 16.0 * s, GOOD, false); y += 18.0 * s }
    y = y.max(r.y + 76.0 * s);
    for (i, t) in PERIODS.iter().enumerate() {
        let (b, on) = (Rect::new(x + i as f32 * w / 3.0, y, w / 3.0 - 3.0 * s, 19.0 * s), c.peak as usize == i);
        art.rect(b.x, b.y, b.w, b.h, if on { GOLD_C } else { Color::new(0.16, 0.14, 0.12, 1.0) });
        let t = if on { PEAKS[i] } else { t };
        let size = (14.0 * s).min(14.0 * s * (b.w - 12.0 * s) / art.width(t, 14.0 * s, false));
        art.text(t, b.x + (b.w - art.width(t, size, false)) / 2.0, b.y + 14.0 * s, size, if on { BLACK } else { DIM }, false);
    }
    y += 40.0 * s;
    for (label, text) in [("Bonuses", c.bonuses.join(". ") + "."), ("How to play", c.play.into()), ("Special", specials(civ)), ("Lacks", lacks(civ)), ("For the team", c.team.into())] {
        let lines = wrap(art, &text, 15.0 * s, w).len() as f32;
        if y + (lines * 17.5 + 8.0) * s > r.y + r.h { continue }
        art.text(label, x, y, 16.0 * s, GOLD_C, true);
        y += 17.5 * s;
        para(art, &text, &mut y, INK);
        y += 7.0 * s;
    }
}

/// Where the tiles of each group go in a field `w` by `h`, all in design units: a row or more for each, as large as fits.
/// Returns them in order and the height of it all, which can be more than `h`.
fn places(groups: &[usize], w: f32, h: f32) -> (Vec<Rect>, f32) {
    let w = w - LABEL;
    let widest = groups.iter().copied().max().unwrap_or(1).max(1);
    let per = widest.min((w / 62.0) as usize).max(1);
    let rows: usize = groups.iter().map(|g| g.div_ceil(per)).sum();
    let (tw, th) = ((w / per as f32).min(104.0), (h / rows.max(1) as f32).clamp(61.0, 104.0));
    let (mut v, mut row) = (vec![], 0);
    for &g in groups {
        v.extend((0..g).map(|i| Rect::new(LABEL + (i % per) as f32 * tw, (row + i / per) as f32 * th, tw, th)));
        row += g.div_ceil(per);
    }
    (v, rows as f32 * th)
}
/// Room for a group's name beside its tiles.
const LABEL: f32 = 70.0;

pub enum Picked { No, Cancel, Civ(u8) }

/// The window for choosing one. Mouse and keyboard move the same mark.
pub struct Picker {
    title: &'static str,
    random: bool,
    now: u8,
    at: u8,
    pub text: String,
    good: Option<usize>,
    peak: Option<usize>,
    scroll: f32,
    mouse: Option<Vec2>,
    /// Shows the list several times over, to try a longer one.
    pub copies: usize,
}

const SEARCH: u32 = 5;

fn fits(civ: usize, find: &str, good: Option<usize>, peak: Option<usize>) -> bool {
    let (c, find) = (&CIVS[civ], find.trim().to_lowercase());
    good.is_none_or(|t| strengths(civ).contains(&t)) && peak.is_none_or(|p| c.peak as usize == p)
        && [c.name, c.set, c.unique.name()].into_iter().chain(special(civ).into_iter().map(|i| TECHS[i].name)).any(|t| t.to_lowercase().contains(&find) || crate::lang::tr(t).to_lowercase().contains(&find))
}

impl Picker {
    pub fn new(title: &'static str, now: u8, random: bool) -> Picker {
        // The letters of shortcuts pressed so far are still waiting to be read.
        while get_char_pressed().is_some() {}
        Picker { title, random, now, at: now, text: String::new(), good: None, peak: None, scroll: 0.0, mouse: None, copies: 1 }
    }

    pub fn draw(&mut self, ui: &mut Ui, art: &mut Art) -> Picked {
        let (sw, sh, s) = (screen_width(), screen_height(), ui.s);
        art.rect(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.6));
        let size = vec2((1240.0 * s).min(sw - 16.0 * s), (760.0 * s).min(sh - 12.0 * s));
        let r = Rect::new((sw - size.x) / 2.0, (sh - size.y) / 2.0, size.x, size.y);
        ui.panel(art, r);
        art.text(self.title, r.x + 16.0 * s, r.y + 33.0 * s, 24.0 * s, GOLD_C, true);
        let mut out = Picked::No;

        // ---- Search and filters ----
        ui.focus = SEARCH;
        let top = r.y + 10.0 * s;
        let field = Rect::new(r.x + r.w - 612.0 * s, top, 230.0 * s, 32.0 * s);
        let enter = ui.field(art, field, SEARCH, &mut self.text, 20);
        if self.text.is_empty() { art.text("Type to search", field.x + 16.0 * s, top + 21.0 * s, 15.0 * s, DIM, false); }
        let dice = Rect::new(field.x + field.w + 8.0 * s, top, 120.0 * s, 32.0 * s);
        if self.random && ui.toggle(art, dice, "Random", true, self.at == RANDOM) { out = Picked::Civ(RANDOM) }
        if ui.button(art, Rect::new(r.x + r.w - 102.0 * s, top, 90.0 * s, 32.0 * s), "Back", true) || is_key_pressed(KeyCode::Escape) { out = Picked::Cancel }
        let has = |good, peak| (0..CIVS.len()).any(|c| fits(c, "", good, peak));
        let y = top + 40.0 * s;
        let mut x = r.x + 12.0 * s;
        let cw = (r.w - 160.0 * s) / (TRAITS.len() + PERIODS.len()) as f32;
        for (label, room, names, now, late) in [("Good at", 54.0, &TRAITS[..], &mut self.good, false), ("Strongest", 78.0, &PERIODS[..], &mut self.peak, true)] {
            art.text(label, x + 4.0 * s, y + 19.0 * s, 15.0 * s, DIM, false);
            x += room * s;
            let any = |i: usize| if late { has(None, Some(i)) } else { has(Some(i), None) };
            for (i, name) in names.iter().enumerate() {
                if ui.toggle(art, Rect::new(x, y, cw - 4.0 * s, 28.0 * s), name, any(i), *now == Some(i)) { *now = if *now == Some(i) { None } else { Some(i) } }
                x += cw;
            }
            // On to the next that anybody has, and after the last back to none.
            if is_key_pressed(KeyCode::Tab) && crate::keys::shift() == late { *now = (now.map_or(0, |i| i + 1)..names.len()).find(|&i| any(i)) }
        }

        // ---- Tiles, in groups by building style ----
        let mut sets: Vec<(&str, Vec<u8>)> = vec![];
        for (i, c) in (0..self.copies).flat_map(|_| CIVS.iter().enumerate()) {
            let k = sets.iter().position(|x| x.0 == c.set).unwrap_or_else(|| { sets.push((c.set, vec![])); sets.len() - 1 });
            sets[k].1.push(i as u8);
        }
        let side = 300.0 * s;
        let field = Rect::new(r.x + 12.0 * s, y + 38.0 * s, r.w - side - 32.0 * s, r.y + r.h - 28.0 * s - y - 38.0 * s);
        let (tiles, high) = places(&sets.iter().map(|x| x.1.len()).collect::<Vec<_>>(), field.w / s, field.h / s);
        let most = (high * s - field.h).max(0.0);
        if ui.over(field) { self.scroll -= mouse_wheel().1.clamp(-3.0, 3.0) * 40.0 * s }
        let moved = self.mouse.replace(ui.mouse).is_some_and(|m| m != ui.mouse);
        let all: Vec<(u8, Rect)> = sets.iter().flat_map(|x| &x.1).copied().zip(tiles.iter().map(|t| Rect::new(field.x + t.x * s, field.y + t.y * s, t.w * s, t.h * s))).collect();
        let ok: Vec<bool> = (0..CIVS.len()).map(|c| fits(c, &self.text, self.good, self.peak)).collect();
        // The mark stays on something that fits.
        if ok.contains(&false) && !ok.get(self.at as usize).is_some_and(|f| *f) { if let Some(c) = all.iter().find(|x| ok[x.0 as usize]) { self.at = c.0 } }
        let step = [(KeyCode::Left, (-1.0, 0.0)), (KeyCode::Right, (1.0, 0.0)), (KeyCode::Up, (0.0, -1.0)), (KeyCode::Down, (0.0, 1.0))].into_iter().find(|k| is_key_pressed(k.0)).map(|k| Vec2::from(k.1));
        if let Some(d) = step {
            let stops: Vec<(u8, Rect)> = all.iter().copied().filter(|x| ok[x.0 as usize]).chain(self.random.then_some((RANDOM, Rect { y: dice.y - 1.0, ..dice }))).collect();
            self.at = toward(&stops, self.at, d);
            if let Some(t) = all.iter().find(|x| x.0 == self.at) { self.scroll = self.scroll.clamp(t.1.y + t.1.h - field.y - field.h, t.1.y - field.y) }
        }
        self.scroll = self.scroll.clamp(0.0, most);
        let inside = |t: Rect| t.y >= field.y - 1.0 && t.y + t.h <= field.y + field.h + 1.0;
        let mut k = 0;
        for (set, civs) in &sets {
            let at = Rect { y: all[k].1.y - self.scroll, ..all[k].1 };
            if inside(at) { let mut n = set.chars(); art.text(&(n.next().into_iter().flat_map(char::to_uppercase).collect::<String>() + n.as_str()), field.x + 4.0 * s, at.y + 22.0 * s, 17.0 * s, DIM, true); }
            for &(c, t) in &all[k..k + civs.len()] {
                let t = Rect::new(t.x + 2.0 * s, t.y - self.scroll + 2.0 * s, t.w - 4.0 * s, t.h - 4.0 * s);
                // shortcut: rows that stick out while scrolling are left out whole, until the drawing code can clip.
                if !inside(t) { continue }
                let (over, a) = (ui.over(t), if ok[c as usize] { 1.0 } else { 0.22 });
                if over && moved && ok[c as usize] { self.at = c }
                if over && ui.click { ui.click = false; out = Picked::Civ(c) }
                let marked = self.at == c;
                art.rect(t.x, t.y, t.w, t.h, if marked { Color::new(0.38, 0.29, 0.16, 1.0) } else { Color { a, ..BACK } });
                let name = 15.0 * s;
                art.icon(portrait(art, sheet(CIVS[c as usize].unique), CIVS[c as usize].unique), Rect::new(t.x + 2.0 * s, t.y + 2.0 * s, t.w - 4.0 * s, t.h - name - 3.0 * s), Color { a, ..TEAM[0] }, a.max(0.4));
                let size = (14.0 * s).min(14.0 * s * (t.w - 8.0 * s) / art.width(CIVS[c as usize].name, 14.0 * s, false));
                art.text(CIVS[c as usize].name, t.x + (t.w - art.width(CIVS[c as usize].name, size, false)) / 2.0, t.y + t.h - 4.0 * s, size, Color { a: a.max(0.4), ..INK }, false);
                if marked || self.now == c { art.frame_rect(t, if marked { 2.5 } else { 1.5 } * s, if marked { GOLD_C } else { INK }) }
            }
            k += civs.len();
        }
        if most > 0.0 { art.rect(field.x + field.w, field.y + field.h * self.scroll / (high * s), 5.0 * s, field.h * field.h / (high * s), GOLD_C) }
        card(ui, art, Rect::new(r.x + r.w - side - 12.0 * s, field.y, side, field.h), self.at);
        let n = all.iter().filter(|x| ok[x.0 as usize]).count();
        let t = if n == 0 { "Nobody fits. Clear the search or a filter.".to_string() } else { format!("{n} of {}   ·   Arrows move, Enter chooses, Tab and Shift+Tab step through the filters, Esc goes back", all.len()) };
        art.text(&t, r.x + 16.0 * s, r.y + r.h - 10.0 * s, 14.0 * s, if n == 0 { BAD } else { DIM }, false);
        if enter && (self.at == RANDOM && self.random || ok.get(self.at as usize) == Some(&true)) { out = Picked::Civ(self.at) }
        if !matches!(out, Picked::No) { ui.focus = 0 }
        out
    }
}

/// The nearest stop from `now` in the direction `d`, staying in line where possible.
fn toward(stops: &[(u8, Rect)], now: u8, d: Vec2) -> u8 {
    let Some(from) = stops.iter().find(|x| x.0 == now) else { return stops.first().map_or(now, |x| x.0) };
    let cost = |r: &Rect| { let v = r.center() - from.1.center(); let ahead = v.dot(d); (ahead > 2.0).then(|| ahead + 4.0 * v.perp_dot(d).abs()) };
    stops.iter().filter_map(|x| Some((x.0, cost(&x.1)?))).min_by(|a, b| a.1.total_cmp(&b.1)).map_or(now, |x| x.0)
}

#[test]
fn thirty_two_fit_a_small_window() {
    // 1366x768 at 140%: what is left for the tiles, in design units.
    let (w, h) = (1366.0 / 1.344 - 16.0 - 300.0 - 32.0, 768.0 / 1.344 - 12.0 - 88.0 - 28.0);
    let plan = [9, 5, 5, 4, 4, 3, 2];
    let (v, high) = places(&plan, w, h);
    assert_eq!(v.len(), 32);
    assert!(high <= h + 0.1 && v.iter().all(|t| t.x + t.w <= w + 0.1), "{high} of {h}");
    assert!((0..32).all(|i| (0..i).all(|j| !v[i].overlaps(&Rect { w: v[j].w - 0.1, h: v[j].h - 0.1, ..v[j] }))));
    // Down and up again come back; every tile can be reached from the first.
    let stops: Vec<(u8, Rect)> = v.iter().enumerate().map(|(i, r)| (i as u8, *r)).collect();
    let mut seen = vec![0u8];
    let mut i = 0;
    while i < seen.len() { for d in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] { let n = toward(&stops, seen[i], d); if !seen.contains(&n) { seen.push(n) } } i += 1 }
    assert_eq!(seen.len(), 32);
}

#[test]
fn every_people_is_summed_up() {
    for (i, c) in CIVS.iter().enumerate() {
        println!("{}: {} | lacks {} | {:?}", c.name, good_at(i), lacks(i), counters(i, 0));
        assert!(!strengths(i).is_empty() && c.peak < 3 && !c.play.is_empty() && !c.team.is_empty(), "{}", c.name);
        assert!(c.play.len() < 110 && c.team.len() < 90, "{} takes too long to read", c.name);
        for mine in 0..CIVS.len() { let (foes, say) = counters(i, mine); assert!(!foes.is_empty() && !say.is_empty() && foes.iter().all(|k| civ_has(mine, *k)), "{}", c.name) }
    }
}
