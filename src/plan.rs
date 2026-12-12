//! The plan screen: before the hunt, where each squad stands and its rules
//! (design, "Squads"). A tab row picks the squad (or 1 to 3); up and down pick
//! a row, left and right change it, Shift with up or down moves a rule up or
//! down the list, and Space or Enter on Start begins the hunt. The mouse does
//! the same: a click on a tab picks the squad, on a value changes it (its left
//! half back, its right half on), on a spot of the map stands the squad there.
//! The plan stays from one hunt to the next.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::squads::{Rule, SquadPlan, SquadsTuning, Then, When};
use crate::{World, pt, rect_of};

/// Every squad's plan, the squad shown, and the row picked.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Plan {
    pub squads: Vec<SquadPlan>,
    pub tab: usize,
    pub row: usize,
}

/// The row of the squad tabs.
pub const TAB_ROW: usize = 0;
/// The row of the squad's spot.
pub const SPOT_ROW: usize = 1;

impl Plan {
    /// The roster's plans, each with `slots` rules: the roster's own, then
    /// "never, hold" to fill.
    pub fn new(tuning: &SquadsTuning) -> Plan {
        let squads = tuning
            .roster
            .iter()
            .map(|r| {
                let mut plan = r.plan.clone();
                plan.rules.truncate(tuning.slots);
                while plan.rules.len() < tuning.slots {
                    plan.rules.push(Rule {
                        when: When::Never,
                        then: Then::Hold,
                    });
                }
                plan
            })
            .collect();
        Plan {
            squads,
            tab: 0,
            row: TAB_ROW,
        }
    }

    /// The plan of the squad shown.
    pub fn shown(&self) -> Option<&SquadPlan> {
        self.squads.get(self.tab)
    }

    /// Rows: the tabs, the spot, two for each rule, then Start.
    pub fn rows(&self) -> usize {
        2 + self.shown().map_or(0, |p| p.rules.len()) * 2 + 1
    }

    pub fn on_start(&self) -> bool {
        self.row + 1 == self.rows()
    }

    /// The rule a row is part of, and whether it is the rule's action.
    pub fn rule_of(&self, row: usize) -> Option<(usize, bool)> {
        let rules = self.shown()?.rules.len();
        (row >= 2 && row < 2 + rules * 2).then(|| ((row - 2) / 2, !(row - 2).is_multiple_of(2)))
    }
}

/// The conditions the screen offers, in order.
pub fn whens(tuning: &SquadsTuning) -> Vec<When> {
    let mut list = vec![When::Never, When::Horn];
    list.extend(tuning.near.iter().map(|n| When::Near(n.round() as u32)));
    list.extend(tuning.near.iter().map(|n| When::Approach(n.round() as u32)));
    list.extend(tuning.wounded.iter().map(|n| When::Wounded(*n)));
    list.push(When::Lost);
    list
}

fn cycle<T: PartialEq + Copy>(list: &[T], now: T, by: i32) -> T {
    let at = list.iter().position(|x| *x == now).unwrap_or(0) as i32;
    let n = list.len() as i32;
    list[(at + by).rem_euclid(n) as usize]
}

/// Changes the value on `row` by `by`.
fn change(world: &mut World, row: usize, by: i32) {
    let tuning = world.tuning.squads.clone();
    let plan = &mut world.plan;
    let squads = plan.squads.len().max(1) as i32;
    if row == TAB_ROW {
        plan.tab = (plan.tab as i32 + by).rem_euclid(squads) as usize;
        return;
    }
    let pick = plan.rule_of(row);
    let Some(squad) = plan.squads.get_mut(plan.tab) else {
        return;
    };
    if row == SPOT_ROW {
        let n = tuning.spots.len().max(1) as i32;
        squad.spot = (squad.spot as i32 + by).rem_euclid(n) as usize;
    } else if let Some((rule, then)) = pick {
        let rule = &mut squad.rules[rule];
        if then {
            rule.then = cycle(&Then::ALL, rule.then, by);
        } else {
            rule.when = cycle(&whens(&tuning), rule.when, by);
        }
    }
}

/// Where row `i` is drawn.
fn row_y(i: usize) -> f32 {
    if i == TAB_ROW {
        58.0
    } else {
        100.0 + (i - 1) as f32 * 20.0
    }
}

/// The squad tabs' left edges and width.
fn tab_x(n: usize) -> f32 {
    40.0 + n as f32 * 190.0
}
const TAB_W: f32 = 180.0;
const VALUE_X: f32 = 200.0;

/// The mini-map: the valley at this many pixels a yard, from this corner.
const MAP_SCALE: f32 = 0.6;
const MAP_AT: Vec2 = Vec2 { x: 482.0, y: 254.0 };

fn on_map(at: [f32; 2]) -> Vec2 {
    MAP_AT + pt(at) * (MAP_SCALE / crate::YARD)
}

