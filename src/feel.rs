//! How a hunt feels: dust and stones when a trap lands, a shake of the view
//! for the heavy ones, flecks and a flash on a wounded dinosaur, a puff when
//! one falls, sparks off armor, and dust kicked up by a charge. All of it is
//! for the eye: it is drawn from small records kept in the state (engine
//! bursts, A65) and changes nothing a hunt decides. The shake moves the view
//! by whole pixels only, so the walk stays smooth (camera.rs).

use engine::prelude::*;
use engine::{Burst, Emitter};
use serde::{Deserialize, Serialize};

use crate::dinos::State;
use crate::{Event, World, rect_of, steps};

/// What a hunt shows on top of what happens.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Feel {
    pub bursts: Vec<Burst>,
    /// Steps of shake left, and its size in whole pixels at the start.
    pub shake: u32,
    pub shake_size: u32,
    /// Dinosaurs lit up by a wound: their id and the steps left.
    pub flashes: Vec<(u32, u32)>,
    /// Tyrants that have roared this hunt, by id: one roar each, when it
    /// first comes for someone.
    #[serde(default)]
    pub roared: Vec<u32>,
}

/// Steps a wounded dinosaur stays lit.
pub const FLASH: u32 = 6;

const DUST: Emitter = Emitter {
    count: 70,
    life: 54,
    speed: 72.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: std::f32::consts::TAU,
    gravity: -14.0,
    size: 4.0,
    color: Color::rgba(0xe0, 0xd2, 0xae, 210),
    fade: true,
};

const STONES: Emitter = Emitter {
    count: 14,
    life: 30,
    speed: 60.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: 2.4,
    gravity: 220.0,
    size: 2.0,
    color: Color::rgba(0x6e, 0x66, 0x5a, 255),
    fade: false,
};

const FLECKS: Emitter = Emitter {
    count: 7,
    life: 16,
    speed: 40.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: 2.0,
    gravity: 160.0,
    size: 1.5,
    color: Color::rgba(0x9a, 0x2e, 0x24, 230),
    fade: true,
};

const SPARKS: Emitter = Emitter {
    count: 6,
    life: 10,
    speed: 70.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: std::f32::consts::TAU,
    gravity: 0.0,
    size: 1.0,
    color: Color::rgba(0xf4, 0xe8, 0xc8, 255),
    fade: true,
};

const PUFF: Emitter = Emitter {
    count: 22,
    life: 36,
    speed: 26.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: std::f32::consts::TAU,
    gravity: -6.0,
    size: 2.5,
    color: Color::rgba(0xb3, 0xa0, 0x7e, 140),
    fade: true,
};

/// The tyrant's roar: dust blown out all round from where it stands.
const ROAR: Emitter = Emitter {
    count: 72,
    life: 34,
    speed: 150.0,
    angle: 0.0,
    spread: std::f32::consts::TAU,
    gravity: 0.0,
    size: 3.5,
    color: Color::rgba(0xc8, 0xb4, 0x8c, 150),
    fade: true,
};

const KICK: Emitter = Emitter {
    count: 4,
    life: 20,
    speed: 14.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: std::f32::consts::PI,
    gravity: -4.0,
    size: 2.0,
    color: Color::rgba(0xb3, 0xa0, 0x7e, 120),
    fade: true,
};

impl Feel {
    fn burst(&mut self, emitter: Emitter, pos: Vec2, tick: u32) {
        let seed = self.bursts.len() as u32 * 7919 + pos.x as u32 * 31 + pos.y as u32;
        self.bursts.push(Burst::new(emitter, pos, tick, seed));
    }

    fn shake(&mut self, size: u32, seconds: f32) {
        if size >= self.shake_size || self.shake == 0 {
            self.shake_size = size;
            self.shake = steps(seconds);
        }
    }

    /// True while the dinosaur `id` is lit by a wound.
    pub fn flashing(&self, id: u32) -> bool {
        self.flashes.iter().any(|&(d, left)| d == id && left > 0)
    }

