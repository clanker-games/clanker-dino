//! M2's plans: three squads from the plan screen, the new conditions and
//! actions, the deadfall over the gap and the crew it takes (design, M2).

use dino::dinos::State;
use dino::squads::{Doing, Rule, Then, When, kill_member};
use dino::{Event, Phase, Tuning, World, pt, yd};
use engine::prelude::*;

mod common;

fn rule(when: When, then: Then) -> Rule {
    Rule { when, then }
}

/// Spots by their place in `[squads] spots`.
const LIP: usize = 0;
const PASTURE_EDGE: usize = 2;
const GAP_TOP: usize = 3;

/// The hunt with each squad's rules and spot set.
fn hunt_with(plans: [(usize, Vec<Rule>); 3]) -> World {
    let tuning = Tuning::default();
    let mut plan = dino::plan::Plan::new(&tuning);
    for (n, (spot, rules)) in plans.into_iter().enumerate() {
        plan.squads[n].spot = spot;
        plan.squads[n].rules = rules;
    }
    let carry = dino::Carry::new(&tuning);
    World::begin(1, tuning, carry, Some(plan), "hunt")
}

/// The raptor held still where it is put: stunned for a long while.
fn pin_raptor(world: &mut World, at: Vec2) {
    let i = world
        .dinos
        .iter()
        .position(|d| world.row(d.species).predator)
        .unwrap();
    let d = &mut world.dinos[i];
    d.pos = at;
    d.last = at;
    d.state = State::Stunned;
    d.timer = 60 * 60;
}

fn sound_horn(world: &mut World) {
    world.horn_ago = Some(0);
}

#[test]
fn the_hunt_has_the_three_squads_of_the_plan_on_their_spots() {
    let mut world = common::world("plan");
    common::step(
        &mut world,
        Input {
            start: true,
            ..Input::NONE
        },
    );
    assert_eq!(world.phase, Phase::Hunt);
    let roster = world.tuning.squads.roster.clone();
    assert_eq!(world.squads.len(), 3);
    for (squad, r) in world.squads.iter().zip(&roster) {
        assert_eq!(squad.leader, r.leader);
        assert_eq!(squad.members.len() as u32, r.members);
        let spot = dino::squads::spot_at(&world.tuning.squads, squad.plan.spot);
        assert!(squad.center().unwrap().distance(spot) < yd(3.0));
    }
    assert_eq!(
        world.spears_in_hunt(),
        world.tuning.player.spears + 7 * world.tuning.squads.spears
    );
}

#[test]
fn only_a_squad_of_three_can_spring_the_deadfall() {
    let horn = vec![rule(When::Horn, Then::Trap)];
    let mut world = hunt_with([
        (GAP_TOP, horn.clone()),
        (GAP_TOP, horn.clone()),
        (PASTURE_EDGE, horn),
    ]);
    let (deadfall, _) = common::trap(&world, "deadfall");
    sound_horn(&mut world);
    let events = common::hold(&mut world, Input::NONE, 60);
    let [oru, teska, bram] = [0, 1, 2].map(|n| world.squads[n].clone());
    assert_eq!(oru.doing, Doing::Hold, "two cannot lever the log");
    assert_eq!(bram.doing, Doing::Hold, "no trap near the pasture's edge");
    assert!(!events.iter().any(|e| matches!(
        e,
        Event::TrapSprung { squad, .. } if *squad != teska.id
    )));
    assert!(events.iter().any(|e| matches!(
        e,
        Event::TrapSprung { squad, trap } if *squad == teska.id && *trap == deadfall
    )));
}

#[test]
fn a_squad_of_three_that_loses_one_cannot_spring_it() {
    let horn = vec![rule(When::Horn, Then::Trap)];
    let mut world = hunt_with([(LIP, vec![]), (GAP_TOP, horn), (PASTURE_EDGE, vec![])]);
    let member = world.squads[1].members[2].id;
    let mut events = Vec::new();
    kill_member(&mut world, member, &mut events);
    sound_horn(&mut world);
    let events = common::hold(&mut world, Input::NONE, 60);
    assert_eq!(world.squads[1].doing, Doing::Hold);
    assert!(!events.iter().any(|e| matches!(e, Event::TrapSprung { .. })));
    assert!(world.traps.iter().all(|t| t.ready()));
}

/// The gap: the player runs north through it and on east along the wall's
/// top; Teska's squad levers the log off when the raptor is near.
#[test]
fn the_deadfall_pins_the_raptor_in_the_gap() {
    let mut world = common::world("gap");
    let (deadfall, row) = common::trap(&world, "deadfall");
    let out = pt([53.0, 4.0]);
    let away = pt([80.0, 4.0]);
    let mut landed = None;
    for _ in 0..60 * 8 {
        let mut input = if world.player.pos.y > out.y + yd(1.0) {
            common::toward(&world, out)
        } else {
            common::toward(&world, away)
        };
        input.a = true;
        for e in common::step(&mut world, input) {
            if let Event::TrapLanded {
                trap,
                dinos,
                player,
                members,
            } = e
            {
                landed = Some((trap, dinos, player, members));
            }
        }
        if landed.is_some() {
            break;
        }
    }
    assert_eq!(landed, Some((deadfall, 1, false, 0)));
    let r = world.raptor().unwrap();
    assert_eq!(r.state, State::Stunned);
    assert_eq!(r.health, r.max_health - row.harm);
}

