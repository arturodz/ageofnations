//! Balance data. Times are in game seconds, speeds in milli-tiles per game second, ranges in tenths of a tile.
//! Everything is an integer: every machine in a match must compute exactly the same result.
use serde::{Deserialize, Serialize};

pub const TICKS_PER_SEC: u32 = 20;
/// One game second. The match runs about 1.7x faster than the numbers below suggest.
pub const GSEC: i32 = 12;
/// Sub-tile units per tile.
pub const FP: i32 = 1024;
/// Highest population limit a match can be set to, per player.
pub const MAX_POP: i32 = 500;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash, Serialize, Deserialize)]
pub enum Kind {
    Villager, Militia, Spearman, Archer, Skirmisher, Scout, Knight, Camel, HorseArcher, Ram, Mangonel, Trebuchet,
    Longbowman, AxeThrower, Cataphract, Mangudai, Berserk, Mameluke, Samurai, Repeater, Monk,
    Sheep, Goat, Pig, Turkey, Llama, Cow, Buffalo, Deer, Ibex, Zebra, Ostrich, Boar, Elephant, Wolf, Bear, Lion, Tiger, Panther, TradeCart,
    BrotherKnight, Jinete, Reislaufer, Schiltron, Druzhina, WingedHussar, BlackRider, WarWagon, Janissary, WarElephant, Khevsur,
    Tuareg, Mandekalu, Chewa, Sowar, Urumi, BallistaElephant, BambooArcher, Hwacha, Jaguar, SlingGuard,
    Scorpion, HandCannoneer, BombardCannon, Eagle, SteppeLancer, CamelArcher, BattleElephant, ElephantArcher, Petard, SiegeTower,
    FishingShip, Galley, FireShip, DemoShip, Caravel, Galleass, Dhow, Transport, CannonGalleon, King,
    TownCenter, House, Mill, LumberCamp, MiningCamp, Farm, Barracks, ArcheryRange, Stable, SiegeWorkshop,
    Blacksmith, Market, Monastery, Pasture, Dock, Tower, BombardTower, Castle, Stronghold, TradingPost, Caravanserai, Embassy, Camp, University, Wonder, Palisade, Wall, Gate, PalisadeGate,
}
use Kind::*;

pub const KINDS: usize = 110;
pub const ALL: [Kind; KINDS] = [
    Villager, Militia, Spearman, Archer, Skirmisher, Scout, Knight, Camel, HorseArcher, Ram, Mangonel, Trebuchet,
    Longbowman, AxeThrower, Cataphract, Mangudai, Berserk, Mameluke, Samurai, Repeater, Monk,
    Sheep, Goat, Pig, Turkey, Llama, Cow, Buffalo, Deer, Ibex, Zebra, Ostrich, Boar, Elephant, Wolf, Bear, Lion, Tiger, Panther, TradeCart,
    BrotherKnight, Jinete, Reislaufer, Schiltron, Druzhina, WingedHussar, BlackRider, WarWagon, Janissary, WarElephant, Khevsur,
    Tuareg, Mandekalu, Chewa, Sowar, Urumi, BallistaElephant, BambooArcher, Hwacha, Jaguar, SlingGuard,
    Scorpion, HandCannoneer, BombardCannon, Eagle, SteppeLancer, CamelArcher, BattleElephant, ElephantArcher, Petard, SiegeTower,
    FishingShip, Galley, FireShip, DemoShip, Caravel, Galleass, Dhow, Transport, CannonGalleon, King,
    TownCenter, House, Mill, LumberCamp, MiningCamp, Farm, Barracks, ArcheryRange, Stable, SiegeWorkshop,
    Blacksmith, Market, Monastery, Pasture, Dock, Tower, BombardTower, Castle, Stronghold, TradingPost, Caravanserai, Embassy, Camp, University, Wonder, Palisade, Wall, Gate, PalisadeGate,
];

impl Kind {
    pub fn is_building(self) -> bool { self >= TownCenter }
    pub fn is_ship(self) -> bool { (FishingShip..=CannonGalleon).contains(&self) }
    pub fn is_wall(self) -> bool { self >= Palisade }
    pub fn is_gate(self) -> bool { matches!(self, Gate | PalisadeGate) }
    pub fn is_military(self) -> bool { self < TownCenter && !matches!(self, Villager | FishingShip | TradeCart | Transport | King) && self.beast().is_none() }
    pub fn is_livestock(self) -> bool { self.beast().is_some_and(|b| b.way == Way::Herd) }
    pub fn beast(self) -> Option<&'static Beast> { BEASTS.get((self as usize).wrapping_sub(Sheep as usize)) }
    pub fn name(self) -> &'static str { BASE[self as usize].name }
}

/// How an animal lives.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way {
    /// Follows whoever finds it, and is bred in pastures.
    Herd,
    /// Runs when one of its kind is struck.
    Flees,
    /// Grazes in peace until struck, then turns on whoever did it.
    Fights,
    /// Goes for people who come near.
    Hunts,
}
/// What an animal is beyond its `Stats`.
#[derive(Debug)]
pub struct Beast {
    pub way: Way,
    /// Food on a full-grown one. Breeding costs food too, so a pasture's profit is the difference.
    pub food: i32,
    /// How fast it is eaten, in `SC` a tick.
    pub rate: i32,
    /// How many live together.
    pub group: i32,
    /// Half the distance it keeps from others, see `units::body`.
    pub girth: i32,
}
const fn beast(way: Way, food: i32, rate: i32, group: i32, girth: i32) -> Beast { Beast { way, food, rate, group, girth } }
/// Every animal from `Sheep` on, in the order of `Kind`.
pub static BEASTS: [Beast; 18] = [
    beast(Way::Herd, 110, 350, 4, 370), beast(Way::Herd, 90, 335, 5, 350), beast(Way::Herd, 150, 365, 3, 390), beast(Way::Herd, 72, 340, 6, 300), beast(Way::Herd, 145, 350, 3, 390),
    beast(Way::Herd, 250, 350, 2, 370), beast(Way::Herd, 320, 340, 1, 480),
    beast(Way::Flees, 140, 340, 3, 400), beast(Way::Flees, 105, 330, 4, 380), beast(Way::Flees, 150, 345, 3, 430), beast(Way::Flees, 100, 350, 4, 380),
    beast(Way::Fights, 340, 360, 1, 430), beast(Way::Fights, 800, 400, 1, 700),
    beast(Way::Hunts, 0, 0, 3, 370), beast(Way::Hunts, 100, 320, 1, 480), beast(Way::Hunts, 0, 0, 2, 450), beast(Way::Hunts, 0, 0, 1, 450), beast(Way::Hunts, 0, 0, 2, 400),
];

pub mod class {
    pub const INF: u32 = 1;
    pub const CAV: u32 = 2;
    pub const ARCH: u32 = 4;
    pub const SPEAR: u32 = 8;
    pub const SIEGE: u32 = 16;
    pub const SHIP: u32 = 32;
    pub const BLD: u32 = 64;
    pub const CAMEL: u32 = 128;
    pub const UNIQ: u32 = 256;
    pub const VILL: u32 = 512;
    pub const WALL: u32 = 1024;
    pub const SKIRM: u32 = 2048;
    /// Cavalry that fights hand to hand and so wears cavalry armour.
    pub const MCAV: u32 = 4096;
    pub const HOLY: u32 = 8192;
    /// Special ships that shoot, and so share the galley's upgrades.
    pub const SAIL: u32 = 16384;
    /// Animals nobody owns or breeds.
    pub const WILD: u32 = 32768;
    /// Fires a ball with powder, and so waits for Chemistry.
    pub const POWDER: u32 = 65536;
    /// Only for the peoples who name it in `Civ::local`.
    pub const LOCAL: u32 = 131072;
    /// Everybody who walks, rides or rolls into battle, and villagers.
    pub const MEN: u32 = INF | CAV | ARCH | SIEGE | VILL | HOLY;
}
use class::*;

pub const FOOD: usize = 0;
pub const WOOD: usize = 1;
pub const GOLD: usize = 2;
pub const STONE: usize = 3;
pub type Cost = [i32; 4];

/// More attack against classes: three places for a unit's own, and two for what its people learn.
pub type Bonuses = [(u32, i32); 5];

#[derive(Clone, Copy, Debug)]
pub struct Stats {
    pub name: &'static str,
    pub cost: Cost,
    pub time: i32,
    pub age: u8,
    pub class: u32,
    pub hp: i32,
    pub atk: i32,
    /// Damage is reduced by pierce armour instead of melee armour.
    pub pierce: bool,
    pub range: i32,
    pub min_range: i32,
    /// Shots out of a hundred that find a standing target at full range; closer, more do.
    pub aim: i32,
    /// How well shots are aimed ahead of whoever walks: 0 at where they are, 100 at where they will be.
    pub lead: i32,
    /// Tenths of a game second between attacks.
    pub reload: i32,
    pub speed: i32,
    pub los: i32,
    /// Melee, pierce.
    pub armor: [i32; 2],
    /// Extra damage against classes.
    pub bonus: Bonuses,
    /// Splash radius in tenths of a tile.
    pub splash: i32,
    /// Shots per volley.
    pub arrows: i32,
    /// Health regained per 10 game seconds.
    pub regen: i32,
    /// Building footprint in tiles, or 0.
    pub size: i32,
    /// Percent of its damage a shot does to everybody else on its way; 0 stops at the first.
    pub through: i32,
    /// Percent more damage in a charge, on top of what every charge adds.
    pub lance: i32,
    /// After standing still for a moment: percent more attack, then points of melee and pierce armour.
    pub still: [i32; 3],
    /// Percent faster beside at least two friendly soldiers.
    pub pack: i32,
    /// Percent more attack at the point of death; less with lighter wounds.
    pub fury: i32,
    /// Percent more plunder from what it brings down.
    pub loot: i32,
    /// On the player's own ground: percent more health, then points of attack, melee and pierce armour.
    pub home: [i32; 4],
    /// Points of attack in the first blow of a fight, and damage to everybody around when it goes down.
    pub first: i32,
    pub blast: i32,
    /// Places aboard beyond what `garrison::room` gives the kind.
    pub hold: i32,
    /// Gone with its one blow.
    pub once: bool,
}

const ZERO: Stats = Stats {
    name: "", cost: [0; 4], time: 1, age: 0, class: 0, hp: 1, atk: 0, pierce: false, range: 0, min_range: 0, aim: 100, lead: 0, reload: 20,
    speed: 0, los: 4, armor: [0; 2], bonus: [(0, 0); 5], splash: 0, arrows: 1, regen: 0, size: 0,
    through: 0, lance: 0, still: [0; 3], pack: 0, fury: 0, loot: 0, home: [0; 4], first: 0, blast: 0, hold: 0, once: false,
};

#[allow(clippy::too_many_arguments)]
const fn unit(name: &'static str, age: u8, class: u32, cost: Cost, time: i32, hp: i32, atk: i32, armor: [i32; 2], speed: i32, los: i32) -> Stats {
    Stats { name, age, class, cost, time, hp, atk, armor, speed, los, ..ZERO }
}
const fn shoots(s: Stats, range: i32, reload: i32) -> Stats { Stats { pierce: true, range, reload, ..s } }
const fn vs(s: Stats, [a, b, c]: [(u32, i32); 3]) -> Stats { Stats { bonus: [a, b, c, NO, NO], ..s } }
const fn bld(name: &'static str, age: u8, size: i32, cost: Cost, time: i32, hp: i32, armor: [i32; 2], los: i32) -> Stats {
    Stats { name, age, class: BLD, size, cost, time, hp, armor, los, ..ZERO }
}
const NO: (u32, i32) = (0, 0);

