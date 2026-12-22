//! What the screen says over the hunt: health, stamina, spears, the horn,
//! each squad's leader and what it is doing, and the end of the hunt.

use engine::prelude::*;

use crate::intro::Tool;
use crate::squads::Doing;
use crate::{Phase, World};

/// The HUD's bar: three lines of squads. More than three squads go in two
/// shorter columns (M7).
pub fn height(_world: &World) -> f32 {
    4.0 + 3.0 * 10.0
}

pub fn draw(world: &World, d: &mut DrawList) {
    let ink = Color::hex(0xe8e0c8);
    let dim = Color::hex(0x8a8670);
    let p = &world.player;
    let t = &world.tuning.player;
    // Each readout is there once it is of use (src/intro.rs): health once
    // something bites, the breath once there is running, and so on. The bar
    // behind them comes with the first.
    let open = |tool| world.open(tool);
    if open(Tool::Run) {
        d.rect(
            Rect::new(0.0, 0.0, 640.0, height(world)),
            Color::hex(0x101810).with_alpha(150),
        )
        .tag("hud", 0);
    }
    let hearts = if open(Tool::Dodge) { t.health } else { 0 };
    for i in 0..hearts {
        let color = if i < p.health {
            Color::hex(0xd4594a)
        } else {
            Color::hex(0x4a3a34)
        };
        d.circle(vec2(12.0 + i as f32 * 12.0, 10.0), 4.0, color)
            .tag("health", i);
    }
    let x = if hearts > 0 { 20.0 } else { 6.0 } + hearts as f32 * 12.0;
    if open(Tool::Run) {
        d.rect(Rect::new(x, 7.0, 60.0, 6.0), Color::hex(0x3a3a30))
            .tag("stamina", 0);
        let k = (p.stamina / t.stamina.max(1.0)).clamp(0.0, 1.0);
        d.rect(Rect::new(x, 7.0, 60.0 * k, 6.0), Color::hex(0xc8b860))
            .tag("stamina", 1);
        d.text(vec2(x + 4.0, 17.0), "run", dim).tag("stamina", 2);
    }
    // The gear: what is left in hand, and the horn with its wait as a bar.
    let gear = x + 74.0;
    if open(Tool::Throw) {
        d.text(vec2(gear, 6.0), format!("Spears {}", p.spears), ink)
            .tag("spears", 0);
    }
    if open(Tool::Nets) {
        d.text(
            vec2(gear + 80.0, 6.0),
            format!("Nets {}", p.nets),
            if p.nets > 0 { ink } else { dim },
        )
        .tag("nets", 0);
    }
    let gap = crate::steps(world.tuning.player.horn_gap).max(1) as f32;
    let ready = 1.0 - (p.horn_wait as f32 / gap).clamp(0.0, 1.0);
    let (horn, color) = if p.horn_wait == 0 {
        ("Horn: Shift", ink)
    } else {
        ("Horn", dim)
    };
    if open(Tool::Horn) {
        d.text(vec2(gear, 18.0), horn, color).tag("horn", 0);
    }
    if p.horn_wait > 0 {
        d.rect(
            Rect::new(gear + 40.0, 20.0, 40.0, 4.0),
            Color::hex(0x3a3a30),
        )
        .tag("horn", 1);
        d.rect(
            Rect::new(gear + 40.0, 20.0, 40.0 * ready, 4.0),
            Color::hex(0xc8b860),
        )
        .tag("horn", 1);
    }
    if !world.pouch.is_empty() && open(Tool::Bench) {
        let mut text = format!("Pouch: {}", world.pouch.text());
        text.truncate(28);
        d.text(vec2(gear + 104.0, 18.0), text, ink).tag("pouch", 0);
    }
    let short = world.squads.len() > 3;
    for (n, squad) in world.squads.iter().enumerate() {
        let doing = match (squad.doing, short) {
            (Doing::Hold, false) => "holding",
            (Doing::Trap, false) => "to the trap",
            (Doing::Fight, false) => "fighting",
            (Doing::Flee, false) => "running home",
            (Doing::Hold, true) => "hold",
            (Doing::Trap, true) => "trap",
            (Doing::Fight, true) => "fight",
            (Doing::Flee, true) => "run",
            (Doing::Home, _) => "home",
        };
        let (text, at) = if short {
            let text = format!(
                "{} {}/{} {}",
                squad.leader,
                squad.alive(),
                squad.members.len(),
                doing
            );
            let x = 392.0 + (n / 3) as f32 * 124.0;
            (text, vec2(x, 4.0 + (n % 3) as f32 * 10.0))
        } else {
            let text = format!(
                "{}: {} of {} {}",
                squad.leader,
                squad.alive(),
                squad.members.len(),
                doing
            );
            (text, vec2(420.0, 4.0 + n as f32 * 10.0))
        };
        // Each squad's mark in its plan-screen color; what it does in a color
        // that says how it goes.
        d.circle(at + vec2(-6.0, 3.5), 2.5, crate::plan::squad_color(n))
            .tag("squad_status", squad.id);
        let color = match squad.doing {
            Doing::Flee => Color::hex(0xd4806a),
            Doing::Home => dim,
            Doing::Trap | Doing::Fight => Color::hex(0xf0c850),
            Doing::Hold => ink,
        };
        d.text(at, text, color).tag("squad_status", squad.id);
    }
    let r = world.carry.region;
    let taught = crate::intro::draw_hunt(world, d);
    if let Some(region) = world.tuning.regions.get(r).filter(|_| !taught) {
        let line = if world.opening().is_some() {
            let (name, goal) = world.hunt_goal();
            format!("{name}: {goal}")
        } else if world.carry.done(r) {
            if world.quarry() == region.quarry {
                format!("{}: objective done", region.name)
            } else {
                format!("{}: hunt a {}", region.name, world.quarry().name())
            }
        } else {
            format!("{}: {}", region.name, region.objective)
        };
        let w = line.len() as f32 * 8.0 + 8.0;
        d.round_rect(
            Rect::new(4.0, 343.0, w, 14.0),
            3.0,
            Color::hex(0x101810).with_alpha(150),
        )
        .tag("region", r as u32);
        d.text(vec2(8.0, 346.0), line, dim).tag("region", r as u32);
        if world.phase == Phase::Hunt && !world.paused {
            let keys = "{start}: pause, keys";
            let w = engine::buttons::shown_len(keys) as f32 * 8.0;
            d.round_rect(
                Rect::new(636.0 - w - 8.0, 343.0, w + 8.0, 14.0),
                3.0,
                Color::hex(0x101810).with_alpha(150),
            )
            .tag("pause_hint", 0);
            d.text(vec2(636.0 - w - 4.0, 346.0), keys, dim)
                .tag("pause_hint", 1);
        }
    }
    // An opening hunt's name shows over its lesson too; the lesson is at the
    // bottom.
    if (!taught || world.opening().is_some()) && crate::intro::cue(world).is_none() {
        arrival(world, d);
    }
    let banner = match world.phase {
        Phase::Won => Some(format!(
            "THE {} IS DOWN",
            world.quarry().name().to_uppercase()
        )),
        Phase::Rout => Some("YOU ARE DOWN. THE SQUADS RUN.".to_string()),
        Phase::Over if world.results.is_some() => {
            crate::results::draw(world, d);
            None
        }
        Phase::Over => Some(if world.quarry_down() {
            "HUNT WON. Enter: go home.".to_string()
        } else {
            "HUNT LOST. Enter: go home.".to_string()
        }),
        _ => None,
    };
    if let Some(text) = banner {
        let w = text.len() as f32 * 16.0;
        d.rect(
            Rect::new(320.0 - w / 2.0 - 8.0, 160.0, w + 16.0, 36.0),
            Color::hex(0x101810).with_alpha(190),
        )
        .tag("banner", 0);
        d.text_scaled(vec2(320.0 - w / 2.0, 170.0), text, 2, Color::hex(0xf0c850))
            .tag("banner", 1);
    }
}

