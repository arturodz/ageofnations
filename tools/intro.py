#!/usr/bin/env python3
"""Age of Nations intro film: stills (Codex) -> clips (OpenRouter video) -> cut (ffmpeg).

  intro.py stills [names]   paint missing stills, or the named ones again
  intro.py clips  [names]   film missing clips, or the named ones again (COSTS MONEY, see LIMIT)
  intro.py cut              edit, grade, sound -> intro.mp4 intro.mpg poster.jpg sheet.jpg index.html

Run it in a folder of your own, where everything is kept. The key comes from OPENROUTER_API_KEY or the macOS Keychain. Every paid job is added to costs.txt.
Screen direction is fixed: blue (king) stands left and moves right, red (prince) stands right and moves left.
"""
import base64, json, os, subprocess, sys, time, urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path.cwd()
STILLS, RAW, WORK = HERE / "stills", HERE / "raw", HERE / "work"
MUSIC = Path(os.environ.get("AON_MUSIC", Path(__file__).resolve().parent.parent / "assets/music"))
API = "https://openrouter.ai/api/v1/videos"
SEEDANCE, VEO, WAN = "bytedance/seedance-2.6-flash", "google/veo-3.1-fast", "alibaba/happywan"
# dollars a second at 1080p with sound; Seedance: 1920*1080*24/1024 tokens a second at $4.2 a million, rounded up
PER_SECOND = {SEEDANCE: 0.21, VEO: 0.12, WAN: 0.20}
LIMIT = 20.0

KING = ("OLD KING: about 70, long face, deep-set grey eyes, hooked nose, full white beard to the chest, shoulder-length white hair, "
        "a worn simple gold crown with five low points, deep blue wool robe with a dark fur collar")
PRINCE = ("YOUNG PRINCE: about 24, olive-brown skin, broad square face, wide-set dark brown eyes, strong broad nose, full dark brows, "
          "black hair cropped short, short dark stubble, a small scar on the left cheekbone, thin plain iron circlet, "
          "deep red wool tunic under a dark leather jerkin")
SET = ("the chess set of the reference: simple turned wooden pieces, the king's army stained deep blue, the prince's army stained deep red, "
       "worn board of dark walnut and pale maple squares on a heavy oak table")
LOOK = ("Photorealistic, painterly-cinematic film still, landscape 16:9. Warm amber fire and candle light against cold blue shade, "
        "muted natural colours, soft film grain, shallow depth of field. Invented people who resemble no real person, actor or known character. "
        "No text, no emblems, no logos, no modern objects, no blood.")
HALL = f"The same castle hall, people and {SET}. "
WAR = ("Western European 13th century war, plain kit: mail, simple iron helmets, wool and leather, unadorned cloth and shields in ONE plain colour "
       "(deep blue for the king's men, deep red for the prince's men). Cold mist with a low amber sun. ")

