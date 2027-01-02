//! Every piece of art in the game but the buildings, which `art/kit` makes: what to ask Codex for, and how to cut the answer up.

pub enum Cut {
    /// Several different subjects in a grid, each scaled to its own width in px.
    Items { cols: usize, rows: usize, names: Vec<(String, u32)> },
    /// Ground texture, made seamless and written as its own file.
    Texture,
    /// One picture per name in art/raw/<sheet>/, already at atlas size on a common canvas with the ground point at (x, y).
    Renders { names: Vec<String>, at: (u32, u32) },
}

pub struct Art {
    pub name: String,
    pub prompt: String,
    pub cut: Cut,
}

const STYLE: &str = "Isometric real-time-strategy game asset, pre-rendered 3D look like classic medieval RTS games, camera 30 degrees above horizon, sunlight from upper left, crisp realistic materials, rich earthy palette, original design. Genuinely transparent background, no ground, no cast shadow, no glow, no text, no grid lines, no borders. All player-colour cloth is pure flat magenta (#FF00FF); no magenta, purple or pink anywhere else.";

/// For nature and small things. Asks for a render of old, used things with one clear light, because the
/// general style gives evenly lit, spotless ones that look pasted on.
const REAL: &str = "Sprites for a realistic historical strategy game, as if pre-rendered from detailed 3D models with a ray tracer: physically plausible materials, NOT an illustration, NOT concept art, no outlines, no ink lines. Orthographic isometric camera, 30 degrees above the horizon. One warm sun from the upper left: surfaces facing left are softly sunlit, surfaces facing right are in clear cool shade at about half the brightness, dark soft occlusion in every recess. Restrained natural low-saturation colours; low contrast inside each surface, clear contrast between lit and shaded sides. Genuinely transparent background, no ground plane, no cast shadow on the ground, no glow, no text, no grid lines, no borders.";

fn items(name: &str, cols: usize, rows: usize, intro: &str, list: &[(&str, u32, &str)]) -> Art {
    let desc: Vec<String> = list.iter().enumerate().map(|(i, (_, _, d))| format!("row {} column {}: {}", i / cols + 1, i % cols + 1, d)).collect();
    Art {
        name: name.into(),
        prompt: format!("{STYLE} Asset sheet, {}, strict grid of exactly {cols} columns and {rows} rows with {} separate objects, each centred in its cell with wide clear empty space around it, never touching neighbours or image edges. {intro} {}.", if cols == rows { "square 1024x1024" } else { "landscape 1536x1024" }, list.len(), desc.join("; ")),
        cut: Cut::Items { cols, rows, names: list.iter().map(|(n, w, _)| (n.to_string(), *w)).collect() },
    }
}

