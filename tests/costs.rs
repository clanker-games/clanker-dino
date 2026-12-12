//! M3's hunts that cost: the village's stock, materials picked up in the
//! valley, crafting on the plan screen, spears that break, the net trap, bait,
//! and what comes home from a hunt won or lost (design, M3).

use dino::dinos::{self, State};
use dino::squads::{Rule, Then, When};
use dino::stock::Item;
use dino::{Carry, Event, Phase, Tuning, World, yd};
use engine::prelude::*;

mod common;

/// The hunt from a village with `carry`.
fn hunt_from(tuning: Tuning, carry: Carry) -> World {
    World::begin(1, tuning, carry, None, "hunt")
}

fn raptor_index(world: &World) -> usize {
    world
        .dinos
        .iter()
        .position(|d| world.row(d.species).predator)
        .expect("a raptor")
}

/// Kills the raptor where it stands, as the last spear would.
fn kill_raptor(world: &mut World) {
    let i = raptor_index(world);
    let row = world.row(world.dinos[i].species).clone();
    let from = world.dinos[i].pos;
    let mut events = Vec::new();
    dinos::hurt(
        &mut world.dinos[i],
        &row,
        10_000,
        from,
        &mut world.noises,
        &mut events,
    );
    assert!(!world.dinos[i].alive());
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

#[test]
fn the_hunt_takes_its_spears_and_nets_from_the_stock() {
    let tuning = Tuning::default();
    let mut carry = Carry::new(&tuning);
    carry.stock.nets = 2;
    let world = hunt_from(tuning.clone(), carry);
    let t = &tuning.stock;
    assert_eq!(world.player.spears, t.carry_spears);
    assert_eq!(world.carry.stock.spears, t.start.spears - t.carry_spears);
    assert_eq!(world.player.nets, t.carry_nets);
    assert_eq!(world.carry.stock.nets, 2 - t.carry_nets);
}

#[test]
fn an_empty_stock_sends_the_hunter_out_with_no_spears() {
    let tuning = Tuning::default();
    let world = hunt_from(tuning, Carry::default());
    assert_eq!(world.player.spears, 0);
    assert_eq!(world.player.nets, 0);
}

#[test]
fn materials_lie_in_the_valley_and_are_picked_up_into_the_pouch() {
    let mut world = common::world("hunt");
    assert!(!world.pickups.is_empty(), "the patches scattered nothing");
    for item in [Item::Wood, Item::Stone, Item::Fiber] {
        assert!(
            world.pickups.iter().any(|p| p.item == item),
            "no {} lies in the valley",
            item.name()
        );
    }
    let before = world.pickups.len();
    let first = world.pickups[0];
    world.player.pos = first.pos;
    let events = common::step(&mut world, Input::NONE);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Gathered { item } if *item == first.item))
    );
    assert!(world.pickups.len() < before);
    assert!(world.pouch.get(first.item) >= 1);
}

#[test]
fn the_craft_tab_makes_a_spear_then_rope_then_a_net() {
    let tuning = Tuning::default();
    let mut carry = Carry::new(&tuning);
    carry.stock.wood = 2;
    carry.stock.fiber = 4;
    let mut world = World::begin(1, tuning.clone(), carry, None, "plan");
    let craft_tab = world.plan.squads.len() + 1;
    common::step(
        &mut world,
        Input {
            digit_4: craft_tab == 4,
            ..Input::NONE
        },
    );
    assert!(world.plan.on_craft(), "digit 4 did not open the craft tab");
    let row_of = |item: Item| {
        1 + tuning
            .stock
            .recipes
            .iter()
            .position(|r| r.make == item)
            .expect("a recipe")
    };
    let spears = world.carry.stock.spears;
    let mut crafted = Vec::new();
    for item in [Item::Spear, Item::Rope, Item::Rope, Item::Net] {
        world.plan.row = row_of(item);
        common::step(&mut world, Input::NONE);
        let events = common::step(
            &mut world,
            Input {
                a: true,
                ..Input::NONE
            },
        );
        crafted.extend(events.into_iter().filter_map(|e| match e {
            Event::Crafted { item } => Some(item),
            _ => None,
        }));
    }
    assert_eq!(
        crafted,
        vec![Item::Spear, Item::Rope, Item::Rope, Item::Net]
    );
    let s = &world.carry.stock;
    assert_eq!(s.spears, spears + 1);
    assert_eq!(s.nets, 1);
    assert_eq!(s.rope, 0);
    assert_eq!(s.wood, 0);
    assert_eq!(s.fiber, 0);
    // With nothing left, a spear cannot be made.
    world.plan.row = row_of(Item::Spear);
    common::step(&mut world, Input::NONE);
    let events = common::step(
        &mut world,
        Input {
            a: true,
            ..Input::NONE
        },
    );
    assert!(!events.iter().any(|e| matches!(e, Event::Crafted { .. })));
}

