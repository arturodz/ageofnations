//! In-match panels: resources, commands, selection, market, tribute, scores and the minimap.
use crate::{art::*, game::*, guide::{self, Spot}, keys, sound::*, talk, tree::{Pick, Tree}, ui::*, view::*, Config};
use macroquad::prelude::*;
use net::{Client, LobbyReq};
use sim::{market::LOT, *};

const RES: [&str; 4] = ["i_food", "i_wood", "i_gold", "i_stone"];
const RES_NAME: [&str; 4] = ["Food", "Wood", "Gold", "Stone"];
const RES_COLOR: [Color; 4] = [Color::new(0.95, 0.45, 0.35, 1.0), Color::new(0.75, 0.52, 0.28, 1.0), Color::new(1.0, 0.84, 0.3, 1.0), Color::new(0.75, 0.77, 0.8, 1.0)];
pub const ECONOMY: [Kind; 14] = [Kind::House, Kind::Mill, Kind::LumberCamp, Kind::MiningCamp, Kind::Farm, Kind::Pasture, Kind::Dock, Kind::Market, Kind::Blacksmith, Kind::TownCenter, Kind::Embassy, Kind::TradingPost, Kind::Caravanserai, Kind::University];
pub const MILITARY: [Kind; 14] = [Kind::Barracks, Kind::ArcheryRange, Kind::Stable, Kind::SiegeWorkshop, Kind::Monastery, Kind::Tower, Kind::Castle, Kind::Palisade, Kind::Wall, Kind::Gate, Kind::PalisadeGate, Kind::BombardTower, Kind::Stronghold, Kind::Wonder];
pub const AGES: [&str; 4] = ["Dark Age", "Feudal Age", "Castle Age", "Imperial Age"];

#[derive(Clone, Copy)]
enum Do { Page(Page), Place(Kind), Train(Kind), Research(usize), Deep(u32), Aim(Aim), Stop, Stance(Stance), Form(Shape), Scatter, Capture(bool), Reseed, Market, Lock(bool), Bell(bool), Release(u32), Muster(bool), Delete }

/// How a building or unit is called in the shortcut list; unique units share one entry.
pub fn command_name(k: Kind) -> String { if BASE[k as usize].class & class::UNIQ != 0 { "cmd:unique".into() } else { format!("cmd:{}", k.name()) } }

impl Do {
    fn name(self) -> String {
        match self {
            Do::Page(Page::Main) => "cmd:back", Do::Page(Page::Economy) => "cmd:economy", Do::Page(Page::Military) => "cmd:military",
            Do::Place(k) | Do::Train(k) => return command_name(k),
            Do::Aim(Aim::Attack) => "cmd:attack", Do::Aim(Aim::Patrol) => "cmd:patrol", Do::Aim(Aim::Garrison) => "cmd:garrison", Do::Aim(Aim::Donate) => "cmd:donate", Do::Aim(Aim::Unload) => "cmd:unload", Do::Stop => "cmd:stop",
            Do::Stance(Stance::Aggressive) => "cmd:aggressive", Do::Stance(Stance::Defensive) => "cmd:defensive", Do::Stance(Stance::Hold) => "cmd:hold", Do::Stance(Stance::Passive) => "cmd:passive",
            Do::Form(Shape::Line) => "cmd:line", Do::Form(Shape::Box) => "cmd:box", Do::Form(Shape::Loose) => "cmd:loose", Do::Scatter => "cmd:scatter",
            Do::Bell(_) => "cmd:bell", Do::Release(_) => "cmd:release", Do::Muster(_) => "cmd:muster", Do::Capture(_) => "cmd:capture", Do::Reseed => "cmd:reseed", Do::Lock(_) => "cmd:lock",
            Do::Research(_) | Do::Deep(_) | Do::Market | Do::Delete => "",
        }.into()
    }
}

struct Slot { at: usize, spr: Spr, tip: Vec<(String, Color)>, on: bool, lit: bool, cost: Cost, act: Do }

pub fn clock(t: u32) -> String { format!("{}:{:02}", t / 1200, t / 20 % 60) }

pub fn cost_text(c: &Cost) -> String { (0..4).filter(|&r| c[r] > 0).map(|r| format!("{} {}", c[r], RES_NAME[r].to_lowercase())).collect::<Vec<_>>().join(", ") }

/// How to use a unit, in a sentence.
pub fn counsel(k: Kind) -> &'static str {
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
        BrotherKnight => "Slow knight on foot in heavy armour. Weak to archers, who can keep away from it.",
        Jinete => "Rides close, throws javelins and turns away. Good against archers, weak to spearmen and skirmishers.",
        Caravel => "Its bolts fly on through a line of ships, half as strong. Keep the enemy in a row.",
        Galleass => "Large, slow and tough, with two shots at a time. Weak to fire ships.",
        Reislaufer => "Pikeman who walks 15% faster beside two other soldiers. Beats cavalry, weak to archers.",
        Schiltron => "Standing still for a moment gives it 30% attack and +2 armour. Beats cavalry.",
        Druzhina => "Rider whom arrows hardly hurt. Good against infantry, weak to spearmen and camels.",
        WingedHussar => "Its charge hits far harder than a knight's. Give it a run-up, and stay away from braced spears.",
        BlackRider => "Quick rider that hunts siege engines and archers. Weak to spearmen and camels.",
        WarWagon => "A crew shoots from behind boards. Slow and tough; weak to swordsmen and skirmishers.",
        Janissary => "A gun with a heavy ball that often goes wide from afar. Weak to cavalry and skirmishers.",
        WarElephant => "Enormous health, and good against buildings. Slow; weak to spearmen, camels and monks.",
        Khevsur => "Swordsman with a buckler, hard to hurt with blade or arrow.",
        Tuareg => "Throws javelins from a camel; good against cavalry and villagers. Weak to skirmishers and spearmen.",
        Mandekalu => "Rider for little gold who runs down archers. Weak to spearmen and camels.",
        Chewa => "Quick, hard-hitting swordsman with little health. Weak to archers.",
        Dhow => "The fastest ship. Plunders twice as much; avoid a long fight.",
        Sowar => "Hits harder the more it is wounded, up to 60%. Weak to spearmen and camels.",
        Urumi => "Whips several enemies with each blow. Send it into a crowd; weak to archers.",
        BallistaElephant => "Its bolt flies on through a line of enemies, half as strong. Slow; weak to spearmen and skirmishers.",
        BambooArcher => "Cheap archer whom arrows hardly hurt. Weak to cavalry and swordsmen.",
        Hwacha => "Eight rockets at a time, few of which find their mark: aim at crowds. Weak to anyone who gets close.",
        Jaguar => "Cuts down other infantry. Weak to archers and cavalry.",
        SlingGuard => "Slinger with a shield, good against infantry. Weak to cavalry and skirmishers.",
        Scorpion => "Its bolts fly on through a line of enemies, half as strong. Weak to cavalry.",
        HandCannoneer => "A gun on a pole that tears through infantry, but often misses from afar. Weak to skirmishers and cavalry.",
        BombardCannon => "Outranges castles and breaks walls and engines. Slow and helpless up close.",
        Petard => "Carries a charge that goes off once, in a wall or a building. Send several at the same place, and keep arrows and blades off them.",
        SiegeTower => "Carries ten people on foot quickly. Right-click an enemy wall: they climb over it, one after the other. Arrows barely scratch it; weak to any melee attack.",
        Eagle => "Quick on foot, and arrows hardly hurt it. Hunts monks and engines. Weak to swordsmen.",
        SteppeLancer => "Strikes from behind the front rank with a long lance. Weak to spearmen and camels.",
        CamelArcher => "Shoots from a camel; good against other mounted archers. Weak to skirmishers and spearmen.",
        BattleElephant => "Tramples whoever stands close. Slow; weak to spearmen, camels and monks.",
        ElephantArcher => "Shoots from the back of an elephant, and lasts. Slow; weak to spearmen and skirmishers.",
        Repeater => "Looses heavy volleys at short intervals.",
        Monk => "Converts enemy units, even ships and siege, and carries relics to your monastery. Slow and fragile.",
        Sheep | Goat | Pig | Turkey | Llama => "Send villagers to eat it, or walk it to the town center.",
        Cow | Buffalo => "Costs more food than small livestock and gives far more back.",
        Deer | Ibex | Zebra | Ostrich => "Villagers hunt it with thrown spears. The herd runs from the first one: drop off the food close by.",
        Boar => "Charges whoever strikes it. Hunt it with four villagers or more; it gives much food.",
        Elephant => "An enormous store of food that kills a careless party. Bring ten villagers or more, or let soldiers fell it.",
        Wolf | Lion | Tiger | Panther => "Attacks people who come near its den and gives no food. A few soldiers deal with it.",
        Bear => "Attacks people who come near its den. A few soldiers deal with it, and villagers can eat it then.",
        TradeCart => "Carries goods between your market and an ally's: the longer the way, the more gold for you, and a share for the ally. Guard it, robbers take the load.",
        FishingShip => "Gathers fish. Leave some alive: shoals breed.",
        Galley => "Ranged warship. Beats fire ships at a distance.",
        FireShip => "Short-ranged; burns galleys up close.",
        DemoShip => "Explodes on contact.",
        CannonGalleon => "Brings down castles and towers from beyond their reach. Slow, and helpless against ships that come close: give it an escort.",
        Transport => "Carries people and engines over the water, and loses them all if it sinks. Right-click it to go aboard, and right-click a shore with it to land.",
        House => "Room for 5 people.",
        Mill => "Drop-off for food. Researches farming.",
        LumberCamp => "Drop-off for wood. Place it beside a forest; trees slowly regrow while some still stand.",
        MiningCamp => "Drop-off for gold and stone. After Deep Mining it can triple seams that are still active.",
        Farm => "Steady food. Replants itself while you have wood.",
        Pasture => "Breeds livestock for food. Send the animals to your town center; thieves can steal them.",
        Dock => "Builds ships and takes in fish. Must straddle the shore.",
        Market => "Trade goods at prices set by what all players hoard and use, and send carts to the markets of allies.",
        Blacksmith => "Researches weapons and armour.",
        University => "Researches ballistics, chemistry, stronger walls and towers, and whatever else can be worked out on paper.",
        TownCenter => "Trains villagers, advances ages, takes in everything.",
        Barracks => "Trains infantry.", ArcheryRange => "Trains archers.", Stable => "Trains cavalry.", SiegeWorkshop => "Builds siege engines.",
        Monastery => "Trains monks. Every relic they bring here earns gold for as long as it stands.", Tower => "Shoots enemies and claims land.", BombardTower => "A gun behind stone: one heavy ball at a time. Good against ships and engines.", Castle => "Mighty fortress. Trains your unique unit, trebuchets and petards.",
        Stronghold => "A small castle that trains your special unit.", TradingPost => "Brings in goods by itself.", Caravanserai => "Heals units and hurries trade carts.",
        Embassy => "Goes in an ally's town. While it stands, you can train that ally's special unit, up to a limit.",
        King => "Lose him and you are out. He cannot fight, but castles, towers and town centers take him in.",
        Wonder => "Finish it and keep it standing for ten minutes to win. Everybody sees where it is, and how long it has left.",
        Camp => "Shelter in an ally's town for up to 20 people. Takes in everything. Build a town center to be on your own again.",
        Palisade => "Cheap early wall. Drag to draw a line.", Wall => "Stone wall. Drag to draw a line.", Gate => "Opens by itself for you and your allies. Place it over your own wall, or on open ground.",
        PalisadeGate => "Timber gate that opens by itself for you and your allies. Place it over your own palisade, or on open ground.",
    }
}

