//! Whole hunts: a played lure from the plan screen's default plan wins one,
//! going down loses one and routs the squad, and the raptor keeps its wounds,
//! warier, into the next (design, M1 checks).

use dino::dinos::State;
use dino::squads::Doing;
use dino::{Carry, Event, Phase, Tuning, World, pt, yd};
use engine::prelude::*;

mod common;

#[derive(Debug, PartialEq, Clone, Copy)]
enum Step {
    /// Walk at the raptor until it hunts the player.
    Find,
    /// Run for the ravine's west mouth.
    Mouth,
    /// Sprint east through the ravine, horn behind.
    Through,
    /// Back to the stunned raptor, and the spear.
    Finish,
}

/// A played hunt: find the raptor, lead it into the ravine, blow the horn
/// with it under the lip, then finish it. Returns the steps it took to win.
fn lure(world: &mut World, trace: bool) -> Option<u32> {
    let mouth = pt([114.0, 66.0]);
    let mut step = Step::Find;
    let mut horned = false;
    for n in 0..60 * 90 {
        let r = world.raptor().unwrap().clone();
        let me = world.player.pos;
        let hunting = matches!(
            r.state,
            State::Chase | State::Telegraph | State::Lunge | State::Recover | State::Alert
        );
        step = match step {
            Step::Find if hunting && r.target.is_some() => Step::Mouth,
            Step::Mouth if me.distance(mouth) < yd(2.0) => Step::Through,
            Step::Through if world.traps[0].stage == dino::traps::Stage::Spent => Step::Finish,
            s => s,
        };
        let mut input = match step {
            Step::Find => common::toward(world, r.pos),
            Step::Mouth => {
                let mut i = common::toward(world, mouth);
                i.a = r.pos.distance(me) < yd(14.0);
                i
            }
            Step::Through => {
                let shift = !horned && r.pos.x >= yd(141.0);
                horned |= shift;
                Input {
                    right: true,
                    a: true,
                    shift,
                    ..Input::NONE
                }
            }
            Step::Finish => {
                let mut i = common::toward(world, r.pos);
                i.a = true;
                if me.distance(r.pos) < yd(3.5) {
                    i = Input::NONE;
                    i.mouse_left = n % 2 == 0;
                }
                i
            }
        };
        // Out of the way of a lunge it is crouching for.
        if r.state == State::Telegraph
            && r.target == Some(dino::dinos::Target::Player)
            && step != Step::Finish
        {
            let side = r.lunge.perpendicular();
            input.b = true;
            input.up = side.y < 0.0;
            input.down = side.y > 0.0;
        }
        input.pointer = common::pointer_at(world, r.pos);
        if trace && n % 30 == 0 {
            eprintln!(
                "{n} {step:?} me {:?} raptor {:?} {:?} hp {} stamina {:.0}",
                me / 4.0,
                r.pos / 4.0,
                r.state,
                world.player.health,
                world.player.stamina
            );
        }
        let events = common::step(world, input);
        if events.iter().any(|e| matches!(e, Event::HuntWon)) {
            return Some(n);
        }
        if world.phase == Phase::Over {
            return None;
        }
    }
    None
}

fn hunt(seed: u64) -> World {
    let tuning = Tuning::default();
    let carry = Carry::new(&tuning);
    let mut world = World::begin(seed, tuning, carry, None, "plan");
    common::step(
        &mut world,
        Input {
            start: true,
            ..Input::NONE
        },
    );
    assert_eq!(world.phase, Phase::Hunt);
    world
}

#[test]
fn a_played_lure_through_the_ravine_wins_the_hunt() {
    let mut world = hunt(1);
    let took = lure(&mut world, true).expect("the hunt was won");
    let seconds = took as f32 / 60.0;
    assert!((10.0..=90.0).contains(&seconds), "won in {seconds} s");
}

#[test]
fn going_down_loses_the_hunt_and_the_squad_runs() {
    let mut world = hunt(2);
    // Stand in the raptor's way until it brings the player down.
    let mut routed = false;
    for _ in 0..60 * 120 {
        let r = world.raptor().unwrap().pos;
        let input = common::toward(&world, r);
        let events = common::step(&mut world, input);
        if world.phase == Phase::Rout {
            routed = true;
            assert!(
                world
                    .squads
                    .iter()
                    .all(|s| matches!(s.doing, Doing::Flee | Doing::Home))
            );
        }
        if events.iter().any(|e| matches!(e, Event::HuntLost)) {
            break;
        }
    }
    assert!(routed);
    assert_eq!(world.phase, Phase::Over);
    assert_eq!(world.carry.lost, 1);
    // Enter goes home to the village, and the plan is kept.
    let plan = world.plan.squads.clone();
    let events = common::step(
        &mut world,
        Input {
            start: true,
            ..Input::NONE
        },
    );
    assert_eq!(world.phase, Phase::Village);
    assert!(events.iter().any(|e| matches!(e, Event::CameHome { .. })));
    assert_eq!(world.plan.squads, plan);
}

#[test]
fn a_raptor_that_lives_keeps_its_wounds_and_is_warier_next_hunt() {
    let mut world = hunt(3);
    // Wound it: two spears thrown into it in the duel's way, then go down.
    let id = world.raptor().unwrap().id;
    {
        let r = world.dinos.iter_mut().find(|d| d.id == id).unwrap();
        r.health = 2;
        r.spears = 2;
    }
    world.player.spears -= 2;
    world.player.health = 0;
    world.player.down = true;
    let mut over = false;
    for _ in 0..60 * 10 {
        let events = common::step(&mut world, Input::NONE);
        if events.iter().any(|e| matches!(e, Event::HuntLost)) {
            over = true;
            break;
        }
    }
    assert!(over);
    assert_eq!(world.carry.here().raptor_health, Some(2));
    assert_eq!(world.carry.here().raptor_scars, 1);
    // Home, then out of the gate again.
    common::step(
        &mut world,
        Input {
            start: true,
            ..Input::NONE
        },
    );
    assert_eq!(world.phase, Phase::Village);
    common::set_out(&mut world);
    assert_eq!(world.phase, Phase::Hunt);
    let r = world.raptor().unwrap();
    let t = &world.tuning;
    let healed = (t.hunt.heal * t.species.raptor.health as f32).round() as u32;
    assert_eq!(r.health, 2 + healed);
    assert_eq!(r.spears, 2, "the spears stay in it");
    assert_eq!(r.wary, t.hunt.wary);
    assert_eq!(
        world.player.spears, t.player.spears,
        "a full set of spears for the new hunt"
    );
}
