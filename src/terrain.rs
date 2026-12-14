//! The valley's ground as the engine draws it, and the rock's true shape.
//!
//! The tuning gives the rock as rects, so it is tuned while it is watched. The
//! rock a body stops at is each rect worn into a natural outline: its corners
//! rounded, its outer sides eaten back by a wandering amount, the sides that
//! face a corridor by less, so a corridor never narrows and nothing that could
//! be walked to before is cut off. The same outline is what the ground draws,
//! so the walls seen are the walls that stop a body.
//!
//! The ground is a map of the assets (`assets/ground.map`), one cell a yard,
//! whose cells are set here from the region's shapes: rock, the corridors'
//! floors, the trail, the pasture, woods along the valley's edges and the
//! region's own patches (pools, cinder fields, mud flats). The engine blends
//! the kinds' edges, rims the rock, draws its cliff face and its shadow, and
//! scatters the small things. Trees, bushes and boulders are sprites placed by
//! a fixed hash, kept off every place the hunt uses.
//!
//! Both are worked from the tuning alone and kept between frames, so a frame
//! costs a lookup.

use std::cell::RefCell;
use std::rc::Rc;

use engine::prelude::*;

use crate::scenery::{Look, hash, unit};
use crate::valley::ValleyTuning;
use crate::{World, pt, rect_of, yd};

/// Pixels between the points of a rock's outline.
const STEP: f32 = 3.0;

/// The rock's outlines, in pixels, and the box round each.
#[derive(Clone, Debug, PartialEq)]
pub struct Shapes {
    pub rocks: Vec<Vec<Vec2>>,
    boxes: Vec<Rect>,
}

thread_local! {
    static SHAPES: RefCell<Vec<(ValleyTuning, Rc<Shapes>)>> = const { RefCell::new(Vec::new()) };
    static GROUND: RefCell<Vec<(Key, Rc<Ground>)>> = const { RefCell::new(Vec::new()) };
}

/// The rock of `valley`, worked once and kept.
pub fn shapes(valley: &ValleyTuning) -> Rc<Shapes> {
    SHAPES.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some((_, s)) = cache.iter().find(|(v, _)| v == valley) {
            return s.clone();
        }
        let floors: Vec<Rect> = valley.floors().collect();
        let mut rocks: Vec<Vec<Vec2>> = (valley.rocks().enumerate())
            .map(|(i, r)| outline(r, &floors, i as u32))
            .collect();
        for (i, r) in valley.ravines.iter().enumerate() {
            for side in [-1.0, 1.0] {
                let wall = ravine_wall(r, side, 900 + i as u32 * 2 + (side > 0.0) as u32);
                if wall.len() >= 3 {
                    rocks.push(wall);
                }
            }
        }
        let boxes = rocks.iter().map(|p| bounds(p)).collect();
        let s = Rc::new(Shapes { rocks, boxes });
        if cache.len() >= 8 {
            cache.remove(0);
        }
        cache.push((valley.clone(), s.clone()));
        s
    })
}

impl Shapes {
    /// Does a round body of `radius` pixels at `p` touch the rock?
    pub fn blocked(&self, p: Vec2, radius: f32) -> bool {
        self.rocks.iter().zip(&self.boxes).any(|(poly, b)| {
            p.x > b.x - radius
                && p.x < b.right() + radius
                && p.y > b.y - radius
                && p.y < b.bottom() + radius
                && (inside(poly, p) || distance(poly, p) < radius)
        })
    }

    /// Which way the rock's edge nearest `p` runs, if any rock is within
    /// `reach` pixels: a body that meets the rock slides along it this way.
    pub fn along(&self, p: Vec2, reach: f32) -> Option<Vec2> {
        let mut best: Option<(f32, Vec2)> = None;
        for (poly, b) in self.rocks.iter().zip(&self.boxes) {
            if p.x < b.x - reach
                || p.x > b.right() + reach
                || p.y < b.y - reach
                || p.y > b.bottom() + reach
            {
                continue;
            }
            let n = poly.len();
            for i in 0..n {
                let a = poly[i];
                let ab = poly[(i + 1) % n] - a;
                let len = ab.length();
                if len <= 0.0 {
                    continue;
                }
                let t = ((p - a).dot(ab) / (len * len)).clamp(0.0, 1.0);
                let d = p.distance(a + ab * t);
                if d <= reach && best.is_none_or(|(bd, _)| d < bd) {
                    best = Some((d, ab / len));
                }
            }
        }
        best.map(|(_, t)| t)
    }

    /// Is `p` inside the rock?
    pub fn inside(&self, p: Vec2) -> bool {
        self.rocks
            .iter()
            .zip(&self.boxes)
            .any(|(poly, b)| b.contains(p) && inside(poly, p))
    }
}

fn bounds(points: &[Vec2]) -> Rect {
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for p in points {
        x0 = x0.min(p.x);
        y0 = y0.min(p.y);
        x1 = x1.max(p.x);
        y1 = y1.max(p.y);
    }
    Rect::new(x0, y0, x1 - x0, y1 - y0)
}

/// Even-odd: does a ray from `p` cross the outline an odd number of times?
pub fn inside(poly: &[Vec2], p: Vec2) -> bool {
    let mut odd = false;
    let n = poly.len();
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        if (a.y > p.y) != (b.y > p.y) {
            let x = a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x);
            if p.x < x {
                odd = !odd;
            }
        }
    }
    odd
}

