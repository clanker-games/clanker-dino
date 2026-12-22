//! The easy start (M8, M9, src/intro.rs): a new game opens with a walk and a
//! click, and each opening hunt won brings one more command or system. What is
//! not open cannot be pressed and is not shown, a loss plays the same hunt
//! again a little easier, and a newcomer who does only what the screen says
//! gets through all of them. `0` in the village and an older save open
//! everything.

use dino::dinos::{Species, State, Target};
use dino::intro::{self, BAR, HUNT, LESSONS, Tool};
use dino::squads::{Then, When};
use dino::village::StationKind;
use dino::{Carry, Event, Phase, Tuning, World, pt, rect_of, yd};
use engine::prelude::*;

mod common;

const ENTER: Input = Input {
    start: true,
    ..Input::NONE
};
const RIGHT: Input = Input {
    right: true,
    ..Input::NONE
};

fn new_game(seed: u64) -> World {
    World::new(seed, Tuning::default())
}

/// A new game on rung `n`, from 1, as `--set intro.start_at` starts it.
fn on_rung(seed: u64, n: u32) -> World {
    let mut tuning = Tuning::default();
    tuning.intro.start_at = n;
    World::new(seed, tuning)
}

fn press(world: &mut World, input: Input) -> Vec<Event> {
    common::step(world, Input::NONE);
    common::step(world, input)
}

/// Walks onto the mat of the station of `kind`.
fn walk_to(world: &mut World, kind: StationKind) {
    let mat = intro::mat_of(world, kind).expect("a station").center();
    // By the fire, clear of the huts, from the gate's side to the far one.
    let fire = pt([76.0, 52.0]);
    let mut by_fire = world.player.pos.x > yd(80.0) && mat.x < yd(80.0);
    for _ in 0..60 * 40 {
        if by_fire {
            by_fire = world.player.pos.distance(fire) > 6.0;
            let input = common::toward(world, fire);
            common::step(world, input);
            continue;
        }
        if world.player.pos.distance(mat) < 4.0 {
            return;
        }
        let input = common::toward(world, mat);
        common::step(world, input);
    }
    panic!("never reached the {kind:?}");
}

/// The step a lesson shows now, by name.
fn shown(world: &World, lessons: &[Lesson<World>]) -> Option<&'static str> {
    world.carry.lessons.now(lessons).map(|now| now.step.name)
}

fn village_shown(world: &World) -> Option<&'static str> {
    shown(world, intro::VILLAGE)
}

