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
    Longbowman, AxeThrower, Cataphract, Mangudai, Berserk, Mameluke, Samurai, Repeater, Monk, Sheep, Cow,
    FishingShip, Galley, FireShip, DemoShip,
    TownCenter, House, Mill, LumberCamp, MiningCamp, Farm, Barracks, ArcheryRange, Stable, SiegeWorkshop,
    Blacksmith, Market, Monastery, Pasture, Dock, Tower, Castle, Palisade, Wall, Gate, PalisadeGate,
}
use Kind::*;

pub const KINDS: usize = 48;
pub const ALL: [Kind; KINDS] = [
    Villager, Militia, Spearman, Archer, Skirmisher, Scout, Knight, Camel, HorseArcher, Ram, Mangonel, Trebuchet,
    Longbowman, AxeThrower, Cataphract, Mangudai, Berserk, Mameluke, Samurai, Repeater, Monk, Sheep, Cow,
    FishingShip, Galley, FireShip, DemoShip,
    TownCenter, House, Mill, LumberCamp, MiningCamp, Farm, Barracks, ArcheryRange, Stable, SiegeWorkshop,
    Blacksmith, Market, Monastery, Pasture, Dock, Tower, Castle, Palisade, Wall, Gate, PalisadeGate,
];

impl Kind {
    pub fn is_building(self) -> bool { self >= TownCenter }
    pub fn is_ship(self) -> bool { (FishingShip..=DemoShip).contains(&self) }
    pub fn is_wall(self) -> bool { self >= Palisade }
    pub fn is_gate(self) -> bool { matches!(self, Gate | PalisadeGate) }
    pub fn is_military(self) -> bool { self < TownCenter && !matches!(self, Villager | FishingShip | Sheep | Cow) }
    pub fn is_livestock(self) -> bool { matches!(self, Sheep | Cow) }
    pub fn name(self) -> &'static str { BASE[self as usize].name }
}

pub mod class {
    pub const INF: u16 = 1;
    pub const CAV: u16 = 2;
    pub const ARCH: u16 = 4;
    pub const SPEAR: u16 = 8;
    pub const SIEGE: u16 = 16;
    pub const SHIP: u16 = 32;
    pub const BLD: u16 = 64;
    pub const CAMEL: u16 = 128;
    pub const UNIQ: u16 = 256;
    pub const VILL: u16 = 512;
    pub const WALL: u16 = 1024;
    pub const SKIRM: u16 = 2048;
    /// Cavalry that fights hand to hand and so wears cavalry armour.
    pub const MCAV: u16 = 4096;
    pub const HOLY: u16 = 8192;
}
use class::*;

pub const FOOD: usize = 0;
pub const WOOD: usize = 1;
pub const GOLD: usize = 2;
pub const STONE: usize = 3;
pub type Cost = [i32; 4];

#[derive(Clone, Copy, Debug)]
pub struct Stats {
    pub name: &'static str,
    pub cost: Cost,
    pub time: i32,
    pub age: u8,
    pub class: u16,
    pub hp: i32,
    pub atk: i32,
    /// Damage is reduced by pierce armour instead of melee armour.
    pub pierce: bool,
    pub range: i32,
    pub min_range: i32,
    /// Tenths of a game second between attacks.
    pub reload: i32,
    pub speed: i32,
    pub los: i32,
    /// Melee, pierce.
    pub armor: [i32; 2],
    /// Extra damage against classes.
    pub bonus: [(u16, i32); 3],
    /// Splash radius in tenths of a tile.
    pub splash: i32,
    /// Shots per volley.
    pub arrows: i32,
    /// Health regained per 10 game seconds.
    pub regen: i32,
    /// Building footprint in tiles, or 0.
    pub size: i32,
}

const ZERO: Stats = Stats {
    name: "", cost: [0; 4], time: 1, age: 0, class: 0, hp: 1, atk: 0, pierce: false, range: 0, min_range: 0, reload: 20,
    speed: 0, los: 4, armor: [0; 2], bonus: [(0, 0); 3], splash: 0, arrows: 1, regen: 0, size: 0,
};

