//! Once a region's objective is done, the hunt board can send a hunt there
//! after any of the dinosaurs it holds, not only its quarry: the hunt is won
//! when one of those is down.

use dino::dinos::{self, Species};
use dino::{Carry, Phase, Tuning, World};
use engine::prelude::*;

mod common;

const RIGHT: Input = Input {
    right: true,
    ..Input::NONE
};

fn press(world: &mut World, input: Input) {
    common::step(world, Input::NONE);
    common::step(world, input);
}

/// The longhouse's tab, on its "Hunt for" row.
fn on_hunt_row(world: &mut World) {
    world.phase = Phase::Plan;
    world.plan.tab = world.plan.fielded + 1;
    world.plan.row = world.plan.hunt_row();
}

#[test]
fn each_region_offers_its_own_dinosaurs() {
    let t = Tuning::default();
    use Species::*;
    assert_eq!(t.prey(0), vec![Raptor, Duckbill]);
    assert_eq!(t.prey(1), vec![Hornface, Raptor, Duckbill]);
    assert_eq!(t.prey(2), vec![Clubtail, Raptor, Snapper, Duckbill]);
    assert_eq!(t.prey(3), vec![Tyrant, Longneck, Duckbill]);
}

#[test]
fn before_the_objective_the_hunt_is_after_the_quarry() {
    let tuning = Tuning::default();
    let carry = Carry::new(&tuning);
    let mut world = World::begin(1, tuning, carry, None, "village");
    world.carry.loadout.spears = 0;
    on_hunt_row(&mut world);
    press(&mut world, RIGHT);
    assert_eq!(world.carry.regions.first().and_then(|c| c.hunt_for), None);
    assert_eq!(world.quarry(), Species::Raptor);
}

#[test]
fn after_the_objective_the_board_picks_and_a_duckbill_wins() {
    let tuning = Tuning::default();
    let mut carry = Carry::new(&tuning);
    carry.region_mut(0).done = true;
    let mut world = World::begin(1, tuning.clone(), carry, None, "village");
    on_hunt_row(&mut world);
    press(&mut world, RIGHT);
    assert_eq!(world.carry.regions[0].hunt_for, Some(Species::Duckbill));
    assert_eq!(world.quarry(), Species::Duckbill);
    press(&mut world, RIGHT);
    assert_eq!(world.quarry(), Species::Raptor, "round to the start");
    press(&mut world, RIGHT);

    // The hunt: the raptor's death wins nothing now; a duckbill's does.
    let carry = world.carry.clone();
    let mut world = World::begin(2, tuning, carry, None, "hunt");
    assert_eq!(world.quarry(), Species::Duckbill);
    let raptor = world
        .dinos
        .iter()
        .position(|d| d.species == Species::Raptor)
        .expect("a raptor");
    kill(&mut world, raptor);
    common::hold(&mut world, Input::NONE, 2);
    assert_eq!(world.phase, Phase::Hunt, "the raptor is not the quarry");
    let duck = world
        .dinos
        .iter()
        .position(|d| d.species == Species::Duckbill)
        .expect("a duckbill");
    kill(&mut world, duck);
    common::hold(&mut world, Input::NONE, 2);
    assert_eq!(world.phase, Phase::Won);
}

#[test]
fn an_old_save_has_no_pick() {
    let tuning = Tuning::default();
    let mut carry = Carry::new(&tuning);
    carry.region_mut(0).done = true;
    let kept = dino::Kept {
        carry,
        plan: dino::plan::Plan::new(&tuning).squads,
    };
    let json = Save::of(&kept).json().to_string();
    let old = json.replace(",\"hunt_for\":null", "");
    assert!(!old.contains("hunt_for"));
    let file = format!("{{\"save\":1,\"game\":\"{}\",\"data\":{old}}}", World::NAME);
    let save = read_save::<World>(&file).expect("a save file");
    let world = World::load(1, tuning, &save).expect("it loads");
    assert!(world.carry.regions.iter().all(|r| r.hunt_for.is_none()));
    assert_eq!(world.quarry(), Species::Raptor);
}

fn kill(world: &mut World, i: usize) {
    let row = world.row(world.dinos[i].species).clone();
    let from = world.player.pos;
    let mut events = Vec::new();
    dinos::hurt(
        &mut world.dinos[i],
        &row,
        10_000,
        from,
        &mut world.noises,
        &mut events,
    );
    assert!(!world.dinos[i].alive());
}
