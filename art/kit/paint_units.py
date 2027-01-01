"""Paints over the rendered unit sheets (art/blender -> art/raw/units) without moving a limb.
  uv run --with pillow --with numpy python -I art/kit/paint_units.py SRC OUT WORK [plan | NAME...]
SRC holds NAME.png (8 rows of directions by all frames) and NAME.txt; OUT gets NAME.png of the same size and layout.
Safe to stop and start again: finished pictures in WORK are kept. AGAIN=1 goes on with the figures a finished run left plain."""
import sys, os, glob, json, subprocess, threading, shutil
from concurrent.futures import ThreadPoolExecutor
import numpy as np
from PIL import Image, ImageFilter, ImageDraw
SRC,OUT,WORK=map(os.path.abspath,sys.argv[1:4]); WANT=sys.argv[4:]; H=os.path.dirname(os.path.abspath(__file__)); SKY=(169,212,255); PW,PH=1536,1024
LOOK=[l for l in open(f'{H}/look.txt').read().split('\n') if l.strip()][0]; AGAIN=os.environ.get('AGAIN'); SLOTS=threading.Semaphore(int(os.environ.get('PAINTERS','8')))
WHO=dict(villager_m="peasant man, short brown hair and short beard, natural face, sleeveless wool tunic in the team colour over a linen shirt, leather belt, brown hose, ankle shoes",
 villager_f="peasant woman, natural face, linen headscarf with soft folds, linen shirt sleeves pushed up, wool bodice and skirt in the team colour, worn undyed linen apron, leather belt, ankle shoes",
 captive_m="poor captive labourer, thin tired man with unkempt hair and beard, patched undyed sackcloth, barefoot, narrow sash in the team colour",
 captive_f="poor captive labourer, thin tired woman with long dark hair, patched undyed sackcloth dress, barefoot, narrow sash in the team colour",
 militia="medieval swordsman, iron helmet over a mail coif, mail sleeves, surcoat in the team colour, round wooden shield, sword", spearman="medieval spearman, kettle hat, padded gambeson in the team colour, long spear",
 archer="medieval archer, dark green hood, tunic in the team colour, leather bracers, quiver, wooden bow", skirmisher="medieval skirmisher, leather jerkin, cap, clothes partly in the team colour, small round shield, javelin",
 longbowman="English longbowman, kettle hat, livery coat in the team colour, mail sleeves, very tall longbow", axe_thrower="Frankish warrior, blond hair and beard, bare arms, tunic in the team colour, throwing axe",
 berserk="Viking berserker, long red-brown beard, fur over the shoulders, kilt in the team colour, large axe", samurai="Japanese samurai, laced lamellar armour in the team colour, kabuto helmet, katana",
 repeater="Song dynasty crossbowman, lamellar vest, iron helmet, robe in the team colour, repeating crossbow", monk="monk, tonsure, coarse brown wool habit, narrow stole in the team colour, wooden staff with a simple gold ornament",
 scout="light scout on a brown horse, leather jerkin, cap, cloak in the team colour, sword", knight="knight in plate and mail with a great helm on a dark warhorse with caparison in the team colour, sword, shield",
 camel="camel rider on a dromedary, white turban, robe in the team colour, curved sword, round shield", horse_archer="horse archer on a chestnut horse, scale armour, conical helmet, sleeves and coat in the team colour, bow",
 cataphract="Byzantine cataphract, horse and rider in bronze scale armour, cape and plume in the team colour, mace", mangudai="Mongol horse archer on a dark horse, fur-trimmed coat in the team colour, pointed helmet, bow",
 mameluke="Mamluk on a pale camel with drapery in the team colour, gilded helmet, scimitar", sheep="woolly sheep, dense curly off-white fleece, dark face, small collar in the team colour", cow="brown and white cow, natural hide, collar in the team colour",
 ram="wheeled battering ram, roof of weathered planks and raw hides with stripes of cloth in the team colour, iron-headed log", mangonel="wheeled wooden mangonel, worn oak beams, ropes, iron fittings, small pennant in the team colour",
 trebuchet="counterweight trebuchet of worn oak beams, ropes, iron fittings, pennant in the team colour",
 brother_knight="heavily armoured crusading brother knight on foot, closed flat-topped steel great helm with a dark eye slit and brass cross bands, full mail, long surcoat in the team colour, long off-white wool cloak, off-white heater shield with a cross in the team colour, broad sword",
 reislaufer="Swiss mercenary pikeman of about 1500, wide black beret with ostrich plumes in the team colour and white, steel breastplate over a slashed and puffed doublet in the team colour, ochre hose, very long ash pike",
 schiltron_spearman="Scottish spearman of about 1300, steel kettle hat over a linen coif, red beard, long padded coat in the team colour, dull green and brown checked plaid across the chest, long ash spear held in both hands",
 janissary="Ottoman janissary, tall white felt cap whose flap falls down the back, gilt band, black moustache, long wool coat in the team colour with folds, crossed leather straps, yellow boots, long matchlock musket with brass bands",
 khevsur="Georgian mountain swordsman, full mail with a mail hood under a small steel skullcap, dark beard, wool tunic in the team colour with embroidered pale crosses, very small round black buckler with a steel rim, straight broadsword",
 chewa_warrior="Ethiopian highland warrior, dark brown skin, headband in the team colour with a crown of lion mane, lion fur collar, white cotton tunic and trousers, short cape and sash in the team colour, round hide shield with brass bosses, broad-bladed spear",
 urumi_fighter="South Indian Chola fighter, dark brown bare muscular chest, gold collar, black hair in a bun, headband, sash and wrapped cotton dhoti in the team colour, small round leather shield, urumi: a sword of several long thin springy steel ribbons",
 bamboo_archer="medieval Vietnamese archer, conical palm-leaf hat, black hair, short crossed cotton jacket and kilt in the team colour, dark trousers rolled to the knee, bare feet, quiver, tall bamboo bow",
 jaguar_warrior="Aztec jaguar warrior, full suit of spotted jaguar fur, his face looks out of the open jaws of a jaguar head helmet, loincloth and sash in the team colour, round feather shield, flat wooden club edged with black obsidian blades",
 sling_guard="Inca guard slinger, brown skin, wicker and copper helmet with a band and feathers in the team colour, knee-length woven tunic in the team colour with a pale chequered hem, gold disc on the chest, small square shield, woven sling with a stone",
 jinete="light Iberian horseman on a dapple grey horse, steel skullcap over a mail hood, short beard, linen sleeves, coat and saddlecloth in the team colour, heart-shaped leather shield, javelins on the back and one in the hand",
 druzhina_rider="Rus druzhina horseman on a pale grey horse, tall pointed steel helmet with mail, long brown beard, steel lamellar armour, cloak and long kite shield in the team colour, dark red saddlecloth, spear",
 winged_hussar="Polish winged hussar on a chestnut horse, burnished steel lobster-tail helmet, breastplate and shoulder plates, spotted leopard skin on the back, two tall curved wooden frames of white eagle feathers rising behind him, coat and saddlecloth in the team colour, very long lance with a pennon in the team colour",
 black_rider="Hungarian Black Army horseman on a black horse, blackened steel plate armour and lobster-tail helmet with a plume in the team colour, black cloak, sash, saddlecloth and shield in the team colour, curved sword",
 tuareg_raider="Tuareg raider on a sand-coloured dromedary, dark indigo veil and turban that leave only the eyes free, wide flowing robe and saddlecloth in the team colour, tall pale antelope-hide shield, javelins",
 mandekalu_rider="Mali Empire heavy horseman, dark brown skin, white turban with a bronze cap, thick quilted cotton coat in the team colour, brown horse in quilted cotton armour of squares in the team colour and cream, round hide shield, lance",
 sowar="Rajput horseman on a white Marwari horse with mail on its neck, turban in the team colour with a gold ornament, black beard, mail shirt, sash, coat skirts and saddlecloth in the team colour, round black shield with gold bosses, curved talwar",
 war_elephant="Persian war elephant, grey wrinkled hide, long ivory tusks, forehead cloth and large saddlecloth in the team colour with ochre borders, leather girths, wooden fighting tower with gilt knobs on the back, a spearman in scale armour and pointed helmet standing in it, a driver in a turban on the neck",
 ballista_elephant="Khmer war elephant, grey-brown wrinkled hide, long ivory tusks, forehead cloth and large saddlecloth in the team colour with ochre borders, leather girths, a wooden platform on the back with a large double-bow ballista, a bare-armed crewman behind it, a driver in a turban on the neck",
 war_wagon="Hussite war wagon, a wagon walled with thick weathered oak planks, iron-shod wheels, loopholes with cloths in the team colour, three crossbowmen in kettle hats and padded coats in the team colour standing inside, two draught horses, one brown and one dark, pennant in the team colour",
 hwacha="Korean hwacha rocket cart, two large iron-shod wooden wheels, a tilted dark wooden box with a grid of rocket arrows in front, side panels, lid cloth and small pennant in the team colour",
 scorpion="ancient wheeled torsion bolt thrower and its crew: a weathered oak carriage on two iron-shod spoked wheels, on it a stout wooden frame with two upright bundles of twisted pale rope between bronze washers, a wooden arm in each, a bowstring, a long wooden stock with a large iron-headed bolt, a winch at the back, a cloth and a small pennant in the team colour; two men in linen coifs, linen sleeves and tunics in the team colour stand behind it and push it or wind the winch",
 bombard_cannon="wheeled cannon of about 1450 and its crew: a heavy dark wrought-iron barrel built of staves and thick hoops, bedded in a weathered oak carriage on two iron-shod spoked wheels, grey stone balls behind the breech, a cloth on each side and a small pennant in the team colour; a gunner in a steel kettle hat and padded coat in the team colour with a burning slow match on a pole, and a helper in a linen coif and tunic in the team colour; no smoke, no fire, no sparks",
 hand_cannoneer="hand gunner of about 1420 on foot, steel kettle hat over a linen coif, short beard, thick quilted coat in the team colour with vertical stitched padding, sleeves of undyed quilted linen, leather powder bag on a strap, pale hose, brown boots, a hand cannon: a short thick dark iron barrel on the end of a long straight wooden pole; no smoke, no fire",
 eagle_warrior="Aztec eagle warrior, brown skin, close-fitting suit of white and dark brown eagle feathers, his face looks out of the open yellow beak of a white eagle head helmet with a crest of feathers, short cape of white feathers with dark brown bands, loincloth and sash in the team colour, bare brown legs, round shield quartered in the team colour and cream with a fringe of hanging feathers, short spear with a broad flat wooden blade edged with black obsidian",
 steppe_lancer="light steppe horseman on a dun horse with black mane and tail, tall pointed felt cap in the team colour with a thick brown fur brim, drooping black moustache, grey iron scale vest, long coat and sleeves and saddlecloth in the team colour, an extremely long thin lance held in both hands with a horsehair tuft in the team colour under its head",
 camel_archer="Arab archer on a brown dromedary, turban, sash and neck cloth in the team colour, dark beard, wide flowing off-white robe, quiver on the back, short curved bow, saddlecloth in the team colour with a pale border",
 battle_elephant="Indian battle elephant, grey wrinkled hide, long ivory tusks, plain grey iron scale armour over back, flanks and breast, a saddlecloth and a forehead cloth in the team colour, leather girths; a driver in a turban sits on the neck, behind him a warrior in a steel cap, brown leather scale vest and sleeves in the team colour sits astride a thick leather cushion and holds a spear; no tower",
 elephant_archer="Indian elephant with archers, grey wrinkled hide, ivory tusks, forehead cloth and large saddlecloth in the team colour with broad pale borders, leather girths, on the back a low open box of oak posts with walls of cloth in the team colour; two bare-armed archers in white turbans and ochre linen vests stand in it with bamboo bows, a driver in a turban in the team colour sits on the neck",
 trade_cart="medieval trader's two-wheeled wooden cart drawn by a brown mule with long ears, saddlecloth in the team colour, led by a bearded driver in a straw hat and a tunic in the team colour, the cart is EMPTY: bare planks and nothing on them but one small folded blanket in the team colour, no sacks, no barrels, no goods")
