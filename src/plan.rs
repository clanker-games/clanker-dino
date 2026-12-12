//! The plan screen: before the hunt, where the squad stands and its two rules
//! (design, "Squads"; M1 has one squad). Up and down pick a row, left and
//! right change it, and Space or Enter on Start begins the hunt. The plan
//! stays from one hunt to the next.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::World;
use crate::squads::{Rule, SquadPlan, SquadsTuning, Then, When};

/// The rows: the spot, each rule's condition and action, and Start.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Plan {
    pub squad: SquadPlan,
    pub row: usize,
}

impl Plan {
    pub fn new(tuning: &SquadsTuning) -> Plan {
        Plan {
            squad: tuning.default.clone(),
            row: 0,
        }
    }

    /// Rows: spot, then two for each rule, then Start.
    pub fn rows(&self) -> usize {
        1 + self.squad.rules.len() * 2 + 1
    }

    pub fn on_start(&self) -> bool {
        self.row + 1 == self.rows()
    }
}

/// The conditions the screen offers, in order.
pub fn whens(tuning: &SquadsTuning) -> Vec<When> {
    let mut list = vec![When::Never, When::Horn];
    list.extend(tuning.near.iter().map(|n| When::Near(n.round() as u32)));
    list
}

fn cycle<T: PartialEq + Copy>(list: &[T], now: T, by: i32) -> T {
    let at = list.iter().position(|x| *x == now).unwrap_or(0) as i32;
    let n = list.len() as i32;
    list[(at + by).rem_euclid(n) as usize]
}

/// One step of the plan screen. True when the hunt should start.
pub fn step(world: &mut World, pressed: &Input) -> bool {
    let tuning = world.tuning.squads.clone();
    let plan = &mut world.plan;
    let rows = plan.rows();
    if pressed.up {
        plan.row = (plan.row + rows - 1) % rows;
    }
    if pressed.down {
        plan.row = (plan.row + 1) % rows;
    }
    let by = i32::from(pressed.right) - i32::from(pressed.left);
    if by != 0 {
        let row = plan.row;
        if row == 0 {
            let n = tuning.spots.len().max(1) as i32;
            plan.squad.spot = (plan.squad.spot as i32 + by).rem_euclid(n) as usize;
        } else if row < rows - 1 {
            let rule = &mut plan.squad.rules[(row - 1) / 2];
            if (row - 1).is_multiple_of(2) {
                rule.when = cycle(&whens(&tuning), rule.when, by);
            } else {
                rule.then = cycle(&Then::ALL, rule.then, by);
            }
        }
    }
    pressed.start || (pressed.a && plan.on_start())
}

fn rule_text(rule: &Rule) -> (String, String) {
    (rule.when.label(), rule.then.label().to_string())
}

/// The plan screen.
pub fn draw(world: &World, d: &mut DrawList) {
    let plan = &world.plan;
    let tuning = &world.tuning.squads;
    let ink = Color::hex(0xe8e0c8);
    let dim = Color::hex(0x8a8670);
    let pick = Color::hex(0xf0c850);
    d.text_scaled(vec2(40.0, 28.0), "THE PLAN", 3, ink)
        .tag("plan_title", 0);
    let leader = tuning
        .leaders
        .first()
        .cloned()
        .unwrap_or_else(|| "Squad".to_string());
    d.text_scaled(
        vec2(40.0, 70.0),
        format!("{leader}'s squad of {}", tuning.members),
        2,
        dim,
    )
    .tag("plan_squad", 0);
    let spot = tuning
        .spots
        .get(plan.squad.spot)
        .map(|s| s.name.clone())
        .unwrap_or_default();
    let mut rows: Vec<(String, String)> = vec![("Stand at".to_string(), spot)];
    for (n, rule) in plan.squad.rules.iter().enumerate() {
        let (when, then) = rule_text(rule);
        rows.push((format!("{} when", n + 1), when));
        rows.push(("  then".to_string(), then));
    }
    rows.push(("".to_string(), "START THE HUNT".to_string()));
    for (i, (label, value)) in rows.iter().enumerate() {
        let y = 110.0 + i as f32 * 26.0;
        let on = i == plan.row;
        let color = if on { pick } else { ink };
        if on {
            d.text_scaled(vec2(24.0, y), ">", 2, pick)
                .tag("plan_cursor", 0);
        }
        d.text_scaled(vec2(44.0, y), label.clone(), 2, dim)
            .tag("plan_row", i as u32);
        let shown = if i + 1 < rows.len() {
            format!("< {value} >")
        } else {
            value.clone()
        };
        d.text_scaled(vec2(200.0, y), shown, 2, color)
            .tag("plan_value", i as u32);
    }
    let c = &world.carry;
    let mut note = format!("Hunts {}  won {}  lost {}", c.hunts, c.won, c.lost);
    if let Some(h) = c.raptor_health {
        note.push_str(&format!(
            "   The raptor lives: {h} health, {} spears in it",
            c.raptor_spears
        ));
    }
    d.text(vec2(40.0, 290.0), note, dim).tag("plan_tally", 0);
    let help = [
        "Up/down pick a row, left/right change it, Enter starts the hunt.",
        "Hunt: WASD move, Space sprint, X dodge, Shift horn,",
        "left click thrust, right click throw.",
    ];
    for (i, line) in help.iter().enumerate() {
        d.text(vec2(40.0, 312.0 + i as f32 * 12.0), *line, dim)
            .tag("plan_help", i as u32);
    }
}
