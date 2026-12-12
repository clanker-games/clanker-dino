//! The village (design, "The village", M4): a safe place the player walks
//! in between hunts. Three stations open the plan screen on a tab: the hunt
//! board on the squads, the workbench on the crafting, the longhouse on the
//! village's upgrades, gear and dead. The gate on the east edge is the way
//! out to the valley, and the trail at the valley's south-west corner is the
//! way back.
//!
//! The village keeps each squad's crew: its leader's name, its living
//! members and the leader's veterancy. The hunt's dead are counted when it
//! ends, a leader is the last of a squad to die, and on coming home the
//! squads refill from the village's population, which grows each hunt.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::stock::Stock;
use crate::{Carry, Event, Tuning, World, pt, rect_of, yd};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StationKind {
    /// The hunt board: the squads' plans.
    Board,
    /// The workbench: crafting.
    Bench,
    /// The longhouse: upgrades, gear and the dead.
    Longhouse,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Station {
    pub name: String,
    pub kind: StationKind,
    /// The mat the player stands on to use it, a rect in yards.
    pub area: [f32; 4],
}

/// What an upgrade does for each level of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    /// Every squad holds `by` more members.
    Members,
    /// Every squad has `by` more rule slots.
    Slots,
    /// The hunt can carry `by` more spears.
    Rack,
    /// The population grows by `by` more each hunt.
    Growth,
    /// The village fields `by` more squads (M7).
    Squads,
    /// `by` more teams of gatherers work while the hunt is out (M7).
    Gather,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Upgrade {
    pub name: String,
    pub effect: Effect,
    pub by: u32,
    /// The cost of each level, in order; its length is the most levels.
    pub costs: Vec<Stock>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VillageTuning {
    /// Where the player stands at the start of the game, and on coming home.
    pub start: [f32; 2],
    pub home: [f32; 2],
    /// The way out: walk into it to set out for the valley.
    pub gate: [f32; 4],
    /// Huts nobody walks through, rects in yards.
    pub huts: Vec<[f32; 4]>,
    pub fire: [f32; 2],
    pub stations: Vec<Station>,
    /// Yards from the valley's trail home that turn the hunt back.
    pub trail: f32,
    /// People at the start, who are not in a squad.
    pub population: u32,
    /// People the village grows by between hunts.
    pub growth: u32,
    /// Names for new leaders, in turn.
    pub names: Vec<String>,
    /// What one team of gatherers brings in while a hunt is out (M7), and
    /// the people at home a team takes.
    #[serde(default)]
    pub gather: Stock,
    #[serde(default = "two")]
    pub gatherers: u32,
    pub upgrades: Vec<Upgrade>,
}

fn two() -> u32 {
    2
}

/// A squad as the village keeps it between hunts.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Crew {
    pub leader: String,
    /// Living members, the leader among them.
    pub members: u32,
    /// Hunts the leader has come home from.
    pub veteran: u32,
}

/// What the player takes on a hunt, at most; the stock may hold less.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Loadout {
    pub spears: u32,
    pub nets: u32,
}

/// The village's size: 160 by 90 yards, one screen.
pub const SIZE: Vec2 = Vec2::new(160.0 * crate::YARD, 90.0 * crate::YARD);

/// The level of every upgrade with `effect`, times its `by`.
pub fn bonus(carry: &Carry, tuning: &Tuning, effect: Effect) -> u32 {
    tuning
        .village
        .upgrades
        .iter()
        .enumerate()
        .filter(|(_, u)| u.effect == effect)
        .map(|(i, u)| carry.upgrades.get(i).copied().unwrap_or(0) * u.by)
        .sum()
}

/// The squads the village fields now: the first this many of the roster.
pub fn fielded(carry: &Carry, tuning: &Tuning) -> usize {
    (tuning.squads.fielded + bonus(carry, tuning, Effect::Squads) as usize)
        .min(tuning.squads.roster.len())
}

/// What the village gathered while the hunt was out: a team's `gather` for
/// each team the upgrades allow and the people at home can make up.
pub fn gather(carry: &mut Carry, tuning: &Tuning) -> Stock {
    let teams = bonus(carry, tuning, Effect::Gather);
    let people = tuning.village.gatherers.max(1);
    let working = teams.min(carry.population / people);
    let mut got = Stock::default();
    for _ in 0..working {
        got.add(&tuning.village.gather);
    }
    carry.stock.add(&got);
    got
}

/// The most members squad `n` holds now.
pub fn size(carry: &Carry, tuning: &Tuning, n: usize) -> u32 {
    tuning.squads.roster.get(n).map_or(0, |r| r.members) + bonus(carry, tuning, Effect::Members)
}

/// Rule slots each squad has now.
pub fn slots(carry: &Carry, tuning: &Tuning) -> usize {
    tuning.squads.slots + bonus(carry, tuning, Effect::Slots) as usize
}

/// The most spears a hunt carries now.
pub fn carry_spears(carry: &Carry, tuning: &Tuning) -> u32 {
    tuning.stock.carry_spears + bonus(carry, tuning, Effect::Rack)
}

