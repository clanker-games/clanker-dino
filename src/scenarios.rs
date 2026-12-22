//! Where a world starts, by the tuning's `start`: the plan screen, the hunt
//! itself, or a scenario that puts the pieces where a test or a tuning session
//! wants them.
//!
//! - `village`: the village at the start of the game, by the fire.
//! - `home`: the village on coming home, inside the gate.
//! - `plan`: the plan screen, then the hunt.
//! - `hunt`: the hunt with the plan's squads, the herd and the raptor.
//! - `ravine`: the player in the ravine's west end with the raptor chasing,
//!   and the first squad on its spot, for the boulders.
//! - `gap`: the player south of the gap with the raptor chasing, and the
//!   second squad on its spot above, for the deadfall.
//! - `herd`: the player and the herd alone.
//! - `duel`: the player and the raptor alone, the raptor hunting.
//! - `empty`: the player alone in the valley.

use engine::prelude::*;

use crate::dinos::{Dino, Ease, Species, State, Target};
use crate::squads::{Squad, Then};
use crate::{Phase, World, pt, yd};

pub const NAMES: [&str; 9] = [
    "village", "home", "plan", "hunt", "ravine", "gap", "herd", "duel", "empty",
];

pub fn setup(world: &mut World, start: &str) {
    match start {
        "hunt" => {
            hunt(world);
        }
        "ravine" => {
            world.phase = Phase::Hunt;
            add_squad(world, 0);
            world.player.pos = pt([130.0, 66.0]);
            world.player.aim = 0.0;
            let raptor = add_raptor(world, pt([112.0, 66.0]), 0.0);
            let d = &mut world.dinos[raptor];
            d.state = State::Chase;
            d.target = Some(Target::Player);
            d.focus = world.player.pos;
        }
        "gap" => {
            world.phase = Phase::Hunt;
            add_squad(world, 1);
            world.player.pos = pt([53.0, 32.0]);
            world.player.aim = -std::f32::consts::FRAC_PI_2;
            let raptor = add_raptor(world, pt([53.0, 48.0]), -std::f32::consts::FRAC_PI_2);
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
        "village" => {
            world.phase = Phase::Village;
            world.plan.back = true;
            world.player.pos = pt(world.tuning.village.start);
        }
        "home" => {
            world.phase = Phase::Village;
            world.plan.back = true;
            world.player.pos = crate::village::home(&world.tuning);
            world.player.aim = std::f32::consts::PI;
        }
        _ => {
            world.phase = Phase::Plan;
        }
    }
}

/// The hunt: the herd at pasture, the raptor at its den with what the last
/// hunt left in it, every squad of the plan on its spot, materials in their
/// patches, and the spears and nets the player takes from the stock. A squad
/// with a bait rule takes a piece of meat, if there is one.
fn hunt(world: &mut World) {
    world.phase = Phase::Hunt;
    let (spears, nets) = crate::village::taken(&world.carry, &world.tuning);
    let stock = &mut world.carry.stock;
    stock.spears -= spears;
    stock.nets -= nets;
    // On an opening hunt the village lends what the stock lacks.
    let lent = world.opening().map_or((0, 0), |h| (h.spears, h.nets));
    world.player.spears = spears.max(lent.0);
    world.player.nets = nets.max(lent.1);
    crate::stock::scatter(world);
    if let Some(h) = world.opening().cloned() {
        opening(world, &h);
    } else {
        add_herd(world);
        let den = pt(world.tuning.valley.den);
        den_hunter(world, den);
        add_groups(world);
    }
    for n in 0..world.plan.fielded {
        add_squad(world, n);
    }
    for squad in &mut world.squads {
        let baits = squad.plan.rules.iter().any(|r| r.then == Then::Bait);
        if baits && world.carry.stock.meat > 0 {
            world.carry.stock.meat -= 1;
            squad.meat = 1;
        }
    }
}

/// An opening hunt's dinosaurs (src/intro.rs): the herd it asks for, its
/// quarry where it says and as easy as it says, and the den's hunter if it is
/// about.
fn opening(world: &mut World, h: &crate::intro::OpeningHunt) {
    world.tuning.hunt.herd = h.herd;
    add_herd(world);
    let den = pt(world.tuning.valley.den);
    let hunter = world.tuning.hunter(world.carry.region);
    if h.quarry == hunter {
        den_hunter(world, h.at.map_or(den, pt));
    } else {
        if h.hunter {
            den_hunter(world, den);
        }
        if let Some(at) = h.at {
            add_group(
                world,
                &crate::regions::Group {
                    species: h.quarry,
                    count: h.count,
                    at,
                    radius: 6.0,
                },
            );
        }
    }
    let ease = Ease {
        pace: h.pace,
        warning: h.warning,
        harm: h.harm,
    };
    for i in 0..world.dinos.len() {
        if world.dinos[i].species != h.quarry {
            continue;
        }
        let full = world.row(h.quarry).health;
        let most = crate::intro::quarry_health(world, h, full);
        // A den's hunter keeps its wounds from the last try, and is no warier
        // for it: losing makes an opening hunt easier, never harder.
        let kept = (h.quarry == hunter)
            .then_some(world.carry.here().raptor_health)
            .flatten();
        let healed = (world.tuning.hunt.heal * most as f32).round() as u32;
        let d = &mut world.dinos[i];
        d.health = kept.map_or(most, |k| (k + healed).clamp(1, most));
        d.max_health = most;
        d.wary = 0.0;
        d.ease = Some(ease);
    }
}

/// The den's hunter at `at`, with what the last hunt left in it.
fn den_hunter(world: &mut World, at: Vec2) {
    let hunter = world.tuning.hunter(world.carry.region);
    let raptor = add_hunter(world, hunter, at, std::f32::consts::PI);
    let t = world.tuning.hunt.clone();
    let carry = world.carry.here();
    let hardy = world.tuning.hardy(world.carry.region);
    let d = &mut world.dinos[raptor];
    d.max_health = ((d.max_health as f32 * hardy).round() as u32).max(1);
    d.health = d.max_health;
    if let Some(health) = carry.raptor_health {
        let healed = (t.heal * d.max_health as f32).round() as u32;
        d.health = (health + healed).clamp(1, d.max_health);
        d.spears = carry.raptor_spears;
    }
    d.wary = (t.wary * carry.raptor_scars as f32).min(t.wary_most);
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

/// The region's other dinosaurs, each group round its own place (M6).
fn add_groups(world: &mut World) {
    let groups = world.tuning.groups(world.carry.region).to_vec();
    for g in &groups {
        add_group(world, g);
    }
}

fn add_group(world: &mut World, g: &crate::regions::Group) {
    let middle = pt(g.at);
    let r = yd(g.radius);
    let row = world.tuning.species.of(g.species).clone();
    // Spread round the middle, so no two start on top of each other.
    let start = world.rng.range_f32(0.0, std::f32::consts::TAU);
    let share = std::f32::consts::TAU / g.count.max(1) as f32;
    for k in 0..g.count {
        let angle = start + share * k as f32 + world.rng.range_f32(-0.3, 0.3) * share;
        let dist = if g.count == 1 {
            0.0
        } else {
            world.rng.range_f32(r * 0.4, r * 0.6)
        };
        let heading = world.rng.range_f32(-3.1, 3.1);
        let pos = middle + Vec2::from_angle(angle) * dist;
        let id = world.ids.next_id();
        let mut dino = Dino::new(id, g.species, pos, heading, &row);
        dino.area = Some((middle, r));
        world.dinos.push(dino);
    }
}

fn add_raptor(world: &mut World, pos: Vec2, heading: f32) -> usize {
    add_hunter(world, Species::Raptor, pos, heading)
}

fn add_hunter(world: &mut World, species: Species, pos: Vec2, heading: f32) -> usize {
    let row = world.tuning.species.of(species).clone();
    let id = world.ids.next_id();
    world.dinos.push(Dino::new(id, species, pos, heading, &row));
    world.dinos.len() - 1
}

/// The roster's squad `n`, with the plan's rules for it, on its spot.
/// Squad `n` of the plan, as the village keeps its crew: its leader and its
/// living members. A squad with none stays home.
fn add_squad(world: &mut World, n: usize) {
    let tuning = world.tuning.squads.clone();
    let (Some(roster), Some(plan)) = (tuning.roster.get(n), world.plan.squads.get(n)) else {
        return;
    };
    let mut roster = roster.clone();
    if let Some(crew) = world.carry.crews.get(n) {
        roster.leader = crew.leader.clone();
        roster.members = crew.members;
    }
    if roster.members == 0 {
        return;
    }
    let plan = plan.clone();
    let id = world.ids.next_id();
    let mut squad = Squad::new(id, &roster, plan, &tuning, &mut world.ids);
    squad.crew = n;
    world.squads.push(squad);
}
