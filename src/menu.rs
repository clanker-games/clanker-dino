//! The menu Esc opens (the engine's A201), as the owner picked it on
//! 2026-12-31: a cave's wall with the hunt painted on it. The rows are written
//! in worn paint, a hand blown round with red marks the one chosen, and the
//! spears, the hunt and its hunters stand under them.
//!
//! The game's own pause on `{start}` (src/pause.rs) is another thing, and has
//! the keys and the map.

use engine::prelude::*;

use crate::intro::Tool;
use crate::scenery::{hash, unit};
use crate::{Phase, World, village};

// The palette's colors the wall is painted with (assets/palette.txt).
const OUTLINE: Color = Color::hex(0x1b1a1f);
const EARTH_0: Color = Color::hex(0x2e2119);
const EARTH_1: Color = Color::hex(0x4a3426);
const WALL: Color = Color::hex(0x6b4c34);
const EARTH_3: Color = Color::hex(0x8f6a45);
const CLAY_0: Color = Color::hex(0x5b2f24);
const CLAY_1: Color = Color::hex(0x8b4b33);
const CLAY_2: Color = Color::hex(0xb66d47);
const EMBER: Color = Color::hex(0xd8612a);
const FLAME: Color = Color::hex(0xf2b237);
const BONE: Color = Color::hex(0xe9ddc0);

/// The wall's colors, for the title screen and the controls, and where the
/// rows are.
pub const LOOK: MenuLook = MenuLook {
    font: MenuFont::Pixel,
    back: 0x6b4c34,
    row: 0x4a3426,
    chosen: 0x5b2f24,
    edge: 0xd8b783,
    ink: 0xe9ddc0,
    dim: 0xd8b783,
    warn: 0xf2b237,
    rows: Some(MenuRows {
        at: (48.0, 108.0),
        wide: 330.0,
        pitch: 50.0,
        gap: 0.0,
        foot: 272.0,
    }),
};

/// Where a row's words start, right of the hand, and where they and the title
/// end at the latest.
const WORDS: f32 = 116.0;
const TITLE: Vec2 = Vec2 { x: 60.0, y: 44.0 };
const TITLE_END: f32 = 600.0;
/// The foot of the wall: the spears, and what the hunt is, side by side.
pub const FOOT: Rect = Rect::new(60.0, 280.0, 548.0, 52.0);
const HUNT: f32 = 320.0;

/// The wall's edge, a rock's.
const EDGE: [(f32, f32); 20] = [
    (0.0, 26.0),
    (44.0, 14.0),
    (120.0, 22.0),
    (210.0, 8.0),
    (330.0, 16.0),
    (450.0, 6.0),
    (560.0, 20.0),
    (612.0, 40.0),
    (630.0, 110.0),
    (618.0, 200.0),
    (632.0, 280.0),
    (604.0, 336.0),
    (500.0, 350.0),
    (380.0, 342.0),
    (250.0, 354.0),
    (110.0, 344.0),
    (30.0, 350.0),
    (12.0, 290.0),
    (22.0, 190.0),
    (8.0, 100.0),
];
/// The cracks in it.
const CRACKS: [[(f32, f32); 10]; 4] = [
    [
        (470.0, 20.0),
        (462.0, 26.0),
        (455.0, 36.0),
        (451.0, 45.0),
        (450.0, 49.0),
        (456.0, 56.0),
        (462.0, 63.0),
        (463.0, 75.0),
        (472.0, 80.0),
        (480.0, 87.0),
    ],
    [
        (48.0, 330.0),
        (40.0, 325.0),
        (42.0, 313.0),
        (43.0, 302.0),
        (47.0, 295.0),
        (55.0, 288.0),
        (53.0, 280.0),
        (44.0, 273.0),
        (45.0, 266.0),
        (40.0, 256.0),
    ],
    [
        (560.0, 230.0),
        (569.0, 224.0),
        (570.0, 212.0),
        (569.0, 199.0),
        (570.0, 188.0),
        (573.0, 179.0),
        (574.0, 172.0),
        (579.0, 166.0),
        (580.0, 158.0),
        (581.0, 152.0),
    ],
    [
        (338.0, 18.0),
        (339.0, 24.0),
        (336.0, 33.0),
        (334.0, 41.0),
        (340.0, 47.0),
        (340.0, 52.0),
        (346.0, 57.0),
        (338.0, 62.0),
        (346.0, 65.0),
        (344.0, 77.0),
    ],
];

