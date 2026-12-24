//! Renderer for the original puzzle game "Jakobs Garten": soil, roots, Jakob and his beetles.

use macroquad::prelude::*;

use super::actors::draw_effects;
use super::overlays::{prompt_label, KeyPrompt};
use crate::assets::sheets::{Pose, Sheet};
use crate::assets::AssetManager;
use crate::game::constants::VIRTUAL_HEIGHT;
use crate::game::garden::room::{Tile, ROOM_COUNT, ROOM_ROWS, TILE};
use crate::game::garden::{
    dewdrops_in_room, room_title, BeetleMood, GardenState, Worm, REGROW_TIME,
};
use crate::game::level::StageId;
use crate::game::math::{Rect as GameRect, Vec2 as GameVec2};
use crate::game::player::Facing;
use crate::game::{GameScreen, GameState};

const OUTLINE: Color = Color::new(0.13, 0.07, 0.06, 1.0);
const SCARF: Color = Color::new(0.45, 0.66, 0.24, 1.0);
const LEAF: Color = Color::new(0.52, 0.78, 0.30, 1.0);

/// Frames of `Sheet::GardenMobs` after the beetle.
const MUSHROOM_FRAME: u32 = 11;
const DEWDROP_FRAME: u32 = 13;

/// Frames of `Sheet::GardenParts`; everything there stands on `PART_FOOT` or hangs on its middle.
const PEBBLE_FRAME: u32 = 0;
const THORN_FRAME: u32 = 2;
const EXIT_FRAME: u32 = 5;
const JUNK_FRAME: u32 = 6;
const FLOWER_FRAME: u32 = 12;
const PART_FOOT: Vec2 = vec2(24.0, 44.0);
const PART_MIDDLE: Vec2 = vec2(24.0, 24.0);

/// Stable pseudo-random value in `0.0..1.0` for tile decoration.
fn tile_noise(col: i32, row: i32) -> f32 {
    let mut h = (col as u32).wrapping_mul(374_761_393) ^ (row as u32).wrapping_mul(668_265_263);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) & 0xFFFF) as f32 / 65535.0
}

pub(super) fn draw_garden(
    state: &GameState,
    assets: &AssetManager,
    view_w: f32,
    viewport: (i32, i32, i32, i32),
) {
    let garden = &state.garden;
    let mut origin = garden.camera.render_origin();
    // The map is slightly lower than the view; the soil below it fills the rest.
    origin.x = origin.x.round();
    origin.y = origin.y.round();
    set_camera(&Camera2D {
        zoom: vec2(2.0 / view_w, 2.0 / VIRTUAL_HEIGHT),
        target: vec2(origin.x + view_w * 0.5, origin.y + VIRTUAL_HEIGHT * 0.5),
        viewport: Some(viewport),
        ..Default::default()
    });

    draw_backdrop(assets, origin, view_w);
    draw_exit(garden, assets);
    draw_gates(garden, assets);
    draw_soil(garden, assets, origin.x, view_w);
    draw_pebbles(garden, assets);
    draw_mushrooms(garden, assets);
    draw_bouncers(garden, assets);
    draw_blowers(garden, assets);
    draw_dewdrops(garden, assets);
    draw_hints(state, assets);
    if garden.worm.aiming {
        draw_throw_preview(garden);
    }
    draw_beetles(garden, assets);
    draw_tail(garden, assets);
    if garden.dead_timer <= 0.0 && garden.clear_timer <= 0.0 {
        draw_worm(&garden.worm, assets);
    }
    draw_water(garden, assets, origin.x, view_w);
    draw_mole(garden, assets);
    draw_effects(&garden.effects, assets);
    if state.display.debug_overlay {
        draw_debug_boxes(garden);
    }
}

fn draw_backdrop(assets: &AssetManager, origin: GameVec2, view_w: f32) {
    const WIDTH: f32 = 640.0;
    let mut x = origin.x - (origin.x * 0.4).rem_euclid(WIDTH);
    while x < origin.x + view_w {
        let at = vec2(x, origin.y);
        assets
            .sheets
            .draw(Sheet::GardenCave, 0, at, Vec2::ZERO, Pose::default());
        x += WIDTH;
    }
}

fn draw_soil(garden: &GardenState, assets: &AssetManager, left: f32, view_w: f32) {
    let room = &garden.room;
    let first = (left / TILE).floor() as i32 - 1;
    let last = ((left + view_w) / TILE).ceil() as i32 + 1;
    for row in 0..ROOM_ROWS as i32 + 1 {
        for col in first..=last {
            let (x, y) = (col as f32 * TILE, row as f32 * TILE);
            let n = tile_noise(col, row);
            match room.tile(col, row) {
                Tile::Air => {}
                Tile::Soil => draw_soil_tile(garden, assets, col, row, x, y),
                Tile::Loose => {
                    let area = Rect::new(x, y, TILE, TILE);
                    let sheet = Sheet::GardenLoose;
                    assets.sheets.fill_from(sheet, 0, area, 0.0, WHITE);
                }
                Tile::Crust => {
                    let area = Rect::new(x, y, TILE, TILE);
                    let sheet = Sheet::GardenCrust;
                    assets.sheets.fill_from(sheet, 0, area, 0.0, WHITE);
                }
                Tile::Water => {}
                Tile::Thorns => draw_thorn_tile(assets, x, y, n, garden.time),
            }
        }
    }
    draw_junk(garden, assets, first, last);
    draw_rims(garden, assets, first, last);
    // Grass last: its lumps hang over the neighbouring tiles.
    for row in 1..ROOM_ROWS as i32 + 1 {
        for col in first..=last {
            if room.tile(col, row) == Tile::Soil && room.tile(col, row - 1) == Tile::Air {
                let top = row as f32 * TILE - GRASS_RISE;
                let area = Rect::new(col as f32 * TILE, top, TILE, 28.0);
                assets.sheets.fill(Sheet::GardenGrass, 0, area, WHITE);
            }
        }
    }
}

