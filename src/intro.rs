//! The easy start (M8, M9): a new game opens with next to nothing to press
//! and grows by one command or system a hunt. The opening hunts are a ladder,
//! `[[intro.hunts]]` in `tuning.toml`: each rung is a hunt of its own, with
//! its quarry, how hard that is, and what it opens. The first asks for a walk
//! and a click; each next quarry is one the player cannot get with what they
//! have, so the new thing has a reason. Winning climbs a rung; losing plays
//! the same one again, against a quarry a little weaker, with spears lent by
//! the village, and brings nothing new.
//!
//! What is not open yet cannot be pressed and is not shown: the hunt's keys
//! and readouts, the traps, the squads, the village's stations and the rows
//! of the plan screen all ask [`World::open`]. Each rung's lesson is on the
//! engine's shared hint bar (A149, A150). Past the last rung the world is
//! open as before.
//!
//! `0` in the village skips the ladder and opens everything at once.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::dinos::{Species, State, Target};
use crate::plan::Plan;
use crate::squads::{Rule, Then, When};
use crate::village::StationKind;
use crate::{Carry, Ending, Phase, Tuning, World, rect_of, yd};

type Step = LessonStep<World>;

/// A command or a system the ladder opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tool {
    // On the hunt. Walking is always there.
    Stab,
    Run,
    Throw,
    Dodge,
    Horn,
    /// The player's net: its key, and rope and nets at the workbench.
    Nets,
    /// The traps, each in the valley only once it is open.
    Boulders,
    Log,
    Pit,
    // In the village.
    /// One more squad fielded each time it is named; the first opens the
    /// hunt board.
    Squad,
    /// The hunt board takes orders: where a squad stands and its first rule.
    Orders,
    /// Every rule of a squad, every condition and action, and their order.
    Rules,
    /// The workbench, and materials lying in the valley.
    Bench,
    /// The longhouse, with its first upgrades and the gear.
    Longhouse,
}

/// A rung of the ladder: one opening hunt, a row of `[[intro.hunts]]`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpeningHunt {
    /// What the hunt is called, and what it is for.
    pub name: String,
    pub goal: String,
    /// What it brings, in a line, said when the hunt before it is won.
    pub news: String,
    /// What to try after losing it.
    pub tip: String,
    pub opens: Vec<Tool>,
    /// The region it is in, and whether winning it does that region's
    /// objective.
    #[serde(default)]
    pub region: usize,
    #[serde(default)]
    pub objective: bool,
    pub quarry: Species,
    /// Where the quarry starts, in yards, and how many of it. Without `at`,
    /// the herd is the quarry, or the den's hunter.
    #[serde(default)]
    pub at: Option<[f32; 2]>,
    #[serde(default = "one")]
    pub count: u32,
    /// The quarry's health, its speed on the run and the length of its
    /// warning, each times its row's, and the most harm it does.
    #[serde(default = "whole")]
    pub health: f32,
    #[serde(default = "whole")]
    pub pace: f32,
    #[serde(default = "whole")]
    pub warning: f32,
    #[serde(default = "most")]
    pub harm: u32,
    /// Duckbills at the pasture, and whether the den's hunter is about when
    /// it is not the quarry.
    #[serde(default)]
    pub herd: u32,
    #[serde(default)]
    pub hunter: bool,
    /// The village lends what the stock lacks of these.
    #[serde(default)]
    pub spears: u32,
    #[serde(default)]
    pub nets: u32,
}

fn one() -> u32 {
    1
}
fn whole() -> f32 {
    1.0
}
fn most() -> u32 {
    u32::MAX
}

/// Tuning for the easy start.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IntroTuning {
    /// Yards short of the boulders' zone where the cue says to blow the horn.
    pub horn_lead: f32,
    /// The rung a new game starts on, from 1, to try a later one.
    #[serde(default = "one")]
    pub start_at: u32,
    /// Health the quarry has less for each time this rung was lost, down to
    /// half.
    #[serde(default)]
    pub mercy: u32,
    /// The conditions and actions the hunt board offers until every rule is
    /// open.
    #[serde(default)]
    pub first_whens: Vec<When>,
    #[serde(default)]
    pub first_thens: Vec<Then>,
    /// Upgrades the longhouse shows until the ladder is climbed.
    #[serde(default)]
    pub first_upgrades: usize,
    /// The ladder, in order. Empty: everything is open from the start.
    #[serde(default)]
    pub hunts: Vec<OpeningHunt>,
}

impl Default for IntroTuning {
    fn default() -> Self {
        IntroTuning {
            horn_lead: 8.0,
            start_at: 1,
            mercy: 0,
            first_whens: Vec::new(),
            first_thens: Vec::new(),
            first_upgrades: 0,
            hunts: Vec::new(),
        }
    }
}

impl IntroTuning {
    /// What is wrong with the ladder, for a test: the plan screen's tabs open
    /// in order, so the workbench comes before the longhouse, and a squad
    /// before anything it is needed for.
    pub fn check(&self, tuning: &Tuning) -> Result<(), String> {
        let at = |tool| self.hunts.iter().position(|h| h.opens.contains(&tool));
        for (first, then) in [
            (Tool::Bench, Tool::Longhouse),
            (Tool::Bench, Tool::Nets),
            (Tool::Squad, Tool::Horn),
            (Tool::Squad, Tool::Orders),
            (Tool::Orders, Tool::Rules),
        ] {
            if let Some(t) = at(then)
                && at(first).is_none_or(|f| f > t)
            {
                return Err(format!("{then:?} opens before {first:?}"));
            }
        }
        for h in &self.hunts {
            let Some(region) = tuning.regions.get(h.region) else {
                return Err(format!("{}: no region {}", h.name, h.region));
            };
            if h.at.is_none()
                && h.quarry != region.hunter
                && !(h.quarry == Species::Duckbill && h.herd > 0)
            {
                return Err(format!("{}: nothing to hunt", h.name));
            }
        }
        Ok(())
    }
}