pub static BASE: [Stats; KINDS] = [
    vs(unit("Villager", 0, VILL, [50, 0, 0, 0], 25, 25, 3, [0, 0], 800, 5), [(BLD, 3), (WILD, 3), NO]),
    vs(unit("Militia", 0, INF, [60, 0, 20, 0], 21, 40, 4, [0, 0], 900, 5), [(BLD, 2), (SKIRM, 1), NO]),
    Stats { reload: 30, ..vs(unit("Spearman", 1, INF | SPEAR, [35, 25, 0, 0], 22, 45, 3, [0, 0], 1000, 5), [(CAV, 15), (CAMEL, -3), (BLD, 1)]) },
    Stats { aim: 80, ..vs(shoots(unit("Archer", 1, ARCH, [0, 30, 35, 0], 35, 30, 4, [0, 0], 960, 6), 40, 20), [(SPEAR, 2), (INF, 1), NO]) },
    Stats { aim: 90, ..Stats { min_range: 10, ..vs(shoots(unit("Skirmisher", 1, ARCH | SKIRM, [25, 35, 0, 0], 22, 30, 2, [0, 3], 960, 6), 40, 30), [(ARCH, 4), (SPEAR, 3), NO]) } },
    unit("Scout Cavalry", 1, CAV | MCAV, [80, 0, 0, 0], 30, 45, 4, [0, 2], 1500, 7),
    Stats { reload: 18, ..unit("Knight", 2, CAV | MCAV, [60, 0, 75, 0], 30, 100, 10, [2, 2], 1350, 5) },
    vs(unit("Camel Rider", 2, CAV | MCAV | CAMEL, [55, 0, 60, 0], 22, 100, 6, [0, 0], 1450, 5), [(CAV, 9), NO, NO]),
    Stats { aim: 65, ..vs(shoots(unit("Horse Archer", 2, CAV | ARCH, [0, 40, 60, 0], 34, 50, 6, [0, 0], 1400, 6), 40, 20), [(SPEAR, 1), (INF, 1), NO]) },
    Stats { reload: 50, ..vs(unit("Battering Ram", 2, SIEGE, [0, 160, 75, 0], 36, 175, 2, [-3, 180], 500, 4), [(BLD, 125), NO, NO]) },
    Stats { aim: 70, ..Stats { range: 70, min_range: 30, reload: 60, splash: 10, ..vs(unit("Mangonel", 2, SIEGE, [0, 160, 135, 0], 46, 50, 40, [0, 6], 600, 9), [(BLD, 35), (SIEGE, 12), NO]) } },
    Stats { aim: 60, ..Stats { range: 150, min_range: 40, reload: 100, splash: 5, ..vs(unit("Trebuchet", 3, SIEGE, [0, 200, 200, 0], 50, 150, 30, [1, 8], 450, 16), [(BLD, 200), NO, NO]) } },
    Stats { aim: 75, ..vs(shoots(unit("Longbowman", 2, ARCH | UNIQ, [0, 30, 35, 0], 18, 38, 7, [0, 0], 960, 8), 50, 20), [(SPEAR, 1), (INF, 1), NO]) },
    Stats { aim: 85, ..Stats { range: 30, ..vs(unit("Francisca Thrower", 2, INF | UNIQ, [55, 0, 25, 0], 17, 52, 8, [0, 0], 1000, 5), [(BLD, 1), NO, NO]) } },
    Stats { reload: 18, ..vs(unit("Cataphract", 2, CAV | MCAV | UNIQ, [75, 0, 80, 0], 20, 110, 9, [2, 1], 1350, 5), [(INF, 9), (SPEAR, 3), NO]) },
    Stats { aim: 75, ..vs(shoots(unit("Mangudai", 2, CAV | ARCH | UNIQ, [0, 55, 65, 0], 26, 60, 6, [0, 0], 1450, 6), 40, 21), [(SIEGE, 3), (SPEAR, 1), NO]) },
    Stats { regen: 4, ..vs(unit("Berserk", 2, INF | UNIQ, [65, 0, 30, 0], 14, 54, 9, [0, 1], 1050, 5), [(BLD, 2), NO, NO]) },
    Stats { aim: 85, ..Stats { range: 30, ..vs(unit("Mamluk", 2, CAV | MCAV | CAMEL | UNIQ, [55, 0, 60, 0], 23, 75, 8, [0, 0], 1400, 5), [(CAV, 9), NO, NO]) } },
    Stats { reload: 19, ..vs(unit("Samurai", 2, INF | UNIQ, [65, 0, 35, 0], 12, 54, 8, [1, 1], 1000, 5), [(UNIQ, 10), (BLD, 2), NO]) },
    Stats { aim: 85, ..vs(shoots(unit("Repeating Crossbow", 2, ARCH | UNIQ, [0, 40, 35, 0], 16, 45, 9, [0, 0], 960, 6), 40, 27), [(SPEAR, 1), (INF, 1), NO]) },
    Stats { range: 90, reload: 10, ..unit("Monk", 2, HOLY, [0, 0, 100, 0], 51, 30, 0, [0, 0], 700, 11) },
    unit("Sheep", 0, 0, [30, 0, 0, 0], 40, 10, 0, [0, 0], 700, 2),
    unit("Goat", 0, 0, [25, 0, 0, 0], 33, 9, 0, [0, 0], 760, 2),
    unit("Pig", 0, 0, [45, 0, 0, 0], 52, 14, 0, [0, 0], 640, 2),
    unit("Turkey", 0, 0, [20, 0, 0, 0], 26, 6, 0, [0, 0], 680, 2),
    unit("Llama", 0, 0, [40, 0, 0, 0], 52, 14, 0, [0, 0], 780, 2),
    unit("Cattle", 2, 0, [60, 0, 0, 0], 75, 25, 0, [0, 0], 700, 2),
    unit("Water Buffalo", 2, 0, [80, 0, 0, 0], 95, 38, 0, [0, 0], 620, 2),
    unit("Deer", 0, WILD, [0; 4], 1, 5, 0, [0, 0], 1250, 3),
    unit("Ibex", 0, WILD, [0; 4], 1, 8, 0, [0, 0], 1150, 3),
    unit("Zebra", 0, WILD, [0; 4], 1, 12, 0, [0, 0], 1400, 3),
    unit("Ostrich", 0, WILD, [0; 4], 1, 6, 0, [0, 0], 1500, 3),
    unit("Wild Boar", 0, WILD, [0; 4], 1, 65, 5, [0, 0], 980, 3),
    Stats { reload: 30, ..unit("Wild Elephant", 0, WILD, [0; 4], 1, 200, 8, [1, 1], 780, 3) },
    unit("Wolf", 0, WILD, [0; 4], 1, 22, 3, [0, 0], 1100, 4),
    Stats { reload: 24, ..unit("Bear", 0, WILD, [0; 4], 1, 70, 6, [1, 1], 940, 4) },
    unit("Lion", 0, WILD, [0; 4], 1, 48, 5, [0, 0], 1150, 4),
    Stats { reload: 22, ..unit("Tiger", 0, WILD, [0; 4], 1, 60, 7, [0, 0], 1120, 4) },
    unit("Jaguar", 0, WILD, [0; 4], 1, 34, 4, [0, 0], 1170, 4),
    unit("Trade Cart", 1, 0, [0, 100, 50, 0], 45, 70, 0, [0, 0], 1000, 5),
    // Special units of the later peoples, in the order of `CIVS`; their ships follow the others below.
    vs(unit("Brother Knight", 2, INF | UNIQ, [75, 0, 35, 0], 17, 75, 11, [4, 2], 880, 5), [(BLD, 3), NO, NO]),
    Stats { aim: 80, ..vs(shoots(unit("Jinete", 2, CAV | ARCH | UNIQ, [40, 0, 60, 0], 22, 60, 6, [0, 2], 1450, 6), 30, 22), [(ARCH, 4), NO, NO]) },
    Stats { reload: 26, pack: 15, ..vs(unit("Reislaufer", 2, INF | SPEAR | UNIQ, [45, 25, 10, 0], 14, 66, 7, [1, 1], 1000, 5), [(CAV, 16), (CAMEL, -3), (BLD, 1)]) },
    Stats { reload: 26, still: [30, 2, 2], ..vs(unit("Schiltron Spearman", 2, INF | SPEAR | UNIQ, [45, 25, 10, 0], 15, 62, 7, [0, 1], 940, 5), [(CAV, 16), (CAMEL, -3), (BLD, 1)]) },
    Stats { reload: 19, ..vs(unit("Druzhina Rider", 2, CAV | MCAV | UNIQ, [70, 0, 70, 0], 21, 110, 9, [1, 4], 1330, 5), [(INF, 3), NO, NO]) },
    Stats { reload: 19, lance: 70, ..unit("Winged Hussar", 2, CAV | MCAV | UNIQ, [70, 0, 65, 0], 20, 95, 9, [1, 2], 1480, 6) },
    Stats { reload: 19, ..vs(unit("Black Rider", 2, CAV | MCAV | UNIQ, [70, 0, 50, 0], 18, 98, 8, [1, 2], 1450, 6), [(SIEGE, 10), (ARCH, 3), NO]) },
    Stats { aim: 80, arrows: 2, ..vs(shoots(unit("War Wagon", 2, SIEGE | ARCH | UNIQ, [0, 95, 45, 0], 28, 140, 6, [1, 4], 700, 7), 45, 26), [(CAV, 2), NO, NO]) },
    Stats { aim: 45, ..shoots(unit("Janissary", 2, ARCH | UNIQ | POWDER, [50, 0, 50, 0], 20, 40, 14, [1, 0], 960, 7), 55, 34) },
    Stats { reload: 24, ..vs(unit("War Elephant", 2, CAV | MCAV | UNIQ, [150, 0, 70, 0], 30, 270, 13, [1, 3], 900, 5), [(BLD, 15), NO, NO]) },
    vs(unit("Khevsur", 2, INF | UNIQ, [60, 0, 32, 0], 15, 60, 9, [2, 2], 1020, 5), [(BLD, 2), NO, NO]),
    Stats { aim: 80, ..vs(shoots(unit("Tuareg Raider", 2, CAV | ARCH | CAMEL | UNIQ, [45, 0, 55, 0], 21, 65, 5, [0, 1], 1450, 6), 30, 22), [(CAV, 6), (VILL, 2), NO]) },
    Stats { reload: 19, ..vs(unit("Mandekalu Rider", 2, CAV | MCAV | UNIQ, [85, 0, 45, 0], 18, 100, 8, [1, 3], 1380, 6), [(ARCH, 3), NO, NO]) },
    vs(unit("Chewa Warrior", 2, INF | UNIQ, [50, 0, 30, 0], 10, 54, 12, [0, 1], 1080, 5), [(BLD, 2), NO, NO]),
    Stats { reload: 19, fury: 60, ..unit("Sowar", 2, CAV | MCAV | UNIQ, [65, 0, 70, 0], 20, 105, 9, [1, 1], 1380, 5) },
    Stats { reload: 22, splash: 9, ..vs(unit("Urumi Fighter", 2, INF | UNIQ, [60, 0, 35, 0], 13, 52, 8, [0, 1], 1050, 5), [(BLD, 1), NO, NO]) },
    Stats { aim: 75, through: 50, ..vs(shoots(unit("Ballista Elephant", 2, CAV | ARCH | UNIQ, [100, 0, 80, 0], 30, 180, 8, [0, 3], 850, 7), 50, 30), [(INF, 2), (BLD, 4), NO]) },
    Stats { aim: 75, ..vs(shoots(unit("Bamboo Archer", 2, ARCH | UNIQ, [0, 45, 25, 0], 15, 42, 5, [0, 3], 960, 6), 45, 20), [(SPEAR, 1), (INF, 1), NO]) },
    Stats { aim: 60, arrows: 8, ..Stats { min_range: 20, ..vs(shoots(unit("Hwacha", 2, SIEGE | UNIQ, [0, 100, 70, 0], 32, 85, 7, [0, 5], 650, 8), 60, 60), [(INF, 2), NO, NO]) } },
    vs(unit("Jaguar Warrior", 2, INF | UNIQ, [60, 0, 30, 0], 13, 55, 9, [1, 1], 1040, 5), [(INF, 8), (BLD, 2), NO]),
    Stats { aim: 75, ..vs(shoots(unit("Sling Guard", 2, ARCH | UNIQ, [35, 0, 35, 0], 15, 45, 5, [1, 2], 960, 6), 45, 21), [(INF, 3), NO, NO]) },
    Stats { aim: 85, through: 50, min_range: 20, ..vs(shoots(unit("Scorpion", 2, SIEGE, [0, 75, 75, 0], 30, 45, 14, [0, 6], 650, 9), 70, 36), [(INF, 3), (BLD, 2), NO]) },
    Stats { aim: 50, ..vs(shoots(unit("Hand Cannoneer", 3, ARCH | POWDER, [45, 0, 50, 0], 30, 42, 17, [1, 0], 960, 8), 65, 34), [(INF, 9), (SPEAR, 1), NO]) },
    Stats { aim: 80, ..Stats { range: 120, min_range: 40, reload: 65, splash: 5, ..vs(unit("Bombard Cannon", 3, SIEGE | POWDER, [0, 200, 200, 0], 50, 80, 40, [2, 5], 650, 14), [(BLD, 110), (SIEGE, 30), (SHIP, 40)]) } },
    vs(unit("Eagle Warrior", 1, INF | LOCAL, [30, 0, 45, 0], 32, 40, 4, [0, 3], 1250, 7), [(HOLY, 8), (SIEGE, 4), (CAV, 3)]),
    Stats { range: 10, reload: 22, lance: 30, ..unit("Steppe Lancer", 2, CAV | MCAV | LOCAL, [70, 0, 45, 0], 24, 72, 9, [0, 1], 1450, 5) },
    Stats { aim: 70, ..vs(shoots(unit("Camel Archer", 2, CAV | ARCH | CAMEL | LOCAL, [0, 50, 60, 0], 32, 65, 6, [0, 1], 1380, 6), 40, 20), [(CAV, 3), (SPEAR, 1), NO]) },
    Stats { reload: 20, splash: 5, ..vs(unit("Battle Elephant", 2, CAV | MCAV | LOCAL, [120, 0, 75, 0], 28, 195, 10, [1, 2], 880, 5), [(BLD, 7), NO, NO]) },
    Stats { aim: 75, ..vs(shoots(unit("Elephant Archer", 2, CAV | ARCH | LOCAL, [90, 0, 70, 0], 32, 200, 6, [0, 3], 860, 7), 45, 22), [(SPEAR, 1), (INF, 1), NO]) },
    Stats { once: true, splash: 5, ..vs(unit("Petard", 2, SIEGE, [65, 0, 20, 0], 25, 50, 25, [0, 2], 800, 4), [(BLD, 350), (WALL, 500), NO]) },
    // Carries others and does no harm itself, see `World::scale`.
    unit("Siege Tower", 2, SIEGE, [0, 150, 75, 0], 36, 220, 0, [-2, 100], 1050, 6),
    unit("Fishing Ship", 0, SHIP, [0, 75, 0, 0], 40, 60, 0, [0, 4], 1260, 6),
    Stats { aim: 80, ..vs(shoots(unit("Galley", 1, SHIP, [0, 90, 30, 0], 45, 120, 6, [0, 6], 1430, 8), 50, 30), [(SHIP, 6), (BLD, 4), NO]) },
    Stats { range: 22, reload: 10, ..vs(unit("Fire Ship", 1, SHIP, [0, 75, 45, 0], 45, 110, 3, [0, 4], 1200, 6), [(SHIP, 3), (BLD, 1), NO]) },
    Stats { once: true, splash: 25, ..vs(unit("Demolition Ship", 1, SHIP, [0, 70, 50, 0], 31, 60, 110, [0, 3], 1600, 6), [(BLD, 110), NO, NO]) },
    Stats { aim: 80, through: 50, ..vs(shoots(unit("Caravel", 2, SHIP | SAIL | UNIQ, [0, 100, 40, 0], 40, 125, 6, [0, 6], 1480, 9), 55, 30), [(SHIP, 8), (BLD, 4), NO]) },
    Stats { aim: 70, arrows: 2, ..vs(shoots(unit("Galleass", 2, SHIP | SAIL | UNIQ, [0, 140, 75, 0], 55, 210, 8, [1, 7], 1150, 9), 60, 40), [(SHIP, 7), (BLD, 8), NO]) },
    Stats { aim: 80, loot: 100, ..vs(shoots(unit("Dhow", 2, SHIP | SAIL | UNIQ, [0, 80, 25, 0], 32, 95, 5, [0, 5], 1750, 8), 45, 28), [(SHIP, 6), (BLD, 2), NO]) },
    unit("Transport Ship", 1, SHIP, [0, 125, 0, 0], 40, 150, 0, [4, 8], 1450, 6),
    Stats { aim: 70, ..Stats { range: 130, min_range: 30, reload: 80, splash: 5, ..vs(unit("Cannon Galleon", 3, SHIP | POWDER, [0, 200, 150, 0], 50, 120, 12, [0, 6], 1100, 15), [(BLD, 170), NO, NO]) } },
    // Nobody trains one: see `Victory::Regicide`.
    unit("King", 9, HOLY, [0, 0, 500, 0], 1, 75, 0, [1, 1], 1320, 6),
    Stats { aim: 90, ..Stats { range: 60, atk: 5, pierce: true, arrows: 3, ..bld("Town Center", 2, 4, [0, 275, 0, 100], 150, 2400, [3, 5], 8) } },
    bld("House", 0, 2, [0, 25, 0, 0], 25, 550, [0, 7], 3),
    bld("Mill", 0, 2, [0, 100, 0, 0], 35, 600, [0, 7], 6),
    bld("Lumber Camp", 0, 2, [0, 100, 0, 0], 35, 600, [0, 7], 6),
    bld("Mining Camp", 0, 2, [0, 100, 0, 0], 35, 600, [0, 7], 6),
    bld("Farm", 0, 3, [0, 60, 0, 0], 15, 480, [0, 0], 2),
    bld("Barracks", 0, 3, [0, 175, 0, 0], 50, 1200, [0, 7], 6),
    bld("Archery Range", 1, 3, [0, 175, 0, 0], 50, 1500, [1, 8], 6),
    bld("Stable", 1, 3, [0, 175, 0, 0], 50, 1500, [1, 8], 6),
    bld("Siege Workshop", 2, 3, [0, 200, 0, 0], 40, 1500, [1, 8], 6),
    bld("Blacksmith", 1, 3, [0, 150, 0, 0], 40, 1800, [1, 8], 6),
    bld("Market", 1, 3, [0, 175, 0, 0], 60, 1800, [1, 8], 6),
    // Shoots only once something gives it an attack.
    Stats { aim: 85, ..Stats { range: 60, pierce: true, arrows: 2, ..bld("Monastery", 2, 3, [0, 175, 0, 0], 40, 1800, [1, 8], 6) } },
    bld("Pasture", 0, 3, [0, 140, 0, 0], 40, 700, [0, 7], 5),
    Stats { aim: 85, ..Stats { range: 70, pierce: true, arrows: 2, bonus: [(SHIP, 4), NO, NO, NO, NO], ..bld("Dock", 0, 3, [0, 150, 0, 0], 35, 1800, [0, 8], 6) } },
    Stats { aim: 85, ..Stats { range: 80, min_range: 10, atk: 5, pierce: true, bonus: [(SHIP, 5), NO, NO, NO, NO], ..bld("Watch Tower", 1, 1, [0, 50, 0, 125], 80, 1020, [1, 7], 10) } },
    Stats { aim: 90, ..Stats { range: 80, min_range: 10, atk: 90, pierce: true, reload: 60, class: BLD | POWDER, ..bld("Bombard Tower", 3, 1, [0, 0, 100, 125], 80, 2000, [3, 9], 10) } },
    // Ranges count from the middle: with 8 tiles mangonels and bows took a castle from outside its reach.
    Stats { aim: 90, ..Stats { range: 100, min_range: 10, atk: 11, pierce: true, arrows: 4, ..bld("Castle", 2, 4, [0, 0, 0, 650], 200, 4800, [8, 11], 11) } },
    Stats { aim: 90, ..Stats { range: 85, min_range: 10, atk: 9, pierce: true, arrows: 3, class: BLD | LOCAL, ..bld("Stronghold", 2, 3, [0, 0, 0, 350], 110, 2600, [5, 10], 10) } },
    Stats { class: BLD | LOCAL, ..bld("Feitoria", 3, 3, [0, 250, 250, 0], 90, 2400, [2, 9], 7) },
    Stats { class: BLD | LOCAL, ..bld("Caravanserai", 2, 3, [0, 175, 0, 50], 50, 1800, [2, 9], 7) },
    bld("Embassy", 1, 2, [0, 150, 100, 0], 50, 900, [1, 8], 4),
    // Of no age, so that nobody can order one: it is given, see `World::flee`.
    bld("Camp", 9, 2, [0, 50, 0, 0], 20, 700, [0, 7], 6),
    bld("University", 2, 3, [0, 200, 0, 0], 50, 1800, [1, 8], 6),
    bld("Wonder", 3, 5, [1000, 1000, 1000, 1000], 2500, 6000, [8, 11], 8),
    Stats { class: BLD | WALL, ..bld("Palisade Wall", 0, 1, [0, 3, 0, 0], 6, 250, [2, 5], 2) },
    Stats { class: BLD | WALL, ..bld("Stone Wall", 1, 1, [0, 0, 0, 5], 8, 1500, [8, 10], 2) },
    // Gates are longer than one tile; see gate.rs for their footprint.
    Stats { class: BLD | WALL, ..bld("Gate", 1, 1, [0, 0, 0, 30], 30, 2000, [6, 10], 4) },
    Stats { class: BLD | WALL, ..bld("Palisade Gate", 0, 1, [0, 30, 0, 0], 15, 400, [2, 5], 4) },
];

#[derive(Clone, Copy, Debug)]
pub enum Who {
    Kind(Kind), Class(u32), Player,
    /// Whoever is of both classes.
    Both(u32, u32),
    /// Whatever is trained in this building.
    From(Kind),
    /// Units that cost any of this resource.
    Paid(usize),
}

#[derive(Clone, Copy, Debug)]
pub enum What {
    Hp, HpPct, Atk, ArmorM, ArmorP, Range, MinRange, ReloadPct, SpeedPct, Los, CostPct, TimePct, Regen, Aim, Lead,
    Bonus(u32),
    /// Points in the first blow of a fight, and the blast of a sinking ship.
    First, Blast,
    /// Places aboard a ship.
    Hold,
    /// Without this technology the kind cannot be made at all.
    Opens,
    /// Percent of one resource in the price.
    CostOf(usize),
    /// Pierce armour while standing still, plunder, and what counts on home ground alone. `HomeHp` is for units or, with `Player`, for all.
    StillArmorP, LootPct, HomeHit, HomeArmorM, HomeArmorP,
    // Player-wide:
    GatherPct(usize), FarmPct, Manor, CarryPct, FarmFood, BuildPct, FishPct, Loot, HomeHp, HomeAtk, HomeVill,
    /// Percent of the price of technologies researched in a building.
    TechPct(Kind),
    // See `Eco`:
    FarmFoodPct, FarmCarry, Terrace, Seam, Free, Fee, HomeShare, GuestHeal, GuestSpeed, Ambush, Parting, Ransom,
    /// Monks and those they work on, shelter, livestock and sight of the enemy, see `Eco`.
    Rested, Resist, Pious, Heresy, Redeem, Atone, Mend, Herd, Spy,
    // Between allies, see `Eco`:
    TradePct, Partner, Joint, JointLoot, Gift, Legion, Refuge, Hunt, Lodging, Toll, Concord, Abroad, Learn,
    // Livestock, see `Eco`:
    Meat, Fat, Hides,
    // What a university teaches, see `Eco`:
    Claim, Uphill, Steady, Drain,
}
use What::*;
type Fx = (Who, What, i32);

