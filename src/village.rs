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

use crate::scenery;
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

impl Effect {
    /// What a level of it does, in words, for `by`.
    pub fn meaning(self, by: u32) -> String {
        let s = |one: &str, many: &str| {
            if by == 1 {
                one.to_string()
            } else {
                many.to_string()
            }
        };
        match self {
            Effect::Members => format!("Every squad takes {by} more {}.", s("hunter", "hunters")),
            Effect::Slots => format!("Every squad gets {by} more {}.", s("rule", "rules")),
            Effect::Rack => format!("A hunt can carry {by} more {}.", s("spear", "spears")),
            Effect::Growth => format!(
                "{by} more {} the village after each hunt.",
                s("person joins", "people join")
            ),
            Effect::Squads => format!("The hunt board fields {by} more {}.", s("squad", "squads")),
            Effect::Gather => format!(
                "{by} more {} materials while the hunt is out.",
                s("team gathers", "teams gather")
            ),
        }
    }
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
    let all = (tuning.squads.fielded + bonus(carry, tuning, Effect::Squads) as usize)
        .min(tuning.squads.roster.len());
    crate::intro::squad_cap(carry, tuning).map_or(all, |cap| all.min(cap))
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
        crate::intro::open_plan(&mut world.plan, &world.carry, &world.tuning);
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
        world.player.aim = dir.angle();
        let t = &world.tuning.player;
        let (straight, diagonal) = (yd(t.walk), yd(t.walk_diagonal));
        let delta = crate::player::beat_move(&mut world.player.beat, dir, straight, diagonal);
        let before = world.player.pos;
        // Each axis alone, so the player slides along a hut.
        let p = world.player.pos;
        let x = p + vec2(delta.x, 0.0);
        if !blocked(world, x) {
            world.player.pos = x;
        }
        let y = world.player.pos + vec2(0.0, delta.y);
        if !blocked(world, y) {
            world.player.pos = y;
        }
        let moved = world.player.pos.distance(before);
        world.player.walked = (world.player.walked + moved) % crate::player::WALK_CYCLE;
        world.player.moving = moved > 0.0 || (delta == Vec2::ZERO && world.player.moving);
    } else {
        world.player.beat = 0;
        world.player.moving = false;
    }
    if rect_of(world.tuning.village.gate).contains(world.player.pos) {
        return Step::Out;
    }
    if (pressed.start || pressed.a)
        && let Some(n) = station_at(world)
        && crate::intro::station_open(world, world.tuning.village.stations[n].kind)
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
    // The ground, its paths and the woods round the edge (src/terrain.rs).
    crate::terrain::draw_village(world, d);
    let fire = pt(t.fire);
    let gate = rect_of(t.gate);
    let huts: Vec<Rect> = t.huts.iter().map(|h| rect_of(*h)).collect();
    let mats: Vec<Rect> = t.stations.iter().map(|s| rect_of(s.area)).collect();
    let taken = |p: Vec2, m: f32| {
        huts.iter()
            .chain(mats.iter())
            .any(|r| Rect::new(r.x - m, r.y - m, r.w + m * 2.0, r.h + m * 2.0).contains(p))
            || p.distance(fire) < 60.0
    };
    // Things about the place: racks of drying hides, pots, a woodpile, a
    // skull on the hunt board.
    for (i, s) in t.stations.iter().enumerate() {
        let r = rect_of(s.area);
        prop(s.kind, r, i as u32, d);
    }
    for (i, at) in [[88.0, 20.0], [126.0, 60.0], [92.0, 74.0]]
        .iter()
        .enumerate()
    {
        let p = pt(*at);
        if !taken(p, 10.0) {
            rack(d, p, i as u32);
        }
    }
    for (i, h) in huts.iter().enumerate() {
        hut(d, *h, fire, i as u32);
    }
    campfire(d, fire, world.tick);
    let here = station_at(world);
    for (i, s) in t.stations.iter().enumerate() {
        let r = rect_of(s.area);
        // A station not open yet has its things about it, but no mat to stand
        // on and no name: the player meets it when there is a use for it.
        if !crate::intro::station_open(world, s.kind) {
            continue;
        }
        mat(d, r, here == Some(i), i as u32);
        d.text(vec2(r.x, r.y - 10.0), s.name.clone(), ink)
            .tag("station_name", i as u32);
    }
    // The gate: two carved posts where the trail leaves, a beam hung with
    // bones between them.
    let posts = [
        vec2(gate.x + 4.0, gate.y - 4.0),
        vec2(gate.x + 4.0, gate.bottom() + 4.0),
    ];
    d.stroke(
        &[posts[0] + vec2(3.0, 4.0), posts[1] + vec2(3.0, 4.0)],
        3.0,
        Color::hex(0x101410).with_alpha(80),
    )
    .tag("gate", 0);
    for p in posts {
        scenery::shadow(d, p + vec2(2.0, 2.0), 6.0, 4.0, 110);
    }
    d.stroke(&[posts[0], posts[1]], 3.0, Color::hex(0x4a3420))
        .tag("gate", 0);
    d.line(
        posts[0] + vec2(-1.0, 0.0),
        posts[1] + vec2(-1.0, 0.0),
        Color::hex(0x7a5a3a),
    )
    .tag("gate", 0);
    for k in 1..5 {
        let p = posts[0] + (posts[1] - posts[0]) * (k as f32 / 5.0);
        d.line(p, p + vec2(4.0, 1.0), Color::hex(0x8a7a5a))
            .tag("gate", 0);
        d.ellipse(p + vec2(5.0, 1.0), 1.6, 1.2, Color::hex(0xd8ccb0))
            .tag("gate", 0);
    }
    for p in posts {
        d.circle(p, 5.0, Color::hex(0x3a2818)).tag("gate", 0);
        d.circle(p, 4.0, Color::hex(0x6a4a2a)).tag("gate", 0);
        d.ellipse(p + vec2(-0.5, -0.8), 3.0, 2.2, Color::hex(0xd8ccb0))
            .tag("gate", 0);
        d.circle(p + vec2(-1.5, -1.0), 0.7, Color::hex(0x2a1a10))
            .tag("gate", 0);
        d.circle(p + vec2(0.8, -1.0), 0.7, Color::hex(0x2a1a10))
            .tag("gate", 0);
    }
    let to = format!(
        "To {} >",
        world.tuning.region_name(world.carry.region).to_lowercase()
    );
    let w = to.len() as f32 * 8.0;
    let at = vec2(gate.x - w + 8.0, gate.y - 16.0);
    d.round_rect(
        Rect::new(at.x - 3.0, at.y - 3.0, w + 4.0, 13.0),
        3.0,
        Color::hex(0x101810).with_alpha(120),
    )
    .tag("gate_name", 0);
    d.text(at, to, ink).tag("gate_name", 0);
}

