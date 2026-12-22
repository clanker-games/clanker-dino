//! What a hunt came to, shown when it is over: what came home and what was
//! lost, what each trap did, who of the squads fell, how the hunter fared,
//! and after a loss one line on what to try next. The hunt keeps a small
//! tally of what happened as it goes; `end_hunt` turns it into the results.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::dinos::Species;
use crate::intro::Tool;
use crate::stock::Stock;
use crate::{Event, World};

/// What happened in a hunt so far that the results tell.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tally {
    /// Each trap that landed: its place in `[[traps]]`, the dinosaurs and
    /// the squad members it hit.
    pub traps: Vec<(usize, u32, u32)>,
    /// Harm done to the quarry.
    pub wounds: u32,
    /// Spears that glanced off armor.
    pub glanced: u32,
    /// Times the hunter was hit.
    pub hits: u32,
}

/// The results of a won or lost hunt.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Results {
    pub won: bool,
    /// Seconds the hunt took.
    pub seconds: u32,
    pub home: Stock,
    /// What was gathered and dropped in the rout.
    pub dropped: Stock,
    /// Spears broken, and spears left in the field after a loss.
    pub broken: u32,
    pub left: u32,
    /// One line for each trap that landed.
    pub traps: Vec<String>,
    /// One line for each squad that lost anyone.
    pub fallen: Vec<String>,
    /// The hunter's health at the end, of the most.
    pub health: (u32, u32),
    /// The quarry, and its health at the end, of the most.
    pub quarry: (Species, u32, u32),
    /// What to try next, after a loss.
    pub tip: Option<String>,
    /// After an opening hunt won, the next one and what it brings.
    #[serde(default)]
    pub next: Vec<String>,
    /// Whether the stock and the squads are of any use yet (src/intro.rs):
    /// their lines are left out before.
    #[serde(default = "yes")]
    pub stock: bool,
    #[serde(default = "yes")]
    pub squads: bool,
    /// Whether anything yet could hurt the hunter.
    #[serde(default = "yes")]
    pub bites: bool,
}

fn yes() -> bool {
    true
}

/// The results panel's width and place across; its height follows its lines,
/// and it is centered on the canvas.
pub const PANEL: Rect = Rect::new(80.0, 70.0, 480.0, 196.0);
/// Glyphs in a line of the panel.
pub const WIDTH: usize = 56;

/// Keep count of this step's events.
pub fn note(world: &mut World, events: &[Event]) {
    let quarry = world.quarry();
    for e in events {
        match e {
            Event::TrapLanded {
                trap,
                dinos,
                members,
                ..
            } => world.tally.traps.push((*trap, *dinos, *members)),
            Event::DinoHurt { dino, harm, .. } => {
                if world
                    .dinos
                    .iter()
                    .any(|d| d.id == *dino && d.species == quarry)
                {
                    world.tally.wounds += harm;
                }
            }
            Event::SpearGlanced { .. } => world.tally.glanced += 1,
            Event::PlayerHurt { .. } => world.tally.hits += 1,
            _ => {}
        }
    }
}

/// The results of the hunt now ending, before the dead are counted.
pub fn of(world: &World, won: bool, home: &Stock) -> Results {
    let quarry = world.quarry();
    let q = world
        .dinos
        .iter()
        .filter(|d| d.species == quarry)
        .min_by_key(|d| d.health);
    let traps = world
        .tally
        .traps
        .iter()
        .map(|&(i, dinos, members)| {
            let name = world
                .tuning
                .traps
                .get(i)
                .map_or("a trap", |t| t.name.as_str());
            let what = match (dinos, members) {
                (0, 0) => "fell on nothing".to_string(),
                (0, m) => format!("hit {m} of our own"),
                (1, 0) => "hit one".to_string(),
                (n, 0) => format!("hit {n}"),
                (n, m) => format!("hit {n}, and {m} of our own"),
            };
            format!("The {name} {what}")
        })
        .collect();
    let fallen = world
        .squads
        .iter()
        .filter_map(|s| {
            let dead = s.members.len() - s.alive() as usize;
            (dead > 0).then(|| format!("{}'s squad lost {dead} of {}", s.leader, s.members.len()))
        })
        .collect();
    let left = if won {
        0
    } else {
        world.spears.ground.len() as u32
            + world.spears.flying.len() as u32
            + world.dinos.iter().map(|d| d.spears).sum::<u32>()
    };
    let mut r = Results {
        won,
        seconds: world.tick / 60,
        home: *home,
        dropped: if won { Stock::default() } else { world.pouch },
        broken: world.spears_broken,
        left,
        traps,
        fallen,
        health: (world.player.health, world.tuning.player.health),
        quarry: (
            quarry,
            q.map_or(0, |d| d.health),
            q.map_or(0, |d| d.max_health),
        ),
        tip: None,
        next: Vec::new(),
        stock: world.open(Tool::Bench),
        squads: world.open(Tool::Squad),
        bites: world.open(Tool::Dodge),
    };
    if won {
        r.next = crate::intro::next_lines(world);
    } else {
        // An opening hunt's own tip names only what is open.
        r.tip = Some(match world.opening() {
            Some(hunt) => hunt.tip.clone(),
            None => tip(world, &r),
        });
    }
    r
}