/// One step of the plan screen. True when the hunt should start.
pub fn step(world: &mut World, input: &Input, pressed: &Input) -> bool {
    let rows = world.plan.rows();
    for n in 0..world.plan.squads.len().min(9) {
        if pressed.digit(n + 1) {
            world.plan.tab = n;
        }
    }
    let rule = world.plan.rule_of(world.plan.row);
    if input.shift && (pressed.up || pressed.down) {
        // Shift moves the picked rule, and the cursor with it.
        if let Some((n, then)) = rule {
            let by = if pressed.up { -1 } else { 1 };
            let tab = world.plan.tab;
            if let Some(squad) = world.plan.squads.get_mut(tab) {
                let to = squad.move_rule(n, by);
                world.plan.row = 2 + to * 2 + usize::from(then);
            }
        }
    } else {
        if pressed.up {
            world.plan.row = (world.plan.row + rows - 1) % rows;
        }
        if pressed.down {
            world.plan.row = (world.plan.row + 1) % rows;
        }
    }
    let by = i32::from(pressed.right) - i32::from(pressed.left);
    if by != 0 {
        change(world, world.plan.row, by);
    }
    let mut start = pressed.start || (pressed.a && world.plan.on_start());
    if pressed.mouse_left
        && let Some((x, y)) = input.pointer
    {
        start |= click(world, vec2(x as f32, y as f32));
    }
    world.plan.row = world.plan.row.min(world.plan.rows() - 1);
    start
}

/// A click at `p`. True when it was on Start.
fn click(world: &mut World, p: Vec2) -> bool {
    // A spot on the map.
    let spot = world
        .tuning
        .squads
        .spots
        .iter()
        .position(|s| on_map(s.at).distance(p) <= 6.0);
    if let Some(spot) = spot {
        let tab = world.plan.tab;
        if let Some(squad) = world.plan.squads.get_mut(tab) {
            squad.spot = spot;
            world.plan.row = SPOT_ROW;
        }
        return false;
    }
    let rows = world.plan.rows();
    let Some(row) = (0..rows).find(|i| p.y >= row_y(*i) - 3.0 && p.y < row_y(*i) + 17.0) else {
        return false;
    };
    world.plan.row = row;
    if row == TAB_ROW {
        if let Some(n) =
            (0..world.plan.squads.len()).find(|n| p.x >= tab_x(*n) && p.x < tab_x(*n) + TAB_W)
        {
            world.plan.tab = n;
        }
        return false;
    }
    if row + 1 == rows {
        return true;
    }
    if p.x >= VALUE_X {
        let text = value_text(world, row);
        let middle = VALUE_X + (text.len() as f32 + 4.0) * 8.0;
        change(world, row, if p.x < middle { -1 } else { 1 });
    }
    false
}

/// The value shown on a row of the squad shown.
fn value_text(world: &World, row: usize) -> String {
    let plan = &world.plan;
    let Some(squad) = plan.shown() else {
        return String::new();
    };
    if row == SPOT_ROW {
        return world
            .tuning
            .squads
            .spots
            .get(squad.spot)
            .map(|s| s.name.clone())
            .unwrap_or_default();
    }
    match plan.rule_of(row) {
        Some((n, false)) => squad.rules[n].when.label(),
        Some((n, true)) => squad.rules[n].then.label().to_string(),
        None => String::new(),
    }
}

/// The traps a squad of `members` standing at `spot` could spring.
fn traps_in_reach(world: &World, spot: usize, members: u32) -> Vec<String> {
    let at = crate::squads::spot_at(&world.tuning.squads, spot);
    let range = crate::yd(world.tuning.squads.trap_range);
    world
        .tuning
        .traps
        .iter()
        .filter(|t| t.crew <= members && pt(t.at).distance(at) <= range)
        .map(|t| t.name.clone())
        .collect()
}

/// Each squad's color, on the map and its tab.
pub fn squad_color(n: usize) -> Color {
    match n % 3 {
        0 => Color::hex(0x6a9ac0),
        1 => Color::hex(0xc08a5a),
        _ => Color::hex(0x8ac06a),
    }
}

