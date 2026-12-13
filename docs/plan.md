# Plan and status

The milestones are in `design.md`. This is where the work stands.

## Status, 2026-12-12

**Art pass (2026-12-12):** each region has a look (`[valley] look`: ravine, flats, ridge, basin) drawn by `scenery.rs`: its own ground, patches, plants and rock with south faces and shadows; the village has thatched huts, a fire ring, racks, props by each station, a tree line and gate posts (no walls, per the design). Gameplay, collision and tuning are unchanged; `tests/scenery.rs` checks the looks differ and stay put.

**Second art pass (2026-12-12):** Matthew found the first pass not game-ready. The art is now pixel art from one 32-color palette (`assets/palette.txt`) at the game's 4 pixels a yard: sprites and ground tiles in `assets/`, drawn by Python generators in `art/` (`python3 art/make_assets.py`). `terrain.rs` lays each region out: the rock rects are worn back from corridors and bulge out on their outer sides (never into a floor), with cliff faces, rims and shadows from the engine's ground rules; gravel spills out of corridor ends, trails are worn in, woods grow along the edges, props (trees, tree ferns, cycads, boulders, bones, logs) are placed by hash. Collision follows the drawn rock: `valley::move_body` slides bodies along the worn edge. The village has a tile ground with paths, sprite huts, the longhouse, an animated fire and racks; the traps use boulder and log sprites and a branch-covered pit. Still vector: the dinosaurs, people, HUD and station mats.

**Dinosaur art pass (2026-12-12):** every species is now a pixel-art sprite in the same palette, rendered by `art/dinos.py` (shaded 3D shapes, baked outline, dithered onto the palette ramps) and written by `python3 art/make_dinos.py` to `assets/dinos.png` and `assets/dinos.sprites`: 16 headings, each with stand, four walk frames, crouch (the telegraph, which also flashes), slumped (stunned, with a daze sprite overhead) and dead, plus a cast shadow. `dinos::draw` picks the frame; shadows draw under every dino, and caught nets draw over them. Collision and tuning are unchanged; `tests/dino_art.rs` checks every frame is there, the heading mapping, and that each sprite's size matches its body. Still vector: people, HUD, station mats, the telegraph line and stuck spears. Weak spots: the dead pose's splayed legs, walk frames that barely differ from above, and the clubtail's crouch is hard to see.

**People art pass and held spears (2026-12-13):** the hunters are pixel art in the same palette, rendered by `art/people.py` on the dino renderer (`art/dinos.py`) and written by `python3 art/make_people.py` to `assets/people.png` and `assets/people.sprites`: `person_player` (red tunic), `person_member` (blue) and `person_leader` (blue with a feather), each at 16 headings with stand, four walk frames, thrust, throw and down. Every frame but down marks a `hand` point (where the spear is gripped, at the angle it points, `behind` when the hand is on the far side) and a `back` point (for a slung spear, not drawn yet). The spear is its own sprite, `held_spear`, which `player::draw` and `squads::draw` hand to the engine with `.hold("held_spear", 0, "hand")`; the engine draws it at the point, turned to the point's angle and layered by `behind`. That needs the engine's held items (A153), on the engine's branch `hold-points`, commit 13b17c0, which `Cargo.toml` pins and which is not on the engine's main until Matthew says yes. `player::person_frame` picks the frame from a heading, a pose and the distance walked. `tests/people_art.rs` checks the frames, the points, the mapping and what draws. Weak spots: the people are drawn larger than life and seen more upright than the ground so they read, and are still small at full-scene scale; the outlined spear is thick; the down pose is rough; the village has no villagers to draw; the HUD is untouched.

**All seven milestones are built and their checks pass headless: M1, the ravine hunt, M2, plans, M3, hunts that cost, M4, the village, M5, the world, M6, more dinosaurs, and M7, the big hunts. Nobody has played any of them yet:** the owner plays them on Monday 2026-12-14 at the earliest. What comes next waits on the owner: playing it, the open questions in `design.md` (capture above all), and the tuning notes below.

The project was made from the engine's template by hand: the engine's `cargo new-game` could not build on the agent's machine, which has no ALSA, so `template/` was filled as `crates/ship/src/new_game.rs` fills it.

What M1 has, by module (AGENTS.md lists them):

