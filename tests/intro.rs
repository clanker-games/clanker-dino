//! The easy start (M8, src/intro.rs): a new game opens with one squad and the
//! hunt board, a guided first hunt teaches the lure step by step and can be
//! won by doing what it says, and the village opens up after the first hunt
//! and the first and second wins. A save from before, and `0` in the
//! village, keep everything open.

use dino::dinos::{State, Target};
use dino::intro::{self, BAR, HUNT, LESSONS};
use dino::village::StationKind;
use dino::{Carry, Event, Phase, Tuning, World, pt, rect_of, yd};
use engine::prelude::*;

mod common;

const ENTER: Input = Input {
    start: true,
    ..Input::NONE
};

fn new_game(seed: u64) -> World {
    World::new(seed, Tuning::default())
}

fn press(world: &mut World, input: Input) -> Vec<Event> {
    common::step(world, Input::NONE);
    common::step(world, input)
}

/// Walks onto the mat of the station of `kind`.
fn walk_to(world: &mut World, kind: StationKind) {
    let mat = intro::mat_of(world, kind).expect("a station").center();
    for _ in 0..60 * 30 {
        if world.player.pos.distance(mat) < 4.0 {
            return;
        }
        let input = common::toward(world, mat);
        common::step(world, input);
    }
    panic!("never reached the {kind:?}");
}

/// The step a lesson shows now, by name.
fn shown(world: &World, lessons: &[Lesson<World>]) -> Option<&'static str> {
    world.carry.lessons.now(lessons).map(|now| now.step.name)
}

fn village_shown(world: &World) -> Option<&'static str> {
    shown(world, intro::VILLAGE)
}

#[test]
fn the_lessons_are_well_formed_and_every_line_fits_its_bar() {
    engine::lessons::check_lessons(LESSONS).unwrap();
    for lesson in LESSONS {
        for step in lesson.steps {
            // With the village's skip after it, as the village shows it.
            let line = vec![step.hint(), Hint::key("0", "skip")];
            if intro::PLAN_STEPS.contains(&step.name) {
                let alone = vec![step.hint()];
                let bar = intro::PLAN_BAR;
                assert!(
                    bar.width_of(&alone) <= bar.max_glyphs,
                    "{} on the plan screen",
                    step.name
                );
            }
            assert!(
                BAR.width_of(&line) <= BAR.max_glyphs,
                "{}: {}",
                step.name,
                BAR.line(&line, Device::Keyboard)
            );
        }
    }
}

#[test]
fn a_new_game_opens_with_one_squad_the_hunt_board_and_a_lesson() {
    let mut world = new_game(1);
    common::hold(&mut world, Input::NONE, 2);
    assert!(world.carry.intro);
    assert_eq!(world.plan.fielded, 1);
    assert_eq!(world.plan.tabs(), 1);
    assert_eq!(village_shown(&world), Some("first_board"));
    let line = intro::village_line(&world).expect("a line");
    assert_eq!(
        BAR.line(&line, Device::Keyboard),
        "Walk to the hunt board and press Enter to see your squad  0 skip"
    );
    // The workbench and the longhouse are shut.
    for kind in [StationKind::Bench, StationKind::Longhouse] {
        walk_to(&mut world, kind);
        press(&mut world, ENTER);
        assert_eq!(world.phase, Phase::Village, "{kind:?} opened");
    }
}

#[test]
fn the_hunt_board_explains_the_squad_then_the_lesson_points_to_the_gate() {
    let mut world = new_game(1);
    walk_to(&mut world, StationKind::Board);
    press(&mut world, ENTER);
    assert_eq!(world.phase, Phase::Plan);
    assert!(intro::plan_note(&world).is_some());
    let mut frame = DrawList::new();
    world.draw(&mut frame);
    assert!(frame.tagged("plan_note").next().is_some());
    assert!(frame.tagged("plan_words").next().is_none());
    press(&mut world, ENTER);
    assert_eq!(world.phase, Phase::Village);
    common::step(&mut world, Input::NONE);
    assert_eq!(village_shown(&world), Some("first_gate"));
    let gate = rect_of(world.tuning.village.gate).center();
    assert_eq!(
        world.carry.lessons.marker(intro::VILLAGE, &world),
        Some(Marker::Over(gate))
    );
}

