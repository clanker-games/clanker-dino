//! The easy start (M8, the overnight UX pass): a new game opens small and
//! grows as the player learns it. One squad, Oru's, and one trap, the ravine's
//! boulders, for the first hunt, guided a step at a time by the engine's
//! lessons (A150) on the shared hint bar (A149). The workbench and the plan
//! screen's Craft tab open after the first hunt; the longhouse, its Home tab
//! and Teska's squad after the first win; Bram's after the second. After
//! that the village fields every squad it has, as before.
//!
//! A save from before keeps `intro` off, so nothing is held back from it, and
//! `0` in the village skips the lessons and opens everything at once.

use engine::prelude::*;

use crate::dinos::{State, Target};
use crate::village::StationKind;
use crate::{Phase, World, rect_of, yd};

type Step = LessonStep<World>;

/// What the player has opened in the village, as bits of `Carry::seen`.
pub const SEEN_BOARD: u32 = 1;
pub const SEEN_BENCH: u32 = 2;
pub const SEEN_HOUSE: u32 = 4;
/// The hunt board opened with two squads fielded, and with three.
pub const SEEN_TWO: u32 = 8;
pub const SEEN_THREE: u32 = 16;
/// Something was made at the workbench's Craft tab.
pub const SEEN_CRAFT: u32 = 32;
/// The longhouse's "Set out to" was changed.
pub const SEEN_SET_OUT: u32 = 64;