/// The hut sprites drawn, by their size in pixels (art/village_art.py).
const HUTS: [(&str, f32, f32); 4] = [
    ("hut_64x48", 64.0, 48.0),
    ("hut_72x48", 72.0, 48.0),
    ("hut_80x48", 80.0, 48.0),
    ("longhouse_104x40", 104.0, 40.0),
];

/// A hut seen from above, the sprite nearest its size, with its door on the
/// side that faces the fire. A long hut is the longhouse.
fn hut(d: &mut DrawList, r: Rect, fire: Vec2, id: u32) {
    let c = r.center();
    let long = r.w > r.h * 1.8;
    let (name, w, h) = HUTS
        .iter()
        .filter(|(n, ..)| n.starts_with("longhouse") == long)
        .min_by(|a, b| {
            let da = (a.1 - r.w - 4.0).abs() + (a.2 - r.h).abs();
            let db = (b.1 - r.w - 4.0).abs() + (b.2 - r.h).abs();
            da.total_cmp(&db)
        })
        .copied()
        .unwrap_or(HUTS[0]);
    let to = fire - c;
    let door = if to.x.abs() * h > to.y.abs() * w {
        vec2(c.x + (w / 2.0 + 1.0) * to.x.signum(), c.y)
    } else {
        vec2(c.x, c.y + (h / 2.0 + 1.0) * to.y.signum())
    };
    d.ellipse(c + vec2(5.0, 6.0), w / 2.0, h / 2.0, Color::BLACK)
        .blend(Blend::Darker)
        .tag("hut", id);
    d.sprite(name, c).tag("hut", id);
    d.sprite("hut_door", door).tag("hut", id);
}

/// The fire, its flames turning over, and its warm glow on the ground.
fn campfire(d: &mut DrawList, at: Vec2, tick: u32) {
    d.ellipse(at, 34.0, 28.0, Color::hex(0xe0902a).with_alpha(28))
        .tag("fire", 0);
    d.ellipse(at + vec2(2.0, 3.0), 13.0, 9.0, Color::BLACK)
        .blend(Blend::Darker)
        .tag("fire", 0);
    d.sprite("campfire", at)
        .frame((tick / 8) % 3)
        .tag("fire", 0);
    // Smoke: puffs that rise, drift and thin out, each on its own beat.
    const PUFFS: u32 = 7;
    const RISE: u32 = 150;
    for k in 0..PUFFS {
        let age = (tick + k * RISE / PUFFS) % RISE;
        let t = age as f32 / RISE as f32;
        let sway = engine::trig::sin(t * 5.0 + k as f32 * 1.7) * 3.0 * t;
        let pos = at + vec2(sway + t * 14.0, -6.0 - t * 46.0);
        let r = 2.0 + t * 6.0;
        let alpha = (70.0 * (1.0 - t) * (t * 6.0).min(1.0)) as u8;
        d.circle(pos, r, Color::hex(0xd8d4cc).with_alpha(alpha))
            .tag("smoke", k);
    }
}

