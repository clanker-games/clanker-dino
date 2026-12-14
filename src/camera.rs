//! The camera follows the player, leans toward where they aim, and never
//! shows past the valley's edge, but for the top: it can go up by the HUD's
//! height, so nothing at the valley's north edge is under it.
//!
//! The view is locked to the player's whole-pixel place, so a step the player
//! takes scrolls the world by exactly that pixel and the hunter stays still on
//! the screen. Only the lean eases: it is worked out from where the pointer is
//! on the screen, never in the world, so moving the view cannot move the lean
//! and the two cannot chase each other (docs/plan.md, "Smooth walking").

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::World;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CameraTuning {
    /// The part of the way toward the pointer the view leans.
    pub lean: f32,
    /// The part of the way to where it should be that the lean goes each step.
    pub follow: f32,
}

/// The engine's one rounding, `floor(v + 0.5)`: where a sprite at `v` lands.
pub fn px(v: f32) -> f32 {
    (v + 0.5).floor()
}

/// Where the lean is headed: from the screen's middle toward the pointer.
/// With the view leaning by `l` of the way to the pointer in the world, the
/// pointer is `1 - l` of that way on the screen, hence the division.
fn lean_target(world: &World, input: Option<&Input>) -> Vec2 {
    let (w, h) = <World as Game>::CANVAS_SIZE;
    let half = vec2(w as f32 / 2.0, h as f32 / 2.0);
    match input.and_then(|i| i.pointer) {
        Some((x, y)) => {
            let l = world.tuning.camera.lean.clamp(0.0, 0.9);
            (vec2(x as f32, y as f32) - half) * (l / (1.0 - l))
        }
        None => Vec2::ZERO,
    }
}

/// The view's top-left, in whole pixels, for the player and the lean now.
fn place(world: &mut World) {
    let (w, h) = <World as Game>::CANVAS_SIZE;
    let (w, h) = (w as f32, h as f32);
    let p = world.player.pos;
    let center = vec2(px(p.x), px(p.y)) + vec2(world.lean.x.round(), world.lean.y.round());
    let b = world.tuning.valley.bounds();
    let top = b.y - crate::hud::height(world);
    let at = vec2(
        (center.x - (w / 2.0).floor()).clamp(b.x, (b.right() - w).max(b.x)),
        (center.y - (h / 2.0).floor()).clamp(top, (b.bottom() - h).max(top)),
    );
    world.camera = vec2(at.x.round(), at.y.round());
}

/// The view straight to its place, as a hunt starts.
pub fn snap(world: &mut World) {
    world.lean = lean_target(world, None);
    place(world);
}

/// One step of the view: the lean eases toward the pointer, and the view goes
/// with the player.
pub fn follow(world: &mut World, input: &Input) {
    let to = lean_target(world, Some(input));
    let part = world.tuning.camera.follow.clamp(0.0, 1.0);
    world.lean = world.lean + (to - world.lean) * part;
    place(world);
}
