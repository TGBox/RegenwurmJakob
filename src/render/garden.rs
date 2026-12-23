//! Renderer for the original puzzle game "Jakobs Garten": soil, roots, Jakob and his beetles.

use macroquad::prelude::*;

use super::actors::draw_effects;
use crate::assets::AssetManager;
use crate::game::constants::VIRTUAL_HEIGHT;
use crate::game::garden::room::{Tile, ROOM_COUNT, ROOM_ROWS, TILE};
use crate::game::garden::{dewdrops_in_room, BeetleMood, GardenState, Worm, REGROW_TIME};
use crate::game::level::StageId;
use crate::game::math::{Rect as GameRect, Vec2 as GameVec2};
use crate::game::player::Facing;
use crate::game::save::ControlScheme;
use crate::game::{GameScreen, GameState};

const OUTLINE: Color = Color::new(0.13, 0.07, 0.06, 1.0);
const BODY: Color = Color::new(0.74, 0.42, 0.29, 1.0);
const BODY_LIGHT: Color = Color::new(0.88, 0.58, 0.41, 1.0);
const SCARF: Color = Color::new(0.45, 0.66, 0.24, 1.0);
const HAT_CAP: Color = Color::new(0.42, 0.27, 0.13, 1.0);
const HAT_RIM: Color = Color::new(0.60, 0.41, 0.20, 1.0);
const LEAF: Color = Color::new(0.52, 0.78, 0.30, 1.0);

fn channel_color(channel: u8) -> Color {
    match channel {
        0 => Color::from_rgba(240, 180, 70, 255),
        _ => Color::from_rgba(110, 190, 230, 255),
    }
}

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

    draw_backdrop(origin, view_w, garden.time);
    draw_exit(garden);
    draw_plates_and_gates(garden);
    draw_soil(garden, origin.x, view_w);
    draw_mushrooms(garden);
    draw_dewdrops(garden);
    draw_hints(state, assets);
    if garden.worm.aiming {
        draw_throw_preview(garden);
    }
    draw_beetles(garden);
    draw_tail(garden);
    if garden.dead_timer <= 0.0 && garden.clear_timer <= 0.0 {
        draw_worm(&garden.worm);
    }
    draw_mole(garden);
    draw_effects(&garden.effects, assets);
    if state.display.debug_overlay {
        draw_debug_boxes(garden);
    }
}

fn draw_backdrop(origin: GameVec2, view_w: f32, time: f32) {
    draw_rectangle(
        origin.x,
        origin.y,
        view_w,
        VIRTUAL_HEIGHT,
        Color::from_rgba(43, 29, 33, 255),
    );
    // Two parallax layers of buried stones and hanging roots.
    for (layer, speed, tone) in [(0, 0.25_f32, 52), (1, 0.5, 62)] {
        let spacing = 118.0 - layer as f32 * 22.0;
        let shift = origin.x * speed;
        let first = (shift / spacing).floor() as i32 - 1;
        let count = (view_w / spacing) as i32 + 3;
        for i in first..first + count {
            let n = tile_noise(i, 90 + layer);
            let x = origin.x + i as f32 * spacing - shift + n * 40.0;
            let y = origin.y + 70.0 + tile_noise(i, 40 + layer) * 210.0;
            let col = Color::from_rgba(tone, (tone as f32 * 0.7) as u8, tone - 12, 255);
            draw_ellipse(x, y, 18.0 + n * 20.0, 10.0 + n * 10.0, n * 40.0, col);
            let root_x = x + 46.0;
            let len = 40.0 + n * 90.0;
            let sway = (time * 0.8 + i as f32).sin() * 3.0;
            let mid = vec2(root_x + 7.0, origin.y + 24.0 + len * 0.55);
            draw_line(root_x, origin.y + 20.0, mid.x, mid.y, 4.0, col);
            draw_line(mid.x, mid.y, root_x + sway, origin.y + 24.0 + len, 2.0, col);
        }
    }
}

