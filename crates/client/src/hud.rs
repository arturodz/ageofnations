//! In-match panels: resources, commands, selection, market, tribute, scores and the minimap.
use crate::{art::*, game::*, keys, sound::*, ui::*, view::*, Config};
use macroquad::prelude::*;
use net::Client;
use sim::{market::LOT, *};

const RES: [&str; 4] = ["i_food", "i_wood", "i_gold", "i_stone"];
const RES_NAME: [&str; 4] = ["Food", "Wood", "Gold", "Stone"];
const RES_COLOR: [Color; 4] = [Color::new(0.95, 0.45, 0.35, 1.0), Color::new(0.75, 0.52, 0.28, 1.0), Color::new(1.0, 0.84, 0.3, 1.0), Color::new(0.75, 0.77, 0.8, 1.0)];
pub const ECONOMY: [Kind; 10] = [Kind::House, Kind::Mill, Kind::LumberCamp, Kind::MiningCamp, Kind::Farm, Kind::Pasture, Kind::Dock, Kind::Market, Kind::Blacksmith, Kind::TownCenter];
pub const MILITARY: [Kind; 11] = [Kind::Barracks, Kind::ArcheryRange, Kind::Stable, Kind::SiegeWorkshop, Kind::Monastery, Kind::Tower, Kind::Castle, Kind::Palisade, Kind::Wall, Kind::Gate, Kind::PalisadeGate];
const AGES: [&str; 4] = ["Dark Age", "Feudal Age", "Castle Age", "Imperial Age"];

#[derive(Clone, Copy)]
enum Do { Page(Page), Place(Kind), Train(Kind), Research(usize), Deep(u32), Aim, Stop, Hold, Capture(bool), Reseed, Market, Lock(bool), Delete }

/// How a building or unit is called in the shortcut list; unique units share one entry.
pub fn command_name(k: Kind) -> String { if BASE[k as usize].class & class::UNIQ != 0 { "cmd:unique".into() } else { format!("cmd:{}", k.name()) } }

impl Do {
    fn name(self) -> String {
        match self {
            Do::Page(Page::Main) => "cmd:back", Do::Page(Page::Economy) => "cmd:economy", Do::Page(Page::Military) => "cmd:military",
            Do::Place(k) | Do::Train(k) => return command_name(k),
            Do::Aim => "cmd:attack", Do::Stop => "cmd:stop", Do::Hold => "cmd:hold", Do::Capture(_) => "cmd:capture", Do::Reseed => "cmd:reseed", Do::Lock(_) => "cmd:lock",
            Do::Research(_) | Do::Deep(_) | Do::Market | Do::Delete => "",
        }.into()
    }
}

struct Slot { at: usize, spr: Spr, tip: Vec<(String, Color)>, on: bool, lit: bool, cost: Cost, act: Do }

pub fn clock(t: u32) -> String { format!("{}:{:02}", t / 1200, t / 20 % 60) }

fn cost_text(c: &Cost) -> String { (0..4).filter(|&r| c[r] > 0).map(|r| format!("{} {}", c[r], RES_NAME[r].to_lowercase())).collect::<Vec<_>>().join(", ") }

/// How to use a unit, in a sentence.
fn counsel(k: Kind) -> &'static str {
    use Kind::*;
    match k {
        Villager => "Gathers, builds and repairs. Hold Shift to queue jobs.",
        Militia => "Strong against spearmen, skirmishers and buildings. Weak to archers and cavalry.",
        Spearman => "Beats cavalry, more so when standing braced. Weak to archers and swordsmen.",
        Archer => "Beats infantry from range. Weak to skirmishers and cavalry.",
        Skirmisher => "Cheap counter to archers. Weak to cavalry and swordsmen.",
        Scout => "Fast explorer and raider; hunts monks and villagers.",
        Knight => "Charges for extra damage. Beats archers and siege. Weak to spearmen, camels and monks.",
        Camel => "Beats cavalry. Weak to spearmen and archers.",
        HorseArcher | Mangudai => "Shoots and rides away. Weak to skirmishers and spearmen in the open.",
        Ram => "Breaks buildings; arrows barely scratch it. Weak to any melee attack.",
        Mangonel => "Splash damage breaks massed archers. Weak to cavalry.",
        Trebuchet => "Outranges castles. Keep it guarded.",
        Longbowman => "The longest-ranged foot archer.",
        AxeThrower => "Infantry that strikes from three tiles away.",
        Cataphract => "Heavy cavalry that tramples infantry, even spearmen.",
        Berserk => "Infantry that heals itself.",
        Mameluke => "Camel rider with thrown scimitars; destroys cavalry.",
        Samurai => "Fast strikes; cuts down unique units.",
        Repeater => "Looses heavy volleys at short intervals.",
        Monk => "Converts enemy units, even ships and siege. Slow and fragile.",
        Sheep => "Send villagers to eat it, or walk it to the town center.",
        Cow => "Costs more food than a sheep and gives far more back.",
        FishingShip => "Gathers fish. Leave some alive: shoals breed.",
        Galley => "Ranged warship. Beats fire ships at a distance.",
        FireShip => "Short-ranged; burns galleys up close.",
        DemoShip => "Explodes on contact.",
        House => "Room for 5 people.",
        Mill => "Drop-off for food. Researches farming.",
        LumberCamp => "Drop-off for wood. Place it beside a forest; trees slowly regrow while some still stand.",
        MiningCamp => "Drop-off for gold and stone. After Deep Mining it can triple seams that are still active.",
        Farm => "Steady food. Replants itself while you have wood.",
        Pasture => "Breeds livestock for food. Send the animals to your town center; thieves can steal them.",
        Dock => "Builds ships and takes in fish. Must straddle the shore.",
        Market => "Trade goods at prices set by what all players hoard and use.",
        Blacksmith => "Researches weapons and armour.",
        TownCenter => "Trains villagers, advances ages, takes in everything.",
        Barracks => "Trains infantry.", ArcheryRange => "Trains archers.", Stable => "Trains cavalry.", SiegeWorkshop => "Builds siege engines.",
        Monastery => "Trains monks.", Tower => "Shoots enemies and claims land.", Castle => "Mighty fortress. Trains your unique unit and trebuchets.",
        Palisade => "Cheap early wall. Drag to draw a line.", Wall => "Stone wall. Drag to draw a line.", Gate => "Opens by itself for you and your allies. Place it over your own wall, or on open ground.",
        PalisadeGate => "Timber gate that opens by itself for you and your allies. Place it over your own palisade, or on open ground.",
    }
}

