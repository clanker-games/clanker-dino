//! The scenery: how each region and the village look. Nothing here is state
//! and nothing here is gameplay: the ground, plants, rock faces and props are
//! drawn from the region's shapes in `[valley]` and a hash of where they
//! stand, so a tuft keeps its place on every frame and in every run. Each
//! region names its look in `[valley] look`; the look picks the colors and
//! what grows there.
//!
//! The light falls from the top left: faces turned south show as cliffs, and
//! shadows fall down and to the right. Ground stays darker and lower in
//! contrast than the figures, so dinosaurs, villagers, spears and rings read
//! over it.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// What a region looks like.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Look {
    /// The first valley: olive grass, gray rock, shrubs and cycads.
    #[default]
    Ravine,
    /// Fern flats: deep green, ferns everywhere, tree ferns, pools, mossy rock.
    Flats,
    /// Ash ridge: dark ash, dead trees, cinders, black basalt.
    Ridge,
    /// The Old basin: red clay, cracked mud, bones, sandstone.
    Basin,
}

/// A look's colors, dark to light in each list.
pub struct Palette {
    pub ground: [Color; 4],
    pub pasture: Color,
    pub floor: [Color; 3],
    pub rock: [Color; 3],
    pub face: [Color; 2],
    pub lip: Color,
    pub crack: Color,
    pub trail: [Color; 2],
    /// Plants: dark, middle, light.
    pub leaf: [Color; 3],
    pub stone: [Color; 2],
}

const SHADOW: Color = Color::hex(0x101410);

pub fn palette(look: Look) -> Palette {
    match look {
        Look::Ravine => Palette {
            ground: [
                Color::hex(0x404f28),
                Color::hex(0x47582c),
                Color::hex(0x4e6031),
                Color::hex(0x556836),
            ],
            pasture: Color::hex(0x66783c),
            floor: [
                Color::hex(0x56462f),
                Color::hex(0x625036),
                Color::hex(0x6e5c3e),
            ],
            rock: [
                Color::hex(0x68645e),
                Color::hex(0x737069),
                Color::hex(0x7e7a72),
            ],
            face: [Color::hex(0x3e3a36), Color::hex(0x55514b)],
            lip: Color::hex(0x9a958a),
            crack: Color::hex(0x4a4642),
            trail: [Color::hex(0x5a4a32), Color::hex(0x7a6646)],
            leaf: [
                Color::hex(0x2c3e1e),
                Color::hex(0x3e5a28),
                Color::hex(0x6a8a3e),
            ],
            stone: [Color::hex(0x6e6a62), Color::hex(0x8e8a80)],
        },
        Look::Flats => Palette {
            ground: [
                Color::hex(0x23452a),
                Color::hex(0x284d2e),
                Color::hex(0x2d5532),
                Color::hex(0x335d36),
            ],
            pasture: Color::hex(0x4a7a3a),
            floor: [
                Color::hex(0x3e4430),
                Color::hex(0x484e36),
                Color::hex(0x53583c),
            ],
            rock: [
                Color::hex(0x5a6458),
                Color::hex(0x646e60),
                Color::hex(0x6e786a),
            ],
            face: [Color::hex(0x323a32), Color::hex(0x46503f)],
            lip: Color::hex(0x8a9682),
            crack: Color::hex(0x3e4a3a),
            trail: [Color::hex(0x3e4228), Color::hex(0x5a5c38)],
            leaf: [
                Color::hex(0x1a3a1e),
                Color::hex(0x2f6a2e),
                Color::hex(0x5c9a40),
            ],
            stone: [Color::hex(0x56605a), Color::hex(0x76807a)],
        },
        Look::Ridge => Palette {
            ground: [
                Color::hex(0x302c29),
                Color::hex(0x38332f),
                Color::hex(0x403a34),
                Color::hex(0x48413a),
            ],
            pasture: Color::hex(0x5a5838),
            floor: [
                Color::hex(0x252220),
                Color::hex(0x2c2826),
                Color::hex(0x34302c),
            ],
            rock: [
                Color::hex(0x2e2c34),
                Color::hex(0x37353d),
                Color::hex(0x403e46),
            ],
            face: [Color::hex(0x1a1a1e), Color::hex(0x28272c)],
            lip: Color::hex(0x5e5a64),
            crack: Color::hex(0x7a3a22),
            trail: [Color::hex(0x24201d), Color::hex(0x4a4238)],
            leaf: [
                Color::hex(0x2a221c),
                Color::hex(0x4a3c30),
                Color::hex(0x6e5e4a),
            ],
            stone: [Color::hex(0x24222a), Color::hex(0x4a4852)],
        },
        Look::Basin => Palette {
            ground: [
                Color::hex(0x7c523c),
                Color::hex(0x855940),
                Color::hex(0x8e6046),
                Color::hex(0x96674b),
            ],
            pasture: Color::hex(0x5a5e30),
            floor: [
                Color::hex(0x9c8062),
                Color::hex(0xa68a6a),
                Color::hex(0xb09472),
            ],
            rock: [
                Color::hex(0x9a6a48),
                Color::hex(0xa47250),
                Color::hex(0xae7a56),
            ],
            face: [Color::hex(0x482c1e), Color::hex(0x663e2a)],
            lip: Color::hex(0xd0a47a),
            crack: Color::hex(0x4e3224),
            trail: [Color::hex(0x6a4634), Color::hex(0xa88a68)],
            leaf: [
                Color::hex(0x3a3a22),
                Color::hex(0x5a5c30),
                Color::hex(0x8a8a4a),
            ],
            stone: [Color::hex(0x6a4a38), Color::hex(0xb09074)],
        },
    }
}