WHO.update(     # art/blender/upgrades.py
 man_at_arms="medieval man-at-arms, broad-brimmed steel kettle hat over a mail coif, mail sleeves and leggings, long surcoat in the team colour, heater shield in the team colour with one pale upright bar, sword",
 long_swordsman="late medieval swordsman in bright plate armour, pointed steel helmet with a shut visor and a short plume in the team colour, steel breastplate, surcoat skirt in the team colour, steel-rimmed pointed shield in the team colour with one pale cross bar, long sword",
 champion="medieval champion in full polished plate with large gilded shoulder plates, steel great helm with a gilt circlet and a tall plume in the team colour, long cloak in the team colour, very long two-handed sword with a gilt hilt, no shield",
 pikeman="medieval pikeman, conical steel helmet over a mail coif, steel breastplate over a padded coat in the team colour, mail sleeves, very long pike with a small pennon in the team colour",
 halberdier="late medieval halberdier in plate armour, steel helmet with a gilt comb and a plume in the team colour, steel breastplate, shoulder plates and hip plates, skirt in the team colour, heavy halberd",
 crossbowman="medieval crossbowman, steel kettle hat over a linen coif, padded coat in the team colour with linen sleeves, quiver, wooden crossbow",
 arbalester="late medieval arbalester, pointed open steel helmet with a plume in the team colour, steel breastplate and shoulder plates over mail, coat in the team colour, a large standing shield in the team colour with a pale stripe carried on the back, heavy crossbow",
 elite_skirmisher="veteran skirmisher, conical steel helmet with a plume in the team colour, iron scale vest, short cloak and sleeves in the team colour, tall steel-rimmed shield in the team colour with a pale cross, javelin",
 heavy_horse_archer="heavy horse archer, gilded conical helmet with a plume in the team colour, bright scale armour, cloak in the team colour, chestnut horse in bright steel scale armour with a cloth and a tuft in the team colour, bow",
 light_cavalry="light cavalryman on a bay horse, conical steel helmet with a plume in the team colour, mail shirt, cloak and saddlecloth in the team colour, small round shield in the team colour and white, sword",
 hussar="hussar on a dapple grey horse, dark fur cap with tall white feathers, spotted leopard skin on the back, coat and long saddlecloth in the team colour with a leopard skin over the saddle, long curved sabre",
 cavalier="cavalier in bright plate, steel great helm with a large plume in the team colour, shield in the team colour with a pale cross, bay warhorse with steel armour on head, neck and chest and a long striped caparison in the team colour and white, sword",
 paladin="paladin in polished plate with large gilded shoulder plates, steel great helm with a gilt crown and a tall white plume, long cloak in the team colour, white gilt-rimmed shield with a cross in the team colour, white warhorse in bright steel scale armour with a gilt chest plate over a caparison in the team colour, long sword",
 heavy_camel="heavy camel rider, gilded spiked helmet wrapped in a turban in the team colour, bright scale armour, white cloak, round shield in the team colour and gold, dromedary with steel scale armour on neck and back over a cloth in the team colour, curved sword",
 covered_ram="wheeled battering ram under a heavy roof of riveted dark iron plates with two broad strips of cloth in the team colour, plank sides, thick log with a large iron head and a gilt tip, small pennant in the team colour",
 heavy_mangonel="heavy wheeled mangonel of worn oak beams with dark riveted iron bands and plates on every joint, a plank shield in front with stripes in the team colour, two small pennants in the team colour",
 siege_ram="huge wheeled battering ram under a roof of riveted dark iron plates with broad strips of cloth in the team colour, round shields in the team colour and cream with gilt rims on the roof, iron spikes along the ridge, hanging iron skirts, the log ends in a bronze ram's head with large curled gilt horns, two pennants in the team colour",
 siege_onager="huge wheeled onager of heavy worn oak beams with dark riveted iron bands on every joint, plank walls, a spoked hand wheel on each side of the winch, tall uprights with gilt caps and a banner in the team colour between them, a spiked plank shield in front with stripes in the team colour, iron bucket with a large round stone, pennants in the team colour",
 heavy_scorpion="heavy wheeled torsion bolt thrower and its crew: oak carriage on two iron-shod spoked wheels, a frame plated with dark riveted iron with gilt caps on two upright bundles of twisted rope, a wooden arm with iron bands in each, bowstring, long stock with a large iron-headed bolt, a plank shield in front with stripes in the team colour, two pennants in the team colour; two men in steel kettle hats, mail sleeves, steel breastplates and tunics in the team colour behind it",
 heavy_camel_archer="heavy camel archer, gilded pointed helmet with a plume wrapped in a turban in the team colour, bright scale armour, gilt shoulder guards, cloak and coat in the team colour, curved red bow, brown dromedary with gilded scale on the neck and steel scale on the back over a cloth in the team colour with a gilt hem",)