/// The rung of the ladder a carry is on, or None with everything open.
pub fn rung(carry: &Carry, tuning: &Tuning) -> Option<usize> {
    carry
        .stage
        .filter(|n| carry.intro && *n < tuning.intro.hunts.len())
}

/// Whether `tool` is open on `rung`.
pub fn has(rung: Option<usize>, tuning: &Tuning, tool: Tool) -> bool {
    rung.is_none_or(|n| {
        tuning
            .intro
            .hunts
            .iter()
            .take(n + 1)
            .any(|h| h.opens.contains(&tool))
    })
}

impl World {
    /// Whether `tool` is open: on the ladder, what this rung and the ones
    /// under it brought; off it, everything.
    pub fn open(&self, tool: Tool) -> bool {
        has(self.rung, &self.tuning, tool)
    }

    /// The opening hunt this is, on the ladder.
    pub fn opening(&self) -> Option<&OpeningHunt> {
        self.tuning.intro.hunts.get(self.rung?)
    }

    /// What the hunt is called and what it is for: the opening hunt's own,
    /// or the region's.
    pub fn hunt_goal(&self) -> (String, String) {
        if let Some(h) = self.opening() {
            return (h.name.clone(), h.goal.clone());
        }
        let r = self.carry.region;
        let what = if self.carry.done(r) {
            format!("hunt a {}", self.quarry().name())
        } else {
            self.tuning
                .regions
                .get(r)
                .map(|x| x.objective.clone())
                .unwrap_or_default()
        };
        (self.tuning.region_name(r).to_string(), what)
    }
}

/// The start of a new game's ladder, on the tuning's `start_at`: what the
/// rungs under it won is won.
pub fn begin(carry: &mut Carry, tuning: &Tuning) {
    let t = &tuning.intro;
    let n = (t.start_at.max(1) as usize - 1).min(t.hunts.len());
    carry.intro = true;
    carry.stage = Some(n);
    carry.hunts = n as u32;
    carry.won = n as u32;
    for h in t.hunts.iter().take(n) {
        let r = carry.region_mut(h.region);
        r.found = true;
        r.done |= h.objective;
    }
}

/// Puts the carry where its rung is: the hunt's region, reached. Climbed to
/// the top, the last region reached, once.
pub fn settle(carry: &mut Carry, tuning: &Tuning) {
    let top = tuning.intro.hunts.len();
    if let Some(n) = rung(carry, tuning) {
        carry.region = tuning.intro.hunts[n].region;
        carry.here_mut().found = true;
    } else if carry.intro && top > 0 && carry.stage == Some(top) {
        carry.stage = Some(top + 1);
        carry.region = (0..carry.regions.len())
            .rev()
            .find(|r| carry.found(*r))
            .unwrap_or(0);
    }
}

/// Puts the carry's region in the tuning, with only the traps that are open.
pub fn enter(tuning: &mut Tuning, carry: &Carry) {
    tuning.enter(carry.region);
    let rung = rung(carry, tuning);
    close_traps(tuning, rung);
}

/// Takes the traps that are not open on `rung` out of the valley.
pub fn close_traps(tuning: &mut Tuning, rung: Option<usize>) {
    use crate::traps::Kind;
    let open = |kind| {
        let tool = match kind {
            Kind::Boulders => Tool::Boulders,
            Kind::Log => Tool::Log,
            Kind::Pit => Tool::Pit,
        };
        has(rung, tuning, tool)
    };
    let keep: Vec<bool> = tuning.traps.iter().map(|t| open(t.kind)).collect();
    let mut keep = keep.into_iter();
    tuning.traps.retain(|_| keep.next().unwrap_or(true));
}

/// The presses that are not open yet do nothing.
pub fn mask(world: &World, input: &mut Input) {
    let open = |tool| world.open(tool);
    input.a &= open(Tool::Run);
    input.b &= open(Tool::Dodge);
    input.shift &= open(Tool::Horn);
    input.mouse_left &= open(Tool::Stab);
    input.mouse_right &= open(Tool::Throw);
    if !open(Tool::Nets) {
        input.mouse_middle = false;
        input.digit_1 = false;
    }
}

/// No order: a squad stands where it is put.
pub const NO_ORDER: Rule = Rule {
    when: When::Never,
    then: Then::Hold,
};

/// The squads that join once the hunt board takes orders: they come with no
/// first order, which is what gives the player a reason to give one.
fn unordered(tuning: &Tuning) -> std::ops::Range<usize> {
    let hunts = &tuning.intro.hunts;
    let squads = |hunts: &[OpeningHunt]| {
        hunts
            .iter()
            .flat_map(|h| &h.opens)
            .filter(|t| **t == Tool::Squad)
            .count()
    };
    let first = hunts
        .iter()
        .position(|h| h.opens.contains(&Tool::Orders))
        .map_or(usize::MAX, |n| squads(&hunts[..n]));
    let all = squads(hunts);
    first.min(all)..all
}

/// A new game's plan: the roster's, with those squads' first order unset.
pub fn new_plan(plan: &mut Plan, tuning: &Tuning) {
    for n in unordered(tuning) {
        if let Some(rule) = plan.squads.get_mut(n).and_then(|s| s.rules.first_mut()) {
            *rule = NO_ORDER;
        }
    }
}