/// Plays the first hunt as its lesson says: toward the raptor, into the
/// ravine at a run, the horn when the cue says, then the spear. Returns the
/// lesson's steps in the order they were shown, and whether it was won.
fn guided(world: &mut World) -> (Vec<&'static str>, bool) {
    guided_with(world, |_| {})
}

/// [`guided`], with a look at the world before each step.
fn guided_with(world: &mut World, mut look: impl FnMut(&World)) -> (Vec<&'static str>, bool) {
    let mut seen: Vec<&'static str> = Vec::new();
    for n in 0..60 * 120 {
        look(world);
        if let Some(name) = shown(world, HUNT)
            && seen.last() != Some(&name)
        {
            seen.push(name);
        }
        let r = world.raptor().unwrap().clone();
        let me = world.player.pos;
        let ravine = intro::ravine(world).unwrap();
        let mouth = vec2(ravine.x + yd(2.0), ravine.center().y);
        let mut input = match shown(world, HUNT) {
            Some("hunt_find") => common::toward(world, r.pos),
            Some("hunt_ravine") => {
                let mut i = common::toward(world, mouth);
                i.a = r.pos.distance(me) < yd(14.0);
                i
            }
            Some("hunt_horn") => Input {
                right: true,
                a: true,
                shift: intro::cue(world) == Some("SHIFT: HORN NOW!"),
                ..Input::NONE
            },
            _ => {
                let mut i = common::toward(world, r.pos);
                i.a = true;
                if me.distance(r.pos) < yd(3.5) {
                    i = Input::NONE;
                    i.mouse_left = n % 2 == 0;
                }
                i
            }
        };
        if intro::cue(world) == Some("{b}: DODGE!") && shown(world, HUNT) != Some("hunt_spear") {
            let side = r.lunge.perpendicular();
            input.b = true;
            input.up = side.y < 0.0;
            input.down = side.y > 0.0;
        }
        input.pointer = common::pointer_at(world, r.pos);
        let events = common::step(world, input);
        if events.iter().any(|e| matches!(e, Event::HuntWon)) {
            return (seen, true);
        }
        if world.phase == Phase::Over {
            return (seen, false);
        }
    }
    (seen, false)
}

#[test]
fn the_guided_first_hunt_is_won_by_doing_what_it_says() {
    let mut won = 0;
    for seed in 1..=4 {
        let mut world = new_game(seed);
        common::set_out(&mut world);
        assert_eq!(world.squads.len(), 1, "one squad on the first hunt");
        let (seen, ok) = guided(&mut world);
        assert_eq!(
            seen,
            ["hunt_find", "hunt_ravine", "hunt_horn", "hunt_spear"],
            "seed {seed}"
        );
        if ok {
            won += 1;
            assert!(world.carry.lessons.finished(&intro::FIRST_HUNT));
        }
    }
    assert!(won >= 3, "the lesson's way won {won} of 4");
}

#[test]
fn the_horn_cue_shows_only_while_the_raptor_comes_up_on_the_rocks() {
    let mut world = new_game(1);
    common::set_out(&mut world);
    let zone = intro::boulders(&world).unwrap();
    // The lesson at the horn: the player in the ravine, the raptor behind.
    world.player.pos = pt([172.0, 66.0]);
    common::step(&mut world, Input::NONE);
    let id = world.raptor().unwrap().id;
    let d = world.dinos.iter_mut().find(|d| d.id == id).unwrap();
    d.state = State::Chase;
    d.target = Some(Target::Player);
    d.pos = vec2(zone.x - yd(30.0), zone.center().y);
    assert_eq!(shown(&world, HUNT), Some("hunt_horn"));
    assert_eq!(intro::cue(&world), None, "too far back");
    let d = world.dinos.iter_mut().find(|d| d.id == id).unwrap();
    d.pos = vec2(zone.x - yd(3.0), zone.center().y);
    assert_eq!(intro::cue(&world), Some("SHIFT: HORN NOW!"));
    let d = world.dinos.iter_mut().find(|d| d.id == id).unwrap();
    d.pos = vec2(zone.right(), zone.center().y);
    assert_eq!(intro::cue(&world), None, "too late");
}

/// Ends the hunt as lost and walks home.
fn lose_and_go_home(world: &mut World) {
    world.player.health = 0;
    world.player.down = true;
    for _ in 0..60 * 30 {
        common::step(world, Input::NONE);
        if world.phase == Phase::Over {
            break;
        }
    }
    press(world, ENTER);
    assert_eq!(world.phase, Phase::Village);
}