#[test]
fn a_laid_net_holds_the_raptor_and_it_tears_free() {
    let tuning = Tuning::default();
    let mut carry = Carry::new(&tuning);
    carry.stock.nets = 1;
    let mut world = hunt_from(tuning.clone(), carry);
    assert_eq!(world.player.nets, 1);
    let events = common::step(
        &mut world,
        Input {
            digit_1: true,
            ..Input::NONE
        },
    );
    assert!(events.iter().any(|e| matches!(e, Event::NetLaid)));
    assert_eq!(world.player.nets, 0);
    let at = world.nets[0].pos;
    let i = raptor_index(&world);
    world.dinos[i].pos = at;
    let events = common::step(&mut world, Input::NONE);
    let id = world.dinos[i].id;
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::NetCaught { dino } if *dino == id))
    );
    assert_eq!(world.dinos[i].state, State::Stunned);
    let held = (tuning.nets.hold * 60.0) as u32;
    common::hold(&mut world, Input::NONE, held - 10);
    assert_eq!(world.dinos[i].state, State::Stunned, "let go early");
    let events = common::hold(&mut world, Input::NONE, 30);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::NetTorn { dino } if *dino == id))
    );
    assert!(world.nets.is_empty());
}

/// Oru's squad with one rule, horn: lay bait, and a meat in the stock; the
/// horn blown once the squad is at the Lip. The bait's place.
fn baited() -> (World, Vec2) {
    let mut tuning = Tuning::default();
    tuning.squads.roster.truncate(1);
    let mut carry = Carry::new(&tuning);
    carry.stock.meat = 1;
    let mut plan = dino::plan::Plan::new(&tuning);
    plan.squads[0].rules = vec![Rule {
        when: When::Horn,
        then: Then::Bait,
    }];
    let mut world = World::begin(1, tuning, carry, Some(plan), "hunt");
    assert_eq!(world.squads[0].meat, 1, "the squad took no meat");
    assert_eq!(world.carry.stock.meat, 0);
    common::hold(&mut world, Input::NONE, 60 * 8);
    let events = common::step(
        &mut world,
        Input {
            shift: true,
            ..Input::NONE
        },
    );
    assert!(events.iter().any(|e| matches!(e, Event::BaitLaid { .. })));
    let bait = world.baits[0].pos;
    // The raptor grazes within smell of the bait, the hunter far away.
    let i = raptor_index(&world);
    world.dinos[i].pos = bait + vec2(yd(30.0), 0.0);
    world.dinos[i].state = State::Graze;
    world.player.pos = bait + vec2(-yd(60.0), -yd(20.0));
    (world, bait)
}

#[test]
fn bait_laid_by_the_squad_draws_the_raptor_under_the_boulders() {
    let (mut world, _) = baited();
    let (_, boulders) = common::trap(&world, "boulders");
    let zone = dino::rect_of(boulders.zone);
    let i = raptor_index(&world);
    let mut under = false;
    for _ in 0..60 * 30 {
        common::step(&mut world, Input::NONE);
        if zone.contains(world.dinos[i].pos) {
            under = true;
            break;
        }
    }
    assert!(under, "the raptor never came under the boulders");
}