#[allow(clippy::too_many_arguments)]
const fn unit(name: &'static str, age: u8, class: u16, cost: Cost, time: i32, hp: i32, atk: i32, armor: [i32; 2], speed: i32, los: i32) -> Stats {
    Stats { name, age, class, cost, time, hp, atk, armor, speed, los, ..ZERO }
}
const fn shoots(s: Stats, range: i32, reload: i32) -> Stats { Stats { pierce: true, range, reload, ..s } }
const fn vs(s: Stats, bonus: [(u16, i32); 3]) -> Stats { Stats { bonus, ..s } }
const fn bld(name: &'static str, age: u8, size: i32, cost: Cost, time: i32, hp: i32, armor: [i32; 2], los: i32) -> Stats {
    Stats { name, age, class: BLD, size, cost, time, hp, armor, los, ..ZERO }
}
const NO: (u16, i32) = (0, 0);

pub static BASE: [Stats; KINDS] = [
    vs(unit("Villager", 0, VILL, [50, 0, 0, 0], 25, 25, 3, [0, 0], 800, 5), [(BLD, 3), NO, NO]),
    vs(unit("Militia", 0, INF, [60, 0, 20, 0], 21, 40, 4, [0, 1], 900, 5), [(BLD, 2), (SKIRM, 1), NO]),
    Stats { reload: 30, ..vs(unit("Spearman", 1, INF | SPEAR, [35, 25, 0, 0], 22, 45, 3, [0, 0], 1000, 5), [(CAV, 15), (CAMEL, -3), (BLD, 1)]) },
    vs(shoots(unit("Archer", 1, ARCH, [0, 25, 45, 0], 35, 30, 4, [0, 0], 960, 6), 40, 20), [(SPEAR, 3), NO, NO]),
    Stats { min_range: 10, ..vs(shoots(unit("Skirmisher", 1, ARCH | SKIRM, [25, 35, 0, 0], 22, 30, 2, [0, 3], 960, 6), 40, 30), [(ARCH, 4), (SPEAR, 3), NO]) },
    unit("Scout Cavalry", 1, CAV | MCAV, [80, 0, 0, 0], 30, 45, 4, [0, 2], 1500, 7),
    Stats { reload: 18, ..unit("Knight", 2, CAV | MCAV, [60, 0, 75, 0], 30, 100, 10, [2, 2], 1350, 5) },
    vs(unit("Camel Rider", 2, CAV | MCAV | CAMEL, [55, 0, 60, 0], 22, 100, 6, [0, 0], 1450, 5), [(CAV, 9), NO, NO]),
    vs(shoots(unit("Horse Archer", 2, CAV | ARCH, [0, 40, 60, 0], 34, 50, 6, [0, 0], 1400, 6), 40, 20), [(SPEAR, 2), NO, NO]),
    Stats { reload: 50, ..vs(unit("Battering Ram", 2, SIEGE, [0, 160, 75, 0], 36, 175, 2, [-3, 180], 500, 4), [(BLD, 125), NO, NO]) },
    Stats { range: 70, min_range: 30, reload: 60, splash: 10, ..vs(unit("Mangonel", 2, SIEGE, [0, 160, 135, 0], 46, 50, 40, [0, 6], 600, 9), [(BLD, 35), (SIEGE, 12), NO]) },
    Stats { range: 150, min_range: 40, reload: 100, splash: 5, ..vs(unit("Trebuchet", 3, SIEGE, [0, 200, 200, 0], 50, 150, 30, [1, 8], 450, 16), [(BLD, 200), NO, NO]) },
    vs(shoots(unit("Longbowman", 2, ARCH | UNIQ, [0, 35, 40, 0], 18, 35, 6, [0, 0], 960, 8), 50, 20), [(SPEAR, 2), NO, NO]),
    Stats { range: 30, ..vs(unit("Francisca Thrower", 2, INF | UNIQ, [55, 0, 25, 0], 17, 50, 7, [0, 0], 1000, 5), [(BLD, 1), NO, NO]) },
    Stats { reload: 18, ..vs(unit("Cataphract", 2, CAV | MCAV | UNIQ, [70, 0, 75, 0], 20, 110, 9, [2, 1], 1350, 5), [(INF, 9), (SPEAR, 3), NO]) },
    vs(shoots(unit("Mangudai", 2, CAV | ARCH | UNIQ, [0, 55, 65, 0], 26, 60, 6, [0, 0], 1450, 6), 40, 21), [(SIEGE, 3), (SPEAR, 1), NO]),
    Stats { regen: 7, ..vs(unit("Berserk", 2, INF | UNIQ, [65, 0, 25, 0], 14, 54, 9, [0, 1], 1050, 5), [(BLD, 2), NO, NO]) },
    Stats { range: 30, ..vs(unit("Mamluk", 2, CAV | MCAV | CAMEL | UNIQ, [55, 0, 85, 0], 23, 65, 8, [0, 0], 1400, 5), [(CAV, 9), NO, NO]) },
    Stats { reload: 19, ..vs(unit("Samurai", 2, INF | UNIQ, [60, 0, 30, 0], 9, 60, 8, [1, 1], 1000, 5), [(UNIQ, 10), (BLD, 2), NO]) },
    vs(shoots(unit("Repeating Crossbow", 2, ARCH | UNIQ, [0, 40, 35, 0], 16, 45, 9, [0, 0], 960, 6), 40, 27), [(SPEAR, 2), NO, NO]),
    Stats { range: 90, reload: 10, ..unit("Monk", 2, HOLY, [0, 0, 100, 0], 51, 30, 0, [0, 0], 700, 11) },
    unit("Sheep", 0, 0, [30, 0, 0, 0], 40, 10, 0, [0, 0], 700, 2),
    unit("Cattle", 2, 0, [60, 0, 0, 0], 75, 25, 0, [0, 0], 700, 2),
    unit("Fishing Ship", 0, SHIP, [0, 75, 0, 0], 40, 60, 0, [0, 4], 1260, 6),
    vs(shoots(unit("War Galley", 1, SHIP, [0, 90, 30, 0], 45, 120, 6, [0, 6], 1430, 8), 50, 30), [(SHIP, 3), (BLD, 4), NO]),
    Stats { range: 22, reload: 10, ..vs(unit("Fire Ship", 1, SHIP, [0, 75, 45, 0], 45, 110, 3, [0, 7], 1400, 6), [(SHIP, 7), (BLD, 1), NO]) },
    Stats { splash: 20, ..vs(unit("Demolition Ship", 1, SHIP, [0, 70, 50, 0], 31, 60, 110, [0, 3], 1600, 6), [(BLD, 110), NO, NO]) },
    Stats { range: 60, atk: 5, pierce: true, arrows: 3, ..bld("Town Center", 2, 4, [0, 275, 0, 100], 150, 2400, [3, 5], 8) },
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
    bld("Monastery", 2, 3, [0, 175, 0, 0], 40, 1800, [1, 8], 6),
    bld("Pasture", 0, 3, [0, 140, 0, 0], 40, 700, [0, 7], 5),
    bld("Dock", 0, 3, [0, 150, 0, 0], 35, 1800, [0, 8], 6),
    Stats { range: 80, atk: 5, pierce: true, bonus: [(SHIP, 5), NO, NO], ..bld("Watch Tower", 1, 1, [0, 50, 0, 125], 80, 1020, [1, 7], 10) },
    Stats { range: 80, atk: 11, pierce: true, arrows: 4, ..bld("Castle", 2, 4, [0, 0, 0, 650], 200, 4800, [8, 11], 11) },
    Stats { class: BLD | WALL, ..bld("Palisade Wall", 0, 1, [0, 3, 0, 0], 6, 250, [2, 5], 2) },
    Stats { class: BLD | WALL, ..bld("Stone Wall", 1, 1, [0, 0, 0, 5], 8, 1500, [8, 10], 2) },
    // Gates are longer than one tile; see gate.rs for their footprint.
    Stats { class: BLD | WALL, ..bld("Gate", 1, 1, [0, 0, 0, 30], 30, 2000, [6, 10], 4) },
    Stats { class: BLD | WALL, ..bld("Palisade Gate", 0, 1, [0, 30, 0, 0], 15, 400, [2, 5], 4) },
];

