//! Tracks: dinosaurs leave footprints that fade (UX pass). They are a tell
//! as much as a look: a fresh line of three-toed prints says a raptor went
//! that way not long ago, and they show deeper on a corridor's bare floor
//! and in tar than in the grass. Duckbills leave none, so a grazing herd does
//! not trample the ground into noise. Prints change nothing that happens.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::dinos::Species;
use crate::{World, steps, yd};

/// How long a print shows, in seconds, fading over the last half.
pub const LIFE: f32 = 24.0;
/// The most prints kept: the oldest go first.
pub const MOST: usize = 360;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tracks {
    pub prints: Vec<Print>,
    /// Where each dinosaur, by id, last set a foot down, and which foot.
    pub feet: Vec<(u32, Vec2, bool)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Print {
    pub pos: Vec2,
    /// Radians: the way the foot points.
    pub angle: f32,
    /// Pixels from heel to toe.
    pub size: f32,
    /// Three toes (raptors, snappers, the tyrant) or a round foot.
    pub toes: bool,
    /// Pressed deep: on bare floor or in tar.
    pub deep: bool,
    pub born: u32,
}

fn has_tracks(s: Species) -> bool {
    s != Species::Duckbill
}

fn toed(s: Species) -> bool {
    matches!(s, Species::Raptor | Species::Snapper | Species::Tyrant)
}

/// After the dinosaurs move: a print for each stride walked.
pub fn step(world: &mut World) {
    let life = steps(LIFE);
    let tick = world.tick;
    world
        .tracks
        .prints
        .retain(|p| tick.saturating_sub(p.born) < life);
    let mut feet = std::mem::take(&mut world.tracks.feet);
    feet.retain(|(id, ..)| world.dinos.iter().any(|d| d.id == *id && d.alive()));
    for dino in world
        .dinos
        .iter()
        .filter(|d| d.alive() && has_tracks(d.species))
    {
        let row = world.row(dino.species);
        let stride = yd(row.length * 0.5).max(6.0);
        let i = match feet.iter().position(|(id, ..)| *id == dino.id) {
            Some(i) => i,
            None => {
                feet.push((dino.id, dino.pos, false));
                continue;
            }
        };
        let (_, last, left) = feet[i];
        let moved = dino.pos - last;
        if moved.length() < stride {
            continue;
        }
        let angle = moved.angle();
        let side = Vec2::from_angle(angle + std::f32::consts::FRAC_PI_2)
            * ((yd(row.width) * 0.3).max(1.5) * if left { 1.0 } else { -1.0 });
        let at = dino.pos + side;
        let v = &world.tuning.valley;
        world.tracks.prints.push(Print {
            pos: at,
            angle,
            size: yd(row.length * 0.18).clamp(4.0, 12.0),
            toes: toed(dino.species),
            deep: v.on_floor(at) || v.in_mire(at),
            born: tick,
        });
        feet[i] = (dino.id, dino.pos, !left);
    }
    world.tracks.feet = feet;
    let over = world.tracks.prints.len().saturating_sub(MOST);
    world.tracks.prints.drain(..over);
}

/// Under everything that stands: the prints, fading.
pub fn draw(world: &World, view: Rect, d: &mut DrawList) {
    let life = steps(LIFE) as f32;
    for (i, p) in world.tracks.prints.iter().enumerate() {
        if !view.contains(p.pos) {
            continue;
        }
        let age = world.tick.saturating_sub(p.born) as f32 / life;
        let fade = if age < 0.5 {
            1.0
        } else {
            1.0 - (age - 0.5) * 2.0
        };
        let strength = if p.deep { 180.0 } else { 130.0 };
        let color = Color::hex(0x2a1e12).with_alpha((strength * fade) as u8);
        let ahead = Vec2::from_angle(p.angle);
        if p.toes {
            let heel = p.pos - ahead * (p.size * 0.35);
            for spread in [-0.5f32, 0.0, 0.5] {
                let toe = heel + Vec2::from_angle(p.angle + spread) * p.size;
                d.stroke(&[heel, toe], (p.size * 0.18).max(1.0), color)
                    .tag("track", i as u32);
            }
        } else {
            d.ellipse(p.pos, p.size * 0.5, p.size * 0.45, color)
                .tag("track", i as u32);
            for spread in [-0.6f32, 0.0, 0.6] {
                let toe = p.pos + Vec2::from_angle(p.angle + spread) * (p.size * 0.55);
                d.circle(toe, (p.size * 0.14).max(0.8), color)
                    .tag("track", i as u32);
            }
        }
    }
}