fn intro(w: &World) -> bool {
    w.carry.intro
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
                State::Chase | State::Telegraph | State::Lunge | State::Recover | State::Alert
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

/// The first day in the village: the hunt board, then out of the gate.
const FIRST_STEPS: Lesson<World> = Lesson::new(
    "first_steps",
    |w| intro(w) && w.carry.hunts == 0,
    &[
        Step::new(
            "first_board",
            "Walk to the hunt board and press {start} to see your squad",
            |w| seen(w, SEEN_BOARD) || w.carry.hunts > 0,
        )
        .marker(|w| around(w, StationKind::Board)),
        Step::new("first_gate", "Walk out of the east gate to hunt", |w| {
            w.carry.hunts > 0
        })
        .marker(|w| Some(Marker::Over(rect_of(w.tuning.village.gate).center()))),
    ],
);

/// The first hunt, the M1 lure: find the raptor, lead it into the ravine,
/// horn as it reaches the rocks, and spear it while it is stunned. Played
/// again each hunt until one is won.
pub const FIRST_HUNT: Lesson<World> = Lesson::new(
    "first_hunt",
    |w| intro(w) && w.carry.won == 0 && w.carry.region == 0 && in_hunt(w),
    &[
        Step::new(
            "hunt_find",
            "Walk toward the raptor until it comes for you",
            |w| in_hunt(w) && hunted(w),
        )
        .marker(raptor_at),
        Step::new(
            "hunt_ravine",
            "hold to run into the ravine. It follows",
            in_ravine,
        )
        .key(buttons::A)
        .marker(|w| ravine(w).map(|r| Marker::Over(vec2(r.x + yd(2.0), r.center().y)))),
        Step::new(
            "hunt_horn",
            "Keep running. Shift: the horn, as it reaches the rocks",
            horned,
        )
        .marker(|w| boulders(w).map(Marker::Around)),
        Step::new(
            "hunt_spear",
            "It is stunned: click to stab it, right click to throw",
            |w| in_hunt(w) && w.quarry_down(),
        )
        .marker(raptor_at),
    ],
);

/// Home after the first hunt: spears break, the workbench makes more. The
/// second step is done on the plan screen's Craft tab, which shows it.
const AFTER_HUNT: Lesson<World> = Lesson::new(
    "after_hunt",
    |w| intro(w) && w.carry.hunts > 0 && in_village(w),
    &[
        Step::new(
            "first_bench",
            "The workbench is open: walk there to make spears and nets",
            |w| seen(w, SEEN_BENCH),
        )
        .marker(|w| around(w, StationKind::Bench)),
        Step::new(
            "first_craft",
            "Craft tab: pick Spear and press {a} to make one",
            |w| seen(w, SEEN_CRAFT),
        )
        .marker(|w| around(w, StationKind::Bench)),
    ],
);

/// Home after the first win: a second squad and the longhouse.
const AFTER_WIN: Lesson<World> = Lesson::new(
    "after_win",
    |w| intro(w) && w.carry.won > 0 && in_village(w),
    &[
        Step::new(
            "second_squad",
            "A second squad joins. See its rules at the hunt board",
            |w| seen(w, SEEN_TWO),
        )
        .marker(|w| around(w, StationKind::Board)),
        Step::new(
            "first_longhouse",
            "The longhouse is open: upgrades, gear and the way on",
            |w| seen(w, SEEN_HOUSE),
        )
        .marker(|w| around(w, StationKind::Longhouse)),
    ],
);

/// Home after the second win: the third squad.
const AFTER_TWO: Lesson<World> = Lesson::new(
    "after_two",
    |w| intro(w) && w.carry.won > 1 && in_village(w),
    &[Step::new(
        "third_squad",
        "A third squad joins. See its rules at the hunt board",
        |w| seen(w, SEEN_THREE),
    )
    .marker(|w| around(w, StationKind::Board))],
);

/// Home with new ground found: the longhouse sets out for it, or back. Done
/// on the plan screen's Home tab, which shows it.
const NEW_GROUND: Lesson<World> = Lesson::new(
    "new_ground",
    |w| intro(w) && w.carry.regions.iter().filter(|r| r.found).count() > 1 && in_village(w),
    &[Step::new(
        "set_out",
        "New ground: the longhouse's Set out to picks it",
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

/// A hunt with the deadfall after the first win: Teska's three lever it.
const LOG_TRAP: Lesson<World> = Lesson::new(
    "log_trap",
    |w| {
        intro(w)
            && w.carry.won > 0
            && w.phase == Phase::Hunt
            && trap_of(w, crate::traps::Kind::Log).is_some()
    },
    &[Step::new(
        "trap_log",
        "Teska's three drop the log when it's near. Lead it under",
        |w| sprung(w, crate::traps::Kind::Log) || w.quarry_down(),
    )
    .marker(|w| trap_zone(w, crate::traps::Kind::Log))],
);

/// A hunt with a covered pit: no squad springs it, a big dinosaur falls in.
const PIT_TRAP: Lesson<World> = Lesson::new(
    "pit_trap",
    |w| {
        intro(w)
            && w.carry.won > 0
            && w.phase == Phase::Hunt
            && trap_of(w, crate::traps::Kind::Pit).is_some()
    },
    &[Step::new(
        "trap_pit",
        "Lead a big one over the covered pit: it falls in",
        |w| sprung(w, crate::traps::Kind::Pit) || w.quarry_down(),
    )
    .marker(|w| trap_zone(w, crate::traps::Kind::Pit))],
);

/// Every lesson, in the order they are shown.
pub const LESSONS: &[Lesson<World>] = &[
    FIRST_STEPS,
    FIRST_HUNT,
    AFTER_HUNT,
    AFTER_WIN,
    AFTER_TWO,
    NEW_GROUND,
    LOG_TRAP,
    PIT_TRAP,
];
/// The lessons the village shows, and the hunt.
pub const VILLAGE: &[Lesson<World>] = &[FIRST_STEPS, AFTER_HUNT, AFTER_WIN, AFTER_TWO, NEW_GROUND];
pub const HUNT: &[Lesson<World>] = &[FIRST_HUNT, LOG_TRAP, PIT_TRAP];
/// The village's steps done on the plan screen, which shows them over its
/// own keys.
pub const PLAN_STEPS: &[&str] = &["first_craft", "set_out"];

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

/// The squads the village may field while the player learns: one until the
/// first win, two until the second, then no limit.
pub fn squad_cap(carry: &crate::Carry) -> Option<usize> {
    (carry.intro && carry.won < 2).then_some(1 + carry.won as usize)
}

/// The plan screen's tabs after the squads': none on the first day, Craft
/// after a hunt, Home after a win.
pub fn extra_tabs(carry: &crate::Carry) -> usize {
    if !carry.intro || carry.won > 0 {
        2
    } else if carry.hunts > 0 {
        1
    } else {
        0
    }
}

/// Whether a station is open, and if not, when it opens.
pub fn station_open(carry: &crate::Carry, kind: StationKind) -> Result<(), &'static str> {
    match kind {
        StationKind::Bench if carry.intro && carry.hunts == 0 => Err("after your first hunt"),
        StationKind::Longhouse if carry.intro && carry.won == 0 => Err("after your first win"),
        _ => Ok(()),
    }
}

/// A station of `kind` was opened, with `fielded` squads on the plan.
pub fn opened(world: &mut World, kind: StationKind) {
    let bit = match kind {
        StationKind::Board => match world.plan.fielded {
            0 | 1 => SEEN_BOARD,
            2 => SEEN_BOARD | SEEN_TWO,
            _ => SEEN_BOARD | SEEN_TWO | SEEN_THREE,
        },
        StationKind::Bench => SEEN_BENCH,
        StationKind::Longhouse => SEEN_HOUSE,
    };
    world.carry.seen |= bit;
}

/// Skips every lesson and opens everything: `0` in the village.
pub fn skip(world: &mut World) {
    world.carry.intro = false;
    for lesson in LESSONS {
        world.carry.lessons.skip(lesson.name);
    }
    world.plan.fielded = crate::village::fielded(&world.carry, &world.tuning);
    world.plan.open = extra_tabs(&world.carry);
    crate::village::fill(&mut world.carry, &world.tuning);
}

/// A new hunt while the first is not won: its lesson from the start.
pub fn new_hunt(carry: &mut crate::Carry) {
    if carry.intro && carry.won == 0 && carry.hunts > 0 {
        carry.lessons.replay(FIRST_HUNT.name);
    }
}

/// The lessons step, after the world has moved.
pub fn step(world: &mut World) {
    Lessons::step_in(world, LESSONS, |w| &mut w.carry.lessons);
}

/// The bar the lessons are shown on: the screen's bottom line.
pub const BAR: HintBar = HintBar {
    text_at: Vec2 { x: 6.0, y: 349.0 },
    band_color: Color::hex(0x101810),
    ..HintBar::new(Rect::new(0.0, 345.0, 640.0, 15.0))
};

/// The village's lesson line, with the way to skip them while they run.
pub fn village_line(world: &World) -> Option<Vec<Hint>> {
    let mut line = world.carry.lessons.line(VILLAGE)?;
    if world.carry.intro {
        line.push(Hint::key("0", "skip"));
    }
    Some(BAR.fit(line))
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
    if r.state == State::Telegraph && r.target == Some(Target::Player) {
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
    let lessons = &world.carry.lessons;
    if let (Some(marker), Some(now)) = (lessons.marker(VILLAGE, world), lessons.now(VILLAGE)) {
        let view = Rect::new(0.0, 26.0, 640.0, 360.0 - 26.0 - 15.0);
        marker.draw(view, now.age, &MarkerStyle::DEFAULT, d);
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

/// The words in the plan screen while the first hunt is ahead: what Oru's
/// squad will do.
pub fn plan_note(world: &World) -> Option<&'static str> {
    if !world.carry.intro || world.carry.won > 0 || world.plan.tab != 0 {
        return None;
    }
    Some(
        "Oru's squad waits on the ravine's lip. Their first rule: when you blow the horn, \
         they drop the boulders. Lead the raptor into the ravine, and blow the horn \
         (Shift) as it reaches the rocks. Then spear it while it is stunned.",
    )
}

/// Tuning for the easy start.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IntroTuning {
    /// Yards short of the boulders' zone where the cue says to blow the horn.
    pub horn_lead: f32,
}

impl Default for IntroTuning {
    fn default() -> Self {
        IntroTuning { horn_lead: 8.0 }
    }
}
