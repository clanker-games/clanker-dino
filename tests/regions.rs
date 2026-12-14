//! M5's world: regions, each its own valley with a hardier raptor; an
//! objective in each, the trail on that opens when it is done, and the hunt
//! board setting out only for the regions reached (design, M5).

use dino::dinos::{self, Species};
use dino::regions;
use dino::traps;
use dino::valley;
use dino::{Carry, Event, Phase, Tuning, World, pt, rect_of, yd};
use engine::prelude::*;

mod common;

fn raptor_index(world: &World) -> usize {
    world
        .dinos
        .iter()
        .position(|d| world.row(d.species).predator)
        .expect("a raptor")
}

/// Hurts the raptor by `harm`, as spears would.
fn hurt_raptor(world: &mut World, harm: u32) {
    let i = raptor_index(world);
    let row = world.row(world.dinos[i].species).clone();
    let from = world.dinos[i].pos;
    let mut events = Vec::new();
    dinos::hurt(
        &mut world.dinos[i],
        &row,
        harm,
        from,
        &mut world.noises,
        &mut events,
    );
}

/// Steps until the hunt is over, and every event.
fn to_the_end(world: &mut World) -> Vec<Event> {
    let mut all = Vec::new();
    for _ in 0..60 * 30 {
        all.extend(common::step(world, Input::NONE));
        if world.phase == Phase::Over {
            return all;
        }
    }
    panic!("the hunt did not end");
}

/// The hunt in region `r`, the first region's objective done and `r` reached.
fn hunt_in(r: usize) -> World {
    let tuning = Tuning::default();
    let mut carry = Carry::new(&tuning);
    for n in 0..=r {
        carry.region_mut(n).found = true;
    }
    for n in 0..r {
        carry.region_mut(n).done = true;
    }
    carry.region = r;
    World::begin(3, tuning, carry, None, "hunt")
}

/// Walks the player onto the open trail on, and the events on the way.
fn walk_on(world: &mut World) -> Vec<Event> {
    let at = regions::onward(world).expect("the trail on is open");
    world.player.pos = at + vec2(-yd(8.0), yd(8.0));
    let start = world.carry.region;
    let mut all = Vec::new();
    for _ in 0..60 * 10 {
        let input = common::toward(world, at);
        all.extend(common::step(world, input));
        if world.carry.region != start {
            return all;
        }
    }
    panic!("never reached the trail on");
}

#[test]
fn every_region_has_ground_a_hunt_can_use() {
    let base = Tuning::default();
    assert!(base.regions.len() >= 3, "at least three regions");
    let first = base.squads.spots.len();
    for r in 0..base.regions.len() {
        let mut t = base.clone();
        t.enter(r);
        let name = &base.regions[r].name;
        let v = &t.valley;
        assert_eq!(
            t.squads.spots.len(),
            first,
            "{name}: the plans name spots by place"
        );
        let open = |at: [f32; 2], what: &str| {
            let p = pt(at);
            assert!(v.bounds().contains(p), "{name}: {what} outside the valley");
            assert!(
                !valley::blocked(v, p, yd(1.0)),
                "{name}: {what} in the rock"
            );
        };
        open(v.start, "the start");
        open(v.home, "the trail home");
        open(v.den, "the den");
        open(v.pasture, "the pasture");
        for spot in &t.squads.spots {
            open(spot.at, &spot.name);
        }
        for patch in &t.stock.patches {
            let area = rect_of(patch.area);
            assert!(
                v.bounds().contains(area.center()),
                "{name}: a patch outside"
            );
        }
        if r + 1 < base.regions.len() {
            open(v.onward.expect("a trail on"), "the trail on");
        }
        for trap in &t.traps {
            open(trap.at, &trap.name);
            if trap.crew == 0 {
                // A pit needs no one to spring it; it only needs ground.
                let zone = rect_of(trap.zone);
                assert!(
                    v.bounds().contains_rect(zone) && !v.rocks().any(|r| r.overlaps(zone)),
                    "{name}: the {} is not on open ground",
                    trap.name
                );
                continue;
            }
            let reach = t
                .squads
                .spots
                .iter()
                .any(|s| pt(s.at).distance(pt(trap.at)) <= yd(t.squads.trap_range));
            assert!(reach, "{name}: no spot can spring the {}", trap.name);
            let zone = rect_of(trap.zone);
            let under = v.floors().any(|f| f.overlaps(zone)) || v.on_floor(zone.center());
            assert!(under, "{name}: the {} falls on no corridor", trap.name);
        }
    }
}

#[test]
fn entering_a_region_and_coming_back_restores_the_first() {
    let base = Tuning::default();
    let mut t = base.clone();
    t.enter(1);
    assert_ne!(t.valley, base.valley);
    assert_ne!(t.traps, base.traps);
    assert_eq!(t.hunt.herd, 5);
    t.enter(0);
    assert_eq!(t.valley, base.valley);
    assert_eq!(t.traps, base.traps);
    assert_eq!(t.squads.spots, base.squads.spots);
    assert_eq!(t.stock.patches, base.stock.patches);
    assert_eq!(t.hunt.herd, base.hunt.herd);
}

