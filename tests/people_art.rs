//! The hunters' pixel art (art/people.py): the player, a squad member and a
//! squad's leader at 16 headings of eight poses, each frame but the fallen one
//! marking the hand that holds a spear; a heading and a walk pick their frame;
//! and a hunter holds the spear sprite at the hand's point while it has one
//! (the engine's held items, A153).

use dino::World;
use dino::player::{WALK_CYCLE, person_frame, pose};
use engine::Held;
use engine::assets::{Assets, Sprite};
use engine::prelude::*;

mod common;

const PEOPLE: [&str; 3] = ["person_player", "person_member", "person_leader"];

fn assets() -> &'static Assets {
    match Assets::of::<World>() {
        Ok(assets) => assets,
        Err(errors) => panic!("the assets do not load:\n{errors}"),
    }
}

fn opaque(sprite: &Sprite, frame: usize, x: i32, y: i32) -> bool {
    x >= 0
        && y >= 0
        && (x as u32) < sprite.width()
        && (y as u32) < sprite.height()
        && sprite.pixel(frame, x as u32, y as u32).a > 0
}

#[test]
fn every_hunter_has_a_hand_on_every_frame_but_the_fallen_one() {
    for name in PEOPLE {
        let sprite = assets().sprite(name).expect("its sprite");
        assert_eq!(sprite.frame_count(), (16 * pose::COUNT) as usize, "{name}");
        assert_eq!(sprite.point_names(), ["hand", "back"], "{name}");
        for frame in 0..sprite.frame_count() {
            let down = frame as u32 % pose::COUNT == pose::DOWN;
            for point in ["hand", "back"] {
                let at = sprite.point(frame, point);
                if down {
                    assert_eq!(at, None, "{name} frame {frame} {point}");
                    continue;
                }
                let at = at.unwrap_or_else(|| panic!("{name} frame {frame} has no {point}"));
                // On the figure, or a pixel from it.
                let near = (-1..=1)
                    .any(|dy| (-1..=1).any(|dx| opaque(sprite, frame, at.x + dx, at.y + dy)));
                assert!(
                    near,
                    "{name} frame {frame} {point} at {},{} is off the figure",
                    at.x, at.y
                );
            }
        }
    }
    let spear = assets().sprite("held_spear").expect("the held spear");
    assert_eq!(spear.frame_count(), 1);
    assert!(
        spear.rotsprite().is_some(),
        "the held spear turns by its steps"
    );
}

#[test]
fn a_hand_points_the_way_the_hunter_faces_and_lies_behind_on_the_far_side() {
    let sprite = assets().sprite("person_player").unwrap();
    for heading in 0..16u32 {
        let frame = (heading * pose::COUNT + pose::STAND) as usize;
        let hand = sprite.point(frame, "hand").unwrap();
        // Standing, the spear points level along the heading, which this view
        // squashes toward east and west but never turns past.
        let want = heading as f32 * 22.5;
        let got = hand.degrees as f32;
        let off = ((got - want + 540.0) % 360.0 - 180.0).abs();
        assert!(
            off < 25.0,
            "heading {heading}: the hand points {got}, the heading is {want}"
        );
        // Facing east the right hand is on the near side; facing west, the far.
        if heading == 0 {
            assert!(!hand.behind, "facing east");
        }
        if heading == 8 || heading == 12 {
            assert!(hand.behind, "heading {heading}");
        }
    }
}

#[test]
fn a_heading_and_a_walk_pick_the_frame() {
    use std::f32::consts::{FRAC_PI_2, PI, TAU};
    assert_eq!(person_frame(0.0, pose::STAND, 0.0), 0);
    assert_eq!(person_frame(FRAC_PI_2, pose::STAND, 0.0), 4 * pose::COUNT);
    assert_eq!(
        person_frame(PI, pose::THRUST, 0.0),
        8 * pose::COUNT + pose::THRUST
    );
    assert_eq!(
        person_frame(-FRAC_PI_2, pose::DOWN, 0.0),
        12 * pose::COUNT + pose::DOWN
    );
    assert_eq!(person_frame(TAU - 0.1, pose::STAND, 0.0), 0);
    assert_eq!(person_frame(0.15, pose::STAND, 0.0), 0);
    assert_eq!(person_frame(0.25, pose::STAND, 0.0), pose::COUNT);
    let steps: Vec<u32> = (0..8)
        .map(|n| person_frame(0.0, pose::WALK, n as f32 * WALK_CYCLE / 8.0))
        .collect();
    assert_eq!(steps, [1, 1, 2, 2, 3, 3, 4, 4]);
}

