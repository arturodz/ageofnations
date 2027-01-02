//! The maps to choose from. The first are the classics, laid out around the players; the rest are drawings after real
//! places: seas, rivers, mountains, woods and climates. The seed frays every edge, places the players and scatters what lies on the ground.
//!
//! A drawing is seen as the small map shows it, north up: x and y run from 0 to 1000, and only the diamond between the
//! middles of the four sides is on the map.
use crate::map::*;
use serde::{Deserialize, Serialize};
use Shape::*;

/// What grows and lies on a tile; only looks, never rules.
pub const MILD: u8 = 0;
pub const SNOW: u8 = 1;
pub const DRY: u8 = 2;
pub const LUSH: u8 = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum MapKind {
    Plains, Lake, River, Arabia, Arena, Islands, GoldRush, Hideout, Acropolis, FourLakes, Continental, Panama, Mexico, Alps, Iberia, Italy, Bosphorus, Fjords, Nile, Mesopotamia, Khyber, InlandSea, Gorges, Mekong,
    Rift, Oases, Crimea, Baltic, Taiga, Andes, GreatLakes, Steppe, Iceland, Danube, Carpathians, SilkRoad, Aegean, Ganges, Yucatan, BlackForest, Archipelago, Treasure,
}
use MapKind::*;
pub const MAP_KINDS: [MapKind; 42] = [
    Plains, Lake, River, Arabia, Arena, Islands, GoldRush, Hideout, Acropolis, FourLakes, Continental, Panama, Mexico, Alps, Iberia, Italy, Bosphorus, Fjords, Nile, Mesopotamia, Khyber, InlandSea, Gorges, Mekong,
    Rift, Oases, Crimea, Baltic, Taiga, Andes, GreatLakes, Steppe, Iceland, Danube, Carpathians, SilkRoad, Aegean, Ganges, Yucatan, BlackForest, Archipelago, Treasure,
];
/// The maps of ranked games.
pub const RANKED: [MapKind; 3] = [Plains, Lake, River];

/// How large a map is for its number of players.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Size { Small, #[default] Standard, Large, Huge }
pub const SIZES: [Size; 4] = [Size::Small, Size::Standard, Size::Large, Size::Huge];
impl Size {
    pub fn name(self) -> &'static str { ["Small", "Standard", "Large", "Huge"][self as usize] }
    /// Tiles along a side.
    pub fn tiles(self, players: usize) -> i32 {
        let n = match players { 0..=2 => 100, 3..=4 => 132, 5..=6 => 156, _ => 176 };
        // shortcut: 240 at most, as far as the computing and drawing were measured; raise it once larger ones are.
        (n * [85, 100, 125, 150][self as usize] / 100).min(240)
    }
}