#[test]
fn each_region_hunts_on_its_own_ground_with_a_hardier_raptor() {
    let base = Tuning::default();
    for r in 0..base.regions.len() {
        let row = base.species.of(base.hunter(r)).health as f32;
        let mut world = hunt_in(r);
        let mut t = base.clone();
        t.enter(r);
        assert_eq!(world.tuning.valley, t.valley);
        let herd = world
            .dinos
            .iter()
            .filter(|d| d.species == Species::Duckbill)
            .count() as u32;
        assert_eq!(herd, t.hunt.herd);
        let raptor = &world.dinos[raptor_index(&world)];
        let want = (row * base.regions[r].hardy).round() as u32;
        assert_eq!(raptor.max_health, want, "region {r}");
        assert_eq!(raptor.health, want);
        // A while of the hunt with nobody pressing anything: the per-step
        // check holds on this ground.
        common::hold(&mut world, Input::NONE, 60 * 20);
        assert_eq!(world.phase, Phase::Hunt, "region {r}: the hunt goes on");
        assert!(world.tick >= 60 * 20, "region {r}: it ran");
    }
}

#[test]
fn the_trail_on_opens_when_the_raptor_dies() {
    let tuning = Tuning::default();
    let carry = Carry::new(&tuning);
    let mut world = World::begin(1, tuning, carry, None, "hunt");
    assert_eq!(regions::onward(&world), None, "closed before the objective");
    hurt_raptor(&mut world, 10_000);
    let events = to_the_end(&mut world);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::ObjectiveDone { region: 0 }))
    );
    assert!(world.carry.done(0));
    assert!(regions::onward(&world).is_some(), "open once it is done");
    // A second win there is no second objective.
    let mut events = Vec::new();
    world.go_home(&mut events);
    world.start_hunt(&mut events);
    hurt_raptor(&mut world, 10_000);
    let events = to_the_end(&mut world);
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::ObjectiveDone { .. }))
    );
}

#[test]
fn walking_the_trail_on_reaches_the_next_region_and_the_board_can_set_out_for_it() {
    let mut world = hunt_in(0);
    world.carry.region_mut(0).done = true;
    let won = world.carry.won;
    let events = walk_on(&mut world);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::RegionReached {
            region: 1,
            first: true
        }
    )));
    assert_eq!(world.phase, Phase::Hunt, "the next hunt begins on foot");
    assert_eq!(world.carry.region, 1);
    assert_eq!(world.carry.won, won, "moving on is not a win");
    let mut t = Tuning::default();
    t.enter(1);
    assert_eq!(world.tuning.valley, t.valley);
    assert!(world.carry.found(1));
    assert!(!world.carry.found(2), "the third is not reached yet");
    // Home, and the hunt board offers the first two and not the third.
    let mut events = Vec::new();
    world.go_home(&mut events);
    assert_eq!(regions::found(&world), vec![0, 1]);
    regions::pick(&mut world, 1);
    assert_eq!(world.carry.region, 0);
    assert_eq!(world.tuning.valley, Tuning::default().valley);
    regions::pick(&mut world, 1);
    assert_eq!(world.carry.region, 1);
    assert_eq!(world.tuning.valley, t.valley);
    common::set_out(&mut world);
    assert_eq!(world.carry.region, 1);
    assert_eq!(world.tuning.valley, t.valley, "fast travel to the flats");
}

#[test]
fn the_trail_on_is_shut_in_the_last_region() {
    let last = Tuning::default().regions.len() - 1;
    let mut world = hunt_in(last);
    world.carry.region_mut(last).done = true;
    assert_eq!(regions::onward(&world), None);
}

#[test]
fn a_fresh_village_sets_out_only_for_the_first_region() {
    let mut world = common::world("village");
    assert_eq!(regions::found(&world), vec![0]);
    regions::pick(&mut world, 1);
    assert_eq!(world.carry.region, 0);
    world.carry.region_mut(2).found = true;
    regions::pick(&mut world, 1);
    assert_eq!(world.carry.region, 2);
    regions::pick(&mut world, 1);
    assert_eq!(world.carry.region, 0);
}

#[test]
fn each_regions_raptor_keeps_its_own_wounds() {
    let mut world = hunt_in(0);
    world.carry.region_mut(0).done = true;
    hurt_raptor(&mut world, 2);
    let events = walk_on(&mut world);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::RegionReached { region: 1, .. }))
    );
    let first = world.carry.regions[0].clone();
    assert_eq!(first.raptor_health, Some(4));
    assert_eq!(first.raptor_scars, 1);
    let raptor = &world.dinos[raptor_index(&world)];
    assert_eq!(
        raptor.health, raptor.max_health,
        "the flats' raptor is fresh"
    );
    assert_eq!(world.carry.here().raptor_scars, 0);
}

#[test]
fn a_save_keeps_the_region_and_loads_its_ground() {
    let mut world = hunt_in(1);
    let mut events = Vec::new();
    world.go_home(&mut events);
    let save = world.save().expect("a save");
    let loaded = World::load(7, Tuning::default(), &save).expect("loads");
    assert_eq!(loaded.carry, world.carry);
    assert_eq!(loaded.carry.region, 1);
    let mut t = Tuning::default();
    t.enter(1);
    assert_eq!(loaded.tuning.valley, t.valley);
    assert_eq!(loaded.phase, Phase::Village);
}

#[test]
fn the_squads_reach_their_traps_from_their_spots_in_each_region() {
    let base = Tuning::default();
    for r in 0..base.regions.len() {
        let world = hunt_in(r);
        // As big as a squad gets: the Old basin's rockslide takes four.
        let reached = world.tuning.squads.spots.iter().any(|s| {
            traps::for_squad(&world, pt(s.at), yd(world.tuning.squads.trap_range), 6).is_some()
        });
        assert!(reached, "region {r}");
    }
}
