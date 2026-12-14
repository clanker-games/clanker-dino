# Clanker Dino

A top-down dinosaur hunting game with primitive gear on Clanker Engine, a 2D engine in Rust made for AI agents: everything is code or plain data, and every frame can be run, read, drawn and checked headless. The player is the fully manual bait-runner and horn-blower, and squads of villagers act on short ordered lists of condition and action rules. `docs/design.md` is the design and its milestones, M1 onward: build them in order. `docs/plan.md` is where the work stands and the defaults the agent chose for open questions: read it before any code.

## Tools

- Clanker Engine, at `../clanker-engine`, used by path. Its guide, `../clanker-engine/docs/guide.md`, is how to make a game with it: read it first. The reference docs it links, and the source of its crates, are there too. Nothing else in that repository is about making a game.
- `cargo sim`, `cargo play` and `cargo ship`, the engine's tools for this game, in `tools/`.
- Rust 1.99.0, pinned by `rust-toolchain.toml`.
- No other crates in the game: a test fails if `[dependencies]` holds anything but `engine` and `serde`.

## The project

- The canvas is 640×360, at 4 pixels a yard. The window scales it ×2, and screenshots ×1 unless `--scale` says otherwise.
- The origin is top-left, +x is right, +y is down. Units are pixels and seconds.
- The game steps at a fixed 60 Hz. Frame 0 is the state after `new`, frame N the state after N steps.
- `src/lib.rs` is the game, a `World` that implements the engine's `Game`, whose `NAME` is `dino` and `TITLE` `Clanker Dino`: the phases, the order of a step and the per-step check. `tuning.toml` holds every number, in yards and seconds; `yd` and `steps` turn them into pixels and steps. Asset files go in `assets/`: the palette, the sprites and the ground maps, which `python3 art/make_assets.py` writes from the generators in `art/` (edit those, never the files, then run it and list any new file in `ASSETS`). The dinosaur sprites are separate: `python3 art/make_dinos.py [species]` renders them from the models in `art/dinos.py` (needs numpy and Pillow, takes a few minutes, caches per species in /tmp) into `assets/dinos.png` and `assets/dinos.sprites`; `tests/dino_art.rs` checks them. The hunters work the same way: `python3 art/make_people.py` renders the player, a squad member and a leader from `art/people.py` into `assets/people.png` and `assets/people.sprites`, each frame with a `hand` and a `back` point, and the spear is its own sprite (`held_spear`) that the engine draws at the hand (held items, engine A153); `tests/people_art.rs` checks them.
- One module per system: `village.rs` (the village between hunts, its stations, upgrades, crews, gatherers and the dead), `plan.rs` (the plan screen), `player.rs`, `dinos.rs` (every species, one state machine: grazers that flee, grazers that defend, predators), `noise.rs`, `squads.rs` (rules, members, fights and shouts), `traps.rs` (the boulders, the deadfall, the pit and any trap of `[[traps]]`), `stock.rs` (the village's stock, materials in the valley, crafting), `nets.rs` (the player's net), `valley.rs` (a region's ground and how bodies move over it), `terrain.rs` (each region's rock worn and bulging into a natural outline, which is also what stops bodies, and the walls of its winding `ravines`; the ground map's cells, trails, woods and props laid out by hash, never state; the village's ground and trees), `scenery.rs` (each region's look, named by `[valley] look`, and the hash), `regions.rs` (the regions, their objectives and quarries, their groups, the trail on and fast travel), `camera.rs` (the view, locked to the hunter's whole pixel, with an eased lean toward the pointer), `intro.rs` (a new game's easy start: what opens when, and the lessons and their cues, up to crafting, setting out and the deadfall and pit), `villagers.rs` (the people at home walking between the huts, the stations and the fire: scenery worked out from the tick, never state), `hud.rs` and `scenarios.rs` (where a world starts, by `start` in the tuning).
- The buttons are `left`, `right`, `up`, `down`, `a`, `b` and `start`. In the window: arrows or WASD, Space or Z for `a`, X for `b`, Enter for `start`. Game code reads `Input`, never keys.
- The mouse is read only by a game that sets `Game::POINTER`: then `Input` has the left, right and middle buttons and the pointer in canvas pixels, and scripts write it as `mouse_left@120,40`. The guide has the rest.
- The game sets `POINTER` and `KEYS`. In the hunt: WASD moves, Space (`a`) held sprints, X (`b`) dodges, Shift blows the horn, the left button thrusts and the right throws at the pointer, 1 or the middle button lays a net. In the village the arrows or WASD walk, Enter or Space on a station's mat opens the plan screen on its tab, and the gate east sets out; in the valley the trail home at the south-west corner gives the hunt up. On the plan screen the arrows pick and change, 1 to 3 pick a squad, 4 the crafting and 5 the village's upgrades and gear, Shift with up or down moves a rule, a click picks a tab, steps a value or stands the squad on a spot of the map, and Enter (`start`) begins.
- `tests/dependencies.rs` checks the dependencies; `tests/world.rs` the whole game (scenarios, determinism, restore, fuzzing); `tests/trap.rs` the rules and the boulders; `tests/plans.rs` M2's squads, conditions, actions, the deadfall and the plan screen; `tests/costs.rs` M3's stock, crafting, nets, bait and saves; `tests/village.rs` M4's village, stations, upgrades, crews, the dead and the trail home; `tests/regions.rs` M5's regions, objectives, trail on and fast travel; `tests/species.rs` M6's hornface, clubtail, armor, pit and kind rules; `tests/big.rs` M7's six squads, gatherers, the tyrant, the longnecks and the Old basin; `tests/scenery.rs` the art pass's looks; `tests/terrain.rs` the second art pass's assets, rock outlines and sliding; `tests/dinos.rs` the dinosaurs; `tests/hunt.rs` whole hunts; `tests/walk.rs` smooth walking (the view locked to the hunter, whole pixels on an even beat); `tests/intro.rs` the easy start (its lessons, a guided first hunt played as it says, what opens when, skipping, old saves; the later lessons for crafting, new ground and traps; its ignored `shots` and `later_shots` write `out/ux/after/`); `tests/villagers.rs` the people at home (as many as are home, off the huts, a pixel at a time); `tests/snapper.rs` the snappers (where they hunt, whom they go for, their size and speed); `tests/prey.rs` what a hunt is after once a region's objective is done; `tests/common/mod.rs` is what they share. `tests/shots.rs` is ignored by default and writes pictures to `out/`.
- `Cargo.toml` pins the engine's commit in `[workspace.metadata.engine] rev`, and `.github/workflows/ship.yml` builds the game on GitHub for Windows, Linux and the browser from it.
- `NOTES.md` is what changed for the players, which each release carries and the launcher and the games page show: a draft under `# Next`, then each release's notes, newest first. The guide's "Release notes" has its shape.

## Working rules

- Change only this folder. The engine is read-only.
- Check the engine's API against its guide and source, not memory.
- Write tests with the code. A feature without a headless test is not finished.
- Keep tool output short by default, because it lands in an agent's context. Write full dumps to files.
- `cargo test` and `cargo lint` both pass when the work is done.
- A change a player would notice adds its line under `# Next` in `NOTES.md`, in the player's words, in the commit that makes it. Before a release is tagged, `cargo ship notes TAG` makes the draft that tag's notes: commit it, then tag.

## Environment

- Windows 11. The default shell is PowerShell.
- The folder is a git repository on branch `main`.

## Commands

- `cargo test`: every test of the game.
- `cargo lint`: clippy on the game and its tools with warnings as errors. It enforces the bans that keep game code deterministic.
- `cargo sim run --input "right:40 right+a:20"`: run a script headless. It prints the frames and the hash, and writes the state, the events and the replay in `out/sim`. `--get PATH` prints one field of the end state, `--events all` the events.
- `cargo sim run --input "right:40" --shot end`: the same with a ×2 PNG of the end frame in `out/sim`. `--sheet every:10` puts up to 16 frames on one sheet, and `--pick X,Y` names every draw command that wrote that pixel.
- `cargo play`: the window, to play. R resets, F12 bookmarks the frame on screen, Esc quits. It applies edits to `tuning.toml` and the asset files as they are saved. An agent that opens it gives it `--out out/test/NAME`.
- `cargo sim assets` draws every sprite and map on one sheet, `cargo sim sound NAME` writes a sound as a WAV and a picture, `cargo sim check` and `cargo sim fuzz` check runs, and `cargo sim search` finds input that reaches a goal. `cargo sim run --help` lists every flag, and the guide has the rest.
- `cargo ship`: the game for people without Rust, in `out/ship`: a zip for this machine and a zip of the web page for itch.io. `cargo ship serve` plays the web page on localhost, and `cargo ship pin` pins the engine's commit for CI. The guide's "Shipping" has the rest.
- `python ../clanker-engine/scripts/sound_pick.py "a big dog barking once" --animal dog`: an animal's sound, cut from the engine's library of recordings that are free to use and ordered by the ear; `open` gives the owner a page to click each clip and pick one; `take CLIP ASSET` puts one in the game with its credit in `CREDITS.txt`, which `cargo ship` ships. An animal is a recording, never layers or sfxr. The guide's "Sound" has the rest.