/// What the plan screen has: the squads fielded, its tabs, and the rows of
/// each that are open.
pub fn open_plan(plan: &mut Plan, carry: &Carry, tuning: &Tuning) {
    let rung = rung(carry, tuning);
    let open = |tool| has(rung, tuning, tool);
    plan.fielded = crate::village::fielded(carry, tuning);
    plan.open = usize::from(open(Tool::Bench)) + usize::from(open(Tool::Longhouse));
    plan.places = open(Tool::Orders);
    plan.orders = if open(Tool::Rules) {
        usize::MAX
    } else {
        usize::from(open(Tool::Orders))
    };
    let recipes = &tuning.stock.recipes;
    plan.crafts = if open(Tool::Nets) {
        recipes.len()
    } else {
        use crate::stock::Item;
        recipes
            .iter()
            .take_while(|r| !matches!(r.make, Item::Rope | Item::Net))
            .count()
    };
    let ups = tuning.village.upgrades.len();
    (plan.ups, plan.gear) = if rung.is_none() {
        (ups, 4)
    } else {
        let gear = if open(Tool::Nets) { 2 } else { 1 };
        (tuning.intro.first_upgrades.min(ups), gear)
    };
}

/// The conditions and actions the hunt board offers now.
pub fn orders(world: &World) -> (Vec<When>, Vec<Then>) {
    let t = &world.tuning;
    if world.open(Tool::Rules) || t.intro.first_whens.is_empty() {
        (crate::plan::whens(&t.squads), Then::ALL.to_vec())
    } else {
        (t.intro.first_whens.clone(), t.intro.first_thens.clone())
    }
}

/// A hunt on the ladder is over: a win climbs a rung and leaves its lessons
/// behind, a loss is counted, for the quarry's `mercy`.
pub fn after_hunt(world: &mut World, ending: Ending) {
    let Some(n) = world.rung else { return };
    let carry = &mut world.carry;
    match ending {
        Ending::Won => {
            carry.stage = Some(n + 1);
            carry.stumbles = 0;
            for lesson in LESSONS {
                let begun = carry.lessons.taken.iter().any(|t| t.lesson == lesson.name);
                if begun && !carry.lessons.finished(lesson) {
                    carry.lessons.skip(lesson.name);
                }
            }
        }
        Ending::Lost => carry.stumbles += 1,
        Ending::Left | Ending::Onward => {}
    }
}

/// The lines a won opening hunt's results end with: the next hunt, and what
/// it brings.
pub fn next_lines(world: &World) -> Vec<String> {
    let Some(n) = world.rung else {
        return Vec::new();
    };
    match world.tuning.intro.hunts.get(n + 1) {
        Some(next) => vec![
            format!("Next hunt: {}", next.name),
            format!("New: {}", next.news),
        ],
        None => vec!["Every command is yours now. The world is open.".to_string()],
    }
}

/// The quarry's health on this rung, from its `full` health: less for each
/// loss, down to half.
pub fn quarry_health(world: &World, hunt: &OpeningHunt, full: u32) -> u32 {
    let health = ((full as f32 * hunt.health).round() as u32).max(1);
    let less = world.tuning.intro.mercy * world.carry.stumbles;
    health.saturating_sub(less).max(health.div_ceil(2))
}

/// A save from before the ladder: its lessons are gone from the game. One
/// with a win keeps everything it had open. One still at its first hunts goes
/// on at the hunt it was playing, the lure with the horn.
pub fn migrate(carry: &mut Carry, tuning: &Tuning) {
    carry.lessons.taken.retain(|t| {
        LESSONS
            .iter()
            .any(|l| l.name == t.lesson && t.step as usize <= l.steps.len())
    });
    if !carry.intro || carry.stage.is_some() {
        return;
    }
    let hunts = &tuning.intro.hunts;
    let horn = hunts
        .iter()
        .position(|h| h.opens.contains(&Tool::Horn))
        .unwrap_or(hunts.len());
    carry.stage = Some(if carry.won > 0 {
        hunts.len() + 1
    } else if carry.hunts > 0 {
        horn
    } else {
        0
    });
}

/// What the player has opened in the village, as bits of `Carry::seen`.
pub const SEEN_BOARD: u32 = 1;
pub const SEEN_BENCH: u32 = 2;
pub const SEEN_HOUSE: u32 = 4;
/// The hunt board opened with two squads fielded, and with every rule open.
pub const SEEN_TWO: u32 = 8;
pub const SEEN_RULES: u32 = 16;
/// Something was made at the workbench's Craft tab.
pub const SEEN_CRAFT: u32 = 32;
/// The longhouse's "Set out to" was changed.
pub const SEEN_SET_OUT: u32 = 64;

/// The ladder is climbed, or was never there, in a game that still teaches.
fn climbed(w: &World) -> bool {
    w.carry.intro && w.rung.is_none()
}

/// This rung brings `tool`.
fn teaches(w: &World, tool: Tool) -> bool {
    w.opening().is_some_and(|h| h.opens.contains(&tool))
}

fn in_village(w: &World) -> bool {
    matches!(w.phase, Phase::Village | Phase::Plan)
}

fn in_hunt(w: &World) -> bool {
    matches!(
        w.phase,
        Phase::Hunt | Phase::Won | Phase::Rout | Phase::Over
    )
}

fn seen(w: &World, bit: u32) -> bool {
    w.carry.seen & bit != 0
}

/// The mat of the station of `kind`, in the village's pixels.
pub fn mat_of(w: &World, kind: StationKind) -> Option<Rect> {
    w.tuning
        .village
        .stations
        .iter()
        .find(|s| s.kind == kind)
        .map(|s| rect_of(s.area))
}