/// How far the grass stands above the walkable line.
const GRASS_RISE: f32 = 5.0;

fn draw_soil_tile(garden: &GardenState, assets: &AssetManager, col: i32, row: i32, x: f32, y: f32) {
    let area = Rect::new(x, y, TILE, TILE);
    // Soil next to open space catches light, everything deeper sinks into shadow.
    let open = |reach: i32| {
        (-reach..=reach)
            .any(|dy| (-reach..=reach).any(|dx| garden.room.tile(col + dx, row + dy) == Tile::Air))
    };
    let v = if open(1) {
        1.0
    } else if open(2) {
        0.82
    } else if open(3) {
        0.66
    } else {
        0.52
    };
    let tint = Color::new(v, v, v, 1.0);
    let sheet = Sheet::GardenSoil;
    assets.sheets.fill_from(sheet, 0, area, 0.0, tint);
}

/// Crumbling edges hang over the straight walls and ceilings of the tunnels.
fn draw_rims(garden: &GardenState, assets: &AssetManager, first: i32, last: i32) {
    let room = &garden.room;
    for row in 0..ROOM_ROWS as i32 + 1 {
        for col in first..=last {
            if room.tile(col, row) != Tile::Soil {
                continue;
            }
            let (x, y) = (col as f32 * TILE, row as f32 * TILE);
            if room.tile(col, row + 1) == Tile::Air {
                let area = Rect::new(x, y + TILE - 5.0, TILE, 9.0);
                assets.sheets.fill(Sheet::GardenCeiling, 0, area, WHITE);
            }
            for (dx, edge) in [(-1, x), (1, x + TILE)] {
                if room.tile(col + dx, row) == Tile::Air {
                    let pose = Pose {
                        flip: dx > 0,
                        ..Default::default()
                    };
                    let (at, piece) = (vec2(edge, y), row.rem_euclid(8) as u32);
                    assets
                        .sheets
                        .draw(Sheet::GardenWall, piece, at, vec2(4.0, 0.0), pose);
                }
            }
        }
    }
}

/// Lost things that lie in the soil, wherever nothing open is near.
fn draw_junk(garden: &GardenState, assets: &AssetManager, first: i32, last: i32) {
    let room = &garden.room;
    let buried = |col: i32, row: i32| {
        (-1..=1).all(|dy| (-1..=1).all(|dx| room.tile(col + dx, row + dy) == Tile::Soil))
    };
    // One place in every patch of 7x4 tiles, so that finds never overlap.
    for patch_row in 0..=ROOM_ROWS as i32 / 4 {
        for patch in first.div_euclid(7) - 1..=last.div_euclid(7) {
            let n = tile_noise(patch, patch_row + 90 + garden.room_index as i32 * 7);
            let col = patch * 7 + 1 + (n * 5.0) as i32;
            let row = patch_row * 4 + 1 + (n * 41.0) as i32 % 3;
            if !buried(col, row) {
                continue;
            }
            let pose = Pose {
                rotation: (n * 97.0).sin() * 0.9,
                tint: Color::from_rgba(118, 100, 100, 255),
                ..Default::default()
            };
            let at = vec2(col as f32 + 0.5, row as f32 + 0.5) * TILE;
            let find = JUNK_FRAME + (n * 977.0) as u32 % 6;
            assets
                .sheets
                .draw(Sheet::GardenParts, find, at, PART_MIDDLE, pose);
        }
    }
}

fn draw_thorn_tile(assets: &AssetManager, x: f32, y: f32, n: f32, time: f32) {
    let pit = Rect::new(x, y + 5.0, TILE, TILE - 5.0);
    let shade = Color::from_rgba(96, 80, 96, 255);
    assets
        .sheets
        .fill_from(Sheet::GardenSoil, 0, pit, 0.0, shade);
    let pose = Pose {
        flip: n > 0.5,
        rotation: (time * 1.4 + x * 0.05).sin() * 0.05,
        ..Default::default()
    };
    let frame = THORN_FRAME + (n * 30.0) as u32 % 3;
    let at = vec2(x + TILE * 0.5, y + TILE);
    assets
        .sheets
        .draw(Sheet::GardenParts, frame, at, PART_FOOT, pose);
}