/// Every text on the screen now.
fn words(world: &World) -> Vec<String> {
    let mut d = DrawList::new();
    world.draw(&mut d);
    d.commands()
        .iter()
        .filter_map(|c| match &c.op {
            Op::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn says(world: &World, what: &str) -> bool {
    words(world).iter().any(|w| w.contains(what))
}

/// Which rung opens `tool`, from 1.
fn opens_at(tuning: &Tuning, tool: Tool) -> u32 {
    1 + tuning
        .intro
        .hunts
        .iter()
        .position(|h| h.opens.contains(&tool))
        .unwrap_or_else(|| panic!("no hunt opens {tool:?}")) as u32
}

/// Ends the hunt as lost and walks home.
fn lose_and_go_home(world: &mut World) {
    world.player.health = 0;
    world.player.down = true;
    for _ in 0..60 * 30 {
        common::step(world, Input::NONE);
        if world.phase == Phase::Over {
            break;
        }
    }
    press(world, ENTER);
    assert_eq!(world.phase, Phase::Village);
}

/// Kills the quarry where it stands and walks home, through the results.
fn win_and_go_home(world: &mut World) {
    let quarry = world.quarry();
    let row = world.row(quarry).clone();
    let i = world
        .dinos
        .iter()
        .position(|d| d.species == quarry)
        .expect("a quarry");
    let (health, at) = (world.dinos[i].health, world.dinos[i].pos);
    dino::dinos::hurt(
        &mut world.dinos[i],
        &row,
        health,
        at,
        &mut world.noises,
        &mut Vec::new(),
    );
    for _ in 0..60 * 10 {
        common::step(world, Input::NONE);
        if world.phase == Phase::Over {
            break;
        }
    }
    press(world, ENTER);
    assert_eq!(world.phase, Phase::Village);
}

#[test]
fn the_ladder_and_its_lessons_are_well_formed() {
    let tuning = Tuning::default();
    tuning.intro.check(&tuning).unwrap();
    engine::lessons::check_lessons(LESSONS).unwrap();
    assert_eq!(intro::VILLAGE.len() + HUNT.len(), LESSONS.len());
    for lesson in LESSONS {
        for step in lesson.steps {
            // With the village's skip after it, as the village shows it.
            let line = vec![step.hint(), Hint::key("0", "skip")];
            if intro::PLAN_STEPS.contains(&step.name) {
                let alone = vec![step.hint()];
                let bar = intro::PLAN_BAR;
                assert!(
                    bar.width_of(&alone) <= bar.max_glyphs,
                    "{} on the plan screen",
                    step.name
                );
            }
            assert!(
                BAR.width_of(&line) <= BAR.max_glyphs,
                "{}: {}",
                step.name,
                BAR.line(&line, Device::Keyboard)
            );
        }
    }
    // The words of each hunt fit where they are written.
    for h in &tuning.intro.hunts {
        assert!(h.news.len() + 5 <= dino::results::WIDTH, "{}", h.news);
        assert!(h.name.len() + h.goal.len() + 2 <= 74, "{}", h.goal);
        assert!(!h.opens.is_empty(), "{} brings nothing", h.name);
    }
    // The table has every word, so nothing stays shut until the end.
    for tool in [
        Tool::Stab,
        Tool::Run,
        Tool::Throw,
        Tool::Dodge,
        Tool::Horn,
        Tool::Nets,
        Tool::Boulders,
        Tool::Log,
        Tool::Pit,
        Tool::Squad,
        Tool::Orders,
        Tool::Rules,
        Tool::Bench,
        Tool::Longhouse,
    ] {
        opens_at(&tuning, tool);
    }
}

#[test]
fn a_new_game_is_a_walk_to_the_gate_and_one_lame_duckbill() {
    let mut world = new_game(1);
    common::hold(&mut world, Input::NONE, 2);
    assert_eq!(world.plan.fielded, 0);
    let line = intro::village_line(&world).expect("a line");
    assert_eq!(
        BAR.line(&line, Device::Keyboard),
        "Walk out of the east gate to hunt  0 skip"
    );
    let gate = rect_of(world.tuning.village.gate).center();
    assert_eq!(intro::village_marker(&world), Some(Marker::Over(gate)));
    // No station is there to be used, or named.
    for kind in [
        StationKind::Board,
        StationKind::Bench,
        StationKind::Longhouse,
    ] {
        walk_to(&mut world, kind);
        press(&mut world, ENTER);
        assert_eq!(world.phase, Phase::Village, "{kind:?} opened");
    }
    for name in ["Hunt board", "Workbench", "Longhouse", "Squads"] {
        assert!(!says(&world, name), "{name} shown: {:?}", words(&world));
    }
    common::set_out(&mut world);
    common::step(&mut world, Input::NONE);
    assert_eq!(world.dinos.len(), 1);
    assert_eq!(world.dinos[0].species, Species::Duckbill);
    assert!(world.squads.is_empty() && world.traps.is_empty() && world.pickups.is_empty());
    for word in ["run", "Spears", "Nets", "Horn", "Pouch"] {
        assert!(!says(&world, word), "{word} shown: {:?}", words(&world));
    }
    assert_eq!(
        dino::plan::hunt_keys(&world),
        ["WASD or arrows: walk", "Click: stab"]
    );
}

#[test]
fn what_is_not_open_yet_cannot_be_pressed() {
    let tuning = Tuning::default();
    let hunts = tuning.intro.hunts.len() as u32;
    for n in 1..=hunts {
        let mut world = on_rung(1, n);
        common::set_out(&mut world);
        world.player.pos = pt([30.0, 118.0]);
        world.player.spears = world.player.spears.max(2);
        world.player.nets = 1;
        world.count_spears();
        let mut events = Vec::new();
        let all = Input {
            up: true,
            a: true,
            shift: true,
            digit_1: true,
            mouse_left: true,
            mouse_right: true,
            pointer: Some((320, 60)),
            ..Input::NONE
        };
        events.extend(press(&mut world, all));
        let sprinting = world.player.sprinting;
        common::hold(&mut world, Input::NONE, 40);
        events.extend(press(
            &mut world,
            Input {
                b: true,
                ..Input::NONE
            },
        ));
        let did = |f: fn(&Event) -> bool| events.iter().any(f);
        for (tool, happened) in [
            (Tool::Stab, did(|e| matches!(e, Event::Thrust { .. }))),
            (Tool::Run, sprinting),
            (Tool::Throw, did(|e| matches!(e, Event::Throw))),
            (Tool::Dodge, did(|e| matches!(e, Event::PlayerDodged))),
            (Tool::Horn, did(|e| matches!(e, Event::Horn))),
            (Tool::Nets, did(|e| matches!(e, Event::NetLaid))),
        ] {
            assert_eq!(
                happened,
                n >= opens_at(&tuning, tool),
                "hunt {n}: {tool:?} pressed"
            );
        }
    }
}

#[test]
fn each_win_brings_the_next_rung_and_a_loss_brings_the_same_one_easier() {
    let mut world = on_rung(2, 4);
    let name = |w: &World| w.opening().map(|h| h.name.clone());
    let first = name(&world);
    common::set_out(&mut world);
    let health = world.dinos.iter().find(|d| d.species == world.quarry());
    let health = health.expect("a quarry").max_health;
    lose_and_go_home(&mut world);
    assert_eq!(name(&world), first, "the same hunt again");
    assert_eq!(world.carry.stumbles, 1);
    // With no spears left at all, the village lends them.
    world.carry.stock.spears = 0;
    common::set_out(&mut world);
    common::step(&mut world, Input::NONE);
    assert_eq!(shown(&world, HUNT), Some("dodge_find"), "taught again");
    assert_eq!(world.player.spears, world.opening().unwrap().spears);
    let q = world.dinos.iter().find(|d| d.species == world.quarry());
    assert_eq!(q.unwrap().max_health, health - world.tuning.intro.mercy);
    // However often it is lost, never under half.
    world.carry.stumbles = 50;
    let hunt = world.opening().unwrap().clone();
    let full = world.row(hunt.quarry).health;
    assert_eq!(
        intro::quarry_health(&world, &hunt, full),
        health.div_ceil(2)
    );
    win_and_go_home(&mut world);
    assert_eq!(world.carry.stage, Some(4));
    assert_eq!(world.carry.stumbles, 0);
    assert!(!world.carry.done(0), "the young raptor is no objective");
    assert_eq!(world.plan.fielded, 1, "Oru's squad has come");
    assert_eq!(world.carry.crews[0].members, 2);
    common::step(&mut world, Input::NONE);
    assert_eq!(village_shown(&world), Some("first_board"));
    common::set_out(&mut world);
    win_and_go_home(&mut world);
    assert!(world.carry.done(0), "the raptor is the ravine's objective");
    assert!(dino::regions::onward(&world).is_none());
}

#[test]
fn the_results_of_an_opening_hunt_say_what_comes_next_and_no_more() {
    let mut world = new_game(3);
    common::set_out(&mut world);
    let quarry = world.dinos[0].id;
    let row = world.row(Species::Duckbill).clone();
    let at = world.dinos[0].pos;
    assert_eq!(world.dinos[0].id, quarry);
    dino::dinos::hurt(
        &mut world.dinos[0],
        &row,
        9,
        at,
        &mut world.noises,
        &mut Vec::new(),
    );
    while world.phase != Phase::Over {
        common::step(&mut world, Input::NONE);
    }
    let lines = dino::results::lines(world.results.as_ref().unwrap());
    assert!(lines.contains(&"Next hunt: The quick duckbill".to_string()));
    assert!(lines.contains(&"New: hold Space to run".to_string()));
    assert!(!lines.iter().any(|l| l.contains("squad")), "{lines:?}");
    assert!(!lines.iter().any(|l| l.starts_with("Home")), "{lines:?}");
}

#[test]
fn the_hunt_board_opens_with_nothing_to_change_then_takes_orders() {
    // Oru's: what they do, in words, and only the way back to press.
    let mut world = on_rung(1, 5);
    walk_to(&mut world, StationKind::Board);
    press(&mut world, ENTER);
    assert_eq!(world.phase, Phase::Plan);
    assert_eq!((world.plan.tabs(), world.plan.rows()), (1, 2));
    assert!(intro::plan_note(&world).is_some());
    for w in ["Stand at", "1 When", "net", "another place"] {
        assert!(!says(&world, w), "{w} shown: {:?}", words(&world));
    }
    // A click on the map moves nobody.
    let lip = dino::plan::on_map(world.tuning.squads.spots[1].at);
    press(
        &mut world,
        Input {
            mouse_left: true,
            pointer: Some((lip.x as i32, lip.y as i32)),
            ..Input::NONE
        },
    );
    assert_eq!(world.plan.squads[0].spot, 0);
    press(&mut world, ENTER);
    assert_eq!(world.phase, Phase::Village);

    // Bram's come with no order, and the lesson ends once they have one.
    let mut world = on_rung(1, 7);
    common::step(&mut world, Input::NONE);
    assert_eq!(world.plan.fielded, 3);
    assert_eq!(world.plan.squads[2].rules[0], intro::NO_ORDER);
    assert_eq!(village_shown(&world), Some("give_order"));
    walk_to(&mut world, StationKind::Board);
    press(&mut world, ENTER);
    assert!(intro::plan_line(&world).is_some(), "the board shows it");
    press(
        &mut world,
        Input {
            digit_3: true,
            ..Input::NONE
        },
    );
    assert_eq!(world.plan.rows(), 5, "the place, one rule, and the way out");
    // Every press of right steps through a short list.
    let mut seen = Vec::new();
    world.plan.row = 2;
    for _ in 0..4 {
        press(&mut world, RIGHT);
        seen.push(world.plan.squads[2].rules[0].when);
    }
    assert_eq!(
        seen,
        [When::Horn, When::Near(15), When::Wounded(50), When::Never]
    );
    for _ in 0..3 {
        press(&mut world, RIGHT);
    }
    world.plan.row = 3;
    press(&mut world, RIGHT);
    press(&mut world, RIGHT);
    assert_eq!(world.plan.squads[2].rules[0].then, Then::Fight);
    assert!(intro::plan_line(&world).is_none(), "ordered");

    // Later, every rule.
    let mut world = on_rung(1, 12);
    common::step(&mut world, Input::NONE);
    assert_eq!(village_shown(&world), Some("rules_board"));
    walk_to(&mut world, StationKind::Board);
    press(&mut world, ENTER);
    assert_eq!(world.plan.rows(), 2 + 3 * 2 + 1);
}

#[test]
fn the_workbench_the_nets_and_the_longhouse_open_a_part_at_a_time() {
    let mut world = on_rung(1, 8);
    common::step(&mut world, Input::NONE);
    assert_eq!(village_shown(&world), Some("first_bench"));
    walk_to(&mut world, StationKind::Bench);
    press(&mut world, ENTER);
    assert!(world.plan.on_craft());
    assert_eq!(world.plan.crafts, 1, "spears alone");
    common::step(&mut world, Input::NONE);
    assert_eq!(village_shown(&world), Some("first_craft"));
    let spears = world.carry.stock.spears;
    world.plan.row = 1;
    press(
        &mut world,
        Input {
            a: true,
            ..Input::NONE
        },
    );
    assert_eq!(world.carry.stock.spears, spears + 1);
    common::step(&mut world, Input::NONE);
    assert_eq!(village_shown(&world), None);
    press(&mut world, ENTER);
    walk_to(&mut world, StationKind::Longhouse);
    press(&mut world, ENTER);
    assert_eq!(world.phase, Phase::Village, "the longhouse waits");
    common::set_out(&mut world);
    assert!(!world.pickups.is_empty(), "materials to gather");

    let world = on_rung(1, 9);
    assert_eq!(world.plan.crafts, 3, "rope and nets");
    assert_eq!(world.carry.region, 1, "on Fern flats");
    let mut world = on_rung(1, 11);
    walk_to(&mut world, StationKind::Longhouse);
    press(&mut world, ENTER);
    assert!(world.plan.on_village());
    assert_eq!((world.plan.ups, world.plan.gear), (3, 2));
    for w in ["Set out to", "Hunt for", "Camp", "Objectives"] {
        assert!(!says(&world, w), "{w} shown");
    }
}

#[test]
fn past_the_last_rung_the_world_is_open() {
    let tuning = Tuning::default();
    let last = tuning.intro.hunts.len() as u32;
    let mut world = on_rung(5, last);
    common::set_out(&mut world);
    win_and_go_home(&mut world);
    assert_eq!(world.rung, None);
    assert!(world.carry.intro);
    assert_eq!(world.plan.fielded, tuning.squads.fielded);
    assert_eq!(world.plan.gear, 4);
    assert_eq!(world.plan.ups, tuning.village.upgrades.len());
    // On the flats, whose objective is done: the trail on is open and taught.
    assert_eq!(world.carry.region, 1);
    assert!(world.carry.done(0) && world.carry.done(1));
    common::step(&mut world, Input::NONE);
    assert_eq!(village_shown(&world), Some("set_out"));
    assert_eq!(world.tuning.traps.len(), 3, "every trap of the flats");
    common::set_out(&mut world);
    common::step(&mut world, Input::NONE);
    assert_eq!(shown(&world, HUNT), Some("trail_walk"));
    world.player.pos = dino::regions::onward(&world).expect("a trail on");
    common::step(&mut world, Input::NONE);
    assert_eq!(world.carry.region, 2, "Ash ridge");
    common::step(&mut world, Input::NONE);
    assert_eq!(shown(&world, HUNT), None);
}

#[test]
fn the_horn_cue_shows_only_while_the_raptor_comes_up_on_the_rocks() {
    let mut world = on_rung(1, 5);
    common::set_out(&mut world);
    let zone = intro::boulders(&world).unwrap();
    // The lesson at the horn: the player in the ravine, the raptor behind.
    world.player.pos = pt([172.0, 66.0]);
    let id = world.raptor().unwrap().id;
    let d = world.dinos.iter_mut().find(|d| d.id == id).unwrap();
    d.state = State::Chase;
    d.target = Some(Target::Player);
    d.pos = vec2(zone.x - yd(30.0), zone.center().y);
    common::step(&mut world, Input::NONE);
    assert_eq!(shown(&world, HUNT), Some("hunt_horn"));
    assert_eq!(intro::cue(&world), None, "too far back");
    let d = world.dinos.iter_mut().find(|d| d.id == id).unwrap();
    d.pos = vec2(zone.x - yd(3.0), zone.center().y);
    assert_eq!(intro::cue(&world), Some("SHIFT: HORN NOW!"));
    let d = world.dinos.iter_mut().find(|d| d.id == id).unwrap();
    d.pos = vec2(zone.right(), zone.center().y);
    assert_eq!(intro::cue(&world), None, "too late");
}

#[test]
fn zero_in_the_village_skips_the_ladder_and_opens_everything() {
    for n in [1, 5, 9] {
        let mut world = on_rung(1, n);
        common::step(&mut world, Input::NONE);
        let events = press(
            &mut world,
            Input {
                digit_0: true,
                ..Input::NONE
            },
        );
        assert!(events.iter().any(|e| matches!(e, Event::LessonsSkipped)));
        assert!(!world.carry.intro);
        let roster = Tuning::default().squads.roster;
        assert_eq!(world.plan.squads[2].rules[0], roster[2].plan.rules[0]);
        assert_eq!(world.plan.fielded, world.tuning.squads.fielded);
        assert_eq!(world.plan.tabs(), world.tuning.squads.fielded + 2);
        assert!(intro::village_line(&world).is_none());
        for s in &world.tuning.village.stations {
            assert!(intro::station_open(&world, s.kind));
        }
        common::set_out(&mut world);
        assert_eq!(world.squads.len(), world.tuning.squads.fielded);
        assert!(world.traps.len() >= 2 && world.traps.len() == world.tuning.traps.len());
        assert!(intro::hunt_line(&world).is_none());
        assert_eq!(dino::plan::hunt_keys(&world).len(), 7);
    }
}

/// Loads `carry` from the file a game before the ladder wrote: no stage, and
/// that game's own lessons.
fn load_old(carry: Carry) -> World {
    let tuning = Tuning::default();
    let kept = dino::Kept {
        carry,
        plan: dino::plan::Plan::new(&tuning).squads,
    };
    let json = Save::of(&kept).json().to_string();
    let old = json
        .replace("\"stage\":0,", "")
        .replace("\"stage\":null,", "")
        .replace(",\"stumbles\":0", "");
    assert!(!old.contains("stage") && !old.contains("stumbles"), "{old}");
    let file = format!("{{\"save\":1,\"game\":\"{}\",\"data\":{old}}}", World::NAME);
    let save = read_save::<World>(&file).expect("a save file");
    World::load(1, tuning, &save).expect("it loads")
}

#[test]
fn an_older_save_keeps_what_it_had_open() {
    let tuning = Tuning::default();
    let all = tuning.squads.fielded + 2;
    let taken = |name: &str| engine::lessons::Taken {
        lesson: name.to_string(),
        step: 1,
        ..Default::default()
    };
    // From before any lessons: no intro at all.
    let mut world = load_old(Carry::new(&tuning));
    common::step(&mut world, Input::NONE);
    assert_eq!((world.rung, world.plan.tabs()), (None, all));
    assert!(intro::village_line(&world).is_none());
    // From v0.3, with wins and its lessons part done: everything open.
    let mut carry = Carry::new_game(&tuning);
    (carry.hunts, carry.won) = (6, 2);
    carry.region_mut(0).done = true;
    carry.lessons.taken = vec![taken("first_steps"), taken("first_hunt"), taken("log_trap")];
    let mut world = load_old(carry);
    common::step(&mut world, Input::NONE);
    assert_eq!((world.rung, world.plan.tabs()), (None, all));
    assert_eq!(world.carry.region, 0);
    assert_eq!(
        world.plan.squads[2].rules,
        tuning.squads.roster[2].plan.rules
    );
    common::set_out(&mut world);
    assert_eq!(world.squads.len(), 3);
    // From v0.3, still on its first hunt: that hunt, with what it used.
    let mut carry = Carry::new_game(&tuning);
    (carry.hunts, carry.lost) = (2, 2);
    carry.lessons.taken = vec![taken("first_steps"), taken("first_hunt")];
    let mut world = load_old(carry);
    common::step(&mut world, Input::NONE);
    assert_eq!(world.rung, Some(opens_at(&tuning, Tool::Horn) as usize - 1));
    assert_eq!(world.plan.fielded, 1);
}

#[test]
fn a_save_on_the_ladder_loads_on_the_same_rung() {
    let mut world = on_rung(1, 9);
    common::step(&mut world, Input::NONE);
    let save = world.save().expect("a save");
    let back = World::load(2, Tuning::default(), &save).expect("it loads");
    assert_eq!(back.rung, Some(8));
    assert_eq!(back.carry.region, 1);
    assert_eq!(back.plan.crafts, world.plan.crafts);
}

/// A newcomer: knows what the screen has told them and nothing else. They
/// walk where the marker points, do what the lesson's line says, dodge when
/// they see a crouch if they have been told of dodging, a little late and not
/// every time, and once nothing is said hunt with what they were taught.
struct Newcomer {
    /// Their way round the rock.
    steer: Option<common::Steer>,
    /// Steps into a crouch before they press, and how many of a hundred they
    /// miss.
    react: u32,
    miss: u32,
    crouch: u32,
    crouches: u32,
    salt: u32,
}

impl Newcomer {
    fn new(react: u32, miss: u32, salt: u32) -> Self {
        Newcomer {
            steer: None,
            react,
            miss,
            crouch: 0,
            crouches: 0,
            salt,
        }
    }

    /// Whether they dodge the crouch or swing they see now.
    fn sees(&mut self, crouched: bool) -> bool {
        if !crouched {
            self.crouch = 0;
            return false;
        }
        if self.crouch == 0 {
            self.crouches += 1;
        }
        self.crouch += 1;
        let roll = (self.crouches * 7919 + self.salt * 104_729) % 100;
        self.crouch > self.react && roll >= self.miss
    }

    fn input(&mut self, world: &World, n: u32) -> Input {
        let mut steer = self
            .steer
            .take()
            .unwrap_or_else(|| common::Steer::new(world));
        let input = self.moves(world, n, &mut |to| steer.toward(world, to));
        self.steer = Some(steer);
        input
    }

    /// The input for a step, `go` the way to a place.
    fn moves(&mut self, world: &World, n: u32, go: &mut dyn FnMut(Vec2) -> Input) -> Input {
        let me = world.player.pos;
        let quarry = world.quarry();
        let Some(q) = world
            .dinos
            .iter()
            .filter(|d| d.alive() && d.species == quarry)
            .min_by(|a, b| a.pos.distance(me).total_cmp(&b.pos.distance(me)))
        else {
            return Input::NONE;
        };
        let far = q.pos.distance(me);
        let reach = yd(3.0) + world.row(quarry).radius();
        let click = n.is_multiple_of(8);
        let open = |tool| world.open(tool);
        let chased = world
            .dinos
            .iter()
            .filter(|d| d.alive() && d.target == Some(Target::Player))
            .filter(|d| d.roused() && d.state != State::Alert)
            .map(|d| d.pos.distance(me))
            .fold(f32::MAX, f32::min);
        let marked = match world.carry.lessons.marker(HUNT, world) {
            Some(Marker::Over(p)) => Some(p),
            Some(Marker::Around(r)) => Some(r.center()),
            None => None,
        };
        let step = shown(world, HUNT);
        let mut input = match step {
            // Lead it on: to the marker, running if it is close behind.
            Some("hunt_ravine" | "trap_log") if chased < yd(40.0) => {
                let mut i = go(marked.unwrap_or(q.pos));
                i.a = chased < yd(14.0);
                i
            }
            // A hornface follows only what is close: over the pit with it.
            Some("trap_pit") if chased < yd(10.0) => {
                let pit = marked.unwrap_or(q.pos);
                let mut i = common::toward(world, pit + vec2(-yd(1.0), yd(9.0)));
                i.a = chased < yd(9.0);
                i
            }
            Some("hunt_horn") => Input {
                right: true,
                a: true,
                shift: intro::cue(world) == Some("SHIFT: HORN NOW!"),
                ..Input::NONE
            },
            Some("gather_one") => go(marked.unwrap_or(q.pos)),
            Some("throw_near") => go(q.pos),
            Some("net_lay") => Input {
                digit_1: click,
                ..Input::NONE
            },
            Some("net_lead") => {
                // Near enough that it comes, then back past the net.
                let net = world.nets[0].pos;
                let past = net + (net - q.pos).normalized() * yd(7.0);
                go(if chased < yd(40.0) { past } else { q.pos })
            }
            _ => {
                let mut i = go(q.pos);
                i.a = open(Tool::Run) && far > yd(6.0) && world.player.stamina > 55.0;
                // Not after a herd they mean to throw at.
                i.a &= !(open(Tool::Throw) && quarry == Species::Duckbill && far < yd(24.0));
                i
            }
        };
        let hits = q.state == State::Stunned || q.state == State::Recover;
        if far <= reach && step != Some("hunt_horn") {
            input = Input {
                mouse_left: click,
                ..Input::NONE
            };
        } else if open(Tool::Throw)
            && far < yd(15.0)
            && world.player.spears > 1
            && (hits || quarry == Species::Duckbill || n.is_multiple_of(3))
            && !matches!(
                step,
                Some("hunt_ravine" | "hunt_horn" | "net_lay" | "pit_find" | "trap_pit")
            )
        {
            input.mouse_right = click;
        }
        // The horn, once they know it, when the quarry is at the rocks.
        if open(Tool::Horn)
            && !matches!(step, Some("hunt_horn" | "pit_find" | "trap_pit"))
            && let Some(zone) = intro::boulders(world)
        {
            input.shift = zone.contains(q.pos) && click;
        }
        let threat = world.dinos.iter().find(|d| {
            d.alive()
                && d.state == State::Telegraph
                && d.target == Some(Target::Player)
                && d.pos.distance(me) < yd(20.0)
        });
        let dodges = self.sees(threat.is_some()) && open(Tool::Dodge);
        if let (true, Some(d)) = (dodges, threat) {
            let side = d.lunge.perpendicular();
            input = Input {
                b: true,
                up: side.y < 0.0,
                down: side.y > 0.0,
                left: side.x < 0.0,
                right: side.x > 0.0,
                ..Input::NONE
            };
        }
        input.pointer = common::pointer_at(world, q.pos);
        input
    }
}

/// What a newcomer does in the village before a hunt: what its lesson says.
fn at_home(world: &mut World) {
    for _ in 0..6 {
        common::step(world, Input::NONE);
        match village_shown(world) {
            Some("first_board" | "second_board" | "rules_board") => {
                walk_to(world, StationKind::Board);
                press(world, ENTER);
                press(world, ENTER);
            }
            Some("give_order") => {
                walk_to(world, StationKind::Board);
                press(world, ENTER);
                world.plan.tab = world.plan.fielded - 1;
                world.plan.row = 2;
                for _ in 0..3 {
                    press(world, RIGHT);
                }
                world.plan.row = 3;
                for _ in 0..2 {
                    press(world, RIGHT);
                }
                press(world, ENTER);
            }
            Some("first_bench") => {
                walk_to(world, StationKind::Bench);
                press(world, ENTER);
                press(world, ENTER);
            }
            Some("first_craft") => {
                walk_to(world, StationKind::Bench);
                press(world, ENTER);
                world.plan.row = 1;
                press(
                    world,
                    Input {
                        a: true,
                        ..Input::NONE
                    },
                );
                press(world, ENTER);
            }
            Some("first_longhouse") => {
                walk_to(world, StationKind::Longhouse);
                press(world, ENTER);
                press(world, ENTER);
            }
            _ => return,
        }
        assert_eq!(world.phase, Phase::Village);
    }
    panic!(
        "a lesson of the village does not end: {:?}",
        village_shown(world)
    );
}

/// One hunt of a newcomer's, from the gate to its end; whether it was won,
/// and the steps of its lesson they saw.
fn hunt(world: &mut World, who: &mut Newcomer, limit: u32) -> (bool, Vec<&'static str>) {
    hunt_with(world, who, limit, |_| {})
}

fn hunt_with(
    world: &mut World,
    who: &mut Newcomer,
    limit: u32,
    mut look: impl FnMut(&World),
) -> (bool, Vec<&'static str>) {
    let mut seen = Vec::new();
    for n in 0..limit {
        look(world);
        if let Some(name) = shown(world, HUNT)
            && seen.last() != Some(&name)
        {
            seen.push(name);
        }
        let input = who.input(world, n);
        if std::env::var("TRACE").is_ok() && n.is_multiple_of(60) {
            let q = world.quarry();
            eprintln!(
                "{:?} {n} me {:?} hp {} sp {} nets {} {:?} {:?}",
                world.rung.map(|r| r + 1),
                world.player.pos / yd(1.0),
                world.player.health,
                world.player.spears,
                world.player.nets,
                shown(world, HUNT),
                world
                    .dinos
                    .iter()
                    .filter(|d| d.species == q)
                    .map(|d| (d.pos / yd(1.0), d.state, d.health))
                    .collect::<Vec<_>>()
            );
        }
        let events = common::step(world, input);
        if std::env::var("TRACE").is_ok() {
            for e in &events {
                if matches!(
                    e,
                    Event::PlayerDodged
                        | Event::PlayerHurt { .. }
                        | Event::DinoHurt { .. }
                        | Event::Throw
                        | Event::NetCaught { .. }
                        | Event::TrapLanded { .. }
                ) {
                    eprintln!("{:?} {n} {e:?}", world.rung.map(|r| r + 1));
                }
            }
        }
        if events.iter().any(|e| matches!(e, Event::HuntWon)) {
            return (true, seen);
        }
        if world.phase == Phase::Over {
            return (false, seen);
        }
        if world.phase == Phase::Village {
            // Down the trail home: given up, and the same hunt again.
            return (false, seen);
        }
    }
    panic!(
        "hunt {:?} never ended: {:?}, player {:?}, {:?}",
        world.rung,
        shown(world, HUNT),
        world.player.pos / yd(1.0),
        world
            .dinos
            .iter()
            .filter(|d| d.species == world.quarry())
            .map(|d| (d.pos / yd(1.0), d.state, d.health))
            .collect::<Vec<_>>()
    );
}

/// A newcomer's whole ladder: the losses and the seconds of each rung.
fn climb(seed: u64, react: u32, miss: u32) -> Vec<(u32, u32)> {
    let mut world = new_game(seed);
    let rungs = world.tuning.intro.hunts.len();
    let mut out = vec![(0, 0); rungs];
    let mut tries = 0;
    while let Some(n) = world.rung {
        tries += 1;
        assert!(tries < 60, "stuck on hunt {}: {out:?}", n + 1);
        at_home(&mut world);
        common::set_out(&mut world);
        let mut who = Newcomer::new(react, miss, seed as u32 * 31 + tries);
        let (won, _) = hunt(&mut world, &mut who, 60 * 300);
        out[n].1 += world.tick / 60;
        if !won {
            out[n].0 += 1;
        }
        if world.phase == Phase::Over {
            press(&mut world, ENTER);
        }
        assert_eq!(world.phase, Phase::Village);
    }
    out
}

#[test]
fn a_newcomer_climbs_the_whole_ladder_by_doing_what_it_says() {
    for (seed, react, miss) in [(1, 12, 15), (2, 18, 30), (3, 24, 40)] {
        let rungs = climb(seed, react, miss);
        for (n, (lost, seconds)) in rungs.iter().enumerate() {
            assert!(
                *lost <= 4,
                "seed {seed}: hunt {} lost {lost} times: {rungs:?}",
                n + 1
            );
            assert!(*seconds > 0);
        }
        // The first three have nothing in them that bites.
        assert_eq!(rungs[..3].iter().map(|r| r.0).sum::<u32>(), 0);
    }
}

#[test]
fn each_lesson_is_followed_from_its_first_step_to_its_last() {
    for (n, want) in [
        (1, vec!["stab_walk", "stab_hit"]),
        (2, vec!["run_near", "run_hold"]),
        (3, vec!["throw_near", "throw_spear", "throw_again"]),
        (4, vec!["dodge_find", "dodge_press", "dodge_stab"]),
        (
            5,
            vec!["hunt_find", "hunt_ravine", "hunt_horn", "hunt_spear"],
        ),
        (6, vec!["log_find", "trap_log", "log_spear"]),
        (8, vec!["gather_one", "gather_hunt"]),
        (9, vec!["net_near", "net_lay", "net_lead", "net_stab"]),
        (10, vec!["pit_find", "trap_pit", "pit_spear"]),
    ] {
        let mut ok = 0;
        for seed in 1..=6 {
            let mut world = on_rung(seed, n);
            common::set_out(&mut world);
            let (won, seen) = hunt(&mut world, &mut Newcomer::new(12, 0, seed as u32), 60 * 300);
            if won && seen.ends_with(&want) {
                ok += 1;
            } else {
                eprintln!("hunt {n} seed {seed}: won {won}, {seen:?}");
            }
        }
        assert!(ok >= 4, "hunt {n}: {ok} of 6 went as its lesson says");
    }
}

/// The ladder's numbers for several newcomers. Ignored by `cargo test`; run
/// with `cargo test --release --test intro -- --ignored --nocapture numbers`.
#[test]
#[ignore]
fn numbers() {
    let mut all: Vec<Vec<(u32, u32)>> = Vec::new();
    for (react, miss) in [(6, 5), (12, 15), (18, 30), (24, 45)] {
        for seed in 1..=10 {
            let rungs = climb(seed, react, miss);
            println!("react {react} miss {miss}% seed {seed}: {rungs:?}");
            all.push(rungs);
        }
    }
    for n in 0..all[0].len() {
        let lost: Vec<u32> = all.iter().map(|r| r[n].0).collect();
        let time: u32 = all.iter().map(|r| r[n].1).sum();
        println!(
            "hunt {}: lost {} in {} games, at most {} in one, {} s a game",
            n + 1,
            lost.iter().sum::<u32>(),
            all.len(),
            lost.iter().max().unwrap(),
            time / all.len() as u32
        );
    }
}

/// Pictures of what a newcomer sees, written to `out/ramp/`: the village and
/// the start of each opening hunt, the first one's results, the hunt board as
/// it opens up. Ignored by `cargo test`; run with
/// `cargo test --release --test intro -- --ignored shots`.
#[test]
#[ignore]
fn shots() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("out/ramp");
    std::fs::create_dir_all(&dir).expect("out/ramp");
    let shot = |world: &World, name: &str| {
        render(world, Overlay::Off)
            .to_image()
            .write_png(dir.join(format!("{name}.png")), 2)
            .expect("a png");
    };
    let rungs = Tuning::default().intro.hunts.len() as u32;
    for n in 1..=rungs {
        let mut world = on_rung(1, n);
        common::hold(&mut world, Input::NONE, 20);
        shot(&world, &format!("{n:02}_village"));
        for (kind, name) in [
            (StationKind::Board, "board"),
            (StationKind::Bench, "bench"),
            (StationKind::Longhouse, "longhouse"),
        ] {
            if intro::station_open(&world, kind) {
                walk_to(&mut world, kind);
                press(&mut world, ENTER);
                if kind == StationKind::Board {
                    world.plan.tab = world.plan.fielded - 1;
                }
                shot(&world, &format!("{n:02}_{name}"));
                press(&mut world, ENTER);
            }
        }
        common::set_out(&mut world);
        common::hold(&mut world, Input::NONE, 60);
        shot(&world, &format!("{n:02}_hunt"));
        // The card gone, a picture at each new step of the lesson.
        let mut last = None;
        let mut who = Newcomer::new(12, 0, 1);
        let mut k = 0;
        hunt_with(&mut world, &mut who, 60 * 300, |world| {
            let now = shown(world, HUNT);
            if now != last {
                k += 1;
                if let Some(name) = now {
                    shot(world, &format!("{n:02}_step{k}_{name}"));
                }
                last = now;
            }
        });
        common::hold(&mut world, Input::NONE, 2);
        shot(&world, &format!("{n:02}_over"));
    }
}