fn around(w: &World, kind: StationKind) -> Option<Marker> {
    mat_of(w, kind).map(Marker::Around)
}

/// The raptor has the player in its sights.
fn hunted(w: &World) -> bool {
    w.raptor().is_some_and(|r| {
        r.alive()
            && r.target == Some(Target::Player)
            && matches!(
                r.state,
                State::Chase | State::Telegraph | State::Lunge | State::Recover
            )
    })
}

/// The ravine's floor, a little wider at its west mouth, in pixels.
pub fn ravine(w: &World) -> Option<Rect> {
    w.tuning.valley.floors().next().map(|f| {
        let mouth = yd(4.0);
        Rect::new(f.x - mouth, f.y - yd(1.0), f.w + mouth, f.h + yd(2.0))
    })
}

fn in_ravine(w: &World) -> bool {
    in_hunt(w) && ravine(w).is_some_and(|r| r.contains(w.player.pos))
}

/// The boulders' zone: where the raptor has to be when they land.
pub fn boulders(w: &World) -> Option<Rect> {
    w.tuning
        .traps
        .iter()
        .find(|t| t.kind == crate::traps::Kind::Boulders)
        .map(|t| rect_of(t.zone))
}

fn horned(w: &World) -> bool {
    in_hunt(w)
        && (w.horn_ago.is_some()
            || w.traps
                .iter()
                .any(|t| t.stage != crate::traps::Stage::Ready))
}

fn raptor_at(w: &World) -> Option<Marker> {
    w.raptor()
        .filter(|r| r.alive())
        .map(|r| Marker::Over(r.pos))
}

/// The quarry nearest the player.
fn quarry_near(w: &World) -> Option<&crate::dinos::Dino> {
    let (quarry, me) = (w.quarry(), w.player.pos);
    w.dinos
        .iter()
        .filter(|d| d.alive() && d.species == quarry)
        .min_by(|a, b| a.pos.distance(me).total_cmp(&b.pos.distance(me)))
}

fn quarry_at(w: &World) -> Option<Marker> {
    quarry_near(w).map(|d| Marker::Over(d.pos))
}

fn within(w: &World, yards: f32) -> bool {
    in_hunt(w) && quarry_near(w).is_some_and(|d| d.pos.distance(w.player.pos) <= yd(yards))
}

fn quarry_down(w: &World) -> bool {
    in_hunt(w) && w.quarry_down()
}

/// The first hunt: walk, point and click.
const STAB: Lesson<World> = Lesson::new(
    "stab",
    |w| in_hunt(w) && teaches(w, Tool::Stab),
    &[
        Step::new(
            "stab_walk",
            "WASD or arrows: walk up to the lame duckbill",
            |w| within(w, 7.0),
        )
        .marker(quarry_at),
        Step::new(
            "stab_hit",
            "Point the mouse at it and click to stab. Stay close",
            quarry_down,
        )
        .marker(quarry_at),
    ],
);

/// A quarry quicker than a walk: run.
const RUN: Lesson<World> = Lesson::new(
    "run",
    |w| in_hunt(w) && teaches(w, Tool::Run),
    &[
        Step::new(
            "run_near",
            "This one runs from you faster than you walk. Go near it",
            |w| {
                in_hunt(w)
                    && (within(w, 10.0) || quarry_near(w).is_some_and(|d| d.state == State::Flee))
            },
        )
        .marker(quarry_at),
        Step::new(
            "run_hold",
            "Hold Space to run it down, then click to stab",
            quarry_down,
        )
        .marker(quarry_at),
    ],
);

/// A quarry quicker than a run: throw.
const THROW: Lesson<World> = Lesson::new(
    "throw",
    |w| in_hunt(w) && teaches(w, Tool::Throw),
    &[
        Step::new(
            "throw_near",
            "The herd outruns you. Walk up slowly and stop when they look up",
            |w| within(w, 16.0),
        )
        .marker(quarry_at),
        Step::new(
            "throw_spear",
            "Point at one and right click to throw a spear",
            |w| {
                in_hunt(w)
                    && (!w.spears.flying.is_empty()
                        || !w.spears.ground.is_empty()
                        || w.dinos.iter().any(|d| d.spears > 0))
            },
        )
        .marker(quarry_at),
        Step::new(
            "throw_again",
            "Follow and throw again. Walk over a spear to pick it up",
            quarry_down,
        )
        .marker(quarry_at),
    ],
);

/// A quarry that fights back: dodge.
const DODGE: Lesson<World> = Lesson::new(
    "dodge",
    |w| in_hunt(w) && teaches(w, Tool::Dodge),
    &[
        Step::new(
            "dodge_find",
            "This one hunts you. Walk near and let it come",
            |w| in_hunt(w) && hunted(w),
        )
        .marker(raptor_at),
        Step::new(
            "dodge_press",
            "When it crouches it will leap: press {b} to dodge aside",
            |w| in_hunt(w) && w.player.dodge > 0,
        )
        .marker(raptor_at),
        Step::new(
            "dodge_stab",
            "It is slow after a leap: stab it then. Dodge the next one",
            quarry_down,
        )
        .marker(raptor_at),
    ],
);

