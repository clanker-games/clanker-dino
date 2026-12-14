//! Tracks (tracks.rs): dinosaurs leave footprints a stride apart, left and
//! right, that fade and go; duckbills leave none; prints are deeper on bare
//! floor; and they change nothing that happens.

use dino::dinos::Species;
use dino::tracks::{self, LIFE, MOST};
use dino::{World, steps, yd};
use engine::prelude::*;

mod common;

/// The hunt with one dinosaur of `species` alone in it, at `at`.
fn alone(species: Species, at: Vec2) -> World {
    let mut world = common::world("hunt");
    let mut dino = world.dinos[0].clone();
    world.dinos.clear();
    dino.species = species;
    dino.pos = at;
    world.dinos.push(dino);
    world
}

/// Walks the lone dinosaur `yards` east a pixel a step, printing as it goes.
fn walk(world: &mut World, yards: f32) {
    let to = world.dinos[0].pos.x + yd(yards);
    while world.dinos[0].pos.x < to {
        world.dinos[0].pos.x += 1.0;
        world.tick += 1;
        tracks::step(world);
    }
}

#[test]
fn a_raptor_leaves_three_toed_prints_a_stride_apart_left_and_right() {
    let mut world = alone(Species::Raptor, vec2(yd(60.0), yd(100.0)));
    walk(&mut world, 20.0);
    let prints = &world.tracks.prints;
    let stride = yd(world.row(Species::Raptor).length * 0.5).max(6.0);
    let expected = (yd(20.0) / stride) as usize;
    assert!(
        prints.len() + 1 >= expected && prints.len() <= expected,
        "{}",
        prints.len()
    );
    assert!(prints.iter().all(|p| p.toes));
    for w in prints.windows(2) {
        assert!((w[1].pos.x - w[0].pos.x - stride).abs() < 1.5);
        // One foot then the other.
        assert!((w[1].pos.y - world.dinos[0].pos.y) * (w[0].pos.y - world.dinos[0].pos.y) < 0.0);
        assert!(w[0].angle.abs() < 0.01, "pointing the way it walked");
    }
}

#[test]
fn big_feet_are_round_and_bigger() {
    let mut world = alone(Species::Hornface, vec2(yd(60.0), yd(100.0)));
    walk(&mut world, 20.0);
    let horn = world.tracks.prints[0];
    let mut world = alone(Species::Raptor, vec2(yd(60.0), yd(100.0)));
    walk(&mut world, 20.0);
    let raptor = world.tracks.prints[0];
    assert!(!horn.toes);
    assert!(horn.size > raptor.size);
}

#[test]
fn duckbills_leave_no_tracks() {
    let mut world = alone(Species::Duckbill, vec2(yd(60.0), yd(100.0)));
    walk(&mut world, 30.0);
    assert!(world.tracks.prints.is_empty());
}

#[test]
fn prints_fade_and_go_and_never_pile_up() {
    let mut world = alone(Species::Raptor, vec2(yd(10.0), yd(100.0)));
    walk(&mut world, 10.0);
    assert!(!world.tracks.prints.is_empty());
    world.tick += steps(LIFE);
    tracks::step(&mut world);
    assert!(world.tracks.prints.is_empty());
    // Back and forth for a long while: the oldest go first.
    for _ in 0..40 {
        walk(&mut world, 60.0);
        world.dinos[0].pos.x = yd(10.0);
        world.tracks.feet.clear();
    }
    assert!(world.tracks.prints.len() <= MOST);
}

#[test]
fn prints_are_deeper_on_bare_floor() {
    let world = common::world("hunt");
    let v = &world.tuning.valley;
    let floor = v.floors().next().map(|f| f.center()).unwrap_or_else(|| {
        let r = &v.ravines[0];
        r.line()[r.line().len() / 2].0
    });
    assert!(v.on_floor(floor));
    let mut world = alone(Species::Raptor, floor - vec2(yd(3.0), 0.0));
    walk(&mut world, 6.0);
    assert!(world.tracks.prints.iter().any(|p| p.deep));
    let mut world = alone(Species::Raptor, vec2(yd(60.0), yd(100.0)));
    walk(&mut world, 6.0);
    assert!(world.tracks.prints.iter().all(|p| !p.deep));
}

#[test]
fn tracks_change_nothing_that_happens() {
    let mut a = common::world("hunt");
    let mut b = a.clone();
    let input = Input {
        right: true,
        ..Input::NONE
    };
    for _ in 0..600 {
        common::step(&mut a, input);
        common::step(&mut b, input);
        b.tracks = Default::default();
    }
    assert!(!a.tracks.prints.is_empty());
    assert_eq!(a.dinos, b.dinos);
    assert_eq!(a.player.pos, b.player.pos);
}

/// A raptor's trail across the grass and into the ravine, written to
/// `out/ux/after/tracks.png`.
#[test]
#[ignore]
fn tracks_shot() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("out/ux/after");
    std::fs::create_dir_all(&dir).expect("out/ux/after");
    let mut world = common::world("hunt");
    let raptor = world
        .dinos
        .iter()
        .position(|d| d.species == Species::Raptor)
        .expect("a raptor");
    let mut dino = world.dinos[raptor].clone();
    world.dinos.retain(|d| d.species == Species::Duckbill);
    let start = world.player.pos + vec2(yd(-30.0), yd(-14.0));
    dino.pos = start;
    world.dinos.push(dino);
    let n = world.dinos.len() - 1;
    // A raptor that crossed in front of the hunter a few seconds ago, in a curve.
    for k in 0..520u32 {
        let t = k as f32 / 520.0;
        let to = start + vec2(yd(60.0) * t, yd(10.0) * engine::trig::sin(t * 3.0));
        world.dinos[n].pos = to;
        world.tick += 1;
        tracks::step(&mut world);
    }
    world.dinos.pop();
    common::hold(&mut world, Input::NONE, 2);
    render(&world, Overlay::Off)
        .to_image()
        .write_png(dir.join("tracks.png"), 2)
        .expect("a png");
}
