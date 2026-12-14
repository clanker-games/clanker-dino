//! The squads: small groups of villagers, each following the rules the player
//! set on the plan screen (design, "Squads"). A rule is a condition and an
//! action; a squad reads its rules top-down every step and does the first
//! whose condition holds and whose action it can do. An action, once begun,
//! goes on until it is done or another rule fires with a different action.
//!
//! The conditions: the horn sounded within `horn_hold`; a danger (a predator,
//! or a defender turned on something) within N yards of a member; one within
//! N yards and closing; a dinosaur of a species near (M6); a big one under N
//! percent of its health; the squad has lost a member. The actions: hold the
//! spot, spring a trap it has the crew for, fight with its own spears, shout
//! to draw a predator, and flee home. One hit kills a member. When the player
//! goes down every squad runs home: the rout.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::dinos::Species;
use crate::noise::NoiseKind;
use crate::player::{Flying, THROW_SHOWN, person_frame, pose};
use crate::traps;
use crate::valley;
use crate::{Event, World, pt, steps, yd};

fn kind_near() -> f32 {
    20.0
}

fn three() -> usize {
    3
}

/// What a rule waits for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum When {
    Never,
    /// The horn sounded within `horn_hold`.
    Horn,
    /// A predator is within this many yards of a member.
    Near(u32),
    /// A predator is within this many yards of a member and coming closer.
    Approach(u32),
    /// A living predator is under this percent of its health.
    Wounded(u32),
    /// The squad has lost a member.
    Lost,
    /// A living dinosaur of this species is within `kind_near` yards of a
    /// member (M6).
    Kind(Species),
}

impl TryFrom<String> for When {
    type Error = String;

    fn try_from(text: String) -> Result<When, String> {
        if let Some(species) = Species::from_name(&text) {
            return Ok(When::Kind(species));
        }
        match text.as_str() {
            "never" => Ok(When::Never),
            "horn" => Ok(When::Horn),
            "lost" => Ok(When::Lost),
            _ => {
                let number = |prefix: &str| {
                    text.strip_prefix(prefix)
                        .and_then(|n| n.parse::<u32>().ok())
                };
                number("near_")
                    .map(When::Near)
                    .or_else(|| number("approach_").map(When::Approach))
                    .or_else(|| number("wounded_").map(When::Wounded))
                    .ok_or_else(|| {
                        format!(
                            "a rule's `when` is never, horn, near_N, approach_N, wounded_N, lost or a species, not {text:?}"
                        )
                    })
            }
        }
    }
}

impl From<When> for String {
    fn from(when: When) -> String {
        match when {
            When::Never => "never".to_string(),
            When::Horn => "horn".to_string(),
            When::Near(n) => format!("near_{n}"),
            When::Approach(n) => format!("approach_{n}"),
            When::Wounded(n) => format!("wounded_{n}"),
            When::Lost => "lost".to_string(),
            When::Kind(species) => species.name().to_string(),
        }
    }
}

impl When {
    /// As the plan screen and the rule over a squad's head say it.
    pub fn label(self) -> String {
        match self {
            When::Never => "never".to_string(),
            When::Horn => "horn sounds".to_string(),
            When::Near(n) => format!("danger within {n} yd"),
            When::Approach(n) => format!("danger closing, {n} yd"),
            When::Wounded(n) => format!("big one under {n}%"),
            When::Lost => "we lose one".to_string(),
            When::Kind(species) => format!("a {} near", species.name()),
        }
    }

    /// The same, as a sentence's start: "When the horn sounds".
    pub fn meaning(self) -> String {
        match self {
            When::Never => "Never".to_string(),
            When::Horn => "When you blow the horn".to_string(),
            When::Near(n) => format!("When a meat-eater comes within {n} yards of them"),
            When::Approach(n) => format!("When a meat-eater closes in, {n} yards off"),
            When::Wounded(n) => format!("When a big one is down to {n}% health"),
            When::Lost => "When one of them falls".to_string(),
            When::Kind(species) => format!("When a {} comes near", species.name()),
        }
    }
}

/// What a rule does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Then {
    /// Stand at the squad's spot.
    Hold,
    /// Go to a trap it has the crew for, and spring it.
    Trap,
    /// Throw its own spears at the nearest predator.
    Fight,
    /// Shout, to draw a predator to it.
    Shout,
    /// Lay its meat as bait: in its trap's zone if it has a trap, or where it
    /// stands.
    Bait,
    /// Run home, out of the hunt.
    Flee,
}

