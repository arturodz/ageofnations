"""Makes the soundtrack with Lyria 4 through OpenRouter. The key comes from the Keychain and is never printed.
songs.py OUTDIR name... | all   (skips songs that exist; refuses to pass the budget)"""
import base64, concurrent.futures as cf, json, os, subprocess, sys, threading, time, urllib.request, urllib.error
OUT = sys.argv[1]; os.makedirs(OUT, exist_ok=True)
LEDGER = os.path.join(OUT, "ledger.jsonl"); BUDGET = 2.4; PRICE = 0.10
lock = threading.Lock()
BASE = "Original soundtrack music for a historical strategy game set in the Middle Ages, recorded live by real musicians. It must be unmistakable within five seconds which part of the world this is. Raw, characterful and human, never generic film or fantasy music. No synthesizers, no drum kit, no electric instruments, no trailer booms. "
FREE = "Voices only as wordless chanting, humming, calls or open vowels: no lyrics, no understandable words, no solo pop singing. "
# peace: the first age and the sea; rise: a growing town; power: the last age and marches; war: battle; siege: our own town is attacked.
SONGS = {
 "west_peace": "A market day in a medieval French town. A cheeky estampie dance on shawm, hurdy-gurdy and bagpipe, tabor and pipe, fiddles sawing in parallel fifths, foot stamps on wooden boards, a tavern crowd humming along on the refrain and laughing. Mixolydian mode, bouncing six-eight. Rustic, tipsy, sunny. 118 beats per minute.",
 "west_rise": "A cathedral town is being built and everybody believes in it. A big hearted, unforgettable melody that starts on one fiddle and a hammer rhythm on stone, is picked up by shawms, bagpipe and hurdy-gurdy, then by the whole town in broad wordless singing with ringing church bells, big tabors and stamping feet. Each round climbs higher and lifts the chest. Mixolydian mode, major and bright. Hopeful, proud, unstoppable. 112 beats per minute.",
 "west_power": "Latin Christendom at its height, inside a great stone cathedral with a long natural echo. Low male monks in unison plainchant on open vowels, answered by parallel fifths in early organum, a small medieval pipe organ holding drones, hand bells and one deep church bell, then vielles and a solemn slow drum. Dorian mode, free chant rhythm that settles into a slow procession. Sacred, austere, awe-inspiring.",
 "west_war": "Crusading knights ride at dawn. Dark low monks chanting a Dies-irae-like line of their own in Phrygian mode over a grinding organ drone, church bells ringing alarm, massed nakers and field drums like hooves, blaring straight trumpets and shawms, swelling with every verse. Fanatic, grim, relentless. 138 beats per minute.",
 "west_siege": "Trebuchets hammer a castle wall through the night. DRUMS LEAD: huge field drums and nakers in a brutal, swinging four-stroke pattern, answered by creaking timber, chains and the crash of stones in rhythm, a hurdy-gurdy grinding one low riff, war horns, soldiers heaving with wordless grunts on every pull. Phrygian mode. Sweaty, menacing, with an irresistible groove. 104 beats per minute.",
 "north_peace": "Evening in a Norse longhouse with snow outside and a fire inside. A hypnotic, rolling tagelharpa riff, wooden flute dancing above it, jaw harp twanging, mugs and hands beating the table, a warm group of men and women humming the tune and answering each other. Dorian mode. Snug, rough, merry. 104 beats per minute.",
 "north_rise": "The longship is launched and the whole clan cheers. A soaring tagelharpa and nyckelharpa melody over galloping frame drums, birch lurs blazing like sunrise over the fjord, axes knocking the beat on wood, men and women singing one huge wordless refrain together that rises every time it returns. Dorian mode turning bright. Salt wind, pride, goosebumps. 116 beats per minute.",
 "north_power": "The Norse and Slavic north: cold fjords, birch forests, longships drawn up on the shore. Deep horse-hide frame drums in a heavy stamping pulse, bone flute, birch-bark lur horns calling across the water, tagelharpa bowed lyre with a rough drone, jaw harp, low throat-singing and a gruff group of men chanting in rhythm like rowers. Aeolian mode, dark, windswept, stubborn and proud. 92 beats per minute.",
 "north_war": "A Viking raid out of the fog. Shield walls beaten with axes, enormous horse-hide drums, lur horns moaning, a scraped bowed-lyre riff like a saw, growling throat singing and a horde of men grunting in rhythm. Phrygian, primitive, trance-like, unstoppable. 132 beats per minute.",
 "north_siege": "Northmen batter a gate with a ram. DRUMS LEAD: a wall of giant horse-hide drums striking like the ram itself, slow, heavy and swaying, axes on shields filling the gaps, chains, one bowed lyre scraping a savage riff, a deep growling throat singer, men roaring on each blow. Every half minute the drums break loose into a wild double-time. Dark, muddy, thrilling. 96 beats per minute.",
 "east_peace": "A bazaar in medieval Damascus and Constantinople at dusk. Oud with quick risha ornaments, breathy ney, qanun tremolos, kemenche sliding between quarter tones, darbuka and riq in a proud maqsum rhythm with finger cymbals, all playing the same melody in loose heterophony, each with its own ornaments. Maqam Hijaz with real quarter-tone maqam colours and a short unmeasured oud taqsim opening. Sensuous, clever, busy. 98 beats per minute.",
 "east_rise": "A caravan city rises out of the desert. A swaggering, unforgettable melody in maqam Ajam and Rast with warm quarter tones: oud and qanun sparkle, kemenche sings it higher, then ney, darbukas, riq and big frame drums in a galloping rhythm, zaghareet calls and a wordless refrain by the whole bazaar with handclaps. Every verse opens wider like a gate. Radiant, clever, triumphant. 114 beats per minute.",
 "east_power": "The sultan's court under a great dome. A whirling Sufi ceremony: solo ney with much breath, then kudum drums in a slow turning rhythm of ten beats, rebab and qanun, men repeating a deep wordless breath-like chant that circles and slowly rises. Maqam Bayati with quarter tones. Mystical, dizzying, vast. 70 beats per minute.",
 "east_war": "The Janissary band marches at the walls of a city. Shrill massed zurnas in unison, huge davul drums, kettledrums on camels, crashing cymbals and jingling crescent bells, the heavy swaying step of two forward and one back, soldiers roaring short wordless answers. Maqam Hijaz. Proud, terrifying, glittering. 112 beats per minute.",
 "east_siege": "The great siege of a city with a thousand years of walls. DRUMS LEAD: colossal kös kettledrums and davuls in a rolling limping nine-beat rhythm, iron cymbals, darbuka fire on top, zurnas wailing over the smoke in maqam Hijaz, sappers striking picks in time underground, a line of men in a low wordless breathing chant. Pressure that keeps building and never lets go. Smoky, feverish, grand. 100 beats per minute.",
 "africa_peace": "West Africa in the time of the Mali Empire, outdoors in a village square. A djembe and dunun ensemble with bell pattern in interlocking twelve-eight polyrhythm, balafon with buzzing gourds playing rolling ostinatos, kora runs like water, handclaps, shekere, and a joyful call and response between a leading voice and a group of women and men on open vowels. Swinging, warm, danceable, sunlit, full of life. 112 beats per minute.",
 "africa_rise": "The city on the Niger grows and dances about it. A dazzling kora and balafon riff that will not leave the head, ngoni bass bouncing under it, djembe and dunun joining layer by layer, iron bells, handclaps, women in a radiant wordless refrain answered by the whole market, ending in a jubilant full-ensemble chorus. Major pentatonic, twelve-eight swing. Sunlit, generous, euphoric. 120 beats per minute.",
 "africa_power": "A griot praises the emperor of Mali as he arrives with a thousand camels. Two koras in cascading runs, big balafon in a proud slow groove, ngoni bass line, dunun drums and iron bell, royal side-blown ivory horns, and a dignified group of women singing long open vowels in parallel thirds. Regal, golden, generous. 88 beats per minute.",
 "africa_war": "Mandinka and Zande warriors run into battle. Ferocious djembe solo over dunun and sangban cross-rhythms, sabar sticks cracking, whistles, ankle bells, iron bells at double speed, talking drum bending its pitch, a mass of warriors in short call and response on open vowels. Breathless, sweating, exhilarating. 156 beats per minute.",
 "africa_siege": "War drums speak to a walled city at night. DRUMS LEAD: royal bara and dunun bass drums in a stalking, heavy twelve-eight groove, talking drums threatening each other across the dark, a sabar solo that cracks like whips, iron bells, seed rattles, side-blown ivory horns, a crowd of warriors humming low and answering in short wordless barks. Tense, prowling, dangerous, impossible to sit still to. 108 beats per minute.",
 "india_peace": "A spring festival by the river in medieval Rajasthan. Playful bansuri and algoza double flutes, bouncing dholak and tabla, ghungroo ankle bells of dancers, sarangi laughing in slides, morchang jaw harp, a group of women humming and clapping the refrain. A bright raga, skipping rhythm of seven beats. Colourful, flirting, joyful. 116 beats per minute.",
 "india_rise": "A king plants a new city by the lotus lake. A joyous raga melody climbs from one bansuri to sitar-like veena, sarangi and a blaze of shehnais, dholak and tabla skip faster and faster, manjira cymbals shimmer, a group of women and children sing the refrain in bright wordless syllables, finishing in a triumphant threefold cadence. Lotus pink, festival gold, bursting with hope. 124 beats per minute.",
 "india_power": "The court and temple of a medieval Indian king. Nadaswaram and shehnai double reeds in blazing procession, thavil and pakhawaj drums with virtuosic rhythmic cadences, temple bells and hand cymbals, tanpura drone, veena, conch shells, and low male voices humming the drone. A clear morning raga with slides and microtonal ornaments, a slow unmetered alap that grows into a majestic rhythmic cycle of sixteen beats. Devotional, golden, magnificent.",
 "india_war": "War elephants charge. Kerala chenda drums in a thunderous ensemble with dizzying accelerating cadences, kombu horns like elephant calls, conch shells, bronze cymbals, nadaswaram screaming a fierce raga, drummers speaking rhythms far in the background as pure percussion. Blazing, mathematical, overwhelming. 150 beats per minute.",
 "india_siege": "Elephants push against iron-spiked gates. DRUMS LEAD: giant nagara kettledrums and dhols beating a heavy elephant walk, chenda rolls rising like dust, thavil answering in cunning cadences that land like blows, bronze gongs, kombu horns bellowing, conch shells, a low wordless drone of men. A dark raga with a flat second. Massive, ornate, terrifying, with real swing. 98 beats per minute.",
 "asia_peace": "A tea house in Song dynasty China on a rainy morning. Pipa and guzheng chatting with each other like two old friends, cheeky dizi flute with buzzing membrane, erhu sighing, woodblock and tiny bells, an old man humming softly to himself. Pentatonic, witty, with pauses in which one hears the rain. 92 beats per minute.",
 "asia_rise": "A new capital is raised beside the Yellow River. A noble, sweeping pentatonic melody begins on one dizi flute, passes to erhu and pipa in sparkling tremolo, then guzheng cascades, suona and sheng carry it over big festive dagu drums and bright cymbals of a lion dance, the crowd joining in open vowels. Each return is a key higher. Silk banners, fireworks, pride. 118 beats per minute.",
 "asia_power": "The Khan's horsemen cross the endless steppe. Galloping morin khuur horse-head fiddles and tovshuur lutes, deep Mongolian throat singing with whistling overtones, frame drum in the rhythm of hooves, a far long-song call of a woman on open vowels over the grassland. Free, immense, windy. 108 beats per minute.",
 "asia_war": "Medieval East Asia at war. Thundering taiko and Chinese dagu drums in ensemble with sharp kakegoe shouts of the drummers, wooden clappers accelerating, pipa in furious martial strumming and tremolo, shakuhachi with breathy overblown screams, suona horn calls, great tam-tam gong. Sudden silences before each attack. Pentatonic with sharp semitones. Disciplined, fierce, merciless. 150 beats per minute.",
 "asia_siege": "Siege towers roll toward a fortress in the fog. DRUMS LEAD: o-daiko and Chinese war drums in a deliberate, crushing pattern with terrifying silences, shime-daiko racing in between, wooden clappers, iron chains, a biwa slashing single notes, a low Mongol-like throat drone, a great gong when the gate is struck, drummers shouting short wordless kakegoe. Cold, precise, then suddenly furious. 92 beats per minute.",
 "america_peace": "A morning market on Lake Titicaca. Two groups of siku panpipes passing the melody back and forth breath by breath, quena flute, bombo skin drum, goat-hoof rattles, ocarinas imitating birds, villagers humming and calling cheerfully in the distance. Andean pentatonic huayno rhythm. Thin air, bright wool, sunlight. 100 beats per minute.",
 "america_rise": "Terraces, bridges and golden temples climb the mountain. A soaring Andean melody on quena over two choirs of siku panpipes, bombo drums and seed rattles in a proud dancing rhythm, ocarina birds, conch shells greeting the sun, the whole people singing a wordless refrain that climbs like stairs up to the peak. Pentatonic, bright, no stringed instruments. Thin air, wide sky, tears of joy. 110 beats per minute.",
 "america_power": "The Sapa Inca is carried up the steps of the Temple of the Sun at the solstice. Dozens of low toyo panpipes breathing like the mountain itself, conch shell pututu trumpets echoing from peak to peak, slow giant drum, silver bells, a low group of priests in long wordless tones and one high clay flute above them. Solemn, enormous, golden. 66 beats per minute.",
 "america_war": "Jaguar and eagle warriors charge across the causeway. Racing huehuetl skin drums and teponaztli log drums in furious interlocking patterns, death whistles shrieking, conch shell trumpets, seed and shell ankle rattles at full run, obsidian and wood struck together, warriors yelping and answering in wordless shouts. No stringed instruments. Feathered, savage, ecstatic. 152 beats per minute.",
 "america_siege": "The Aztec and Inca world at war, at night by torchlight before a stone pyramid. Huge huehuetl skin drums and teponaztli log drums in an insistent ritual pattern, conch shell trumpets calling from several sides, ankle rattles of seeds moving with dancers' steps, eerie clay flutes and whistles, a low group of warriors chanting on open vowels. No stringed instruments at all. Hypnotic, sacred, terrifying. 100 beats per minute.",
}
SONGS = {k: BASE + v + " " + FREE + f"Length: about {90 if k.endswith(('war', 'siege')) else 110} seconds. Ends softly so that it can be followed by itself again." for k, v in SONGS.items()}
SONGS["menu"] = BASE + "Main title theme: a long road through many lands. A memorable, noble and slightly wistful melody, first on solo lute, then passed to bowed strings, ney flute, bamboo flute and soft frame drums. 80 beats per minute. Length: about 130 seconds. Ends softly so that it can be followed by itself again."
KEY = subprocess.run(["security", "find-generic-password", "-s", "ageofnations-openrouter", "-w"], capture_output=True, text=True, check=True).stdout.strip()

