//! The one region: a valley with a ravine walled by rock, a pasture west of
//! it where the herd grazes, a rock wall north of the pasture with a gap in
//! it, and the trail home at the south-west corner (design, M1 and M2). Its
//! shapes are rects in `[valley]`, in yards, so the ground is tuned while it is
//! watched. Nothing walks through the rock: the ravine and the gap are
//! corridors, and the traps sit above them.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::scenery::{self, Look, Palette};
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

/// The valley's ground, as seen through `view` (the camera's rect): the
/// look's ground and its patches, the pasture, the trail home, the bare
/// floors, the rock, and the plants and stones scattered over the rest.
pub fn draw(valley: &ValleyTuning, view: Rect, d: &mut DrawList) {
    let pal = scenery::palette(valley.look);
    let b = valley.bounds();
    d.rect(b, pal.ground[1]).tag("ground", 0);
    d.noise(b, &pal.ground, 26, 7).octaves(2).tag("ground", 1);
    let floors: Vec<Rect> = valley.floors().collect();
    let rocks: Vec<Rect> = valley.rocks().collect();
    let near = Rect::new(view.x - 48.0, view.y - 48.0, view.w + 96.0, view.h + 96.0);
    patches(valley, near, &pal, d);
    // The pasture: a softer, lighter patch where the herd grazes.
    let r = crate::yd(valley.pasture_radius);
    d.ellipse(
        valley.pasture(),
        r * 1.25,
        r * 1.05,
        pal.pasture.with_alpha(70),
    )
    .tag("ground", 2);
    d.ellipse(
        valley.pasture(),
        r * 1.05,
        r * 0.85,
        pal.pasture.with_alpha(90),
    )
    .tag("ground", 2);
    // The trail home.
    let home = valley.home();
    let start = pt(valley.start);
    scenery::trail(
        d,
        &[home, vec2(home.x + 40.0, home.y - 30.0), start],
        9.0,
        &pal.trail,
    );
    // The bare floors, then the rock, its face to the south.
    for (i, floor) in floors.iter().enumerate() {
        scenery::floor(d, *floor, &rocks, &pal, i as u32);
    }
    for (i, rock) in rocks.iter().enumerate() {
        let sides = scenery::sides(*rock, &floors);
        scenery::rock(d, *rock, &sides, valley.look, &pal, i as u32);
    }
    plants(valley, near, &rocks, &floors, &pal, d);
}

/// Is `p` clear of rock and floor by `margin` pixels?
fn clear(p: Vec2, margin: f32, rocks: &[Rect], floors: &[Rect]) -> bool {
    let grow = |r: &Rect| {
        Rect::new(
            r.x - margin,
            r.y - margin,
            r.w + margin * 2.0,
            r.h + margin * 2.0,
        )
    };
    !rocks.iter().any(|r| grow(r).contains(p)) && !floors.iter().any(|f| grow(f).contains(p))
}

/// The cells of a grid of `step` pixels that lie in `area` and the valley,
/// each with its fixed hash.
fn cells(valley: &ValleyTuning, area: Rect, step: i32, salt: u32) -> Vec<(Vec2, u32)> {
    let b = valley.bounds();
    let x0 = (area.x.max(b.x) as i32).div_euclid(step) * step;
    let y0 = (area.y.max(b.y) as i32).div_euclid(step) * step;
    let x1 = area.right().min(b.right()) as i32;
    let y1 = area.bottom().min(b.bottom()) as i32;
    let mut out = Vec::new();
    let mut y = y0;
    while y < y1 {
        let mut x = x0;
        while x < x1 {
            let h = scenery::hash(x, y, salt);
            let p = vec2(
                x as f32 + scenery::unit(h, 1) * step as f32,
                y as f32 + scenery::unit(h, 2) * step as f32,
            );
            if b.contains(p) {
                out.push((p, h));
            }
            x += step;
        }
        y += step;
    }
    out
}