/// The painted hornface, on a sheet of its own that [`on_beast`] puts on the
/// wall.
const BEAST: [(f32, f32); 33] = [
    (38.0, 64.0),
    (30.0, 52.0),
    (44.0, 50.0),
    (52.0, 40.0),
    (48.0, 24.0),
    (62.0, 34.0),
    (66.0, 18.0),
    (74.0, 34.0),
    (88.0, 22.0),
    (100.0, 30.0),
    (104.0, 44.0),
    (124.0, 34.0),
    (150.0, 32.0),
    (172.0, 42.0),
    (188.0, 60.0),
    (214.0, 76.0),
    (190.0, 76.0),
    (182.0, 86.0),
    (184.0, 112.0),
    (168.0, 112.0),
    (166.0, 92.0),
    (152.0, 90.0),
    (150.0, 112.0),
    (134.0, 112.0),
    (132.0, 90.0),
    (116.0, 88.0),
    (118.0, 112.0),
    (102.0, 112.0),
    (100.0, 86.0),
    (86.0, 78.0),
    (70.0, 84.0),
    (52.0, 80.0),
    (40.0, 74.0),
];
/// Those round it: each one's head, and which way its spear points. The first
/// two are beside the rows, and leave when a row is long.
const HUNTERS: [(f32, f32, f32); 5] = [
    (358.0, 94.0, 1.0),
    (348.0, 162.0, 1.0),
    (422.0, 234.0, 1.0),
    (512.0, 240.0, -1.0),
    (598.0, 96.0, -1.0),
];
/// How far right a row goes before the first two leave.
const BESIDE: f32 = 332.0;

/// The most spears painted; the number says the rest.
const PAINTED: u32 = 12;

/// The hunter's spears, or None before there is throwing, when the bar over
/// the hunt says nothing of them either. At home, those the next hunt takes.
pub fn spears(world: &World) -> Option<u32> {
    world.open(Tool::Throw).then(|| match world.phase {
        Phase::Village | Phase::Plan => village::taken(&world.carry, &world.tuning).0,
        _ => world.player.spears,
    })
}

/// The hunters on their feet, the player with them, and how many there are:
/// None before the first squad.
pub fn hunters(world: &World) -> Option<(u32, u32)> {
    if !world.open(Tool::Squad) {
        return None;
    }
    let (standing, all) = match world.phase {
        Phase::Village | Phase::Plan => {
            let crews = world.carry.crews.iter().take(world.plan.fielded);
            crews
                .enumerate()
                .fold((0, 0), |(standing, all), (n, crew)| {
                    let most = village::size(&world.carry, &world.tuning, n);
                    (standing + crew.members, all + most)
                })
        }
        _ => world.squads.iter().fold((0, 0), |(standing, all), squad| {
            (standing + squad.alive(), all + squad.members.len() as u32)
        }),
    };
    Some((standing + u32::from(world.player.health > 0), all + 1))
}

/// What is written of the hunt, no line longer than `room` letters.
pub fn hunt(world: &World, room: usize) -> Vec<String> {
    let (name, goal) = world.hunt_goal();
    let mut lines = vec![String::new()];
    for word in format!("{name}: {goal}").split(' ') {
        let line = lines.last_mut().expect("there is always a line");
        if line.is_empty() {
            line.push_str(word);
        } else if line.len() + 1 + word.len() <= room {
            line.push(' ');
            line.push_str(word);
        } else {
            lines.push(word.to_string());
        }
    }
    if let Some((standing, all)) = hunters(world) {
        lines.push(format!("{standing} of {all} hunters standing"));
    }
    lines
}

/// The points on the wall of `points` on the beast's sheet.
fn on_beast(points: &[(f32, f32)]) -> Vec<Vec2> {
    points
        .iter()
        .map(|&(x, y)| vec2(378.0 + x * 0.98, 106.0 + y * 1.02))
        .collect()
}

/// Words in paint `scale` pixels thick, with some of it worn off the larger.
fn paint(d: &mut DrawList, at: Vec2, words: &str, scale: u32, color: Color) {
    let at = vec2(at.x.floor(), at.y.floor());
    d.text_scaled(at, words, scale, color);
    if scale < 2 {
        return;
    }
    let worn = if scale == 2 { 4 } else { 8 };
    let (wide, high) = (words.len() as i32 * 8 * scale as i32, 8 * scale as i32);
    for y in 0..high {
        for x in 0..wide {
            // By its place on the wall, so a word is worn alike each frame.
            let chip = hash(at.x as i32 + x, at.y as i32 + y, 31) % 100;
            if chip < worn * 2 {
                let gone = if chip < worn { 255 } else { 90 };
                let pixel = Rect::new(at.x + x as f32, at.y + y as f32, 1.0, 1.0);
                d.rect(pixel, WALL.with_alpha(gone));
            }
        }
    }
}

/// The largest of `sizes` whose letters keep `words` of them within `room`.
fn size(sizes: &[u32], words: usize, room: f32) -> u32 {
    let fits = |scale: &&u32| words as f32 * 8.0 * **scale as f32 <= room;
    sizes.iter().find(fits).copied().unwrap_or(1)
}