fn drawn(world: &World) -> DrawList {
    let mut d = DrawList::new();
    world.draw(&mut d);
    d.check_names(assets())
        .expect("every name is in the assets");
    d
}

/// The sprite command of a tag's kind and id, its name, frame and what it holds.
fn person(list: &DrawList, kind: &str, id: u32) -> (&'static str, u32, Vec<Held>) {
    list.tagged(kind)
        .filter(|command| command.tag.is_some_and(|tag| tag.id == id))
        .find_map(|command| match &command.op {
            Op::Sprite {
                name, frame, held, ..
            } => Some((*name, *frame, held.clone())),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no {kind}:{id} sprite"))
}

fn spear_in_hand() -> Vec<Held> {
    vec![Held {
        item: "held_spear",
        frame: 0,
        point: "hand",
    }]
}

/// What someone with `spears` holds: one in hand, and a spare on the back
/// while they have two or more.
fn spears_held(spears: u32) -> Vec<Held> {
    let mut held = Vec::new();
    if spears > 0 {
        held = spear_in_hand();
    }
    if spears > 1 {
        held.push(Held {
            item: "slung_spear",
            frame: 0,
            point: "back",
        });
    }
    held
}

#[test]
fn the_player_holds_a_spear_while_it_has_one() {
    let mut world = common::world("ravine");
    world.player.aim = std::f32::consts::PI;
    let (name, frame, held) = person(&drawn(&world), "player", 0);
    assert_eq!(name, "person_player");
    assert_eq!(frame, 8 * pose::COUNT + pose::STAND);
    assert_eq!(held, spears_held(world.player.spears));
    assert!(world.player.spears > 1, "a spare slung on the back");
    world.player.spears = 1;
    assert_eq!(person(&drawn(&world), "player", 0).2, spear_in_hand());
    world.player.spears = 4;

    world.player.thrusting = 8;
    assert_eq!(
        person(&drawn(&world), "player", 0).1,
        8 * pose::COUNT + pose::THRUST
    );
    world.player.thrusting = 0;

    world.player.spears = 0;
    assert_eq!(person(&drawn(&world), "player", 0).2, []);

    world.player.spears = 2;
    world.player.down = true;
    let (_, frame, held) = person(&drawn(&world), "player", 0);
    assert_eq!(frame % pose::COUNT, pose::DOWN);
    // The fallen frame has no hand and no back, so the engine draws no
    // spear there.
    assert_eq!(held, spears_held(2));
}

#[test]
fn walking_steps_through_the_walk_and_throwing_shows_the_arm_back() {
    let mut world = common::world("ravine");
    world.dinos.clear();
    let mut seen = Vec::new();
    for _ in 0..40 {
        common::step(
            &mut world,
            Input {
                down: true,
                ..Input::NONE
            },
        );
        let (_, frame, _) = person(&drawn(&world), "player", 0);
        seen.push(frame % pose::COUNT);
    }
    for step in 1..=4 {
        assert!(seen.contains(&step), "walk step {step} in {seen:?}");
    }
    common::step(&mut world, Input::NONE);
    assert_eq!(
        person(&drawn(&world), "player", 0).1 % pose::COUNT,
        pose::STAND
    );
    let spears = world.player.spears;
    common::step(
        &mut world,
        Input {
            mouse_right: true,
            ..Input::NONE
        },
    );
    assert_eq!(world.player.spears, spears - 1, "it threw");
    assert_eq!(
        person(&drawn(&world), "player", 0).1 % pose::COUNT,
        pose::THROW
    );
}

#[test]
fn a_squad_draws_its_leader_with_the_feather_and_its_members_holding_spears() {
    let world = common::world("ravine");
    let list = drawn(&world);
    let squad = &world.squads[0];
    for (n, m) in squad.members.iter().enumerate() {
        let (name, _, held) = person(&list, "member", m.id);
        assert_eq!(
            name,
            if n == 0 {
                "person_leader"
            } else {
                "person_member"
            }
        );
        assert_eq!(held, spears_held(m.spears));
    }
}
