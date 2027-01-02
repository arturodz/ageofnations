# Approved look (30 December 2026)

`art/kit/approved.png` is the picture the owner approved. What made it work: **everything is seen by one camera**.
The ground is a parallel 2:1 view, so buildings, walls, units and ships must be too. A painter left to itself invents
its own tilt and perspective, and the result looks pasted however good the painting is. So:

1. Build plain blocks in Blender (`art/kit`, one file per region) and render them through the game's camera.
2. The painter paints over that picture and may not move an edge. `make.py` prints how well it kept to it.
3. Shadows are baked from the same blocks: light on the ground under and around the building, and a height picture so
   that a shadow crossing the building (a tree's, say) bends over it.
4. The sun travels (0.80, -0.25, -1) in (screen right, away from the viewer, up): shadows fall right and slightly down.
5. The ground is never painted into a sprite; it shows through yards, sheds and gateways.

How to: the header of `art/kit/make.py`. Pattern to copy: `art/kit/west_sample.py`. Prompt text: `art/kit/look.txt`.
One file per style: `west east asia north africa india america`; yard props the last four share: `yard.py`. The banner poles that mark an embassy: `kit.envoy`.
Units are 3D figures rendered through the same camera (`art/blender`), never mirrored.
The ages: `art/kit/ages.py` turns the Castle Age models into a poor Feudal and a rich Imperial town. Same foot and door, so that a building does not jump when its owner advances.
Rocks, gold and stone: `art/kit/rocks.py`. A mine is three pictures on one foot, dug away in steps, never one picture scaled.
Walls: `art/kit/paint_walls.py`. Long stretches are painted in one go and cut into tiles that all begin and end with the same
strip, so every piece joins every other; one brightness for sunlit, shaded and flat stone is set for all pieces of a style.

# Earlier notes

# The look

Realistic, as if pre-rendered from 3D models. Never an illustration, never a sticker on a lawn. This page settles the art
prompts and what the renderer must do; new art and drawing code follow it.

## Three rules for all art

1. **Ground is never painted into a sprite.** Yards, arcades, open sheds, gateways and fence gaps are holes: the real terrain, its
   shadows and the units standing there show through. The same goes for water under piers and hulls.
2. **Shadows are never painted into a sprite.** The game draws them.
3. **Team colour is clean, flat magenta cloth.** Mud, wear and patches go on other clothes, or recolouring leaves pink spots.

## Prompt

A prompt is LOOK + the block for the kind of thing + the sheet layout + (for units) the movement + one line per subject.
Only the last part changes between assets of a kind.

**LOOK**

> Sprites for a realistic historical strategy game, as if pre-rendered from detailed 3D models with a ray tracer: physically plausible materials, NOT an illustration, NOT concept art, no outlines, no ink lines. Orthographic isometric camera, 30 degrees above the horizon. One warm sun from the upper left: surfaces facing left are softly sunlit, surfaces facing right are in clear cool shade at about half the brightness, dark soft occlusion in every recess. Restrained natural low-saturation colours; low contrast inside each surface, clear contrast between lit and shaded sides. Genuinely transparent background, no ground plane, no cast shadow on the ground, no glow, no text, no grid lines, no borders.

**Buildings: open ground**

> THE GROUND IS NEVER PAINTED. Each building is a cut-out of only the solid things: walls, posts, roofs, steps, fences and loose objects. Wherever one would see the ground - inside open yards, between fence posts, between the posts of open sheds and arcades, under raised floors, through open gateways - the image is fully transparent, a real hole through which the game terrain will show. No floor, no soil, no mud, no grass, no paving, no dirt patch, no shadow on the ground. Objects standing in a yard are separate islands surrounded by transparency. Interiors deep under a roof may fade to dark shade at the back wall only. A few sparse grass tufts and stones touch the foot of the walls, with gaps between them, so walls end unevenly.

**Buildings: form and wear**

> Every building stands on an exactly square plan, drawn as a 2:1 diamond with one corner toward the viewer at bottom centre and both front sides equally long. The plan is broken up, with wings, lean-tos, gaps and an open working yard, not one closed box. Weathered and lived-in: patchy sun-bleached roofs with a little moss and mismatched repairs, slightly sagging ridges, stained walls, grey old timber, soot. Details few and large enough to read at 200 pixels. Two clearly visible player-colour cloths (banner or awning) in pure clean flat magenta (#FF00FF); no other pink or purple.

**People**

> Real adult human proportions, 7.5 heads tall, small head and hands, lean working bodies, natural relaxed weight. NOT stocky, NOT heroic, NOT chibi. Coarse undyed wool, linen and leather, worn, creased, faded, patched and muddy at the hem. The player-colour garment only is flat pure magenta (#FF00FF) shaded by light and folds; no magenta, pink or purple anywhere else.

**Unit sheet**

> Sprite sheet, landscape 1536x1024, strict grid of exactly 8 columns and 4 rows, 32 evenly spaced complete figures, all exactly the same size, each centred in its cell with the hips at the same height and clear empty space around it, never touching neighbours or image edges.

**Walk, side view**

> One continuous natural walk cycle seen in strict LEFT side profile, walking to the left at an easy pace. The 8 columns are 8 equal time steps of the same step cycle: 1 right heel strikes the ground ahead, left toe behind; 2 weight sinks onto the bent right leg; 3 left leg passes under the body, right leg straight; 4 body highest, left knee swings forward; 5 left heel strikes ahead, right toe behind; 6 weight sinks onto the bent left leg; 7 right leg passes under the body; 8 body highest, right knee swings forward. Arms hang free and swing opposite to the legs, elbows slightly bent; shoulders turn against the hips; head rises and falls slightly. No two columns alike.

Text alone gets the side view right. In diagonal views the same foot stays in front, so every other direction needs a pose
reference: a plain 3D figure rendered in the wanted step and direction.

## Renderer

| Technique | Here |
|---|---|
| Terrain blending | Weights per corner with irregular edges in the ground shader. No tile edge may show. |
| Foundation decals | One per building, shaped to its own plan (yard, doorstep, path), chosen by terrain, 5-15% past the footprint, drawn under the shadows. Not one shared diamond. |
| Ambient occlusion | Sprites have no depth, so there is no screen-space pass. Occlusion is a soft dark copy of the sprite's own outline at its foot, and shade under roofs and in yards from its estimated height. |
| Cast shadows | One sun, one buffer. Each sprite pixel throws its shadow by its height above the ground, so posts, fences and open roofs cast their real shape. A solid block is wrong for open buildings. |
| Shadow in yards | Lighter than under a roof: open ground stays readable, units in it are shaded like the ground. |
| Edge smoothing | Premultiplied alpha and mipmaps for sprites as well as ground, so edges stay soft at every zoom. |
| One grade | Terrain and sprites share one grading function. The interface is left out. |
| Ground stays behind | Lower contrast, finer detail and slightly lighter than what stands on it, or buildings blur into it. |

Light graphics keep all of these in cheaper form: smaller shadow buffer, fewer decals, half-size sprites.

## Painting units (proved on the woman villager's walk, 30 December 2026)

Take the rendered frames of art/raw/units (work/motion), 8 columns x 4 rows per picture, cropped to 96x128 and enlarged
to 1536x1024 on light blue (169,212,255); ask for "a finished, detailed figure over each one in place: same position, same size, same
outline, same limb positions, same turn of head and body". The painter keeps every pose. It drifts from magenta toward
crimson, so take the team-colour mask from the 3D frame, not from the painting. `paint_units.py` does: where the
figure wears the team colour and the painter chose another (a cream turban, an ochre coat), the cloth is turned back to magenta.

The special units of the later peoples and the trade cart are figures in `art/blender/specials.py` (plain colours, no painted
cards): render into a folder of your own, `Blender -b -P art/blender/specials.py -- OUT [NAME...]`, then
`art/kit/paint_units.py OUT PAINTED WORK [NAME...]`. A special unit's sheet goes to `art/raw/special`, the trade cart's to
`art/raw/units`. What helped: a crop for every picture instead of one for the whole movement, so that a long lance does not
make all figures small; and telling the painter that figures fill only a part of their cell, or it enlarges the fallen ones.
An engine with its crew is made by `crewed` in the same file. If one picture of a finished unit is off (paler, other clothes), delete its folder
in WORK and run with `AGAIN=1`; only that one is painted anew.

## More pictures for every movement

`art/raw/units` and `art/raw/special` hold what was painted: 8 directions and 3 to 8 moments of each movement. Nobody paints the rest.
Every painting lies exactly over the 3D figure it was made from, so `art/kit/smooth_units.py` carries the paint over the surface of that
figure to the moments and directions between, and sharpens it again as much as carrying softened it.

    uv run --with pillow --with numpy --with numba python art/kit/smooth_units.py target/smooth [NAME...]    # five minutes for all
    cargo run --release -p spritegen -- pack                                                                  # three minutes

Run both after any change to `art/raw/units`, `art/raw/special`, or the figures in `art/blender`. The sheets are stored as compressed
texture blocks (BC3), which graphics cards read directly.

## Animals

`art/blender/wild.py` holds all but sheep and cow: a figure (`beast` for four legs, `bird` for two), its stride, and whether it strikes and gallops.
Two to a card, described in `skin` in `crates/spritegen/src/manifest.rs`; the prompt for animals says that they wear nothing, or the painter dresses them.
The herds wear a collar in the owner's colour. The painted card is laid over the figure, so no frame is painted by itself.

    blender -b -P art/blender/wild.py -- cards art/raw/units/paint NAME
    cargo run --release -p spritegen -- paint FIRST+SECOND
    blender -b -P art/blender/wild.py -- art/raw/units/paint art/raw/special NAME
    uv run --with pillow --with numpy --with numba python art/kit/smooth_units.py target/smooth NAME
    cargo run --release -p spritegen -- pack
    ageofnations --shot FILE --wild --map 24 --ticks 60      # at rest, hunted and eaten, those of one map

The game loads only the animals of the map, on a page of units of their own. What an animal is worth and how it behaves is one row each in `BASE` and
`BEASTS` (`crates/sim/src/data.rs`); which map has which is `fauna` in `crates/sim/src/beasts.rs`.

## Cutting up animals

`art/blender/butcher.py` adds a movement to figures painted before: villagers and captives kneel with knife and basket (`carve`), and every animal
that is eaten lies opened in four steps, from the first cut to bones on a flat hide (`carcass`). Only this movement is rendered and painted, with the finished
sheet as the painter's pattern; it lies in `art/raw/more` under the figure's name, and `smooth_units.py` joins it on behind the others.
A new animal for food needs only its name on that list, which it gets by itself from `WILDS`. Never mention villagers to the painter of a carcass, or he adds them.

    blender -b -P art/blender/butcher.py -- OUT [NAME...]      # paint as above; PAINTED/NAME.png and .txt go to art/raw/more

## Improved units

Improved units are in `art/blender/upgrades.py`: `GEAR` gives a unit of `units.py` or `specials.py` other clothes and another
mount, `PARTS` exchanges parts of an engine, elephant or wagon; the movement stays the same, so a sheet has the clips of the
unit named first. Render and paint as above; the sheets go to `art/raw/upgrade`. Each step needs another outline (helmet,
plume, shield, cloak, caparison) and brighter metal, because faces and trimmings do not show at the size of the game.
Patterns on cloth must be broad: the painter washes out small squares. A step that is also larger stands in `BIGGER` with its own scale.