/// The spears and nets the next hunt takes: the gear, as far as the stock
/// and the most it may carry allow.
pub fn taken(carry: &Carry, tuning: &Tuning) -> (u32, u32) {
    let spears = carry
        .loadout
        .spears
        .min(carry_spears(carry, tuning))
        .min(carry.stock.spears);
    let nets = carry
        .loadout
        .nets
        .min(tuning.stock.carry_nets)
        .min(carry.stock.nets);
    (spears, nets)
}

/// Buys the next level of upgrade `n` from the stock, if there is one and
/// the stock has its cost.
pub fn upgrade(world: &mut World, n: usize, events: &mut Vec<Event>) -> bool {
    let Some(up) = world.tuning.village.upgrades.get(n).cloned() else {
        return false;
    };
    let carry = &mut world.carry;
    carry
        .upgrades
        .resize(world.tuning.village.upgrades.len(), 0);
    let level = carry.upgrades[n];
    let Some(cost) = up.costs.get(level as usize) else {
        return false;
    };
    if !carry.stock.take(cost) {
        return false;
    }
    carry.upgrades[n] += 1;
    if up.effect == Effect::Slots {
        let slots = slots(&world.carry, &world.tuning);
        for plan in &mut world.plan.squads {
            while plan.rules.len() < slots {
                plan.rules.push(crate::squads::Rule {
                    when: crate::squads::When::Never,
                    then: crate::squads::Then::Hold,
                });
            }
        }
    }
    if up.effect == Effect::Rack {
        world.carry.loadout.spears += up.by;
    }
    if up.effect == Effect::Squads {
        // The new squad's leader and members come from the people at home.
        world.plan.fielded = fielded(&world.carry, &world.tuning);
        fill(&mut world.carry, &world.tuning);
    }
    events.push(Event::Upgraded {
        upgrade: n as u32,
        level: level + 1,
    });
    true
}

/// The hunt's dead are counted: each crew keeps its living, a fallen leader
/// is named among the dead and the next name leads, and a leader who lived
/// is a hunt more of a veteran.
pub fn count_dead(world: &mut World, events: &mut Vec<Event>) {
    let names = world.tuning.village.names.clone();
    for squad in &world.squads {
        let Some(crew) = world.carry.crews.get_mut(squad.crew) else {
            continue;
        };
        let alive = squad.alive();
        let dead = crew.members.saturating_sub(alive);
        world.carry.fallen += dead;
        crew.members = alive;
        let leader_lived = squad.members.first().is_some_and(|m| m.alive);
        if leader_lived {
            crew.veteran += 1;
        } else {
            world.carry.fallen_leaders.push(crew.leader.clone());
            events.push(Event::LeaderFell {
                squad: squad.crew as u32,
            });
            if !names.is_empty() {
                let next = world.carry.next_name as usize % names.len();
                crew.leader = names[next].clone();
                world.carry.next_name += 1;
            }
            crew.veteran = 0;
        }
    }
}

/// Coming home: the village grows, and each squad refills from it up to its
/// size.
pub fn refill(carry: &mut Carry, tuning: &Tuning) -> u32 {
    carry.population += tuning.village.growth + bonus(carry, tuning, Effect::Growth);
    fill(carry, tuning)
}

/// Each squad the village fields takes on people from home up to its size.
pub fn fill(carry: &mut Carry, tuning: &Tuning) -> u32 {
    let mut took = 0;
    for n in 0..fielded(carry, tuning).min(carry.crews.len()) {
        let want = size(carry, tuning, n).saturating_sub(carry.crews[n].members);
        let take = want.min(carry.population);
        carry.population -= take;
        carry.crews[n].members += take;
        took += take;
    }
    took
}

/// The station whose mat the player stands on.
pub fn station_at(world: &World) -> Option<usize> {
    let p = world.player.pos;
    world
        .tuning
        .village
        .stations
        .iter()
        .position(|s| rect_of(s.area).contains(p))
}

fn blocked(world: &World, at: Vec2) -> bool {
    let r = crate::player::RADIUS;
    let out = at.x < r || at.y < r || at.x > SIZE.x - r || at.y > SIZE.y - r;
    out || world.tuning.village.huts.iter().any(|h| {
        let h = rect_of(*h);
        at.x > h.x - r && at.x < h.right() + r && at.y > h.y - r && at.y < h.bottom() + r
    })
}

/// One step in the village. Returns the station to open, or true in `out`
/// when the player walked out of the gate.
pub fn step(world: &mut World, input: &Input, pressed: &Input) -> Step {
    let mut dir = Vec2::ZERO;
    if input.left {
        dir.x -= 1.0;
    }
    if input.right {
        dir.x += 1.0;
    }
    if input.up {
        dir.y -= 1.0;
    }
    if input.down {
        dir.y += 1.0;
    }
    if dir != Vec2::ZERO {
        let dir = dir.normalized();
        world.player.aim = dir.angle();
        let speed = yd(world.tuning.player.walk) / 60.0;
        let p = world.player.pos;
        // Each axis alone, so the player slides along a hut.
        let x = p + vec2(dir.x * speed, 0.0);
        if !blocked(world, x) {
            world.player.pos = x;
        }
        let y = world.player.pos + vec2(0.0, dir.y * speed);
        if !blocked(world, y) {
            world.player.pos = y;
        }
    }
    if rect_of(world.tuning.village.gate).contains(world.player.pos) {
        return Step::Out;
    }
    if (pressed.start || pressed.a)
        && let Some(n) = station_at(world)
    {
        return Step::Open(n);
    }
    Step::Stay
}

