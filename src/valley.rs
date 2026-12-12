//! The one region: a valley with a ravine walled by rock, a pasture west of
//! it where the herd grazes, a rock wall north of the pasture with a gap in
//! it, and the trail home at the south-west corner (design, M1 and M2). Its
//! shapes are rects in `[valley]`, in yards, so the ground is tuned while it is
//! watched. Nothing walks through the rock: the ravine and the gap are
//! corridors, and the traps sit above them.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{pt, rect_of};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValleyTuning {
    pub width: f32,
    pub height: f32,
    pub floors: Vec<[f32; 4]>,
    pub rocks: Vec<[f32; 4]>,
    pub start: [f32; 2],
    pub home: [f32; 2],
    pub pasture: [f32; 2],
    pub pasture_radius: f32,
    pub den: [f32; 2],
    /// Where the trail on to the next region leaves, once this region's
    /// objective is done (M5).
    #[serde(default)]
    pub onward: Option<[f32; 2]>,
}

impl ValleyTuning {
    /// The valley, in pixels.
    pub fn bounds(&self) -> Rect {
        rect_of([0.0, 0.0, self.width, self.height])
    }

    pub fn rocks(&self) -> impl Iterator<Item = Rect> + '_ {
        self.rocks.iter().map(|r| rect_of(*r))
    }

    pub fn floors(&self) -> impl Iterator<Item = Rect> + '_ {
        self.floors.iter().map(|r| rect_of(*r))
    }

    pub fn home(&self) -> Vec2 {
        pt(self.home)
    }

    pub fn pasture(&self) -> Vec2 {
        pt(self.pasture)
    }
}

/// The nearest point of `rect` to `p`.
fn nearest(rect: Rect, p: Vec2) -> Vec2 {
    vec2(
        p.x.clamp(rect.x, rect.right()),
        p.y.clamp(rect.y, rect.bottom()),
    )
}

/// A body of `radius` pixels at `p` overlaps the rock.
pub fn blocked(valley: &ValleyTuning, p: Vec2, radius: f32) -> bool {
    valley
        .rocks()
        .any(|rock| nearest(rock, p).distance(p) < radius)
}

/// Moves a round body by `delta`, an axis at a time so it slides along rock,
/// and keeps it inside the valley.
pub fn move_body(valley: &ValleyTuning, pos: Vec2, delta: Vec2, radius: f32) -> Vec2 {
    let mut at = pos;
    let x = vec2(pos.x + delta.x, at.y);
    if !blocked(valley, x, radius) || blocked(valley, at, radius) {
        at = x;
    }
    let y = vec2(at.x, at.y + delta.y);
    if !blocked(valley, y, radius) || blocked(valley, at, radius) {
        at = y;
    }
    let b = valley.bounds();
    vec2(
        at.x.clamp(b.x + radius, b.right() - radius),
        at.y.clamp(b.y + radius, b.bottom() - radius),
    )
}

/// The valley's ground: grass, the pasture's lighter patch, the ravine's floor
/// and its rock walls, and the trail home.
pub fn draw(valley: &ValleyTuning, d: &mut DrawList) {
    let b = valley.bounds();
    d.rect(b, Color::hex(0x3d5a2e)).tag("ground", 0);
    d.noise(
        b,
        &[
            Color::hex(0x3d5a2e),
            Color::hex(0x456636),
            Color::hex(0x37522a),
        ],
        24,
        7,
    )
    .tag("ground", 1);
    let r = crate::yd(valley.pasture_radius);
    d.ellipse(
        valley.pasture(),
        r * 1.2,
        r,
        Color::hex(0x5a7a3a).with_alpha(150),
    )
    .tag("ground", 2);
    // The trail home.
    let home = valley.home();
    let start = pt(valley.start);
    d.stroke(
        &[home, vec2(home.x + 40.0, home.y - 30.0), start],
        10.0,
        Color::hex(0x6b5a3a).with_alpha(170),
    )
    .tag("ground", 3);
    // The bare floors and the rock, its face toward the floor it walls.
    for (i, floor) in valley.floors().enumerate() {
        d.rect(floor, Color::hex(0x6e5a40)).tag("floor", i as u32);
    }
    let floors: Vec<Rect> = valley.floors().collect();
    for (i, rock) in valley.rocks().enumerate() {
        d.rect(rock, Color::hex(0x6b6660)).tag("rock", i as u32);
        let below = floors.iter().any(|f| f.y >= rock.bottom() - 0.5);
        let edge = if below {
            Rect::new(rock.x, rock.bottom() - 3.0, rock.w, 3.0)
        } else {
            Rect::new(rock.x, rock.y, rock.w, 3.0)
        };
        d.rect(edge, Color::hex(0x4a4540)).tag("rock", i as u32);
    }
}
