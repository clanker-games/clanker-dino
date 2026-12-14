//! M4's village: walking in it, its stations, upgrades, the gear the hunt
//! takes, the hunt's dead counted and the squads refilled, leaders who die
//! last and are replaced, and the trail home that turns a hunt back
//! (design, M4).

use dino::squads::kill_member;
use dino::village::{self, StationKind};
use dino::{Carry, Event, Phase, Tuning, World, pt, rect_of};
use engine::prelude::*;

mod common;

fn press(world: &mut World, input: Input) -> Vec<Event> {
    common::step(world, Input::NONE);
    common::step(world, input)
}

const ENTER: Input = Input {
    start: true,
    ..Input::NONE
};

/// The station of `kind`, by its place in the list.
fn station(world: &World, kind: StationKind) -> usize {
    world
        .tuning
        .village
        .stations
        .iter()
        .position(|s| s.kind == kind)
        .expect("a station")
}

/// Ends the hunt as lost: the player goes down and the rout runs out.
fn lose(world: &mut World) {
    world.player.health = 0;
    world.player.down = true;
    for _ in 0..60 * 30 {
        common::step(world, Input::NONE);
        if world.phase == Phase::Over {
            return;
        }
    }
    panic!("the hunt did not end");
}

#[test]
fn each_station_opens_its_tab_and_enter_comes_back() {
    let mut world = common::world("village");
    let squads = world.plan.fielded;
    for (kind, tab) in [
        (StationKind::Board, 0),
        (StationKind::Bench, squads),
        (StationKind::Longhouse, squads + 1),
    ] {
        let n = station(&world, kind);
        let mat = rect_of(world.tuning.village.stations[n].area).center();
        for _ in 0..60 * 30 {
            if world.player.pos.distance(mat) < 4.0 {
                break;
            }
            let input = common::toward(&world, mat);
            common::step(&mut world, input);
        }
        assert_eq!(village::station_at(&world), Some(n), "{kind:?}: not on it");
        let events = press(&mut world, ENTER);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::StationOpened { .. }))
        );
        assert_eq!(world.phase, Phase::Plan);
        assert_eq!(world.plan.tab, tab, "{kind:?}");
        press(&mut world, ENTER);
        assert_eq!(world.phase, Phase::Village, "{kind:?}: Enter came back");
    }
}

#[test]
fn huts_stand_in_the_way() {
    let mut world = common::world("village");
    let hut = rect_of(world.tuning.village.huts[0]);
    world.player.pos = vec2(hut.center().x, hut.bottom() + 8.0);
    common::hold(
        &mut world,
        Input {
            up: true,
            ..Input::NONE
        },
        60 * 3,
    );
    assert!(world.player.pos.y > hut.bottom(), "walked into the hut");
}

#[test]
fn a_spear_drill_grows_every_squad_and_the_village_fills_it() {
    let tuning = Tuning::default();
    let mut carry = Carry::new(&tuning);
    carry.stock.wood = 2;
    carry.stock.stone = 2;
    let mut world = World::begin(1, tuning.clone(), carry, None, "village");
    let sizes: Vec<u32> = (0..3)
        .map(|n| village::size(&world.carry, &tuning, n))
        .collect();
    // The longhouse, its first row: the drill.
    world.plan.tab = world.plan.fielded + 1;
    world.plan.row = 1;
    world.phase = Phase::Plan;
    let events = press(
        &mut world,
        Input {
            a: true,
            ..Input::NONE
        },
    );
    assert!(events.iter().any(|e| matches!(
        e,
        Event::Upgraded {
            upgrade: 0,
            level: 1
        }
    )));
    assert_eq!(world.carry.stock.wood, 0);
    for (n, size) in sizes.iter().enumerate() {
        assert_eq!(village::size(&world.carry, &tuning, n), size + 1);
    }
    // With nothing left it cannot be bought again.
    let events = press(
        &mut world,
        Input {
            a: true,
            ..Input::NONE
        },
    );
    assert!(!events.iter().any(|e| matches!(e, Event::Upgraded { .. })));
    // Coming home, the squads fill from the village: one each, as far as it
    // has people.
    let mut carry = world.carry.clone();
    let before = carry.population + tuning.village.growth;
    let took = village::refill(&mut carry, &tuning);
    assert_eq!(took, 3.min(before));
    assert_eq!(carry.population, before - took);
    assert_eq!(carry.crews[0].members, sizes[0] + 1);
}

