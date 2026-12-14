//! M6's dinosaurs: the hornface and the clubtail stand their ground inside
//! their ring and graze again when it is clear; the hornface charges in a
//! line, the clubtail swings all round where it stands, and its armor turns
//! spears unless it is open; the pit takes only something big; the squads
//! count a roused one as danger and a grazing one as nothing; the flats are
//! won with a hornface (design, M6).

use dino::dinos::{self, Dino, Species, State};
use dino::squads::{Rule, Then, When};
use dino::traps::Stage;
use dino::{Carry, Event, Phase, Tuning, World, pt, rect_of, steps, yd};
use engine::prelude::*;

mod common;

/// An empty valley in region `r` with one `species` grazing at the pasture
/// and the player far off.
fn alone(species: Species, r: usize) -> (World, usize) {
    let tuning = Tuning::default();
    let mut carry = Carry::new(&tuning);
    for n in 0..=r {
        carry.region_mut(n).found = true;
    }
    for n in 0..r {
        carry.region_mut(n).done = true;
    }
    carry.region = r;
    let mut world = World::begin(1, tuning, carry, None, "empty");
    let at = world.tuning.valley.pasture();
    let i = add(&mut world, species, at);
    world.player.pos = at + vec2(yd(60.0), 0.0);
    (world, i)
}

fn add(world: &mut World, species: Species, at: Vec2) -> usize {
    let row = world.row(species).clone();
    let id = world.ids.next_id();
    world.dinos.push(Dino::new(id, species, at, 0.0, &row));
    world.dinos.len() - 1
}

fn hurt(world: &mut World, i: usize, harm: u32, from: Vec2) -> Vec<Event> {
    let row = world.row(world.dinos[i].species).clone();
    let mut events = Vec::new();
    dinos::hurt(
        &mut world.dinos[i],
        &row,
        harm,
        from,
        &mut world.noises,
        &mut events,
    );
    events
}