/// Which technologies somebody has, one bit each.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct TechSet([u128; 2]);
impl TechSet {
    pub fn has(&self, i: usize) -> bool { self.0[i >> 7] >> (i & 127) & 1 == 1 }
    pub fn add(&mut self, i: usize) { self.0[i >> 7] |= 1 << (i & 127) }
    pub fn drop(&mut self, i: usize) { self.0[i >> 7] &= !(1 << (i & 127)) }
    pub fn with(mut self, i: usize) -> TechSet { self.add(i); self }
}
impl From<u128> for TechSet { fn from(v: u128) -> TechSet { TechSet([v, 0]) } }
impl FromIterator<usize> for TechSet { fn from_iter<T: IntoIterator<Item = usize>>(v: T) -> TechSet { v.into_iter().fold(TechSet::default(), TechSet::with) } }

pub struct Tech {
    pub name: &'static str,
    pub cost: Cost,
    pub time: i32,
    pub at: Kind,
    pub age: u8,
    pub req: Option<u8>,
    pub icon: &'static str,
    pub desc: &'static str,
    pub fx: &'static [Fx],
    /// Peoples who can have it, one bit each in the order of `CIVS`; `Civ::missing_tech` takes away more.
    pub civs: u32,
}

const fn k(x: Kind) -> Who { Who::Kind(x) }
const fn c(x: u32) -> Who { Who::Class(x) }
const P: Who = Who::Player;
const MOUNTED: Who = Who::Both(CAV, ARCH);

#[allow(clippy::too_many_arguments)]
const fn t(name: &'static str, at: Kind, age: u8, req: i16, cost: Cost, time: i32, icon: &'static str, desc: &'static str, fx: &'static [Fx]) -> Tech {
    Tech { name, at, age, req: if req < 0 { None } else { Some(req as u8) }, cost, time, icon, desc, fx, civs: u32::MAX }
}
/// For one people alone, by its place in `CIVS`.
const fn only(civ: u8, t: Tech) -> Tech { Tech { civs: 1 << civ, ..t } }
/// For everyone but the peoples in `civs`, one bit each.
const fn except(civs: u32, t: Tech) -> Tech { Tech { civs: !civs, ..t } }
const BRITONS: u32 = 1;
const FRANKS: u32 = 2;
const BYZANTINES: u32 = 4;
const MONGOLS: u32 = 8;
const VIKINGS: u32 = 16;
const SARACENS: u32 = 32;
const JAPANESE: u32 = 64;
const CHINESE: u32 = 128;

