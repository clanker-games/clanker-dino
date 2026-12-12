# Plan and status

The milestones are in `design.md`. This is where the work stands.

## Status, 2026-12-12

**M1, the ravine hunt, is built and its checks pass headless. Nobody has played it yet:** the owner plays it on Monday 2026-12-14 at the earliest. M2, plans, is next.

The project was made from the engine's template by hand: the engine's `cargo new-game` could not build on the agent's machine, which has no ALSA, so `template/` was filled as `crates/ship/src/new_game.rs` fills it.

What M1 has, by module (AGENTS.md lists them):

- `plan.rs`: the plan screen. The squad's spot (Lip, Ridge or Pasture edge) and two rules, each a condition (never, horn sounds, a predator within 10, 20 or 30 yards) and an action (hold, spring trap, flee). The plan stays from hunt to hunt.
- `player.rs`: walk, sprint and dodge on stamina, the thrust and the throw at the pointer, spears picked up by walking over them or a carcass, the horn, harm, knockback and going down.
- `dinos.rs`: one state machine for both species, from Backwater's animals: graze or patrol, alert, flee, chase, telegraph, lunge, recover, stunned, dead. The raptor goes for the player unless a villager is much nearer (`prefer_player`). A badly hurt raptor runs when its stun ends.
- `noise.rs`: Backwater's noise, with the horn and the boulders as kinds. A duckbill that takes flight stampedes, and the herd goes with it.
- `squads.rs`: the rules read top-down every step; the first that holds and can be done is acted on. Spring trap sends the crew to the pile; flee runs home and out of the hunt. One hit kills a villager. When the player goes down every squad runs.
- `boulders.rs`: the trap. The crew heaves (0.5 s), the boulders fall (0.6 s) and hit everything in the zone on the ravine floor: a dinosaur takes 5 harm and is stunned 4.5 s, a villager dies, the player takes 1.
- `scenarios.rs`: `plan`, `hunt`, `ravine`, `herd`, `duel` and `empty`.
- `lib.rs`: the phases (plan, hunt, won, rout, over), the step's order, what a raptor that lives carries into the next hunt (its health, healed by `heal`, its spears, and `wary` per hunt it was hurt in), and the per-step check: everything in the valley, no lunge without its telegraph, every spear accounted for.

The M1 checks, in `tests/`: the horn springs the trap on the raptor behind the player (`trap.rs`); the top rule decides, flee-when-near above trap-on-horn and the other way round (`trap.rs`); the raptor goes for the player before a villager (`dinos.rs`); a thrown spear stays in a fleeing duckbill (`dinos.rs`); the lunge comes after its telegraph, in a test and in the per-step check under random input (`dinos.rs`, `world.rs`); a played lure from the plan screen's defaults wins the hunt in about 21 seconds (`hunt.rs`); going down loses the hunt and routs the squad, and a raptor that lives keeps its wounds and spears and is warier (`hunt.rs`); determinism, restore and fuzzing from four starts (`world.rs`). `tests/shots.rs`, ignored by default, writes pictures to `out/`.

Not checked: how any of it feels. Nothing has been played, and `cargo sim`, `cargo play` and `cargo lint` were not run (no ALSA on the agent's machine).

## Defaults chosen

Picked by the agent on 2026-12-12 for the open questions of `design.md`, pending the owner's word:

- **Name:** Clanker Dino, a working title (`NAME` is `dino`).
- **Map:** M1 is one region. Whether the world is one open map or regions launched from the village waits until M4.
- **Commanding mid-hunt:** the horn only. No pause in M1.
- **Canvas and controls:** 640×360 at 4 pixels a yard, as proposed in `design.md`, with the horn on Shift (the middle button is hard on a laptop's pad).
- **M1's species:** the duckbill, a herd grazer about 5 yards long, and the raptor, a predator about 3 yards long that hunts alone.
- **Voices:** none in M1. The game is silent until the owner picks.
- **Controls:** WASD or arrows move, Space held sprints, X dodges, Shift blows the horn, the left button thrusts and the right throws at the pointer. Spears are picked up by walking over them, so `b` is free for the dodge. The design's proposal had `a` for the dodge and `b` for pick up; both are one line each in `player.rs` to swap.
- **The boulders** drop on a rect of the ravine floor (`[boulders] zone`) after the heave and the fall, instead of rolling down a line. They hit everything under them, the player and villagers included, so where the player stands when they blow the horn matters.
- **The raptor's attention:** it turns from the player to a villager only when the villager is nearer than 0.4 of the player's distance (`prefer_player`).
- **Wounds between hunts:** in M1 a "day" is one hunt. A raptor that lives heals a third of its health and keeps the spears in it, and its rings widen by a quarter for each hunt it was hurt in, up to double.

## Tuning notes from the headless runs

- In the played lure the player sprints out of stamina just after the horn and walks back to the stunned raptor; at 3 s of stun it had woken up before the player reached it, so the stun is 4.5 s. Worth watching in play.
- The raptor in the ravine rides the north wall in some runs; the ravine is 12 yards wide.

## Notes for the next session

- `serde = "=1.0.229"` is yanked on crates.io, so a fresh lock cannot be made. `Cargo.lock` was copied from `clanker-backwater`, which locks the same version; keep it committed.
- On a machine without ALSA, `cargo test` and `cargo clippy -p dino --all-targets -- -D warnings` work; `cargo sim`, `cargo play` and `cargo lint` (which builds the tools) do not.
- Pictures without the tools: `cargo test --test shots -- --ignored` writes PNGs to `out/`.