/// The lure: find the raptor, lead it into the ravine, horn as it reaches the
/// rocks, and spear it while it is stunned.
pub const FIRST_HUNT: Lesson<World> = Lesson::new(
    "horn",
    |w| in_hunt(w) && teaches(w, Tool::Horn),
    &[
        Step::new(
            "hunt_find",
            "Walk toward the raptor until it comes for you",
            |w| in_hunt(w) && hunted(w),
        )
        .marker(raptor_at),
        Step::new(
            "hunt_ravine",
            "Hold Space to run into the ravine. It follows",
            in_ravine,
        )
        .marker(|w| ravine(w).map(|r| Marker::Over(vec2(r.x + yd(2.0), r.center().y)))),
        Step::new(
            "hunt_horn",
            "Keep running. Shift: the horn, as it reaches the rocks",
            horned,
        )
        .marker(|w| boulders(w).map(Marker::Around)),
        Step::new(
            "hunt_spear",
            "Stab it while it is stunned. If it gets up, dodge, then stab",
            quarry_down,
        )
        .marker(raptor_at),
    ],
);

/// The second squad's own trap: they spring it when the raptor is near.
const LOG_TRAP: Lesson<World> = Lesson::new(
    "log_trap",
    |w| in_hunt(w) && teaches(w, Tool::Log) && trap_of(w, crate::traps::Kind::Log).is_some(),
    &[
        Step::new(
            "log_find",
            "This one is big. Walk near until it comes for you",
            |w| in_hunt(w) && hunted(w),
        )
        .marker(raptor_at),
        Step::new(
            "trap_log",
            "Run through the north gap. It follows, and Teska drops the log",
            |w| sprung(w, crate::traps::Kind::Log) || quarry_down(w),
        )
        .marker(|w| trap_zone(w, crate::traps::Kind::Log)),
        Step::new(
            "log_spear",
            "It is stunned: spear it. The ravine and the horn still work",
            quarry_down,
        )
        .marker(raptor_at),
    ],
);

/// Materials lie in the valley: walk over them.
const GATHER: Lesson<World> = Lesson::new(
    "gather",
    |w| in_hunt(w) && teaches(w, Tool::Bench),
    &[
        Step::new(
            "gather_one",
            "Walk over wood, stone or fiber to gather it for the village",
            |w| {
                let p = &w.pouch;
                in_hunt(w) && p.wood + p.stone + p.fiber > 0
            },
        )
        .marker(|w| {
            let me = w.player.pos;
            w.pickups
                .iter()
                .min_by(|a, b| a.pos.distance(me).total_cmp(&b.pos.distance(me)))
                .map(|p| Marker::Over(p.pos))
        }),
        Step::new(
            "gather_hunt",
            "Gather what you like, then bring down a duckbill",
            quarry_down,
        ),
    ],
);

/// The net: lay it, and lead the quarry over it.
const NET: Lesson<World> = Lesson::new(
    "net",
    |w| in_hunt(w) && teaches(w, Tool::Nets),
    &[
        Step::new(
            "net_near",
            "It charges what comes near, and hits hard. Go and look",
            |w| within(w, 22.0),
        )
        .marker(quarry_at),
        Step::new(
            "net_lay",
            "Stop here. Point at it and press 1 to lay your net",
            |w| in_hunt(w) && !w.nets.is_empty(),
        )
        .marker(quarry_at),
        Step::new(
            "net_lead",
            "Go near so it comes for you, then back over the net",
            |w| in_hunt(w) && w.nets.iter().any(|n| n.caught.is_some()),
        )
        .marker(|w| w.nets.first().map(|n| Marker::Over(n.pos))),
        Step::new(
            "net_stab",
            "It is held: stab it. Dodge once it tears free",
            quarry_down,
        )
        .marker(quarry_at),
    ],
);

/// A covered pit: no squad springs it, a big dinosaur falls in.
const PIT_TRAP: Lesson<World> = Lesson::new(
    "pit_trap",
    |w| in_hunt(w) && teaches(w, Tool::Pit) && trap_of(w, crate::traps::Kind::Pit).is_some(),
    &[
        Step::new(
            "pit_find",
            "You can walk over the covered pit. Go close to the hornface",
            |w| {
                in_hunt(w)
                    && quarry_near(w)
                        .is_some_and(|d| d.target == Some(Target::Player) && d.roused())
            },
        )
        .marker(quarry_at),
        Step::new(
            "trap_pit",
            "Now run back over the pit. It follows, and falls in",
            |w| sprung(w, crate::traps::Kind::Pit) || quarry_down(w),
        )
        .marker(|w| trap_zone(w, crate::traps::Kind::Pit)),
        Step::new(
            "pit_spear",
            "It is stuck: spear it before it climbs out",
            quarry_down,
        )
        .marker(quarry_at),
    ],
);

/// The ladder climbed: the trail on to ground not reached yet.
const TRAIL_ON: Lesson<World> = Lesson::new(
    "trail_on",
    |w| climbed(w) && w.phase == Phase::Hunt && new_trail(w).is_some(),
    &[Step::new(
        "trail_walk",
        "The trail on is open: walk it to new ground, or hunt here",
        |w| in_hunt(w) && new_trail(w).is_none(),
    )
    .marker(|w| new_trail(w).map(Marker::Over))],
);

/// The open trail on, if it leads where the village has not been.
fn new_trail(w: &World) -> Option<Vec2> {
    crate::regions::onward(w).filter(|_| !w.carry.found(w.carry.region + 1))
}

/// The first squad: the hunt board says what they will do.
const FIRST_SQUAD: Lesson<World> = Lesson::new(
    "first_squad",
    |w| in_village(w) && teaches(w, Tool::Horn),
    &[Step::new(
        "first_board",
        "Oru's squad joins. Walk to the hunt board and press {start}",
        |w| seen(w, SEEN_BOARD),
    )
    .marker(|w| around(w, StationKind::Board))],
);