    /// The view's shake this step, in whole pixels, which eases to nothing.
    pub fn offset(&self, tick: u32) -> Vec2 {
        if self.shake == 0 || self.shake_size == 0 {
            return Vec2::ZERO;
        }
        let full = steps(0.5).max(1);
        let size = (self.shake_size * self.shake.min(full)).div_ceil(full) as i32;
        // A fixed walk round the eight neighbours, two steps on each.
        const WAY: [(i32, i32); 8] = [
            (1, 0),
            (-1, 1),
            (0, -1),
            (1, 1),
            (-1, 0),
            (1, -1),
            (0, 1),
            (-1, -1),
        ];
        let (x, y) = WAY[(tick / 2 % 8) as usize];
        vec2((x * size) as f32, (y * size) as f32)
    }
}

/// What this step's events show, and the dust under a charge.
pub fn react(world: &mut World, events: &[Event]) {
    let tick = world.tick;
    let mut feel = std::mem::take(&mut world.feel);
    for e in events {
        match e {
            Event::TrapLanded { trap, .. } => {
                let Some(t) = world.tuning.traps.get(*trap) else {
                    continue;
                };
                let zone = rect_of(t.zone);
                let mut at: Vec<Vec2> = world
                    .traps
                    .get(*trap)
                    .map(|x| x.lands.iter().take(4).copied().collect())
                    .unwrap_or_default();
                if at.is_empty() {
                    at.push(zone.center());
                }
                for &p in &at {
                    feel.burst(DUST, p, tick);
                }
                if t.crew > 0 {
                    // Rock and timber from above: stones and a jolt.
                    for &p in &at {
                        feel.burst(STONES, p, tick);
                    }
                    feel.shake(if t.crew >= 4 { 3 } else { 2 }, 0.45);
                } else {
                    feel.shake(1, 0.3);
                }
            }
            Event::DinoHurt { dino, .. } => {
                if let Some(d) = world.dinos.iter().find(|d| d.id == *dino) {
                    feel.burst(FLECKS, d.pos - vec2(0.0, 4.0), tick);
                    feel.flashes.retain(|&(x, _)| x != *dino);
                    feel.flashes.push((*dino, FLASH));
                }
            }
            Event::DinoKilled { dino, .. } => {
                if let Some(d) = world.dinos.iter().find(|d| d.id == *dino) {
                    feel.burst(PUFF, d.pos, tick);
                }
            }
            Event::SpearGlanced { dino } => {
                if let Some(d) = world.dinos.iter().find(|d| d.id == *dino) {
                    feel.burst(SPARKS, d.pos - vec2(0.0, 4.0), tick);
                }
            }
            Event::PlayerHurt { .. } => feel.shake(1, 0.25),
            Event::PlayerDodged => {
                let p = &world.player;
                feel.burst(KICK, p.pos - p.dodge_way * 3.0 + vec2(0.0, 2.0), tick);
            }
            _ => {}
        }
    }
    // A tyrant roars the first time it comes for someone: dust blown out
    // round it and a long shake.
    for d in &world.dinos {
        if d.species == crate::dinos::Species::Tyrant
            && d.alive()
            && matches!(d.state, State::Chase | State::Telegraph)
            && !feel.roared.contains(&d.id)
        {
            feel.roared.push(d.id);
            feel.burst(ROAR, d.pos, tick);
            feel.shake(2, 0.8);
        }
    }
    // A hunter running kicks up a little dust at the heels.
    if tick.is_multiple_of(6) && world.player.sprinting {
        let p = &world.player;
        feel.burst(KICK, p.pos + vec2(0.0, 2.0) - p.facing() * 3.0, tick);
    }
    // A charge or a lunge kicks up dust behind it.
    if tick.is_multiple_of(5) {
        for d in &world.dinos {
            if d.alive() && d.state == State::Lunge {
                feel.burst(KICK, d.pos - d.facing() * 6.0, tick);
            }
        }
    }
    world.feel = feel;
}

/// One step older: finished bursts go, the shake and the flashes wear off.
pub fn step(feel: &mut Feel, tick: u32) {
    feel.bursts.retain(|b| !b.finished(tick));
    feel.shake = feel.shake.saturating_sub(1);
    if feel.shake == 0 {
        feel.shake_size = 0;
    }
    for f in &mut feel.flashes {
        f.1 = f.1.saturating_sub(1);
    }
    feel.flashes.retain(|f| f.1 > 0);
}

/// The bursts, in world coordinates.
pub fn draw(feel: &Feel, tick: u32, d: &mut DrawList) {
    for b in &feel.bursts {
        b.draw(d, tick);
    }
}
