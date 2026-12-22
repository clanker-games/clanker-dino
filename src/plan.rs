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

use crate::intro::Tool;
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
    /// Whether the squads' places can be changed, and how many of their rules
    /// (src/intro.rs); what cannot has no row.
    #[serde(default = "yes")]
    pub places: bool,
    #[serde(default = "every")]
    pub orders: usize,
    /// The gear rows of the village tab that are open, of its four.
    #[serde(default = "four")]
    pub gear: usize,
}

fn two() -> usize {
    2
}
fn four() -> usize {
    4
}
fn yes() -> bool {
    true
}
fn every() -> usize {
    usize::MAX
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
            places: true,
            orders: usize::MAX,
            gear: 4,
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
    /// The village tab's row for what the hunt is after, once the region's
    /// objective is done.
    pub fn hunt_row(&self) -> usize {
        4 + self.ups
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
            return 1 + self.ups + self.gear + 1;
        }
        if !self.places {
            return 2;
        }
        2 + self.rules_open() * 2 + 1
    }

    /// Rules of the squad shown that have rows.
    pub fn rules_open(&self) -> usize {
        self.shown().map_or(0, |p| p.rules.len()).min(self.orders)
    }

    pub fn on_start(&self) -> bool {
        self.row + 1 == self.rows()
    }

    /// The rule a row is part of, and whether it is the rule's action.
    pub fn rule_of(&self, row: usize) -> Option<(usize, bool)> {
        self.shown()?;
        let rules = if self.places { self.rules_open() } else { 0 };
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
    let (whens, thens) = crate::intro::orders(world);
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
        } else if row == plan.hunt_row() {
            let r = world.carry.region;
            if world.carry.region_mut(r).done {
                let prey = world.tuning.prey(r);
                let now = world.quarry();
                let next = cycle(&prey, now, by);
                world.carry.region_mut(r).hunt_for = Some(next);
            }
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
            rule.then = cycle(&thens, rule.then, by);
        } else {
            rule.when = cycle(&whens, rule.when, by);
        }
    }
}

/// Where row `i` is drawn: the tabs under the title, the rows down the left
/// column a line apart, and the last, Start, a button at the column's foot.
fn row_at(plan: &Plan, i: usize) -> f32 {
    if i == TAB_ROW {
        TABS_Y
    } else if i + 1 == plan.rows() {
        START_Y
    } else {
        // The longhouse has a heading over its upgrades, and a gap before
        // the gear.
        let lift = if !plan.on_village() {
            0.0
        } else if plan.upgrade_of(i).is_some() {
            4.0
        } else {
            8.0
        };
        ROWS_Y + (i - 1) as f32 * ROW_GAP + lift
    }
}

/// Where row `i`'s value starts.
fn value_x(plan: &Plan) -> f32 {
    if plan.on_village() { UP_X } else { VALUE_X }
}

const TABS_Y: f32 = 30.0;
const ROWS_Y: f32 = 74.0;
const ROW_GAP: f32 = 16.0;
const START_Y: f32 = 314.0;

/// The tabs' left edges and width: up to a hundred pixels each, narrower
/// when there are many.
fn tab_x(tabs: usize, n: usize) -> f32 {
    16.0 + n as f32 * tab_step(tabs)
}
fn tab_step(tabs: usize) -> f32 {
    (392.0 / tabs.max(1) as f32).min(100.0).floor()
}
fn tab_w(tabs: usize) -> f32 {
    tab_step(tabs) - 2.0
}
/// Where a row's value starts, after its label.
const VALUE_X: f32 = 120.0;
/// Where an upgrade's cost is written, after its name.
const UP_X: f32 = 186.0;
/// The right column: the map, and what goes with it.
const RIGHT_X: f32 = 416.0;

/// The map: the valley at this many pixels a yard, from this corner.
const MAP_SCALE: f32 = 0.9;
const MAP_AT: Vec2 = Vec2 { x: 416.0, y: 30.0 };

