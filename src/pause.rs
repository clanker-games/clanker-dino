//! The pause: {start} on a hunt stops it and shows the hunt's keys, what the
//! hunt is for and how to give it up; {start} again goes on. Nothing can be
//! ordered while it is paused: commanding mid-hunt is still the horn alone,
//! as the design's open question on a slow-motion pause stands. Beside the
//! keys, the valley small: where you are, your squads, the traps, the tar and
//! the trails, but no dinosaurs, so the map finds no quarry for you.

use engine::prelude::*;

use crate::plan::{HUNT_KEYS, squad_color};
use crate::{Phase, World, YARD, pt, rect_of};

/// The pause panel.
pub const PANEL: Rect = Rect::new(40.0, 66.0, 560.0, 210.0);
/// The map in it: the valley at this many pixels a yard, from this corner.
pub const MAP_SCALE: f32 = 0.75;
pub const MAP_AT: Vec2 = Vec2 { x: 404.0, y: 100.0 };

/// Where a place in the valley, in pixels, is on the pause's map.
pub fn on_map(p: Vec2) -> Vec2 {
    MAP_AT + p * (MAP_SCALE / YARD)
}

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
    draw_map(world, d);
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

/// The valley small, beside the keys.
fn draw_map(world: &World, d: &mut DrawList) {
    let v = &world.tuning.valley;
    let k = MAP_SCALE / YARD;
    let small = |r: Rect| Rect::new(MAP_AT.x + r.x * k, MAP_AT.y + r.y * k, r.w * k, r.h * k);
    let frame = small(v.bounds());
    d.rect(
        Rect::new(frame.x - 2.0, frame.y - 2.0, frame.w + 4.0, frame.h + 4.0),
        Color::hex(0x2a2418),
    )
    .tag("pause_map", 0);
    d.rect(frame, Color::hex(0x4a5a34)).tag("pause_map", 0);
    for floor in v.floors() {
        d.rect(small(floor), Color::hex(0x7a6448))
            .tag("pause_map", 1);
    }
    for r in &v.ravines {
        let half = crate::yd(r.floor) * 0.5;
        for w in r.line().windows(3).step_by(2) {
            let (a, b) = (w[0], w[2]);
            let quad: Vec<Vec2> = [
                a.0 + a.1 * half,
                b.0 + b.1 * half,
                b.0 - b.1 * half,
                a.0 - a.1 * half,
            ]
            .iter()
            .map(|p| on_map(*p))
            .collect();
            d.polygon(&quad, Color::hex(0x7a6448)).tag("pause_map", 1);
        }
    }
    for poly in &crate::terrain::shapes(v).rocks {
        let points: Vec<Vec2> = poly.iter().step_by(2).map(|p| on_map(*p)).collect();
        d.polygon(&points, Color::hex(0x8a8478)).tag("pause_map", 2);
    }
    for m in &v.mires {
        d.ellipse(
            on_map(pt([m[0], m[1]])),
            m[2] * MAP_SCALE,
            m[3] * MAP_SCALE,
            Color::hex(0x1a130e),
        )
        .tag("pause_map_tar", 0);
    }
    for (i, t) in world.tuning.traps.iter().enumerate() {
        d.rect_outline(small(rect_of(t.zone)), Color::hex(0xe0a040))
            .tag("pause_map_trap", i as u32);
    }
    let ink = Color::hex(0xe8e0c8);
    let home = on_map(v.home());
    d.text(home + vec2(3.0, -10.0), "home", ink)
        .tag("pause_map_home", 0);
    d.circle(home, 2.0, ink).tag("pause_map_home", 0);
    if let Some(on) = crate::regions::onward(world) {
        let at = on_map(on);
        d.circle(at, 2.0, Color::hex(0xf0c850))
            .tag("pause_map_on", 0);
        d.text(at + vec2(-18.0, 4.0), "on", Color::hex(0xf0c850))
            .tag("pause_map_on", 0);
    }
    for (n, squad) in world.squads.iter().enumerate() {
        for m in squad.on_field() {
            d.circle(on_map(m.pos), 1.8, squad_color(n))
                .tag("pause_map_squad", n as u32);
        }
    }
    let me = on_map(world.player.pos);
    d.circle(me, 3.0, Color::hex(0x101810))
        .tag("pause_map_you", 0);
    d.circle(me, 2.2, Color::hex(0xffffff))
        .tag("pause_map_you", 0);
    let dim = Color::hex(0xc8b890);
    d.text(vec2(frame.x, frame.y - 14.0), "You are the white dot", dim)
        .tag("pause_map", 3);
    let key = if v.mires.is_empty() {
        "Orange boxes: traps"
    } else {
        "Box: trap. Black: tar"
    };
    d.text(vec2(frame.x, frame.y + frame.h + 6.0), key, dim)
        .tag("pause_map", 3);
}
