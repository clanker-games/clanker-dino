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
    /// Ravines that wind: a floor along a smooth line, walled by rock on
    /// both sides (src/terrain.rs wears the walls). Beside `floors` and
    /// `rocks`, which stay rects.
    #[serde(default)]
    pub ravines: Vec<Ravine>,
    /// Tar: ellipses, `[x, y, half-width, half-height]` in yards, where
    /// anything that walks goes at `MIRE` of its pace (UX pass).
    #[serde(default)]
    pub mires: Vec<[f32; 4]>,
}

/// The part of its pace a body keeps in tar.
pub const MIRE: f32 = 0.45;

/// A ravine that winds: its floor follows a smooth curve through `path`, in
/// yards, `floor` yards wide, with a wall `wall` yards thick on each side.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ravine {
    pub path: Vec<[f32; 2]>,
    pub floor: f32,
    pub wall: f32,
}

/// Pixels between the points of a ravine's line.
const LINE_STEP: f32 = 3.0;

impl Ravine {
    /// The ravine's middle as points about every 3 pixels, a Catmull-Rom curve
    /// through its path, with the unit normal at each (to the line's right).
    pub fn line(&self) -> Vec<(Vec2, Vec2)> {
        let p: Vec<Vec2> = self.path.iter().map(|a| pt(*a)).collect();
        let n = p.len();
        if n < 2 {
            return Vec::new();
        }
        let at = |i: isize| p[i.clamp(0, n as isize - 1) as usize];
        let mut points = Vec::new();
        for i in 0..n - 1 {
            let (p0, p1, p2, p3) = (
                at(i as isize - 1),
                at(i as isize),
                at(i as isize + 1),
                at(i as isize + 2),
            );
            let steps = (p1.distance(p2) / LINE_STEP).ceil().max(1.0) as usize;
            for k in 0..steps {
                let t = k as f32 / steps as f32;
                let (t2, t3) = (t * t, t * t * t);
                let q = (p1 * 2.0
                    + (p2 - p0) * t
                    + (p0 * 2.0 - p1 * 5.0 + p2 * 4.0 - p3) * t2
                    + (p1 * 3.0 - p0 - p2 * 3.0 + p3) * t3)
                    * 0.5;
                points.push(q);
            }
        }
        points.push(p[n - 1]);
        let m = points.len();
        (0..m)
            .map(|i| {
                let a = points[i.saturating_sub(1)];
                let b = points[(i + 1).min(m - 1)];
                let d = (b - a).normalized();
                (points[i], vec2(-d.y, d.x))
            })
            .collect()
    }

    /// How far `p` is from the ravine's middle line, in pixels.
    pub fn off_line(&self, p: Vec2) -> f32 {
        let line = self.line();
        let mut best = f32::MAX;
        for w in line.windows(2) {
            let (a, b) = (w[0].0, w[1].0);
            let ab = b - a;
            let len2 = ab.dot(ab);
            let t = if len2 > 0.0 {
                ((p - a).dot(ab) / len2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            best = best.min(p.distance(a + ab * t));
        }
        best
    }

    /// How far `p` lies out past the nearer open end, along the ravine's
    /// line there, in pixels: 0 or less beside the ravine.
    pub fn past_end(&self, p: Vec2) -> f32 {
        let n = self.path.len();
        if n < 2 {
            return 0.0;
        }
        [(0, 1), (n - 1, n - 2)]
            .iter()
            .map(|&(a, b)| {
                let e = pt(self.path[a]);
                let out = (e - pt(self.path[b])).normalized();
                (p - e).dot(out)
            })
            .fold(f32::MIN, f32::max)
    }

    /// Is `p` on the ravine's floor?
    pub fn on_floor(&self, p: Vec2) -> bool {
        self.past_end(p) <= 0.0 && self.off_line(p) < crate::yd(self.floor) * 0.5
    }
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

    /// Is `p` on a corridor's floor: a floor rect or a ravine's?
    pub fn on_floor(&self, p: Vec2) -> bool {
        self.floors().any(|f| f.contains(p)) || self.ravines.iter().any(|r| r.on_floor(p))
    }

    pub fn home(&self) -> Vec2 {
        pt(self.home)
    }

    /// Is `p` in tar?
    pub fn in_mire(&self, p: Vec2) -> bool {
        self.mires.iter().any(|m| {
            let d = p - pt([m[0], m[1]]);
            let (x, y) = (d.x / crate::yd(m[2]), d.y / crate::yd(m[3]));
            x * x + y * y <= 1.0
        })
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

/// Moves a round body by `delta` and keeps it inside the valley; in tar it
/// goes at `MIRE` of that. A body that meets rock slides along its worn edge, or failing that along an axis.
pub fn move_body(valley: &ValleyTuning, pos: Vec2, delta: Vec2, radius: f32) -> Vec2 {
    let delta = if valley.in_mire(pos) {
        delta * MIRE
    } else {
        delta
    };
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
