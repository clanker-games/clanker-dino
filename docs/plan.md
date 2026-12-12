# Plan and status

The milestones are in `design.md`. This is where the work stands.

## Status, 2026-12-12

**Nothing is built yet.** The project was made from the engine's template (by hand: the engine's `cargo new-game` could not build on the agent's machine, which has no ALSA, so `template/` was filled as `crates/ship/src/new_game.rs` fills it). `docs/design.md` holds the design and the milestones. M1, the ravine hunt, is next.

The owner asked on 2026-12-12 for the agent to go ahead without waiting for play-testing, which the owner can do on Monday 2026-12-14 at the earliest. Each open question M1 needs was given a default, listed under "Defaults chosen" below, each easy to change.

## Defaults chosen

Picked by the agent on 2026-12-12 for the open questions of `design.md`, pending the owner's word:

- **Name:** Clanker Dino, a working title (`NAME` is `dino`).
- **Map:** M1 is one region. Whether the world is one open map or regions launched from the village waits until M4.
- **Commanding mid-hunt:** the horn only. No pause in M1.
- **Canvas and controls:** 640×360 at 4 pixels a yard, as proposed in `design.md`, with the horn on Shift (the middle button is hard on a laptop's pad).
- **M1's species:** the duckbill, a herd grazer about 5 yards long, and the raptor, a predator about 3 yards long that hunts alone.
- **Voices:** none in M1. The game is silent until the owner picks.

## Notes for the next session

- `serde = "=1.0.229"` is yanked on crates.io, so a fresh lock cannot be made. `Cargo.lock` was copied from `clanker-backwater`, which locks the same version; keep it committed.
- On a machine without ALSA, `cargo test` and `cargo clippy -p dino --all-targets -- -D warnings` work; `cargo sim`, `cargo play` and `cargo lint` (which builds the tools) do not.