fn unit_tip(st: &Stats, verb: &str) -> Vec<(String, Color)> {
    let mut v = vec![(format!("{verb} {}", st.name), GOLD_C), (cost_text(&st.cost), INK)];
    if st.atk > 0 {
        let range = if st.range > 0 { format!(", range {:.0}", st.range as f32 / 10.0) } else { String::new() };
        v.push((format!("Health {}, attack {}{range}, armour {}/{}", st.hp, st.atk, st.armor[0], st.armor[1]), DIM));
    }
    v
}

fn slots(g: &Game, art: &Art) -> Vec<Slot> {
    let mut v: Vec<Slot> = vec![];
    let p = g.mine();
    let blds = &art.buildings[p.civ];
    let spr = |k: Kind| if k == Kind::Farm { art.get("i_plough") } else if k.is_building() { blds[&k] } else { portrait(art, sheet(k), k) };
    let line = |s: &str| (s.to_string(), DIM);
    let vills = g.own(|e| e.kind == Kind::Villager);
    let units = g.own(|e| !e.kind.is_building());
    let sites = g.own(|e| e.kind.is_building() && e.done);
    if !vills.is_empty() && vills.len() == units.len() {
        match g.page {
            Page::Main => {
                v.push(Slot { at: 0, spr: art.get("i_build"), tip: vec![("Economic buildings".into(), GOLD_C)], on: true, lit: false, cost: [0; 4], act: Do::Page(Page::Economy) });
                v.push(Slot { at: 1, spr: art.get("i_military"), tip: vec![("Military buildings".into(), GOLD_C)], on: true, lit: false, cost: [0; 4], act: Do::Page(Page::Military) });
                v.push(Slot { at: 5, spr: art.get("i_stop"), tip: vec![("Stop".into(), GOLD_C)], on: true, lit: false, cost: [0; 4], act: Do::Stop });
                v.push(Slot { at: 14, spr: art.get("i_delete"), tip: vec![("Dismiss".into(), GOLD_C), line("Frees population")], on: true, lit: false, cost: [0; 4], act: Do::Delete });
            }
            pg => {
                let list = if pg == Page::Economy { &ECONOMY[..] } else { &MILITARY[..] };
                for (i, &k) in list.iter().enumerate() {
                    let st = &p.stats[k as usize];
                    let mut tip = unit_tip(st, "Build");
                    tip.push((counsel(k).into(), INK));
                    if st.age > p.age { tip.push((format!("Needs the {}", AGES[st.age as usize]), BAD)) }
                    v.push(Slot { at: i, spr: spr(k), tip, on: st.age <= p.age, lit: g.placing == Some(k), cost: st.cost, act: Do::Place(k) });
                }
                v.push(Slot { at: 14, spr: art.get("i_back"), tip: vec![("Back".into(), GOLD_C)], on: true, lit: false, cost: [0; 4], act: Do::Page(Page::Main) });
            }
        }
        return v;
    }
    if !units.is_empty() {
        let melee = units.iter().any(|i| { let s = g.w.stat(g.w.get(*i).unwrap()); s.range == 0 && s.class & (class::INF | class::MCAV) != 0 });
        let hold = units.iter().all(|i| g.w.get(*i).unwrap().hold);
        let cap = units.iter().any(|i| g.w.get(*i).unwrap().capture);
        v.push(Slot { at: 0, spr: art.get("i_attack"), tip: vec![("Attack-move".into(), GOLD_C), line("Click a place: the troops fight whatever they meet on the way")], on: true, lit: g.aiming, cost: [0; 4], act: Do::Aim });
        v.push(Slot { at: 1, spr: art.get("i_stop"), tip: vec![("Stop".into(), GOLD_C)], on: true, lit: false, cost: [0; 4], act: Do::Stop });
        v.push(Slot { at: 2, spr: art.get("i_hold"), tip: vec![("Hold ground".into(), GOLD_C), line("Never chase. Spearmen brace against charges, and lines keep their flanks covered")], on: true, lit: hold, cost: [0; 4], act: Do::Hold });
        if melee {
            let c = portrait(art, "captive_m", Kind::Villager);
            v.push(Slot { at: 3, spr: c, tip: vec![("Capture villagers".into(), GOLD_C), line("Instead of killing villagers, melee troops carry them off to work for you, 30% less effective. Needs free housing; also takes some of the owner's resources")], on: true, lit: cap, cost: [0; 4], act: Do::Capture(!cap) });
        }
        v.push(Slot { at: 14, spr: art.get("i_delete"), tip: vec![("Dismiss".into(), GOLD_C)], on: true, lit: false, cost: [0; 4], act: Do::Delete });
        return v;
    }
    let Some(e) = sites.first().and_then(|i| g.w.get(*i)) else {
        if !g.own(|e| e.kind.is_building()).is_empty() { v.push(Slot { at: 14, spr: art.get("i_delete"), tip: vec![("Cancel construction".into(), GOLD_C), line("Refunds the part not yet built")], on: true, lit: false, cost: [0; 4], act: Do::Delete }) }
        return v;
    };
    let mut at = 0;
    for &k in trains(e.kind) {
        if !civ_has(p.civ, k) { continue }
        let st = &p.stats[k as usize];
        let mut tip = unit_tip(st, "Train");
        tip.push((counsel(k).into(), INK));
        if st.age > p.age { tip.push((format!("Needs the {}", AGES[st.age as usize]), BAD)) } else { tip.push(line("Shift-click for five. They queue up, and right-click sets where they gather")) }
        v.push(Slot { at, spr: spr(k), tip, on: st.age <= p.age, lit: false, cost: st.cost, act: Do::Train(k) });
        at += 1;
    }
    at = if at > 0 { 5 } else { 0 };
    for (i, t) in TECHS.iter().enumerate() {
        let taken = (p.done | p.pending) >> i & 1 == 1;
        let line_unit = t.fx.first().and_then(|f| if let Who::Kind(k) = f.0 { Some(k) } else { None });
        if t.at != e.kind || taken || CIVS[p.civ].missing_tech.contains(&i) || t.req.is_some_and(|r| p.done >> r & 1 == 0) || line_unit.is_some_and(|k| !civ_has(p.civ, k)) || (i < 3 && p.age as usize != i) { continue }
        if at > 13 { break }
        let mut tip = vec![(t.name.to_string(), GOLD_C), (cost_text(&t.cost), INK), (t.desc.into(), INK)];
        if i < 3 { tip.push((format!("Needs two different {} buildings (you have {})", AGES[i], g.w.age_buildings(g.me).min(2)), if g.w.age_buildings(g.me) >= 2 { GOOD } else { BAD })) }
        else if t.age > p.age { tip.push((format!("Needs the {}", AGES[t.age as usize]), BAD)) }
        v.push(Slot { at, spr: art.get(t.icon), tip, on: g.w.can_research(g.me, i), lit: i < 3, cost: t.cost, act: Do::Research(i) });
        at += 1;
    }
    match e.kind {
        Kind::MiningCamp if p.done >> DEEP_MINING & 1 == 1 => {
            let seams = g.w.deep_seams(e.id).len();
            let tip = vec![("Sink a deep mine".into(), GOLD_C), (cost_text(&DEEP_COST), INK), (format!("Triples {seams} active seams near this camp. A seam mined out before the work ends is lost."), INK)];
            v.push(Slot { at: 10, spr: art.get("i_pick"), tip, on: g.w.can_deep_mine(g.me, e.id), lit: true, cost: DEEP_COST, act: Do::Deep(e.id) });
        }
        Kind::Farm | Kind::Mill => v.push(Slot { at: 10, spr: art.get("i_reseed"), tip: vec![("Automatic replanting".into(), GOLD_C), line("Exhausted farms replant themselves while you have wood")], on: true, lit: p.reseed, cost: [0; 4], act: Do::Reseed }),
        Kind::Market => v.push(Slot { at: 10, spr: art.get("i_buy"), tip: vec![("Trade".into(), GOLD_C), line("Open the trade panel")], on: true, lit: g.market, cost: [0; 4], act: Do::Market }),
        Kind::Gate | Kind::PalisadeGate => {
            let on = !e.locked;
            let what = if on { ("Lock", "Keeps the gate shut for everyone, yourself included") } else { ("Unlock", "Lets the gate open again for you and your allies") };
            v.push(Slot { at: 0, spr: art.get(if on { "i_lock" } else { "i_unlock" }), tip: vec![(what.0.into(), GOLD_C), line(what.1)], on: true, lit: !on, cost: [0; 4], act: Do::Lock(on) });
        }
        _ => {}
    }
    v.push(Slot { at: 14, spr: art.get("i_delete"), tip: vec![("Demolish".into(), GOLD_C)], on: true, lit: false, cost: [0; 4], act: Do::Delete });
    v
}