/// The distance from `p` to the nearest point of the outline.
pub fn distance(poly: &[Vec2], p: Vec2) -> f32 {
    let mut best = f32::MAX;
    let n = poly.len();
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        let ab = b - a;
        let len = ab.x * ab.x + ab.y * ab.y;
        let t = if len > 0.0 {
            (((p - a).x * ab.x + (p - a).y * ab.y) / len).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let q = a + ab * t;
        let d = (p - q).x * (p - q).x + (p - q).y * (p - q).y;
        best = best.min(d);
    }
    best.sqrt()
}

/// Smooth noise along a line, 0 to 1, a lattice point every `cell` pixels.
fn wave(s: f32, cell: f32, salt: u32) -> f32 {
    let f = s / cell;
    let i = f.floor();
    let t = f - i;
    let t = t * t * (3.0 - 2.0 * t);
    let a = unit(hash(i as i32, 0, salt), 0);
    let b = unit(hash(i as i32 + 1, 0, salt), 0);
    a + (b - a) * t
}

/// Smooth noise over the ground, 0 to 1, a lattice point every `cell` pixels.
pub fn field(p: Vec2, cell: f32, salt: u32) -> f32 {
    let fx = p.x / cell;
    let fy = p.y / cell;
    let (ix, iy) = (fx.floor(), fy.floor());
    let (tx, ty) = (fx - ix, fy - iy);
    let tx = tx * tx * (3.0 - 2.0 * tx);
    let ty = ty * ty * (3.0 - 2.0 * ty);
    let at = |x: f32, y: f32| unit(hash(x as i32, y as i32, salt), 0);
    let a = at(ix, iy);
    let b = at(ix + 1.0, iy);
    let c = at(ix, iy + 1.0);
    let d = at(ix + 1.0, iy + 1.0);
    let top = a + (b - a) * tx;
    let bottom = c + (d - c) * tx;
    top + (bottom - top) * ty
}

/// Does `floor` lie against `side` of `rock` (0 top, 1 right, 2 bottom, 3 left)?
fn faces(rock: Rect, side: usize, floor: &Rect) -> bool {
    let near = 2.0;
    let across_x = floor.x < rock.right() - near && floor.right() > rock.x + near;
    let across_y = floor.y < rock.bottom() - near && floor.bottom() > rock.y + near;
    match side {
        0 => across_x && (floor.bottom() - rock.y).abs() <= near,
        1 => across_y && (floor.x - rock.right()).abs() <= near,
        2 => across_x && (floor.y - rock.bottom()).abs() <= near,
        _ => across_y && (floor.right() - rock.x).abs() <= near,
    }
}

/// How far, in pixels, an outer side of rock may bulge past its band.
pub const SWELL: f32 = 7.0;

/// A rock rect worn to a natural outline, clockwise from its top-left. A side
/// on a corridor only wears back, so no corridor ever narrows; an outer side
/// also bulges out by up to [`SWELL`] here and there.
pub fn outline(rock: Rect, floors: &[Rect], id: u32) -> Vec<Vec2> {
    let salt = 4100 + id * 31;
    // How far each side may wear back: a side on a corridor a little, so the
    // corridor widens here and there, an outer side more.
    let on_floor: Vec<bool> = (0..4)
        .map(|s| floors.iter().any(|f| faces(rock, s, f)))
        .collect();
    let long_x = rock.w >= rock.h;
    let thin = rock.w.min(rock.h);
    // (wear back, swell out) for each side: an outer side also bulges out
    // past the band here and there, so the rock's back is no straight line.
    let wear: Vec<(f32, f32)> = (0..4)
        .map(|s| {
            let along = if s % 2 == 0 { long_x } else { !long_x };
            match (on_floor[s], along) {
                (true, true) => (yd(1.0), 0.0),
                (true, false) => (yd(0.4), 0.0),
                (false, _) => (yd(2.4).min(thin * 0.32), SWELL),
            }
        })
        .collect();
    // Each corner rounded, more where both its sides are outer ones.
    let corner = |a: usize, b: usize, k: u32| {
        let base = if on_floor[a] || on_floor[b] {
            yd(1.0)
        } else {
            yd(2.0) + unit(hash(k as i32, 1, salt), 0) * yd(1.5)
        };
        base.min(thin * 0.45)
    };
    let radius = [
        corner(3, 0, 0),
        corner(0, 1, 1),
        corner(1, 2, 2),
        corner(2, 3, 3),
    ];
    let (x0, y0, x1, y1) = (rock.x, rock.y, rock.right(), rock.bottom());
    // The rounded rect's path: each side's straight run, then the corner after
    // it, as (point, outward normal, wear) at about every STEP pixels.
    let mut path: Vec<(Vec2, Vec2, f32, f32, f32)> = Vec::new();
    let sides = [
        (
            vec2(x0 + radius[0], y0),
            vec2(x1 - radius[1], y0),
            vec2(0.0, -1.0),
        ),
        (
            vec2(x1, y0 + radius[1]),
            vec2(x1, y1 - radius[2]),
            vec2(1.0, 0.0),
        ),
        (
            vec2(x1 - radius[2], y1),
            vec2(x0 + radius[3], y1),
            vec2(0.0, 1.0),
        ),
        (
            vec2(x0, y1 - radius[3]),
            vec2(x0, y0 + radius[0]),
            vec2(-1.0, 0.0),
        ),
    ];
    let centers = [
        vec2(x1 - radius[1], y0 + radius[1]),
        vec2(x1 - radius[2], y1 - radius[2]),
        vec2(x0 + radius[3], y1 - radius[3]),
        vec2(x0 + radius[0], y0 + radius[0]),
    ];
    let quarter = core::f32::consts::FRAC_PI_2;
    for s in 0..4 {
        let (a, b, n) = sides[s];
        let len = a.distance(b);
        let count = (len / STEP).ceil().max(1.0) as usize;
        for i in 0..count {
            let t = i as f32 / count as f32;
            path.push((a + (b - a) * t, n, wear[s].0, wear[s].1, f32::MAX));
        }
        // The corner from this side to the next.
        let next = (s + 1) % 4;
        let r = radius[next];
        let c = centers[s];
        let start = -quarter + s as f32 * quarter;
        let count = ((r * quarter) / STEP).ceil().max(1.0) as usize;
        for i in 0..count {
            let t = i as f32 / count as f32;
            let dir = Vec2::from_angle(start + quarter * t);
            let w = wear[s].0 + (wear[next].0 - wear[s].0) * t;
            let o = wear[s].1.min(wear[next].1);
            // Never worn back past the corner's own curve, or the outline
            // would cross itself.
            path.push((c + dir * r, dir, w, o, r * 0.8));
        }
    }
    // Wear each point back along its normal by a wandering amount, the wear
    // eased in and out along the path so it never steps.
    let mut s = 0.0;
    let mut out = Vec::with_capacity(path.len());
    let mut last = path[0].0;
    // How far along the path each point is from the nearest point that may
    // not bulge (a corridor's side), so a bulge tapers off before it.
    let n = path.len();
    let mut taper = vec![f32::MAX; n];
    for pass in 0..2 {
        let mut since = f32::MAX;
        for k in 0..n * 2 {
            let i = if pass == 0 {
                k % n
            } else {
                (n * 2 - 1 - k) % n
            };
            since = if path[i].3 <= 0.0 { 0.0 } else { since + STEP };
            taper[i] = taper[i].min(since);
        }
    }
    let mut eased = path[0].2;
    for (i, (p, n, w, o, cap)) in path.iter().enumerate() {
        s += last.distance(*p);
        last = *p;
        eased += (*w - eased) * 0.35;
        eased = eased.min(*cap);
        // One slow wave only: quick notches would catch bodies sliding along.
        let e = wave(s, 30.0, salt);
        let back = eased * ((e * 1.5 - 0.25).clamp(0.0, 1.0));
        let fade = (taper[i] / yd(6.0)).clamp(0.0, 1.0);
        let out_by = o * fade * ((0.55 - wave(s, 52.0, salt + 7)) * 2.6).clamp(0.0, 1.0);
        out.push(*p - *n * back + *n * out_by);
    }
    out
}

