//! The player: a hunter on foot with spears and a horn, played by hand
//! (design, "The player"). They walk, sprint and dodge on stamina, thrust and
//! throw spears at the pointer, pick spears up by walking over them, and blow
//! the horn that the squads' rules hear. Every move makes its noise.
//!
//! Controls in M1 (docs/plan.md, "Defaults chosen"): arrows or WASD move,
//! Space or Z held sprints, X dodges, the left mouse button thrusts, the right
//! throws, and Shift blows the horn.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::dinos;
use crate::noise::NoiseKind;
use crate::valley;
use crate::{Event, World, steps, yd};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayerTuning {
    /// Yards a second along an axis, and an axis on a diagonal: each a whole
    /// number of pixels a second that steps on an even beat (see `beat_move`).
    pub walk: f32,
    pub walk_diagonal: f32,
    pub sprint: f32,
    pub sprint_diagonal: f32,
    pub dodge_speed: f32,
    pub dodge_diagonal: f32,
    pub dodge_time: f32,
    pub dodge_safe: f32,
    pub dodge_gap: f32,
    pub stamina: f32,
    pub sprint_cost: f32,
    pub dodge_cost: f32,
    pub regain: f32,
    pub regain_after: f32,
    pub health: u32,
    pub hurt_safe: f32,
    pub knock: f32,
    pub knock_time: f32,
    pub stride_walk: f32,
    pub stride_sprint: f32,
    pub noise_walk: f32,
    pub noise_sprint: f32,
    pub noise_dodge: f32,
    pub spears: u32,
    pub thrust_reach: f32,
    pub thrust_arc: f32,
    pub thrust_harm: u32,
    pub thrust_gap: f32,
    pub open_bonus: u32,
    pub throw_range: f32,
    pub throw_speed: f32,
    pub throw_harm: u32,
    pub throw_gap: f32,
    pub noise_throw: f32,
    pub spear_break: f32,
    pub pickup: f32,
    pub noise_horn: f32,
    pub horn_hold: f32,
    pub horn_gap: f32,
}

/// The player's body radius, in pixels.
pub const RADIUS: f32 = 3.5;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Player {
    pub pos: Vec2,
    /// Radians: where they aim, toward the pointer.
    pub aim: f32,
    pub health: u32,
    pub down: bool,
    pub stamina: f32,
    /// Steps before stamina comes back.
    pub rest: u32,
    pub sprinting: bool,
    /// Steps of the dodge left, its way, and the steps before the next.
    pub dodge: u32,
    pub dodge_way: Vec2,
    pub dodge_wait: u32,
    /// Steps it is safe from harm after a hit.
    pub safe: u32,
    pub knock: Vec2,
    pub knock_left: u32,
    pub spears: u32,
    pub nets: u32,
    pub thrust_wait: u32,
    pub throw_wait: u32,
    pub horn_wait: u32,
    /// Steps the thrust is drawn.
    pub thrusting: u32,
    /// Pixels walked since the last stride's noise.
    pub stride: f32,
    /// Pixels walked, for the steps of the walk drawn.
    #[serde(default)]
    pub walked: f32,
    /// Whether it moved this step.
    #[serde(default)]
    pub moving: bool,
    /// Sixtieths of a pixel toward the next whole pixel of a walk, sprint or
    /// dodge, shared by both axes (`beat_move`).
    #[serde(default)]
    pub beat: u32,
}

impl Player {
    pub fn new(pos: Vec2, tuning: &PlayerTuning) -> Player {
        Player {
            pos,
            aim: 0.0,
            health: tuning.health,
            down: false,
            stamina: tuning.stamina,
            rest: 0,
            sprinting: false,
            dodge: 0,
            dodge_way: vec2(1.0, 0.0),
            dodge_wait: 0,
            safe: 0,
            knock: Vec2::ZERO,
            knock_left: 0,
            spears: tuning.spears,
            nets: 0,
            thrust_wait: 0,
            throw_wait: 0,
            horn_wait: 0,
            thrusting: 0,
            stride: 0.0,
            walked: 0.0,
            moving: false,
            beat: 0,
        }
    }

    pub fn facing(&self) -> Vec2 {
        Vec2::from_angle(self.aim)
    }

    /// Safe from harm: in the first part of a dodge, or just hit.
    pub fn untouchable(&self, tuning: &PlayerTuning) -> bool {
        let dodge_steps = steps(tuning.dodge_time);
        let safe_steps = steps(tuning.dodge_safe);
        self.safe > 0 || (self.dodge > 0 && dodge_steps - self.dodge < safe_steps)
    }
}