/// Technologies 0..3 are the age advances; the rest are ordinary. `req` is an index into this table.
/// Players keep one bit for each in a `TechSet`, and orders name them in a byte, so 256 is the limit.
pub static TECHS: [Tech; 199] = [
    t("Feudal Age", TownCenter, 0, -1, [500, 0, 0, 0], 130, "i_age", "Advance to the Feudal Age", &[]),
    t("Castle Age", TownCenter, 1, -1, [800, 0, 200, 0], 160, "i_age", "Advance to the Castle Age", &[]),
    t("Imperial Age", TownCenter, 2, -1, [1000, 0, 800, 0], 190, "i_age", "Advance to the Imperial Age", &[]),
    // Economy
    t("Wheelbarrow", TownCenter, 1, -1, [175, 50, 0, 0], 75, "i_barrow", "Villagers move 10% faster, carry 25% more", &[(k(Villager), SpeedPct, 10), (P, CarryPct, 25)]),
    t("Hand Cart", TownCenter, 2, 3, [300, 200, 0, 0], 55, "i_barrow", "Villagers move 10% faster, carry 50% more", &[(k(Villager), SpeedPct, 10), (P, CarryPct, 50)]),
    t("Double-Bit Axe", LumberCamp, 1, -1, [100, 50, 0, 0], 25, "i_axe", "Wood gathered 20% faster", &[(P, GatherPct(WOOD), 20)]),
    t("Bow Saw", LumberCamp, 2, 5, [150, 100, 0, 0], 50, "i_axe", "Wood gathered 20% faster", &[(P, GatherPct(WOOD), 20)]),
    t("Two-Man Saw", LumberCamp, 3, 6, [300, 200, 0, 0], 100, "i_axe", "Wood gathered 10% faster", &[(P, GatherPct(WOOD), 10)]),
    t("Horse Collar", Mill, 1, -1, [75, 75, 0, 0], 20, "i_plough", "Farms hold 75 more food", &[(P, FarmFood, 75)]),
    t("Heavy Plow", Mill, 2, 8, [125, 125, 0, 0], 40, "i_plough", "Farms hold 125 more food, worked 10% faster", &[(P, FarmFood, 125), (P, FarmPct, 10)]),
    t("Crop Rotation", Mill, 3, 9, [250, 250, 0, 0], 70, "i_plough", "Farms hold 175 more food, worked 10% faster", &[(P, FarmFood, 175), (P, FarmPct, 10)]),
    t("Gold Mining", MiningCamp, 1, -1, [100, 75, 0, 0], 30, "i_pick", "Gold and stone mined 15% faster", &[(P, GatherPct(GOLD), 15), (P, GatherPct(STONE), 15)]),
    t("Shaft Mining", MiningCamp, 2, 11, [200, 150, 0, 0], 75, "i_pick", "Gold and stone mined 15% faster", &[(P, GatherPct(GOLD), 15), (P, GatherPct(STONE), 15)]),
    t("Gillnet", Dock, 2, -1, [150, 200, 0, 0], 45, "i_ship", "Fishing ships work 25% faster", &[(P, FishPct, 25)]),
    // Blacksmith
    t("Forging", Blacksmith, 1, -1, [150, 0, 0, 0], 50, "i_forge", "Infantry and cavalry +1 attack", &[(c(INF | MCAV), Atk, 1)]),
    t("Iron Casting", Blacksmith, 2, 14, [220, 0, 120, 0], 75, "i_forge", "Infantry and cavalry +1 attack", &[(c(INF | MCAV), Atk, 1)]),
    t("Blast Furnace", Blacksmith, 3, 15, [275, 0, 225, 0], 100, "i_forge", "Infantry and cavalry +2 attack", &[(c(INF | MCAV), Atk, 2)]),
    t("Fletching", Blacksmith, 1, -1, [100, 0, 50, 0], 30, "i_fletch", "Archers, ships and towers +1 attack, +1 range", &[(c(ARCH), Atk, 1), (c(ARCH), Range, 10), (c(ARCH), Los, 1), (k(Galley), Atk, 1), (k(Galley), Range, 10), (c(SAIL), Atk, 1), (c(SAIL), Range, 10), (k(Tower), Atk, 1), (k(Castle), Atk, 1), (k(TownCenter), Atk, 1)]),
    t("Bodkin Arrow", Blacksmith, 2, 17, [200, 0, 100, 0], 35, "i_fletch", "Archers, ships and towers +1 attack, +1 range", &[(c(ARCH), Atk, 1), (c(ARCH), Range, 10), (c(ARCH), Los, 1), (k(Galley), Atk, 1), (k(Galley), Range, 10), (c(SAIL), Atk, 1), (c(SAIL), Range, 10), (k(Tower), Atk, 1), (k(Castle), Atk, 1), (k(TownCenter), Atk, 1)]),
    t("Bracer", Blacksmith, 3, 18, [300, 0, 200, 0], 40, "i_fletch", "Archers, ships and towers +1 attack, +1 range", &[(c(ARCH), Atk, 1), (c(ARCH), Range, 10), (c(ARCH), Los, 1), (k(Galley), Atk, 1), (k(Galley), Range, 10), (c(SAIL), Atk, 1), (c(SAIL), Range, 10), (k(Tower), Atk, 1), (k(Castle), Atk, 1)]),
    t("Scale Mail", Blacksmith, 1, -1, [100, 0, 0, 0], 40, "i_infarmor", "Infantry +1/+1 armour", &[(c(INF), ArmorM, 1), (c(INF), ArmorP, 1)]),
    t("Chain Mail", Blacksmith, 2, 20, [200, 0, 100, 0], 55, "i_infarmor", "Infantry +1/+1 armour", &[(c(INF), ArmorM, 1), (c(INF), ArmorP, 1)]),
    t("Plate Mail", Blacksmith, 3, 21, [300, 0, 150, 0], 70, "i_infarmor", "Infantry +1/+2 armour", &[(c(INF), ArmorM, 1), (c(INF), ArmorP, 2)]),
    t("Scale Barding", Blacksmith, 1, -1, [150, 0, 0, 0], 45, "i_cavarmor", "Cavalry +1/+1 armour", &[(c(MCAV), ArmorM, 1), (c(MCAV), ArmorP, 1)]),
    t("Chain Barding", Blacksmith, 2, 23, [250, 0, 150, 0], 60, "i_cavarmor", "Cavalry +1/+1 armour", &[(c(MCAV), ArmorM, 1), (c(MCAV), ArmorP, 1)]),
    t("Plate Barding", Blacksmith, 3, 24, [350, 0, 200, 0], 75, "i_cavarmor", "Cavalry +1/+2 armour", &[(c(MCAV), ArmorM, 1), (c(MCAV), ArmorP, 2)]),
    t("Padded Armour", Blacksmith, 1, -1, [100, 0, 0, 0], 40, "i_archarmor", "Archers +1/+1 armour", &[(c(ARCH), ArmorM, 1), (c(ARCH), ArmorP, 1)]),
    t("Leather Armour", Blacksmith, 2, 26, [150, 0, 150, 0], 55, "i_archarmor", "Archers +1/+1 armour", &[(c(ARCH), ArmorM, 1), (c(ARCH), ArmorP, 1)]),
    t("Ring Armour", Blacksmith, 3, 27, [250, 0, 250, 0], 70, "i_archarmor", "Archers +1/+2 armour", &[(c(ARCH), ArmorM, 1), (c(ARCH), ArmorP, 2)]),
    // Unit lines
    t("Man-at-Arms", Barracks, 1, -1, [100, 0, 40, 0], 40, "i_upgrade", "Militia +5 health, +1 attack", &[(k(Militia), Hp, 5), (k(Militia), Atk, 1)]),
    t("Long Swordsman", Barracks, 2, 29, [200, 0, 65, 0], 45, "i_upgrade", "Swordsmen +10 health, +2 attack", &[(k(Militia), Hp, 10), (k(Militia), Atk, 2)]),
    t("Champion", Barracks, 3, 30, [600, 0, 300, 0], 85, "i_upgrade", "Swordsmen +10 health, +3 attack, +1 armour", &[(k(Militia), Hp, 10), (k(Militia), Atk, 3), (k(Militia), ArmorM, 1)]),
    t("Pikeman", Barracks, 2, -1, [215, 0, 90, 0], 45, "i_upgrade", "Spearmen +10 health, +7 against cavalry", &[(k(Spearman), Hp, 10), (k(Spearman), Bonus(CAV), 7)]),
    t("Halberdier", Barracks, 3, 32, [300, 0, 600, 0], 50, "i_upgrade", "Spearmen +5 health, +10 against cavalry", &[(k(Spearman), Hp, 5), (k(Spearman), Bonus(CAV), 10)]),
    t("Crossbowman", ArcheryRange, 2, -1, [125, 0, 75, 0], 35, "i_upgrade", "Archers +5 health, +1 attack, +1 range, +5 accuracy", &[(k(Archer), Hp, 5), (k(Archer), Atk, 1), (k(Archer), Range, 10), (k(Archer), Aim, 5)]),
    t("Arbalester", ArcheryRange, 3, 34, [350, 0, 300, 0], 50, "i_upgrade", "Archers +5 health, +2 attack, +5 accuracy, +1 against infantry", &[(k(Archer), Hp, 5), (k(Archer), Atk, 2), (k(Archer), Aim, 5), (k(Archer), Bonus(INF), 1)]),
    t("Elite Skirmisher", ArcheryRange, 2, -1, [0, 230, 130, 0], 50, "i_upgrade", "Skirmishers +5 health, +1 attack, +1 range, +1 pierce armour, +5 accuracy", &[(k(Skirmisher), Aim, 5), (k(Skirmisher), Hp, 5), (k(Skirmisher), Atk, 1), (k(Skirmisher), Range, 10), (k(Skirmisher), ArmorP, 1), (k(Skirmisher), Bonus(ARCH), 1)]),
    t("Heavy Horse Archer", ArcheryRange, 3, -1, [900, 0, 500, 0], 50, "i_upgrade", "Horse archers +10 health, +1 attack, +1 armour, +10 accuracy", &[(k(HorseArcher), Aim, 10), (k(HorseArcher), Hp, 10), (k(HorseArcher), Atk, 1), (k(HorseArcher), ArmorM, 1)]),
    t("Light Cavalry", Stable, 2, -1, [150, 0, 50, 0], 45, "i_upgrade", "Scouts +15 health, +3 attack", &[(k(Scout), Hp, 15), (k(Scout), Atk, 3)]),
    t("Cavalier", Stable, 3, -1, [300, 0, 300, 0], 100, "i_upgrade", "Knights +20 health, +2 attack", &[(k(Knight), Hp, 20), (k(Knight), Atk, 2)]),
    t("Paladin", Stable, 3, 39, [1300, 0, 750, 0], 170, "i_upgrade", "Knights +40 health, +2 attack, +1 pierce armour", &[(k(Knight), Hp, 40), (k(Knight), Atk, 2), (k(Knight), ArmorP, 1)]),
    t("Heavy Camel", Stable, 3, -1, [325, 0, 360, 0], 125, "i_upgrade", "Camels +20 health, +1 attack, +9 against cavalry", &[(k(Camel), Hp, 20), (k(Camel), Atk, 1), (k(Camel), Bonus(CAV), 9)]),
    t("Siege Engineers", University, 3, -1, [0, 500, 600, 0], 60, "i_upgrade", "Siege +25% health, mangonels +15 attack, +1 range", &[(c(SIEGE), HpPct, 25), (k(Mangonel), Atk, 15), (k(Mangonel), Range, 10)]),
    t("Elite Guard", Castle, 3, -1, [800, 0, 600, 0], 60, "i_upgrade", "Unique unit +15% health, +2 attack, +1/+1 armour", &[(c(UNIQ), HpPct, 15), (c(UNIQ), Atk, 2), (c(UNIQ), ArmorM, 1), (c(UNIQ), ArmorP, 1)]),
    t("Hoardings", Castle, 3, -1, [0, 400, 0, 400], 75, "i_military", "Buildings +20% health", &[(c(BLD), HpPct, 20)]),
    t("Careening", Dock, 2, -1, [250, 0, 150, 0], 50, "i_ship", "Ships +15% health, +1 pierce armour; transports carry 5 more", &[(c(SHIP), HpPct, 15), (c(SHIP), ArmorP, 1), (k(Transport), Hold, 5)]),
    t("Galleon", Dock, 3, 151, [400, 0, 315, 0], 60, "i_ship", "Galleys and special ships +2 attack, +1 pierce armour, +15 health", &[(k(Galley), Atk, 2), (k(Galley), ArmorP, 1), (k(Galley), Hp, 15), (c(SAIL), Atk, 2), (c(SAIL), ArmorP, 1), (c(SAIL), Hp, 15)]),
    t("Deep Mining", MiningCamp, 2, -1, [500, 300, 0, 0], 70, "i_pick", "Mining camps can sink a deep mine under seams that are still active, tripling them", &[]),
    t("Sanctity", Monastery, 2, -1, [0, 0, 120, 0], 60, "i_bell", "Monks +20 health", &[(k(Monk), Hp, 20)]),
    t("Fervor", Monastery, 2, -1, [0, 0, 140, 0], 50, "i_bell", "Monks move 15% faster", &[(k(Monk), SpeedPct, 15)]),
    // Later steps of lines that stopped short
    except(BRITONS | VIKINGS | JAPANESE, t("Hussar", Stable, 3, 38, [500, 0, 250, 0], 50, "i_upgrade", "Scouts +15 health, +2 attack", &[(k(Scout), Hp, 15), (k(Scout), Atk, 2)])),
    except(BYZANTINES | SARACENS, t("Covered Ram", SiegeWorkshop, 3, -1, [400, 0, 300, 0], 60, "i_upgrade", "Rams +50 health, +40 against buildings", &[(k(Ram), Hp, 50), (k(Ram), Bonus(BLD), 40)])),
    except(BRITONS | FRANKS | VIKINGS | JAPANESE, t("Heavy Mangonel", SiegeWorkshop, 3, -1, [600, 0, 450, 0], 75, "i_upgrade", "Mangonels +15 health, +10 attack", &[(k(Mangonel), Hp, 15), (k(Mangonel), Atk, 10)])),
    except(MONGOLS | VIKINGS, t("Guard Tower", University, 2, -1, [200, 250, 0, 0], 40, "i_military", "Watch towers +2 attack, +30% health", &[(k(Tower), Atk, 2), (k(Tower), HpPct, 30)])),
    except(MONGOLS, t("Builders' Guild", University, 2, -1, [200, 150, 0, 0], 45, "i_build", "Villagers put up buildings a third faster", &[(P, BuildPct, 34)])),
    except(MONGOLS | VIKINGS | CHINESE, t("Open-Air Sermons", Monastery, 3, 48, [0, 0, 250, 0], 55, "i_bell", "Monks convert from 2 tiles farther away", &[(k(Monk), Range, 20)])),
    // One for each people, in the order of `CIVS`
    only(0, t("Sunday Practice", Castle, 3, -1, [450, 350, 0, 0], 50, "i_fletch", "Longbowmen and archers shoot 10% faster", &[(k(Longbowman), ReloadPct, -10), (k(Archer), ReloadPct, -10)])),
    only(1, t("Couched Lances", Castle, 3, -1, [500, 0, 350, 0], 50, "i_attack", "Knights and scouts +2 attack", &[(k(Knight), Atk, 2), (k(Scout), Atk, 2)])),
    only(2, t("Theme Levies", Castle, 3, -1, [500, 350, 0, 0], 50, "i_infarmor", "Spearmen, skirmishers and camels +10 health", &[(k(Spearman), Hp, 10), (k(Skirmisher), Hp, 10), (k(Camel), Hp, 10)])),
    only(3, t("Remounts", Castle, 3, -1, [450, 0, 350, 0], 50, "i_cavarmor", "Mangudai, horse archers and scouts +10 health, 5% faster", &[(k(Mangudai), Hp, 10), (k(Mangudai), SpeedPct, 5), (k(HorseArcher), Hp, 10), (k(HorseArcher), SpeedPct, 5), (k(Scout), Hp, 10), (k(Scout), SpeedPct, 5)])),
    only(4, t("Shield Wall", Castle, 3, -1, [500, 300, 0, 0], 50, "i_hold", "Infantry +2 pierce armour", &[(c(INF), ArmorP, 2)])),
    only(5, t("Furusiyya", Castle, 3, -1, [450, 0, 350, 0], 50, "i_attack", "Mamluks and camels +2 attack, +1 pierce armour", &[(k(Mameluke), Atk, 2), (k(Mameluke), ArmorP, 1), (k(Camel), Atk, 2), (k(Camel), ArmorP, 1)])),
    only(6, t("Bizen Blades", Castle, 3, -1, [500, 0, 350, 0], 50, "i_forge", "Infantry +2 attack", &[(c(INF), Atk, 2)])),
    only(7, t("Gunpowder Works", Castle, 3, -1, [500, 0, 400, 0], 50, "i_forge", "Repeating crossbows +1 attack, mangonels +10, demolition ships +25", &[(k(Repeater), Atk, 1), (k(Mangonel), Atk, 10), (k(DemoShip), Atk, 25)])),
    // Aim
    t("Archery Butts", ArcheryRange, 1, -1, [75, 100, 0, 0], 35, "i_fletch", "Archers of every kind +6 accuracy", &[(c(ARCH), Aim, 6)]),
    t("Marksmanship", ArcheryRange, 3, 64, [300, 0, 250, 0], 60, "i_fletch", "Archers of every kind +8 accuracy", &[(c(ARCH), Aim, 8)]),
    t("Ballistics", University, 2, -1, [250, 175, 0, 0], 55, "i_fletch", "Archers, warships, towers and castles aim ahead of moving targets. Only a change of direction still dodges", &[(c(ARCH), Lead, 100), (k(Galley), Lead, 100), (c(SAIL), Lead, 100), (k(Tower), Lead, 100), (k(Castle), Lead, 100), (k(TownCenter), Lead, 100)]),
    t("Plumb and Level", SiegeWorkshop, 3, -1, [0, 350, 300, 0], 55, "i_upgrade", "Mangonels and trebuchets +20 accuracy", &[(k(Mangonel), Aim, 20), (k(Trebuchet), Aim, 20)]),
    t("Arrow Loops", Tower, 2, -1, [0, 150, 0, 100], 40, "i_military", "Towers, castles and town centers +10 accuracy", &[(k(Tower), Aim, 10), (k(Castle), Aim, 10), (k(TownCenter), Aim, 10)]),
    t("Fighting Tops", Dock, 2, -1, [150, 150, 0, 0], 45, "i_ship", "Galleys and special ships +10 accuracy", &[(k(Galley), Aim, 10), (c(SAIL), Aim, 10)]),
    // Plunder and home ground
    t("Foraging Parties", Barracks, 1, -1, [100, 50, 0, 0], 40, "i_attack", "Plunder 5 more percent of the cost of what you kill and destroy", &[(P, Loot, 5)]),
    t("Baggage Train", Market, 2, -1, [200, 0, 150, 0], 50, "i_attack", "Plunder 5 more percent of the cost of what you kill and destroy", &[(P, Loot, 5)]),
    except(MONGOLS | VIKINGS, t("Village Watch", TownCenter, 1, -1, [100, 50, 0, 0], 40, "i_bell", "Villagers +3 attack on your own ground", &[(P, HomeVill, 3)])),
    except(MONGOLS | VIKINGS | SARACENS, t("Home Guard", Castle, 2, -1, [300, 0, 200, 0], 50, "i_hold", "Your units +10% health and +10% attack on your own ground; allies there get half", &[(P, HomeHp, 10), (P, HomeAtk, 10)])),
    // Between allies
    t("Merchant Quarter", Market, 2, -1, [150, 200, 0, 0], 45, "i_sell", "Allied trade carts leave you 5 more percent of what they earn at your markets", &[(P, Partner, 5)]),
    // One for each of the later peoples, in the order of `CIVS`; those of peoples strong early come an age sooner.
    only(8, t("Border Forts", Castle, 3, -1, [450, 0, 350, 0], 50, "i_infarmor", "Your units +2 melee armour on your own ground", &[(c(MEN), HomeArmorM, 2)])),
    only(9, t("Letters of Marque", Castle, 2, -1, [250, 0, 250, 0], 50, "i_attack", "Plunder 10 more percent of the cost of what you kill and destroy", &[(P, Loot, 10)])),
    only(10, t("Trading Posts", Castle, 3, -1, [300, 0, 200, 0], 50, "i_sell", "Your markets take a fee of 10% instead of 15%, and 15 more percent of what allied trade carts earn there", &[(P, Fee, -5), (P, Partner, 15)])),
    only(11, t("Bills of Exchange", Castle, 2, -1, [200, 0, 200, 0], 50, "i_sell", "Your markets take a fee of 7% instead of 15%", &[(P, Fee, -8)])),
    only(12, t("Pay of the Cantons", Castle, 2, -1, [350, 0, 200, 0], 50, "i_upgrade", "Reislaufers train 20% faster and move 5% faster; troops you give to an ally keep 10% more health", &[(k(Reislaufer), TimePct, -20), (k(Reislaufer), SpeedPct, 5), (P, Gift, 10)])),
    only(13, t("Hill Clans", Castle, 2, -1, [250, 100, 0, 0], 45, "i_bell", "Villagers +3 attack on your own ground", &[(P, HomeVill, 3)])),
    only(14, t("Zasechnaya Line", Castle, 2, -1, [100, 250, 0, 0], 45, "i_hold", "Palisades and palisade gates +100% health", &[(k(Palisade), HpPct, 100), (k(PalisadeGate), HpPct, 100)])),
    only(15, t("Pospolite Call", Castle, 3, -1, [450, 0, 250, 0], 50, "i_attack", "Knights train 30% faster", &[(k(Knight), TimePct, -30)])),
    only(16, t("Border Riders", Castle, 2, -1, [300, 0, 150, 0], 45, "i_attack", "Scouts +2 attack against archers", &[(k(Scout), Bonus(ARCH), 2)])),
    only(17, t("Wagon Fort", Castle, 3, -1, [0, 400, 300, 0], 50, "i_hold", "War Wagons +4 pierce armour while they stand still", &[(k(WarWagon), StillArmorP, 4)])),
    only(18, t("Great Bombard", Castle, 3, -1, [0, 350, 350, 0], 50, "i_upgrade", "Trebuchets +25% damage to walls and gates", &[(k(Trebuchet), Bonus(WALL), 55)])),
    only(19, t("Royal Road", Castle, 2, -1, [350, 0, 250, 0], 50, "i_cavarmor", "Trade carts move 25% faster, War Elephants 10%", &[(k(WarElephant), SpeedPct, 10), (k(TradeCart), SpeedPct, 25)])),
    only(20, t("Mountain Towers", Castle, 2, -1, [0, 200, 0, 250], 45, "i_military", "Watch towers +2 range", &[(k(Tower), Range, 20), (k(Tower), Los, 2)])),
    only(21, t("Desert Raids", Castle, 2, -1, [300, 0, 250, 0], 50, "i_attack", "Camels plunder twice as much", &[(c(CAMEL), LootPct, 100)])),
    only(22, t("Salt and Gold", Castle, 2, -1, [250, 200, 0, 0], 50, "i_pick", "Gold mines last 30% longer", &[(P, Seam, 30)])),
    only(23, t("Rock Churches", Castle, 2, -1, [200, 0, 200, 0], 45, "i_bell", "Monasteries shoot, and your units +1 pierce armour on your own ground", &[(c(MEN), HomeArmorP, 1), (k(Monastery), Atk, 5)])),
    only(24, t("Monsoon Winds", Castle, 2, -1, [250, 200, 0, 0], 50, "i_ship", "Ships move 15% faster", &[(c(SHIP), SpeedPct, 15)])),
    only(25, t("Last Charge", Castle, 3, -1, [500, 0, 350, 0], 50, "i_attack", "On your own ground whoever cuts down one of your units takes a last blow from it", &[(P, Parting, 100)])),
    only(26, t("Naval Guilds", Castle, 2, -1, [250, 200, 0, 0], 45, "i_ship", "Warships +15% health", &[(k(Galley), HpPct, 15), (k(FireShip), HpPct, 15), (k(DemoShip), HpPct, 15)])),
    only(27, t("Water Works", Castle, 3, -1, [300, 350, 0, 0], 50, "i_plough", "Farms hold 20% more food", &[(P, FarmFoodPct, 20)])),
    only(28, t("Night Ambush", Castle, 2, -1, [250, 0, 200, 0], 45, "i_attack", "On your own ground your units +2 attack in the first blow of a fight", &[(P, Ambush, 2)])),
    only(29, t("Beacon Chain", Castle, 3, -1, [0, 250, 0, 250], 50, "i_military", "Watch towers see 4 tiles farther and +2 attack", &[(k(Tower), Los, 4), (k(Tower), Atk, 2)])),
    only(30, t("Flower Wars", Castle, 2, -1, [300, 0, 250, 0], 45, "i_attack", "Infantry plunders twice as much, and captured villagers bring plunder too", &[(c(INF), LootPct, 100), (P, Ransom, 100)])),
    only(31, t("Terraces", Castle, 2, -1, [200, 250, 0, 0], 50, "i_plough", "Farms on hills hold 30% more food", &[(P, Terrace, 30)])),
    // What everybody else knew as well
    t("Loom", TownCenter, 0, -1, [0, 0, 50, 0], 25, "i_loom", "Villagers +15 health, +1/+2 armour", &[(k(Villager), Hp, 15), (k(Villager), ArmorM, 1), (k(Villager), ArmorP, 2)]),
    t("Town Watch", TownCenter, 1, -1, [75, 0, 0, 0], 25, "i_eye", "Buildings see 4 tiles farther", &[(c(BLD), Los, 4)]),
    t("Town Patrol", TownCenter, 2, 100, [300, 0, 100, 0], 40, "i_eye", "Buildings see 4 tiles farther", &[(c(BLD), Los, 4)]),
    t("Arson", Barracks, 1, -1, [75, 0, 25, 0], 25, "i_torch", "Infantry +2 attack against buildings", &[(c(INF), Bonus(BLD), 2)]),
    t("Gambesons", Barracks, 2, -1, [100, 0, 100, 0], 25, "i_archarmor", "Swordsmen +1 pierce armour", &[(k(Militia), ArmorP, 1)]),
    t("Squires", Barracks, 2, -1, [100, 0, 0, 0], 40, "i_boot", "Infantry moves 10% faster", &[(c(INF), SpeedPct, 10)]),
    t("Thumb Ring", ArcheryRange, 2, -1, [300, 250, 0, 0], 45, "i_thumb", "Archers of every kind shoot 8% faster, +5 accuracy", &[(c(ARCH), ReloadPct, -8), (c(ARCH), Aim, 5)]),
    t("Parthian Tactics", ArcheryRange, 3, -1, [200, 0, 250, 0], 65, "i_horse", "Mounted archers +1/+2 armour, +2 attack against spearmen", &[(MOUNTED, ArmorM, 1), (MOUNTED, ArmorP, 2), (MOUNTED, Bonus(SPEAR), 2)]),
    t("Bloodlines", Stable, 1, -1, [150, 0, 100, 0], 50, "i_horse", "Everybody mounted +20 health", &[(c(CAV), Hp, 20)]),
    t("Husbandry", Stable, 2, -1, [150, 0, 0, 0], 40, "i_shoe", "Everybody mounted moves 10% faster", &[(c(CAV), SpeedPct, 10)]),
    t("Chemistry", University, 3, -1, [300, 0, 200, 0], 70, "i_powder", "Archers, ships, towers and castles +1 attack with burning arrows. Opens the way to guns", &[(c(ARCH), Atk, 1), (k(Galley), Atk, 1), (c(SAIL), Atk, 1), (k(Tower), Atk, 1), (k(Castle), Atk, 1), (k(TownCenter), Atk, 1), (k(HandCannoneer), Opens, 1), (k(BombardCannon), Opens, 1), (k(CannonGalleon), Opens, 1)]),
    t("Masonry", University, 2, -1, [150, 175, 0, 0], 50, "i_trowel", "Buildings +10% health, +1/+1 armour", &[(c(BLD), HpPct, 10), (c(BLD), ArmorM, 1), (c(BLD), ArmorP, 1)]),
    t("Architecture", University, 3, 110, [300, 200, 0, 0], 70, "i_trowel", "Buildings +10% health, +1/+1 armour", &[(c(BLD), HpPct, 10), (c(BLD), ArmorM, 1), (c(BLD), ArmorP, 1)]),
    t("Keep", University, 3, 53, [500, 350, 0, 0], 75, "i_military", "Watch towers +2 attack, +30% health, +1/+1 armour", &[(k(Tower), Atk, 2), (k(Tower), HpPct, 30), (k(Tower), ArmorM, 1), (k(Tower), ArmorP, 1)]),
    t("Bombard Towers", University, 3, 109, [800, 400, 0, 0], 60, "i_cannon", "Villagers can build Bombard Towers", &[(k(BombardTower), Opens, 1)]),
    t("Heated Shot", University, 2, -1, [350, 0, 100, 0], 30, "i_torch", "Towers and castles +6 attack against ships", &[(k(Tower), Bonus(SHIP), 6), (k(BombardTower), Bonus(SHIP), 30), (k(Castle), Bonus(SHIP), 6)]),
    t("Murder Holes", University, 2, -1, [200, 0, 0, 100], 35, "i_military", "Towers and castles can hit those at the foot of their walls", &[(k(Tower), MinRange, -10), (k(BombardTower), MinRange, -10), (k(Castle), MinRange, -10)]),
    t("Arrowslits", University, 3, -1, [250, 250, 0, 0], 25, "i_military", "Watch towers +2 attack", &[(k(Tower), Atk, 2)]),
    t("Fortified Wall", University, 2, -1, [200, 100, 0, 0], 50, "i_trowel", "Stone walls and gates +50% health, +2 pierce armour", &[(k(Wall), HpPct, 50), (k(Wall), ArmorP, 2), (k(Gate), HpPct, 50), (k(Gate), ArmorP, 2)]),
    t("Conscription", Castle, 3, -1, [150, 0, 150, 0], 60, "i_drum", "Barracks, archery ranges, stables and castles train a third faster", &[(Who::From(Barracks), TimePct, -25), (Who::From(ArcheryRange), TimePct, -25), (Who::From(Stable), TimePct, -25), (Who::From(Castle), TimePct, -25)]),
    t("Sappers", Castle, 3, -1, [400, 200, 0, 0], 10, "i_build", "Villagers +15 attack against buildings", &[(k(Villager), Bonus(BLD), 15)]),
    t("Spies", Castle, 3, -1, [0, 0, 200, 0], 5, "i_spy", "You see everything your enemies see. Costs 200 gold for each of their villagers", &[(P, Spy, 1)]),
    t("Redemption", Monastery, 2, -1, [0, 0, 475, 0], 50, "i_cross_hand", "Monks can convert siege engines and most buildings", &[(P, Redeem, 1)]),
    t("Atonement", Monastery, 2, -1, [0, 0, 325, 0], 40, "i_cross_hand", "Monks can convert enemy monks", &[(P, Atone, 1)]),
    t("Herbal Medicine", Monastery, 2, -1, [0, 0, 200, 0], 35, "i_herb", "Units inside a building heal six times as fast", &[(P, Mend, 5)]),
    t("Devotion", Monastery, 2, -1, [100, 0, 200, 0], 40, "i_book", "Enemy monks take 40% longer to convert your units", &[(P, Resist, 40)]),
    t("Faith", Monastery, 3, 124, [550, 0, 750, 0], 60, "i_book", "Enemy monks take twice as long again to convert your units", &[(P, Resist, 100)]),
    t("Illumination", Monastery, 3, -1, [0, 0, 120, 0], 65, "i_book", "Monks rest half as long after a conversion", &[(P, Rested, 50)]),
    t("Theocracy", Monastery, 3, -1, [0, 0, 200, 0], 75, "i_bell", "Of several monks at one target only the one who converts it has to rest", &[(P, Pious, 1)]),
    t("Heresy", Monastery, 2, -1, [0, 0, 1000, 0], 60, "i_torch", "Your units die rather than change sides", &[(P, Heresy, 1)]),
    t("Caravan", Market, 2, -1, [200, 0, 200, 0], 40, "i_wagon", "Trade carts move 20% faster", &[(k(TradeCart), SpeedPct, 20)]),
    t("Coinage", Market, 1, -1, [200, 0, 100, 0], 50, "i_coins", "Half as much of the tribute you send is lost on the way", &[(P, Toll, -10)]),
    t("Banking", Market, 2, 130, [300, 0, 200, 0], 50, "i_coins", "Nothing of the tribute you send is lost on the way", &[(P, Toll, -10)]),
    t("Guilds", Market, 3, -1, [300, 0, 200, 0], 50, "i_sell", "Your markets take a fee 6 points lower", &[(P, Fee, -6)]),
    t("Fishing Lines", Dock, 1, -1, [50, 100, 0, 0], 20, "i_net", "Fishing ships work 10% faster", &[(P, FishPct, 10)]),
    t("Clinker Construction", Dock, 1, -1, [150, 100, 0, 0], 50, "i_anchor", "Ships move 10% faster", &[(c(SHIP), SpeedPct, 10)]),
    t("Carvel Hull", Dock, 2, 134, [350, 200, 0, 0], 60, "i_anchor", "Ships move 10% faster", &[(c(SHIP), SpeedPct, 10)]),
    t("Dry Dock", Dock, 3, 45, [200, 0, 400, 0], 60, "i_anchor", "Ships +10% health, and they mend themselves; transports carry 5 more", &[(c(SHIP), HpPct, 10), (c(SHIP), Regen, 4), (k(Transport), Hold, 5)]),
    t("Shipwright", Dock, 3, 136, [1000, 0, 300, 0], 60, "i_ship", "Ships cost 20% less wood and are built a third faster", &[(c(SHIP), CostOf(WOOD), -20), (c(SHIP), TimePct, -25)]),
    t("Siphons", Dock, 2, -1, [100, 175, 0, 0], 45, "i_torch", "The first burst of a fire ship in every fight +20 attack", &[(k(FireShip), First, 20)]),
    t("Incendiaries", Dock, 3, 138, [200, 0, 325, 0], 50, "i_torch", "Fire ships blow up when they go down", &[(k(FireShip), Blast, 45)]),
    t("Domestication", Pasture, 1, -1, [50, 100, 0, 0], 20, "i_paw", "Livestock is bred 20% faster", &[(Who::From(Pasture), TimePct, -20)]),
    t("Pastoralism", Pasture, 2, 140, [100, 150, 0, 0], 40, "i_paw", "Livestock is bred 15% faster, and each pasture keeps 2 more animals", &[(Who::From(Pasture), TimePct, -15), (P, Herd, 2)]),
    t("Transhumance", Pasture, 3, 141, [175, 325, 0, 0], 70, "i_paw", "Livestock is bred 15% faster, and each pasture keeps 3 more animals", &[(Who::From(Pasture), TimePct, -15), (P, Herd, 3)]),
    t("Siege Onager", SiegeWorkshop, 3, 52, [1450, 0, 1000, 0], 75, "i_upgrade", "Mangonels +10 health, +15 attack", &[(k(Mangonel), Hp, 10), (k(Mangonel), Atk, 15)]),
    t("Siege Ram", SiegeWorkshop, 3, 51, [1000, 0, 0, 0], 75, "i_upgrade", "Rams +70 health, +50 against buildings", &[(k(Ram), Hp, 70), (k(Ram), Bonus(BLD), 50)]),
    t("Heavy Scorpion", SiegeWorkshop, 3, -1, [1000, 0, 800, 0], 50, "i_upgrade", "Scorpions +15 health, +5 attack", &[(k(Scorpion), Hp, 15), (k(Scorpion), Atk, 5)]),
    t("Elite Eagle Warrior", Barracks, 3, -1, [500, 0, 350, 0], 60, "i_upgrade", "Eagle warriors +18 health, +5 attack, +1 pierce armour", &[(k(Eagle), Hp, 18), (k(Eagle), Atk, 5), (k(Eagle), ArmorP, 1)]),
    t("Elite Steppe Lancer", Stable, 3, -1, [700, 0, 400, 0], 60, "i_upgrade", "Steppe lancers +35 health, +4 attack, +1 pierce armour", &[(k(SteppeLancer), Hp, 35), (k(SteppeLancer), Atk, 4), (k(SteppeLancer), ArmorP, 1)]),
    t("Heavy Camel Archer", ArcheryRange, 3, -1, [700, 0, 400, 0], 60, "i_upgrade", "Camel archers +15 health, +1 attack, +1 armour, +10 accuracy", &[(k(CamelArcher), Hp, 15), (k(CamelArcher), Atk, 1), (k(CamelArcher), ArmorM, 1), (k(CamelArcher), Aim, 10)]),
    t("Elite Battle Elephant", Stable, 3, -1, [1000, 0, 650, 0], 90, "i_upgrade", "Battle elephants +70 health, +4 attack, +1 pierce armour", &[(k(BattleElephant), Hp, 70), (k(BattleElephant), Atk, 4), (k(BattleElephant), ArmorP, 1)]),
    t("Elite Elephant Archer", ArcheryRange, 3, -1, [900, 0, 600, 0], 80, "i_upgrade", "Elephant archers +50 health, +1 attack, +10 accuracy", &[(k(ElephantArcher), Hp, 50), (k(ElephantArcher), Atk, 1), (k(ElephantArcher), Aim, 10)]),
    t("War Galley", Dock, 2, -1, [230, 0, 100, 0], 50, "i_ship", "Galleys and special ships +10 health, +1 attack", &[(k(Galley), Hp, 10), (k(Galley), Atk, 1), (c(SAIL), Hp, 10), (c(SAIL), Atk, 1)]),
    t("Fast Fire Ship", Dock, 3, -1, [280, 0, 250, 0], 50, "i_upgrade", "Fire ships +20 health, +2 attack, +1 pierce armour", &[(k(FireShip), Hp, 20), (k(FireShip), Atk, 2), (k(FireShip), ArmorP, 1)]),
    t("Heavy Demolition Ship", Dock, 3, -1, [200, 0, 300, 0], 50, "i_upgrade", "Demolition ships +10 health, +30 attack", &[(k(DemoShip), Hp, 10), (k(DemoShip), Atk, 30)]),
    // A second one for each people, in the order of `CIVS`
    only(0, t("Yeomen", Castle, 2, -1, [300, 200, 0, 0], 45, "i_archarmor", "Longbowmen and archers +5 health", &[(k(Longbowman), Hp, 5), (k(Archer), Hp, 5)])),
    only(1, t("Tournaments", Castle, 2, -1, [350, 0, 200, 0], 45, "i_horse", "Knights and scouts train 25% faster", &[(k(Knight), TimePct, -25), (k(Scout), TimePct, -25)])),
    only(2, t("Sea Fire", Castle, 2, -1, [250, 0, 250, 0], 45, "i_torch", "Fire ships +1 range, towers and castles +2 attack", &[(k(FireShip), Range, 10), (k(Tower), Atk, 2), (k(Castle), Atk, 2)])),
    only(3, t("Relay Riders", Castle, 2, -1, [300, 0, 250, 0], 45, "i_shoe", "Everybody mounted trains 20% faster", &[(c(CAV), TimePct, -20)])),
    only(4, t("Jarls", Castle, 2, -1, [400, 0, 250, 0], 45, "i_attack", "Infantry +4 attack against cavalry", &[(c(INF), Bonus(CAV), 4)])),
    only(5, t("House of Wisdom", Castle, 2, -1, [250, 150, 0, 0], 45, "i_book", "Blacksmith, university and archery range technologies cost 25% less", &[(P, TechPct(Blacksmith), -25), (P, TechPct(University), -25), (P, TechPct(ArcheryRange), -25)])),
    only(6, t("Castle Towns", Castle, 2, -1, [250, 0, 0, 250], 45, "i_military", "Towers and castles shoot 20% faster", &[(k(Tower), ReloadPct, -20), (k(Castle), ReloadPct, -20)])),
    only(7, t("Long Walls", Castle, 2, -1, [200, 0, 0, 250], 45, "i_trowel", "Walls, gates and towers +30% health", &[(k(Tower), HpPct, 30), (k(BombardTower), HpPct, 30), (c(WALL), HpPct, 30)])),
    only(8, t("Ironclad Engines", Castle, 2, -1, [300, 0, 250, 0], 45, "i_hold", "Siege engines +3 melee armour", &[(c(SIEGE), ArmorM, 3)])),
    only(9, t("Toledo Steel", Castle, 3, -1, [500, 0, 450, 0], 50, "i_forge", "Infantry and cavalry +1 attack, Jinetes +2", &[(c(INF), Atk, 1), (c(MCAV), Atk, 1), (k(Jinete), Atk, 2)])),
    only(10, t("School of Pilots", Castle, 2, -1, [200, 200, 0, 0], 45, "i_anchor", "Ships move 10% faster and see 3 tiles farther", &[(c(SHIP), SpeedPct, 10), (c(SHIP), Los, 3)])),
    only(11, t("The Arsenal", Castle, 3, -1, [300, 0, 300, 0], 50, "i_ship", "Ships and siege engines are built 30% faster and cost 10% less gold", &[(c(SHIP), TimePct, -30), (c(SIEGE), TimePct, -30), (c(SHIP), CostOf(GOLD), -10), (c(SIEGE), CostOf(GOLD), -10)])),
    only(12, t("Deep Squares", Castle, 3, -1, [500, 0, 300, 0], 50, "i_hold", "Pikemen and Reislaufers +1/+2 armour", &[(c(SPEAR), ArmorM, 1), (c(SPEAR), ArmorP, 2)])),
    only(13, t("Clan Muster", Castle, 3, -1, [400, 0, 250, 0], 50, "i_boot", "Infantry moves 8% faster and trains 20% faster", &[(c(INF), SpeedPct, 8), (c(INF), TimePct, -20)])),
    only(14, t("Boyar Mail", Castle, 3, -1, [450, 0, 350, 0], 50, "i_cavarmor", "Cavalry +2 melee armour", &[(c(MCAV), ArmorM, 2)])),
    only(15, t("Manor Farms", Castle, 2, -1, [200, 250, 0, 0], 45, "i_plough", "Farms worked 10% faster", &[(P, FarmPct, 10)])),
    only(16, t("Light Horse Levy", Castle, 3, -1, [400, 0, 200, 0], 50, "i_shoe", "Scouts cost 20% less, horse archers and Steppe Lancers 12%", &[(k(Scout), CostPct, -20), (k(HorseArcher), CostPct, -12), (k(SteppeLancer), CostPct, -12)])),
    only(17, t("Silver Mines", Castle, 2, -1, [250, 200, 0, 0], 45, "i_pick", "Gold mines last 25% longer", &[(P, Seam, 25)])),
    only(18, t("Drilled Volleys", Castle, 2, -1, [300, 0, 300, 0], 45, "i_cannon", "Janissaries and Hand Cannoneers +10 accuracy, Janissaries +4 health", &[(k(Janissary), Aim, 10), (k(HandCannoneer), Aim, 10), (k(Janissary), Hp, 4)])),
    only(19, t("Royal Mahouts", Castle, 3, -1, [450, 0, 400, 0], 50, "i_cavarmor", "War Elephants +30 health, attack 10% faster", &[(k(WarElephant), Hp, 30), (k(WarElephant), ReloadPct, -10)])),
    only(20, t("Lords of the Passes", Castle, 3, -1, [400, 0, 300, 0], 50, "i_attack", "Your units +8% attack on your own ground", &[(P, HomeAtk, 8)])),
    only(21, t("Hardy Herds", Castle, 3, -1, [350, 0, 250, 0], 50, "i_herb", "Camels heal by themselves", &[(c(CAMEL), Regen, 4)])),
    only(22, t("Farba Guard", Castle, 3, -1, [450, 0, 400, 0], 50, "i_attack", "Knights and Mandekalu Riders +2 attack", &[(k(Mandekalu), Atk, 2), (k(Knight), Atk, 2)])),
    only(23, t("Highland Archers", Castle, 3, -1, [400, 300, 0, 0], 50, "i_archarmor", "Archers +5 health, +1 pierce armour", &[(k(Archer), Hp, 5), (k(Archer), ArmorP, 1)])),
    only(24, t("Coral Towns", Castle, 3, -1, [200, 0, 0, 250], 50, "i_trowel", "Buildings +15% health, docks and markets cost 25% less", &[(c(BLD), HpPct, 15), (k(Dock), CostPct, -25), (k(Market), CostPct, -25)])),
    only(25, t("Stepwells", Castle, 2, -1, [200, 0, 0, 150], 45, "i_plough", "Farms hold 15% more food", &[(P, FarmFoodPct, 15)])),
    only(26, t("Crucible Steel", Castle, 3, -1, [500, 0, 400, 0], 50, "i_forge", "Infantry +1 attack, elephants +30 health", &[(c(INF), Atk, 1), (k(BattleElephant), Hp, 30), (k(ElephantArcher), Hp, 30)])),
    only(27, t("Winched Bows", Castle, 2, -1, [300, 0, 300, 0], 45, "i_bolt", "Ballista Elephants and Scorpions shoot 15% faster", &[(k(BallistaElephant), ReloadPct, -15), (k(Scorpion), ReloadPct, -15)])),
    only(28, t("Elephant Trails", Castle, 3, -1, [400, 0, 300, 0], 50, "i_boot", "Battle Elephants move 15% faster, attack 10% faster", &[(k(BattleElephant), SpeedPct, 15), (k(BattleElephant), ReloadPct, -10)])),
    only(29, t("Powder Arrows", Castle, 2, -1, [250, 0, 300, 0], 45, "i_powder", "Hwachas +1 attack, galleys +2", &[(k(Hwacha), Atk, 1), (k(Galley), Atk, 2)])),
    only(30, t("House of Eagles", Castle, 3, -1, [450, 0, 400, 0], 50, "i_attack", "Eagle and Jaguar Warriors +2 attack", &[(k(Eagle), Atk, 2), (k(Jaguar), Atk, 2)])),
    only(31, t("Woven Mail", Castle, 3, -1, [400, 0, 300, 0], 50, "i_infarmor", "Eagle Warriors and Sling Guards +1/+1 armour", &[(k(Eagle), ArmorM, 1), (k(Eagle), ArmorP, 1), (k(SlingGuard), ArmorM, 1), (k(SlingGuard), ArmorP, 1)])),
    // Livestock
    t("Butchers", Pasture, 1, -1, [75, 50, 0, 0], 25, "i_axe", "Villagers work 20% faster at livestock", &[(P, Meat, 20)]),
    t("Selective Breeding", Pasture, 2, -1, [150, 100, 0, 0], 40, "i_paw", "Every animal of yours gives 20% more food", &[(P, Fat, 20)]),
    t("Tanning", Pasture, 2, -1, [100, 150, 0, 0], 40, "i_coins", "Every animal eaten up leaves a hide worth a tenth of its food in gold", &[(P, Hides, 10)]),
    t("Stud Farms", Pasture, 3, -1, [400, 0, 200, 0], 60, "i_horse", "Cavalry costs 10% less food", &[(c(CAV), CostOf(FOOD), -10)]),
    // What embassies bring, 190 to 194
    t("Interpreters", Embassy, 2, -1, [200, 0, 100, 0], 40, "i_military", "Each embassy allows 5 more of the ally's special unit", &[(P, Legion, 5)]),
    t("Exchange of Scholars", Embassy, 2, -1, [150, 0, 150, 0], 45, "i_book", "Technologies known to an ally who hosts your embassy cost you 20% less", &[(P, Learn, 20)]),
    t("Shared Ground", Embassy, 2, -1, [200, 0, 150, 0], 45, "i_hold", "On the ground of an ally who hosts your embassy, your units get that ally's home ground bonuses in full instead of in part", &[(P, Concord, 1)]),
    t("One Realm", Embassy, 3, 192, [350, 0, 300, 0], 60, "i_hold", "Your own home ground bonuses count on that ground too", &[(P, Abroad, 1)]),
    t("War Council", Embassy, 3, -1, [300, 0, 300, 0], 50, "i_attack", "Joint sieges do 10 more percent damage", &[(P, Joint, 10)]),
    // The university's own, for what only this game has.
    t("Land Survey", University, 2, -1, [200, 150, 0, 0], 45, "i_flag", "Your buildings hold the land 2 tiles farther out, and your units have 5% more health on your own ground", &[(P, Claim, 2), (P, HomeHp, 5)]),
    t("Geometry", University, 2, -1, [200, 0, 150, 0], 50, "i_eye", "Height no longer works against your units: uphill they lose neither force nor range nor accuracy", &[(P, Uphill, 1)]),
    t("Double-Entry Books", University, 2, -1, [100, 0, 150, 0], 45, "i_coins", "What you buy and sell moves the prices of the market half as much", &[(P, Steady, 50)]),
    t("Mine Drainage", University, 2, DEEP_MINING as i16, [0, 250, 150, 0], 50, "i_pick", "New deep mines follow the seams farther down: four times as much instead of three times", &[(P, Drain, 1)]),
];
pub const ELITE: usize = 43;
pub const DEEP_MINING: usize = 47;
/// Sinking a deep mine at one camp.
pub const DEEP_COST: Cost = [0, 350, 0, 100];
pub const DEEP_TIME: i32 = 60;
/// How far from the camp a deep mine reaches, in tiles.
pub const DEEP_REACH: i32 = 6;
pub const PALADIN: usize = 40;
pub const HEAVY_CAMEL: usize = 41;
pub const HEAVY_HORSE_ARCHER: usize = 37;
pub const HUSSAR: usize = 50;
pub const HEAVY_MANGONEL: usize = 52;
pub const GAMBESONS: usize = 103;
pub const SQUIRES: usize = 104;
pub const THUMB_RING: usize = 105;
pub const BLOODLINES: usize = 107;
pub const HUSBANDRY: usize = 108;
pub const CHEMISTRY: usize = 109;
pub const ARCHITECTURE: usize = 111;
pub const KEEP: usize = 112;
pub const SPIES: usize = 120;
pub const HERBS: usize = 123;
pub const ILLUMINATION: usize = 126;
pub const HERESY: usize = 128;
pub const GUILDS: usize = 132;
pub const SIEGE_ONAGER: usize = 143;
pub const SIEGE_RAM: usize = 144;