#[derive(Clone, Copy, Debug)]
pub enum Who { Kind(Kind), Class(u16), Player }

#[derive(Clone, Copy, Debug)]
pub enum What {
    Hp, HpPct, Atk, ArmorM, ArmorP, Range, ReloadPct, SpeedPct, Los, CostPct, TimePct, Regen,
    Bonus(u16),
    // Player-wide:
    GatherPct(usize), FarmPct, CarryPct, FarmFood, BuildPct, FishPct,
}
use What::*;
type Fx = (Who, What, i32);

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
}

const fn k(x: Kind) -> Who { Who::Kind(x) }
const fn c(x: u16) -> Who { Who::Class(x) }
const P: Who = Who::Player;

#[allow(clippy::too_many_arguments)]
const fn t(name: &'static str, at: Kind, age: u8, req: i16, cost: Cost, time: i32, icon: &'static str, desc: &'static str, fx: &'static [Fx]) -> Tech {
    Tech { name, at, age, req: if req < 0 { None } else { Some(req as u8) }, cost, time, icon, desc, fx }
}

/// Technologies 0..3 are the age advances; the rest are ordinary. `req` is an index into this table.
pub static TECHS: [Tech; 50] = [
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
    t("Fletching", Blacksmith, 1, -1, [100, 0, 50, 0], 30, "i_fletch", "Archers, ships and towers +1 attack, +1 range", &[(c(ARCH), Atk, 1), (c(ARCH), Range, 10), (c(ARCH), Los, 1), (k(Galley), Atk, 1), (k(Galley), Range, 10), (k(Tower), Atk, 1), (k(Castle), Atk, 1), (k(TownCenter), Atk, 1)]),
    t("Bodkin Arrow", Blacksmith, 2, 17, [200, 0, 100, 0], 35, "i_fletch", "Archers, ships and towers +1 attack, +1 range", &[(c(ARCH), Atk, 1), (c(ARCH), Range, 10), (c(ARCH), Los, 1), (k(Galley), Atk, 1), (k(Galley), Range, 10), (k(Tower), Atk, 1), (k(Castle), Atk, 1), (k(TownCenter), Atk, 1)]),
    t("Bracer", Blacksmith, 3, 18, [300, 0, 200, 0], 40, "i_fletch", "Archers, ships and towers +1 attack, +1 range", &[(c(ARCH), Atk, 1), (c(ARCH), Range, 10), (c(ARCH), Los, 1), (k(Galley), Atk, 1), (k(Galley), Range, 10), (k(Tower), Atk, 1), (k(Castle), Atk, 1)]),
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
    t("Man-at-Arms", Barracks, 1, -1, [100, 0, 40, 0], 40, "i_upgrade", "Militia +5 health, +2 attack", &[(k(Militia), Hp, 5), (k(Militia), Atk, 2)]),
    t("Long Swordsman", Barracks, 2, 29, [200, 0, 65, 0], 45, "i_upgrade", "Swordsmen +15 health, +3 attack", &[(k(Militia), Hp, 15), (k(Militia), Atk, 3)]),
    t("Champion", Barracks, 3, 30, [600, 0, 300, 0], 85, "i_upgrade", "Swordsmen +10 health, +4 attack, +1 armour", &[(k(Militia), Hp, 10), (k(Militia), Atk, 4), (k(Militia), ArmorM, 1)]),
    t("Pikeman", Barracks, 2, -1, [215, 0, 90, 0], 45, "i_upgrade", "Spearmen +10 health, +1 attack, +7 against cavalry", &[(k(Spearman), Hp, 10), (k(Spearman), Atk, 1), (k(Spearman), Bonus(CAV), 7)]),
    t("Halberdier", Barracks, 3, 32, [300, 0, 600, 0], 50, "i_upgrade", "Spearmen +5 health, +2 attack, +10 against cavalry", &[(k(Spearman), Hp, 5), (k(Spearman), Atk, 2), (k(Spearman), Bonus(CAV), 10)]),
    t("Crossbowman", ArcheryRange, 2, -1, [125, 0, 75, 0], 35, "i_upgrade", "Archers +5 health, +1 attack, +1 range", &[(k(Archer), Hp, 5), (k(Archer), Atk, 1), (k(Archer), Range, 10)]),
    t("Arbalester", ArcheryRange, 3, 34, [350, 0, 300, 0], 50, "i_upgrade", "Archers +5 health, +1 attack", &[(k(Archer), Hp, 5), (k(Archer), Atk, 1)]),
    t("Elite Skirmisher", ArcheryRange, 2, -1, [0, 230, 130, 0], 50, "i_upgrade", "Skirmishers +5 health, +1 attack, +1 range, +1 pierce armour", &[(k(Skirmisher), Hp, 5), (k(Skirmisher), Atk, 1), (k(Skirmisher), Range, 10), (k(Skirmisher), ArmorP, 1), (k(Skirmisher), Bonus(ARCH), 1)]),
    t("Heavy Horse Archer", ArcheryRange, 3, -1, [900, 0, 500, 0], 50, "i_upgrade", "Horse archers +10 health, +1 attack, +1 armour", &[(k(HorseArcher), Hp, 10), (k(HorseArcher), Atk, 1), (k(HorseArcher), ArmorM, 1)]),
    t("Light Cavalry", Stable, 2, -1, [150, 0, 50, 0], 45, "i_upgrade", "Scouts +15 health, +3 attack", &[(k(Scout), Hp, 15), (k(Scout), Atk, 3)]),
    t("Cavalier", Stable, 3, -1, [300, 0, 300, 0], 100, "i_upgrade", "Knights +20 health, +2 attack", &[(k(Knight), Hp, 20), (k(Knight), Atk, 2)]),
    t("Paladin", Stable, 3, 39, [1300, 0, 750, 0], 170, "i_upgrade", "Knights +40 health, +2 attack, +1 pierce armour", &[(k(Knight), Hp, 40), (k(Knight), Atk, 2), (k(Knight), ArmorP, 1)]),
    t("Heavy Camel", Stable, 3, -1, [325, 0, 360, 0], 125, "i_upgrade", "Camels +20 health, +1 attack, +9 against cavalry", &[(k(Camel), Hp, 20), (k(Camel), Atk, 1), (k(Camel), Bonus(CAV), 9)]),
    t("Siege Engineers", SiegeWorkshop, 3, -1, [0, 500, 600, 0], 60, "i_upgrade", "Siege +25% health, mangonels +15 attack, +1 range", &[(c(SIEGE), HpPct, 25), (k(Mangonel), Atk, 15), (k(Mangonel), Range, 10)]),
    t("Elite Guard", Castle, 3, -1, [800, 0, 600, 0], 60, "i_upgrade", "Unique unit +15% health, +2 attack, +1/+1 armour", &[(c(UNIQ), HpPct, 15), (c(UNIQ), Atk, 2), (c(UNIQ), ArmorM, 1), (c(UNIQ), ArmorP, 1)]),
    t("Hoardings", Castle, 3, -1, [0, 400, 0, 400], 75, "i_military", "Buildings +20% health", &[(c(BLD), HpPct, 20)]),
    t("Careening", Dock, 2, -1, [250, 0, 150, 0], 50, "i_ship", "Ships +15% health, 10% faster", &[(c(SHIP), HpPct, 15), (c(SHIP), SpeedPct, 10)]),
    t("War Fleet", Dock, 3, 45, [400, 0, 315, 0], 60, "i_ship", "Warships +2 attack, +1 pierce armour", &[(k(Galley), Atk, 2), (k(FireShip), Atk, 2), (c(SHIP), ArmorP, 1)]),
    t("Deep Mining", MiningCamp, 2, -1, [500, 300, 0, 0], 70, "i_pick", "Mining camps can sink a deep mine under seams that are still active, tripling them", &[]),
    t("Sanctity", Monastery, 2, -1, [0, 0, 120, 0], 60, "i_bell", "Monks +20 health", &[(k(Monk), Hp, 20)]),
    t("Fervor", Monastery, 2, -1, [0, 0, 140, 0], 50, "i_bell", "Monks move 15% faster", &[(k(Monk), SpeedPct, 15)]),
];
pub const DEEP_MINING: usize = 47;
/// Sinking a deep mine at one camp.
pub const DEEP_COST: Cost = [0, 350, 0, 100];
pub const DEEP_TIME: i32 = 60;
/// How far from the camp a deep mine reaches, in tiles.
pub const DEEP_REACH: i32 = 6;
pub const PALADIN: usize = 40;
pub const HEAVY_CAMEL: usize = 41;
pub const HEAVY_HORSE_ARCHER: usize = 37;