/// One of the eight ways, each part -1, 0 or 1, if `way` is one.
pub fn eight_way(way: Vec2) -> Option<Vec2> {
    let part = |v: f32| {
        if v > 0.0 {
            1.0
        } else if v < 0.0 {
            -1.0
        } else {
            0.0
        }
    };
    let grid = vec2(part(way.x), part(way.y));
    if grid == Vec2::ZERO {
        return None;
    }
    (way.normalized().distance(grid.normalized()) < 1e-3).then_some(grid)
}

/// Whole pixels to move this step along `way`, one of the eight ways, at
/// `straight` pixels a second along an axis or `diagonal` pixels a second on
/// each axis of a diagonal. `beat` keeps the sixtieths of a pixel between
/// steps, one count for both axes, so a diagonal moves x and y on the same
/// steps and never zigzags; a speed of 30, 40 or 60 a second moves on an
/// even beat, so the world never hitches under the view (Logger's D21 and
/// engine note "whole-pixel walking").
pub fn beat_move(beat: &mut u32, way: Vec2, straight: f32, diagonal: f32) -> Vec2 {
    let Some(grid) = eight_way(way) else {
        return way;
    };
    let speed = if grid.x != 0.0 && grid.y != 0.0 {
        diagonal
    } else {
        straight
    };
    *beat += speed.round().max(0.0) as u32;
    let pixels = *beat / 60;
    *beat %= 60;
    grid * pixels as f32
}

/// A dodge's move this step: along one of the eight ways on the beat, or, a
/// dodge along the aim, straight at its speed.
fn dodge_delta(p: &mut Player, t: &PlayerTuning) -> Vec2 {
    match eight_way(p.dodge_way) {
        Some(grid) => beat_move(&mut p.beat, grid, yd(t.dodge_speed), yd(t.dodge_diagonal)),
        None => p.dodge_way.normalized() * yd(t.dodge_speed) * DT,
    }
}

/// A spear in flight.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Flying {
    pub pos: Vec2,
    pub vel: Vec2,
    /// Pixels it can still fly.
    pub left: f32,
}

/// The spears not in the player's hands or a dinosaur.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Spears {
    pub ground: Vec<Vec2>,
    pub flying: Vec<Flying>,
}

fn tick_down(n: &mut u32) {
    *n = n.saturating_sub(1);
}