/// The second squad.
const SECOND_SQUAD: Lesson<World> = Lesson::new(
    "second_squad",
    |w| in_village(w) && teaches(w, Tool::Log),
    &[Step::new(
        "second_board",
        "Teska's squad joins. The hunt board says what they do",
        |w| seen(w, SEEN_TWO),
    )
    .marker(|w| around(w, StationKind::Board))],
);

/// The newest squad's first rule is given.
fn ordered(w: &World) -> bool {
    w.plan
        .fielded
        .checked_sub(1)
        .and_then(|n| w.plan.squads.get(n))
        .and_then(|s| s.rules.first())
        .is_none_or(|r| r.when != When::Never && r.then != Then::Hold)
}

/// The third squad comes with no order: give it one. Done on the plan screen,
/// which shows it.
const FIRST_ORDER: Lesson<World> = Lesson::new(
    "first_order",
    |w| in_village(w) && teaches(w, Tool::Orders),
    &[Step::new(
        "give_order",
        "Give Bram's squad an order at the hunt board",
        ordered,
    )
    .marker(|w| around(w, StationKind::Board))],
);

/// Spears break, and the workbench makes more. The second step is done on the
/// plan screen's Craft tab, which shows it.
const WORKBENCH: Lesson<World> = Lesson::new(
    "workbench",
    |w| in_village(w) && teaches(w, Tool::Bench),
    &[
        Step::new(
            "first_bench",
            "Spears break. The workbench makes more: walk there",
            |w| seen(w, SEEN_BENCH),
        )
        .marker(|w| around(w, StationKind::Bench)),
        Step::new(
            "first_craft",
            "Craft tab: pick Spear and press {a} to make one",
            |w| seen(w, SEEN_CRAFT) || !can_craft(w),
        )
        .marker(|w| around(w, StationKind::Bench)),
    ],
);

/// The village can make something at the workbench.
fn can_craft(w: &World) -> bool {
    w.tuning.stock.recipes.iter().take(w.plan.crafts).any(|r| {
        let mut left = w.carry.stock;
        left.take(&r.needs)
    })
}

/// The longhouse.
const LONGHOUSE: Lesson<World> = Lesson::new(
    "longhouse",
    |w| in_village(w) && teaches(w, Tool::Longhouse),
    &[Step::new(
        "first_longhouse",
        "The longhouse is open: it builds up your squads",
        |w| seen(w, SEEN_HOUSE),
    )
    .marker(|w| around(w, StationKind::Longhouse))],
);

/// Every rule.
const EVERY_RULE: Lesson<World> = Lesson::new(
    "every_rule",
    |w| in_village(w) && teaches(w, Tool::Rules),
    &[Step::new(
        "rules_board",
        "Each squad takes three orders now. See the hunt board",
        |w| seen(w, SEEN_RULES),
    )
    .marker(|w| around(w, StationKind::Board))],
);

/// The ladder climbed, with new ground found: the longhouse sets out for it,
/// or back. Done on the plan screen's Home tab, which shows it.
const NEW_GROUND: Lesson<World> = Lesson::new(
    "new_ground",
    |w| climbed(w) && in_village(w) && w.carry.regions.iter().filter(|r| r.found).count() > 1,
    &[Step::new(
        "set_out",
        "The longhouse's Set out to picks where you hunt",
        |w| seen(w, SEEN_SET_OUT),
    )
    .marker(|w| around(w, StationKind::Longhouse))],
);

/// The first trap of `kind` in the region hunted, by its index.
fn trap_of(w: &World, kind: crate::traps::Kind) -> Option<usize> {
    w.tuning.traps.iter().position(|t| t.kind == kind)
}

fn sprung(w: &World, kind: crate::traps::Kind) -> bool {
    trap_of(w, kind)
        .and_then(|i| w.traps.get(i))
        .is_some_and(|t| t.stage != crate::traps::Stage::Ready)
}

fn trap_zone(w: &World, kind: crate::traps::Kind) -> Option<Marker> {
    trap_of(w, kind).map(|i| Marker::Around(rect_of(w.tuning.traps[i].zone)))
}

/// Every lesson, the village's and then the hunt's, in the order they are
/// shown.
pub const LESSONS: &[Lesson<World>] = &[
    FIRST_SQUAD,
    SECOND_SQUAD,
    FIRST_ORDER,
    WORKBENCH,
    LONGHOUSE,
    EVERY_RULE,
    NEW_GROUND,
    STAB,
    RUN,
    THROW,
    DODGE,
    FIRST_HUNT,
    LOG_TRAP,
    GATHER,
    NET,
    PIT_TRAP,
    TRAIL_ON,
];
/// The lessons the village shows, and the hunt.
pub const VILLAGE: &[Lesson<World>] = &[
    FIRST_SQUAD,
    SECOND_SQUAD,
    FIRST_ORDER,
    WORKBENCH,
    LONGHOUSE,
    EVERY_RULE,
    NEW_GROUND,
];
pub const HUNT: &[Lesson<World>] = &[
    STAB, RUN, THROW, DODGE, FIRST_HUNT, LOG_TRAP, GATHER, NET, PIT_TRAP, TRAIL_ON,
];
/// The opening hunts' lessons and what each teaches: lost, its hunt teaches
/// it again.
const TAUGHT: &[(Tool, &str)] = &[
    (Tool::Stab, STAB.name),
    (Tool::Run, RUN.name),
    (Tool::Throw, THROW.name),
    (Tool::Dodge, DODGE.name),
    (Tool::Horn, FIRST_HUNT.name),
    (Tool::Log, LOG_TRAP.name),
    (Tool::Bench, GATHER.name),
    (Tool::Nets, NET.name),
    (Tool::Pit, PIT_TRAP.name),
];
/// The steps with the quarry behind the player, which start over if it is not.
const LURES: &[&str] = &["hunt_ravine", "hunt_horn", "trap_log", "trap_pit"];
/// The village's steps done on the plan screen, which shows them over its
/// own keys.
pub const PLAN_STEPS: &[&str] = &["give_order", "first_craft", "set_out"];

