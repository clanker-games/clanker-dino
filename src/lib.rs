//! Clanker Dino: a primitive dinosaur hunt, planned before and fought by hand
//! (docs/design.md). One hunt in one valley: the player with spears and a horn,
//! a duckbill herd, a raptor, two traps and three squads following the rules
//! the player set on the plan screen (docs/plan.md, M1 and M2).
//!
//! The world is in pixels, 4 to a yard; `tuning.toml` is in yards and seconds,
//! and `yd` and `steps` turn them into the world's units. Each system is a
//! module, listed in AGENTS.md; this file holds the world, its phases and the
//! order of a step.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

pub mod birds;
pub mod camera;
pub mod dinos;
pub mod feel;
pub mod hud;
pub mod intro;
pub mod menu;
pub mod nets;
pub mod noise;
pub mod pause;
pub mod plan;
pub mod player;
pub mod regions;
pub mod results;
pub mod scenarios;
pub mod scenery;
pub mod squads;
pub mod stock;
pub mod terrain;
pub mod tracks;
pub mod traps;
pub mod valley;
pub mod village;
pub mod villagers;

use camera::CameraTuning;
use dinos::{Dino, Species, SpeciesTable};
use nets::{Net, NetTuning};
use noise::{NoiseKind, NoiseTuning, Noises};
use plan::Plan;
use player::{Player, PlayerTuning, Spears};
use squads::{Squad, SquadsTuning};
use stock::{Pickup, Stock, StockTuning};
use traps::{Trap, TrapTuning};
use valley::ValleyTuning;

/// Pixels a yard.
pub const YARD: f32 = 4.0;

/// Yards as pixels.
pub fn yd(yards: f32) -> f32 {
    yards * YARD
}

/// Seconds as a count of steps, at least one for any time above zero.
pub fn steps(seconds: f32) -> u32 {
    let n = (seconds * 60.0).round();
    if n < 1.0 && seconds > 0.0 {
        1
    } else {
        n.max(0.0) as u32
    }
}

/// A point in yards, as pixels.
pub fn pt(at: [f32; 2]) -> Vec2 {
    vec2(yd(at[0]), yd(at[1]))
}

/// A rect in yards, x, y, w, h, as pixels.
pub fn rect_of(r: [f32; 4]) -> Rect {
    Rect::new(yd(r[0]), yd(r[1]), yd(r[2]), yd(r[3]))
}

/// The numbers a person tunes while watching.
///
/// `tuning.toml` is the only place the values live. It is embedded here as the
/// default, `play` watches it on disk, and `sim` replaces or overrides it per run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    pub bg_color: Color,
    /// `plan`, or a scenario of `scenarios.rs`.
    pub start: String,
    pub show_rings: bool,
    pub player: PlayerTuning,
    pub noise: NoiseTuning,
    pub camera: CameraTuning,
    pub valley: ValleyTuning,
    pub traps: Vec<TrapTuning>,
    pub squads: SquadsTuning,
    pub stock: StockTuning,
    pub nets: NetTuning,
    pub village: village::VillageTuning,
    pub hunt: HuntTuning,
    pub species: SpeciesTable,
    /// The world's regions (M5); the first is the valley of the tables above.
    #[serde(default)]
    pub regions: Vec<regions::RegionTuning>,
    /// The easy start (M8, src/intro.rs).
    #[serde(default)]
    pub intro: intro::IntroTuning,
}

