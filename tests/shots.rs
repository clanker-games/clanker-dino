//! Pictures of the game for a person to look at, written to `out/`. Ignored
//! by `cargo test`; run with `cargo test --test shots -- --ignored`.

use dino::{Event, World};
use engine::Image;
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
    // The ravine's bend, east of the boulders.
    let mut world = common::world("hunt");
    world.player.pos = dino::pt([176.0, 70.0]);
    common::hold(&mut world, Input::NONE, 30);
    shot(&world, "bend");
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
        if events.iter().any(|e| matches!(e, Event::TrapLanded { .. })) {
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

    // The gap: the run north, the log over the raptor.
    let mut world = common::world("gap");
    world.tuning.show_rings = true;
    let out = dino::pt([53.0, 4.0]);
    let away = dino::pt([80.0, 4.0]);
    for _ in 0..60 * 8 {
        let mut input = if world.player.pos.y > out.y + dino::yd(1.0) {
            common::toward(&world, out)
        } else {
            common::toward(&world, away)
        };
        input.a = true;
        let events = common::step(&mut world, input);
        if events.iter().any(|e| matches!(e, Event::TrapLanded { .. })) {
            shot(&world, "deadfall");
            break;
        }
    }
    // The plan screen on the second squad, and the hunt's first seconds with
    // all three squads.
    let mut world = common::world("plan");
    common::step(
        &mut world,
        Input {
            digit_2: true,
            ..Input::NONE
        },
    );
    shot(&world, "plan_teska");
    let mut world = common::world("hunt");
    world.tuning.show_rings = true;
    common::hold(&mut world, Input::NONE, 30);
    world.camera = dino::pt([20.0, 0.0]);
    shot(&world, "squads");
    // M3: the crafting tab, the materials in the valley, and a net over the
    // raptor.
    let tuning = dino::Tuning::default();
    let mut carry = dino::Carry::new(&tuning);
    carry.stock.fiber = 3;
    carry.stock.meat = 2;
    let mut world = World::begin(1, tuning.clone(), carry, None, "plan");
    common::step(
        &mut world,
        Input {
            digit_4: true,
            ..Input::NONE
        },
    );
    world.plan.row = 2;
    shot(&world, "craft");
    let mut world = common::world("hunt");
    let first = world.pickups[0];
    world.player.pos = first.pos;
    common::hold(&mut world, Input::NONE, 2);
    shot(&world, "materials");
    let mut carry = dino::Carry::new(&tuning);
    carry.stock.nets = 1;
    let mut world = World::begin(1, tuning, carry, None, "duel");
    world.player.nets = 1;
    common::step(
        &mut world,
        Input {
            digit_1: true,
            ..Input::NONE
        },
    );
    let at = world.nets[0].pos;
    world.player.pos = at + dino::pt([-10.0, 6.0]);
    let i = world
        .dinos
        .iter()
        .position(|d| world.row(d.species).predator)
        .unwrap();
    world.dinos[i].pos = at;
    common::hold(&mut world, Input::NONE, 20);
    shot(&world, "net");
    // M4: the village, the player on the workbench's mat, and the longhouse's
    // tab after a hunt that cost a leader.
    let mut world = common::world("village");
    let mat = dino::rect_of(world.tuning.village.stations[1].area).center();
    world.player.pos = mat;
    common::step(&mut world, Input::NONE);
    shot(&world, "village");
    let mut world = common::world("village");
    world.carry.fallen = 3;
    world.carry.fallen_leaders.push("Oru".to_string());
    world.carry.crews[0].leader = "Ama".to_string();
    world.carry.crews[1].veteran = 2;
    world.carry.stock.wood = 4;
    world.carry.stock.stone = 2;
    world.phase = dino::Phase::Plan;
    world.plan.tab = world.plan.fielded + 1;
    world.plan.row = 1;
    shot(&world, "longhouse");
    // M5: the home tab with the objectives and the region to set out for,
    // the trail on open in the ravine, and the flats and the ridge.
    let mut world = common::world("village");
    world.carry.region_mut(0).done = true;
    world.carry.region_mut(1).found = true;
    dino::regions::pick(&mut world, 1);
    world.phase = dino::Phase::Plan;
    world.plan.tab = world.plan.fielded + 1;
    world.plan.row = world.plan.region_row();
    shot(&world, "regions");
    world.plan.tab = 0;
    world.plan.row = 1;
    shot(&world, "plan_flats");
    // With the ravine's objective done, its hunt can be after a duckbill.
    dino::regions::pick(&mut world, -1);
    world.carry.region_mut(0).hunt_for = Some(dino::dinos::Species::Duckbill);
    world.plan.tab = world.plan.fielded + 1;
    world.plan.row = world.plan.hunt_row();
    shot(&world, "hunt_for");
    let tuning = dino::Tuning::default();
    let mut carry = dino::Carry::new(&tuning);
    carry.region_mut(0).done = true;
    let mut world = World::begin(1, tuning.clone(), carry, None, "hunt");
    world.player.pos = dino::pt([210.0, 112.0]);
    common::hold(&mut world, Input::NONE, 30);
    shot(&world, "onward");
    for (r, at, name) in [
        (1, [115.0, 70.0], "flats"),
        (1, [118.0, 24.0], "chute_north"),
        (2, [110.0, 75.0], "ridge"),
        (2, [205.0, 95.0], "slot"),
    ] {
        let mut carry = dino::Carry::new(&tuning);
        carry.region = r;
        carry.region_mut(r).found = true;
        let mut world = World::begin(1, tuning.clone(), carry, None, "hunt");
        world.player.pos = dino::pt(at);
        common::hold(&mut world, Input::NONE, 30);
        shot(&world, name);
    }
    // M6: the hornfaces on the flats, one charging; the clubtail on the
    // ridge, swinging; a hornface in the pit.
    let field = |r: usize| {
        let mut carry = dino::Carry::new(&tuning);
        carry.region = r;
        carry.region_mut(r).found = true;
        World::begin(1, tuning.clone(), carry, None, "hunt")
    };
    let mut world = field(1);
    world.player.pos = dino::pt([160.0, 60.0]);
    common::hold(&mut world, Input::NONE, 30);
    shot(&world, "hornfaces");
    let horn = world
        .dinos
        .iter()
        .position(|d| d.species == dino::dinos::Species::Hornface)
        .unwrap();
    world.player.pos = world.dinos[horn].pos + vec2(dino::yd(6.0), dino::yd(2.0));
    for _ in 0..60 * 3 {
        common::step(&mut world, Input::NONE);
        if world.dinos[horn].state == dino::dinos::State::Telegraph {
            break;
        }
    }
    shot(&world, "charge");
    let mut world = field(2);
    let club = world
        .dinos
        .iter()
        .position(|d| d.species == dino::dinos::Species::Clubtail)
        .unwrap();
    world.player.pos = world.dinos[club].pos + vec2(dino::yd(3.0), 0.0);
    for _ in 0..60 * 3 {
        common::step(&mut world, Input::NONE);
        if world.dinos[club].state == dino::dinos::State::Lunge {
            break;
        }
    }
    shot(&world, "clubtail");
    let mut world = field(1);
    let (_, pit) = common::trap(&world, "pit");
    let middle = dino::rect_of(pit.zone).center();
    world.dinos[horn].pos = middle;
    world.player.pos = middle + vec2(dino::yd(14.0), dino::yd(6.0));
    common::hold(&mut world, Input::NONE, 20);
    shot(&world, "pit");
    // M7: six squads on the plan and in the hunt, the Home tab with the new
    // upgrades, and the Old basin with its tyrant and longnecks.
    let mut carry = dino::Carry::new(&tuning);
    let camp = tuning
        .village
        .upgrades
        .iter()
        .position(|u| u.effect == dino::village::Effect::Squads)
        .unwrap();
    carry.upgrades[camp] = 3;
    carry.population = 12;
    let last = tuning.regions.len() - 1;
    for n in 0..=last {
        carry.region_mut(n).found = true;
    }
    for n in 0..last {
        carry.region_mut(n).done = true;
    }
    let mut world = World::begin(1, tuning.clone(), carry, None, "village");
    dino::village::fill(&mut world.carry, &tuning);
    world.phase = dino::Phase::Plan;
    world.plan.tab = 4;
    shot(&world, "plan_six");
    world.plan.tab = world.plan.fielded + 1;
    world.plan.row = 1;
    shot(&world, "home_m7");
    world.carry.region = last;
    world.tuning.enter(last);
    world.start_hunt(&mut Vec::new());
    world.player.pos = dino::pt([150.0, 68.0]);
    common::hold(&mut world, Input::NONE, 30);
    shot(&world, "basin");
    world.player.pos = dino::pt([60.0, 100.0]);
    common::hold(&mut world, Input::NONE, 30);
    shot(&world, "longnecks");
    let mut world = World::begin(2, tuning.clone(), world.carry.clone(), None, "hunt");
    let ty = world
        .dinos
        .iter()
        .position(|d| d.species == dino::dinos::Species::Tyrant)
        .unwrap();
    world.player.pos = world.dinos[ty].pos + vec2(dino::yd(-9.0), 0.0);
    for _ in 0..60 * 3 {
        common::step(&mut world, Input::NONE);
        if world.dinos[ty].state == dino::dinos::State::Telegraph {
            break;
        }
    }
    shot(&world, "tyrant");
}

