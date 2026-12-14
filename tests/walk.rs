//! Smooth walking: the view stays locked to the hunter, so the hunter never
//! shifts on the screen while walking, and every way of walking moves in
//! whole pixels on an even beat, both axes together on a diagonal
//! (docs/plan.md, "Smooth walking").

mod common;

use common::*;
use dino::player::beat_move;
use engine::prelude::*;

/// Where the engine draws the hunter on the screen.
fn on_screen(w: &dino::World) -> (i32, i32) {
    let px = |v: f32| (v + 0.5).floor() as i32;
    (
        px(w.player.pos.x) - w.camera.x as i32,
        px(w.player.pos.y) - w.camera.y as i32,
    )
}

fn held(x: i32, y: i32, sprint: bool, pointer: Option<(i32, i32)>) -> Input {
    Input {
        right: x > 0,
        left: x < 0,
        down: y > 0,
        up: y < 0,
        a: sprint,
        pointer,
        ..Input::default()
    }
}

const WAYS: [(i32, i32); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];

/// A world with the hunter in the open middle of the valley, the view settled.
fn open_ground(pointer: Option<(i32, i32)>) -> dino::World {
    let mut w = world("empty");
    w.player.pos = open_spot(&w);
    dino::camera::snap(&mut w);
    hold(&mut w, held(0, 0, false, pointer), 60);
    w
}

/// A place near the valley's middle with no rock within 48 pixels, so 40
/// steps any way meet nothing.
fn open_spot(w: &dino::World) -> Vec2 {
    let shapes = dino::terrain::shapes(&w.tuning.valley);
    let clear = |c: Vec2| {
        (-12..=12).all(|i| {
            (-12..=12).all(|j| !shapes.blocked(c + vec2(i as f32 * 4.0, j as f32 * 4.0), 4.0))
        })
    };
    let mid = vec2(480.0, 270.0);
    (0..400)
        .map(|n| mid + vec2((n % 20 - 10) as f32 * 16.0, (n / 20 - 10) as f32 * 12.0))
        .filter(|c| clear(*c))
        .min_by(|a, b| a.distance(mid).total_cmp(&b.distance(mid)))
        .expect("an open spot")
}

#[test]
fn the_hunter_stays_still_on_screen_walking_and_sprinting_every_way() {
    for pointer in [None, Some((520, 90)), Some((80, 300))] {
        for sprint in [false, true] {
            for (x, y) in WAYS {
                let mut w = open_ground(pointer);
                let start = on_screen(&w);
                let from = w.player.pos;
                for n in 0..40 {
                    step(&mut w, held(x, y, sprint, pointer));
                    assert_eq!(
                        on_screen(&w),
                        start,
                        "way {x},{y} sprint {sprint} pointer {pointer:?}: hunter moved on screen at step {n}"
                    );
                }
                assert!(
                    w.player.pos.distance(from) > 10.0,
                    "way {x},{y}: did not walk"
                );
            }
        }
    }
}

#[test]
fn a_diagonal_moves_both_axes_on_the_same_steps_and_never_zigzags() {
    for (x, y) in WAYS.into_iter().filter(|(x, y)| *x != 0 && *y != 0) {
        for sprint in [false, true] {
            let mut w = open_ground(Some((500, 120)));
            let mut last = w.camera;
            let mut both = 0;
            for _ in 0..36 {
                step(&mut w, held(x, y, sprint, Some((500, 120))));
                let d = w.camera - last;
                last = w.camera;
                assert_eq!(
                    d.x != 0.0,
                    d.y != 0.0,
                    "way {x},{y} sprint {sprint}: the view moved one axis alone"
                );
                if d.x != 0.0 {
                    both += 1;
                }
            }
            assert!(
                both >= 11,
                "way {x},{y} sprint {sprint}: moved {both} times"
            );
        }
    }
}

#[test]
fn a_straight_walk_moves_a_pixel_every_second_step_from_standing_and_after_a_turn() {
    let mut w = open_ground(None);
    // A turn first: walk up a little, then right.
    hold(&mut w, held(0, -1, false, None), 7);
    let mut last = w.player.pos;
    let mut pattern = String::new();
    for _ in 0..20 {
        step(&mut w, held(1, 0, false, None));
        let d = w.player.pos - last;
        last = w.player.pos;
        assert_eq!(d.y, 0.0);
        pattern.push(if d.x == 1.0 {
            'x'
        } else if d.x == 0.0 {
            '.'
        } else {
            '?'
        });
    }
    assert!(
        pattern == ".x".repeat(10) || pattern == "x.".repeat(10),
        "{pattern}"
    );
}

#[test]
fn the_beat_is_even_at_the_tuned_speeds() {
    let t = dino::Tuning::default().player;
    for (name, speed) in [
        ("walk", t.walk),
        ("walk_diagonal", t.walk_diagonal),
        ("sprint", t.sprint),
        ("sprint_diagonal", t.sprint_diagonal),
        ("dodge_speed", t.dodge_speed),
        ("dodge_diagonal", t.dodge_diagonal),
    ] {
        let px = dino::yd(speed);
        assert_eq!(px.fract(), 0.0, "{name}: {px} px/s is not whole");
        // Even: the steps between moves differ by at most one.
        let mut beat = 0;
        let mut gaps = Vec::new();
        let mut since = 0;
        for _ in 0..120 {
            since += 1;
            if beat_move(&mut beat, vec2(1.0, 0.0), px, px) != Vec2::ZERO {
                gaps.push(since);
                since = 0;
            }
        }
        let (lo, hi) = (gaps.iter().min().unwrap(), gaps.iter().max().unwrap());
        assert!(hi - lo <= 1, "{name}: gaps {gaps:?}");
    }
}

#[test]
fn the_walk_pose_holds_between_pixels() {
    let mut w = open_ground(None);
    for n in 0..30 {
        step(&mut w, held(1, 0, false, None));
        if n > 1 {
            assert!(w.player.moving, "step {n}: flicked to standing");
        }
    }
    hold(&mut w, held(0, 0, false, None), 2);
    assert!(!w.player.moving);
}

#[test]
fn a_village_diagonal_moves_both_axes_together() {
    let mut w = world("village");
    let mut last = w.player.pos;
    for _ in 0..30 {
        step(&mut w, held(1, 1, false, None));
        let d = w.player.pos - last;
        last = w.player.pos;
        assert_eq!(d.x != 0.0, d.y != 0.0, "village diagonal zigzagged");
    }
}