pub struct Civ {
    pub name: &'static str,
    /// Architecture art set.
    pub set: &'static str,
    pub unique: Kind,
    pub history: &'static str,
    pub bonuses: &'static [&'static str],
    pub missing: &'static [Kind],
    pub missing_tech: &'static [usize],
    pub start: Cost,
    pub villagers: i32,
    /// (first age it applies in, effect)
    pub fx: &'static [(u8, Fx)],
}

pub static CIVS: [Civ; 8] = [
    Civ {
        name: "Britons", set: "west", unique: Longbowman, start: [0; 4], villagers: 3,
        history: "English law required longbow practice every Sunday; massed archers broke French knights at Crecy and Agincourt.",
        bonuses: &["Foot archers +1 range in Castle Age, +1 in Imperial", "Archers cost 15% less; archers and skirmishers train 20% faster", "Town centers cost 35% less, food gathered 12% faster", "No camels or horse archers"],
        missing: &[Camel, HorseArcher], missing_tech: &[PALADIN],
        fx: &[(2, (k(Archer), Range, 10)), (2, (k(Longbowman), Range, 10)), (3, (k(Archer), Range, 10)), (3, (k(Longbowman), Range, 10)), (0, (k(Archer), TimePct, -20)), (0, (k(Skirmisher), TimePct, -20)), (0, (k(TownCenter), CostPct, -35)), (0, (k(Archer), CostPct, -15)), (0, (P, GatherPct(FOOD), 12))],
    },
    Civ {
        name: "Franks", set: "west", unique: AxeThrower, start: [0; 4], villagers: 3,
        history: "Charlemagne's armoured horsemen and the stone keeps of feudal France set the pattern for European knighthood.",
        bonuses: &["Cavalry +20% health", "Castles cost 25% less", "Farms cost 25% less, forage 15% faster", "No camels or horse archers"],
        missing: &[Camel, HorseArcher], missing_tech: &[19, 28],
        fx: &[(1, (k(Knight), HpPct, 20)), (1, (k(Scout), HpPct, 20)), (0, (k(Castle), CostPct, -25)), (0, (k(Farm), CostPct, -25)), (0, (P, GatherPct(FOOD), 15))],
    },
    Civ {
        name: "Byzantines", set: "east", unique: Cataphract, start: [0; 4], villagers: 3,
        history: "The eastern Roman Empire outlasted its enemies for a thousand years behind the Theodosian Walls, with Greek fire at sea.",
        bonuses: &["Buildings +10% health, +5% each age", "Spearmen, skirmishers and camels cost 12% less", "Fire ships attack 20% faster"],
        missing: &[], missing_tech: &[16, HEAVY_HORSE_ARCHER],
        fx: &[(0, (c(BLD), HpPct, 10)), (1, (c(BLD), HpPct, 5)), (2, (c(BLD), HpPct, 5)), (3, (c(BLD), HpPct, 5)), (0, (k(Spearman), CostPct, -12)), (0, (k(Skirmisher), CostPct, -12)), (0, (k(Camel), CostPct, -12)), (0, (k(FireShip), ReloadPct, -20))],
    },
    Civ {
        name: "Mongols", set: "asia", unique: Mangudai, start: [0; 4], villagers: 3,
        history: "Steppe horse archers under Genghis Khan and his heirs conquered the largest land empire ever, with captured siege engineers.",
        bonuses: &["Horse archers fire 20% faster", "Scouts +30% health", "Forage 30% faster", "Siege moves 30% faster"],
        missing: &[], missing_tech: &[22, 28, PALADIN],
        fx: &[(0, (k(HorseArcher), ReloadPct, -20)), (0, (k(Mangudai), ReloadPct, -20)), (1, (k(Scout), HpPct, 30)), (0, (P, GatherPct(FOOD), 30)), (0, (c(SIEGE), SpeedPct, 30))],
    },
    Civ {
        name: "Vikings", set: "west", unique: Berserk, start: [0; 4], villagers: 3,
        history: "Norse longships raided and traded from Newfoundland to Constantinople, and settled Normandy, Iceland and Kiev.",
        bonuses: &["Warships cost 15% less", "Infantry +10% health in Feudal, +5% more each age", "Villagers carry 15% more", "No camels or horse archers"],
        missing: &[Camel, HorseArcher], missing_tech: &[25, PALADIN],
        fx: &[(0, (k(Galley), CostPct, -15)), (0, (k(FireShip), CostPct, -15)), (0, (k(DemoShip), CostPct, -15)), (1, (c(INF), HpPct, 10)), (2, (c(INF), HpPct, 5)), (3, (c(INF), HpPct, 5)), (0, (P, CarryPct, 15))],
    },
    Civ {
        name: "Saracens", set: "east", unique: Mameluke, start: [0; 4], villagers: 3,
        history: "Saladin retook Jerusalem, and Mamluk slave-soldiers later stopped the Mongols at Ain Jalut.",
        bonuses: &["Camels +25% health", "Gold mined 15% faster, wood cut 14% faster", "Galleys attack 20% faster", "Archers +2 attack against buildings"],
        missing: &[], missing_tech: &[PALADIN, 33],
        fx: &[(0, (k(Camel), HpPct, 25)), (0, (k(Mameluke), HpPct, 10)), (0, (P, GatherPct(GOLD), 15)), (0, (P, GatherPct(WOOD), 14)), (0, (k(Galley), ReloadPct, -17)), (0, (k(Archer), Bonus(BLD), 2))],
    },
    Civ {
        name: "Japanese", set: "asia", unique: Samurai, start: [0; 4], villagers: 3,
        history: "Provincial warrior houses fought for the shogunate, and twice threw the Mongol fleets back into the sea.",
        bonuses: &["Infantry attack 3% faster in Feudal, 6% from Castle Age", "Fishing ships +50% health, work 15% faster", "Mills, lumber and mining camps cost 15% less"],
        missing: &[Camel], missing_tech: &[25, PALADIN],
        fx: &[(1, (c(INF), ReloadPct, -3)), (2, (c(INF), ReloadPct, -3)), (0, (k(FishingShip), HpPct, 50)), (0, (P, FishPct, 15)), (0, (k(Mill), CostPct, -15)), (0, (k(LumberCamp), CostPct, -15)), (0, (k(MiningCamp), CostPct, -15))],
    },
    Civ {
        name: "Chinese", set: "asia", unique: Repeater, start: [-100, -50, 0, 0], villagers: 5,
        history: "Song and Ming China led the world in population, printing and gunpowder, and fielded repeating crossbows by the thousand.",
        bonuses: &["Start with 2 extra villagers, but fewer resources", "Farms hold 45 more food", "Demolition ships +50% health", "Trebuchets cost 15% less"],
        missing: &[], missing_tech: &[PALADIN, HEAVY_HORSE_ARCHER, 16],
        fx: &[(0, (P, FarmFood, 45)), (0, (k(DemoShip), HpPct, 50)), (0, (k(Trebuchet), CostPct, -15))],
    },
];

