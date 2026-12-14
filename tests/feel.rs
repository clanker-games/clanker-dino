//! How a hunt feels (feel.rs): a trap landing throws dust and stones and
//! shakes the view, by whole pixels, for a moment; a wound lights the
//! dinosaur up; a charge kicks dust; all of it wears off and none of it
//! changes the hunt.

use dino::dinos::State;
use dino::{Event, World, feel, yd};
use engine::prelude::*;

mod common;

/// Sprint east through the ravine with the raptor behind and blow the horn
/// once it is in the ravine's mouth, until the boulders land.
fn lure_to_the_boulders(world: &mut World) {
    let mut horned = false;
    for _ in 0..600 {
        let r = world.raptor().expect("a raptor").pos;
        let shift = !horned && r.x >= yd(141.0);
        horned |= shift;
        let events = common::step(
            world,
            Input {
                right: true,
                a: true,
                shift,
                ..Input::NONE
            },
        );
        if events.iter().any(|e| matches!(e, Event::TrapLanded { .. })) {
            return;
        }
    }
    panic!("the boulders never landed");
}

#[test]
fn the_boulders_throw_dust_and_shake_the_view_for_a_moment() {
    let mut world = common::world("ravine");
    assert!(world.feel.bursts.is_empty());
    assert_eq!(world.feel.offset(world.tick), Vec2::ZERO);
    lure_to_the_boulders(&mut world);
    assert!(
        world.feel.bursts.len() >= 2,
        "dust and stones: {:?}",
        world.feel.bursts.len()
    );
    assert!(world.feel.shake > 0 && world.feel.shake_size >= 2);
    let raptor = world.raptor().expect("a raptor").id;
    assert!(
        world.feel.flashing(raptor),
        "the boulders lit the raptor up"
    );

    // The shake is whole pixels, moves the view, and is gone in a second.
    let mut moved = false;
    for _ in 0..60 {
        let o = world.feel.offset(world.tick);
        assert!(
            o.x == o.x.round() && o.y == o.y.round(),
            "whole pixels: {o:?}"
        );
        assert!(o.x.abs() <= 3.0 && o.y.abs() <= 3.0);
        moved |= o != Vec2::ZERO;
        common::step(&mut world, Input::NONE);
    }
    assert!(moved, "the view shook");
    assert_eq!(world.feel.shake, 0);
    assert_eq!(world.feel.offset(world.tick), Vec2::ZERO);
    assert!(!world.feel.flashing(raptor));
    common::hold(&mut world, Input::NONE, 60);
    assert!(world.feel.bursts.is_empty(), "the dust settled");
}

#[test]
fn what_is_shown_changes_nothing_that_happens() {
    // The same hunt with the feel thrown away every step plays out the same.
    let mut a = common::world("ravine");
    let mut b = common::world("ravine");
    lure_to_the_boulders(&mut a);
    let mut horned = false;
    for _ in 0..600 {
        let r = b.raptor().expect("a raptor").pos;
        let shift = !horned && r.x >= yd(141.0);
        horned |= shift;
        b.feel = feel::Feel::default();
        let events = common::step(
            &mut b,
            Input {
                right: true,
                a: true,
                shift,
                ..Input::NONE
            },
        );
        if events.iter().any(|e| matches!(e, Event::TrapLanded { .. })) {
            break;
        }
    }
    b.feel = a.feel.clone();
    assert_eq!(a, b);
}

#[test]
fn a_charge_kicks_up_dust() {
    let mut world = common::world("ravine");
    let i = 0;
    world.dinos[i].state = State::Lunge;
    world.dinos[i].timer = 30;
    world.dinos[i].telegraphed = true;
    let before = world.feel.bursts.len();
    common::hold(&mut world, Input::NONE, 10);
    assert!(world.feel.bursts.len() > before);
}

/// The boulders a moment after they land, with and without the feel,
/// written to `out/ux/before/feel_boulders.png` and
/// `out/ux/after/feel_boulders.png`.
#[test]
#[ignore]
fn feel_shots() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("out/ux");
    let mut world = common::world("ravine");
    lure_to_the_boulders(&mut world);
    common::hold(&mut world, Input::NONE, 9);
    let mut plain = world.clone();
    plain.feel = feel::Feel::default();
    for (w, dir) in [(&plain, "before"), (&world, "after")] {
        std::fs::create_dir_all(root.join(dir)).expect("out/ux");
        render(w, Overlay::Off)
            .to_image()
            .write_png(root.join(dir).join("feel_boulders.png"), 2)
            .expect("a png");
    }
}

#[test]
fn running_and_dodging_kick_up_dust_but_walking_does_not() {
    let mut world = common::world("hunt");
    world.dinos.clear();
    let walk = Input {
        right: true,
        ..Input::NONE
    };
    common::hold(&mut world, walk, 30);
    assert!(world.feel.bursts.is_empty(), "a walk is quiet");
    common::hold(&mut world, Input { a: true, ..walk }, 30);
    assert!(!world.feel.bursts.is_empty(), "a run kicks dust");
    let mut world = common::world("hunt");
    world.dinos.clear();
    common::step(&mut world, Input { b: true, ..walk });
    assert_eq!(world.feel.bursts.len(), 1, "a dodge kicks dust");
}

#[test]
fn the_tyrant_roars_once_when_it_first_comes_for_someone() {
    let tuning = dino::Tuning::default();
    let mut carry = dino::Carry::new(&tuning);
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
    let t = world
        .dinos
        .iter()
        .position(|d| d.species == dino::dinos::Species::Tyrant)
        .expect("a tyrant");
    // Grazing: no roar.
    common::hold(&mut world, Input::NONE, 5);
    assert!(world.feel.roared.is_empty());
    world.dinos[t].state = State::Chase;
    common::step(&mut world, Input::NONE);
    let id = world.dinos[t].id;
    assert_eq!(world.feel.roared, vec![id]);
    assert!(world.feel.shake > 0);
    let bursts = world.feel.bursts.len();
    common::hold(&mut world, Input::NONE, 3);
    assert_eq!(world.feel.roared, vec![id], "one roar a hunt");
    assert!(world.feel.bursts.len() <= bursts + 1);
}

/// The roar, a few steps in, written to `out/ux/after/tyrant_roar.png`.
#[test]
#[ignore]
fn roar_shot() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("out/ux/after");
    std::fs::create_dir_all(&dir).expect("out/ux/after");
    let tuning = dino::Tuning::default();
    let mut carry = dino::Carry::new(&tuning);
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
    let t = world
        .dinos
        .iter()
        .position(|d| d.species == dino::dinos::Species::Tyrant)
        .expect("a tyrant");
    world.player.pos = world.dinos[t].pos - vec2(yd(26.0), 0.0);
    common::hold(&mut world, Input::NONE, 40);
    world.dinos[t].state = State::Chase;
    common::hold(&mut world, Input::NONE, 10);
    render(&world, Overlay::Off)
        .to_image()
        .write_png(dir.join("tyrant_roar.png"), 2)
        .expect("a png");
}