/// Big ground features, under everything else: pools and moss on the flats,
/// cinder fields on the ridge, cracked mud on the basin, darker clover in
/// the ravine.
fn patches(valley: &ValleyTuning, area: Rect, pal: &Palette, d: &mut DrawList) {
    for (n, (p, h)) in cells(valley, area, 96, 41).into_iter().enumerate() {
        let id = n as u32;
        let rx = 16.0 + scenery::unit(h, 3) * 26.0;
        let ry = rx * (0.45 + scenery::unit(h, 4) * 0.3);
        match valley.look {
            Look::Ravine => {
                if h.is_multiple_of(3) {
                    d.ellipse(p, rx, ry, pal.leaf[0].with_alpha(60))
                        .tag("patch", id);
                }
            }
            Look::Flats => {
                if h.is_multiple_of(4) {
                    // A still pool, its edge lit on the far side.
                    let (rx, ry) = (rx * 0.45, ry * 0.45);
                    d.ellipse(p, rx + 2.0, ry + 2.0, Color::hex(0x1e3a26))
                        .tag("patch", id);
                    d.ellipse(p, rx, ry, Color::hex(0x234a4a)).tag("patch", id);
                    d.ellipse(p + vec2(1.0, 1.0), rx * 0.8, ry * 0.7, Color::hex(0x2a5656))
                        .tag("patch", id);
                    d.ellipse(
                        p - vec2(rx * 0.35, ry * 0.3),
                        rx * 0.3,
                        ry * 0.18,
                        Color::hex(0x5a8a7a).with_alpha(120),
                    )
                    .tag("patch", id);
                } else if h % 4 == 1 {
                    d.ellipse(p, rx, ry, pal.leaf[1].with_alpha(55))
                        .tag("patch", id);
                }
            }
            Look::Ridge => {
                if h.is_multiple_of(3) {
                    d.ellipse(p, rx, ry, Color::hex(0x1e1c1c).with_alpha(110))
                        .tag("patch", id);
                } else if h % 3 == 1 {
                    // Pale ash blown into a streak.
                    d.stroke(
                        &[p - vec2(rx, ry * 0.2), p + vec2(rx, -ry * 0.1)],
                        3.0 + ry * 0.2,
                        Color::hex(0x6a645c).with_alpha(60),
                    )
                    .tag("patch", id);
                }
            }
            Look::Basin => {
                if h % 3 != 2 {
                    // A mud flat, dried and split into plates.
                    d.ellipse(p, rx + 2.0, ry + 2.0, pal.ground[0].with_alpha(160))
                        .tag("patch", id);
                    d.ellipse(p, rx, ry, Color::hex(0x64402e)).tag("patch", id);
                    for k in 0..(4 + h % 4) {
                        let hk = scenery::hash(p.x as i32, p.y as i32, 60 + k);
                        let a = vec2(
                            p.x + (scenery::unit(hk, 1) - 0.5) * rx * 1.4,
                            p.y + (scenery::unit(hk, 2) - 0.5) * ry * 1.4,
                        );
                        scenery::crack(d, a, rx * 0.5, hk, Color::hex(0x3a2418));
                    }
                }
            }
        }
    }
}

/// The small things: grass, ferns, shrubs, stones, dead trees, bones and
/// cracks, by the look, never on rock or a floor.
fn plants(
    valley: &ValleyTuning,
    area: Rect,
    rocks: &[Rect],
    floors: &[Rect],
    pal: &Palette,
    d: &mut DrawList,
) {
    let pasture = valley.pasture();
    let pr = crate::yd(valley.pasture_radius);
    let dry = [pal.leaf[1], pal.leaf[2]];
    for (p, h) in cells(valley, area, 18, 17) {
        if !clear(p, 4.0, rocks, floors) {
            continue;
        }
        let roll = h % 100;
        let in_pasture = p.distance(pasture) < pr;
        let size = scenery::unit(h, 7);
        match valley.look {
            Look::Ravine => match roll {
                0..=21 => scenery::tuft(d, p, h, pal.leaf[1], pal.leaf[2]),
                22..=25 => scenery::shrub(d, p, 5.0 + size * 4.0, h, &pal.leaf),
                26..=27 => scenery::cycad(d, p, 6.0 + size * 4.0, h, &pal.leaf),
                28..=31 => scenery::stone(d, p, 1.5 + size * 2.0, &pal.stone),
                32..=37 if in_pasture => flowers(d, p, h, Color::hex(0xd8d070)),
                _ => {}
            },
            Look::Flats => match roll {
                0..=31 => scenery::fern(d, p, 5.0 + size * 4.0, h, &pal.leaf),
                32..=33 if !in_pasture => {
                    scenery::tree_fern(d, p, 13.0 + size * 5.0, h, &pal.leaf);
                }
                34..=45 => scenery::tuft(d, p, h, pal.leaf[1], pal.leaf[2]),
                46..=47 => scenery::stone(d, p, 1.5 + size * 1.5, &pal.stone),
                48..=55 if in_pasture => flowers(d, p, h, Color::hex(0xe0e0f0)),
                _ => {}
            },
            Look::Ridge => match roll {
                0..=2 if !in_pasture => scenery::dead_tree(d, p, 9.0 + size * 6.0, h),
                3..=12 => scenery::stone(d, p, 1.2 + size * 2.2, &pal.stone),
                13..=20 => scenery::crack(d, p, 8.0 + size * 8.0, h, Color::hex(0x1e1a18)),
                21..=23 => {
                    scenery::crack(d, p, 6.0 + size * 4.0, h, pal.crack.with_alpha(170));
                }
                24..=33 if in_pasture => scenery::tuft(d, p, h, dry[0], dry[1]),
                24..=27 => scenery::tuft(d, p, h, pal.leaf[0], pal.leaf[1]),
                _ => {}
            },
            Look::Basin => match roll {
                0..=5 => scenery::crack(d, p, 8.0 + size * 8.0, h, pal.crack),
                6..=8 => scenery::shrub(d, p, 4.0 + size * 3.0, h, &pal.leaf),
                9..=16 => scenery::tuft(d, p, h, pal.leaf[1], pal.leaf[2]),
                17..=20 => scenery::stone(d, p, 1.5 + size * 2.0, &pal.stone),
                21 => scenery::cycad(d, p, 7.0 + size * 3.0, h, &pal.leaf),
                22 if !in_pasture && h.is_multiple_of(3) => {
                    scenery::bones(d, p, 6.0 + size * 4.0, h)
                }
                23..=30 if in_pasture => scenery::tuft(d, p, h, dry[0], dry[1]),
                _ => {}
            },
        }
    }
}

/// A few small flowers.
fn flowers(d: &mut DrawList, p: Vec2, h: u32, color: Color) {
    for k in 0..3 {
        let q = p + vec2(
            scenery::unit(h, k + 30) * 5.0,
            scenery::unit(h, k + 40) * 4.0,
        );
        d.circle(q, 0.6, color);
    }
}