- `plan.rs`: the plan screen. The squad's spot (Lip, Ridge or Pasture edge) and two rules, each a condition (never, horn sounds, a predator within 10, 20 or 30 yards) and an action (hold, spring trap, flee). The plan stays from hunt to hunt.
- `player.rs`: walk, sprint and dodge on stamina, the thrust and the throw at the pointer, spears picked up by walking over them or a carcass, the horn, harm, knockback and going down.
- `dinos.rs`: one state machine for both species, from Backwater's animals: graze or patrol, alert, flee, chase, telegraph, lunge, recover, stunned, dead. The raptor goes for the player unless a villager is much nearer (`prefer_player`). A badly hurt raptor runs when its stun ends.
- `noise.rs`: Backwater's noise, with the horn and the boulders as kinds. A duckbill that takes flight stampedes, and the herd goes with it.
- `squads.rs`: the rules read top-down every step; the first that holds and can be done is acted on. Spring trap sends the crew to the pile; flee runs home and out of the hunt. One hit kills a villager. When the player goes down every squad runs.
- `boulders.rs` (now `traps.rs`, M2): the trap. The crew heaves (0.5 s), the boulders fall (0.6 s) and hit everything in the zone on the ravine floor: a dinosaur takes 5 harm and is stunned 4.5 s, a villager dies, the player takes 1.
- `scenarios.rs`: `plan`, `hunt`, `ravine`, `herd`, `duel` and `empty`.
- `lib.rs`: the phases (plan, hunt, won, rout, over), the step's order, what a raptor that lives carries into the next hunt (its health, healed by `heal`, its spears, and `wary` per hunt it was hurt in), and the per-step check: everything in the valley, no lunge without its telegraph, every spear accounted for.

The M1 checks, in `tests/`: the horn springs the trap on the raptor behind the player (`trap.rs`); the top rule decides, flee-when-near above trap-on-horn and the other way round (`trap.rs`); the raptor goes for the player before a villager (`dinos.rs`); a thrown spear stays in a fleeing duckbill (`dinos.rs`); the lunge comes after its telegraph, in a test and in the per-step check under random input (`dinos.rs`, `world.rs`); a played lure from the plan screen's defaults wins the hunt in about 21 seconds (`hunt.rs`); going down loses the hunt and routs the squad, and a raptor that lives keeps its wounds and spears and is warier (`hunt.rs`); determinism, restore and fuzzing from four starts (`world.rs`). `tests/shots.rs`, ignored by default, writes pictures to `out/`.

What M2 adds:

- `squads.rs`: three squads from `[[squads.roster]]`: Oru (2) on the Lip, Teska (3) on the Gap top, Bram (2) on the Pasture edge, three rule slots each. New conditions: a predator within N yards and closing (`approach_N`), a predator under N percent of its health (`wounded_N`), the squad has lost a member (`lost`). New actions: fight (each member throws its own two spears at the nearest predator in 14 yards; real spears that stick, drop and can be picked up) and shout (a loud noise that draws a predator to the squad, once every 4 s).
- `traps.rs`: the traps are a list, `[[traps]]`. The boulders as before, and a deadfall: a log over a new gap in a rock wall north of the pasture, crew 3, quick (0.2 s heave, 0.2 s fall), 2 harm and a 7 s stun. A squad springs the nearest ready trap within 20 yards of its spot that its living members can crew, so a squad of two cannot spring the deadfall, and Teska's squad cannot once it loses one.
- `valley.rs`: rocks and bare floors are lists; the wall with its gap is two more rocks.
- `plan.rs`: tabs for the three squads (or 1 to 3), the spot, three rules, Start. Shift with up or down moves a rule up or down the list. The mouse picks a tab, steps a value (left half back, right half on) and stands the squad on a spot by a click on the map in the corner. A line under the tabs says which traps the squad can spring from its spot.
- `dinos.rs`: a predator that hears a shout while grazing runs to it, and hunts what it finds there.
- `scenarios.rs`: `gap`, the player south of the gap with the raptor behind and Teska's squad above.
- `camera.rs`, `hud.rs`: a line per squad in the HUD, and the camera can go up by the HUD's height so the gap's top is not under it.

The M2 checks, in `tests/plans.rs`: the hunt has the three squads of the plan on their spots; only the squad of three springs the deadfall, and not after it loses one; the deadfall pins the raptor in the gap as the player runs through; `approach` fires for a predator closing and not for one going away; a squad fights a wounded raptor with its own spears and the spear count holds; a shout draws a grazing raptor; the plan screen moves a rule and the hunt follows it; a click on the map moves a squad. The fuzzing also starts from `gap` (`world.rs`). The played lure of M1 still wins with all three squads out.