pub struct Civ {
    pub name: &'static str,
    /// Architecture art set.
    pub set: &'static str,
    pub unique: Kind,
    pub history: &'static str,
    pub bonuses: &'static [&'static str],
    pub missing: &'static [Kind],
    /// Units of its part of the world, see `class::LOCAL`.
    pub local: &'static [Kind],
    pub missing_tech: &'static [usize],
    pub start: Cost,
    pub villagers: i32,
    /// (first age it applies in, effect)
    pub fx: &'static [(u8, Fx)],
    /// The same for every ally's units and work, but not its own. Two allies of one people count once.
    pub allies: &'static [(u8, Fx)],
    /// When it is strongest: 0 early, 1 in the middle, 2 late.
    pub peak: u8,
    /// How to play it, and what it does for allies, in one short sentence each.
    pub play: &'static str,
    pub team: &'static str,
}

pub static CIVS: [Civ; 32] = [
    Civ {
        name: "Britons", set: "west", unique: Longbowman, start: [0; 4], villagers: 3,
        history: "English law required longbow practice every Sunday; massed archers broke French knights at Crecy and Agincourt.",
        bonuses: &["Foot archers +1 range in Castle Age, +1 in Imperial", "Archers cost 10% less; archers and skirmishers train 20% faster", "Town centers cost 35% less, food gathered 14% faster"],
        missing: &[Camel, HorseArcher, HandCannoneer, BombardCannon, BombardTower], local: &[], missing_tech: &[PALADIN, SIEGE_RAM, THUMB_RING, HERESY],
        fx: &[(2, (k(Archer), Range, 10)), (2, (k(Longbowman), Range, 10)), (3, (k(Archer), Range, 10)), (3, (k(Longbowman), Range, 10)), (0, (k(Archer), TimePct, -20)), (0, (k(Skirmisher), TimePct, -20)), (0, (k(TownCenter), CostPct, -35)), (0, (k(Archer), CostPct, -10)), (0, (P, GatherPct(FOOD), 14)), (0, (P, Partner, 5))],
        allies: &[],
        peak: 2, play: "Mass archers behind a line of spearmen and shoot from high ground.", team: "Its markets keep 15% instead of 10% of what allied trade carts earn there.",
    },
    Civ {
        name: "Franks", set: "west", unique: AxeThrower, start: [0; 4], villagers: 3,
        history: "Charlemagne's armoured horsemen and the stone keeps of feudal France set the pattern for European knighthood.",
        bonuses: &["Cavalry +15% health", "Castles cost 25% less", "Farms cost 25% less, food gathered 8% faster"],
        missing: &[Camel, HorseArcher, BombardTower], local: &[], missing_tech: &[19, 28, BLOODLINES, THUMB_RING, KEEP],
        fx: &[(1, (k(Knight), HpPct, 15)), (1, (k(Scout), HpPct, 15)), (0, (k(Castle), CostPct, -25)), (0, (k(Farm), CostPct, -25)), (0, (P, GatherPct(FOOD), 8)), (0, (P, Gift, 10))],
        allies: &[],
        peak: 1, play: "Eat well early, be first with knights and keep them busy.", team: "Troops it gives to an ally keep 10% more health.",
    },
    Civ {
        name: "Byzantines", set: "east", unique: Cataphract, start: [0; 4], villagers: 3,
        history: "The eastern Roman Empire outlasted its enemies for a thousand years behind the Theodosian Walls, with Greek fire at sea.",
        bonuses: &["Buildings +10% health, +4% each age", "Spearmen, skirmishers and camels cost 2% less", "Fire ships attack 20% faster", "Units +2% health on home ground"],
        missing: &[], local: &[], missing_tech: &[16, HEAVY_HORSE_ARCHER, BLOODLINES, SIEGE_ONAGER],
        fx: &[(0, (c(BLD), HpPct, 10)), (1, (c(BLD), HpPct, 4)), (2, (c(BLD), HpPct, 4)), (3, (c(BLD), HpPct, 4)), (0, (k(Spearman), CostPct, -2)), (0, (k(Skirmisher), CostPct, -2)), (0, (k(Camel), CostPct, -2)), (0, (k(FireShip), ReloadPct, -20)), (0, (P, HomeHp, 2))],
        allies: &[],
        peak: 2, play: "Hold out with cheap spearmen, skirmishers and strong buildings, then ride out with Cataphracts.", team: "Allies fighting on its ground get half of its extra health.",
    },
    Civ {
        name: "Mongols", set: "asia", unique: Mangudai, start: [0; 4], villagers: 3,
        history: "Steppe horse archers under Genghis Khan and his heirs conquered the largest land empire ever, with captured siege engineers.",
        bonuses: &["Horse archers fire 20% faster", "Scouts +30% health", "Food gathered 8% faster", "Siege moves 30% faster", "Plunder 15% instead of 10%"],
        missing: &[HandCannoneer, BombardCannon, BombardTower], local: &[SteppeLancer], missing_tech: &[22, 28, PALADIN, KEEP, ARCHITECTURE, ILLUMINATION],
        fx: &[(0, (k(HorseArcher), ReloadPct, -20)), (0, (k(Mangudai), ReloadPct, -20)), (1, (k(Scout), HpPct, 30)), (0, (P, GatherPct(FOOD), 8)), (0, (c(SIEGE), SpeedPct, 30)), (0, (P, Loot, 5)), (0, (P, JointLoot, 5))],
        allies: &[(0, (P, GatherPct(FOOD), 8))],
        peak: 0, play: "Take the berries fast, raid with scouts at once, then shoot and ride away.", team: "Allies gather food 8% faster; buildings razed together yield 5 points more plunder.",
    },
    Civ {
        name: "Vikings", set: "west", unique: Berserk, start: [0; 4], villagers: 3,
        history: "Norse longships raided and traded from Newfoundland to Constantinople, and settled Normandy, Iceland and Kiev.",
        bonuses: &["Warships cost 15% less", "Infantry +2% health in Feudal, +2% more each age", "Villagers carry 2% more", "Plunder 15% instead of 10%"],
        missing: &[Camel, HorseArcher, HandCannoneer, BombardCannon, BombardTower], local: &[], missing_tech: &[25, PALADIN, HUSBANDRY, HERBS],
        fx: &[(0, (k(Galley), CostPct, -15)), (0, (k(FireShip), CostPct, -15)), (0, (k(DemoShip), CostPct, -15)), (1, (c(INF), HpPct, 2)), (2, (c(INF), HpPct, 2)), (3, (c(INF), HpPct, 2)), (0, (P, CarryPct, 2)), (0, (P, Loot, 5)), (0, (P, TradePct, 10))],
        allies: &[],
        peak: 1, play: "Press with tough infantry, rule the water and live off plunder.", team: "Its trade carts earn 10% more.",
    },
    Civ {
        name: "Saracens", set: "east", unique: Mameluke, start: [0; 4], villagers: 3,
        history: "Saladin retook Jerusalem, and Mamluk slave-soldiers later stopped the Mongols at Ain Jalut.",
        bonuses: &["Camels +25% health", "Gold mined 4% faster, wood cut 3% faster", "Galleys attack 20% faster", "Archers +2 attack against buildings"],
        missing: &[BombardCannon, BombardTower], local: &[CamelArcher], missing_tech: &[PALADIN, 33, ARCHITECTURE],
        fx: &[(0, (k(Camel), HpPct, 25)), (0, (k(Mameluke), HpPct, 10)), (0, (P, GatherPct(GOLD), 4)), (0, (P, GatherPct(WOOD), 3)), (0, (k(Galley), ReloadPct, -17)), (0, (k(Archer), Bonus(BLD), 2)), (0, (P, Legion, 5))],
        allies: &[],
        peak: 1, play: "Turn quick gold into camels and Mamluks, and hunt cavalry.", team: "An embassy trains 15 of the ally's special unit instead of 10.",
    },
    Civ {
        name: "Japanese", set: "asia", unique: Samurai, start: [0; 4], villagers: 3,
        history: "Provincial warrior houses fought for the shogunate, and twice threw the Mongol fleets back into the sea.",
        bonuses: &["Infantry attack 5% faster from the Castle Age", "Fishing ships +50% health, work 8% faster", "Mills, lumber and mining camps cost 10% less"],
        missing: &[Camel, BombardCannon, BombardTower], local: &[], missing_tech: &[25, PALADIN, HUSBANDRY, HERESY],
        fx: &[(2, (c(INF), ReloadPct, -5)), (0, (k(FishingShip), HpPct, 50)), (0, (P, FishPct, 8)), (0, (k(Mill), CostPct, -10)), (0, (k(LumberCamp), CostPct, -10)), (0, (k(MiningCamp), CostPct, -10)), (0, (P, Refuge, 10))],
        allies: &[],
        peak: 0, play: "Attack early with swordsmen and spend what cheap camps save on more of them.", team: "Driven from its last town, it finds room for 30 people with an ally instead of 20.",
    },
    Civ {
        name: "Chinese", set: "asia", unique: Repeater, start: [-100, -80, 0, 0], villagers: 5,
        history: "Song and Ming China led the world in population, printing and gunpowder, and fielded repeating crossbows by the thousand.",
        bonuses: &["Start with 2 extra villagers, but fewer resources", "Farms hold 10 more food", "Demolition ships +50% health", "Trebuchets cost 15% less"],
        missing: &[], local: &[], missing_tech: &[PALADIN, HEAVY_HORSE_ARCHER, 16, SIEGE_ONAGER, GUILDS],
        fx: &[(0, (P, FarmFood, 10)), (0, (k(DemoShip), HpPct, 50)), (0, (k(Trebuchet), CostPct, -15)), (0, (P, Joint, 5))],
        allies: &[(0, (P, FarmPct, 8))],
        peak: 2, play: "Put the extra villagers to work at once and answer whatever the enemy builds.", team: "Allies' farms are worked 8% faster; joint sieges with it hit 20% harder, not 15%.",
    },
    Civ {
        name: "Germans", set: "west", unique: BrotherKnight, start: [0; 4], villagers: 3,
        history: "Knightly orders and free cities covered the Empire with castles, from the Rhine to the Baltic coast.",
        bonuses: &["Town centers and watch towers +15% health", "Farms worked 21% faster"],
        missing: &[Camel, HorseArcher], local: &[], missing_tech: &[35, HUSSAR, HUSBANDRY, THUMB_RING],
        fx: &[(0, (k(TownCenter), HpPct, 15)), (0, (k(Tower), HpPct, 15)), (0, (P, FarmPct, 21))],
        allies: &[(0, (k(Castle), HpPct, 10))],
        peak: 2, play: "Farm in peace behind towers and castles, then walk forward with Brother Knights and rams.", team: "Allies' castles have 10% more health.",
    },
    Civ {
        name: "Spaniards", set: "west", unique: Jinete, start: [0; 4], villagers: 3,
        history: "Light riders with javelins fought along the frontier for centuries before the galleons sailed for the Indies.",
        bonuses: &["Plunder 15% instead of 10%", "Blacksmith and University technologies cost 20% less", "Gold mined 6% faster"],
        missing: &[Camel, HorseArcher], local: &[], missing_tech: &[35, HEAVY_MANGONEL, SIEGE_RAM],
        fx: &[(0, (P, Loot, 5)), (0, (P, TechPct(Blacksmith), -20)), (0, (P, TechPct(University), -20)), (0, (P, GatherPct(GOLD), 6))],
        allies: &[(0, (P, Loot, 3))],
        peak: 1, play: "Raid in the Castle Age with Jinetes and let the plunder pay for the next attack.", team: "Allies plunder 3 more percent.",
    },
    Civ {
        name: "Portuguese", set: "west", unique: Caravel, start: [0; 4], villagers: 3,
        history: "Caravels felt their way down the coast of Africa and joined Lisbon to India by sea.",
        bonuses: &["Ships cost 10% less gold", "Gold mined 19% faster", "Archers cost 15% less gold", "Wood cut 16% faster"],
        missing: &[Camel, HorseArcher], local: &[TradingPost], missing_tech: &[PALADIN, 33, SQUIRES, SIEGE_ONAGER],
        fx: &[(0, (c(SHIP), CostOf(GOLD), -10)), (0, (P, GatherPct(GOLD), 19)), (0, (k(Archer), CostOf(GOLD), -15)), (0, (P, GatherPct(WOOD), 16))],
        allies: &[(0, (k(Market), Los, 4))],
        peak: 2, play: "Hold the water with Caravels in a line, trade, and pay for a late army in gold.", team: "Allies' markets see 4 tiles farther.",
    },
    Civ {
        name: "Venetians", set: "west", unique: Galleass, start: [0, 0, 50, 0], villagers: 3,
        history: "A republic of merchants on the lagoon built a warship a day in its Arsenal and lent money to kings.",
        bonuses: &["Start with 50 more gold", "Gold mined 15% faster", "Archers train 15% faster", "Villagers carry 13% more"],
        missing: &[Camel, HorseArcher], local: &[], missing_tech: &[PALADIN, 25, HUSBANDRY, KEEP],
        fx: &[(0, (P, GatherPct(GOLD), 15)), (0, (k(Archer), TimePct, -15)), (0, (P, CarryPct, 13))],
        allies: &[(0, (P, Fee, -5)), (0, (P, TradePct, 20))],
        peak: 1, play: "Turn gold into whatever is needed at the market and guard the coast with Galleasses.", team: "Allies' trade carts earn 20% more; their markets take a fee 5 points lower.",
    },
    Civ {
        name: "Swiss", set: "west", unique: Reislaufer, start: [0; 4], villagers: 3,
        history: "Squares of pikemen from the mountain cantons beat dukes and emperors, then fought for whoever paid.",
        bonuses: &["Infantry trains 15% faster", "Infantry +12% health", "Food gathered 24% faster, gold mined 20% faster"],
        missing: &[Camel, HorseArcher], local: &[], missing_tech: &[PALADIN, 19, 28, BLOODLINES, ARCHITECTURE],
        fx: &[(0, (c(INF), TimePct, -15)), (1, (c(INF), HpPct, 12)), (0, (P, GatherPct(FOOD), 24)), (0, (P, GatherPct(GOLD), 20)), (0, (P, Lodging, 120))],
        allies: &[],
        peak: 1, play: "Keep pikemen shoulder to shoulder: together they are fast enough to catch archers.", team: "Troops it gives to an ally need no housing for 2 minutes.",
    },
    Civ {
        name: "Scots", set: "west", unique: Schiltron, start: [0; 4], villagers: 3,
        history: "Rings of long spears stood against heavy cavalry at Stirling Bridge and Bannockburn.",
        bonuses: &["Infantry +10% health on home ground", "Spearmen cost 10% less", "Wood cut 16% faster, food gathered 12% faster", "Allies on its ground get its home bonuses in full"],
        missing: &[Camel, HorseArcher, HandCannoneer, BombardCannon, BombardTower], local: &[Stronghold], missing_tech: &[PALADIN, 28, 42, THUMB_RING, ARCHITECTURE],
        fx: &[(0, (c(INF), HomeHp, 10)), (0, (k(Spearman), CostPct, -10)), (0, (P, GatherPct(WOOD), 16)), (0, (P, GatherPct(FOOD), 12)), (0, (P, HomeShare, 50))],
        allies: &[],
        peak: 0, play: "Claim the hills early with spears, stand still and let the enemy run into them.", team: "Allies on its ground get its home bonuses in full, not half.",
    },
    Civ {
        name: "Rus", set: "north", unique: Druzhina, start: [0; 4], villagers: 3,
        history: "Princes and their sworn riders ruled the river towns, and felled whole forests to stop riders from the steppe.",
        bonuses: &["Wood cut 9% faster", "Barracks and stables cost 20% less"],
        missing: &[Camel, HandCannoneer], local: &[SteppeLancer, Stronghold], missing_tech: &[35, 31, THUMB_RING, ILLUMINATION],
        fx: &[(0, (P, GatherPct(WOOD), 9)), (0, (k(Barracks), CostPct, -20)), (0, (k(Stable), CostPct, -20))],
        allies: &[(0, (k(Palisade), CostPct, -50)), (0, (k(PalisadeGate), CostPct, -50))],
        peak: 0, play: "Spend quick wood on early buildings and palisades, and ride at archers with the Druzhina.", team: "Allies' palisades and palisade gates cost half or less.",
    },
    Civ {
        name: "Poles", set: "north", unique: WingedHussar, start: [0; 4], villagers: 3,
        history: "Hussars with wings on their backs broke armies many times their number at Kircholm, and relieved Vienna.",
        bonuses: &["Cavalry +1 attack on home ground", "Stable technologies cost 20% less", "Food gathered 14% faster"],
        missing: &[Camel, BombardTower], local: &[], missing_tech: &[35, 28, GUILDS, ARCHITECTURE],
        fx: &[(1, (c(MCAV), HomeHit, 1)), (0, (P, TechPct(Stable), -20)), (0, (P, GatherPct(FOOD), 14)), (0, (P, Hunt, 1)), (0, (P, Manor, 12))],
        allies: &[(0, (P, Hunt, 1))],
        peak: 2, play: "Save for a large cavalry army and always give Winged Hussars room to charge.", team: "Cavalry of two allies that strikes the same unit hits 15% harder, as in a joint siege.",
    },
    Civ {
        name: "Hungarians", set: "north", unique: BlackRider, start: [0; 4], villagers: 3,
        history: "Riders from the steppe settled on the Danube; King Matthias later paid a standing Black Army.",
        bonuses: &["Scouts cost 15% less", "Cavalry trains 10% faster", "Food gathered 15% faster"],
        missing: &[Camel, Scorpion, BombardTower], local: &[SteppeLancer], missing_tech: &[33, 31, SQUIRES, SIEGE_RAM],
        fx: &[(0, (k(Scout), CostPct, -15)), (0, (c(MCAV), TimePct, -10)), (0, (P, GatherPct(FOOD), 15))],
        allies: &[(0, (k(Scout), Los, 2))],
        peak: 0, play: "Be everywhere at once with cheap scouts, then hunt archers and siege with Black Riders.", team: "Allies' scouts see 2 tiles farther.",
    },
    Civ {
        name: "Bohemians", set: "north", unique: WarWagon, start: [0; 4], villagers: 3,
        history: "Hussite farmers chained their wagons into forts and shot the crusades to pieces from behind the boards.",
        bonuses: &["Siege Workshop technologies cost 30% less, those of the University 15%", "Stone mined 15% faster", "Skirmishers +10% health", "Wood cut 29% faster, gold mined 25% faster"],
        missing: &[Camel, HorseArcher], local: &[], missing_tech: &[PALADIN, 16, BLOODLINES, HUSBANDRY],
        fx: &[(0, (P, TechPct(SiegeWorkshop), -30)), (0, (P, TechPct(University), -15)), (0, (P, GatherPct(STONE), 15)), (1, (k(Skirmisher), HpPct, 10)), (0, (P, GatherPct(WOOD), 29)), (0, (P, GatherPct(GOLD), 25))],
        allies: &[(0, (c(SIEGE), HpPct, 5))],
        peak: 2, play: "Roll War Wagons forward, halt them in a line behind pikes and let the enemy come.", team: "Allies' siege has 5% more health.",
    },
    Civ {
        name: "Ottomans", set: "east", unique: Janissary, start: [0; 4], villagers: 3,
        history: "Janissaries with firearms and the largest cannon of the age brought down the walls of Constantinople.",
        bonuses: &["Units that cost gold train 5% faster", "Gold mined 9% faster"],
        missing: &[], local: &[Caravanserai], missing_tech: &[PALADIN, 33, 36, SQUIRES, SIEGE_ONAGER],
        fx: &[(0, (Who::Paid(GOLD), TimePct, -5)), (0, (P, GatherPct(GOLD), 9))],
        allies: &[(0, (P, Joint, 5))],
        peak: 2, play: "Shoot from close by with Janissaries behind camels, and bring trebuchets for the walls.", team: "Allies hit 5 points harder in joint sieges, and so does everybody beside them.",
    },
    Civ {
        name: "Persians", set: "east", unique: WarElephant, start: [50, 50, 0, 0], villagers: 3,
        history: "Shahs rode to war with armoured elephants and tied their lands together with royal roads.",
        bonuses: &["Start with 50 more food and wood", "Villagers train 8% faster", "Food gathered 6% faster"],
        missing: &[BombardTower], local: &[Caravanserai], missing_tech: &[19, 28, HEAVY_MANGONEL, GAMBESONS, KEEP],
        fx: &[(0, (k(Villager), TimePct, -8)), (0, (P, GatherPct(FOOD), 6))],
        allies: &[(0, (P, TradePct, 10))],
        peak: 1, play: "Grow quickly, then push with War Elephants and keep spearmen and monks away from them.", team: "Allies' trade carts earn 10% more.",
    },
    Civ {
        name: "Georgians", set: "east", unique: Khevsur, start: [0; 4], villagers: 3,
        history: "Mountain clans lived in stone towers above the passes; Queen Tamar made their kingdom the strongest of the Caucasus.",
        bonuses: &["Units +6% health on home ground", "Stone mined 15% faster", "Militia cost 5% less"],
        missing: &[HorseArcher, HandCannoneer, BombardCannon], local: &[], missing_tech: &[PALADIN, 35, THUMB_RING, SIEGE_ONAGER],
        fx: &[(0, (P, HomeHp, 6)), (0, (P, GatherPct(STONE), 15)), (0, (k(Militia), CostPct, -5)), (0, (P, GuestHeal, 2)), (0, (k(Monastery), HpPct, 50)), (2, (k(Monastery), Atk, 7))],
        allies: &[],
        peak: 0, play: "Put towers on the way to the enemy and fight beside them with Khevsurs.", team: "Allies' units heal slowly on its ground.",
    },
    Civ {
        name: "Berbers", set: "africa", unique: Tuareg, start: [0; 4], villagers: 3,
        history: "Camel riders of the desert crossed the strait into Spain and lived by the caravans they led or robbed.",
        bonuses: &["Camels move 10% faster", "Units from stables cost 9% less", "Food gathered 3% faster"],
        missing: &[Scorpion, HandCannoneer, BombardTower], local: &[CamelArcher, Stronghold], missing_tech: &[PALADIN, 22, HEAVY_MANGONEL, SIEGE_RAM, ARCHITECTURE],
        fx: &[(0, (c(CAMEL), SpeedPct, 10)), (0, (Who::From(Stable), CostPct, -9)), (0, (P, GatherPct(FOOD), 3))],
        allies: &[(0, (Who::From(Stable), TimePct, -10)), (0, (P, CarryPct, 8))],
        peak: 1, play: "Strike lonely villagers and camps with camels, and be gone before spearmen arrive.", team: "Allies' stables train 10% faster and their villagers carry 8% more.",
    },
    Civ {
        name: "Malians", set: "africa", unique: Mandekalu, start: [0; 4], villagers: 3,
        history: "The gold of Mali was so plentiful that Mansa Musa's journey to Mecca upset prices in Cairo for years.",
        bonuses: &["Gold mined 5% faster, food gathered 3% faster", "Infantry +1 pierce armour from the Castle Age"],
        missing: &[HorseArcher, BombardCannon], local: &[CamelArcher], missing_tech: &[PALADIN, 16, 35, ILLUMINATION, SIEGE_ONAGER],
        fx: &[(0, (P, GatherPct(GOLD), 5)), (0, (P, GatherPct(FOOD), 3)), (2, (c(INF), ArmorP, 1))],
        allies: &[(0, (P, TradePct, 15))],
        peak: 1, play: "Mine early, field Mandekalu Riders for little gold and run down archers.", team: "Allies' trade carts earn 15% more.",
    },
    Civ {
        name: "Ethiopians", set: "africa", unique: Chewa, start: [0; 4], villagers: 3,
        history: "Kings of the highlands had churches cut out of the living rock and kept warriors of the Chewa on the borders.",
        bonuses: &["The first Feudal technology is free", "Archers shoot 15% faster", "Food gathered 15% faster"],
        missing: &[HorseArcher, HandCannoneer, BombardTower], local: &[], missing_tech: &[PALADIN, 25, 16, BLOODLINES, KEEP],
        fx: &[(0, (P, Free, 1)), (0, (k(Archer), ReloadPct, -15)), (0, (P, GatherPct(FOOD), 15))],
        allies: &[(0, (k(Monk), HpPct, 10))],
        peak: 0, play: "Take a free upgrade into an early fight; Chewa Warriors hit hard but must reach the enemy.", team: "Allies' monks have 10% more health.",
    },
    Civ {
        name: "Swahili", set: "africa", unique: Dhow, start: [0; 4], villagers: 3,
        history: "Towns of coral stone from Mogadishu to Kilwa traded gold and ivory across the ocean with the monsoon.",
        bonuses: &["Docks cost 25% less", "Archers and skirmishers cost 8% less", "Fishing ships work 10% faster, food gathered 19% faster"],
        missing: &[HorseArcher, Scorpion, BombardCannon, BombardTower], local: &[], missing_tech: &[PALADIN, 16, BLOODLINES, SIEGE_RAM],
        fx: &[(0, (k(Dock), CostPct, -25)), (0, (k(Archer), CostPct, -8)), (0, (k(Skirmisher), CostPct, -8)), (0, (P, FishPct, 10)), (0, (P, GatherPct(FOOD), 19)), (0, (k(Dock), HpPct, 25)), (2, (k(Dock), Atk, 6))],
        allies: &[],
        peak: 1, play: "Fish from early docks and raid the coast with Dhows; on dry maps mass cheap archers.", team: "Fast Dhows guard the coast and fishing grounds of allies.",
    },
    Civ {
        name: "Rajputs", set: "india", unique: Sowar, start: [0; 4], villagers: 3,
        history: "Clans of the hill forts of Rajasthan chose a last ride out of the gates over surrender.",
        bonuses: &["Knights +1 armour on home ground", "Camels +10% health", "Farms cost 20% less", "Food gathered 13% faster"],
        missing: &[HorseArcher, BombardTower], local: &[ElephantArcher], missing_tech: &[PALADIN, 35, SQUIRES, SIEGE_ONAGER],
        fx: &[(2, (k(Knight), HomeArmorM, 1)), (2, (k(Knight), HomeArmorP, 1)), (2, (k(Camel), HpPct, 10)), (0, (k(Farm), CostPct, -20)), (0, (P, GatherPct(FOOD), 13))],
        allies: &[(0, (P, Refuge, 10))],
        peak: 2, play: "Hold your own ground with riders; wounded Sowars hit hardest, so do not pull them back.", team: "An ally driven from its last town finds room for 10 more people.",
    },
    Civ {
        name: "Cholas", set: "india", unique: Urumi, start: [0; 4], villagers: 3,
        history: "Chola fleets sailed from the Kaveri to Sumatra, the longest reach of any navy of their time.",
        bonuses: &["Galleys and fire ships attack 10% faster", "Infantry costs 3% less"],
        missing: &[Camel, HandCannoneer, BombardCannon], local: &[BattleElephant, ElephantArcher], missing_tech: &[PALADIN, 25, 35, BLOODLINES, SIEGE_ONAGER],
        fx: &[(0, (k(Galley), ReloadPct, -10)), (0, (k(FireShip), ReloadPct, -10)), (0, (c(INF), CostPct, -3)), (0, (k(Dock), HpPct, 25)), (2, (k(Dock), Atk, 6))],
        allies: &[(0, (Who::From(Dock), TimePct, -10))],
        peak: 0, play: "Take the sea first; on land send Urumi Fighters into the thick of a crowd.", team: "Allies' docks work 10% faster.",
    },
    Civ {
        name: "Khmer", set: "india", unique: BallistaElephant, start: [0; 4], villagers: 3,
        history: "Canals and reservoirs around Angkor fed the largest city of its day.",
        bonuses: &["Farmers carry 28% more", "Siege engines move 10% faster", "Mills cost 25% less"],
        missing: &[Camel, HandCannoneer, BombardTower], local: &[BattleElephant], missing_tech: &[PALADIN, 22, GAMBESONS, KEEP],
        fx: &[(0, (P, FarmCarry, 28)), (0, (c(SIEGE), SpeedPct, 10)), (0, (k(Mill), CostPct, -25))],
        allies: &[(0, (P, FarmFood, 20))],
        peak: 2, play: "Live off wide fields, then line up Ballista Elephants so that each bolt passes through several.", team: "Allies' farms hold 20 more food.",
    },
    Civ {
        name: "Vietnamese", set: "asia", unique: BambooArcher, start: [0; 4], villagers: 3,
        history: "Fighters of the Red River lured invaders into swamps and onto hidden stakes, and outlasted three Mongol wars.",
        bonuses: &["Archers +10% health on home ground", "Archery Range technologies cost 25% less", "Wood cut 16% faster"],
        missing: &[Camel, BombardTower], local: &[BattleElephant], missing_tech: &[PALADIN, 16, 25, BLOODLINES, SIEGE_RAM],
        fx: &[(0, (c(ARCH), HomeHp, 10)), (0, (P, TechPct(ArcheryRange), -25)), (0, (P, GatherPct(WOOD), 16)), (0, (P, GuestSpeed, 5))],
        allies: &[],
        peak: 0, play: "Draw the enemy onto your own ground and shoot there; Bamboo Archers shrug off arrows.", team: "Allies on its ground move 5% faster.",
    },
    Civ {
        name: "Koreans", set: "asia", unique: Hwacha, start: [0; 4], villagers: 3,
        history: "Beacon fires on the hills carried an alarm to the capital in hours, and carts of rockets waited behind the walls.",
        bonuses: &["Watch towers cost 25% less", "Stone mined 20% faster", "Mangonels +10 accuracy", "Food gathered 28% faster"],
        missing: &[Camel], local: &[], missing_tech: &[PALADIN, 25, BLOODLINES, SQUIRES],
        fx: &[(0, (k(Tower), CostPct, -25)), (0, (P, GatherPct(STONE), 20)), (2, (k(Mangonel), Aim, 10)), (0, (P, GatherPct(FOOD), 28))],
        allies: &[(0, (k(Tower), Los, 1))],
        peak: 2, play: "Cover your land with towers and hold until Hwachas can rake whoever comes close.", team: "Allies' watch towers see 1 tile farther.",
    },
    Civ {
        name: "Aztecs", set: "america", unique: Jaguar, start: [0, 0, 50, 0], villagers: 3,
        history: "Warriors rose in rank by the captives they brought home to the city on the lake.",
        bonuses: &["Infantry trains 10% faster and moves 6% faster", "Spearmen +5 attack against cavalry", "Start with 50 more gold", "Villagers carry 27% more", "Infantry +13% health"],
        missing: &[Stable, Scout, Knight, Camel, HorseArcher, Scorpion, HandCannoneer, BombardCannon, BombardTower], local: &[Eagle], missing_tech: &[16, 23, 24, 25, KEEP],
        fx: &[(0, (c(INF), TimePct, -10)), (0, (c(INF), SpeedPct, 6)), (1, (k(Spearman), Bonus(CAV), 5)), (0, (P, CarryPct, 27)), (1, (c(INF), HpPct, 13))],
        allies: &[(0, (P, JointLoot, 5))],
        peak: 0, play: "Attack early on foot, carry villagers off, and meet horses with spearmen.", team: "Allies plunder 5 more points from what falls in a joint siege.",
    },
    Civ {
        name: "Incas", set: "america", unique: SlingGuard, start: [0; 4], villagers: 3,
        history: "Runners, storehouses and terraced fields held an empire together along the spine of the Andes.",
        bonuses: &["Villagers +2 armour on home ground", "Spearmen and skirmishers cost 16% less", "Food gathered 18% faster", "Infantry and Sling Guards +10% health"],
        missing: &[Stable, Scout, Knight, Camel, HorseArcher, HandCannoneer, BombardCannon, BombardTower], local: &[Eagle], missing_tech: &[19, 23, 24, 25, SIEGE_RAM],
        fx: &[(0, (k(Villager), HomeArmorM, 2)), (0, (k(Villager), HomeArmorP, 2)), (0, (k(Spearman), CostPct, -16)), (0, (k(Skirmisher), CostPct, -16)), (0, (P, GatherPct(FOOD), 18)), (1, (c(INF), HpPct, 10)), (1, (k(SlingGuard), HpPct, 10))],
        allies: &[(0, (k(Embassy), CostPct, -100))],
        peak: 1, play: "Farm the hills and shoot from them; cheap spearmen keep horses off the Sling Guard.", team: "Allies' embassies cost nothing.",
    },
];