impl Default for Tuning {
    /// The embedded `tuning.toml`. Panics if that file is not a complete tuning,
    /// which any test that makes a world would catch.
    fn default() -> Self {
        match parse_tuning::<Tuning>(include_str!("../tuning.toml")) {
            Ok(mut tuning) => {
                tuning.enter(0);
                tuning
            }
            Err(error) => panic!("tuning.toml: {error}"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HuntTuning {
    pub herd: u32,
    pub rout_time: f32,
    pub won_time: f32,
    pub heal: f32,
    pub wary: f32,
    pub wary_most: f32,
}

/// How a hunt ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    Won,
    Lost,
    Left,
    /// Walked the trail on to the next region (M5).
    Onward,
}

/// Where the game is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    /// The village, walked in between hunts.
    Village,
    /// The plan screen: where each squad stands and its rules, the crafting
    /// and the village's upgrades and gear.
    Plan,
    Hunt,
    /// The raptor is dead: a moment, then the hunt is won.
    Won,
    /// The player is down: the squads run home, then the hunt is lost.
    Rout,
    /// The hunt is over; `start` goes home to the village.
    Over,
}

/// What lasts from one hunt to the next: the village's stock, the raptor's
/// wounds and the spears in it, and the tally (design, "Hunts that cost").
/// The save is this and the plan.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Carry {
    #[serde(default)]
    pub stock: Stock,
    /// The region hunted now, or set out for next (M5).
    #[serde(default)]
    pub region: usize,
    /// What the village knows of each region, and what its raptor keeps.
    #[serde(default)]
    pub regions: Vec<regions::RegionCarry>,
    pub hunts: u32,
    pub won: u32,
    pub lost: u32,
    /// Hunts the player turned back from on the trail home.
    #[serde(default)]
    pub left: u32,
    /// Each squad as the village keeps it (M4).
    #[serde(default)]
    pub crews: Vec<village::Crew>,
    /// People at home, not in a squad.
    #[serde(default)]
    pub population: u32,
    /// Villagers killed on hunts, and the leaders among them by name.
    #[serde(default)]
    pub fallen: u32,
    #[serde(default)]
    pub fallen_leaders: Vec<String>,
    /// The next of `[village] names` to lead.
    #[serde(default)]
    pub next_name: u32,
    /// Each upgrade's level, in the order of `[[village.upgrades]]`.
    #[serde(default)]
    pub upgrades: Vec<u32>,
    #[serde(default)]
    pub loadout: village::Loadout,
    /// A new game that opens small and teaches (src/intro.rs). Off in a save
    /// from before it, which keeps everything open.
    #[serde(default)]
    pub intro: bool,
    /// The lessons' progress (A150).
    #[serde(default)]
    pub lessons: Lessons,
    /// What the player has opened in the village, as `intro::SEEN_` bits.
    #[serde(default)]
    pub seen: u32,
    /// The rung of the opening hunts' ladder this game is on, from 0, or past
    /// its last; None in a save from before it (src/intro.rs).
    #[serde(default)]
    pub stage: Option<usize>,
    /// Losses on this rung.
    #[serde(default)]
    pub stumbles: u32,
}

impl Carry {
    /// The start of a game: the tuning's stock, and no hunts yet.
    pub fn new(tuning: &Tuning) -> Carry {
        Carry {
            stock: tuning.stock.start,
            crews: tuning
                .squads
                .roster
                .iter()
                .enumerate()
                .map(|(n, r)| village::Crew {
                    leader: r.leader.clone(),
                    // A squad the village does not field yet has nobody in
                    // it; it fills from the people at home once it does.
                    members: if n < tuning.squads.fielded {
                        r.members
                    } else {
                        0
                    },
                    veteran: 0,
                })
                .collect(),
            population: tuning.village.population,
            upgrades: vec![0; tuning.village.upgrades.len()],
            loadout: village::Loadout {
                spears: tuning.stock.carry_spears,
                nets: tuning.stock.carry_nets,
            },
            ..Carry::default()
        }
    }

    /// The start of a new game as a player has it: everything of
    /// [`Carry::new`], opened a little at a time with lessons.
    pub fn new_game(tuning: &Tuning) -> Carry {
        let mut carry = Carry::new(tuning);
        intro::begin(&mut carry, tuning);
        carry
    }

    /// The region hunted now, as the village knows it.
    pub fn here(&self) -> regions::RegionCarry {
        self.regions.get(self.region).cloned().unwrap_or_default()
    }

    pub fn here_mut(&mut self) -> &mut regions::RegionCarry {
        self.region_mut(self.region)
    }

    pub fn region_mut(&mut self, r: usize) -> &mut regions::RegionCarry {
        if self.regions.len() <= r {
            self.regions.resize(r + 1, regions::RegionCarry::default());
        }
        &mut self.regions[r]
    }

    /// The village can set out for region `r`: the first, or one reached.
    pub fn found(&self, r: usize) -> bool {
        r == 0 || self.regions.get(r).is_some_and(|x| x.found)
    }

    /// Region `r`'s objective is done.
    pub fn done(&self, r: usize) -> bool {
        self.regions.get(r).is_some_and(|x| x.done)
    }
}

/// What a save keeps: what lasts from hunt to hunt, and the plan.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Kept {
    pub carry: Carry,
    pub plan: Vec<squads::SquadPlan>,
}

/// Bait a squad laid: where, and the steps of eating left in it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bait {
    pub pos: Vec2,
    pub left: u32,
}