fn draw_soil(garden: &GardenState, left: f32, view_w: f32) {
    let room = &garden.room;
    let first = (left / TILE).floor() as i32 - 1;
    let last = ((left + view_w) / TILE).ceil() as i32 + 1;
    for row in 0..ROOM_ROWS as i32 + 1 {
        for col in first..=last {
            let (x, y) = (col as f32 * TILE, row as f32 * TILE);
            let n = tile_noise(col, row);
            match room.tile(col, row) {
                Tile::Air => {}
                Tile::Soil => draw_soil_tile(garden, col, row, x, y, n),
                Tile::Loose => draw_loose_tile(x, y, n),
                Tile::Thorns => draw_thorn_tile(x, y, n, garden.time),
            }
        }
    }
}

fn draw_soil_tile(garden: &GardenState, col: i32, row: i32, x: f32, y: f32, n: f32) {
    let open_above = garden.room.tile(col, row - 1) != Tile::Soil && row > 0;
    let base = if (col + row) % 2 == 0 { 92.0 } else { 88.0 };
    let depth = if open_above { 14.0 } else { 0.0 };
    let v = base + depth + n * 6.0;
    draw_rectangle(
        x,
        y,
        TILE,
        TILE,
        Color::from_rgba(v as u8, (v * 0.63) as u8, (v * 0.46) as u8, 255),
    );
    if n > 0.72 {
        draw_circle(
            x + 4.0 + n * 7.0,
            y + 9.0,
            1.6 + (n - 0.7) * 5.0,
            Color::from_rgba(134, 108, 88, 255),
        );
    } else if n < 0.18 {
        draw_rectangle(
            x + 3.0 + n * 30.0,
            y + 6.0,
            4.0,
            2.0,
            Color::from_rgba(62, 38, 30, 255),
        );
    }
    // Dark inner edges toward open space give the tunnels a readable outline.
    let edge = Color::from_rgba(50, 30, 27, 255);
    if garden.room.tile(col - 1, row) == Tile::Air {
        draw_rectangle(x, y, 2.0, TILE, edge);
    }
    if garden.room.tile(col + 1, row) == Tile::Air {
        draw_rectangle(x + TILE - 2.0, y, 2.0, TILE, edge);
    }
    if garden.room.tile(col, row + 1) == Tile::Air {
        draw_rectangle(x, y + TILE - 2.0, TILE, 2.0, edge);
    }
    if open_above && garden.room.tile(col, row - 1) == Tile::Air {
        draw_rectangle(x, y, TILE, 4.0, Color::from_rgba(94, 132, 58, 255));
        draw_rectangle(x, y, TILE, 1.5, Color::from_rgba(142, 184, 84, 255));
        for i in 0..3 {
            let k = tile_noise(col * 3 + i, row);
            draw_rectangle(
                x + 1.0 + i as f32 * 5.0,
                y + 4.0,
                2.5,
                1.0 + k * 3.5,
                Color::from_rgba(94, 132, 58, 255),
            );
        }
    }
}

/// Crumbly, lighter soil that Jakob's front half can dig through.
fn draw_loose_tile(x: f32, y: f32, n: f32) {
    draw_rectangle(x, y, TILE, TILE, Color::from_rgba(150, 108, 70, 255));
    for i in 0..5 {
        let k = (n * 13.0 + i as f32 * 0.37).fract();
        let j = (n * 29.0 + i as f32 * 0.61).fract();
        let tone = if i % 2 == 0 {
            Color::from_rgba(186, 142, 96, 255)
        } else {
            Color::from_rgba(112, 76, 50, 255)
        };
        draw_circle(x + 2.5 + k * 11.0, y + 2.5 + j * 11.0, 1.4 + k * 1.2, tone);
    }
}

fn draw_thorn_tile(x: f32, y: f32, n: f32, time: f32) {
    draw_rectangle(x, y + 4.0, TILE, 12.0, Color::from_rgba(38, 24, 30, 255));
    let sway = (time * 1.4 + x * 0.05).sin() * 0.8;
    for i in 0..3 {
        let bx = x + 2.5 + i as f32 * 5.5;
        let tip = y - 1.0 + ((n * 7.0 + i as f32 * 2.3) % 4.0);
        draw_triangle(
            vec2(bx - 2.6, y + TILE),
            vec2(bx + 2.6, y + TILE),
            vec2(bx + sway, tip),
            Color::from_rgba(158, 58, 92, 255),
        );
        draw_line(
            bx,
            y + TILE,
            bx + sway,
            tip,
            1.0,
            Color::from_rgba(228, 130, 150, 255),
        );
    }
}

