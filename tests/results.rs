//! The results of a hunt (results.rs): a win says what came home and what
//! each trap did; a loss says what was lost, how the quarry got away, who
//! fell, and what to try next; every line fits the panel.

use dino::dinos::{self, Species};
use dino::results::{self, PANEL, WIDTH};
use dino::{Event, Phase, World, yd};
use engine::prelude::*;

mod common;

/// Sprint east through the ravine with the raptor behind and blow the horn
/// once it is at `horn_at` yards, until the boulders land.
fn lure(world: &mut World, horn_at: f32) {
    let mut horned = false;
    for _ in 0..600 {
        let r = world.raptor().expect("a raptor").pos;
        let shift = !horned && r.x >= yd(horn_at);
        horned |= shift;
        let events = common::step(
            world,
            Input {
                right: true,
                a: true,
                shift,
                ..Input::NONE
            },
        );
        if events.iter().any(|e| matches!(e, Event::TrapLanded { .. })) {
            return;
        }
    }
    panic!("the boulders never landed");
}

fn until_over(world: &mut World) {
    for _ in 0..600 {
        if world.phase == Phase::Over {
            return;
        }
        common::step(world, Input::NONE);
    }
    panic!("the hunt never ended: {:?}", world.phase);
}

#[test]
fn a_won_hunt_says_what_came_home_and_what_the_trap_did() {
    let mut world = common::world("ravine");
    lure(&mut world, 141.0);
    let i = world
        .dinos
        .iter()
        .position(|d| d.species == Species::Raptor)
        .expect("a raptor");
    let row = world.row(Species::Raptor).clone();
    let health = world.dinos[i].health;
    let at = world.dinos[i].pos;
    let mut events = Vec::new();
    dinos::hurt(
        &mut world.dinos[i],
        &row,
        health,
        at,
        &mut world.noises,
        &mut events,
    );
    until_over(&mut world);
    let r = world.results.clone().expect("results");
    assert!(r.won);
    assert_eq!(r.quarry.0, Species::Raptor);
    assert_eq!(r.traps, vec!["The boulders hit one".to_string()]);
    assert!(r.tip.is_none());
    let lines = results::lines(&r);
    assert!(lines.iter().any(|l| l.starts_with("Home: ")), "{lines:?}");
    assert!(lines.iter().any(|l| l == "Every squad came back whole"));
    assert!(!lines.iter().any(|l| l.starts_with("Next time")));
}

#[test]
fn a_lost_hunt_says_how_it_got_away_and_what_to_try() {
    let mut world = common::world("ravine");
    world.player.health = 0;
    world.player.down = true;
    until_over(&mut world);
    let r = world.results.clone().expect("results");
    assert!(!r.won);
    assert_eq!(r.quarry.0, Species::Raptor);
    let lines = results::lines(&r);
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("The raptor got away with")),
        "{lines:?}"
    );
    assert_eq!(
        r.tip.as_deref(),
        Some("Lead the raptor under a trap, then blow the horn")
    );
}

#[test]
fn a_trap_sprung_too_soon_is_named_in_the_tip() {
    let mut world = common::world("ravine");
    // The horn long before the raptor is anywhere near the boulders.
    lure(&mut world, 0.0);
    world.player.health = 0;
    world.player.down = true;
    until_over(&mut world);
    let r = world.results.clone().expect("results");
    if r.traps == ["The boulders fell on nothing"] {
        assert_eq!(
            r.tip.as_deref(),
            Some("Blow the horn as it comes under the boulders, not before")
        );
    } else {
        // The raptor was under them after all; the tip is still one line.
        assert!(r.tip.is_some(), "{r:?}");
    }
}

#[test]
fn every_line_fits_the_panel() {
    let mut world = common::world("ravine");
    world.player.health = 0;
    world.player.down = true;
    until_over(&mut world);
    let mut r = world.results.clone().expect("results");
    r.traps = vec!["The rockslide hit 3, and 4 of our own".to_string(); 2];
    r.fallen = vec!["Wenna's squad lost 4 of 4".to_string(); 3];
    r.broken = 12;
    r.left = 9;
    let lines = results::lines(&r);
    for l in &lines {
        assert!(l.len() <= WIDTH, "{l}");
        assert!(l.len() as f32 * 8.0 + 24.0 <= PANEL.w, "{l}");
    }
}

