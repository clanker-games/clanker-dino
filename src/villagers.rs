//! The people at home, walking about the village between hunts: each goes
//! back and forth between a hut's door, or a station, and the fire, and
//! stands a while at each end. They are scenery: where each is comes from
//! the tick alone, so they keep no state, take no part in the step and stop
//! nobody.

use engine::prelude::*;

use crate::player::{person_frame, pose};
use crate::village::VillageTuning;
use crate::{World, pt, rect_of};

/// Pixels a second a villager walks: slower than the hunter's 30.
pub const SPEED: f32 = 12.0;

/// How far from the fire's middle a villager stops, in pixels.
const BY_FIRE: f32 = 44.0;

/// A villager's way: from `out`, by a door or a station, to `fire`, by the
/// fire.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Way {
    pub out: Vec2,
    pub fire: Vec2,
}

/// The ways, in the order villagers take them: the huts' doors but the
/// longhouse's, then the hunt board and the workbench, every way ending by
/// the fire on its own side.
pub fn ways(t: &VillageTuning) -> Vec<Way> {
    let fire = pt(t.fire);
    let mut outs: Vec<Vec2> = Vec::new();
    for h in &t.huts {
        let r = rect_of(*h);
        if r.w > r.h * 1.8 {
            continue; // the longhouse: its way to the fire crosses its mat.
        }
        outs.push(outside(r, fire, 8.0));
    }
    for s in &t.stations {
        if s.kind == crate::village::StationKind::Longhouse {
            continue;
        }
        outs.push(outside(rect_of(s.area), fire, 6.0));
    }
    // Interleave huts and stations, so the first few are spread round.
    let order = [1, 4, 3, 5, 0, 2];
    order
        .iter()
        .filter_map(|&i| outs.get(i).copied())
        .chain(outs.iter().copied().skip(order.len()))
        .map(|out| {
            let to = (out - fire).normalized();
            Way {
                out,
                fire: whole(fire + to * BY_FIRE),
            }
        })
        .collect()
}

/// The point `margin` pixels outside `r` on the way from its middle to `to`.
fn outside(r: Rect, to: Vec2, margin: f32) -> Vec2 {
    let c = r.center();
    let dir = (to - c).normalized();
    let hx = r.w / 2.0 + margin;
    let hy = r.h / 2.0 + margin;
    let k = (hx / dir.x.abs().max(1e-4)).min(hy / dir.y.abs().max(1e-4));
    whole(c + dir * k)
}

/// How many walk about: the people at home, up to a way each.
pub fn count(world: &World) -> usize {
    (world.carry.population as usize).min(ways(&world.tuning.village).len())
}

/// Villager `n` at `tick`: where it stands, the way it faces, whether it is
/// walking, and how far it has walked on this leg.
pub fn at(way: Way, n: usize, tick: u32) -> (Vec2, f32, bool, f32) {
    let length = way.out.distance(way.fire);
    let walk = length / SPEED;
    let rest_out = 3.0 + (n % 3) as f32 * 1.5;
    let rest_fire = 5.0 + (n % 2) as f32 * 3.0;
    let cycle = rest_out + walk + rest_fire + walk;
    let t = (tick as f32 / 60.0 + n as f32 * 2.3).rem_euclid(cycle);
    let to_fire = (way.fire - way.out).angle();
    let from_fire = (way.out - way.fire).angle();
    // Whole pixels along the way, so a walker moves one pixel at a time.
    let along = |a: Vec2, b: Vec2, s: f32| whole(a + (b - a).normalized() * s.floor());
    if t < rest_out {
        (way.out, to_fire, false, 0.0)
    } else if t < rest_out + walk {
        let s = (t - rest_out) * SPEED;
        (along(way.out, way.fire, s), to_fire, true, s)
    } else if t < rest_out + walk + rest_fire {
        (way.fire, to_fire, false, 0.0)
    } else {
        let s = (t - rest_out - walk - rest_fire) * SPEED;
        (along(way.fire, way.out, s), from_fire, true, s)
    }
}

/// Every villager now.
pub fn now(world: &World) -> Vec<(Vec2, f32, bool, f32)> {
    let ways = ways(&world.tuning.village);
    (0..count(world))
        .map(|n| at(ways[n], n, world.tick))
        .collect()
}

/// The villagers, with their shadows. They carry nothing.
pub fn draw(world: &World, d: &mut DrawList) {
    for (n, (p, face, moving, walked)) in now(world).into_iter().enumerate() {
        d.ellipse(
            p + vec2(1.0, 2.0),
            3.0,
            1.6,
            Color::hex(0x101810).with_alpha(90),
        )
        .tag("villager", n as u32);
        let pose = if moving { pose::WALK } else { pose::STAND };
        d.sprite("person_member", p)
            .frame(person_frame(face, pose, walked))
            .tag("villager", n as u32);
    }
}

fn whole(p: Vec2) -> Vec2 {
    vec2(p.x.round(), p.y.round())
}
