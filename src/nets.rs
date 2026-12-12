//! The net trap (design, "Traps", M3): a net crafted in the village, carried
//! into the hunt and laid on the ground by the player, 1 or the middle button.
//! The first dinosaur to walk onto it is tangled: held where it is, unharmed,
//! for `hold`, and then it tears free and the net is lost. A net laid and not
//! sprung, or on a dinosaur that died in it, is brought home after a win.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::dinos::{self, State};
use crate::noise::NoiseKind;
use crate::{Event, World, steps, yd};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NetTuning {
    /// Yards ahead of the player it is laid.
    pub reach: f32,
    /// Yards across, from its middle.
    pub radius: f32,
    /// Seconds it holds what it caught.
    pub hold: f32,
    pub noise: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Net {
    pub pos: Vec2,
    /// The dinosaur in it.
    pub caught: Option<u32>,
}

/// The player lays a net, if they carry one.
pub fn lay(world: &mut World, events: &mut Vec<Event>) {
    if world.player.nets == 0 || world.player.down {
        return;
    }
    let t = world.tuning.nets.clone();
    let at = world.player.pos + world.player.facing() * yd(t.reach);
    let b = world.tuning.valley.bounds();
    if !b.contains(at) || crate::valley::blocked(&world.tuning.valley, at, yd(1.0)) {
        return;
    }
    world.player.nets -= 1;
    world.nets.push(Net {
        pos: at,
        caught: None,
    });
    world
        .noises
        .player(world.player.pos, t.noise, NoiseKind::Throw);
    events.push(Event::NetLaid);
}

/// Nets catch what walks onto them; a caught dinosaur that is up again tears
/// free.
pub fn step(world: &mut World, events: &mut Vec<Event>) {
    let t = world.tuning.nets.clone();
    let mut nets = std::mem::take(&mut world.nets);
    nets.retain_mut(|net| match net.caught {
        Some(id) => {
            let Some(d) = world.dinos.iter().find(|d| d.id == id) else {
                return false;
            };
            net.pos = d.pos;
            if d.alive() && d.state != State::Stunned {
                events.push(Event::NetTorn { dino: id });
                return false;
            }
            true
        }
        None => {
            let hit = world.dinos.iter().position(|d| {
                d.alive()
                    && d.state != State::Stunned
                    && d.pos.distance(net.pos)
                        <= yd(t.radius) + world.tuning.species.of(d.species).radius() * 0.5
            });
            if let Some(i) = hit {
                let d = &mut world.dinos[i];
                dinos::tangle(d, steps(t.hold), events);
                net.caught = Some(d.id);
                net.pos = d.pos;
                events.push(Event::NetCaught { dino: d.id });
            }
            true
        }
    });
    world.nets = nets;
}

/// The nets, laid or over what they caught.
pub fn draw(world: &World, d: &mut DrawList) {
    for (i, net) in world.nets.iter().enumerate() {
        if net.caught.is_none() {
            mesh(world, i, d);
        }
    }
}

/// A net with a dinosaur in it, drawn over the dinosaur.
pub fn draw_caught(world: &World, d: &mut DrawList) {
    for (i, net) in world.nets.iter().enumerate() {
        if net.caught.is_some() {
            mesh(world, i, d);
        }
    }
}

/// A net's square and its mesh.
fn mesh(world: &World, i: usize, d: &mut DrawList) {
    let net = &world.nets[i];
    let r = yd(world.tuning.nets.radius);
    let color = if net.caught.is_some() {
        Color::hex(0xe8dcb0)
    } else {
        Color::hex(0xc8b888).with_alpha(170)
    };
    let id = i as u32;
    let corners = [
        net.pos + vec2(-r, -r),
        net.pos + vec2(r, -r),
        net.pos + vec2(r, r),
        net.pos + vec2(-r, r),
    ];
    d.stroke(&corners, 1.0, color).closed().tag("net", id);
    for k in 1..4 {
        let f = k as f32 / 4.0 * 2.0 - 1.0;
        d.line(net.pos + vec2(f * r, -r), net.pos + vec2(f * r, r), color)
            .tag("net", id);
        d.line(net.pos + vec2(-r, f * r), net.pos + vec2(r, f * r), color)
            .tag("net", id);
    }
}