/// Economy numbers that upgrades change.
#[derive(Clone, Copy, Debug)]
pub struct Eco {
    pub gather: [i32; 4],
    pub farm: i32,
    /// Percent more on farms near a mill.
    pub manor: i32,
    pub fish: i32,
    pub carry: i32,
    pub farm_food: i32,
    pub build: i32,
    /// Percent of the cost of a kill that is carried off.
    pub loot: i32,
    /// On the player's own ground: percent more health and attack for units, and attack points for villagers.
    pub home_hp: i32,
    pub home_atk: i32,
    pub home_vill: i32,
    /// Percent of all this that counts for allies on that ground.
    pub home_share: i32,
    /// For allies on that ground alone: health regained per 5 game seconds, and percent faster walking.
    pub guest_heal: i32,
    pub guest_speed: i32,
    /// On that ground: attack points in the first blow of a fight, and percent of a last blow for whoever cuts one of them down.
    pub ambush: i32,
    pub parting: i32,
    /// Percent more: food on farms that lie high, what farmers carry, gold out of the same mine.
    pub terrace: i32,
    pub farm_carry: i32,
    pub seam: i32,
    /// Percent the market keeps of every trade.
    pub fee: i32,
    /// Percent of the usual plunder that a captured villager brings.
    pub ransom: i32,
    /// Technologies of the Feudal Age that cost nothing, 0 or 1, and percent on the price of those of each building.
    pub free: i32,
    pub techs: [i32; KINDS],
    /// Percent of the usual gold this player's trade carts bring home, and percent of an allied cart's gold its partner here gets on top.
    pub trade: i32,
    pub partner: i32,
    /// Percent more damage to buildings under attack by an ally as well, and points of plunder added when they fall.
    pub joint: i32,
    pub joint_loot: i32,
    /// Percent more health of troops given away.
    pub gift: i32,
    /// Special units of an ally each embassy allows at a time.
    pub legion: i32,
    /// People a player without a town can keep in an ally's.
    pub refuge: i32,
    /// Whether cavalry of several allies has the joint bonus against units too, and game seconds troops given away need no housing.
    pub hunt: i32,
    pub lodging: i32,
    /// Percent of a tribute that is lost on the way.
    pub toll: i32,
    /// Percent less rest for monks after a conversion, and more time enemy monks need for this player's units.
    pub rested: i32,
    pub resist: i32,
    /// 0 or 1: only the monk who converts has to rest; the converted die; monks convert engines and buildings; monks convert monks.
    pub pious: i32,
    pub heresy: i32,
    pub redeem: i32,
    pub atone: i32,
    /// How many times as fast units heal inside buildings, beyond the first, and animals more that a pasture keeps.
    pub mend: i32,
    pub herd: i32,
    /// Whether this player's side sees what its enemies see.
    pub spy: i32,
    /// With an embassy, 0 or 1: the host's home ground bonuses count in full there, and so do this player's own.
    pub concord: i32,
    pub abroad: i32,
    /// Percent off technologies that the host of an embassy already knows.
    pub learn: i32,
    /// Percent: faster work at livestock, more food from each animal, and gold from its hide, measured by its food.
    pub meat: i32,
    pub fat: i32,
    pub hides: i32,
    /// Tiles farther that buildings hold the land, whether height works against nobody, percent less that trades move prices, and times more in a new deep mine.
    pub claim: i32,
    pub uphill: i32,
    pub steady: i32,
    pub drain: i32,
}