What M3 adds:

- `stock.rs`: the village's stock (wood, stone, fiber, meat, rope, spears, nets), kept from hunt to hunt and saved. The game starts with 6 spears, 1 wood, 1 stone and 2 fiber. A hunt takes up to 4 spears and 1 net from it. Wood, stone and fiber lie in three patches of the valley and are picked up by walking over them into a pouch; a dead dinosaur's meat is picked up the same way. Three recipes: a spear from 1 wood and 1 stone, rope from 2 fiber, a net from 2 rope and 1 wood.
- `plan.rs`: a fourth tab, Craft (4), with a row per recipe: what the village has of it and what it takes. Space, right or a click makes one.
- `player.rs`: a thrown spear that hits breaks one time in four (`spear_break`). The 1 key or the middle button lays a net 2 yards ahead.
- `nets.rs`: a net catches the first dinosaur that steps onto it and holds it 5 s, as a stun; then it tears free and the net is gone.
- `squads.rs`: a new action, lay bait. A squad whose rules have it takes 1 meat from the stock into the hunt; the bait goes at the middle of its trap's zone, or at the squad without one. A grazing raptor smells it within 45 yards, walks to it and eats for 10 s.
- `lib.rs`: what comes home. Lost: the spears and nets still in hand, and the squads' unused meat. Won: also the pouch, every spear left in the field or in a carcass, the carcasses' meat, and the nets laid. The game saves after a hunt and after crafting: the stock, the tally and the plan. Loading puts it on the plan screen. The per-step check counts broken spears.

The M3 checks, in `tests/costs.rs`: the hunt takes its spears and nets from the stock, and an empty stock sends the player out with none; the patches scatter all three materials and walking over one picks it up; the craft tab makes a spear, rope twice and a net, and refuses one it lacks the stock for; a net holds the raptor its 5 s and then tears; a squad's bait draws the raptor under the boulders, and with no one about it eats the bait; a won hunt brings home the pouch, the spears and the meat, and a lost one drops the pouch; with `spear_break` at 1 every spear that hits breaks and the count holds; a save loads the stock and the plan. M1's played lure still wins with spears that break.

What M4 adds:

- `village.rs`: the village, one screen of 160 by 90 yards that the game opens in. The player walks in it (no sprint, no spears); huts stand in the way. Three stations, each a mat to stand on and press Enter or Space: the hunt board opens the plan on the squads, the workbench on the crafting, the longhouse on a new Home tab. Walking out of the gate on the east edge sets out: the hunt starts in the valley as before.
- The way back: in the valley, walking onto the trail home at the south-west corner (6 yards from it) gives the hunt up. Everyone walks home with what they carry, the pouch too, and the field's spears stay out; the raptor keeps its wounds. A won or lost hunt ends as before, and Enter then goes home.
- Crews: the village keeps each squad's leader, its living members and the leader's hunts. The hunt's dead are counted when it ends. The leader is the last of a squad to die: a blow at the leader kills another member while one is on the field. A fallen leader is remembered by name and the next of `[village] names` leads. A squad with nobody left stays home.
- Refill: coming home, the village grows by 2 and each squad refills up to its size from the people at home (4 at the start).
- `plan.rs`: the Home tab (5): four upgrades bought from the stock (Spear drill: every squad holds one more, three levels; Rule post: a fourth rule; Spear rack: two more spears a hunt; Longhouse: the village grows one more a hunt, two levels), and the spears and nets the hunt takes. Opened from the village the last row reads "Back to the village"; the squad tabs say how seasoned each leader is.
- `lib.rs`: a Village phase, and `go_home`, which counts nothing new but refills and puts the player inside the gate. The save keeps the crews, the people, the dead, the upgrades and the gear, and loads into the village.

The M4 checks, in `tests/village.rs`: each station opens its tab and Enter comes back; huts stand in the way; the Spear drill costs its stock, grows every squad, cannot be bought without the stock, and the village fills the new places; a member killed is counted and refilled at home from the people; a blow at the leader kills the other first, a fallen leader is named among the dead and the next name leads the next hunt, and the leaders who lived gain a hunt; a squad with nobody left stays home; the trail home turns the hunt back with the pouch; the Rule post gives every squad a fourth rule; the hunt takes the gear set in the longhouse, which steps only as far as the hunt may carry; a save keeps all of it. The new game opens in the village and the gate starts the hunt (`world.rs`).

