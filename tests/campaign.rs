//! A whole game played headless: a new game, with its lessons, through every
//! region, by a plain bot that hunts each region's quarry with spears, nets
//! and the horn, picks up what lies near, makes spears and buys upgrades at
//! home, and walks the trail on once a region is done. It looks for what
//! would stop a player: a hunt that never ends, a gate or trail the hunter
//! cannot reach, a village left with no spears and nothing to make them
//! from. The ignored `campaign` prints the numbers for several seeds (kept in
//! docs/plan.md); `a_new_game_plays_through_its_first_regions` runs one seed
//! as a check.

use dino::dinos::{State, Target};
use dino::intro;
use dino::village::StationKind;
use dino::{Carry, Event, Phase, Tuning, World, yd};
use engine::prelude::*;

mod common;

/// Steps a hunt may take before the bot gives it up and walks home.
const HUNT_LIMIT: u32 = 60 * 240;
/// Steps the walk home, or to the trail on, may take before it is stuck.
const WALK_LIMIT: u32 = 60 * 90;

/// How well the bot dodges. The plain bot sees every lunge at once and always
/// steps aside; a person sees it a moment late and now and then not at all.
#[derive(Debug, Clone, Copy, Default)]
pub struct Skill {
    /// Steps into a telegraph before the bot starts to dodge.
    pub react: u32,
    /// Of every hundred telegraphs, how many the bot misses.
    pub miss: u32,
}

/// What the bot has seen of each telegraph so far: per dinosaur, steps
/// since its telegraph began and how many it has made.
#[derive(Default)]
struct Reflex {
    skill: Skill,
    /// Differs per hunt, so a hunt played again is not missed the same way.
    salt: u32,
    seen: std::collections::BTreeMap<u32, (u32, u32)>,
}

impl Reflex {
    /// Does the bot dodge `dino`'s telegraph this step?
    fn dodges(&mut self, dino: &dino::dinos::Dino) -> bool {
        let e = self.seen.entry(dino.id).or_insert((0, 0));
        if e.0 == 0 {
            e.1 += 1;
        }
        e.0 += 1;
        let roll = (dino.id.wrapping_mul(2_654_435_761)
            ^ e.1.wrapping_mul(40_503)
            ^ self.salt.wrapping_mul(97_531))
        .wrapping_mul(2_246_822_519)
            >> 7;
        let roll = roll % 100;
        e.0 > self.skill.react && roll >= self.skill.miss
    }