/// One step of the player: aim, move, the spear, the horn.
pub fn step(world: &mut World, input: &Input, pressed: &Input, events: &mut Vec<Event>) {
    let t = world.tuning.player.clone();
    // What the opening hunts have not brought yet does nothing.
    let (mut input, mut pressed) = (*input, *pressed);
    crate::intro::mask(world, &mut input);
    crate::intro::mask(world, &mut pressed);
    let p = &mut world.player;
    if p.down {
        return;
    }
    for n in [
        &mut p.dodge_wait,
        &mut p.safe,
        &mut p.thrust_wait,
        &mut p.throw_wait,
        &mut p.horn_wait,
        &mut p.thrusting,
        &mut p.rest,
    ] {
        tick_down(n);
    }
    if let Some((x, y)) = input.pointer {
        let at = world.camera + vec2(x as f32 + 0.5, y as f32 + 0.5);
        let way = at - p.pos;
        if way.length() > 1.0 {
            p.aim = way.angle();
        }
    }
    // The way held, one of eight: each part -1, 0 or 1.
    let wish = vec2(input.axis_x(), input.axis_y());

    // Moving: a knock, a dodge, a sprint or a walk. Walks, sprints and dodges
    // along one of the eight ways go in whole pixels on an even beat, so the
    // view that follows the hunter scrolls the world smoothly.
    let (delta, loud) = if p.knock_left > 0 {
        p.knock_left -= 1;
        (p.knock * DT, 0.0)
    } else if p.dodge > 0 {
        p.dodge -= 1;
        (dodge_delta(p, &t), 0.0)
    } else if pressed.b && p.dodge_wait == 0 && p.stamina >= t.dodge_cost {
        let way = if wish != Vec2::ZERO { wish } else { p.facing() };
        p.dodge_way = way;
        p.dodge = steps(t.dodge_time);
        p.dodge_wait = steps(t.dodge_gap);
        p.stamina -= t.dodge_cost;
        p.rest = steps(t.regain_after);
        events.push(Event::PlayerDodged);
        let pos = p.pos;
        world.noises.player(pos, t.noise_dodge, NoiseKind::Dodge);
        (dodge_delta(p, &t), 0.0)
    } else if wish != Vec2::ZERO {
        let sprint = input.a && p.stamina > 0.0;
        p.sprinting = sprint;
        if sprint {
            p.stamina = (p.stamina - t.sprint_cost * DT).max(0.0);
            p.rest = steps(t.regain_after);
            let d = beat_move(&mut p.beat, wish, yd(t.sprint), yd(t.sprint_diagonal));
            (d, t.noise_sprint)
        } else {
            let d = beat_move(&mut p.beat, wish, yd(t.walk), yd(t.walk_diagonal));
            (d, t.noise_walk)
        }
    } else {
        p.sprinting = false;
        p.beat = 0;
        (Vec2::ZERO, 0.0)
    };
    if p.rest == 0 {
        p.stamina = (p.stamina + t.regain * DT).min(t.stamina);
    }
    let before = p.pos;
    p.pos = valley::move_body(&world.tuning.valley, p.pos, delta, RADIUS);
    let moved = p.pos.distance(before);
    // A step of the beat with no whole pixel still walks: the hunter keeps
    // their walk pose between pixels instead of flicking to standing.
    let between = delta == Vec2::ZERO && wish != Vec2::ZERO;
    p.moving = moved > 0.01 || (between && p.moving);
    p.walked = (p.walked + moved) % WALK_CYCLE;
    if loud > 0.0 {
        p.stride += p.pos.distance(before);
        let stride = yd(if p.sprinting {
            t.stride_sprint
        } else {
            t.stride_walk
        } * if p.sprinting { t.sprint } else { t.walk });
        if p.stride >= stride {
            p.stride = 0.0;
            let pos = p.pos;
            world.noises.player(pos, loud, NoiseKind::Step);
        }
    }

    // The horn.
    if pressed.shift && world.player.horn_wait == 0 {
        world.player.horn_wait = steps(t.horn_gap);
        world.horn_ago = Some(0);
        let pos = world.player.pos;
        world.noises.player(pos, t.noise_horn, NoiseKind::Horn);
        events.push(Event::Horn);
    }

    // The thrust, into the first dinosaur in its arc.
    if pressed.mouse_left && world.player.thrust_wait == 0 && world.player.spears > 0 {
        world.player.thrust_wait = steps(t.thrust_gap);
        world.player.thrusting = 8;
        let (pos, face) = (world.player.pos, world.player.facing());
        let hit = world
            .dinos
            .iter()
            .enumerate()
            .filter(|(_, d)| d.alive())
            .filter(|(_, d)| {
                let r = world.tuning.species.of(d.species).radius();
                let to = d.pos - pos;
                let dist = to.length();
                dist <= yd(t.thrust_reach) + r
                    && (dist < r || to.normalized().dot(face) >= trig::cos(t.thrust_arc))
            })
            .min_by(|a, b| a.1.pos.distance(pos).total_cmp(&b.1.pos.distance(pos)))
            .map(|(i, _)| i);
        events.push(Event::Thrust {
            hit: hit.map(|i| world.dinos[i].id),
        });
        if let Some(i) = hit {
            let row = world.tuning.species.of(world.dinos[i].species).clone();
            let harm = dinos::spear_harm(&world.dinos[i], &row, t.thrust_harm, t.open_bonus);
            if harm == 0 {
                events.push(Event::SpearGlanced {
                    dino: world.dinos[i].id,
                });
            }
            dinos::hurt(
                &mut world.dinos[i],
                &row,
                harm,
                pos,
                &mut world.noises,
                events,
            );
        }
    }

    // A net laid ahead, with 1 or the middle button.
    if pressed.mouse_middle || pressed.digit(1) {
        crate::nets::lay(world, events);
    }

    // The throw, toward the pointer.
    if pressed.mouse_right && world.player.throw_wait == 0 && world.player.spears > 0 {
        world.player.throw_wait = steps(t.throw_gap);
        world.player.spears -= 1;
        let (pos, face) = (world.player.pos, world.player.facing());
        world.spears.flying.push(Flying {
            pos: pos + face * (RADIUS + 1.0),
            vel: face * yd(t.throw_speed),
            left: yd(t.throw_range),
        });
        world.noises.player(pos, t.noise_throw, NoiseKind::Throw);
        events.push(Event::Throw);
    }
}

