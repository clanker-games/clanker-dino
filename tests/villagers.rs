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

#[test]
fn villagers_work_the_bench_read_the_board_and_bring_wood() {
    use dino::player::pose;
    use villagers::Job;
    let world = common::world("village");
    let ways = villagers::ways(&world.tuning.village);
    let mut jobs_seen = std::collections::BTreeSet::new();
    for (n, way) in ways.iter().enumerate() {
        let at_it = (way.out - way.fire).angle();
        let mut poses = std::collections::BTreeSet::new();
        let (mut wood_in, mut wood_out) = (false, false);
        for tick in 0..60 * 60 {
            let (p, face, moving, _) = villagers::at(*way, n, tick);
            let (looks_face, looks_pose, wood) = villagers::looks(*way, n, tick);
            if moving {
                assert_eq!(looks_pose, pose::WALK);
                let to_fire = (way.fire - way.out).angle();
                if wood {
                    assert!((face - to_fire).abs() < 0.01, "wood only to the fire");
                    wood_in = true;
                }
                wood_out |= wood && (face - to_fire).abs() > 0.01;
                continue;
            }
            assert!(!wood, "wood only while walking");
            if p == way.out && way.job != Job::Door {
                assert!((looks_face - at_it).abs() < 1e-4, "faces its station");
                poses.insert(looks_pose);
            }
        }
        jobs_seen.insert(format!("{:?}", way.job));
        match way.job {
            Job::Bench => assert_eq!(
                poses,
                [pose::STAND, pose::THRUST].into_iter().collect(),
                "works the bench"
            ),
            Job::Board => assert_eq!(poses, [pose::STAND].into_iter().collect()),
            Job::Door => assert_eq!(wood_in, n % 2 == 1, "every other one brings wood"),
        }
        assert!(!wood_out, "no wood on the way back");
    }
    assert_eq!(jobs_seen.len(), 3, "doors, the board and the bench");
}

/// A picture of the village at work, written to `out/ux/after/`. Ignored by
/// `cargo test`; run with `cargo test --test villagers -- --ignored`.
#[test]
#[ignore]
fn shot() {
    use villagers::Job;
    let mut world = common::world("village");
    world.carry.population = 40;
    let ways = villagers::ways(&world.tuning.village);
    // A tick with wood on the way to the fire and the bench mid-stroke.
    let tick = (0..60 * 120)
        .find(|&t| {
            let n = villagers::count(&world);
            let wood = (0..n).any(|i| villagers::looks(ways[i], i, t).2);
            let stroke = (0..n).any(|i| {
                ways[i].job == Job::Bench
                    && villagers::looks(ways[i], i, t).1 == dino::player::pose::THRUST
            });
            wood && stroke
        })
        .expect("a busy tick");
    world.tick = tick;
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("out/ux/after");
    std::fs::create_dir_all(&dir).expect("out/ux/after");
    render(&world, Overlay::Off)
        .to_image()
        .write_png(dir.join("village_at_work.png"), 2)
        .expect("a png");
}