# name: (reference stills, prompt)
STILL = {
    "cast": ([], f"Medieval castle hall at night, seen from the side at table height, 40mm lens: the king sits at the LEFT and the prince at the RIGHT, "
        f"facing each other across a heavy oak table with a chessboard exactly between them, both still and thinking. {KING}. {PRINCE}. Chess set: {SET.replace('of the reference', '')}. "
        "Two thick beeswax candles on the table, a great hearth fire far behind, rough stone walls, faded plain blue banners, blue moonlight from a high narrow window."),
    "pawn": (["cast"], HALL + "Close-up at board height from the side, 85mm: from the right edge the prince's hand in a deep red wool cuff holds one red pawn by its head, "
        "on a square right of the centre, about to slide it to the left. A row of red pawns behind it at the right, blue pawns out of focus at the left, candle flame and hearth blurred behind."),
    "spears": (["cast"], WAR + "A long rank of the prince's RED spearmen seen from the side and slightly in front, all facing LEFT, standing shoulder to shoulder on a wet meadow at dawn, "
        "spears upright, round-topped plain red shields, breath and ground mist, more ranks fading into the fog behind. Camera low, 50mm."),
    "knight": (["cast"], HALL + "Close-up at board height from the side, 85mm: the prince's hand in a deep red wool cuff, coming from the right edge, holds the red KNIGHT piece (horse head facing left) "
        "lifted in the air just above a row of red pawns. Blue pieces out of focus at the left, candle flame and hearth blurred behind."),
    "ridge": (["spears"], WAR + "A bare grassy ridge line against a pale dawn sky, seen from below: a dozen of the prince's RED heavy cavalry, mailed riders with lances on big horses with plain red cloths, "
        "just coming over the crest toward the LEFT and the camera, clods and mist flying. Horses anatomically correct, each with four legs, riders well separated. 50mm."),
    "rook": (["cast"], HALL + "Close-up at board height from the side, 85mm: from the LEFT edge the old king's wrinkled hand in a deep blue wool sleeve with dark fur trim, one plain gold ring, "
        "holds the blue ROOK (castle tower piece) by its battlements on the board, calm. White beard out of focus behind at the left, red pieces out of focus at the right, candle and hearth blurred behind."),
    "gate": (["spears"], WAR + "The king's grey stone castle gatehouse between two round towers seen from the road outside, slightly from the right, two long plain BLUE banners, "
        "its heavy iron-shod oak portcullis raised high and clearly visible in the arch, its spikes pointing down, a few BLUE spearmen standing inside the arch behind it, dust and mist, wet cobbles in front. 35mm, low camera."),
    "take": (["cast"], HALL + "Close-up over the board from a low angle, 70mm: the middle of a fierce game, the prince's red-cuffed hand from the right brings the red knight down against the blue pawns, "
        "the old king's blue-sleeved hand at the left reaching for a blue bishop, one blue pawn already lying on its side. Hearth glow behind."),
    "clash": (["ridge", "gate"], WAR + "The moment before impact, seen from the side: at the LEFT a dense hedge of the king's BLUE spearmen kneeling and standing behind plain blue shields with levelled spears pointing right; "
        "at the RIGHT the prince's RED cavalry at full gallop toward them, ten metres away; a dark flight of arrows high overhead; churned mud, smoke, amber sun. Horses anatomically correct. 35mm, low camera."),
    "impact": (["clash"], WAR + "The instant of impact, closer, seen from the side at knee height: two big RED-cloaked war horses with riders crash chest-first from the RIGHT into the wall of plain BLUE shields at the LEFT, "
        "shields buckle backwards, spear shafts splinter, mud and dust burst up, more red riders pressing behind in the haze, arrows in the sky. Horses anatomically correct, men and horses clearly separated. No blood. 35mm."),
    "fall": (["cast"], HALL + "Extreme close-up at board height, 100mm: several blue and red pieces in the act of toppling over on the board, a blue bishop and a red pawn tilting, a blue rook lying on its side, "
        "a candle flame behind blown sideways, sparks of the hearth behind. No hands."),
    "burn": (["gate"], WAR + "The same grey castle gatehouse and round towers, now further away at dusk, burning: flames from the tower roofs and the arch, one plain blue banner on fire, thick smoke lit amber from below, "
        "silhouettes of the prince's red soldiers in the foreground looking up at it, embers in the air. 35mm."),
    "eyes_king": (["cast"], HALL + f"Close-up of the old king alone, 85mm, three-quarter face looking to the RIGHT past the camera, firelight on one side, his fingers resting on top of the blue KING piece in the lower foreground. {KING}. Tired, unafraid."),
    "eyes_prince": (["cast"], HALL + f"Close-up of the young prince alone, 85mm, three-quarter face looking to the LEFT past the camera, firelight on one side, a red piece out of focus in the lower foreground. {PRINCE}. Burning will, a trace of doubt."),
    "face": (["cast", "burn"], WAR + f"The same two men as in the first reference, placed exactly as there, now standing on a smoking battlefield at dusk in profile, four metres apart: at the LEFT the old king, white beard, gold crown, "
        "mail under a long deep blue cloak with fur collar, longsword held low; at the RIGHT the young prince, short black hair, iron circlet, mail and deep red surcoat, sword held low. "
        "The burning castle small and blurred between them exactly where the hearth was. Broken spears and a fallen plain banner on the mud, embers. 50mm."),
    "tip": (["cast"], HALL + "Extreme close-up, 100mm, at board height: the blue KING piece stands alone on a pale square in the centre of an almost empty board, tilted a little to the right on the edge of its base. "
        "Everything around it falls into deep darkness, a single candle far behind at the left, thin smoke. No hands. Very dark, calm picture."),
}

