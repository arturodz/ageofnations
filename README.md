# Age of Nations

A fast medieval real-time strategy game in Rust, in the spirit of Age of Empires II. Raise a town from a few villagers, read the
ground, counter what your rivals build and stand by your allies. Play against clever computer opponents or friends online.

![The Rus attack a Viking town in the snow](docs/battle.jpg)

| | |
|---|---|
| ![A Rajput castle under your command](docs/play.jpg) | ![A Japanese town](docs/japan.jpg) |
| ![A Byzantine town](docs/desert.jpg) | ![An Inca town between snow and hills](docs/andes.jpg) |
| ![Khmer siege engines at the edge of a Rajput town](docs/temples.jpg) | ![A fleet leaves a burning harbour](docs/ships.jpg) |
| ![Elephants, lions and hunters in the Rift Valley](docs/wild.jpg) | ![Choosing a map](docs/maps.jpg) |

What is new in each version: [CHANGELOG.md](CHANGELOG.md). This is an early version: expect rough edges, and please [report them](https://github.com/arturodz/ageofnations/issues).

## What is in it

- **Civilizations with a character of their own**, from every part of the medieval world, each with strengths, gaps, a special unit and a technology nobody else has, and buildings in the style of
  its part of the world.
- **Units from militia to war elephants and fighting ships**, with upgrades you can see, in a web of counters: spears stop horses,
  horses run down archers, archers wear down foot soldiers.
- **Four ages of technologies**, all in one technology tree that also shows what an opponent could build.
- **Ground that matters**: high ground, cliffs, attacks from the side or behind, and arrows you can dodge.
- **An economy to steer**: farms that reseed themselves, queues, herds to breed, game to hunt, forests and fish that grow back, and a market whose prices
  follow what everybody trades.
- **Maps in four sizes**, from Arabia and Arena to the Alps and the Nile, in green, desert, jungle and snow, each with its own animals:
  deer and boar here, elephants and lions there. Everybody starts with the same ones at the same distance.
- **Captives and conversion**: take villagers alive, free your own, and let monks win over almost anything that moves.
- **Made for teams**: trade between allies, joint sieges, troops as gifts, embassies that train an ally's special unit, and a last stand for
  whoever loses his town.
- **Up to eight players online**, with matchmaking, ratings, chat, pausing and a way back in after a lost connection. Your own server can be
  open to everybody, ask for accounts, or let in only people with an invite code.
- **Computer opponents** that scout, raid, wall themselves in and weigh every fight. They see only what their own people have seen.
- **Saved matches, replays and watching**, with everything visible or through one player's eyes.
- **Shortcuts you can change**, separate volumes, a film to begin with, light graphics for old computers, and an original soundtrack for every part of the world.

![The technology tree](docs/tree.jpg)

## Play

Installers are under [Releases](https://github.com/arturodz/ageofnations/releases). If none is there yet,
[build it yourself](#build-it-yourself).

| System | File | Install |
|---|---|---|
| Windows 10, 11 | `…-windows-setup.exe` | Run it. It needs no administrator. Remove it under Settings > Apps. |
| macOS 11 or newer | `…-macos.dmg` | Open it and drag Age of Nations onto Applications. |
| Debian 12, Ubuntu 22.04, Mint 21 or newer | `…-linux.deb` | `sudo apt install ./AgeOfNations-*-linux.deb` |
| Fedora | `…-linux.rpm` | `sudo dnf install ./AgeOfNations-*-linux.rpm` |
| Other Linux | `…-linux.tar.gz` | Unpack it and run `./ageofnations` or `./server`. |

The installers are not signed by Apple or Microsoft, so the first start needs your consent:

- **Windows:** "Windows protected your PC" appears. Choose "More info", then "Run anyway".
- **macOS:** the first try is refused. Open System Settings > Privacy & Security, scroll down and choose "Open Anyway".

Everybody in an online match needs the same version. The game asks GitHub at each start whether there is a newer one and offers it in
the main menu: "Update" downloads and checks it, "Install now" replaces the game and starts it again. Copies from a `.deb`, a `.rpm` or the source are
shown the page instead. Settings > Game > Look for updates turns this off.

## Build it yourself

It takes a few minutes the first time.

### macOS

    xcode-select --install                                             # Apple's compiler, if you do not have it
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh     # Rust; then open a new terminal
    git clone --depth 1 https://github.com/arturodz/ageofnations.git
    cd ageofnations
    cargo run --release -p client

### Windows

1. Install [Rust](https://rustup.rs). When it offers the Visual Studio C++ Build Tools, accept: Rust needs them.
2. Install [Git](https://git-scm.com/download/win).
3. In a new PowerShell window:

       git clone --depth 1 https://github.com/arturodz/ageofnations.git
       cd ageofnations
       cargo run --release -p client

### Linux

Install a C compiler, Git and the ALSA headers, then Rust:

    sudo apt install build-essential git curl libasound2-dev           # Debian, Ubuntu, Mint
    sudo dnf install gcc git curl alsa-lib-devel                       # Fedora
    sudo pacman -S --needed base-devel git curl alsa-lib               # Arch

    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh     # then open a new terminal
    git clone --depth 1 https://github.com/arturodz/ageofnations.git
    cd ageofnations
    cargo run --release -p client

It runs under X11 (or XWayland) with OpenGL, which desktop systems have.

### On every system

- Rust 1.95 or newer is needed; `rustup update` brings an older one up to date.
- Always use `--release`: without it the game is far too slow.
- `cargo run --release -p client -- --low` starts with light graphics, for old or integrated graphics chips.
- `packaging/build.sh` builds the installer for your system into `dist/`. On Windows run it in Git Bash, with
  [Inno Setup 6](https://jrsoftware.org/isdl.php) installed; on Linux it needs `rpmbuild` and `dpkg-deb`.
- `git pull` and the same `cargo run` line bring you to the newest version. Everybody in an online match needs the same one.

Target minimum: a 5th-generation i5 with integrated graphics and 8 GB of memory, using light graphics
(Settings, or `--low`). Machines with four threads or fewer start with light graphics.

### Controls

| | |
|---|---|
| Select / select all of a kind on screen | click or drag / double-click |
| Move, attack, gather, build | right-click |
| Garrison | hold Alt and right-click your town center, castle or watch tower |
| Queue orders, or train five | hold Shift |
| Command buttons | `Q W E R T / A S D F G / Z X C V B`, by position |
| Next idle villager / soldier | `.` / `,` |
| Town center, barracks, stable… | `H`, `Ctrl+B`, `Ctrl+L`… (with Shift: select all of them) |
| Control groups | `Ctrl+1`–`9`, then `1`–`9` |
| Turn a gate while placing it | `Tab`, or drag |
| Technology tree | `Ctrl+T` (`Cmd+T`), the icon beside Menu, or Civilizations in the main menu |
| Chat to everyone / to allies | `Enter` / `Shift+Enter`; `Tab` switches while typing |
| Signal a place to allies | `Ctrl+F` or the flag by the small map, then click the map or the small map |
| Pause | in the menu, or `Shift+P` |
| Trade, borders, building grid, performance | `F2`, `F6`, `F7`, `F9` |
| Small trees, range of buildings | `F4`, `F8` |

All of these except the control groups can be rebound under Settings → Keys, which also switches the command buttons to classic letters.

### Maps

Every map comes in four sizes and is different with every match. The classics: Open Plains, Great Lake, River Crossing, Arabia, Arena
(every town begins behind stone walls), Islands, Gold Rush, Hideout, Acropolis, Four Lakes and Continental. The others are drawn after real
places, from Panama, the Valley of Mexico and the Alps to the Nile, the Baltic in winter and the Silk Road. Mountains cannot be crossed
except at their passes. Cliffs stop everybody too, but not arrows: whoever holds the top
sees farther, shoots farther and hits harder, and the way up is around the ends. On Islands armies can wade the
sandbars; on Archipelago and Treasure Island deep water lies around every home, and only transport ships carry an army across.

Settings has full screen, separate volumes, falling snow, and switches for small trees, a grid on the ground and the range of buildings.

### Ways to win and to begin

Both are chosen with the map, alone or by the host of a private game. Ranked matches are Standard with a Normal start.

| Victory | |
|---|---|
| Standard | Defeat everybody, or keep a Wonder standing or every relic in your side's monasteries for ten minutes |
| Conquest | Defeat everybody. No Wonders, and relics bring only gold |
| Regicide | Everybody has a king and is out without him. Castles, towers and town centers shelter him |
| Hold the Hill | Soldiers at the monument in the middle, and none of anybody else's, for eight minutes. While it is empty or fought over the time stands still |
| Points, Score at a time | The first side to 5000, 10000 or 20000 points a player, or the best average after 20 to 60 minutes |

| Start | |
|---|---|
| Normal | A town center, a few villagers and a scout |
| Nomad | Scattered villagers with the price of a town center, the first of which needs no age |
| Full Stores | Huge stores and every age reached |
| Treaty | Nobody can hurt or build against another player for 10, 20 or 30 minutes |

The panel at the upper right counts down. Click a line to go there.

### Worth knowing

- Archers and siege reach farther from high ground, and everyone hits harder downhill. Attacks from the side or behind hurt more.
- **Capture** makes ground melee soldiers take villagers alive. Captives work for you, and can be taken back.
- **Room at work**: two villagers fit side by side on a tile beside a mine, a tree or a bush and work a fifth slower than one alone; nobody works from a second row.
- **Garrison**: town centers (15), watch towers (5) and castles (20) shelter villagers, foot soldiers, archers and monks; riders fit only
  in castles, siege nowhere. Units inside are safe and heal slowly, archers and villagers add arrows, and everybody comes out if the building
  falls. Click a picture in the building's panel to let one out. New units gather inside if you set the rally point on the building itself.
- The **town bell** at the town center sends villagers into the nearest shelter with room; ring again and each returns to the work he left.
- **Stances**: aggressive soldiers pursue, defensive ones return to their post after a short chase, those holding ground never move, passive
  ones fight only when told to. A stance lasts until you change it. **Patrol** goes back and forth between two points.
- **Dodging**: an arrow or boulder flies to a spot chosen when it was loosed, so whoever leaves its path in time is not hit. Standing still is
  the worst thing to do under fire. **Ballistics** aims ahead of people walking in a straight line; changing direction still dodges.
  **Scatter** (X) sends a selected group running apart. Archers reload while they walk, so shoot, step back and shoot again.
- Groups march at the speed of the slowest, melee in front, archers behind, siege last, in a line, a box or a loose shape.
- Monks convert anything that moves, ships included.
- **Relics** lie in the middle of the map and around every town. Right-click one with a monk, who carries it to the nearest monastery; there it earns
  about 25 gold a minute, more than a villager mines. It falls to the ground when the monk dies or the monastery falls.
- A **Wonder** (Imperial Age, 1000 of everything) takes many villagers to build. Everybody hears when it is begun, and sees it once it stands.
- Gates open for you and your allies and close behind them, but anyone can slip through while they stand open. Lock one from its panel to stop everybody, yourself included.
- **Watching**: under "Play online" are the ranked matches under way; with its code any other match can be watched too. Whoever watches sees everything, three minutes late.
- **Rematch**: after an online match, when everybody who is still there agrees. It does not count for the ratings.
- **Pausing** an online match stops it for everybody. Each player can do so three times a match, for up to three minutes. Whoever paused can
  end it at any time and everyone else after five seconds; play goes on after a count of three. Orders given meanwhile are carried out then.
- The chat line also shows what was said before and has a button to mute each player.
- Click an ally's building, or the gold beside his name in the score list, to send tribute. With units selected, the button next to it gives them to the ally for good; it
  needs housing for them.
- Click a player in the score list for his technology tree: what an opponent can develop and how to counter it, or how far you and your allies are.
- **Trade carts** (Market, Feudal Age) go back and forth between your market and an ally's: one gold a trip for every tile beyond the first 12, and
  10% on top for the ally (15% with Merchant Quarter). A robber gets the load.
- **Joint siege**: while two allies attack the same building, each does 15% more damage to it, and they share the plunder.
- **Embassy** (Feudal Age): goes on an ally's ground, one for each ally. While it stands, your castles train that ally's special unit, ten at a time.
- **Last stand**: a player whose last town falls moves in with an ally, once a match: a camp, a few villagers and room for 20 people. A new town
  center, which anyone without one can build in any age, ends that. A side has lost once nobody on it has a town of his own.
- Market prices follow what everyone buys and sells.
- Every people has its own elite unit, one technology nobody else gets, and gaps. The technology tree shows them; click an entry in a match to go to its building.
- Fish and forests come back slowly if you leave some. Wild animals keep away from towns.

### Saved matches and replays

Save a match against the computer from its menu (`F10`). It is also saved every three minutes and when you leave or close
the window; the last ten of these automatic saves are kept. Finished matches, online ones included, become replays:
watch them paused or at 1, 2, 4 or 8 times the speed, seeing everything or only what one player saw (click a player in the list). The list shows what everybody has: resources, population,
villagers, soldiers and age. `ageofnations --watch` (`--teams` for two against two) gives the same view of a live match between computer players.
Both are under **Saved matches and replays** in the main menu. The files can be passed on to friends; they lie in

- Windows: `%APPDATA%\ageofnations\matches`
- macOS: `~/Library/Application Support/ageofnations/matches`
- Linux: `~/.local/share/ageofnations/matches`

A file holds the settings and every command, and loading plays the match again, so a long one takes a moment: about
half a minute of computing for an hour with eight players on a recent Mac. A file only works with the version of the game that made it.

## Host a server

Every installer brings the server along. Start it in a terminal, in the folder where it may keep `ratings.bin`; it listens on UDP 4655:

| System | Command |
|---|---|
| Windows | `"%LOCALAPPDATA%\Programs\Age of Nations\server.exe"` |
| macOS | `"/Applications/Age of Nations.app/Contents/MacOS/server"` |
| Debian, Ubuntu, Fedora | `ageofnations-server` |
| From the source | `cargo run --release -p server` |

or on any small Linux machine near your players:

    docker build -t aon-server .
    docker run -d --restart=always -p 4655:4655/udp -v aon:/data aon-server

Open UDP 4655 in the firewall and give your friends the address. Under "Play online" they add it to their list of servers: a name or
number, with `:port` if it is not 4655, or a link such as `aon://play.example.org`. `--name "Friday games"` is what the list calls your
server, and `--bind ::` makes it listen on IPv6 as well.

Anyone with the address can join, under any name. To let in only people with an account, which they make in the game with a name and a password:

    server 4655 ratings.bin --name "Kingdoms League" --accounts play.example.org

Add `--invite-only` and making an account takes an invite code. `--codes` prints new codes, each good for one account; it works beside a
running server, with the same ratings file:

    server 4655 ratings.bin --name "Kingdoms League" --accounts play.example.org --invite-only
    server 4655 ratings.bin --codes 5 --accounts play.example.org

That gives links such as `aon://play.example.org:4655/7K2M-...`: a friend pastes one under "Play online", "Add server", and gets the form with the
code filled in. A code never runs out and cannot be taken back, so give it only to the person it is for.
With Docker: `docker exec CONTAINER server 4655 /data/ratings.bin --codes 5`.

After `--accounts` come the addresses players use, with commas between them; a login meant for any other address is refused, so another
server cannot pass it on. The password never leaves the player's computer: it is turned into a key (Argon2id, Ed25519), the
server stores the public half, and logging in signs a number the server has just made up. There is no way to reset a forgotten password.
The protocol is not encrypted, so somebody who controls the network in between can still read and disturb a match.

Ratings follow Elo from 1000, by the average of each side; the first 20 matches count double. Matchmaking looks within 100 points
at first and 15 more for every second of waiting.

The server only orders and relays commands, chat and signals;
the game itself runs on the players' machines, so one core and a little memory go a long way. Latency is what matters:
choose the region by where the players are. It must accept raw UDP, which ordinary Cloudflare Workers do not.

The ratings file is the only thing stored, accounts included, so keep a copy of it. Files from version 0.1.0 are taken over. Use a fresh one for every test run (`server 4699 /tmp/test-ratings.bin`),
so old ratings do not affect matchmaking.

## Computer opponents

The built-in AI needs nothing. Optionally, Claude can set its overall strategy about once a minute per computer team while
the fast AI plays. It runs only on the host's machine, only when
credentials are present, and it costs API credit:

    ant auth login                           # or set ANTHROPIC_API_KEY

`AON_MODEL` changes the model (default `claude-opus-5-5`).

## Develop

    git tag v0.2.0 && git push --tags        # drafts a release from what main has built, to look over and publish
    cargo test --release                     # rules, determinism, networking on a bad line, music
    cargo test --release -p server --test storm -- --ignored --nocapture    # a 32-minute match, command delay, server load
    cargo run --release -p client -- --bench            # drawing speed; add --low or --full
    cargo run --release -p sim --bin arena -- bench     # simulation cost, 8 × 500 units
    cargo run --release -p sim --bin arena -- balance 40    # win rate of every civilization
    cargo run --release -p sim --bin arena -- levels 24     # each difficulty against the next
    cargo run --release -p sim --bin arena -- growth 4      # population over time, 8 hard computers
    cargo run --release -p sim --bin arena -- teams 3 4     # the same for teams of three; with --log FILE every match leaves a line
    cargo run --release -p sim --bin arena -- modes 1 2     # every way to win and to begin: how it ends, and who stands idle
    cargo run --release -p sim --bin arena -- even          # which soldiers win for the same money; mix: does the forecast agree
    cargo run --release -p client -- --smoke --server 127.0.0.1:4699    # plays, drops and rejoins online, then saves and replays
    cargo run --release -p client -- --open FILE --shot PICTURE.png     # a picture of a saved match or replay
    cargo test --release -p net -- --ignored --nocapture an_hour       # how long an hour with 8 players takes to load

| Crate | |
|---|---|
| `sim` | the whole game as an integer-only, deterministic simulation at 20 ticks a second |
| `net` | wire format, client connection, delay control |
| `server` | lobbies, matchmaking, ratings, relaying and replaying commands |
| `client` | drawing, interface, sound and music, optional Claude strategy |
| `spritegen` | makes the art |

Any change to `sim` changes the rules for everyone in a match: bump `VERSION` in `net` so old clients, saved matches and replays are refused.

### Art

The look, the prompts and the rendering rules are in [art/LOOK.md](art/LOOK.md).

Buildings are blocks rendered in Blender (`art/kit`) with paint over them, in `art/town`; `cargo run --release -p spritegen -- pack` puts
every style in a file of its own in `assets/town`, `STYLE.png`, with heights in `STYLE.height.png` and shade and worn ground in
`STYLE.plot.png` (`common` is what all share). The game loads the styles and special units of the peoples in the match and no
others (`Art::equip`). `ageofnations --shot FILE --quarter` saves a picture of all buildings.

`cargo run --release -p spritegen -- gen [names]` asks the Codex CLI to paint missing sheets into `art/raw`
(needs `codex login`); `-- pack` cuts them into `assets/`. Units are modelled, posed and rendered by scripts in
`art/blender`: `blender -b -P art/blender/units.py -- [names]` renders sheets into `art/raw/units`, and `pack` lays them on
`assets/units.png`; special units, in `art/raw/special`, get a file each in `assets/units`. Their clothes are painted: `units.py -- cards` draws a plain figure from four sides,
`spritegen -- paint` has Codex paint over it, and the next render wraps the painting round the model.
Last, `art/kit/paint_units.py` has every finished sheet painted over frame by frame; the sheets in git are those paintings, so render
into a folder of your own before painting again.
Ships are modelled in `art/kit/ships.py` and painted over by `art/kit/make_ships.py`, in eight directions, into `art/ships`.
Walls and gates start as plain blocks (`walls.py`); `art/kit/paint_walls.py` has them painted and cuts them into
`art/raw/walls`. `effects.py` paints flames, smoke and foam
(`assets/effects.png`). All need Blender 5.3. All art and sound is original; fonts are under the OFL
(`assets/fonts/OFL.txt`).

The songs in `assets/music` were generated with Google's Lyria 4 from our own descriptions: `tools/songs.py OUTDIR all` makes
them through OpenRouter (it costs money; read the top of the file first). Each part of the world has five: peace, a growing town, power, war and siege. They carry Google's SynthID mark and C2PA origin data: keep
the files as they are.

The film at the start, `assets/intro.mpg`, was made with AI video models (Seedance, Veo and HappyWan) from stills by an OpenAI image model;
`tools/intro.py` has the prompts and the cut, and costs money to run. The game decodes it with [pl_mpeg](https://github.com/phoboslab/pl_mpeg).

## Licence

Everything made for this game is under the [MIT licence](LICENSE): code, art, sound and music. Much of the art was painted
by an image model over our own 3D models, and the songs in `assets/music` were generated by a music model. The film is provided as is; the terms of the services that made it may apply to it as well. The fonts keep their own licence (`assets/fonts/OFL.txt`). `THIRD_PARTY.txt` holds
the licences of the libraries; `python3 tools/licences.py` renews it.

Age of Nations is an independent project. It is not connected with or endorsed by Microsoft, which owns Age of Empires, and
contains none of its code or art.