/// Pebbles and gates of one channel share a gem, round amber or a blue crystal, so that pairs are
/// recognizable by shape as well as by color.
fn draw_pebbles(garden: &GardenState, assets: &AssetManager) {
    for plate in &garden.room.plates {
        let r = plate.rect;
        let sink = if plate.pressed { 3.5 } else { 0.0 };
        let glow = if plate.pressed {
            Color::from_rgba(150, 140, 150, 255)
        } else {
            WHITE
        };
        for i in 0..(r.w / TILE).round() as i32 {
            let pose = Pose {
                flip: i % 2 == 1,
                tint: glow,
                ..Default::default()
            };
            let at = vec2(r.x + (i as f32 + 0.5) * TILE, r.bottom() + 1.0 + sink);
            let frame = PEBBLE_FRAME + plate.channel as u32;
            assets
                .sheets
                .draw(Sheet::GardenParts, frame, at, PART_FOOT, pose);
        }
    }
}

/// Braided roots that pull up into the ceiling.
fn draw_gates(garden: &GardenState, assets: &AssetManager) {
    const BRAID: f32 = 64.0;
    for gate in &garden.room.gates {
        let r = gate.rect;
        let area = Rect::new(r.x, r.y, r.w, r.h * (1.0 - gate.openness * 0.92));
        let top = area.bottom() - BRAID;
        let frame = gate.channel as u32;
        assets
            .sheets
            .fill_from(Sheet::GardenGate, frame, area, top, WHITE);
    }
}

fn draw_exit(garden: &GardenState, assets: &AssetManager) {
    let c = garden.room.exit.center();
    let pulse = (garden.time * 2.2).sin() * 1.5;
    let glow = Color::from_rgba(255, 226, 140, 26);
    for r in [42.0, 34.0, 27.0] {
        draw_circle(c.x, c.y, r + pulse, glow);
    }
    let at = vec2(c.x, c.y - 1.0);
    assets.sheets.draw(
        Sheet::GardenParts,
        EXIT_FRAME,
        at,
        PART_MIDDLE,
        Pose::default(),
    );
}

fn draw_mushrooms(garden: &GardenState, assets: &AssetManager) {
    for m in &garden.room.mushrooms {
        let feet = vec2(m.feet.x, m.feet.y);
        if m.lit {
            for r in [30.0, 20.0] {
                draw_circle(
                    feet.x,
                    feet.y - 18.0,
                    r,
                    Color::from_rgba(255, 215, 110, 34),
                );
            }
        }
        let frame = MUSHROOM_FRAME + m.lit as u32;
        let anchor = vec2(22.0, 34.0);
        assets
            .sheets
            .draw(Sheet::GardenMobs, frame, feet, anchor, Pose::default());
    }
}

fn draw_bouncers(garden: &GardenState, assets: &AssetManager) {
    for b in &garden.room.bouncers {
        let pressed = b.squash > 0.35;
        // After the landing it springs up a little too far.
        let stretch = 1.0 + 0.25 * (b.squash * std::f32::consts::TAU).sin();
        let pose = Pose {
            scale: (0.82, if pressed { 0.82 } else { 0.82 * stretch }),
            ..Default::default()
        };
        let at = vec2(b.rect.center().x, b.rect.bottom() + 1.0);
        assets.sheets.draw(
            Sheet::GardenBouncer,
            u32::from(pressed),
            at,
            vec2(26.0, 37.0),
            pose,
        );
    }
}

/// Blowing flowers and the seeds that show how far their wind reaches.
fn draw_blowers(garden: &GardenState, assets: &AssetManager) {
    const SEED: u32 = 3;
    const SEED_SPACING: f32 = 21.0;
    const SEED_SPEED: f32 = 105.0;
    /// The seeds start at the flower's mouth.
    const MOUTH: f32 = 24.0;
    for &blower in &garden.room.blowers {
        let wind = garden.room.wind(blower);
        let way = wind.h - MOUTH;
        let count = (way / SEED_SPACING).ceil().max(1.0);
        let length = count * SEED_SPACING;
        for i in 0..count as u32 {
            let start = i as f32 * SEED_SPACING;
            let risen = (garden.time * SEED_SPEED + start).rem_euclid(length);
            let sway = (risen * 0.06 + i as f32 * 2.4).sin();
            let x = wind.center().x + sway * (wind.w * 0.5 - 5.0);
            // They fade in at the mouth and out where the wind ends.
            let alpha = (risen / 14.0).min((way - risen) / 26.0).clamp(0.0, 0.85);
            let at = vec2(x, wind.bottom() - MOUTH - risen);
            let pose = Pose {
                scale: (0.72, 0.72),
                rotation: sway * 0.35,
                tint: Color::new(1.0, 1.0, 1.0, alpha),
                ..Default::default()
            };
            assets
                .sheets
                .draw(Sheet::GardenBlower, SEED, at, vec2(26.0, 22.0), pose);
        }
        let breath = [0, 2, 1, 1, 1, 2][(garden.time * 7.0) as usize % 6];
        let at = vec2(blower.center().x, blower.bottom() + 1.0);
        let pose = Pose {
            scale: (0.8, 0.8),
            ..Default::default()
        };
        assets
            .sheets
            .draw(Sheet::GardenBlower, breath, at, vec2(26.0, 42.0), pose);
    }
}

