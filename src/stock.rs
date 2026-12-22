//! What the village has and what the player gathers (design, "Hunts that
//! cost", M3). Materials lie in patches of the valley: wood in the grove,
//! stone below the ravine, fiber in the long grass; a duckbill's carcass gives
//! meat. The player gathers by walking over them into a pouch, which goes into
//! the village's stock when the hunt is won, and is dropped when they go down.
//! On the plan screen the stock is crafted into spears, rope and nets. Spears
//! are taken from the stock into each hunt, break now and then, and are
//! brought back from the field after a win.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{Event, World, rect_of, yd};

/// A thing the village keeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Item {
    Wood,
    Stone,
    Fiber,
    Meat,
    Rope,
    Spear,
    Net,
}

impl Item {
    pub fn name(self) -> &'static str {
        match self {
            Item::Wood => "wood",
            Item::Stone => "stone",
            Item::Fiber => "fiber",
            Item::Meat => "meat",
            Item::Rope => "rope",
            Item::Spear => "spear",
            Item::Net => "net",
        }
    }

    /// `n` of it as the screen says it: "1 spear", "6 spears", "3 wood".
    pub fn count(self, n: u32) -> String {
        match self {
            Item::Spear | Item::Net if n != 1 => format!("{n} {}s", self.name()),
            _ => format!("{n} {}", self.name()),
        }
    }

    pub const ALL: [Item; 7] = [
        Item::Wood,
        Item::Stone,
        Item::Fiber,
        Item::Meat,
        Item::Rope,
        Item::Spear,
        Item::Net,
    ];
}

/// A count of each item. In `tuning.toml` a recipe's needs and the starting
/// stock are written as one, naming only the items there are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Stock {
    pub wood: u32,
    pub stone: u32,
    pub fiber: u32,
    pub meat: u32,
    pub rope: u32,
    pub spears: u32,
    pub nets: u32,
}

impl Stock {
    pub fn get(&self, item: Item) -> u32 {
        match item {
            Item::Wood => self.wood,
            Item::Stone => self.stone,
            Item::Fiber => self.fiber,
            Item::Meat => self.meat,
            Item::Rope => self.rope,
            Item::Spear => self.spears,
            Item::Net => self.nets,
        }
    }

    pub fn get_mut(&mut self, item: Item) -> &mut u32 {
        match item {
            Item::Wood => &mut self.wood,
            Item::Stone => &mut self.stone,
            Item::Fiber => &mut self.fiber,
            Item::Meat => &mut self.meat,
            Item::Rope => &mut self.rope,
            Item::Spear => &mut self.spears,
            Item::Net => &mut self.nets,
        }
    }

    pub fn add(&mut self, other: &Stock) {
        for item in Item::ALL {
            *self.get_mut(item) += other.get(item);
        }
    }

    /// Takes `other` out, if there is all of it.
    pub fn take(&mut self, other: &Stock) -> bool {
        if Item::ALL.iter().any(|i| self.get(*i) < other.get(*i)) {
            return false;
        }
        for item in Item::ALL {
            *self.get_mut(item) -= other.get(item);
        }
        true
    }

    /// What `other` has that this lacks, item by item.
    pub fn short_of(&self, other: &Stock) -> Stock {
        let mut out = Stock::default();
        for item in Item::ALL {
            *out.get_mut(item) = other.get(item).saturating_sub(self.get(item));
        }
        out
    }

    pub fn is_empty(&self) -> bool {
        Item::ALL.iter().all(|i| self.get(*i) == 0)
    }

    /// As the screen says it: "1 wood, 1 stone", the items there are.
    pub fn text(&self) -> String {
        let parts: Vec<String> = Item::ALL
            .iter()
            .filter(|i| self.get(**i) > 0)
            .map(|i| i.count(self.get(*i)))
            .collect();
        if parts.is_empty() {
            "nothing".to_string()
        } else {
            parts.join(", ")
        }
    }
}

/// A patch of the valley where one material lies.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Patch {
    pub item: Item,
    /// A rect in yards.
    pub area: [f32; 4],
    pub count: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    pub make: Item,
    pub needs: Stock,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StockTuning {
    /// What the village has at the start of the game.
    pub start: Stock,
    /// Spears and nets the player takes from the stock into a hunt, at most.
    pub carry_spears: u32,
    pub carry_nets: u32,
    /// Yards from the player a material is picked up at.
    pub pickup: f32,
    pub patches: Vec<Patch>,
    pub recipes: Vec<Recipe>,
}