/// A painting for every technology, but for the steps in a unit's line: those show the unit (a painting without a name was made before its unit had a look). A new technology gets a sheet of its own at the end.
const TECHS: &[&[(&str, &str)]] = &[
    &[
        ("Feudal Age", "round wooden shield with an iron boss and iron rim, one spear behind it"), ("Castle Age", "steel heater shield with a grey stone castle tower on a dark blue field"), ("Imperial Age", "large ornate golden shield crowned with a jewelled golden crown, red velvet field"),
        ("Wheelbarrow", "wooden wheelbarrow heaped with grain"), ("Hand Cart", "two-wheeled wooden hand cart with long shafts, loaded high with sacks and baskets"), ("Loom", "wooden weaving shuttle lying across a thick spool of cream wool thread"),
        ("Village Watch", "farmer's pitchfork crossed with a wooden club"), ("Town Watch", "lit iron lantern hanging from a short wooden post"), ("Town Patrol", "watchman's curved signal horn with brass bands and a leather strap"),
        ("Double-Bit Axe", "felling axe with two broad steel blades, one to each side"), ("Bow Saw", "bow saw with a curved wooden frame and a thin toothed blade"), ("Two-Man Saw", "very long broad toothed saw with an upright handle at each end, cutting into a thick log"),
        ("Horse Collar", "padded brown leather horse collar with brass fittings"), ("Heavy Plow", "heavy wooden plough with a big iron share and one wheel"), ("Crop Rotation", "round wicker basket holding wheat ears, turnips and green bean pods"),
        ("Gold Mining", "pickaxe leaning on a heap of glittering gold ore"), ("Gold Shaft Mining", "wooden bucket full of gold nuggets hanging by a rope from a timber windlass"), ("Deep Mining", "timber-framed dark mine entrance in rock with a ladder going down"),
        ("Stone Mining", "iron sledgehammer and two iron wedges on a rough grey stone block"), ("Stone Shaft Mining", "timber tripod hoist lifting a squared grey stone block on a rope"), ("Mine Drainage", "wooden hand pump with an iron lever pouring clear water into a tub"),
        ("Builders' Guild", "carpenter's hammer crossed with a wood chisel over a wooden folding square"), ("Masonry", "mason's trowel lying on a cut stone block with mortar"), ("Architecture", "pointed stone arch held by a wooden centring frame"),
    ],
    &[
        ("Forging", "glowing red sword blade lying on an anvil"), ("Iron Casting", "clay crucible held in tongs, pouring bright molten iron"), ("Blast Furnace", "tall brick furnace with fire roaring in its mouth"),
        ("Fletching", "three grey goose feathers tied beside one fletched arrow"), ("Bodkin Arrow", "large narrow square steel bodkin arrowhead on a shaft, close up"), ("Bracer", "laced brown leather archer's arm guard"),
        ("Scale Mail", "sleeveless body armour of overlapping iron scales"), ("Chain Mail", "long-sleeved shirt of iron chain mail"), ("Plate Mail", "polished steel breastplate with shoulder plates"),
        ("Scale Barding", "horse head and neck facing left covered in iron scale armour"), ("Chain Barding", "horse head and neck facing right covered in a hood of chain mail"), ("Plate Barding", "polished steel plate armour for a horse's head with a short spike on the brow, facing left"),
        ("Padded Armour", "quilted cream linen jacket with vertical stitching"), ("Leather Armour", "brown boiled leather cuirass with straps and buckles"), ("Ring Armour", "dark leather vest covered with rows of large sewn-on iron rings"),
        ("Foraging Parties", "open sack spilling bread, apples and a ham"), ("Arson", "burning wooden torch held diagonally, big bright orange flame"), ("Gambesons", "thick quilted dark red padded coat with a high collar, diamond stitching"),
        ("Squires", "one brown leather boot in mid stride with a small puff of dust behind the heel"), ("Archery Butts", "round straw archery target with red and white rings and two arrows in it"), ("Marksmanship", "one arrow split down the middle by another arrow in the golden centre of a target"),
        ("Thumb Ring", "thick carved bone archer's thumb ring on a coil of bowstring"), ("Parthian Tactics", "short strongly curved horn composite bow lying across a horse saddle"), ("Bloodlines", "head of a mare with the head of her foal beside her, both brown"),
    ],
    &[
        ("Husbandry", "iron horseshoe with nail holes, open end up, two nails beside it"), ("Chemistry", "round glass flask of bubbling yellow liquid over a small flame on an iron tripod"), ("Ballistics", "bronze quadrant with a plumb line and a curved scale"),
        ("Guard Tower", "square stone tower with a wooden gallery on top"), ("Keep", "massive round stone keep with battlements and four corner turrets"), ("Bombard Towers", "round stone tower with a dark iron cannon barrel sticking out of its top"),
        ("Heated Shot", "three iron cannonballs glowing red hot in an iron basket of embers"), ("Murder Holes", "stone battlement seen from below with boiling oil pouring from a hole in it"), ("Arrowslits", "piece of stone wall with one tall cross-shaped arrow slit and an arrow coming out"),
        ("Fortified Wall", "thick section of crenellated stone wall with iron bands"), ("Siege Engineers", "pair of brass dividers on a parchment drawing of a catapult"), ("Land Survey", "wooden measuring staff with coloured bands and a coiled measuring rope"),
        ("Geometry", "wooden cone, cube and ball with a brass set square"), ("Double-Entry Books", "open account book with two ruled columns of ink strokes and a quill, no readable text"), ("Hoardings", "round stone tower top wrapped in a covered wooden fighting gallery"),
        ("Conscription", "military side drum with rope lacing and two crossed drumsticks on top"), ("Sappers", "crossed iron spade and mattock in front of crumbling stones"), ("Spies", "hooded figure from the chest up, face in deep shade, finger raised to the lips"),
        ("Arrow Loops", "wooden shutter with a narrow slit and a crossbow aiming through it"), ("Plumb and Level", "brass plumb bob hanging on a cord from a wooden A-shaped level"), ("Caravan", "covered four-wheeled trade wagon with a cream linen cover, side view"),
        ("Coinage", "iron coin die and hammer with freshly struck silver coins"), ("Banking", "iron-bound strongbox with open lid, full of gold coins"), ("Guilds", "merchant's balance scales with a gold coin on one pan and a brass weight on the other"),
    ],
    &[
        ("Merchant Quarter", "market stall with a striped green and cream awning and baskets of goods"), ("Baggage Train", "pack mule facing left loaded with chests and rolled bundles"), ("Gillnet", "long fishing net with cork floats hanging between two poles, a silver fish caught in it"),
        ("Fishing Lines", "wooden fishing rod reel of cord with a large iron hook and a small fish"), ("Careening", "ship's hull lying on its side, scraped clean, with a tar bucket and brush"), ("", "bronze ram prow of an oared war galley with a painted eye, facing left"),
        ("", "small model of a great three-masted galleon under full cream sails"), ("", "bronze dragon head nozzle breathing a long jet of fire"), ("", "three big iron-hooped powder barrels with one burning fuse"),
        ("Fighting Tops", "crow's nest on a mast with a crossbow resting on its rim"), ("Clinker Construction", "small wooden rowing boat with overlapping planks"), ("Carvel Hull", "smooth planked ship's hull on building props, seen from the bow"),
        ("Dry Dock", "iron ship's anchor with a wooden stock and a piece of rope"), ("Shipwright", "wooden ship's wheel crossed with an adze"), ("Siphons", "bronze hand siphon pump with a long nozzle and small flame at the tip"),
        ("Incendiaries", "round clay fire pot wrapped in burning rags"), ("Domestication", "one cow head and one sheep head side by side"), ("Pastoralism", "shepherd's crook with a bronze bell tied to it"),
        ("Transhumance", "two sheep walking up a small green hill"), ("Butchers", "broad steel meat cleaver in a wooden block with a cut of meat"), ("Selective Breeding", "proud big bull facing left with a blue ribbon rosette at its neck"),
        ("Tanning", "stretched cow hide laced in a wooden frame"), ("Stud Farms", "rearing black stallion"), ("Heresy", "broken bronze bell with a wide crack"),
    ],
    &[
        ("Sanctity", "white linen stole folded around a burning beeswax candle"), ("Fervor", "pilgrim's sandals and a wooden walking staff with a gourd"), ("Open-Air Sermons", "bronze bell hanging in a small wooden frame"),
        ("Redemption", "open raised hand with soft golden rays around it, linen cuff"), ("Atonement", "two hands pressed together in prayer, wooden beads around them"), ("Herbal Medicine", "stone mortar with pestle and a bunch of fresh green herbs"),
        ("Devotion", "closed thick leather book with golden clasps and a red ribbon"), ("Faith", "golden chalice shining with soft light"), ("Illumination", "open illuminated book with gilded ornaments and a quill, no readable text"),
        ("Theocracy", "golden bishop's staff with a curled head behind a tall white and gold mitre"), ("Interpreters", "two speech scrolls, one cream and one blue, curling out of two facing masks"), ("Exchange of Scholars", "three stacked books tied with a cord and a scroll on top"),
        ("Shared Ground", "two clasped hands in armour gauntlets, one steel, one bronze"), ("One Realm", "golden orb with a jewelled band resting on a folded blue cloak"), ("War Council", "round wooden table with a map, a dagger stuck in it and small wooden figures"),
        ("Sunday Practice", "tall yew longbow with a row of arrows stuck upright in turf"), ("Couched Lances", "two striped red and white tournament lances crossed"), ("Theme Levies", "round teal shield with a golden sunburst in front of two spears"),
        ("Remounts", "two saddled steppe ponies' heads side by side with rope bridles"), ("Shield Wall", "three overlapping round painted wooden shields, red, yellow and black"), ("Furusiyya", "curved scimitar with a golden hilt crossed with a slender lance"),
        ("Bizen Blades", "curved Japanese sword with a visible wave pattern on the blade, resting on a wooden stand"), ("Gunpowder Works", "grey powder kegs and paper fire rockets tied in a bundle"), ("Home Guard", "iron-banded oak door with a round shield hung on it"),
    ],
    &[
        ("Border Forts", "small square timber fort on a low earth mound"), ("Letters of Marque", "rolled sea letter with a red wax seal and a cutlass behind it"), ("Trading Posts", "wooden warehouse hut on stilts with bales and barrels"),
        ("Bills of Exchange", "folded paper bill with two hanging wax seals beside three gold coins"), ("Pay of the Cantons", "fat leather purse spilling silver coins beside a halberd head"), ("Hill Clans", "round studded leather targe shield with a dirk behind it"),
        ("Zasechnaya Line", "row of sharpened log stakes with felled pine trees in front"), ("Pospolite Call", "curved sabre with a white feathered wing behind it"), ("Border Riders", "round wicker shield and a light javelin with a horsetail"),
        ("Wagon Fort", "armoured wooden war wagon with plank walls and loopholes"), ("Great Bombard", "huge thick bronze cannon barrel with ornate bands, muzzle to the left"), ("Royal Road", "milestone beside a straight paved road piece with a courier's satchel"),
        ("Mountain Towers", "slender tall stone tower on a rocky crag"), ("Desert Raids", "camel head facing left with a red tasselled bridle and a full loot bag"), ("Salt and Gold", "stacked white salt slabs beside a small heap of gold dust"),
        ("Rock Churches", "church cut out of red rock, standing in a square pit"), ("Monsoon Winds", "billowing cream triangular sail with a swirl of wind and cloud"), ("Last Charge", "broken lance and a dented steel helmet with a saffron scarf"),
        ("Naval Guilds", "carved golden bird figurehead of a ship"), ("Water Works", "stone water gate with a channel of clear water and green rice shoots"), ("Night Ambush", "crescent moon behind two bamboo spears and dark leaves"),
        ("Beacon Chain", "stone beacon tower with a great smoking fire on top"), ("Flower Wars", "wooden club edged with obsidian blades with a garland of orange flowers"), ("Terraces", "green hillside cut into stepped stone terraces with maize"),
    ],
    &[
        ("Yeomen", "green hooded cap with a feather and a horn hunting bugle"), ("Tournaments", "closed steel jousting helmet with a blue and gold crest"), ("Sea Fire", "bronze pot on a boat's rail pouring burning liquid onto blue waves"),
        ("Relay Riders", "round metal messenger's pass on a cord with a riding whip"), ("Jarls", "iron helmet with eye guards and a broad bearded axe"), ("House of Wisdom", "brass astrolabe with finely engraved rings"),
        ("Castle Towns", "white Japanese castle tower with curved dark roofs on a stone base"), ("Long Walls", "stone wall with watchtowers winding over two green hills"), ("Ironclad Engines", "battering ram head of black iron under an iron-plated roof"),
        ("Toledo Steel", "slender straight sword with an ornate golden hilt, blade gleaming"), ("School of Pilots", "round magnetic compass in a wooden box with a rolled sea chart"), ("The Arsenal", "long brick shipyard hall with a galley's bow coming out of its arch"),
        ("Deep Squares", "tight bundle of many long pikes held upright with steel points"), ("Clan Muster", "bagpipes with a green tartan bag"), ("Boyar Mail", "pointed steel helmet with a mail curtain and gilded trim"),
        ("Manor Farms", "timber barn with open doors full of golden sheaves"), ("Light Horse Levy", "light leather saddle with a round felt hat on it"), ("Silver Mines", "mine cart on rails heaped with bright silver ore"),
        ("Drilled Volleys", "three matchlock muskets stacked together in a tripod"), ("Royal Mahouts", "war elephant's head facing left with a golden brow plate"), ("Lords of the Passes", "narrow gate between two snowy mountain cliffs"),
        ("Hardy Herds", "two-humped resting camel beside a green oasis bush"), ("Farba Guard", "broad leaf-shaped golden spearhead with red tassels"), ("Highland Archers", "tall simple wooden bow in front of a lion-skin cape"),
    ],
    &[
        ("Coral Towns", "white coral stone archway with carved wooden door"), ("Stepwells", "square stone well with flights of steps going down to green water"), ("Crucible Steel", "small steel ingot with a watered wavy pattern beside a broken clay crucible"), ("Winched Bows", "thick siege bow with an iron winch and two crank handles"),
        ("Elephant Trails", "single huge elephant foot with a bronze anklet stepping through ferns"), ("Powder Arrows", "wooden box launcher full of arrows with burning paper rockets"), ("House of Eagles", "carved stone eagle head with a gold beak"), ("Woven Mail", "thick quilted cotton tunic with bold red and yellow square patterns"),
    ],
];

