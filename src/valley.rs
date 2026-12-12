//! The one region: a valley with a ravine walled by rock, a pasture west of
//! it where the herd grazes, a rock wall north of the pasture with a gap in
//! it, and the trail home at the south-west corner (design, M1 and M2). Its
//! shapes are rects in `[valley]`, in yards, so the ground is tuned while it is
//! watched. Nothing walks through the rock: the ravine and the gap are
//! corridors, and the traps sit above them.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::scenery::Look;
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
    /// What the region looks like: its ground, plants and rock. Art only.
    #[serde(default)]
    pub look: Look,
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

/// A body of `radius` pixels at `p` overlaps the rock: the rock's worn
/// outline (src/terrain.rs), which never reaches into a floor.
pub fn blocked(valley: &ValleyTuning, p: Vec2, radius: f32) -> bool {
    crate::terrain::shapes(valley).blocked(p, radius)
}

/// Moves a round body by `delta` and keeps it inside the valley. A body that
/// meets rock slides along its worn edge, or failing that along an axis.
pub fn move_body(valley: &ValleyTuning, pos: Vec2, delta: Vec2, radius: f32) -> Vec2 {
    let shapes = crate::terrain::shapes(valley);
    let free = |p: Vec2| !shapes.blocked(p, radius);
    let to = pos + delta;
    let at = if free(to) || !free(pos) {
        to
    } else {
        let slid = shapes
            .along(to, radius * 2.0)
            .map(|t| pos + t * t.dot(delta))
            .filter(|p| free(*p));
        match slid {
            Some(p) => p,
            None => {
                let mut at = pos;
                let x = vec2(pos.x + delta.x, pos.y);
                if free(x) {
                    at = x;
                }
                let y = vec2(at.x, at.y + delta.y);
                if free(y) {
                    at = y;
                }
                at
            }
        }
    };
    let b = valley.bounds();
    vec2(
        at.x.clamp(b.x + radius, b.right() - radius),
        at.y.clamp(b.y + radius, b.bottom() - radius),
    )
}