/// The first steps at which the dinosaur crouched and the player was hit;
/// it stops at the hit.
fn telegraph_then_hit(world: &mut World, i: usize, n: u32) -> (Option<u32>, Option<u32>) {
    let id = world.dinos[i].id;
    let (mut telegraph, mut hit) = (None, None);
    for _ in 0..n {
        for e in common::step(world, Input::NONE) {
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
    (telegraph, hit)
}

#[test]
fn the_new_species_have_rows_and_names() {
    let t = Tuning::default();
    for s in Species::ALL {
        assert_eq!(Species::from_name(s.name()), Some(s));
    }
    assert!(t.species.hornface.defends && !t.species.hornface.predator);
    assert!(t.species.clubtail.defends && t.species.clubtail.armor >= 1);
    assert!(t.species.clubtail.lunge_speed <= 0.0, "the clubtail swings");
}

#[test]
fn a_hornface_lets_you_pass_outside_its_ring() {
    let (mut world, i) = alone(Species::Hornface, 1);
    let row = world.row(Species::Hornface).clone();
    let at = world.dinos[i].pos;
    world.player.pos = at + vec2(yd(row.react + 3.0), 0.0);
    common::hold(&mut world, Input::NONE, 60 * 5);
    let d = &world.dinos[i];
    assert!(!d.roused(), "it let the player be: {:?}", d.state);
}

#[test]
fn a_hornface_charges_what_comes_inside_its_ring_then_grazes_again() {
    let (mut world, i) = alone(Species::Hornface, 1);
    let at = world.dinos[i].pos;
    world.player.pos = at + vec2(yd(5.0), 0.0);
    let (telegraph, hit) = telegraph_then_hit(&mut world, i, 60 * 6);
    let telegraph = telegraph.expect("it pawed the ground");
    let hit = hit.expect("its charge hit the player");
    assert!(telegraph < hit, "the charge came after its telegraph");
    // The player walks off; it goes back to grazing.
    world.player.pos = at + vec2(yd(60.0), yd(10.0));
    common::hold(&mut world, Input::NONE, 60 * 12);
    assert_eq!(world.phase, Phase::Hunt);
    assert_eq!(world.dinos[i].state, State::Graze);
}

#[test]
fn a_speared_hornface_turns_on_you_and_does_not_run() {
    let (mut world, i) = alone(Species::Hornface, 1);
    let from = world.player.pos;
    hurt(&mut world, i, 2, from);
    assert_eq!(world.dinos[i].state, State::Chase);
    // A grazer of the herd would have run.
    let at = world.dinos[i].pos + vec2(0.0, yd(20.0));
    let duck = add(&mut world, Species::Duckbill, at);
    hurt(&mut world, duck, 1, from);
    assert_eq!(world.dinos[duck].state, State::Flee);
}

#[test]
fn a_badly_hurt_hornface_runs_after_all() {
    let (mut world, i) = alone(Species::Hornface, 1);
    let from = world.player.pos;
    let max = world.dinos[i].max_health;
    hurt(&mut world, i, max - 1, from);
    assert_eq!(world.dinos[i].state, State::Flee);
}

#[test]
fn the_clubtail_swings_where_it_stands() {
    let (mut world, i) = alone(Species::Clubtail, 2);
    let at = world.dinos[i].pos;
    world.player.pos = at + vec2(yd(3.0), 0.0);
    let (telegraph, hit) = telegraph_then_hit(&mut world, i, 60 * 5);
    assert!(telegraph.expect("it set its feet") < hit.expect("the swing hit"));
    assert!(
        world.dinos[i].pos.distance(at) < yd(3.0),
        "a swing does not travel"
    );
}

#[test]
fn the_clubtails_armor_turns_spears_unless_it_is_open() {
    let (world, i) = alone(Species::Clubtail, 2);
    let row = world.row(Species::Clubtail).clone();
    let mut d = world.dinos[i].clone();
    let t = &world.tuning.player;
    assert_eq!(dinos::spear_harm(&d, &row, t.throw_harm, t.open_bonus), 0);
    d.state = State::Recover;
    assert_eq!(
        dinos::spear_harm(&d, &row, t.throw_harm, t.open_bonus),
        t.throw_harm + t.open_bonus
    );
    d.state = State::Stunned;
    assert_eq!(dinos::spear_harm(&d, &row, t.throw_harm, 0), t.throw_harm);
}

#[test]
fn a_thrown_spear_glances_off_a_grazing_clubtail_and_lands() {
    let (mut world, i) = alone(Species::Clubtail, 2);
    let row = world.row(Species::Clubtail).clone();
    let at = world.dinos[i].pos;
    world.player.pos = at + vec2(yd(row.react + 3.0), 0.0);
    dino::camera::snap(&mut world);
    let input = Input {
        mouse_right: true,
        pointer: common::pointer_at(&world, at),
        ..Input::NONE
    };
    let mut events = common::step(&mut world, input);
    events.extend(common::hold(&mut world, Input::NONE, 60));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::SpearGlanced { .. }))
    );
    assert!(!events.iter().any(|e| matches!(e, Event::SpearStuck { .. })));
    let d = &world.dinos[i];
    assert_eq!(d.health, d.max_health);
    assert_eq!(world.player.spears, world.tuning.player.spears - 1);
    assert_eq!(world.spears_in_hunt(), world.tuning.player.spears);
}

#[test]
fn the_pit_takes_only_something_big() {
    let (mut world, _) = alone(Species::Duckbill, 1);
    world.dinos.clear();
    let (p, pit) = common::trap(&world, "pit");
    let middle = rect_of(pit.zone).center();
    // The player and a duckbill walk over it; it holds.
    world.player.pos = middle;
    let duck = add(&mut world, Species::Duckbill, middle);
    common::hold(&mut world, Input::NONE, 30);
    assert_eq!(world.traps[p].stage, Stage::Ready);
    world.dinos.remove(duck);
    world.player.pos = middle + vec2(yd(40.0), 0.0);
    // A hornface does not.
    let horn = add(&mut world, Species::Hornface, middle);
    let events = common::hold(&mut world, Input::NONE, 5);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::TrapLanded {
            dinos: 1,
            player: false,
            ..
        }
    )));
    assert_eq!(world.traps[p].stage, Stage::Spent);
    let h = &world.dinos[horn];
    assert!(h.health < h.max_health);
    assert_eq!(h.state, State::Stunned);
}

#[test]
fn the_squads_count_a_roused_hornface_as_danger() {
    let (mut world, i) = alone(Species::Hornface, 1);
    assert!(!world.threat(&world.dinos[i]), "grazing, it is no danger");
    assert!(world.predators().is_empty());
    world.dinos[i].state = State::Chase;
    assert!(world.threat(&world.dinos[i]));
    assert_eq!(world.predators().len(), 1);
}