/// The spears in flight fly, stick or fall; the player picks up the ones on
/// the ground and pulls them from a dead dinosaur.
pub fn step_spears(world: &mut World, events: &mut Vec<Event>) {
    let t = world.tuning.player.clone();
    let mut flying = std::mem::take(&mut world.spears.flying);
    flying.retain_mut(|s| {
        let step = s.vel * DT;
        let parts = 4;
        for _ in 0..parts {
            s.pos += step * (1.0 / parts as f32);
            s.left -= step.length() / parts as f32;
            let hit = world.dinos.iter().position(|d| {
                d.alive() && d.pos.distance(s.pos) <= world.tuning.species.of(d.species).radius()
            });
            if let Some(i) = hit {
                let row = world.tuning.species.of(world.dinos[i].species).clone();
                let harm = dinos::spear_harm(&world.dinos[i], &row, t.throw_harm, t.open_bonus);
                if harm == 0 {
                    // Off its armor: the spear drops beside it, whole.
                    world
                        .spears
                        .ground
                        .push(s.pos - s.vel.normalized() * yd(1.0));
                    events.push(Event::SpearGlanced {
                        dino: world.dinos[i].id,
                    });
                    return false;
                }
                // Some spears break on what they hit, and are gone.
                if world.rng.f32() < t.spear_break {
                    world.spears_broken += 1;
                    events.push(Event::SpearBroke);
                } else {
                    world.dinos[i].spears += 1;
                }
                let from = s.pos - s.vel.normalized() * yd(10.0);
                events.push(Event::SpearStuck {
                    dino: world.dinos[i].id,
                });
                dinos::hurt(
                    &mut world.dinos[i],
                    &row,
                    harm,
                    from,
                    &mut world.noises,
                    events,
                );
                return false;
            }
            if valley::blocked(&world.tuning.valley, s.pos, 0.5)
                || s.left <= 0.0
                || !world.tuning.valley.bounds().contains(s.pos)
            {
                let b = world.tuning.valley.bounds();
                let at = s.pos - step * (1.0 / parts as f32);
                let at = vec2(
                    at.x.clamp(b.x + 1.0, b.right() - 1.0),
                    at.y.clamp(b.y + 1.0, b.bottom() - 1.0),
                );
                world.spears.ground.push(at);
                events.push(Event::SpearDropped);
                return false;
            }
        }
        true
    });
    world.spears.flying = flying;

    if world.player.down {
        return;
    }
    let pos = world.player.pos;
    let reach = yd(t.pickup);
    let before = world.spears.ground.len();
    world.spears.ground.retain(|s| s.distance(pos) > reach);
    let mut count = (before - world.spears.ground.len()) as u32;
    for d in world
        .dinos
        .iter_mut()
        .filter(|d| !d.alive() && d.spears > 0)
    {
        if d.pos.distance(pos) <= reach + world.tuning.species.of(d.species).radius() {
            count += d.spears;
            d.spears = 0;
        }
    }
    if count > 0 {
        world.player.spears += count;
        events.push(Event::SpearPicked { count });
    }
}

/// A dinosaur's lunge landed on the player.
pub fn struck(world: &mut World, harm: u32, from: Vec2, events: &mut Vec<Event>) {
    let t = &world.tuning.player;
    let p = &mut world.player;
    if p.down || harm == 0 || p.untouchable(t) {
        return;
    }
    hurt(p, t, harm, from, events);
}

/// Harm to the player from anything, unless they are safe from it.
pub fn hurt(p: &mut Player, t: &PlayerTuning, harm: u32, from: Vec2, events: &mut Vec<Event>) {
    if p.down || p.safe > 0 {
        return;
    }
    p.health = p.health.saturating_sub(harm);
    p.safe = steps(t.hurt_safe);
    let away = p.pos - from;
    let away = if away.length() > 0.01 {
        away.normalized()
    } else {
        vec2(0.0, 1.0)
    };
    p.knock = away * yd(t.knock) / t.knock_time.max(0.01);
    p.knock_left = steps(t.knock_time);
    p.dodge = 0;
    events.push(Event::PlayerHurt {
        harm,
        health: p.health,
    });
    if p.health == 0 {
        p.down = true;
    }
}

/// The 16 headings of the spear sprite, clockwise from east, as unit vectors
/// (a table, so no trig runs in the draw).
const R2: f32 = std::f32::consts::FRAC_1_SQRT_2;
const SPEAR_DIRS: [(f32, f32); 16] = [
    (1.0, 0.0),
    (0.9239, 0.3827),
    (R2, R2),
    (0.3827, 0.9239),
    (0.0, 1.0),
    (-0.3827, 0.9239),
    (-R2, R2),
    (-0.9239, 0.3827),
    (-1.0, 0.0),
    (-0.9239, -0.3827),
    (-R2, -R2),
    (-0.3827, -0.9239),
    (0.0, -1.0),
    (0.3827, -0.9239),
    (R2, -R2),
    (0.9239, -0.3827),
];

