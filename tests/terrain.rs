//! The second art pass: the art's files load and match the game's list, each
//! region's ground map fits its valley, and the worn, bulging rock the hunt
//! draws is the rock that stops bodies, without closing a corridor or a place
//! the hunt uses.

use dino::terrain::{SWELL, shapes};
use dino::valley::move_body;
use dino::{Tuning, World, pt, yd};
use engine::assets::check_folder;
use engine::prelude::*;

mod common;

/// Every region's tuning, entered in turn.
fn regions() -> Vec<Tuning> {
    let base = Tuning::default();
    (0..base.regions.len())
        .map(|r| {
            let mut t = base.clone();
            t.enter(r);
            t
        })
        .collect()
}

#[test]
fn the_assets_folder_is_the_games_list_and_loads() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    check_folder(&folder, <World as Game>::ASSETS).unwrap();
}

#[test]
fn each_regions_ground_map_fits_its_valley() {
    for t in regions() {
        let v = &t.valley;
        let name = format!("{:?}", v.look).to_lowercase();
        let map = Map::load::<World>(&name);
        assert_eq!(
            (map.width(), map.height()),
            (v.width as u32, v.height as u32),
            "{name}"
        );
    }
    let village = Map::load::<World>("village");
    let size = dino::village::SIZE / dino::YARD;
    assert_eq!(
        (village.width(), village.height()),
        (size.x as u32, size.y as u32)
    );
}

/// The rock wears back from each corridor and never reaches into one; it may
/// bulge out of its band only on its outer sides, and by no more than SWELL.
#[test]
fn the_rock_never_narrows_a_corridor() {
    for t in regions() {
        let v = &t.valley;
        let s = shapes(v);
        let floors: Vec<Rect> = v.floors().collect();
        for (poly, rock) in s.rocks.iter().zip(v.rocks()) {
            assert!(poly.len() > 20, "a worn outline, not a box");
            for p in poly {
                for f in &floors {
                    assert!(
                        !Rect::new(f.x + 0.5, f.y + 0.5, f.w - 1.0, f.h - 1.0).contains(*p),
                        "{:?}: rock at {p:?} inside the floor {f:?}",
                        v.look
                    );
                }
                let grown = Rect::new(
                    rock.x - SWELL - 0.5,
                    rock.y - SWELL - 0.5,
                    rock.w + SWELL * 2.0 + 1.0,
                    rock.h + SWELL * 2.0 + 1.0,
                );
                assert!(
                    grown.contains(*p),
                    "{:?}: {p:?} far out of {rock:?}",
                    v.look
                );
            }
        }
    }
}

/// The places the hunt stands people and dinosaurs stay clear of the rock.
#[test]
fn the_hunts_places_stay_clear_of_the_rock() {
    for t in regions() {
        let v = &t.valley;
        let s = shapes(v);
        let mut places = vec![
            ("start", pt(v.start)),
            ("home", v.home()),
            ("den", pt(v.den)),
            ("pasture", v.pasture()),
        ];
        places.extend(v.onward.map(|o| ("onward", pt(o))));
        places.extend(t.squads.spots.iter().map(|sp| ("spot", pt(sp.at))));
        places.extend(t.traps.iter().map(|tr| ("trap", pt(tr.at))));
        for (what, at) in places {
            assert!(
                !s.blocked(at, yd(1.0)),
                "{:?}: the {what} at {at:?} is in rock",
                v.look
            );
        }
    }
}

/// A body pushed along a worn wall, leaning into it, slides the length of
/// the wall and never ends up in the rock.
#[test]
fn bodies_slide_along_the_worn_rock() {
    for t in regions() {
        let v = &t.valley;
        let s = shapes(v);
        // A bend's short steps (the ravine's east end) have corners a body
        // leaning into the wall stops at; `the_ravine_bends_and_bodies_pass`
        // walks them instead.
        for f in v.floors().filter(|f| f.w.max(f.h) >= yd(20.0)) {
            let long_x = f.w >= f.h;
            let (mut at, lean, goal) = if long_x {
                (
                    vec2(f.x + yd(1.5), f.y + yd(1.2)),
                    vec2(1.0, -0.4),
                    f.right() - yd(2.0),
                )
            } else {
                (
                    vec2(f.x + yd(1.2), f.y + yd(1.5)),
                    vec2(-0.4, 1.0),
                    f.bottom() - yd(2.0),
                )
            };
            let radius = yd(0.8);
            for _ in 0..4000 {
                at = move_body(v, at, lean * 1.5, radius);
                assert!(
                    !s.inside(at),
                    "{:?}: a body went into the rock at {at:?}",
                    v.look
                );
            }
            let reached = if long_x { at.x } else { at.y };
            assert!(
                reached >= goal,
                "{:?}: a body caught on the wall at {at:?}",
                v.look
            );
        }
    }
}

