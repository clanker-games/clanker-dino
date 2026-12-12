//! Pictures of the game for a person to look at, written to `out/`. Ignored
//! by `cargo test`; run with `cargo test --test shots -- --ignored`.

use dino::{Event, World};
use engine::prelude::*;

mod common;

fn shot(world: &World, name: &str) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("out");
    std::fs::create_dir_all(&dir).expect("out/");
    let frame = render(world, Overlay::Off);
    frame
        .to_image()
        .write_png(dir.join(format!("{name}.png")), 2)
        .expect("a png");
}

#[test]
#[ignore]
fn shots() {
    let world = common::world("plan");
    shot(&world, "plan");
    let mut world = common::world("hunt");
    common::hold(&mut world, Input::NONE, 60);
    shot(&world, "hunt");
    let mut world = common::world("ravine");
    world.tuning.show_rings = true;
    let mut horned = false;
    for n in 0..400 {
        let r = world.raptor().unwrap().pos;
        let shift = !horned && r.x >= dino::yd(141.0);
        horned |= shift;
        let events = common::step(
            &mut world,
            Input {
                right: true,
                a: true,
                shift,
                ..Input::NONE
            },
        );
        if shift {
            shot(&world, "horn");
        }
        if events.iter().any(|e| matches!(e, Event::TrapSprung { .. })) {
            shot(&world, "sprung");
        }
        if events
            .iter()
            .any(|e| matches!(e, Event::BouldersLanded { .. }))
        {
            shot(&world, "landed");
            let _ = n;
            break;
        }
    }
    let mut world = common::world("duel");
    for _ in 0..200 {
        common::step(&mut world, Input::NONE);
        if world.raptor().unwrap().state == dino::dinos::State::Telegraph {
            break;
        }
    }
    shot(&world, "telegraph");
}