fn real(sheet: Art, extra: &str) -> Art { Art { prompt: sheet.prompt.replacen(STYLE, &format!("{REAL} {extra}"), 1), ..sheet } }

fn texture(name: &str, what: &str) -> Art {
    Art {
        name: name.into(),
        prompt: format!("Seamless tileable ground texture for a realistic medieval RTS game, square 1024x1024, viewed straight from above, perfectly even flat lighting, no shadows, no vignette, no focal objects, low contrast, uniform density, fine detail. Opaque, fills the whole image. {what}"),
        cut: Cut::Texture,
    }
}

/// What a figure of `art/blender/units.py` is, for painting its skin. Mounts carry their rider's name.
pub fn skin(tag: &str) -> &'static str {
    match tag {
        "villager_m" => "a medieval peasant man with a leather cap and beard, linen shirt, sleeveless magenta wool tunic, woollen trousers, laced boots",
        "villager_f" => "a medieval peasant woman with a linen headscarf, magenta wool dress with linen sleeves, a worn linen apron",
        "captive_m" => "a poor captive labourer, thin and bearded, in ragged patched undyed sackcloth, barefoot, a torn magenta sash round his waist",
        "captive_f" => "a poor captive woman with dark braided hair, in a ragged patched undyed sackcloth dress, barefoot, a torn magenta sash round her waist",
        "militia" => "a medieval swordsman with an iron nasal helmet and mail coif, mail sleeves, magenta surcoat with leather belt",
        "spearman" => "a medieval spearman with a dented iron kettle hat over a linen coif, quilted magenta gambeson with vertical stitching",
        "archer" => "a medieval archer with a dark green wool hood, brown sleeves, leather bracers, magenta tunic, quiver on his back",
        "skirmisher" => "a light javelin skirmisher with a leather cap, laced brown leather jerkin, magenta sleeves and magenta tunic skirt, linen leggings",
        "longbowman" => "an English longbowman with an iron kettle helmet and mail coif, mail sleeves, magenta livery coat, quiver on his back",
        "axe_thrower" => "a Frankish warrior with fair hair and moustache, short-sleeved magenta tunic with woven trim, bare muscular arms, leg wraps",
        "berserk" => "a Viking berserker with a bear pelt over head and shoulders, red beard, leather jerkin, bare muscular arms, magenta wool kilt",
        "samurai" => "a Japanese samurai in magenta laced lamellar armour with black sleeves, dark kabuto helmet with golden horns and laced neck guard, dark face mask",
        "repeater" => "a Chinese Song dynasty crossbowman with an iron helmet with magenta plume, brown lamellar vest over a long magenta robe",
        "monk" => "a tonsured medieval monk in a coarse brown wool habit with rope belt and a magenta stole",
        "scout" => "a light cavalry rider with a leather cap, studded leather jerkin, linen sleeves, magenta cape and tunic skirt",
        "knight" => "a medieval knight in polished steel plate arms and greaves with a great helm, magenta surcoat",
        "camel" => "a desert camel rider with a wound linen turban, dark beard, long magenta robe with linen sleeves",
        "horse_archer" => "a steppe horse archer with a pointed iron helmet, brown leather lamellar vest, magenta sleeves and coat skirt, quiver",
        "cataphract" => "a Byzantine cataphract covered in bronze scale armour, bronze helmet with magenta plume, magenta cape",
        "mangudai" => "an elite Mongol horse archer with a fur-trimmed pointed steel helmet, magenta wool deel coat with fur collar, quiver",
        "mameluke" => "a Mamluk warrior with an ornate gilded pointed helmet and mail coif, gilded mail sleeves, magenta robe, cream wool cloak",
        "scout_mount" => "a saddled brown riding horse with a felt saddle blanket",
        "knight_mount" => "a dark warhorse with steel plate armour on neck and head and a long magenta cloth caparison with embroidered gold hem",
        "camel_mount" => "a dromedary camel with shaggy tan hair and a magenta tasselled saddle cloth over the hump",
        "horse_archer_mount" => "a chestnut steppe horse with leather saddle and magenta saddle blanket",
        "cataphract_mount" => "a dark horse in full bronze scale armour over body, neck and head",
        "mangudai_mount" => "a black steppe horse with thick mane, wooden saddle and brown felt blanket",
        "mameluke_mount" => "a cream-white dromedary camel under a large magenta drapery with gold tassels",
        "sheep_mount" => "a woolly cream sheep with thick curled fleece, dark face and legs, magenta collar",
        "cow_mount" => "a brown and white dairy cow, only its own bare short-haired hide with large irregular white patches, no blanket, no cloth and no harness on the body, just a narrow magenta collar round the neck",
        "goat" => "a shaggy farm goat with long cream and brown hair, yellowish eyes, ribbed backward-curving horns and a beard, a narrow magenta collar round the neck",
        "pig" => "a muddy pink domestic pig with sparse bristles and wrinkled skin, flat wet snout, a narrow magenta collar round the neck",
        "turkey" => "a wild-coloured domestic turkey with dark bronze barred feathers, individually visible wing and tail feathers with pale tips, bare wrinkled red and bluish-grey head and neck, scaly grey-red legs, a narrow magenta band round the neck",
        "llama" => "a woolly llama with thick cream and brown patched fleece, bare slender face and legs, a narrow magenta collar round the neck",
        "buffalo" => "an Asian water buffalo with dark slate-grey wrinkled, sparsely haired hide with dried mud, ribbed dark crescent horns, a narrow magenta collar round the neck",
        "deer" => "a wild red deer stag with reddish-brown coat, paler belly and rump, darker neck ruff, grey-brown antlers",
        "ibex" => "a wild Alpine ibex with grey-brown coat, dark legs and belly stripe, heavy ridged horns",
        "zebra" => "a wild plains zebra, white with crisp bold black stripes over body, neck, face and legs, dark muzzle, striped upright mane",
        "ostrich" => "a male wild ostrich with shaggy loose black plumes, white wing tips and tail plumes, bare grey-pink neck and powerful bare scaly legs",
        "boar" => "a wild boar with coarse dark grizzled bristles, lighter cheeks, a bristly ridge along the back, pale tusks",
        "elephant" => "a wild elephant with deeply wrinkled dusty grey-brown skin, freckled ears, ivory tusks",
        "wolf" => "a wild grey wolf with thick grizzled fur, dark back, pale cheeks, belly and legs, amber eyes",
        "bear" => "a wild brown bear with thick shaggy fur, darker legs, lighter muzzle, dark claws",
        "lion" => "a wild male lion with short tawny coat, visible muscles, thick dark brown mane, tufted tail",
        "tiger" => "a wild tiger, orange coat with crisp bold black stripes over body, legs, face and tail, white belly and cheeks",
        "panther" => "a wild jaguar, golden coat covered with crisp black rosettes, solid spots on head and legs, pale belly",
        _ => "a medieval figure",
    }
}