/// Seconds the region's name stays up when a hunt starts, the last of them
/// fading.
pub const ARRIVAL: f32 = 3.5;

/// The region's name and what the hunt is for, large near the top for the
/// first seconds of a hunt, so the player knows where they are before the
/// small line at the bottom has to say it. A cue to dodge or run has the
/// spot instead.
pub fn arrival(world: &World, d: &mut DrawList) {
    if world.phase != Phase::Hunt || world.paused {
        return;
    }
    let shown = crate::steps(ARRIVAL);
    if world.phase_time >= shown {
        return;
    }
    let fade = crate::steps(1.0) as f32;
    let left = (shown - world.phase_time) as f32;
    let k = (left / fade).clamp(0.0, 1.0);
    let alpha = |a: f32| (a * k).round() as u8;
    let (name, goal) = world.hunt_goal();
    let (name, goal) = (name.to_uppercase(), capital(&goal));
    let wide = (name.len() as f32 * 16.0).max(goal.len() as f32 * 8.0) + 24.0;
    let r = Rect::new(320.0 - wide / 2.0, 58.0, wide, 40.0);
    d.round_rect(r, 4.0, Color::hex(0x101810).with_alpha(alpha(170.0)))
        .tag("arrival", 0);
    let nw = name.len() as f32 * 16.0;
    d.text_scaled(
        vec2(320.0 - nw / 2.0, 63.0),
        name,
        2,
        Color::hex(0xf0e6c8).with_alpha(alpha(255.0)),
    )
    .tag("arrival", 1);
    let gw = goal.len() as f32 * 8.0;
    d.text(
        vec2(320.0 - gw / 2.0, 84.0),
        goal,
        Color::hex(0xc8b860).with_alpha(alpha(255.0)),
    )
    .tag("arrival", 2);
}

/// `text` with its first letter a capital.
pub fn capital(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}