def spent():
    return sum(json.loads(l)["cost"] for l in open(LEDGER)) if os.path.exists(LEDGER) else 0.0
def note(**k):
    with lock, open(LEDGER, "a") as f: f.write(json.dumps(k) + "\n")

def make(name):
    path = os.path.join(OUT, name + ".mp3")
    if os.path.exists(path): return f"{name}: already there"
    for attempt in range(3):
        with lock:
            if spent() + PRICE * 8 > BUDGET: return f"{name}: budget reached"
        body = {"model": "google/lyria-4", "modalities": ["text", "audio"], "stream": True, "messages": [{"role": "user", "content": SONGS[name]}], "usage": {"include": True}}
        req = urllib.request.Request("https://openrouter.ai/api/v1/chat/completions", json.dumps(body).encode(), {"Authorization": "Bearer " + KEY, "Content-Type": "application/json"})
        audio, text, cost, err = [], [], None, None
        try:
            with urllib.request.urlopen(req, timeout=600) as r:
                for line in r:
                    if not line.startswith(b"data:") or b"[DONE]" in line: continue
                    d = json.loads(line[5:])
                    if d.get("error"): err = d["error"]
                    if (d.get("usage") or {}).get("cost") is not None: cost = d["usage"]["cost"]
                    for c in d.get("choices", []):
                        x = c.get("delta") or c.get("message") or {}
                        if x.get("content"): text.append(x["content"])
                        if (x.get("audio") or {}).get("data"): audio.append(x["audio"]["data"])
        except urllib.error.HTTPError as e: err = f"{e.code} {e.read()[:300]!r}"
        except Exception as e: err = repr(e)
        data = b"".join(base64.b64decode(a) for a in audio)
        # Without a stated price the full one is assumed as soon as music came.
        note(song=name, cost=cost if cost is not None else (PRICE if data else 0.0), bytes=len(data), error=str(err)[:300] if err else None)
        if len(data) > 200_000:
            open(path, "wb").write(data); open(os.path.join(OUT, name + ".txt"), "w").write("".join(text))
            return f"{name}: {len(data)//1024} KB, cost {cost}"
        time.sleep(5 * (attempt + 1))
    return f"{name}: FAILED {str(err)[:300]}"

names = list(SONGS) if sys.argv[2:] == ["all"] else sys.argv[2:]
with cf.ThreadPoolExecutor(6) as ex:
    for r in ex.map(make, names): print(r, flush=True)
print(f"spent {spent():.2f} dollars")