WHO.update({"elite_"+k:"veteran of this kind: "+v for k,v in dict(
 longbowman="pointed open steel helmet with a plume in the team colour, steel breastplate and shoulder plates over the livery coat in the team colour, very tall longbow",
 axe_thrower="gilded helmet with a plume in the team colour and a mail neck guard, steel scale vest, thick brown fur cape",
 berserk="grey wolf fur cap with a steel nose guard, long grey wolf pelt, mail shirt, gold neck ring, kilt in the team colour, huge bright axe",
 samurai="black and gilt armour laced in the team colour, kabuto with tall gilt horns, a narrow flag in the team colour on a pole on the back, katana",
 repeater="gilded helmet with a large plume in the team colour, bright scale vest, gilt shoulder guards, cloak in the team colour",
 cataphract="horse and rider in bright steel scale with gilded neck and chest armour, gilded helmet with a large plume, long cloak and saddlecloth in the team colour, mace",
 mangudai="gilded pointed helmet with a plume in the team colour and a fur rim, bright scale armour, cloak in the team colour, dark horse in steel scale armour with a cloth in the team colour",
 mameluke="white turban around a gilded helmet with a plume in the team colour, gilded scale armour, long cloak in the team colour, pale camel with gilded scale on neck and back over drapery in the team colour",
 brother_knight="steel great helm with a gilt crown, steel shoulder and leg plates, long white cloak, gilt-rimmed white shield with a cross in the team colour",
 reislaufer="beret with tall feathers in the team colour and white, steel breastplate, arm, shoulder and hip plates over a doublet in the team colour, very long pike with a pennon in the team colour",
 schiltron_spearman="pointed open steel helmet with a plume in the team colour, steel breastplate and shoulder plates, mail sleeves, checked plaid, long spear with a pennon in the team colour",
 janissary="tall white felt cap with upright feathers in the team colour and white, gilded breastplate over mail, brown fur collar, long coat in the team colour, matchlock musket",
 khevsur="gilded helmet with a plume in the team colour over a mail hood, bright scale armour, long cloak in the team colour, small round shield in the team colour, broadsword",
 chewa_warrior="large lion mane crown with tall feathers in the team colour and white, gilded scale breastplate, long cloak in the team colour, large round shield in gold and the team colour, spear",
 urumi_fighter="gilt crown, gilded breastplate and shoulder guards, dhoti and sash in the team colour, round shield in the team colour and gold, sword of several long thin steel ribbons",
 bamboo_archer="conical palm-leaf hat with a gilt tip and a plume in the team colour, dark red lamellar vest with shoulder guards in the team colour, kilt in the team colour, tall bamboo bow",
 jaguar_warrior="full jaguar suit and jaguar head helmet with a great fan of long feathers in the team colour and dark green behind the head, gold collar, round shield in the team colour and gold, obsidian-edged club",
 sling_guard="helmet with a tall fan of feathers in the team colour and white, gilded breastplate, cloak and tunic in the team colour, square gilded shield, woven sling",
 jinete="steel cap with a plume in the team colour, steel breastplate, white cloak, heart-shaped white shield with a cross in the team colour, grey horse with a long cloth in the team colour and a gold saddlecloth, javelins",
 tuareg_raider="dark indigo veil with a narrow gilt circlet, white robe, long cloak in the team colour, tall white shield with a cross in the team colour, pale camel with cloths in the team colour and gold, javelins",
 druzhina_rider="tall gilded pointed helmet with a plume in the team colour, gilded lamellar armour, long cloak in the team colour, kite shield in the team colour with a gold cross, pale grey horse in bright steel scale, spear",
 winged_hussar="gilded helmet with a plume in the team colour, steel breastplate, gilded shoulder plates, leopard skin, two tall frames of white eagle feathers, pale grey horse with steel head and neck armour and cloths in the team colour and gold, very long lance with a pennon in the team colour",
 black_rider="blackened plate armour with gilded shoulder plates, black helmet with a large plume in the team colour, long cloak in the team colour, black horse in blackened steel armour with a saddlecloth in the team colour, curved sword",
 mandekalu_rider="white turban around a gilded spiked helmet with a large plume in the team colour, gilded breastplate, cloak in the team colour, brown horse in thick quilted cotton armour with broad upright stripes in the team colour and cream, neck cover in the team colour, gilt chest plate, round shield in the team colour and gold, lance",
 sowar="turban in the team colour with upright gold and white feathers, gilded breastplate, bright scale sleeves, cloak in the team colour, white horse in steel scale armour with a cloth in the team colour and gilded neck armour, curved talwar",
 war_elephant="grey elephant with gilded scale on the brow, steel scale on the breast, iron-shod tusks and a plume in the team colour, large saddlecloth in the team colour, wooden tower, a spearman with gilded helmet, plume and cloak in the team colour, a driver in gilded scale",
 ballista_elephant="grey-brown elephant with gilded scale on the brow, steel scale on the breast, iron-shod tusks and a plume in the team colour, saddlecloth in the team colour, platform with a large double-bow ballista, crewman in scale vest and gilded helmet",
 eagle_warrior="white eagle head helmet with open yellow beak and a great fan of long feathers in the team colour and white behind it, suit of white and brown eagle feathers, gold collar and gold disc on the breast, long feather cloak of white, the team colour and gold, round shield in the team colour and gold with a fringe of feathers, short spear with a broad wooden blade edged with black obsidian",
 steppe_lancer="steppe horseman in bright steel scale armour with gilt shoulder guards, gilded pointed helmet with a fur rim and a plume in the team colour, cloak in the team colour, black horse in bright steel scale armour with a saddlecloth in the team colour and a gilt chest plate, an extremely long thin lance held in both hands with a horsehair tuft in the team colour",
 battle_elephant="grey elephant with gilded scale on the brow, steel scale on the breast, iron-shod tusks and a plume in the team colour, a long saddlecloth in the team colour with a broad gold hem, a driver in gilded scale on the neck, behind him a warrior in a gilded helmet with a plume sits astride a leather cushion with a spear, a square flag in the team colour on a pole behind him, no tower",
 elephant_archer="grey elephant with gilded scale on the brow, steel scale on the breast, iron-shod tusks and a plume in the team colour, large saddlecloth in the team colour with pale borders, a box with walls of cloth in the team colour hung with small round red and cream shields, gilt knobs and two pennants in the team colour, two archers in bright scale vests and gilded helmets with bamboo bows, a driver in gilded scale",
 war_wagon="war wagon walled with dark riveted iron plates, loopholes with cloths in the team colour, three crossbowmen in pointed steel helmets with plumes in the team colour, two draught horses, two long pennants in the team colour",
 hwacha="rocket cart with dark red lacquered beams, tilted wooden box with a grid of rocket arrows, side panels and lid cloth in the team colour, two long pennants in the team colour",
).items()})
# Movements added to figures painted before, art/blender/butcher.py: what they show, beside who it is.
ADDED=dict(carve="The person KNEELS on both knees on the ground and cuts up an animal that is NOT shown: a short knife with a wooden grip in the right hand; on the ground beside the knees a small round wicker basket with cuts of raw meat in it (muted dark red with pale fat, not apples or tomatoes); in some frames the left hand lifts a piece of raw meat",
 carcass="ONLY the dead animal, NO people, no hands and no tools anywhere: it lies on its side, partly butchered, in the sober manner of a classic strategy game: hide laid open, muted brownish brick-red meat (never pink, purple or magenta) with pale fat, bone-coloured ribs and spine. From the first to the last of every four frames there is less meat, until only ribs, spine, legs, head and the flat empty hide are left. No blood, no entrails, nothing on the ground")
