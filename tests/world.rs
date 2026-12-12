//! The game as a whole: its assets folder is its asset list, the same input
//! plays the same game, a snapshot restores it, random input never breaks a
//! rule, and every scenario starts and draws.

use std::path::Path;

use dino::scenarios::NAMES;
use dino::{Phase, Tuning, World};
use engine::assets::check_folder;
use engine::prelude::*;

mod common;

#[test]
fn the_assets_folder_is_the_asset_list_and_it_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    if let Err(problems) = check_folder(&folder, World::ASSETS) {
        panic!("assets:\n{problems}");
    }
}

#[test]
fn the_game_opens_on_the_plan_screen_and_enter_starts_the_hunt() {
    let mut world = World::new(1, Tuning::default());
    assert_eq!(world.phase, Phase::Plan);
    let events = common::step(
        &mut world,
        Input {
            start: true,
            ..Input::NONE
        },
    );
    assert_eq!(world.phase, Phase::Hunt);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, dino::Event::HuntStarted { hunt: 1 }))
    );
    assert_eq!(world.squads.len(), world.tuning.squads.roster.len());
    assert_eq!(world.dinos.len() as u32, world.tuning.hunt.herd + 1);
}

#[test]
fn every_scenario_starts_steps_and_draws() {
    for name in NAMES {
        let mut world = common::world(name);
        common::hold(&mut world, Input::NONE, 120);
        let frame = render(&world, Overlay::Off);
        assert_eq!(frame.width(), 640, "{name}");
    }
}

fn run(script: &str, start: &str) -> Run<World> {
    let script = Script::parse_inline(script).expect("a valid inline script");
    let tuning = Tuning {
        start: start.to_string(),
        ..Tuning::default()
    };
    Run::<World>::new(3, tuning, script)
}

#[test]
fn the_same_input_plays_the_same_game_and_a_snapshot_restores_it() {
    let run = run(
        "wait:20 down:10 right:6 start right+a:120 mouse_left@500,100:2 wait:30 shift:2 mouse_right@400,200:2 b:5 wait:200 left+up:200",
        "plan",
    );
    assert_eq!(check_per_step(&run), Ok(()));
    assert!(check_determinism(&run).is_ok());
    assert!(check_restore(&run).is_ok());
}

fn fuzz_from(start: &str, seed: u64) {
    let batch = Batch::<World> {
        seed,
        runs: 10,
        frames: 1800,
        moves: false,
        start: BatchStart::Seed {
            tuning: Tuning {
                start: start.to_string(),
                ..Tuning::default()
            },
        },
    };
    let outcome = fuzz(&batch);
    if let Some(failure) = &outcome.failure {
        panic!("{start}, run {}: {}", failure.run, failure.failure);
    }
}

/// The per-step check holds that no lunge comes without its telegraph, and
/// that every spear is still somewhere.
#[test]
fn random_input_never_breaks_a_rule() {
    fuzz_from("plan", 7);
    fuzz_from("hunt", 11);
    fuzz_from("duel", 13);
    fuzz_from("ravine", 17);
    fuzz_from("gap", 19);
}