#[test]
fn after_the_first_hunt_the_workbench_opens_and_the_lesson_comes_again() {
    let mut world = new_game(2);
    common::set_out(&mut world);
    lose_and_go_home(&mut world);
    common::step(&mut world, Input::NONE);
    assert_eq!(world.plan.fielded, 1, "still one squad before a win");
    assert_eq!(world.plan.tabs(), 2, "Craft opens");
    assert_eq!(village_shown(&world), Some("first_bench"));
    walk_to(&mut world, StationKind::Bench);
    press(&mut world, ENTER);
    assert_eq!(world.phase, Phase::Plan);
    assert!(world.plan.on_craft());
    // Back out without making anything: the lesson asks for a spear.
    press(&mut world, ENTER);
    common::step(&mut world, Input::NONE);
    assert_eq!(village_shown(&world), Some("first_craft"));
    // The plan screen shows it over its keys, and a spear made ends it.
    press(&mut world, ENTER);
    assert!(world.plan.on_craft());
    assert!(intro::plan_line(&world).is_some());
    let spears = world.carry.stock.spears;
    press(&mut world, Input::NONE);
    world.plan.row = 1;
    press(
        &mut world,
        Input {
            a: true,
            ..Input::NONE
        },
    );
    assert_eq!(world.carry.stock.spears, spears + 1, "a spear made");
    assert!(intro::plan_line(&world).is_none());
    press(&mut world, ENTER);
    common::step(&mut world, Input::NONE);
    assert_eq!(village_shown(&world), None);
    walk_to(&mut world, StationKind::Longhouse);
    press(&mut world, ENTER);
    assert_eq!(world.phase, Phase::Village, "the longhouse waits for a win");
    // The next hunt teaches the lure again from its start.
    common::set_out(&mut world);
    common::step(&mut world, Input::NONE);
    assert_eq!(shown(&world, HUNT), Some("hunt_find"));
}

#[test]
fn wins_bring_a_second_squad_and_the_longhouse_then_a_third() {
    let mut world = new_game(3);
    world.carry.hunts = 1;
    world.carry.won = 1;
    common::set_out(&mut world);
    lose_and_go_home(&mut world);
    common::step(&mut world, Input::NONE);
    assert_eq!(world.plan.fielded, 2);
    assert_eq!(world.plan.tabs(), 4);
    assert_eq!(village_shown(&world), Some("first_bench"));
    world.carry.seen |= intro::SEEN_BENCH | intro::SEEN_CRAFT;
    common::step(&mut world, Input::NONE);
    assert_eq!(village_shown(&world), Some("second_squad"));
    walk_to(&mut world, StationKind::Board);
    press(&mut world, ENTER);
    press(&mut world, ENTER);
    common::step(&mut world, Input::NONE);
    assert_eq!(village_shown(&world), Some("first_longhouse"));
    walk_to(&mut world, StationKind::Longhouse);
    press(&mut world, ENTER);
    assert!(world.plan.on_village());
    press(&mut world, ENTER);
    common::step(&mut world, Input::NONE);
    assert_eq!(village_shown(&world), None);
    world.carry.won = 2;
    common::set_out(&mut world);
    lose_and_go_home(&mut world);
    assert_eq!(world.plan.fielded, world.tuning.squads.fielded);
    common::step(&mut world, Input::NONE);
    assert_eq!(village_shown(&world), Some("third_squad"));
}

#[test]
fn zero_in_the_village_skips_the_lessons_and_opens_everything() {
    let mut world = new_game(1);
    common::step(&mut world, Input::NONE);
    let events = press(
        &mut world,
        Input {
            digit_0: true,
            ..Input::NONE
        },
    );
    assert!(events.iter().any(|e| matches!(e, Event::LessonsSkipped)));
    assert!(!world.carry.intro);
    assert_eq!(world.plan.fielded, world.tuning.squads.fielded);
    assert_eq!(world.plan.tabs(), world.tuning.squads.fielded + 2);
    assert!(intro::village_line(&world).is_none());
    common::set_out(&mut world);
    assert_eq!(world.squads.len(), world.tuning.squads.fielded);
    assert!(intro::hunt_line(&world).is_none());
}

