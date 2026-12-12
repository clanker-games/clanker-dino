//! What the tests share: a world from a scenario, a step with its events and
//! the per-step check, and input that walks toward a place or points the mouse
//! at one.

#![allow(dead_code)]

use dino::plan::Plan;
use dino::squads::Rule;
use dino::{Carry, Event, Tuning, World};
use engine::prelude::*;

/// The world of a scenario, seed 1.
pub fn world(start: &str) -> World {
    let tuning = Tuning::default();
    let carry = Carry::new(&tuning);
    World::begin(1, tuning, carry, None, start)
}

/// The world of a scenario with the first squad's rules set, as the plan
/// screen would set them.
pub fn world_with_rules(start: &str, rules: Vec<Rule>, spot: usize) -> World {
    world_with_squad(start, 0, rules, spot)
}

/// The world of a scenario with squad `n`'s rules and spot set.
pub fn world_with_squad(start: &str, n: usize, rules: Vec<Rule>, spot: usize) -> World {
    let tuning = Tuning::default();
    let mut plan = Plan::new(&tuning);
    plan.squads[n].rules = rules;
    plan.squads[n].spot = spot;
    let carry = Carry::new(&tuning);
    World::begin(1, tuning, carry, Some(plan), start)
}

/// The tuning row of the trap named `name`, and its place in the list.
pub fn trap(world: &World, name: &str) -> (usize, dino::traps::TrapTuning) {
    let i = world
        .tuning
        .traps
        .iter()
        .position(|t| t.name == name)
        .unwrap_or_else(|| panic!("no trap named {name}"));
    (i, world.tuning.traps[i].clone())
}

/// One step, its events, and the per-step check.
pub fn step(world: &mut World, input: Input) -> Vec<Event> {
    let mut events = Vec::new();
    world.step(&input, &mut events);
    if let Err(problem) = world.check_invariants() {
        panic!("step {}: {problem}", world.tick);
    }
    events
}

/// `n` steps of the same input, and every event.
pub fn hold(world: &mut World, input: Input, n: u32) -> Vec<Event> {
    let mut all = Vec::new();
    for _ in 0..n {
        all.extend(step(world, input));
    }
    all
}

/// The pointer on a place in the world, as the canvas sees it.
pub fn pointer_at(world: &World, at: Vec2) -> Option<(i32, i32)> {
    let on = at - world.camera;
    Some((on.x.round() as i32, on.y.round() as i32))
}

/// From the village, walks out of the gate until the hunt starts, and the
/// events of the step it did.
pub fn set_out(world: &mut World) -> Vec<Event> {
    let gate = dino::rect_of(world.tuning.village.gate).center();
    for _ in 0..60 * 60 {
        let input = toward(world, gate);
        let events = step(world, input);
        if world.phase == dino::Phase::Hunt {
            return events;
        }
    }
    panic!("never got out of the gate");
}

/// Input that moves the player toward `to`, the directions it needs.
pub fn toward(world: &World, to: Vec2) -> Input {
    let d = to - world.player.pos;
    let dead = 2.0;
    Input {
        left: d.x < -dead,
        right: d.x > dead,
        up: d.y < -dead,
        down: d.y > dead,
        ..Input::NONE
    }
}