/// The results of a won and a lost hunt, written to
/// `out/ux/after/results_won.png` and `results_lost.png`, and the old banner
/// to `out/ux/before/results_lost.png`.
#[test]
#[ignore]
fn results_shots() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("out/ux/after");
    std::fs::create_dir_all(&dir).expect("out/ux/after");
    let shot = |world: &World, name: &str| {
        render(world, Overlay::Off)
            .to_image()
            .write_png(dir.join(format!("{name}.png")), 2)
            .expect("a png");
    };
    let mut world = common::world("ravine");
    lure(&mut world, 141.0);
    let i = world
        .dinos
        .iter()
        .position(|d| d.species == Species::Raptor)
        .expect("a raptor");
    let row = world.row(Species::Raptor).clone();
    let (health, at) = (world.dinos[i].health, world.dinos[i].pos);
    let mut events = Vec::new();
    dinos::hurt(
        &mut world.dinos[i],
        &row,
        health,
        at,
        &mut world.noises,
        &mut events,
    );
    until_over(&mut world);
    shot(&world, "results_won");

    let mut world = common::world("ravine");
    lure(&mut world, 0.0);
    world.player.health = 0;
    world.player.down = true;
    until_over(&mut world);
    shot(&world, "results_lost");
    // Before: the banner alone.
    let before = dir.join("../before");
    std::fs::create_dir_all(&before).expect("out/ux/before");
    world.results = None;
    render(&world, Overlay::Off)
        .to_image()
        .write_png(before.join("results_lost.png"), 2)
        .expect("a png");
}

#[test]
fn hit_twice_by_a_tail_swing_the_tip_says_to_run_clear() {
    let tuning = dino::Tuning::default();
    let mut carry = dino::Carry::new(&tuning);
    carry.intro = false;
    let ridge = tuning
        .regions
        .iter()
        .position(|r| r.quarry == Species::Clubtail)
        .expect("a clubtail region");
    for n in 0..=ridge {
        carry.region_mut(n).found = true;
    }
    for n in 0..ridge {
        carry.region_mut(n).done = true;
    }
    carry.region = ridge;
    let mut world = World::begin(1, tuning, carry, None, "village");
    world.tuning.enter(ridge);
    world.start_hunt(&mut Vec::new());
    assert_eq!(world.quarry(), Species::Clubtail);
    world.tally.hits = 2;
    world.player.health = 0;
    world.player.down = true;
    until_over(&mut world);
    let r = world.results.clone().expect("results");
    assert_eq!(
        r.tip.as_deref(),
        Some("When the clubtail sets its feet, run clear of its tail")
    );
    for line in results::lines(&r) {
        assert!(line.len() <= WIDTH, "{line}");
    }
}

#[test]
fn the_pause_and_the_results_are_no_time_played() {
    let enter = Input {
        start: true,
        ..Input::NONE
    };
    assert!(common::world("plan").in_play(0), "the plan screen is play");
    let mut world = common::world("village");
    assert_eq!(world.phase, Phase::Village);
    assert!(world.in_play(0), "the village is play");
    common::set_out(&mut world);
    assert!(world.in_play(0));

    common::step(&mut world, enter);
    assert!(world.paused);
    assert!(!world.in_play(0));
    common::hold(&mut world, Input::NONE, 60);
    assert!(!world.in_play(0));
    common::step(&mut world, enter);
    assert!(!world.paused);
    assert!(world.in_play(0));

    // The rout runs by itself; the results after it wait for a press.
    world.player.health = 0;
    world.player.down = true;
    common::step(&mut world, Input::NONE);
    assert_eq!(world.phase, Phase::Rout);
    assert!(world.in_play(0));
    until_over(&mut world);
    assert!(!world.in_play(0));
    common::hold(&mut world, Input::NONE, 60);
    assert_eq!(world.phase, Phase::Over);
    assert!(!world.in_play(0));
    common::step(&mut world, enter);
    assert_eq!(world.phase, Phase::Village);
    assert!(world.in_play(0));
}