/// Water lies in front of everything that swims in it.
fn draw_water(garden: &GardenState, assets: &AssetManager, left: f32, view_w: f32) {
    /// Height of the waves above the calm surface in the picture.
    const WAVES: f32 = 16.0;
    let room = &garden.room;
    let wet = |col: i32, row: i32| room.tile(col, row) == Tile::Water;
    let first = (left / TILE).floor() as i32 - 1;
    let last = ((left + view_w) / TILE).ceil() as i32 + 1;
    let frame = (garden.time * 7.0) as u32 % 8;
    for col in first..=last {
        for row in 1..ROOM_ROWS as i32 {
            if !wet(col, row) || wet(col, row - 1) {
                continue;
            }
            let depth = (row..ROOM_ROWS as i32).take_while(|r| wet(col, *r)).count();
            let (x, y) = (col as f32 * TILE, row as f32 * TILE);
            let area = Rect::new(x, y - WAVES, TILE, depth as f32 * TILE + WAVES);
            assets
                .sheets
                .fill_from(Sheet::GardenWater, frame, area, area.y, WHITE);
        }
    }
}

fn draw_dewdrops(garden: &GardenState, assets: &AssetManager) {
    for d in garden.room.dewdrops.iter().filter(|d| !d.taken) {
        let y = d.center.y + (garden.time * 2.6 + d.center.x).sin() * 2.0;
        let pose = Pose {
            scale: (0.85, 0.85),
            ..Default::default()
        };
        let (at, anchor) = (vec2(d.center.x, y), vec2(22.0, 21.0));
        assets
            .sheets
            .draw(Sheet::GardenMobs, DEWDROP_FRAME, at, anchor, pose);
    }
}

fn draw_hints(state: &GameState, assets: &AssetManager) {
    let key = prompt_label(state, KeyPrompt::Shoot);
    for hint in &state.garden.room.hints {
        let text = hint.text.replace("{T}", key);
        assets.font.draw_text_shadow(
            &text,
            hint.pos.x,
            hint.pos.y,
            1.0,
            Color::from_rgba(240, 220, 170, 255),
        );
    }
}

fn draw_throw_preview(garden: &GardenState) {
    // Both arcs are shown; the brighter one is thrown on release.
    let high = garden.worm.aim_high;
    for arc in [false, true] {
        let alpha = if arc == high { 0.95 } else { 0.22 };
        let path = garden.throw_preview(arc);
        for p in &path {
            draw_circle(p.x, p.y, 1.8, Color::new(1.0, 0.93, 0.7, alpha));
        }
        if let (Some(end), true) = (path.last(), arc == high) {
            draw_circle_lines(end.x, end.y, 8.0, 1.5, Color::new(1.0, 0.93, 0.7, 0.9));
        }
    }
}

fn draw_beetles(garden: &GardenState, assets: &AssetManager) {
    for b in &garden.beetles {
        let (x, y) = (b.feet.x, b.feet.y);
        let frame = match b.mood {
            BeetleMood::Chewing(_) => 6 + (b.anim_time * 14.0) as u32 % 4,
            _ if !b.is_dangerous() => 10,
            BeetleMood::Lured => (b.anim_time * 21.0) as u32 % 6,
            _ => (b.anim_time * 11.0) as u32 % 6,
        };
        let pose = Pose {
            flip: b.facing == Facing::Left,
            ..Default::default()
        };
        assets
            .sheets
            .draw(Sheet::GardenMobs, frame, vec2(x, y), vec2(22.0, 33.5), pose);
        if let BeetleMood::Chewing(chewed) = b.mood {
            let left = 1.0 - chewed / garden.chew_time();
            draw_rectangle(x - 15.0, y - 40.0, 30.0, 5.0, OUTLINE);
            let col = if left < 0.3 {
                Color::from_rgba(240, 100, 80, 255)
            } else {
                Color::from_rgba(250, 205, 100, 255)
            };
            draw_rectangle(x - 14.0, y - 39.0, 28.0 * left, 3.0, col);
        }
    }
}