/// A fact the game emits during a step.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    HuntStarted {
        hunt: u32,
    },
    HuntWon,
    HuntLost,
    /// The player walked back onto the trail home before the hunt was done.
    HuntLeft,
    CameHome {
        /// Members the squads took on from the village.
        refilled: u32,
        /// What the village's gatherers brought in (M7).
        gathered: Stock,
    },
    Upgraded {
        upgrade: u32,
        level: u32,
    },
    /// A squad's leader fell; the next name leads it.
    LeaderFell {
        squad: u32,
    },
    StationOpened {
        station: u32,
    },
    /// `0` in the village: the lessons skipped, everything open.
    LessonsSkipped,
    /// A region's objective is done: its raptor is dead.
    ObjectiveDone {
        region: u32,
    },
    /// The player walked the trail on into a region; `first` the first time.
    RegionReached {
        region: u32,
        first: bool,
    },
    DinoState {
        dino: u32,
        state: dinos::State,
    },
    DinoHurt {
        dino: u32,
        harm: u32,
        health: u32,
    },
    DinoKilled {
        dino: u32,
        species: Species,
    },
    Thrust {
        hit: Option<u32>,
    },
    Throw,
    /// A spear came off a dinosaur's armor and did nothing.
    SpearGlanced {
        dino: u32,
    },
    SpearStuck {
        dino: u32,
    },
    SpearDropped,
    SpearPicked {
        count: u32,
    },
    Horn,
    PlayerHurt {
        harm: u32,
        health: u32,
    },
    PlayerDodged,
    PlayerDown,
    RuleFired {
        squad: u32,
        rule: usize,
        then: squads::Then,
    },
    TrapSprung {
        squad: u32,
        trap: usize,
    },
    TrapLanded {
        trap: usize,
        dinos: u32,
        player: bool,
        members: u32,
    },
    SquadThrew {
        squad: u32,
        member: u32,
    },
    Shout {
        squad: u32,
    },
    Gathered {
        item: stock::Item,
    },
    Crafted {
        item: stock::Item,
    },
    SpearBroke,
    NetLaid,
    NetCaught {
        dino: u32,
    },
    NetTorn {
        dino: u32,
    },
    BaitLaid {
        squad: u32,
    },
    BaitEaten,
    MemberKilled {
        squad: u32,
        member: u32,
    },
    SquadHome {
        squad: u32,
    },
}

/// The whole state of the game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub rng: Rng,
    pub tuning: Tuning,
    pub tick: u32,
    pub phase: Phase,
    /// Steps since the phase began.
    pub phase_time: u32,
    pub plan: Plan,
    pub player: Player,
    pub spears: Spears,
    pub dinos: Vec<Dino>,
    pub squads: Vec<Squad>,
    /// The traps, as `[[traps]]` lists them.
    pub traps: Vec<Trap>,
    /// Materials lying in the valley, and what the player has gathered.
    pub pickups: Vec<Pickup>,
    pub pouch: Stock,
    pub nets: Vec<Net>,
    pub baits: Vec<Bait>,
    /// Spears broken this hunt, which the spear count allows for.
    pub spears_broken: u32,
    pub noises: Noises,
    /// How far the view leans from the player toward the pointer, easing
    /// (camera.rs).
    pub lean: Vec2,
    /// The view's top-left, in whole pixels.
    pub camera: Vec2,
    pub ids: Ids,
    pub carry: Carry,
    /// The rung of the opening hunts this hunt, or this stay in the village,
    /// is on: what is open goes by it. None with everything open.
    #[serde(default)]
    pub rung: Option<usize>,
    /// Steps since the horn last sounded, or None.
    pub horn_ago: Option<u32>,
    /// Spears in the hunt: carried, on the ground, flying and stuck. The
    /// per-step check holds the count.
    pub spears_total: u32,
    pub prev_input: Input,
    /// Dust, flashes and the view's shake (feel.rs), for the eye only.
    #[serde(default)]
    pub feel: feel::Feel,
    /// What the hunt has done so far, and its results once it is over
    /// (results.rs).
    #[serde(default)]
    pub tally: results::Tally,
    #[serde(default)]
    pub results: Option<results::Results>,
    /// The hunt is paused (pause.rs).
    #[serde(default)]
    pub paused: bool,
    /// Flocks in the grass (birds.rs), for the eye.
    #[serde(default)]
    pub birds: birds::Birds,
    /// Footprints that fade (tracks.rs).
    #[serde(default)]
    pub tracks: tracks::Tracks,
}