fn perform(g: &mut Game, act: Do, audio: &mut Audio) {
    let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
    audio.play(Sfx::Click, 0.5);
    match act {
        Do::Page(p) => g.page = p,
        Do::Place(k) => g.placing = Some(k),
        Do::Train(kind) => {
            // Spread orders over the selected buildings with the shortest queues.
            let mut at: Vec<(usize, u32)> = g.own(|e| e.done && trains(e.kind).contains(&kind)).iter().map(|i| (g.w.get(*i).unwrap().prod.len(), *i)).collect();
            if !g.afford(&g.mine().stats[kind as usize].cost) { return g.say(format!("Not enough resources for a {}", kind.name()), BAD) }
            for _ in 0..if shift { 5 } else { 1 } {
                at.sort_unstable();
                if let Some(b) = at.first_mut() { b.0 += 1; g.out.push(Command::Train { at: b.1, kind, n: 1 }) }
            }
        }
        Do::Research(i) => {
            if !g.afford(&TECHS[i].cost) { return g.say(format!("Not enough resources for {}", TECHS[i].name), BAD) }
            let at = g.own(|e| e.done && e.kind == TECHS[i].at).into_iter().min_by_key(|id| g.w.get(*id).unwrap().prod.len());
            if let Some(at) = at { g.out.push(Command::Research { at, tech: i as u8 }) }
        }
        Do::Deep(at) => if g.afford(&DEEP_COST) { g.out.push(Command::DeepMine { at }) } else { g.say("Not enough resources for a deep mine".into(), BAD) },
        Do::Aim => g.aiming = !g.aiming,
        Do::Stop => g.order(Act::Stop, false),
        Do::Hold => g.order(Act::Hold, false),
        Do::Capture(on) => g.order(Act::Capture(on), false),
        Do::Reseed => { let on = !g.mine().reseed; g.out.push(Command::AutoReseed(on)) }
        Do::Lock(on) => { let ids = g.own(|e| e.kind.is_gate()).into_iter().take(sim::command::MAX_IDS).collect(); g.out.push(Command::Lock { ids, on }) }
        Do::Market => g.market = !g.market,
        Do::Delete => { let ids: Vec<u32> = g.own(|_| true).into_iter().take(MAX_DELETE).collect(); if !ids.is_empty() { g.out.push(Command::Delete { ids }) } }
    }
}
/// Dismissing by button removes one entity at a time, so a slip cannot disband an army.
const MAX_DELETE: usize = 1;

