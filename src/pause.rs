//! The pause: {start} on a hunt stops it and shows the hunt's keys, what the
//! hunt is for and how to give it up; {start} again goes on. Nothing can be
//! ordered while it is paused: commanding mid-hunt is still the horn alone,
//! as the design's open question on a slow-motion pause stands.

use engine::prelude::*;

use crate::plan::HUNT_KEYS;
use crate::{Phase, World};

/// The pause panel.
pub const PANEL: Rect = Rect::new(140.0, 66.0, 360.0, 196.0);

/// Whether `{start}` this step pauses or goes on; true when it did either.
pub fn toggle(world: &mut World, start: bool) -> bool {
    if !start || world.phase != Phase::Hunt {
        return false;
    }
    world.paused = !world.paused;
    true
}

/// The lines under the title: the hunt, its keys, and the way out.
pub fn lines(world: &World) -> Vec<String> {
    let r = world.carry.region;
    let mut out = Vec::new();
    if let Some(region) = world.tuning.regions.get(r) {
        let what = if world.carry.done(r) {
            format!("hunt a {}", world.quarry().name())
        } else {
            region.objective.clone()
        };
        out.push(format!("{}: {what}", region.name));
    }
    if !world.tuning.valley.mires.is_empty() {
        out.push("Tar slows anyone in it, dinosaurs too".to_string());
    }
    out.push(String::new());
    out.extend(HUNT_KEYS.iter().map(|k| (*k).to_string()));
    out.push(String::new());
    out.push("Walk back down the trail home to give up".to_string());
    out
}

pub fn draw(world: &World, d: &mut DrawList) {
    if !world.paused {
        return;
    }
    d.rect(
        Rect::new(0.0, 0.0, 640.0, 360.0),
        Color::hex(0x000000).with_alpha(90),
    )
    .tag("pause", 0);
    d.round_rect(PANEL, 4.0, Color::hex(0x101810).with_alpha(230))
        .tag("pause", 1);
    let gold = Color::hex(0xf0c850);
    let title = "PAUSED";
    let w = title.len() as f32 * 16.0;
    d.text_scaled(
        vec2(PANEL.x + (PANEL.w - w) / 2.0, PANEL.y + 10.0),
        title,
        2,
        gold,
    )
    .tag("pause", 2);
    let ink = Color::hex(0xe8e0c8);
    let dim = Color::hex(0xc8b890);
    let mut y = PANEL.y + 36.0;
    for (k, line) in lines(world).into_iter().enumerate() {
        d.text(
            vec2(PANEL.x + 14.0, y),
            line,
            if k == 0 { ink } else { dim },
        )
        .tag("pause", 3);
        y += 11.0;
    }
    let keys = "{start}: back to the hunt";
    d.text(
        vec2(
            PANEL.x + PANEL.w - 14.0 - engine::buttons::shown_len(keys) as f32 * 8.0,
            PANEL.y + PANEL.h - 16.0,
        ),
        keys,
        gold,
    )
    .tag("pause", 4);
}