WHO.update(goat="shaggy farm goat, long cream and brown hair, curved horns, collar in the team colour", pig="pink farm pig with dark patches, collar in the team colour", turkey="dark bronze turkey, bare red head, band in the team colour round the neck", llama="woolly cream llama, collar in the team colour",
 buffalo="dark grey water buffalo, long swept-back horns, collar in the team colour", deer="red deer stag, brown coat, antlers", ibex="grey-brown ibex, very long ridged curved horns", zebra="black and white striped zebra", ostrich="ostrich, black and white feathers, long bare neck and legs", boar="wild boar, dark bristly hair, short tusks", elephant="wild elephant, wrinkled grey-brown hide, tusks", bear="brown bear, thick dark brown fur")
WHO.update(     # art/blender/later.py
 king="medieval king on foot, golden crown with a dark red velvet lining, grey beard, long ivory damask robe down to the ground with gold borders, short white ermine collar with black tails, gold chain, very long plain cloak in the team colour, golden sceptre",
 petard="medieval sapper, brown leather coif, short beard, tunic in the team colour over linen sleeves, leather belt, brown hose and boots, carries in both arms before the chest a heavy oak powder keg with dark iron hoops and a short burning fuse",
 siege_tower="tall wheeled wooden siege tower, weathered grey-brown oak planks, heavy beams at the corners, four iron-shod wheels, raw brown hides hung over the planks, one broad cloth in the team colour on the back and on both sides, a notched parapet, two small pennants in the team colour, a plank drawbridge in front held by two ropes; the last frames show it broken down",)