/// A fixed hash of a cell and a salt: the same on every frame and machine.
pub fn hash(x: i32, y: i32, salt: u32) -> u32 {
    let mut h = (x as u32)
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add((y as u32).wrapping_mul(0x85EB_CA77))
        .wrapping_add(salt.wrapping_mul(0xC2B2_AE3D));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    h
}

/// A number from 0 to 1 from a hash and which of its draws this is.
pub fn unit(h: u32, n: u32) -> f32 {
    (hash(h as i32, n as i32, 77) % 10_000) as f32 / 10_000.0
}

/// A soft shadow on the ground, down and right of `at`.
pub fn shadow(d: &mut DrawList, at: Vec2, rx: f32, ry: f32, alpha: u8) {
    d.ellipse(at + vec2(1.5, 2.0), rx, ry, SHADOW.with_alpha(alpha));
}

/// A few blades of grass.
pub fn tuft(d: &mut DrawList, at: Vec2, h: u32, dark: Color, light: Color) {
    let n = 3 + h % 3;
    for k in 0..n {
        let lean = (k as f32 - (n - 1) as f32 / 2.0) * 1.1 + (unit(h, k) - 0.5);
        let tall = 2.5 + unit(h, k + 10) * 2.5;
        let color = if k % 2 == 0 { dark } else { light };
        d.line(at, at + vec2(lean, -tall), color);
    }
}

/// A fern seen from above: fronds from a middle, each with its leaflets.
pub fn fern(d: &mut DrawList, at: Vec2, size: f32, h: u32, leaf: &[Color; 3]) {
    shadow(d, at, size * 0.8, size * 0.5, 60);
    let n = 5 + h % 3;
    let turn = unit(h, 1) * std::f32::consts::TAU;
    for k in 0..n {
        let a = turn + k as f32 * std::f32::consts::TAU / n as f32;
        let dir = Vec2::from_angle(a);
        let side = dir.perpendicular();
        let len = size * (0.75 + unit(h, k + 2) * 0.35);
        let bend = side * (len * 0.18);
        let mid = at + dir * (len * 0.55) + bend * 0.6;
        let tip = at + dir * len + bend;
        d.stroke(&[at, mid, tip], 2.6, leaf[1]);
        d.stroke(&[at, mid, tip], 1.0, leaf[2].with_alpha(150));
        // Leaflets: short ticks along the frond.
        for s in 1..4 {
            let p = at + dir * (len * s as f32 / 4.2) + bend * (s as f32 / 4.0);
            let w = len * 0.16 * (1.2 - s as f32 / 4.0);
            d.line(p - side * w, p + side * w, leaf[0]);
        }
    }
}