#[test]
fn a_save_from_before_the_lessons_keeps_everything_open() {
    // A save written before the lessons: the carry has no intro, lessons or
    // seen.
    let tuning = Tuning::default();
    let carry = Carry::new_game(&tuning);
    let kept = dino::Kept {
        carry,
        plan: dino::plan::Plan::new(&tuning).squads,
    };
    let json = Save::of(&kept).json().to_string();
    let old = json
        .replace("\"intro\":true,", "")
        .replace("\"lessons\":{\"taken\":[]},", "")
        .replace(",\"seen\":0", "");
    assert!(!old.contains("intro") && !old.contains("lessons") && !old.contains("seen"));
    let file = format!("{{\"save\":1,\"game\":\"{}\",\"data\":{old}}}", World::NAME);
    let save = read_save::<World>(&file).expect("a save file");
    let mut world = World::load(1, tuning, &save).expect("it loads");
    common::step(&mut world, Input::NONE);
    assert!(!world.carry.intro);
    assert_eq!(world.plan.tabs(), world.tuning.squads.fielded + 2);
    assert!(intro::village_line(&world).is_none());
}

/// A new game's carry with `wins`, the first `found` regions reached and
/// every lesson before the later ones taken.
fn later(wins: u32, found: usize) -> Carry {
    let tuning = Tuning::default();
    let mut carry = Carry::new_game(&tuning);
    carry.hunts = wins;
    carry.won = wins;
    for n in 0..found {
        carry.region_mut(n).found = true;
    }
    for n in 0..found.saturating_sub(1) {
        carry.region_mut(n).done = true;
    }
    carry.seen = intro::SEEN_BOARD
        | intro::SEEN_BENCH
        | intro::SEEN_CRAFT
        | intro::SEEN_HOUSE
        | intro::SEEN_TWO
        | intro::SEEN_THREE;
    carry
}

#[test]
fn new_ground_is_taught_on_the_longhouse_home_tab() {
    let mut carry = later(1, 1);
    carry.region = 0;
    let mut world = World::begin(4, Tuning::default(), carry, None, "village");
    common::step(&mut world, Input::NONE);
    assert_eq!(village_shown(&world), None, "one region found: nothing");
    world.carry.region_mut(1).found = true;
    common::step(&mut world, Input::NONE);
    assert_eq!(village_shown(&world), Some("set_out"));
    walk_to(&mut world, StationKind::Longhouse);
    press(&mut world, ENTER);
    assert!(world.plan.on_village());
    assert!(intro::plan_line(&world).is_some(), "the Home tab shows it");
    world.plan.row = world.plan.region_row();
    press(
        &mut world,
        Input {
            right: true,
            ..Input::NONE
        },
    );
    assert_eq!(world.carry.region, 1, "set out for the new ground");
    assert!(intro::plan_line(&world).is_none());
    press(&mut world, ENTER);
    common::step(&mut world, Input::NONE);
    assert_eq!(village_shown(&world), None);
}

#[test]
fn the_deadfall_is_taught_once_a_hunt_after_the_first_win_has_it() {
    let carry = later(1, 1);
    let mut world = World::begin(5, Tuning::default(), carry, None, "hunt");
    common::step(&mut world, Input::NONE);
    assert_eq!(shown(&world, HUNT), Some("trap_log"));
    assert!(intro::hunt_line(&world).is_some());
    // Sprung, it is done and does not come back.
    let (i, _) = common::trap(&world, "deadfall");
    world.traps[i].stage = dino::traps::Stage::Heaving { left: 5, squad: 1 };
    common::step(&mut world, Input::NONE);
    assert_eq!(shown(&world, HUNT), None);
    assert!(world.carry.lessons.finished(&LESSONS[6]));
    // Before a win, the first hunt's lesson is shown instead.
    let mut first = World::begin(5, Tuning::default(), later(0, 1), None, "hunt");
    common::step(&mut first, Input::NONE);
    assert_eq!(shown(&first, HUNT), Some("hunt_find"));
}

#[test]
fn the_pit_is_taught_on_ground_that_has_one() {
    let mut carry = later(1, 2);
    carry.region = 1;
    carry.lessons.skip("log_trap");
    let mut world = World::begin(6, Tuning::default(), carry, None, "hunt");
    common::step(&mut world, Input::NONE);
    assert_eq!(shown(&world, HUNT), Some("trap_pit"));
    let (i, _) = common::trap(&world, "pit");
    world.traps[i].stage = dino::traps::Stage::Heaving { left: 5, squad: 0 };
    common::step(&mut world, Input::NONE);
    assert_eq!(shown(&world, HUNT), None);
}