/// The mole pushes a wall of earth through the whole tunnel; only its front is visible.
fn draw_mole(garden: &GardenState, assets: &AssetManager) {
    let Some(mole) = garden.mole.as_ref().filter(|m| m.awake) else {
        return;
    };
    let eating = mole.snack > 0.0;
    let t = garden.time;
    // Churned earth with a ragged front, drawn in strips over a dark rim.
    let wall = mole.x - 58.0;
    let strip = |i: i32| {
        let shake = if eating {
            0.0
        } else {
            (t * 9.0 + i as f32 * 1.7).sin() * 3.0
        };
        let bulge = (i as f32 * 0.55).sin() * 6.0 + tile_noise(i, 7) * 9.0;
        Rect::new(
            wall - 700.0,
            32.0 + i as f32 * 8.0,
            700.0 + bulge + shake,
            8.0,
        )
    };
    for i in 0..34 {
        let r = strip(i);
        draw_rectangle(r.x, r.y - 2.0, r.w + 2.5, r.h + 4.0, OUTLINE);
    }
    for i in 0..34 {
        let r = strip(i);
        let body = Color::from_rgba(150, 140, 150, 255);
        assets.sheets.fill_from(Sheet::GardenSoil, 0, r, 0.0, body);
        let front = Rect::new(r.right() - 14.0, r.y, 14.0, r.h);
        assets
            .sheets
            .fill_from(Sheet::GardenSoil, 0, front, 0.0, WHITE);
    }
    // Stones that the digging throws ahead.
    for i in 0..9 {
        let life = (t * 1.3 + i as f32 * 0.37).fract();
        if eating {
            break;
        }
        let x = wall + 6.0 + life * (30.0 + tile_noise(i, 3) * 40.0);
        let y = 60.0 + i as f32 * 21.0 + life * life * 60.0;
        let size = 2.0 + tile_noise(i, 9) * 2.5;
        draw_circle(x, y, size + 1.2, OUTLINE);
        draw_circle(x, y, size, Color::from_rgba(150, 98, 58, 255));
    }

    let frame = if eating {
        4 + (t * 12.0) as u32 % 4
    } else {
        (t * 9.0) as u32 % 4
    };
    // The star nose marks the front that catches Jakob.
    let nose = vec2(mole.x, 264.0);
    assets.sheets.draw(
        Sheet::GardenMole,
        frame,
        nose,
        vec2(118.0, 68.0),
        Pose::default(),
    );
}

/// Draws a chain of round body rings, the first one at the bottom.
fn draw_segments(assets: &AssetManager, segments: &[(f32, f32, f32)]) {
    for &(x, y, r) in segments {
        let size = (r + 1.4) / 6.8;
        let pose = Pose {
            scale: (size, size),
            ..Default::default()
        };
        assets
            .sheets
            .draw(Sheet::GardenWorm, 2, vec2(x, y), vec2(13.0, 14.0), pose);
    }
}

/// The two leaves growing from the rear end, also the look of the loose rear half.
fn draw_sprout(assets: &AssetManager, x: f32, y: f32, dir: f32, sway: f32) {
    let pose = Pose {
        flip: dir < 0.0,
        scale: (0.75, 0.75),
        rotation: sway * 0.12,
        ..Default::default()
    };
    assets
        .sheets
        .draw(Sheet::GardenWorm, 3, vec2(x, y), vec2(13.0, 23.0), pose);
}

fn draw_tail(garden: &GardenState, assets: &AssetManager) {
    let Some(tail) = &garden.tail else {
        return;
    };
    let wiggle = (garden.time * 9.0).sin();
    let press = 1.0 - tail.squash * 0.35;
    let (x, y) = (tail.feet.x, tail.feet.y);
    draw_sprout(assets, x - 6.0, y - 9.0 * press, 1.0, wiggle * 1.6);
    draw_segments(
        assets,
        &[
            (x - 6.0, y - 4.6 * press - wiggle.max(0.0), 4.0),
            (x, y - 5.6 * press, 5.0 * press),
            (x + 6.0, y - 4.9 * press - (-wiggle).max(0.0), 4.4),
        ],
    );
}

fn draw_worm(w: &Worm, assets: &AssetManager) {
    if w.invuln > 0.0 && (w.invuln * 14.0) as i32 % 2 == 0 {
        return;
    }
    let dir = if w.facing == Facing::Right { 1.0 } else { -1.0 };
    let (x, y) = (w.feet.x, w.feet.y);
    let moving = w.on_ground && w.vel.x.abs() > 12.0;
    let phase = w.anim_time * if w.whole { 11.0 } else { 15.0 };
    let hump = |i: f32| {
        if moving {
            ((phase - i * 1.3).sin() * 2.4).max(0.0)
        } else if w.on_ground {
            ((w.anim_time * 2.4 - i * 0.6).sin() * 0.5).max(0.0)
        } else {
            (i - 1.0) * (w.vel.y * 0.006).clamp(-1.6, 1.6)
        }
    };
    let flat = 1.0 - w.squash * 0.22;

    let head = if w.whole {
        let segs: Vec<(f32, f32, f32)> = [-12.0, -7.0, -1.5, 4.0]
            .iter()
            .enumerate()
            .map(|(i, dx)| {
                let r = 4.2 + i as f32 * 0.45;
                (x + dx * dir, y - (r + 0.6 + hump(i as f32)) * flat, r)
            })
            .collect();
        draw_sprout(
            assets,
            segs[0].0,
            segs[0].1 - 3.0,
            dir,
            (w.anim_time * 4.0).sin(),
        );
        draw_segments(assets, &segs);
        vec2(x + dir * 8.0, y - 13.0 * flat)
    } else {
        draw_segments(
            assets,
            &[(x - dir * 4.0, y - (4.4 + hump(0.0)) * flat, 3.8)],
        );
        vec2(x + dir * 1.5, y - 9.0 * flat)
    };
    draw_head(assets, head, dir, w);

    if w.regrow > 0.0 {
        let t = (w.regrow / REGROW_TIME).clamp(0.0, 1.0);
        draw_rectangle(x - 13.0, y - 38.0, 26.0, 5.0, OUTLINE);
        draw_rectangle(x - 12.0, y - 37.0, 24.0 * t, 3.0, LEAF);
    }
}

