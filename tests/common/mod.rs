//! What the tests share: a world from a scenario, a step with its events and
//! the per-step check, and input that walks toward a place or points the mouse
//! at one.

#![allow(dead_code)]

use dino::plan::Plan;
use dino::squads::Rule;
use dino::{Carry, Event, Tuning, World};
use engine::prelude::*;

/// The world of a scenario, seed 1.
pub fn world(start: &str) -> World {
    let tuning = Tuning::default();
    let carry = Carry::new(&tuning);
    World::begin(1, tuning, carry, None, start)
}

/// The world of a scenario with the first squad's rules set, as the plan
/// screen would set them.
pub fn world_with_rules(start: &str, rules: Vec<Rule>, spot: usize) -> World {
    world_with_squad(start, 0, rules, spot)
}

/// The world of a scenario with squad `n`'s rules and spot set.
pub fn world_with_squad(start: &str, n: usize, rules: Vec<Rule>, spot: usize) -> World {
    let tuning = Tuning::default();
    let mut plan = Plan::new(&tuning);
    plan.squads[n].rules = rules;
    plan.squads[n].spot = spot;
    let carry = Carry::new(&tuning);
    World::begin(1, tuning, carry, Some(plan), start)
}

/// The tuning row of the trap named `name`, and its place in the list.
pub fn trap(world: &World, name: &str) -> (usize, dino::traps::TrapTuning) {
    let i = world
        .tuning
        .traps
        .iter()
        .position(|t| t.name == name)
        .unwrap_or_else(|| panic!("no trap named {name}"));
    (i, world.tuning.traps[i].clone())
}

/// One step, its events, and the per-step check.
pub fn step(world: &mut World, input: Input) -> Vec<Event> {
    let mut events = Vec::new();
    world.step(&input, &mut events);
    if let Err(problem) = world.check_invariants() {
        panic!("step {}: {problem}", world.tick);
    }
    events
}

/// `n` steps of the same input, and every event.
pub fn hold(world: &mut World, input: Input, n: u32) -> Vec<Event> {
    let mut all = Vec::new();
    for _ in 0..n {
        all.extend(step(world, input));
    }
    all
}

/// The pointer on a place in the world, as the canvas sees it.
pub fn pointer_at(world: &World, at: Vec2) -> Option<(i32, i32)> {
    let on = at - world.camera;
    Some((on.x.round() as i32, on.y.round() as i32))
}

/// From the village, walks out of the gate until the hunt starts, and the
/// events of the step it did.
pub fn set_out(world: &mut World) -> Vec<Event> {
    let gate = dino::rect_of(world.tuning.village.gate).center();
    for _ in 0..60 * 60 {
        let input = toward(world, gate);
        let events = step(world, input);
        if world.phase == dino::Phase::Hunt {
            return events;
        }
    }
    panic!("never got out of the gate");
}

/// Input that moves the player toward `to`, the directions it needs.
pub fn toward(world: &World, to: Vec2) -> Input {
    let d = to - world.player.pos;
    let dead = 2.0;
    Input {
        left: d.x < -dead,
        right: d.x > dead,
        up: d.y < -dead,
        down: d.y > dead,
        ..Input::NONE
    }
}

/// Steers toward `to` along a path round the rock: a breadth-first search
/// over a grid a yard square of where a body a little wider than the
/// hunter's can stand, planned again every half second or when the goal
/// moves.
pub struct Steer {
    open: Vec<bool>,
    cols: i32,
    rows: i32,
    path: Vec<Vec2>,
    planned_for: Option<Vec2>,
    age: u32,
}

impl Steer {
    pub fn new(world: &World) -> Self {
        let v = &world.tuning.valley;
        let (cols, rows) = (v.width as i32, v.height as i32);
        let mut open = Vec::with_capacity((cols * rows) as usize);
        for y in 0..rows {
            for x in 0..cols {
                let p = vec2(dino::yd(x as f32 + 0.5), dino::yd(y as f32 + 0.5));
                open.push(!dino::valley::blocked(v, p, dino::yd(1.3)));
            }
        }
        Steer {
            open,
            cols,
            rows,
            path: Vec::new(),
            planned_for: None,
            age: 0,
        }
    }

    fn cell(&self, p: Vec2) -> (i32, i32) {
        (
            ((p.x / dino::yd(1.0)) as i32).clamp(0, self.cols - 1),
            ((p.y / dino::yd(1.0)) as i32).clamp(0, self.rows - 1),
        )
    }

    fn plan(&mut self, from: Vec2, to: Vec2) {
        let (cols, rows) = (self.cols, self.rows);
        let idx = |(x, y): (i32, i32)| (y * cols + x) as usize;
        let start = self.cell(from);
        let goal = self.cell(to);
        let mut came = vec![u32::MAX; (cols * rows) as usize];
        let mut queue = std::collections::VecDeque::new();
        came[idx(start)] = idx(start) as u32;
        queue.push_back(start);
        let mut found = false;
        while let Some(c) = queue.pop_front() {
            if c == goal {
                found = true;
                break;
            }
            for (dx, dy) in [
                (1, 0),
                (-1, 0),
                (0, 1),
                (0, -1),
                (1, 1),
                (1, -1),
                (-1, 1),
                (-1, -1),
            ] {
                let n = (c.0 + dx, c.1 + dy);
                if n.0 < 0 || n.1 < 0 || n.0 >= cols || n.1 >= rows {
                    continue;
                }
                // The goal's own cell counts open: a dinosaur may stand by rock.
                if came[idx(n)] != u32::MAX || (!self.open[idx(n)] && n != goal) {
                    continue;
                }
                came[idx(n)] = idx(c) as u32;
                queue.push_back(n);
            }
        }
        self.path.clear();
        if found {
            let mut at = idx(goal);
            while at != idx(start) {
                let (x, y) = ((at as i32) % cols, (at as i32) / cols);
                self.path
                    .push(vec2(dino::yd(x as f32 + 0.5), dino::yd(y as f32 + 0.5)));
                at = came[at] as usize;
            }
            self.path.reverse();
        }
        self.planned_for = Some(to);
        self.age = 0;
    }

    pub fn toward(&mut self, world: &World, to: Vec2) -> Input {
        let me = world.player.pos;
        self.age += 1;
        if self.age > 30
            || self
                .planned_for
                .is_none_or(|p| p.distance(to) > dino::yd(4.0))
        {
            self.plan(me, to);
        }
        // The farthest of the next few cells, or the goal itself.
        while self.path.len() > 1 && self.path[0].distance(me) < dino::yd(1.2) {
            self.path.remove(0);
        }
        let next = self.path.get(2).or(self.path.last()).copied().unwrap_or(to);
        toward(world, next)
    }
}
