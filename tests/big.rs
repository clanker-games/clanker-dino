//! M7's big hunts: the Camp fields a fourth, fifth and sixth squad, each
//! filled from the people at home; the Gatherers' hut brings materials in
//! while the hunt is out; and the Old basin, last of the regions, has the
//! largest dinosaurs: a tyrant at the den, longnecks in the south, and a
//! rockslide that takes a crew of four (design, M7).

use dino::dinos::{self, Species, State};
use dino::stock::Stock;
use dino::village::{self, Effect};
use dino::{Carry, Event, Phase, Tuning, World, pt, yd};
use engine::prelude::*;

mod common;

fn upgrade_named(tuning: &Tuning, effect: Effect) -> usize {
    tuning
        .village
        .upgrades
        .iter()
        .position(|u| u.effect == effect)
        .expect("the upgrade")
}

/// Plenty of everything, so buying is never the question.
fn rich(tuning: &Tuning) -> Carry {
    let mut carry = Carry::new(tuning);
    carry.stock = Stock {
        wood: 99,
        stone: 99,
        fiber: 99,
        meat: 99,
        rope: 99,
        spears: 20,
        nets: 4,
    };
    carry.population = 20;
    carry
}

/// The hunt in the Old basin, every region before it done.
fn basin() -> World {
    let tuning = Tuning::default();
    let last = tuning.regions.len() - 1;
    let mut carry = Carry::new(&tuning);
    for n in 0..=last {
        carry.region_mut(n).found = true;
    }
    for n in 0..last {
        carry.region_mut(n).done = true;
    }
    carry.region = last;
    World::begin(5, tuning, carry, None, "hunt")
}

#[test]
fn the_camp_fields_a_fourth_fifth_and_sixth_squad() {
    let tuning = Tuning::default();
    assert_eq!(tuning.squads.roster.len(), 6);
    let mut world = World::begin(1, tuning.clone(), rich(&tuning), None, "village");
    assert_eq!(world.plan.fielded, 3);
    assert_eq!(world.carry.crews[3].members, 0, "nobody in it yet");
    let camp = upgrade_named(&tuning, Effect::Squads);
    let mut events = Vec::new();
    for want in 4..=6 {
        assert!(village::upgrade(&mut world, camp, &mut events));
        assert_eq!(world.plan.fielded, want);
        let crew = &world.carry.crews[want - 1];
        assert_eq!(crew.members, village::size(&world.carry, &tuning, want - 1));
    }
    assert!(
        !village::upgrade(&mut world, camp, &mut events),
        "six at most"
    );
    // Six squads, then Craft and Home: eight tabs, the digits reach them all.
    assert_eq!(world.plan.tabs(), 8);
    world.phase = Phase::Plan;
    common::step(&mut world, Input::NONE);
    common::step(
        &mut world,
        Input {
            digit_7: true,
            ..Input::NONE
        },
    );
    assert!(world.plan.on_craft());
    // The hunt takes all six out.
    let mut events = Vec::new();
    world.start_hunt(&mut events);
    assert_eq!(world.squads.len(), 6);
    let leaders: Vec<&str> = tuning
        .squads
        .roster
        .iter()
        .map(|r| r.leader.as_str())
        .collect();
    assert_eq!(leaders[3..], ["Wenna", "Dask", "Ilo"]);
}

#[test]
fn a_fielded_squad_is_filled_only_from_people_at_home() {
    let tuning = Tuning::default();
    let mut carry = rich(&tuning);
    carry.population = 1;
    let mut world = World::begin(1, tuning.clone(), carry, None, "village");
    let camp = upgrade_named(&tuning, Effect::Squads);
    assert!(village::upgrade(&mut world, camp, &mut Vec::new()));
    assert_eq!(world.carry.crews[3].members, 1);
    assert_eq!(world.carry.population, 0);
}

