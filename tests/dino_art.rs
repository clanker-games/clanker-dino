//! The dinosaurs' pixel art: every species has its sprite and its shadow at
//! each drawn heading, a heading picks the nearest of them, and each sprite is
//! the size of the body that the hunt moves and hits.

use dino::dinos::{HEADINGS, Species, art, heading_frame};
use dino::{Tuning, World, yd};
use engine::assets::{Assets, Sprite};

fn assets() -> &'static Assets {
    match Assets::of::<World>() {
        Ok(assets) => assets,
        Err(errors) => panic!("the assets do not load:\n{errors}"),
    }
}

/// The columns and rows a frame's pixels span.
fn span(sprite: &Sprite, frame: usize) -> (u32, u32) {
    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
    for y in 0..sprite.height() {
        for x in 0..sprite.width() {
            if sprite.pixel(frame, x, y).a > 0 {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
        }
    }
    assert!(x1 >= x0, "{} frame {frame} is empty", sprite.name());
    (x1 - x0 + 1, y1 - y0 + 1)
}

#[test]
fn every_species_has_its_sprite_and_shadow_at_every_heading() {
    for species in Species::ALL {
        let (body, shadow, _) = art(species);
        let body = assets().sprite(body).expect("its sprite");
        let shadow = assets().sprite(shadow).expect("its shadow");
        assert_eq!(body.frame_count(), (HEADINGS * 8) as usize, "{species:?}");
        assert_eq!(shadow.frame_count(), (HEADINGS * 4) as usize, "{species:?}");
        assert_eq!(
            (body.width(), body.height(), body.origin()),
            (shadow.width(), shadow.height(), shadow.origin()),
            "{species:?}'s shadow lines up with it"
        );
        for frame in 0..body.frame_count() {
            span(body, frame);
        }
    }
    assert_eq!(assets().sprite("daze").map(|s| s.frame_count()), Some(4));
    assert_eq!(
        assets().sprite("stuck_spear").map(|s| s.frame_count()),
        Some((HEADINGS * 2) as usize)
    );
    assert_eq!(
        assets().sprite("spear").map(|s| s.frame_count()),
        Some(HEADINGS as usize)
    );
}

#[test]
fn a_heading_picks_the_nearest_drawn_heading() {
    use std::f32::consts::PI;
    assert_eq!(heading_frame(0.0), 0);
    assert_eq!(heading_frame(0.15), 0);
    assert_eq!(heading_frame(0.3), 1);
    // The screen's y runs down: a quarter turn clockwise faces south.
    assert_eq!(heading_frame(PI / 2.0), 4);
    assert_eq!(heading_frame(PI), 8);
    assert_eq!(heading_frame(-PI), 8);
    assert_eq!(heading_frame(-PI / 2.0), 12);
    assert_eq!(heading_frame(-0.2), 15);
}

#[test]
fn each_sprite_is_the_size_of_the_body_the_hunt_moves() {
    let tuning = Tuning::default();
    for species in Species::ALL {
        let row = tuning.species.of(species);
        let body = assets().sprite(art(species).0).unwrap();
        // Facing east, standing: nose to tail across, its back's width down,
        // less the outline round it.
        let (long, _) = span(body, 0);
        let long = long as f32 - 2.0;
        let (low, high) = if species == Species::Raptor {
            // The raptor is drawn a little larger, so its legs and head show.
            (1.0, 1.6)
        } else {
            (0.8, 1.25)
        };
        assert!(
            long >= yd(row.length) * low && long <= yd(row.length) * high,
            "{species:?} is drawn {long} pixels long for a body of {}",
            yd(row.length)
        );
        // Facing south, it is as wide as its body, give or take its legs.
        let (wide, _) = span(body, 4 * 8);
        let wide = wide as f32 - 2.0;
        assert!(
            wide >= yd(row.width) * 0.7 && wide <= yd(row.width) * 1.9,
            "{species:?} is drawn {wide} pixels wide for a body of {}",
            yd(row.width)
        );
    }
}

#[test]
fn a_spear_points_along_its_flight() {
    use dino::player::spear_frame;
    use engine::prelude::vec2;
    assert_eq!(spear_frame(vec2(1.0, 0.0)), 0);
    assert_eq!(spear_frame(vec2(0.0, 3.0)), 4);
    assert_eq!(spear_frame(vec2(-2.0, 0.1)), 8);
    assert_eq!(spear_frame(vec2(0.0, -1.0)), 12);
    assert_eq!(spear_frame(vec2(1.0, -0.2)), 15);
}
