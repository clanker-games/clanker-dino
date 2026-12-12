//! Terrain traps: free, part of the valley, and sprung by a squad (design,
//! "Traps"). M1 had the boulders on the ravine's lip; M2 adds a deadfall, a
//! log over the gap north of the pasture that takes a crew of three, so a
//! squad's size decides which trap it can spring.
//!
//! A squad whose rule says spring a trap goes to the nearest ready trap within
//! `trap_range` of its spot that its living members can crew. With the crew
//! at the trap it heaves, the trap falls, and when it lands everything in its
//! zone is hit: a dinosaur hurt and stunned, a villager killed, the player
//! knocked. Each trap springs once a hunt.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::dinos;
use crate::noise::NoiseKind;
use crate::player;
use crate::{Event, World, pt, rect_of, steps, yd};

/// How a trap looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Boulders,
    Log,
    /// A covered pit (M6): no crew springs it. The first dinosaur at least
    /// `big` yards long to walk onto it falls in, hurt and held; anything
    /// lighter walks over it.
    Pit,
}

/// A trap's row in `tuning.toml`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrapTuning {
    pub name: String,
    pub kind: Kind,
    /// Where the crew pushes, in yards; they spring it from within `reach`.
    pub at: [f32; 2],
    pub reach: f32,
    /// Living members it takes. A squad with fewer cannot spring it.
    pub crew: u32,
    pub heave: f32,
    pub fall: f32,
    /// What it hits when it lands, a rect in yards.
    pub zone: [f32; 4],
    pub harm: u32,
    pub harm_player: u32,
    pub stun: f32,
    pub noise: f32,
    /// Boulders in the pile; a log is one.
    pub count: u32,
    /// A pit's least length, in yards, of what falls in.
    #[serde(default)]
    pub big: f32,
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
pub struct Trap {
    pub stage: Stage,
    /// Where each piece lands, picked when it goes.
    pub lands: Vec<Vec2>,
}

impl Default for Trap {
    fn default() -> Self {
        Trap::new()
    }
}

