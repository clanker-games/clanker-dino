//! The arrival card (hud.rs): a hunt opens with the region's name and what it
//! is for, large near the top, for a few seconds, then it fades and goes.

use dino::{Phase, World, hud, steps};
use engine::prelude::*;

mod common;

/// A hunt in the last region, with the lessons done, as a later game has it.
fn basin() -> World {
    let tuning = dino::Tuning::default();
    let mut carry = dino::Carry::new(&tuning);
    carry.intro = false;
    let last = tuning.regions.len() - 1;
    for n in 0..=last {
        carry.region_mut(n).found = true;
    }
    for n in 0..last {
        carry.region_mut(n).done = true;
    }
    carry.region = last;
    let mut world = World::begin(1, tuning.clone(), carry, None, "village");
    world.tuning.enter(last);
    world.start_hunt(&mut Vec::new());
    world
}

fn card(world: &World) -> Vec<String> {
    let mut d = DrawList::new();
    world.draw(&mut d);
    d.tagged("arrival")
        .filter_map(|c| match &c.op {
            Op::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_hunt_opens_with_the_region_and_its_goal() {
    let world = basin();
    assert_eq!(world.phase, Phase::Hunt);
    let words = card(&world);
    assert_eq!(
        words,
        vec!["OLD BASIN".to_string(), "Kill the tyrant".into()]
    );
}

#[test]
fn the_card_goes_after_a_few_seconds_and_hides_in_the_pause() {
    let mut world = basin();
    common::hold(&mut world, Input::NONE, steps(hud::ARRIVAL) - 1);
    assert!(!card(&world).is_empty(), "still up just before the end");
    common::step(
        &mut world,
        Input {
            start: true,
            ..Input::NONE
        },
    );
    assert!(world.paused);
    assert!(card(&world).is_empty(), "the pause has the screen");
    common::step(&mut world, Input::NONE);
    common::step(
        &mut world,
        Input {
            start: true,
            ..Input::NONE
        },
    );
    common::hold(&mut world, Input::NONE, 2);
    assert!(card(&world).is_empty(), "gone once its time is up");
}

#[test]
fn a_done_region_says_which_dinosaur_the_hunt_is_for() {
    let tuning = dino::Tuning::default();
    let mut carry = dino::Carry::new(&tuning);
    carry.intro = false;
    carry.region_mut(0).found = true;
    carry.region_mut(0).done = true;
    let mut world = World::begin(1, tuning, carry, None, "village");
    world.start_hunt(&mut Vec::new());
    let words = card(&world);
    assert_eq!(words[0], "THE RAVINE");
    assert_eq!(words[1], format!("Hunt a {}", world.quarry().name()));
}

#[test]
#[ignore]
fn arrival_shot() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("out/ux/after");
    std::fs::create_dir_all(&dir).expect("out/ux/after");
    let mut world = basin();
    common::hold(&mut world, Input::NONE, 30);
    render(&world, Overlay::Off)
        .to_image()
        .write_png(dir.join("arrival.png"), 2)
        .expect("a png");
}

#[test]
fn a_cue_to_dodge_takes_the_spot_from_the_card() {
    let mut world = basin();
    let t = world
        .dinos
        .iter()
        .position(|d| d.species == dino::dinos::Species::Tyrant)
        .expect("a tyrant");
    world.player.pos = world.dinos[t].pos - vec2(dino::yd(8.0), 0.0);
    world.dinos[t].state = dino::dinos::State::Telegraph;
    world.dinos[t].target = Some(dino::dinos::Target::Player);
    world.dinos[t].timer = 30;
    assert!(dino::intro::cue(&world).is_some());
    assert!(card(&world).is_empty());
}
