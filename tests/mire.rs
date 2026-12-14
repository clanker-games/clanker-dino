//! Tar in the Old basin (valley.rs `mires`): anything that walks in it goes at
//! `MIRE` of its pace, the hunter and the tyrant alike; it lies on open
//! ground, one pool under the rockslide's west end.

use dino::dinos::{Dino, Species};
use dino::valley::{self, MIRE};
use dino::{Carry, Tuning, World, pt, rect_of, yd};
use engine::prelude::*;

mod common;

fn basin() -> World {
    let tuning = Tuning::default();
    let mut carry = Carry::new(&tuning);
    let r = tuning
        .regions
        .iter()
        .position(|x| x.name == "Old basin")
        .expect("the basin");
    for n in 0..=r {
        carry.region_mut(n).found = true;
    }
    for n in 0..r {
        carry.region_mut(n).done = true;
    }
    carry.region = r;
    World::begin(1, tuning, carry, None, "empty")
}

#[test]
fn the_basin_has_tar_on_open_ground_and_one_pool_under_the_rockslide() {
    let world = basin();
    let v = &world.tuning.valley;
    assert_eq!(v.mires.len(), 2);
    for m in &v.mires {
        let c = pt([m[0], m[1]]);
        assert!(!valley::blocked(v, c, yd(2.0)), "{m:?} on open ground");
        assert!(v.in_mire(c));
        assert!(!v.in_mire(c + vec2(yd(m[2]) + 1.0, 0.0)));
    }
    let slide = world
        .tuning
        .traps
        .iter()
        .find(|t| t.name == "rockslide")
        .expect("the rockslide");
    let zone = rect_of(slide.zone);
    assert!(v.mires.iter().any(|m| zone.contains(pt([m[0], m[1]]))));
    assert!(!v.in_mire(pt(v.start)));
    // The other regions have none.
    let tuning = Tuning::default();
    for (i, _) in tuning
        .regions
        .iter()
        .enumerate()
        .filter(|(_, r)| r.name != "Old basin")
    {
        let mut t = tuning.clone();
        t.enter(i);
        assert!(t.valley.mires.is_empty());
    }
}

#[test]
fn the_hunter_wades_slowly_through_tar() {
    let walk = |from: Vec2| {
        let mut world = basin();
        world.dinos.clear();
        world.player.pos = from;
        for _ in 0..30 {
            common::step(
                &mut world,
                Input {
                    right: true,
                    ..Input::NONE
                },
            );
        }
        world.player.pos.x - from.x
    };
    let m = basin().tuning.valley.mires[1];
    let tar = walk(pt([m[0] - m[2] + 1.0, m[1]]));
    let dry = walk(pt([m[0], m[1] - m[3] - 6.0]));
    assert!(dry > 0.0);
    let ratio = tar / dry;
    assert!(
        (ratio - MIRE).abs() < 0.05,
        "{tar} in tar, {dry} on dry ground"
    );
}

#[test]
fn the_tyrant_is_slow_in_tar_too() {
    let world = basin();
    let v = &world.tuning.valley;
    let m = v.mires[0];
    let row = world.row(Species::Tyrant).clone();
    let at = pt([m[0], m[1]]);
    let tyrant = Dino::new(1, Species::Tyrant, at, 0.0, &row);
    let step = vec2(2.0, 0.0);
    let moved = valley::move_body(v, tyrant.pos, step, yd(1.0)) - tyrant.pos;
    assert!((moved.x - 2.0 * MIRE).abs() < 1e-4, "{moved:?}");
}

#[test]
fn the_pause_panel_warns_of_tar_only_where_there_is_some() {
    let tar = |w: &World| dino::pause::lines(w).iter().any(|l| l.contains("Tar"));
    assert!(tar(&basin()));
    let first = World::begin(
        1,
        Tuning::default(),
        Carry::new(&Tuning::default()),
        None,
        "empty",
    );
    assert!(!tar(&first));
}

/// The tar under the rockslide, written to `out/ux/after/basin_tar.png`.
#[test]
#[ignore]
fn tar_shot() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("out/ux/after");
    std::fs::create_dir_all(&dir).expect("out/ux/after");
    let mut world = basin();
    let m = world.tuning.valley.mires[0];
    world.player.pos = pt([m[0] - 14.0, m[1] + 4.0]);
    common::hold(&mut world, Input::NONE, 40);
    render(&world, Overlay::Off)
        .to_image()
        .write_png(dir.join("basin_tar.png"), 2)
        .expect("a png");
    common::step(
        &mut world,
        Input {
            start: true,
            ..Input::NONE
        },
    );
    render(&world, Overlay::Off)
        .to_image()
        .write_png(dir.join("basin_tar_pause.png"), 2)
        .expect("a png");
}