impl Trap {
    pub fn new() -> Trap {
        Trap {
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

/// The traps of the tuning, all ready.
pub fn fresh(tuning: &[TrapTuning]) -> Vec<Trap> {
    tuning.iter().map(|_| Trap::new()).collect()
}

/// The nearest ready trap to `spot`, within `range` pixels, that `crew`
/// living members can spring.
pub fn for_squad(world: &World, spot: Vec2, range: f32, crew: u32) -> Option<usize> {
    world
        .tuning
        .traps
        .iter()
        .enumerate()
        .filter(|(i, t)| {
            t.kind != Kind::Pit
                && world.traps.get(*i).is_some_and(Trap::ready)
                && t.crew <= crew
                && pt(t.at).distance(spot) <= range
        })
        .min_by(|a, b| {
            pt(a.1.at)
                .distance(spot)
                .total_cmp(&pt(b.1.at).distance(spot))
        })
        .map(|(i, _)| i)
}

/// A squad with its crew at the trap starts to push.
pub fn heave(world: &mut World, trap: usize, squad: u32, events: &mut Vec<Event>) {
    let Some(t) = world.tuning.traps.get(trap) else {
        return;
    };
    let left = steps(t.heave);
    if !world.traps.get(trap).is_some_and(Trap::ready) {
        return;
    }
    world.traps[trap].stage = Stage::Heaving { left, squad };
    events.push(Event::TrapSprung { squad, trap });
}

/// One step of every trap: the heave, the fall, and where it lands.
pub fn step(world: &mut World, events: &mut Vec<Event>) {
    for i in 0..world.traps.len().min(world.tuning.traps.len()) {
        step_trap(world, i, events);
    }
}

fn step_trap(world: &mut World, i: usize, events: &mut Vec<Event>) {
    let t = world.tuning.traps[i].clone();
    if t.kind == Kind::Pit {
        if world.traps[i].ready() {
            pit(world, i, &t, events);
        }
        return;
    }
    match world.traps[i].stage {
        Stage::Heaving { left: 0, .. } => {
            let zone = rect_of(t.zone);
            world.traps[i].lands = match t.kind {
                Kind::Log | Kind::Pit => vec![zone.center()],
                Kind::Boulders => (0..t.count)
                    .map(|_| {
                        vec2(
                            world.rng.range_f32(zone.x, zone.right()),
                            world.rng.range_f32(zone.y, zone.bottom()),
                        )
                    })
                    .collect(),
            };
            world.traps[i].stage = Stage::Falling {
                left: steps(t.fall),
            };
        }
        Stage::Heaving { left, squad } => {
            world.traps[i].stage = Stage::Heaving {
                left: left - 1,
                squad,
            };
        }
        Stage::Falling { left: 0 } => {
            world.traps[i].stage = Stage::Spent;
            land(world, i, &t, events);
        }
        Stage::Falling { left } => {
            world.traps[i].stage = Stage::Falling { left: left - 1 };
        }
        Stage::Ready | Stage::Spent => {}
    }
}

/// Whether a round body of `radius` at `pos` is under the zone.
pub fn under(zone: Rect, pos: Vec2, radius: f32) -> bool {
    let near = vec2(
        pos.x.clamp(zone.x, zone.right()),
        pos.y.clamp(zone.y, zone.bottom()),
    );
    near.distance(pos) <= radius
}

/// A ready pit: the first big dinosaur over it falls in.
fn pit(world: &mut World, trap: usize, t: &TrapTuning, events: &mut Vec<Event>) {
    let zone = rect_of(t.zone);
    let fell = world.dinos.iter().position(|d| {
        let row = world.tuning.species.of(d.species);
        d.alive() && row.length >= t.big && zone.contains(d.pos)
    });
    let Some(i) = fell else { return };
    let row = world.tuning.species.of(world.dinos[i].species).clone();
    let from = world.dinos[i].pos;
    world.traps[trap].stage = Stage::Spent;
    world.traps[trap].lands = vec![from];
    dinos::crush(
        &mut world.dinos[i],
        &row,
        (t.harm, t.stun, from),
        &mut world.noises,
        events,
    );
    world.noises.world(from, t.noise, NoiseKind::Trap);
    events.push(Event::TrapLanded {
        trap,
        dinos: 1,
        player: false,
        members: 0,
    });
}

fn land(world: &mut World, trap: usize, t: &TrapTuning, events: &mut Vec<Event>) {
    let zone = rect_of(t.zone);
    let from = pt(t.at);
    let mut dinos_hit = 0;
    for i in 0..world.dinos.len() {
        let row = world.tuning.species.of(world.dinos[i].species).clone();
        if world.dinos[i].alive() && under(zone, world.dinos[i].pos, row.radius()) {
            dinos_hit += 1;
            dinos::crush(
                &mut world.dinos[i],
                &row,
                (t.harm, t.stun, from),
                &mut world.noises,
                events,
            );
        }
    }
    let player_hit = !world.player.down && under(zone, world.player.pos, player::RADIUS);
    if player_hit {
        let tp = world.tuning.player.clone();
        player::hurt(&mut world.player, &tp, t.harm_player, from, events);
    }
    let killed: Vec<u32> = world
        .squads
        .iter()
        .flat_map(|s| s.members.iter())
        .filter(|m| m.alive && m.on_field && under(zone, m.pos, crate::squads::RADIUS))
        .map(|m| m.id)
        .collect();
    let members = killed.len() as u32;
    for id in killed {
        crate::squads::kill_member(world, id, events);
    }
    world.noises.world(zone.center(), t.noise, NoiseKind::Trap);
    events.push(Event::TrapLanded {
        trap,
        dinos: dinos_hit,
        player: player_hit,
        members,
    });
}

fn boulder(d: &mut DrawList, at: Vec2, r: f32, i: u32) {
    d.ellipse(at + vec2(1.5, 2.5), r, r * 0.7, Color::BLACK)
        .blend(Blend::Darker)
        .tag("boulder", i);
    d.sprite("trap_boulder", at).frame(i % 3).tag("boulder", i);
}

/// The trap's log: the sprite is 11 yards long, as long as the log zones.
fn log(d: &mut DrawList, at: Vec2, _length: f32, id: u32) {
    d.ellipse(at + vec2(1.5, 3.0), yd(5.5), 3.0, Color::BLACK)
        .blend(Blend::Darker)
        .tag("log", id);
    d.sprite("trap_log", at).tag("log", id);
}

/// The pit, covered: earth and branches laid over it, a few leaves.
fn covered(d: &mut DrawList, zone: Rect, id: u32) {
    d.rect(zone, Color::hex(0x4a3426).with_alpha(170))
        .tag("pit", id);
    let mut k = 0;
    let mut y = zone.y + 3.0;
    while y < zone.bottom() - 1.0 {
        let mut x = zone.x + 4.0 + if k % 2 == 0 { 0.0 } else { 3.0 };
        while x < zone.right() - 2.0 {
            let h = crate::scenery::hash(x as i32, y as i32, 515);
            let sprite = if h.is_multiple_of(5) {
                "fernlet"
            } else {
                "twig"
            };
            d.sprite(sprite, vec2(x, y)).frame(h % 2).tag("pit", id);
            x += 7.0;
        }
        y += 5.0;
        k += 1;
    }
}

/// The pit, open: a dark hole with its edge broken in.
fn open(d: &mut DrawList, zone: Rect, id: u32) {
    d.rect(zone, Color::hex(0x2e2119)).tag("pit", id);
    d.rect(
        Rect::new(zone.x + 2.0, zone.y + 3.0, zone.w - 4.0, zone.h - 4.0),
        Color::hex(0x1b1a1f),
    )
    .tag("pit", id);
    d.rect(Rect::new(zone.x, zone.y, zone.w, 2.0), Color::hex(0x6b4c34))
        .tag("pit", id);
}

/// Each trap: ready on its lip, falling, or landed; its zone while tuning.
pub fn draw(world: &World, d: &mut DrawList) {
    for (i, (trap, t)) in world.traps.iter().zip(&world.tuning.traps).enumerate() {
        let at = pt(t.at);
        let zone = rect_of(t.zone);
        let r = yd(1.0);
        let shake = match trap.stage {
            Stage::Heaving { left, .. } if left % 6 < 3 => 1.0,
            Stage::Heaving { .. } => -1.0,
            _ => 0.0,
        };
        match (t.kind, trap.stage) {
            (Kind::Pit, Stage::Ready) => covered(d, zone, i as u32),
            (Kind::Pit, _) => open(d, zone, i as u32),
            (Kind::Boulders, Stage::Ready | Stage::Heaving { .. }) => {
                for n in 0..t.count {
                    let col = n % 3;
                    let row = n / 3;
                    let p = at
                        + vec2(
                            (col as f32 - 1.0) * r * 2.0 + shake,
                            -(row as f32) * r * 1.6,
                        );
                    boulder(d, p, r, n);
                }
            }
            (Kind::Log, Stage::Ready | Stage::Heaving { .. }) => {
                log(d, at + vec2(shake, 0.0), zone.w, i as u32);
            }
            (_, Stage::Falling { left }) => {
                let total = steps(t.fall).max(1) as f32;
                let k = 1.0 - left as f32 / total;
                for (n, land) in trap.lands.iter().enumerate() {
                    let p = at + (*land - at) * k;
                    match t.kind {
                        Kind::Boulders => boulder(d, p, r, n as u32),
                        Kind::Log => log(d, p, zone.w, i as u32),
                        Kind::Pit => {}
                    }
                }
            }
            (_, Stage::Spent) => {
                for (n, land) in trap.lands.iter().enumerate() {
                    match t.kind {
                        Kind::Boulders => boulder(d, *land, r, n as u32),
                        Kind::Log => log(d, *land, zone.w, i as u32),
                        Kind::Pit => {}
                    }
                }
            }
        }
        if world.tuning.show_rings {
            d.rect_outline(zone, Color::hex(0xe0a040).with_alpha(140))
                .tag("trap_zone", i as u32);
        }
        d.debug().rect_outline(zone, Color::hex(0xe0a040));
    }
}
