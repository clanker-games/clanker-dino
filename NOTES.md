<!-- What changed in each release, in players' words, the newest first (A139
of the engine). The release carries this file, and the launcher and the games
page show it beside the game. Players never see Next.

A change a player would notice adds its line under Next in the commit that
makes it: one line each, the game's words and not the code's, and no "we".
Before a release is tagged, `cargo ship notes v0.3` makes Next the notes of
v0.3, dated today, and commits nothing. -->

# Next

## Gameplay

## Interface

- The menu is a cave's wall with a hunt painted on it: a red hand marks the row you are on, and under the rows are your spears, the hunt and how many hunters still stand.

## Fixes

# v0.7 · 2026-12-31

## Interface

- The launcher shows how long you have played, without the menu, pauses and a hunt's results. It counts from this version on.

# v0.6 · 2026-12-25

## Interface

- The game is called Dino now, and no longer Clanker Dino.

# v0.5 · 2026-12-23

## Fixes

- On Windows the taskbar shows the game's icon, where it showed a blank window.

# v0.4 · 2026-12-23

## Gameplay

- A new game now starts with a walk, a click and one lame duckbill. Each of the first twelve hunts has its own quarry and brings one new thing: running, throwing, dodging, the horn and your first squad, the log, giving orders, the workbench, the net, the pit, the longhouse, then every order.
- Lose one of those hunts and you play it again with a slightly weaker quarry, and the village lends you spears if you are out.
- Press 0 in the village to skip them and have everything at once. A game you have already won a hunt in keeps everything it had.

## Interface

- The screen shows only what you have so far: a key, a readout, a trap or a village station is not there until the hunt that brings it.
- After each opening hunt, the results say what the next one is and what is new in it.
- The hunt board says how to give a squad its first order.
- The game has its own icon, in its window and on the taskbar.

## Fixes

- If the raptor gives up while you lead it, the line at the bottom says to go and find it again instead of to keep running.

# v0.3 · 2026-12-14

## Gameplay

- Once a region's objective is done, the longhouse can send a hunt there after any of its dinosaurs, not only its quarry.
- The ravines on Fern flats, Ash ridge and the Old basin wind instead of running dead straight.
- Snappers: a pair of small, quick meat-eaters hunts on Ash ridge, and they go for your squads before they go for you.
- The first ravine bends south at its far end instead of running dead straight.
- A squad running home no longer gets caught on a corner of rock.
- A new game starts small: one squad and one trap, and the workbench, the longhouse and more squads open as you hunt and win. Press 0 in the village to open everything at once.
- Tar pools in the Old basin slow anyone who wades in, dinosaurs too. One sits under the rockslide.
- Dinosaurs leave footprints that fade, three-toed for the raptor, the snappers and the tyrant, so you can track what you hunt.
- Big dinosaurs stir sooner from a stun with each spear in them, so a stun is a chance and not a sure kill.
- The tyrant roars the first time it comes for someone.

## Interface

- A hunter who falls now lies sprawled, arms and legs out, so you can tell at a glance who is down.
- The village has people in it: the ones at home walk between their huts and the fire.
- A guided first hunt: a line at the bottom says what to do next and a yellow arrow points the way, and a big cue says when to blow the horn and when to dodge.
- The village's top line is shorter, and a shut station says when it opens.
- The plan screen is easier to read: a title for where you are, smaller rows, each squad's rules spelled out in words, a bigger map, and the keys on one bar at the bottom.
- The hunt's top bar shows the horn filling back up, and each squad in its color, with what it is doing colored by how it is going.
- More lessons as the village opens: crafting, the second and third traps, and walking on to a new region.
- Hunters are bigger, and carry a spare spear slung on the back.
- Villagers have jobs: they work the bench, read the hunt board and carry wood to the fire, and smoke rises from it.
- After each hunt a panel says what came home, what each trap did, who fell, and one tip for next time.
- Enter pauses a hunt and shows the keys, the goal and a small map of the valley with you, your squads and the traps.
- Each hunt opens with the region's name and its goal, large at the top for a few seconds.
- The hunt board shows every squad's name whole, says what each longhouse upgrade does and what it still needs, and explains the marks on its map.
- When a clubtail sets its feet to swing at you, the screen says to run clear of its tail; when a hornface or the tyrant charges, it says to dodge. Both stop once that region's goal is done.
- Dust, stones and a short shake when a trap lands, a flash when a dinosaur is hit, dust at a runner's heels, and birds that scatter when something comes near.

## Fixes

- Walking no longer shakes: the hunter stays steady on the screen and the valley scrolls smoothly, sideways and on diagonals too.

# v0.2 · 2026-12-13

## Gameplay

- A build for Macs with Apple silicon, in the launcher and on the release page.

# v0.1 · 2026-12-13

## Gameplay

- The first hunt: a valley with a ravine, a duckbill herd and a raptor. Lure the raptor into the ravine and blow the horn, and Oru's squad on the lip brings the boulders down on it.
- Plan the hunt first: where each of three squads stands, and three rules each that say what it does and when, in order.
- A second trap: a log over a gap north of the pasture that takes a squad of three to lever off.
- Squads can fight with their own spears, shout to draw a predator, or run when they lose one.
- Spears are thrust and thrown, stick in what they hit, and are picked up off the ground or the carcass.
- A raptor that gets away keeps its wounds and your spears, and is warier next time.
- The village keeps a stock between hunts. Spears come from it, can break, and are lost if the hunt is.
- Pick up wood, stone and fiber in the valley, and meat from a kill, and craft spears, rope and nets before a hunt.
- Lay a net to hold a dinosaur for a few seconds, or have a squad lay meat as bait at its trap.
- The game saves after each hunt and after crafting.
- A village to walk in between hunts: a hunt board for the plan, a workbench, and a longhouse for upgrades and gear. Walk out of the gate to hunt.
- Villagers who die are counted, and squads refill from the village's people when you come home. A leader dies last, and a new one takes over when they fall.
- Upgrade the village to grow every squad, add a fourth rule, carry more spears, or grow faster.
- Walk back onto the trail home to give up a hunt and keep what you carry.
- The dinosaurs are pixel art now: they face 16 ways, walk, crouch and flash before they strike, slump with stars over their head when stunned, lie on their side when dead and cast shadows.
- The hunters are pixel art too: they face 16 ways, walk, thrust, throw and fall, each squad's leader wears a feather, and the spear stays in the hand whichever way they turn.

## Interface

- Each region looks like its own place: green grass and gray rock in the ravine, ferns and pools on Fern flats, dark ash and dead trees on Ash ridge, red clay, cracked mud and old bones in the Old basin. Rock has cliff faces and shadows, and ravine floors are bare earth.
- The village has thatched huts, a fire ring, drying racks, a tree line round its edge, and carved posts at the gate. Each station has its mat and something beside it: the hunt board's painted hide, the workbench's stump and woodpile, the longhouse's drum.
- Wood, stone and fiber on the ground have a faint pale ring, so they stand out from the scenery.
- New pixel art for every region and the village: grass, gravel and mud that blend into each other, worn trails, trees, tree ferns, boulders and bones, huts, the longhouse and a burning fire.
- Ravine and canyon walls have rough, natural edges instead of straight lines, and you slide along them instead of catching on them.

## Fixes

- Spears stuck in a dinosaur are wooden shafts rising from its back, not pale lines that looked like arms.
- Spears on the ground and in flight are wooden shafts with flint heads, and a flying spear casts a shadow.