LADEN='goods on the cart: linen sacks, an oak barrel, a chest, rolled cloth in the team colour'
ORDER=[n for n in WHO if os.path.exists(f'{SRC}/{n}.txt')]
def load(n):
    t=open(f'{SRC}/{n}.txt').read().split('\n'); w,h,_=map(int,t[1].split()[1:]) if t[1].startswith('cell') else [int(v) for l in t if l.startswith('cell') for v in l.split()[1:]]
    im=Image.open(f'{SRC}/{n}.png').convert('RGBA'); clips=[(l.split()[1],int(l.split()[2])) for l in t if l.startswith('clip')]; assert im.size==(w*sum(c for _,c in clips),h*8),(n,im.size); return im,w,h,clips
def added(n): return [l.split()[1] for l in open(f'{SRC}/{n}.txt') if l.startswith('clip') and l.split()[1] in ADDED]
def known(n):
    """An added movement is painted after the figure's finished sheet."""
    old=next((f for d in ('units','special') if os.path.exists(f:=f'{H}/../raw/{d}/{n}.png')),None) if added(n) else None
    if not old: return None
    w,h=load(n)[1:3]; s=Image.open(old); r=Image.new('RGBA',(w*4,h),SKY+(255,)); os.makedirs(f'{WORK}/{n}',exist_ok=True); f=f'{WORK}/{n}/known.png'
    for i,d in enumerate((1,2,7,4)): r.alpha_composite(s.crop((0,d*h,w,d*h+h)).convert('RGBA'),(i*w,0))
    r.convert('RGB').resize((w*12,h*3),Image.LANCZOS).save(f); return f
