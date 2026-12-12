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
    let all = Rect::new(0.0, 0.0, SIZE.x, SIZE.y);
    // Grass, and the earth trodden bare round the fire.
    d.rect(all, Color::hex(0x52632f)).tag("village", 0);
    d.noise(
        all,
        &[
            Color::hex(0x4a5a2c),
            Color::hex(0x52632f),
            Color::hex(0x5a6a34),
            Color::hex(0x617238),
        ],
        22,
        3,
    )
    .octaves(2)
    .tag("village", 0);
    let fire = pt(t.fire);
    let gate = rect_of(t.gate);
    d.ellipse(fire, 92.0, 66.0, Color::hex(0x6a5a3c).with_alpha(70))
        .tag("village", 1);
    d.ellipse(fire, 70.0, 50.0, Color::hex(0x6e5c3c).with_alpha(120))
        .tag("village", 1);
    // Grass tufts and small stones where nothing stands.
    let huts: Vec<Rect> = t.huts.iter().map(|h| rect_of(*h)).collect();
    let mats: Vec<Rect> = t.stations.iter().map(|s| rect_of(s.area)).collect();
    let taken = |p: Vec2, m: f32| {
        huts.iter()
            .chain(mats.iter())
            .any(|r| Rect::new(r.x - m, r.y - m, r.w + m * 2.0, r.h + m * 2.0).contains(p))
            || p.distance(fire) < 60.0
    };
    let mut y = 0;
    while y < SIZE.y as i32 {
        let mut x = 0;
        while x < SIZE.x as i32 {
            let h = scenery::hash(x, y, 7);
            let p = vec2(
                x as f32 + scenery::unit(h, 1) * 16.0,
                y as f32 + scenery::unit(h, 2) * 16.0,
            );
            if !taken(p, 6.0) {
                match h % 100 {
                    0..=17 => scenery::tuft(d, p, h, Color::hex(0x3e5026), Color::hex(0x6e8440)),
                    18..=19 => {
                        scenery::stone(d, p, 1.5, &[Color::hex(0x6e6a5e), Color::hex(0x8e8a7c)])
                    }
                    20..=21 => {
                        for k in 0..3 {
                            let q = p + vec2(
                                scenery::unit(h, k + 30) * 5.0,
                                scenery::unit(h, k + 40) * 4.0,
                            );
                            d.circle(q, 0.6, Color::hex(0xe0c860));
                        }
                    }
                    _ => {}
                }
            }
            x += 16;
        }
        y += 16;
    }
    // The paths: from the fire to each station and out of the gate.
    let path = [Color::hex(0x5e4e34), Color::hex(0x8a7652)];
    scenery::trail(
        d,
        &[fire, gate.center(), vec2(SIZE.x, gate.center().y)],
        9.0,
        &path,
    );
    for s in &t.stations {
        scenery::trail(d, &[fire, rect_of(s.area).center()], 7.0, &path);
    }
    // The edge: trees and brush all round, open where the trail goes out.
    edge(gate, d);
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
    campfire(d, fire);
    let here = station_at(world);
    for (i, s) in t.stations.iter().enumerate() {
        let r = rect_of(s.area);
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

/// Trees and brush along the village's edge, open at the gate.
fn edge(gate: Rect, d: &mut DrawList) {
    let leaf = [
        Color::hex(0x1e3018),
        Color::hex(0x2c4622),
        Color::hex(0x4a6a32),
    ];
    let mut spots = Vec::new();
    let mut x = 0.0;
    while x <= SIZE.x {
        spots.push(vec2(x, 0.0));
        spots.push(vec2(x, SIZE.y));
        x += 26.0;
    }
    let mut y = 26.0;
    while y < SIZE.y {
        spots.push(vec2(0.0, y));
        let open = y > gate.y - 22.0 && y < gate.bottom() + 22.0;
        if !open {
            spots.push(vec2(SIZE.x, y));
        }
        y += 26.0;
    }
    for p in &spots {
        let h = scenery::hash(p.x as i32, p.y as i32, 13);
        let jitter = vec2(
            (scenery::unit(h, 1) - 0.5) * 10.0,
            (scenery::unit(h, 2) - 0.5) * 10.0,
        );
        let size = 12.0 + scenery::unit(h, 3) * 8.0;
        scenery::shrub(d, *p + jitter, size, h, &leaf);
    }
}

/// A hut seen from above: its thatch, its smoke hole, and its door toward
/// the fire. A long hut is the longhouse, with a ridge down its length.
fn hut(d: &mut DrawList, r: Rect, fire: Vec2, id: u32) {
    let c = r.center();
    let thatch = [
        Color::hex(0x5e4628),
        Color::hex(0x8a6a3c),
        Color::hex(0xa8864c),
        Color::hex(0xc0a060),
    ];
    // The door, on the side that faces the fire.
    let to = fire - c;
    let door = if to.x.abs() * r.h > to.y.abs() * r.w {
        vec2(if to.x > 0.0 { r.right() } else { r.x }, c.y)
    } else {
        vec2(c.x, if to.y > 0.0 { r.bottom() } else { r.y })
    };
    let shade = Color::hex(0x101410).with_alpha(90);
    if r.w > r.h * 1.8 {
        d.round_rect(
            Rect::new(r.x + 4.0, r.y + 5.0, r.w + 2.0, r.h + 2.0),
            8.0,
            shade,
        )
        .tag("hut", id);
        let roof = Rect::new(r.x - 2.0, r.y - 2.0, r.w + 4.0, r.h + 4.0);
        d.round_rect(roof, 8.0, thatch[0]).tag("hut", id);
        d.round_rect(
            Rect::new(roof.x + 1.5, roof.y + 1.5, roof.w - 3.0, roof.h - 3.0),
            7.0,
            thatch[1],
        )
        .tag("hut", id);
        // The north half catches the light.
        d.round_rect(
            Rect::new(roof.x + 2.0, roof.y + 2.0, roof.w - 4.0, roof.h * 0.5 - 2.0),
            6.0,
            thatch[2],
        )
        .tag("hut", id);
        let mut x = roof.x + 5.0;
        while x < roof.right() - 4.0 {
            d.line(
                vec2(x, roof.y + 2.0),
                vec2(x - 1.0, c.y),
                thatch[1].with_alpha(160),
            )
            .tag("hut", id);
            d.line(
                vec2(x, c.y + 1.0),
                vec2(x + 1.0, roof.bottom() - 2.0),
                thatch[0].with_alpha(160),
            )
            .tag("hut", id);
            x += 4.0;
        }
        d.stroke(
            &[vec2(roof.x + 4.0, c.y), vec2(roof.right() - 4.0, c.y)],
            2.0,
            thatch[3],
        )
        .tag("hut", id);
        for k in [0.25, 0.75] {
            d.circle(vec2(roof.x + roof.w * k, c.y), 2.0, Color::hex(0x2a1e14))
                .tag("hut", id);
        }
    } else {
        let (rx, ry) = (r.w / 2.0 + 2.0, r.h / 2.0 + 2.0);
        d.ellipse(c + vec2(5.0, 6.0), rx, ry, shade).tag("hut", id);
        d.ellipse(c, rx, ry, thatch[0]).tag("hut", id);
        d.ellipse(c, rx - 1.5, ry - 1.5, thatch[1]).tag("hut", id);
        d.ellipse(
            c - vec2(rx * 0.12, ry * 0.15),
            rx * 0.72,
            ry * 0.68,
            thatch[2],
        )
        .tag("hut", id);
        // Straw laid from the peak down.
        for k in 0..16 {
            let a = k as f32 * std::f32::consts::TAU / 16.0;
            let dir = Vec2::from_angle(a);
            let color = if dir.x + dir.y < 0.0 {
                thatch[3]
            } else {
                thatch[0]
            };
            d.line(
                c + vec2(dir.x * rx * 0.3, dir.y * ry * 0.3),
                c + vec2(dir.x * (rx - 2.0), dir.y * (ry - 2.0)),
                color.with_alpha(150),
            )
            .tag("hut", id);
        }
        d.ellipse(c - vec2(1.0, 1.0), rx * 0.2, ry * 0.22, thatch[3])
            .tag("hut", id);
        d.circle(c, 2.0, Color::hex(0x2a1e14)).tag("hut", id);
    }
    // The doorway, with a hide hung half over it.
    d.ellipse(door, 4.5, 3.5, Color::hex(0x1e140c))
        .tag("hut", id);
    d.ellipse(door + vec2(-1.5, -0.5), 2.5, 2.5, Color::hex(0x8a6a4a))
        .tag("hut", id);
}

/// The fire: a ring of stones, burning wood, its glow, and logs to sit on.
fn campfire(d: &mut DrawList, at: Vec2) {
    d.ellipse(at, 34.0, 28.0, Color::hex(0xe0902a).with_alpha(28))
        .tag("fire", 0);
    for k in 0..3 {
        let a = 0.6 + k as f32 * 2.1;
        let p = at + Vec2::from_angle(a) * 22.0;
        let side = Vec2::from_angle(a).perpendicular() * 6.0;
        d.stroke(
            &[p - side + vec2(1.0, 2.0), p + side + vec2(1.0, 2.0)],
            4.0,
            Color::hex(0x101410).with_alpha(90),
        )
        .tag("fire", 0);
        d.stroke(&[p - side, p + side], 4.0, Color::hex(0x6a4a2a))
            .tag("fire", 0);
        d.stroke(&[p - side, p + side], 1.2, Color::hex(0x8a6a42))
            .tag("fire", 0);
    }
    d.circle(at, 8.0, Color::hex(0x2a201a)).tag("fire", 0);
    for k in 0..9 {
        let p = at + Vec2::from_angle(k as f32 * std::f32::consts::TAU / 9.0) * 8.5;
        d.ellipse(p, 2.2, 1.8, Color::hex(0x6e6a60)).tag("fire", 0);
        d.ellipse(p - vec2(0.6, 0.6), 1.0, 0.8, Color::hex(0x9a968a))
            .tag("fire", 0);
    }
    d.stroke(
        &[at + vec2(-5.0, -3.0), at + vec2(5.0, 3.0)],
        2.5,
        Color::hex(0x3a2818),
    )
    .tag("fire", 0);
    d.stroke(
        &[at + vec2(-5.0, 3.0), at + vec2(5.0, -3.0)],
        2.5,
        Color::hex(0x3a2818),
    )
    .tag("fire", 0);
    d.circle(at, 4.0, Color::hex(0xe0802a)).tag("fire", 0);
    d.circle(at + vec2(-0.5, -0.5), 2.0, Color::hex(0xf8d060))
        .tag("fire", 0);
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
    let wood = Color::hex(0x5a3e24);
    scenery::shadow(d, at + vec2(2.0, 4.0), 13.0, 3.0, 100);
    d.stroke(&[at - vec2(12.0, 0.0), at + vec2(12.0, 0.0)], 1.5, wood)
        .tag("rack", id);
    for x in [-12.0, 12.0] {
        d.circle(at + vec2(x, 0.0), 1.8, wood).tag("rack", id);
    }
    let hides = [
        Color::hex(0xb89a6a),
        Color::hex(0x9a5a42),
        Color::hex(0xc8b080),
    ];
    for (k, hide) in hides.iter().enumerate() {
        let x = -7.0 + k as f32 * 7.0;
        let h = 4.0 + (k % 2) as f32 * 2.0;
        d.round_rect(Rect::new(at.x + x - 2.5, at.y, 5.0, h), 1.5, *hide)
            .tag("rack", id);
    }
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