What M5 adds:

- `regions.rs`: three regions in `[[regions]]`, each a valley of 240 by 135 yards with its own rock, traps, four spots, patches, herd and raptor. The ravine is the valley of M1 to M4. Fern flats: open ground, a chute between two long north-south walls with the boulders on its west wall, and a deadfall over a gap in a south-east wall; a herd of 7, and a raptor with 1.5 times the health (9). Ash ridge: a long canyon with the boulders on its north rim and a slot at its east end with the deadfall; a herd of 4, and a raptor with twice the health (12).
- Objectives: each region's is to kill its raptor. The hunt board's Home tab lists them (done, open or unseen), and the HUD shows the region's over the hunt.
- The trail on: once a region's objective is done, a trail opens at its far edge (`onward`). Walking onto it ends the hunt there as if turned back, with no tally, and the next region's hunt begins on foot with what came home. A region reached once is "found".
- Fast travel: the Home tab has a "Set out to" row that steps through the regions found; the gate then reads "To fern flats" and the hunt starts there. The plan's map shows the region set out for.
- Each region's raptor keeps its own wounds, spears and scars, in `Carry.regions`.
- `Tuning::enter` puts a region's ground in the tables the rest of the game reads (`[valley]`, `[[traps]]`, `[squads] spots`, `[stock] patches`, `[hunt] herd`), so the first region's ground stays where it was and a later region gives only what differs. The save keeps the region and what the village knows of each.

The M5 checks, in `tests/regions.rs`: every region's start, home, den, pasture, spots, trail on and traps are inside the valley and out of the rock, every trap can be sprung from a spot and falls on a corridor; entering a region and coming back restores the first; each region hunts on its own ground with its herd and a hardier raptor, and 20 seconds of it keep the per-step check; the trail on opens only when the raptor dies, and a second win is no second objective; walking it reaches the next region, which the board then offers, and the gate sets out for it; the last region has no trail on; a fresh village sets out only for the first; each region's raptor keeps its own wounds; a save keeps the region and loads its ground.

What M6 adds:

- Two new species, each a row of `[species]` and one move. The **hornface** (12 health, 7 yards long) grazes in a group of three on the Fern flats; anything that comes inside its 10-yard ring, the player, a villager or a raptor, gets its charge: it paws the ground for 0.9 s, then runs 16 yards in a straight line and hits for 2. The **clubtail** (10 health, 6 yards) is alone on Ash ridge; inside its 7 yards it sets its feet for 0.7 s and swings its tail all round where it stands, hitting everything within 5 yards for 2. Neither runs from a spear; each turns on whoever threw it, and runs only when badly hurt. When nothing is inside its ring for a few seconds it grazes again.
- `dinos.rs`: `defends` in a row makes a grazer stand its ground with the predator's state machine, turning only on what is inside its `react` and never after a noise. A move with no `lunge_speed` does not travel and hits its whole `attack` ring. `armor` takes that much harm off each spear, unless it is stunned or recovering from its move: the clubtail's 1 turns a thrown spear (1 harm), which falls to the ground, until a trap, a net or its own swing opens it.
- Each region has a quarry (`quarry`) and groups that graze their own ground (`[[regions]] groups`). The flats are won by killing a hornface and the ridge by killing the clubtail; the raptor there is still about, but killing it does not end the hunt. The banner names the quarry.
- `traps.rs`: the pit, a trap no squad springs. The first dinosaur at least `big` yards long (5.5) to walk onto it falls in: 3 harm and a 12 s stun, and it is spent. Duckbills, raptors and people walk over it. One in the flats' chute and one in the ridge's slot.
- `squads.rs`: a new condition, a kind of dinosaur within 20 yards (`hornface`, `clubtail`, `raptor` or `duckbill`), and "danger" in place of "a predator": a roused hornface or clubtail counts for near, closing, wounded and fight, and a grazing one does not.

The M6 checks, in `tests/species.rs`: both rows parse and name themselves; a hornface lets the player pass outside its ring, and charges one inside it after its telegraph, then grazes again when they leave; a speared hornface turns, a duckbill runs, and a badly hurt hornface runs; the clubtail's swing comes after its telegraph and does not move it; its armor takes the spear's harm unless it is open or stunned, and a thrown spear glances off and lands with the count kept; the pit holds under the player and a duckbill and takes a hornface; a roused hornface is danger and a grazing one is not; a rule names a kind and fires when that kind comes near; the flats go on after their raptor dies and are won with a hornface. Pictures: `hornfaces`, `charge`, `clubtail`, `pit`.

