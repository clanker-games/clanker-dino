//! The plan screen: before the hunt, where each squad stands and its rules
//! (design, "Squads"). A tab row picks the squad (or 1 to 3); up and down pick
//! a row, left and right change it, Shift with up or down moves a rule up or
//! down the list, and Space or Enter on Start begins the hunt. The mouse does
//! the same: a click on a tab picks the squad, on a value changes it (its left
//! half back, its right half on), on a spot of the map stands the squad there.
//! The plan stays from one hunt to the next.
//!
//! After the squads' tabs, the crafting (M3): a row for each recipe, and
//! Space, right or a click on it makes one from the stock. Then the village
//! (M4): a row for each upgrade, bought the same way, and the gear the hunt
//! takes, changed with left and right. Opened from the village, the last row
//! goes back to it; from the `plan` scenario it starts the hunt.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::squads::{Rule, SquadPlan, SquadsTuning, Then, When};
use crate::stock;
use crate::{Event, Tuning, World, pt, rect_of};

/// Every squad's plan, the squad shown, and the row picked.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Plan {
    pub squads: Vec<SquadPlan>,
    pub tab: usize,
    pub row: usize,
    /// Recipes on the crafting tab.
    pub crafts: usize,
    /// Upgrades on the village tab.
    #[serde(default)]
    pub ups: usize,
    /// Opened from the village: the last row goes back to it.
    #[serde(default)]
    pub back: bool,
    /// Squads the village fields now (M7): the first this many of `squads`
    /// have tabs and go on the hunt.
    #[serde(default)]
    pub fielded: usize,
    /// The tabs after the squads' that are open: Craft, then Home. Fewer while
    /// a new player learns (src/intro.rs).
    #[serde(default = "two")]
    pub open: usize,
}

fn two() -> usize {
    2
}

/// The row of the squad tabs.
pub const TAB_ROW: usize = 0;
/// The row of the squad's spot.
pub const SPOT_ROW: usize = 1;