def pictures(im,w,h,cells):
    """Every picture has a crop of its own, so that a long lance costs only the directions it shows in."""
    A=np.asarray(im)[...,3]>20; out=[]
    while cells:
        for g in ((8,4),(8,3),(7,4),(6,4),(6,3),(5,3),(4,3),(4,2),(3,2)):
            part=cells[:g[0]*g[1]]; occ=np.zeros((h,w),bool)
            for x,d in part: occ|=A[d*h:d*h+h,x*w:x*w+w]
            ys,xs=np.nonzero(occ); b=(max(0,xs.min()-5),max(0,ys.min()-5),min(w,xs.max()+6),min(h,ys.max()+6))
            if min(PW/g[0]/(b[2]-b[0]),PH/g[1]/(b[3]-b[1]))>=1.6: break
        out.append((*g,b,part)); cells=cells[len(part):]
    return out
def plan(n):
    """Pictures as (columns, rows, crop box in the cell, [(column, direction)...]); each picture gets the grid that suits its size."""
    im,w,h,clips=load(n); out=[]; run=[]; c=0
    for name,k in clips:
        kind=name
        if not run or run[-1][0]!=kind: run.append((kind,[]))
        run[-1][1].extend((c+f,d) for d in range(8) for f in range(k)); c+=k
    for _,cells in run: out+=pictures(im,w,h,cells)
    return im,w,h,out