/// A station's mat: woven reeds, brighter while the player stands on it.
fn mat(d: &mut DrawList, r: Rect, on: bool, id: u32) {
    let (base, weave) = if on {
        (Color::hex(0xc8a860), Color::hex(0xe0c47a))
    } else {
        (Color::hex(0x9a8050), Color::hex(0xb09460))
    };
    if on {
        d.round_rect(
            Rect::new(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 6.0),
            4.0,
            Color::hex(0xf0c850).with_alpha(70),
        )
        .tag("station", id);
    }
    d.round_rect(r, 2.0, base).tag("station", id);
    let mut x = r.x + 3.0;
    while x < r.right() - 2.0 {
        d.line(vec2(x, r.y + 2.0), vec2(x, r.bottom() - 3.0), weave)
            .tag("station", id);
        x += 4.0;
    }
    let mut y = r.y + 4.0;
    while y < r.bottom() - 2.0 {
        d.line(
            vec2(r.x + 2.0, y),
            vec2(r.right() - 3.0, y),
            base.with_alpha(220),
        )
        .tag("station", id);
        y += 6.0;
    }
    d.rect_outline(r, Color::hex(0x3a2a1a)).tag("station", id);
}

/// What stands by a station's mat: the hunt board's hide with its marks and
/// a skull, the workbench's stump and woodpile, the longhouse's drum.
fn prop(kind: StationKind, r: Rect, id: u32, d: &mut DrawList) {
    let wood = Color::hex(0x5a3e24);
    match kind {
        StationKind::Board => {
            // A hide stretched on a frame of two posts, east of the mat.
            let x = r.right() + 6.0;
            let top = r.y - 2.0;
            scenery::shadow(d, vec2(x + 10.0, r.bottom()), 12.0, 3.0, 100);
            for px in [x, x + 20.0] {
                d.rect(Rect::new(px, top - 4.0, 3.0, r.h + 8.0), wood)
                    .tag("prop", id);
            }
            d.rect(Rect::new(x + 2.0, top, 19.0, r.h), Color::hex(0xc8b48a))
                .tag("prop", id);
            d.rect_outline(Rect::new(x + 2.0, top, 19.0, r.h), Color::hex(0x7a6448))
                .tag("prop", id);
            // A raptor marked on it, and three strokes for three squads.
            let m = vec2(x + 11.0, top + r.h * 0.45);
            let mark = Color::hex(0x7a2e1e);
            d.stroke(
                &[
                    m + vec2(-6.0, 3.0),
                    m + vec2(-1.0, 0.0),
                    m + vec2(4.0, -1.0),
                    m + vec2(6.0, -4.0),
                ],
                1.5,
                mark,
            )
            .tag("prop", id);
            d.line(m + vec2(0.0, 0.0), m + vec2(-1.0, 4.0), mark)
                .tag("prop", id);
            d.line(m + vec2(3.0, -1.0), m + vec2(3.0, 3.0), mark)
                .tag("prop", id);
            for k in 0..3 {
                let p = vec2(x + 6.0 + k as f32 * 4.0, top + r.h - 6.0);
                d.line(p, p + vec2(0.0, 3.0), Color::hex(0x2a1e14))
                    .tag("prop", id);
            }
            // A horned skull at its foot.
            let s = vec2(x + 30.0, r.bottom() - 4.0);
            scenery::shadow(d, s, 6.0, 3.0, 90);
            d.ellipse(s, 6.0, 4.0, Color::hex(0xd8ccb0)).tag("prop", id);
            d.ellipse(s + vec2(3.0, 0.0), 2.5, 2.0, Color::hex(0xb8ac90))
                .tag("prop", id);
            d.circle(s + vec2(-2.0, -1.0), 1.0, Color::hex(0x2a1e14))
                .tag("prop", id);
            d.stroke(
                &[s + vec2(-4.0, -3.0), s + vec2(-6.0, -8.0)],
                1.5,
                Color::hex(0xe8e0c8),
            )
            .tag("prop", id);
            d.stroke(
                &[s + vec2(-1.0, -3.5), s + vec2(0.0, -8.0)],
                1.5,
                Color::hex(0xe8e0c8),
            )
            .tag("prop", id);
        }
        StationKind::Bench => {
            // A stump with a stone axe in it, and a woodpile, west of the mat.
            let s = vec2(r.x - 12.0, r.center().y - 2.0);
            scenery::shadow(d, s, 7.0, 5.0, 110);
            d.circle(s, 6.0, Color::hex(0x4a3420)).tag("prop", id);
            d.circle(s, 5.0, Color::hex(0x9a7a52)).tag("prop", id);
            d.stroke(&ring(s, 3.0), 1.0, Color::hex(0x7a5a3a))
                .closed()
                .tag("prop", id);
            d.stroke(&[s + vec2(-1.0, 0.0), s + vec2(7.0, -6.0)], 1.5, wood)
                .tag("prop", id);
            d.ellipse(s + vec2(-1.0, 0.5), 2.5, 1.5, Color::hex(0x8a8a86))
                .tag("prop", id);
            let pile = vec2(r.x - 18.0, r.bottom() + 8.0);
            scenery::shadow(d, pile + vec2(2.0, 0.0), 10.0, 4.0, 100);
            for k in 0..5 {
                let y = pile.y - (k / 2) as f32 * 3.0;
                let x = pile.x + (k % 2) as f32 * 2.0 + (k / 2) as f32;
                d.stroke(
                    &[vec2(x - 8.0, y), vec2(x + 8.0, y)],
                    3.0,
                    Color::hex(0x6a4a2a),
                )
                .tag("prop", id);
                d.circle(vec2(x + 8.0, y), 1.5, Color::hex(0xb09060))
                    .tag("prop", id);
            }
        }
        StationKind::Longhouse => {
            // A drum on a stand and a spear rack by the longhouse's door.
            let s = vec2(r.right() + 10.0, r.center().y);
            scenery::shadow(d, s, 6.0, 4.0, 100);
            d.circle(s, 5.5, Color::hex(0x4a3420)).tag("prop", id);
            d.circle(s, 4.5, Color::hex(0xd0bc90)).tag("prop", id);
            d.circle(s + vec2(-1.0, -1.0), 1.5, Color::hex(0xe8dcb4))
                .tag("prop", id);
            let x = r.x - 10.0;
            d.rect(Rect::new(x - 6.0, r.y + 2.0, 12.0, 2.0), wood)
                .tag("prop", id);
            for k in 0..4 {
                let px = x - 5.0 + k as f32 * 3.4;
                d.line(
                    vec2(px, r.y - 6.0),
                    vec2(px, r.y + 10.0),
                    Color::hex(0x8a6a42),
                )
                .tag("prop", id);
                d.circle(vec2(px, r.y - 6.0), 0.8, Color::hex(0xb0aca0))
                    .tag("prop", id);
            }
        }
    }
}