fn draw_head(assets: &AssetManager, head: macroquad::prelude::Vec2, dir: f32, w: &Worm) {
    // Loose end of the knitted scarf, lags behind the movement.
    let flutter = (w.anim_time * 10.0).sin() * 1.5 - w.vel.x.abs() * 0.012;
    let from = vec2(head.x - dir * 4.5, head.y + 6.0);
    let to = vec2(head.x - dir * 11.5, head.y + 8.5 + flutter);
    draw_line(from.x, from.y, to.x, to.y, 5.4, OUTLINE);
    draw_line(from.x, from.y, to.x, to.y, 3.0, SCARF);

    let blink = (w.anim_time % 3.4) > 3.25 || w.regrow > 0.0;
    let pose = Pose {
        flip: dir < 0.0,
        ..Default::default()
    };
    assets.sheets.draw(
        Sheet::GardenWorm,
        blink as u32,
        head,
        vec2(13.0, 17.0),
        pose,
    );
}

fn draw_debug_boxes(garden: &GardenState) {
    let outline = |r: GameRect, c: Color| draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.5, c);
    outline(garden.worm.rect(), GREEN);
    if let Some(tail) = &garden.tail {
        outline(tail.rect(), YELLOW);
    }
    for b in &garden.beetles {
        outline(b.rect(), if b.is_dangerous() { RED } else { GRAY });
    }
    for p in &garden.room.plates {
        outline(p.rect, SKYBLUE);
    }
    outline(garden.room.exit, WHITE);
}

pub(super) fn draw_garden_hud(state: &GameState, assets: &AssetManager, view_w: f32) {
    let garden = &state.garden;
    let font = &assets.font;
    let compact = view_w < 560.0;
    let scale = if compact { 0.9 } else { 1.1 };
    draw_rectangle(0.0, 0.0, view_w, 22.0, Color::from_rgba(28, 18, 20, 220));
    draw_line(
        0.0,
        22.0,
        view_w,
        22.0,
        1.5,
        Color::from_rgba(142, 184, 84, 255),
    );

    let cream = Color::from_rgba(246, 228, 184, 255);
    font.draw_text_shadow(
        &format!("RAUM {}/{ROOM_COUNT}", garden.room_index + 1),
        8.0,
        7.0,
        scale,
        cream,
    );
    font.draw_centered_shadow(
        &garden.room.title,
        view_w * 0.5,
        7.0,
        scale,
        Color::from_rgba(255, 214, 110, 255),
    );
    let secs = garden.time as u32;
    let (found, hidden) = garden.room_dewdrops();
    let right = format!(
        "TAU {found}/{hidden}  TODE {}  {:02}:{:02}",
        garden.deaths,
        secs / 60,
        secs % 60
    );
    font.draw_text_shadow(
        &right,
        view_w - font.measure_width(&right, scale) - 8.0,
        7.0,
        scale,
        cream,
    );
    if state.display.muted {
        font.draw_text_shadow(
            "STUMM",
            8.0,
            27.0,
            0.9,
            Color::from_rgba(255, 130, 120, 255),
        );
    }

    draw_mole_warning(garden, assets);

    if garden.clear_timer > 0.0 {
        let fade = (1.0 - garden.clear_timer / 1.1).clamp(0.0, 1.0);
        draw_rectangle(
            0.0,
            0.0,
            view_w,
            VIRTUAL_HEIGHT,
            Color::new(0.1, 0.06, 0.07, fade),
        );
    }
}

/// Whether the sunny garden above ground is the current backdrop.
pub(super) fn shows_surface(state: &GameState) -> bool {
    state.screen == GameScreen::GardenTitle
        || (state.screen == GameScreen::LevelClear && state.current_stage == StageId::Garden)
}

fn set_scene_camera(view_w: f32, viewport: (i32, i32, i32, i32), zoom: f32, focus: (f32, f32)) {
    set_camera(&Camera2D {
        zoom: vec2(2.0 * zoom / view_w, 2.0 * zoom / VIRTUAL_HEIGHT),
        target: vec2(focus.0, focus.1),
        viewport: Some(viewport),
        ..Default::default()
    });
}