/// The plan screen.
pub fn draw(world: &World, d: &mut DrawList) {
    let plan = &world.plan;
    let tuning = &world.tuning.squads;
    let ink = Color::hex(0xe8e0c8);
    let dim = Color::hex(0x8a8670);
    let pick = Color::hex(0xf0c850);
    d.text_scaled(vec2(40.0, 20.0), "THE PLAN", 3, ink)
        .tag("plan_title", 0);
    // The squad tabs.
    for (n, roster) in tuning.roster.iter().enumerate() {
        let on = n == plan.tab;
        let x = tab_x(n);
        let text = format!("{} {} ({})", n + 1, roster.leader, roster.members);
        let color = if on { pick } else { dim };
        d.text_scaled(vec2(x, row_y(TAB_ROW)), text, 2, color)
            .tag("plan_tab", n as u32);
        let line = if on {
            squad_color(n)
        } else {
            dim.with_alpha(80)
        };
        d.rect(Rect::new(x, row_y(TAB_ROW) + 18.0, TAB_W - 10.0, 2.0), line)
            .tag("plan_tab", n as u32);
    }
    if plan.row == TAB_ROW {
        d.text_scaled(vec2(20.0, row_y(TAB_ROW)), ">", 2, pick)
            .tag("plan_cursor", 0);
    }
    let Some(squad) = plan.shown() else { return };
    let members = tuning.roster.get(plan.tab).map_or(0, |r| r.members);
    let traps = traps_in_reach(world, squad.spot, members);
    let note = if traps.is_empty() {
        format!("A squad of {members}. No trap it can spring from here.")
    } else {
        format!(
            "A squad of {members}. From here it can spring: {}.",
            traps.join(", ")
        )
    };
    d.text(vec2(44.0, 84.0), note, dim).tag("plan_reach", 0);
    let rows = plan.rows();
    for i in 1..rows {
        let y = row_y(i);
        let on = i == plan.row;
        let label = if i == SPOT_ROW {
            "Stand at".to_string()
        } else if let Some((n, then)) = plan.rule_of(i) {
            if then {
                "  then".to_string()
            } else {
                format!("{} when", n + 1)
            }
        } else {
            String::new()
        };
        if on {
            d.text_scaled(vec2(20.0, y), ">", 2, pick)
                .tag("plan_cursor", 0);
        }
        d.text_scaled(vec2(44.0, y), label, 2, dim)
            .tag("plan_row", i as u32);
        let shown = if i + 1 < rows {
            format!("< {} >", value_text(world, i))
        } else {
            "START THE HUNT".to_string()
        };
        d.text_scaled(vec2(VALUE_X, y), shown, 2, if on { pick } else { ink })
            .tag("plan_value", i as u32);
    }
    draw_map(world, d);
    let c = &world.carry;
    let mut tally = format!("Hunts {}  won {}  lost {}", c.hunts, c.won, c.lost);
    if let Some(h) = c.raptor_health {
        tally.push_str(&format!(
            ". The raptor lives: {h} health, {} spears in it",
            c.raptor_spears
        ));
    }
    d.text(vec2(40.0, 262.0), tally, dim).tag("plan_tally", 0);
    let help = [
        "Up/down pick a row, left/right change it,",
        "1-3 pick a squad, Shift+up/down move a rule,",
        "click a value or a spot on the map. Enter: hunt.",
        "Hunt: WASD, Space sprint, X dodge, Shift horn,",
        "left click thrust, right click throw.",
    ];
    for (i, line) in help.iter().enumerate() {
        d.text(vec2(40.0, 280.0 + i as f32 * 12.0), *line, dim)
            .tag("plan_help", i as u32);
    }
}

/// The valley small: rock, the pasture, the traps and every spot, each
/// squad's own in its color and the one shown ringed.
fn draw_map(world: &World, d: &mut DrawList) {
    let v = &world.tuning.valley;
    let k = MAP_SCALE / crate::YARD;
    let small = |r: Rect| Rect::new(MAP_AT.x + r.x * k, MAP_AT.y + r.y * k, r.w * k, r.h * k);
    d.rect(small(v.bounds()), Color::hex(0x3d5a2e))
        .tag("plan_map", 0);
    d.circle(
        on_map(v.pasture),
        v.pasture_radius * MAP_SCALE,
        Color::hex(0x5a7a3a),
    )
    .tag("plan_map", 1);
    for floor in v.floors() {
        d.rect(small(floor), Color::hex(0x6e5a40))
            .tag("plan_map", 2);
    }
    for rock in v.rocks() {
        d.rect(small(rock), Color::hex(0x8a8478)).tag("plan_map", 3);
    }
    for (i, t) in world.tuning.traps.iter().enumerate() {
        d.rect_outline(small(rect_of(t.zone)), Color::hex(0xe0a040))
            .tag("plan_trap", i as u32);
    }
    for (i, spot) in world.tuning.squads.spots.iter().enumerate() {
        d.circle(on_map(spot.at), 2.0, Color::hex(0x8a8670))
            .tag("plan_spot", i as u32);
    }
    for (n, squad) in world.plan.squads.iter().enumerate() {
        let Some(spot) = world.tuning.squads.spots.get(squad.spot) else {
            continue;
        };
        let at = on_map(spot.at) + vec2((n as f32 - 1.0) * 3.0, 0.0);
        d.circle(at, 2.5, squad_color(n))
            .tag("plan_squad", n as u32);
        if n == world.plan.tab {
            d.stroke(&ring(at, 5.0), 1.0, Color::hex(0xf0c850))
                .closed()
                .tag("plan_squad", n as u32);
        }
    }
}

fn ring(at: Vec2, r: f32) -> Vec<Vec2> {
    (0..12)
        .map(|i| at + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 12.0) * r)
        .collect()
}