What M7 adds:

- Six squads. The roster has three more, Wenna, Dask and Ilo, each of two. The village fields three at the start (`[squads] fielded`), and the Camp upgrade (three levels) fields one more a level; a newly fielded squad fills from the people at home at once, and from then on like the others. The plan screen has a tab for each squad fielded, narrower and in small type past five tabs, and the HUD puts more than three squads in two short columns. Each region has two more spots, six in all, so six squads can stand apart.
- Passive gathering: the Gatherers' hut (three levels). While a hunt is out, each level is a team of two people at home that brings in 2 wood, 1 stone and 2 fiber (`[village] gather` and `gatherers`). Fewer people at home, fewer teams. It counts on coming home, before the village grows and the squads refill.
- The largest dinosaurs. The **tyrant** (24 health, 10 yards long) is a predator: it chases faster than a walk and slower than a sprint, turns slowly so a sharp turn gets away from it, and two bites put the player down. The **longneck** (28 health, 14 yards) grazes and stands its ground like the hornface; inside its 8 yards it rears and stamps all round it.
- A fourth region, the Old basin, reached on foot from Ash ridge once its clubtail is dead: an open bowl with a corridor 40 yards across at its east end, the tyrant's den inside it, and two longnecks in the south. A region can now name its predator (`hunter`); the basin's is the tyrant, and killing it is the objective. Its traps: a rockslide on the corridor's north rim (8 harm, a 6 s stun, a crew of four, so a squad needs the Spear drill to spring it) and a pit at the corridor's west mouth.

The M7 checks, in `tests/big.rs`: the Camp fields a fourth, fifth and sixth squad, each filled to its size, and no seventh; with six squads there are eight tabs and the digits reach them, and the hunt takes all six out; a newly fielded squad fills only from the people at home; the Gatherers' hut brings nothing with no level, two teams' worth with two levels, and one team's with people for only one; the Old basin has a tyrant at its den and two longnecks, both bigger than everything before, and the tyrant catches a walk but not a sprint and turns slower than a raptor; the rockslide takes four and not three; the longneck rears and then stamps where it stands; the basin is won with the tyrant; a save keeps six squads; and six squads, the player walking at the tyrant and blowing the horn, run 40 seconds of the basin with every step's check holding. `tests/regions.rs` now covers four regions. Pictures: `plan_six`, `home_m7`, `basin`, `longnecks`, `tyrant`.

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
- **M2's squads and traps:** three squads (2, 3 and 2), three rule slots, a deadfall that takes three, and their default plans above; all in `tuning.toml`. Teska's default is "a predator within 15 yards: spring trap", which `near = [10, 15, 20, 30]` added 15 yards for.
- **Dragging rules:** Shift with up or down moves a rule, and a click steps a value; dragging rows with the mouse is not in. The slow-motion pause is not in either, as for M1.
- **Fight and shout:** villagers carry two spears each and throw them at the player's throwing speed; their spears count with the player's. A shout is 40 yards loud. A dinosaur-species condition waits for M6, when there is more than one predator; bait waits for M3.
- **M3's materials and recipes:** wood, stone and fiber; a spear is 1 wood and 1 stone, rope 2 fiber, a net 2 rope and 1 wood. The design leaves the list open; these are the fewest that make spears and nets cost something.
- **M3's start and carry:** 6 spears, 1 wood, 1 stone and 2 fiber at the start; a hunt carries at most 4 spears and 1 net. Spears break one hit in four. Squads' own spears do not come from the stock.
- **What a lost hunt keeps:** what is in hand and the squads' unused meat. The pouch and the field's spears are lost, so running costs something.
- **Bait:** a squad carries 1 meat if its rules lay bait and the stock has any; the raptor's smell is 45 yards and it eats for 10 s. The duckbill gives 2 meat and the raptor none, so meat comes from the herd. The net is laid by the player, not a squad.
- **Saving:** after a hunt and after crafting. A loaded game starts on the plan screen.
- **One map or regions (open question 2):** regions joined by trails. The village is its own screen; its gate leads to the valley, and the valley's trail home leads back. M5 adds regions the same way, and fast travel between their trail heads.
- **The village's numbers:** 4 people at home at the start, 2 more each hunt, and squads refill fully on coming home if there are people, which is the design's "about one hunt's downtime".
- **Upgrades:** the four above and their costs are a first guess, in `[[village.upgrades]]`. Squads keep three rule slots from the start, as in M2, and the Rule post adds a fourth (the design had two growing to four).
- **Coming home after a win or a loss** is Enter, not a walk back; only giving up is walked.
- **Leaders:** the leader is the first member; veterancy is counted and shown but changes nothing yet.
- **M5's world:** three regions in a row, each reached on foot from the one before once its raptor is dead, and then open to fast travel from the hunt board. Every region's objective is the same, kill its raptor, until M6 brings more species; the design's "species that roam their own areas" is each region's own herd and raptor for now. The new regions' layouts, herds (7 and 4) and raptor health (1.5 and 2 times) are a first guess.
- **M6's species:** the design names no species beyond the duckbill and the raptor, so the two new ones are mine: a hornface that charges in a line and a clubtail that swings in place, as the two moves most unlike the raptor's lunge. Their numbers are a first guess. Each region's objective is now its quarry (the ravine's raptor, a hornface, the clubtail), with no choice of which; changing `quarry` and `objective` in `[[regions]]` changes it.
- **The bigger trap** is a pit that only a big dinosaur falls into and that needs no crew, so a plan for it is to lead something onto it. Its size limit (`big`, 5.5 yards) leaves the raptor and the duckbills out; its harm and stun are a first guess.
- **Danger:** a hornface or clubtail counts as danger for the squads' rules only while it is roused, so a squad does not fight or flee a grazing one.
- **M7's squads** come from the Camp upgrade, one a level, and its costs (meat included) are a first guess. The three new squads start with two members and plans for the new spots; they are not leveled by anything but the Spear drill, the same as the first three.
- **Passive gathering** is a village upgrade, so it is late game by cost, and it takes people at home, so it competes with refilling the squads. The amounts are a first guess.
- **The largest dinosaurs** are mine, as M6's were: a tyrant as the biggest predator and a longneck as the biggest grazer. Only the Old basin has them. Killing the tyrant is its objective; the basin is the last region, so it opens no trail.
- **Walking on to the next region** carries the hunt on with what came home and no refill from the village; the squads go too. It counts as neither a win nor a loss.
- **The trail on** opens at the far corner (north-east in the flats, south-east in the ravine) and is drawn only when open.
- **Wounds between hunts:** in M1 a "day" is one hunt. A raptor that lives heals a third of its health and keeps the spears in it, and its rings widen by a quarter for each hunt it was hurt in, up to double.