/// Most a handicap can add, in percent.
pub const BOOST: u8 = 100;

/// A player's current numbers: base table, then civ, then researched upgrades. Flat changes apply before percentages.
/// `boost` is the handicap: percent faster work and training, and half as much more health and attack.
pub fn derive(civ: usize, age: u8, done: impl Into<TechSet>, boost: u8) -> ([Stats; KINDS], Eco) { derive_among(civ, &[], age, done, boost) }

/// The same beside allies of these peoples.
pub fn derive_among(civ: usize, allies: &[usize], age: u8, done: impl Into<TechSet>, boost: u8) -> ([Stats; KINDS], Eco) {
    let done = done.into();
    let mut s = BASE;
    // The table keeps the proportions between units; at this zoom everybody has to step out a little to feel alive.
    for (i, st) in s.iter_mut().enumerate() { st.speed = st.speed * if ALL[i].is_military() && !ALL[i].is_ship() { 12 } else { 11 } / 10 }
    let mut e = Eco { gather: [100; 4], farm: 100, manor: 0, fish: 100, carry: 100, farm_food: 175, build: 100, loot: 10, home_hp: 0, home_atk: 0, home_vill: 0,
        home_share: 50, guest_heal: 0, guest_speed: 0, ambush: 0, parting: 0, terrace: 0, farm_carry: 0, seam: 0, fee: 15, ransom: 0, free: 0, techs: [100; KINDS],
        trade: 100, partner: 10, joint: 15, joint_loot: 0, gift: 0, legion: 10, refuge: 20, hunt: 0, lodging: 0,
        toll: 20, rested: 0, resist: 0, pious: 0, heresy: 0, redeem: 0, atone: 0, mend: 0, herd: 0, spy: 0, concord: 0, abroad: 0, learn: 0, meat: 0, fat: 0, hides: 0, claim: 0, uphill: 0, steady: 0, drain: 0 };
    let mut fx: Vec<Fx> = CIVS[civ].fx.iter().chain(allies.iter().flat_map(|&a| CIVS[a].allies)).filter(|f| f.0 <= age).map(|f| f.1).collect();
    for (i, t) in TECHS.iter().enumerate() {
        if done.has(i) {
            fx.extend_from_slice(t.fx);
        }
    }
    // Dark Age scouts are slower and weaker than Feudal ones.
    if age == 0 {
        fx.push((k(Scout), SpeedPct, -20));
    }
    let pct = |v: &mut i32, n: i32| *v = *v * (100 + n) / 100;
    // Percentages are worked out in hundredths and rounded once: cut to whole numbers one by one, 2% became 5%.
    let scale = |s: &mut [Stats; KINDS], f: fn(i32) -> i32| for st in s {
        for v in [&mut st.hp, &mut st.reload, &mut st.speed, &mut st.time].into_iter().chain(&mut st.cost) { *v = f(*v) }
    };
    for pass in 0..2 {
        if pass == 1 { scale(&mut s, |v| v * 100) }
        for &(who, what, n) in &fx {
            for (i, st) in s.iter_mut().enumerate() {
                let hit = match who { Who::Kind(x) => x as usize == i || x == Castle && ALL[i] == Stronghold, Who::Class(m) => st.class & m != 0, Who::Both(a, b) => st.class & a != 0 && st.class & b != 0, Who::Player => false, Who::From(b) => trains(b).contains(&ALL[i]), Who::Paid(r) => BASE[i].cost[r] > 0 && !ALL[i].is_building() };
                if !hit { continue }
                match (pass, what) {
                    (0, Hp) => st.hp += n,
                    (0, Atk) => st.atk += n,
                    (0, ArmorM) => st.armor[0] += n,
                    (0, ArmorP) => st.armor[1] += n,
                    (0, Range) => st.range += n,
                    (0, MinRange) => st.min_range = (st.min_range + n).max(0),
                    (0, First) => st.first += n,
                    (0, Blast) => st.blast += n,
                    (0, Hold) => st.hold += n,
                    (0, Los) => st.los += n,
                    (0, Regen) => st.regen += n,
                    (0, Aim) => st.aim = (st.aim + n).min(100),
                    (0, Lead) => st.lead = (st.lead + n).min(100),
                    (0, Bonus(cl)) => match st.bonus.iter_mut().find(|b| b.0 == cl) {
                        Some(b) => b.1 += n,
                        None => if let Some(b) = st.bonus.iter_mut().find(|b| b.0 == 0) { *b = (cl, n) },
                    },
                    (0, StillArmorP) => st.still[2] += n,
                    (0, LootPct) => st.loot += n,
                    (0, HomeHp) => st.home[0] += n,
                    (0, HomeHit) => st.home[1] += n,
                    (0, HomeArmorM) => st.home[2] += n,
                    (0, HomeArmorP) => st.home[3] += n,
                    (1, CostOf(r)) => pct(&mut st.cost[r], n),
                    (1, HpPct) => pct(&mut st.hp, n),
                    (1, ReloadPct) => pct(&mut st.reload, n),
                    (1, SpeedPct) => pct(&mut st.speed, n),
                    (1, TimePct) => pct(&mut st.time, n),
                    (1, CostPct) => st.cost.iter_mut().for_each(|c| pct(c, n)),
                    _ => {}
                }
            }
            if let (1, Who::Player, FarmFoodPct) = (pass, who, what) { pct(&mut e.farm_food, n) }
            if let (0, Who::Player) = (pass, who) {
                match what {
                    GatherPct(r) => e.gather[r] += n,
                    FarmPct => e.farm += n,
                    Manor => e.manor += n,
                    FishPct => e.fish += n,
                    CarryPct => e.carry += n,
                    FarmFood => e.farm_food += n,
                    BuildPct => e.build += n,
                    Loot => e.loot += n,
                    HomeHp => e.home_hp += n,
                    HomeAtk => e.home_atk += n,
                    HomeVill => e.home_vill += n,
                    HomeShare => e.home_share += n,
                    GuestHeal => e.guest_heal += n,
                    GuestSpeed => e.guest_speed += n,
                    Ambush => e.ambush += n,
                    Parting => e.parting += n,
                    Terrace => e.terrace += n,
                    FarmCarry => e.farm_carry += n,
                    Seam => e.seam += n,
                    Fee => e.fee += n,
                    Ransom => e.ransom += n,
                    Free => e.free += n,
                    TechPct(b) => e.techs[b as usize] += n,
                    TradePct => e.trade += n,
                    Partner => e.partner += n,
                    Joint => e.joint += n,
                    JointLoot => e.joint_loot += n,
                    Gift => e.gift += n,
                    Legion => e.legion += n,
                    Refuge => e.refuge += n,
                    Hunt => e.hunt += n,
                    Lodging => e.lodging += n,
                    Toll => e.toll += n,
                    Rested => e.rested += n,
                    Resist => e.resist += n,
                    Pious => e.pious += n,
                    Heresy => e.heresy += n,
                    Redeem => e.redeem += n,
                    Atone => e.atone += n,
                    Mend => e.mend += n,
                    Herd => e.herd += n,
                    Spy => e.spy += n,
                    Concord => e.concord += n,
                    Abroad => e.abroad += n,
                    Learn => e.learn += n,
                    Meat => e.meat += n,
                    Fat => e.fat += n,
                    Hides => e.hides += n,
                    Claim => e.claim += n,
                    Uphill => e.uphill += n,
                    Steady => e.steady += n,
                    Drain => e.drain += n,
                    _ => {}
                }
            }
        }
    }
    scale(&mut s, |v| (v + 50) / 100);
    for o in OWN.iter().filter(|o| o.civ == civ) { s[o.kind as usize].name = o.name }
    let b = boost.min(BOOST) as i32;
    if b > 0 {
        for st in &mut s {
            pct(&mut st.hp, b / 2);
            pct(&mut st.atk, b / 2);
            st.time = (st.time * 100 / (100 + b)).max(1);
        }
        e.gather.iter_mut().chain([&mut e.farm, &mut e.fish, &mut e.build]).for_each(|v| pct(v, b));
    }
    (s, e)
}