#[test]
fn the_gatherers_bring_materials_in_while_the_hunt_is_out() {
    let tuning = Tuning::default();
    let came_home = |world: &mut World| {
        let mut events = Vec::new();
        world.go_home(&mut events);
        events
            .iter()
            .find_map(|e| match e {
                Event::CameHome { gathered, .. } => Some(*gathered),
                _ => None,
            })
            .expect("came home")
    };
    // No hut: nothing.
    let mut world = World::begin(1, tuning.clone(), rich(&tuning), None, "hunt");
    assert_eq!(came_home(&mut world), Stock::default());
    // Two levels and people enough: two teams' worth, into the stock.
    let hut = upgrade_named(&tuning, Effect::Gather);
    let mut carry = rich(&tuning);
    carry.upgrades[hut] = 2;
    let before = carry.stock;
    let mut world = World::begin(1, tuning.clone(), carry, None, "hunt");
    let got = came_home(&mut world);
    let team = tuning.village.gather;
    assert_eq!(got.wood, team.wood * 2);
    assert_eq!(got.fiber, team.fiber * 2);
    assert_eq!(world.carry.stock.wood, before.wood + team.wood * 2);
    // Two levels and people for one team only.
    let mut carry = rich(&tuning);
    carry.upgrades[hut] = 2;
    carry.population = tuning.village.gatherers;
    let mut world = World::begin(1, tuning.clone(), carry, None, "hunt");
    assert_eq!(came_home(&mut world).wood, team.wood);
}

#[test]
fn the_old_basin_has_the_largest_dinosaurs() {
    let world = basin();
    let t = &world.tuning;
    assert_eq!(world.quarry(), Species::Tyrant);
    let tyrant = world.raptor().expect("a predator at the den");
    assert_eq!(tyrant.species, Species::Tyrant);
    assert!(tyrant.pos.distance(pt(t.valley.den)) < yd(1.0));
    let longnecks = world
        .dinos
        .iter()
        .filter(|d| d.species == Species::Longneck)
        .count();
    assert_eq!(longnecks, 2);
    let (ty, raptor, long) = (&t.species.tyrant, &t.species.raptor, &t.species.longneck);
    for big in [ty, long] {
        for small in [raptor, &t.species.hornface, &t.species.clubtail] {
            assert!(big.length > small.length && big.health > small.health);
        }
    }
    // The tyrant catches a walk and not a sprint, and turns slower than the
    // raptor: a sharp turn gets away from it.
    assert!(ty.chase > t.player.walk && ty.chase < t.player.sprint);
    assert!(ty.turn < raptor.turn);
}

#[test]
fn the_rockslide_takes_a_crew_of_four() {
    let world = basin();
    let (i, slide) = common::trap(&world, "rockslide");
    assert_eq!(slide.crew, 4);
    let rim = world
        .tuning
        .squads
        .spots
        .iter()
        .find(|s| s.name == "North rim")
        .unwrap();
    let range = yd(world.tuning.squads.trap_range);
    assert_eq!(dino::traps::for_squad(&world, pt(rim.at), range, 3), None);
    assert_eq!(
        dino::traps::for_squad(&world, pt(rim.at), range, 4),
        Some(i)
    );
}

#[test]
fn the_longneck_stamps_where_it_stands() {
    let mut world = basin();
    world.dinos.retain(|d| d.species == Species::Longneck);
    world.dinos.truncate(1);
    let i = 0;
    let at = world.dinos[i].pos;
    let row = world.row(Species::Longneck).clone();
    world.player.pos = at + vec2(yd(row.react - 1.0), 0.0);
    let id = world.dinos[i].id;
    let mut telegraph = None;
    let mut hit = None;
    for _ in 0..60 * 6 {
        for e in common::step(&mut world, Input::NONE) {
            match e {
                Event::DinoState {
                    dino,
                    state: State::Telegraph,
                } if dino == id && telegraph.is_none() => telegraph = Some(world.tick),
                Event::PlayerHurt { .. } if hit.is_none() => hit = Some(world.tick),
                _ => {}
            }
        }
        if hit.is_some() {
            break;
        }
    }
    assert!(telegraph.expect("it reared") < hit.expect("the stamp hit"));
    assert!(world.dinos[i].pos.distance(at) < yd(4.0));
}

#[test]
fn the_basin_is_won_with_the_tyrant() {
    let mut world = basin();
    let i = world
        .dinos
        .iter()
        .position(|d| d.species == Species::Tyrant)
        .unwrap();
    let row = world.row(Species::Tyrant).clone();
    let from = pt([10.0, 10.0]);
    let mut events = Vec::new();
    dinos::hurt(
        &mut world.dinos[i],
        &row,
        10_000,
        from,
        &mut world.noises,
        &mut events,
    );
    for _ in 0..60 * 30 {
        events.extend(common::step(&mut world, Input::NONE));
        if world.phase == Phase::Over {
            break;
        }
    }
    assert_eq!(world.phase, Phase::Over);
    let last = world.tuning.regions.len() - 1;
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::ObjectiveDone { region } if *region as usize == last))
    );
    assert!(world.carry.done(last));
}

