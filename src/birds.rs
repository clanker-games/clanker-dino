//! Small birds in the grass of each valley. A flock pecks where it lands and
//! takes off all at once when a hunter, a squad member or a dinosaur comes
//! close, flying away from it, then comes down again further off. They are
//! for the eye and for a tell: a flock going up off screen says something
//! walks there. They use a generator of their own, not the hunt's, so they
//! change nothing a hunt decides.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{World, valley, yd};

/// Flocks in a valley, and birds in each, at most.
pub const FLOCKS: usize = 5;
pub const FLOCK_SIZE: u32 = 5;
/// Yards at which a body puts a flock up; a big dinosaur from further off.
pub const SHY: f32 = 9.0;
pub const SHY_BIG: f32 = 14.0;
/// Pixels a second in the air, and the height they fly at.
const SPEED: f32 = 70.0;
const HIGH: f32 = 18.0;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bird {
    pub pos: Vec2,
    pub vel: Vec2,
    /// Pixels above the ground.
    pub z: f32,
    pub flock: u32,
    /// Steps left in the air; 0 when it is down.
    pub air: u32,
}

impl Bird {
    pub fn flying(&self) -> bool {
        self.air > 0 || self.z > 0.0
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Birds {
    pub rng: Option<Rng>,
    pub birds: Vec<Bird>,
}

/// The flocks of a new hunt, on open ground away from where the hunter
/// starts.
pub fn spawn(world: &mut World, seed: u64) {
    let mut rng = Rng::new(seed ^ 0xb1d5_b1d5_b1d5_b1d5);
    let v = &world.tuning.valley;
    let size = vec2(yd(v.width), yd(v.height));
    let start = world.player.pos;
    let mut birds = Vec::new();
    let mut flock = 0;
    for _ in 0..FLOCKS * 8 {
        if flock as usize == FLOCKS {
            break;
        }
        let at = vec2(
            yd(8.0) + rng.f32() * (size.x - yd(16.0)),
            yd(8.0) + rng.f32() * (size.y - yd(16.0)),
        );
        if at.distance(start) < yd(25.0) || valley::blocked(v, at, yd(3.0)) || v.in_mire(at) {
            continue;
        }
        let n = 3 + rng.u32() % (FLOCK_SIZE - 2);
        for _ in 0..n {
            let off = vec2(rng.f32() - 0.5, rng.f32() - 0.5) * yd(4.0);
            birds.push(Bird {
                pos: at + off,
                vel: Vec2::ZERO,
                z: 0.0,
                flock,
                air: 0,
            });
        }
        flock += 1;
    }
    world.birds = Birds {
        rng: Some(rng),
        birds,
    };
}

/// One step: a flock with something close goes up, birds in the air fly on
/// and come down when their time is up.
pub fn step(world: &mut World) {
    let Some(mut rng) = world.birds.rng.take() else {
        return;
    };
    let mut threats: Vec<(Vec2, f32)> = Vec::new();
    if !world.player.down {
        threats.push((world.player.pos, yd(SHY)));
    }
    for s in &world.squads {
        for m in &s.members {
            if m.alive && m.on_field {
                threats.push((m.pos, yd(SHY)));
            }
        }
    }
    for d in &world.dinos {
        if d.alive() {
            let big = world.row(d.species).length >= 5.5;
            threats.push((d.pos, yd(if big { SHY_BIG } else { SHY })));
        }
    }
    let birds = &mut world.birds.birds;
    // Which resting flocks are startled, and away from what.
    let mut up: Vec<(u32, Vec2)> = Vec::new();
    for b in birds.iter().filter(|b| !b.flying()) {
        if up.iter().any(|u| u.0 == b.flock) {
            continue;
        }
        if let Some((from, _)) = threats.iter().find(|(p, r)| p.distance(b.pos) < *r) {
            up.push((b.flock, *from));
        }
    }
    let v = &world.tuning.valley;
    let bounds = v.bounds();
    for b in birds.iter_mut() {
        if let Some((_, from)) = up.iter().find(|u| u.0 == b.flock) {
            let away = (b.pos - *from).normalized();
            let away = if away == Vec2::ZERO {
                vec2(1.0, 0.0)
            } else {
                away
            };
            let turn = (rng.f32() - 0.5) * 0.8;
            let dir = Vec2::from_angle(away.angle() + turn);
            b.vel = dir * SPEED * (0.85 + 0.3 * rng.f32());
            b.air = crate::steps(2.5 + 2.0 * rng.f32());
        }
        if !b.flying() {
            continue;
        }
        b.pos += b.vel * DT;
        if b.air > 0 {
            b.air -= 1;
            b.z = (b.z + 40.0 * DT).min(HIGH);
            if b.air == 0
                && (valley::blocked(v, b.pos, yd(1.0))
                    || v.in_mire(b.pos)
                    || !bounds.contains(b.pos))
            {
                // Nowhere to come down yet: a little longer up.
                b.air = crate::steps(0.5);
            }
        } else {
            b.z = (b.z - 30.0 * DT).max(0.0);
            b.vel *= 0.94;
            if b.z == 0.0 {
                b.vel = Vec2::ZERO;
            }
        }
    }
    // Birds that flew right out of the valley are gone.
    let margin = yd(20.0);
    birds.retain(|b| {
        b.pos.x > bounds.x - margin
            && b.pos.y > bounds.y - margin
            && b.pos.x < bounds.x + bounds.w + margin
            && b.pos.y < bounds.y + bounds.h + margin
    });
    world.birds.rng = Some(rng);
}

const INK: Color = Color::hex(0x2a2420);
const BACK: Color = Color::hex(0x6e5238);
const BELLY: Color = Color::hex(0xc8b08a);

fn whole(p: Vec2) -> Vec2 {
    vec2(p.x.round(), p.y.round())
}

/// Birds on the ground, under everything else that moves.
pub fn draw_down(world: &World, d: &mut DrawList) {
    for (i, b) in world.birds.birds.iter().enumerate() {
        if b.flying() {
            continue;
        }
        // Each faces right or left, and pecks now and then: the head dips.
        let peck = ((world.tick / 9 + i as u32 * 7) % 11) < 2;
        let at = whole(b.pos);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let tag = i as u32;
        d.ellipse(
            at + vec2(0.0, 2.0),
            3.0,
            1.2,
            Color::hex(0x000000).with_alpha(50),
        )
        .tag("bird_shadow", tag);
        d.rect(Rect::new(at.x - 2.0, at.y - 1.0, 5.0, 3.0), BACK)
            .tag("bird", tag);
        d.rect(Rect::new(at.x - 1.0, at.y + 1.0, 3.0, 1.0), BELLY)
            .tag("bird", tag);
        d.rect(
            Rect::new(at.x - 3.0 * side - 0.5, at.y - 1.0, 1.0, 1.0),
            INK,
        )
        .tag("bird", tag);
        let head = at + vec2(3.0 * side - 1.0, if peck { 0.0 } else { -2.0 });
        d.rect(Rect::new(head.x, head.y, 2.0, 2.0), INK)
            .tag("bird", tag);
    }
}

/// Birds in the air, over everything, with a shadow on the ground.
pub fn draw_up(world: &World, d: &mut DrawList) {
    for (i, b) in world.birds.birds.iter().enumerate() {
        if !b.flying() {
            continue;
        }
        let tag = i as u32;
        d.ellipse(whole(b.pos), 3.0, 1.2, Color::hex(0x000000).with_alpha(60))
            .tag("bird_shadow", tag);
        let body = whole(b.pos - vec2(0.0, b.z));
        let flap = (world.tick / 3 + i as u32).is_multiple_of(2);
        let wing = if flap { -3.0 } else { 2.0 };
        d.stroke(
            &[
                body + vec2(-5.0, wing),
                body + vec2(-2.0, 0.0),
                body + vec2(2.0, 0.0),
                body + vec2(5.0, wing),
            ],
            1.5,
            INK,
        )
        .tag("bird", tag);
        d.rect(Rect::new(body.x - 1.0, body.y - 1.0, 3.0, 3.0), BACK)
            .tag("bird", tag);
    }
}
