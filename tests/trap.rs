//! M1's loop: the squad's rules, the horn and the boulders over the ravine
//! (design, M1 checks).

use dino::dinos::{Species, State};
use dino::squads::{Doing, Rule, Then, When};
use dino::{Event, World, yd};
use engine::prelude::*;

mod common;

fn raptor(world: &World) -> &dino::dinos::Dino {
    world.raptor().expect("a raptor")
}

/// Sprint east through the ravine with the raptor behind; blow the horn when
/// it is a few yards inside the ravine's mouth. Returns the events up to the
/// boulders' landing.
fn lure_through(world: &mut World, horn_at: f32) -> Vec<Event> {
    let mut all = Vec::new();
    let mut horned = false;
    for _ in 0..600 {
        let r = raptor(world).pos;
        let shift = !horned && r.x >= yd(horn_at);
        horned |= shift;
        let input = Input {
            right: true,
            a: true,
            shift,
            ..Input::NONE
        };
        let events = common::step(world, input);
        let landed = events.iter().any(|e| matches!(e, Event::TrapLanded { .. }));
        all.extend(events);
        if landed {
            return all;
        }
    }
    panic!("the boulders never landed");
}

#[test]
fn the_horn_springs_the_trap_on_the_raptor_behind_the_player() {
    let mut world = common::world("ravine");
    let events = lure_through(&mut world, 141.0);
    let landed = events
        .iter()
        .find_map(|e| match e {
            Event::TrapLanded {
                dinos,
                player,
                members,
                ..
            } => Some((*dinos, *player, *members)),
            _ => None,
        })
        .expect("landed");
    let r = raptor(&world);
    eprintln!(
        "landed {landed:?}, raptor at {:?} {:?} health {}, player at {:?}",
        r.pos / 4.0,
        r.state,
        r.health,
        world.player.pos / 4.0
    );
    assert_eq!(landed, (1, false, 0), "the raptor alone under the boulders");
    let row = world.tuning.species.raptor.clone();
    assert_eq!(r.health, row.health - world.tuning.traps[0].harm);
    assert_eq!(r.state, State::Stunned);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::RuleFired {
            then: Then::Trap,
            rule: 0,
            ..
        }
    )));
    assert!(events.iter().any(|e| matches!(e, Event::TrapSprung { .. })));
    assert!(
        world.player.health == world.tuning.player.health,
        "the raptor never reached the player"
    );
}

#[test]
fn the_player_finishes_the_stunned_raptor_and_wins_the_hunt() {
    let mut world = common::world("ravine");
    lure_through(&mut world, 141.0);
    let mut won = false;
    for _ in 0..1200 {
        let r = raptor(&world).clone();
        let mut input = common::toward(&world, r.pos);
        input.pointer = common::pointer_at(&world, r.pos);
        let near = world.player.pos.distance(r.pos) < yd(3.5);
        input.mouse_left = near && world.tick.is_multiple_of(2) && r.alive();
        if near {
            input.left = false;
            input.right = false;
            input.up = false;
            input.down = false;
        }
        let events = common::step(&mut world, input);
        if events.iter().any(|e| matches!(e, Event::HuntWon)) {
            won = true;
            break;
        }
    }
    assert!(
        won,
        "the hunt was won, raptor {:?} at {:?} health {}, player at {:?}",
        raptor(&world).state,
        raptor(&world).pos / 4.0,
        raptor(&world).health,
        world.player.pos / 4.0
    );
    assert_eq!(world.carry.won, 1);
}

/// The two rules in either order, with the raptor already close to the squad
/// when the horn sounds: the top rule decides.
#[test]
fn the_top_rule_that_holds_decides() {
    let order = |rules: Vec<Rule>| {
        let mut world = common::world_with_rules("ravine", rules, 0);
        // The raptor on the lip beside the squad, not yet hunting.
        let spot = world.squads[0].members[0].pos;
        let d = world
            .dinos
            .iter_mut()
            .find(|d| d.species == Species::Raptor)
            .unwrap();
        d.pos = spot + vec2(yd(8.0), 0.0);
        d.state = State::Graze;
        d.target = None;
        let events = common::step(
            &mut world,
            Input {
                shift: true,
                ..Input::NONE
            },
        );
        let fired = events.iter().find_map(|e| match e {
            Event::RuleFired { then, rule, .. } => Some((*rule, *then)),
            _ => None,
        });
        (fired, world.squads[0].doing)
    };
    let flee_first = order(vec![
        Rule {
            when: When::Near(10),
            then: Then::Flee,
        },
        Rule {
            when: When::Horn,
            then: Then::Trap,
        },
    ]);
    assert_eq!(flee_first, (Some((0, Then::Flee)), Doing::Flee));
    let trap_first = order(vec![
        Rule {
            when: When::Horn,
            then: Then::Trap,
        },
        Rule {
            when: When::Near(10),
            then: Then::Flee,
        },
    ]);
    assert_eq!(trap_first, (Some((0, Then::Trap)), Doing::Trap));
}

/// Without the horn, the near rule alone moves the squad: it runs home and
/// is out of the hunt.
#[test]
fn a_squad_that_flees_runs_home_and_leaves_the_hunt() {
    let mut world = common::world("ravine");
    let spot = world.squads[0].members[0].pos;
    let d = world
        .dinos
        .iter_mut()
        .find(|d| d.species == Species::Raptor)
        .unwrap();
    d.pos = spot + vec2(yd(8.0), 0.0);
    let events = common::hold(&mut world, Input::NONE, 60 * 40);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::RuleFired {
            then: Then::Flee,
            ..
        }
    )));
    let home = events.iter().any(|e| matches!(e, Event::SquadHome { .. }));
    let dead = world.squads[0].alive() < 2;
    assert!(
        home || dead,
        "home or caught on the way: {:?} {:?}",
        world.squads[0].doing,
        world.squads[0]
            .members
            .iter()
            .map(|m| m.pos / 4.0)
            .collect::<Vec<_>>()
    );
    assert!(world.traps[0].ready(), "nobody sprang the trap");
}

/// The trap hits whatever is under it when it lands: the player who stands
/// in the zone is hurt by their own squad's boulders.
#[test]
fn the_boulders_hit_the_player_who_stands_under_them() {
    // The ravine's squad with no raptor, and the player in the zone.
    let mut world = common::world("ravine");
    world.dinos.clear();
    world.count_spears();
    let zone = dino::rect_of(world.tuning.traps[0].zone);
    world.player.pos = zone.center();
    let events = common::step(
        &mut world,
        Input {
            shift: true,
            ..Input::NONE
        },
    );
    assert!(events.iter().any(|e| matches!(
        e,
        Event::RuleFired {
            then: Then::Trap,
            ..
        }
    )));
    let events = common::hold(&mut world, Input::NONE, 120);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::TrapLanded { player: true, .. }))
    );
    assert_eq!(
        world.player.health,
        world.tuning.player.health - world.tuning.traps[0].harm_player
    );
}