/// One wall of a winding ravine, `side` -1 for its left and 1 for its right,
/// as one outline: its inner edge, on the floor, only wears back a little, so
/// the floor never narrows; its outer edge wears back and bulges as a rock's
/// outer side does; it thins to a rounded tip at each end of the ravine.
pub fn ravine_wall(r: &crate::valley::Ravine, side: f32, id: u32) -> Vec<Vec2> {
    let salt = 4100 + id * 31;
    let line = r.line();
    if line.len() < 2 {
        return Vec::new();
    }
    let half = yd(r.floor) * 0.5;
    let wall = yd(r.wall);
    let mut along = Vec::with_capacity(line.len());
    let mut s = 0.0;
    for (i, (p, _)) in line.iter().enumerate() {
        if i > 0 {
            s += p.distance(line[i - 1].0);
        }
        along.push(s);
    }
    let total = s;
    let back_most = yd(2.4).min(wall * 0.32);
    let mut inner = Vec::with_capacity(line.len());
    let mut outer = Vec::with_capacity(line.len());
    for (i, (p, n)) in line.iter().enumerate() {
        let s = along[i];
        let out = *n * side;
        // Thin to a tip over the last 3 yards at each end.
        let end = s.min(total - s);
        let t = (end / yd(3.0)).clamp(0.0, 1.0);
        let tip = 0.35 + 0.65 * (t * t * (3.0 - 2.0 * t));
        let near = half + yd(0.4) * wave(s, 24.0, salt + 3);
        let back = back_most * (wave(s, 30.0, salt) * 1.5 - 0.25).clamp(0.0, 1.0);
        let swell = SWELL * ((0.55 - wave(s, 52.0, salt + 7)) * 2.6).clamp(0.0, 1.0);
        let thick = ((wall - back + swell) * tip).max(yd(1.5));
        inner.push(*p + out * near);
        outer.push(*p + out * (near + thick));
    }
    outer.reverse();
    inner.extend(outer);
    inner
}

/// The ground's kinds for one look, as `assets/ground.map` names them.
struct Kinds {
    map: &'static str,
    floor: &'static str,
    base: &'static str,
    meadow: &'static str,
    path: &'static str,
    rock: &'static str,
    woods: Option<&'static str>,
    /// The look's own patches, and how much of the open ground they take.
    patch: Option<(&'static str, f32)>,
}

fn kinds(look: Look) -> Kinds {
    match look {
        Look::Ravine => Kinds {
            map: "ravine",
            floor: "r_floor",
            base: "r_grass",
            meadow: "r_meadow",
            path: "r_path",
            rock: "r_rock",
            woods: Some("r_woods"),
            patch: None,
        },
        Look::Flats => Kinds {
            map: "flats",
            floor: "f_floor",
            base: "f_grass",
            meadow: "f_meadow",
            path: "f_path",
            rock: "f_rock",
            woods: Some("f_woods"),
            patch: Some(("f_water", 0.7)),
        },
        Look::Ridge => Kinds {
            map: "ridge",
            floor: "a_floor",
            base: "a_ash",
            meadow: "a_meadow",
            path: "a_path",
            rock: "a_rock",
            woods: None,
            patch: Some(("a_cinder", 0.64)),
        },
        Look::Basin => Kinds {
            map: "basin",
            floor: "b_sand",
            base: "b_clay",
            meadow: "b_meadow",
            path: "b_path",
            rock: "b_rock",
            woods: None,
            patch: Some(("b_mud", 0.62)),
        },
    }
}

/// A place the hunt uses, which woods, patches and plants keep off.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Keep {
    pub at: Vec2,
    pub radius: f32,
}

