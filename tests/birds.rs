//! Birds in the grass (birds.rs): flocks start on open ground away from the
//! hunter, go up all at once when someone comes close and fly away from
//! them, come down again further off, and change nothing in the hunt.

use dino::{World, birds, valley, yd};
use engine::prelude::*;

mod common;

#[test]
fn flocks_start_on_open_ground_away_from_the_hunter() {
    for start in ["ravine", "hunt"] {
        let world = common::world(start);
        let b = &world.birds.birds;
        assert!(b.len() >= 9, "{start}: {} birds", b.len());
        let flocks: std::collections::BTreeSet<u32> = b.iter().map(|b| b.flock).collect();
        assert!(flocks.len() >= 3 && flocks.len() <= birds::FLOCKS);
        for bird in b {
            assert!(!bird.flying());
            assert!(bird.pos.distance(world.player.pos) > yd(20.0));
            assert!(!valley::blocked(&world.tuning.valley, bird.pos, yd(0.5)));
        }
    }
}

/// The hunter walks straight at the nearest flock until it goes up.
fn walk_at_a_flock(world: &mut World) -> (u32, Vec2) {
    let near = world
        .birds
        .birds
        .iter()
        .min_by(|a, b| {
            a.pos
                .distance(world.player.pos)
                .total_cmp(&b.pos.distance(world.player.pos))
        })
        .copied()
        .expect("a bird");
    for _ in 0..60 * 60 {
        if world
            .birds
            .birds
            .iter()
            .any(|b| b.flock == near.flock && b.flying())
        {
            return (near.flock, world.player.pos);
        }
        let input = common::toward(world, near.pos);
        common::step(world, input);
    }
    panic!("the flock never went up");
}

#[test]
fn a_flock_goes_up_together_and_flies_away_from_the_hunter() {
    let mut world = common::world("hunt");
    world.dinos.clear();
    let (flock, from) = walk_at_a_flock(&mut world);
    let of = |w: &World| -> Vec<birds::Bird> {
        w.birds
            .birds
            .iter()
            .filter(|b| b.flock == flock)
            .copied()
            .collect()
    };
    let before = of(&world);
    assert!(before.iter().all(|b| b.flying()), "all of it at once");
    let near = before
        .iter()
        .map(|b| b.pos.distance(from))
        .fold(f32::MAX, f32::min);
    assert!(near <= yd(birds::SHY) + 2.0, "it waited till {near} px");
    common::hold(&mut world, Input::NONE, 60);
    for (a, b) in before.iter().zip(of(&world)) {
        assert!(
            b.pos.distance(from) > a.pos.distance(from) + yd(5.0),
            "away from the hunter"
        );
        assert!(b.z > 0.0);
    }
    // Down again in a few seconds, wherever is open.
    common::hold(&mut world, Input::NONE, 60 * 8);
    let after = of(&world);
    assert!(after.iter().all(|b| !b.flying()), "{after:?}");
}

#[test]
fn birds_change_nothing_in_the_hunt() {
    let mut a = common::world("ravine");
    let mut b = common::world("ravine");
    b.birds = birds::Birds::default();
    let run = Input {
        right: true,
        a: true,
        ..Input::NONE
    };
    for _ in 0..300 {
        common::step(&mut a, run);
        common::step(&mut b, run);
    }
    b.birds = a.birds.clone();
    b.feel = a.feel.clone();
    assert_eq!(a, b);
}

/// A flock in the grass and one going up, written to
/// `out/ux/after/birds.png`.
#[test]
#[ignore]
fn birds_shot() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("out/ux/after");
    std::fs::create_dir_all(&dir).expect("out/ux/after");
    let mut world = common::world("hunt");
    world.dinos.clear();
    for s in &mut world.squads {
        // Off at the edge, where they put up no flock.
        for m in &mut s.members {
            m.pos = vec2(2.0, 2.0);
        }
    }
    walk_at_a_flock(&mut world);
    common::hold(&mut world, Input::NONE, 20);
    render(&world, Overlay::Off)
        .to_image()
        .write_png(dir.join("birds.png"), 2)
        .expect("a png");
}
