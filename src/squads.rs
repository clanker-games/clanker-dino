//! The squads: villagers in pairs, each following the rules the player set on
//! the plan screen (design, "Squads"). A rule is a condition and an action;
//! a squad reads its rules top-down every step and does the first whose
//! condition holds and whose action it can do. An action, once begun, goes on
//! until it is done or another rule fires with a different action.
//!
//! In M1 the conditions are the horn (it sounded within `horn_hold`) and a
//! predator within N yards of a member, and the actions are hold the spot,
//! spring the trap and flee home. One hit kills a member. When the player goes
//! down every squad runs home: the rout.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::boulders;
use crate::valley;
use crate::{Event, World, pt, yd};

/// What a rule waits for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum When {
    Never,
    /// The horn sounded within `horn_hold`.
    Horn,
    /// A predator is within this many yards of a member.
    Near(u32),
}

impl TryFrom<String> for When {
    type Error = String;

    fn try_from(text: String) -> Result<When, String> {
        match text.as_str() {
            "never" => Ok(When::Never),
            "horn" => Ok(When::Horn),
            _ => text
                .strip_prefix("near_")
                .and_then(|n| n.parse().ok())
                .map(When::Near)
                .ok_or_else(|| format!("a rule's `when` is never, horn or near_N, not {text:?}")),
        }
    }
}

impl From<When> for String {
    fn from(when: When) -> String {
        match when {
            When::Never => "never".to_string(),
            When::Horn => "horn".to_string(),
            When::Near(n) => format!("near_{n}"),
        }
    }
}

impl When {
    /// As the plan screen and the rule over a squad's head say it.
    pub fn label(self) -> String {
        match self {
            When::Never => "never".to_string(),
            When::Horn => "horn sounds".to_string(),
            When::Near(n) => format!("predator within {n} yd"),
        }
    }
}

/// What a rule does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Then {
    /// Stand at the squad's spot.
    Hold,
    /// Go to the boulders and push them over.
    Trap,
    /// Run home, out of the hunt.
    Flee,
}

impl Then {
    pub const ALL: [Then; 3] = [Then::Hold, Then::Trap, Then::Flee];

    pub fn label(self) -> &'static str {
        match self {
            Then::Hold => "hold",
            Then::Trap => "spring trap",
            Then::Flee => "flee",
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SquadsTuning {
    pub spots: Vec<Spot>,
    pub near: Vec<f32>,
    pub walk: f32,
    pub flee: f32,
    pub members: u32,
    pub leaders: Vec<String>,
    pub show_rule: f32,
    pub default: SquadPlan,
}

/// What a squad is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Doing {
    Hold,
    Trap,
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
}

/// A member's radius, in pixels.
pub const RADIUS: f32 = 3.0;

impl Squad {
    pub fn new(
        id: u32,
        leader: String,
        plan: SquadPlan,
        tuning: &SquadsTuning,
        ids: &mut Ids,
    ) -> Squad {
        let spot = spot_at(tuning, plan.spot);
        let members = (0..tuning.members)
            .map(|i| Member {
                id: ids.next_id(),
                pos: spot + offset(i),
                alive: true,
                on_field: true,
            })
            .collect();
        Squad {
            id,
            leader,
            plan,
            members,
            doing: Doing::Hold,
            rule: None,
            shown: 0,
        }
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

/// A member's place round a point, so a pair stands side by side.
fn offset(i: u32) -> Vec2 {
    let side = if i.is_multiple_of(2) { -1.0 } else { 1.0 };
    vec2(side * yd(1.5), yd(0.6) * (i / 2) as f32)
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
                .members
                .iter()
                .filter(|m| m.alive && m.on_field)
                .any(|m| predators.iter().any(|p| p.distance(m.pos) <= yd(n as f32)))
        }
    }
}

/// The squad can do the action now.
fn can(world: &World, squad: &Squad, then: Then) -> bool {
    match then {
        Then::Hold | Then::Flee => true,
        Then::Trap => world.boulders.ready() && squad.alive() >= world.tuning.boulders.crew,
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
            Some((n, then)) => {
                let now = match then {
                    Then::Hold => Doing::Hold,
                    Then::Trap => Doing::Trap,
                    Then::Flee => Doing::Flee,
                };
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
        // A trap it can no longer spring: back to its spot.
        if doing == Doing::Trap && !world.boulders.ready() && !world.boulders.heaving_by(id) {
            world.squads[i].doing = Doing::Hold;
            world.squads[i].rule = None;
        }
    }
    let squads = world.tuning.squads.clone();
    let valley = world.tuning.valley.clone();
    let squad = &mut world.squads[i];
    squad.shown = squad.shown.saturating_sub(1);
    let doing = squad.doing;
    let (goal, speed) = match doing {
        Doing::Hold => (spot_at(&squads, squad.plan.spot), squads.walk),
        Doing::Trap => (pt(world.tuning.boulders.pile), squads.walk * 1.4),
        Doing::Flee | Doing::Home => (valley.home(), squads.flee),
    };
    for (slot, m) in squad
        .members
        .iter_mut()
        .filter(|m| m.alive && m.on_field)
        .enumerate()
    {
        let to = goal + offset(slot as u32) - m.pos;
        if to.length() > 1.0 {
            let step = to.normalized() * yd(speed).min(to.length() / DT) * DT;
            m.pos = valley::move_body(&valley, m.pos, step, RADIUS);
        }
        if doing == Doing::Flee && m.pos.distance(valley.home()) <= yd(3.0) {
            m.on_field = false;
        }
    }
    let id = squad.id;
    if doing == Doing::Flee && squad.members.iter().all(|m| !m.alive || !m.on_field) {
        squad.doing = Doing::Home;
        events.push(Event::SquadHome { squad: id });
    }
    if doing == Doing::Trap {
        let crew = world.tuning.boulders.crew as usize;
        let reach = yd(world.tuning.boulders.reach);
        let pile = pt(world.tuning.boulders.pile);
        let squad = &world.squads[i];
        let at_pile = squad
            .members
            .iter()
            .filter(|m| m.alive && m.on_field && m.pos.distance(pile) <= reach)
            .count();
        if at_pile >= crew && world.boulders.ready() {
            boulders::heave(world, id, events);
        }
    }
}

/// A member struck by a predator dies.
pub fn kill_member(world: &mut World, id: u32, events: &mut Vec<Event>) {
    for squad in &mut world.squads {
        if let Some(m) = squad.members.iter_mut().find(|m| m.id == id && m.alive) {
            m.alive = false;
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
            if !m.alive {
                d.ellipse(m.pos, 3.5, 2.0, Color::hex(0x6a4a3a))
                    .tag("member", id);
                continue;
            }
            d.circle(m.pos, RADIUS + 1.0, Color::hex(0x1c2a38))
                .tag("member", id);
            d.circle(m.pos, RADIUS, Color::hex(0x6a9ac0))
                .tag("member", id);
            if n == 0 {
                // The leader's feather.
                d.line(
                    m.pos + vec2(0.0, -2.0),
                    m.pos + vec2(1.5, -5.0),
                    Color::hex(0xe0c040),
                )
                .tag("leader", squad.id);
            }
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