/// Pictures of the easy start for a person to look at, written to
/// `out/ux/after/`. Ignored by `cargo test`; run with
/// `cargo test --test intro -- --ignored`.
#[test]
#[ignore]
fn shots() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("out/ux/after");
    std::fs::create_dir_all(&dir).expect("out/ux/after");
    let shot = |world: &World, name: &str| {
        render(world, Overlay::Off)
            .to_image()
            .write_png(dir.join(format!("{name}.png")), 2)
            .expect("a png");
    };
    let mut world = new_game(1);
    common::hold(&mut world, Input::NONE, 20);
    shot(&world, "village");
    walk_to(&mut world, StationKind::Board);
    press(&mut world, ENTER);
    shot(&world, "plan");
    press(&mut world, ENTER);
    common::hold(&mut world, Input::NONE, 20);
    shot(&world, "village_gate");
    common::set_out(&mut world);
    common::hold(&mut world, Input::NONE, 30);
    shot(&world, "hunt");
    // The guided hunt, a picture at each new step and at the horn's cue.
    let mut last = None;
    let mut cued = false;
    guided_with(&mut world, |world| {
        let now = shown(world, HUNT);
        if now != last {
            if let Some(name) = now {
                shot(world, &format!("hunt_{name}"));
            }
            last = now;
        }
        if !cued && intro::cue(world) == Some("SHIFT: HORN NOW!") {
            cued = true;
            shot(world, "hunt_cue");
        }
    });
    common::hold(&mut world, Input::NONE, 2);
    shot(&world, "hunt_over");
    press(&mut world, ENTER);
    common::hold(&mut world, Input::NONE, 20);
    shot(&world, "home");
}

/// Pictures of the later lessons, written to `out/ux/after/`. Ignored by
/// `cargo test`; run with `cargo test --test intro -- --ignored later_shots`.
#[test]
#[ignore]
fn later_shots() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("out/ux/after");
    std::fs::create_dir_all(&dir).expect("out/ux/after");
    let shot = |world: &World, name: &str| {
        render(world, Overlay::Off)
            .to_image()
            .write_png(dir.join(format!("{name}.png")), 2)
            .expect("a png");
    };
    // The Craft tab after the first hunt.
    let mut carry = later(0, 1);
    carry.hunts = 1;
    carry.seen &= !intro::SEEN_CRAFT;
    let mut world = World::begin(4, Tuning::default(), carry, None, "village");
    common::hold(&mut world, Input::NONE, 20);
    shot(&world, "lesson_craft_village");
    walk_to(&mut world, StationKind::Bench);
    press(&mut world, ENTER);
    common::hold(&mut world, Input::NONE, 5);
    shot(&world, "lesson_craft");
    // The Home tab with new ground found.
    let mut carry = later(1, 2);
    carry.region = 0;
    let mut world = World::begin(4, Tuning::default(), carry, None, "village");
    common::step(&mut world, Input::NONE);
    walk_to(&mut world, StationKind::Longhouse);
    press(&mut world, ENTER);
    world.plan.row = world.plan.region_row();
    common::hold(&mut world, Input::NONE, 5);
    shot(&world, "lesson_set_out");
    // The deadfall, with the player near it.
    let mut world = World::begin(5, Tuning::default(), later(1, 1), None, "hunt");
    let (_, log) = common::trap(&world, "deadfall");
    world.player.pos = dino::pt(log.at) + vec2(yd(14.0), yd(10.0));
    common::hold(&mut world, Input::NONE, 30);
    shot(&world, "lesson_log");
    // The pit on Fern flats.
    let mut carry = later(1, 2);
    carry.region = 1;
    carry.lessons.skip("log_trap");
    let mut world = World::begin(6, Tuning::default(), carry, None, "hunt");
    let (_, pit) = common::trap(&world, "pit");
    world.player.pos = dino::rect_of(pit.zone).center() + vec2(yd(16.0), yd(6.0));
    common::hold(&mut world, Input::NONE, 30);
    shot(&world, "lesson_pit");
}