/// The animals of art/blender/wild.py.
pub fn beast(tag: &str) -> bool { matches!(tag, "goat" | "pig" | "turkey" | "llama" | "buffalo" | "deer" | "ibex" | "zebra" | "ostrich" | "boar" | "elephant" | "wolf" | "bear" | "lion" | "tiger" | "panther") }

pub fn skin_prompt(who: &[&str], beasts: bool) -> String {
    let (one, look, team) = if beasts {
        ("animal", "a highly realistic, richly detailed living animal as in a wildlife photograph, naked as in nature: real fur, hide, wool or feathers over its whole body, muscles, wrinkles, claws or hooves. Animals never wear clothes, blankets, armour, bandages, straps or any cloth", "Only where the original has a thin purple ring round the neck, paint it as a thin plain collar of pure strong magenta (#D010D0) in the same place; an animal without that ring gets none")
    } else {
        ("subject", "a highly realistic, richly detailed historical subject with real materials: worn woven cloth with folds, seams and stitching, dirt at the hems, creased leather, real metal with scratches, real faces, hair, hands, fur and muscles", "The purple cloth stays pure strong magenta (#D010D0) hue with natural folds and wear")
    };
    format!("This is a turnaround of simple 3D mannequins, one {one} per row; columns are front, side facing left, back, side facing right. {}. Repaint every one as {look}. KEEP EXACTLY the same position, size, outline, pose, limb angles and proportions, everything in exactly the same place, so that the result can be laid over the original pixel for pixel. Add no weapons, tools or objects. Even soft diffuse light without cast shadows, natural matte earthy colours with good contrast. {team}; no other purple or pink. Plain flat grey background (#8c8c8c), no text.",
        who.iter().enumerate().map(|(i, w)| format!("Row {}: {w}", i + 1)).collect::<Vec<_>>().join(". "))
}