/// A tree fern: a big crown of fronds over its trunk.
pub fn tree_fern(d: &mut DrawList, at: Vec2, size: f32, h: u32, leaf: &[Color; 3]) {
    shadow(d, at + vec2(3.0, 3.0), size, size * 0.7, 80);
    fern(d, at, size, h, leaf);
    d.circle(at, 2.0, Color::hex(0x3a2a1c));
    d.circle(at + vec2(-0.5, -0.5), 1.0, Color::hex(0x5a4430));
}

/// A cycad or palm-like crown: stiff spikes from a middle.
pub fn cycad(d: &mut DrawList, at: Vec2, size: f32, h: u32, leaf: &[Color; 3]) {
    shadow(d, at + vec2(1.0, 1.0), size * 0.8, size * 0.6, 70);
    let n = 7 + h % 4;
    let turn = unit(h, 3) * std::f32::consts::TAU;
    for k in 0..n {
        let a = turn + k as f32 * std::f32::consts::TAU / n as f32;
        let tip = at + Vec2::from_angle(a) * size * (0.8 + unit(h, k + 5) * 0.3);
        d.stroke(&[at, tip], 2.0, leaf[0]);
        d.line(at, tip, leaf[1]);
    }
    d.circle(at, 1.5, leaf[2]);
}

/// A bush: a few round clumps, lit on their top left.
pub fn shrub(d: &mut DrawList, at: Vec2, size: f32, h: u32, leaf: &[Color; 3]) {
    shadow(d, at + vec2(1.0, 1.0), size * 1.2, size * 0.8, 80);
    let n = 3 + h % 3;
    let mut lumps = Vec::with_capacity(n as usize);
    for k in 0..n {
        let a = unit(h, k) * std::f32::consts::TAU;
        let r = size * (0.45 + unit(h, k + 9) * 0.3);
        let p = at + Vec2::from_angle(a) * size * 0.45;
        lumps.push((p, r));
    }
    for (p, r) in &lumps {
        d.ellipse(*p, *r + 0.8, *r + 0.8, leaf[0]);
    }
    for (p, r) in &lumps {
        d.ellipse(*p, *r, *r, leaf[1]);
    }
    for (p, r) in &lumps {
        d.ellipse(
            *p - vec2(r * 0.3, r * 0.35),
            r * 0.45,
            r * 0.4,
            leaf[2].with_alpha(140),
        );
    }
}

/// A stone, lit on its top left.
pub fn stone(d: &mut DrawList, at: Vec2, r: f32, colors: &[Color; 2]) {
    shadow(d, at, r * 1.1, r * 0.8, 90);
    d.ellipse(at, r * 1.15, r * 0.9, colors[0]);
    d.ellipse(at - vec2(r * 0.3, r * 0.3), r * 0.55, r * 0.4, colors[1]);
}

/// A dead tree from above: bare branches forking out of the trunk.
pub fn dead_tree(d: &mut DrawList, at: Vec2, size: f32, h: u32) {
    let bark = Color::hex(0x3a2e26);
    let pale = Color::hex(0x6a5a4a);
    // The shadow of the bare crown, long and thin, down and right.
    for k in 0..4 {
        let a = unit(h, k) * std::f32::consts::TAU;
        let tip = at + Vec2::from_angle(a) * size;
        d.stroke(
            &[at + vec2(3.0, 4.0), tip + vec2(3.0, 4.0)],
            1.5,
            SHADOW.with_alpha(70),
        );
    }
    let n = 4 + h % 3;
    for k in 0..n {
        let a = unit(h, k) * std::f32::consts::TAU;
        let dir = Vec2::from_angle(a);
        let len = size * (0.6 + unit(h, k + 20) * 0.4);
        let fork = at + dir * (len * 0.55);
        let tip = at + dir * len;
        d.stroke(&[at, fork, tip], 2.0, bark);
        let twig = Vec2::from_angle(a + 0.7) * (len * 0.35);
        d.stroke(&[fork, fork + twig], 1.0, bark);
        d.line(at, fork, pale);
    }
    d.circle(at, 2.5, bark);
    d.circle(at + vec2(-0.7, -0.7), 1.2, pale);
}