## Tuning notes from the headless runs

- In the played lure the player sprints out of stamina just after the horn and walks back to the stunned raptor; at 3 s of stun it had woken up before the player reached it, so the stun is 4.5 s. Worth watching in play.
- The raptor in the ravine rides the north wall in some runs; the ravine is 12 yards wide.

- M2: the deadfall's zone is the gap and four yards north of it; Teska's squad stands five yards above that. A player who stops in the gap's mouth is under the log.

- M5: the new regions were laid out on paper and checked only by the tests and the pictures; the squads' default spots and rules were made for the ravine, so in the flats and on the ridge they may need a new plan.

- M6: a hornface's charge on a player who stands still is three hits in about six seconds, enough to put them down from full health. Its 10-yard ring and a 0.9 s telegraph are meant to be dodged; worth feeling in play. The hornfaces graze in a group, so one roused by the player often rouses another that is close.

- M7: in a headless run of the basin with six squads, the player walking straight at the tyrant and blowing the horn every five seconds, the player was at 1 health after 40 seconds; the squads' default plans for spots 4 and 5 were made with no feel for the basin, so the big hunt likely wants its own plan. The rockslide needs a squad of four, which only Teska's squad reaches with one level of the Spear drill.

- M3: with a squad on the Lip, bait at the boulders draws the raptor to the squad, and it ends pressed against the wall under the boulders, which is where the trap wants it. With no one about it stands and eats. Worth seeing in play.

## Notes for the next session

- `serde = "=1.0.229"` is yanked on crates.io, so a fresh lock cannot be made. `Cargo.lock` was copied from `clanker-backwater`, which locks the same version; keep it committed.
- On a machine without ALSA, `cargo test` and `cargo clippy -p dino --all-targets -- -D warnings` work; `cargo sim`, `cargo play` and `cargo lint` (which builds the tools) do not.
- Pictures without the tools: `cargo test --test shots -- --ignored` writes PNGs to `out/`.
