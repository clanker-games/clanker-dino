//! The world (M5): regions, each a valley of its own with its traps, its
//! squads' spots, its materials, its herd and a raptor hardier than the last.
//! Each region has an objective, set on the hunt board: kill its raptor. With
//! a region's objective done, a trail opens on its far edge to the next
//! region, and walking it takes the hunt there; a region reached once is one
//! the village can set out for (fast travel).
//!
//! `[[regions]]` in `tuning.toml` lists them. The first is the valley of M1
//! to M4, whose ground stays in `[valley]`, `[[traps]]`, `[squads] spots`,
//! `[stock] patches` and `[hunt] herd`; a later region gives its own, and
//! what it leaves out it takes from the first. `Tuning::enter` puts a region's
//! ground in those places, so the rest of the game reads them as before.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::dinos::Species;
use crate::squads::Spot;
use crate::stock::Patch;
use crate::traps::TrapTuning;
use crate::valley::ValleyTuning;
use crate::{Tuning, World, pt, yd};

fn one() -> f32 {
    1.0
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegionTuning {
    pub name: String,
    /// The hunt board's line for it.
    pub objective: String,
    /// The raptor's health here, times its row's.
    #[serde(default = "one")]
    pub hardy: f32,
    #[serde(default)]
    pub valley: Option<ValleyTuning>,
    #[serde(default)]
    pub traps: Option<Vec<TrapTuning>>,
    #[serde(default)]
    pub spots: Option<Vec<Spot>>,
    #[serde(default)]
    pub patches: Option<Vec<Patch>>,
    #[serde(default)]
    pub herd: Option<u32>,
    /// The species whose death wins a hunt here and does the objective (M6).
    #[serde(default = "raptor")]
    pub quarry: Species,
    /// The predator at the den (M7): the raptor, or a bigger one.
    #[serde(default = "raptor")]
    pub hunter: Species,
    /// Other dinosaurs that roam their own part of the region (M6).
    #[serde(default)]
    pub groups: Vec<Group>,
}

fn raptor() -> Species {
    Species::Raptor
}

/// Dinosaurs of one species that graze or patrol round their own place.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Group {
    pub species: Species,
    pub count: u32,
    /// The middle of where they roam, and how far round, in yards.
    pub at: [f32; 2],
    pub radius: f32,
}

impl Tuning {
    /// The groups of region `r`.
    pub fn groups(&self, r: usize) -> &[Group] {
        self.regions.get(r).map_or(&[], |x| x.groups.as_slice())
    }

    /// The predator at region `r`'s den.
    pub fn hunter(&self, r: usize) -> Species {
        self.regions.get(r).map_or(Species::Raptor, |x| x.hunter)
    }
}

/// What the village knows of a region, and what its raptor keeps.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RegionCarry {
    /// Reached on foot at least once; the village can set out for it.
    pub found: bool,
    /// Its objective is done: its raptor was killed.
    pub done: bool,
    /// The raptor's health when the last hunt here ended, if it lived.
    pub raptor_health: Option<u32>,
    pub raptor_spears: u32,
    /// Hunts the raptor here was hurt in and lived.
    pub raptor_scars: u32,
    /// With the objective done, what a hunt here is after, if the hunt board
    /// changed it from the region's quarry.
    #[serde(default)]
    pub hunt_for: Option<Species>,
}

impl Tuning {
    /// Puts region `r`'s ground where the game reads it. The first call keeps
    /// the first region's ground from the top-level tables, so entering it
    /// again after another restores it.
    pub fn enter(&mut self, r: usize) {
        if let Some(first) = self.regions.first_mut() {
            first.valley.get_or_insert_with(|| self.valley.clone());
            first.traps.get_or_insert_with(|| self.traps.clone());
            first.spots.get_or_insert_with(|| self.squads.spots.clone());
            first
                .patches
                .get_or_insert_with(|| self.stock.patches.clone());
            first.herd.get_or_insert(self.hunt.herd);
        }
        let (Some(first), Some(region)) = (self.regions.first(), self.regions.get(r)) else {
            return;
        };
        if let Some(v) = region.valley.as_ref().or(first.valley.as_ref()) {
            self.valley = v.clone();
        }
        if let Some(v) = region.traps.as_ref().or(first.traps.as_ref()) {
            self.traps = v.clone();
        }
        if let Some(v) = region.spots.as_ref().or(first.spots.as_ref()) {
            self.squads.spots = v.clone();
        }
        if let Some(v) = region.patches.as_ref().or(first.patches.as_ref()) {
            self.stock.patches = v.clone();
        }
        if let Some(v) = region.herd.or(first.herd) {
            self.hunt.herd = v;
        }
    }

    /// The name of region `r`.
    /// What a hunt in region `r` can be after once its objective is done:
    /// its quarry first, then its den's hunter, its groups' species and the
    /// herd's, each once.
    pub fn prey(&self, r: usize) -> Vec<Species> {
        let Some(region) = self.regions.get(r) else {
            return vec![Species::Raptor];
        };
        let mut list = vec![region.quarry, region.hunter];
        list.extend(region.groups.iter().map(|g| g.species));
        if region.herd.unwrap_or(self.hunt.herd) > 0 {
            list.push(Species::Duckbill);
        }
        let mut seen = Vec::new();
        for s in list {
            if !seen.contains(&s) {
                seen.push(s);
            }
        }
        seen
    }

    pub fn region_name(&self, r: usize) -> &str {
        self.regions
            .get(r)
            .map_or("the valley", |x| x.name.as_str())
    }

    /// The raptor's health in region `r`, times its row's.
    pub fn hardy(&self, r: usize) -> f32 {
        self.regions.get(r).map_or(1.0, |x| x.hardy)
    }
}

/// The trail on to the next region, if this one's objective is done and
/// there is a next.
pub fn onward(world: &World) -> Option<Vec2> {
    let r = world.carry.region;
    // The opening hunts each have their own place; the trail waits.
    if world.rung.is_some() {
        return None;
    }
    if r + 1 >= world.tuning.regions.len() || !world.carry.done(r) {
        return None;
    }
    world.tuning.valley.onward.map(pt)
}

/// The player stands on the open trail on.
pub fn at_onward(world: &World) -> bool {
    onward(world).is_some_and(|at| world.player.pos.distance(at) <= yd(world.tuning.village.trail))
}

/// The regions the village can set out for, in order.
pub fn found(world: &World) -> Vec<usize> {
    (0..world.tuning.regions.len().max(1))
        .filter(|r| world.carry.found(*r))
        .collect()
}

/// Sets out for the next or the last region found, by `by`.
pub fn pick(world: &mut World, by: i32) {
    let list = found(world);
    let at = list
        .iter()
        .position(|r| *r == world.carry.region)
        .unwrap_or(0) as i32;
    let n = list.len() as i32;
    let r = list[(at + by).rem_euclid(n) as usize];
    world.carry.region = r;
    crate::intro::enter(&mut world.tuning, &world.carry);
    world.carry.seen |= crate::intro::SEEN_SET_OUT;
}

/// The open trail on, drawn like the trail home, with where it goes.
pub fn draw(world: &World, d: &mut DrawList) {
    let Some(at) = onward(world) else { return };
    // The trail itself is worn into the ground (src/terrain.rs).
    let next = world.tuning.region_name(world.carry.region + 1);
    let text = format!("to {next}");
    let w = text.len() as f32 * 8.0;
    let x = (at.x - w / 2.0).clamp(4.0, world.tuning.valley.bounds().right() - w - 4.0);
    d.text(vec2(x, at.y - 18.0), text, Color::hex(0xf0c850))
        .tag("onward", 1);
}