/// The plan screen's lesson line, while a step done there is shown.
pub fn plan_line(world: &World) -> Option<Vec<Hint>> {
    let now = world.carry.lessons.now(VILLAGE)?;
    if !PLAN_STEPS.contains(&now.step.name) {
        return None;
    }
    world
        .carry
        .lessons
        .line(VILLAGE)
        .map(|line| PLAN_BAR.fit(line))
}

/// The bar the plan screen shows a lesson on: just over its keys, under the
/// left column, clear of the right column's list of keys.
pub const PLAN_BAR: HintBar = HintBar {
    text_at: Vec2 { x: 6.0, y: 334.0 },
    band_color: Color::hex(0x2a2410),
    ..HintBar::new(Rect::new(0.0, 330.0, 404.0, 15.0))
};

/// The squads the village may field on the ladder: one for each time a rung
/// so far opened one. Off it, no limit.
pub fn squad_cap(carry: &Carry, tuning: &Tuning) -> Option<usize> {
    let n = rung(carry, tuning)?;
    Some(
        tuning
            .intro
            .hunts
            .iter()
            .take(n + 1)
            .flat_map(|h| &h.opens)
            .filter(|t| **t == Tool::Squad)
            .count(),
    )
}

/// Whether a station is open.
pub fn station_open(world: &World, kind: StationKind) -> bool {
    world.open(match kind {
        StationKind::Board => Tool::Squad,
        StationKind::Bench => Tool::Bench,
        StationKind::Longhouse => Tool::Longhouse,
    })
}

/// A station of `kind` was opened.
pub fn opened(world: &mut World, kind: StationKind) {
    let bit = match kind {
        StationKind::Board => {
            let two = if world.plan.fielded > 1 { SEEN_TWO } else { 0 };
            let rules = if world.open(Tool::Rules) {
                SEEN_RULES
            } else {
                0
            };
            SEEN_BOARD | two | rules
        }
        StationKind::Bench => SEEN_BENCH,
        StationKind::Longhouse => SEEN_HOUSE,
    };
    world.carry.seen |= bit;
}

/// Skips every lesson and opens everything: `0` in the village.
pub fn skip(world: &mut World) {
    world.carry.intro = false;
    world.carry.stage = None;
    world.rung = None;
    for lesson in LESSONS {
        world.carry.lessons.skip(lesson.name);
    }
    // A squad still without its first order gets the roster's.
    for n in unordered(&world.tuning) {
        let own = world.tuning.squads.roster[n].plan.rules.first().copied();
        if let Some(rule) = world
            .plan
            .squads
            .get_mut(n)
            .and_then(|s| s.rules.first_mut())
            && let Some(own) = own
            && *rule == NO_ORDER
        {
            *rule = own;
        }
    }
    enter(&mut world.tuning, &world.carry);
    world.traps = crate::traps::fresh(&world.tuning.traps);
    open_plan(&mut world.plan, &world.carry, &world.tuning);
    crate::village::fill(&mut world.carry, &world.tuning);
}

/// A new hunt on a rung played before: its lesson from the start.
pub fn new_hunt(carry: &mut Carry, tuning: &Tuning) {
    let Some(n) = rung(carry, tuning) else { return };
    let opens = &tuning.intro.hunts[n].opens;
    for (tool, name) in TAUGHT {
        if opens.contains(tool) && carry.lessons.taken.iter().any(|t| t.lesson == *name) {
            carry.lessons.replay(name);
        }
    }
}

/// The lessons step, after the world has moved.
pub fn step(world: &mut World) {
    Lessons::step_in(world, LESSONS, |w| &mut w.carry.lessons);
    // The lure went cold: it gave up or ran, so leading it on makes no sense
    // until it comes again.
    let cold = in_hunt(world) && quarry_near(world).is_some_and(|d| d.state == State::Graze);
    if cold
        && let Some(now) = world.carry.lessons.now(HUNT)
        && LURES.contains(&now.step.name)
    {
        let name = now.lesson.name;
        world.carry.lessons.replay(name);
    }
}

/// The bar the lessons are shown on: the screen's bottom line.
pub const BAR: HintBar = HintBar {
    text_at: Vec2 { x: 6.0, y: 349.0 },
    band_color: Color::hex(0x101810),
    ..HintBar::new(Rect::new(0.0, 345.0, 640.0, 15.0))
};

/// The village's lesson line, or on the ladder the way out to the next hunt,
/// with the way to skip while there is something to skip.
pub fn village_line(world: &World) -> Option<Vec<Hint>> {
    let mut line = match world.carry.lessons.line(VILLAGE) {
        Some(line) => line,
        None if world.rung.is_some() => {
            vec![Hint::note("Walk out of the east gate to hunt")]
        }
        None => return None,
    };
    if world.carry.intro {
        line.push(Hint::key("0", "skip"));
    }
    Some(BAR.fit(line))
}

/// What the village points at: the lesson's place, or the gate.
pub fn village_marker(world: &World) -> Option<Marker> {
    let lessons = &world.carry.lessons;
    if lessons.now(VILLAGE).is_some() {
        return lessons.marker(VILLAGE, world);
    }
    world
        .rung
        .map(|_| Marker::Over(rect_of(world.tuning.village.gate).center()))
}

