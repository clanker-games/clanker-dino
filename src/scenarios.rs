//! Where a world starts, by the tuning's `start`: the plan screen, the hunt
//! itself, or a scenario that puts the pieces where a test or a tuning session
//! wants them.
//!
//! - `plan`: the plan screen, then the hunt.
//! - `hunt`: the hunt with the plan's squad, the herd and the raptor.
//! - `ravine`: the player in the ravine's west end with the raptor chasing,
//!   and the squad on its spot, for the trap.
//! - `herd`: the player and the herd alone.
//! - `duel`: the player and the raptor alone, the raptor hunting.
//! - `empty`: the player alone in the valley.

use engine::prelude::*;

use crate::dinos::{Dino, Species, State, Target};
use crate::squads::Squad;
use crate::{Phase, World, pt, yd};

pub const NAMES: [&str; 6] = ["plan", "hunt", "ravine", "herd", "duel", "empty"];

pub fn setup(world: &mut World, start: &str) {
    match start {
        "hunt" => {
            hunt(world);
        }
        "ravine" => {
            world.phase = Phase::Hunt;
            add_squad(world);
            world.player.pos = pt([130.0, 66.0]);
            world.player.aim = 0.0;
            let raptor = add_raptor(world, pt([112.0, 66.0]), 0.0);
            let d = &mut world.dinos[raptor];
            d.state = State::Chase;
            d.target = Some(Target::Player);
            d.focus = world.player.pos;
        }
        "herd" => {
            world.phase = Phase::Hunt;
            add_herd(world);
            world.player.pos = world.tuning.valley.pasture() + vec2(0.0, yd(30.0));
        }
        "duel" => {
            world.phase = Phase::Hunt;
            world.player.pos = pt([90.0, 100.0]);
            let raptor = add_raptor(world, pt([90.0, 84.0]), std::f32::consts::FRAC_PI_2);
            let d = &mut world.dinos[raptor];
            d.state = State::Chase;
            d.target = Some(Target::Player);
            d.focus = world.player.pos;
        }
        "empty" => {
            world.phase = Phase::Hunt;
        }
        _ => {
            world.phase = Phase::Plan;
        }
    }
}

/// The hunt: the herd at pasture, the raptor at its den with what the last
/// hunt left in it, and the plan's squad on its spot.
fn hunt(world: &mut World) {
    world.phase = Phase::Hunt;
    add_herd(world);
    let den = pt(world.tuning.valley.den);
    let raptor = add_raptor(world, den, std::f32::consts::PI);
    let t = world.tuning.hunt.clone();
    let carry = world.carry.clone();
    let d = &mut world.dinos[raptor];
    if let Some(health) = carry.raptor_health {
        let healed = (t.heal * d.max_health as f32).round() as u32;
        d.health = (health + healed).clamp(1, d.max_health);
        d.spears = carry.raptor_spears;
    }
    d.wary = (t.wary * carry.raptor_scars as f32).min(t.wary_most);
    add_squad(world);
}

fn add_herd(world: &mut World) {
    let middle = world.tuning.valley.pasture();
    let r = yd(world.tuning.valley.pasture_radius) * 0.6;
    let row = world.tuning.species.duckbill.clone();
    for _ in 0..world.tuning.hunt.herd {
        let angle = world.rng.range_f32(0.0, std::f32::consts::TAU);
        let dist = world.rng.range_f32(0.0, r);
        let heading = world.rng.range_f32(-3.1, 3.1);
        let pos = middle + Vec2::from_angle(angle) * dist;
        let id = world.ids.next_id();
        world
            .dinos
            .push(Dino::new(id, Species::Duckbill, pos, heading, &row));
    }
}

fn add_raptor(world: &mut World, pos: Vec2, heading: f32) -> usize {
    let row = world.tuning.species.raptor.clone();
    let id = world.ids.next_id();
    world
        .dinos
        .push(Dino::new(id, Species::Raptor, pos, heading, &row));
    world.dinos.len() - 1
}

fn add_squad(world: &mut World) {
    let id = world.ids.next_id();
    let leader = world
        .tuning
        .squads
        .leaders
        .first()
        .cloned()
        .unwrap_or_else(|| "Squad".to_string());
    let plan = world.plan.squad.clone();
    let tuning = world.tuning.squads.clone();
    let squad = Squad::new(id, leader, plan, &tuning, &mut world.ids);
    world.squads.push(squad);
}