#[test]
fn a_predator_closing_fires_approach_and_one_going_away_does_not() {
    let rules = vec![rule(When::Approach(20), Then::Flee)];
    let mut world = hunt_with([(LIP, vec![]), (LIP, vec![]), (PASTURE_EDGE, rules)]);
    let bram = world.squads[2].center().unwrap();
    // Going away: it was nearer a step ago.
    pin_raptor(&mut world, bram + vec2(yd(15.0), 0.0));
    let i = world
        .dinos
        .iter()
        .position(|d| d.pos.x > bram.x + yd(14.0))
        .unwrap();
    world.dinos[i].last = bram + vec2(yd(13.0), 0.0);
    let events = common::step(&mut world, Input::NONE);
    assert!(!events.iter().any(|e| matches!(e, Event::RuleFired { .. })));
    // Closing: it was farther a step ago.
    world.dinos[i].pos = bram + vec2(yd(15.0), 0.0);
    world.dinos[i].last = bram + vec2(yd(17.0), 0.0);
    let events = common::step(&mut world, Input::NONE);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::RuleFired {
            then: Then::Flee,
            ..
        }
    )));
}

#[test]
fn a_squad_fights_a_wounded_raptor_with_its_own_spears() {
    let rules = vec![rule(When::Wounded(50), Then::Fight)];
    let mut world = hunt_with([(LIP, vec![]), (LIP, vec![]), (PASTURE_EDGE, rules)]);
    let bram = world.squads[2].center().unwrap();
    let at = bram + vec2(yd(10.0), 0.0);
    pin_raptor(&mut world, at);
    // Not yet wounded: they hold.
    common::hold(&mut world, Input::NONE, 30);
    assert_eq!(world.squads[2].doing, Doing::Hold);
    let i = world.dinos.iter().position(|d| d.pos == at).unwrap();
    world.dinos[i].health = 2;
    let events = common::hold(&mut world, Input::NONE, 60 * 4);
    let threw = events
        .iter()
        .filter(|e| matches!(e, Event::SquadThrew { .. }))
        .count() as u32;
    assert!(threw >= 2, "they threw {threw}");
    let r = &world.dinos[i];
    assert!(r.spears >= 1, "a spear in the raptor");
    assert!(!r.alive() || r.health < 2);
    // Spent, they go back to their spot.
    assert_eq!(world.squads[2].spears(), 4 - threw);
}

#[test]
fn a_shout_draws_a_grazing_raptor_to_the_squad() {
    let rules = vec![rule(When::Lost, Then::Shout)];
    let mut world = hunt_with([(LIP, vec![]), (LIP, vec![]), (PASTURE_EDGE, rules)]);
    let r = world.raptor().unwrap().clone();
    assert_eq!(r.state, State::Graze);
    let member = world.squads[2].members[1].id;
    let mut events = Vec::new();
    kill_member(&mut world, member, &mut events);
    let bram = world.squads[2].center().unwrap();
    let before = r.pos.distance(bram);
    let events = common::hold(&mut world, Input::NONE, 60);
    assert!(events.iter().any(|e| matches!(e, Event::Shout { .. })));
    let r = world.raptor().unwrap();
    assert_eq!(r.state, State::Chase);
    assert!(r.pos.distance(bram) < before - yd(5.0));
}

fn press(world: &mut World, input: Input) {
    common::step(world, input);
    common::step(world, Input::NONE);
}

#[test]
fn the_plan_screen_moves_a_rule_and_the_hunt_follows_it() {
    let mut world = common::world("plan");
    let first = world.plan.squads[1].rules[0];
    let second = world.plan.squads[1].rules[1];
    press(
        &mut world,
        Input {
            digit_2: true,
            ..Input::NONE
        },
    );
    assert_eq!(world.plan.tab, 1);
    // Down to the first rule's condition, then Shift+down moves it.
    press(
        &mut world,
        Input {
            down: true,
            ..Input::NONE
        },
    );
    press(
        &mut world,
        Input {
            down: true,
            ..Input::NONE
        },
    );
    assert_eq!(world.plan.rule_of(world.plan.row), Some((0, false)));
    press(
        &mut world,
        Input {
            down: true,
            shift: true,
            ..Input::NONE
        },
    );
    assert_eq!(world.plan.squads[1].rules[0], second);
    assert_eq!(world.plan.squads[1].rules[1], first);
    assert_eq!(world.plan.rule_of(world.plan.row), Some((1, false)));
    // Right changes the condition it is on.
    press(
        &mut world,
        Input {
            right: true,
            ..Input::NONE
        },
    );
    assert_ne!(world.plan.squads[1].rules[1].when, first.when);
    let plan = world.plan.squads[1].clone();
    press(
        &mut world,
        Input {
            start: true,
            ..Input::NONE
        },
    );
    assert_eq!(world.phase, Phase::Hunt);
    assert_eq!(world.squads[1].plan, plan);
}

#[test]
fn a_click_on_the_map_stands_the_squad_on_that_spot() {
    let mut world = common::world("plan");
    let tuning = world.tuning.clone();
    // The plan screen's map: the valley at 0.6 px a yard from (482, 254).
    let lip = tuning.squads.spots[LIP].at;
    let p = vec2(482.0 + lip[0] * 0.6, 254.0 + lip[1] * 0.6);
    assert_ne!(world.plan.squads[2].spot, LIP);
    press(
        &mut world,
        Input {
            digit_3: true,
            ..Input::NONE
        },
    );
    press(
        &mut world,
        Input {
            mouse_left: true,
            pointer: Some((p.x.round() as i32, p.y.round() as i32)),
            ..Input::NONE
        },
    );
    assert_eq!(world.plan.squads[2].spot, LIP);
}