pub fn all() -> Vec<Art> {
    let mut v = vec![
        items("locks", 3, 1, "Painted square-ish game interface icons, bold and readable at tiny size, realistic painted style, not isometric:", &[
            ("i_lock", 64, "large closed iron padlock with a brass face and a dark keyhole"), ("i_unlock", 64, "the same iron padlock with a brass face, shackle clearly swung open to the side"), ("i_rotate", 64, "two curved golden arrows forming a circle"),
        ]),
        items("allies", 2, 1, "Painted square-ish game interface icons, bold and readable at tiny size, realistic painted style, not isometric:", &[
            ("i_give", 64, "an open hand in a mail sleeve handing a sword over, hilt first, to another open bare hand"), ("i_trade", 64, "two-wheeled wooden cart heaped with sacks and a chest, a gold coin in front of its wheel"),
        ]),
        items("chart", 1, 1, "One painted square-ish game interface icon, bold and readable at tiny size, realistic painted style, not isometric:", &[
            ("i_tree", 64, "a chart of three rows: one large round gold medallion on top, thick gold bars branching down from it to two gold medallions, and from those to three gold medallions, very few big simple shapes, a small steel sword on the top medallion, nothing else"),
        ]),
        // Of this sheet only the fish are used; the animals come from art/blender/wild.py.
        items("wild", 3, 2, "Wild animals and fish, realistic:", &[
            ("", 80, "red deer stag standing"), ("", 76, "deer doe grazing"), ("", 80, "wild boar"),
            ("fish0", 84, "shoal of many tiny silver sardines leaping, small splash"), ("fish1", 90, "two large blue tuna leaping, splash"), ("fish2", 96, "big salmon shoal with orange-pink scales kept salmon-orange, splashing"),
        ]),
        items("resources", 3, 2, "Natural resources:", &[
            ("", 128, "cluster of rocks with bright gold ore veins, low and wide"),
            ("", 128, "cluster of pale grey quarry boulders, low and wide"),
            ("", 120, "green forage bush full of red berries"),
            ("fish", 90, "three silver fish leaping, small splash"),
            ("", 150, "low pile of building rubble, broken timber and stone"),
            ("stump", 60, "cut tree stump"),
        ]),
        real(items("trees", 3, 3, "Nine complete single wild trees, natural muted greens, airy irregular crowns with gaps and visible dark branches, trunk flaring into a few roots at the bottom:", &[
            ("tree0", 124, "old broad oak"), ("tree1", 104, "oak, taller and darker"), ("tree2", 86, "Scots pine with a bare reddish trunk and flat crown"),
            ("tree3", 88, "narrow dark spruce"), ("tree4", 100, "birch, white trunk, thin hanging twigs"), ("tree5", 116, "field maple, dull yellow-green"),
            ("tree6", 100, "spruce, broader, lower branches drooping"), ("tree7", 92, "slim ash tree, light crown"), ("tree8", 84, "young beech, bushy to the ground"),
        ]), "Vegetation is matte, never glossy or bright."),
        real(items("winter", 3, 3, "Nine complete single wild trees in deep winter, thick fresh white snow lying on top of every branch and on the upper left of the trunk, dark bark and dark needles showing underneath, airy irregular crowns with gaps, trunk flaring into a few roots at the bottom:", &[
            ("winter0", 96, "narrow tall spruce laden with snow"), ("winter1", 112, "broad spruce, drooping lower branches heavy with snow"), ("winter2", 92, "Scots pine with a bare reddish trunk and flat snowy crown"),
            ("winter3", 116, "old oak without leaves, snow along its bare branches"), ("winter4", 96, "birch without leaves, white trunk, thin frosted twigs"), ("winter5", 84, "young fir, bushy to the ground, half buried in snow on its branches"),
            ("winter6", 88, "slim larch without needles, snow on its short twigs"), ("winter7", 104, "tall fir with layered snowy branches"), ("winter8", 82, "leafless hazel bush with many thin stems and snow in its forks"),
        ]), "Snow is matte white with pale blue shade, never glittering."),
        real(items("south", 3, 3, "Nine complete single wild trees and plants of hot countries, natural muted greens, airy irregular crowns with gaps, foot flaring into a few roots or old leaves at the bottom:", &[
            ("palm0", 100, "tall date palm with a rough trunk and arching grey-green fronds"), ("palm1", 112, "leaning coconut palm with long drooping fronds"), ("palm2", 104, "group of two short fan palms"),
            ("dry0", 128, "umbrella acacia with a wide flat thin crown"), ("dry1", 100, "old gnarled olive tree, silver-green"), ("dry2", 50, "slender dark cypress"),
            ("jungle0", 116, "tall kapok jungle tree with buttress roots, dense rounded crown and hanging vines"), ("jungle1", 100, "banana plants, a dense clump of broad torn leaves"), ("cactus0", 76, "large prickly pear cactus, many flat grey-green pads"),
        ]), "Vegetation is matte, never glossy or bright."),
        // Rocks are made by art/kit/rocks.py; only the bushes of this sheet are used.
        real(items("ores", 3, 2, "Natural resources lying in the wild, each a low wide group with an irregular foot half sunk in earth and weeds:", &[
            ("", 136, "low outcrop of dark grey-brown rock split open by broad bands and thick lumps of yellow natural gold that cover about a third of the visible surface, so that it reads as gold at a glance; metal rich but not glowing"), ("", 136, "another such gold-bearing outcrop, different shape, again with a third of the surface in thick yellow gold"),
            ("", 136, "low outcrop of pale grey limestone with loose broken blocks"), ("", 136, "another such pale limestone outcrop, different shape"),
            ("berries", 116, "wild bramble bush, dark green, with many clearly visible small red berries"), ("berries1", 108, "another such berry bush, rounder"),
        ]), "Rocks are weathered, with lichen and rounded edges, not faceted."),
        // Land plants have a sheet of their own ("weeds"); an empty name is left out of the atlas.
        items("flora", 4, 3, "Small natural ground plants for scattering over a landscape, each a single low cluster growing from bare transparent ground, no soil patch:", &[
            ("", 44, "short tuft of green meadow grass"), ("", 50, "taller tuft of dry golden grass"), ("", 50, "small patch of white daisies in grass"), ("", 50, "small patch of yellow buttercups in grass"),
            ("", 48, "a few red poppies in grass"), ("", 58, "green forest fern"), ("", 76, "low round leafy green shrub"), ("", 84, "wild thorny shrub, olive green"),
            ("reeds", 60, "clump of tall green reeds and brown cattails"), ("lilies", 66, "floating green water lily pads with two white flowers"), ("", 30, "three brown forest mushrooms"), ("", 60, "dense clump of ripe golden standing wheat"),
        ]),
        real(items("weeds", 3, 3, "Small wild land plants, each a single low irregular cluster growing from bare transparent ground, no soil patch:", &[
            ("tuft0", 50, "ragged tuft of ordinary green-grey meadow grass"), ("tuft1", 52, "tuft of dry straw-coloured grass"), ("daisies", 50, "sparse patch of small white wild flowers in grass"),
            ("buttercups", 50, "sparse patch of small dull yellow wild flowers in grass"), ("poppies", 48, "three small red poppies in thin grass"), ("fern", 58, "bracken fern, some fronds brown"),
            ("shrub0", 78, "low round leafy bush, dark natural green"), ("shrub1", 84, "wild thorn bush, twiggy, grey-olive"), ("mushrooms", 40, "nettles and dock weeds"),
        ]), "Vegetation is matte, dull and natural, never glossy or bright, stems thin and uneven."),
        real(items("crops", 3, 2, "Six clumps of the same wheat crop at different stages, each one small upright clump of thin stalks growing from bare transparent ground, no soil patch, matte natural colours, low contrast, not glossy, not orange:", &[
            ("wheat0", 52, "short sparse young wheat shoots, dull grey-green"), ("wheat1", 56, "knee-high green wheat with first pale green ears"), ("wheat2", 58, "half-ripe wheat, green stalks with pale yellow-green ears"),
            ("wheat3", 58, "nearly ripe wheat, soft straw-beige ears with some green leaves"), ("wheat4", 60, "ripe wheat, pale straw-coloured, loosely bent by wind"), ("wheat5", 54, "cut stubble, short pale straw stalks with a little green regrowth"),
        ]), "Sparse uneven stalks, grey-green and straw colours, each clump ragged at the foot."),
        real(items("debris", 3, 3, "Small natural landscape details, each a single object with no soil patch:", &[
            ("", 44, "a few scattered small grey pebbles"), ("", 56, "single mossy grey boulder"), ("", 92, "low jagged natural rock outcrop, weathered grey-brown"),
            ("log", 88, "fallen mossy tree log"), ("branch", 60, "dry fallen branch"), ("snag", 70, "dead leafless small tree"),
            ("crag0", 150, "steep natural cliff outcrop of layered grey-brown rock with grass on top"), ("", 120, "broken cliff rocks with tufts of grass between"), ("driftwood", 64, "bleached driftwood"),
        ]), "Matte, weathered, half sunk in the ground."),
        real(items("clutter", 3, 3, "Small medieval village props, each a single object with no ground:", &[
            ("barrels", 48, "three wooden barrels"), ("crates", 50, "stack of wooden crates and sacks"), ("haystack", 58, "round haystack with a pitchfork"),
            ("handcart", 62, "wooden hand cart with vegetables"), ("", 56, "small stone water well with a timber roof"), ("woodpile", 58, "neat stack of split firewood"),
            ("cabbages", 58, "short row of green cabbages in soil"), ("campfire", 44, "ring of stones with a small burning campfire"), ("fence", 80, "short length of rustic wooden rail fence"),
        ]), "Old, used, matte. Bottom edges uneven, with a few weeds and a little earth."),
        items("icons", 6, 5, "Painted square-ish game interface icons, bold and readable at tiny size, realistic painted style, not isometric:", &[
            ("i_food", 64, "joint of roast meat with bread"), ("i_wood", 64, "bundle of logs"), ("i_gold", 64, "gold ingots"), ("i_stone", 64, "cut stone blocks"), ("i_pop", 64, "two villagers' heads"), ("i_age", 64, "ornate gold crown on a shield"),
            ("i_forge", 64, "glowing sword on an anvil"), ("", 64, "arrow with fletching"), ("i_infarmor", 64, "chainmail shirt"), ("", 64, "horse head armour"), ("", 64, "padded leather vest"), ("", 64, "woodcutter's axe"),
            ("i_plough", 64, "horse collar and plough"), ("i_pick", 64, "pickaxe with gold ore"), ("i_barrow", 64, "wheelbarrow with grain"), ("i_upgrade", 64, "upward pointing golden chevrons"), ("i_attack", 64, "crossed swords"), ("i_stop", 64, "raised open palm gauntlet"),
            ("i_hold", 64, "tower shield planted in ground"), ("i_build", 64, "hammer and saw"), ("i_military", 64, "castle tower with flag"), ("i_back", 64, "curved arrow pointing left"), ("i_delete", 64, "skull"), ("i_reseed", 64, "sprouting wheat with circular arrow"),
            ("i_buy", 64, "coin pouch with plus sign"), ("", 64, "coins on scales"), ("i_idle", 64, "sleeping peasant"), ("i_flag", 64, "rally flag on pole"), ("i_bell", 64, "bronze bell"), ("", 64, "ship's wheel"),
        ]),
        // Painted with icons.png attached as the pattern. Those without a name are not used any more, or only fill the grid.
        items("icons2", 6, 4, "Painted square-ish game interface icons, bold and readable at tiny size, realistic painted style, not isometric, each about as wide as high, no cloth in magenta:", &[
            ("", 64, "wooden weaving shuttle lying across a thick spool of cream wool thread"), ("", 64, "one brown leather boot in mid stride, leaning forward with its heel lifted, a small puff of dust behind the heel"), ("", 64, "burning wooden torch held diagonally, big bright orange flame"), ("", 64, "thick carved bone archer's thumb ring, large, seen at an angle, resting on a coil of bowstring"), ("", 64, "head and neck of a bare brown horse with a flowing black mane, no armour, no bridle, facing left"), ("", 64, "iron horseshoe with nail holes, open end up, two nails beside it"),
            ("", 64, "curved horn powder flask with brass cap, a small heap of black powder in front of it burning with a tall bright orange flame"), ("", 64, "short thick dark iron bombard on a low timber bed, muzzle to the left, two stone balls in front"), ("i_trowel", 64, "mason's trowel with a wooden handle lying on a cut stone block with mortar"), ("", 64, "one large open watching eye with a golden iris in a round dark bronze frame"), ("", 64, "military side drum with rope lacing and two crossed drumsticks on top"), ("", 64, "open illuminated book with gilded ornaments and coloured initials, no readable text"),
            ("i_cross_hand", 64, "raised open bare hand seen from the palm, held upright in blessing, soft golden rays around it, linen cuff, no religious symbol"), ("", 64, "stone mortar with pestle and a bunch of fresh green herbs"), ("", 64, "covered four-wheeled trade wagon with a cream linen cover, sacks at the back, side view"), ("", 64, "three stacks of gold coins with a few loose ones in front"), ("", 64, "iron ship's anchor with a wooden stock and a piece of rope"), ("", 64, "bundled fishing net with cork floats and two silver fish caught in it"),
            ("", 64, "hooded figure from the chest up, face in deep shade, dark grey cloak, finger raised to the lips"), ("", 64, "one thick heavy siege bolt with a broad iron head and leather fins, held diagonally, much thicker than an arrow"), ("", 64, "one cow head and one sheep head side by side"), ("", 64, "wooden bucket of water"), ("", 64, "iron key"), ("", 64, "clay jug"),
        ]),
        texture("t_grass", "Temperate meadow grass, muted natural olive green, tiny clover and dry blades."),
        texture("t_forest", "Forest floor, dark brown leaf litter, moss patches, twigs, pine needles."),
        texture("t_meadow", "Dry summer meadow, sun-bleached straw-coloured and pale olive grass."),
        texture("t_pave", "Worn medieval village ground, irregular flat cobblestones half sunk in packed brown earth."),
        texture("t_dirt", "Dry packed earth, light brown, small pebbles, sparse grass tufts."),
        texture("t_sand", "Fine pale beach sand with faint ripples."),
        texture("t_water", "Calm deep sea water, blue-teal, gentle small ripples."),
        texture("t_snow", "Fresh deep snow, soft wind-blown ripples, a few faint blue-grey hollows, a very few dry grass tips poking through."),
        texture("t_dry", "Arid steppe soil, pale ochre and dusty tan sandy earth with tiny stones, sparse small tufts of bleached dead grass."),
        texture("t_rock", "Bare weathered mountain rock seen up close on a steep slope: neutral grey-brown layered stone with irregular cracks, ledges, small fractured facets and a little scree in the cracks, matte, medium contrast, natural geology, no plants, no snow."),
        texture("t_farm", "Ploughed farm field with neat parallel vertical furrows and rows of young ripening wheat, golden green on brown soil."),
    ];
    for (i, sheet) in TECHS.iter().enumerate() {
        let list: Vec<(String, u32, &str)> = sheet.iter().map(|(n, what)| (if n.is_empty() { String::new() } else { format!("tech/{}", n.replace(' ', "_")) }, 64, *what)).collect();
        let list: Vec<(&str, u32, &str)> = list.iter().map(|(n, w, what)| (&n[..], *w, *what)).collect();
        v.push(items(&format!("techs{i}"), if list.len() > 8 { 6 } else { 4 }, list.len().div_ceil(if list.len() > 8 { 6 } else { 4 }), "Painted square-ish game interface icons in exactly the style of the attached picture, which is only a pattern: paint none of its objects unless asked for below. Bold and readable at tiny size, realistic painted style, not isometric, each about as wide as high and one connected object, nothing in magenta, pink or purple:", &list));
    }
    // Made by art/kit/paint_walls.py.
    let mut names: Vec<String> = ["palisade", "palisade_gate"].map(String::from).into();
    for set in ["west", "east", "asia", "north", "africa", "india", "america", "wood"] {
        if set != "wood" { names.extend(["wall", "gate"].map(|n| format!("{set}_{n}"))) }
        for part in ["wall_x", "wall_y", "wall_h", "wall_v", "post_s", "post_d", "pier_s", "pier_d"] { names.extend([format!("{set}_{part}"), format!("{set}_{part}_hurt")]) }
        names.extend(["wallb_x", "wallb_y", "wallb_h", "wallb_v", "arm_e", "arm_w", "arm_s", "arm_n", "arch_x", "arch_y", "arch_h", "arch_v", "door"].map(|n| format!("{set}_{n}")));
    }
    v.push(Art { name: "walls".into(), prompt: String::new(), cut: Cut::Renders { names, at: (160, 264) } });
    v
}
