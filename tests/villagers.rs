//! The people at home walking about the village (src/villagers.rs).

use dino::villagers;
use dino::{World, pt, rect_of};
use engine::prelude::*;

mod common;

fn at_tick(world: &World, tick: u32) -> Vec<Vec2> {
    let ways = villagers::ways(&world.tuning.village);
    (0..villagers::count(world))
        .map(|n| villagers::at(ways[n], n, tick).0)
        .collect()
}

#[test]
fn as_many_walk_about_as_are_at_home() {
    let mut world = common::world("village");
    let ways = villagers::ways(&world.tuning.village).len();
    assert!(ways >= 6, "{ways} ways");
    for (population, shown) in [(0, 0), (2, 2), (4, 4), (40, ways)] {
        world.carry.population = population;
        assert_eq!(villagers::count(&world), shown);
        let mut frame = DrawList::new();
        world.draw(&mut frame);
        let drawn: std::collections::BTreeSet<u32> = frame
            .tagged("villager")
            .filter_map(|c| c.tag.map(|t| t.id))
            .collect();
        assert_eq!(drawn.len(), shown);
    }
}

#[test]
fn villagers_keep_off_the_huts_the_mats_and_the_fire() {
    let mut world = common::world("village");
    world.carry.population = 40;
    let t = &world.tuning.village;
    let fire = pt(t.fire);
    let solid: Vec<Rect> = t
        .huts
        .iter()
        .chain(t.stations.iter().map(|s| &s.area))
        .map(|r| rect_of(*r))
        .collect();
    let bounds = Rect::new(8.0, 30.0, 624.0, 322.0);
    for tick in (0..60 * 120).step_by(5) {
        for (n, p) in at_tick(&world, tick).iter().enumerate() {
            assert!(bounds.contains(*p), "villager {n} at {p:?} off the village");
            assert!(p.distance(fire) >= 40.0, "villager {n} in the fire");
            for r in &solid {
                assert!(!r.contains(*p), "villager {n} at {p:?} in {r:?} at {tick}");
            }
        }
    }
}

#[test]
fn villagers_walk_a_pixel_at_a_time_and_rest() {
    let mut world = common::world("village");
    world.carry.population = 40;
    let mut last = at_tick(&world, 0);
    let mut moved = vec![0; last.len()];
    let mut still = vec![0; last.len()];
    for tick in 1..60 * 60 {
        let now = at_tick(&world, tick);
        for n in 0..now.len() {
            let step = now[n] - last[n];
            // A walk moves one pixel on an axis at most, and never back
            // and forth within a leg: so no shaking.
            assert!(
                step.x.abs() <= 1.0 && step.y.abs() <= 1.0,
                "{n} jumped {step:?}"
            );
            if step == Vec2::ZERO {
                still[n] += 1;
            } else {
                moved[n] += 1;
            }
        }
        last = now;
    }
    for n in 0..moved.len() {
        assert!(moved[n] > 300, "villager {n} moved on {} steps", moved[n]);
        assert!(still[n] > 300, "villager {n} rested {} steps", still[n]);
    }
    let _ = &mut world;
}

#[test]
fn villagers_are_the_same_for_the_same_tick() {
    let world = common::world("village");
    assert_eq!(at_tick(&world, 1234), at_tick(&world, 1234));
}
