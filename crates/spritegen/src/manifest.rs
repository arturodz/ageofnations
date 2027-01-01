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
            ("i_forge", 64, "glowing sword on an anvil"), ("i_fletch", 64, "arrow with fletching"), ("i_infarmor", 64, "chainmail shirt"), ("i_cavarmor", 64, "horse head armour"), ("i_archarmor", 64, "padded leather vest"), ("i_axe", 64, "woodcutter's axe"),
            ("i_plough", 64, "horse collar and plough"), ("i_pick", 64, "pickaxe with gold ore"), ("i_barrow", 64, "wheelbarrow with grain"), ("i_upgrade", 64, "upward pointing golden chevrons"), ("i_attack", 64, "crossed swords"), ("i_stop", 64, "raised open palm gauntlet"),
            ("i_hold", 64, "tower shield planted in ground"), ("i_build", 64, "hammer and saw"), ("i_military", 64, "castle tower with flag"), ("i_back", 64, "curved arrow pointing left"), ("i_delete", 64, "skull"), ("i_reseed", 64, "sprouting wheat with circular arrow"),
            ("i_buy", 64, "coin pouch with plus sign"), ("i_sell", 64, "coins on scales"), ("i_idle", 64, "sleeping peasant"), ("i_flag", 64, "rally flag on pole"), ("i_bell", 64, "bronze bell"), ("i_ship", 64, "ship's wheel"),
        ]),
        // Painted with icons.png attached as the pattern. The last three only fill the grid.
        items("icons2", 6, 4, "Painted square-ish game interface icons, bold and readable at tiny size, realistic painted style, not isometric, each about as wide as high, no cloth in magenta:", &[
            ("i_loom", 64, "wooden weaving shuttle lying across a thick spool of cream wool thread"), ("i_boot", 64, "one brown leather boot in mid stride, leaning forward with its heel lifted, a small puff of dust behind the heel"), ("i_torch", 64, "burning wooden torch held diagonally, big bright orange flame"), ("i_thumb", 64, "thick carved bone archer's thumb ring, large, seen at an angle, resting on a coil of bowstring"), ("i_horse", 64, "head and neck of a bare brown horse with a flowing black mane, no armour, no bridle, facing left"), ("i_shoe", 64, "iron horseshoe with nail holes, open end up, two nails beside it"),
            ("i_powder", 64, "curved horn powder flask with brass cap, a small heap of black powder in front of it burning with a tall bright orange flame"), ("i_cannon", 64, "short thick dark iron bombard on a low timber bed, muzzle to the left, two stone balls in front"), ("i_trowel", 64, "mason's trowel with a wooden handle lying on a cut stone block with mortar"), ("i_eye", 64, "one large open watching eye with a golden iris in a round dark bronze frame"), ("i_drum", 64, "military side drum with rope lacing and two crossed drumsticks on top"), ("i_book", 64, "open illuminated book with gilded ornaments and coloured initials, no readable text"),
            ("i_cross_hand", 64, "raised open bare hand seen from the palm, held upright in blessing, soft golden rays around it, linen cuff, no religious symbol"), ("i_herb", 64, "stone mortar with pestle and a bunch of fresh green herbs"), ("i_wagon", 64, "covered four-wheeled trade wagon with a cream linen cover, sacks at the back, side view"), ("i_coins", 64, "three stacks of gold coins with a few loose ones in front"), ("i_anchor", 64, "iron ship's anchor with a wooden stock and a piece of rope"), ("i_net", 64, "bundled fishing net with cork floats and two silver fish caught in it"),
            ("i_spy", 64, "hooded figure from the chest up, face in deep shade, dark grey cloak, finger raised to the lips"), ("i_bolt", 64, "one thick heavy siege bolt with a broad iron head and leather fins, held diagonally, much thicker than an arrow"), ("i_paw", 64, "one cow head and one sheep head side by side"), ("", 64, "wooden bucket of water"), ("", 64, "iron key"), ("", 64, "clay jug"),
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