#[test]
fn bait_with_no_one_about_is_eaten() {
    let (mut world, bait) = baited();
    world.squads.clear();
    world.count_spears();
    let i = raptor_index(&world);
    let mut closest = f32::MAX;
    let mut ate = false;
    for _ in 0..60 * 40 {
        let events = common::step(&mut world, Input::NONE);
        closest = closest.min(world.dinos[i].pos.distance(bait));
        if events.iter().any(|e| matches!(e, Event::BaitEaten)) {
            ate = true;
            break;
        }
    }
    assert!(closest <= yd(3.0), "came no nearer than {closest} px");
    assert!(ate, "the bait was never eaten");
    assert!(world.baits.is_empty());
}

#[test]
fn a_won_hunt_brings_home_the_pouch_the_field_spears_and_the_meat() {
    let mut world = common::world("hunt");
    let stock = world.carry.stock;
    world.pouch.wood = 3;
    world.pouch.fiber = 1;
    let carried = world.player.spears;
    kill_raptor(&mut world);
    let events = to_the_end(&mut world);
    assert!(events.iter().any(|e| matches!(e, Event::HuntWon)));
    let home = world.carry.stock;
    assert_eq!(home.wood, stock.wood + 3);
    assert_eq!(home.fiber, stock.fiber + 1);
    assert_eq!(home.spears, stock.spears + carried);
    let meat = world.tuning.species.raptor.meat;
    assert_eq!(home.meat, stock.meat + meat);
}

#[test]
fn a_lost_hunt_drops_the_pouch_but_keeps_the_spears_in_hand() {
    let mut world = common::world("hunt");
    let stock = world.carry.stock;
    world.pouch.wood = 3;
    let carried = world.player.spears;
    world.player.health = 0;
    world.player.down = true;
    let events = to_the_end(&mut world);
    assert!(events.iter().any(|e| matches!(e, Event::HuntLost)));
    let home = world.carry.stock;
    assert_eq!(home.wood, stock.wood);
    assert_eq!(home.spears, stock.spears + carried);
}

#[test]
fn every_spear_that_hits_breaks_when_the_tuning_says_so() {
    let mut tuning = Tuning::default();
    tuning.player.spear_break = 1.0;
    let carry = Carry::new(&tuning);
    let mut world = World::begin(1, tuning, carry, None, "duel");
    world.player.spears = 3;
    world.count_spears();
    let i = raptor_index(&world);
    let mut broke = 0;
    for _ in 0..60 * 20 {
        let at = world.dinos[i].pos;
        let input = Input {
            mouse_right: world.tick.is_multiple_of(30),
            pointer: common::pointer_at(&world, at),
            ..Input::NONE
        };
        let events = common::step(&mut world, input);
        broke += events
            .iter()
            .filter(|e| matches!(e, Event::SpearBroke))
            .count();
        if broke > 0 || world.player.spears == 0 {
            break;
        }
    }
    assert!(broke > 0, "no thrown spear broke");
    assert_eq!(world.spears_broken as usize, broke);
}

#[test]
fn a_save_after_crafting_loads_the_village_and_the_plan() {
    let tuning = Tuning::default();
    let mut carry = Carry::new(&tuning);
    carry.stock.wood = 5;
    carry.won = 2;
    let mut world = World::begin(7, tuning.clone(), carry, None, "plan");
    world.plan.squads[1].spot = 0;
    let save = world.save().expect("a save");
    let loaded = World::load(7, tuning, &save).expect("loads");
    assert_eq!(loaded.carry, world.carry);
    assert_eq!(loaded.plan.squads, world.plan.squads);
    assert_eq!(loaded.phase, Phase::Village);
}
