//! The menu Esc opens (menu.rs, the engine's A201): a painted cave's wall.

use dino::squads::Member;
use dino::{Phase, World, menu};
use engine::assets::Assets;
use engine::prelude::*;

mod common;

/// A title, and a note under it with whether it warns.
type Says = (&'static str, Option<(&'static str, bool)>);

const SAYS: [Says; 4] = [
    ("Paused", None),
    ("Settings", Some(("Unsaved play is lost", true))),
    ("Paused by player 2 of 8", Some(("Saved", false))),
    ("The match goes on", None),
];

fn drawn(world: &World, view: &MenuView) -> DrawList {
    let mut d = DrawList::new();
    world.draw_menu(0, view, &mut d);
    d
}

fn rows(count: usize, says: Says) -> MenuView {
    let words = (0..count)
        .map(|row| match row {
            1 => ("Effects".to_string(), Some("off".to_string())),
            3 => ("Sound".to_string(), Some("100%".to_string())),
            _ => ("Quit to title".to_string(), None),
        })
        .collect();
    let note = says.1.map(|(note, warns)| (note.to_string(), warns));
    menu_view(&World::MENU.rows.unwrap(), says.0, words, count - 1, note)
}

/// Every word drawn, and the box its letters fill.
fn words(d: &DrawList) -> Vec<(String, Rect)> {
    d.commands()
        .iter()
        .filter_map(|command| match &command.op {
            Op::Text {
                pos, text, scale, ..
            } => {
                let scale = *scale as f32;
                let wide = text.len() as f32 * 8.0 * scale;
                Some((text.clone(), Rect::new(pos.x, pos.y, wide, 8.0 * scale)))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn every_word_has_its_place_with_any_number_of_rows() {
    // The longest of the opening hunts' words, and a hunt with squads.
    let mut long = dino::Tuning {
        start: "village".to_string(),
        ..dino::Tuning::default()
    };
    long.intro.start_at = 6;
    for world in [common::world("hunt"), World::new(1, long)] {
        for count in 1..=8 {
            for says in SAYS {
                let view = rows(count, says);
                let d = drawn(&world, &view);
                d.check_vectors().unwrap();
                let all = words(&d);
                for (text, at) in &all {
                    let title = Rect::new(60.0, 44.0, 540.0, 32.0);
                    let on = [title, menu::FOOT].iter().any(|r| r.contains_rect(*at))
                        || view.rows.iter().any(|row| {
                            let [x, y, w, h] = row.at;
                            Rect::new(x, y, w, h).contains_rect(*at)
                        });
                    assert!(on, "{count} rows, {}: `{text}` at {at:?}", says.0);
                    for (other, beside) in &all {
                        let same = text == other && at == beside;
                        assert!(same || !at.overlaps(*beside), "`{text}` is over `{other}`");
                    }
                }
                // Each row's words, its value and the note are all there.
                let has = |what: &str| all.iter().any(|(text, _)| text == what);
                assert!(count < 2 || has("<off>"));
                assert!(says.1.is_none_or(|(note, _)| has(note)));
                let named = all.iter().filter(|(text, _)| text == "Quit to title");
                let turned = usize::from(count > 1) + usize::from(count > 3);
                assert_eq!(named.count(), count - turned);
            }
        }
    }
}

#[test]
fn the_wall_says_what_the_hunt_has() {
    let mut world = common::world("hunt");
    let said = |world: &World| {
        let view = menu_of(world, 0, false).unwrap();
        words(&drawn(world, &view))
            .into_iter()
            .map(|(text, _)| text)
            .collect::<Vec<_>>()
    };
    world.player.spears = 1;
    assert_eq!(menu::spears(&world), Some(1));
    let all: u32 = world.squads.iter().map(|s| s.members.len() as u32).sum();
    assert_eq!(menu::hunters(&world), Some((all + 1, all + 1)));

    // One of a squad falls, and the count is the hunt's own.
    let fallen: &mut Member = &mut world.squads[0].members[0];
    fallen.alive = false;
    let lines = said(&world);
    let (name, goal) = world.hunt_goal();
    for line in [
        "1 spear".to_string(),
        format!("{name}: {goal}"),
        format!("{all} of {} hunters standing", all + 1),
    ] {
        assert!(lines.contains(&line), "{lines:?} has no `{line}`");
    }
    let view = menu_of(&world, 0, false).unwrap();
    assert_eq!(drawn(&world, &view).tagged("painted_spear").count(), 1);
}

/// What is not open yet is not on the wall either, as on the hunt's bar.
#[test]
fn a_new_game_reads_only_what_it_has() {
    let world = World::new(1, dino::Tuning::default());
    assert_eq!(world.phase, Phase::Village);
    assert_eq!(menu::spears(&world), None);
    assert_eq!(menu::hunters(&world), None);
    let (name, goal) = world.hunt_goal();
    assert_eq!(menu::hunt(&world, 80), [format!("{name}: {goal}")]);

    // At home, the spears are those the next hunt takes, and the crews'.
    let home = common::world("village");
    let taken = dino::village::taken(&home.carry, &home.tuning).0;
    assert_eq!(menu::spears(&home), Some(taken));
    let crews = home.carry.crews.iter().take(home.plan.fielded);
    let people: u32 = crews.map(|crew| crew.members).sum();
    assert_eq!(menu::hunters(&home).unwrap().0, people + 1);
}

/// The menu with eight rows and a warning, written to
/// `out/ux/after/menu_8.png`.
#[test]
#[ignore]
fn menu_shot() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("out/ux/after");
    std::fs::create_dir_all(&dir).expect("out/ux/after");
    let d = drawn(&common::world("hunt"), &rows(8, SAYS[1]));
    let assets = Assets::of::<World>().unwrap();
    rasterize_at(&d, assets, World::CANVAS_SIZE, Overlay::Off)
        .to_image()
        .write_png(dir.join("menu_8.png"), 2)
        .expect("a png");
}