/// What the ground of a hunt is worked from.
#[derive(Clone, Debug, PartialEq)]
struct Key {
    valley: ValleyTuning,
    keep: Vec<Keep>,
    trails: Vec<Vec<Vec2>>,
}

/// A prop the ground places: a sprite, its frame, and its shadow's size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prop {
    pub sprite: &'static str,
    pub frame: u32,
    pub at: Vec2,
    pub shadow: Vec2,
}

/// The ground of a hunt: the map, its cells set, and the props on it.
#[derive(Clone, Debug, PartialEq)]
pub struct Ground {
    pub map: Map,
    pub props: Vec<Prop>,
}

/// The places the hunt uses in `world`, which the woods, pools and plants keep
/// off.
pub fn keeps(world: &World) -> Vec<Keep> {
    let v = &world.tuning.valley;
    let mut keep = vec![
        Keep {
            at: pt(v.start),
            radius: yd(10.0),
        },
        Keep {
            at: v.home(),
            radius: yd(8.0),
        },
        Keep {
            at: pt(v.den),
            radius: yd(9.0),
        },
        Keep {
            at: v.pasture(),
            radius: yd(v.pasture_radius + 4.0),
        },
    ];
    if let Some(o) = v.onward {
        keep.push(Keep {
            at: pt(o),
            radius: yd(8.0),
        });
    }
    for t in &world.tuning.traps {
        keep.push(Keep {
            at: pt(t.at),
            radius: yd(t.reach + 5.0),
        });
        let z = rect_of(t.zone);
        keep.push(Keep {
            at: z.center(),
            radius: z.w.max(z.h) * 0.6 + yd(3.0),
        });
    }
    for s in &world.tuning.squads.spots {
        keep.push(Keep {
            at: pt(s.at),
            radius: yd(7.0),
        });
    }
    for p in &world.tuning.stock.patches {
        let r = rect_of(p.area);
        keep.push(Keep {
            at: r.center(),
            radius: r.w.max(r.h) * 0.6 + yd(2.0),
        });
    }
    keep
}

/// The trails worn into the ground: home, and on when it is open.
pub fn trails(world: &World) -> Vec<Vec<Vec2>> {
    let v = &world.tuning.valley;
    let home = v.home();
    let start = pt(v.start);
    let mut out = vec![vec![home, vec2(home.x + 40.0, home.y - 30.0), start]];
    if let Some(at) = crate::regions::onward(world) {
        out.push(vec![at, at + (start - at) * 0.25]);
    }
    out
}

/// The ground of `world`'s hunt, worked once and kept.
pub fn ground(world: &World) -> Rc<Ground> {
    let key = Key {
        valley: world.tuning.valley.clone(),
        keep: keeps(world),
        trails: trails(world),
    };
    GROUND.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some((_, g)) = cache.iter().find(|(k, _)| *k == key) {
            return g.clone();
        }
        let g = Rc::new(build(&key));
        if cache.len() >= 6 {
            cache.remove(0);
        }
        cache.push((key, g.clone()));
        g
    })
}

/// The distance from `p` to the nearest point of a line through `points`.
fn to_line(points: &[Vec2], p: Vec2) -> f32 {
    let mut best = f32::MAX;
    for w in points.windows(2) {
        let (a, b) = (w[0], w[1]);
        let ab = b - a;
        let len = ab.x * ab.x + ab.y * ab.y;
        let t = if len > 0.0 {
            (((p - a).x * ab.x + (p - a).y * ab.y) / len).clamp(0.0, 1.0)
        } else {
            0.0
        };
        best = best.min(p.distance(a + ab * t));
    }
    best
}

