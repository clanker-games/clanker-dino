//! The dinosaurs: the species' rows, the one state machine every species runs,
//! their senses, harm and wounds, and drawing (design, "Dinosaurs").
//!
//! A dinosaur knows of things by two channels in M1: distance and noise. Each
//! species has three rings round itself, in yards: inside `aware` it knows of
//! the player or a villager, inside `react` it commits, to flee or to chase by
//! its kind, and inside `attack` its own move is on. A wounded dinosaur's rings
//! are wider by its wariness (`hunt.rs`).
//!
//! The states are one machine for all: grazing (unaware; a predator walks its
//! patrol), alert, flight, the chase, the telegraph, the lunge, the recovery
//! after it, stunned and dead. A lunge is always entered from its telegraph,
//! a crouch with the lunge's line drawn, which the per-step check holds.
//!
//! A predator's attention goes to the player before any villager: it turns to
//! a villager only when one is nearer than `prefer_player` of the player's
//! distance (design, "The player").

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::noise::{NoiseKind, NoiseTuning, Noises, heard};
use crate::valley::{self, ValleyTuning};
use crate::{Event, steps, yd};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Species {
    Duckbill,
    Raptor,
}

impl Species {
    pub fn name(self) -> &'static str {
        match self {
            Species::Duckbill => "duckbill",
            Species::Raptor => "raptor",
        }
    }
}

/// A species' row in `tuning.toml`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpeciesTuning {
    pub predator: bool,
    pub health: u32,
    /// Yards, nose to tail and across.
    pub length: f32,
    pub width: f32,
    pub aware: f32,
    pub react: f32,
    pub attack: f32,
    pub hearing: f32,
    /// Its walking speed, grazing or on patrol.
    #[serde(rename = "move")]
    pub amble: f32,
    pub chase: f32,
    pub flee: f32,
    pub flee_time: f32,
    /// Radians a second it can turn.
    pub turn: f32,
    pub alert_time: f32,
    pub telegraph: f32,
    pub lunge_speed: f32,
    pub lunge_time: f32,
    pub recover: f32,
    pub harm: u32,
    pub give_up: f32,
    pub flee_below: f32,
    /// A predator turns from the player to a villager only when the villager is
    /// nearer than this part of the player's distance.
    pub prefer_player: f32,
    /// Meat its carcass gives.
    pub meat: u32,
    /// Yards it smells bait from; 0 for a dinosaur that does not take it.
    pub smell: f32,
}