pub fn hunt_line(world: &World) -> Option<Vec<Hint>> {
    world.carry.lessons.line(HUNT).map(|line| BAR.fit(line))
}

/// What the player should do this instant, while the first hunt teaches:
/// dodge a lunge coming, or blow the horn now. Big, in the middle.
pub fn cue(world: &World) -> Option<&'static str> {
    if world.phase != Phase::Hunt {
        return None;
    }
    if let Some(cue) = swing_cue(world) {
        return Some(cue);
    }
    let now = world.carry.lessons.now(HUNT)?;
    let r = world.raptor().filter(|r| r.alive())?;
    if r.state == State::Telegraph && r.target == Some(Target::Player) && world.open(Tool::Dodge) {
        return Some("{b}: DODGE!");
    }
    if now.step.name == "hunt_horn"
        && let Some(zone) = boulders(world)
    {
        // The boulders take a second to heave and fall: the horn is right
        // while the raptor is still a few yards short of them.
        let lead = yd(world.tuning.intro.horn_lead);
        if r.pos.x >= zone.x - lead && r.pos.x < zone.center().x && in_ravine(world) {
            return Some("SHIFT: HORN NOW!");
        }
    }
    None
}

/// The big dinosaurs' moves, while the region's objective is still ahead: a
/// swing all round (the clubtail's tail) is not dodged on the spot, so it says
/// to run; a charge (hornface, tyrant) says to dodge. Only a move set up at
/// the player with the player in its reach; the raptor's and the snappers'
/// small lunges are taught on the first hunt and not cued again.
pub fn swing_cue(world: &World) -> Option<&'static str> {
    if world.carry.done(world.carry.region) {
        return None;
    }
    let me = world.player.pos;
    let d = world.dinos.iter().find(|d| {
        let row = world.row(d.species);
        d.alive()
            && row.harm >= 2
            && d.state == State::Telegraph
            && d.target == Some(Target::Player)
            && d.pos.distance(me)
                < if row.lunge_speed <= 0.0 {
                    yd(row.attack + 2.0)
                } else {
                    // A charge comes from further off: as far as it runs.
                    yd(row.attack + row.lunge_speed * row.lunge_time)
                }
    })?;
    let row = world.row(d.species);
    Some(if row.lunge_speed > 0.0 {
        "{b}: DODGE ITS CHARGE!"
    } else if d.species == crate::dinos::Species::Clubtail {
        "RUN CLEAR OF ITS TAIL!"
    } else {
        "RUN OUT OF ITS REACH!"
    })
}

/// The marker of the lesson shown, in the village: its pixels are the
/// screen's.
pub fn draw_village(world: &World, d: &mut DrawList) {
    if let Some(marker) = village_marker(world) {
        let view = Rect::new(0.0, 26.0, 640.0, 360.0 - 26.0 - 15.0);
        let age = world
            .carry
            .lessons
            .now(VILLAGE)
            .map_or(world.tick, |n| n.age);
        marker.draw(view, age, &MarkerStyle::DEFAULT, d);
    }
    if let Some(line) = village_line(world) {
        BAR.draw(&line, d);
    }
}

/// The marker in the valley, drawn with the camera on.
pub fn draw_hunt_marker(world: &World, d: &mut DrawList) {
    let lessons = &world.carry.lessons;
    if world.phase != Phase::Hunt {
        return;
    }
    if let (Some(marker), Some(now)) = (lessons.marker(HUNT, world), lessons.now(HUNT)) {
        let top = crate::hud::height(world);
        let view = Rect::new(
            world.camera.x,
            world.camera.y + top,
            640.0,
            360.0 - top - 15.0,
        );
        marker.draw(view, now.age, &MarkerStyle::DEFAULT, d);
    }
}

/// The lesson's line and its cue, over the hunt; true when a line was drawn,
/// so the region's line keeps out of its way.
pub fn draw_hunt(world: &World, d: &mut DrawList) -> bool {
    if let Some(cue) = cue(world) {
        let w = buttons::shown_len(cue) as f32 * 16.0;
        let at = vec2(320.0 - w / 2.0, 52.0);
        d.round_rect(
            Rect::new(at.x - 8.0, at.y - 6.0, w + 16.0, 28.0),
            4.0,
            Color::hex(0x101810).with_alpha(200),
        )
        .tag("cue", 0);
        d.text_scaled(at, cue, 2, Color::hex(0xe8b83f))
            .tag("cue", 1);
    }
    if world.phase != Phase::Hunt {
        return false;
    }
    match hunt_line(world) {
        Some(line) => {
            BAR.draw(&line, d);
            true
        }
        None => false,
    }
}

/// The heading and the words in the plan screen before the first hunt with a
/// squad: what Oru's will do; and before the first with orders, how to give a
/// squad without one its first.
pub fn plan_note(world: &World) -> Option<(&'static str, &'static str)> {
    let first = world.plan.shown()?.rules.first();
    if teaches(world, Tool::Orders) && first == Some(&NO_ORDER) {
        return Some((
            "They wait for an order",
            "Down to When, and Right to pick what sets them off. Down to then, and Right to \
             pick what they do. One to start with: when a big one is under 50%, fight.",
        ));
    }
    if !teaches(world, Tool::Horn) || world.plan.tab != 0 {
        return None;
    }
    Some((
        "How this hunt goes",
        "Oru's squad waits on the ravine's lip. When you blow the horn (Shift), they drop \
         the boulders. Lead the raptor into the ravine and blow it as the raptor reaches \
         the rocks. Then stab it while it is stunned.",
    ))
}