MOVE = "Cinematic medieval film, slow lens, natural physics, one continuous shot without cuts. No text. No music, only natural sound. "
# name: (first-frame still, seconds, prompt, model). Seedance takes no first frame with a realistic face; those shots go elsewhere.
CLIP = {
    "cast": ("cast", 5, "Very slow push-in toward the chessboard. Both men sit still; the king breathes slowly, the prince lifts his eyes from the board to the king. Flames flicker. Sound: crackling hearth, silence of a great hall.", WAN),
    "pawn": ("pawn", 4, "The hand slides the red pawn two squares to the left along the board at once, in a firm unhurried move, lets go and withdraws to the right. Camera static. Sound: wood sliding on wood, a soft knock.", SEEDANCE),
    "spears": ("spears", 4, "At once the whole rank of red spearmen takes one heavy step forward to the left in unison, then another, lowering their spears to level. Slow tracking camera moving left with them. Sound: hundreds of boots, a dull stamp, rattling mail.", WAN),
    "knight": ("knight", 4, "The hand carries the red knight in a quick arc to the left over the pawns and sets it down hard on an empty square, then lets go. Camera follows slightly. Sound: a hard knock of wood on wood.", VEO),
    "ridge": ("ridge", 4, "The red cavalry bursts over the crest and gallops down toward the left and past the low camera, slightly slowed motion, clods of earth flying, red cloths streaming. Natural horse gallop, each horse with four legs. Sound: thunder of hooves.", WAN),
    "rook": ("rook", 4, "The old hand calmly pushes the blue rook straight to the right along the board, stops firmly, and rests one finger on it. Camera static. Sound: heavy wood sliding, a deep knock.", SEEDANCE),
    "gate": ("gate", 4, "At once the heavy portcullis drops straight down and slams into the cobbles, dust bursts out, the camera shakes a little and then is still; the men behind stand fast, the blue banners sway. Sound: chains running, a huge iron and oak slam.", SEEDANCE),
    "take": ("take", 4, "At once the hand in the red sleeve slides the red knight forward to the left into the blue pawn; the pawn tips over on the board, rolls a short way on the wood and stays lying there. Pieces never leave the board surface, real weight and gravity. Then the old hand lifts the blue bishop and sets it down hard. Quick, angry moves. Sound: wood knocking on wood.", SEEDANCE),
    "clash": ("clash", 4, "The red cavalry charges left at full gallop into the hedge of blue spears; the front horses rear and the two lines meet in dust and splinters, arrows pass overhead. Camera tracks left. No blood. Sound: hooves, a crash of shields and steel, shouting.", WAN),
    "impact": ("impact", 4, "Violent impact in progress: the red war horses drive through to the left, blue shields are thrown back, shafts splinter, mud and dust fly toward the camera, more red riders come in from the right. Full speed, energetic shaking handheld camera. No blood. Sound: crash of shields and steel, horses, shouting.", WAN),
    "fall": ("fall", 4, "Slow motion: the blue and red pieces topple over and roll across the board, one rolls toward the camera, the candle flame gutters. Sound: wooden pieces falling and rolling.", VEO),
    "burn": ("burn", 4, "Flames climb the towers, the burning blue banner tears loose and falls, embers drift over the silhouettes of the soldiers. Very slow push-in. Sound: roaring fire, distant shouting.", SEEDANCE),
    "eyes_king": ("eyes_king", 4, "The old king slowly raises his eyes from the board and holds the look, his fingers stay on the blue king piece. Very slow push-in. Sound: crackling hearth, one breath.", VEO),
    "eyes_prince": ("eyes_prince", 4, "The young prince raises his eyes and holds the look without blinking, jaw tightening. Very slow push-in. Sound: crackling hearth.", VEO),
    "face": ("face", 4, "The two men stand still and stare at each other; then both slowly raise their swords to guard, without stepping closer. The king's cloak is deep blue on the outside and the inside and hangs heavy; the prince's surcoat is deep red. Smoke and embers drift. Very slow push-in. Sound: wind, distant fire, steel.", VEO),
    "tip": ("tip", 5, "Extreme slow motion: the blue king piece tilts slowly to the right, further and further, and hangs on the edge of its base, trembling, without falling. Thin smoke drifts. Camera static. Sound: almost silence, a faint creak of wood.", SEEDANCE),
}