fn wall(d: &mut DrawList) {
    let (wide, high) = <World as Game>::CANVAS_SIZE;
    d.rect(Rect::new(0.0, 0.0, wide as f32, high as f32), OUTLINE);
    let edge = EDGE.map(|(x, y)| vec2(x, y));
    d.polygon(&edge, EARTH_1);
    let middle = vec2(320.0, 182.0);
    let face = edge.map(|p| middle + vec2((p.x - middle.x) * 0.975, (p.y - middle.y) * 0.965));
    d.polygon(&face, WALL);
    // The rock's facets, lighter and darker.
    for k in 0..46 {
        let h = hash(k, 0, 4);
        let at = vec2(56.0 + unit(h, 0) * 520.0, 48.0 + unit(h, 1) * 266.0);
        let r = 16.0 + unit(h, 2) * 36.0;
        let facet: Vec<Vec2> = (0..6)
            .map(|i| {
                let out = Vec2::from_angle(i as f32 * 1.1) * r;
                let far = 0.6 + unit(h, 3 + i) * 0.7;
                at + vec2(out.x * far, out.y * far * 0.5)
            })
            .collect();
        let color = if k % 2 == 0 { EARTH_1 } else { EARTH_3 };
        d.polygon(&facet, color.with_alpha(36));
    }
    for crack in CRACKS {
        for pair in crack.windows(2) {
            let [a, b] = [pair[0], pair[1]].map(|(x, y)| vec2(x, y));
            d.line(a, b, EARTH_0);
        }
    }
}

/// The hunt: a hornface, and those round it with their spears up.
fn painting(d: &mut DrawList, beside: bool) {
    let body = on_beast(&BEAST);
    let under: Vec<Vec2> = body.iter().map(|p| *p + vec2(3.0, 3.0)).collect();
    d.polygon(&under, CLAY_0);
    d.polygon(&body, CLAY_2).tag("painted_beast", 0);
    for k in 0..260 {
        let h = hash(k, 1, 4);
        let at = vec2(380.0 + unit(h, 0) * 220.0, 100.0 + unit(h, 1) * 130.0);
        d.rect(Rect::new(at.x.floor(), at.y.floor(), 1.0, 1.0), WALL);
    }
    let mut mark = |from: (f32, f32), to: (f32, f32), width: f32, color: Color| {
        d.stroke(&on_beast(&[from, to]), width, color);
    };
    mark((52.0, 40.0), (48.0, 24.0), 4.0, BONE);
    mark((64.0, 36.0), (66.0, 16.0), 4.0, BONE);
    mark((30.0, 52.0), (40.0, 55.0), 3.0, BONE);
    for k in 0..5 {
        let x = 112.0 + k as f32 * 14.0;
        let top = 44.0 + (k - 2_i32).abs() as f32 * 2.0;
        mark((x, top), (x - 2.0, 74.0), 3.0, CLAY_1);
    }
    d.circle(on_beast(&[(60.0, 56.0)])[0], 3.0, EARTH_0);

    for (n, (x, y, way)) in HUNTERS.into_iter().enumerate() {
        if n < 2 && !beside {
            continue;
        }
        d.circle(vec2(x, y), 4.0, EARTH_0)
            .tag("painted_hunter", n as u32);
        d.rect(Rect::new(x - 2.0, y + 4.0, 5.0, 14.0), EARTH_0);
        let mut limb = |from: (f32, f32), to: (f32, f32), width: f32| {
            let place = |(dx, dy)| vec2(x + dx, y + dy);
            d.stroke(&[place(from), place(to)], width, EARTH_0);
        };
        limb((-1.0, 17.0), (-6.0, 28.0), 3.0);
        limb((1.0, 17.0), (6.0, 28.0), 3.0);
        limb((-4.0 * way, 10.0), (9.0 * way, 6.0), 2.0);
        limb((-8.0 * way, 10.0), (26.0 * way, 2.0), 1.0);
    }
}