/// Every sprite and map of the assets on one sheet, for a person to look at:
/// all but the dinosaurs and the people, whose hundreds of frames would make
/// it too big for one picture. assets/dinos.png and assets/people.png hold
/// those as they are.
#[test]
#[ignore]
fn sheet() {
    let files: Vec<AssetFile<'static>> = <World as Game>::ASSETS
        .iter()
        .filter(|f| !f.name.starts_with("dinos.") && !f.name.starts_with("people."))
        .copied()
        .collect();
    let assets = match engine::assets::Assets::load(&files) {
        Ok(assets) => assets,
        Err(errors) => panic!("the assets do not load:\n{errors}"),
    };
    let sheet = engine::assets::asset_sheet(&assets).expect("a sheet");
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("out");
    std::fs::create_dir_all(&dir).expect("out/");
    sheet
        .image
        .write_png(dir.join("assets.png"), 1)
        .expect("a png");
}

/// Each kind of dinosaur on its region's pasture, close: still, walking,
/// crouched to strike, stunned and dead, at headings round the circle.
/// Written as `out/dinos_{species}.png`.
#[test]
#[ignore]
fn dinos() {
    use dino::dinos::{Dino, Species, State};
    let tuning = dino::Tuning::default();
    for (species, region) in [
        (Species::Duckbill, 0),
        (Species::Raptor, 0),
        (Species::Hornface, 1),
        (Species::Clubtail, 2),
        (Species::Longneck, 3),
        (Species::Tyrant, 3),
        (Species::Snapper, 2),
    ] {
        let mut carry = dino::Carry::new(&tuning);
        carry.region = region;
        carry.region_mut(region).found = true;
        let mut world = World::begin(1, tuning.clone(), carry, None, "hunt");
        let row = world.row(species).clone();
        let center = dino::pt(world.tuning.valley.pasture);
        let len = dino::yd(row.length);
        let cell = vec2(
            len * 1.25 + 12.0,
            len.max(dino::yd(row.width) * 2.0) * 0.9 + 12.0,
        );
        let poses = [
            (State::Graze, 0.0, false),
            (State::Chase, 0.8, true),
            (State::Flee, 2.4, true),
            (State::Telegraph, -0.6, false),
            (State::Stunned, 3.5, false),
            (State::Dead, 1.9, false),
        ];
        world.dinos.clear();
        for (i, (state, heading, moving)) in poses.into_iter().enumerate() {
            let at = center
                + vec2(
                    (i % 3) as f32 * cell.x - cell.x,
                    (i / 3) as f32 * cell.y - cell.y * 0.5,
                );
            let mut d = Dino::new(i as u32 + 1, species, at, heading, &row);
            d.state = state;
            d.lunge = d.facing();
            if moving {
                d.last = at - d.facing() * 1.5;
            }
            if state == State::Stunned {
                d.spears = 2;
            }
            world.dinos.push(d);
        }
        world.player.pos = center + vec2(dino::yd(60.0), dino::yd(60.0));
        world.tick = 13;
        world.camera = center - vec2(320.0, 180.0);
        shot(&world, &format!("dinos_{}", species.name()));
    }
}