def still(name):
    refs, prompt = STILL[name]
    out = STILLS / f"{name}.png"
    before = out.stat().st_mtime if out.exists() else 0
    refs_args = [a for r in refs for a in ("-i", str(STILLS / f"{r}.png"))]
    hint = "Keep faces, costumes, chess set, place, light and colours of the attached picture(s) the same. " if refs else ""
    task = (f"Use your image generation tool to create ONE picture and save it as {name}.png in the current directory (copy it there). "
            f"Do nothing else. {hint}Picture: {prompt} {LOOK}")
    done = subprocess.run(["codex", "exec", "--ephemeral", "--skip-git-repo-check", "-s", "workspace-write", "-C", str(STILLS), *refs_args, "--", task],
                          stdin=subprocess.DEVNULL, capture_output=True, text=True)
    ok = out.exists() and out.stat().st_mtime > before
    print("ok    " if ok else "FAILED", "still", name, "" if ok else done.stderr[-300:], flush=True)


def call(url, body=None):
    key = os.environ.get("OPENROUTER_API_KEY") or subprocess.run(
        ["security", "find-generic-password", "-s", "ageofnations-openrouter", "-w"], capture_output=True, text=True, check=True).stdout.strip()
    req = urllib.request.Request(url, json.dumps(body).encode() if body else None,
                                 {"Authorization": "Bearer " + key, "Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=300) as r:
        return r.read()


def spent():
    f = HERE / "costs.txt"
    return sum(float(line.split()[0]) for line in f.read_text().splitlines()) if f.exists() else 0.0


def clip(name):
    first, seconds, prompt, model = CLIP[name]
    jpg = WORK / f"{first}.first.jpg"
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", STILLS / f"{first}.png", "-vf",
                    "scale=1920:1080:force_original_aspect_ratio=increase:flags=lanczos,crop=1920:1080", "-q:v", "2", jpg], check=True)
    image = {"url": "data:image/jpeg;base64," + base64.b64encode(jpg.read_bytes()).decode()}
    try:
        job = json.loads(call(API, {"model": model, "prompt": MOVE + prompt, "duration": seconds, "resolution": "1080p", "aspect_ratio": "16:9",
                                    "generate_audio": True, "frame_images": [{"type": "image_url", "image_url": image, "frame_type": "first_frame"}]}))
        while job["status"] not in ("completed", "failed", "cancelled", "expired"):
            time.sleep(15)
            job = json.loads(call(f"{API}/{job['id']}"))
    except urllib.error.HTTPError as e:
        return print("FAILED", name, e.code, e.read().decode()[:500], flush=True)
    cost = (job.get("usage") or {}).get("cost")
    if job["status"] != "completed":
        # a blocked job can still be billed without saying so: count it in full
        cost = PER_SECOND[model] * seconds if cost is None else cost
    with open(HERE / "costs.txt", "a") as f:
        f.write(f"{cost:.5f} {model} {name} {seconds}s {job['status']} {job['id']}\n")
    if job["status"] != "completed":
        return print("FAILED", name, job.get("error"), flush=True)
    out = RAW / f"{name}.mp4"
    if out.exists():
        out.rename(RAW / f"{name}.old{int(time.time())}.mp4")
    out.write_bytes(call(job["unsigned_urls"][0]))
    print(f"ok     clip {name} ${cost:.3f}", flush=True)