impl World {
    /// A world at `start`, a scenario of `scenarios.rs`, with what earlier
    /// hunts left.
    pub fn begin(
        seed: u64,
        tuning: Tuning,
        carry: Carry,
        plan: Option<Plan>,
        start: &str,
    ) -> World {
        let (mut tuning, mut carry) = (tuning, carry);
        intro::settle(&mut carry, &tuning);
        intro::enter(&mut tuning, &carry);
        let rung = intro::rung(&carry, &tuning);
        let mut plan = plan.unwrap_or_else(|| {
            let mut plan = Plan::new(&tuning);
            if rung.is_some() {
                intro::new_plan(&mut plan, &tuning);
            }
            plan
        });
        intro::open_plan(&mut plan, &carry, &tuning);
        if plan.tab >= plan.tabs() {
            plan.tab = 0;
        }
        let traps = traps::fresh(&tuning.traps);
        let player = Player::new(pt(tuning.valley.start), &tuning.player);
        let mut world = World {
            rng: Rng::new(seed),
            tick: 0,
            phase: Phase::Plan,
            phase_time: 0,
            plan,
            player,
            spears: Spears::default(),
            dinos: Vec::new(),
            squads: Vec::new(),
            traps,
            pickups: Vec::new(),
            pouch: Stock::default(),
            nets: Vec::new(),
            baits: Vec::new(),
            spears_broken: 0,
            noises: Noises::default(),
            lean: Vec2::ZERO,
            camera: Vec2::ZERO,
            ids: Ids::new(),
            carry,
            rung,
            horn_ago: None,
            spears_total: 0,
            prev_input: Input::NONE,
            feel: feel::Feel::default(),
            tally: results::Tally::default(),
            results: None,
            paused: false,
            birds: birds::Birds::default(),
            tracks: tracks::Tracks::default(),
            tuning,
        };
        scenarios::setup(&mut world, start);
        birds::spawn(&mut world, seed);
        world.count_spears();
        camera::snap(&mut world);
        world
    }

    /// Starts a hunt from the plan: the valley as `hunt` sets it, with the
    /// plan's squads and what the last hunt left in the raptor.
    pub fn start_hunt(&mut self, events: &mut Vec<Event>) {
        let seed = u64::from(self.rng.u32()) | (u64::from(self.rng.u32()) << 32);
        let mut carry = self.carry.clone();
        intro::new_hunt(&mut carry, &self.tuning);
        let plan = self.plan.clone();
        let tuning = self.tuning.clone();
        let prev = self.prev_input;
        *self = World::begin(seed, tuning, carry, Some(plan), "hunt");
        self.prev_input = prev;
        self.carry.hunts += 1;
        events.push(Event::HuntStarted {
            hunt: self.carry.hunts,
        });
    }

    /// Recounts the spears in the hunt, after a scenario places them.
    pub fn count_spears(&mut self) {
        self.spears_total = self.spears_in_hunt();
    }

    pub fn spears_in_hunt(&self) -> u32 {
        self.player.spears
            + self.spears.ground.len() as u32
            + self.spears.flying.len() as u32
            + self.dinos.iter().map(|d| d.spears).sum::<u32>()
            + self
                .squads
                .iter()
                .flat_map(|s| s.members.iter())
                .map(|m| m.spears)
                .sum::<u32>()
    }

    pub fn row(&self, species: Species) -> &dinos::SpeciesTuning {
        self.tuning.species.of(species)
    }

    /// A living dinosaur the squads count as a danger: a predator, or a
    /// defender while it is turned on something.
    pub fn threat(&self, d: &Dino) -> bool {
        let row = self.row(d.species);
        d.alive() && (row.predator || (row.defends && d.roused()))
    }

    /// The dangers' places: every living predator, and every defender while
    /// it is turned on something.
    pub fn predators(&self) -> Vec<Vec2> {
        self.dinos
            .iter()
            .filter(|d| self.threat(d))
            .map(|d| d.pos)
            .collect()
    }

    /// The species the hunt here is after: the region's quarry (M6), or,
    /// once its objective is done, what the hunt board set it to.
    pub fn quarry(&self) -> Species {
        if let Some(hunt) = self.opening() {
            return hunt.quarry;
        }
        let r = self.carry.region;
        let own = self
            .tuning
            .regions
            .get(r)
            .map_or(Species::Raptor, |x| x.quarry);
        let done = self.carry.regions.get(r).is_some_and(|c| c.done);
        match self.carry.regions.get(r).and_then(|c| c.hunt_for) {
            Some(s) if done && self.tuning.prey(r).contains(&s) => s,
            _ => own,
        }
    }

    /// One of the quarry lies dead, so the hunt is won. In a scenario with
    /// none of the quarry, the raptor stands in for it.
    pub fn quarry_down(&self) -> bool {
        let quarry = self.quarry();
        let mut of = self.dinos.iter().filter(|d| d.species == quarry).peekable();
        if of.peek().is_none() {
            return self.raptor().is_some_and(|r| !r.alive());
        }
        of.any(|d| !d.alive())
    }

    /// The raptor of M1: the first predator, if there is one.
    pub fn raptor(&self) -> Option<&Dino> {
        self.dinos.iter().find(|d| self.row(d.species).predator)
    }

    pub fn horn_holds(&self) -> bool {
        self.horn_ago
            .is_some_and(|ago| ago < steps(self.tuning.player.horn_hold))
    }