/// A hand held to the wall and red blown round it, `size` of its full height.
fn hand(d: &mut DrawList, at: Vec2, size: f32) {
    let place = |x: f32, y: f32| at + vec2(x, y) * size;
    d.ellipse(at, 25.0 * size, 27.0 * size, CLAY_1)
        .tag("hand", 0);
    for k in 0..700 {
        let h = hash(k, 2, 4);
        let out = Vec2::from_angle(unit(h, 0) * std::f32::consts::TAU);
        // More of them near the rim than in the middle.
        let far = (1.0 - unit(h, 1) * unit(h, 2)) * 31.0;
        let p = place(out.x * far * 0.9, 1.0 + out.y * far);
        let color = if unit(h, 3) > 0.3 { CLAY_1 } else { EMBER };
        d.rect(Rect::new(p.x.floor(), p.y.floor(), 1.0, 1.0), color);
    }
    let mut part = |x: f32, y: f32, w: f32, h: f32| {
        let (from, to) = (place(x, y), place(x + w, y + h));
        let (left, top) = (from.x.round(), from.y.round());
        let wide = (to.x.round() - left).max(1.0);
        d.rect(Rect::new(left, top, wide, to.y.round() - top), WALL);
    };
    part(-8.0, -4.0, 17.0, 10.0);
    for (x, y, h) in [
        (-9.0, -14.0, 14.0),
        (-4.0, -18.0, 18.0),
        (2.0, -17.0, 17.0),
        (7.0, -13.0, 14.0),
    ] {
        part(x, y, 4.0, h);
    }
    d.ellipse(place(0.5, 6.0), 9.0 * size, 9.0 * size, WALL);
    d.stroke(&[place(-10.0, 8.0), place(-17.0, 0.0)], 4.0 * size, WALL);
}

pub fn draw(world: &World, menu: &MenuView, d: &mut DrawList) {
    wall(d);

    // One size for the words of every row, and a smaller one for what a row
    // is set to.
    let value = |row: &MenuRow| row.value.as_ref().map(|value| format!("<{value}>"));
    let letters = |row: &MenuRow| row.words.len() as f32 * 8.0;
    let set = |row: &MenuRow| value(row).map_or(0.0, |value| value.len() as f32 * 8.0);
    let fits = |scale: u32| {
        let beside = scale.saturating_sub(1).max(1) as f32;
        menu.rows.iter().all(|row| {
            let [x, _, w, h] = row.at;
            let gap = if row.value.is_some() { 12.0 } else { 0.0 };
            let wide = letters(row) * scale as f32 + gap + set(row) * beside;
            WORDS + wide <= x + w && 8.0 * scale as f32 + 4.0 <= h
        })
    };
    let scale = [3, 2].into_iter().find(|scale| fits(*scale)).unwrap_or(1);
    let long = menu
        .rows
        .iter()
        .any(|row| row.value.is_some() || WORDS + letters(row) * scale as f32 > BESIDE);
    painting(d, !long);

    let title = menu.title.to_uppercase();
    let large = size(&[4, 3, 2], title.len(), TITLE_END - TITLE.x);
    let drop = (32.0 - 8.0 * large as f32) / 2.0;
    paint(d, TITLE + vec2(0.0, drop), &title, large, BONE);

    for row in &menu.rows {
        let [x, y, w, h] = row.at;
        let middle = y + (h / 2.0).floor();
        let color = if row.chosen { FLAME } else { BONE };
        if row.chosen {
            hand(d, vec2(78.0, middle), (h / 48.0).clamp(0.55, 1.0));
        }
        let top = middle - 4.0 * scale as f32;
        paint(d, vec2(WORDS, top), &row.words, scale, color);
        if let Some(value) = value(row) {
            let beside = scale.saturating_sub(1).max(1);
            let left = x + w - set(row) * beside as f32;
            let top = middle - 4.0 * beside as f32;
            paint(d, vec2(left, top), &value, beside, color);
        }
    }

    if let Some((note, warns)) = &menu.note {
        let color = if *warns { FLAME } else { BONE };
        let scale = size(&[2], note.len(), FOOT.w);
        let top = FOOT.y + (FOOT.h - 8.0 * scale as f32) / 2.0;
        paint(d, vec2(FOOT.x + 6.0, top), note, scale, color);
        return;
    }
    let mut left = FOOT.x + 6.0;
    if let Some(count) = spears(world) {
        let painted = count.min(PAINTED);
        let apart = (100.0 / painted.max(1) as f32).min(15.0);
        for k in 0..painted {
            let x = (left + k as f32 * apart).floor();
            d.stroke(&[vec2(x, 290.0), vec2(x + 3.0, 318.0)], 2.0, FLAME)
                .tag("painted_spear", k);
            let head = [vec2(x - 4.0, 292.0), vec2(x, 281.0), vec2(x + 5.0, 291.0)];
            d.polygon(&head, FLAME);
        }
        let words = if count == 1 {
            "1 spear".to_string()
        } else {
            format!("{count} spears")
        };
        let after = if painted == 0 {
            0.0
        } else {
            painted as f32 * apart + 10.0
        };
        paint(d, vec2(left + after, 296.0), &words, 2, BONE);
        left = HUNT;
    }
    let lines = hunt(world, ((FOOT.right() - left) / 8.0) as usize);
    let top = FOOT.center().y - lines.len() as f32 * 6.0 + 1.0;
    for (n, line) in lines.iter().enumerate() {
        d.text(
            vec2(left, (top + n as f32 * 12.0).floor()),
            line.as_str(),
            BONE,
        );
    }
}