impl Then {
    pub const ALL: [Then; 6] = [
        Then::Hold,
        Then::Trap,
        Then::Fight,
        Then::Shout,
        Then::Bait,
        Then::Flee,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Then::Hold => "hold",
            Then::Trap => "spring trap",
            Then::Fight => "fight",
            Then::Shout => "shout",
            Then::Bait => "lay bait",
            Then::Flee => "flee",
        }
    }

    /// The same, as a sentence's end: "they spring a trap".
    pub fn meaning(self) -> &'static str {
        match self {
            Then::Hold => "they hold their ground",
            Then::Trap => "they spring a trap they can reach",
            Then::Fight => "they throw their spears at it",
            Then::Shout => "they shout to draw it to them",
            Then::Bait => "they lay meat as bait",
            Then::Flee => "they run home",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub when: When,
    pub then: Then,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spot {
    pub name: String,
    pub at: [f32; 2],
}

/// A squad's plan: its spot and its rules, top first.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SquadPlan {
    pub spot: usize,
    pub rules: Vec<Rule>,
}

impl SquadPlan {
    /// Moves rule `from` by `by` places, keeping it in the list. The rule's
    /// new place.
    pub fn move_rule(&mut self, from: usize, by: i32) -> usize {
        let n = self.rules.len() as i32;
        if n == 0 || from >= self.rules.len() {
            return from;
        }
        let to = (from as i32 + by).clamp(0, n - 1) as usize;
        let rule = self.rules.remove(from);
        self.rules.insert(to, rule);
        to
    }
}

/// A squad of the village: who leads it, how many, and its plan to start with.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Roster {
    pub leader: String,
    pub members: u32,
    pub plan: SquadPlan,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SquadsTuning {
    pub spots: Vec<Spot>,
    pub near: Vec<f32>,
    pub wounded: Vec<u32>,
    pub walk: f32,
    pub flee: f32,
    pub slots: usize,
    pub trap_range: f32,
    /// Yards "a <species> near" reaches from a member (M6).
    #[serde(default = "kind_near")]
    pub kind_near: f32,
    pub spears: u32,
    pub fight_range: f32,
    pub throw_gap: f32,
    pub shout: f32,
    pub shout_gap: f32,
    pub bait_eat: f32,
    pub show_rule: f32,
    /// Squads of the roster the village fields at the start (M7); the camps
    /// upgrade fields more, up to the whole roster.
    #[serde(default = "three")]
    pub fielded: usize,
    pub roster: Vec<Roster>,
}

