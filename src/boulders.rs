//! The boulders on the ravine's north lip: M1's one trap (design, "Traps").
//! A squad whose rule says spring it goes to the pile; with its crew there it
//! heaves, the boulders fall, and when they land everything in the zone on the
//! ravine's floor is hit: a dinosaur hurt and stunned, a villager killed, the
//! player knocked. It springs once a hunt.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::dinos;
use crate::noise::NoiseKind;
use crate::player;
use crate::{Event, World, pt, rect_of, steps, yd};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BouldersTuning {
    pub pile: [f32; 2],
    pub reach: f32,
    pub crew: u32,
    pub heave: f32,
    pub fall: f32,
    pub zone: [f32; 4],
    pub harm: u32,
    pub harm_player: u32,
    pub stun: f32,
    pub noise: f32,
    pub count: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    Ready,
    /// A squad is pushing: steps left, and the squad.
    Heaving {
        left: u32,
        squad: u32,
    },
    Falling {
        left: u32,
    },
    Spent,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Boulders {
    pub stage: Stage,
    /// Where each boulder lands, picked when they go.
    pub lands: Vec<Vec2>,
}

impl Default for Boulders {
    fn default() -> Self {
        Boulders::new()
    }
}

impl Boulders {
    pub fn new() -> Boulders {
        Boulders {
            stage: Stage::Ready,
            lands: Vec::new(),
        }
    }

    pub fn ready(&self) -> bool {
        self.stage == Stage::Ready
    }

    pub fn heaving_by(&self, squad: u32) -> bool {
        matches!(self.stage, Stage::Heaving { squad: s, .. } if s == squad)
    }
}

/// A squad with its crew at the pile starts to push.
pub fn heave(world: &mut World, squad: u32, events: &mut Vec<Event>) {
    if !world.boulders.ready() {
        return;
    }
    world.boulders.stage = Stage::Heaving {
        left: steps(world.tuning.boulders.heave),
        squad,
    };
    events.push(Event::TrapSprung { squad });
}

/// One step of the boulders: the heave, the fall, and where they land.
pub fn step(world: &mut World, events: &mut Vec<Event>) {
    let t = world.tuning.boulders.clone();
    match world.boulders.stage {
        Stage::Heaving { left: 0, .. } => {
            let zone = rect_of(t.zone);
            world.boulders.lands = (0..t.count)
                .map(|_| {
                    vec2(
                        world.rng.range_f32(zone.x, zone.right()),
                        world.rng.range_f32(zone.y, zone.bottom()),
                    )
                })
                .collect();
            world.boulders.stage = Stage::Falling {
                left: steps(t.fall),
            };
        }
        Stage::Heaving { left, squad } => {
            world.boulders.stage = Stage::Heaving {
                left: left - 1,
                squad,
            };
        }
        Stage::Falling { left: 0 } => {
            world.boulders.stage = Stage::Spent;
            land(world, &t, events);
        }
        Stage::Falling { left } => {
            world.boulders.stage = Stage::Falling { left: left - 1 };
        }
        Stage::Ready | Stage::Spent => {}
    }
}

/// Whether a round body of `radius` at `pos` is under the zone.
fn under(zone: Rect, pos: Vec2, radius: f32) -> bool {
    let near = vec2(
        pos.x.clamp(zone.x, zone.right()),
        pos.y.clamp(zone.y, zone.bottom()),
    );
    near.distance(pos) <= radius
}

fn land(world: &mut World, t: &BouldersTuning, events: &mut Vec<Event>) {
    let zone = rect_of(t.zone);
    let mut dinos_hit = 0;
    for i in 0..world.dinos.len() {
        let row = world.tuning.species.of(world.dinos[i].species).clone();
        if world.dinos[i].alive() && under(zone, world.dinos[i].pos, row.radius()) {
            dinos_hit += 1;
            dinos::crush(
                &mut world.dinos[i],
                &row,
                (t.harm, t.stun, pt(t.pile)),
                &mut world.noises,
                events,
            );
        }
    }
    let player_hit = !world.player.down && under(zone, world.player.pos, player::RADIUS);
    if player_hit {
        let from = vec2(world.player.pos.x, zone.y - yd(5.0));
        let tp = world.tuning.player.clone();
        player::hurt(&mut world.player, &tp, t.harm_player, from, events);
    }
    let mut members = 0;
    let killed: Vec<u32> = world
        .squads
        .iter()
        .flat_map(|s| s.members.iter())
        .filter(|m| m.alive && m.on_field && under(zone, m.pos, crate::squads::RADIUS))
        .map(|m| m.id)
        .collect();
    for id in killed {
        members += 1;
        crate::squads::kill_member(world, id, events);
    }
    let middle = zone.center();
    world.noises.world(middle, t.noise, NoiseKind::Boulders);
    events.push(Event::BouldersLanded {
        dinos: dinos_hit,
        player: player_hit,
        members,
    });
}

fn boulder(d: &mut DrawList, at: Vec2, r: f32, i: u32) {
    d.circle(at + vec2(1.0, 2.0), r, Color::hex(0x101810).with_alpha(100))
        .tag("boulder", i);
    d.circle(at, r, Color::hex(0x8a8478)).tag("boulder", i);
    d.circle(at + vec2(-r * 0.3, -r * 0.3), r * 0.4, Color::hex(0xa8a294))
        .tag("boulder", i);
}

/// The pile on the lip, the boulders falling, or the rubble on the floor; the
/// zone's outline while tuning.
pub fn draw(world: &World, d: &mut DrawList) {
    let t = &world.tuning.boulders;
    let pile = pt(t.pile);
    let zone = rect_of(t.zone);
    let r = yd(1.0);
    match world.boulders.stage {
        Stage::Ready | Stage::Heaving { .. } => {
            let shake = if let Stage::Heaving { left, .. } = world.boulders.stage {
                if left % 6 < 3 { 1.0 } else { -1.0 }
            } else {
                0.0
            };
            for i in 0..t.count {
                let col = i % 3;
                let row = i / 3;
                let at = pile
                    + vec2(
                        (col as f32 - 1.0) * r * 2.0 + shake,
                        -(row as f32) * r * 1.6,
                    );
                boulder(d, at, r, i);
            }
        }
        Stage::Falling { left } => {
            let total = steps(t.fall).max(1) as f32;
            let k = 1.0 - left as f32 / total;
            for (i, land) in world.boulders.lands.iter().enumerate() {
                let at = pile + (*land - pile) * k;
                boulder(d, at, r, i as u32);
            }
        }
        Stage::Spent => {
            for (i, land) in world.boulders.lands.iter().enumerate() {
                boulder(d, *land, r, i as u32);
            }
        }
    }
    if world.tuning.show_rings {
        d.rect_outline(zone, Color::hex(0xe0a040).with_alpha(140))
            .tag("trap_zone", 0);
    }
    d.debug().rect_outline(zone, Color::hex(0xe0a040));
}