/// The spear sprite's frame that points closest along `dir`.
pub fn spear_frame(dir: Vec2) -> u32 {
    let mut best = 0;
    let mut most = f32::MIN;
    for (i, (x, y)) in SPEAR_DIRS.iter().enumerate() {
        let dot = dir.x * x + dir.y * y;
        if dot > most {
            most = dot;
            best = i as u32;
        }
    }
    best
}

/// Spears on the ground, each lying at a heading set by where it lies, and
/// spears in flight along their path, a little above their shadow.
pub fn draw_spears(spears: &Spears, d: &mut DrawList) {
    for (i, s) in spears.ground.iter().enumerate() {
        let lie = ((s.x.round() as i32) * 7 + (s.y.round() as i32) * 13).rem_euclid(16) as u32;
        d.sprite("spear", *s)
            .frame(lie)
            .tag("ground_spear", i as u32);
    }
    for (i, s) in spears.flying.iter().enumerate() {
        let frame = spear_frame(s.vel);
        d.sprite("spear", s.pos)
            .frame(frame)
            .blend(Blend::Darker)
            .tag("flying_spear", i as u32);
        d.sprite("spear", s.pos - vec2(0.0, 5.0))
            .frame(frame)
            .tag("flying_spear", i as u32);
    }
}

/// Pixels walked for the four steps of a walk drawn.
pub const WALK_CYCLE: f32 = 16.0;

/// Steps the arm stays back after a throw.
pub const THROW_SHOWN: u32 = 10;

/// The frame of a person sprite (art/people.py): one of 16 headings,
/// clockwise from east, of eight poses each.
pub mod pose {
    pub const STAND: u32 = 0;
    pub const WALK: u32 = 1;
    pub const THRUST: u32 = 5;
    pub const THROW: u32 = 6;
    pub const DOWN: u32 = 7;
    pub const COUNT: u32 = 8;
}

/// The frame of a person facing `angle` radians in `pose`; a walk takes its
/// step from `walked`.
pub fn person_frame(angle: f32, pose: u32, walked: f32) -> u32 {
    let turn = std::f32::consts::TAU / 16.0;
    let heading = (angle / turn).round().rem_euclid(16.0) as u32 % 16;
    let pose = if pose == pose::WALK {
        pose::WALK + ((walked / (WALK_CYCLE / 4.0)) as u32 % 4)
    } else {
        pose
    };
    heading * pose::COUNT + pose
}

/// The player: shadow, then the hunter holding a spear while it has one, and
/// the aim. The spear is a sprite of its own the engine draws at the hand's
/// point (A153), so it lines up with the hand in every frame and heading. The
/// hunter blinks while hurt.
pub fn draw(world: &World, d: &mut DrawList) {
    let p = &world.player;
    let face = p.facing();
    d.ellipse(
        p.pos + vec2(1.0, 2.0),
        3.5,
        2.0,
        Color::hex(0x101810).with_alpha(90),
    )
    .tag("player", 0);
    let throw_steps = crate::steps(world.tuning.player.throw_gap);
    let pose = if p.down {
        pose::DOWN
    } else if p.thrusting > 0 {
        pose::THRUST
    } else if p.throw_wait + THROW_SHOWN > throw_steps {
        pose::THROW
    } else if p.moving {
        pose::WALK
    } else {
        pose::STAND
    };
    let flash = !p.down && p.safe > 0 && (p.safe / 4).is_multiple_of(2);
    let mut hunter = d
        .sprite("person_player", p.pos)
        .frame(person_frame(p.aim, pose, p.walked));
    if p.spears > 0 {
        hunter = hunter.hold("held_spear", 0, "hand");
    }
    // A spare, slung across the back.
    if p.spears > 1 {
        hunter = hunter.hold("slung_spear", 0, "back");
    }
    if flash {
        hunter = hunter.blend(Blend::Add);
    }
    hunter.tag("player", 0);
    if p.down {
        return;
    }
    // The aim, a short mark toward the pointer.
    d.stroke(
        &[p.pos + face * 8.0, p.pos + face * 11.0],
        1.0,
        Color::hex(0xf2efe0).with_alpha(120),
    )
    .tag("aim", 0);
}