/// A rack of hides and meat drying between two posts.
fn rack(d: &mut DrawList, at: Vec2, id: u32) {
    d.ellipse(at + vec2(2.0, 5.0), 12.0, 3.0, Color::BLACK)
        .blend(Blend::Darker)
        .tag("rack", id);
    d.sprite("rack", at).frame(id % 2).tag("rack", id);
}

fn ring(at: Vec2, r: f32) -> Vec<Vec2> {
    (0..10)
        .map(|i| at + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 10.0) * r)
        .collect()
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
    // The squads the village fields, each with its people and its most.
    let crews: Vec<String> = c
        .crews
        .iter()
        .enumerate()
        .take(world.plan.fielded)
        .map(|(n, k)| format!("{} {}/{}", k.leader, k.members, size(c, &world.tuning, n)))
        .collect();
    // On the opening hunts' ladder, the next hunt; its squads once there are
    // any. After it, the people.
    let line = if let Some(hunt) = world.opening() {
        let mut line = format!("Next hunt: {}", hunt.name);
        if !crews.is_empty() {
            line.push_str(&format!(". Squads: {}", crews.join(", ")));
        }
        line
    } else {
        let mut line = format!("{} at home", c.population);
        if c.fallen > 0 {
            line.push_str(&format!(", {} fallen", c.fallen));
        }
        line.push_str(&format!(". Squads: {}", crews.join(", ")));
        line
    };
    d.text(vec2(6.0, 4.0), line, ink).tag("village_line", 0);
    let help = match station_at(world)
        .filter(|n| crate::intro::station_open(world, world.tuning.village.stations[*n].kind))
    {
        Some(n) => {
            let s = &world.tuning.village.stations[n];
            format!("{{start}}: the {}.", s.name.to_lowercase())
        }
        // The ladder's own line says what the hunt is for.
        None if world.opening().is_some() => world
            .opening()
            .map(|h| crate::hud::capital(&h.goal))
            .unwrap_or_default(),
        None if c.lessons.now(crate::intro::VILLAGE).is_some() => String::new(),
        None => "Walk to a mat and press {start}. The east gate leads out to hunt.".to_string(),
    };
    d.text(vec2(6.0, 15.0), help, dim).tag("village_help", 0);
}