/// Spears on the ground, in flight and stuck in a stunned duckbill, close up.
#[test]
#[ignore]
fn spears() {
    use dino::dinos::{Dino, Species, State};
    use dino::player::Flying;
    let tuning = dino::Tuning::default();
    let carry = dino::Carry::new(&tuning);
    let mut world = World::begin(1, tuning.clone(), carry, None, "hunt");
    let row = world.row(Species::Duckbill).clone();
    let center = dino::pt(world.tuning.valley.pasture);
    world.dinos.clear();
    let mut d = Dino::new(1, Species::Duckbill, center + vec2(40.0, 0.0), 2.6, &row);
    d.state = State::Stunned;
    d.spears = 3;
    world.dinos.push(d);
    world.spears.ground = (0..5)
        .map(|i| center + vec2(-60.0 + 14.0 * i as f32, 30.0 + 3.0 * (i % 2) as f32))
        .collect();
    world.spears.flying = (0..4)
        .map(|i| {
            let a = vec2([1.0, 0.6, -0.4, 0.2][i], [0.1, 0.8, 0.9, -1.0][i]);
            Flying {
                pos: center + vec2(-50.0 + 28.0 * i as f32, -30.0),
                vel: a,
                left: 50.0,
            }
        })
        .collect();
    world.player.pos = center + vec2(-80.0, 0.0);
    world.tick = 13;
    world.camera = center - vec2(320.0, 180.0);
    shot(&world, "spears");
}