/// Economy numbers that upgrades change.
#[derive(Clone, Copy, Debug)]
pub struct Eco {
    pub gather: [i32; 4],
    pub farm: i32,
    pub fish: i32,
    pub carry: i32,
    pub farm_food: i32,
    pub build: i32,
}

/// A player's current numbers: base table, then civ, then researched upgrades. Flat changes apply before percentages.
pub fn derive(civ: usize, age: u8, done: u64) -> ([Stats; KINDS], Eco) {
    let mut s = BASE;
    let mut e = Eco { gather: [100; 4], farm: 100, fish: 100, carry: 100, farm_food: 175, build: 100 };
    let mut fx: Vec<Fx> = CIVS[civ].fx.iter().filter(|f| f.0 <= age).map(|f| f.1).collect();
    for (i, t) in TECHS.iter().enumerate() {
        if done >> i & 1 == 1 {
            fx.extend_from_slice(t.fx);
        }
    }
    // Dark Age scouts are slower and weaker than Feudal ones.
    if age == 0 {
        fx.push((k(Scout), SpeedPct, -20));
    }
    let pct = |v: &mut i32, n: i32| *v = *v * (100 + n) / 100;
    for pass in 0..2 {
        for &(who, what, n) in &fx {
            for (i, st) in s.iter_mut().enumerate() {
                let hit = match who { Who::Kind(x) => x as usize == i, Who::Class(m) => st.class & m != 0, Who::Player => false };
                if !hit { continue }
                match (pass, what) {
                    (0, Hp) => st.hp += n,
                    (0, Atk) => st.atk += n,
                    (0, ArmorM) => st.armor[0] += n,
                    (0, ArmorP) => st.armor[1] += n,
                    (0, Range) => st.range += n,
                    (0, Los) => st.los += n,
                    (0, Regen) => st.regen += n,
                    (0, Bonus(cl)) => match st.bonus.iter_mut().find(|b| b.0 == cl) {
                        Some(b) => b.1 += n,
                        None => if let Some(b) = st.bonus.iter_mut().find(|b| b.0 == 0) { *b = (cl, n) },
                    },
                    (1, HpPct) => pct(&mut st.hp, n),
                    (1, ReloadPct) => pct(&mut st.reload, n),
                    (1, SpeedPct) => pct(&mut st.speed, n),
                    (1, TimePct) => pct(&mut st.time, n),
                    (1, CostPct) => st.cost.iter_mut().for_each(|c| pct(c, n)),
                    _ => {}
                }
            }
            if let (0, Who::Player) = (pass, who) {
                match what {
                    GatherPct(r) => e.gather[r] += n,
                    FarmPct => e.farm += n,
                    FishPct => e.fish += n,
                    CarryPct => e.carry += n,
                    FarmFood => e.farm_food += n,
                    BuildPct => e.build += n,
                    _ => {}
                }
            }
        }
    }
    (s, e)
}