fn build(key: &Key) -> Ground {
    let v = &key.valley;
    let k = kinds(v.look);
    let mut map = Map::load::<World>(k.map);
    let shapes = shapes(v);
    let floors: Vec<Rect> = v.floors().collect();
    let rocks: Vec<Rect> = v.rocks().collect();
    let cols = map.width().min(v.width.max(0.0) as u32);
    let rows = map.height().min(v.height.max(0.0) as u32);
    let size = yd(1.0);
    let edge = vec2(yd(v.width), yd(v.height));
    let kept = |p: Vec2, more: f32| {
        key.keep
            .iter()
            .any(|keep| keep.at.distance(p) < keep.radius + more)
    };
    let near_rock = |p: Vec2, by: f32| {
        rocks.iter().any(|r| {
            p.x > r.x - by && p.x < r.right() + by && p.y > r.y - by && p.y < r.bottom() + by
        }) || floors.iter().any(|f| {
            p.x > f.x - by && p.x < f.right() + by && p.y > f.y - by && p.y < f.bottom() + by
        }) || v
            .ravines
            .iter()
            .any(|r| r.off_line(p) < yd(r.floor * 0.5 + r.wall) + by)
    };
    let ravine_floor = |c: Vec2| {
        v.ravines.iter().any(|r| {
            let half = yd(r.floor) * 0.5;
            let spill = field(c, 16.0, 41) * yd(8.0) - yd(2.0);
            // The gravel spills a few yards out of each open end, as wide
            // as the floor.
            let n = r.path.len();
            let ends = n >= 2
                && [(0, 1), (n - 1, n - 2)].iter().any(|&(a, b)| {
                    let e = pt(r.path[a]);
                    let out = (e - pt(r.path[b])).normalized();
                    let ahead = (c - e).dot(out);
                    let across = ((c - e) - out * ahead).length();
                    ahead > -yd(1.0) && ahead < spill && across < half + yd(1.2)
                });
            (r.past_end(c) <= 0.0 && r.off_line(c) < half + yd(1.2)) || ends
        })
    };
    let mut grid = vec![k.base; (cols * rows) as usize];
    for row in 0..rows {
        for col in 0..cols {
            let c = vec2((col as f32 + 0.5) * size, (row as f32 + 0.5) * size);
            let wobble = field(c, 20.0, 11) - 0.5;
            let kind = if shapes.inside(c) {
                k.rock
            } else if floors.iter().any(|f| {
                let grown = Rect::new(f.x - yd(1.2), f.y - yd(1.2), f.w + yd(2.4), f.h + yd(2.4));
                // The floor's gravel spills out of a corridor's open ends.
                let spill = field(c, 16.0, 41) * yd(8.0) - yd(2.0);
                (grown.contains(c) && (f.contains(c) || rocks.iter().any(|r| r.contains(c))))
                    || off_rect(f, c) < spill
            }) || ravine_floor(c)
            {
                k.floor
            } else if key
                .trails
                .iter()
                .any(|t| to_line(t, c) < yd(1.4) + wobble * yd(1.2))
            {
                k.path
            } else if c.distance(v.pasture()) < yd(v.pasture_radius) * (1.08 + wobble * 0.35) {
                k.meadow
            } else if let Some((patch, cut)) = k.patch.filter(|_| {
                !kept(c, yd(2.0)) && !near_rock(c, yd(4.0)) && to_any(&key.trails, c) > yd(5.0)
            }) && field(c, 70.0, 23) * 0.75 + field(c, 18.0, 24) * 0.25 > cut
            {
                patch
            } else if let Some(woods) = k.woods.filter(|_| !kept(c, yd(4.0)))
                && to_any(&key.trails, c) > yd(5.0)
                && !near_rock(c, yd(5.0))
                && border(c, edge) < yd(7.0) + field(c, 60.0, 31) * yd(16.0) - yd(4.0)
            {
                woods
            } else {
                k.base
            };
            grid[(row * cols + col) as usize] = kind;
        }
    }
    for row in 0..rows {
        for col in 0..cols {
            let kind = grid[(row * cols + col) as usize];
            if kind != k.base {
                map.set(Cell::new(col, row), kind);
            }
        }
    }
    let kind_at = |p: Vec2| -> &'static str {
        let col = (p.x / size).floor();
        let row = (p.y / size).floor();
        if col < 0.0 || row < 0.0 || col >= cols as f32 || row >= rows as f32 {
            return "";
        }
        grid[(row as u32 * cols + col as u32) as usize]
    };
    let props = place(key, &k, &kind_at, &kept);
    Ground { map, props }
}

/// How far `p` lies outside `r`, 0 inside.
fn off_rect(r: &Rect, p: Vec2) -> f32 {
    let dx = (r.x - p.x).max(p.x - r.right()).max(0.0);
    let dy = (r.y - p.y).max(p.y - r.bottom()).max(0.0);
    (dx * dx + dy * dy).sqrt()
}

fn to_any(trails: &[Vec<Vec2>], p: Vec2) -> f32 {
    trails
        .iter()
        .map(|t| to_line(t, p))
        .fold(f32::MAX, f32::min)
}

/// How far `p` is from the valley's nearest edge.
fn border(p: Vec2, edge: Vec2) -> f32 {
    p.x.min(p.y).min(edge.x - p.x).min(edge.y - p.y)
}

/// The trees, bushes, boulders and bones of a look, placed on a jittered
/// grid: thick in the woods, thin on the open ground, never on a place the
/// hunt uses, a trail, a floor or the rock.
fn place(
    key: &Key,
    k: &Kinds,
    kind_at: &dyn Fn(Vec2) -> &'static str,
    kept: &dyn Fn(Vec2, f32) -> bool,
) -> Vec<Prop> {
    let v = &key.valley;
    let look = v.look;
    let mut out = Vec::new();
    let step = yd(5.0);
    let cols = (yd(v.width) / step).ceil() as i32;
    let rows = (yd(v.height) / step).ceil() as i32;
    let clear_round = |p: Vec2, r: f32, ok: &[&str]| {
        [
            vec2(0.0, 0.0),
            vec2(r, 0.0),
            vec2(-r, 0.0),
            vec2(0.0, r),
            vec2(0.0, -r),
        ]
        .iter()
        .all(|o| ok.contains(&kind_at(p + *o)))
    };
    for gy in 0..rows {
        for gx in 0..cols {
            let h = hash(gx, gy, 9001 + look as u32 * 7);
            let p = vec2(
                (gx as f32 + 0.15 + unit(h, 1) * 0.7) * step,
                (gy as f32 + 0.15 + unit(h, 2) * 0.7) * step,
            );
            let roll = unit(h, 3);
            let pick = unit(h, 4);
            let frame = hash(gx, gy, 77) % 3;
            let here = kind_at(p);
            let woods = Some(here) == k.woods;
            let prop = if woods {
                if !clear_round(p, yd(2.0), &[here, k.base]) || roll > 0.85 {
                    None
                } else {
                    Some(woods_prop(look, pick))
                }
            } else if here == k.base && !kept(p, yd(1.0)) {
                let open = clear_round(p, yd(3.0), &[k.base]);
                let by_rock = !open && clear_round(p, yd(1.0), &[k.base]);
                if by_rock && roll < 0.22 {
                    Some(rock_prop(look, pick))
                } else if open && roll < open_share(look) {
                    Some(open_prop(look, pick))
                } else {
                    None
                }
            } else if here == k.meadow && roll < 0.04 && !kept(p, -yd(6.0)) {
                Some(open_prop(look, pick))
            } else {
                None
            };
            if let Some((sprite, frames, shadow)) = prop {
                out.push(Prop {
                    sprite,
                    frame: frame % frames,
                    at: p,
                    shadow,
                });
            }
        }
    }
    // Lower props over higher ones.
    out.sort_by(|a, b| a.at.y.total_cmp(&b.at.y).then(a.at.x.total_cmp(&b.at.x)));
    out
}

