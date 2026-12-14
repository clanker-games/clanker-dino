//! The clubtail's swing (intro.rs `swing_cue`): its tail hits all round, so
//! it is not dodged on the spot. While the ridge's objective is ahead, a swing
//! set up at the player in its reach says to run, big in the middle.

use dino::dinos::{Species, State, Target};
use dino::{World, intro, yd};
use engine::prelude::*;

mod common;

/// A hunt on Ash ridge, the regions before it done.
fn ridge() -> World {
    region_of(Species::Clubtail)
}

/// A hunt in the region whose quarry is `quarry`, the regions before it done.
fn region_of(quarry: Species) -> World {
    let tuning = dino::Tuning::default();
    let mut carry = dino::Carry::new(&tuning);
    carry.intro = false;
    let ridge = tuning
        .regions
        .iter()
        .position(|r| r.quarry == quarry)
        .expect("a region for it");
    for n in 0..=ridge {
        carry.region_mut(n).found = true;
    }
    for n in 0..ridge {
        carry.region_mut(n).done = true;
    }
    carry.region = ridge;
    let mut world = World::begin(1, tuning, carry, None, "village");
    world.tuning.enter(ridge);
    world.start_hunt(&mut Vec::new());
    world
}

/// The clubtail set to swing at the player, `yards` off.
fn swinging(world: &mut World, yards: f32) -> usize {
    set_at(world, Species::Clubtail, yards)
}

/// A dinosaur of `species` set to move at the player, `yards` off.
fn set_at(world: &mut World, species: Species, yards: f32) -> usize {
    let c = world
        .dinos
        .iter()
        .position(|d| d.species == species)
        .expect("one of them");
    world.player.pos = world.dinos[c].pos - vec2(yd(yards), 0.0);
    world.dinos[c].state = State::Telegraph;
    world.dinos[c].target = Some(Target::Player);
    world.dinos[c].timer = 30;
    c
}

#[test]
fn a_swing_at_the_player_says_to_run() {
    let mut world = ridge();
    assert_eq!(intro::cue(&world), None);
    swinging(&mut world, 3.0);
    assert_eq!(intro::cue(&world), Some("RUN CLEAR OF ITS TAIL!"));
}

#[test]
fn not_out_of_reach_not_at_someone_else_and_not_once_the_ridge_is_done() {
    let mut world = ridge();
    swinging(&mut world, 20.0);
    assert_eq!(intro::cue(&world), None, "well out of reach");
    let mut world = ridge();
    let c = swinging(&mut world, 3.0);
    world.dinos[c].target = None;
    assert_eq!(intro::cue(&world), None, "set at nobody");
    let mut world = ridge();
    swinging(&mut world, 3.0);
    let here = world.carry.region;
    world.carry.region_mut(here).done = true;
    assert_eq!(intro::cue(&world), None, "learned by now");
}

#[test]
fn a_hornface_charge_at_the_player_says_to_dodge() {
    let mut world = region_of(Species::Hornface);
    let h = set_at(&mut world, Species::Hornface, 12.0);
    world.dinos[h].lunge = vec2(1.0, 0.0);
    assert_eq!(intro::cue(&world), Some("{b}: DODGE ITS CHARGE!"));
    let mut world = region_of(Species::Hornface);
    set_at(&mut world, Species::Hornface, 40.0);
    assert_eq!(intro::cue(&world), None, "too far off to reach");
}

#[test]
fn a_raptor_lunge_after_the_first_hunt_has_no_cue() {
    let mut world = region_of(Species::Clubtail);
    if !world.dinos.iter().any(|d| d.species == Species::Raptor) {
        return;
    }
    set_at(&mut world, Species::Raptor, 4.0);
    assert_eq!(intro::cue(&world), None);
}

#[test]
#[ignore]
fn swing_shot() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("out/ux/after");
    std::fs::create_dir_all(&dir).expect("out/ux/after");
    let mut world = ridge();
    common::hold(&mut world, Input::NONE, 240);
    swinging(&mut world, 3.5);
    let mut events = Vec::new();
    world.step(&Input::NONE, &mut events);
    render(&world, Overlay::Off)
        .to_image()
        .write_png(dir.join("swing_cue.png"), 2)
        .expect("a png");
}
