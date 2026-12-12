//! The camera follows the player, leans toward where they aim, and never
//! shows past the valley's edge, but for the top: it can go up by the HUD's
//! height, so nothing at the valley's north edge is under it.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::World;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CameraTuning {
    /// The part of the way toward the pointer the view leans.
    pub lean: f32,
    /// The part of the way to where it should be that the view goes each step.
    pub follow: f32,
}

/// Where the view's top-left should be.
fn target(world: &World, input: Option<&Input>) -> Vec2 {
    let (w, h) = <World as Game>::CANVAS_SIZE;
    let (w, h) = (w as f32, h as f32);
    let mut center = world.player.pos;
    if let Some((x, y)) = input.and_then(|i| i.pointer) {
        let at = world.camera + vec2(x as f32, y as f32);
        center = center + (at - center) * world.tuning.camera.lean;
    }
    let b = world.tuning.valley.bounds();
    let top = b.y - crate::hud::height(world);
    vec2(
        (center.x - w / 2.0).clamp(b.x, (b.right() - w).max(b.x)),
        (center.y - h / 2.0).clamp(top, (b.bottom() - h).max(top)),
    )
}

/// The view straight to its place, as a hunt starts.
pub fn snap(world: &mut World) {
    world.view = target(world, None);
    world.camera = vec2(world.view.x.round(), world.view.y.round());
}

/// One step of the view toward its place, in whole pixels so the art stays on
/// the grid.
pub fn follow(world: &mut World, input: &Input) {
    let to = target(world, Some(input));
    let part = world.tuning.camera.follow.clamp(0.0, 1.0);
    world.view = world.view + (to - world.view) * part;
    world.camera = vec2(world.view.x.round(), world.view.y.round());
}