    /// Forgets the telegraphs that have ended.
    fn settle(&mut self, world: &World) {
        for d in &world.dinos {
            if d.state != State::Telegraph
                && let Some(e) = self.seen.get_mut(&d.id)
            {
                e.0 = 0;
            }
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct Tally {
    /// Per region: hunts, wins, losses, hunts given up.
    pub hunts: Vec<[u32; 4]>,
    /// Regions whose objective was done, in order.
    pub done: Vec<usize>,
    /// What went wrong that a player would be stuck on.
    pub stuck: Vec<String>,
    pub fallen: u32,
    pub steps: u64,
}

/// Steers toward `to` along a path round the rock: a breadth-first search
/// over a grid a yard square of where a body a little wider than the
/// hunter's can stand, planned again every half second or when the goal
/// moves.
struct Steer {
    open: Vec<bool>,
    cols: i32,
    rows: i32,
    path: Vec<Vec2>,
    planned_for: Option<Vec2>,
    age: u32,
}

impl Steer {
    fn new(world: &World) -> Self {
        let v = &world.tuning.valley;
        let (cols, rows) = (v.width as i32, v.height as i32);
        let mut open = Vec::with_capacity((cols * rows) as usize);
        for y in 0..rows {
            for x in 0..cols {
                let p = vec2(yd(x as f32 + 0.5), yd(y as f32 + 0.5));
                open.push(!dino::valley::blocked(v, p, yd(1.3)));
            }
        }
        Steer {
            open,
            cols,
            rows,
            path: Vec::new(),
            planned_for: None,
            age: 0,
        }
    }

    fn cell(&self, p: Vec2) -> (i32, i32) {
        (
            ((p.x / yd(1.0)) as i32).clamp(0, self.cols - 1),
            ((p.y / yd(1.0)) as i32).clamp(0, self.rows - 1),
        )
    }

    fn plan(&mut self, from: Vec2, to: Vec2) {
        let (cols, rows) = (self.cols, self.rows);
        let idx = |(x, y): (i32, i32)| (y * cols + x) as usize;
        let start = self.cell(from);
        let goal = self.cell(to);
        let mut came = vec![u32::MAX; (cols * rows) as usize];
        let mut queue = std::collections::VecDeque::new();
        came[idx(start)] = idx(start) as u32;
        queue.push_back(start);
        let mut found = false;
        while let Some(c) = queue.pop_front() {
            if c == goal {
                found = true;
                break;
            }
            for (dx, dy) in [
                (1, 0),
                (-1, 0),
                (0, 1),
                (0, -1),
                (1, 1),
                (1, -1),
                (-1, 1),
                (-1, -1),
            ] {
                let n = (c.0 + dx, c.1 + dy);
                if n.0 < 0 || n.1 < 0 || n.0 >= cols || n.1 >= rows {
                    continue;
                }
                // The goal's own cell counts open: a dinosaur may stand by rock.
                if came[idx(n)] != u32::MAX || (!self.open[idx(n)] && n != goal) {
                    continue;
                }
                came[idx(n)] = idx(c) as u32;
                queue.push_back(n);
            }
        }
        self.path.clear();
        if found {
            let mut at = idx(goal);
            while at != idx(start) {
                let (x, y) = ((at as i32) % cols, (at as i32) / cols);
                self.path.push(vec2(yd(x as f32 + 0.5), yd(y as f32 + 0.5)));
                at = came[at] as usize;
            }
            self.path.reverse();
        }
        self.planned_for = Some(to);
        self.age = 0;
    }

    fn toward(&mut self, world: &World, to: Vec2) -> Input {
        let me = world.player.pos;
        self.age += 1;
        if self.age > 30 || self.planned_for.is_none_or(|p| p.distance(to) > yd(4.0)) {
            self.plan(me, to);
        }
        // The farthest of the next few cells, or the goal itself.
        while self.path.len() > 1 && self.path[0].distance(me) < yd(1.2) {
            self.path.remove(0);
        }
        let next = self.path.get(2).or(self.path.last()).copied().unwrap_or(to);
        common::toward(world, next)
    }
}

fn press(world: &mut World, input: Input) -> Vec<Event> {
    common::step(world, Input::NONE);
    common::step(world, input)
}

/// One hunt, from its first step until it is over or the hunter is back in
/// the village; the events of every step.
fn hunt(world: &mut World, tally: &mut Tally, horn: bool, skill: Skill) -> Vec<Event> {
    let mut steer = Steer::new(world);
    let mut reflex = Reflex {
        skill,
        salt: world.carry.hunts,
        ..Reflex::default()
    };
    let mut all = Vec::new();
    let start_region = world.carry.region;
    let mut n = 0u32;
    let mut giving_up = false;
    let mut goal_was: Option<Vec2> = None;
    loop {
        n += 1;
        tally.steps += 1;
        match world.phase {
            Phase::Hunt => {}
            Phase::Won | Phase::Rout => {
                all.extend(common::step(world, Input::NONE));
                continue;
            }
            Phase::Over => return all,
            Phase::Village | Phase::Plan => return all,
        }
        if world.carry.region != start_region {
            // Walked the trail on: a new region's hunt has begun.
            return all;
        }
        if n > HUNT_LIMIT && !giving_up {
            giving_up = true;
        }
        if n > HUNT_LIMIT + WALK_LIMIT {
            tally.stuck.push(format!(
                "region {}: the hunter could not walk home ({:?})",
                world.carry.region,
                world.player.pos / yd(1.0)
            ));
            return all;
        }
        let input = if giving_up {
            let home = world.tuning.valley.home();
            steer.toward(world, home)
        } else {
            reflex.settle(world);
            fight(world, &mut steer, &mut goal_was, n, horn, &mut reflex)
        };
        if std::env::var("TRACE").is_ok() && n.is_multiple_of(120) {
            let q = world.quarry();
            let t = world
                .dinos
                .iter()
                .filter(|d| d.species == q)
                .map(|d| (d.pos / yd(1.0), d.state, d.health))
                .collect::<Vec<_>>();
            eprintln!(
                "r{} {n} me {:?} hp {} spears {} nets {} quarry {t:?}",
                world.carry.region,
                world.player.pos / yd(1.0),
                world.player.health,
                world.player.spears,
                world.player.nets
            );
        }
        let ev = common::step(world, input);
        if std::env::var("HURTS").is_ok() {
            for e in &ev {
                if let Event::PlayerHurt { harm, health } = e {
                    let me = world.player.pos;
                    let near = world
                        .dinos
                        .iter()
                        .filter(|d| d.alive())
                        .min_by(|a, b| a.pos.distance(me).total_cmp(&b.pos.distance(me)))
                        .map(|d| (d.species, d.state, d.pos.distance(me) / yd(1.0)));
                    eprintln!(
                        "r{} {n} hurt {harm} -> {health} nearest {near:?}",
                        world.carry.region
                    );
                }
            }
        }
        if std::env::var("WOUNDS").is_ok() {
            for e in &ev {
                match e {
                    Event::DinoHurt { dino, harm, health } => {
                        let d = world.dinos.iter().find(|d| d.id == *dino).unwrap();
                        if d.species == world.quarry() {
                            eprintln!(
                                "r{} {n} hurt {harm} -> {health} state {:?}",
                                world.carry.region, d.state
                            );
                        }
                    }
                    Event::TrapSprung { .. } | Event::HuntWon | Event::HuntLost => {
                        eprintln!("r{} {n} {e:?}", world.carry.region)
                    }
                    _ => {}
                }
            }
        }
        all.extend(ev);
    }
}

/// The input for one step of a hunt.
fn fight(
    world: &World,
    steer: &mut Steer,
    goal_was: &mut Option<Vec2>,
    n: u32,
    horn: bool,
    reflex: &mut Reflex,
) -> Input {
    let me = world.player.pos;
    let onward = dino::regions::onward(world);
    let quarry = world.quarry();
    let target = world
        .dinos
        .iter()
        .filter(|d| d.alive() && d.species == quarry)
        .min_by(|a, b| a.pos.distance(me).total_cmp(&b.pos.distance(me)))
        .cloned();
    let mut input;
    let mut aim_at = None;
    if let Some(on) = onward {
        // The region is done: on along the trail.
        *goal_was = Some(on);
        input = steer.toward(world, on);
        input.a = world.player.stamina > 40.0;
    } else if let Some(t) = &target {
        let d = me.distance(t.pos);
        let pickup = world
            .pickups
            .iter()
            .filter(|p| p.pos.distance(me) < yd(12.0))
            .min_by(|a, b| a.pos.distance(me).total_cmp(&b.pos.distance(me)));
        let chased = world.dinos.iter().any(|x| {
            x.alive() && x.target == Some(Target::Player) && x.pos.distance(me) < yd(20.0)
        });
        let goal = match pickup {
            Some(p) if !chased && d > yd(15.0) => p.pos,
            _ => t.pos,
        };
        *goal_was = Some(goal);
        input = steer.toward(world, goal);
        input.a = d > yd(18.0) && world.player.stamina > 50.0;
        aim_at = Some(t.pos);
        let stunned = t.state == State::Stunned;
        if d < yd(3.5) {
            input = Input::NONE;
            input.mouse_left = n.is_multiple_of(2);
            if world.player.nets > 0 && !stunned && d < yd(2.5) {
                input.digit_1 = n.is_multiple_of(7);
            }
        } else if d < yd(11.0) && world.player.spears > 1 && world.player.throw_wait == 0 {
            input.mouse_right = n.is_multiple_of(2);
        }
        // The horn when the quarry is on a ready trap's ground.
        input.shift =
            horn && world.tuning.traps.iter().enumerate().any(|(i, trap)| {
                dino::rect_of(trap.zone).contains(t.pos)
                    && world
                        .traps
                        .get(i)
                        .is_some_and(|s| s.stage == dino::traps::Stage::Ready)
            }) && n.is_multiple_of(3);
    } else {
        input = Input::NONE;
    }
    // Out of the way of a lunge or a charge coming at the hunter.
    if let Some(x) = world.dinos.iter().find(|x| {
        x.alive()
            && x.target == Some(Target::Player)
            && x.state == State::Telegraph
            && x.pos.distance(me) < yd(12.0)
    }) && reflex.dodges(x)
    {
        // A swing all round has no line to step off: out of its ring at a run.
        // A lunge or a charge: a dodge off its line.
        let swing = world.row(x.species).lunge_speed <= 0.0;
        let side = if swing {
            (me - x.pos).normalized()
        } else {
            x.lunge.perpendicular()
        };
        input.a = swing;
        input.b = !swing;
        input.up = side.y < 0.0;
        input.down = side.y > 0.0;
        input.left = side.x < 0.0;
        input.right = side.x > 0.0;
    }
    if let Some(at) = aim_at {
        input.pointer = common::pointer_at(world, at);
    }
    input
}

/// Home in the village: make spears and nets while there is the stock, then
/// buy what upgrades it can keeping six spears' worth back.
fn at_home(world: &mut World) {
    let mut events = Vec::new();
    let c = &world.carry;
    if intro::station_open(c, StationKind::Bench).is_ok() {
        while world.carry.stock.spears < 10 && dino::stock::craft(world, 0, &mut events) {}
        if world.carry.stock.nets < 2 {
            dino::stock::craft(world, 1, &mut events);
            dino::stock::craft(world, 2, &mut events);
        }
    }
    if intro::station_open(&world.carry, StationKind::Longhouse).is_ok()
        && world.carry.stock.spears >= 6
    {
        let ups = world.tuning.village.upgrades.len();
        // The Camp and the gatherers first: squads and materials.
        let mut order: Vec<usize> = (0..ups)
            .filter(|&i| {
                let name = &world.tuning.village.upgrades[i].name;
                name == "Camp" || name.starts_with("Gatherers")
            })
            .collect();
        let rest: Vec<usize> = (0..ups).filter(|i| !order.contains(i)).collect();
        order.extend(rest);
        for i in order {
            dino::village::upgrade(world, i, &mut events);
        }
    }
    world.carry.loadout.spears = dino::village::carry_spears(&world.carry, &world.tuning);
    world.carry.loadout.nets = world.carry.stock.nets.min(world.tuning.stock.carry_nets);
}

/// A new game, played by the bot until every region is done or `hunts` are
/// played. Without `horn` it never calls the squads, and hunts with spears
/// and nets alone, as a player who has not found the horn would.
pub fn play(seed: u64, hunts: u32, horn: bool) -> (World, Tally) {
    play_as(seed, hunts, horn, Skill::default())
}

/// [`play`], dodging with `skill`.
pub fn play_as(seed: u64, hunts: u32, horn: bool, skill: Skill) -> (World, Tally) {
    let tuning = Tuning::default();
    let carry = Carry::new_game(&tuning);
    let mut world = World::begin(seed, tuning, carry, None, "village");
    let regions = world.tuning.regions.len();
    let mut tally = Tally {
        hunts: vec![[0; 4]; regions],
        ..Tally::default()
    };
    for _ in 0..hunts {
        at_home(&mut world);
        if world.carry.stock.spears == 0 && world.carry.loadout.spears == 0 {
            let s = &world.carry.stock;
            if s.wood == 0 || s.stone == 0 {
                tally.stuck.push(format!(
                    "no spears and nothing to make one from after {} hunts",
                    world.carry.hunts
                ));
            }
        }
        common::set_out(&mut world);
        loop {
            let region = world.carry.region;
            let before = world.carry.regions.get(region).is_some_and(|c| c.done);
            let events = hunt(&mut world, &mut tally, horn, skill);
            let row = &mut tally.hunts[region];
            row[0] += 1;
            if events.iter().any(|e| matches!(e, Event::HuntWon)) {
                row[1] += 1;
            } else if events.iter().any(|e| matches!(e, Event::HuntLost)) {
                row[2] += 1;
            } else if world.carry.region == region {
                row[3] += 1;
            }
            let after = world.carry.regions.get(region).is_some_and(|c| c.done);
            if after && !before {
                tally.done.push(region);
            }
            if world.carry.region != region && world.phase == Phase::Hunt {
                // On into the next region's hunt.
                continue;
            }
            break;
        }
        if world.phase == Phase::Over {
            press(
                &mut world,
                Input {
                    start: true,
                    ..Input::NONE
                },
            );
        }
        if world.phase != Phase::Village {
            tally
                .stuck
                .push(format!("not home after a hunt: {:?}", world.phase));
            break;
        }
        // Let the village settle (lessons, saves) a moment.
        common::hold(&mut world, Input::NONE, 5);
        if tally.done.len() == regions {
            break;
        }
    }
    tally.fallen = world.carry.fallen;
    (world, tally)
}

#[test]
fn a_new_game_plays_through_its_first_regions() {
    let (world, tally) = play(1, 16, true);
    assert!(tally.stuck.is_empty(), "{:?}", tally.stuck);
    assert!(
        tally.done.first() == Some(&0),
        "the ravine is done: {tally:?} won {}",
        world.carry.won
    );
}

/// The numbers for several seeds. Ignored by `cargo test`; run with
/// `cargo test --release --test campaign -- --ignored --nocapture`.
#[test]
#[ignore]
fn campaign() {
    for (horn, seed) in [true, false]
        .into_iter()
        .flat_map(|h| (1..=6).map(move |s| (h, s)))
    {
        let (world, tally) = play(seed, 60, horn);
        println!(
            "{} seed {seed}: done {:?}, per region [hunts, won, lost, gave up] {:?}, fallen {}, \
             at home {}, stock {}, {:.0} minutes, stuck {:?}",
            if horn { "horn" } else { "no horn" },
            tally.done,
            tally.hunts,
            tally.fallen,
            world.carry.population,
            world.carry.stock.text(),
            tally.steps as f64 / 3600.0,
            tally.stuck
        );
    }
}

/// The numbers again for a bot that dodges like a person: a moment late and
/// sometimes not at all. `cargo test --release --test campaign -- --ignored
/// --nocapture person`.
#[test]
#[ignore]
fn campaign_as_a_person() {
    let only: Option<u64> = std::env::var("SEED").ok().and_then(|s| s.parse().ok());
    for (react, miss) in [(12, 15), (18, 30)] {
        let skill = Skill { react, miss };
        for seed in (1..=6).filter(|s| only.is_none_or(|o| o == *s)) {
            let (world, tally) = play_as(seed, 60, true, skill);
            println!(
                "react {react} miss {miss}% seed {seed}: done {:?}, per region [hunts, won, lost, gave up] {:?}, \
                 fallen {}, at home {}, {:.0} minutes, stuck {:?}",
                tally.done,
                tally.hunts,
                tally.fallen,
                world.carry.population,
                tally.steps as f64 / 3600.0,
                tally.stuck
            );
        }
    }
}