    fn step_hunt(&mut self, input: &Input, pressed: &Input, events: &mut Vec<Event>) {
        if let Some(ago) = self.horn_ago.as_mut() {
            *ago += 1;
        }
        let live = self.phase == Phase::Hunt || self.phase == Phase::Won;
        if live {
            player::step(self, input, pressed, events);
        }
        squads::step(self, events);
        traps::step(self, events);
        self.step_dinos(events);
        player::step_spears(self, events);
        stock::gather(self, events);
        nets::step(self, events);
        self.step_baits(events);
        birds::step(self);
        tracks::step(self);
        camera::follow(self, input);
    }

    fn step_dinos(&mut self, events: &mut Vec<Event>) {
        let members: Vec<(u32, Vec2)> = self
            .squads
            .iter()
            .flat_map(|s| s.members.iter())
            .filter(|m| m.alive && m.on_field)
            .map(|m| (m.id, m.pos))
            .collect();
        let player = (!self.player.down).then_some(self.player.pos);
        let baits: Vec<Vec2> = self.baits.iter().map(|b| b.pos).collect();
        let mut strikes = Vec::new();
        let first = events.len();
        for i in 0..self.dinos.len() {
            let roll = self.rng.f32();
            let species = self.dinos[i].species;
            let mut row = self.tuning.species.of(species).clone();
            if let Some(ease) = self.dinos[i].ease {
                ease.apply(&mut row);
            }
            let ctx = dinos::Ctx {
                player,
                members: &members,
                noises: &self.noises,
                noise: &self.tuning.noise,
                valley: &self.tuning.valley,
                rng_roll: roll,
                baits: &baits,
            };
            if let Some(strike) = dinos::step(&mut self.dinos[i], &row, &ctx, events) {
                strikes.push(strike);
            }
        }
        // A herbivore that takes flight sets its herd off: the stampede.
        let fled: Vec<u32> = events[first..]
            .iter()
            .filter_map(|e| match e {
                Event::DinoState {
                    dino,
                    state: dinos::State::Flee,
                } => Some(*dino),
                _ => None,
            })
            .collect();
        for id in fled {
            if let Some(d) = self.dinos.iter().find(|d| d.id == id)
                && !self.row(d.species).predator
            {
                let pos = d.pos;
                self.noises.dino(id, pos, 25.0, NoiseKind::Stampede);
            }
        }
        for strike in strikes {
            match strike.target {
                dinos::Target::Player => player::struck(self, strike.harm, strike.from, events),
                dinos::Target::Member(id) => squads::kill_member(self, id, events),
            }
        }
    }

    /// A predator at a bait eats it down; eaten, it is gone.
    fn step_baits(&mut self, events: &mut Vec<Event>) {
        let reach = yd(dinos::EAT_REACH) + 1.0;
        let eaters: Vec<Vec2> = self
            .dinos
            .iter()
            .filter(|d| {
                d.alive() && d.state == dinos::State::Graze && self.row(d.species).smell > 0.0
            })
            .map(|d| d.pos)
            .collect();
        self.baits.retain_mut(|b| {
            if eaters.iter().any(|p| p.distance(b.pos) <= reach) {
                b.left = b.left.saturating_sub(1);
                if b.left == 0 {
                    events.push(Event::BaitEaten);
                    return false;
                }
            }
            true
        });
    }

    fn step_ending(&mut self, events: &mut Vec<Event>) {
        match self.phase {
            Phase::Hunt => {
                if village::at_trail(self) && !self.player.down {
                    // Back on the trail home: the hunt is given up, and
                    // everyone walks home with what they carry.
                    self.end_hunt(Ending::Left, events);
                    self.go_home(events);
                } else if regions::at_onward(self) && !self.player.down {
                    self.travel(events);
                } else if self.player.down {
                    self.set_phase(Phase::Rout);
                    squads::rout(self);
                    events.push(Event::PlayerDown);
                } else if self.quarry_down() {
                    self.set_phase(Phase::Won);
                }
            }
            Phase::Won if self.phase_time >= steps(self.tuning.hunt.won_time) => {
                self.end_hunt(Ending::Won, events);
            }
            Phase::Rout if self.phase_time >= steps(self.tuning.hunt.rout_time) => {
                self.end_hunt(Ending::Lost, events);
            }
            _ => {}
        }
    }

    fn set_phase(&mut self, phase: Phase) {
        self.phase = phase;
        self.phase_time = 0;
    }