def clips(names):
    need = spent() + sum(CLIP[n][1] * PER_SECOND[CLIP[n][3]] for n in names)
    if need > LIMIT:
        sys.exit(f"would reach ${need:.2f}, the limit is ${LIMIT}")
    with ThreadPoolExecutor(5) as pool:
        list(pool.map(clip, names))
    print(f"spent so far ${spent():.2f}")


# The cut. west_war has a drum hit every 3.483 s from 7.0 s on; started 1.6 s in, the hits fall at 5.4, 8.88, 12.37, 15.85, 19.33, 22.82 and 26.3.
# (clip, first frame in the clip, last frame in the film (24 a second), gain of the clip's own sound in dB[, speed])
CUT = [
    ("cast", 1.25, 86, 0), ("pawn", 0.70, 130, 12), ("spears", 2.00, 175, 2), ("knight", 0.90, 213, 3), ("ridge", 0.00, 257, 4),
    ("rook", 0.75, 289, 10, 1.5), ("gate", 0.75, 338, 2), ("take", 1.10, 380, 9), ("clash", 0.20, 411, 2), ("impact", 0.05, 438, 2),
    ("fall", 2.00, 464, 2), ("burn", 0.90, 511, 2), ("eyes_king", 1.20, 548, 2), ("eyes_prince", 1.50, 583, -2), ("face", 1.60, 631, 2), ("tip", 2.00, 698, 10),
]
END = 766  # black and quiet from the last cut on: room for the title
MUSIC_IN, WAR_OUT = 1.6, 26.3
LAST_CHORD = 119.8  # the last plucked chord of menu.mp3, laid on the cut to black


def ff(*args):
    return subprocess.run(["ffmpeg", "-hide_banner", "-y", *map(str, args)], check=True, capture_output=True, text=True).stderr


def cut():
    inputs, video, audio, start = [], [], [], 0
    for i, (name, src, end, gain, *speed) in enumerate(CUT):
        n, speed = end - start, (speed or [1])[0]
        assert n > 0 and src + n / 24 * speed <= CLIP[name][1], name
        inputs += ["-i", RAW / f"{name}.mp4"]
        video.append(f"[{i}:v]trim=start={src},setpts=(PTS-STARTPTS)/{speed},fps=24,trim=end_frame={n},scale=1920:1080,setsar=1,format=yuv420p[v{i}]")
        ring = min(n / 24 + 0.3, (CLIP[name][1] - src) / speed)  # sounds ring a little over the cut
        audio.append(f"[{i}:a]atrim={src}:{src + ring * speed},asetpts=PTS-STARTPTS,atempo={speed},aresample=48000,aformat=channel_layouts=stereo,afade=t=in:d=0.04,"
                     f"afade=t=out:st={ring - 0.3}:d=0.3,volume={gain}dB,adelay={start * 1000 // 24}:all=1[a{i}]")
        start = end
    n, black = len(CUT), start / 24
    total = END / 24
    inputs += ["-i", MUSIC / "west_war.mp3", "-i", MUSIC / "menu.mp3"]
    graph = video + audio + [
        f"color=black:s=1920x1080:r=24:d={total - black},format=yuv420p,setsar=1[vb]",
        "".join(f"[v{i}]" for i in range(n)) + f"[vb]concat=n={n + 1}:v=1:a=0,fade=t=in:d=0.8,eq=contrast=1.04:saturation=1.03[v]",
        f"[{n}:a]atrim=start={MUSIC_IN},asetpts=PTS-STARTPTS,aresample=48000,afade=t=in:d=1.5,afade=t=out:st={WAR_OUT + 0.2}:d=1.6,volume=-5dB[m1]",
        f"[{n + 1}:a]atrim=start={LAST_CHORD},asetpts=PTS-STARTPTS,aresample=48000,afade=t=in:d=0.02,volume=-4dB,adelay={int(black * 1000)}:all=1[m2]",
        "".join(f"[a{i}]" for i in range(n)) + f"[m1][m2]amix=inputs={n + 2}:normalize=0:duration=longest,apad,atrim=end={total},afade=t=out:st={total - 1}:d=1[a]",
    ]
    mix = WORK / "mix.mov"
    ff(*inputs, "-filter_complex", ";".join(graph), "-map", "[v]", "-map", "[a]", "-frames:v", END, "-c:v", "libx264", "-crf", 10, "-preset", "fast", "-c:a", "pcm_f32le", mix)
    log = ff("-i", mix, "-vn", "-af", "loudnorm=I=-16:TP=-2:LRA=20:print_format=json", "-f", "null", "-")
    m = json.loads(log[log.rindex("{"):log.rindex("}") + 1])
    loud = (f"loudnorm=I=-16:TP=-2:LRA=20:linear=true:measured_I={m['input_i']}:measured_TP={m['input_tp']}:measured_LRA={m['input_lra']}:"
            f"measured_thresh={m['input_thresh']}:offset={m['target_offset']},alimiter=limit=0.8:level=false")
    ff("-i", mix, "-af", loud, "-c:v", "libx264", "-crf", 17, "-preset", "slow", "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "256k", "-ar", 48000,
       "-movflags", "+faststart", HERE / "intro.mp4")
    ff("-i", mix, "-af", loud, "-vf", "scale=1280:720:flags=lanczos", "-c:v", "mpeg1video", "-b:v", "6500k", "-maxrate", "12M", "-bufsize", "4M", "-qmin", 1, "-g", 12, "-bf", 2,
       "-trellis", 2, "-mbd", "rd", "-c:a", "mp2", "-b:a", "224k", "-ar", 44100, "-ac", 2, "-f", "mpeg", HERE / "intro.mpg")
    ff("-ss", POSTER, "-i", HERE / "intro.mp4", "-frames:v", 1, "-vf", "scale=1600:-2", "-q:v", 2, HERE / "poster.jpg")
    ff("-i", HERE / "intro.mp4", "-vf", "fps=1,scale=480:-1,tile=6x6", "-frames:v", 1, "-q:v", 3, HERE / "sheet.jpg")


