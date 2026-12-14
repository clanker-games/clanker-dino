//! The pause (pause.rs): Enter on a hunt stops everything and shows the
//! keys; Enter again goes on from the same step; it does nothing off a hunt.

use dino::{Phase, World, pause};
use engine::prelude::*;

mod common;

fn start() -> Input {
    Input {
        start: true,
        ..Input::NONE
    }
}

#[test]
fn enter_pauses_the_hunt_and_enter_goes_on() {
    let mut world = common::world("ravine");
    common::hold(&mut world, Input::NONE, 10);
    let before = world.clone();
    common::step(&mut world, start());
    assert!(world.paused);
    // Held, walked or let go, nothing moves while it is paused.
    common::hold(&mut world, start(), 30);
    common::hold(
        &mut world,
        Input {
            right: true,
            ..Input::NONE
        },
        120,
    );
    assert!(world.paused);
    assert_eq!(world.tick, before.tick);
    assert_eq!(world.player.pos, before.player.pos);
    assert_eq!(world.dinos, before.dinos);
    common::step(&mut world, start());
    assert!(!world.paused);
    common::step(&mut world, Input::NONE);
    assert_eq!(world.tick, before.tick + 1);
}

#[test]
fn the_pause_lists_the_hunts_keys_and_the_way_out() {
    let world = common::world("ravine");
    let lines = pause::lines(&world);
    assert!(lines[0].starts_with("The ravine: "), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("blow the horn")));
    assert!(lines.iter().any(|l| l.contains("give up")));
    let rows = lines.len() as f32;
    assert!(36.0 + rows * 11.0 + 20.0 <= pause::PANEL.h, "{rows} rows");
    for l in &lines {
        let w = engine::buttons::shown_len(l) as f32 * 8.0;
        assert!(w + 28.0 <= pause::PANEL.w, "{l}");
    }
}

#[test]
fn enter_in_the_village_does_not_pause() {
    let tuning = dino::Tuning::default();
    let carry = dino::Carry::new(&tuning);
    let mut world = World::begin(1, tuning, carry, None, "village");
    assert_eq!(world.phase, Phase::Village);
    common::step(&mut world, start());
    assert!(!world.paused);
}

/// The pause over a hunt, written to `out/ux/after/pause.png`.
#[test]
#[ignore]
fn pause_shot() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("out/ux/after");
    std::fs::create_dir_all(&dir).expect("out/ux/after");
    let mut world = common::world("ravine");
    common::hold(&mut world, Input::NONE, 10);
    render(&world, Overlay::Off)
        .to_image()
        .write_png(dir.join("pause_hint.png"), 2)
        .expect("a png");
    common::step(&mut world, start());
    render(&world, Overlay::Off)
        .to_image()
        .write_png(dir.join("pause.png"), 2)
        .expect("a png");
}
