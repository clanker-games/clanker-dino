# What to try first (UX pass, 2026-12-14)

A short list for the first time you play after the overnight pass. Each line
says what changed and where to see it. None of it was played in a window:
the checks are headless tests, pictures in `out/ux/` and a bot that plays
whole games (`cargo test --release --test campaign -- --ignored --nocapture`).

1. **Start a new game.** You begin with one squad (Oru) and one trap. The bar
   at the bottom walks you through the first hunt a step at a time: the hunt
   board, the plan, the walk out, the horn. Press 0 in the village to skip
   the lessons.
2. **Walk sideways.** The jitter should be gone: the view now moves in whole
   pixels with the hunter. This was in the game, not the engine.
3. **Win the first hunt.** A panel says what came home, what each trap did,
   who fell and one tip. The village opens as you go, each part with a short
   lesson: the workbench and crafting after the first hunt, the longhouse
   and Teska's squad after the first win, Bram's after the second.
4. **Press Enter on a hunt.** It pauses and shows the keys, the goal and a
   small map: you, your squads, the traps, the trails. No dinosaurs on it.
5. **Look at the ground.** Dinosaurs leave tracks that fade over about 24
   seconds; three toes for raptors, snappers and the tyrant. Birds go up when
   something comes near them, which also tells you where something walks.
6. **Spring the boulders.** Dust, stones and a short shake; a hit lights the
   dinosaur up for a moment.
7. **Ash ridge.** Snappers hunt in pairs and go for your squads.
8. **Old basin.** Two tar pools slow anyone who wades in, dinosaurs too. One
   sits under the rockslide: a tyrant led into it is slow to get out.
9. **Start any hunt after the first.** The region's name and goal show large
   at the top for a few seconds.
10. **After a region's goal.** The hunt board lets you hunt any dinosaur that
   region holds.

## Worth your eye

- **The tyrant may be too easy.** The bot kills it on the first try in every
  game it plays; the hornface and clubtail take two to seven tries. The bot
  dodges perfectly, so a person may do worse. Its numbers are in
  `tuning.toml` under `[species.tyrant]` (telegraph 0.8 s, recover 1.6 s).
- **The clubtail's tail swing is the wall to watch.** A bot that dodges a
  little late and sometimes not at all lost every ridge hunt until it learned
  to run out of the swing's reach rather than dodge on the spot. Now the
  screen says so when one is coming at you (and says to dodge a hornface's
  or the tyrant's charge, until that region's goal is done), and so does the results panel
  after two hits. If it still feels unfair, its
  `attack` ring (5 yd) or `telegraph` (0.7 s) is the place to look.
- **Big dinosaurs now stir** a little sooner when speared while stunned
  (`stir` in tuning). Without it the bot found the hornface could be killed
  with no risk at all.
- **The hunt needs a mouse and keyboard.** On a pad only walk, run, dodge and
  pause work; the engine's pad has A, B and Start, so stab, throw, net and
  horn have no button. Same for the touch controller.
- **The pause stops the clock only.** Nothing can be ordered while paused,
  so the design's open question on commanding mid-hunt is still open.
- Not checked: sound, a real window, a pad, touch.
