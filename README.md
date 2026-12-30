# Age of Nations

A fast 2D real-time strategy game in Rust, in the spirit of Age of Empires II: eight civilizations, counters, castles,
ships, a live market, captives, monks, and ground that matters. Play against the computer or online with up to eight players.

![A town under siege](docs/battle.jpg)

| | |
|---|---|
| ![A town in the Feudal Age](docs/town.jpg) | ![Ships in every direction](docs/ships.jpg) |

This is an early version: expect rough edges, and please [report them](https://github.com/arturodz/ageofnations/issues).

## Play

There is no finished download yet; it will appear under [Releases](https://github.com/arturodz/ageofnations/releases).
Until then, build it yourself. It takes a few minutes the first time.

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
- To pass the game on, copy `target/release/ageofnations` (`ageofnations.exe` on Windows) and put the `assets` folder next
  to it. The program is not signed: on a Mac that downloaded it, run `xattr -dr com.apple.quarantine` on the folder; on
  Windows choose "More info", then "Run anyway".
- `git pull` and the same `cargo run` line bring you to the newest version. Everybody in an online match needs the same one.

Target minimum: a 5th-generation i5 with integrated graphics and 8 GB of memory, using light graphics
(Settings, or `--low`). Machines with four threads or fewer start with light graphics.

### Controls

| | |
|---|---|
| Select / select all of a kind on screen | click or drag / double-click |
| Move, attack, gather, build | right-click |
| Queue orders, or train five | hold Shift |
| Command buttons | `Q W E R T / A S D F G / Z X C V B`, by position |
| Next idle villager / soldier | `.` / `,` |
| Town center, barracks, stable… | `H`, `Ctrl+B`, `Ctrl+L`… (with Shift: select all of them) |
| Control groups | `Ctrl+1`–`9`, then `1`–`9` |
| Turn a gate while placing it | `Tab`, or drag |
| Trade, borders, building grid, performance | `F2`, `F6`, `F7`, `F9` |

All of these except the control groups can be rebound under Settings → Keys, which also switches the command buttons to classic letters.

### Worth knowing

- Archers and siege reach farther from high ground, and everyone hits harder downhill. Attacks from the side or behind hurt more.
- **Capture** makes ground melee soldiers take villagers alive. Captives work for you, and can be taken back.
- Monks convert anything that moves, ships included.
- Gates open for you and your allies and close behind them, but anyone can slip through while they stand open. Lock one from its panel to stop everybody, yourself included.
- Click an ally's building to send tribute.
- Market prices follow what everyone buys and sells.
- Fish and forests come back slowly if you leave some. Wild animals keep away from towns.

## Host a server

    cargo run --release -p server            # UDP 4655, ratings kept in ./ratings.bin

or on any small Linux machine near your players:

    docker build -t aon-server .
    docker run -d --restart=always -p 4655:4655/udp -v aon:/data aon-server

Open UDP 4655 in the firewall, then enter the address on the Online screen. The server only orders and relays commands;
the game itself runs on the players' machines, so one core and a little memory go a long way. Latency is what matters:
choose the region by where the players are. It must accept raw UDP, which ordinary Cloudflare Workers do not.

The ratings file is the only thing stored. Use a fresh one for every test run (`server 4699 /tmp/test-ratings.bin`),
so old ratings do not affect matchmaking.

## Computer opponents

The built-in AI needs nothing. Optionally, Claude can set its overall strategy about once a minute per computer team while
the fast AI plays. It runs only on the host's machine, only when
credentials are present, and it costs API credit:

    ant auth login                           # or set ANTHROPIC_API_KEY

`AON_MODEL` changes the model (default `claude-opus-5-5`).

## Develop

    git tag v0.1.0 && git push --tags        # builds all three systems and drafts a release to look over and publish
    cargo test --release                     # rules, determinism, networking on a bad line, music
    cargo test --release -p server --test storm -- --ignored --nocapture    # a 32-minute match, command delay, server load
    cargo run --release -p client -- --bench            # drawing speed; add --low or --full
    cargo run --release -p sim --bin arena -- bench     # simulation cost, 8 × 500 units
    cargo run --release -p sim --bin arena -- balance 40    # win rate of every civilization
    cargo run --release -p sim --bin arena -- levels 24     # each difficulty against the next
    cargo run --release -p sim --bin arena -- growth 4      # population over time, 8 hard computers
    cargo run --release -p client -- --smoke --server 127.0.0.1:4699    # plays, drops and rejoins online
    cargo run --release -p client -- --soundtrack DIR   # writes the original songs as WAV

| Crate | |
|---|---|
| `sim` | the whole game as an integer-only, deterministic simulation at 20 ticks a second |
| `net` | wire format, client connection, delay control |
| `server` | lobbies, matchmaking, ratings, relaying and replaying commands |
| `client` | drawing, interface, sound and music, optional Claude strategy |
| `spritegen` | makes the art |

Any change to `sim` changes the rules for everyone in a match: bump `VERSION` in `net` so old clients are refused.

### Art

The look, the prompts and the rendering rules are in [art/LOOK.md](art/LOOK.md).

Buildings are blocks rendered in Blender (`art/kit`) with paint over them, in `art/town`; `cargo run --release -p spritegen -- pack` lays them
on `town.png`, with their height in `height.png` and their shade and worn ground in `plot.png`. `ageofnations --shot FILE --quarter`
saves a picture of all of them.

`cargo run --release -p spritegen -- gen [names]` asks the Codex CLI to paint missing sheets into `art/raw`
(needs `codex login`); `-- pack` cuts them into `assets/`. Units are modelled, posed and rendered by scripts in
`art/blender`: `blender -b -P art/blender/units.py -- [names]` renders sheets into `art/raw/units`, and `pack` lays them on
`assets/units0.png` and `units1.png`. Their clothes are painted: `units.py -- cards` draws a plain figure from four sides,
`spritegen -- paint` has Codex paint over it, and the next render wraps the painting round the model.
Last, `art/kit/paint_units.py` has every finished sheet painted over frame by frame; the sheets in git are those paintings, so render
into a folder of your own before painting again.
Ships are modelled in `art/kit/ships.py` and painted over by `art/kit/make_ships.py`, in eight directions, into `art/ships`.
Walls and gates start as plain blocks (`walls.py`); `art/kit/paint_walls.py` has them painted and cuts them into
`art/raw/walls`. `effects.py` paints flames, smoke and foam
(`assets/effects.png`). All need Blender 5.3. All art, sound and music is original; fonts are under the OFL
(`assets/fonts/OFL.txt`).

## Licence

Everything made for this game is under the [MIT licence](LICENSE): code, art, sound and music. Much of the art was painted
by an image model over our own 3D models. The fonts keep their own licence (`assets/fonts/OFL.txt`). `THIRD_PARTY.txt` holds
the licences of the libraries; `python3 tools/licences.py` renews it.

Age of Nations is an independent project. It is not connected with or endorsed by Microsoft, which owns Age of Empires, and
contains none of its code or art.