impl Plan {
    /// The roster's plans, each with `slots` rules: the roster's own, then
    /// "never, hold" to fill.
    pub fn new(all: &Tuning) -> Plan {
        let tuning = &all.squads;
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
            crafts: all.stock.recipes.len(),
            ups: all.village.upgrades.len(),
            back: false,
            fielded: all.squads.fielded.min(all.squads.roster.len()),
            open: 2,
        }
    }

    /// The plan of the squad shown, or None on the crafting tab.
    pub fn shown(&self) -> Option<&SquadPlan> {
        self.squads
            .get(self.tab)
            .filter(|_| self.tab < self.fielded)
    }

    /// The crafting tab is shown.
    pub fn on_craft(&self) -> bool {
        self.tab == self.fielded && self.open >= 1
    }

    /// The village tab is shown.
    pub fn on_village(&self) -> bool {
        self.tab == self.fielded + 1 && self.open >= 2
    }

    pub fn tabs(&self) -> usize {
        self.fielded + self.open
    }

    /// The upgrade on a row of the village tab.
    pub fn upgrade_of(&self, row: usize) -> Option<usize> {
        (self.on_village() && row >= 1 && row <= self.ups).then(|| row - 1)
    }

    /// The village tab's rows for the spears and the nets the hunt takes.
    pub fn spears_row(&self) -> usize {
        1 + self.ups
    }
    pub fn nets_row(&self) -> usize {
        2 + self.ups
    }
    /// The village tab's row for the region the hunt sets out for (M5).
    pub fn region_row(&self) -> usize {
        3 + self.ups
    }

    /// The recipe on a row of the crafting tab.
    pub fn recipe_of(&self, row: usize) -> Option<usize> {
        (self.on_craft() && row >= 1 && row <= self.crafts).then(|| row - 1)
    }

    /// Rows: the tabs, then on a squad's tab its spot and two for each rule,
    /// on the crafting tab a row for each recipe; then Start.
    pub fn rows(&self) -> usize {
        if self.on_craft() {
            return 1 + self.crafts + 1;
        }
        if self.on_village() {
            return 1 + self.ups + 3 + 1;
        }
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
    list.extend(crate::dinos::Species::ALL.into_iter().map(When::Kind));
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
    let tabs = plan.tabs() as i32;
    if row == TAB_ROW {
        plan.tab = (plan.tab as i32 + by).rem_euclid(tabs) as usize;
        return;
    }
    if plan.on_village() {
        let (spears, nets, region) = (plan.spears_row(), plan.nets_row(), plan.region_row());
        let most_spears = crate::village::carry_spears(&world.carry, &world.tuning);
        let most_nets = world.tuning.stock.carry_nets;
        let gear = &mut world.carry.loadout;
        let step = |v: u32, most: u32| (v as i32 + by).clamp(0, most as i32) as u32;
        if row == spears {
            gear.spears = step(gear.spears, most_spears);
        } else if row == nets {
            gear.nets = step(gear.nets, most_nets);
        } else if row == region {
            crate::regions::pick(world, by);
        }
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
fn row_at(plan: &Plan, i: usize) -> f32 {
    // Twenty pixels a row; closer when a fourth rule would push Start into
    // the tally.
    let gap = if plan.rows() > 9 { 15.0 } else { 20.0 };
    if i == TAB_ROW {
        58.0
    } else {
        100.0 + (i - 1) as f32 * gap
    }
}

/// The tabs' left edges and width: wide for up to five tabs, narrow and in
/// small type for more.
fn tab_x(tabs: usize, n: usize) -> f32 {
    30.0 + n as f32 * tab_step(tabs)
}
fn tab_step(tabs: usize) -> f32 {
    if tabs <= 5 { 120.0 } else { 76.0 }
}
fn tab_w(tabs: usize) -> f32 {
    tab_step(tabs) - 8.0
}
const VALUE_X: f32 = 200.0;
/// Where an upgrade's cost is written, after its name.
const UP_X: f32 = 300.0;

/// The mini-map: the valley at this many pixels a yard, from this corner.
const MAP_SCALE: f32 = 0.6;
const MAP_AT: Vec2 = Vec2 { x: 482.0, y: 254.0 };

fn on_map(at: [f32; 2]) -> Vec2 {
    MAP_AT + pt(at) * (MAP_SCALE / crate::YARD)
}

/// One step of the plan screen. True when the hunt should start.
pub fn step(world: &mut World, input: &Input, pressed: &Input, events: &mut Vec<Event>) -> bool {
    for n in 0..world.plan.tabs().min(9) {
        if pressed.digit(n + 1) {
            world.plan.tab = n;
            world.plan.row = world.plan.row.min(world.plan.rows() - 1);
        }
    }
    let rows = world.plan.rows();
    if let Some(recipe) = world.plan.recipe_of(world.plan.row)
        && (pressed.a || pressed.right)
    {
        stock::craft(world, recipe, events);
        return pressed.start;
    }
    if let Some(n) = world.plan.upgrade_of(world.plan.row)
        && (pressed.a || pressed.right)
    {
        crate::village::upgrade(world, n, events);
        return pressed.start;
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
        start |= click(world, vec2(x as f32, y as f32), events);
    }
    world.plan.row = world.plan.row.min(world.plan.rows() - 1);
    start
}

/// A click at `p`. True when it was on Start.
fn click(world: &mut World, p: Vec2, events: &mut Vec<Event>) -> bool {
    // A spot on the map.
    let spot = world
        .tuning
        .squads
        .spots
        .iter()
        .position(|s| on_map(s.at).distance(p) <= 6.0);
    if let Some(spot) = spot
        && world.plan.shown().is_some()
    {
        let tab = world.plan.tab;
        if let Some(squad) = world.plan.squads.get_mut(tab) {
            squad.spot = spot;
            world.plan.row = SPOT_ROW;
        }
        return false;
    }
    let rows = world.plan.rows();
    let Some(row) = (0..rows)
        .find(|i| p.y >= row_at(&world.plan, *i) - 3.0 && p.y < row_at(&world.plan, *i) + 17.0)
    else {
        return false;
    };
    world.plan.row = row;
    let tabs = world.plan.tabs();
    if row == TAB_ROW {
        if let Some(n) =
            (0..tabs).find(|n| p.x >= tab_x(tabs, *n) && p.x < tab_x(tabs, *n) + tab_w(tabs))
        {
            world.plan.tab = n;
        }
        return false;
    }
    if row + 1 == rows {
        return true;
    }
    if let Some(recipe) = world.plan.recipe_of(row) {
        stock::craft(world, recipe, events);
        return false;
    }
    if let Some(n) = world.plan.upgrade_of(row) {
        crate::village::upgrade(world, n, events);
        return false;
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
    if plan.on_village() {
        let gear = world.carry.loadout;
        if row == plan.spears_row() {
            return format!("< {} >", gear.spears);
        }
        if row == plan.nets_row() {
            return format!("< {} >", gear.nets);
        }
        if row == plan.region_row() {
            return format!("< {} >", world.tuning.region_name(world.carry.region));
        }
        return String::new();
    }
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
        .filter(|t| {
            t.kind != crate::traps::Kind::Pit && t.crew <= members && pt(t.at).distance(at) <= range
        })
        .map(|t| t.name.clone())
        .collect()
}

/// Each squad's color, on the map and its tab.
pub fn squad_color(n: usize) -> Color {
    match n % 6 {
        0 => Color::hex(0x6a9ac0),
        1 => Color::hex(0xc08a5a),
        2 => Color::hex(0x8ac06a),
        3 => Color::hex(0xb07ac0),
        4 => Color::hex(0xc0b05a),
        _ => Color::hex(0x5ab0b0),
    }
}

/// The plan screen.
pub fn draw(world: &World, d: &mut DrawList) {
    let plan = &world.plan;
    let ink = Color::hex(0xe8e0c8);
    let dim = Color::hex(0x8a8670);
    let pick = Color::hex(0xf0c850);
    d.text_scaled(vec2(40.0, 20.0), "THE PLAN", 3, ink)
        .tag("plan_title", 0);
    // The tabs: each squad's, and the crafting.
    let mut names: Vec<String> = (0..plan.fielded).map(|n| leader(world, n)).collect();
    let tabs = plan.tabs();
    let tab_scale = if tabs <= 5 { 2 } else { 1 };
    names.push("Craft".to_string());
    names.push("Home".to_string());
    names.truncate(tabs);
    for (n, name) in names.iter().enumerate() {
        let on = n == plan.tab;
        let x = tab_x(tabs, n);
        let text = format!("{} {}", n + 1, name);
        let color = if on { pick } else { dim };
        let y = row_at(&world.plan, TAB_ROW) + if tab_scale == 1 { 4.0 } else { 0.0 };
        d.text_scaled(vec2(x, y), text, tab_scale, color)
            .tag("plan_tab", n as u32);
        let line = if on && n < plan.fielded {
            squad_color(n)
        } else if on {
            pick
        } else {
            dim.with_alpha(80)
        };
        d.rect(
            Rect::new(
                x,
                row_at(&world.plan, TAB_ROW) + 18.0,
                tab_w(tabs) - 2.0,
                2.0,
            ),
            line,
        )
        .tag("plan_tab", n as u32);
    }
    if plan.row == TAB_ROW {
        d.text_scaled(vec2(20.0, row_at(&world.plan, TAB_ROW)), ">", 2, pick)
            .tag("plan_cursor", 0);
    }
    draw_map(world, d);
    draw_foot(world, d);
    if plan.on_craft() {
        draw_craft(world, d);
        return;
    }
    if plan.on_village() {
        draw_village(world, d);
        return;
    }
    let Some(squad) = plan.shown() else { return };
    let crew = world.carry.crews.get(plan.tab).cloned().unwrap_or_default();
    let members = crew.members;
    let traps = traps_in_reach(world, squad.spot, members);
    let seasoned = match crew.veteran {
        0 => "new".to_string(),
        1 => "1 hunt".to_string(),
        n => format!("{n} hunts"),
    };
    let note = if traps.is_empty() {
        format!("A squad of {members}, its leader {seasoned}. No trap it can spring from here.")
    } else {
        format!(
            "A squad of {members}, its leader {seasoned}. It can spring: {}.",
            traps.join(", ")
        )
    };
    d.text(vec2(44.0, 84.0), note, dim).tag("plan_reach", 0);
    let rows = plan.rows();
    for i in 1..rows {
        let y = row_at(&world.plan, i);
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
            start_text(plan).to_string()
        };
        d.text_scaled(vec2(VALUE_X, y), shown, 2, if on { pick } else { ink })
            .tag("plan_value", i as u32);
    }
}

/// The crafting tab: the stock, and a row for each recipe.
fn draw_craft(world: &World, d: &mut DrawList) {
    let plan = &world.plan;
    let ink = Color::hex(0xe8e0c8);
    let dim = Color::hex(0x8a8670);
    let pick = Color::hex(0xf0c850);
    let stock = &world.carry.stock;
    d.text(
        vec2(44.0, 84.0),
        format!("The village has: {}.", stock.text()),
        dim,
    )
    .tag("plan_stock", 0);
    for (n, recipe) in world.tuning.stock.recipes.iter().enumerate() {
        let i = n + 1;
        let y = row_at(&world.plan, i);
        let on = i == plan.row;
        if on {
            d.text_scaled(vec2(20.0, y), ">", 2, pick)
                .tag("plan_cursor", 0);
        }
        let have = stock.get(recipe.make);
        d.text_scaled(
            vec2(44.0, y),
            format!("{} {have}", recipe.make.name()),
            2,
            dim,
        )
        .tag("plan_row", i as u32);
        let mut left = *stock;
        let can = left.take(&recipe.needs);
        let color = match (on, can) {
            (_, false) => dim.with_alpha(140),
            (true, true) => pick,
            (false, true) => ink,
        };
        d.text_scaled(
            vec2(VALUE_X, y),
            format!("make: {}", recipe.needs.text()),
            2,
            color,
        )
        .tag("plan_value", i as u32);
    }
    let start = plan.rows() - 1;
    let y = row_at(&world.plan, start);
    if plan.row == start {
        d.text_scaled(vec2(20.0, y), ">", 2, pick)
            .tag("plan_cursor", 0);
    }
    d.text_scaled(
        vec2(VALUE_X, y),
        start_text(plan),
        2,
        if plan.row == start { pick } else { ink },
    )
    .tag("plan_value", start as u32);
}

/// The last row's words.
fn start_text(plan: &Plan) -> &'static str {
    if plan.back {
        "BACK TO THE VILLAGE"
    } else {
        "START THE HUNT"
    }
}

/// Squad `n`'s leader, as the village keeps them.
fn leader(world: &World, n: usize) -> String {
    world
        .carry
        .crews
        .get(n)
        .map(|c| c.leader.clone())
        .or_else(|| world.tuning.squads.roster.get(n).map(|r| r.leader.clone()))
        .unwrap_or_default()
}

/// The village tab: the people and the dead, a row for each upgrade, and
/// the gear the hunt takes.
fn draw_village(world: &World, d: &mut DrawList) {
    let plan = &world.plan;
    let ink = Color::hex(0xe8e0c8);
    let dim = Color::hex(0x8a8670);
    let pick = Color::hex(0xf0c850);
    let c = &world.carry;
    let t = &world.tuning;
    let mut line = format!("{} at home, {} fallen", c.population, c.fallen);
    if let Some(last) = c.fallen_leaders.last() {
        line.push_str(&format!(", {last} among them"));
    }
    d.text(vec2(44.0, 84.0), format!("{line}."), dim)
        .tag("plan_people", 0);
    // Small type when the rows are many (M7's six upgrades), so they do not
    // run into each other.
    let scale = if plan.rows() > 9 { 1 } else { 2 };
    let lift = if scale == 1 { 0.0 } else { 4.0 };
    let cursor = |d: &mut DrawList, i: usize| {
        if i == plan.row {
            d.text_scaled(vec2(20.0, row_at(&world.plan, i)), ">", scale, pick)
                .tag("plan_cursor", 0);
        }
    };
    for (n, up) in t.village.upgrades.iter().enumerate() {
        let i = n + 1;
        cursor(d, i);
        let level = c.upgrades.get(n).copied().unwrap_or(0);
        let most = up.costs.len() as u32;
        d.text_scaled(
            vec2(44.0, row_at(&world.plan, i)),
            format!("{} {level}/{most}", up.name),
            scale,
            dim,
        )
        .tag("plan_row", i as u32);
        let (text, can) = match up.costs.get(level as usize) {
            Some(cost) => {
                let mut left = c.stock;
                (format!("costs {}", cost.text()), left.take(cost))
            }
            None => ("done".to_string(), false),
        };
        let color = match (i == plan.row, can) {
            (_, false) => dim.with_alpha(140),
            (true, true) => pick,
            (false, true) => ink,
        };
        d.text(vec2(UP_X, row_at(&world.plan, i) + lift), text, color)
            .tag("plan_value", i as u32);
    }
    for (i, label) in [
        (plan.spears_row(), "Take spears"),
        (plan.nets_row(), "Take nets"),
        (plan.region_row(), "Set out to"),
    ] {
        cursor(d, i);
        d.text_scaled(vec2(44.0, row_at(&world.plan, i)), label, scale, dim)
            .tag("plan_row", i as u32);
        let color = if i == plan.row { pick } else { ink };
        d.text_scaled(
            vec2(VALUE_X + 40.0, row_at(&world.plan, i)),
            value_text(world, i),
            scale,
            color,
        )
        .tag("plan_value", i as u32);
    }
    draw_regions(world, d);
    let start = plan.rows() - 1;
    cursor(d, start);
    d.text_scaled(
        vec2(VALUE_X + 40.0, row_at(&world.plan, start)),
        start_text(plan),
        scale,
        if plan.row == start { pick } else { ink },
    )
    .tag("plan_value", start as u32);
}

/// The hunt board's objectives: each region, done, open to set out for, or
/// not reached yet. Its objective shows over the hunt.
fn draw_regions(world: &World, d: &mut DrawList) {
    let ink = Color::hex(0xe8e0c8);
    let dim = Color::hex(0x8a8670);
    let c = &world.carry;
    d.text(vec2(476.0, 84.0), "Objectives", ink)
        .tag("plan_regions", 0);
    for (r, region) in world.tuning.regions.iter().enumerate() {
        let (state, color) = if c.done(r) {
            ("done", dim)
        } else if c.found(r) {
            ("open", ink)
        } else {
            ("unseen", dim)
        };
        let y = 98.0 + r as f32 * 12.0;
        d.text(vec2(476.0, y), format!("{}: {state}", region.name), color)
            .tag("plan_region", r as u32);
    }
}

/// Under the rows: the tally, what the hunt takes, and the keys.
fn draw_foot(world: &World, d: &mut DrawList) {
    let dim = Color::hex(0x8a8670);
    let c = &world.carry;
    let mut tally = format!("Hunts {}  won {}  lost {}", c.hunts, c.won, c.lost);
    let here = c.here();
    if let Some(h) = here.raptor_health {
        tally.push_str(&format!(
            ". Its raptor lives: {h} health, {} spears in it",
            here.raptor_spears
        ));
    }
    d.text(vec2(40.0, 252.0), tally, dim).tag("plan_tally", 0);
    let (spears, nets) = crate::village::taken(c, &world.tuning);
    let takes = format!(
        "The hunt takes {spears} of {} spears, {nets} of {} nets.",
        c.stock.spears, c.stock.nets
    );
    d.text(vec2(40.0, 264.0), takes, dim).tag("plan_takes", 0);
    if let Some(note) = crate::intro::plan_note(world) {
        for (i, line) in note.iter().enumerate() {
            d.text(
                vec2(40.0, 282.0 + i as f32 * 12.0),
                *line,
                Color::hex(0xe8e0c8),
            )
            .tag("plan_note", i as u32);
        }
        return;
    }
    let help = [
        "Up/down pick a row, left/right change it,",
        "Digits pick a tab, Shift+up/down move a rule,",
        "click a value or a spot on the map. Enter: go.",
        "Hunt: WASD, Space sprint, X dodge, Shift horn,",
        "click thrust/throw, 1 or middle click: net.",
    ];
    for (i, line) in help.iter().enumerate() {
        d.text(vec2(40.0, 282.0 + i as f32 * 12.0), *line, dim)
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
    // The rock as the hunt draws it, worn and bulging (src/terrain.rs).
    for poly in &crate::terrain::shapes(v).rocks {
        let points: Vec<Vec2> = poly
            .iter()
            .step_by(2)
            .map(|p| MAP_AT + *p * (MAP_SCALE / crate::YARD))
            .collect();
        d.polygon(&points, Color::hex(0x8a8478)).tag("plan_map", 3);
    }
    for (i, t) in world.tuning.traps.iter().enumerate() {
        d.rect_outline(small(rect_of(t.zone)), Color::hex(0xe0a040))
            .tag("plan_trap", i as u32);
    }
    for (i, spot) in world.tuning.squads.spots.iter().enumerate() {
        d.circle(on_map(spot.at), 2.0, Color::hex(0x8a8670))
            .tag("plan_spot", i as u32);
    }
    for (n, squad) in world
        .plan
        .squads
        .iter()
        .enumerate()
        .take(world.plan.fielded)
    {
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