/// What each building can train, before civ and age limits.
pub fn trains(b: Kind) -> &'static [Kind] {
    match b {
        TownCenter => &[Villager],
        Barracks => &[Militia, Spearman],
        ArcheryRange => &[Archer, Skirmisher, HorseArcher],
        Stable => &[Scout, Knight, Camel],
        SiegeWorkshop => &[Ram, Mangonel],
        Castle => &[Longbowman, AxeThrower, Cataphract, Mangudai, Berserk, Mameluke, Samurai, Repeater, Trebuchet],
        Monastery => &[Monk],
        Pasture => &[Sheep, Cow],
        Dock => &[FishingShip, Galley, FireShip, DemoShip],
        _ => &[],
    }
}

pub fn civ_has(civ: usize, k: Kind) -> bool {
    !CIVS[civ].missing.contains(&k) && (BASE[k as usize].class & UNIQ == 0 || CIVS[civ].unique == k)
}

/// Food an animal yields. It costs food to breed, so the profit is the difference.
pub fn meat(k: Kind) -> i32 { if k == Cow { 250 } else { 110 } }
/// Livestock each pasture keeps before it pauses breeding.
pub const HERD: i32 = 6;

/// How far a building projects control over the land around it, in tiles.
pub fn influence(k: Kind) -> i32 {
    match k {
        Castle => 15, TownCenter => 13, Tower => 9, Barracks | ArcheryRange | Stable | SiegeWorkshop | Dock => 8,
        Market | Monastery | Blacksmith => 6, House | Farm => 4, Palisade | Wall | Gate | PalisadeGate => 2, _ => 5,
    }
}

/// Damage of one hit; always at least 1.
pub fn damage(atk: i32, pierce: bool, bonus: &[(u16, i32); 3], target: &Stats) -> i32 {
    let base = (atk - target.armor[pierce as usize]).max(0);
    let extra: i32 = bonus.iter().filter(|b| b.0 & target.class != 0).map(|b| b.1).sum();
    (base + extra).max(1)
}
