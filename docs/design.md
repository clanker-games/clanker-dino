# Dinosaur Hunting Game: Design Direction

Title: Clanker Dino, a working title · Status: pre-prototype, nothing built · Last updated: 2026-12-12

This design comes from the owner's claude.ai chat of July 2026, "Primitive dinosaur hunting game design". The owner's own words from that chat are quoted where they settle something. Ideas the assistant raised there that the owner never confirmed are kept apart under "Proposals", and nothing in them is to be built as settled. Every number is a placeholder to be tuned in play, and lives in `tuning.toml`.

## Pitch

A top-down 2D hunting game in a world of dinosaurs, with primitive gear: spears, ropes, nets, boulders and bait. The player leads a tribe's hunts. Their own hands do the dangerous part: they run the bait, blow the horn and fight with a spear. Squads of villagers do the rest by rules the player sets before the hunt. The terrain is the biggest weapon: a ravine, a slope with boulders on it, a valley a herd runs through.

In the owner's words: "you are trying to capture and or hunt dinosaurs. It could be open world top down 2d. you basically get more upgrade possibilites as you capture and kill more dinosaurs. so you might have a net trap you lead them into. or a valley they run through and you push bolders behind them." And the goal: "each objective feels creative enough that 'you decided' but also its becuase you setup multiple easier routes to accomplish the task."

## Pillars

1. **"You decided."** A hunt's plan comes from the player putting a few general tools (spears, rope, nets, bait, noise, squads with rules) against a place's terrain and a species' behavior. No level has an answer written into it. Dinosaur behavior is the real content: what a species does when it hears, sees or smells something, where it runs when it panics.
2. **Everything starts manual and becomes orchestrated.** Early on the player fights with their own spear, picks up their own sticks and does their own signaling. Late game, squads do the killing, the village does the gathering and the plan does the work. The early verbs never go away.
3. **Terrain is free, gear costs a little.** Every spear, net and rope is crafted. Boulders and ravines are free. A brute-force hunt costs materials and a clever one costs almost nothing. In the owner's words, it should be "Not a heavy drain, just a light pain if you use 40 spears to kill a bronto or something and then die near the end because you got stomped".
4. **A dangerous world, and glory with a cost.** Villagers die on hunts and that is sad but not defeat. In the owner's words: "if you are fighting a trex at the end and 6 out of 10 spearmen die, you will be like that makes sense but not the end of the world sort of thing or take away the glory of killing it".
5. **Readable.** Top-down 2D so the player can see the herd turn, the predator's line and the squad hold. A dinosaur shows what it is about to do before it does it, and when a squad acts, the player can see which rule made it act.

## Core loop

1. **Village.** A pure safe zone. Craft and change equipment, upgrade the village, pick the next objective.
2. **Travel.** Walk out into the world, or fast travel to a region once its main objective has been done.
3. **Plan.** In the region: read the herd and the predator, pick the ground, place the squads and give each its rules.
4. **Hunt.** Bait, run, signal, fight. The plan works, or it falls apart and the player improvises.
5. **Return.** Bring the kill and the materials home. Count the dead. A failed hunt leaves a wounded dinosaur out there with the player's spears in it.

## Settled

From the owner's words in the July chat:

- **The view.** Top-down 2D, open world.
- **Regions and roaming.** "dinos should be setup to naturally roam certain areas. you can always go around the map and try for whatever. but you would also have main objectives from your camp. those would let you fast travel to that region to try completing. or just fast traveling to locations after beating a specific objective might make sense."
- **The village.** "a village you can upgrade things / change equipment". It is a "pure safe zone", because "everywhere else could feel dangerous", and it is safe by fiction: dinosaurs avoid the place, and it is never raided. There are no walls to test.
- **Gear.** Primitive: spears, ropes and the like, with nets and boulders as the owner's examples of traps.
- **Squad rules.** Taken from Slime Rancher's bees: "something simple where you set condition when to fight, flee, and activate (trap). then it is just selected a dinosaur(s), distance, ect". The chat shaped this as an ordered list of condition → action rules, checked top to bottom, first match wins. Conditions: species or size, distance, approaching or fleeing, health, and the horn sounded. Actions: hold or fight, flee to a point, activate a trap, throw bait, make noise.
- **Squads.** "4-6 'squads' per hunt. squads could be like 2 people at the beginning and be upgraded as the village grows. so the control stays about the same as you progress, but the 'output' you feel is much stronger." Each squad has a named leader and semi-anonymous members.
- **The player.** "a full manual player. allows for more tactile and engaging gameplay. you will probably do 'less' intense combat late game and more planning, but it still allows for options of moving / baiting too". The player is the bait-runner and the horn-blower, and a dinosaur's attention sticks to the player first.
- **The player down.** When the player is downed, the hunt fails and the squads run home.
- **Wounds.** "Keeping some damage for a while makes sense." A wounded dinosaur heals slowly, is warier the next time, and the spears thrown into it stay in it.
- **Crafting.** "all equipment must be crafted. Early game, you are picking up sticks and vines and rocks to take home to craft. Late game villages do this passively. So there is some need to be wise with using resources."
- **Commanding mid-hunt.** The owner first suggested Space to pause, zoom out and click a villager to give an order. The assistant suggested the horn as a signal instead, with a slow-motion pause kept for fixing a plan that has gone wrong. The owner then took up the horn as a rule condition. Whether the pause stays too is an open question below.

## Proposals

Raised by the assistant in the chat, never confirmed by the owner. Each waits for the owner's word.

- **Capture as its own economy.** Kills give materials; captured dinosaurs give ongoing value: pens in the village, bait producers, a live lure staked out to draw a bigger predator.
- **Squad types.** Spear squads that hold a line, archer squads on ledges, and a trapper and runner squad that is fast and fragile and does the rigging.
- **Squad size gates heavy traps.** A boulder pile needs 4 bodies to push, a big net 6 to hold. A squad worn down mid-hunt can no longer spring what it was placed for.
- **Rule slots as progression.** Each squad starts with two rules, and village upgrades unlock a third and a fourth. A condition such as "this species" unlocks by studying that species.
- **A hidden default rule.** Every squad's last rule is "flee when something big is close", and when the player goes down, every squad's rule becomes "flee home".
- **Rule icons.** When a rule fires, its icon flashes over the squad, so a failed plan shows which rule went wrong.
- **A training ground** in the village, with a wooden dinosaur on a track, to dry-run a plan.
- **Spear recovery from a carcass.** After a kill the player walks the body and pulls the spears out: some broken, some whole.
- **Leader rules.** The leader is the last of a squad to die, and carries veterancy across hunts. Members refill from the village's population, about one hunt's downtime to refill fully.
- **A food chain per region.** Herbivores graze near water, a predator patrols the herd's edge, scavengers follow kills, so a carcass is free bait.
- **Player-only verbs** for late game: precise rope throws, torches to steer with fire, and re-rigging a sprung trap mid-hunt.
- **Freeform hunts count** toward something, so leaving the objective list is not strictly worse.

## Systems

### The player

| Verb | Notes |
|---|---|
| Walk, sprint | Sprint spends stamina. Every move makes noise. |
| Dodge | A short roll with a moment of safety, as Backwater's. |
| Spear thrust | Close attack. The spear stays in hand. |
| Spear throw | The spear flies, sticks in what it hits, and stays there until pulled out, even if the dinosaur leaves. |
| Horn | A loud noise that squads hear as the "horn sounded" condition, and dinosaurs hear as a noise. |
| Pick up | Sticks, vines, rocks and dropped spears. |

A dinosaur that knows of the player goes for the player before any villager, unless a villager is much nearer or is hurting it.

### Dinosaurs

- Each species is a row in `tuning.toml` (`[species.NAME]`) and at most one move of its own. Its senses are distance, noise and, later, scent.
- One state machine for every species: unaware, alert, flee or approach, telegraph, attack, recover. A state that can hurt is always entered through a telegraph.
- Big bodies: a dinosaur has a turn rate, so a sharp turn is a way to get away from it.
- Herds flee together, away from the noise and along open ground, which is what a valley or a ravine funnels.
- Wounds are kept in the world between hunts: health that comes back at `heal` a day, a wariness that widens its rings, and the spears stuck in it.

### Squads