/// Canvas pixels `w` by `h` from (`left`, `top`) of a frame, into `into` at
/// (`x`, `y`).
fn paste(
    frame: &Framebuffer,
    (left, top): (u32, u32),
    (w, h): (u32, u32),
    into: &mut Image,
    (x, y): (u32, u32),
) {
    for row in 0..h {
        for column in 0..w {
            into.set_pixel(x + column, y + row, frame.pixel(left + column, top + row));
        }
    }
}

/// The hunters close up, written to `out/art4/`: `people_turn.png`, the player
/// at eight headings with the spear in hand, then thrusting, throwing and down;
/// `people_squad.png`, a squad of three round the player; and `people_scene.png`,
/// the whole canvas there.
#[test]
#[ignore]
fn people() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("out/art4");
    std::fs::create_dir_all(&dir).expect("out/art4");
    let mut world = common::world("ravine");
    world.dinos.clear();
    let at = world.player.pos;
    world.camera = vec2((at.x - 320.0).floor(), (at.y - 180.0).floor());
    let (cx, cy) = (
        (at.x - world.camera.x) as u32,
        (at.y - world.camera.y) as u32,
    );
    let cell = 30;
    let poses = 8 + 3;
    let top = cell * 2 / 3;
    let mut turn = Image::new(cell * poses, cell, Color::BLACK);
    for n in 0..poses {
        let mut w = world.clone();
        for squad in &mut w.squads {
            for m in &mut squad.members {
                m.on_field = false;
            }
        }
        w.player.aim = (n.min(7)) as f32 * std::f32::consts::FRAC_PI_4;
        match n {
            8 => w.player.thrusting = 8,
            9 => w.player.throw_wait = steps_of_throw(&w),
            10 => w.player.down = true,
            _ => {}
        }
        let frame = render(&w, Overlay::Off);
        paste(
            &frame,
            (cx - cell / 2, cy - top),
            (cell, cell),
            &mut turn,
            (n * cell, 0),
        );
    }
    turn.write_png(dir.join("people_turn.png"), 6)
        .expect("a png");

    let mut w = world.clone();
    w.player.aim = 0.4;
    let mut n = 0;
    for squad in &mut w.squads {
        for m in &mut squad.members {
            let a = n as f32 * 2.1 + 0.6;
            m.pos = at + vec2(trig::cos(a), trig::sin(a)) * 14.0;
            m.on_field = true;
            n += 1;
        }
    }
    let frame = render(&w, Overlay::Off);
    let mut squad = Image::new(64, 56, Color::BLACK);
    paste(&frame, (cx - 32, cy - 30), (64, 56), &mut squad, (0, 0));
    squad
        .write_png(dir.join("people_squad.png"), 6)
        .expect("a png");
    frame
        .to_image()
        .write_png(dir.join("people_scene.png"), 2)
        .expect("a png");
}

/// The throw_wait just after a throw.
fn steps_of_throw(world: &World) -> u32 {
    dino::steps(world.tuning.player.throw_gap)
}