#[test]
fn a_save_keeps_six_squads() {
    let tuning = Tuning::default();
    let mut world = World::begin(1, tuning.clone(), rich(&tuning), None, "village");
    let camp = upgrade_named(&tuning, Effect::Squads);
    for _ in 0..3 {
        assert!(village::upgrade(&mut world, camp, &mut Vec::new()));
    }
    let save = world.save().expect("a save");
    let loaded = World::load(2, tuning, &save).expect("loads");
    assert_eq!(loaded.plan.fielded, 6);
    assert_eq!(loaded.carry.crews, world.carry.crews);
}

#[test]
fn six_squads_hunt_the_basin_and_every_step_checks() {
    let tuning = Tuning::default();
    let last = tuning.regions.len() - 1;
    let mut carry = rich(&tuning);
    carry.upgrades[upgrade_named(&tuning, Effect::Squads)] = 3;
    carry.upgrades[upgrade_named(&tuning, Effect::Members)] = 2;
    for n in 0..=last {
        carry.region_mut(n).found = true;
    }
    for n in 0..last {
        carry.region_mut(n).done = true;
    }
    carry.region = last;
    let mut world = World::begin(9, tuning.clone(), carry, None, "village");
    village::fill(&mut world.carry, &tuning);
    world.start_hunt(&mut Vec::new());
    assert_eq!(world.squads.len(), 6);
    // The player walks toward the den and blows the horn on the way.
    let den = pt(world.tuning.valley.den);
    for k in 0..60 * 40 {
        if world.phase != Phase::Hunt {
            break;
        }
        let mut input = common::toward(&world, den);
        input.shift = k % 300 == 0;
        common::step(&mut world, input);
    }
    assert!(world.tick >= 60 * 10, "it ran");
}

/// With six squads the tabs are narrow: each name shows whole, and either
/// every tab has its number or none does.
#[test]
fn six_squads_tabs_show_every_name_whole() {
    let tuning = Tuning::default();
    let mut carry = Carry::new(&tuning);
    let camp = upgrade_named(&tuning, Effect::Squads);
    carry.upgrades[camp] = 3;
    carry.population = 12;
    let mut world = World::begin(1, tuning.clone(), carry, None, "village");
    village::fill(&mut world.carry, &tuning);
    world.phase = Phase::Plan;
    let mut d = DrawList::new();
    world.draw(&mut d);
    let texts: Vec<String> = d
        .tagged("plan_tab")
        .filter_map(|c| match &c.op {
            Op::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(texts.len(), world.plan.tabs());
    let mut names: Vec<String> = world
        .squads
        .iter()
        .map(|s| s.leader.clone())
        .chain(world.tuning.squads.roster.iter().map(|r| r.leader.clone()))
        .collect();
    names.truncate(world.plan.fielded);
    names.extend(["Craft".to_string(), "Home".to_string()]);
    let numbered = texts[0].starts_with('1');
    for (n, (text, name)) in texts.iter().zip(&names).enumerate() {
        let want = if numbered {
            format!("{} {name}", n + 1)
        } else {
            name.clone()
        };
        assert_eq!(text, &want);
    }
}

#[test]
fn the_plan_map_says_what_its_marks_are() {
    let tuning = Tuning::default();
    let carry = Carry::new(&tuning);
    let mut world = World::begin(1, tuning, carry, None, "village");
    world.phase = Phase::Plan;
    let words = |world: &World| -> Vec<String> {
        let mut d = DrawList::new();
        world.draw(&mut d);
        d.tagged("plan_legend")
            .filter_map(|c| match &c.op {
                Op::Text { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect()
    };
    let leader = world.tuning.squads.roster[0].leader.clone();
    assert_eq!(
        words(&world),
        vec![
            "trap".to_string(),
            format!("where {leader}'s squad stands"),
            "another place to stand".into(),
        ]
    );
    // Every line stays on the screen and clear of the keys under it.
    let mut d = DrawList::new();
    world.draw(&mut d);
    for c in d.tagged("plan_legend") {
        if let Op::Text { pos, text, .. } = &c.op {
            assert!(pos.x + text.len() as f32 * 8.0 <= 640.0, "{text} runs off");
            assert!(pos.y + 8.0 < 252.0, "{text} reaches the keys");
        }
    }
}