/// A material lying in the valley.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pickup {
    pub item: Item,
    pub pos: Vec2,
}

/// The materials of the patches, scattered by the world's RNG.
pub fn scatter(world: &mut World) {
    if !world.open(crate::intro::Tool::Bench) {
        return;
    }
    let patches = world.tuning.stock.patches.clone();
    for patch in patches {
        let r = rect_of(patch.area);
        for _ in 0..patch.count {
            let pos = vec2(
                world.rng.range_f32(r.x, r.right()),
                world.rng.range_f32(r.y, r.bottom()),
            );
            if !crate::valley::blocked(&world.tuning.valley, pos, 2.0) {
                world.pickups.push(Pickup {
                    item: patch.item,
                    pos,
                });
            }
        }
    }
}

/// The player gathers what lies within reach, and a carcass's meat.
pub fn gather(world: &mut World, events: &mut Vec<Event>) {
    if world.player.down {
        return;
    }
    let pos = world.player.pos;
    let reach = yd(world.tuning.stock.pickup);
    let mut got = Vec::new();
    world.pickups.retain(|p| {
        if p.pos.distance(pos) <= reach {
            got.push(p.item);
            false
        } else {
            true
        }
    });
    for d in world.dinos.iter_mut().filter(|d| !d.alive() && d.meat > 0) {
        if d.pos.distance(pos) <= reach + world.tuning.species.of(d.species).radius() {
            for _ in 0..d.meat {
                got.push(Item::Meat);
            }
            d.meat = 0;
        }
    }
    for item in got {
        *world.pouch.get_mut(item) += 1;
        events.push(Event::Gathered { item });
    }
}

/// Makes one of recipe `n` from the stock, if there is what it needs.
pub fn craft(world: &mut World, n: usize, events: &mut Vec<Event>) -> bool {
    let Some(recipe) = world.tuning.stock.recipes.get(n).cloned() else {
        return false;
    };
    if !world.carry.stock.take(&recipe.needs) {
        return false;
    }
    *world.carry.stock.get_mut(recipe.make) += 1;
    world.carry.seen |= crate::intro::SEEN_CRAFT;
    events.push(Event::Crafted { item: recipe.make });
    true
}

/// The materials lying in the valley.
pub fn draw(world: &World, d: &mut DrawList) {
    for (i, p) in world.pickups.iter().enumerate() {
        let id = i as u32;
        let at = p.pos;
        // A faint pale ring and a shadow, so a pickup stands out from the
        // stones and plants of the scenery round it.
        d.ellipse(at, 5.0, 4.0, Color::hex(0xf0e8c0).with_alpha(45))
            .tag("pickup", id);
        d.ellipse(
            at + vec2(1.0, 1.5),
            2.8,
            1.8,
            Color::hex(0x101410).with_alpha(90),
        )
        .tag("pickup", id);
        match p.item {
            Item::Wood => {
                d.stroke(
                    &[at + vec2(-3.0, 1.5), at + vec2(3.0, -1.5)],
                    1.5,
                    Color::hex(0x8a6a42),
                )
                .tag("pickup", id);
                d.line(
                    at + vec2(0.0, 0.0),
                    at + vec2(1.5, 2.5),
                    Color::hex(0x8a6a42),
                )
                .tag("pickup", id);
            }
            Item::Stone => {
                d.circle(at, 2.0, Color::hex(0xb0aca0)).tag("pickup", id);
                d.circle(at + vec2(-0.6, -0.6), 0.8, Color::hex(0xdcd8cc))
                    .tag("pickup", id);
            }
            Item::Fiber => {
                for k in 0..3 {
                    let x = (k as f32 - 1.0) * 1.5;
                    d.line(
                        at + vec2(x, 2.0),
                        at + vec2(x * 1.6, -2.5),
                        Color::hex(0x9ac05a),
                    )
                    .tag("pickup", id);
                }
            }
            _ => {
                d.circle(at, 2.0, Color::hex(0xc05a4a)).tag("pickup", id);
            }
        }
    }
}