/// What a squad is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Doing {
    Hold,
    Trap,
    Fight,
    Flee,
    /// Home, out of the hunt.
    Home,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Member {
    pub id: u32,
    pub pos: Vec2,
    pub alive: bool,
    /// False once home.
    pub on_field: bool,
    /// Its own spears, for a fight.
    pub spears: u32,
    pub throw_wait: u32,
    /// Radians: the way it faces, the way it last walked or threw.
    #[serde(default)]
    pub face: f32,
    /// Pixels walked, for the steps of the walk drawn.
    #[serde(default)]
    pub walked: f32,
    /// Whether it moved this step.
    #[serde(default)]
    pub moving: bool,
    /// Steps left of a way round a corner of rock it was caught on, and the
    /// turn from its way it takes for them, in radians.
    #[serde(default)]
    pub detour: u32,
    #[serde(default)]
    pub detour_turn: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Squad {
    pub id: u32,
    pub leader: String,
    pub plan: SquadPlan,
    pub members: Vec<Member>,
    pub doing: Doing,
    /// The rule that set what it is doing, if one did.
    pub rule: Option<usize>,
    /// Steps the fired rule is still shown over its head.
    pub shown: u32,
    /// The trap it is going to, by its place in `[[traps]]`.
    pub trap: Option<usize>,
    pub shout_wait: u32,
    /// Meat it carries for bait, from the village's stock.
    pub meat: u32,
    /// Its crew in the village, by its place in the roster.
    pub crew: usize,
}

/// A member's radius, in pixels.
pub const RADIUS: f32 = 3.0;

/// Steps a member caught on rock keeps to the side it turned to.
const DETOUR: u32 = 30;

impl Squad {
    pub fn new(
        id: u32,
        roster: &Roster,
        plan: SquadPlan,
        tuning: &SquadsTuning,
        ids: &mut Ids,
    ) -> Squad {
        let spot = spot_at(tuning, plan.spot);
        let members = (0..roster.members)
            .map(|i| Member {
                id: ids.next_id(),
                pos: spot + offset(i),
                alive: true,
                on_field: true,
                spears: tuning.spears,
                throw_wait: 0,
                face: 0.0,
                walked: 0.0,
                moving: false,
                detour: 0,
                detour_turn: 0.0,
            })
            .collect();
        Squad {
            id,
            leader: roster.leader.clone(),
            plan,
            members,
            doing: Doing::Hold,
            rule: None,
            shown: 0,
            trap: None,
            shout_wait: 0,
            meat: 0,
            crew: 0,
        }
    }

    pub fn on_field(&self) -> impl Iterator<Item = &Member> {
        self.members.iter().filter(|m| m.alive && m.on_field)
    }

    /// Spears its members still hold, on the field.
    pub fn spears(&self) -> u32 {
        self.on_field().map(|m| m.spears).sum()
    }

    pub fn alive(&self) -> u32 {
        self.members.iter().filter(|m| m.alive).count() as u32
    }

    /// Where its members gather: the first living member's place.
    pub fn center(&self) -> Option<Vec2> {
        self.members
            .iter()
            .find(|m| m.alive && m.on_field)
            .map(|m| m.pos)
    }
}

/// A member's place round a point: side by side, three to a line.
fn offset(i: u32) -> Vec2 {
    let across = [-1.0, 1.0, 0.0][(i % 3) as usize];
    let down = if i % 3 == 2 { 1.4 } else { 0.0 } + (i / 3) as f32 * 2.0;
    vec2(across * yd(1.6), yd(down))
}

pub fn spot_at(tuning: &SquadsTuning, spot: usize) -> Vec2 {
    tuning
        .spots
        .get(spot)
        .or(tuning.spots.first())
        .map(|s| pt(s.at))
        .unwrap_or(Vec2::ZERO)
}

/// The condition holds this step.
fn holds(world: &World, squad: &Squad, when: When) -> bool {
    match when {
        When::Never => false,
        When::Horn => world.horn_holds(),
        When::Near(n) => {
            let predators = world.predators();
            squad
                .on_field()
                .any(|m| predators.iter().any(|p| p.distance(m.pos) <= yd(n as f32)))
        }
        When::Approach(n) => world.dinos.iter().filter(|d| world.threat(d)).any(|d| {
            squad.on_field().any(|m| {
                let now = d.pos.distance(m.pos);
                now <= yd(n as f32) && now < d.last.distance(m.pos) - 0.01
            })
        }),
        When::Wounded(n) => world
            .dinos
            .iter()
            .filter(|d| {
                let row = world.row(d.species);
                d.alive() && (row.predator || row.defends)
            })
            .any(|d| d.health * 100 < n * d.max_health),
        When::Kind(species) => {
            let near = yd(world.tuning.squads.kind_near);
            world
                .dinos
                .iter()
                .filter(|d| d.alive() && d.species == species)
                .any(|d| squad.on_field().any(|m| d.pos.distance(m.pos) <= near))
        }
        When::Lost => squad.members.iter().any(|m| !m.alive),
    }
}

/// The trap the squad would spring: the one it is at, or the nearest ready
/// one in range of its spot that its living members can crew.
fn trap_for(world: &World, squad: &Squad) -> Option<usize> {
    let crew = squad.alive();
    if let Some(t) = squad.trap
        && let (Some(trap), Some(row)) = (world.traps.get(t), world.tuning.traps.get(t))
        && (trap.heaving_by(squad.id) || (trap.ready() && row.crew <= crew))
    {
        return Some(t);
    }
    let spot = spot_at(&world.tuning.squads, squad.plan.spot);
    traps::for_squad(world, spot, yd(world.tuning.squads.trap_range), crew)
}

/// The nearest living predator within `range` pixels of the squad.
fn quarry(world: &World, squad: &Squad, range: f32) -> Option<Vec2> {
    let head = squad.center()?;
    world
        .predators()
        .into_iter()
        .filter(|p| p.distance(head) <= range)
        .min_by(|a, b| a.distance(head).total_cmp(&b.distance(head)))
}

/// The squad can do the action now.
fn can(world: &World, squad: &Squad, then: Then) -> bool {
    match then {
        Then::Hold | Then::Flee => true,
        Then::Trap => trap_for(world, squad).is_some(),
        // A fight needs spears and a predator near enough to go to.
        Then::Fight => {
            squad.spears() > 0
                && quarry(world, squad, yd(world.tuning.squads.fight_range * 2.0)).is_some()
        }
        Then::Shout => squad.shout_wait == 0 && squad.center().is_some(),
        Then::Bait => squad.meat > 0 && squad.center().is_some(),
    }
}

/// One step of every squad.
pub fn step(world: &mut World, events: &mut Vec<Event>) {
    for i in 0..world.squads.len() {
        step_squad(world, i, events);
    }
}

fn step_squad(world: &mut World, i: usize, events: &mut Vec<Event>) {
    let squad = &world.squads[i];
    if squad.doing == Doing::Home {
        return;
    }
    // The rules, top-down, unless it is already running home.
    if squad.doing != Doing::Flee {
        let fired = squad
            .plan
            .rules
            .iter()
            .enumerate()
            .find(|(_, r)| holds(world, squad, r.when) && can(world, squad, r.then))
            .map(|(n, r)| (n, r.then));
        let id = squad.id;
        let doing = match fired {
            Some((n, Then::Shout)) => {
                shout(world, i, n, events);
                Doing::Hold
            }
            Some((n, Then::Bait)) => {
                bait(world, i, n, events);
                Doing::Hold
            }
            Some((n, then)) => {
                let now = match then {
                    Then::Hold | Then::Shout | Then::Bait => Doing::Hold,
                    Then::Trap => Doing::Trap,
                    Then::Fight => Doing::Fight,
                    Then::Flee => Doing::Flee,
                };
                if now == Doing::Trap {
                    let trap = trap_for(world, &world.squads[i]);
                    world.squads[i].trap = trap;
                }
                let squad = &mut world.squads[i];
                if now != squad.doing || squad.rule != Some(n) {
                    if now != squad.doing {
                        squad.shown = crate::steps(world.tuning.squads.show_rule);
                        events.push(Event::RuleFired {
                            squad: id,
                            rule: n,
                            then,
                        });
                    }
                    squad.rule = Some(n);
                }
                now
            }
            None => world.squads[i].doing,
        };
        world.squads[i].doing = doing;
        // A trap it can no longer spring, or a fight it has no spears or
        // quarry for: back to its spot.
        let stale = match doing {
            Doing::Trap => {
                let squad = &world.squads[i];
                trap_for(world, squad).is_none_or(|t| Some(t) != squad.trap)
            }
            Doing::Fight => !can(world, &world.squads[i], Then::Fight),
            _ => false,
        };
        if stale {
            let squad = &mut world.squads[i];
            squad.doing = Doing::Hold;
            squad.rule = None;
            squad.trap = None;
        }
    }
    let squads = world.tuning.squads.clone();
    let valley = world.tuning.valley.clone();
    let fight_at = quarry(world, &world.squads[i], yd(squads.fight_range * 2.0));
    let trap_at = world.squads[i]
        .trap
        .and_then(|t| world.tuning.traps.get(t))
        .map(|t| pt(t.at));
    let squad = &mut world.squads[i];
    squad.shown = squad.shown.saturating_sub(1);
    squad.shout_wait = squad.shout_wait.saturating_sub(1);
    for m in &mut squad.members {
        m.throw_wait = m.throw_wait.saturating_sub(1);
    }
    let doing = squad.doing;
    let spot = spot_at(&squads, squad.plan.spot);
    let (goal, speed) = match doing {
        Doing::Hold => (spot, squads.walk),
        Doing::Trap => (trap_at.unwrap_or(spot), squads.walk * 1.4),
        // Close to throwing range of the quarry, no nearer.
        Doing::Fight => match (fight_at, squad.center()) {
            (Some(q), Some(head)) if q.distance(head) > yd(squads.fight_range * 0.8) => (
                q + (head - q).normalized() * yd(squads.fight_range * 0.8),
                squads.walk,
            ),
            (_, Some(head)) => (head, squads.walk),
            _ => (spot, squads.walk),
        },
        Doing::Flee | Doing::Home => (valley.home(), squads.flee),
    };
    for (slot, m) in squad
        .members
        .iter_mut()
        .filter(|m| m.alive && m.on_field)
        .enumerate()
    {
        let to = goal + offset(slot as u32) - m.pos;
        let before = m.pos;
        if to.length() > 1.0 {
            let step = to.normalized() * yd(speed).min(to.length() / DT) * DT;
            let mut next = valley::move_body(&valley, m.pos, step, RADIUS);
            let turned = |turn: f32| Vec2::from_angle(step.angle() + turn) * step.length();
            if m.detour > 0 {
                // On its way round: keep to the side it chose for a while.
                m.detour -= 1;
                next = valley::move_body(&valley, m.pos, turned(m.detour_turn), RADIUS);
            } else if to.length() - (goal + offset(slot as u32) - next).length()
                < step.length() * 0.2
            {
                // Caught on a corner of the worn rock, getting no nearer:
                // take the nearest way to one side that is open, for half a
                // second, to get round.
                // A side counts as open if a body could keep walking it.
                let open = |turn: f32| {
                    let mut p = m.pos;
                    for _ in 0..DETOUR / 2 {
                        p = valley::move_body(&valley, p, turned(turn), RADIUS);
                    }
                    p.distance(m.pos) > step.length() * (DETOUR / 4) as f32
                };
                if let Some(turn) = [0.8f32, -0.8, 1.4, -1.4, 2.0, -2.0]
                    .into_iter()
                    .find(|t| open(*t))
                {
                    next = valley::move_body(&valley, m.pos, turned(turn), RADIUS);
                    m.detour = DETOUR;
                    m.detour_turn = turn;
                }
            }
            m.pos = next;
            m.face = step.angle();
        }
        let moved = m.pos.distance(before);
        m.moving = moved > 0.01;
        m.walked = (m.walked + moved) % crate::player::WALK_CYCLE;
        if doing == Doing::Flee && m.pos.distance(valley.home()) <= yd(3.0) {
            m.on_field = false;
        }
    }
    let id = squad.id;
    if doing == Doing::Flee && squad.members.iter().all(|m| !m.alive || !m.on_field) {
        squad.doing = Doing::Home;
        events.push(Event::SquadHome { squad: id });
    }
    if doing == Doing::Trap
        && let Some(t) = world.squads[i].trap
        && let Some(row) = world.tuning.traps.get(t)
    {
        let at = pt(row.at);
        let reach = yd(row.reach);
        let at_trap = world.squads[i]
            .on_field()
            .filter(|m| m.pos.distance(at) <= reach)
            .count() as u32;
        if at_trap >= row.crew && world.traps[t].ready() {
            traps::heave(world, t, id, events);
        }
    }
    if doing == Doing::Fight {
        throw(world, i, events);
    }
}

/// Each member in range of the nearest predator, with a spear and no wait,
/// throws.
fn throw(world: &mut World, i: usize, events: &mut Vec<Event>) {
    let range = yd(world.tuning.squads.fight_range);
    let gap = steps(world.tuning.squads.throw_gap);
    let speed = yd(world.tuning.player.throw_speed);
    let predators = world.predators();
    let id = world.squads[i].id;
    for m in world.squads[i].members.iter_mut() {
        if !(m.alive && m.on_field && m.spears > 0 && m.throw_wait == 0) {
            continue;
        }
        let Some(q) = predators
            .iter()
            .filter(|p| p.distance(m.pos) <= range)
            .min_by(|a, b| a.distance(m.pos).total_cmp(&b.distance(m.pos)))
        else {
            continue;
        };
        let way = (*q - m.pos).normalized();
        m.spears -= 1;
        m.throw_wait = gap;
        m.face = way.angle();
        world.spears.flying.push(Flying {
            pos: m.pos + way * (RADIUS + 1.0),
            vel: way * speed,
            left: range * 1.3,
        });
        events.push(Event::SquadThrew {
            squad: id,
            member: m.id,
        });
    }
}

/// The squad lays a piece of its meat: in the zone of the trap it would
/// spring, or where it stands.
fn bait(world: &mut World, i: usize, rule: usize, events: &mut Vec<Event>) {
    let trap = trap_for(world, &world.squads[i])
        .and_then(|t| world.tuning.traps.get(t))
        .map(|t| crate::rect_of(t.zone).center());
    let show = steps(world.tuning.squads.show_rule);
    let eat = steps(world.tuning.squads.bait_eat);
    let squad = &mut world.squads[i];
    let Some(head) = squad.center() else { return };
    let at = trap.unwrap_or(head);
    squad.meat -= 1;
    squad.rule = Some(rule);
    squad.shown = show;
    let id = squad.id;
    world.baits.push(crate::Bait { pos: at, left: eat });
    events.push(Event::RuleFired {
        squad: id,
        rule,
        then: Then::Bait,
    });
    events.push(Event::BaitLaid { squad: id });
}

/// The squad shouts: a loud noise at it that draws a predator.
fn shout(world: &mut World, i: usize, rule: usize, events: &mut Vec<Event>) {
    let t = world.tuning.squads.clone();
    let squad = &mut world.squads[i];
    let Some(at) = squad.center() else { return };
    squad.shout_wait = steps(t.shout_gap);
    squad.rule = Some(rule);
    squad.shown = steps(t.show_rule);
    let id = squad.id;
    world.noises.world(at, t.shout, NoiseKind::Shout);
    events.push(Event::RuleFired {
        squad: id,
        rule,
        then: Then::Shout,
    });
    events.push(Event::Shout { squad: id });
}

/// A member struck by a predator dies.
/// A blow that kills member `id`. The leader, the first member, is the last
/// of a squad to die (design, "Leader rules"): while another lives, that one
/// takes the blow.
pub fn kill_member(world: &mut World, id: u32, events: &mut Vec<Event>) {
    for squad in &mut world.squads {
        let leader = squad.members.first().map(|m| m.id);
        let mut id = id;
        if leader == Some(id)
            && let Some(other) = squad.members.iter().skip(1).find(|m| m.alive && m.on_field)
        {
            id = other.id;
        }
        if let Some(m) = squad.members.iter_mut().find(|m| m.id == id && m.alive) {
            m.alive = false;
            // Its spears fall where it fell.
            for _ in 0..m.spears {
                world.spears.ground.push(m.pos);
            }
            m.spears = 0;
            events.push(Event::MemberKilled {
                squad: squad.id,
                member: id,
            });
        }
    }
}

/// The player is down: every squad on the field runs home.
pub fn rout(world: &mut World) {
    for squad in &mut world.squads {
        if squad.doing != Doing::Home {
            squad.doing = Doing::Flee;
        }
    }
}

/// The squads: each member, the leader marked, the rule that just fired over
/// their heads, and their rules beside them while tuning.
pub fn draw(world: &World, d: &mut DrawList) {
    let gap = steps(world.tuning.squads.throw_gap);
    for squad in &world.squads {
        for (n, m) in squad.members.iter().enumerate() {
            if !m.on_field {
                continue;
            }
            let id = m.id;
            d.ellipse(
                m.pos + vec2(1.0, 2.0),
                3.0,
                1.6,
                Color::hex(0x101810).with_alpha(90),
            )
            .tag("member", id);
            // The leader wears a feather. A member holds a spear at its hand's
            // point while it has one (A153).
            let sprite = if n == 0 {
                "person_leader"
            } else {
                "person_member"
            };
            let pose = if !m.alive {
                pose::DOWN
            } else if m.throw_wait + THROW_SHOWN > gap {
                pose::THROW
            } else if m.moving {
                pose::WALK
            } else {
                pose::STAND
            };
            let mut person = d
                .sprite(sprite, m.pos)
                .frame(person_frame(m.face, pose, m.walked));
            if m.spears > 0 {
                person = person.hold("held_spear", 0, "hand");
            }
            if m.spears > 1 {
                person = person.hold("slung_spear", 0, "back");
            }
            person.tag("member", id);
        }
        let Some(head) = squad.center() else { continue };
        if squad.shown > 0
            && let Some(rule) = squad.rule.and_then(|n| squad.plan.rules.get(n))
        {
            let text = format!("{} > {}", rule.when.label(), rule.then.label());
            let w = text.len() as f32 * 8.0;
            let at = head + vec2(-w / 2.0, -16.0);
            d.rect(
                Rect::new(at.x - 2.0, at.y - 2.0, w + 4.0, 12.0),
                Color::hex(0x101810).with_alpha(170),
            )
            .tag("rule_shown", squad.id);
            d.text(at, text, Color::hex(0xf0e0a0))
                .tag("rule_shown", squad.id);
        }
        let mut lines = format!("{} ({:?})", squad.leader, squad.doing);
        for (n, r) in squad.plan.rules.iter().enumerate() {
            lines.push_str(&format!(
                "\n{}. {} > {}",
                n + 1,
                r.when.label(),
                r.then.label()
            ));
        }
        if world.tuning.show_rings {
            d.text(head + vec2(8.0, 4.0), lines.clone(), Color::hex(0xd0e0f0))
                .tag("squad_rules", squad.id);
        }
        d.debug().text(head + vec2(8.0, 4.0), lines, Color::WHITE);
    }
}