/// Draws the interface. Returns after handling its own clicks.
pub fn hud(g: &mut Game, ui: &mut Ui, art: &mut Art, audio: &mut Audio, cfg: &mut Config, net: Option<&Client>) {
    let (sw, sh, s) = (screen_width(), screen_height(), ui.s);
    let team = TEAM[g.me as usize % 8];
    let rep = g.mine().res;
    let (counts, idle) = g.counts;

    // ---- Top bar ----
    let bar_h = 38.0 * s;
    ui.panel(art, Rect::new(0.0, 0.0, sw, bar_h));
    let mut x = 12.0 * s;
    for r in 0..4 {
        let i = art.get(RES[r]);
        art.icon(i, Rect::new(x, 6.0 * s, 26.0 * s, 26.0 * s), WHITE, 1.0);
        art.text(&rep[r].to_string(), x + 31.0 * s, 26.0 * s, 20.0 * s, INK, true);
        art.text(&counts[r].to_string(), x + 82.0 * s, 26.0 * s, 14.0 * s, DIM, false);
        let price = if r == sim::GOLD { "Currency".to_string() } else { format!("Market price {} gold per 100", g.w.market.price[r]) };
        ui.hint(Rect::new(x, 0.0, 100.0 * s, bar_h), [(RES_NAME[r].to_string(), GOLD_C), (format!("{} gathering", counts[r]), INK), (price, DIM)]);
        x += 106.0 * s;
    }
    let (pop, cap, age, done) = { let p = g.mine(); (p.pop, p.cap, p.age, p.civ) };
    let i = art.get("i_pop");
    art.icon(i, Rect::new(x, 6.0 * s, 26.0 * s, 26.0 * s), team, 1.0);
    art.text(&format!("{pop}/{cap}"), x + 31.0 * s, 26.0 * s, 20.0 * s, if pop >= cap { BAD } else { INK }, true);
    ui.hint(Rect::new(x, 0.0, 100.0 * s, bar_h), [("Population".to_string(), GOLD_C), (format!("Limit {} per player. Houses hold 5, town centers 10, castles 20.", g.w.pop_limit), INK)]);
    x += 112.0 * s;
    let r = Rect::new(x, 5.0 * s, 28.0 * s, 28.0 * s);
    let idle_spr = art.get("i_idle");
    if ui.icon(art, r, idle_spr, team, idle > 0, idle > 0) { g.idle(|e| e.kind == Kind::Villager) }
    if idle > 0 { art.text(&idle.to_string(), x + 32.0 * s, 26.0 * s, 18.0 * s, GOLD_C, true); }
    ui.hint(r, [("Idle villagers".to_string(), GOLD_C), (format!("Press {} to cycle through them", keys::label(cfg, "idle")), INK)]);
    x += 62.0 * s;
    art.text(AGES[age as usize], x, 26.0 * s, 19.0 * s, GOLD_C, true);
    ui.hint(Rect::new(x, 0.0, 120.0 * s, bar_h), std::iter::once((CIVS[done].name.to_string(), GOLD_C)).chain(CIVS[done].bonuses.iter().map(|b| (b.to_string(), INK))));
    x += 132.0 * s;
    // Who holds the land, as one strip.
    let menu_w = 74.0 * s;
    let right = sw - menu_w - 84.0 * s;
    let strip = Rect::new(x, 11.0 * s, (right - x - 10.0 * s).max(20.0), 16.0 * s);
    art.rect(strip.x, strip.y, strip.w, strip.h, Color::new(0.2, 0.19, 0.17, 1.0));
    let mut sx = strip.x;
    let shares: Vec<i32> = g.w.players.iter().map(|p| p.control).collect();
    let held: i32 = shares.iter().sum::<i32>().max(1);
    for (i, c) in shares.iter().enumerate() {
        let w = strip.w * *c as f32 / held as f32;
        art.rect(sx, strip.y, w, strip.h, TEAM[i % 8]);
        sx += w;
    }
    art.frame_rect(strip, 1.0, DIM);
    let lines: Vec<(String, Color)> = std::iter::once(("Map control".to_string(), GOLD_C)).chain(shares.iter().enumerate().map(|(i, c)| (format!("{}: {:.1}% of the land", g.name(i as u8), *c as f32 / 10.0), TEAM[i % 8]))).chain([(format!("Buildings claim the ground around them; held land earns points. {} toggles borders.", keys::label(cfg, "borders")), DIM)]).collect();
    ui.hint(strip, lines);
    art.text(&clock(g.w.tick), right, 26.0 * s, 18.0 * s, INK, true);
    if ui.button(art, Rect::new(sw - menu_w, 5.0 * s, menu_w - 8.0 * s, 28.0 * s), "Menu", true) { g.menu = !g.menu }
    if let Link::Local { paused, .. } = &mut g.link {
        let b = Rect::new(sw - menu_w, 5.0 * s + bar_h, menu_w - 8.0 * s, 28.0 * s);
        if ui.toggle(art, b, if *paused { "Resume" } else { "Pause" }, true, *paused) { *paused = !*paused }
        ui.hint(b, [(format!("Pause ({})", keys::label(cfg, "pause")), GOLD_C), ("You can look around and give orders; they are carried out when the match goes on".to_string(), INK)]);
    }

    // ---- Bottom panels ----
    let h = 172.0 * s;
    let cell = 50.0 * s;
    let grid = Rect::new(0.0, sh - h, cell * 5.0 + 20.0 * s, h);
    let mini_r = 150.0 * s;
    let mini_box = Rect::new(sw - mini_r * 2.0 - 16.0 * s, sh - mini_r - 14.0 * s, mini_r * 2.0 + 16.0 * s, mini_r + 14.0 * s);
    ui.panel(art, grid);
    let acts = slots(g, art);
    let typing = ui.focus != 0;
    let mut chosen = None;
    let card = keys::card(cfg, &acts.iter().map(|a| (a.at, a.act.name())).collect::<Vec<_>>());
    for (a, label) in acts.iter().zip(&card) {
        let r = Rect::new(10.0 * s + (a.at % 5) as f32 * cell, grid.y + 11.0 * s + (a.at / 5) as f32 * cell, cell - 4.0 * s, cell - 4.0 * s);
        let rich = g.afford(&a.cost);
        if ui.icon(art, r, a.spr, team, a.on, a.lit) { chosen = Some(a.act) }
        if a.on && !rich { art.rect(r.x + 2.0, r.y + 2.0, r.w - 4.0, r.h - 4.0, Color::new(0.35, 0.0, 0.0, 0.35)) }
        art.text(label, r.x + 4.0 * s, r.y + r.h - 4.0 * s, 13.0 * s, GOLD_C, false);
        if a.on && !typing && !g.menu && keys::pressed_text(label) { chosen = Some(a.act) }
        let mut tip = a.tip.clone();
        if !label.is_empty() { tip[0].0 += &format!("  ({label})") }
        if a.on && !rich { tip.push(("Not enough resources".into(), BAD)) }
        ui.hint(r, tip);
    }
    if let Some(a) = chosen { perform(g, a, audio) }

    // ---- Selection ----
    let info = Rect::new(grid.w + 4.0 * s, sh - h, (mini_box.x - grid.w - 8.0 * s).min(620.0 * s), h);
    let groups = by_kind(g);
    if g.market && g.w.can_trade(g.me) { market_panel(g, ui, art, audio, info) } else if !groups.is_empty() { selection_panel(g, ui, art, audio, info, &groups) } else if g.market {
        g.market = false;
        g.say("Build a market to trade".into(), BAD);
    }

    // ---- Minimap ----
    ui.panel(art, mini_box);
    let c = vec2(mini_box.x + mini_box.w / 2.0, mini_box.y + mini_box.h / 2.0);
    art.layer();
    g.mini.draw(&g.w, g.me, g.watch, g.view.borders, c, mini_r - 6.0 * s);
    let (n, rad) = (g.w.map.n as f32, mini_r - 6.0 * s);
    let to_mini = |x: f32, y: f32| c + vec2((x - y) / n * rad, (x + y - n) / n * rad / 2.0);
    // Always a true rectangle: hills and the edge of the map do not bend it, it only stops at the panel.
    let [a, b] = [Vec2::ZERO, vec2(sw, sh)].map(|p| { let t = g.view.cam.unflat(p); to_mini(t.x, t.y) });
    if let Some(r) = Rect::new(a.x, a.y, b.x - a.x, b.y - a.y).intersect(mini_box) { art.frame_rect(r, 1.5, WHITE) }
    if let Some((t, x, y)) = g.alarm {
        let a = (g.view.time - t) as f32;
        if a < 4.0 { art.ring(to_mini(x, y), 4.0 + (a * 3.0).fract() * 12.0, 2.0, BAD) }
    }
    if ui.over(mini_box) && ui.focus == 0 {
        let d = ui.mouse - c;
        let (a, b) = (d.x / rad, d.y / rad * 2.0);
        let (tx, ty) = (((a + b + 1.0) / 2.0 * n).clamp(0.0, n - 1.0), ((b - a + 1.0) / 2.0 * n).clamp(0.0, n - 1.0));
        if is_mouse_button_down(MouseButton::Left) { g.focus(tx, ty) }
        if is_mouse_button_pressed(MouseButton::Right) {
            let shift = is_key_down(KeyCode::LeftShift);
            g.order(Act::Move { x: (tx * FP as f32) as i32, y: (ty * FP as f32) as i32, fx: 0, fy: 0, attack: g.aiming, width: 0 }, shift);
        }
    }

    // ---- Scoreboard ----
    let row = 21.0 * s;
    let np = g.w.players.len();
    let sb = Rect::new(sw - 238.0 * s, mini_box.y - row * np as f32 - 16.0 * s, 238.0 * s, row * np as f32 + 12.0 * s);
    ui.panel(art, sb);
    let mut order: Vec<u8> = (0..np as u8).collect();
    order.sort_by_key(|&p| (g.w.players[p as usize].team, std::cmp::Reverse(g.w.score(p))));
    for (i, p) in order.into_iter().enumerate() {
        let r = Rect::new(sb.x + 6.0 * s, sb.y + 6.0 * s + i as f32 * row, sb.w - 12.0 * s, row);
        let pl = &g.w.players[p as usize];
        let ally = p != g.me && !g.w.hostile(p, g.me);
        let (alive, control, civ, tm) = (pl.alive, pl.control, pl.civ, pl.team);
        if ui.over(r) { art.rect(r.x, r.y, r.w, r.h, Color::new(1.0, 1.0, 1.0, 0.07)) }
        let away = net.is_some_and(|n| n.online >> p & 1 == 0) && g.w.players[p as usize].ai.is_none();
        let col = if alive { TEAM[p as usize % 8] } else { DIM };
        let name = format!("{}{}", g.name(p), if !alive { " (out)" } else if away { " (away)" } else { "" });
        art.text(&name, r.x + 4.0 * s, r.y + 15.5 * s, 15.0 * s, col, false);
        let t = format!("{:.0}%", control as f32 / 10.0);
        let w = art.width(&t, 14.0 * s, false);
        art.text(&t, r.x + r.w - 58.0 * s - w, r.y + 15.5 * s, 14.0 * s, DIM, false);
        let t = g.w.score(p).to_string();
        let w = art.width(&t, 15.0 * s, false);
        art.text(&t, r.x + r.w - 4.0 * s - w, r.y + 15.5 * s, 15.0 * s, INK, false);
        let mut tip = vec![(format!("{}, {} (team {})", g.name(p), CIVS[civ].name, tm + 1), GOLD_C), (format!("Controls {:.1}% of the land", control as f32 / 10.0), INK)];
        if ally { tip.push(("Click to send resources".into(), GOOD)) }
        ui.hint(r, tip);
        if ally && alive && ui.over(r) && ui.click {
            ui.click = false;
            // Selecting any building of the ally opens the tribute panel.
            if let Some(id) = g.w.iter().find(|e| e.owner == p && e.kind.is_building()).map(|e| e.id) { g.sel.clear(); g.sel.insert(id); g.market = false }
        }
    }

    // ---- Messages ----
    let now = get_time();
    g.log.retain(|l| now - l.0 < 9.0);
    for (i, (t, m, c)) in g.log.iter().enumerate() {
        let a = ((9.0 - (now - t)) as f32).min(1.0);
        let (x, y) = (14.0 * s, bar_h + 26.0 * s + i as f32 * 22.0 * s);
        art.text(m, x + 1.0, y + 1.0, 17.0 * s, Color::new(0.0, 0.0, 0.0, a * 0.9), false);
        art.text(m, x, y, 17.0 * s, Color { a, ..*c }, false);
    }
    let mut note = String::new();
    match &g.link {
        Link::Local { paused: true, .. } => note = format!("Paused. {} or the button to go on", keys::label(cfg, "pause")),
        Link::Local { speed, .. } if *speed != 1.0 => note = format!("Speed {speed}x"),
        _ => {}
    }
    if g.behind > 20 { note = format!("Catching up: {} seconds to go", g.behind / 20) }
    if let Some(n) = net {
        if !n.connected() { note = "Connection lost. Reconnecting...".into() }
        if n.desync { note = "This match has drifted out of step. Please report it.".into() }
    }
    if g.placing.is_some_and(Kind::is_gate) { note = format!("{} or dragging turns the gate", keys::label(cfg, "rotate")) } else if g.placing.is_some_and(Kind::is_wall) { note = "Drag to draw the wall".into() } else if g.aiming { note = "Attack where?".into() }
    if !note.is_empty() {
        let w = art.width(&note, 24.0 * s, true);
        art.text(&note, (sw - w) / 2.0 + 1.5, bar_h + 41.5 * s, 24.0 * s, BLACK, true);
        art.text(&note, (sw - w) / 2.0, bar_h + 40.0 * s, 24.0 * s, GOLD_C, true);
    }
    if g.stats {
        let mut l = vec![format!("{} fps, tick {:.1} ms, {} sprites, {} entities", get_fps(), g.step_ms, art.drawn, g.w.iter().count())];
        if let Some(n) = net { l.push(format!("round trip {:.0} ms, jitter buffer {:.0} ms", n.rtt_ms, n.playout.delay_ms())) }
        if let Some(a) = &g.advisor { l.push(a.status.clone()) }
        for (i, t) in l.iter().enumerate() { art.text(t, 14.0 * s, sh - h - 14.0 * s - (l.len() - 1 - i) as f32 * 19.0 * s, 15.0 * s, INK, false); }
    }
    art.drawn = 0;
    if g.ended.is_some() && !g.hide_end { end_panel(g, ui, art) }
    if g.menu { menu_panel(g, ui, art, audio, cfg, net.is_some()) }
}