type P = (i32, i32);
/// Later shapes cover earlier ones. Widths and radii in tiles are for a map of 100 tiles and grow half as fast as it does.
enum Shape {
    Sea(&'static [P]),
    Land(&'static [P]),
    /// Middle and half axes.
    Pond(i32, i32, i32, i32),
    Isle(i32, i32, i32, i32),
    /// Half its width in tiles, and its course.
    Stream(i32, &'static [P]),
    /// Radius in tiles: water there can be walked through.
    Ford(i32, &'static [P]),
    /// Half its width in tiles, whether snow lies on it, and its course. The core cannot be crossed.
    Range(i32, bool, &'static [P]),
    /// Radius in tiles: a way through mountains and woods.
    Pass(i32, &'static [P]),
    Zone(u8, &'static [P]),
    /// Percent of the ground under trees, and where.
    Wood(i32, &'static [P]),
    /// Gold out in the open, worth a fight.
    Lode(&'static [P]),
}
const ALL: &[P] = &[(0, 0), (1000, 0), (1000, 1000), (0, 1000)];

pub struct Scape { pub name: &'static str, pub about: &'static str, climate: u8, shapes: &'static [Shape] }
const fn scape(name: &'static str, about: &'static str, climate: u8, shapes: &'static [Shape]) -> Scape { Scape { name, about, climate, shapes } }

static SCAPES: [Scape; 42] = [
    scape("Open Plains", "Open grassland. Armies meet anywhere.", MILD, &[]),
    scape("Great Lake", "A lake full of fish fills the middle.", MILD, &[]),
    scape("River Crossing", "One river, three fords. Hold them.", MILD, &[]),
    scape("Arabia", "Open, hilly and dry. Raids come early and from every side.", DRY, &[]),
    scape("Arena", "Every town begins behind stone walls. Grow in peace, then break the others open.", MILD, &[]),
    scape("Islands", "A home island each. Ships rule the sea; armies wade the sandbars by way of the middle.", LUSH, &[]),
    scape("Gold Rush", "Little gold at home, a mountain of it in the middle.", MILD, &[]),
    scape("Hideout", "A thick ring of trees hides every town, with three ways in.", MILD, &[]),
    scape("Acropolis", "Every town stands on its own hill. Hold the slopes.", DRY, &[]),
    scape("Four Lakes", "Four lakes full of fish, and dry roads between them.", MILD, &[
        Pond(500, 285, 95, 55), Pond(500, 715, 95, 55), Pond(290, 500, 95, 55), Pond(710, 500, 95, 55), Wood(14, ALL), Lode(&[(500, 500)])]),
    scape("Continental", "One broad land with the sea all around it.", MILD, &[
        Sea(ALL), Land(&[(500, 90), (680, 170), (860, 330), (920, 500), (850, 660), (690, 820), (500, 910), (310, 830), (150, 670), (80, 500), (140, 340), (320, 170)]),
        Stream(1, &[(420, 380), (330, 500), (300, 700), (260, 860)]), Ford(6, &[(340, 480), (300, 660)]), Stream(1, &[(590, 600), (680, 480), (700, 300), (760, 180)]), Ford(6, &[(675, 490), (705, 320)]), Pond(500, 500, 50, 30), Wood(15, ALL)]),
    scape("Panama", "A jungle isthmus between two oceans, with a lake in the way.", LUSH, &[
        Sea(ALL),
        Land(&[(0, 420), (120, 400), (230, 330), (360, 300), (470, 350), (560, 430), (660, 450), (760, 390), (870, 380), (1000, 460), (1000, 640), (880, 590), (790, 600), (700, 670), (580, 700), (450, 640), (370, 560), (280, 560), (170, 630), (0, 620)]),
        Pond(500, 500, 62, 46), Stream(2, &[(500, 500), (460, 420), (410, 300)]), Ford(4, &[(440, 380)]),
        Range(4, false, &[(150, 520), (250, 440), (330, 430)]), Range(4, false, &[(650, 580), (750, 500), (850, 480)]), Pass(3, &[(235, 455), (740, 510)]),
        Wood(34, ALL), Isle(500, 120, 40, 26), Isle(560, 850, 46, 30), Lode(&[(420, 520), (590, 560)])]),
    scape("Valley of Mexico", "Volcanoes ring a salt lake; causeways lead to the island in it.", DRY, &[
        Zone(MILD, &[(250, 250), (750, 250), (800, 750), (200, 750)]),
        Range(7, false, &[(170, 420), (230, 290), (380, 170), (500, 110)]), Range(8, true, &[(700, 250), (790, 420), (800, 560), (730, 690)]), Range(6, false, &[(560, 860), (420, 850), (270, 690)]),
        Pass(5, &[(300, 230), (760, 340), (790, 500), (640, 780), (340, 760), (190, 380)]),
        Pond(500, 400, 95, 80), Pond(530, 520, 120, 100), Pond(480, 640, 105, 65), Isle(470, 510, 48, 40),
        Ford(3, &[(400, 510), (375, 510), (350, 510), (470, 580), (470, 610), (470, 440), (470, 410), (560, 510), (595, 510), (630, 510), (660, 510)]), Wood(9, ALL), Lode(&[(470, 510)])]),
    scape("The Alps", "A white wall from west to east. Whoever holds the passes chooses the battle.", MILD, &[
        Range(11, true, &[(120, 620), (230, 520), (380, 470), (520, 480), (660, 450), (790, 460), (930, 520)]),
        Pass(5, &[(250, 520), (440, 475), (620, 460), (800, 465)]), Pond(300, 380, 46, 26), Pond(570, 610, 22, 60), Pond(700, 330, 44, 22),
        Stream(2, &[(330, 370), (420, 240), (440, 40)]), Ford(4, &[(420, 240), (365, 320)]), Stream(2, &[(570, 650), (640, 740), (800, 760)]), Ford(4, &[(620, 720), (720, 750)]),
        Wood(14, &[(100, 560), (500, 390), (900, 430), (930, 620), (500, 620), (150, 700)]), Wood(7, ALL)]),
    scape("Iberia", "A high dry land with the sea on three sides and the Pyrenees behind.", DRY, &[
        Sea(ALL), Land(&[(250, 270), (420, 240), (560, 270), (700, 130), (1000, 130), (1000, 330), (820, 340), (760, 450), (700, 530), (690, 640), (590, 750), (470, 770), (400, 800), (300, 740), (230, 700), (220, 500), (240, 380)]),
        Zone(MILD, &[(200, 200), (1000, 100), (900, 380), (500, 360), (230, 420)]),
        Range(7, true, &[(560, 250), (680, 300), (800, 350)]), Pass(5, &[(610, 270), (740, 325)]), Range(5, false, &[(360, 470), (450, 430), (540, 410)]), Range(5, false, &[(430, 690), (540, 670)]), Pass(5, &[(450, 430)]),
        Stream(1, &[(560, 470), (440, 520), (220, 510)]), Ford(5, &[(480, 505), (330, 515)]), Stream(1, &[(480, 330), (620, 380), (780, 430)]), Ford(5, &[(560, 355), (700, 405)]),
        Wood(9, ALL), Isle(820, 560, 40, 24)]),
    scape("Italy", "The long boot: every army marches up or down it, along the Apennines.", MILD, &[
        Sea(ALL), Land(&[(180, 190), (450, 130), (640, 170), (620, 270), (560, 320), (600, 430), (700, 540), (830, 610), (900, 640), (850, 690), (770, 670), (780, 760), (730, 860), (680, 830), (680, 740), (590, 660), (480, 580), (400, 460), (340, 360), (230, 360), (120, 420)]),
        Range(7, true, &[(150, 320), (280, 200), (450, 130), (640, 140)]), Range(3, false, &[(330, 340), (470, 400), (560, 530), (680, 620), (740, 700)]), Pass(6, &[(400, 370), (460, 415), (515, 465), (570, 520), (620, 575), (710, 655)]),
        Stream(1, &[(280, 270), (420, 270), (600, 280)]), Ford(5, &[(350, 270), (500, 275)]),
        Land(&[(560, 850), (690, 880), (650, 960), (540, 900)]), Ford(5, &[(695, 870), (680, 885)]), Land(&[(180, 520), (260, 520), (270, 660), (190, 680)]), Wood(12, ALL)]),
    scape("Bosphorus", "Two continents, one narrow strait, and shallows where it can be waded.", MILD, &[
        Sea(&[(300, 0), (1000, 0), (1000, 260), (760, 330), (600, 390), (545, 430), (480, 370), (360, 300), (200, 260)]),
        Sea(&[(0, 760), (200, 660), (350, 620), (470, 560), (560, 600), (700, 640), (800, 720), (640, 760), (500, 780), (360, 800), (300, 1000), (0, 1000)]),
        Stream(4, &[(540, 400), (500, 480), (510, 580)]), Ford(4, &[(515, 440), (500, 520)]), Isle(620, 690, 34, 20), Wood(11, ALL), Zone(DRY, &[(560, 380), (1000, 250), (1000, 1000), (560, 700)]), Lode(&[(410, 470), (610, 490)])]),
    scape("Fjords", "Snowbound shores cut by deep arms of the sea.", SNOW, &[
        Sea(&[(0, 0), (420, 0), (330, 170), (270, 300), (230, 430), (200, 560), (250, 700), (330, 850), (430, 1000), (0, 1000)]),
        Stream(4, &[(230, 330), (380, 350), (500, 310)]), Stream(4, &[(180, 510), (350, 520), (470, 560), (570, 540)]), Stream(4, &[(230, 700), (400, 700), (520, 760)]), Ford(4, &[(430, 335), (460, 555), (440, 725)]),
        Range(5, true, &[(560, 130), (610, 300), (650, 450), (640, 600), (600, 760)]), Pass(5, &[(590, 220), (640, 400), (645, 540), (620, 680)]), Pond(790, 470, 36, 60), Isle(110, 450, 26, 40), Wood(17, ALL)]),
    scape("The Nile", "A green ribbon through the desert, wide at its mouth.", DRY, &[
        Sea(&[(0, 0), (1000, 0), (1000, 230), (700, 190), (500, 170), (300, 200), (0, 250)]),
        Zone(LUSH, &[(330, 170), (670, 170), (570, 380), (590, 520), (550, 700), (610, 1000), (440, 1000), (430, 700), (450, 520), (440, 370)]),
        Stream(3, &[(560, 1000), (500, 830), (480, 690), (540, 560), (500, 440), (510, 360)]), Stream(2, &[(510, 360), (430, 270), (380, 170)]), Stream(2, &[(510, 360), (580, 280), (640, 170)]),
        Ford(4, &[(495, 800), (520, 600), (500, 440), (440, 280), (570, 295)]), Range(4, false, &[(700, 330), (730, 480), (720, 640)]), Pass(4, &[(725, 440), (725, 570)]), Pond(280, 560, 24, 16),
        Wood(20, &[(400, 200), (600, 200), (560, 400), (580, 800), (440, 800), (450, 400)]), Wood(3, ALL), Lode(&[(330, 460), (650, 700)])]),
    scape("Mesopotamia", "Two rivers, and the rich land between them.", DRY, &[
        Zone(LUSH, &[(330, 100), (640, 100), (700, 400), (760, 700), (650, 900), (470, 700), (330, 420)]),
        Stream(2, &[(300, 120), (330, 320), (430, 480), (520, 650), (640, 800), (700, 1000)]), Stream(2, &[(620, 0), (640, 200), (650, 380), (620, 540), (660, 680), (650, 820)]),
        Ford(4, &[(330, 300), (430, 480), (560, 700), (640, 210), (635, 460), (660, 680)]), Range(6, true, &[(760, 170), (850, 340), (930, 520)]), Pass(5, &[(810, 260), (880, 420)]), Wood(5, ALL), Lode(&[(520, 400), (560, 520)])]),
    scape("Khyber Pass", "Two lands, one mountain wall, and few ways through it.", DRY, &[
        Range(14, true, &[(560, 0), (470, 200), (500, 400), (470, 560), (530, 760), (450, 1000)]), Pass(4, &[(490, 200), (480, 215), (460, 195), (505, 195), (530, 185), (430, 205), (400, 210)]),
        Pass(5, &[(400, 480), (430, 485), (460, 480), (490, 475), (520, 480), (550, 490), (580, 490)]), Pass(4, &[(440, 770), (470, 765), (500, 760), (530, 755), (560, 760), (590, 750)]),
        Zone(MILD, &[(560, 0), (1000, 0), (1000, 1000), (600, 1000), (600, 500)]), Stream(2, &[(700, 180), (740, 480), (690, 700), (720, 900)]), Ford(4, &[(725, 330), (720, 580), (700, 760)]), Wood(8, ALL)]),
    scape("Inland Sea", "Islands around calm water, joined by shallows at low tide.", MILD, &[
        Sea(ALL), Land(&[(330, 170), (560, 130), (790, 290), (900, 480), (850, 640), (770, 560), (690, 420), (560, 330), (430, 350), (280, 420), (150, 470), (210, 330)]),
        Land(&[(330, 640), (470, 570), (620, 610), (690, 700), (590, 800), (460, 800)]), Land(&[(80, 540), (210, 560), (280, 680), (330, 830), (250, 780), (120, 640)]),
        Ford(5, &[(140, 510), (150, 525), (720, 660), (760, 640), (800, 620), (295, 700), (320, 690), (340, 680), (450, 460), (460, 500), (455, 420), (460, 540), (455, 380)]),
        Isle(570, 460, 34, 22), Isle(380, 510, 24, 16), Range(4, true, &[(500, 220), (640, 270), (770, 420)]), Pass(4, &[(570, 245), (710, 350)]), Wood(18, ALL)]),
    scape("Three Gorges", "A great river forces its way between steep mountains.", LUSH, &[
        Range(8, false, &[(200, 330), (400, 300), (600, 330), (820, 360)]), Range(8, false, &[(180, 640), (400, 660), (590, 690), (800, 660)]), Pass(7, &[(300, 315), (510, 315), (710, 345), (290, 650), (500, 675), (700, 675)]),
        Stream(4, &[(0, 480), (180, 500), (320, 440), (450, 520), (600, 470), (740, 530), (1000, 500)]), Ford(6, &[(150, 495), (260, 465), (390, 480), (530, 495), (670, 500), (810, 520)]), Wood(17, ALL)]),
    scape("Mekong", "A delta of many arms. Boats go everywhere, armies from ford to ford.", LUSH, &[
        Sea(&[(300, 1000), (330, 850), (500, 800), (700, 790), (850, 700), (1000, 640), (1000, 1000)]),
        Stream(3, &[(420, 0), (440, 180), (500, 320)]), Stream(2, &[(500, 320), (420, 480), (380, 640), (400, 850)]), Stream(2, &[(500, 320), (540, 480), (560, 640), (580, 820)]), Stream(2, &[(500, 320), (650, 440), (740, 580), (820, 720)]),
        Ford(5, &[(440, 170), (450, 430), (385, 620), (530, 450), (560, 650), (620, 420), (720, 550)]), Wood(22, ALL), Pond(260, 420, 60, 40)]),
    scape("Rift Valley", "Long lakes in a deep valley between two scarps, savanna on either side.", DRY, &[
        Range(4, false, &[(400, 80), (350, 280), (370, 460), (330, 640), (400, 880)]), Range(4, false, &[(600, 80), (610, 300), (640, 480), (600, 660), (620, 900)]),
        Pass(5, &[(370, 200), (365, 390), (345, 560), (365, 760), (605, 200), (625, 390), (620, 570), (610, 780)]), Pond(490, 240, 34, 70), Pond(500, 470, 40, 80), Pond(480, 720, 36, 80),
        Zone(LUSH, &[(420, 150), (570, 150), (590, 500), (560, 850), (420, 850), (410, 500)]), Wood(6, ALL), Lode(&[(495, 350), (490, 595)])]),
    scape("Oases", "Sand as far as the eye reaches. Life gathers around the springs.", DRY, &[
        Pond(500, 500, 44, 30), Pond(300, 420, 26, 18), Pond(690, 410, 28, 18), Pond(410, 690, 26, 20), Pond(600, 700, 24, 18), Pond(500, 260, 26, 18), Pond(210, 560, 22, 16), Pond(800, 560, 22, 16),
        Zone(LUSH, &[(430, 440), (570, 440), (590, 560), (410, 560)]), Zone(LUSH, &[(250, 380), (350, 380), (350, 460), (250, 460)]), Zone(LUSH, &[(640, 370), (740, 370), (740, 450), (640, 450)]), Zone(LUSH, &[(450, 220), (550, 220), (550, 300), (450, 300)]), Zone(LUSH, &[(360, 645), (460, 645), (460, 735), (360, 735)]), Zone(LUSH, &[(555, 660), (645, 660), (645, 740), (555, 740)]),
        Wood(30, &[(430, 440), (570, 440), (590, 560), (410, 560)]), Wood(30, &[(250, 380), (350, 380), (350, 460), (250, 460)]), Wood(30, &[(640, 370), (740, 370), (740, 450), (640, 450)]), Wood(30, &[(360, 645), (460, 645), (460, 735), (360, 735)]), Wood(2, ALL), Lode(&[(400, 560), (610, 560), (500, 390)])]),
    scape("Crimea", "A peninsula in a cold sea, behind a neck of land that a few can hold.", MILD, &[
        Sea(&[(0, 400), (200, 430), (380, 420), (450, 400), (550, 400), (640, 440), (800, 400), (1000, 420), (1000, 1000), (0, 1000)]),
        Land(&[(450, 380), (550, 380), (560, 470), (640, 520), (790, 560), (750, 620), (640, 640), (580, 740), (470, 760), (400, 680), (290, 600), (370, 530), (450, 480)]),
        Range(4, false, &[(430, 700), (520, 690), (610, 640)]), Pass(4, &[(520, 690)]), Ford(5, &[(790, 500), (800, 530), (790, 470), (790, 440)]), Zone(DRY, &[(0, 0), (1000, 0), (1000, 450), (0, 450)]), Stream(1, &[(470, 0), (430, 200), (330, 420)]), Ford(5, &[(440, 160), (410, 270)]), Wood(7, ALL)]),
    scape("Baltic Winter", "A grey sea between snowy shores, with a frozen way around.", SNOW, &[
        Sea(&[(420, 200), (520, 220), (530, 350), (620, 400), (800, 380), (860, 420), (700, 470), (600, 520), (620, 650), (540, 780), (400, 840), (280, 800), (340, 650), (400, 500), (380, 330)]),
        Isle(470, 560, 34, 40), Isle(500, 700, 24, 30), Pond(800, 270, 40, 26), Pond(220, 480, 26, 44), Stream(1, &[(700, 470), (730, 620), (700, 800)]), Ford(5, &[(720, 560), (715, 710)]), Wood(18, ALL)]),
    scape("Taiga", "Endless snowy forest. Clearings are few, and paths are cut with the axe.", SNOW, &[
        Wood(46, ALL), Pass(9, &[(500, 500), (300, 500), (700, 500), (500, 300), (500, 700)]), Pass(4, &[(350, 500), (400, 500), (450, 500), (550, 500), (600, 500), (650, 500), (500, 350), (500, 400), (500, 600), (500, 650)]),
        Stream(2, &[(360, 0), (400, 240), (340, 420), (400, 620), (360, 1000)]), Ford(5, &[(395, 260), (345, 500), (395, 650)]), Lode(&[(500, 500)])]),
    scape("The Andes", "Dry coast in the west, jungle in the east, and between them the roof of a continent.", DRY, &[
        Sea(&[(0, 0), (330, 0), (290, 250), (210, 450), (260, 620), (300, 800), (330, 1000), (0, 1000)]), Zone(LUSH, &[(560, 0), (1000, 0), (1000, 1000), (600, 1000), (560, 700), (600, 450)]),
        Range(9, true, &[(480, 0), (470, 200), (430, 380), (470, 560), (460, 760), (490, 1000)]), Pass(5, &[(470, 190), (430, 360), (465, 540), (460, 730)]), Pond(520, 460, 26, 34),
        Stream(2, &[(560, 330), (690, 400), (820, 380), (1000, 400)]), Ford(4, &[(630, 370), (760, 395)]), Wood(28, &[(600, 0), (1000, 0), (1000, 1000), (620, 1000), (590, 500)]), Wood(5, ALL)]),
    scape("Great Lakes", "Five lakes full of fish, with woods between them.", MILD, &[
        Pond(330, 330, 95, 52), Pond(360, 560, 46, 110), Pond(560, 470, 80, 62), Pond(650, 640, 85, 38), Pond(790, 540, 62, 32), Stream(1, &[(400, 340), (490, 420)]), Stream(1, &[(600, 520), (620, 610)]), Stream(1, &[(700, 620), (760, 560)]), Ford(4, &[(450, 385), (612, 575), (735, 590)]), Wood(18, ALL)]),
    scape("The Steppe", "Grass and sky. Nothing to hide behind; riders rule.", DRY, &[
        Zone(MILD, &[(0, 0), (1000, 0), (1000, 330), (600, 390), (300, 330), (0, 380)]), Stream(1, &[(260, 150), (400, 330), (620, 380), (900, 330)]), Ford(6, &[(330, 240), (470, 345), (610, 378), (760, 355)]), Pond(640, 640, 40, 26), Wood(2, ALL)]),
    scape("Iceland", "Fire under ice: the glacier in the middle leaves only the shore to live on.", SNOW, &[
        Sea(ALL), Land(&[(120, 420), (240, 330), (330, 380), (400, 270), (560, 230), (740, 270), (880, 420), (900, 540), (790, 680), (600, 780), (420, 790), (260, 710), (330, 610), (180, 560)]),
        Zone(MILD, &[(250, 600), (420, 650), (640, 660), (800, 560), (820, 720), (600, 820), (350, 820), (200, 700)]), Range(11, true, &[(430, 470), (560, 500), (690, 490)]), Pass(4, &[(500, 485), (505, 450), (505, 520), (630, 495), (630, 460), (630, 530), (500, 545), (630, 560), (500, 420), (630, 430)]), Pond(640, 370, 24, 16), Wood(5, ALL), Lode(&[(565, 420), (565, 590)])]),
    scape("The Danube", "A wide river winds through woods and fields; every bend has its ford.", MILD, &[
        Stream(3, &[(0, 420), (190, 400), (330, 470), (430, 380), (470, 560), (460, 680), (600, 690), (730, 620), (840, 660), (1000, 600)]), Ford(6, &[(180, 402), (320, 465), (450, 470), (470, 660), (590, 690), (720, 625), (860, 655)]), Stream(1, &[(720, 100), (640, 300), (560, 450), (500, 690)]), Ford(5, &[(670, 230), (600, 380), (530, 550)]), Wood(16, ALL)]),
    scape("Carpathians", "A ring of mountains guards a broad plain. Fight for it, or for the gates.", MILD, &[
        Range(7, true, &[(320, 270), (500, 200), (680, 260), (790, 420), (790, 580), (680, 730), (500, 790), (320, 730), (210, 560), (220, 400), (320, 270)]),
        Pass(6, &[(500, 200), (800, 500), (500, 790), (205, 480), (330, 265), (680, 260), (690, 725), (310, 725)]), Stream(1, &[(420, 300), (460, 500), (420, 700)]), Ford(6, &[(445, 420), (445, 590)]), Wood(14, ALL), Lode(&[(560, 430), (560, 580)])]),
    scape("Silk Road", "Caravans skirt the great desert, mountains to the north and to the south.", DRY, &[
        Range(8, true, &[(190, 290), (400, 200), (600, 190), (820, 290)]), Range(8, true, &[(170, 660), (400, 790), (600, 800), (840, 660)]), Pass(5, &[(300, 245), (510, 195), (710, 240), (280, 720), (500, 795), (720, 730)]),
        Zone(LUSH, &[(270, 330), (740, 330), (760, 370), (250, 370)]), Zone(LUSH, &[(270, 650), (740, 650), (720, 690), (290, 690)]), Pond(360, 370, 24, 14), Pond(620, 365, 24, 14), Pond(400, 660, 24, 14), Pond(640, 650, 22, 14), Wood(5, ALL), Lode(&[(500, 500), (400, 500), (600, 500)])]),
    scape("The Aegean", "Rocky coasts, a gulf between them, and one thin isthmus.", DRY, &[
        Sea(ALL), Land(&[(200, 200), (500, 60), (760, 220), (680, 300), (560, 300), (480, 370), (560, 450), (620, 530), (520, 530), (420, 480), (330, 480), (240, 420), (170, 330)]),
        Land(&[(300, 580), (400, 540), (520, 580), (540, 680), (500, 780), (430, 760), (400, 850), (340, 740), (260, 670)]), Land(&[(470, 510), (520, 520), (500, 600), (460, 580)]), Land(&[(1000, 300), (840, 380), (760, 460), (800, 560), (720, 640), (800, 760), (1000, 800)]),
        Ford(5, &[(760, 300), (780, 330), (800, 360), (820, 380), (560, 660), (590, 660), (620, 655), (650, 650), (690, 645)]), Range(4, false, &[(320, 230), (360, 340), (400, 420)]), Pass(4, &[(340, 285), (380, 390)]), Isle(660, 440, 24, 18), Isle(640, 560, 22, 16), Isle(620, 800, 70, 18), Wood(9, ALL)]),
    scape("The Ganges", "From the snows to the jungle: a holy river and its rich plain.", LUSH, &[
        Zone(SNOW, &[(0, 0), (1000, 0), (1000, 400), (800, 370), (560, 230), (380, 180), (0, 380)]), Range(9, true, &[(250, 280), (440, 170), (620, 210), (770, 310), (920, 420)]), Pass(5, &[(350, 220), (530, 190), (700, 260), (840, 365)]),
        Stream(3, &[(330, 330), (400, 450), (560, 520), (700, 610), (780, 780)]), Stream(1, &[(560, 260), (590, 400), (620, 550)]), Stream(1, &[(230, 500), (400, 600), (620, 570)]), Ford(4, &[(365, 390), (480, 485), (650, 575), (740, 700), (580, 370), (320, 555), (500, 590)]), Wood(16, ALL)]),
    scape("Yucatan", "Flat jungle dotted with sunken wells.", LUSH, &[
        Sea(&[(0, 0), (1000, 0), (1000, 270), (760, 230), (500, 200), (300, 260), (200, 420), (0, 480)]), Wood(33, ALL), Pass(6, &[(500, 480), (380, 420), (620, 420), (400, 620), (620, 620), (500, 750)]),
        Pond(450, 380, 18, 13), Pond(560, 560, 20, 14), Pond(330, 520, 18, 13), Pond(690, 500, 18, 13), Pond(480, 660, 18, 13), Pond(620, 330, 16, 12), Pond(370, 700, 16, 12), Pond(740, 640, 18, 13), Pond(560, 820, 16, 12), Lode(&[(500, 480)])]),
    scape("Black Forest", "Old dark woods with a few glades. Cut a way, or guard the one there is.", MILD, &[
        Wood(49, ALL), Pass(8, &[(500, 500)]), Pass(4, &[(500, 440), (500, 380), (500, 320), (500, 560), (500, 620), (500, 680), (440, 500), (380, 500), (320, 500), (560, 500), (620, 500), (680, 500)]), Pond(600, 600, 30, 20), Pond(400, 390, 28, 18), Range(3, false, &[(620, 300), (690, 390)]), Range(3, false, &[(310, 610), (380, 700)]), Lode(&[(500, 500)])]),
    scape("Archipelago", "A home island each and deep water all around it. Whoever wants to fight needs ships, and small islands hold more gold.", LUSH, &[]),
    scape("Treasure Island", "Deep water around every home. One great island in the middle holds the gold, and nobody can walk there.", LUSH, &[]),
];

impl MapKind {
    pub fn scape(self) -> &'static Scape { &SCAPES[self as usize] }
    pub fn name(self) -> &'static str { self.scape().name }
    pub fn about(self) -> &'static str { self.scape().about }
    /// Whether deep water lies between all towns, so that only ships bring anybody across.
    pub fn isles(self) -> bool { matches!(self, Archipelago | Treasure) }
}

/// Lays out the classics around the towns, given by their middle tiles; None for every other map. Returns what `paint` does.
pub(crate) fn classic(m: &mut Map, kind: MapKind, towns: &[P], seed: u64) -> Option<(Vec<i32>, Vec<P>)> {
    if !matches!(kind, Arabia | Arena | Islands | GoldRush | Hideout | Acropolis | Archipelago | Treasure) { return None }
    let (n, c) = (m.n, m.n / 2);
    let (mut high, mut lodes) = (vec![0; m.terrain.len()], vec![]);
    m.climate.fill(kind.scape().climate);
    let apart = |a: P, b: P| isqrt(((a.0 - b.0).pow(2) + (a.1 - b.1).pow(2)) as i64);
    // Islands leave a strait between neighbours.
    let gap = (1..towns.len()).map(|i| apart(towns[0], towns[i])).min().unwrap_or(n);
    let shore = (n * 27 / 100).min(gap / 2 - 3);
    let turn = (seed % 32) as i32;
    // Islands nobody lives on, and how far they reach: one in the middle, and one between every two neighbours.
    let mut spare: Vec<(P, i32)> = vec![((c, c), if kind == Treasure { n * 14 / 100 } else { n * 8 / 100 })];
    if kind == Archipelago { for (i, &a) in towns.iter().enumerate() {
        let b = towns[(i + 1) % towns.len()];
        // Across from the middle where only two share the sea.
        let (x, y) = if towns.len() > 2 { ((a.0 + b.0) / 2 - c, (a.1 + b.1) / 2 - c) } else { (c - a.1, a.0 - c) };
        let (far, to) = (apart((0, 0), (x, y)).max(1), if towns.len() > 4 { n * 20 / 100 } else { n * 30 / 100 });
        spare.push(((c + x * to / far, c + y * to / far), n * 7 / 100));
    } }
    for t in 0..m.terrain.len() {
        let (x, y) = m.xy(t);
        let fray = (noise(seed ^ 1, x, y, 11) - 512) * 8 / 1024;
        let (home, d) = towns.iter().map(|&h| (h, apart(h, (x, y)))).min_by_key(|h| h.1).unwrap();
        let mid = apart((c, c), (x, y));
        let grown = noise(seed ^ 5, x, y, 9) * 2 / 3 + noise(seed ^ 6, x, y, 4) / 3;
        match kind {
            Arabia => if noise(seed ^ 8, x, y, 24) > 640 { m.climate[t] = MILD },
            // Woods behind the walls, open ground between the towns.
            Arena => if mid > n * 44 / 100 && d > 22 && grown < 620 { m.put(x, y, R_TREE); },
            Islands => {
                let bar = towns.iter().map(|&h| beside(&[h, (c, c)], x, y)).min().unwrap() <= 2 || towns.len() > 2 && (0..towns.len()).any(|i| beside(&[towns[i], towns[(i + 1) % towns.len()]], x, y) <= 2);
                let edge = (shore - d).max(n / 9 - mid) + fray / 2;
                m.terrain[t] = if edge > 0 { if edge <= 1 { SAND } else { m.terrain[t].min(DIRT) } } else if bar { SHALLOW } else { WATER };
                if edge > 2 && d > 11 && grown < 400 { m.put(x, y, R_TREE); }
            }
            Archipelago | Treasure => {
                // How far a place lies inside each island; between two of them there is always a strait.
                let mut depth: Vec<i32> = towns.iter().map(|&h| n * 25 / 100 - apart(h, (x, y))).chain(spare.iter().map(|&(s, r)| r - apart(s, (x, y)))).collect();
                depth.sort_unstable_by(|a, b| b.cmp(a));
                let edge = (depth[0] + fray / 2).min((depth[0] - depth[1]) / 2 - 3);
                m.terrain[t] = if edge > 0 { if edge <= 1 { SAND } else { m.terrain[t].min(DIRT) } } else { WATER };
                if edge > 2 && d > 11 && grown < 420 { m.put(x, y, R_TREE); }
            }
            GoldRush => {
                high[t] = ((n * 17 / 100 - mid) * 4).clamp(0, 24);
                if mid + fray < n * 15 / 100 { m.climate[t] = DRY }
            }
            Hideout => {
                // The ways in turn with the town, so that all of them lie alike towards the middle and the enemy.
                let (dx, dy, hx, hy) = (x - home.0, y - home.1, home.0 - c, home.1 - c);
                let far = apart((0, 0), (hx, hy)).max(1);
                let (dx, dy) = ((dx * hx + dy * hy) / far, (dy * hx - dx * hy) / far);
                let way = [0, 11, 21].iter().map(|k| (cos32(turn + k), sin32(turn + k))).any(|(a, b)| dx * a + dy * b > 0 && (dx * b - dy * a).abs() < 3 * 1024);
                if (17..22).contains(&(d + fray / 2)) && !way { m.put(x, y, R_TREE); }
            }
            _ => high[t] = ((19 - d) * 4).clamp(0, 24),
        }
    }
    match kind {
        GoldRush => lodes = vec![(c, c); towns.len() * 3],
        Islands => lodes = vec![(c, c); towns.len()],
        Treasure => lodes = vec![(c, c); towns.len() * 2],
        Archipelago => lodes = spare.iter().map(|s| s.0).collect(),
        _ => {}
    }
    Some((high, lodes))
}

/// Smooth noise, 0 to 1023, whose knots lie `step` apart.
pub(crate) fn noise(seed: u64, x: i32, y: i32, step: i32) -> i32 {
    let knot = |a: i32, b: i32| (Rng::new(seed ^ (a as u32 as u64) << 32 ^ (b as u32 as u64).wrapping_mul(0x9E37_79B1)).next() >> 22) as i32;
    let ease = |v: i32| { let t = v.rem_euclid(step) * 1024 / step; t * t / 1024 * (3072 - 2 * t) / 1024 };
    let (a, b, u, v) = (x.div_euclid(step), y.div_euclid(step), ease(x), ease(y));
    let row = |b: i32| knot(a, b) * (1024 - u) / 1024 + knot(a + 1, b) * u / 1024;
    row(b) * (1024 - v) / 1024 + row(b + 1) * v / 1024
}
/// Even-odd rule.
fn inside(p: &[P], x: i32, y: i32) -> bool {
    (0..p.len()).filter(|&i| {
        let ((ax, ay), (bx, by)) = (p[i], p[(i + 1) % p.len()]);
        (ay > y) != (by > y) && x < (bx - ax) * (y - ay) / (by - ay) + ax
    }).count() % 2 == 1
}
/// How far a place is from a line through these points.
fn beside(p: &[P], x: i32, y: i32) -> i32 {
    p.windows(2).map(|w| {
        let ((ax, ay), (bx, by)) = (w[0], w[1]);
        let (dx, dy) = (bx - ax, by - ay);
        let t = (((x - ax) * dx + (y - ay) * dy) as i64 * 1024 / ((dx * dx + dy * dy).max(1) as i64)).clamp(0, 1024) as i32;
        isqrt(((x - ax - dx * t / 1024).pow(2) + (y - ay - dy * t / 1024).pow(2)) as i64)
    }).min().unwrap_or(9999)
}

/// Draws the land: terrain, climate, mountains (`R_ROCK`) and woods. Returns how high the mountains stand and the lodes.
pub(crate) fn paint(m: &mut Map, kind: MapKind, seed: u64) -> (Vec<i32>, Vec<P>) {
    let (land, n) = (kind.scape(), m.n);
    // One tile is 707 / n long on the drawing.
    let long = |tiles: i32| tiles * 707 / n * (100 + n) / 200;
    let mut high = vec![0; m.terrain.len()];
    m.climate.fill(land.climate);
    for t in 0..m.terrain.len() {
        let (tx, ty) = m.xy(t);
        let (u, v) = ((tx * 2 + 1) * 500 / n, (ty * 2 + 1) * 500 / n);
        // Coasts and courses fray, the more so in large bays.
        let fray = |k: u64| (noise(seed ^ k, u, v, 130) - 512) * 46 / 1024 + (noise(seed ^ k ^ 77, u, v, 36) - 512) * 22 / 1024;
        let (straight_x, straight_y) = ((u - v + 1000) / 2, (u + v) / 2);
        let (x, y) = (straight_x + fray(1), straight_y + fray(2));
        let near = |p: &[P], x: i32, y: i32| p.iter().map(|p| isqrt(((p.0 - x).pow(2) + (p.1 - y).pow(2)) as i64)).min().unwrap_or(9999);
        let round = |cx: i32, cy: i32, rx: i32, ry: i32| ((x - cx) as i64 * ry as i64).pow(2) + ((y - cy) as i64 * rx as i64).pow(2) <= (rx as i64 * ry as i64).pow(2);
        let mut wood = 0;
        for s in land.shapes {
            match *s {
                Sea(p) => if inside(p, x, y) { m.terrain[t] = WATER },
                Pond(a, b, c, d) => if round(a, b, c, d) { m.terrain[t] = WATER },
                Land(p) => if inside(p, x, y) && m.terrain[t] >= WATER { m.terrain[t] = GRASS },
                Isle(a, b, c, d) => if round(a, b, c, d) && m.terrain[t] >= WATER { m.terrain[t] = GRASS },
                Stream(w, p) => if beside(p, x, y) <= long(w) + 353 / n { m.terrain[t] = WATER },
                Ford(r, p) => if m.terrain[t] == WATER && near(p, x, y) <= long(r) { m.terrain[t] = SHALLOW },
                Range(w, white, p) => {
                    let (d, w) = (beside(p, x, y), long(w));
                    if d < w && m.terrain[t] < WATER {
                        high[t] = high[t].max((w - d) * 15 / w);
                        if d < w * 6 / 10 { m.res[t] = R_ROCK }
                        if white && d < w * 8 / 10 { m.climate[t] = SNOW }
                    }
                }
                Pass(r, p) => { let d = near(p, x, y); if d <= long(r) { m.res[t] = R_NONE; high[t] = high[t] * 45 / 100; wood = 0 } }
                Zone(c, p) => if inside(p, x, y) { m.climate[t] = c },
                Wood(share, p) => if m.res[t] == R_NONE && inside(p, x, y) { wood = wood.max(share) },
                Lode(_) => {}
            }
        }
        if m.terrain[t] >= WATER { m.res[t] = R_NONE; high[t] = 0 }
        // Woods stand together, with clearings between them.
        let grown = noise(seed ^ 5, tx, ty, 9) * 2 / 3 + noise(seed ^ 6, tx, ty, 4) / 3;
        if wood > 0 && grown < 330 + wood * 4 && grown * 10 < 3300 + wood * 40 && noise(seed ^ 7, tx, ty, 14) < wood * 14 { m.put(tx, ty, R_TREE); }
    }
    // Beaches, but for snowy shores.
    let wet: Vec<bool> = m.terrain.iter().map(|&t| t == WATER).collect();
    for t in 0..m.terrain.len() {
        let (x, y) = m.xy(t);
        if m.terrain[t] < WATER && m.climate[t] != SNOW && (-1..=1).any(|b| (-1..=1).any(|a| m.inside(x + a, y + b) && wet[m.idx(x + a, y + b)])) { m.terrain[t] = SAND }
    }
    let lodes = land.shapes.iter().filter_map(|s| if let Lode(p) = s { Some(*p) } else { None }).flatten().map(|&(x, y)| ((x + y - 500) * n / 1000, (y - x + 500) * n / 1000)).collect();
    (high, lodes)
}

/// Finds a place for everybody: on open ground, as far from each other as the land allows, neighbours next to each other in
/// the order given. Returns the corner tile of each town center.
pub(crate) fn settle(m: &Map, players: usize, rng: &mut Rng) -> Vec<P> {
    let n = m.n;
    // How many tiles of a square are fit to build on, from sums over the whole map.
    let w = n as usize + 1;
    let mut sum = vec![0; w * w];
    for y in 0..n as usize { for x in 0..n as usize {
        let t = y * n as usize + x;
        let good = (m.terrain[t] < WATER && m.res[t] != R_ROCK) as i32;
        sum[(y + 1) * w + x + 1] = good + sum[y * w + x + 1] + sum[(y + 1) * w + x] - sum[y * w + x];
    } }
    let free = |x: i32, y: i32, r: i32| {
        let (x0, y0, x1, y1) = ((x - r).max(0) as usize, (y - r).max(0) as usize, (x + r + 1).min(n) as usize, (y + r + 1).min(n) as usize);
        (sum[y1 * w + x1] - sum[y0 * w + x1] - sum[y1 * w + x0] + sum[y0 * w + x0]) * 100 / ((x1 - x0) * (y1 - y0)) as i32
    };
    let apart = |a: P, b: P| (a.0 - b.0).pow(2) + (a.1 - b.1).pow(2);
    let mut best: (i64, Vec<P>) = (-1, vec![]);
    for need in [90, 80, 70, 58, 45, 0] {
        let spots: Vec<P> = (13..n - 13).step_by(2).flat_map(|y| (13..n - 13).step_by(2).map(move |x| (x, y))).filter(|&(x, y)| free(x, y, 11) >= need && free(x, y, 5) >= need.min(96) + 5).collect();
        if spots.len() < players { continue }
        for _ in 0..24 {
            let mut at = vec![spots[rng.below(spots.len() as i32) as usize]];
            while at.len() < players { at.push(*spots.iter().max_by_key(|&&s| at.iter().map(|&a| apart(a, s)).min()).unwrap()) }
            // Each moves to where it has more room, until nobody gains.
            for _ in 0..3 { for i in 0..players {
                let room = |s: P| (0..players).filter(|&j| j != i).map(|j| apart(at[j], s)).min().unwrap_or(0);
                let to = *spots.iter().max_by_key(|&&s| room(s)).unwrap();
                if room(to) > room(at[i]) { at[i] = to }
            } }
            let gap = |i: usize| (0..players).filter(|&j| j != i).map(|j| apart(at[i], at[j])).min().unwrap_or(0) as i64;
            // The nearest pair counts most, so that nobody is cramped while others have room.
            let score = (0..players).map(gap).min().unwrap_or(0) * 4 + (0..players).map(gap).sum::<i64>() / players as i64;
            if score > best.0 { best = (score, at) }
        }
        // Enough room for a town each; otherwise worse ground is better than close neighbours.
        if best.0 >= 5 * 30 * 30 { break }
    }
    let mut at = best.1;
    let mid = (at.iter().map(|a| a.0).sum::<i32>() / players.max(1) as i32, at.iter().map(|a| a.1).sum::<i32>() / players.max(1) as i32);
    let angle = |p: P| (0..32).max_by_key(|&k| cos32(k) * (p.0 - mid.0) + sin32(k) * (p.1 - mid.1)).unwrap_or(0);
    at.sort_by_key(|&p| (angle(p), p));
    // Somebody else begins each time, so that no seat always gets the same place.
    if players > 0 { at.rotate_left(rng.below(players as i32) as usize) }
    at.into_iter().map(|p| (p.0 - 2, p.1 - 2)).collect()
}

/// Cuts a ford or a pass wherever somebody could not walk to the first player, along the way that needs the least of it.
pub(crate) fn join(m: &mut Map, starts: &[P], high: &mut [i32]) {
    for s in &starts[1..] {
        let (from, to) = (m.idx(starts[0].0 + 2, starts[0].1 + 2), m.idx(s.0 + 2, s.1 + 2));
        let hard = |m: &Map, t: usize| m.terrain[t] == WATER || m.res[t] == R_ROCK;
        let (mut cost, mut back) = (vec![i32::MAX; m.terrain.len()], vec![usize::MAX; m.terrain.len()]);
        let mut open = std::collections::BinaryHeap::from([(std::cmp::Reverse(0), from)]);
        cost[from] = 0;
        while let Some((std::cmp::Reverse(c), t)) = open.pop() {
            if t == to { break }
            if c > cost[t] { continue }
            let (x, y) = m.xy(t);
            for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if !m.inside(x + a, y + b) { continue }
                let u = m.idx(x + a, y + b);
                let c = c + if hard(m, u) { 40 } else { 1 };
                if c < cost[u] { (cost[u], back[u]) = (c, t); open.push((std::cmp::Reverse(c), u)) }
            }
        }
        let mut t = to;
        while t != from && t != usize::MAX {
            if hard(m, t) {
                let (x, y) = m.xy(t);
                for (a, b) in (-2..=2).flat_map(|b| (-2..=2).map(move |a| (a, b))) {
                    if !m.inside(x + a, y + b) { continue }
                    let u = m.idx(x + a, y + b);
                    if m.terrain[u] == WATER { m.terrain[u] = SHALLOW; m.res[u] = R_NONE }
                    if m.res[u] == R_ROCK { m.res[u] = R_NONE; high[u] = high[u] * 45 / 100 }
                }
            }
            t = back[t];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cliff_has_a_high_and_a_low_side_and_stops_people_only() {
        let (mut total, mut ends) = (0, 0);
        for seed in 0..6 {
            let (m, starts) = generate(Arabia, Size::Standard, 2, seed);
            let seen = walkable(&m, starts[0]);
            for t in (0..m.res.len()).filter(|&t| m.res[t] == R_CLIFF) {
                assert!(!m.open(t, 0));
                total += 1;
                // Both sides can be reached: somewhere near it there is open ground far above and far below.
                let (x, y) = m.xy(t);
                let near = (-3..=3).flat_map(|b| (-3..=3).map(move |a| (x + a, y + b))).filter(|&(a, b)| m.inside(a, b) && seen[m.idx(a, b)]).map(|(a, b)| m.high(m.idx(a, b)));
                let (low, high) = near.fold((99, 0), |(l, h), v| (l.min(v), h.max(v)));
                ends += (high - low >= 12) as i32;
            }
        }
        assert!(total > 100 && ends * 10 > total * 8, "{ends} of {total}");
    }

    #[test]
    fn everybody_can_live_and_be_reached_on_every_map() {
        for kind in MAP_KINDS { for (players, size) in [(2, Size::Small), (2, Size::Standard), (4, Size::Standard), (6, Size::Large), (8, Size::Small), (8, Size::Huge)] { for seed in 0..3 {
            let (m, starts) = generate(kind, size, players, seed);
            let what = format!("{kind:?} {size:?} {players} {seed}");
            assert_eq!((starts.len(), m.n), (players, size.tiles(players)), "{what}");
            let (seen, sea) = (walkable(&m, starts[0]), chart(&m));
            for s in &starts {
                // Where nobody can walk, every home has a shore on the same sea, and it is nobody else's home.
                if kind.isles() {
                    let coast = |l: i16| (0..sea.len()).filter(|&t| sea[t] == l && { let (x, _) = m.xy(t); x > 0 && x < m.n - 1 && (sea[t - 1] == sea[0] || sea[t + 1] == sea[0]) }).count();
                    assert!(sea[0] < 0 && coast(sea[m.idx(s.0, s.1)]) > 10 && starts.iter().all(|o| o == s || sea[m.idx(o.0, o.1)] != sea[m.idx(s.0, s.1)]), "{what}: no island");
                } else { assert!(seen[m.idx(s.0, s.1)], "{what}: cut off") }
                for o in starts.iter().filter(|o| *o != s) { assert!((o.0 - s.0).pow(2) + (o.1 - s.1).pow(2) >= 20 * 20, "{what}: cramped") }
                let near = |r: u8| (0..m.res.len()).filter(|&t| { let (x, y) = m.xy(t); m.res[t] == r && (x - s.0 - 2).abs() < 26 && (y - s.1 - 2).abs() < 26 }).count();
                assert!(near(R_TREE) >= 60 && near(R_GOLD) >= 7 && near(R_STONE) >= 5 && near(R_BERRY) >= 6, "{what}: {} trees, {} gold, {} stone, {} berries", near(R_TREE), near(R_GOLD), near(R_STONE), near(R_BERRY));
            }
        } } }
    }
}
