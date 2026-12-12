//! The art pass: each region has a look of its own, and its ground reads
//! apart from the others' at a glance; the scenery is the same on every
//! frame; and the village's fire and huts are drawn where they stand.

use dino::scenery::Look;
use dino::{Carry, Tuning, World};
use engine::prelude::*;

mod common;

/// The hunt in region `r`, a second in.
fn hunt_in(r: usize) -> World {
    let tuning = Tuning::default();
    let mut carry = Carry::new(&tuning);
    carry.region = r;
    carry.region_mut(r).found = true;
    let mut world = World::begin(1, tuning, carry, None, "hunt");
    common::hold(&mut world, Input::NONE, 60);
    world
}

/// The mean color of the canvas below the HUD.
fn mean(world: &World) -> [f32; 3] {
    let frame = render(world, Overlay::Off);
    let rgb = frame.rgb();
    let (w, h) = (frame.width() as usize, frame.height() as usize);
    let mut sum = [0.0f32; 3];
    let mut n = 0.0;
    for y in 80..h - 20 {
        for x in 0..w {
            let i = (y * w + x) * 3;
            for c in 0..3 {
                sum[c] += rgb[i + c] as f32;
            }
            n += 1.0;
        }
    }
    sum.map(|s| s / n)
}

#[test]
fn every_region_has_its_own_look() {
    let mut tuning = Tuning::default();
    let mut looks = Vec::new();
    for r in 0..tuning.regions.len() {
        tuning.enter(r);
        looks.push(tuning.valley.look);
    }
    assert_eq!(looks[0], Look::Ravine);
    for (i, a) in looks.iter().enumerate() {
        for b in &looks[i + 1..] {
            assert_ne!(a, b, "two regions share a look: {looks:?}");
        }
    }
}

#[test]
fn the_regions_grounds_read_apart() {
    let n = Tuning::default().regions.len();
    let means: Vec<[f32; 3]> = (0..n).map(|r| mean(&hunt_in(r))).collect();
    for i in 0..n {
        for j in i + 1..n {
            let d: f32 = (0..3).map(|c| (means[i][c] - means[j][c]).abs()).sum();
            assert!(d > 18.0, "regions {i} and {j} look alike: {means:?}");
        }
    }
}

#[test]
fn the_scenery_stays_put_from_frame_to_frame() {
    for r in 0..Tuning::default().regions.len() {
        let world = hunt_in(r);
        let a = render(&world, Overlay::Off);
        let b = render(&world, Overlay::Off);
        assert_eq!(a.rgb(), b.rgb(), "region {r}");
    }
}

#[test]
fn the_village_draws_its_fire_and_huts() {
    let world = common::world("village");
    let frame = render(&world, Overlay::Off).to_image();
    let fire = dino::pt(world.tuning.village.fire);
    let c = frame.pixel(fire.x as u32, fire.y as u32);
    assert!(c.r > 180 && c.r > c.b + 60, "the fire burns: {c:?}");
    for hut in &world.tuning.village.huts {
        let at = dino::rect_of(*hut).center();
        let p = frame.pixel(at.x as u32 - 6, at.y as u32 - 4);
        assert!(p.r > p.g && p.r > p.b, "a thatched roof at {at:?}: {p:?}");
    }
}