def place(g,i): cols,rows,b,_=g; z=min(PW/cols/(b[2]-b[0]),PH/rows/(b[3]-b[1])); W,H_=round((b[2]-b[0])*z),round((b[3]-b[1])*z); return round((i%cols+.5)*PW/cols-W/2),round((i//cols+.5)*PH/rows-H_/2),W,H_
def cut(im,w,h,g,i): x,d=g[3][i]; b=g[2]; return im.crop((x*w+b[0],d*h+b[1],x*w+b[2],d*h+b[3]))
def paint(n,k,im,w,h,g,ref,tries=3):
    D=f'{WORK}/{n}/{k:02d}'; os.makedirs(D,exist_ok=True); done=f'{D}/ok.png'
    if os.path.exists(done): return done
    if AGAIN and os.path.exists(f'{D}/log'): return None     # it had its tries: its figures go into other company
    G=Image.new('RGBA',(PW,PH),SKY+(255,))
    for i in range(len(g[3])): x,y,W,H_=place(g,i); c=cut(im,w,h,g,i).resize((W,H_),Image.LANCZOS); G.alpha_composite(c,(x,y))
    G.convert('RGB').save(f'{D}/guide.png'); args=['-i',f'{D}/guide.png']
    if ref: shutil.copy(ref,f'{D}/reference.png'); args=['-i',f'{D}/guide.png','-i',f'{D}/reference.png']
    who=WHO[n].split('the cart is EMPTY')[0]+LADEN if n=='trade_cart' and 12<=g[3][0][0]<20 else WHO[n]     # the clip of the full cart
    who+=''.join('. '+ADDED[c] for c in added(n))
    m=len(g[3]); ask=f"""Use the built-in image_gen tool exactly once, with the attached picture{'s as its input images' if ref else ' as its input image'}, then copy the generated file to ./paint.png. If you cannot see the attached picture{'s' if ref else ''}, open ./guide.png{' and ./reference.png' if ref else ''} with your view_image tool first. Do not write code, do not post-process, do nothing else. Image prompt: {LOOK} THE FIRST ATTACHED PICTURE IS THE EXACT GEOMETRY: {m} separate frames of the same subject in a grid of {g[0]} columns and {g[1]} rows{'' if m==g[0]*g[1] else ' (the last cells are empty and stay empty)'}. Paint a finished, detailed figure over each one in place: same position, same size, same outline, same limb positions, same turn of head and body, same tools and weapons, for every single figure. Do not move, straighten, enlarge, swap or repeat any figure; figures that lie fallen stay fallen. Many figures fill only a part of their cell: keep all the empty room around them, never enlarge or centre them. {'THE SECOND PICTURE shows the finished look of the very same subject: same face, clothes, colours and materials, but take no pose from it. ' if ref else ''}Subject: {who}. Real adult proportions, natural skin, hair, fur, wool, leather, wood and metal with fine folds and wear, muted natural colours. Everything that is magenta in the guide is the team colour: clean pure magenta (#FF00FF), never crimson, shaded only by folds and light; no magenta anywhere else. The plain light blue backdrop becomes fully transparent; no ground, no shadow on the ground, no text. Landscape 1536x1024."""
    for t in range(tries):
        p=f'{D}/paint.png'
        if t==0 and not os.path.exists(p): continue      # try 0: a picture left by an earlier run
        if t and os.path.exists(p): os.remove(p)
        with SLOTS:
            try: r=t and subprocess.run(['codex','exec','--ephemeral','--skip-git-repo-check','-s','workspace-write','-C',D,*args,'-'],input=ask,text=True,capture_output=True,timeout=900); t and open(f'{D}/log','w').write(r.stdout[-3000:]+r.stderr[-3000:])
            except subprocess.TimeoutExpired: continue
        if os.path.exists(p):
            a=Image.open(p).convert('RGBA').resize((PW,PH),Image.LANCZOS); s=score(a,im,w,h,g)
            if s<.97: a=align(a,G); s=score(a,im,w,h,g)
            print(f'{n} {k:02d} try {t}: match {s:.3f}',flush=True)
            if s>.93: a.save(done); return done
            if tries==2 and t:             # mending: whatever figures came out well are kept
                well=[i for i,v in enumerate(figures(a,im,w,h,g)) if v>.9]; json.dump(well,open(f'{D}/well.json','w')); a.save(done); return done
    print(f'{n} {k:02d} FAILED, keeps the plain render',flush=True); return None
def alpha(a): return np.clip((np.asarray(a).astype(float)[...,3]/255-.25)/.65,0,1)
def align(a,G):
    """The painter sometimes shifts or stretches the whole picture a little: lay it back on the guide."""
    W,H_=384,256; g=np.asarray(G.convert('RGB').resize((W,H_))).astype(int); g=np.abs(g-np.array(SKY)).sum(-1)>40; T=np.fft.rfft2(g); best=(0,)
    for kx in np.arange(.94,1.061,.01):
        for ky in np.arange(.94,1.061,.01):
            z=(round(W*kx),round(H_*ky)); q=Image.new('L',(W,H_)); q.paste(a.getchannel('A').resize(z),((W-z[0])//2,(H_-z[1])//2)); q=np.asarray(q)>140
            c=np.fft.fftshift(np.fft.irfft2(T*np.conj(np.fft.rfft2(q)),g.shape))[H_//2-20:H_//2+21,W//2-20:W//2+21]; i=np.unravel_index(c.argmax(),c.shape); v=c.max()/(g.sum()+q.sum()-c.max())
            if v>best[0]+1e-3: best=(v,z,i[1]-20,i[0]-20)
    if not best[0]: return a
    _,z,dx,dy=best; k=PW//W; o=Image.new('RGBA',(PW,PH)); o.paste(a.resize((z[0]*k,z[1]*k),Image.LANCZOS),((PW-z[0]*k)//2+dx*k,(PH-z[1]*k)//2+dy*k)); return o
def score(a,im,w,h,g):
    return float(np.percentile(figures(a,im,w,h,g),8))    # one badly placed figure must not hide among good ones
def figures(a,im,w,h,g):
    A=alpha(a)>.5; r=[]; C=np.asarray(a).astype(int); pink=lambda q:(np.minimum(q[...,0],q[...,2])-q[...,1]>.12*q[...,:3].max(-1))&(q[...,3]>128)&(q[...,0]>40)
    for i in range(len(g[3])):
        x,y,W,H_=place(g,i); q=np.asarray(cut(im,w,h,g,i).resize((W,H_),Image.LANCZOS)).astype(int); G=q[...,3]>128; P=A[y:y+H_,x:x+W]
        if pink(q).sum()>.04*G.sum() and pink(C[y:y+H_,x:x+W]).sum()<.2*pink(q).sum(): r.append(0); continue      # clothes in another colour than the team's
        r.append(1-((G&(grow(P,7)==0)).sum()+(P&(grow(G,7)==0)).sum())/max(1,G.sum()))   # three pixels of outline are allowed
    return r
def grow(m,k): return np.asarray(Image.fromarray((m*255).astype('uint8')).filter(ImageFilter.MaxFilter(k)))/255.
def finish(n,im,w,h,P,files):
    out=np.asarray(im).copy()
    for g,f in zip(P,files):
        if not f: continue
        S=Image.open(f).convert('RGBA')
        well=f'{os.path.dirname(f)}/well.json'; well=json.load(open(well)) if os.path.exists(well) else range(len(g[3]))
        for i in well:
            cx,d=g[3][i]; x,y,W,H_=place(g,i); b=g[2]; G=np.asarray(cut(im,w,h,g,i).resize((W,H_),Image.LANCZOS)).astype(float); ga=G[...,3]/255; best=(-1,)
            for dy in range(-5,6):
                for dx in range(-5,6):
                    p=S.crop((x+dx,y+dy,x+dx+W,y+dy+H_)) if (dx,dy)!=(0,0) else S.crop((x,y,x+W,y+H_)); v=alpha(p)>.5; v=((ga>.5)&v).sum()/max(1,((ga>.5)|v).sum())
                    if v>best[0]+1e-4: best=(v,p)
            p=np.asarray(best[1]).astype(float); pa=alpha(best[1])*np.clip(grow(ga>.4,5),0,1); c=p[...,:3]
            fill=(ga>.5)&(np.asarray(Image.fromarray(((pa>.4)*255).astype('uint8')).filter(ImageFilter.MaxFilter(3)))==0); c=np.where(fill[...,None],G[...,:3],c); pa=np.where(fill,ga,pa)   # thin spears the painter lost
            pink=lambda q:np.clip(((np.minimum(q[...,0],q[...,2])-q[...,1])/np.maximum(q[...,:3].max(-1),1)-.04)/.14,0,1); team=grow(pink(G)*(ga>.4)>.5,5); cloth=np.asarray(Image.fromarray(((pink(G)*(ga>.9)>.8)*255).astype("uint8")).filter(ImageFilter.MinFilter(3)))/255; m=np.maximum(pink(c)*team,cloth)[...,None]; stray=(pink(c)*(1-team))[...,None]
            v=c.max(-1,keepdims=True); c=c*(1-m)+v*np.array((1,.06,1))*m; l=c.mean(-1,keepdims=True)*np.array((1.02,1,.95)); c=c*(1-stray)+l*stray
            q=np.dstack([c,pa*255]).clip(0,255).astype('uint8'); q=np.asarray(Image.fromarray(q,'RGBA').resize((b[2]-b[0],b[3]-b[1]),Image.BOX if W>(b[2]-b[0])*1.9 else Image.LANCZOS)).astype(float)   # Pillow weighs colours by their alpha itself
            cell=out[d*h+b[1]:d*h+b[3],cx*w+b[0]:cx*w+b[2]]; cell[:]=q.clip(0,255)
    os.makedirs(OUT,exist_ok=True); Image.fromarray(out).save(f'{OUT}/{n}.png'); shutil.copy(f'{SRC}/{n}.txt',f'{OUT}/{n}.txt'); print(f'{n} DONE {sum(map(bool,files))}/{len(files)}',flush=True)
def show(n,g,f):
    """Four figures of a good picture show the others who this is."""
    if not f: return None
    ref=f'{WORK}/{n}/ref.png'; s=Image.open(f); m=len(g[3]); c=[s.crop((x,y,x+W,y+H_)) for x,y,W,H_ in (place(g,i) for i in (0,m//3,2*m//3,m-1))]; r=Image.new('RGBA',(sum(q.width for q in c)+20,c[0].height),SKY+(255,)); x=0
    for q in c: r.alpha_composite(q,(x,0)); x+=q.width+5
    r.convert('RGB').resize((r.width*2,r.height*2),Image.LANCZOS).save(ref); return ref
def unit(n):
    im,w,h,P=plan(n); old=known(n); first=paint(n,0,im,w,h,P[0],old); ref=show(n,P[0],first) or old
    with ThreadPoolExecutor(16) as e: rest=list(e.map(lambda t:paint(n,t[0],im,w,h,t[1],ref),list(enumerate(P))[1:]))
    ref=ref or next((show(n,g,f) for g,f in zip(P[1:],rest) if f),None)
    F=[first]+rest; left=[c for g,f in zip(P,F) if not f for c in g[3]]
    for turn in range(1,16):            # figures that failed go into new pictures, in other company
        if not left or not ref: break
        G=pictures(im,w,h,left); left=[]
        with ThreadPoolExecutor(16) as e: new=list(e.map(lambda t:paint(n,100*turn+t[0],im,w,h,t[1],ref,2),enumerate(G)))
        for g,f in zip(G,new):
            well=f and f'{os.path.dirname(f)}/well.json'; ok=[] if not f else json.load(open(well)) if os.path.exists(well) else range(len(g[3])); left+=[c for i,c in enumerate(g[3]) if i not in ok]
        P+=G; F+=new
    print(f'{n} figures left plain: {len(left)}',flush=True); finish(n,im,w,h,P,F)
if WANT==['plan']:
    T=0
    for n in ORDER: P=plan(n)[3]; T+=len(P); print(n,len(P),[(g[0],g[1],round(min(PW/g[0]/(g[2][2]-g[2][0]),PH/g[1]/(g[2][3]-g[2][1])),2)) for g in P][:9])
    print('pictures',T); sys.exit()
names=WANT or ORDER
def safe(n):
    try: unit(n)
    except Exception as e: import traceback; traceback.print_exc(); print(n,'ERROR',e,flush=True)
with ThreadPoolExecutor(8) as e: list(e.map(safe,names))