#[test]
fn the_dead_are_counted_and_the_squad_refills_at_home() {
    let mut world = common::world("hunt");
    let population = world.carry.population;
    let teska = &world.squads[1];
    let members = teska.members.len() as u32;
    let second = teska.members[1].id;
    let mut events = Vec::new();
    kill_member(&mut world, second, &mut events);
    lose(&mut world);
    assert_eq!(world.carry.fallen, 1);
    assert_eq!(world.carry.crews[1].members, members - 1);
    let events = press(&mut world, ENTER);
    let refilled = events.iter().find_map(|e| match e {
        Event::CameHome { refilled, .. } => Some(*refilled),
        _ => None,
    });
    assert_eq!(refilled, Some(1));
    assert_eq!(world.carry.crews[1].members, members);
    let growth = world.tuning.village.growth;
    assert_eq!(world.carry.population, population + growth - 1);
}

#[test]
fn the_leader_dies_last_and_the_next_name_leads() {
    let mut world = common::world("hunt");
    // Oru's squad of two: a blow at Oru kills the other first.
    let oru = world.squads[0].members[0].id;
    let mut events = Vec::new();
    kill_member(&mut world, oru, &mut events);
    assert!(world.squads[0].members[0].alive, "the leader fell first");
    assert!(!world.squads[0].members[1].alive);
    kill_member(&mut world, oru, &mut events);
    assert!(!world.squads[0].members[0].alive);
    let mut events = Vec::new();
    lose(&mut world);
    events.extend(press(&mut world, ENTER));
    let c = &world.carry;
    assert_eq!(c.fallen, 2);
    assert_eq!(c.fallen_leaders, vec!["Oru".to_string()]);
    assert_eq!(c.crews[0].leader, world.tuning.village.names[0]);
    assert_eq!(c.crews[0].veteran, 0);
    // The others came home: their leaders are a hunt more seasoned.
    assert_eq!(c.crews[1].veteran, 1);
    assert_eq!(c.crews[2].veteran, 1);
    // The new leader's squad was refilled from the village.
    assert!(c.crews[0].members > 0);
    // And leads it on the next hunt.
    common::set_out(&mut world);
    assert_eq!(world.squads[0].leader, world.tuning.village.names[0]);
}

#[test]
fn a_squad_with_no_one_left_stays_home() {
    let tuning = Tuning::default();
    let mut carry = Carry::new(&tuning);
    carry.crews[2].members = 0;
    let world = World::begin(1, tuning, carry, None, "hunt");
    assert_eq!(world.squads.len(), 2);
    assert!(world.squads.iter().all(|s| s.crew != 2));
}

#[test]
fn the_trail_home_turns_the_hunt_back_with_the_pouch() {
    let mut world = common::world("hunt");
    let wood = world.carry.stock.wood;
    let spears = world.carry.stock.spears + world.player.spears;
    world.pouch.wood = 2;
    world.player.pos = world.tuning.valley.home() + vec2(20.0, -20.0);
    let mut all = Vec::new();
    for _ in 0..60 * 10 {
        let home = world.tuning.valley.home();
        let input = common::toward(&world, home);
        all.extend(common::step(&mut world, input));
        if world.phase == Phase::Village {
            break;
        }
    }
    assert!(all.iter().any(|e| matches!(e, Event::HuntLeft)));
    assert!(all.iter().any(|e| matches!(e, Event::CameHome { .. })));
    assert_eq!(world.phase, Phase::Village);
    assert_eq!(world.carry.left, 1);
    assert_eq!(world.carry.stock.wood, wood + 2);
    assert_eq!(world.carry.stock.spears, spears);
    assert_eq!(world.player.pos, village::home(&world.tuning));
}

#[test]
fn a_rule_post_gives_every_squad_a_fourth_rule() {
    let tuning = Tuning::default();
    let mut carry = Carry::new(&tuning);
    carry.stock.wood = 3;
    carry.stock.rope = 2;
    let mut world = World::begin(1, tuning.clone(), carry, None, "village");
    let n = tuning
        .village
        .upgrades
        .iter()
        .position(|u| u.effect == village::Effect::Slots)
        .unwrap();
    let rows = world.plan.rows();
    let mut events = Vec::new();
    assert!(village::upgrade(&mut world, n, &mut events));
    for plan in &world.plan.squads {
        assert_eq!(plan.rules.len(), tuning.squads.slots + 1);
    }
    assert_eq!(world.plan.rows(), rows + 2);
}