/// Shape shared by a pebble and its gate, so pairs are recognizable without color:
/// a disc for the first channel, a diamond for the second.
fn draw_channel_mark(x: f32, y: f32, r: f32, channel: u8, color: Color) {
    if channel == 0 {
        draw_circle(x, y, r + 1.5, OUTLINE);
        draw_circle(x, y, r, color);
    } else {
        draw_poly(x, y, 4, r + 2.8, 0.0, OUTLINE);
        draw_poly(x, y, 4, r + 1.0, 0.0, color);
    }
}

fn draw_plates_and_gates(garden: &GardenState) {
    for plate in &garden.room.plates {
        let r = plate.rect;
        let col = channel_color(plate.channel);
        let sink = if plate.pressed { 2.5 } else { 0.0 };
        draw_rectangle(r.x + 1.0, r.y - 2.0 + sink, r.w - 2.0, 6.0, OUTLINE);
        draw_rectangle(r.x + 2.0, r.y - 1.0 + sink, r.w - 4.0, 5.0, col);
        draw_rectangle(
            r.x + 4.0,
            r.y - 1.0 + sink,
            r.w - 8.0,
            1.2,
            Color::new(1.0, 1.0, 1.0, 0.5),
        );
        draw_channel_mark(r.center().x, r.y - 9.0 + sink, 3.6, plate.channel, col);
    }
    for gate in &garden.room.gates {
        let r = gate.rect;
        let h = r.h * (1.0 - gate.openness * 0.92);
        let col = channel_color(gate.channel);
        // Three woven roots that pull up into the ceiling.
        for i in 0..3 {
            let phase = i as f32 * 2.1;
            let mut prev = vec2(r.x + 8.0 + phase.sin() * 5.0, r.y);
            let steps = 8;
            for s in 1..=steps {
                let t = s as f32 / steps as f32;
                let p = vec2(r.x + 8.0 + (phase + t * 7.0).sin() * 5.0, r.y + h * t);
                draw_line(prev.x, prev.y, p.x, p.y, 6.0, OUTLINE);
                draw_line(
                    prev.x,
                    prev.y,
                    p.x,
                    p.y,
                    3.6,
                    Color::from_rgba(146, 98, 62, 255),
                );
                prev = p;
            }
        }
        draw_channel_mark(r.x + 8.0, r.y + h * 0.5, 5.0, gate.channel, col);
    }
}

fn draw_exit(garden: &GardenState) {
    let r = garden.room.exit;
    let c = r.center();
    let pulse = (garden.time * 2.2).sin() * 1.5;
    let glow = Color::from_rgba(255, 226, 140, 40);
    draw_circle(c.x, c.y + 2.0, 30.0 + pulse, glow);
    draw_circle(c.x, c.y + 2.0, 22.0 + pulse, glow);
    draw_ellipse(c.x, c.y, 14.0, 18.0, 0.0, OUTLINE);
    draw_ellipse(
        c.x,
        c.y,
        11.0,
        15.0,
        0.0,
        Color::from_rgba(250, 214, 122, 255),
    );
    draw_ellipse(
        c.x,
        c.y + 3.0,
        7.0,
        10.0,
        0.0,
        Color::from_rgba(255, 244, 200, 255),
    );
}

fn draw_mushrooms(garden: &GardenState) {
    for m in &garden.room.mushrooms {
        let (x, y) = (m.feet.x, m.feet.y);
        let cap = if m.lit {
            draw_circle(x, y - 20.0, 24.0, Color::from_rgba(255, 215, 110, 45));
            Color::from_rgba(255, 205, 96, 255)
        } else {
            Color::from_rgba(120, 104, 128, 255)
        };
        draw_rectangle(x - 4.0, y - 18.0, 8.0, 18.0, OUTLINE);
        draw_rectangle(
            x - 2.5,
            y - 18.0,
            5.0,
            18.0,
            Color::from_rgba(226, 208, 178, 255),
        );
        draw_ellipse(x, y - 19.0, 13.0, 8.0, 0.0, OUTLINE);
        draw_ellipse(x, y - 20.0, 11.0, 6.0, 0.0, cap);
        for (dx, dy) in [(-5.0, -20.0), (1.0, -23.0), (6.0, -19.0)] {
            draw_circle(x + dx, y + dy, 1.5, Color::from_rgba(255, 244, 220, 230));
        }
    }
}