const HIGH_GROUND: &str = "High ground: +20% damage and longer shots against enemies below";

fn selection_panel(g: &mut Game, ui: &mut Ui, art: &mut Art, audio: &mut Audio, r: Rect, groups: &[(Kind, Vec<u32>)]) {
    ui.panel(art, r);
    let s = ui.s;
    let total: usize = groups.iter().map(|x| x.1.len()).sum();
    if total > 1 {
        let shift = is_key_down(KeyCode::LeftShift);
        let cell = 60.0 * s;
        let mut pick = None;
        for (i, (k, ids)) in groups.iter().enumerate().take(((r.w - 20.0 * s) / cell) as usize * 2) {
            let per = ((r.w - 20.0 * s) / cell) as usize;
            let b = Rect::new(r.x + 10.0 * s + (i % per) as f32 * cell, r.y + 12.0 * s + (i / per) as f32 * (cell + 14.0 * s), cell - 6.0 * s, cell - 6.0 * s);
            let e = g.w.get(ids[0]).unwrap();
            let spr = if k.is_building() { if *k == Kind::Farm { art.get("i_plough") } else { front(art, &g.w, e.kind, e.owner, e.x, e.y) } } else { portrait(art, sheet(*k), *k) };
            if ui.icon(art, b, spr, TEAM[e.owner as usize % 8], true, false) { pick = Some((*k, shift)) }
            art.text(&ids.len().to_string(), b.x + 4.0 * s, b.y + b.h - 4.0 * s, 19.0 * s, WHITE, true);
            let (hp, max) = ids.iter().filter_map(|i| g.w.get(*i)).fold((0, 0), |a, e| (a.0 + e.hp, a.1 + g.w.stat(e).hp));
            bar(art, b.x, b.y + b.h + 3.0 * s, b.w, hp as f32 / max.max(1) as f32, None);
            ui.hint(b, [(k.name().to_string(), GOLD_C), (counsel(*k).to_string(), INK), ("Click to keep only these, Shift-click to drop them".to_string(), DIM)]);
        }
        if let Some((k, drop)) = pick { let w = &g.w; g.sel.retain(|i| w.get(*i).is_some_and(|e| (e.kind == k) != drop)) }
        let high = g.sel.iter().filter_map(|i| g.w.get(*i)).filter(|e| e.kind.is_military() && !e.kind.is_ship() && g.w.height_at(e.x, e.y) >= sim::combat::HILL).count();
        if high * 2 > total { art.text(HIGH_GROUND, r.x + 130.0 * s, r.y + r.h - 10.0 * s, 15.0 * s, GOOD, false); }
        art.text(&format!("{total} selected"), r.x + 14.0 * s, r.y + r.h - 10.0 * s, 15.0 * s, DIM, false);
        return;
    }
    let e = g.w.get(groups[0].1[0]).unwrap().clone();
    let st = *g.w.stat(&e);
    let owner = e.owner;
    let pic = Rect::new(r.x + 12.0 * s, r.y + 12.0 * s, 78.0 * s, 78.0 * s);
    art.rect(pic.x, pic.y, pic.w, pic.h, Color::new(0.16, 0.14, 0.11, 1.0));
    let spr = if e.kind == Kind::Farm { art.get("i_plough") } else if e.kind.is_building() { front(art, &g.w, e.kind, owner, e.x, e.y) } else { portrait(art, crate::motion::look(&e), e.kind) };
    art.icon(spr, pic, TEAM[owner as usize % 8], 1.0);
    bar(art, pic.x, pic.y + pic.h + 5.0 * s, pic.w, e.hp as f32 / st.hp as f32, None);
    art.text(&format!("{} / {}", e.hp.max(0), st.hp), pic.x, pic.y + pic.h + 26.0 * s, 15.0 * s, INK, false);
    let tx = pic.x + pic.w + 14.0 * s;
    let mut y = r.y + 30.0 * s;
    let title = if e.captive > 0 { "Captive".to_string() } else { st.name.to_string() };
    art.text(&title, tx, y, 22.0 * s, GOLD_C, true);
    y += 20.0 * s;
    if owner != g.me { art.text(&format!("{} ({})", g.name(owner), CIVS[g.w.players[owner as usize].civ].name), tx, y, 15.0 * s, TEAM[owner as usize % 8], false); y += 20.0 * s }
    if owner != g.me && !g.w.hostile(owner, g.me) { return tribute_panel(g, ui, art, audio, Rect::new(tx, y, r.x + r.w - tx - 10.0 * s, r.y + r.h - y - 8.0 * s), owner) }
    if st.atk > 0 {
        let range = if st.range > 0 { format!("   Range {:.0}", st.range as f32 / 10.0) } else { String::new() };
        art.text(&format!("Attack {}{range}   Armour {}/{}", st.atk, st.armor[0], st.armor[1]), tx, y, 15.0 * s, INK, false);
        y += 19.0 * s;
    }
    if owner == g.me && e.kind.is_military() && !e.kind.is_ship() && g.w.height_at(e.x, e.y) >= sim::combat::HILL {
        art.text(HIGH_GROUND, tx, y, 15.0 * s, GOOD, false);
        y += 19.0 * s;
    }
    if owner == g.me && !e.kind.is_building() && !e.kind.is_livestock() {
        let (t, c) = crate::orders::words(&g.w, g.me, &e);
        art.text(&t, tx, y, 16.0 * s, c, false);
        y += 19.0 * s;
    }
    if e.carry >= SC { art.text(&format!("Carrying {} {}", e.carry / SC, RES_NAME[stock_of(e.carry_res)].to_lowercase()), tx, y, 15.0 * s, INK, false); y += 19.0 * s }
    if e.kind.is_livestock() || (e.kind == Kind::Farm && e.done) { art.text(&format!("{} food left", e.food / SC), tx, y, 15.0 * s, INK, false); y += 19.0 * s }
    if !e.done { art.text(&format!("Under construction: {}%", e.work * 100 / e.need.max(1)), tx, y, 15.0 * s, GOLD_C, false); return }
    if e.kind.is_gate() && !g.w.hostile(owner, g.me) {
        art.icon(art.get(if e.locked { "i_lock" } else { "i_unlock" }), Rect::new(tx, y - 15.0 * s, 20.0 * s, 20.0 * s), WHITE, 1.0);
        art.text(if e.locked { "Locked: nobody passes" } else if e.ajar > 0 { "Open" } else { "Closed, opens for you and your allies" }, tx + 25.0 * s, y, 15.0 * s, if e.locked { BAD } else { GOOD }, false);
        y += 21.0 * s;
    }
    if owner == g.me && !e.prod.is_empty() {
        let need = match e.prod[0] { Item::Unit(k) => g.mine().stats[k as usize].time, Item::Tech(t) => TECHS[t as usize].time, Item::DeepMine => DEEP_TIME } * GSEC;
        let q = 40.0 * s;
        let mut cancel = None;
        for (i, item) in e.prod.iter().enumerate() {
            let b = Rect::new(tx + i as f32 * (q + 3.0 * s), y, q, q);
            if b.x + q > r.x + r.w - 6.0 * s { break }
            let (spr, name) = match item { Item::Unit(k) => (portrait(art, sheet(*k), *k), k.name()), Item::Tech(t) => (art.get(TECHS[*t as usize].icon), TECHS[*t as usize].name), Item::DeepMine => (art.get("i_pick"), "Deep mine") };
            if ui.icon(art, b, spr, TEAM[owner as usize % 8], true, i == 0) { cancel = Some(i) }
            ui.hint(b, [(name.to_string(), GOLD_C), ("Click to cancel for a full refund".to_string(), DIM)]);
        }
        if let Some(i) = cancel { g.out.push(Command::Cancel { at: e.id, slot: i as u8 }) }
        let k = e.prog as f32 / need.max(1) as f32;
        bar(art, tx, y + q + 6.0 * s, 200.0 * s, k, Some(GOLD_C));
        let blocked = matches!(e.prod[0], Item::Unit(k) if !k.is_livestock()) && g.mine().pop >= g.mine().cap && e.prog == 0;
        if blocked { art.text("Build more houses", tx + 208.0 * s, y + q + 13.0 * s, 15.0 * s, BAD, false); }
    } else {
        // A line or two of advice fills the space.
        let mut cur = String::new();
        let mut lines = vec![];
        for w in counsel(e.kind).split(' ') {
            if art.width(&format!("{cur} {w}"), 15.0 * s, false) > r.x + r.w - tx - 14.0 * s { lines.push(std::mem::take(&mut cur)) }
            if !cur.is_empty() { cur.push(' ') }
            cur.push_str(w);
        }
        lines.push(cur);
        for l in lines { art.text(&l, tx, y + 4.0 * s, 15.0 * s, DIM, false); y += 18.0 * s }
    }
}