- A squad is a leader and members, standing at a place the player picked before the hunt.
- Its rules are an ordered list. Every step, the first rule whose condition holds is the one the squad acts on. With no match it holds where it was placed.
- Conditions (M1 needs only the first two): horn sounded, a dinosaur of a size class within a distance, a dinosaur approaching, the squad's health under a part, a dinosaur's health under a part, a species.
- Actions (M1 needs only the first two): activate the trap in reach, flee to a point, fight, throw bait, make noise.
- Members die one at a time. A squad with fewer members than a trap needs cannot spring it.

### Traps

- **Terrain traps** are free and part of the map: boulders on a ravine's lip, a deadfall, a mud flat. A squad springs one with "activate trap". Once sprung it is spent for that hunt.
- **Crafted traps** cost materials and come back if the hunt goes well: nets, rope snares, bait.

### Materials and crafting

- Sticks, vines and rocks lie in the world and are picked up. A spear costs a stick and a rock, a rope costs vines, a net costs rope.
- A spear thrown into a dinosaur that gets away stays in it. A spear in a kill comes back to the player, whole or broken.
- Late game the village gathers by itself between hunts.

### The village

Safe by fiction: dinosaurs never come near it. It is where the player crafts, changes equipment, upgrades the village and recruits squads, and where the hunt's dead are counted. Its population is the squads' reinforcements.

### The world

Regions, each with its own species roaming its own areas. Main objectives are given at the village. Doing one opens fast travel to its region.

## On Clanker Engine

- **Canvas.** Proposed: 640×360, as Backwater, at 4 pixels a yard. A large dinosaur is 6 to 10 yards long, so a squad, a boulder and a raptor are all readable at once.
- **Input.** The game sets `POINTER` and `KEYS`. Proposed controls: move with the arrows or WASD, aim with the mouse, left button thrusts, right button throws, `a` dodges or sprints when held, `b` picks up or works what is in reach, Shift does nothing yet, the digits pick a squad on the plan screen, and the horn on its own key: `start` is taken by the menu, so the horn is the middle button or a digit. To settle in M1's play.
- **Numbers** live in `tuning.toml`, a table a system and a row a species, as Backwater keeps them.
- **Squad movement** uses the engine's `distance_field` from the squad's goal, the way the chase toy moves a crowd, with the anti-jitter rules from the guide's "Many entities".
- **Boulders** in M1 are a scripted roll down a fixed line from the lip to the ravine floor, with a hit when they cross a dinosaur. The engine's rigid bodies are there if a later trap needs real physics.
- **Rules are tested headless.** A run is exact, so a whole plan is a test: place the squad, give it rules, script the player's run and the horn, and check which dinosaur is where and hurt how many steps later. Swapping two rules is a second test.
- **The debug overlay** shows each squad's rules, the one firing, and each dinosaur's rings and state.
- **Saving** is the engine's: the village, materials, squads and every wounded dinosaur's state.
- **Sound.** The engine's rule is that an animal's voice is a recording from its library of real animals. Dinosaurs have no recordings, so their voices are an open question: real animals pitched down, or layers.

## What Backwater lends

Backwater (`clanker-backwater`) is a top-down hunting game on the same engine, already built through its M8. A game's `[dependencies]` can only be `engine` and `serde`, so nothing is shared as a crate: what fits is copied and changed here, and anything that a third game would also want is a candidate for the engine, which is the owner's call.

| Backwater module | What this game takes | What has to change |
|---|---|---|
| `noise.rs` | One list of noises a step, loudness in yards, `heard()`, rings drawn | The horn is a noise the squads hear as a condition, not only the dinosaurs |
| `animals.rs` | One state machine for all species, rings `aware`, `react`, `attack`, telegraph before harm, a row a species | Big bodies with a turn rate, herds, wariness kept between hunts, attention that prefers the player |
| `spear.rs` | Thrown, stuck in the animal, stays when it leaves, pulled out with `b` | Many spears in one dinosaur, kept in the save, some broken on recovery |
| `tools.rs` | Bait with a plume, the call as a noise thrown on purpose | Bait as a squad action, crafted from materials |
| `hunter.rs` | Walk, sprint, roll with safe frames, stamina, health | No sneak or weapon swap at first; the horn added |
| `hunt.rs` | Phases, death losing what was carried, the save as a `Bank` | Death is the rout home, and the bank holds materials, squads and wounded dinosaurs |
| `terrain.rs`, `camera.rs`, `scenarios.rs` | Ground kinds by map cell, a follow camera, scenarios a test starts from | A ravine and a lip with boulders as kinds of ground |

