//! The dinosaurs: the raptor's attention goes to the player first, its lunge
//! always comes after its telegraph, a dodge goes through it, a spear stays
//! in what it hits, and the herd flees together (design, "Dinosaurs").

use dino::dinos::{Species, State, Target};
use dino::squads::{Rule, Then, When};
use dino::{Event, World, pt, yd};
use engine::prelude::*;

mod common;

fn raptor_mut(world: &mut World) -> &mut dino::dinos::Dino {
    world
        .dinos
        .iter_mut()
        .find(|d| d.species == Species::Raptor)
        .unwrap()
}

fn holding() -> Vec<Rule> {
    vec![
        Rule {
            when: When::Never,
            then: Then::Hold,
        },
        Rule {
            when: When::Never,
            then: Then::Hold,
        },
    ]
}

/// The squad at the pasture's edge, the raptor 10 yards from it and the
/// player `player` yards from the raptor on the other side.
fn standoff(player: f32, member: f32) -> World {
    let mut world = common::world_with_rules("ravine", holding(), 2);
    let spot = world.squads[0].members[0].pos;
    let r = raptor_mut(&mut world);
    r.pos = spot + vec2(0.0, yd(member));
    r.state = State::Graze;
    r.target = None;
    let at = r.pos + vec2(0.0, yd(player));
    world.player.pos = at;
    world
}

#[test]
fn the_raptor_goes_for_the_player_before_a_villager() {
    let mut world = standoff(15.0, 10.0);
    common::hold(&mut world, Input::NONE, 5);
    assert_eq!(world.raptor().unwrap().target, Some(Target::Player));
}

#[test]
fn the_raptor_turns_to_a_villager_only_when_one_is_much_nearer() {
    let mut world = standoff(20.0, 4.0);
    common::hold(&mut world, Input::NONE, 5);
    assert!(matches!(
        world.raptor().unwrap().target,
        Some(Target::Member(_))
    ));
}

/// Standing still in the duel: the raptor's crouch comes first, and only a
/// lunge after it lands.
#[test]
fn the_lunge_comes_after_its_telegraph() {
    let mut world = common::world("duel");
    let mut telegraph_at = None;
    let mut hurt_at = None;
    for _ in 0..600 {
        let events = common::step(&mut world, Input::NONE);
        for e in &events {
            match e {
                Event::DinoState {
                    state: State::Telegraph,
                    ..
                } if telegraph_at.is_none() => telegraph_at = Some(world.tick),
                Event::PlayerHurt { .. } if hurt_at.is_none() => hurt_at = Some(world.tick),
                _ => {}
            }
        }
        if hurt_at.is_some() {
            break;
        }
    }
    let (t, h) = (telegraph_at.expect("a telegraph"), hurt_at.expect("a hit"));
    let shown = dino::steps(world.tuning.species.raptor.telegraph);
    assert!(
        h >= t + shown,
        "the telegraph at {t} showed {shown} steps before the hit at {h}"
    );
}

/// Dodging sideways when the crouch shows: the lunge goes past.
#[test]
fn a_dodge_on_the_telegraph_gets_out_of_the_lunge() {
    let mut world = common::world("duel");
    let mut hurt = false;
    let mut dodged = 0;
    for _ in 0..240 {
        let crouched = world.raptor().unwrap().state == State::Telegraph;
        let input = Input {
            b: crouched && world.player.dodge == 0,
            right: crouched,
            ..Input::NONE
        };
        let events = common::step(&mut world, input);
        dodged += events
            .iter()
            .filter(|e| matches!(e, Event::PlayerDodged))
            .count();
        hurt |= events.iter().any(|e| matches!(e, Event::PlayerHurt { .. }));
        if world.raptor().unwrap().state == State::Recover {
            break;
        }
    }
    assert!(dodged >= 1);
    assert!(!hurt, "the dodge got the player out of the lunge");
}

#[test]
fn a_thrown_spear_stays_in_the_duckbill_as_it_flees() {
    let mut world = common::world("herd");
    let at = world.dinos[0].pos;
    world.player.pos = at + vec2(yd(10.0), 0.0);
    dino::camera::snap(&mut world);
    let input = Input {
        mouse_right: true,
        pointer: common::pointer_at(&world, at),
        ..Input::NONE
    };
    let mut events = common::step(&mut world, input);
    events.extend(common::hold(&mut world, Input::NONE, 90));
    // The one it hit: the one aimed at, or one of the herd that ran across.
    let hit = events
        .iter()
        .find_map(|e| match e {
            Event::SpearStuck { dino } => Some(*dino),
            _ => None,
        })
        .expect("the spear struck a duckbill");
    let d = world.dinos.iter().find(|d| d.id == hit).unwrap();
    assert_eq!(d.spears, 1);
    assert_eq!(world.player.spears, world.tuning.player.spears - 1);
    assert!(
        d.pos.distance(world.player.pos) > yd(15.0),
        "it ran, with the spear in it"
    );
}

#[test]
fn the_herd_flees_together() {
    let mut world = common::world("herd");
    let first = world.dinos[0].pos;
    world.player.pos = first + vec2(yd(5.0), 0.0);
    common::hold(&mut world, Input::NONE, 30);
    let fleeing = world
        .dinos
        .iter()
        .filter(|d| d.state == State::Flee)
        .count();
    assert_eq!(fleeing, world.dinos.len(), "every duckbill took flight");
}

/// The raptor walks its patrol and finds a player who stays far off and
/// quiet only when they come close.
#[test]
fn a_still_player_far_off_is_not_found() {
    let mut world = common::world("hunt");
    // Far off in the south-west, short of the trail home.
    world.player.pos = pt([16.0, 118.0]);
    common::hold(&mut world, Input::NONE, 60 * 20);
    assert!(world.raptor().unwrap().target.is_none());
}