POSTER = 1.5  # seconds into the film


def page():
    """index.html: the film, and every shot as the model delivered it."""
    (HERE / "web").mkdir(exist_ok=True)
    cards = ""
    clips_ = [n for n, *_ in CUT] + sorted(p.stem for p in RAW.glob("*.old*.mp4"))
    for n in clips_:
        ff("-i", RAW / f"{n}.mp4", "-vf", "scale=960:-2", "-c:v", "libx264", "-crf", 20, "-pix_fmt", "yuv420p", "-c:a", "aac", "-movflags", "+faststart", HERE / f"web/{n}.mp4")
        note = "rejected first take" if ".old" in n else CLIP[n][3]
        cards += f'<figure><video controls preload="metadata" src="web/{n}.mp4"></video><figcaption>{n.split(".")[0]} <small>{note}</small></figcaption></figure>\n'
    (HERE / "index.html").write_text(f"""<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width"><title>Age of Nations: intro film</title>
<style>body{{background:#111;color:#ddd;font:16px system-ui;max-width:1200px;margin:2rem auto;padding:0 1rem}}video{{width:100%}}figure{{margin:0}}small{{color:#aaa}}
main{{display:grid;grid-template-columns:repeat(auto-fill,minmax(340px,1fr));gap:1rem}}</style>
<h1>Age of Nations: intro film</h1><h2>Suggested final version</h2><video controls poster="poster.jpg" src="intro.mp4"></video>
<h2>Every clip, uncut, in film order</h2><main>{cards}</main></html>""")


if __name__ == "__main__":
    for d in (STILLS, RAW, WORK):
        d.mkdir(exist_ok=True)
    what, names = (sys.argv[1:2] or [""])[0], sys.argv[2:]
    if what == "stills":
        todo = names or [n for n in STILL if not (STILLS / f"{n}.png").exists()]
        # a still waits for the stills it refers to
        while todo:
            ready = [n for n in todo if not set(STILL[n][0]) & set(todo)]
            with ThreadPoolExecutor(5) as pool:
                list(pool.map(still, ready))
            todo = [n for n in todo if n not in ready]
    elif what == "clips":
        clips(names or [n for n in CLIP if not (RAW / f"{n}.mp4").exists()])
    elif what == "cut":
        cut()
        page()
    else:
        sys.exit(__doc__)