    /// Home to the village after a hunt: the village grows, the squads
    /// refill from it, and the player stands inside the gate.
    pub fn go_home(&mut self, events: &mut Vec<Event>) {
        let seed = u64::from(self.rng.u32()) | (u64::from(self.rng.u32()) << 32);
        let mut carry = self.carry.clone();
        let gathered = village::gather(&mut carry, &self.tuning);
        let refilled = village::refill(&mut carry, &self.tuning);
        let mut plan = self.plan.clone();
        plan.back = true;
        let tuning = self.tuning.clone();
        let prev = self.prev_input;
        *self = World::begin(seed, tuning, carry, Some(plan), "home");
        self.prev_input = prev;
        events.push(Event::CameHome { refilled, gathered });
    }

    /// The hunt is over: what comes home, the dead counted, the tally, and
    /// what the raptor keeps. The spears in hand and the nets not laid come
    /// home either way, and the squads' unused meat. A win brings the field
    /// home too: the spears and nets on it and in the dead, their meat, and
    /// what the player gathered. A loss drops the pouch; turning back keeps
    /// it and leaves the field.
    fn end_hunt(&mut self, ending: Ending, events: &mut Vec<Event>) {
        let won = ending == Ending::Won;
        self.set_phase(Phase::Over);
        village::count_dead(self, events);
        let mut home = Stock {
            spears: self.player.spears,
            nets: self.player.nets,
            meat: self.squads.iter().map(|s| s.meat).sum(),
            ..Stock::default()
        };
        if matches!(ending, Ending::Left | Ending::Onward) {
            home.add(&self.pouch);
        }
        if won {
            home.add(&self.pouch);
            home.spears += self.spears.ground.len() as u32
                + self.spears.flying.len() as u32
                + self
                    .dinos
                    .iter()
                    .filter(|d| !d.alive())
                    .map(|d| d.spears)
                    .sum::<u32>();
            home.meat += self
                .dinos
                .iter()
                .filter(|d| !d.alive())
                .map(|d| d.meat)
                .sum::<u32>();
            let dead: Vec<u32> = self
                .dinos
                .iter()
                .filter(|d| !d.alive())
                .map(|d| d.id)
                .collect();
            home.nets += self
                .nets
                .iter()
                .filter(|n| n.caught.is_none_or(|id| dead.contains(&id)))
                .count() as u32;
        }
        if matches!(ending, Ending::Won | Ending::Lost) {
            self.results = Some(results::of(self, won, &home));
        }
        self.carry.stock.add(&home);
        if won {
            self.carry.won += 1;
            let here = self.carry.here_mut();
            here.raptor_health = None;
            here.raptor_spears = 0;
            here.raptor_scars = 0;
            // An opening hunt does the region's objective only when it says.
            let objective = self.opening().is_none_or(|h| h.objective);
            let here = self.carry.here_mut();
            let first = objective && !here.done;
            here.done |= objective;
            events.push(Event::HuntWon);
            if first {
                events.push(Event::ObjectiveDone {
                    region: self.carry.region as u32,
                });
            }
        } else if ending == Ending::Onward {
            // Moving on is neither a win nor a loss.
        } else if ending == Ending::Left {
            self.carry.left += 1;
            events.push(Event::HuntLeft);
        } else {
            self.carry.lost += 1;
            events.push(Event::HuntLost);
        }
        let hunter = self.tuning.hunter(self.carry.region);
        let carried = self
            .raptor()
            .filter(|r| r.alive() && r.species == hunter)
            .map(|r| (r.health, r.max_health, r.spears));
        if let Some((health, max, spears)) = carried {
            let here = self.carry.here_mut();
            if health < max {
                here.raptor_scars += 1;
            }
            here.raptor_health = Some(health);
            here.raptor_spears = spears;
        }
        intro::after_hunt(self, ending);
    }

    /// The trail on: the hunt here ends as if turned back, without the
    /// tally, and the next region's hunt begins with what came home.
    pub fn travel(&mut self, events: &mut Vec<Event>) {
        self.end_hunt(Ending::Onward, events);
        let next = self.carry.region + 1;
        self.carry.region = next;
        let here = self.carry.here_mut();
        let first = !here.found;
        here.found = true;
        events.push(Event::RegionReached {
            region: next as u32,
            first,
        });
        self.start_hunt(events);
    }
}

impl Game for World {
    const NAME: &'static str = "dino";
    const TITLE: &'static str = "Dino";
    const MENU: MenuLook = menu::LOOK;
    const ICON: Option<&'static [u8]> = Some(include_bytes!("../icon.png"));
    /// 640×360 at 4 pixels a yard, the view 160 by 90 yards (design, "On
    /// Clanker Engine").
    const CANVAS_SIZE: (u32, u32) = (640, 360);
    /// The mouse aims, thrusts and throws.
    const POINTER: bool = true;
    /// Shift blows the horn.
    const KEYS: bool = true;