/// How much of the open ground has a plant or a stone.
fn open_share(look: Look) -> f32 {
    match look {
        Look::Ravine => 0.1,
        Look::Flats => 0.16,
        Look::Ridge => 0.09,
        Look::Basin => 0.08,
    }
}

type Pick = (&'static str, u32, Vec2);

fn woods_prop(look: Look, pick: f32) -> Pick {
    match look {
        Look::Flats => {
            if pick < 0.4 {
                ("tree_dark", 3, vec2(13.0, 9.0))
            } else if pick < 0.75 {
                ("tree_fern", 3, vec2(11.0, 8.0))
            } else {
                ("cycad", 3, vec2(7.0, 5.0))
            }
        }
        _ => {
            if pick < 0.55 {
                ("tree", 3, vec2(15.0, 10.0))
            } else if pick < 0.85 {
                ("tree_small", 3, vec2(10.0, 7.0))
            } else {
                ("bush", 3, vec2(7.0, 4.0))
            }
        }
    }
}

fn rock_prop(look: Look, pick: f32) -> Pick {
    let big = pick < 0.45;
    match (look, big) {
        (Look::Ravine, true) => ("boulder_gray", 3, vec2(8.0, 5.0)),
        (Look::Ravine, false) => ("stone_gray", 3, vec2(4.0, 3.0)),
        (Look::Flats, true) => ("boulder_moss", 3, vec2(8.0, 5.0)),
        (Look::Flats, false) => ("stone_gray", 3, vec2(4.0, 3.0)),
        (Look::Ridge, true) => ("boulder_dark", 3, vec2(8.0, 5.0)),
        (Look::Ridge, false) => ("stone_dark", 3, vec2(4.0, 3.0)),
        (Look::Basin, true) => ("boulder_sand", 3, vec2(8.0, 5.0)),
        (Look::Basin, false) => ("stone_sand", 3, vec2(4.0, 3.0)),
    }
}

fn open_prop(look: Look, pick: f32) -> Pick {
    match look {
        Look::Ravine => match pick {
            p if p < 0.38 => ("bush", 3, vec2(7.0, 4.0)),
            p if p < 0.5 => ("bush_berry", 2, vec2(7.0, 4.0)),
            p if p < 0.62 => ("tree_small", 3, vec2(10.0, 7.0)),
            p if p < 0.78 => ("stone_gray", 3, vec2(4.0, 3.0)),
            p if p < 0.9 => ("cycad", 3, vec2(7.0, 5.0)),
            _ => ("boulder_gray", 3, vec2(8.0, 5.0)),
        },
        Look::Flats => match pick {
            p if p < 0.35 => ("tree_fern", 3, vec2(11.0, 8.0)),
            p if p < 0.6 => ("cycad", 3, vec2(7.0, 5.0)),
            p if p < 0.75 => ("bush", 3, vec2(7.0, 4.0)),
            p if p < 0.88 => ("log", 2, vec2(11.0, 3.0)),
            _ => ("boulder_moss", 3, vec2(8.0, 5.0)),
        },
        Look::Ridge => match pick {
            p if p < 0.35 => ("dead_tree", 3, vec2(9.0, 6.0)),
            p if p < 0.6 => ("stone_dark", 3, vec2(4.0, 3.0)),
            p if p < 0.8 => ("bush_dry", 3, vec2(6.0, 4.0)),
            _ => ("boulder_dark", 3, vec2(8.0, 5.0)),
        },
        Look::Basin => match pick {
            p if p < 0.3 => ("bush_dry", 3, vec2(6.0, 4.0)),
            p if p < 0.5 => ("stone_sand", 3, vec2(4.0, 3.0)),
            p if p < 0.65 => ("boulder_sand", 3, vec2(8.0, 5.0)),
            p if p < 0.8 => ("cycad", 3, vec2(7.0, 5.0)),
            p if p < 0.92 => ("ribs", 2, vec2(8.0, 4.0)),
            _ => ("skull", 1, vec2(4.0, 3.0)),
        },
    }
}

/// Draws the ground and its props that `view` can see.
pub fn draw(world: &World, view: Rect, d: &mut DrawList) {
    let g = ground(world);
    d.tiles(&g.map).tag("ground", 0);
    let near = Rect::new(view.x - 24.0, view.y - 24.0, view.w + 48.0, view.h + 48.0);
    draw_mires(world, d);
    for (i, p) in g.props.iter().enumerate() {
        if !near.contains(p.at) || world.tuning.valley.in_mire(p.at) {
            continue;
        }
        d.ellipse(p.at + vec2(2.5, 3.0), p.shadow.x, p.shadow.y, Color::BLACK)
            .blend(Blend::Darker)
            .tag("prop", i as u32);
        d.sprite(p.sprite, p.at)
            .frame(p.frame)
            .tag("prop", i as u32);
    }
}

/// Tar pits: a dark pool with a soft rim, a gloss, and bubbles that swell
/// and burst.
fn draw_mires(world: &World, d: &mut DrawList) {
    for (i, m) in world.tuning.valley.mires.iter().enumerate() {
        let c = crate::pt([m[0], m[1]]);
        let (rx, ry) = (crate::yd(m[2]), crate::yd(m[3]));
        let tag = i as u32;
        let seed = i as u32 * 31 + 5;
        // Ground stained dark round the edge, then the sticky rim.
        d.polygon(
            &blob(c, rx + 7.0, ry + 5.0, seed, 0.16),
            Color::hex(0x3a2a1e).with_alpha(120),
        )
        .tag("mire", tag);
        d.polygon(
            &blob(c, rx + 2.5, ry + 2.0, seed + 1, 0.12),
            Color::hex(0x2e2118),
        )
        .tag("mire", tag);
        // Little pools that have crept out from the main one.
        for k in 0..3u32 {
            let h = mix(seed * 13 + k);
            let a = (h % 628) as f32 / 100.0;
            let at = c + vec2(
                engine::trig::cos(a) * rx * 0.95,
                engine::trig::sin(a) * ry * 0.95,
            );
            let r = 3.0 + (h >> 12) as f32 % 4.0;
            d.polygon(
                &blob(at, r + 1.5, r * 0.7 + 1.0, h, 0.2),
                Color::hex(0x2e2118),
            )
            .tag("mire", tag);
            d.polygon(&blob(at, r, r * 0.7, h + 1, 0.2), Color::hex(0x1a130e))
                .tag("mire", tag);
        }
        // The tar itself, warm black, darker toward the middle.
        d.polygon(&blob(c, rx, ry, seed + 2, 0.1), Color::hex(0x1f1610))
            .tag("mire", tag);
        d.polygon(
            &blob(
                c + vec2(rx * 0.05, ry * 0.08),
                rx * 0.72,
                ry * 0.68,
                seed + 3,
                0.12,
            ),
            Color::hex(0x140e0a),
        )
        .tag("mire", tag);
        // Sheen: the sky caught in long low streaks on the surface.
        for (k, (fx, fy, fw)) in [(-0.3, -0.45, 0.45), (0.2, -0.2, 0.3), (-0.05, 0.35, 0.25)]
            .into_iter()
            .enumerate()
        {
            let from = c + vec2((fx - fw * 0.5) * rx, fy * ry);
            let to = c + vec2((fx + fw * 0.5) * rx, fy * ry + 1.0);
            let alpha = if k == 0 { 120 } else { 70 };
            d.stroke(
                &[from, (from + to) * 0.5 - vec2(0.0, 1.0), to],
                1.5,
                Color::hex(0x9a8f7e).with_alpha(alpha),
            )
            .tag("mire", tag);
        }
        // A rib cage half sunk at the edge: something big got stuck here.
        if i == 0 {
            let at = c + vec2(rx * 0.45, ry * 0.25);
            for k in 0..4 {
                let x = at.x + k as f32 * 4.0;
                let rib = [
                    vec2(x - 1.0, at.y + 3.0),
                    vec2(x, at.y - 3.0),
                    vec2(x + 2.5, at.y - 5.0),
                ];
                d.stroke(&rib, 1.5, Color::hex(0xd8ccb0))
                    .tag("mire_bones", tag);
            }
            d.stroke(
                &[at + vec2(-2.0, -2.0), at + vec2(15.0, -3.0)],
                2.0,
                Color::hex(0xc8bc9e),
            )
            .tag("mire_bones", tag);
        }
        for k in 0..4u32 {
            // Each bubble has its own place and beat.
            let h = mix(i as u32 * 7 + k);
            let fx = ((h >> 8) % 1000) as f32 / 1000.0 - 0.5;
            let fy = ((h >> 18) % 1000) as f32 / 1000.0 - 0.5;
            let at = c + vec2(fx * rx * 1.1, fy * ry * 1.1);
            let beat = 70 + h % 50;
            let age = (world.tick + h % 97) % beat;
            if age < 30 {
                let r = 0.8 + age as f32 / 12.0;
                d.circle(at, r, Color::hex(0x2a2018))
                    .tag("mire_bubble", tag);
                d.circle(
                    at + vec2(-r * 0.35, -r * 0.35),
                    (r * 0.35).max(0.6),
                    Color::hex(0x8a806e).with_alpha(150),
                )
                .tag("mire_bubble", tag);
            }
        }
    }
}

fn mix(n: u32) -> u32 {
    n.wrapping_mul(2_654_435_761) ^ (n >> 7)
}

/// An uneven ellipse: its edge wanders in and out by up to `wobble` of its size.
fn blob(c: Vec2, rx: f32, ry: f32, seed: u32, wobble: f32) -> Vec<Vec2> {
    let count = ((rx.max(ry) * 0.8) as usize).clamp(14, 64);
    let h = mix(seed);
    let (p1, p2) = ((h % 628) as f32 / 100.0, ((h >> 10) % 628) as f32 / 100.0);
    (0..count)
        .map(|n| {
            let a = n as f32 / count as f32 * std::f32::consts::TAU;
            let w = 1.0
                + wobble
                    * (0.6 * engine::trig::sin(a * 3.0 + p1)
                        + 0.4 * engine::trig::sin(a * 5.0 + p2));
            c + vec2(engine::trig::cos(a) * rx * w, engine::trig::sin(a) * ry * w)
        })
        .collect()
}

/// The village's ground: grass, the earth trodden bare round the fire, paths
/// out to each station and the gate, and woods round the edge.
pub fn village(world: &World) -> Rc<Ground> {
    let t = &world.tuning.village;
    let mut key: Vec<u32> = Vec::new();
    for r in t
        .huts
        .iter()
        .chain(t.stations.iter().map(|s| &s.area))
        .chain([&t.gate])
    {
        key.extend(r.iter().map(|v| v.to_bits()));
    }
    key.extend(t.fire.iter().map(|v| v.to_bits()));
    VILLAGE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some((k, g)) = cache.as_ref()
            && *k == key
        {
            return g.clone();
        }
        let g = Rc::new(build_village(world));
        *cache = Some((key, g.clone()));
        g
    })
}