fn tribute_panel(g: &mut Game, ui: &mut Ui, art: &mut Art, audio: &mut Audio, r: Rect, to: u8) {
    let s = ui.s;
    let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
    let amount = if shift { 500 } else { 100 };
    art.text("Send at once (Shift for 500)", r.x, r.y + 4.0 * s, 15.0 * s, INK, false);
    let w = 74.0 * s;
    for res in 0..4 {
        let b = Rect::new(r.x + res as f32 * (w + 6.0 * s), r.y + 14.0 * s, w, 38.0 * s);
        let on = g.mine().res[res] > 0;
        if ui.button(art, b, &format!("      {amount}"), on) { g.out.push(Command::Tribute { to, res: res as u8, amount }); audio.play(Sfx::Coin, 0.6) }
        let i = art.get(RES[res]);
        art.icon(i, Rect::new(b.x + 5.0 * s, b.y + 6.0 * s, 26.0 * s, 26.0 * s), WHITE, 1.0);
        let b = Rect::new(b.x, b.y + 44.0 * s, w, 24.0 * s);
        if ui.button(art, b, "Ask for", true) { g.out.push(Command::Ask(res as u8)); audio.play(Sfx::Click, 0.5) }
        ui.hint(b, [(format!("Ask allies for {}", RES_NAME[res].to_lowercase()), GOLD_C), ("Computer allies send half of what they can spare".to_string(), INK)]);
    }
}

