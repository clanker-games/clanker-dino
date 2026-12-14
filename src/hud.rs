//! What the screen says over the hunt: health, stamina, spears, the horn,
//! each squad's leader and what it is doing, and the end of the hunt.

use engine::prelude::*;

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
    d.rect(
        Rect::new(0.0, 0.0, 640.0, height(world)),
        Color::hex(0x101810).with_alpha(150),
    )
    .tag("hud", 0);
    for i in 0..t.health {
        let color = if i < p.health {
            Color::hex(0xd4594a)
        } else {
            Color::hex(0x4a3a34)
        };
        d.circle(vec2(12.0 + i as f32 * 12.0, 10.0), 4.0, color)
            .tag("health", i);
    }
    let x = 20.0 + t.health as f32 * 12.0;
    d.rect(Rect::new(x, 7.0, 60.0, 6.0), Color::hex(0x3a3a30))
        .tag("stamina", 0);
    let k = (p.stamina / t.stamina.max(1.0)).clamp(0.0, 1.0);
    d.rect(Rect::new(x, 7.0, 60.0 * k, 6.0), Color::hex(0xc8b860))
        .tag("stamina", 1);
    d.text(vec2(x + 70.0, 6.0), format!("spears {}", p.spears), ink)
        .tag("spears", 0);
    let horn = if p.horn_wait == 0 {
        "horn ready (Shift)"
    } else {
        "horn ..."
    };
    d.text(
        vec2(x + 150.0, 6.0),
        horn,
        if p.horn_wait == 0 { ink } else { dim },
    )
    .tag("horn", 0);
    let nets = if p.nets > 0 {
        format!("nets {} (1: lay)", p.nets)
    } else {
        "nets 0".to_string()
    };
    d.text(
        vec2(x + 70.0, 18.0),
        nets,
        if p.nets > 0 { ink } else { dim },
    )
    .tag("nets", 0);
    if !world.pouch.is_empty() {
        d.text(
            vec2(x + 150.0, 18.0),
            format!("pouch: {}", world.pouch.text()),
            ink,
        )
        .tag("pouch", 0);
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
            let x = 390.0 + (n / 3) as f32 * 126.0;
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
        d.text(at, text, ink).tag("squad_status", squad.id);
    }
    let r = world.carry.region;
    let taught = crate::intro::draw_hunt(world, d);
    if let Some(region) = world.tuning.regions.get(r).filter(|_| !taught) {
        let line = if world.carry.done(r) {
            format!("{}: objective done", region.name)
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
    }
    let banner = match world.phase {
        Phase::Won => Some(format!(
            "THE {} IS DOWN",
            world.quarry().name().to_uppercase()
        )),
        Phase::Rout => Some("YOU ARE DOWN. THE SQUADS RUN.".to_string()),
        Phase::Over => Some(if world.quarry_down() {
            "HUNT WON. Enter to go home.".to_string()
        } else {
            "HUNT LOST. Enter to go home.".to_string()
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