impl SpeciesTuning {
    /// The radius of its body, in pixels, for hits.
    pub fn radius(&self) -> f32 {
        yd((self.length + self.width) * 0.25)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpeciesTable {
    pub duckbill: SpeciesTuning,
    pub raptor: SpeciesTuning,
}

impl SpeciesTable {
    pub fn of(&self, species: Species) -> &SpeciesTuning {
        match species {
            Species::Duckbill => &self.duckbill,
            Species::Raptor => &self.raptor,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// Unaware: a herbivore grazes, a predator walks its patrol.
    Graze,
    Alert,
    Flee,
    Chase,
    /// The crouch before the lunge, its line shown.
    Telegraph,
    Lunge,
    /// The moment after a lunge, open to a spear.
    Recover,
    Stunned,
    Dead,
}

/// What a predator is after.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    Player,
    /// A villager, by the member's id.
    Member(u32),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dino {
    pub id: u32,
    pub species: Species,
    pub pos: Vec2,
    /// Radians, the way it faces, between −π and π.
    pub heading: f32,
    pub state: State,
    /// Steps left in a timed state, or steps since it last sensed its target in
    /// the chase.
    pub timer: u32,
    pub health: u32,
    /// Its health at full, which a wound carried between hunts keeps.
    pub max_health: u32,
    /// Its rings are times `1 + wary`.
    pub wary: f32,
    /// The player's spears stuck in it.
    pub spears: u32,
    pub target: Option<Target>,
    /// Where it last knew its target or its threat to be.
    pub focus: Vec2,
    /// The lunge's way, fixed when the telegraph starts.
    pub lunge: Vec2,
    /// It came into its lunge from a telegraph, which the per-step check holds.
    pub telegraphed: bool,
    /// Its lunge has landed, so one lunge hits once.
    pub landed: bool,
    /// Where it is walking to while grazing, and the steps it waits there.
    pub goal: Vec2,
    pub wait: u32,
    /// Where it was a step ago, so a squad can tell it is closing.
    pub last: Vec2,
    /// Meat on its carcass, set when it dies.
    pub meat: u32,
}

impl Dino {
    pub fn new(id: u32, species: Species, pos: Vec2, heading: f32, row: &SpeciesTuning) -> Dino {
        Dino {
            id,
            species,
            pos,
            heading,
            state: State::Graze,
            timer: 0,
            health: row.health,
            max_health: row.health,
            wary: 0.0,
            spears: 0,
            target: None,
            focus: pos,
            lunge: Vec2::from_angle(heading),
            telegraphed: false,
            landed: false,
            goal: pos,
            wait: 0,
            last: pos,
            meat: 0,
        }
    }

    pub fn alive(&self) -> bool {
        self.state != State::Dead
    }

    pub fn facing(&self) -> Vec2 {
        Vec2::from_angle(self.heading)
    }

    /// A ring of its row, in pixels, widened by its wariness.
    pub fn ring(&self, yards: f32) -> f32 {
        yd(yards * (1.0 + self.wary))
    }

    fn begin(&mut self, state: State, timer: u32, events: &mut Vec<Event>) {
        if self.state != state {
            events.push(Event::DinoState {
                dino: self.id,
                state,
            });
        }
        if state == State::Lunge {
            self.telegraphed = self.state == State::Telegraph;
            self.landed = false;
        }
        self.state = state;
        self.timer = timer;
    }

    fn turn_toward(&mut self, way: Vec2, rate: f32) {
        if way.length() < 0.001 {
            return;
        }
        let want = way.angle();
        let diff = wrap(want - self.heading);
        let most = rate * DT;
        self.heading = wrap(self.heading + diff.clamp(-most, most));
    }

    /// Turns toward `way` and walks along its heading at `speed` yards a second.
    fn go(&mut self, way: Vec2, speed: f32, row: &SpeciesTuning, valley: &ValleyTuning) {
        self.turn_toward(way, row.turn);
        let step = self.facing() * yd(speed) * DT;
        self.pos = valley::move_body(valley, self.pos, step, body(row));
    }
}

/// The body's radius for moving against rock: half its width, so the long body
/// can turn in the ravine.
pub fn body(row: &SpeciesTuning) -> f32 {
    yd(row.width * 0.5)
}

/// An angle kept between −π and π.
pub fn wrap(angle: f32) -> f32 {
    let tau = std::f32::consts::TAU;
    let mut a = angle;
    while a > std::f32::consts::PI {
        a -= tau;
    }
    while a < -std::f32::consts::PI {
        a += tau;
    }
    a
}

/// What the dinosaurs can sense of the others this step.
pub struct Ctx<'a> {
    pub player: Option<Vec2>,
    /// The villagers still on the field: their ids and places.
    pub members: &'a [(u32, Vec2)],
    pub noises: &'a Noises,
    pub noise: &'a NoiseTuning,
    pub valley: &'a ValleyTuning,
    pub rng_roll: f32,
    /// Bait lying in the valley.
    pub baits: &'a [Vec2],
}

/// The strongest noise of the player's it hears this step, and where.
fn player_noise(dino: &Dino, row: &SpeciesTuning, ctx: &Ctx) -> Option<(f32, Vec2)> {
    ctx.noises
        .list
        .iter()
        .filter(|n| n.by_player && n.by_dino != Some(dino.id))
        .map(|n| (heard(n, dino.pos, row.hearing), n.pos))
        .fold(None, |best: Option<(f32, Vec2)>, (s, p)| match best {
            Some((b, _)) if b >= s => best,
            _ if s > 0.0 => Some((s, p)),
            _ => best,
        })
}

/// The loudest noise of anything not the player's, and where.
fn other_noise(dino: &Dino, row: &SpeciesTuning, ctx: &Ctx) -> Option<(f32, Vec2, NoiseKind)> {
    ctx.noises
        .list
        .iter()
        .filter(|n| !n.by_player && n.by_dino != Some(dino.id))
        .map(|n| (heard(n, dino.pos, row.hearing), n.pos, n.kind))
        .fold(
            None,
            |best: Option<(f32, Vec2, NoiseKind)>, (s, p, k)| match best {
                Some((b, _, _)) if b >= s => best,
                _ if s > 0.0 => Some((s, p, k)),
                _ => best,
            },
        )
}

/// The predator's pick: the player if it knows of them, unless a villager it
/// can see is much nearer.
fn pick_target(
    dino: &Dino,
    row: &SpeciesTuning,
    ctx: &Ctx,
    knows_player: bool,
) -> Option<(Target, Vec2)> {
    let seen_member = ctx
        .members
        .iter()
        .filter(|(_, p)| p.distance(dino.pos) <= dino.ring(row.aware))
        .min_by(|a, b| {
            a.1.distance(dino.pos)
                .total_cmp(&b.1.distance(dino.pos))
                .then(a.0.cmp(&b.0))
        })
        .copied();
    match (knows_player, ctx.player, seen_member) {
        (true, Some(p), Some((id, m))) => {
            if m.distance(dino.pos) < p.distance(dino.pos) * row.prefer_player {
                Some((Target::Member(id), m))
            } else {
                Some((Target::Player, p))
            }
        }
        (true, Some(p), None) => Some((Target::Player, p)),
        (_, _, Some((id, m))) => Some((Target::Member(id), m)),
        _ => None,
    }
}

/// Where the target is now, if it is still on the field.
fn target_pos(target: Target, ctx: &Ctx) -> Option<Vec2> {
    match target {
        Target::Player => ctx.player,
        Target::Member(id) => ctx.members.iter().find(|(m, _)| *m == id).map(|(_, p)| *p),
    }
}

/// A lunge that reached what it was after this step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strike {
    pub dino: u32,
    pub target: Target,
    pub harm: u32,
    pub from: Vec2,
}

/// One step of one dinosaur. Returns a strike when its lunge lands.
pub fn step(
    dino: &mut Dino,
    row: &SpeciesTuning,
    ctx: &Ctx,
    events: &mut Vec<Event>,
) -> Option<Strike> {
    dino.last = dino.pos;
    if !dino.alive() {
        return None;
    }
    let near_player = ctx
        .player
        .filter(|p| p.distance(dino.pos) <= dino.ring(row.aware));
    let heard_player = player_noise(dino, row, ctx).filter(|(s, _)| *s >= ctx.noise.faint);
    let knows_player = near_player.is_some() || heard_player.is_some();
    let other = other_noise(dino, row, ctx);
    if row.predator {
        predator(dino, row, ctx, knows_player, heard_player, other, events)
    } else {
        herbivore(dino, row, ctx, near_player, heard_player, other, events);
        None
    }
}

fn herbivore(
    dino: &mut Dino,
    row: &SpeciesTuning,
    ctx: &Ctx,
    near_player: Option<Vec2>,
    heard_player: Option<(f32, Vec2)>,
    other: Option<(f32, Vec2, NoiseKind)>,
    events: &mut Vec<Event>,
) {
    // Anything loud, or the player inside `react`, or a predator hunting near:
    // flight.
    let close_player = ctx
        .player
        .filter(|p| p.distance(dino.pos) <= dino.ring(row.react));
    let loud = other
        .filter(|(s, _, k)| {
            *s >= ctx.noise.loud
                || (matches!(k, NoiseKind::Squeal | NoiseKind::Stampede) && *s >= ctx.noise.clear)
        })
        .map(|(_, p, _)| p);
    let clear_player = heard_player
        .filter(|(s, _)| *s >= ctx.noise.clear)
        .map(|(_, p)| p);
    let threat = close_player.or(loud).or(clear_player);
    match dino.state {
        State::Flee => {
            let away = dino.pos - dino.focus;
            dino.go(away, row.flee, row, ctx.valley);
            if let Some(t) = threat {
                dino.focus = t;
                dino.timer = steps(row.flee_time);
            }
            if dino.timer == 0 {
                dino.begin(State::Graze, 0, events);
                dino.goal = dino.pos;
            } else {
                dino.timer -= 1;
            }
            return;
        }
        State::Stunned => {
            if dino.timer == 0 {
                dino.begin(State::Flee, steps(row.flee_time), events);
            } else {
                dino.timer -= 1;
            }
            return;
        }
        _ => {}
    }
    if let Some(t) = threat {
        dino.focus = t;
        dino.begin(State::Flee, steps(row.flee_time), events);
        return;
    }
    let notice = near_player.or(heard_player.map(|(_, p)| p));
    match dino.state {
        State::Alert => {
            if let Some(p) = notice {
                dino.focus = p;
            }
            let focus = dino.focus;
            dino.turn_toward(focus - dino.pos, row.turn);
            if dino.timer == 0 {
                if notice.is_some() {
                    dino.timer = steps(row.alert_time);
                } else {
                    dino.begin(State::Graze, 0, events);
                }
            } else {
                dino.timer -= 1;
            }
        }
        _ => {
            if let Some(p) = notice {
                dino.focus = p;
                dino.begin(State::Alert, steps(row.alert_time), events);
                return;
            }
            graze(dino, row, ctx);
        }
    }
}

/// Yards from bait a predator eats it at.
pub const EAT_REACH: f32 = 1.5;

/// Grazing, or a predator's patrol: walk to a goal, wait, pick the next. A
/// herbivore's goals are in the pasture; a predator's on a ring round it.
fn graze(dino: &mut Dino, row: &SpeciesTuning, ctx: &Ctx) {
    if dino.wait > 0 {
        dino.wait -= 1;
        return;
    }
    let to = dino.goal - dino.pos;
    if to.length() < yd(1.0) {
        let middle = ctx.valley.pasture();
        let r = yd(ctx.valley.pasture_radius);
        let angle = ctx.rng_roll * std::f32::consts::TAU;
        dino.goal = if row.predator {
            // On the patrol, a step round the ring from where it is.
            let at = (dino.pos - middle).angle() + 0.6 + ctx.rng_roll * 0.4;
            middle + Vec2::from_angle(at) * (r + yd(10.0))
        } else {
            middle + Vec2::from_angle(angle) * r * ctx.rng_roll
        };
        dino.wait = if row.predator {
            30
        } else {
            60 + (ctx.rng_roll * 120.0) as u32
        };
        return;
    }
    dino.go(to, row.amble, row, ctx.valley);
}

fn predator(
    dino: &mut Dino,
    row: &SpeciesTuning,
    ctx: &Ctx,
    knows_player: bool,
    heard_player: Option<(f32, Vec2)>,
    other: Option<(f32, Vec2, NoiseKind)>,
    events: &mut Vec<Event>,
) -> Option<Strike> {
    match dino.state {
        State::Stunned => {
            if dino.timer == 0 {
                // Badly hurt, it runs from where it was hit; otherwise back to
                // the hunt.
                let weak = (dino.health as f32) < row.flee_below * dino.max_health as f32;
                if weak {
                    dino.begin(State::Flee, steps(row.flee_time), events);
                } else {
                    dino.begin(State::Chase, 0, events);
                }
            } else {
                dino.timer -= 1;
            }
            return None;
        }
        State::Flee => {
            let away = dino.pos - dino.focus;
            dino.go(away, row.flee, row, ctx.valley);
            if dino.timer == 0 {
                dino.begin(State::Graze, 0, events);
                dino.goal = dino.pos;
                dino.target = None;
            } else {
                dino.timer -= 1;
            }
            return None;
        }
        State::Telegraph => {
            // Crouched, its line fixed: no turning.
            if dino.timer == 0 {
                dino.begin(State::Lunge, steps(row.lunge_time), events);
            } else {
                dino.timer -= 1;
            }
            return None;
        }
        State::Lunge => {
            let step = dino.lunge * yd(row.lunge_speed) * DT;
            dino.pos = valley::move_body(ctx.valley, dino.pos, step, body(row));
            let mut strike = None;
            if !dino.landed
                && let Some(target) = dino.target
                && let Some(at) = target_pos(target, ctx)
                && at.distance(dino.pos) <= row.radius() + yd(1.0)
            {
                dino.landed = true;
                strike = Some(Strike {
                    dino: dino.id,
                    target,
                    harm: row.harm,
                    from: dino.pos,
                });
            }
            if dino.timer == 0 {
                dino.begin(State::Recover, steps(row.recover), events);
            } else {
                dino.timer -= 1;
            }
            return strike;
        }
        State::Recover => {
            if dino.timer == 0 {
                dino.begin(State::Chase, 0, events);
            } else {
                dino.timer -= 1;
            }
            return None;
        }
        _ => {}
    }

    let picked = pick_target(dino, row, ctx, knows_player);
    let close = picked.filter(|(_, p)| p.distance(dino.pos) <= dino.ring(row.react));
    let clear = heard_player
        .filter(|(s, _)| *s >= ctx.noise.clear)
        .is_some();
    match dino.state {
        State::Chase => {
            match picked {
                Some((target, at)) => {
                    dino.target = Some(target);
                    dino.focus = at;
                    dino.timer = 0;
                }
                None => {
                    if let Some((_, p)) = heard_player {
                        dino.focus = p;
                        dino.target = Some(Target::Player);
                    }
                    dino.timer += 1;
                }
            }
            if dino.timer >= steps(row.give_up) {
                dino.begin(State::Graze, 0, events);
                dino.target = None;
                dino.goal = dino.pos;
                return None;
            }
            let to = dino.focus - dino.pos;
            let sensed = dino.timer == 0;
            if sensed && to.length() <= dino.ring(row.attack).min(yd(row.attack * 1.5)) {
                dino.turn_toward(to, row.turn * 2.0);
                dino.lunge = to.normalized();
                dino.begin(State::Telegraph, steps(row.telegraph), events);
                return None;
            }
            if to.length() > yd(0.5) {
                dino.go(to, row.chase, row, ctx.valley);
            }
        }
        State::Alert => {
            if let Some((target, at)) = picked {
                dino.target = Some(target);
                dino.focus = at;
            } else if let Some((_, p)) = heard_player {
                dino.focus = p;
            }
            let focus = dino.focus;
            dino.turn_toward(focus - dino.pos, row.turn);
            if close.is_some() || clear {
                dino.begin(State::Chase, 0, events);
            } else if dino.timer == 0 {
                if picked.is_some() || heard_player.is_some() {
                    dino.begin(State::Chase, 0, events);
                } else {
                    dino.begin(State::Graze, 0, events);
                    dino.goal = dino.pos;
                }
            } else {
                dino.timer -= 1;
            }
        }
        _ => {
            if let Some((target, at)) = picked.or(heard_player.map(|(_, p)| (Target::Player, p))) {
                dino.target = Some(target);
                dino.focus = at;
                let next = if close.is_some() || clear {
                    State::Chase
                } else {
                    State::Alert
                };
                dino.begin(next, steps(row.alert_time), events);
                return None;
            }
            // A shout draws it: it goes to see, and hunts what it finds there.
            if let Some((s, p, NoiseKind::Shout)) = other
                && s >= ctx.noise.clear
            {
                dino.focus = p;
                dino.target = None;
                dino.begin(State::Chase, 1, events);
                return None;
            }
            if let Some((s, p, _)) = other
                && s >= ctx.noise.clear
            {
                dino.focus = p;
                dino.begin(State::Alert, steps(row.alert_time), events);
                return None;
            }
            // Bait it smells: it goes to it, and stays there eating.
            let bait = ctx
                .baits
                .iter()
                .filter(|b| b.distance(dino.pos) <= dino.ring(row.smell))
                .min_by(|a, b| a.distance(dino.pos).total_cmp(&b.distance(dino.pos)));
            if let Some(b) = bait {
                let to = *b - dino.pos;
                if to.length() > yd(EAT_REACH) {
                    dino.go(to, row.amble * 2.0, row, ctx.valley);
                } else {
                    dino.turn_toward(to, row.turn);
                    dino.goal = dino.pos;
                }
                return None;
            }
            graze(dino, row, ctx);
        }
    }
    None
}

/// Harm from the player or a trap. A dinosaur hurt below its row's
/// `flee_below` flees from `from`; a herbivore always does. Returns true when
/// it died of it.
pub fn hurt(
    dino: &mut Dino,
    row: &SpeciesTuning,
    harm: u32,
    from: Vec2,
    noises: &mut Noises,
    events: &mut Vec<Event>,
) -> bool {
    if !dino.alive() || harm == 0 {
        return false;
    }
    dino.health = dino.health.saturating_sub(harm);
    events.push(Event::DinoHurt {
        dino: dino.id,
        harm,
        health: dino.health,
    });
    noises.dino(dino.id, dino.pos, 20.0, NoiseKind::Squeal);
    if dino.health == 0 {
        dino.begin(State::Dead, 0, events);
        dino.target = None;
        dino.meat = row.meat;
        events.push(Event::DinoKilled {
            dino: dino.id,
            species: dino.species,
        });
        return true;
    }
    let weak = (dino.health as f32) < row.flee_below * dino.max_health as f32;
    if dino.state == State::Stunned {
        return false;
    }
    if !row.predator || weak {
        dino.focus = from;
        dino.begin(State::Flee, steps(row.flee_time), events);
    } else if matches!(dino.state, State::Graze | State::Alert) {
        dino.focus = from;
        dino.begin(State::Chase, 0, events);
    }
    false
}

/// Caught in a net: held where it stands for `hold` steps, unharmed.
pub fn tangle(dino: &mut Dino, hold: u32, events: &mut Vec<Event>) {
    if !dino.alive() {
        return;
    }
    dino.begin(State::Stunned, hold, events);
}

/// A trap landed on it from `from`: harm, then stunned where it stands.
pub fn crush(
    dino: &mut Dino,
    row: &SpeciesTuning,
    hit: (u32, f32, Vec2),
    noises: &mut Noises,
    events: &mut Vec<Event>,
) {
    let (harm, stun, from) = hit;
    if !hurt(dino, row, harm, from, noises, events) {
        dino.begin(State::Stunned, steps(stun), events);
    }
}

/// The points of an oval `length` by `width` pixels, turned to `angle`.
pub fn oval(center: Vec2, length: f32, width: f32, angle: f32) -> Vec<Vec2> {
    let along = Vec2::from_angle(angle);
    let across = along.perpendicular();
    (0..20)
        .map(|i| {
            let a = i as f32 / 20.0 * std::f32::consts::TAU;
            center + along * (trig::cos(a) * length * 0.5) + across * (trig::sin(a) * width * 0.5)
        })
        .collect()
}

fn colors(species: Species) -> (Color, Color) {
    match species {
        Species::Duckbill => (Color::hex(0x8a7a52), Color::hex(0xb8a878)),
        Species::Raptor => (Color::hex(0x7a4a32), Color::hex(0xc28a5a)),
    }
}

/// A dinosaur: its shadow, tail, body, head, the spears stuck in it, and the
/// telegraph's line when it crouches.
pub fn draw(dino: &Dino, row: &SpeciesTuning, d: &mut DrawList) {
    let (body_color, light) = colors(dino.species);
    let len = yd(row.length);
    let wid = yd(row.width);
    let f = dino.facing();
    let side = f.perpendicular();
    let crouch = matches!(dino.state, State::Telegraph);
    let tone = match dino.state {
        State::Dead => Color::hex(0x5a5048),
        State::Stunned => Color::hex(0x8a8070),
        State::Telegraph | State::Lunge => Color::hex(0xb04a32),
        _ => body_color,
    };
    let id = dino.id;
    d.ellipse(
        dino.pos + vec2(2.0, 3.0),
        len * 0.45,
        wid * 0.55,
        Color::hex(0x101810).with_alpha(80),
    )
    .tag("dino", id);
    if crouch {
        // The telegraph: the lunge's line on the ground, and the crouch.
        let reach = dino.lunge * yd(row.lunge_speed * row.lunge_time);
        d.stroke(
            &[dino.pos, dino.pos + reach],
            wid * 0.8,
            Color::hex(0xe04a32).with_alpha(90),
        )
        .tag("telegraph", id);
    }
    let tail = [dino.pos - f * len * 0.3, dino.pos - f * len * 0.8];
    d.stroke(&tail, wid * 0.5, tone).tag("dino", id);
    // Legs, a stride while it moves.
    let stride = if matches!(
        dino.state,
        State::Graze | State::Alert | State::Dead | State::Stunned
    ) {
        0.0
    } else {
        0.25
    };
    for s in [-1.0, 1.0] {
        let foot = dino.pos + side * (s * wid * 0.6) + f * (s * stride * len);
        d.line(dino.pos + side * (s * wid * 0.3), foot, tone)
            .tag("dino", id);
    }
    let squash = if crouch { 0.85 } else { 1.0 };
    d.polygon(
        &oval(dino.pos, len * 0.75 * squash, wid * 1.25, dino.heading),
        tone,
    )
    .tag("dino", id);
    d.polygon(
        &oval(
            dino.pos + f * len * 0.05,
            len * 0.45,
            wid * 0.5,
            dino.heading,
        ),
        light.with_alpha(110),
    )
    .tag("dino", id);
    let head = dino.pos + f * len * 0.45;
    d.ellipse(head, wid * 0.55, wid * 0.55, tone)
        .tag("dino", id);
    if dino.species == Species::Duckbill {
        d.ellipse(head + f * wid * 0.45, wid * 0.3, wid * 0.3, light)
            .tag("dino", id);
    } else if dino.alive() {
        d.ellipse(
            head + f * wid * 0.15 + side * wid * 0.18,
            1.0,
            1.0,
            Color::hex(0xf0d040),
        )
        .tag("dino", id);
    }
    for i in 0..dino.spears.min(8) {
        let at = dino.pos
            + f * (len * (0.15 - 0.1 * i as f32))
            + side * (wid * if i % 2 == 0 { 0.3 } else { -0.3 });
        d.stroke(
            &[
                at,
                at + (side * if i % 2 == 0 { 1.0 } else { -1.0 } - f * 0.6) * yd(1.6),
            ],
            1.5,
            Color::hex(0xd8c8a0),
        )
        .tag("stuck_spear", id);
    }
}

/// The rings and state in the debug layer, and in the view when `show` is on.
pub fn draw_rings(dino: &Dino, row: &SpeciesTuning, show: bool, d: &mut DrawList) {
    if !dino.alive() {
        return;
    }
    let rings = [
        (row.aware, Color::hex(0xf0e060)),
        (row.react, Color::hex(0xf09040)),
        (row.attack, Color::hex(0xe04030)),
    ];
    for (yards, color) in rings {
        if yards <= 0.0 {
            continue;
        }
        let points = crate::noise::circle_points(dino.pos, dino.ring(yards));
        d.debug()
            .stroke(&points, 1.0, color.with_alpha(120))
            .closed();
        if show {
            d.stroke(&points, 1.0, color.with_alpha(70))
                .closed()
                .tag("ring", dino.id);
        }
    }
    d.debug().text(
        dino.pos + vec2(-12.0, -18.0),
        format!("{:?}", dino.state),
        Color::WHITE,
    );
}