/// Evening garden with flowers and a big Jakob, used by the title page and the ending.
pub(super) fn draw_surface(
    state: &GameState,
    assets: &AssetManager,
    view_w: f32,
    viewport: (i32, i32, i32, i32),
) {
    let t = state.sim_time;
    let ending = state.screen == GameScreen::LevelClear;
    set_scene_camera(view_w, viewport, 1.0, (view_w * 0.5, VIRTUAL_HEIGHT * 0.5));

    // The picture keeps its sun at the right edge, also in the narrow 4:3 view.
    let tint = if ending {
        WHITE
    } else {
        Color::from_rgba(214, 200, 224, 255)
    };
    let pose = Pose {
        tint,
        ..Default::default()
    };
    let at = vec2(view_w - 640.0, 0.0);
    assets
        .sheets
        .draw(Sheet::GardenMeadow, 0, at, Vec2::ZERO, pose);
    let ground_y = 272.0;
    let soil = Rect::new(0.0, ground_y, view_w, 90.0);
    let shade = Color::from_rgba(200, 190, 190, 255);
    assets.sheets.fill(Sheet::GardenSoil, 0, soil, shade);
    let grass = Rect::new(0.0, ground_y - GRASS_RISE, view_w, 28.0);
    assets.sheets.fill(Sheet::GardenGrass, 0, grass, WHITE);

    for i in 0..(view_w / 13.0) as i32 + 1 {
        let n = tile_noise(i, 5);
        let x = i as f32 * 13.0 + n * 6.0;
        let sway = (t * 1.6 + i as f32 * 0.7).sin() * 2.5;
        let blade = 9.0 + n * 11.0;
        draw_line(x, ground_y + 2.0, x + sway, ground_y - blade, 2.0, LEAF);
        if n > 0.55 {
            let pose = Pose {
                flip: i % 2 == 0,
                rotation: sway * 0.03,
                scale: (1.0, 0.75 + n * 0.4),
                ..Default::default()
            };
            let frame = FLOWER_FRAME + (n * 90.0) as u32 % 3;
            let at = vec2(x, ground_y + 3.0);
            assets
                .sheets
                .draw(Sheet::GardenParts, frame, at, PART_FOOT, pose);
        }
    }

    if !ending {
        draw_fireflies(view_w, ground_y, t);
    }

    // Jakob, enlarged through the camera; at the end he waves with a hop.
    const ZOOM: f32 = 3.0;
    let place = vec2(view_w * 0.22, ground_y + 2.0);
    let center = vec2(view_w * 0.5, VIRTUAL_HEIGHT * 0.5);
    set_scene_camera(
        view_w,
        viewport,
        ZOOM,
        ((center.x - place.x) / ZOOM, (center.y - place.y) / ZOOM),
    );
    let mut jakob = Worm::new(GameVec2::new(0.0, 0.0));
    jakob.anim_time = t;
    jakob.on_ground = true;
    if ending {
        let hop = (t * 5.0).sin().max(0.0);
        jakob.feet.y = -hop * 9.0;
        jakob.on_ground = hop <= 0.0;
    }
    draw_worm(&jakob, assets);
}

fn draw_menu(assets: &AssetManager, items: &[String], cursor: usize, x: f32, y: f32) {
    for (i, label) in items.iter().enumerate() {
        let selected = i == cursor;
        let text = if selected {
            format!("> {label} <")
        } else {
            label.clone()
        };
        let col = if selected {
            Color::from_rgba(255, 226, 120, 255)
        } else {
            WHITE
        };
        assets
            .font
            .draw_centered_shadow(&text, x, y + i as f32 * 24.0, 1.3, col);
    }
}

pub(super) fn draw_garden_title(state: &GameState, assets: &AssetManager, view_w: f32) {
    let cx = view_w * 0.5;
    let title_scale = if view_w < 560.0 { 3.0 } else { 4.0 };
    let font = &assets.font;
    font.draw_centered_shadow(
        "JAKOBS GARTEN",
        cx,
        40.0,
        title_scale,
        Color::from_rgba(255, 236, 180, 255),
    );
    font.draw_centered_shadow("EIN WURM, ZWEI HÄLFTEN", cx, 84.0, 1.2, WHITE);
    let items = [
        "SPIELEN".to_owned(),
        format!("AB RAUM {} VON {ROOM_COUNT}", state.garden_start_room + 1),
        "ZURÜCK".to_owned(),
    ];
    draw_menu(assets, &items, state.menu_cursor, view_w * 0.6, 128.0);
    if state.menu_cursor == 0 {
        let key = prompt_label(state, KeyPrompt::Shoot);
        let help = [
            format!("{key}: HINTERTEIL WERFEN ODER ANSETZEN"),
            format!("HOCH + {key}: STEIL     RUNTER + {key}: ABLEGEN"),
            "RUNTER HALTEN: NACHWACHSEN ODER GRABEN".to_owned(),
        ];
        let scale = if view_w < 560.0 { 0.95 } else { 1.05 };
        for (i, line) in help.iter().enumerate() {
            font.draw_centered_shadow(line, cx, 294.0 + i as f32 * 17.0, scale, WHITE);
        }
    }
    if state.menu_cursor == 1 {
        let level = state.save_data.settings.difficulty;
        let best =
            match state.save_data.garden_best[level.index() as usize][state.garden_start_room] {
                Some(time) => format!("BESTZEIT ({}) {time:.1} S", level.title_de()),
                None => format!("NOCH KEINE BESTZEIT ({})", level.title_de()),
            };
        let room = state.garden_start_room;
        let hidden = dewdrops_in_room(room);
        let found = state.save_data.garden_dew[room].min(hidden);
        let best = format!("{best}     TAU {found}/{hidden}");
        let gold = Color::from_rgba(255, 226, 120, 255);
        font.draw_centered_shadow(&room_title(room), cx, 295.0, 1.3, gold);
        font.draw_centered_shadow(&best, cx, 315.0, 1.0, WHITE);
        let hint = if state.save_data.garden_room == 0 {
            "WEITERE RÄUME ERREICHST DU BEIM SPIELEN"
        } else {
            "LINKS / RECHTS: RAUM WÄHLEN"
        };
        font.draw_centered_shadow(hint, cx, 331.0, 1.0, Color::from_rgba(255, 236, 180, 255));
    }
}