/// Where a place in the valley, in yards, is on the plan screen's map.
pub fn on_map(at: [f32; 2]) -> Vec2 {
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
    if input.shift && (pressed.up || pressed.down) && world.plan.rules_open() > 1 {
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
        .position(|s| on_map(s.at).distance(p) <= 6.0)
        .filter(|_| world.plan.places);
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
        .find(|i| p.y >= row_at(&world.plan, *i) - 4.0 && p.y < row_at(&world.plan, *i) + 12.0)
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
    let x = value_x(&world.plan);
    if p.x >= x {
        let middle = x + shown_value(world, row).len() as f32 * 4.0;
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
        if row == plan.hunt_row() {
            let done = world
                .carry
                .regions
                .get(world.carry.region)
                .is_some_and(|c| c.done);
            return if done {
                format!("< a {} >", world.quarry().name())
            } else {
                format!("the {}, its objective", world.quarry().name())
            };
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

/// A row's value as drawn: in arrows, which the gear's rows have already.
fn shown_value(world: &World, row: usize) -> String {
    let text = value_text(world, row);
    if world.plan.on_village() {
        text
    } else {
        format!("< {text} >")
    }
}

const INK: Color = Color::hex(0xe8e0c8);
const DIM: Color = Color::hex(0x8a8670);
const PICK: Color = Color::hex(0xf0c850);
const PANEL: Color = Color::hex(0x2a3324);

/// The plan screen: the title and the tally, the tabs, the tab's rows down
/// the left, the map and what goes with it on the right, Start at the foot,
/// and the keys on the bottom line.
pub fn draw(world: &World, d: &mut DrawList) {
    let plan = &world.plan;
    let title = if plan.on_craft() {
        "THE WORKBENCH"
    } else if plan.on_village() {
        "THE LONGHOUSE"
    } else {
        "THE HUNT BOARD"
    };
    d.text_scaled(vec2(16.0, 8.0), title, 2, INK)
        .tag("plan_title", 0);
    draw_tally(world, d);
    draw_tabs(world, d);
    draw_map(world, d);
    if plan.on_craft() {
        draw_craft(world, d);
    } else if plan.on_village() {
        draw_village(world, d);
    } else {
        draw_squad(world, d);
    }
    draw_start(world, d);
    draw_keys(world, d);
}

/// The tally, at the title's right.
fn draw_tally(world: &World, d: &mut DrawList) {
    let c = &world.carry;
    let tally = format!("Hunts {}, won {}, lost {}", c.hunts, c.won, c.lost);
    let w = tally.len() as f32 * 8.0;
    d.text(vec2(632.0 - w, 12.0), tally, DIM)
        .tag("plan_tally", 0);
}

/// The tabs: each squad's in its color, then the workbench's and the
/// longhouse's.
fn draw_tabs(world: &World, d: &mut DrawList) {
    let plan = &world.plan;
    let tabs = plan.tabs();
    let mut names: Vec<String> = (0..plan.fielded).map(|n| leader(world, n)).collect();
    names.push("Craft".to_string());
    names.push("Home".to_string());
    names.truncate(tabs);
    let y = row_at(plan, TAB_ROW);
    // Numbers before the names when every one fits with its number, else
    // the names alone, so the tabs read alike.
    let fits = ((tab_w(tabs) - 5.0) / 8.0) as usize;
    let numbered = names
        .iter()
        .enumerate()
        .all(|(n, name)| format!("{} {}", n + 1, name).len() <= fits);
    for (n, name) in names.iter().enumerate() {
        let on = n == plan.tab;
        let x = tab_x(tabs, n);
        let w = tab_w(tabs);
        let r = Rect::new(x, y - 3.0, w, 15.0);
        let mark = if n < plan.fielded {
            squad_color(n)
        } else {
            PICK
        };
        if on {
            d.round_rect(r, 3.0, PANEL).tag("plan_tab", n as u32);
            d.rect(Rect::new(x + 2.0, r.bottom() - 2.0, w - 4.0, 2.0), mark)
                .tag("plan_tab", n as u32);
        } else {
            d.rect(
                Rect::new(x + 2.0, r.bottom() - 1.0, w - 4.0, 1.0),
                mark.with_alpha(90),
            )
            .tag("plan_tab", n as u32);
        }
        // The name as far as it fits, after its number.
        let mut text = if numbered {
            format!("{} {}", n + 1, name)
        } else {
            name.clone()
        };
        text.truncate(fits.max(1));
        let color = if on {
            if plan.row == TAB_ROW { PICK } else { INK }
        } else {
            DIM
        };
        d.text(vec2(x + 3.0, y), text, color)
            .tag("plan_tab", n as u32);
    }
}

/// The band behind the picked row, and its marker.
fn cursor(world: &World, i: usize, d: &mut DrawList) {
    if i != world.plan.row || i == TAB_ROW || i + 1 == world.plan.rows() {
        return;
    }
    let y = row_at(&world.plan, i);
    d.round_rect(Rect::new(12.0, y - 4.0, 396.0, 15.0), 2.0, PANEL)
        .tag("plan_cursor", 0);
    d.text(vec2(14.0, y), ">", PICK).tag("plan_cursor", 0);
}

/// Words wrapped to lines of at most `width` glyphs.
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && line.len() + 1 + word.len() > width {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// A box of words in the left column, under the rows: a heading and the
/// lines, wrapped.
fn words_box(heading: &str, text: &[String], top: f32, tag: &'static str, d: &mut DrawList) {
    let lines: Vec<String> = text.iter().flat_map(|t| wrap(t, 47)).collect();
    let h = 20.0 + lines.len() as f32 * 11.0;
    d.round_rect(Rect::new(12.0, top, 396.0, h), 3.0, PANEL.with_alpha(160))
        .tag(tag, 0);
    d.text(vec2(20.0, top + 5.0), heading, PICK).tag(tag, 0);
    for (i, line) in lines.iter().enumerate() {
        d.text(vec2(20.0, top + 17.0 + i as f32 * 11.0), line.as_str(), INK)
            .tag(tag, i as u32 + 1);
    }
}

/// A squad's tab: who they are, where they stand and their rules, and the
/// rules again in words.
fn draw_squad(world: &World, d: &mut DrawList) {
    let plan = &world.plan;
    let Some(squad) = plan.shown() else { return };
    let crew = world.carry.crews.get(plan.tab).cloned().unwrap_or_default();
    let members = crew.members;
    let traps = traps_in_reach(world, squad.spot, members);
    let name = leader(world, plan.tab);
    let seasoned = match crew.veteran {
        0 => format!("{name}'s first hunt leading it"),
        1 => format!("{name} has led 1 hunt"),
        n => format!("{name} has led {n} hunts"),
    };
    let reach = if traps.is_empty() {
        "No trap in reach.".to_string()
    } else {
        format!("Can spring: {}.", traps.join(", "))
    };
    let note = format!("{name}'s squad of {members}, {seasoned}. {reach}");
    for (k, line) in wrap(&note, 49).iter().take(2).enumerate() {
        d.text(vec2(16.0, 50.0 + k as f32 * 10.0), line.as_str(), DIM)
            .tag("plan_reach", k as u32);
    }
    let rows = plan.rows();
    for i in 1..rows - 1 {
        cursor(world, i, d);
        let y = row_at(plan, i);
        let on = i == plan.row;
        let label = if i == SPOT_ROW {
            "Stand at".to_string()
        } else if let Some((n, then)) = plan.rule_of(i) {
            if then {
                "  then".to_string()
            } else {
                format!("{} When", n + 1)
            }
        } else {
            String::new()
        };
        d.text(vec2(28.0, y), label, DIM).tag("plan_row", i as u32);
        d.text(
            vec2(VALUE_X, y),
            shown_value(world, i),
            if on { PICK } else { INK },
        )
        .tag("plan_value", i as u32);
    }
    let top = if rows > 2 {
        row_at(plan, rows - 2) + 20.0
    } else {
        ROWS_Y + 6.0
    };
    if let Some((heading, note)) = crate::intro::plan_note(world) {
        words_box(heading, &[note.to_string()], top, "plan_note", d);
        return;
    }
    let said: Vec<String> = squad
        .rules
        .iter()
        .filter(|r| r.when != When::Never)
        .enumerate()
        .map(|(n, r)| format!("{}. {}, {}.", n + 1, r.when.meaning(), r.then.meaning()))
        .collect();
    let said = if said.is_empty() {
        vec!["No rule: they stand where they are put.".to_string()]
    } else {
        said
    };
    words_box("In words, first rule first", &said, top, "plan_words", d);
}

/// The crafting tab: the stock, and a row for each recipe.
fn draw_craft(world: &World, d: &mut DrawList) {
    let plan = &world.plan;
    let stock = &world.carry.stock;
    for (k, line) in wrap(&format!("The village has: {}.", stock.text()), 49)
        .iter()
        .take(2)
        .enumerate()
    {
        d.text(vec2(16.0, 50.0 + k as f32 * 10.0), line.as_str(), DIM)
            .tag("plan_stock", k as u32);
    }
    for (n, recipe) in world
        .tuning
        .stock
        .recipes
        .iter()
        .enumerate()
        .take(plan.crafts)
    {
        let i = n + 1;
        cursor(world, i, d);
        let y = row_at(plan, i);
        let on = i == plan.row;
        let have = stock.get(recipe.make);
        d.text(vec2(28.0, y), format!("{} {have}", recipe.make.name()), DIM)
            .tag("plan_row", i as u32);
        let mut left = *stock;
        let can = left.take(&recipe.needs);
        let color = match (on, can) {
            (_, false) => DIM.with_alpha(140),
            (true, true) => PICK,
            (false, true) => INK,
        };
        d.text(
            vec2(VALUE_X, y),
            format!("make: {}", recipe.needs.text()),
            color,
        )
        .tag("plan_value", i as u32);
    }
    let top = row_at(plan, plan.rows() - 2) + 20.0;
    words_box(
        "At the workbench",
        &[if world.open(Tool::Nets) {
            "Pick a row and press {a} or right, or click it, to make one. Spears break on hard hides; nets hold a dinosaur still."
        } else {
            "Press {a} or right, or click the row, to make a spear. Now and then a spear you throw breaks."
        }
        .to_string()],
        top,
        "plan_words",
        d,
    );
}

/// The last row's words.
fn start_text(plan: &Plan) -> &'static str {
    if plan.back {
        "BACK TO THE VILLAGE"
    } else {
        "START THE HUNT"
    }
}

/// Start: a button at the left column's foot.
fn draw_start(world: &World, d: &mut DrawList) {
    let plan = &world.plan;
    let start = plan.rows() - 1;
    let on = plan.row == start;
    let y = row_at(plan, start);
    let text = format!("Enter: {}", start_text(plan));
    let w = text.len() as f32 * 8.0 + 16.0;
    let r = Rect::new(16.0, y - 5.0, w, 18.0);
    d.round_rect(r, 3.0, if on { PICK.with_alpha(60) } else { PANEL })
        .tag("plan_start", 0);
    d.rect_outline(r, if on { PICK } else { DIM.with_alpha(120) })
        .tag("plan_start", 0);
    d.text(vec2(24.0, y), text, if on { PICK } else { INK })
        .tag("plan_value", start as u32);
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

/// The longhouse's tab: the people and the dead, a row for each upgrade, and
/// the gear the hunt takes.
fn draw_village(world: &World, d: &mut DrawList) {
    let plan = &world.plan;
    let c = &world.carry;
    let t = &world.tuning;
    let mut line = format!("{} at home, {} fallen", c.population, c.fallen);
    if let Some(last) = c.fallen_leaders.last() {
        line.push_str(&format!(", {last} among them"));
    }
    d.text(vec2(16.0, 50.0), format!("{line}."), DIM)
        .tag("plan_people", 0);
    d.text(vec2(28.0, 62.0), "Upgrade", DIM).tag("plan_head", 0);
    d.text(vec2(UP_X, 62.0), "Next level costs", DIM)
        .tag("plan_head", 1);
    for (n, up) in t.village.upgrades.iter().enumerate().take(plan.ups) {
        let i = n + 1;
        cursor(world, i, d);
        let y = row_at(plan, i);
        let level = c.upgrades.get(n).copied().unwrap_or(0);
        let most = up.costs.len() as u32;
        d.text(vec2(28.0, y), format!("{} {level}/{most}", up.name), INK)
            .tag("plan_row", i as u32);
        let (text, can) = match up.costs.get(level as usize) {
            Some(cost) => {
                let mut left = c.stock;
                (cost.text(), left.take(cost))
            }
            None => ("all done".to_string(), false),
        };
        let color = match (i == plan.row, can) {
            (_, false) => DIM.with_alpha(160),
            (true, true) => PICK,
            (false, true) => INK,
        };
        d.text(vec2(UP_X, y), text, color)
            .tag("plan_value", i as u32);
    }
    for (i, label) in [
        (plan.spears_row(), "Take spears"),
        (plan.nets_row(), "Take nets"),
        (plan.region_row(), "Set out to"),
        (plan.hunt_row(), "Hunt for"),
    ]
    .into_iter()
    .take(plan.gear)
    {
        cursor(world, i, d);
        let y = row_at(plan, i);
        d.text(vec2(28.0, y), label, DIM).tag("plan_row", i as u32);
        let open = i != plan.hunt_row()
            || world
                .carry
                .regions
                .get(world.carry.region)
                .is_some_and(|c| c.done);
        let color = match (i == plan.row, open) {
            (_, false) => DIM,
            (true, true) => PICK,
            (false, true) => INK,
        };
        d.text(vec2(UP_X, y), value_text(world, i), color)
            .tag("plan_value", i as u32);
    }
    if let Some((heading, said)) = village_words(world) {
        let top = row_at(plan, plan.rows() - 2) + 14.0;
        words_box(&heading, &said, top, "plan_village_words", d);
    }
    if world.rung.is_none() {
        draw_regions(world, d);
    }
}

/// What the picked row on the longhouse's tab does, in words: its heading
/// and lines.
pub fn village_words(world: &World) -> Option<(String, Vec<String>)> {
    let plan = &world.plan;
    let c = &world.carry;
    if let Some(n) = plan.upgrade_of(plan.row) {
        let up = world.tuning.village.upgrades.get(n)?;
        let level = c.upgrades.get(n).copied().unwrap_or(0) as usize;
        let then = match up.costs.get(level) {
            None => "Built as far as it goes.".to_string(),
            Some(cost) => {
                let mut left = c.stock;
                if left.take(cost) {
                    "{a} or right builds the next level.".to_string()
                } else {
                    format!("Needs {} more.", c.stock.short_of(cost).text())
                }
            }
        };
        return Some((up.name.clone(), vec![up.effect.meaning(up.by), then]));
    }
    let said = if plan.row == plan.spears_row() {
        "How many of the village's spears go out with you. Spears break on hard hides."
    } else if plan.row == plan.nets_row() {
        "Nets hold a dinosaur still for a moment. Make them at the workbench."
    } else if plan.row == plan.region_row() {
        "Where the next hunt goes. Finish a region's objective to open the trail to the next."
    } else if plan.row == plan.hunt_row() {
        "Once a region's objective is done, pick which of its dinosaurs to hunt."
    } else {
        return None;
    };
    Some(("In words".to_string(), vec![said.to_string()]))
}

/// The objectives: each region, done, open to set out for, or not reached
/// yet. Under the map.
fn draw_regions(world: &World, d: &mut DrawList) {
    let c = &world.carry;
    let top = MAP_AT.y + 135.0 * MAP_SCALE + 26.0;
    d.text(vec2(RIGHT_X, top), "Objectives", PICK)
        .tag("plan_regions", 0);
    for (r, region) in world.tuning.regions.iter().enumerate() {
        let (state, color) = if c.done(r) {
            ("done", DIM)
        } else if c.found(r) {
            (region.objective.as_str(), INK)
        } else {
            ("not reached", DIM)
        };
        let y = top + 12.0 + r as f32 * 11.0;
        let mut text = format!("{}: {state}", region.name);
        text.truncate(27);
        d.text(vec2(RIGHT_X, y), text, color)
            .tag("plan_region", r as u32);
    }
}

/// Under the map: what the hunt takes and how the raptor stands, then the
/// hunt's keys.
fn draw_side(world: &World, d: &mut DrawList) {
    let c = &world.carry;
    let mut lines = Vec::new();
    let (spears, nets) = crate::village::taken(c, &world.tuning);
    lines.push(if let Some(hunt) = world.opening() {
        // With what the village lends.
        let count = |item: stock::Item, n: u32, lent: u32| item.count(n.max(lent));
        let mut line = format!(
            "The hunt takes {}",
            count(stock::Item::Spear, spears, hunt.spears)
        );
        if world.open(Tool::Nets) {
            line.push_str(&format!(", {}", count(stock::Item::Net, nets, hunt.nets)));
        }
        line + "."
    } else {
        format!(
            "The hunt takes {spears} of {} spears, {nets} of {} nets.",
            c.stock.spears, c.stock.nets
        )
    });
    let here = c.here();
    if let Some(h) = here.raptor_health {
        lines.push(format!(
            "Its raptor lives: {h} health, {} spears in it.",
            here.raptor_spears
        ));
    }
    let top = MAP_AT.y + 135.0 * MAP_SCALE + 8.0;
    let mut y = top;
    for (k, line) in lines.iter().flat_map(|l| wrap(l, 27)).enumerate() {
        d.text(vec2(RIGHT_X, y), line, DIM)
            .tag("plan_takes", k as u32);
        y += 10.0;
    }
    draw_legend(world, y + 6.0, d);
    let keys = std::iter::once("On the hunt").chain(hunt_keys(world));
    let top = 252.0;
    for (k, line) in keys.enumerate() {
        let color = if k == 0 { PICK } else { DIM };
        d.text(vec2(RIGHT_X, top + k as f32 * 11.0), line, color)
            .tag("plan_help", k as u32);
    }
}

/// What the marks on the small map are, each beside its own mark: a trap's
/// box, this squad ringed in its color, another place a squad can stand.
fn draw_legend(world: &World, top: f32, d: &mut DrawList) {
    let n = world.plan.tab;
    let leader = (n < world.plan.fielded && n < world.plan.squads.len()).then(|| leader(world, n));
    let mut y = top;
    let x = RIGHT_X + 4.0;
    d.rect_outline(Rect::new(x - 3.0, y + 1.0, 7.0, 6.0), Color::hex(0xe0a040))
        .tag("plan_legend", 0);
    d.text(vec2(RIGHT_X + 12.0, y), "trap", DIM)
        .tag("plan_legend", 0);
    y += 11.0;
    if let Some(leader) = leader {
        let at = vec2(x, y + 4.0);
        d.circle(at, 3.0, squad_color(n)).tag("plan_legend", 1);
        d.stroke(&ring(at, 5.0), 1.0, PICK)
            .closed()
            .tag("plan_legend", 1);
        let mut words = format!("where {leader}'s squad stands");
        if words.len() > 26 {
            words = "where this squad stands".into();
        }
        d.text(vec2(RIGHT_X + 12.0, y), words, DIM)
            .tag("plan_legend", 1);
        y += 11.0;
    }
    if !world.plan.places {
        return;
    }
    d.circle(vec2(x, y + 4.0), 2.0, DIM).tag("plan_legend", 2);
    d.text(vec2(RIGHT_X + 12.0, y), "another place to stand", DIM)
        .tag("plan_legend", 2);
}

/// The hunt's keys, each with what opens it.
const HUNT_KEYS: [(Option<Tool>, &str); 7] = [
    (None, "WASD or arrows: walk"),
    (Some(Tool::Run), "Space or {a}: run"),
    (Some(Tool::Dodge), "{b}: dodge"),
    (Some(Tool::Horn), "Shift: blow the horn"),
    (Some(Tool::Stab), "Click: stab"),
    (Some(Tool::Throw), "Right click: throw a spear"),
    (Some(Tool::Nets), "1 or middle click: net"),
];

/// The hunt's keys that are open, as the plan screen and the pause list them.
pub fn hunt_keys(world: &World) -> Vec<&'static str> {
    HUNT_KEYS
        .iter()
        .filter(|(tool, _)| tool.is_none_or(|t| world.open(t)))
        .map(|(_, words)| *words)
        .collect()
}

/// The keys of this screen, on the bottom line.
fn draw_keys(world: &World, d: &mut DrawList) {
    let plan = &world.plan;
    let mut hints = Vec::new();
    // With nothing to change there is nothing to pick.
    if plan.rows() > 2 {
        hints.push(Hint::key("Up/Down", "pick"));
        hints.push(Hint::key("Left/Right", "change"));
    }
    const DIGITS: [&str; 9] = ["1", "1-2", "1-3", "1-4", "1-5", "1-6", "1-7", "1-8", "1-9"];
    let tabs = plan.tabs().clamp(1, 9);
    if tabs > 1 {
        hints.push(Hint::key(DIGITS[tabs - 1], "tabs"));
    }
    if plan.rule_of(plan.row).is_some() && plan.rules_open() > 1 {
        hints.push(Hint::key("Shift+Up/Down", "move rule"));
    }
    hints.push(Hint::key(
        "{start}",
        if plan.back { "back" } else { "start the hunt" },
    ));
    let bar = crate::intro::BAR;
    let hints = bar.fit(hints);
    bar.draw(&hints, d);
    if let Some(line) = crate::intro::plan_line(world) {
        crate::intro::PLAN_BAR.draw(&line, d);
    }
}

/// The valley small: rock, the pasture, the traps and every spot, each
/// squad's own in its color and the one shown ringed. On the squads' tabs,
/// what goes with it under it; on the longhouse's, the objectives.
fn draw_map(world: &World, d: &mut DrawList) {
    let v = &world.tuning.valley;
    let k = MAP_SCALE / crate::YARD;
    let small = |r: Rect| Rect::new(MAP_AT.x + r.x * k, MAP_AT.y + r.y * k, r.w * k, r.h * k);
    let frame = small(v.bounds());
    d.rect(
        Rect::new(frame.x - 2.0, frame.y - 2.0, frame.w + 4.0, frame.h + 4.0),
        PANEL,
    )
    .tag("plan_map", 0);
    d.rect(frame, Color::hex(0x3d5a2e)).tag("plan_map", 0);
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
    for r in &v.ravines {
        let half = crate::yd(r.floor) * 0.5;
        let line = r.line();
        for w in line.windows(3).step_by(2) {
            let (a, b) = (w[0], w[2]);
            let quad: Vec<Vec2> = [
                a.0 + a.1 * half,
                b.0 + b.1 * half,
                b.0 - b.1 * half,
                a.0 - a.1 * half,
            ]
            .iter()
            .map(|p| MAP_AT + *p * (MAP_SCALE / crate::YARD))
            .collect();
            d.polygon(&quad, Color::hex(0x6e5a40)).tag("plan_map", 2);
        }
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
    // The way in, and the raptor's den.
    let start = on_map(v.start);
    d.circle(start, 2.5, INK).tag("plan_start_mark", 0);
    d.text(start + vec2(4.0, -3.0), "you", INK)
        .tag("plan_start_mark", 0);
    let spots = if world.plan.places {
        world.tuning.squads.spots.as_slice()
    } else {
        &[]
    };
    for (i, spot) in spots.iter().enumerate() {
        d.circle(on_map(spot.at), 2.0, DIM)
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
        d.circle(at, 3.0, squad_color(n))
            .tag("plan_squad", n as u32);
        if n == world.plan.tab {
            d.stroke(&ring(at, 6.0), 1.0, PICK)
                .closed()
                .tag("plan_squad", n as u32);
        }
    }
    if !world.plan.on_village() {
        draw_side(world, d);
    }
}

fn ring(at: Vec2, r: f32) -> Vec<Vec2> {
    (0..12)
        .map(|i| at + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 12.0) * r)
        .collect()
}