fn draw_dewdrops(garden: &GardenState) {
    for d in garden.room.dewdrops.iter().filter(|d| !d.taken) {
        let y = d.center.y + (garden.time * 2.6 + d.center.x).sin() * 2.0;
        let x = d.center.x;
        let body = Color::from_rgba(116, 198, 246, 255);
        draw_circle(x, y + 1.0, 6.2, OUTLINE);
        draw_triangle(
            vec2(x - 5.6, y),
            vec2(x + 5.6, y),
            vec2(x, y - 10.5),
            OUTLINE,
        );
        draw_circle(x, y + 1.0, 4.8, body);
        draw_triangle(vec2(x - 4.2, y), vec2(x + 4.2, y), vec2(x, y - 8.0), body);
        draw_circle(x - 1.6, y, 1.4, WHITE);
    }
}

fn split_key(scheme: ControlScheme) -> &'static str {
    match scheme {
        ControlScheme::Standard | ControlScheme::ClassicArrows => "X",
        ControlScheme::LeftHanded => "A",
    }
}

fn draw_hints(state: &GameState, assets: &AssetManager) {
    let key = split_key(state.save_data.settings.control_scheme);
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

fn draw_beetles(garden: &GardenState) {
    for b in &garden.beetles {
        let (x, y, dir) = (b.feet.x, b.feet.y, b.facing.sign());
        let chewing = matches!(b.mood, BeetleMood::Chewing(_));
        let calm = !b.is_dangerous();
        let speed = if b.mood == BeetleMood::Lured {
            22.0
        } else {
            12.0
        };
        let stride = if calm {
            0.0
        } else {
            (b.anim_time * speed).sin()
        };
        for (i, lx) in [-8.0, 0.0, 8.0].iter().enumerate() {
            let s = if i % 2 == 0 { stride } else { -stride };
            draw_line(x + lx, y - 7.0, x + lx + s * 3.5, y, 2.0, OUTLINE);
        }
        let shell = if calm {
            Color::from_rgba(76, 112, 116, 255)
        } else {
            Color::from_rgba(46, 86, 122, 255)
        };
        let (cx, cy) = (x - dir * 2.0, y - 11.0);
        draw_ellipse(cx, cy, 14.0, 10.0, 0.0, OUTLINE);
        draw_ellipse(cx, cy, 12.4, 8.4, 0.0, shell);
        draw_ellipse(
            cx - dir * 2.0,
            cy - 3.5,
            7.0,
            2.4,
            0.0,
            Color::new(1.0, 1.0, 1.0, 0.28),
        );
        draw_line(cx, cy - 8.0, cx - dir * 3.0, cy + 7.0, 1.2, OUTLINE);

        let bob = if chewing {
            (b.anim_time * 16.0).sin() * 1.3
        } else {
            0.0
        };
        let (hx, hy) = (x + dir * 11.0, y - 8.5 + bob);
        draw_circle(hx, hy, 6.2, OUTLINE);
        draw_circle(hx, hy, 4.9, Color::from_rgba(108, 62, 74, 255));
        draw_line(
            hx + dir * 3.0,
            hy + 2.0,
            hx + dir * 8.5,
            hy + 1.0 + bob,
            2.0,
            OUTLINE,
        );
        draw_line(
            hx + dir * 3.0,
            hy + 4.0,
            hx + dir * 8.5,
            hy + 4.5 - bob,
            2.0,
            OUTLINE,
        );
        if calm {
            draw_line(hx - 1.0, hy - 1.5, hx + dir * 3.5, hy - 1.5, 1.3, WHITE);
        } else {
            draw_circle(
                hx + dir * 1.8,
                hy - 1.8,
                2.0,
                Color::from_rgba(255, 236, 170, 255),
            );
            draw_circle(hx + dir * 2.4, hy - 1.8, 0.9, OUTLINE);
        }
        if let BeetleMood::Chewing(chewed) = b.mood {
            let left = 1.0 - chewed / garden.chew_time();
            draw_rectangle(x - 15.0, y - 34.0, 30.0, 5.0, OUTLINE);
            let col = if left < 0.3 {
                Color::from_rgba(240, 100, 80, 255)
            } else {
                Color::from_rgba(250, 205, 100, 255)
            };
            draw_rectangle(x - 14.0, y - 33.0, 28.0 * left, 3.0, col);
        }
    }
}

/// The mole pushes a wall of earth through the whole tunnel; only its front is visible.
fn draw_mole(garden: &GardenState) {
    let Some(mole) = garden.mole.as_ref().filter(|m| m.awake) else {
        return;
    };
    let eating = mole.snack > 0.0;
    let t = garden.time;
    let dirt = Color::from_rgba(66, 42, 34, 255);
    let wall = mole.x - 58.0;
    draw_rectangle(wall - 700.0, 32.0, 700.0, 272.0, dirt);
    for i in 0..15 {
        let y = 36.0 + i as f32 * 19.0;
        let wobble = if eating {
            0.0
        } else {
            (t * 9.0 + i as f32 * 1.7).sin() * 3.0
        };
        draw_circle(wall + wobble, y, 13.0 + tile_noise(i, 7) * 6.0, dirt);
    }

    let bob = (t * if eating { 14.0 } else { 7.0 }).sin() * 2.0;
    let (x, y) = (mole.x - 40.0, 262.0 + bob);
    let fur = Color::from_rgba(84, 78, 104, 255);
    draw_ellipse(x - 8.0, y - 8.0, 45.0, 51.0, 0.0, OUTLINE);
    draw_ellipse(x - 8.0, y - 8.0, 42.0, 48.0, 0.0, fur);
    draw_ellipse(
        x - 14.0,
        y - 34.0,
        24.0,
        12.0,
        -12.0,
        Color::from_rgba(116, 108, 140, 255),
    );
    // Snout with a star-shaped nose.
    draw_ellipse(x + 22.0, y + 2.0, 20.0, 13.0, 0.0, OUTLINE);
    draw_ellipse(
        x + 21.0,
        y + 2.0,
        18.0,
        11.0,
        0.0,
        Color::from_rgba(150, 128, 142, 255),
    );
    for i in 0..7 {
        let a = i as f32 * std::f32::consts::TAU / 7.0 + t * 0.8;
        let tip = vec2(x + 37.0 + a.cos() * 7.0, y + a.sin() * 7.0);
        draw_line(
            x + 37.0,
            y,
            tip.x,
            tip.y,
            3.5,
            Color::from_rgba(236, 130, 140, 255),
        );
    }
    // Tiny eyes: squinting while hunting, happily closed while eating.
    let eye = vec2(x + 8.0, y - 18.0);
    if eating {
        draw_line(eye.x - 4.0, eye.y, eye.x + 4.0, eye.y, 2.0, OUTLINE);
    } else {
        draw_circle(eye.x, eye.y, 3.4, Color::from_rgba(255, 226, 130, 255));
        draw_circle(eye.x + 1.2, eye.y, 1.5, OUTLINE);
        draw_line(
            eye.x - 6.0,
            eye.y - 6.0,
            eye.x + 5.0,
            eye.y - 3.0,
            2.5,
            OUTLINE,
        );
    }
    // Digging claws.
    let swing = if eating { 0.0 } else { (t * 11.0).sin() * 9.0 };
    for (side, offset) in [(1.0, 26.0), (-1.0, -50.0)] {
        let (px, py) = (x + 14.0, y + offset + swing * side);
        draw_circle(px, py, 12.0, OUTLINE);
        draw_circle(px, py, 10.0, fur);
        for i in 0..4 {
            let cy = py - 8.0 + i as f32 * 5.3;
            draw_triangle(
                vec2(px + 7.0, cy - 2.2),
                vec2(px + 7.0, cy + 2.2),
                vec2(px + 19.0, cy),
                Color::from_rgba(240, 226, 196, 255),
            );
        }
    }
}

/// Draws a chain of round body segments with one shared outline.
fn draw_segments(segments: &[(f32, f32, f32)]) {
    for &(x, y, r) in segments {
        draw_circle(x, y, r + 1.4, OUTLINE);
    }
    for &(x, y, r) in segments {
        draw_circle(x, y, r, BODY);
    }
    for &(x, y, r) in segments {
        draw_ellipse(x - 0.4, y - r * 0.42, r * 0.62, r * 0.34, 0.0, BODY_LIGHT);
    }
}

/// The two leaves growing from the rear end, also the look of the loose rear half.
fn draw_sprout(x: f32, y: f32, dir: f32, sway: f32) {
    let top = vec2(x - dir * 2.0 + sway, y - 7.0);
    draw_line(x, y, top.x, top.y, 1.8, Color::from_rgba(76, 120, 46, 255));
    draw_ellipse(top.x - 3.6, top.y - 0.8, 4.2, 2.1, 22.0, LEAF);
    draw_ellipse(top.x + 3.6, top.y - 1.4, 4.2, 2.1, -22.0, LEAF);
}

fn draw_tail(garden: &GardenState) {
    let Some(tail) = &garden.tail else {
        return;
    };
    let wiggle = (garden.time * 9.0).sin();
    let press = 1.0 - tail.squash * 0.35;
    let (x, y) = (tail.feet.x, tail.feet.y);
    draw_sprout(x - 6.0, y - 9.0 * press, 1.0, wiggle * 1.6);
    draw_segments(&[
        (x - 6.0, y - 4.6 * press - wiggle.max(0.0), 4.0),
        (x, y - 5.6 * press, 5.0 * press),
        (x + 6.0, y - 4.9 * press - (-wiggle).max(0.0), 4.4),
    ]);
}

fn draw_worm(w: &Worm) {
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
        draw_sprout(segs[0].0, segs[0].1 - 3.0, dir, (w.anim_time * 4.0).sin());
        draw_segments(&segs);
        vec2(x + dir * 8.0, y - 13.0 * flat)
    } else {
        draw_segments(&[(x - dir * 4.0, y - (4.4 + hump(0.0)) * flat, 3.8)]);
        vec2(x + dir * 1.5, y - 9.0 * flat)
    };
    draw_head(head, dir, w);

    if w.regrow > 0.0 {
        let t = (w.regrow / REGROW_TIME).clamp(0.0, 1.0);
        draw_rectangle(x - 13.0, y - 38.0, 26.0, 5.0, OUTLINE);
        draw_rectangle(x - 12.0, y - 37.0, 24.0 * t, 3.0, LEAF);
    }
}