/// A skeleton long picked clean: a spine, ribs and a skull.
pub fn bones(d: &mut DrawList, at: Vec2, size: f32, h: u32) {
    let bone = Color::hex(0xd8ccb0);
    let dim = Color::hex(0xa89c80);
    let a = unit(h, 0) * std::f32::consts::TAU;
    let dir = Vec2::from_angle(a);
    let side = dir.perpendicular();
    let head = at + dir * size;
    let tail = at - dir * size * 1.2;
    d.stroke(&[tail, at, head], 1.5, dim);
    for k in 0..5 {
        let p = at + dir * (size * (0.6 - k as f32 * 0.3));
        let w = size * 0.55 * (1.0 - k as f32 * 0.12);
        d.stroke(
            &[p + side * w, p + side * (w * 0.4) + dir * 1.5, p],
            1.2,
            bone,
        );
        d.stroke(
            &[p - side * w, p - side * (w * 0.4) + dir * 1.5, p],
            1.2,
            bone,
        );
    }
    d.ellipse(head + dir * 2.5, 3.0, 2.2, bone);
    d.circle(head + dir * 2.5 + side * 1.0, 0.8, Color::hex(0x3a2a20));
}

/// A thin zigzag crack in the ground.
pub fn crack(d: &mut DrawList, at: Vec2, size: f32, h: u32, color: Color) {
    let mut p = at;
    let mut pts = vec![p];
    let a = unit(h, 0) * std::f32::consts::TAU;
    for k in 0..4 {
        let turn = a + (unit(h, k + 1) - 0.5) * 1.6;
        p += Vec2::from_angle(turn) * (size / 4.0);
        pts.push(p);
    }
    d.stroke(&pts, 1.0, color);
}

/// A worn trail through `points`: a dark bed, a lighter middle, pebbles.
pub fn trail(d: &mut DrawList, points: &[Vec2], width: f32, colors: &[Color; 2]) {
    d.stroke(points, width + 2.0, colors[0].with_alpha(140));
    d.stroke(points, width, colors[0].with_alpha(200));
    d.stroke(points, width * 0.5, colors[1].with_alpha(150));
}

/// The shapes of the valley a rock or a floor sits against.
pub struct Sides {
    pub floor_below: bool,
    pub floor_above: bool,
    pub floor_left: bool,
    pub floor_right: bool,
}

fn overlaps_x(a: Rect, b: Rect) -> bool {
    a.x < b.right() && b.x < a.right()
}

fn overlaps_y(a: Rect, b: Rect) -> bool {
    a.y < b.bottom() && b.y < a.bottom()
}

/// Which of a rock's sides a bare floor lies against.
pub fn sides(rock: Rect, floors: &[Rect]) -> Sides {
    let near = |a: f32, b: f32| (a - b).abs() < 1.0;
    Sides {
        floor_below: floors
            .iter()
            .any(|f| overlaps_x(rock, *f) && near(f.y, rock.bottom())),
        floor_above: floors
            .iter()
            .any(|f| overlaps_x(rock, *f) && near(f.bottom(), rock.y)),
        floor_left: floors
            .iter()
            .any(|f| overlaps_y(rock, *f) && near(f.right(), rock.x)),
        floor_right: floors
            .iter()
            .any(|f| overlaps_y(rock, *f) && near(f.x, rock.right())),
    }
}