Where this game is new: squads and their rules, traps that squads spring, crafting, the village, regions with persistent wounded dinosaurs. Backwater has none of these. Its reputation economy and its gear that gets worse do not carry over.

## Milestones

Build them in order. Each ends with its checks passing headless and the owner having played it. The riskiest part, squads acting on rules in a trap plan, is in M1 and M2.

**M1: The ravine hunt (vertical slice, do this first).** One region: a valley with a ravine and boulders on its lip. The player with a spear and the horn. One herbivore species in a small herd, and one predator. One 2-person squad with two rules. If luring the predator into the ravine and bringing the boulders down on it is fun, the core idea works.

- The player walks, sprints and dodges with stamina; the spear thrusts and throws, and a thrown spear sticks and stays; the horn is a noise.
- The herd grazes, notices by distance and noise, and flees together.
- The predator patrols near the herd, notices, telegraphs, charges and recovers. Its attention sticks to the player.
- Boulders on the lip: a squad's "activate trap" rolls them down; a dinosaur in their line is hurt badly.
- One squad of 2 at one of a few marked places, with two rule slots. A small plan screen before the hunt picks its place and each slot's condition and action from a short list: conditions "horn sounded" and "a big dinosaur within N yards"; actions "activate trap" and "flee to a point".
- The player downed ends the hunt: the squad flees and the hunt is lost. A wounded predator keeps its health and the spears in it when the scenario restarts.
- Checks: with "activate trap when horn sounds", a horn blown when the predator is in the ravine lands the boulders on it; with "flee when a big dinosaur is near" above "activate trap when horn sounds", a predator near the squad makes it run before the horn, and with the rules swapped, it springs the trap and is caught; the predator goes for the player before the squad; a thrown spear stays in a dinosaur that flees; no harm without a telegraph first; a scripted lure and horn kills or cripples the predator in 30 to 90 seconds; determinism and restore.

**M2: Plans.** Two or three squads, the full rule vocabulary of conditions and actions, a plan screen to place squads and drag rules into order, a dinosaur health condition, a second terrain trap, squad size gating a trap, and the slow-motion pause if the owner keeps it.

**M3: Hunts that cost.** Materials in the world and picking them up, crafting spears, rope and nets, a net trap, spears used up and recovered, wounded dinosaurs that heal slowly and grow warier, and the save.

**M4: The village.** The safe village, crafting and equipment there, squads that grow with the village, named leaders, deaths counted and members refilled, and walking out to the region and back.

**M5: The world.** Several regions with species that roam their own areas, main objectives from the village, and fast travel that opens with each objective done.

**M6: More dinosaurs.** New species, each one row and one move, and the bigger traps they call for.

**M7: The big hunts.** Four to six squads, the largest dinosaurs, and late game's passive gathering.

Capture, and whatever it adds, is placed once the owner decides on it.

## Open questions

For the owner. The first five are needed before M1.

1. **The name.** Clanker Dino is a working title.
2. **One open map or regions launched from the village?** The chat had both: walking anywhere, and fast travel to regions. M1 is one region either way, but the save and the camera follow from this.
3. **Commanding mid-hunt.** Horn only, the horn plus a slow-motion pause to re-order squads, or a full pause as first suggested?
4. **The canvas and controls** as proposed under "On Clanker Engine", or something else.
5. **M1's two species.** Which herbivore and which predator, by name and size: for example a small herd grazer and a raptor-sized predator.
6. **Capture.** A full economy with pens and live bait, capture as just another way to finish a hunt, or left out at first.
7. **Squad types** (spear, archer, trapper) or one kind of squad whose gear decides what it does.
8. **Dinosaur voices.** Real animal recordings changed in pitch, or made from layers.
9. **Which of the Proposals** to take, and which to drop.