#[test]
fn the_village_has_its_paths_and_woods() {
    let world = common::world("village");
    let g = dino::terrain::village(&world);
    assert!(
        g.props.len() > 40,
        "trees round the edge: {}",
        g.props.len()
    );
    let fire = pt(world.tuning.village.fire);
    assert!(g.props.iter().all(|p| p.at.distance(fire) > yd(15.0)));
}

/// The first ravine bends south past the boulders, in steps the worn rock
/// rounds off; a body walking down its middle gets through to the far end,
/// and back.
#[test]
fn the_ravine_bends_and_bodies_pass() {
    let t = regions().into_iter().next().unwrap();
    let v = &t.valley;
    let s = shapes(v);
    let ravine: Vec<Rect> = v.floors().filter(|f| f.x >= yd(110.0)).collect();
    assert!(ravine.len() >= 3, "the ravine is in steps");
    let ends = (ravine[0].y, ravine.last().unwrap().y);
    assert!(
        ends.1 >= ends.0 + yd(4.0),
        "the far end is south of the near"
    );
    let radius = yd(0.8);
    let mut ways: Vec<Vec2> = ravine.iter().map(|f| f.center()).collect();
    ways.insert(0, vec2(ravine[0].x + yd(2.0), ravine[0].center().y));
    ways.push(vec2(
        ravine.last().unwrap().right() - yd(1.0),
        ravine.last().unwrap().center().y,
    ));
    for pass in [ways.clone(), ways.iter().rev().copied().collect()] {
        let mut at = pass[0];
        for goal in &pass[1..] {
            for _ in 0..600 {
                let to = *goal - at;
                if to.length() < 1.0 {
                    break;
                }
                at = move_body(v, at, to.normalized() * to.length().min(1.5), radius);
                assert!(!s.inside(at), "a body went into the rock at {at:?}");
            }
            assert!(
                at.distance(*goal) < yd(1.0),
                "stuck at {at:?} short of {goal:?}"
            );
        }
    }
}

/// A winding ravine (Fern flats' chute) is one wall a side, never over its
/// floor, and bodies walk its length both ways.
#[test]
fn a_winding_ravine_keeps_its_floor_and_bodies_pass() {
    for t in regions() {
        let v = &t.valley;
        let s = shapes(v);
        for r in &v.ravines {
            let line = r.line();
            assert!(line.len() > 20, "a ravine has a line");
            let half = yd(r.floor) * 0.5;
            let mut wall = 0;
            for (p, n) in &line {
                for k in [-0.95, -0.5, 0.0, 0.5, 0.95] {
                    let q = *p + *n * (half * k);
                    assert!(!s.inside(q), "rock on the floor at {q:?}");
                }
                for side in [-1.0f32, 1.0] {
                    if s.inside(*p + *n * ((half + yd(r.wall) * 0.5) * side)) {
                        wall += 1;
                    }
                }
            }
            assert!(
                wall * 10 >= line.len() * 2 * 9,
                "the walls stand along the floor ({wall} of {})",
                line.len() * 2
            );
            let b = v.bounds();
            let ways: Vec<Vec2> = line
                .iter()
                .step_by(6)
                .map(|(p, _)| *p)
                .filter(|p| b.contains(*p) && p.y > yd(2.0) && p.x > yd(2.0))
                .collect();
            walk(v, &ways);
            walk(v, &ways.iter().rev().copied().collect::<Vec<_>>());
        }
    }
}

fn walk(v: &dino::valley::ValleyTuning, ways: &[Vec2]) {
    let s = shapes(v);
    let radius = yd(0.8);
    let mut at = ways[0];
    for goal in &ways[1..] {
        for _ in 0..600 {
            let to = *goal - at;
            if to.length() < 1.0 {
                break;
            }
            at = move_body(v, at, to.normalized() * to.length().min(1.5), radius);
            assert!(!s.inside(at), "a body went into the rock at {at:?}");
        }
        assert!(
            at.distance(*goal) < yd(1.0),
            "stuck at {at:?} short of {goal:?}"
        );
    }
}