fn draw_head(head: macroquad::prelude::Vec2, dir: f32, w: &Worm) {
    let r = 5.6;
    draw_circle(head.x, head.y, r + 1.4, OUTLINE);
    draw_circle(head.x - dir * 1.0, head.y + 4.6, 4.6, OUTLINE);
    draw_circle(head.x, head.y, r, BODY);
    draw_ellipse(head.x + dir * 2.4, head.y + 2.4, 2.8, 2.0, 0.0, BODY_LIGHT);

    // Knitted scarf with a loose end that lags behind the movement.
    draw_rectangle(head.x - 5.0 - dir, head.y + 4.2, 10.0, 3.4, SCARF);
    let flutter = (w.anim_time * 10.0).sin() * 1.5 - w.vel.x.abs() * 0.012;
    draw_line(
        head.x - dir * 4.5,
        head.y + 5.6,
        head.x - dir * 11.0,
        head.y + 8.0 + flutter,
        3.0,
        SCARF,
    );

    // Small friendly face.
    let blink = (w.anim_time % 3.4) > 3.25;
    let (ex, ey) = (head.x + dir * 2.6, head.y + 0.6);
    if blink || w.regrow > 0.0 {
        draw_line(ex - 1.4, ey, ex + 1.4, ey, 1.3, OUTLINE);
    } else {
        draw_circle(ex, ey, 1.5, OUTLINE);
        draw_circle(ex + 0.5, ey - 0.5, 0.5, WHITE);
    }

    // Acorn-cap hat.
    let brim_y = head.y - 4.0;
    draw_ellipse(head.x - dir * 0.6, brim_y - 1.6, 8.0, 5.4, 0.0, OUTLINE);
    draw_ellipse(head.x - dir * 0.6, brim_y - 2.0, 6.7, 4.2, 0.0, HAT_CAP);
    draw_rectangle(head.x - 7.0 - dir * 0.6, brim_y - 0.8, 14.0, 2.6, HAT_RIM);
    draw_line(
        head.x - dir * 0.6,
        brim_y - 6.0,
        head.x - dir * 2.4,
        brim_y - 9.5,
        2.0,
        HAT_CAP,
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
pub(super) fn draw_surface(state: &GameState, view_w: f32, viewport: (i32, i32, i32, i32)) {
    let t = state.sim_time;
    let ending = state.screen == GameScreen::LevelClear;
    set_scene_camera(view_w, viewport, 1.0, (view_w * 0.5, VIRTUAL_HEIGHT * 0.5));

    // Sky in soft bands, darker at dusk on the title page.
    for i in 0..12 {
        let k = i as f32 / 11.0;
        let (top, low) = if ending {
            ([112.0, 178.0, 214.0], [252.0, 226.0, 170.0])
        } else {
            ([62.0, 58.0, 104.0], [244.0, 164.0, 112.0])
        };
        let mix = |c: usize| (top[c] + (low[c] - top[c]) * k) as u8;
        let col = Color::from_rgba(mix(0), mix(1), mix(2), 255);
        draw_rectangle(0.0, i as f32 * 22.0, view_w, 22.5, col);
    }
    // Kept clear of the texts, also in the narrow 4:3 view.
    let sun = if ending {
        vec2(view_w * 0.1, 66.0)
    } else {
        vec2(view_w * 0.78, 196.0)
    };
    draw_circle(sun.x, sun.y, 44.0, Color::from_rgba(255, 232, 160, 60));
    draw_circle(sun.x, sun.y, 30.0, Color::from_rgba(255, 236, 170, 255));

    let hill = |x: f32, y: f32, w: f32, h: f32, c: Color| draw_ellipse(x, y, w, h, 0.0, c);
    hill(
        view_w * 0.2,
        280.0,
        260.0,
        70.0,
        Color::from_rgba(94, 124, 88, 255),
    );
    hill(
        view_w * 0.8,
        286.0,
        300.0,
        60.0,
        Color::from_rgba(80, 112, 76, 255),
    );
    let ground_y = 272.0;
    draw_rectangle(
        0.0,
        ground_y,
        view_w,
        90.0,
        Color::from_rgba(104, 68, 48, 255),
    );
    draw_rectangle(
        0.0,
        ground_y,
        view_w,
        8.0,
        Color::from_rgba(94, 142, 58, 255),
    );

    for i in 0..(view_w / 13.0) as i32 + 1 {
        let n = tile_noise(i, 5);
        let x = i as f32 * 13.0 + n * 6.0;
        let sway = (t * 1.6 + i as f32 * 0.7).sin() * 2.5;
        let blade = 9.0 + n * 11.0;
        draw_line(x, ground_y + 2.0, x + sway, ground_y - blade, 2.0, LEAF);
        if n > 0.62 {
            let top = vec2(x + sway, ground_y - blade - 5.0);
            let petals = if i % 2 == 0 {
                Color::from_rgba(244, 140, 160, 255)
            } else {
                Color::from_rgba(250, 236, 220, 255)
            };
            for p in 0..5 {
                let a = p as f32 * std::f32::consts::TAU / 5.0 + n;
                draw_circle(top.x + a.cos() * 4.0, top.y + a.sin() * 4.0, 2.8, petals);
            }
            draw_circle(top.x, top.y, 2.4, Color::from_rgba(250, 200, 84, 255));
        }
        let k = tile_noise(i, 9);
        draw_circle(
            x,
            ground_y + 22.0 + k * 60.0,
            1.5 + k * 2.0,
            Color::from_rgba(138, 104, 78, 255),
        );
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
    draw_worm(&jakob);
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
        let key = split_key(state.save_data.settings.control_scheme);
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
        font.draw_centered_shadow(&best, cx, 302.0, 1.0, WHITE);
        let hint = if state.save_data.garden_room == 0 {
            "WEITERE RÄUME ERREICHST DU BEIM SPIELEN"
        } else {
            "LINKS / RECHTS: RAUM WÄHLEN"
        };
        font.draw_centered_shadow(hint, cx, 322.0, 1.0, Color::from_rgba(255, 236, 180, 255));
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