/// A bare floor: the ravine's bed, a gap, a chute. Darker where a wall above
/// or to its left shades it, with pebbles on it.
pub fn floor(d: &mut DrawList, f: Rect, rocks: &[Rect], pal: &Palette, id: u32) {
    d.rect(f, pal.floor[1]).tag("floor", id);
    d.noise(f, &pal.floor, 10, 31 + id)
        .octaves(2)
        .tag("floor", id);
    // Shade from the walls: down from a wall above, right from a wall left.
    for r in rocks {
        if overlaps_x(*r, f) && (r.bottom() - f.y).abs() < 1.0 {
            let x0 = r.x.max(f.x);
            let x1 = r.right().min(f.right());
            let band = (f.h * 0.35).min(14.0);
            d.gradient(
                Rect::new(x0, f.y, x1 - x0, band),
                &[pal.face[0], pal.floor[0], pal.floor[1]],
            )
            .tag("floor", id);
        }
        if overlaps_y(*r, f) && (r.right() - f.x).abs() < 1.0 {
            let y0 = r.y.max(f.y);
            let y1 = r.bottom().min(f.bottom());
            let band = (f.w * 0.3).min(8.0);
            d.rect(Rect::new(f.x, y0, band, y1 - y0), SHADOW.with_alpha(70))
                .tag("floor", id);
        }
    }
    // Pebbles and grit, by a hash of the floor's cells.
    let step = 9;
    let (x0, y0) = (f.x as i32, f.y as i32);
    let (x1, y1) = (f.right() as i32, f.bottom() as i32);
    let mut y = y0 + 3;
    while y < y1 - 2 {
        let mut x = x0 + 3;
        while x < x1 - 2 {
            let h = hash(x, y, 501 + id);
            if h.is_multiple_of(4) {
                let p = vec2(
                    x as f32 + unit(h, 1) * step as f32,
                    y as f32 + unit(h, 2) * step as f32,
                );
                if f.contains(p) {
                    let r = 0.8 + unit(h, 3) * 1.2;
                    d.ellipse(p, r, r * 0.8, pal.stone[h as usize % 2].with_alpha(200))
                        .tag("floor", id);
                }
            }
            x += step;
        }
        y += step;
    }
}

