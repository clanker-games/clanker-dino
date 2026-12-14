//! The snapper: a small predator that hunts in pairs on Ash ridge and goes
//! for a villager before the player.

use dino::dinos::{Dino, Species, Target};
use dino::{Carry, Tuning, World, yd};
use engine::prelude::*;

mod common;

/// A hunt on Ash ridge, the regions before it done.
fn ridge(start: &str) -> World {
    let tuning = Tuning::default();
    let mut carry = Carry::new(&tuning);
    let r = 2;
    for n in 0..=r {
        carry.region_mut(n).found = true;
    }
    for n in 0..r {
        carry.region_mut(n).done = true;
    }
    carry.region = r;
    World::begin(1, tuning, carry, None, start)
}

#[test]
fn ash_ridge_has_a_pair_of_snappers_and_no_other_region_does() {
    let world = ridge("hunt");
    assert_eq!(world.tuning.regions[2].name, "Ash ridge");
    let snappers: Vec<&Dino> = world
        .dinos
        .iter()
        .filter(|d| d.species == Species::Snapper)
        .collect();
    assert_eq!(snappers.len(), 2);
    let home = dino::pt([170.0, 110.0]);
    for s in snappers {
        assert!(s.pos.distance(home) <= yd(16.0), "{:?}", s.pos / 4.0);
    }
    for r in [0, 1, 3] {
        assert!(
            world
                .tuning
                .groups(r)
                .iter()
                .all(|g| g.species != Species::Snapper)
        );
    }
}

#[test]
fn a_snapper_goes_for_a_villager_before_the_player() {
    let mut world = ridge("hunt");
    world.dinos.retain(|d| d.species == Species::Snapper);
    world.dinos.truncate(1);
    let member = world.squads[0].members[0].pos;
    // The villager half again as far as the player: a raptor would take the
    // player, a snapper the villager.
    let at = member + vec2(yd(12.0), 0.0);
    world.dinos[0].pos = at;
    world.player.pos = at + vec2(0.0, yd(8.0));
    let mut on = None;
    for _ in 0..60 * 4 {
        common::step(&mut world, Input::NONE);
        if let Some(t) = world.dinos[0].target {
            on = Some(t);
            break;
        }
    }
    assert!(matches!(on, Some(Target::Member(_))), "{on:?}");
    let raptor = world.row(Species::Raptor).prefer_player;
    let snapper = world.row(Species::Snapper).prefer_player;
    assert!(12.0 / 8.0 > raptor && 12.0 / 8.0 < snapper);
}

#[test]
fn a_snapper_is_small_quick_and_soon_down() {
    let world = ridge("hunt");
    let s = world.row(Species::Snapper);
    let r = world.row(Species::Raptor);
    assert!(s.length < r.length && s.health < r.health);
    // A walk outpaces nothing; a sprint outruns it.
    assert!(s.chase < world.tuning.player.sprint);
    assert!(s.chase > world.tuning.player.walk / 4.0);
}