thread_local! {
    static VILLAGE: RefCell<Option<(Vec<u32>, Rc<Ground>)>> = const { RefCell::new(None) };
}

fn build_village(world: &World) -> Ground {
    let t = &world.tuning.village;
    let mut map = Map::load::<World>("village");
    let fire = pt(t.fire);
    let gate = rect_of(t.gate);
    let size = crate::village::SIZE;
    let huts: Vec<Rect> = t.huts.iter().map(|h| rect_of(*h)).collect();
    let mut trails = vec![vec![
        fire,
        gate.center(),
        vec2(size.x + yd(2.0), gate.center().y),
    ]];
    for s in &t.stations {
        trails.push(vec![fire, rect_of(s.area).center()]);
    }
    let cols = map.width().min((size.x / yd(1.0)) as u32);
    let rows = map.height().min((size.y / yd(1.0)) as u32);
    let mut grid = vec!["v_grass"; (cols * rows) as usize];
    let edge = vec2(size.x, size.y);
    let open = |c: Vec2| c.x > size.x - yd(14.0) && (c.y - gate.center().y).abs() < yd(10.0);
    for row in 0..rows {
        for col in 0..cols {
            let c = vec2((col as f32 + 0.5) * yd(1.0), (row as f32 + 0.5) * yd(1.0));
            let wobble = field(c, 20.0, 61) - 0.5;
            let kind = if to_any(&trails, c) < yd(1.3) + wobble * yd(1.0) {
                "v_path"
            } else if c.distance(fire) < yd(13.0) * (1.0 + wobble * 0.4)
                || huts.iter().any(|h| {
                    let d = c - h.center();
                    let (rx, ry) = (h.w / 2.0 + yd(2.5), h.h / 2.0 + yd(2.5));
                    (d.x / rx) * (d.x / rx) + (d.y / ry) * (d.y / ry) < 1.0 + wobble * 0.5
                })
            {
                "v_dirt"
            } else if !open(c) && border(c, edge) < yd(5.0) + field(c, 50.0, 62) * yd(9.0) - yd(2.0)
            {
                "v_woods"
            } else {
                "v_grass"
            };
            grid[(row * cols + col) as usize] = kind;
        }
    }
    for row in 0..rows {
        for col in 0..cols {
            let kind = grid[(row * cols + col) as usize];
            if kind != "v_grass" {
                map.set(Cell::new(col, row), kind);
            }
        }
    }
    let kind_at = |p: Vec2| -> &'static str {
        let (col, row) = ((p.x / yd(1.0)).floor(), (p.y / yd(1.0)).floor());
        if col < 0.0 || row < 0.0 || col >= cols as f32 || row >= rows as f32 {
            return "v_woods";
        }
        grid[(row as u32 * cols + col as u32) as usize]
    };
    // Trees in the woods, thickest at the edge; a bush or two out in the
    // grass where nothing stands.
    let mut props = Vec::new();
    let step = yd(5.0);
    for gy in -1..=(size.y / step) as i32 {
        for gx in -1..=(size.x / step) as i32 {
            let h = hash(gx, gy, 9301);
            let p = vec2(
                (gx as f32 + 0.15 + unit(h, 1) * 0.7) * step,
                (gy as f32 + 0.15 + unit(h, 2) * 0.7) * step,
            );
            let pick = unit(h, 4);
            let frame = hash(gx, gy, 78) % 3;
            let near_hut = huts.iter().any(|r| off_rect(r, p) < yd(5.0));
            let prop = match kind_at(p) {
                "v_woods" if unit(h, 3) < 0.85 && !near_hut => Some(woods_prop(Look::Ravine, pick)),
                "v_grass"
                    if unit(h, 3) < 0.03
                        && !near_hut
                        && p.distance(fire) > yd(20.0)
                        && to_any(&trails, p) > yd(4.0) =>
                {
                    Some(("bush", 3, vec2(7.0, 4.0)))
                }
                _ => None,
            };
            if let Some((sprite, frames, shadow)) = prop {
                props.push(Prop {
                    sprite,
                    frame: frame % frames,
                    at: p,
                    shadow,
                });
            }
        }
    }
    props.sort_by(|a, b| a.at.y.total_cmp(&b.at.y));
    Ground { map, props }
}

/// Draws the village's ground and its trees.
pub fn draw_village(world: &World, d: &mut DrawList) {
    let g = village(world);
    d.tiles(&g.map).tag("village", 0);
    for (i, p) in g.props.iter().enumerate() {
        d.ellipse(p.at + vec2(2.5, 3.0), p.shadow.x, p.shadow.y, Color::BLACK)
            .blend(Blend::Darker)
            .tag("tree", i as u32);
        d.sprite(p.sprite, p.at)
            .frame(p.frame)
            .tag("tree", i as u32);
    }
}