#[test]
fn a_rule_can_name_a_kind_of_dinosaur() {
    let when = When::try_from("hornface".to_string()).unwrap();
    assert_eq!(when, When::Kind(Species::Hornface));
    assert_eq!(String::from(when), "hornface");
    assert_eq!(when.label(), "a hornface near");
    let t = Tuning::default();
    assert!(dino::plan::whens(&t.squads).contains(&When::Kind(Species::Clubtail)));
}

#[test]
fn a_kind_rule_fires_when_that_kind_comes_near_the_squad() {
    let rules = vec![
        Rule {
            when: When::Kind(Species::Duckbill),
            then: Then::Shout,
        },
        Rule {
            when: When::Never,
            then: Then::Hold,
        },
    ];
    let mut world = common::world_with_rules("ravine", rules, 0);
    world.dinos.clear();
    let spot = world.squads[0].members[0].pos;
    world.player.pos = spot + vec2(yd(60.0), 0.0);
    let far = add(&mut world, Species::Duckbill, spot + vec2(0.0, yd(40.0)));
    let events = common::hold(&mut world, Input::NONE, 30);
    assert!(!events.iter().any(|e| matches!(e, Event::RuleFired { .. })));
    world.dinos[far].pos = spot + vec2(0.0, yd(8.0));
    world.dinos[far].goal = world.dinos[far].pos;
    let events = common::hold(&mut world, Input::NONE, 30);
    assert!(events.iter().any(|e| matches!(
        e,
        Event::RuleFired {
            then: Then::Shout,
            ..
        }
    )));
}

#[test]
fn the_flats_are_won_with_a_hornface_and_the_raptor_is_not_enough() {
    let tuning = Tuning::default();
    let mut carry = Carry::new(&tuning);
    for n in 0..=1 {
        carry.region_mut(n).found = true;
    }
    carry.region_mut(0).done = true;
    carry.region = 1;
    let mut world = World::begin(3, tuning, carry, None, "hunt");
    assert_eq!(world.quarry(), Species::Hornface);
    let horns: Vec<usize> = (0..world.dinos.len())
        .filter(|&n| world.dinos[n].species == Species::Hornface)
        .collect();
    assert_eq!(horns.len(), 3, "the flats have their hornfaces");
    // Its raptor dies first: the hunt goes on.
    let raptor = world
        .dinos
        .iter()
        .position(|d| d.species == Species::Raptor)
        .unwrap();
    let far = pt([10.0, 10.0]);
    hurt(&mut world, raptor, 10_000, far);
    common::hold(&mut world, Input::NONE, 60);
    assert_eq!(world.phase, Phase::Hunt);
    hurt(&mut world, horns[0], 10_000, far);
    let mut events = Vec::new();
    for _ in 0..60 * 30 {
        events.extend(common::step(&mut world, Input::NONE));
        if world.phase == Phase::Over {
            break;
        }
    }
    assert_eq!(world.phase, Phase::Over);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::ObjectiveDone { region: 1 }))
    );
}

#[test]
fn a_big_dinosaur_stirs_under_the_spears() {
    // Each wound takes its row's `stir` off a stun or an opening, so a
    // stunned tyrant gets up sooner the more it is speared, and a raptor,
    // which does not stir, lies as long as the net holds it.
    let (mut world, i) = alone(Species::Tyrant, 3);
    let stir = world.row(Species::Tyrant).stir;
    assert!(stir > 0.0, "the tyrant stirs");
    let at = world.dinos[i].pos;
    let mut events = Vec::new();
    dinos::tangle(&mut world.dinos[i], steps(5.0), &mut events);
    let before = world.dinos[i].timer;
    hurt(&mut world, i, 1, at + vec2(yd(3.0), 0.0));
    assert_eq!(world.dinos[i].state, State::Stunned);
    assert_eq!(before - world.dinos[i].timer, steps(stir));

    world.dinos[i].state = State::Recover;
    world.dinos[i].timer = steps(1.6);
    hurt(&mut world, i, 2, at + vec2(yd(3.0), 0.0));
    assert_eq!(world.dinos[i].state, State::Recover);
    assert_eq!(world.dinos[i].timer, steps(1.6) - steps(stir));

    let (mut world, i) = alone(Species::Raptor, 0);
    assert_eq!(world.row(Species::Raptor).stir, 0.0);
    dinos::tangle(&mut world.dinos[i], steps(5.0), &mut events);
    hurt(&mut world, i, 1, at);
    assert_eq!(world.dinos[i].timer, steps(5.0));
}