pub enum Step {
    Stay,
    Open(usize),
    Out,
}

/// The tab of the plan screen a station opens.
pub fn tab_of(world: &World, station: usize) -> usize {
    let squads = world.plan.fielded;
    match world.tuning.village.stations[station].kind {
        StationKind::Board => 0,
        StationKind::Bench => squads,
        StationKind::Longhouse => squads + 1,
    }
}

/// The player is at the trail home in the valley.
pub fn at_trail(world: &World) -> bool {
    world.player.pos.distance(world.tuning.valley.home()) <= yd(world.tuning.village.trail)
}

/// Where the player is set down on coming home.
pub fn home(tuning: &Tuning) -> Vec2 {
    pt(tuning.village.home)
}

pub fn draw(world: &World, d: &mut DrawList) {
    let t = &world.tuning.village;
    let ink = Color::hex(0xe8e0c8);
    d.rect(Rect::new(0.0, 0.0, SIZE.x, SIZE.y), Color::hex(0x5c6a3a))
        .tag("village", 0);
    // The paths: from the fire to each station and the gate.
    let fire = pt(t.fire);
    let gate = rect_of(t.gate);
    let path = Color::hex(0x7a6a48).with_alpha(200);
    d.stroke(&[fire, gate.center()], 8.0, path)
        .tag("village_path", 0);
    for (i, s) in t.stations.iter().enumerate() {
        d.stroke(&[fire, rect_of(s.area).center()], 6.0, path)
            .tag("village_path", i as u32 + 1);
    }
    for (i, h) in t.huts.iter().enumerate() {
        let h = rect_of(*h);
        d.rect(h, Color::hex(0x8a6a42)).tag("hut", i as u32);
        d.rect(
            Rect::new(h.x - 2.0, h.y - 2.0, h.w + 4.0, h.h * 0.5),
            Color::hex(0xb89a5a),
        )
        .tag("hut", i as u32);
    }
    d.circle(fire, 7.0, Color::hex(0x4a3a2a)).tag("fire", 0);
    d.circle(fire, 4.0, Color::hex(0xe0802a)).tag("fire", 0);
    d.circle(fire, 2.0, Color::hex(0xf8d060)).tag("fire", 0);
    let here = station_at(world);
    for (i, s) in t.stations.iter().enumerate() {
        let r = rect_of(s.area);
        let on = here == Some(i);
        let mat = if on {
            Color::hex(0xc8a860)
        } else {
            Color::hex(0x9a8050)
        };
        d.rect(r, mat).tag("station", i as u32);
        d.rect_outline(r, Color::hex(0x3a2a1a))
            .tag("station", i as u32);
        d.text(vec2(r.x, r.y - 10.0), s.name.clone(), ink)
            .tag("station_name", i as u32);
    }
    d.rect(gate, Color::hex(0x7a6a48)).tag("gate", 0);
    for k in 0..2 {
        let y = if k == 0 { gate.y - 4.0 } else { gate.bottom() };
        d.rect(Rect::new(gate.x - 2.0, y, 6.0, 4.0), Color::hex(0x4a3420))
            .tag("gate", 0);
    }
    let to = format!(
        "To {} >",
        world.tuning.region_name(world.carry.region).to_lowercase()
    );
    let w = to.len() as f32 * 8.0;
    d.text(vec2(gate.x - w + 16.0, gate.y - 16.0), to, ink)
        .tag("gate_name", 0);
}

/// The line over the village: the people, and what the player can do here.
pub fn draw_hud(world: &World, d: &mut DrawList) {
    let ink = Color::hex(0xe8e0c8);
    let dim = Color::hex(0x8a8670);
    let c = &world.carry;
    d.rect(
        Rect::new(0.0, 0.0, SIZE.x, 26.0),
        Color::hex(0x101810).with_alpha(150),
    )
    .tag("hud", 0);
    let crews: Vec<String> = c
        .crews
        .iter()
        .enumerate()
        .map(|(n, k)| format!("{} {}/{}", k.leader, k.members, size(c, &world.tuning, n)))
        .collect();
    d.text(
        vec2(6.0, 4.0),
        format!(
            "The village: {} at home, {} fallen. Squads: {}.",
            c.population,
            c.fallen,
            crews.join(", ")
        ),
        ink,
    )
    .tag("village_line", 0);
    let help = match station_at(world) {
        Some(n) => format!(
            "Enter or Space: the {}.",
            world.tuning.village.stations[n].name.to_lowercase()
        ),
        None => "Walk to a mat and press Enter. The gate east leads out to hunt.".to_string(),
    };
    d.text(vec2(6.0, 15.0), help, dim).tag("village_help", 0);
}