fn market_panel(g: &mut Game, ui: &mut Ui, art: &mut Art, audio: &mut Audio, r: Rect) {
    ui.panel(art, r);
    let s = ui.s;
    art.text("Market", r.x + 14.0 * s, r.y + 26.0 * s, 21.0 * s, GOLD_C, true);
    art.text("Prices follow what every player hoards and spends", r.x + 92.0 * s, r.y + 25.0 * s, 14.0 * s, DIM, false);
    if ui.button(art, Rect::new(r.x + r.w - 34.0 * s, r.y + 8.0 * s, 26.0 * s, 24.0 * s), "X", true) { g.market = false }
    let times = if is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift) { 5 } else { 1 };
    for (row, res) in [FOOD, WOOD, STONE].into_iter().enumerate() {
        let y = r.y + 40.0 * s + row as f32 * 42.0 * s;
        let i = art.get(RES[res]);
        art.icon(i, Rect::new(r.x + 14.0 * s, y + 3.0 * s, 28.0 * s, 28.0 * s), WHITE, 1.0);
        let m = &g.w.market;
        let (buy, sell, stock, price) = (m.buy_cost(res), m.sell_gain(res), m.stock[res], m.price[res]);
        let old = m.history.get(m.history.len().saturating_sub(7)).map_or(price, |h| h[res]);
        let trend = if price > old + 3 { ("rising", BAD) } else if price + 3 < old { ("falling", GOOD) } else { ("steady", DIM) };
        art.text(&price.to_string(), r.x + 52.0 * s, y + 18.0 * s, 20.0 * s, INK, true);
        art.text(trend.0, r.x + 52.0 * s, y + 33.0 * s, 13.0 * s, trend.1, false);
        // Price history
        let chart = Rect::new(r.x + 104.0 * s, y + 2.0 * s, (r.w - 330.0 * s).max(40.0 * s), 32.0 * s);
        art.rect(chart.x, chart.y, chart.w, chart.h, Color::new(0.05, 0.045, 0.04, 1.0));
        let h: Vec<f32> = m.history.iter().rev().take(60).rev().map(|p| p[res] as f32).chain([price as f32]).collect();
        let top = h.iter().copied().fold(120.0, f32::max);
        for i in 1..h.len() {
            let p = |i: usize| vec2(chart.x + chart.w * i as f32 / (h.len() - 1) as f32, chart.y + chart.h - 2.0 - (chart.h - 4.0) * h[i] / top);
            art.line(p(i - 1), p(i), 1.6, RES_COLOR[res]);
        }
        let gold = g.mine().res[sim::GOLD];
        let have = g.mine().res[res];
        let b = Rect::new(r.x + r.w - 216.0 * s, y, 100.0 * s, 34.0 * s);
        if ui.button(art, b, &format!("Buy  -{buy}g"), gold >= buy && stock >= LOT) { for _ in 0..times { g.out.push(Command::Buy(res as Res)) } audio.play(Sfx::Coin, 0.6) }
        ui.hint(b, [(format!("Buy 100 {} for {buy} gold", RES_NAME[res].to_lowercase()), GOLD_C), (format!("Merchants hold {stock}. Shift buys five lots; each one raises the price."), INK)]);
        let b = Rect::new(r.x + r.w - 110.0 * s, y, 100.0 * s, 34.0 * s);
        if ui.button(art, b, &format!("Sell  +{sell}g"), have >= LOT) { for _ in 0..times { g.out.push(Command::Sell(res as Res)) } audio.play(Sfx::Coin, 0.6) }
        ui.hint(b, [(format!("Sell 100 {} for {sell} gold", RES_NAME[res].to_lowercase()), GOLD_C), ("Shift sells five lots; each one lowers the price.".to_string(), INK)]);
    }
}

fn dim(ui: &mut Ui, art: &mut Art) {
    art.layer();
    art.rect(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, 0.45));
    ui.block(Rect::new(0.0, 0.0, screen_width(), screen_height()));
}