#[test]
fn the_hunt_takes_the_gear_set_in_the_longhouse() {
    let tuning = Tuning::default();
    let mut carry = Carry::new(&tuning);
    carry.loadout.spears = 2;
    carry.loadout.nets = 0;
    carry.stock.nets = 1;
    let world = World::begin(1, tuning.clone(), carry, None, "hunt");
    assert_eq!(world.player.spears, 2);
    assert_eq!(world.player.nets, 0);
    assert_eq!(world.carry.stock.nets, 1);
    // The longhouse's gear rows step within what the hunt may carry.
    let mut world = World::begin(1, tuning.clone(), Carry::new(&tuning), None, "village");
    world.phase = Phase::Plan;
    world.plan.tab = world.plan.fielded + 1;
    world.plan.row = world.plan.spears_row();
    for _ in 0..3 {
        press(
            &mut world,
            Input {
                right: true,
                ..Input::NONE
            },
        );
    }
    assert_eq!(world.carry.loadout.spears, tuning.stock.carry_spears);
    press(
        &mut world,
        Input {
            left: true,
            ..Input::NONE
        },
    );
    assert_eq!(world.carry.loadout.spears, tuning.stock.carry_spears - 1);
}

#[test]
fn a_save_keeps_the_crews_the_upgrades_and_the_people() {
    let tuning = Tuning::default();
    let mut carry = Carry::new(&tuning);
    carry.crews[1].leader = "Wen".to_string();
    carry.crews[1].veteran = 3;
    carry.fallen = 4;
    carry.population = 9;
    carry.upgrades[0] = 2;
    let world = World::begin(5, tuning.clone(), carry, None, "village");
    let save = world.save().expect("a save");
    let loaded = World::load(5, tuning, &save).expect("loads");
    assert_eq!(loaded.carry, world.carry);
    assert_eq!(loaded.phase, Phase::Village);
    assert_eq!(loaded.player.pos, pt(loaded.tuning.village.start));
}

/// The longhouse says what the picked row does and, for an upgrade, what it
/// still needs.
#[test]
fn the_longhouse_says_what_each_row_does() {
    let tuning = dino::Tuning::default();
    let mut carry = dino::Carry::new(&tuning);
    carry.intro = false;
    carry.stock = dino::stock::Stock {
        wood: 1,
        stone: 1,
        ..Default::default()
    };
    let mut world = World::begin(1, tuning, carry, None, "village");
    world.phase = dino::Phase::Plan;
    world.plan.tab = world.plan.tabs() - 1;
    assert!(world.plan.on_village());
    world.plan.row = 1;
    let (heading, said) = dino::plan::village_words(&world).expect("words");
    let up = &world.tuning.village.upgrades[0];
    assert_eq!(heading, up.name);
    assert_eq!(said[0], up.effect.meaning(up.by));
    let short = world.carry.stock.short_of(&up.costs[0]);
    assert_eq!(said[1], format!("Needs {} more.", short.text()));
    // Enough in store: it says how to build.
    world.carry.stock = up.costs[0];
    let (_, said) = dino::plan::village_words(&world).unwrap();
    assert!(said[1].contains("{a}"), "{said:?}");
    // Every other row has a line too.
    for row in [
        world.plan.spears_row(),
        world.plan.nets_row(),
        world.plan.region_row(),
        world.plan.hunt_row(),
    ] {
        world.plan.row = row;
        assert!(dino::plan::village_words(&world).is_some(), "row {row}");
    }
}

#[test]
fn short_of_counts_only_what_is_missing() {
    let have = dino::stock::Stock {
        wood: 3,
        stone: 1,
        ..Default::default()
    };
    let want = dino::stock::Stock {
        wood: 2,
        stone: 3,
        rope: 1,
        ..Default::default()
    };
    let short = have.short_of(&want);
    assert_eq!((short.wood, short.stone, short.rope), (0, 2, 1));
    assert_eq!(short.text(), "2 stone, 1 rope");
}