/// One line on what to try next, from what went wrong.
fn tip(world: &World, r: &Results) -> String {
    let quarry = r.quarry.0.name();
    let row = world.row(r.quarry.0);
    if let Some(&(i, _, _)) = world.tally.traps.iter().find(|t| t.1 == 0) {
        let name = world
            .tuning
            .traps
            .get(i)
            .map_or("trap", |t| t.name.as_str());
        format!("Blow the horn as it comes under the {name}, not before")
    } else if world.tally.hits >= 2 && row.lunge_speed <= 0.0 {
        // A swing all round is not dodged on the spot; the player who keeps
        // eating it needs this before anything about traps.
        if r.quarry.0 == Species::Clubtail {
            format!("When the {quarry} sets its feet, run clear of its tail")
        } else {
            format!("When the {quarry} sets its feet, run out of its reach")
        }
    } else if row.armor > 0 && world.tally.glanced >= 2 {
        format!("Spears glance off the {quarry}: stun it with a net or a trap first")
    } else if world.tally.traps.is_empty() && !world.traps.is_empty() {
        format!("Lead the {quarry} under a trap, then blow the horn")
    } else if world.tally.hits >= 2 {
        format!("Step out of the {quarry}'s move, then strike while it recovers")
    } else {
        format!("Carry more spears, or a net, against the {quarry}")
    }
}

/// The lines the panel shows, each at most `WIDTH` glyphs.
pub fn lines(r: &Results) -> Vec<String> {
    let (quarry, health, max) = r.quarry;
    let mut out = Vec::new();
    let mut took = format!("Took {}:{:02}", r.seconds / 60, r.seconds % 60);
    if r.bites {
        took.push_str(&format!(
            ". You ended with {} of {} health",
            r.health.0, r.health.1
        ));
    }
    out.push(took);
    if !r.won && max > 0 {
        out.push(format!(
            "The {} got away with {health} of {max} health",
            quarry.name()
        ));
    }
    if r.stock {
        out.push(format!("Home: {}", r.home.text()));
    }
    let mut lost = Vec::new();
    if r.broken > 0 {
        lost.push(format!("{} broken", count(r.broken, "spear")));
    }
    if r.left > 0 {
        lost.push(format!("{} left behind", count(r.left, "spear")));
    }
    if r.stock && r.dropped != Stock::default() {
        lost.push(format!("dropped {}", r.dropped.text()));
    }
    if !lost.is_empty() {
        out.push(format!("Lost: {}", lost.join(", ")));
    }
    out.extend(r.traps.iter().cloned());
    if !r.squads {
        // Nobody else was out.
    } else if r.fallen.is_empty() {
        out.push("Every squad came back whole".to_string());
    } else {
        out.extend(r.fallen.iter().cloned());
    }
    if let Some(tip) = &r.tip {
        out.push(format!("Next time: {tip}"));
    }
    if !r.next.is_empty() {
        out.push(String::new());
        out.extend(r.next.iter().cloned());
    }
    out.iter().flat_map(|l| wrap(l)).collect()
}

/// A line broken between words to fit `WIDTH`, the rest indented.
fn wrap(line: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    for word in line.split(' ') {
        let last = out.last_mut().expect("a line");
        if !last.trim().is_empty() && last.len() + 1 + word.len() > WIDTH {
            out.push(format!("  {word}"));
        } else {
            if !last.is_empty() {
                last.push(' ');
            }
            last.push_str(word);
        }
    }
    out
}

fn count(n: u32, what: &str) -> String {
    if n == 1 {
        format!("1 {what}")
    } else {
        format!("{n} {what}s")
    }
}

/// The panel over the hunt once it is over.
pub fn draw(world: &World, d: &mut DrawList) {
    let Some(r) = &world.results else { return };
    let shown: Vec<String> = lines(r).into_iter().take(11).collect();
    let h = 36.0 + shown.len() as f32 * 12.0 + 26.0;
    let panel = Rect::new(PANEL.x, 180.0 - h / 2.0, PANEL.w, h);
    d.round_rect(panel, 4.0, Color::hex(0x101810).with_alpha(225))
        .tag("results", 0);
    let title = if r.won {
        format!("HUNT WON: THE {} IS DOWN", r.quarry.0.name().to_uppercase())
    } else {
        "HUNT LOST".to_string()
    };
    let gold = Color::hex(0xf0c850);
    let w = title.len() as f32 * 16.0;
    let scale = if w <= panel.w - 16.0 { 2 } else { 1 };
    let w = title.len() as f32 * 8.0 * scale as f32;
    d.text_scaled(
        vec2(panel.x + (panel.w - w) / 2.0, panel.y + 10.0),
        title,
        scale,
        gold,
    )
    .tag("results", 1);
    let text = Color::hex(0xe8e0c8);
    let soft = Color::hex(0xc8b890);
    let mut y = panel.y + 36.0;
    let mut tip = false;
    for line in shown {
        tip |= line.starts_with("Next time");
        tip |= line.starts_with("New: ");
        let color = if line.starts_with("Next hunt")
            || line.starts_with("New: ")
            || line.starts_with("Every command")
            || line.starts_with("Next time")
            || (tip && line.starts_with("  "))
        {
            gold
        } else if line.starts_with("Home") {
            text
        } else {
            soft
        };
        d.text(vec2(panel.x + 12.0, y), line, color)
            .tag("results", 2);
        y += 12.0;
    }
    let keys = "Enter: go home";
    d.text(
        vec2(
            panel.x + panel.w - 12.0 - keys.len() as f32 * 8.0,
            panel.y + panel.h - 16.0,
        ),
        keys,
        gold,
    )
    .tag("results", 3);
}
