# Adding to the game

What to touch, in which order, and what checks it. The look itself is in [../art/LOOK.md](../art/LOOK.md), building and testing in the
[README](../README.md#develop). Every art script says at its top how to call it. Needed for new art: Blender 5.3, `uv`, and the Codex CLI
logged in (it paints; each picture uses its allowance).

Rules that hold for everything:

- `crates/sim` is integers only and must run alike on every machine: no floats, no `HashMap` order, no clock. Any change there, numbers
  included, needs `VERSION` in `crates/net/src/lib.rs` raised.
- The computer player scores what the numbers say. Give a unit honest stats and it is used; **no rule for one unit, civilization or map**.
- New art is our own: never copy another game's pictures, names of its characters, or sounds.
- After any change: `cargo test --release`. Tests that need a server make their own ratings file; by hand use a fresh one each time.

## A unit

1. **Rules**, `crates/sim/src/data.rs`: the name in `Kind` and, at the same place, in `ALL`; `KINDS` one higher; its line in `BASE`, same place again.
   Soldiers stand before `TownCenter`, ships between `FishingShip` and `CannonGalleon`, or `is_building` and `is_ship` go wrong.
   Its `class` decides which upgrades it gets and who has a bonus against it. Then `trains`: which building makes it.
   Peoples without it: `Civ::missing`. One people's own: class `UNIQ` and `Civ::unique`. For a few peoples: class `LOCAL`, and `Civ::local` of each.
   Bonuses have five places, three of them for the unit itself; `no_bonus_is_lost_for_want_of_room` counts.
2. **Upgrades**: `t(...)` in `TECHS`. `req` is an index, so add at the end; 256 is the limit (`TechSet`, and orders name them in a byte).
   `(k(Kind), Opens, 1)` makes a unit or building wait for it. An effect that only one rule reads is a field of `Eco`, a word in `What`, and a line in
   `gain` (`plan.rs`), or the computer player never buys it; its test goes into `crates/sim/tests/techs.rs`. Its picture is a line with its name in a new sheet of
   `TECHS` in `crates/spritegen/src/manifest.rs`, painted with `spritegen -- gen techsN`; a test names those without one. A step in a unit's line shows the unit instead.
3. **Something no other unit can do** is a new field of `Stats` used in `combat.rs` or `units.rs`, and must also count in `forecast.rs`
   (what the computer expects of a fight): `once`, for instance, is a charge spent with its blow. Who carries others says how many in `room`
   (`garrison.rs`). `arena mix` shows whether forecast and fight agree; a small test goes into `crates/sim/tests/civs.rs`.
4. **The figure**: a soldier or rider is clothes and weapon in `WEAR` (`art/blender/people.py`), a mount in `MOUNT` (`beasts.py`) and a pose and a
   strike in `units.py` or, for later units, `specials.py`, listed in `SPECIAL` with its cell size (king, petard and siege tower: `later.py`). Functions that draw a pose carry `@remembers`, so that the
   poses between can be made; `Cycle.again` gives a whole movement in one sweep (falls need it). Look at the plain figure before painting.
5. **Painting**: a description in `WHO` in `art/kit/paint_units.py`, then

       blender -b -P art/blender/specials.py -- OUT NAME
       uv run --with pillow --with numpy python -I art/kit/paint_units.py OUT PAINTED WORK NAME
       # PAINTED/NAME.png and OUT/NAME.txt go to art/raw/special, or art/raw/units for what everybody can have
       uv run --with pillow --with numpy --with numba python art/kit/smooth_units.py target/smooth NAME
       uv run --with pillow --with numpy python art/kit/review.py target/smooth /tmp/pages NAME
       cargo run --release -p spritegen -- pack      # needs all units in target/smooth; leave out NAME once to make them

6. **In the game**: `sheet` in `crates/client/src/art.rs` (special units find theirs by name), the sentence about it in `hud.rs`, its shot and sound
   in `fray.rs` and `game.rs` if it has one. `cargo test` says if a movement is missing.
7. **Its upgrades**: a step that should be seen gets a look in `art/blender/upgrades.py`, rendered and painted like a special unit, into `art/raw/upgrade`. The sheet
   has the name of the technology in small letters (`long_swordsman`), or `elite_` and the unit's own for the elite; the game finds it by that name and shows
   the unit unchanged where there is none. A better ship is one more model in `art/kit/ships.py` by that name, made like any other ship. In `topple` (`view.rs`) say how a new figure falls.
8. **Look at it**: `ageofnations --shot FILE --stage` (every movement), `--clash` and `--seafight` (in battle), then `arena even` (worth its price?) and the balance rounds.

What to look for on the review pages: a limb, weapon or cloth that vanishes, doubles or jumps; smears, holes, wrong magenta; feet that do not
alternate; a movement that does not read as what it is; a sudden change of sharpness. A weapon hidden behind the body for two pictures is right.
Several reviewers with a dozen pages each find more than one with all.

## A building

1. `crates/sim/src/data.rs`: `Kind`, `ALL`, `KINDS`, `BASE` with `bld(...)` (the third number is its side in tiles), and `trains` if it makes units. Before `Palisade`, which begins the walls.
2. `town.rs` decides when a computer player wants one, by what it is worth; the forecast of its loss follows from price and what it trains.
3. Blocks in every style file of `art/kit` (`west east asia north africa india america`), as a function and an entry in `SHEETS`; then
   `uv run --with pillow --with numpy python -I art/kit/make.py all SET SHEET` and look at `art/kit/work/SHEET/look.png`.
   Where it prints `POOR`, or the picture drifts: the same with `paint`, `fit` and `look` in turn.
4. Its name in `building` in `crates/client/src/art.rs`, its key in `keys.rs`, its menu place in `hud.rs`, then `spritegen -- pack`.
   Snow on roofs, building stages, fire, damage and ruins are made by the game from the picture and its height map.
5. `ageofnations --shot FILE --quarter` shows all buildings; add `--built 45` for the building site, `--map 13` for snow.

A **style**: a new file in `art/kit` after the pattern of `west_sample.py`, all buildings, walls with `paint_walls.py`, and its name as `set` of a `Civ`.
Then the same town in the Feudal and the Imperial Age: `art/kit/ages.py` makes them from the style's own models. Give the style a tower, a line in `POOR`
and one in `RICH`, and run `make.py all ages STYLE_early0` and so on. A picture `NAME1` is the Feudal one, `NAME` the Castle one, `NAME3` the Imperial one;
where one is missing the game shows `NAME`. A test in `art.rs` says which buildings must have all three.

An **icon** of the interface is an entry `i_...` in `crates/spritegen/src/manifest.rs`, on `icons2` or a new sheet; the older sheets are full. `spritegen -- gen SHEET`
paints a missing sheet; to stay close to the others, give the painter `art/raw/icons.png` as a pattern.

## An animal

1. A row in `BASE` and one in `BEASTS` (`crates/sim/src/data.rs`): food, health, whether it is herded, flees, fights back or hunts.
   Which map has which is `fauna` in `crates/sim/src/beasts.rs`; every player gets the same ones at the same distances.
2. The figure, the painting and the sheets: "Animals" in `art/LOOK.md`. `ageofnations --shot FILE --wild --map N` shows those of a map.

## A civilization

1. A `Civ` in `CIVS` (`data.rs`), at the end. The array's length and the texts for the README follow; 32 is the limit while `Tech::civs` is a `u32`.
   Give it a character, two or three strengths and a price for them, a `play` and a `team` sentence, and `allies` effects.
2. Its special unit as above, and its two technologies with `only(...)`.
3. Its part of the world, `set`, also chooses the music. `every_people_is_complete` and the tests in `civs.rs` and `tree.rs` say what is missing.
4. Balance, below.

## A way to win or to begin

`Victory` or `Start` in `crates/sim/src/victory.rs`, with its name and its sentence, and its place in `VICTORIES` or `STARTS`: menus, lobby and server
take exactly what is in these lists. What decides it goes into `tally`, which runs every second; whoever is about to win gets a `Clock`, and with it the
countdown, the messages and the computer's alarm. The end panel in `hud.rs` needs a word for a new `How`. `arena modes` plays them all, `ageofnations --shot FILE --victory N --start N`
shows one and `--glory` the things to win by.

## A map

A `MapKind` and its place in `MAP_KINDS`, its name and its drawing in `crates/sim/src/lands.rs` (seas, rivers, mountains, woods, climate; the
format is described at its top). `cargo run --release -p sim --example atlas` draws them all; `arena lands 1 4 NAME` tells whether two sides reach a
decision there. The seed must leave every player room and the same riches: the test in `lands.rs` checks it. Ranked matches are played on `POOL` in `crates/net/src/lib.rs`, of which each player strikes out up to three; the balance is measured on `RANKED`.

## A challenge

One entry in `TRIALS` in `crates/client/src/trials.rs`: the goal in words, advice, the three marks, a function that arranges the world, one that sends the enemy before every tick, and one that says how far the player is. Its tests play each challenge with a simple script; measure the marks the same way, and show that the lesson earns a medal and its opposite does not. A change of balance can move them.

## Languages

Text is written in English in the code and translated where it is drawn or measured (`crates/client/src/lang.rs`). Every new text, name or message needs a line `English|Español` in `crates/client/src/es.txt`, with `{}` where a name or number goes; the test `everything_has_a_translation` lists those that have none, and a text without a line stays English. What people wrote themselves goes through `raw`, or `named` inside a longer text, and is never translated. Another language is one more such file, an entry in `LANGUAGES` and its book in `lang.rs`.

## Balance

Judge by what a side paid and what it got. Limits: no pairing outside 42 to 58%, every civilization 47 to 53% over all others; then the
same for teams of two and three. A round of `balance` mixes the maps in `BALANCE` (`arena.rs`): open land, in between, walled and islands; give it a multiple of
four rounds so that every pair meets on each. Four rounds are 248 matches per civilization, a standard error of 3.2 points: correct by about half of
what you see, and judge a single map only after many more.

    cargo run --release -p sim --bin arena -- balance 8 FIRST --log b.jsonl && python3 tools/balance.py b.jsonl

`FIRST` is the first map seed: take new ones every round, or the numbers fit those maps alone. Change one or two numbers of the outliers, in keeping with
the civilization's character, and write down what and why in the commit. Comparing two versions of the computer player needs the same seeds on both sides and both seat orders.

## Sound and songs

Sounds are computed in `sound.rs`. Songs: `tools/songs.py` (costs money), one file for each name in `music.rs`.
The film before the menu: `tools/intro.py` (costs money) makes `assets/intro.mpg`; `film.rs` plays it and writes the title over its black end.

## Release

Every change a player notices gets a line in `CHANGELOG.md` when it is made, under the next version. To release: version in `Cargo.toml`, `git tag vX.Y.Z`, push the tag once the commit is on `main`: its installers, built and tested there, become the draft of a release. Once it is published, every game since 0.2.0
offers it to its player (`update.rs`), so the names of the files must stay as they are. `packaging/` holds the installers.