/// A rock: its shadow on the ground, its top in grain, its lit lip, the cliff
/// face turned south and the cracks in it. All inside its rect but the
/// shadow and a little rubble at its foot.
pub fn rock(d: &mut DrawList, r: Rect, s: &Sides, look: Look, pal: &Palette, id: u32) {
    // The shadow, down and right, on whatever is below.
    d.rect(
        Rect::new(r.x + 4.0, r.y + 5.0, r.w, r.h),
        SHADOW.with_alpha(80),
    )
    .tag("rock", id);
    // The top: grain, then a lit edge top and left and a dark one right.
    d.rect(r, pal.rock[1]).tag("rock", id);
    d.noise(r, &pal.rock, 7, 11 + id).octaves(2).tag("rock", id);
    // The face toward the south, as tall as a cliff of this rock would show.
    let face_h = (r.h * 0.42).clamp(4.0, 13.0);
    let face = Rect::new(r.x, r.bottom() - face_h, r.w, face_h);
    d.gradient(face, &[pal.face[1], pal.face[0], pal.face[0]])
        .tag("rock", id);
    // Strata on the face, upright cracks every few pixels.
    let mut x = r.x + 2.0;
    while x < r.right() - 1.0 {
        let h = hash(x as i32, r.y as i32, 900 + id);
        let top = face.y + unit(h, 0) * face_h * 0.4;
        let bottom = face.bottom() - unit(h, 1) * face_h * 0.3;
        d.line(vec2(x, top), vec2(x, bottom), pal.face[0].with_alpha(180))
            .tag("rock", id);
        x += 3.0 + (h % 5) as f32;
    }
    // The lip where the top meets the face, and the top's lit edges.
    d.line(
        vec2(r.x, face.y),
        vec2(r.right() - 1.0, face.y),
        pal.lip.with_alpha(200),
    )
    .tag("rock", id);
    d.line(vec2(r.x, r.y), vec2(r.right() - 1.0, r.y), pal.lip)
        .tag("rock", id);
    d.line(vec2(r.x, r.y), vec2(r.x, face.y), pal.lip.with_alpha(160))
        .tag("rock", id);
    d.line(
        vec2(r.right() - 1.0, r.y),
        vec2(r.right() - 1.0, r.bottom() - 1.0),
        pal.face[0],
    )
    .tag("rock", id);
    // A floor east of a wall: the wall's east side is in shade.
    if s.floor_right {
        d.gradient(
            Rect::new(r.right() - 4.0, r.y, 4.0, r.h),
            &[pal.face[1], pal.face[0]],
        )
        .tag("rock", id);
    }
    // A floor west of a wall: its west side catches the light.
    if s.floor_left {
        d.rect(
            Rect::new(r.x, r.y, 2.0, face.y - r.y),
            pal.lip.with_alpha(120),
        )
        .tag("rock", id);
    }
    // Cracks and what grows or glows on the top.
    let top = Rect::new(r.x + 2.0, r.y + 2.0, r.w - 4.0, face.y - r.y - 3.0);
    if top.w > 4.0 && top.h > 3.0 {
        let n = ((r.w * r.h) / 500.0).clamp(1.0, 24.0) as u32;
        for c in 0..n {
            let h = hash(r.x as i32 + c as i32 * 17, r.y as i32, 950 + id);
            let p = vec2(top.x + unit(h, 1) * top.w, top.y + unit(h, 2) * top.h);
            let len = 4.0 + unit(h, 3) * 6.0;
            let mut pts = vec![p];
            let mut q = p;
            for s2 in 0..3 {
                let a = unit(h, 4) * std::f32::consts::TAU + (unit(h, 5 + s2) - 0.5);
                q += Vec2::from_angle(a) * (len / 3.0);
                q = vec2(
                    q.x.clamp(top.x, top.right()),
                    q.y.clamp(top.y, top.bottom()),
                );
                pts.push(q);
            }
            let color = if look == Look::Ridge {
                // Ash ridge's basalt: an old glow in a few cracks.
                if h.is_multiple_of(3) {
                    pal.crack
                } else {
                    pal.face[0]
                }
            } else {
                pal.crack
            };
            d.stroke(&pts, 1.0, color).tag("rock", id);
            match look {
                Look::Flats => {
                    let m = vec2(top.x + unit(h, 8) * top.w, top.y + unit(h, 9) * top.h);
                    let rr = 1.5 + unit(h, 10) * 2.5;
                    d.ellipse(m, rr, rr * 0.7, Color::hex(0x3e6a30).with_alpha(200))
                        .tag("rock", id);
                }
                Look::Basin => {
                    let y = top.y + unit(h, 8) * top.h;
                    d.line(
                        vec2(top.x, y),
                        vec2(top.right(), y),
                        pal.rock[2].with_alpha(90),
                    )
                    .tag("rock", id);
                }
                _ => {}
            }
        }
    }
    // Rubble at the foot of the face, on the ground outside it.
    if !s.floor_below {
        let mut x = r.x + 2.0;
        while x < r.right() - 2.0 {
            let h = hash(x as i32, r.bottom() as i32, 970 + id);
            if h.is_multiple_of(3) {
                let p = vec2(x, r.bottom() + 1.0 + unit(h, 1) * 2.0);
                let rr = 1.0 + unit(h, 2) * 1.5;
                d.ellipse(p, rr * 1.2, rr, pal.stone[0]).tag("rock", id);
                d.ellipse(p - vec2(0.4, 0.4), rr * 0.5, rr * 0.4, pal.stone[1])
                    .tag("rock", id);
            }
            x += 5.0;
        }
    }
}