fn end_panel(g: &mut Game, ui: &mut Ui, art: &mut Art) {
    dim(ui, art);
    let s = ui.s;
    let np = g.w.players.len();
    let (w, h) = (760.0 * s, (300.0 + 26.0 * np as f32) * s);
    let r = Rect::new((screen_width() - w) / 2.0, (screen_height() - h) / 2.0, w, h);
    ui.panel(art, r);
    let won = g.ended == Some(true);
    let t = if won { "Victory" } else { "Defeat" };
    let tw = art.width(t, 46.0 * s, true);
    art.text(t, r.x + (w - tw) / 2.0, r.y + 54.0 * s, 46.0 * s, if won { GOLD_C } else { BAD }, true);
    let cols = [0.0, 190.0, 280.0, 370.0, 470.0, 570.0, 660.0].map(|c| r.x + 24.0 * s + c * s);
    for (c, t) in cols.iter().zip(["Player", "Score", "Land", "Gathered", "Destroyed", "Lost", "Age"]) { art.text(t, *c, r.y + 86.0 * s, 15.0 * s, DIM, false); }
    for p in 0..np as u8 {
        let y = r.y + (110.0 + 26.0 * p as f32) * s;
        let pl = &g.w.players[p as usize];
        let v = [g.name(p), g.w.score(p).to_string(), format!("{:.1}%", pl.control as f32 / 10.0), pl.gathered.iter().sum::<i32>().to_string(), pl.killed.to_string(), pl.lost.to_string(), (pl.age + 1).to_string()];
        for (i, (c, t)) in cols.iter().zip(&v).enumerate() { art.text(t, *c, y, 16.0 * s, if i == 0 { TEAM[p as usize % 8] } else { INK }, false); }
    }
    // Land held over the match
    let ch = Rect::new(r.x + 24.0 * s, r.y + (124.0 + 26.0 * np as f32) * s, w - 48.0 * s, 110.0 * s);
    art.rect(ch.x, ch.y, ch.w, ch.h, Color::new(0.05, 0.045, 0.04, 1.0));
    art.text("Land held over time", ch.x + 6.0 * s, ch.y + 15.0 * s, 13.0 * s, DIM, false);
    let hist = &g.w.control_history;
    let top = hist.iter().flatten().copied().max().unwrap_or(1).max(1) as f32;
    let step = (hist.len() / 200).max(1);
    for p in 0..np {
        let pts: Vec<Vec2> = hist.iter().enumerate().step_by(step).map(|(i, h)| vec2(ch.x + ch.w * i as f32 / (hist.len() - 1).max(1) as f32, ch.y + ch.h - 3.0 - (ch.h - 22.0 * s) * h[p] as f32 / top)).collect();
        for q in pts.windows(2) { art.line(q[0], q[1], 1.8, TEAM[p % 8]) }
    }
    let by = r.y + h - 52.0 * s;
    if ui.button(art, Rect::new(r.x + w / 2.0 - 210.0 * s, by, 200.0 * s, 38.0 * s), "Keep watching", true) { g.hide_end = true }
    if ui.button(art, Rect::new(r.x + w / 2.0 + 10.0 * s, by, 200.0 * s, 38.0 * s), "Leave", true) { g.leave = true }
}

fn menu_panel(g: &mut Game, ui: &mut Ui, art: &mut Art, audio: &mut Audio, cfg: &mut Config, online: bool) {
    dim(ui, art);
    let s = ui.s;
    if let Some(mut e) = g.shortcuts.take() {
        let (w, h) = ((1040.0 * s).min(screen_width() - 20.0), (640.0 * s).min(screen_height() - 20.0));
        let r = Rect::new((screen_width() - w) / 2.0, (screen_height() - h) / 2.0, w, h);
        ui.panel(art, r);
        e.draw(ui, art, cfg, Rect::new(r.x + 24.0 * s, r.y + 20.0 * s, w - 48.0 * s, h - 80.0 * s));
        if ui.button(art, Rect::new(r.x + 24.0 * s, r.y + h - 50.0 * s, 130.0 * s, 36.0 * s), "Back", true) { ui.focus = 0 } else { g.shortcuts = Some(e) }
        return;
    }
    let (w, h) = (360.0 * s, 492.0 * s);
    let r = Rect::new((screen_width() - w) / 2.0, (screen_height() - h) / 2.0, w, h);
    ui.panel(art, r);
    art.text("Game menu", r.x + 24.0 * s, r.y + 40.0 * s, 20.0 * s, GOLD_C, true);
    let row = |i: usize| Rect::new(r.x + 24.0 * s, r.y + (60.0 + 46.0 * i as f32) * s, w - 48.0 * s, 38.0 * s);
    if ui.button(art, row(0), "Return to the game", true) { g.menu = false }
    settings_rows(ui, art, audio, cfg, |i| row(i + 1));
    if ui.button(art, row(8), "Keyboard shortcuts", true) { g.shortcuts = Some(Default::default()) }
    let out = g.ended.is_some() || !g.mine().alive;
    if ui.button(art, row(6), if out { "Leave" } else if online { "Resign" } else { "Resign the match" }, true) { if out { g.leave = true } else { g.out.push(Command::Resign); g.menu = false } }
    if ui.button(art, row(7), if online { "Leave (you can rejoin)" } else { "Quit to the main menu" }, true) { g.leave = true }
}

pub fn settings_rows(ui: &mut Ui, art: &mut Art, audio: &mut Audio, cfg: &mut Config, row: impl Fn(usize) -> Rect) {
    let mut changed = false;
    if ui.button(art, row(0), &format!("Sound {}%", (cfg.volume * 100.0).round()), true) { cfg.volume = if cfg.volume >= 0.99 { 0.0 } else { cfg.volume + 0.25 }; audio.volume = cfg.volume; audio.play(Sfx::Done, 0.7); changed = true }
    if ui.button(art, row(1), &format!("Music {}%", (cfg.music * 100.0).round()), true) { cfg.music = if cfg.music >= 0.99 { 0.0 } else { cfg.music + 0.25 }; changed = true }
    if ui.button(art, row(2), &format!("Interface size {}%", (cfg.ui_scale * 100.0).round()), true) { cfg.ui_scale = if cfg.ui_scale > 1.35 { 0.8 } else { cfg.ui_scale + 0.1 }; ui.user_scale = cfg.ui_scale; changed = true }
    if ui.button(art, row(3), if cfg.edge_scroll { "Scroll at screen edges: on" } else { "Scroll at screen edges: off" }, true) { cfg.edge_scroll = !cfg.edge_scroll; changed = true }
    if ui.button(art, row(4), if cfg.fullscreen { "Fullscreen: on" } else { "Fullscreen: off" }, true) { cfg.fullscreen = !cfg.fullscreen; set_fullscreen(cfg.fullscreen); changed = true }
    if changed { cfg.save() }
}