    /// Every file in `assets/`, by its path from that folder, embedded with
    /// `include_bytes!`: the palette, the sprites and the ground maps, which
    /// `python3 art/make_assets.py`, `python3 art/make_dinos.py` and
    /// `python3 art/make_people.py` write. A test (tests/terrain.rs) fails on a
    /// file there that this list leaves out.
    const ASSETS: &'static [AssetFile<'static>] = &[
        AssetFile {
            name: "palette.txt",
            bytes: include_bytes!("../assets/palette.txt"),
        },
        AssetFile {
            name: "valley.sprites",
            bytes: include_bytes!("../assets/valley.sprites"),
        },
        AssetFile {
            name: "village.sprites",
            bytes: include_bytes!("../assets/village.sprites"),
        },
        AssetFile {
            name: "dinos.png",
            bytes: include_bytes!("../assets/dinos.png"),
        },
        AssetFile {
            name: "dinos.sprites",
            bytes: include_bytes!("../assets/dinos.sprites"),
        },
        AssetFile {
            name: "people.png",
            bytes: include_bytes!("../assets/people.png"),
        },
        AssetFile {
            name: "people.sprites",
            bytes: include_bytes!("../assets/people.sprites"),
        },
        AssetFile {
            name: "ground.map",
            bytes: include_bytes!("../assets/ground.map"),
        },
    ];

    type Tuning = Tuning;
    type Event = Event;
    type Frame = DrawList;

    fn new(seed: u64, tuning: Tuning) -> Self {
        let start = tuning.start.clone();
        // A new game opens small; a scenario to tune or test has everything.
        let carry = if start == "village" {
            Carry::new_game(&tuning)
        } else {
            Carry::new(&tuning)
        };
        World::begin(seed, tuning, carry, None, &start)
    }

    fn step(&mut self, input: &Input, events: &mut Vec<Event>) {
        let pressed = input.newly_pressed(&self.prev_input);
        if pause::toggle(self, pressed.start) || self.paused {
            // Paused, the hunt and its clock stand still.
            self.prev_input = *input;
            return;
        }
        self.tick += 1;
        self.phase_time += 1;
        self.noises.begin_step(&self.tuning.noise);
        match self.phase {
            Phase::Village if self.carry.intro && pressed.digit(0) => {
                intro::skip(self);
                events.push(Event::LessonsSkipped);
            }
            Phase::Village => match village::step(self, input, &pressed) {
                village::Step::Open(n) => {
                    intro::opened(self, self.tuning.village.stations[n].kind);
                    self.plan.tab = village::tab_of(self, n);
                    self.plan.row = plan::TAB_ROW;
                    self.plan.back = true;
                    self.set_phase(Phase::Plan);
                    events.push(Event::StationOpened { station: n as u32 });
                }
                village::Step::Out => self.start_hunt(events),
                village::Step::Stay => {}
            },
            Phase::Plan => {
                if plan::step(self, input, &pressed, events) {
                    if self.plan.back {
                        self.set_phase(Phase::Village);
                    } else {
                        self.start_hunt(events);
                    }
                }
            }
            Phase::Over => {
                if pressed.start || pressed.a {
                    self.go_home(events);
                }
            }
            _ => {
                let first = events.len();
                feel::step(&mut self.feel, self.tick);
                self.step_hunt(input, &pressed, events);
                feel::react(self, &events[first..]);
                results::note(self, &events[first..]);
                self.step_ending(events);
            }
        }
        intro::step(self);
        self.prev_input = *input;
    }

    fn draw(&self, d: &mut DrawList) {
        d.clear(self.tuning.bg_color);
        if self.phase == Phase::Plan {
            plan::draw(self, d);
            return;
        }
        if self.phase == Phase::Village {
            village::draw(self, d);
            villagers::draw(self, d);
            player::draw(self, d);
            village::draw_hud(self, d);
            intro::draw_village(self, d);
            return;
        }
        d.camera(self.camera + self.feel.offset(self.tick));
        let (w, h) = <World as Game>::CANVAS_SIZE;
        let view = Rect::new(self.camera.x, self.camera.y, w as f32, h as f32);
        terrain::draw(self, view, d);
        tracks::draw(self, view, d);
        regions::draw(self, d);
        traps::draw(self, d);
        stock::draw(self, d);
        nets::draw(self, d);
        for (i, b) in self.baits.iter().enumerate() {
            d.ellipse(b.pos, 2.5, 1.8, Color::hex(0xb04a3a))
                .tag("bait", i as u32);
        }
        noise::draw(&self.noises, &self.tuning.noise, d);
        birds::draw_down(self, d);
        player::draw_spears(&self.spears, d);
        // Southern dinosaurs over northern ones, as the view leans.
        let mut order: Vec<&dinos::Dino> = self.dinos.iter().collect();
        order.sort_by(|a, b| a.pos.y.total_cmp(&b.pos.y).then(a.id.cmp(&b.id)));
        for dino in &order {
            dinos::draw_shadow(dino, self.row(dino.species), self.tick, d);
        }
        for dino in &order {
            dinos::draw(dino, self.row(dino.species), self.tick, d);
            if self.feel.flashing(dino.id) {
                dinos::draw_lit(dino, self.row(dino.species), self.tick, d);
            }
        }
        feel::draw(&self.feel, self.tick, d);
        nets::draw_caught(self, d);
        for dino in &self.dinos {
            dinos::draw_rings(dino, self.row(dino.species), self.tuning.show_rings, d);
        }
        squads::draw(self, d);
        player::draw(self, d);
        birds::draw_up(self, d);
        intro::draw_hunt_marker(self, d);
        d.camera(Vec2::ZERO);
        hud::draw(self, d);
        pause::draw(self, d);
    }

    fn draw_menu(&self, _seat: u32, menu: &MenuView, d: &mut DrawList) {
        menu::draw(self, menu, d);
    }

    /// The end of a hunt and a craft save the village.
    fn saves(event: &Event) -> bool {
        matches!(
            event,
            Event::HuntWon
                | Event::HuntLost
                | Event::Crafted { .. }
                | Event::CameHome { .. }
                | Event::Upgraded { .. }
                | Event::RegionReached { .. }
                | Event::LessonsSkipped
        )
    }

    fn save(&self) -> Option<Save> {
        Some(Save::of(&Kept {
            carry: self.carry.clone(),
            plan: self.plan.squads.clone(),
        }))
    }

    /// The plan screen, with the village and the plan put back.
    fn load(seed: u64, tuning: Tuning, save: &Save) -> Result<Self, String> {
        let mut kept: Kept = save.read()?;
        if kept.plan.len() != tuning.squads.roster.len() {
            return Err(format!(
                "the save has plans for {} squads, and the village has {}",
                kept.plan.len(),
                tuning.squads.roster.len()
            ));
        }
        intro::migrate(&mut kept.carry, &tuning);
        let mut plan = Plan::new(&tuning);
        plan.squads = kept.plan;
        plan.back = true;
        Ok(World::begin(
            seed,
            tuning,
            kept.carry,
            Some(plan),
            "village",
        ))
    }

    /// The launcher's time played (the engine's A226) leaves out the hunt's
    /// pause and its results, which wait for a press with nothing played. The
    /// village and the plan screen are play.
    fn in_play(&self, _seat: u32) -> bool {
        !self.paused && self.phase != Phase::Over
    }

    fn set_tuning(&mut self, tuning: Tuning) {
        self.tuning = tuning;
        self.tuning.enter(self.carry.region);
        intro::close_traps(&mut self.tuning, self.rung);
    }

    fn check_invariants(&self) -> Result<(), String> {
        let bounds = self.tuning.valley.bounds();
        let inside = |p: Vec2| {
            p.x.is_finite()
                && p.y.is_finite()
                && p.x >= bounds.x - 0.01
                && p.y >= bounds.y - 0.01
                && p.x <= bounds.right() + 0.01
                && p.y <= bounds.bottom() + 0.01
        };
        if !inside(self.player.pos) {
            return Err(format!(
                "the player is out of the valley at {:?}",
                self.player.pos
            ));
        }
        for dino in &self.dinos {
            if !inside(dino.pos) {
                return Err(format!(
                    "dino {} is out of the valley at {:?}",
                    dino.id, dino.pos
                ));
            }
            if dino.health > dino.max_health {
                return Err(format!("dino {} has more health than its most", dino.id));
            }
            if (dino.health == 0) != (dino.state == dinos::State::Dead) {
                return Err(format!(
                    "dino {} is {:?} with {} health",
                    dino.id, dino.state, dino.health
                ));
            }
            if dino.state == dinos::State::Lunge && !dino.telegraphed {
                return Err(format!("dino {} lunged without its telegraph", dino.id));
            }
        }
        if self.player.health > self.tuning.player.health {
            return Err("the player has more health than their most".to_string());
        }
        if self.player.down != (self.player.health == 0) {
            return Err(
                "the player is down without being out of health, or up without any".to_string(),
            );
        }
        self.carry.lessons.check(intro::LESSONS)?;
        let spears = self.spears_in_hunt();
        if spears + self.spears_broken != self.spears_total {
            return Err(format!(
                "{spears} spears in the hunt and {} broken, but it began with {}",
                self.spears_broken, self.spears_total
            ));
        }
        for squad in &self.squads {
            for m in &squad.members {
                if !inside(m.pos) {
                    return Err(format!("member {} is out of the valley", m.id));
                }
            }
        }
        Ok(())
    }
}