pub fn unit_tip(st: &Stats, verb: &str) -> Vec<(String, Color)> {
    let mut v = vec![(format!("{verb} {}", st.name), GOLD_C), (cost_text(&st.cost), INK)];
    if st.atk > 0 {
        let range = if st.range > 0 { format!(", range {:.0}", st.range as f32 / 10.0) } else { String::new() };
        v.push((format!("Health {}, attack {}{range}, armour {}/{}", st.hp, st.atk, st.armor[0], st.armor[1]), DIM));
        if st.aim < 100 { v.push((format!("Accuracy {}% at full range, better up close", st.aim), DIM)) }
    }
    v
}

/// What is missing before a kind can be made.
fn wants(p: &Player, k: Kind) -> (String, Color) {
    let age = p.stats[k as usize].age;
    (format!("Needs {}", match key(k) { Some(t) if age <= p.age => tech_name(p.civ, t), _ => format!("the {}", AGES[age as usize]) }), BAD)
}

fn slots(g: &Game, art: &Art) -> Vec<Slot> {
    let mut v: Vec<Slot> = vec![];
    let p = g.mine();
    let built = |k: Kind| art.building(p.civ, k, p.age, 0);
    let spr = |k: Kind| if k == Kind::Tower { front(art, &g.w, k, g.me, 0, 0) } else if k == Kind::Farm { art.get("i_plough") } else if k.is_building() { built(k) } else { portrait(art, sheet_at(k, p.done), k) };
    let line = |s: &str| (s.to_string(), DIM);
    let garrison = |at: usize| Slot { at, spr: built(Kind::Tower), tip: vec![("Garrison".into(), GOLD_C), line("Click one of your town centers, castles or watch towers, or right-click it with Alt held. Units inside are safe and heal; archers and villagers add arrows. Riders fit only in castles, siege nowhere. People on foot can ride in a siege tower")], on: true, lit: g.aiming == Some(Aim::Garrison), cost: [0; 4], act: Do::Aim(Aim::Garrison) };
    let give = |v: &mut Vec<Slot>| if g.allies() { v.push(Slot { at: 9, spr: art.get("i_give"), tip: vec![("Give to an ally".into(), GOLD_C), line("Click a unit or building of an ally, or its name in the list. The units are theirs for good, and need housing there")], on: true, lit: g.aiming == Some(Aim::Donate), cost: [0; 4], act: Do::Aim(Aim::Donate) }) };
    let vills = g.own(|e| e.kind == Kind::Villager);
    let units = g.own(|e| !e.kind.is_building());
    let sites = g.own(|e| e.kind.is_building() && e.done);
    if !vills.is_empty() && vills.len() == units.len() {
        match g.page {
            Page::Main => {
                v.push(Slot { at: 0, spr: art.get("i_build"), tip: vec![("Economic buildings".into(), GOLD_C)], on: true, lit: false, cost: [0; 4], act: Do::Page(Page::Economy) });
                v.push(Slot { at: 1, spr: art.get("i_military"), tip: vec![("Military buildings".into(), GOLD_C)], on: true, lit: false, cost: [0; 4], act: Do::Page(Page::Military) });
                v.push(Slot { at: 5, spr: art.get("i_stop"), tip: vec![("Stop".into(), GOLD_C)], on: true, lit: false, cost: [0; 4], act: Do::Stop });
                v.push(garrison(6));
                give(&mut v);
                v.push(Slot { at: 14, spr: art.get("i_delete"), tip: vec![("Dismiss".into(), GOLD_C), line("Frees population")], on: true, lit: false, cost: [0; 4], act: Do::Delete });
            }
            pg => {
                let list = if pg == Page::Economy { &ECONOMY[..] } else { &MILITARY[..] };
                for (i, &k) in list.iter().enumerate().filter(|x| civ_has(p.civ, *x.1) && (*x.1 != Kind::Wonder || g.w.rules.victory == Victory::Standard)) {
                    let st = &p.stats[k as usize];
                    let mut tip = unit_tip(st, "Build");
                    tip.push((own_of(p.civ, k).map_or(counsel(k), |o| o.about).into(), INK));
                    let early = g.w.early(g.me, k);
                    if early { tip.push(wants(p, k)) }
                    v.push(Slot { at: i, spr: spr(k), tip, on: !early, lit: g.placing == Some(k), cost: st.cost, act: Do::Place(k) });
                }
                v.push(Slot { at: 14, spr: art.get("i_back"), tip: vec![("Back".into(), GOLD_C)], on: true, lit: false, cost: [0; 4], act: Do::Page(Page::Main) });
            }
        }
        return v;
    }
    if !units.is_empty() {
        let melee = units.iter().any(|i| { let s = g.w.stat(g.w.get(*i).unwrap()); s.range == 0 && s.class & (class::INF | class::MCAV) != 0 });
        let every = |f: &dyn Fn(&Ent) -> bool| units.iter().all(|i| f(g.w.get(*i).unwrap()));
        let cap = units.iter().any(|i| g.w.get(*i).unwrap().capture);
        v.push(Slot { at: 0, spr: art.get("i_attack"), tip: vec![("Attack-move".into(), GOLD_C), line("Click a place: the troops fight whatever they meet on the way")], on: true, lit: g.aiming == Some(Aim::Attack), cost: [0; 4], act: Do::Aim(Aim::Attack) });
        v.push(Slot { at: 1, spr: art.get("i_stop"), tip: vec![("Stop".into(), GOLD_C)], on: true, lit: false, cost: [0; 4], act: Do::Stop });
        for (at, icon, s, name, what) in [
            (2, "i_hold", Stance::Hold, "Hold ground", "Stop here and never chase. Spearmen brace against charges, and lines keep their flanks covered"),
            (6, "i_forge", Stance::Aggressive, "Aggressive", "Attack enemies on sight and pursue them"),
            (7, "i_infarmor", Stance::Defensive, "Defensive", "Chase only a short way, then return to the post"),
            (8, "i_idle", Stance::Passive, "Passive", "Fight only when told to attack somebody"),
        ] { v.push(Slot { at, spr: art.get(icon), tip: vec![(name.into(), GOLD_C), line(what)], on: true, lit: every(&|e| e.stance == s), cost: [0; 4], act: Do::Stance(s) }) }
        v.push(Slot { at: 4, spr: art.get("i_rotate"), tip: vec![("Patrol".into(), GOLD_C), line("Click a place: the troops go back and forth between here and there, fighting whatever they meet")], on: true, lit: g.aiming == Some(Aim::Patrol) || every(&|e| e.patrol), cost: [0; 4], act: Do::Aim(Aim::Patrol) });
        v.push(garrison(5));
        give(&mut v);
        let (holds, aboard) = units.iter().map(|i| g.w.get(*i).unwrap()).fold((0, 0), |n, e| (n.0 + g.w.room(e), n.1 + e.guests.len()));
        if holds > 0 {
            let places = || (format!("{aboard} of {holds} places taken"), INK);
            v.push(Slot { at: 3, spr: art.get(crate::orders::ASHORE), tip: vec![("Land the passengers".into(), GOLD_C), places(), line("Click a place on land: the ship sails to the nearest shore and lets everybody off. Right-clicking the land does the same")], on: aboard > 0, lit: g.aiming == Some(Aim::Unload), cost: [0; 4], act: Do::Aim(Aim::Unload) });
            if units.len() == 1 { v.push(Slot { at: 12, spr: art.get(crate::orders::ABOARD), tip: vec![("Everybody off here".into(), GOLD_C), places(), line("Only beside open land. Click a picture in the panel to let off just one")], on: aboard > 0 && !g.w.shore(g.w.get(units[0]).unwrap()).is_empty(), lit: false, cost: [0; 4], act: Do::Release(0) }) }
        }
        if units.len() > 1 {
            for (at, s, name, what) in [
                (10, Shape::Line, "Line formation", "A broad front: melee first, then archers, siege last. Every group marches at the speed of its slowest member"),
                (11, Shape::Box, "Box formation", "As deep as it is wide, for narrow ground"),
                (12, Shape::Loose, "Loose formation", "Twice the distance between units, so that boulders hit fewer of them"),
            ] { v.push(Slot { at, spr: art.get("i_hold"), tip: vec![(name.into(), GOLD_C), line(what)], on: true, lit: every(&|e| e.shape == s), cost: [0; 4], act: Do::Form(s) }) }
            v.push(Slot { at: 13, spr: art.get("i_back"), tip: vec![("Scatter".into(), GOLD_C), line("Everybody runs outward at once, out from under boulders and volleys already in the air")], on: true, lit: false, cost: [0; 4], act: Do::Scatter });
        }
        if let Some(n) = units.iter().map(|i| g.w.get(*i).unwrap()).filter(|e| room(e.kind) > 0).map(|e| e.guests.len()).reduce(|a, b| a + b) {
            v.push(Slot { at: 3, spr: art.get("i_back"), tip: vec![("Let everybody out".into(), GOLD_C), (format!("{n} on board"), INK), line("They step out here. To take them over an enemy wall, right-click the wall")], on: n > 0, lit: false, cost: [0; 4], act: Do::Release(0) });
        } else if melee {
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
    // Units an embassy allows come after one's own.
    let (own, others): (Vec<Kind>, Vec<Kind>) = trains(e.kind).iter().filter(|k| !k.is_livestock() || g.w.may_train(g.me, **k)).partition(|k| civ_has(p.civ, **k));
    for k in own.into_iter().chain(others) {
        let embassies = if civ_has(p.civ, k) { 0 } else { g.w.embassies(g.me, k) };
        if embassies == 0 && !civ_has(p.civ, k) { continue }
        let left = if embassies == 0 { 1 } else { g.w.legion(g.me, k, embassies) };
        let st = &p.stats[k as usize];
        let early = g.w.early(g.me, k);
        let mut tip = unit_tip(st, "Train");
        tip.push((counsel(k).into(), INK));
        if early { tip.push(wants(p, k)) } else { tip.push(line("Shift-click for five. They queue up, and right-click sets where they gather")) }
        if embassies > 0 { tip.push((format!("Through your embassy: {} of {}", embassies * p.eco.legion - left, embassies * p.eco.legion), if left > 0 { GOOD } else { BAD })) }
        if k == Kind::TradeCart {
            let best = g.w.iter().filter(|m| m.kind == Kind::Market && m.done && m.owner != g.me && !g.w.hostile(m.owner, g.me)).map(|m| (g.w.worth(g.me, e, m), m.owner)).max();
            tip.push(match best { Some((n, q)) if n > 0 => (format!("From here to {}: {n} gold a trip", g.name(q)), GOOD), Some(_) => ("The markets of your allies are too close to trade with".into(), BAD), None => ("No ally has a market yet".into(), BAD) });
        }
        v.push(Slot { at, spr: spr(k), tip, on: !early && left > 0, lit: false, cost: st.cost, act: Do::Train(k) });
        at += 1;
    }
    if room(e.kind) > 0 {
        let inside = e.guests.len();
        v.push(Slot { at: 12, spr: art.get("i_back"), tip: vec![("Let everybody out".into(), GOLD_C), (format!("{inside} of {} places taken", room(e.kind)), INK), line("Click a picture in the panel to let out just one")], on: inside > 0, lit: false, cost: [0; 4], act: Do::Release(0) });
        if !trains(e.kind).is_empty() {
            let on = e.rally.is_some_and(|r| g.w.map.occ[g.w.map.tile_at(r.0, r.1)] == e.id);
            v.push(Slot { at: 13, spr: art.get("i_flag"), tip: vec![("Gather inside".into(), GOLD_C), line("New units stay in the building while there is room. Right-clicking the building itself does the same")], on: true, lit: on, cost: [0; 4], act: Do::Muster(!on) });
        }
    }
    match e.kind {
        Kind::TownCenter => v.push(Slot { at: 11, spr: art.get("i_bell"), tip: if p.bell { vec![("Back to work".into(), GOLD_C), line("Sends every villager back to what he was doing when the bell rang")] } else { vec![("Ring the town bell".into(), GOLD_C), line("Villagers drop their work and run to the nearest town center, castle or tower with room. Ring again to send them back to it")] }, on: true, lit: p.bell, cost: [0; 4], act: Do::Bell(!p.bell) }),
        Kind::MiningCamp if p.done.has(DEEP_MINING) => {
            let seams = g.w.deep_seams(e.id).len();
            let tip = vec![("Sink a deep mine".into(), GOLD_C), (cost_text(&DEEP_COST), INK), (format!("{} {seams} active seams near this camp. A seam mined out before the work ends is lost.", if p.eco.drain > 0 { "Quadruples" } else { "Triples" }), INK)];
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
    // Technologies take the cells that are left: those to be had now first, then those of later ages.
    let open = |i: &usize| { let t = &TECHS[*i]; t.at == e.kind && !p.done.has(*i) && !p.pending.has(*i) && civ_tech(p.civ, *i) && t.req.is_none_or(|r| p.done.has(r as usize)) && (*i > 2 || p.age as usize == *i) };
    let mut techs: Vec<usize> = (0..TECHS.len()).filter(open).collect();
    techs.sort_by_key(|&i| TECHS[i].age > p.age);
    let mut free: Vec<usize> = (if at > 0 { 5 } else { 0 }..14).chain(0..5).filter(|c| !v.iter().any(|s| s.at == *c)).collect();
    // What does not fit is on a second page.
    let rest = if techs.len() > free.len() { techs.split_off(free.len() - 1) } else { vec![] };
    let second = !rest.is_empty() && g.page != Page::Main;
    if second { (techs, free) = (rest, (0..14).collect()); v.clear() }
    else if !rest.is_empty() { v.push(Slot { at: free.pop().unwrap(), spr: art.get("i_upgrade"), tip: vec![("More technologies".into(), GOLD_C)], on: true, lit: false, cost: [0; 4], act: Do::Page(Page::Economy) }) }
    for (i, at) in techs.into_iter().zip(free) {
        let t = &TECHS[i];
        let mut tip = vec![(tech_name(p.civ, i), GOLD_C), (cost_text(&p.price(i)), INK), (t.desc.into(), INK)];
        tip.extend(crowned(i).map(|c| (c.1.to_string(), c.0)));
        if i < 3 { tip.push((format!("Needs two different {} buildings (you have {})", AGES[i], g.w.age_buildings(g.me).min(2)), if g.w.age_buildings(g.me) >= 2 { GOOD } else { BAD })) }
        else if t.age > p.age { tip.push((format!("Needs the {}", AGES[t.age as usize]), BAD)) }
        v.push(Slot { at, spr: tech_picture(art, p.civ, i).0, tip, on: g.w.can_research(g.me, i), lit: i < 3, cost: p.price(i), act: Do::Research(i) });
    }
    if second { v.push(Slot { at: 14, spr: art.get("i_back"), tip: vec![("Back".into(), GOLD_C)], on: true, lit: false, cost: [0; 4], act: Do::Page(Page::Main) }); return v }
    v.push(Slot { at: 14, spr: art.get("i_delete"), tip: vec![("Demolish".into(), GOLD_C)], on: true, lit: false, cost: [0; 4], act: Do::Delete });
    v
}

/// The mark of a people's own two technologies: a silver crown in the Castle Age, a gold one in the Imperial Age.
pub fn crowned(i: usize) -> Option<(Color, &'static str)> {
    let t = &TECHS[i];
    (t.civs.count_ones() == 1).then(|| if t.age < 3 { (SILVER_C, "Silver crown: your people's own technology of the Castle Age") } else { (GOLD_C, "Gold crown: your people's own technology of the Imperial Age") })
}

/// Draws that crown in the upper left corner of the picture `r`, if `i` wears one, and chevrons at the lower right of a step in a unit's line.
pub fn badges(art: &mut Art, r: Rect, civ: usize, i: usize, light: f32) {
    let k = r.w / 46.0;
    if tech_picture(art, civ, i).1 { let up = art.get("i_upgrade"); art.icon(up, Rect::new(r.x + 28.0 * k, r.y + r.h - 22.0 * k, 17.0 * k, 21.0 * k), WHITE, light) }
    let Some((c, _)) = crowned(i) else { return };
    for (grow, c) in [(1.6, BLACK), (0.0, c)] {
        let at = |x: f32, y: f32| vec2(r.x + x * k, r.y + y * k);
        for (x, top) in [(5.0, 4.0), (11.0, 2.0), (17.0, 4.0)] {
            art.poly([at(x, top - grow * 1.6), at(x + 3.5 + grow, 14.0), at(x, 14.0), at(x - 3.5 - grow, 14.0)], c);
        }
        art.rect(r.x + (2.5 - grow) * k, r.y + (11.5 - grow) * k, (17.0 + 2.0 * grow) * k, (4.0 + 2.0 * grow) * k, c);
    }
}

fn perform(g: &mut Game, act: Do, audio: &mut Audio) {
    let shift = keys::shift();
    audio.play(Sfx::Click, 0.5);
    match act {
        Do::Page(p) => g.page = p,
        Do::Place(k) => g.placing = Some(k),
        Do::Train(kind) => {
            // Spread orders over the selected buildings with the shortest queues.
            let mut at: Vec<(usize, u32)> = g.own(|e| e.done && trains(e.kind).contains(&kind)).iter().map(|i| (g.w.get(*i).unwrap().prod.len(), *i)).collect();
            if !g.afford(&g.mine().stats[kind as usize].cost) { return g.say(format!("Not enough resources: {}", called(g.mine().civ, kind)), BAD) }
            for _ in 0..if shift { 5 } else { 1 } {
                at.sort_unstable();
                if let Some(b) = at.first_mut() { b.0 += 1; g.out.push(Command::Train { at: b.1, kind, n: 1 }) }
            }
        }
        Do::Research(i) => {
            if !g.afford(&g.mine().price(i)) { return g.say(format!("Not enough resources for {}", tech_name(g.mine().civ, i)), BAD) }
            let at = g.own(|e| e.done && e.kind == TECHS[i].at).into_iter().min_by_key(|id| g.w.get(*id).unwrap().prod.len());
            if let Some(at) = at { g.out.push(Command::Research { at, tech: i as u8 }) }
        }
        Do::Deep(at) => if g.afford(&DEEP_COST) { g.out.push(Command::DeepMine { at }) } else { g.say("Not enough resources for a deep mine".into(), BAD) },
        Do::Aim(a) => g.aiming = if g.aiming == Some(a) { None } else { Some(a) },
        Do::Stop => g.order(Act::Stop, false),
        Do::Stance(s) => g.order(Act::Stance(s), false),
        Do::Form(s) => g.order(Act::Form(s), false),
        Do::Scatter => g.order(Act::Scatter, false),
        Do::Bell(on) => { audio.play(if on { Sfx::Horn } else { Sfx::Done }, 0.8); g.out.push(Command::Bell(on)) }
        Do::Release(who) => for at in g.own(|e| !e.guests.is_empty()) { g.out.push(Command::Release { at, who }) },
        Do::Muster(inside) => for at in g.own(|e| e.done && room(e.kind) > 0 && !trains(e.kind).is_empty()) {
            let e = g.w.get(at).unwrap();
            let out = if inside { 0 } else { BASE[e.kind as usize].size * FP / 2 + FP };
            g.out.push(Command::Rally { at, x: e.x + out, y: e.y + out })
        },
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
    if let Some(mut t) = g.tree.take() {
        match t.draw(ui, art, Some(g)) { Pick::Stay => g.tree = Some(t), Pick::Close => {}, Pick::Show(k) => g.go_to(k.name(), false) }
        return;
    }
    let (sw, sh, s) = (screen_width(), screen_height(), ui.s);
    let team = TEAM[g.me as usize % 8];
    let rep = g.mine().res;
    let (counts, idle) = g.counts;

    // Where the guide of the first match points, below all panels.
    let spot = g.guide.as_ref().filter(|_| g.ended.is_none()).map_or(Spot::Nothing, |u| u.spot(g));
    if let Spot::Place(p) = spot { guide::point(art, g, p, s); art.layer() }

    // ---- Top bar ----
    let bar_h = 38.0 * s;
    ui.panel(art, Rect::new(0.0, 0.0, sw, bar_h));
    let mut x = 12.0 * s;
    for r in 0..4 {
        let i = art.get(RES[r]);
        art.icon(i, Rect::new(x, 6.0 * s, 26.0 * s, 26.0 * s), WHITE, 1.0);
        art.text(&rep[r].to_string(), x + 31.0 * s, 26.0 * s, 20.0 * s, INK, true);
        art.text(&counts[r].to_string(), x + 37.0 * s + art.width(&rep[r].to_string(), 20.0 * s, true), 26.0 * s, 14.0 * s, DIM, false);
        let price = if r == sim::GOLD { "Currency".to_string() } else { format!("Market price {} gold per 100", g.w.market.price[r]) };
        ui.hint(Rect::new(x, 0.0, 100.0 * s, bar_h), [(RES_NAME[r].to_string(), GOLD_C), (format!("{} gathering", counts[r]), INK), (price, DIM)]);
        x += 106.0 * s;
    }
    let (pop, cap, age, done) = { let p = g.mine(); (p.pop, p.cap, p.age, p.civ) };
    let i = art.get("i_pop");
    art.icon(i, Rect::new(x, 6.0 * s, 26.0 * s, 26.0 * s), team, 1.0);
    art.text(&format!("{pop}/{cap}"), x + 31.0 * s, 26.0 * s, 20.0 * s, if pop >= cap { BAD } else { INK }, true);
    ui.hint(Rect::new(x, 0.0, 100.0 * s, bar_h), [("Population".to_string(), GOLD_C), (if g.w.exile(g.me) { format!("Guests of an ally: {} at most, until you have a town center again.", g.mine().eco.refuge) } else { format!("Limit {} per player. Houses hold 5, town centers 10, castles 20.", g.w.pop_limit) }, INK)]);
    x += 112.0 * s;
    let r = Rect::new(x, 5.0 * s, 28.0 * s, 28.0 * s);
    let idle_spr = art.get("i_idle");
    if ui.icon(art, r, idle_spr, team, idle > 0, idle > 0) { g.idle(|e| e.kind == Kind::Villager) }
    if idle > 0 { art.text(&idle.to_string(), x + 32.0 * s, 26.0 * s, 18.0 * s, GOLD_C, true); }
    ui.hint(r, [("Idle villagers".to_string(), GOLD_C), (format!("Press {} to cycle through them", keys::label(cfg, "idle")), INK)]);
    x += 62.0 * s;
    let named = (art.width(AGES[age as usize], 19.0 * s, true) + 12.0 * s).max(132.0 * s);
    let next = coming_age(&g.w, g.me);
    art.text(AGES[age as usize], x, if next.is_some() { 21.0 } else { 26.0 } * s, 19.0 * s, GOLD_C, true);
    if let Some((_, k, _)) = next { strip(art, x, 27.5 * s, named - 14.0 * s, 6.0 * s, 1.0, k, Some(GOOD)) }
    let soon = next.map(|(t, _, left)| (format!("{}: {}", AGES[t + 1], clock(left)), GOOD));
    ui.hint(Rect::new(x, 0.0, named - 12.0 * s, bar_h), soon.into_iter().chain([(CIVS[done].name.to_string(), GOLD_C)]).chain(CIVS[done].bonuses.iter().map(|b| (b.to_string(), INK))).chain([(format!("Lacks {}", crate::civs::lacks(done)), DIM)]));
    x += named;
    // Who holds the land, as one strip.
    let menu_w = 74.0 * s;
    let right = sw - menu_w - 118.0 * s;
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
    let b = Rect::new(sw - menu_w - 34.0 * s, 5.0 * s, 28.0 * s, 28.0 * s);
    let tree = art.get("i_tree");
    if ui.icon(art, b, tree, WHITE, true, false) { g.tree = Some(Tree::of(g, g.me)) }
    ui.hint(b, [(format!("Technology tree ({})", keys::label(cfg, "tree")), GOLD_C), ("Every unit and upgrade, what leads to it and what you have".to_string(), INK)]);

    // ---- Bottom panels ----
    let h = 172.0 * s;
    let cell = 50.0 * s;
    let grid = Rect::new(0.0, sh - h, cell * 5.0 + 20.0 * s, h);
    let mini_r = 150.0 * s;
    let mini_box = Rect::new(sw - mini_r * 2.0 - 16.0 * s, sh - mini_r - 14.0 * s, mini_r * 2.0 + 16.0 * s, mini_r + 14.0 * s);
    ui.panel(art, grid);
    let acts = if g.viewer() { vec![] } else { slots(g, art) };
    let typing = ui.focus != 0;
    let (mut chosen, now) = (None, get_time());
    // Special units share one letter: the first keeps it.
    let mut names: Vec<(usize, String)> = vec![];
    for a in &acts { let n = a.act.name(); let n = if names.iter().any(|m| m.1 == n) { String::new() } else { n }; names.push((a.at, n)) }
    let card = keys::card(cfg, &names);
    for (a, label) in acts.iter().zip(&card) {
        let r = Rect::new(10.0 * s + (a.at % 5) as f32 * cell, grid.y + 11.0 * s + (a.at / 5) as f32 * cell, cell - 4.0 * s, cell - 4.0 * s);
        let rich = g.afford(&a.cost);
        let hit = if let Do::Form(shape) = a.act {
            let hit = ui.toggle(art, r, "", a.on, a.lit);
            // Where the men stand, seen from above.
            let (across, deep, gap) = match shape { Shape::Line => (5, 2, 7.0), Shape::Box => (3, 3, 7.0), Shape::Loose => (3, 2, 13.0) };
            for i in 0..across * deep {
                let at = |n: i32, of: i32| (n as f32 - (of - 1) as f32 / 2.0) * gap * s;
                art.rect(r.x + r.w / 2.0 + at(i % across, across) - 2.0 * s, r.y + r.h / 2.0 + at(i / across, deep) - 2.0 * s, 4.0 * s, 4.0 * s, INK);
            }
            hit
        } else { ui.icon(art, r, a.spr, team, a.on, a.lit) };
        if let Do::Research(i) = a.act { badges(art, r, g.mine().civ, i, 1.0) }
        if hit { chosen = Some(a.act) }
        if a.on && !rich { art.rect(r.x + 2.0, r.y + 2.0, r.w - 4.0, r.h - 4.0, Color::new(0.35, 0.0, 0.0, 0.35)) }
        art.text(label, r.x + 4.0 * s, r.y + r.h - 4.0 * s, 13.0 * s, GOLD_C, false);
        if a.on && !typing && !g.menu && keys::pressed_text(label) { chosen = Some(a.act) }
        let mut tip = a.tip.clone();
        if !label.is_empty() { tip[0].0 += &format!("  ({label})") }
        if a.on && !rich { tip.push(("Not enough resources".into(), BAD)) }
        ui.hint(r, tip);
        if matches!(spot, Spot::Button(n) if n == a.act.name() || n == guide::AGE_UP && matches!(a.act, Do::Research(0))) { art.frame_rect(r, (3.0 + 2.0 * (now * 5.0).sin() as f32) * s, GOLD_C) }
    }
    if let Some(a) = chosen { perform(g, a, audio) }

    // ---- Selection ----
    let info = Rect::new(grid.w + 4.0 * s, sh - h, (mini_box.x - grid.w - 8.0 * s).min(620.0 * s), h);
    group_chips(g, ui, art, info);
    let groups = by_kind(g);
    if g.market && g.w.can_trade(g.me) { market_panel(g, ui, art, audio, info) } else if !groups.is_empty() { selection_panel(g, ui, art, audio, info, &groups) } else if let Some(t) = g.sel_res { seam_panel(g, ui, art, info, t) } else if g.market {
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
    if let Spot::Place(p) = spot { art.ring(to_mini(p.x, p.y), (8.0 + 4.0 * (now * 5.0).sin() as f32) * s, 2.0 * s, GOLD_C) }
    for (born, at, c) in g.signals() { art.ring(to_mini(at.x, at.y), 3.0 + ((g.view.time - born) as f32 * 1.4).fract() * 16.0, 2.5, c) }
    let flag = Rect::new(mini_box.x + 8.0 * s, mini_box.y + 8.0 * s, 34.0 * s, 34.0 * s);
    if !g.viewer() {
        let i = art.get("i_flag");
        if ui.icon(art, flag, i, team, true, g.talk.aiming) { g.talk.aiming = !g.talk.aiming }
        ui.hint(flag, [(format!("Signal  ({})", keys::label(cfg, "signal")), GOLD_C), ("Then click a place on the map or here: your allies see it flash and hear a horn".to_string(), INK)]);
    }
    if matches!(g.link, Link::Net { .. }) && !g.viewer() {
        let b = Rect::new(mini_box.x + mini_box.w - 58.0 * s, mini_box.y + 8.0 * s, 50.0 * s, 28.0 * s);
        if ui.button(art, b, "Chat", true) { talk::open(g, ui, false) }
        ui.hint(b, [(format!("Chat  ({}, to allies {})", keys::label(cfg, "chat"), keys::label(cfg, "chat_allies")), GOLD_C), ("Also shows what was said, and mutes players".to_string(), INK)]);
    }
    if ui.over(mini_box) && ui.focus == 0 && !(ui.over(flag) && !g.viewer()) {
        let d = ui.mouse - c;
        let (a, b) = (d.x / rad, d.y / rad * 2.0);
        let (tx, ty) = (((a + b + 1.0) / 2.0 * n).clamp(0.0, n - 1.0), ((b - a + 1.0) / 2.0 * n).clamp(0.0, n - 1.0));
        // On release, or the button still held would move the view next.
        if g.talk.aiming { if is_mouse_button_released(MouseButton::Left) { g.signal(vec2(tx, ty), audio) } } else if is_mouse_button_down(MouseButton::Left) { g.focus(tx, ty) }
        if is_mouse_button_pressed(MouseButton::Right) && !g.viewer() {
            let shift = keys::shift();
            g.order(Act::Move { x: (tx * FP as f32) as i32, y: (ty * FP as f32) as i32, fx: 0, fy: 0, attack: g.aiming == Some(Aim::Attack), width: 0 }, shift);
        }
    }

    // ---- Scoreboard ----
    let row = 21.0 * s;
    let np = g.w.players.len();
    // Whoever only watches also sees what everybody has.
    let wealth = g.viewer().then(|| holdings(&g.w));
    let (wide, head) = if wealth.is_some() { (WEALTH_W * s, row) } else { (0.0, 0.0) };
    let sb = Rect::new(sw - 238.0 * s - wide, mini_box.y - row * np as f32 - 16.0 * s - head, 238.0 * s + wide, row * np as f32 + 12.0 * s + head);
    ui.panel(art, sb);
    if wealth.is_some() { wealth_head(ui, art, vec2(sb.x + 6.0 * s, sb.y + 4.0 * s)) }
    let mut order: Vec<u8> = (0..np as u8).collect();
    order.sort_by_key(|&p| (g.w.players[p as usize].team, std::cmp::Reverse(g.w.score(p))));
    for (i, p) in order.into_iter().enumerate() {
        let r = Rect::new(sb.x + 6.0 * s, sb.y + 6.0 * s + head + i as f32 * row, sb.w - 12.0 * s, row);
        let pl = &g.w.players[p as usize];
        let ally = p != g.me && !g.w.hostile(p, g.me);
        let (alive, control, civ, tm) = (pl.alive, pl.control, pl.civ, pl.team);
        if ui.over(r) { art.rect(r.x, r.y, r.w, r.h, Color::new(1.0, 1.0, 1.0, 0.07)) }
        let away = net.is_some_and(|n| n.online >> p & 1 == 0) && g.w.players[p as usize].ai.is_none();
        let col = if alive { TEAM[p as usize % 8] } else { DIM };
        let name = format!("{}{}", g.name(p), if !alive { " (out)" } else if g.w.exile(p) { " (guest)" } else if away { " (away)" } else { "" });
        let gift = Rect::new(r.x, r.y + 1.0 * s, 24.0 * s, row - 2.0 * s);
        let gives = ally && alive && !g.viewer();
        let troops = if gives { g.own(|e| !e.kind.is_building()) } else { vec![] };
        art.text(&name, r.x + if !troops.is_empty() { 53.0 } else if gives { 27.0 } else { 4.0 } * s, r.y + 15.5 * s, 15.0 * s, col, false);
        let t = format!("{:.0}%", control as f32 / 10.0);
        let w = art.width(&t, 14.0 * s, false);
        // The connection, as wide as the name leaves room for.
        let seat = net.and_then(|n| n.room.as_ref()).and_then(|m| m.seats.get(p as usize)).filter(|x| x.ai == 0 && x.online && alive);
        if let Some(x) = seat {
            let left = r.x + if !troops.is_empty() { 53.0 } else if gives { 27.0 } else { 4.0 } * s + art.width(&name, 15.0 * s, false);
            let right = r.x + r.w - 66.0 * s - w;
            if right - left > 62.0 * s { ping(ui, art, vec2(right, r.y + 15.5 * s), x.ping, true) }
        }
        art.text(&t, r.x + r.w - 58.0 * s - w, r.y + 15.5 * s, 14.0 * s, DIM, false);
        let t = g.w.score(p).to_string();
        let w = art.width(&t, 15.0 * s, false);
        art.text(&t, r.x + r.w - 4.0 * s - w, r.y + 15.5 * s, 15.0 * s, INK, false);
        if let Some(h) = &wealth { wealth_row(g, art, vec2(r.x, r.y + 15.5 * s), s, p, h[p as usize]) }
        let mut tip = vec![(format!("{}, {} (team {})", g.name(p), CIVS[civ].name, tm + 1), GOLD_C), (format!("Controls {:.1}% of the land", control as f32 / 10.0), INK)];
        if let Some(x) = seat.filter(|x| x.ping > 0) { tip.push((format!("Connection: {} ms to the server and back", x.ping), INK)) }
        if g.w.treasure(p) > 0 { tip.push((format!("Keeps {} of {} relics", g.w.treasure(p), g.w.relics.len()), INK)) }
        if g.w.exile(p) { tip.push(("Lost the last town: lives with an ally until it has a town center again".into(), INK)) }
        tip.push((if g.aiming == Some(Aim::Donate) && ally { "Click to give the selected units" } else if g.viewer() { "Click to see what this player sees, again to go to the town" } else if p == g.me { "Click for your technology tree" } else if ally { "Click for your ally's technology tree" } else { "Click for what this people can develop and how to counter it" }.into(), GOOD));
        ui.hint(r, tip);
        if gives {
            let i = art.get("i_gold");
            ui.hint(gift, [(format!("Send resources to {}", g.name(p)), GOLD_C)]);
            // Selecting any building of the ally opens the tribute panel.
            if ui.icon(art, gift, i, WHITE, true, false) {
                let id = g.w.iter().find(|e| e.owner == p && e.kind.is_building()).map(|e| e.id);
                if id.is_some() { g.select(id, false) }
            }
            if !troops.is_empty() {
                let b = Rect::new(gift.x + 26.0 * s, gift.y, gift.w, gift.h);
                let i = art.get("i_give");
                ui.hint(b, [(format!("Give the selected units to {}", g.name(p)), GOLD_C), ("For good. They need housing there".to_string(), INK)]);
                if ui.icon(art, b, i, WHITE, true, false) || g.aiming == Some(Aim::Donate) && ui.over(r) && ui.click { ui.click = false; g.donate(&troops, p); g.aiming = None }
            }
        }
        if g.viewer() && p == g.me { art.frame_rect(r, 1.0, GOLD_C) }
        if ui.over(r) && ui.click {
            ui.click = false;
            if g.viewer() {
                // The first click shows the match through this player's eyes, the next goes to the town.
                if p == g.me && !g.watch { if let Some((x, y)) = g.w.iter().filter(|e| e.owner == p && e.kind.is_building()).max_by_key(|e| e.kind == Kind::TownCenter).map(|e| (e.x, e.y)) { g.focus(x as f32 / FP as f32, y as f32 / FP as f32) } }
                g.look_as(p, false)
            } else { g.tree = Some(Tree::of(g, p)) }
        }
    }

    let below = countdowns(g, ui, art, bar_h);

    // ---- Messages ----
    g.log.retain(|l| now - l.0 < 9.0);
    let made = making_strip(g, ui, art, bar_h + 6.0 * s).max(bar_h + if g.viewer() { 64.0 } else { 6.0 } * s);
    let (x, mut y) = (14.0 * s, made + 20.0 * s);
    for (t, m, c) in &g.log {
        let a = ((9.0 - (now - t)) as f32).min(1.0);
        for l in wrap(art, m, 17.0 * s, sw * 0.6) {
            art.text(&l, x + 1.0, y + 1.0, 17.0 * s, Color::new(0.0, 0.0, 0.0, a * 0.9), false);
            art.text(&l, x, y, 17.0 * s, Color { a, ..*c }, false);
            y += 22.0 * s;
        }
    }
    let mut note = String::new();
    match &g.link {
        _ if g.viewer() => {}
        Link::Local { paused: true, .. } if g.trial.is_none() || g.w.tick > 0 => note = format!("Paused. {} to go on", keys::label(cfg, "pause")),
        Link::Local { speed, .. } if *speed != 1.0 => note = format!("Speed {speed}x"),
        _ => {}
    }
    if let Some(p) = g.pause {
        let who = g.name(p.seat);
        note = if p.resuming { format!("Paused by {who}. Play goes on in {}", p.left) } else { format!("Paused by {who} ({} left)", clock(p.left as u32 * 20)) }
    }
    if g.behind > 20 { note = format!("Catching up: {} seconds to go", g.behind / 20) }
    if let Some(n) = net {
        if !n.connected() { note = "Connection lost. Reconnecting...".into() }
        if n.desync { note = "This match has drifted out of step. Please report it.".into() }
    }
    if g.talk.aiming { note = "Signal which place?".into() } else if g.placing.is_some_and(Kind::is_gate) { note = format!("{} or dragging turns the gate", keys::label(cfg, "rotate")) } else if g.placing.is_some_and(Kind::is_wall) { note = "Drag to draw the wall".into() } else if let Some(a) = g.aiming { note = match a { Aim::Attack => "Attack where?", Aim::Patrol => "Patrol to where?", Aim::Garrison => "Garrison which building or ship?", Aim::Unload => "Land the passengers where?", Aim::Donate => "Give to which ally?" }.into() }
    if !note.is_empty() {
        // Below the bar of who only watches.
        let (w, y) = (art.width(&note, 24.0 * s, true), bar_h + if g.viewer() { 84.0 } else { 40.0 } * s);
        art.text(&note, (sw - w) / 2.0 + 1.5, y + 1.5 * s, 24.0 * s, BLACK, true);
        art.text(&note, (sw - w) / 2.0, y, 24.0 * s, GOLD_C, true);
    }
    if g.stats {
        let mut l = vec![format!("{} fps, tick {:.1} ms, {} sprites, {} entities", get_fps(), g.step_ms, art.drawn, g.w.iter().count())];
        if let Some(n) = net { l.push(format!("round trip {:.0} ms, jitter buffer {:.0} ms", n.rtt_ms, n.playout.delay_ms())) }
        if let Some(a) = &g.advisor { l.push(a.status.clone()) }
        for (i, t) in l.iter().enumerate() { art.text(t, 14.0 * s, sh - h - 14.0 * s - (l.len() - 1 - i) as f32 * 19.0 * s, 15.0 * s, INK, false); }
    }
    art.drawn = 0;
    if g.viewer() { watch_bar(g, ui, art, cfg, bar_h) }
    if g.ended.is_none() { guide::panel(g, ui, art, cfg, below); crate::trials::panel(g, ui, art, cfg, below) }
    if g.ended.is_some() && !g.hide_end { end_panel(g, ui, art, net) }
    talk::panel(g, ui, art, cfg, sh - h);
    if g.menu { menu_panel(g, ui, art, audio, cfg, net) }
}

const HIGH_GROUND: &str = "High ground: +20% damage and longer shots against enemies below";

fn face(g: &Game, art: &Art, e: &Ent) -> Spr {
    if e.kind == Kind::Farm { art.get("i_plough") } else if e.kind.is_building() { front(art, &g.w, e.kind, e.owner, e.x, e.y) } else { portrait(art, crate::motion::look(&g.w, e), e.kind) }
}

/// How many ticks a player's building works on something.
fn takes(p: &Player, item: Item) -> i32 { GSEC * match item { Item::Unit(k) => p.stats[k as usize].time, Item::Tech(t) => TECHS[t as usize].time, Item::DeepMine => DEEP_TIME } }

fn item_face(art: &Art, p: &Player, item: Item) -> (Spr, String) {
    match item { Item::Unit(k) => (portrait(art, sheet_at(k, p.done), k), k.name().to_string()), Item::Tech(t) => (tech_picture(art, p.civ, t as usize).0, tech_name(p.civ, t as usize)), Item::DeepMine => (art.get("i_pick"), "Deep mine".into()) }
}

fn no_room(g: &Game) -> &'static str { if g.w.exile(g.me) { "Your host has room for no more" } else if g.mine().cap >= g.w.pop_limit as i32 { "The population limit is reached" } else { "Build more houses" } }

/// The first unit in a building's queue finds no room.
fn held_up(p: &Player, e: &Ent) -> bool { matches!(e.prod.front(), Some(Item::Unit(k)) if !k.is_livestock()) && p.pop >= p.cap && e.prog == 0 }

/// The age a player's town is working towards: its technology, how far it is, and the ticks left.
fn coming_age(w: &World, me: u8) -> Option<(usize, f32, u32)> {
    w.iter().filter(|e| e.owner == me).find_map(|e| {
        let (i, t) = e.prod.iter().enumerate().find_map(|(i, x)| match x { Item::Tech(t) if *t < 3 => Some((i, *t)), _ => None })?;
        let (need, had) = (takes(&w.players[me as usize], Item::Tech(t)), if i == 0 { e.prog } else { 0 });
        Some((t as usize, had as f32 / need.max(1) as f32, (need - had).max(0) as u32))
    })
}

/// Equal things in a row in one building's queue. `k` is how far the first of them is, none while they wait for their turn.
struct Making { at: u32, item: Item, n: usize, k: Option<f32>, left: u32, held: bool }

/// All that a player's buildings train and research. Ages have their own bar, and pastures breed by themselves.
fn making(w: &World, me: u8) -> Vec<Making> {
    let p = &w.players[me as usize];
    let mut all: Vec<Making> = vec![];
    for e in w.iter().filter(|e| e.owner == me && e.kind != Kind::Pasture) {
        let from = all.len();
        for (i, &item) in e.prod.iter().enumerate() {
            if matches!(item, Item::Tech(t) if t < 3) { continue }
            if let Some(m) = all[from..].last_mut().filter(|m| m.item == item) { m.n += 1; continue }
            let need = takes(p, item);
            all.push(Making { at: e.id, item, n: 1, k: (i == 0).then(|| e.prog as f32 / need.max(1) as f32), left: (need - e.prog).max(0) as u32, held: i == 0 && held_up(p, e) });
        }
    }
    all
}

/// The queues of all buildings at the upper left. A click selects the building and goes there. Returns where the strip ends.
fn making_strip(g: &mut Game, ui: &mut Ui, art: &mut Art, top: f32) -> f32 {
    let (s, all) = (ui.s, making(&g.w, g.me));
    if all.is_empty() { return top }
    let (size, x0) = (38.0 * s, 8.0 * s);
    // Leaves the middle to what is written there.
    let fits = |half: f32| ((screen_width() / 2.0 - half * s - x0) / size) as usize;
    let mut across = fits(170.0).clamp(4, 15);
    // Beside the bar of who only watches, or below it where that leaves no room.
    let mut top = top;
    if g.viewer() { let n = fits(if g.replay.is_some() { 326.0 } else { 262.0 }); if n >= 6 { across = n.min(15) } else { top += 62.0 * s } }
    let room = across * 3;
    let shown = if all.len() > room { room - 1 } else { all.len() };
    let cell = |i: usize| Rect::new(x0 + (i % across) as f32 * size, top + (i / across) as f32 * size, size - 2.0 * s, size - 2.0 * s);
    let mut go = None;
    for (i, m) in all[..shown].iter().enumerate() {
        let (r, (spr, name)) = (cell(i), item_face(art, g.mine(), m.item));
        ui.block(r);
        if ui.button(art, r, "", true) { go = Some(m.at) }
        art.bust(spr, Rect::new(r.x + 2.0 * s, r.y + 2.0 * s, r.w - 4.0 * s, r.h - 4.0 * s), tint(g.me), 1.0);
        if let Item::Tech(t) = m.item { badges(art, r, g.mine().civ, t as usize, 1.0) }
        let (veil, high) = if m.held { (Color::new(1.0, 0.6, 0.05, 0.5), 1.0) } else { (Color::new(0.1, 0.8, 0.2, 0.42), m.k.unwrap_or(0.0).clamp(0.0, 1.0)) };
        art.rect(r.x + 1.0, r.y + 1.0 + (r.h - 2.0) * (1.0 - high), r.w - 2.0, (r.h - 2.0) * high, veil);
        if matches!(m.item, Item::Unit(_)) {
            let n = m.n.to_string();
            art.text(&n, r.x + 4.0 * s, r.y + 16.0 * s, 17.0 * s, BLACK, true);
            art.text(&n, r.x + 3.0 * s, r.y + 15.0 * s, 17.0 * s, WHITE, true);
        }
        let how = if m.held { (no_room(g).to_string(), BAD) } else if m.k.is_some() { (format!("Done in {}", clock(m.left)), INK) } else { ("Waits for its turn".to_string(), INK) };
        ui.hint(r, [(name, GOLD_C), how, ("Click to go there".to_string(), DIM)]);
    }
    if shown < all.len() { let r = cell(shown); art.text(&format!("+{}", all.len() - shown), r.x + 4.0 * s, r.y + 25.0 * s, 17.0 * s, INK, true); }
    if let Some((id, x, y)) = go.and_then(|id| g.w.get(id)).map(|e| (e.id, e.x, e.y)) {
        g.select(vec![id], false);
        g.focus(x as f32 / FP as f32, y as f32 / FP as f32);
    }
    top + all.len().min(room).div_ceil(across) as f32 * size
}

/// The numbered groups in a row above the selection, and a "+" that makes the selection the next one.
fn group_chips(g: &mut Game, ui: &mut Ui, art: &mut Art, below: Rect) {
    g.muster();
    let (s, shift) = (ui.s, keys::shift());
    let size = 44.0 * s;
    let mut r = Rect::new(below.x, below.y - size - 6.0 * s, size, size);
    let modifier = if cfg!(target_os = "macos") { "Cmd" } else { "Ctrl" };
    for i in [1, 2, 3, 4, 5, 6, 7, 8, 9, 0] {
        // The strongest speaks for the group.
        let Some(e) = g.groups[i].iter().filter_map(|id| g.w.get(*id)).max_by_key(|e| (e.kind.is_military(), g.w.stat(e).hp, e.id)) else { continue };
        let (spr, n) = (face(g, art, e), g.groups[i].len());
        let lit = n == g.sel.len() && g.groups[i].iter().all(|id| g.sel.contains(id));
        ui.block(r);
        if ui.icon(art, r, spr, TEAM[g.me as usize % 8], true, lit) { if keys::ctrl() { g.group(i, shift) } else { g.recall(i, shift) } }
        art.text(&i.to_string(), r.x + 4.0 * s, r.y + 15.0 * s, 17.0 * s, GOLD_C, true);
        let t = n.to_string();
        art.text(&t, r.x + r.w - 4.0 * s - art.width(&t, 15.0 * s, true), r.y + r.h - 4.0 * s, 15.0 * s, WHITE, true);
        ui.hint(r, [(format!("Group {i}"), GOLD_C), (format!("Press {i} to select it, twice to go there"), INK), (format!("{modifier}+{i} makes the selection group {i}; with Shift it joins it"), DIM)]);
        r.x += size + 5.0 * s;
    }
    let mine = g.own(|_| true);
    let grouped = mine.iter().all(|id| g.groups.iter().any(|v| v.contains(id)));
    if let (false, Some(i)) = (grouped, [1, 2, 3, 4, 5, 6, 7, 8, 9, 0].into_iter().find(|i| g.groups[*i].is_empty())) {
        r = Rect { y: r.y + size * 0.3, w: size * 1.5, h: size * 0.7, ..r };
        ui.block(r);
        if ui.button(art, r, "+ Group", true) { g.group(i, false) }
        ui.hint(r, [(format!("Make this selection group {i} ({modifier}+{i})"), GOLD_C), (format!("Then press {i} to select it again, twice to go there"), INK)]);
    }
}

/// A tree, seam, bush or shoal picked with a click: what is left and how many of ours are at it.
fn seam_panel(g: &Game, ui: &mut Ui, art: &mut Art, r: Rect, t: usize) {
    use sim::map::*;
    ui.panel(art, r);
    let (s, m) = (ui.s, &g.w.map);
    let (name, tip) = match m.res[t] {
        R_TREE => ("Trees", "Select villagers and right-click it to cut wood."), R_GOLD => ("Gold", "Select villagers and right-click it to mine gold."),
        R_STONE => ("Stone", "Select villagers and right-click it to mine stone."), R_BERRY => ("Berries", "Select villagers and right-click it to gather food."),
        _ => ("Fish", "Select fishing ships and right-click it to fish."),
    };
    let pic = Rect::new(r.x + 12.0 * s, r.y + 12.0 * s, 78.0 * s, 78.0 * s);
    art.rect(pic.x, pic.y, pic.w, pic.h, Color::new(0.16, 0.14, 0.11, 1.0));
    art.icon(art.get(crate::orders::goods(m.res[t])), pic, WHITE, 1.0);
    let hands = g.w.iter().filter(|e| e.owner == g.me && matches!(e.order, Order::Gather { t: at, .. } if at as usize == t)).count();
    let x = pic.x + pic.w + 14.0 * s;
    art.text(name, x, r.y + 30.0 * s, 22.0 * s, GOLD_C, true);
    for (i, (l, c)) in [(format!("{} left", m.amount[t] / SC), INK), (match hands { 0 => "Nobody at work here".to_string(), n => format!("{n} at work here") }, if hands > 0 { GOOD } else { DIM }), (tip.to_string(), DIM)].into_iter().enumerate() {
        art.text(&l, x, r.y + (52.0 + 20.0 * i as f32) * s, 15.0 * s, c, false);
    }
}

fn selection_panel(g: &mut Game, ui: &mut Ui, art: &mut Art, audio: &mut Audio, r: Rect, groups: &[(Kind, Vec<u32>)]) {
    ui.panel(art, r);
    let s = ui.s;
    let total: usize = groups.iter().map(|x| x.1.len()).sum();
    if total > 1 {
        let shift = keys::shift();
        let cell = 60.0 * s;
        let mut pick = None;
        for (i, (k, ids)) in groups.iter().enumerate().take(((r.w - 20.0 * s) / cell) as usize * 2) {
            let per = ((r.w - 20.0 * s) / cell) as usize;
            let b = Rect::new(r.x + 10.0 * s + (i % per) as f32 * cell, r.y + 12.0 * s + (i / per) as f32 * (cell + 14.0 * s), cell - 6.0 * s, cell - 6.0 * s);
            let e = g.w.get(ids[0]).unwrap();
            let spr = face(g, art, e);
            if ui.icon(art, b, spr, tint(e.owner), true, false) { pick = Some((*k, shift)) }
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
    let spr = if e.kind == Kind::Farm { art.get("i_plough") } else if e.kind.is_building() { front(art, &g.w, e.kind, owner, e.x, e.y) } else { portrait(art, crate::motion::look(&g.w, &e), e.kind) };
    art.icon(spr, pic, tint(owner), 1.0);
    bar(art, pic.x, pic.y + pic.h + 5.0 * s, pic.w, e.hp as f32 / st.hp as f32, None);
    art.text(&format!("{} / {}", e.hp.max(0), st.hp), pic.x, pic.y + pic.h + 26.0 * s, 15.0 * s, INK, false);
    let tx = pic.x + pic.w + 14.0 * s;
    let mut y = r.y + 30.0 * s;
    let title = if e.captive > 0 { "Captive".to_string() } else { st.name.to_string() };
    art.text(&title, tx, y, 22.0 * s, GOLD_C, true);
    y += 20.0 * s;
    if owner == sim::world::NOBODY { art.text("Wild", tx, y, 15.0 * s, DIM, false); y += 20.0 * s }
    else if owner != g.me { art.text(&format!("{} ({})", g.name(owner), CIVS[g.w.players[owner as usize].civ].name), tx, y, 15.0 * s, tint(owner), false); y += 20.0 * s }
    if owner != g.me && !g.w.hostile(owner, g.me) && !g.viewer() { return tribute_panel(g, ui, art, audio, Rect::new(tx, y, r.x + r.w - tx - 10.0 * s, r.y + r.h - y - 8.0 * s), owner) }
    if st.atk > 0 {
        let range = if st.range > 0 { format!("   Range {:.0}", st.range as f32 / 10.0) } else { String::new() };
        let arrows = if owner == g.me && room(e.kind) > 0 { format!("   Arrows {}", g.w.volley(&e)) } else { String::new() };
        art.text(&format!("Attack {}{arrows}{range}   Armour {}/{}", st.atk, st.armor[0], st.armor[1]), tx, y, 15.0 * s, INK, false);
        y += 19.0 * s;
        if BASE[e.kind as usize].aim < 100 { art.text(&format!("Accuracy {}% at full range{}", st.aim, if st.lead > 0 { ", aims ahead of walkers" } else { "" }), tx, y, 15.0 * s, INK, false); y += 19.0 * s }
    }
    let h = g.w.edge(&e);
    let edge: Vec<String> = [(h.hp, "% health"), (h.atk, "% attack"), (h.hit, " attack")].into_iter().filter(|x| x.0 > 0).map(|(n, t)| format!("+{n}{t}")).chain((h.armor != [0; 2]).then(|| format!("+{}/{} armour", h.armor[0], h.armor[1]))).collect();
    if !edge.is_empty() && e.kind.beast().is_none() {
        art.text(&format!("Home ground: {}", edge.join(", ")), tx, y, 15.0 * s, GOOD, false);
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
    if e.kind.beast().is_some_and(|b| b.food > 0) || (e.kind == Kind::Farm && e.done) { art.text(&format!("{} food left", e.food / SC), tx, y, 15.0 * s, INK, false); y += 19.0 * s }
    if !e.done { art.text(&format!("Under construction: {}%", e.work * 100 / e.need.max(1)), tx, y, 15.0 * s, GOLD_C, false); return }
    if e.kind.is_gate() && !g.w.hostile(owner, g.me) {
        art.icon(art.get(if e.locked { "i_lock" } else { "i_unlock" }), Rect::new(tx, y - 15.0 * s, 20.0 * s, 20.0 * s), WHITE, 1.0);
        art.text(if e.locked { "Locked: nobody passes" } else if e.ajar > 0 { "Open" } else { "Closed, opens for you and your allies" }, tx + 25.0 * s, y, 15.0 * s, if e.locked { BAD } else { GOOD }, false);
        y += 21.0 * s;
    }
    if e.kind == Kind::Monastery {
        let n = g.w.relics.iter().filter(|r| r.by == e.id).count();
        if n > 0 { art.text(&format!("{n} {} here: {} gold a minute", if n == 1 { "relic" } else { "relics" }, n as u32 * 1200 / sim::victory::TITHE), tx, y, 15.0 * s, GOLD_C, false); y += 19.0 * s }
    }
    if let (Kind::Embassy, Some(q)) = (e.kind, e.host.checked_sub(1)) {
        let k = CIVS[g.w.players[q as usize].civ].unique;
        art.text(&format!("With {}: {}", g.name(q), k.name()), tx, y, 15.0 * s, TEAM[q as usize % 8], false);
        y += 19.0 * s;
    }
    let guests = if owner == g.me { garrison_row(g, ui, art, r, &e) } else { false };
    if owner == g.me && !e.prod.is_empty() {
        let need = takes(g.mine(), e.prod[0]);
        let q = 40.0 * s;
        let mut cancel = None;
        for (i, item) in e.prod.iter().enumerate() {
            let b = Rect::new(tx + i as f32 * (q + 3.0 * s), y, q, q);
            if b.x + q > r.x + r.w - 6.0 * s { break }
            let (spr, name) = item_face(art, g.mine(), *item);
            if ui.icon(art, b, spr, tint(owner), true, i == 0) { cancel = Some(i) }
            if let Item::Tech(t) = item { badges(art, b, g.mine().civ, *t as usize, 1.0) }
            ui.hint(b, [(name, GOLD_C), ("Click to cancel for a full refund".to_string(), DIM)]);
        }
        if let Some(i) = cancel { g.out.push(Command::Cancel { at: e.id, slot: i as u8 }) }
        let k = e.prog as f32 / need.max(1) as f32;
        bar(art, tx, y + q + 6.0 * s, 200.0 * s, k, Some(GOLD_C));
        if held_up(g.mine(), &e) { art.text(no_room(g), tx + 208.0 * s, y + q + 13.0 * s, 15.0 * s, BAD, false); }
    } else if !guests || e.kind.is_ship() && e.guests.is_empty() {
        // A line or two of advice fills the space.
        for l in wrap(art, counsel(e.kind), 15.0 * s, r.x + r.w - tx - 14.0 * s) { art.text(&l, tx, y + 4.0 * s, 15.0 * s, DIM, false); y += 18.0 * s }
    }
}

/// Who is inside a building, along the bottom of its panel. A click lets one out.
fn garrison_row(g: &mut Game, ui: &mut Ui, art: &mut Art, r: Rect, b: &Ent) -> bool {
    let s = ui.s;
    let mut kinds: Vec<(Kind, u32, usize)> = vec![];
    for e in b.guests.iter().filter_map(|i| g.w.get(*i)) {
        match kinds.iter_mut().find(|k| k.0 == e.kind) { Some(k) => k.2 += 1, None => kinds.push((e.kind, e.id, 1)) }
    }
    if kinds.is_empty() && !b.kind.is_ship() || g.w.room(b) == 0 { return false }
    let q = 34.0 * s;
    let y = r.y + r.h - q - 6.0 * s;
    art.text(&format!("{} {}/{}", if b.kind.is_ship() { "Aboard" } else { "Inside" }, b.guests.len(), g.w.room(b)), r.x + 12.0 * s, y + 22.0 * s, 15.0 * s, GOLD_C, false);
    for (i, (k, id, n)) in kinds.into_iter().enumerate() {
        let c = Rect::new(r.x + 104.0 * s + i as f32 * (q + 4.0 * s), y, q, q);
        if c.x + q > r.x + r.w - 6.0 * s { break }
        if ui.icon(art, c, portrait(art, sheet_at(k, g.w.players[b.owner as usize].done), k), tint(b.owner), true, false) { g.out.push(Command::Release { at: b.id, who: id }) }
        art.text(&n.to_string(), c.x + 3.0 * s, c.y + q - 3.0 * s, 14.0 * s, WHITE, true);
        ui.hint(c, [(k.name().to_string(), GOLD_C), ("Click to let one out".to_string(), DIM)]);
    }
    true
}

fn tribute_panel(g: &mut Game, ui: &mut Ui, art: &mut Art, audio: &mut Audio, r: Rect, to: u8) {
    let s = ui.s;
    let shift = keys::shift();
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
    let troops: Vec<u32> = g.troops.iter().copied().filter(|i| g.w.get(*i).is_some_and(|e| e.owner == g.me)).collect();
    let b = Rect::new(r.x + 4.0 * (w + 6.0 * s) + 4.0 * s, r.y + 14.0 * s, 112.0 * s, 38.0 * s);
    if b.x + b.w > r.x + r.w { return }
    if ui.button(art, b, &format!("Give {} unit{}", troops.len(), if troops.len() == 1 { "" } else { "s" }), !troops.is_empty()) { g.donate(&troops, to) }
    let p = &g.w.players[to as usize];
    ui.hint(b, [("Give units for good".to_string(), GOLD_C), ("The units you had selected before you clicked this ally. They keep their wounds".to_string(), INK), (format!("{} has housing for {}", g.name(to), (p.cap - p.pop).max(0)), DIM)]);
}

fn market_panel(g: &mut Game, ui: &mut Ui, art: &mut Art, audio: &mut Audio, r: Rect) {
    ui.panel(art, r);
    let s = ui.s;
    art.text("Market", r.x + 14.0 * s, r.y + 26.0 * s, 21.0 * s, GOLD_C, true);
    art.text("Prices follow what every player hoards and spends", r.x + (26.0 * s + art.width("Market", 21.0 * s, true)).max(92.0 * s), r.y + 25.0 * s, 14.0 * s, DIM, false);
    if ui.button(art, Rect::new(r.x + r.w - 34.0 * s, r.y + 8.0 * s, 26.0 * s, 24.0 * s), "X", true) { g.market = false }
    let times = if keys::shift() { 5 } else { 1 };
    for (row, res) in [FOOD, WOOD, STONE].into_iter().enumerate() {
        let y = r.y + 40.0 * s + row as f32 * 42.0 * s;
        let i = art.get(RES[res]);
        art.icon(i, Rect::new(r.x + 14.0 * s, y + 3.0 * s, 28.0 * s, 28.0 * s), WHITE, 1.0);
        let (m, fee) = (&g.w.market, g.mine().eco.fee);
        let (buy, sell, stock, price) = (m.buy_cost(res, fee), m.sell_gain(res, fee), m.stock[res], m.price[res]);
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

/// Villagers and soldiers of every player.
fn holdings(w: &World) -> Vec<[i32; 2]> {
    let mut v = vec![[0; 2]; w.players.len()];
    for e in w.iter() {
        let i = if e.kind == Kind::Villager { 0 } else if e.kind.is_military() { 1 } else { continue };
        if let Some(p) = v.get_mut(e.owner as usize) { p[i] += 1 }
    }
    v
}

/// What the list of players shows between the name and the land while watching: picture, meaning, right edge.
const WEALTH: [(&str, &str, f32); 8] = [("i_food", "Food", 196.0), ("i_wood", "Wood", 254.0), ("i_gold", "Gold", 312.0), ("i_stone", "Stone", 370.0), ("i_pop", "Population", 446.0), ("i_idle", "Villagers", 494.0), ("i_military", "Soldiers, siege and warships", 542.0), ("i_age", "Age", 580.0)];
const WEALTH_W: f32 = 452.0;

fn wealth_head(ui: &mut Ui, art: &mut Art, at: Vec2) {
    let s = ui.s;
    for (i, tip, x) in WEALTH {
        let r = Rect::new(at.x + (x - 19.0) * s, at.y, 19.0 * s, 19.0 * s);
        let i = art.get(i);
        art.icon(i, r, WHITE, 1.0);
        ui.hint(r, [(tip.to_string(), GOLD_C)]);
    }
}

fn wealth_row(g: &Game, art: &mut Art, at: Vec2, s: f32, p: u8, [folk, army]: [i32; 2]) {
    let pl = &g.w.players[p as usize];
    let [a, b, c, d] = std::array::from_fn(|r| pl.res[r].to_string());
    let v = [a, b, c, d, format!("{}/{}", pl.pop, pl.cap), folk.to_string(), army.to_string(), ["I", "II", "III", "IV"][pl.age as usize].to_string()];
    for (t, (_, _, x)) in v.iter().zip(WEALTH) {
        let w = art.width(t, 15.0 * s, false);
        art.text(t, at.x + x * s - w, at.y, 15.0 * s, INK, false);
    }
}

/// What is running out, at the upper right: the truce, and whoever is about to win. A click goes there.
/// Returns where the next panel can begin.
fn countdowns(g: &mut Game, ui: &mut Ui, art: &mut Art, top: f32) -> f32 {
    let (s, w) = (ui.s, &g.w);
    let team = g.mine().team;
    let left = |t: u32| clock(t.saturating_sub(w.tick));
    let at = |x: i32, y: i32| Some(vec2(x as f32, y as f32) / FP as f32);
    // Icon, what, how long or how much, colour, what it means, where.
    let mut rows: Vec<(&str, String, String, Color, String, Option<Vec2>)> = vec![];
    if w.tick < w.truce() { rows.push(("i_hold", "Truce".into(), left(w.truce()), GOOD, "Nobody can hurt another player until it ends.".into(), None)) }
    let hill = w.hill.and_then(|h| at(h.0, h.1));
    if hill.is_some() && w.clocks.is_empty() { rows.push(("i_flag", "Nobody holds the hill".into(), clock(sim::victory::HOLD), DIM, w.rules.victory.about().into(), hill)) }
    for c in &w.clocks {
        let (who, what) = (g.side(c.team), match c.how { How::Wonder => "a Wonder", How::Relics => "every relic", _ if c.stays => "the hill, on hold", _ => "the hill" });
        let (icon, place) = match c.how { How::Wonder => ("i_trowel", w.get(c.of).and_then(|e| at(e.x, e.y))), How::Relics => (crate::orders::RELIC, None), _ => ("i_flag", hill) };
        rows.push((icon, format!("{who}: {what}"), left(c.ends), if c.stays { DIM } else if c.team == team { GOOD } else { BAD }, format!("{who} will win when this runs out. {}.", w.rules.victory.about()), place));
    }
    if let Victory::Points(_) | Victory::Time(_) = w.rules.victory {
        let (mine, best) = (w.standing(team), w.players.iter().filter(|p| p.alive && p.team != team).map(|p| w.standing(p.team)).max().unwrap_or(0));
        let (what, much) = match w.rules.victory { Victory::Time(m) => ("Highest score wins".to_string(), left(m as u32 * 1200)), _ => (format!("First to {}", w.rules.victory.name()), mine.max(best).to_string()) };
        rows.push(("i_age", what, much, if mine > best { GOOD } else { BAD }, format!("Your side has {mine}, the best of the others {best}. {}.", w.rules.victory.about()), None));
    }
    if rows.is_empty() { return top }
    let (row, wide) = (26.0 * s, 330.0 * s);
    let r = Rect::new(screen_width() - wide - 8.0 * s, top + 8.0 * s, wide, row * rows.len() as f32 + 10.0 * s);
    ui.panel(art, r);
    let mut go = None;
    for (i, (icon, what, much, c, tip, place)) in rows.into_iter().enumerate() {
        let b = Rect::new(r.x + 6.0 * s, r.y + 5.0 * s + i as f32 * row, r.w - 12.0 * s, row);
        art.icon(art.get(icon), Rect::new(b.x + 2.0 * s, b.y + 3.0 * s, 20.0 * s, 20.0 * s), WHITE, 1.0);
        let end = art.width(&much, 18.0 * s, true);
        let size = (16.0 * s).min(16.0 * s * (b.w - 40.0 * s - end) / art.width(&what, 16.0 * s, false));
        art.text(&what, b.x + 28.0 * s, b.y + 19.0 * s, size, INK, false);
        art.text(&much, b.x + b.w - 4.0 * s - end, b.y + 19.5 * s, 18.0 * s, c, true);
        ui.hint(b, [(what, GOLD_C), (tip, INK)].into_iter().chain(place.map(|_| ("Click to go there".to_string(), DIM))));
        if let (Some(p), true) = (place, ui.over(b) && ui.click) { ui.click = false; go = Some(p) }
    }
    if let Some(p) = go { g.focus(p.x, p.y) }
    r.y + r.h
}

/// Speed and point of view while watching a match.
fn watch_bar(g: &mut Game, ui: &mut Ui, art: &mut Art, cfg: &Config, top: f32) {
    let s = ui.s;
    let (ends, who) = (g.replay.as_ref().map(|r| r.ends), g.name(g.me));
    let (w, h) = if ends.is_some() { (640.0, 56.0) } else { (512.0, 46.0) };
    let r = Rect::new((screen_width() - w * s) / 2.0, top + 6.0 * s, w * s, h * s);
    ui.panel(art, r);
    let seeing = Rect::new(r.x + 292.0 * s, r.y + 9.0 * s, 210.0 * s, 28.0 * s);
    if ui.toggle(art, seeing, &if g.watch { "Seeing: everything".to_string() } else { format!("Seeing: as {who}") }, true, !g.watch) { g.look_as(g.me, !g.watch) }
    ui.hint(seeing, [("What you see".to_string(), GOLD_C), ("Everything, or only what one player sees. Click a player in the list to look through their eyes.".to_string(), INK)]);
    if matches!(g.link, Link::Net { .. }) { art.text("Watching, three minutes behind", r.x + 14.0 * s, r.y + 29.0 * s, 17.0 * s, GOLD_C, false); }
    let Link::Local { speed, paused, .. } = &mut g.link else { return };
    let b = Rect::new(r.x + 10.0 * s, r.y + 9.0 * s, 74.0 * s, 28.0 * s);
    if ui.toggle(art, b, if *paused { "Play" } else { "Pause" }, true, *paused) { *paused = !*paused }
    ui.hint(b, [(format!("Pause or go on  ({})", keys::label(cfg, "pause")), GOLD_C)]);
    for (i, v) in [1.0, 2.0, 4.0, 8.0].into_iter().enumerate() {
        let b = Rect::new(r.x + (92.0 + 48.0 * i as f32) * s, r.y + 9.0 * s, 44.0 * s, 28.0 * s);
        if ui.toggle(art, b, &format!("{v}x"), true, *speed == v) { *speed = v }
        ui.hint(b, [(format!("Speed  ({} and {})", keys::label(cfg, "slower"), keys::label(cfg, "faster")), GOLD_C)]);
    }
    let Some(ends) = ends else { return };
    art.text(&format!("{} of {}", clock(g.w.tick), clock(ends)), r.x + 514.0 * s, r.y + 29.0 * s, 16.0 * s, INK, false);
    bar(art, r.x + 10.0 * s, r.y + 43.0 * s, r.w - 20.0 * s, g.w.tick as f32 / ends.max(1) as f32, Some(GOLD_C));
}

fn dim(ui: &mut Ui, art: &mut Art) {
    art.layer();
    art.rect(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, 0.45));
    ui.block(Rect::new(0.0, 0.0, screen_width(), screen_height()));
}

fn end_panel(g: &mut Game, ui: &mut Ui, art: &mut Art, net: Option<&Client>) {
    dim(ui, art);
    let s = ui.s;
    let np = g.w.players.len();
    let (w, h) = (760.0 * s, (320.0 + 26.0 * np as f32) * s);
    let r = Rect::new((screen_width() - w) / 2.0, (screen_height() - h) / 2.0, w, h);
    ui.panel(art, r);
    let won = g.ended == Some(true);
    // One player can fall while the side fights on.
    let t = if g.replay.is_some() { "End of the replay" } else if g.viewer() { "The match is over" } else if won { "Victory" } else if g.w.over.is_none() && g.allies() { "You are out, your allies fight on" } else { "Defeat" };
    let tw = art.width(t, 46.0 * s, true);
    art.text(t, r.x + (w - tw) / 2.0, r.y + 54.0 * s, 46.0 * s, if won { GOLD_C } else { BAD }, true);
    let why = match (g.w.over, g.w.won) {
        (None, _) if g.w.rules.victory == Victory::Regicide && !g.mine().alive => "Your king has fallen".to_string(),
        (None, _) => String::new(),
        (Some(team), how) => format!("{}: {}", g.side(team), match how {
            How::Conquest => "the last side left", How::Wonder => "a Wonder that stood for ten minutes", How::Relics => "every relic held for ten minutes", How::Regicide => "the last side with a king", How::Hill => "the hill held for eight minutes", How::Score => "the highest score",
        }),
    };
    let tw = art.width(&why, 18.0 * s, false);
    art.text(&why, r.x + (w - tw) / 2.0, r.y + 76.0 * s, 18.0 * s, INK, false);
    // Everything else stands below that line.
    let (r, h) = (Rect::new(r.x, r.y + 20.0 * s, r.w, r.h), h - 20.0 * s);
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
    // Online everybody is asked whether to go on; the seats say who is still there.
    let room = net.and_then(|n| n.room.as_ref()).filter(|m| !m.watch && m.game.is_some());
    let n = if matches!(g.link, Link::Net { .. }) && !g.viewer() { 3.0 } else { 2.0 };
    let b = |i: f32| Rect::new(r.x + w / 2.0 + (i * 220.0 - n * 110.0 + 5.0) * s, by, 210.0 * s, 38.0 * s);
    if ui.button(art, b(n - 2.0), "Keep watching", true) { g.hide_end = true }
    if ui.button(art, b(n - 1.0), "Leave", true) { g.leave = true }
    if n > 2.0 {
        let again = room.and_then(|m| m.seats.get(g.me as usize)).is_some_and(|x| x.again);
        let others = room.is_some_and(|m| g.w.over.is_some() && m.seats.iter().enumerate().any(|(i, x)| i != m.me as usize && x.online));
        let wanted = room.is_some_and(|m| m.seats.iter().enumerate().any(|(i, x)| x.again && i != m.me as usize));
        if ui.toggle(art, b(0.0), if again { "Waiting for the others..." } else if wanted { "Accept the rematch" } else { "Rematch" }, others, again || wanted) { g.talk.out.push(LobbyReq::Rematch(!again)) }
        ui.hint(b(0.0), [(if others { "Back to the lobby together" } else if g.w.over.is_none() { "The match is not over yet" } else { "Nobody else is here any more" }.to_string(), GOLD_C), ("When everybody who is still here agrees. A rematch does not count for the ratings.".to_string(), INK)]);
    }
}

fn menu_panel(g: &mut Game, ui: &mut Ui, art: &mut Art, audio: &mut Audio, cfg: &mut Config, net: Option<&Client>) {
    dim(ui, art);
    let s = ui.s;
    if let Some(mut e) = g.settings.take() {
        ui.s = ui.s.min(screen_width() / 1080.0).min(screen_height() / 620.0);
        let (w, h) = (1060.0 * ui.s, 600.0 * ui.s);
        let r = Rect::new((screen_width() - w) / 2.0, (screen_height() - h) / 2.0, w, h);
        if !e.draw(ui, art, audio, cfg, r, true) { g.settings = Some(e) }
        ui.s = s;
        return;
    }
    let online = net.is_some();
    let code = net.and_then(|n| n.room.as_ref()).filter(|m| !m.watch && m.game.is_some()).map(|m| m.code.clone());
    let out = g.viewer() || g.ended.is_some() || !g.mine().alive;
    let local = matches!(g.link, Link::Local { .. });
    let pauses = local || (g.mine().alive && g.ended.is_none());
    let (w, h) = (360.0 * s, (if pauses { 306.0 } else { 260.0 } + if out { 0.0 } else { 46.0 } + if code.is_some() { 24.0 } else { 0.0 }) * s);
    let r = Rect::new((screen_width() - w) / 2.0, (screen_height() - h) / 2.0, w, h);
    ui.panel(art, r);
    art.text("Game menu", r.x + 24.0 * s, r.y + 40.0 * s, 22.0 * s, GOLD_C, true);
    let row = |i: usize| Rect::new(r.x + 24.0 * s, r.y + (60.0 + 46.0 * i as f32) * s, w - 48.0 * s, 38.0 * s);
    if ui.toggle(art, row(0), "Return to the game", true, true) { g.menu = false }
    if let Some(c) = code { art.text(&format!("Friends can watch, three minutes late: code {c}"), r.x + 24.0 * s, r.y + h - 16.0 * s, 15.0 * s, DIM, false); }
    let mut at = 1;
    if let Link::Local { paused, .. } = &mut g.link {
        // The match rests while the menu is open; this keeps it so, to look around and give orders.
        if ui.button(art, row(at), &format!("{} ({})", if *paused { "Go on" } else { "Pause" }, keys::label(cfg, "pause")), true) { *paused = !*paused; g.menu = false }
        at += 1;
    } else if pauses {
        let text = match g.pause { Some(_) => format!("Go on ({})", keys::label(cfg, "pause")), None => format!("Pause ({}), {} left", keys::label(cfg, "pause"), g.pauses) };
        ui.hint(row(at), [("Stops the match for everyone, three minutes at most".to_string(), GOLD_C), ("You can look around, chat and give orders; they are carried out when the match goes on".to_string(), INK)]);
        if ui.button(art, row(at), &text, g.pause.map_or(g.pauses > 0, |p| !p.resuming)) { g.ask_pause(); g.menu = false }
        at += 1;
    }
    if ui.button(art, row(at), "Settings", true) { g.settings = Some(Default::default()); audio.play(Sfx::Click, 0.5) }
    if ui.button(art, row(at + 1), if online { "Save (single player only)" } else { "Save the match" }, !online && !out && g.trial.is_none()) { (g.save_now, g.menu) = (true, false) }
    if ui.button(art, row(at + 2), if out { "Leave" } else if online { "Resign" } else { "Resign the match" }, true) { if out { g.leave = true } else { g.out.push(Command::Resign); g.menu = false } }
    if !out && ui.button(art, row(at + 3), if online { "Leave (you can rejoin)" } else if g.trial.is_some() { "Leave the challenge" } else { "Save and quit to the main menu" }, true) { g.leave = true }
}

#[cfg(test)]
#[test]
fn a_watcher_sees_what_everybody_has() {
    let seats = (0..3).map(|i| sim::world::Seat { civ: i, team: i, ai: 1, boost: 0 }).collect();
    let w = World::new(&sim::world::Setup { map: sim::lands::MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 5, pop: 200, seats });
    let all = holdings(&w);
    for (p, [folk, army]) in all.iter().enumerate() {
        let of = |f: fn(Kind) -> bool| w.iter().filter(|e| e.owner as usize == p && f(e.kind)).count() as i32;
        assert_eq!((*folk, *army), (of(|k| k == Kind::Villager), of(Kind::is_military)));
        assert!(*folk > 0);
    }
    assert!(WEALTH.windows(2).all(|w| w[0].2 < w[1].2) && WEALTH[7].2 < WEALTH_W + 150.0, "columns run into each other");
}

#[cfg(test)]
#[test]
fn queues_of_all_buildings_are_gathered_and_the_age_apart() {
    let seats = (0..2).map(|i| sim::world::Seat { civ: i, team: i, ai: 0, boost: 0 }).collect();
    let mut w = World::new(&sim::world::Setup { map: sim::lands::MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 5, pop: 200, seats });
    let town = w.iter().find(|e| e.owner == 0 && e.kind == Kind::TownCenter).unwrap().id;
    let villager = Item::Unit(Kind::Villager);
    let e = w.get_mut(town).unwrap();
    e.prod = [villager, villager, Item::Tech(0), Item::Tech(3), villager].into();
    e.prog = 10;
    let all = making(&w, 0);
    assert_eq!(all.iter().map(|m| (m.item, m.n, m.k.is_some())).collect::<Vec<_>>(), [(villager, 2, true), (Item::Tech(3), 1, false), (villager, 1, false)]);
    assert!(making(&w, 1).is_empty() && !all[0].held);
    assert_eq!(coming_age(&w, 0).map(|a| (a.0, a.1)), Some((0, 0.0)));
    w.get_mut(town).unwrap().prod.drain(..2);
    assert!(coming_age(&w, 0).unwrap().1 > 0.0);
    // A full town holds up what has not begun.
    w.get_mut(town).unwrap().prod = [villager].into();
    w.get_mut(town).unwrap().prog = 0;
    w.players[0].pop = w.players[0].cap;
    assert!(making(&w, 0)[0].held);
}