pub(super) fn draw_garden_ending(state: &GameState, assets: &AssetManager, view_w: f32) {
    let garden = &state.garden;
    let font = &assets.font;
    let cx = view_w * 0.5;
    let cream = Color::from_rgba(255, 244, 206, 255);
    font.draw_centered_shadow(
        "WURMIG GUT!",
        cx,
        30.0,
        3.0,
        Color::from_rgba(255, 226, 120, 255),
    );
    let verdict = if garden.deaths == 0 {
        "OHNE EINEN KRATZER NACH OBEN!"
    } else {
        "JAKOB IST AN DER FRISCHEN LUFT!"
    };
    font.draw_centered_shadow(verdict, cx, 66.0, 1.15, WHITE);
    let secs = garden.time as u32;
    let x = view_w * 0.6;
    let panel = Color::from_rgba(52, 34, 36, 200);
    draw_rectangle(x - 125.0, 90.0, 250.0, 146.0, panel);
    draw_rectangle_lines(x - 125.0, 90.0, 250.0, 146.0, 2.0, LEAF);
    let stats = [
        format!("ZEIT {:02}:{:02}", secs / 60, secs % 60),
        format!(
            "TAUTROPFEN {} VON {}",
            garden.dewdrops, state.garden_dewdrop_total
        ),
        format!("GETEILT {}  TODE {}", garden.splits, garden.deaths),
    ];
    for (i, line) in stats.iter().enumerate() {
        font.draw_centered_shadow(line, x, 100.0 + i as f32 * 18.0, 1.15, cream);
    }
    if state.new_best_time {
        font.draw_centered_shadow(
            "NEUE BESTZEIT!",
            x,
            158.0,
            1.2,
            Color::from_rgba(255, 226, 120, 255),
        );
    }
    let items = ["NOCHMAL SPIELEN".to_owned(), "HAUPTMENÜ".to_owned()];
    draw_menu(assets, &items, state.menu_cursor, x, 188.0);
}

/// Below this distance the warning turns red. In the 16:9 view the mole becomes visible
/// at about 16 tiles, so this leaves a short red phase before that.
const MOLE_CLOSE_TILES: f32 = 21.0;

/// Points to the hunting mole while it is still outside the left edge of the view.
fn draw_mole_warning(garden: &GardenState, assets: &AssetManager) {
    let Some(mole) = garden.mole.as_ref().filter(|m| m.awake) else {
        return;
    };
    if mole.x > garden.camera.pos.x {
        return;
    }
    let tiles = ((garden.worm.feet.x - mole.x) / TILE).max(0.0);
    let calm = mole.snack > 0.0;
    let col = if calm {
        LEAF
    } else if tiles < MOLE_CLOSE_TILES {
        Color::from_rgba(255, 110, 90, 255)
    } else {
        Color::from_rgba(255, 210, 110, 255)
    };
    // Throbs faster the closer the mole gets; rests while it is eating.
    let speed = if calm {
        0.0
    } else {
        4.0 + 60.0 / tiles.max(6.0)
    };
    let push = (garden.time * speed).sin() * 2.5;
    let y = 250.0;
    let tip = vec2(8.0 + push, y);
    draw_triangle(
        tip,
        vec2(tip.x + 14.0, y - 10.0),
        vec2(tip.x + 14.0, y + 10.0),
        OUTLINE,
    );
    draw_triangle(
        vec2(tip.x + 3.0, y),
        vec2(tip.x + 12.5, y - 7.0),
        vec2(tip.x + 12.5, y + 7.0),
        col,
    );
    let label = if calm {
        "FRISST".to_owned()
    } else {
        format!("{tiles:.0}")
    };
    assets
        .font
        .draw_text_shadow(&label, 28.0, y - 5.0, 1.2, col);
}

/// Slowly drifting, softly pulsing lights above the evening meadow.
fn draw_fireflies(view_w: f32, ground_y: f32, t: f32) {
    for i in 0..14 {
        let (a, b) = (tile_noise(i, 21), tile_noise(i, 22));
        let x = a * view_w + (t * (0.25 + b * 0.3) + b * 9.0).sin() * 22.0;
        let y = ground_y - 14.0 - b * 74.0 + (t * (0.5 + a * 0.4) + a * 7.0).sin() * 9.0;
        let glow = ((t * (1.1 + a) + b * 6.0).sin() * 0.5 + 0.5).powi(2);
        draw_circle(x, y, 6.0, Color::new(1.0, 0.92, 0.45, 0.22 * glow));
        draw_circle(x, y, 1.6, Color::new(1.0, 0.96, 0.62, 0.25 + 0.75 * glow));
    }
}
