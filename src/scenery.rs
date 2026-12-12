//! The scenery's shared parts: each region's look, the hash that fixes where
//! things stand, and soft shadows. Nothing here is state and nothing here is
//! gameplay. The ground, rock, plants and props themselves are sprites and
//! ground tiles in `assets/` (drawn by `art/make_assets.py`), laid out for
//! each region by src/terrain.rs.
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

const SHADOW: Color = Color::hex(0x101410);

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