/// What each building can train, before civ and age limits.
pub fn trains(b: Kind) -> &'static [Kind] {
    match b {
        TownCenter => &[Villager],
        Market => &[TradeCart],
        Camp => &[Villager, Scout],
        Barracks => &[Militia, Spearman, Eagle],
        ArcheryRange => &[Archer, Skirmisher, HorseArcher, CamelArcher, ElephantArcher, HandCannoneer],
        Stable => &[Scout, Knight, Camel, SteppeLancer, BattleElephant],
        SiegeWorkshop => &[Ram, Mangonel, Scorpion, BombardCannon, SiegeTower],
        Castle => &[Longbowman, AxeThrower, Cataphract, Mangudai, Berserk, Mameluke, Samurai, Repeater,
            BrotherKnight, Jinete, Reislaufer, Schiltron, Druzhina, WingedHussar, BlackRider, WarWagon, Janissary, WarElephant, Khevsur,
            Tuareg, Mandekalu, Chewa, Sowar, Urumi, BallistaElephant, BambooArcher, Hwacha, Jaguar, SlingGuard,
            Trebuchet, Petard],
        Stronghold => &[Schiltron, Druzhina, Tuareg],
        Monastery => &[Monk],
        // Only the two breeds of the map at hand, see `World::may_train`.
        Pasture => &[Sheep, Goat, Pig, Turkey, Llama, Cow, Buffalo],
        Dock => &[FishingShip, Galley, FireShip, DemoShip, Caravel, Galleass, Dhow, Transport, CannonGalleon],
        _ => &[],
    }
}

/// The ships that fight.
/// Ships that are there for the shore: whoever comes close is out of their fire.
pub fn gunship(k: Kind) -> bool { k.is_ship() && BASE[k as usize].min_range > 0 }
pub fn warships() -> impl Iterator<Item = Kind> { trains(Dock).iter().copied().filter(|k| k.is_military()) }

/// A building that only some peoples have: either a kind of its own, or their kind of a common one.
pub struct Own { pub civ: usize, pub kind: Kind, pub name: &'static str, pub look: &'static str, pub about: &'static str }
const fn own(civ: usize, kind: Kind, name: &'static str, look: &'static str, about: &'static str) -> Own { Own { civ, kind, name, look, about } }
const FORT: &str = "A small castle: shoots, shelters ten people and trains your special unit.";
const QUAY: &str = "A dock with a tower: from the Castle Age it shoots at whoever comes near.";
const INN: &str = "Heals your side's units within 6 tiles, and your trade carts within 10 tiles go 25% faster.";
pub static OWN: [Own; 10] = [
    own(10, TradingPost, "Feitoria", "west_feitoria", "Brings in food, wood, gold and a little stone by itself, for ever, but takes up room for 10 people."),
    own(13, Stronghold, "Tower House", "west_tower_house", FORT),
    own(14, Stronghold, "Ostrog", "north_ostrog", FORT),
    own(15, Mill, "Folwark", "north_folwark", "A mill with a manor: farms within 8 tiles of it are worked 12% faster."),
    own(18, Caravanserai, "Caravanserai", "east_caravanserai", INN),
    own(19, Caravanserai, "Caravanserai", "east_caravanserai", INN),
    own(20, Monastery, "Fortified Church", "east_fortified_church", "A monastery behind a wall: much sturdier, and from the Castle Age it shoots."),
    own(21, Stronghold, "Kasbah", "africa_kasbah", FORT),
    own(24, Dock, "Harbour", "africa_harbour", QUAY),
    own(26, Dock, "Harbour", "india_harbour", QUAY),
];
/// What a people has of its own in place of a kind, if anything.
pub fn own_of(civ: usize, k: Kind) -> Option<&'static Own> { OWN.iter().find(|o| o.civ == civ && o.kind == k) }
/// What a people calls a kind.
pub fn called(civ: usize, k: Kind) -> &'static str { own_of(civ, k).map_or(k.name(), |o| o.name) }

/// The room a trading post takes, for about the work of seven villagers.
pub const POST_POP: i32 = 10;
/// How far a manor, an inn's healing and its fresh horses reach.
pub const MANOR_REACH: i32 = 8 * FP;
pub const INN_REACH: i32 = 6 * FP;
pub const ROAD_REACH: i32 = 10 * FP;

pub fn civ_has(civ: usize, k: Kind) -> bool {
    let (c, class) = (&CIVS[civ], BASE[k as usize].class);
    !c.missing.contains(&k) && (class & UNIQ == 0 || c.unique == k) && (class & LOCAL == 0 || c.local.contains(&k))
}

/// The technology without which a kind cannot be made.
pub fn key(k: Kind) -> Option<usize> {
    static KEYS: std::sync::OnceLock<[Option<usize>; KINDS]> = std::sync::OnceLock::new();
    KEYS.get_or_init(|| ALL.map(|k| TECHS.iter().position(|t| t.fx.iter().any(|f| matches!(f, (Who::Kind(x), Opens, _) if *x == k)))))[k as usize]
}

/// The unit whose line a technology continues, if it is about one.
pub fn line(i: usize) -> Option<Kind> {
    match TECHS[i].fx.first() { Some((Who::Kind(k), ..)) => Some(*k), _ => None }
}
/// Whether a people can ever research this. Upgrades for units it never gets, or beyond a step it lacks, are pointless.
pub fn civ_tech(civ: usize, i: usize) -> bool {
    let t = &TECHS[i];
    let some = |f: &Fx| match f.0 { Who::Both(a, b) => ALL.iter().any(|&k| { let c = BASE[k as usize].class; c & a != 0 && c & b != 0 && civ_has(civ, k) }), _ => true };
    t.civs >> civ & 1 == 1 && !CIVS[civ].missing_tech.contains(&i) && line(i).is_none_or(|k| civ_has(civ, k)) && t.fx.first().is_none_or(some) && t.req.is_none_or(|r| civ_tech(civ, r as usize))
}
pub fn tech_name(civ: usize, i: usize) -> String {
    if i == ELITE { format!("Elite {}", CIVS[civ].unique.name()) } else { TECHS[i].name.into() }
}

/// Livestock each pasture keeps before it pauses breeding.
pub const HERD: i32 = 6;

/// How far a building projects control over the land around it, in tiles.
pub fn influence(k: Kind) -> i32 {
    match k {
        Castle => 15, TownCenter => 13, Stronghold => 11, Wonder => 10, Tower | BombardTower => 9, Barracks | ArcheryRange | Stable | SiegeWorkshop | Dock => 8,
        Market | Monastery | Blacksmith | University => 6, House | Farm => 4, Palisade | Wall | Gate | PalisadeGate => 2,
        // Guests on somebody else's land.
        Embassy | Camp => 0, _ => 5,
    }
}

/// Damage of one hit; always at least 1.
pub fn damage(atk: i32, pierce: bool, bonus: &Bonuses, target: &Stats) -> i32 {
    let base = (atk - target.armor[pierce as usize]).max(0);
    let extra: i32 = bonus.iter().filter(|b| b.0 & target.class != 0).map(|b| b.1).sum();
    (base + extra).max(1)
}
