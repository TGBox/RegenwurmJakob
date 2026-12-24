//! Scenery of all platformer levels: backdrop, ground, living decoration and hazards.

use super::*;
use crate::assets::sheets::{Pose, Sheet, SheetSet, Skin};
use crate::game::decor::{noise, DECOR_BOUNCE_TIME};
use crate::game::entities::{FlushPipe, MovingPlatform, Trumpet, TrumpetState};
use crate::game::level::Platform;
use crate::game::math::Rect as GameRect;
use crate::game::terrain::{lift_at, Hill};

const DECOR_FRAMES: u32 = 8;

pub(super) fn skin_of(theme: StageTheme) -> Skin {
    match theme {
        StageTheme::Junkyard => Skin::Schrott,
        StageTheme::Hell => Skin::Amt,
        StageTheme::Underwater => Skin::Rohr,
        StageTheme::Laboratory => Skin::Suppe,
        StageTheme::PlanetSurface => Skin::Planet,
        StageTheme::Buttville => Skin::Ohr,
        StageTheme::CompostCellar => Skin::Keller,
    }
}

pub(super) fn frame_at(time: f32, fps: f32, count: u32) -> u32 {
    (time.max(0.0) * fps) as u32 % count
}

/// Upper left corner of the creature in the sky on the backdrop.
pub(super) const SKY_CORNER: Vec2 = vec2(344.0, 8.0);

/// The creature in the sky sways through six pictures and blinks now and then.
pub(super) fn sky_picture(time: f32) -> u32 {
    match time % 4.7 {
        t if t > 4.62 => 6,
        t if t > 4.48 => 7,
        t if t > 4.40 => 6,
        _ => frame_at(time, 3.6, 6),
    }
}

/// Far behind the hills the boss of the level strolls along as a giant, until its arena is near.
fn draw_distant_giant(state: &GameState, assets: &AssetManager, origin: GameVec2, view_w: f32) {
    /// Length of its round and how far it is off both edges of the screen at the least.
    const ROUND: f32 = 1750.0;
    const MARGIN: f32 = 190.0;
    const SPEED: f32 = 34.0;
    let time = state.sim_time;
    let x = (900.0 - time * SPEED - origin.x * 0.24).rem_euclid(ROUND) - MARGIN;
    let near = ((state.level.boss_trigger_x - origin.x - 750.0) / 350.0).clamp(0.0, 1.0);
    if x > view_w + MARGIN || near <= 0.0 {
        return;
    }
    // The air of each world swallows its colours and lets the sky shine through.
    let (r, g, b) = match skin_of(state.level.theme) {
        Skin::Schrott => (188, 108, 138),
        Skin::Amt => (192, 84, 56),
        Skin::Rohr => (66, 142, 172),
        Skin::Suppe => (76, 152, 134),
        Skin::Planet => (150, 92, 198),
        Skin::Ohr => (192, 102, 94),
        Skin::Keller => (122, 112, 68),
    };
    let tint = Color::from_rgba(r, g, b, (near * 200.0) as u8);
    let step = (time * 4.4).sin().abs() * 6.0;
    let feet = vec2(origin.x + x, origin.y + 268.0 - step);
    if state.level.theme == StageTheme::PlanetSurface {
        let pose = Pose {
            flip: true,
            scale: (2.1, 2.1),
            tint,
            ..Default::default()
        };
        draw_special(assets, 10 + frame_at(time, 6.0, 4), feet, FEET, pose);
    } else {
        draw_boss_marching(
            assets,
            state.level.initial_boss.kind,
            feet,
            time * 0.6,
            1.75,
            tint,
        );
    }
}

pub(super) fn draw_backdrop(
    state: &GameState,
    assets: &AssetManager,
    origin: GameVec2,
    view_w: f32,
) {
    let skin = skin_of(state.level.theme);
    let picture = sky_picture(state.sim_time);
    for (sheet, width, speed, y) in [
        (Sheet::Far(skin), 640.0, 0.12, 0.0),
        (Sheet::Mid(skin), 896.0, 0.38, 32.0),
    ] {
        if sheet == Sheet::Mid(skin) {
            draw_distant_giant(state, assets, origin, view_w);
        }
        let mut x = origin.x - (origin.x * speed).rem_euclid(width);
        while x < origin.x + view_w {
            let at = vec2(x, origin.y + y);
            assets
                .sheets
                .draw(sheet, 0, at, Vec2::ZERO, Pose::default());
            if sheet == Sheet::Far(skin) {
                // A cut-out of the backdrop, laid over the place it was taken from.
                let at = at + SKY_CORNER;
                assets
                    .sheets
                    .draw(Sheet::Sky(skin), picture, at, Vec2::ZERO, Pose::default());
            }
            x += width;
        }
    }
}

/// Decoration breathes with its own rhythm; after a hit it wobbles like jelly.
pub(super) fn draw_decor(state: &GameState, assets: &AssetManager, cam_x: f32, view_w: f32) {
    let skin = skin_of(state.level.theme);
    for piece in &state.decor {
        let x = piece.base.x;
        if x < cam_x - 60.0 || x > cam_x + view_w + 60.0 {
            continue;
        }
        let left = (piece.bounce_timer / DECOR_BOUNCE_TIME).clamp(0.0, 1.0);
        let swing = (piece.bounce_timer * 26.0).sin() * left;
        let fps = if left > 0.0 { 30.0 } else { 9.0 };
        let beat = frame_at(state.sim_time + piece.phase, fps, DECOR_FRAMES);
        let tint = if left > 0.0 {
            WHITE
        } else {
            // Clearly darker than any enemy, because the scenery has eyes and teeth as well.
            Color::from_rgba(124, 110, 148, 255)
        };
        assets.sheets.draw(
            Sheet::Decor(skin),
            piece.kind * DECOR_FRAMES + beat,
            vec2(x, piece.base.y + 2.0),
            vec2(48.0, 95.0),
            Pose {
                flip: piece.flip,
                scale: (1.0 + swing * 0.22, 1.0 - swing * 0.28),
                rotation: piece.hit_dir * left * 0.22,
                tint,
            },
        );
    }
}

/// Small things that drift through the air of each world: embers, bubbles, spores and dust.
pub(super) fn draw_air(state: &GameState, origin: Vec2, view_w: f32) {
    const COUNT: i32 = 34;
    let time = state.sim_time;
    // Colour, speed upwards (negative sinks), size and sideways sway.
    let ((r, g, b), rise, size, sway) = match skin_of(state.level.theme) {
        Skin::Amt => ((255, 150, 40), 34.0, 1.5, 14.0),
        Skin::Rohr => ((170, 235, 255), 26.0, 2.6, 8.0),
        Skin::Suppe => ((150, 255, 190), 14.0, 1.8, 18.0),
        Skin::Keller => ((190, 215, 90), 7.0, 1.7, 22.0),
        Skin::Ohr => ((255, 206, 96), -9.0, 1.7, 20.0),
        Skin::Planet => ((255, 170, 235), 10.0, 1.6, 24.0),
        Skin::Schrott => ((230, 180, 150), -7.0, 1.3, 26.0),
    };
    let bubbles = skin_of(state.level.theme) == Skin::Rohr;
    let (span_x, span_y) = (view_w + 40.0, VIRTUAL_HEIGHT + 20.0);
    for i in 0..COUNT {
        let n = noise(i * 17 + 5);
        // Nearer specks are bigger and pass faster than distant ones.
        let near = 0.35 + noise(i * 29 + 2) * 0.65;
        let drift = (time * (0.5 + n) + i as f32).sin() * sway;
        let x = (n * 977.0 - origin.x * near + drift).rem_euclid(span_x) - 20.0;
        let y = (noise(i * 41) * 811.0 - origin.y * near - time * rise * near).rem_euclid(span_y);
        let at = origin + vec2(x, y - 10.0);
        let glimmer = 0.55 + 0.45 * (time * 3.0 + i as f32 * 1.7).sin();
        let color = Color::from_rgba(r, g, b, (glimmer * near * 210.0) as u8);
        if bubbles {
            draw_circle_lines(at.x, at.y, size * near * 1.3 + 1.0, 1.0, color);
        } else {
            draw_circle(at.x, at.y, size * near * 1.35, color);
        }
    }
}

/// Dark creatures right in front of the camera, peeking over the lower edge of the picture.
/// They pass faster than the level and duck when Jakob gets down there.
pub(super) fn draw_foreground(state: &GameState, assets: &AssetManager, origin: Vec2, view_w: f32) {
    const SPEED: f32 = 1.45;
    const GAP: f32 = 430.0;
    const PEEK: f32 = 50.0;
    const SIZE: f32 = 1.7;
    let skin = skin_of(state.level.theme);
    let feet = state.player.hitbox().bottom() - origin.y;
    let falling = (state.player.vel.y - 420.0) / 120.0;
    let duck = ((feet - 236.0) / 50.0).max(falling).clamp(0.0, 1.0);
    // The boss bar needs the place at the bottom.
    if duck >= 1.0 || state.boss.active {
        return;
    }
    let shift = origin.x * SPEED;
    let first = ((shift - 100.0) / GAP).floor() as i32;
    let last = ((shift + view_w + 100.0) / GAP).ceil() as i32;
    for slot in first..=last {
        let n = noise(slot * 7 + 3);
        let x = origin.x + (slot as f32 + n * 0.55) * GAP - shift;
        let bob = (state.sim_time * 1.3 + slot as f32 * 1.9).sin() * 3.0;
        let visible = (PEEK + bob) * (1.0 - duck);
        let kind = (noise(slot * 13 + 1) * skin.decor_kinds() as f32) as u32 % skin.decor_kinds();
        let beat = frame_at(state.sim_time + n * 5.0, 6.0, DECOR_FRAMES);
        let bottom = origin.y + VIRTUAL_HEIGHT - visible + 82.0 * SIZE;
        assets.sheets.draw(
            Sheet::Decor(skin),
            kind * DECOR_FRAMES + beat,
            vec2(x, bottom),
            vec2(48.0, 95.0),
            Pose {
                flip: n > 0.5,
                scale: (SIZE, SIZE),
                tint: Color::from_rgba(62, 44, 82, 255),
                ..Default::default()
            },
        );
    }
}

/// The rubbish gets darker with depth, so the walkable edge stands out.
fn draw_depth_shade(area: Rect) {
    const STEP: f32 = 6.0;
    let mut depth = 0.0;
    while depth < area.h {
        let alpha = (depth / 110.0).min(1.0) * 175.0;
        let h = STEP.min(area.h - depth);
        let shade = Color::from_rgba(24, 10, 32, alpha as u8);
        draw_rectangle(area.x, area.y + depth, area.w, h, shade);
        depth += h;
    }
}

/// Width of the strips that hills are drawn with.
const STRIP: f32 = 2.0;

/// Calls `draw` with x, width and height of the hills for every strip of a stretch of ground.
/// Level stretches come as one piece.
fn for_strips(hills: &[Hill], area: Rect, mut draw: impl FnMut(f32, f32, f32)) {
    let mut level_from = area.x;
    let mut x = (area.x / STRIP).floor() * STRIP;
    while x < area.right() {
        let lift = lift_at(hills, x + STRIP * 0.5, area.y).round();
        let (from, to) = (x.max(area.x), (x + STRIP).min(area.right()));
        if lift > 0.0 {
            if from > level_from {
                draw(level_from, from - level_from, 0.0);
            }
            draw(from, to - from, lift);
            level_from = to;
        }
        x += STRIP;
    }
    if area.right() > level_from {
        draw(level_from, area.right() - level_from, 0.0);
    }
}

fn draw_hill_bodies(sheets: &SheetSet, skin: Skin, hills: &[Hill], area: Rect) {
    for_strips(hills, area, |x, w, lift| {
        if lift > 0.0 {
            let body = Rect::new(x, area.y - lift, w, lift);
            sheets.fill_from(Sheet::Deep(skin), 0, body, area.y, WHITE);
        }
    });
}

/// Bulging lip along the walkable edge; it rises a little above the collision line.
fn draw_crust(sheets: &SheetSet, skin: Skin, hills: &[Hill], area: Rect) {
    const RISE: f32 = 11.0;
    let h = 64.0_f32.min(area.h + RISE);
    for_strips(hills, area, |x, w, lift| {
        let strip = Rect::new(x, area.y - RISE - lift, w, h);
        sheets.fill(Sheet::Top(skin), 0, strip, WHITE);
    });
}

/// Ragged, rounded side walls instead of a straight cut. Where the next block of ground is at
/// least as high there is no wall to see.
fn draw_sides(sheets: &SheetSet, skin: Skin, platforms: &[Platform], r: GameRect) {
    let joined = |gap: fn(GameRect, GameRect) -> f32| {
        platforms.iter().any(|p| {
            let ground = matches!(
                p.style,
                PlatformStyle::ScrapGround | PlatformStyle::BossFloor | PlatformStyle::Conveyor
            );
            ground && gap(p.rect, r).abs() < 1.0 && p.rect.y <= r.y && p.rect.bottom() > r.y
        })
    };
    let left_joined = joined(|other, r| other.right() - r.x);
    let right_joined = joined(|other, r| other.x - r.right());
    let mut y = r.y;
    while y < r.bottom() - 1.0 {
        for (x, flip, hidden) in [
            (r.x - 3.0, false, left_joined),
            (r.right() + 3.0, true, right_joined),
        ] {
            if hidden {
                continue;
            }
            let anchor = Vec2::ZERO;
            let pose = Pose {
                flip,
                ..Default::default()
            };
            // A mirrored frame mirrors its anchor, so both sides hang on their outer edge.
            sheets.draw(Sheet::Side(skin), 0, vec2(x, y), anchor, pose);
        }
        y += 192.0;
    }
}

pub(super) fn draw_ground(state: &GameState, assets: &AssetManager, cam_x: f32, view_w: f32) {
    let sheets = &assets.sheets;
    let skin = skin_of(state.level.theme);
    let (left, right) = (cam_x - 8.0, cam_x + view_w + 8.0);
    for plat in &state.level.platforms {
        let full = plat.rect;
        let x0 = full.x.max(left);
        let x1 = full.right().min(right);
        if x1 <= x0 {
            continue;
        }
        let area = Rect::new(x0, full.y, x1 - x0, full.h);
        let edge = Color::from_rgba(23, 13, 28, 255);
        match plat.style {
            PlatformStyle::ScrapGround | PlatformStyle::BossFloor => {
                sheets.fill(Sheet::Deep(skin), 0, area, WHITE);
                draw_hill_bodies(sheets, skin, &state.hills, area);
                draw_depth_shade(area);
                draw_sides(sheets, skin, &state.level.platforms, full);
                draw_crust(sheets, skin, &state.hills, area);
            }
            PlatformStyle::CarPile => {
                // Whole faces: stretch the block so that an integer number fits.
                let columns = (full.w / 88.0).round().max(1.0);
                let rows = (full.h / 88.0).round().max(1.0);
                let (w, h) = (full.w / columns, full.h / rows);
                for i in 0..(columns * rows) as i32 {
                    let (row, column) = (i / columns as i32, i % columns as i32);
                    let at = vec2(full.x + (column as f32 + 0.5) * w, full.y + row as f32 * h);
                    let pose = Pose {
                        scale: (w / 96.0, h / 96.0),
                        flip: (row + column) % 2 == 1,
                        ..Default::default()
                    };
                    sheets.draw(Sheet::Cube(skin), 0, at, vec2(48.0, 0.0), pose);
                }
                draw_rectangle_lines(full.x, full.y, full.w, full.h, 3.0, edge);
            }
            PlatformStyle::SteelGirder if plat.kind == PlatformKind::OneWay => {
                let count = (full.w / 160.0).round().max(1.0);
                let w = full.w / count;
                for i in 0..count as i32 {
                    let pose = Pose {
                        scale: (w / 160.0, 1.0),
                        flip: i % 2 == 1,
                        ..Default::default()
                    };
                    let at = vec2(full.x + (i as f32 + 0.5) * w, full.y - 3.0);
                    sheets.draw(Sheet::Ledge(skin), 0, at, vec2(80.0, 0.0), pose);
                }
            }
            PlatformStyle::SteelGirder => {
                sheets.fill(
                    Sheet::Deep(skin),
                    0,
                    area,
                    Color::from_rgba(190, 205, 235, 255),
                );
                draw_rectangle_lines(full.x, full.y, full.w, full.h, 3.0, edge);
            }
            PlatformStyle::Conveyor => {
                sheets.fill(Sheet::Deep(skin), 0, area, WHITE);
                draw_depth_shade(area);
                let top = Rect::new(area.x, area.y, area.w, area.h.min(48.0));
                let frame = frame_at(state.sim_time, 9.0, 4);
                sheets.fill(Sheet::Tongue, frame, top, WHITE);
            }
        }
    }
}

/// How far the filling of a pit reaches below its hitbox to hide the grass on the bottom.
const BED: f32 = 40.0;

/// Pool with waves and bubbles; the slime of Schrottopia carries indifferent rubber ducks.
pub(super) fn draw_pool(assets: &AssetManager, kind: HazardKind, r: GameRect, time: f32) {
    let (row, glow) = match kind {
        HazardKind::Lava => (1, Color::from_rgba(255, 170, 40, 18)),
        HazardKind::AcidVat => (2, Color::from_rgba(255, 205, 80, 18)),
        HazardKind::RotSludge => (3, Color::from_rgba(150, 150, 50, 18)),
        _ => (0, Color::from_rgba(158, 235, 46, 18)),
    };
    for i in 0..4 {
        let h = 5.0 + i as f32 * 6.0;
        draw_rectangle(r.x, r.y - h, r.w, h, glow);
    }
    // The still surface lies on row 16 of the sheet, drops of burst bubbles fly above it.
    const SURFACE: f32 = 20.0;
    let mut x = r.x + 60.0;
    while kind == HazardKind::ToxicOil && x < r.right() - 30.0 {
        let dx = x + (time * 0.7 + x).sin() * 18.0;
        assets.sheets.draw(
            Sheet::Props,
            2,
            vec2(dx, r.y + 24.0 + (time * 2.4 + x).sin() * 2.0),
            vec2(32.0, 58.0),
            Pose {
                flip: (x * 0.01) as i32 % 2 == 0,
                rotation: (time * 1.7 + x).sin() * 0.08,
                scale: (0.8, 0.8),
                ..Default::default()
            },
        );
        x += 150.0;
    }
    let area = Rect::new(r.x, r.y - SURFACE, r.w, r.h + SURFACE + BED);
    let frame = row * 8 + frame_at(time, 9.0, 8);
    assets
        .sheets
        .fill_from(Sheet::Pools, frame, area, area.y, WHITE);
}

/// Frames of `Sheet::Traps`.
const COIL_FRAME: u32 = 0;
const BARREL_FRAME: u32 = 1;
const CHAIN_FRAME: u32 = 2;
const MINE_FRAME: u32 = 3;
pub(super) const FANG_FRAME: u32 = 11;
const TRAP_MIDDLE: Vec2 = vec2(32.0, 32.0);

/// Live scrap: a riveted plate with sparking coils.
pub(super) fn draw_live_scrap(assets: &AssetManager, r: GameRect, time: f32) {
    let plate = Rect::new(r.x, r.y - 1.0, r.w, r.h + 1.0 + BED);
    assets
        .sheets
        .fill_from(Sheet::TrapTiles, 0, plate, plate.y, WHITE);
    let count = (r.w / 36.0).round().max(1.0);
    let gap = r.w / count;
    let coil = |i: f32| vec2(r.x + (i + 0.5) * gap, r.y - 9.0);
    for i in 0..count as i32 {
        let top = coil(i as f32);
        assets.sheets.draw(
            Sheet::Traps,
            COIL_FRAME,
            vec2(top.x, r.y + 9.0),
            TRAP_MIDDLE,
            Pose::default(),
        );
        if i == 0 {
            continue;
        }
        // The arc takes a new jagged path several times a second.
        let from = coil(i as f32 - 1.0);
        let beat = (time * 14.0).floor();
        let mut last = from;
        const STEPS: i32 = 6;
        for step in 1..=STEPS {
            let t = step as f32 / STEPS as f32;
            let jag = (beat * 7.3 + step as f32 * 2.9 + i as f32 * 5.1).sin();
            let swell = (t * std::f32::consts::PI).sin();
            let next = from.lerp(top, t) + vec2(0.0, (jag * 9.0 - 5.0) * swell);
            let glow = Color::from_rgba(70, 170, 255, 90);
            draw_line(last.x, last.y, next.x, next.y, 6.0, glow);
            let core = Color::from_rgba(215, 250, 255, 255);
            draw_line(last.x, last.y, next.x, next.y, 1.8, core);
            last = next;
        }
    }
}

/// Plank of the catapult on its barrel.
pub(super) fn draw_seesaw(assets: &AssetManager, left: Vec2, tilt: f32) {
    let foot = left + vec2(47.0, 11.0);
    let (barrel, middle) = (Pose::default(), vec2(72.0, 24.0));
    assets
        .sheets
        .draw(Sheet::Traps, BARREL_FRAME, foot, TRAP_MIDDLE, barrel);
    let plank = Pose {
        rotation: (-2.0 * tilt).atan2(128.0),
        ..Default::default()
    };
    let at = left + vec2(48.0, 0.0);
    assets.sheets.draw(Sheet::Planks, 0, at, middle, plank);
}

/// Chain that hooks and mallets hang from.
pub(super) fn draw_chain(assets: &AssetManager, top: Vec2, bottom: Vec2) {
    const PIECE: f32 = 14.0;
    let mut y = bottom.y;
    while y > top.y {
        let at = vec2(top.x, y);
        assets
            .sheets
            .draw(Sheet::Traps, CHAIN_FRAME, at, TRAP_MIDDLE, Pose::default());
        y -= PIECE;
    }
}

/// Pit that is one long snapping mouth.
pub(super) fn draw_teeth_pit(assets: &AssetManager, r: GameRect, time: f32) {
    let count = (r.w / 18.0).round().max(1.0);
    let w = r.w / count;
    for i in 0..count as i32 {
        let rise = 4.0 + (time * 5.0 + i as f32 * 0.9).sin() * 3.0;
        let pose = Pose {
            flip: i % 2 == 0,
            scale: (1.0, [1.0, 0.8, 1.1][i as usize % 3]),
            ..Default::default()
        };
        assets.sheets.draw(
            Sheet::Traps,
            FANG_FRAME,
            vec2(r.x + (i as f32 + 0.5) * w, r.y + 12.0 - rise),
            vec2(32.0, 34.0),
            pose,
        );
    }
    let gums = Rect::new(r.x, r.y - 2.0, r.w, r.h + 2.0 + BED);
    assets
        .sheets
        .fill_from(Sheet::TrapTiles, 1, gums, gums.y, WHITE);
}

/// Floating mines that watch the player.
pub(super) fn draw_mines(state: &GameState, assets: &AssetManager, r: GameRect) {
    let eye = state.player.center();
    let mut x = r.x + 22.0;
    while x < r.right() - 12.0 {
        let at = vec2(
            x,
            r.y + 12.0 + (state.sim_time * 3.0 + x * 0.05).sin() * 4.0,
        );
        let turn = (eye.y - at.y).atan2(eye.x - at.x) / std::f32::consts::FRAC_PI_4;
        let look = (turn.round() as i32).rem_euclid(8) as u32;
        assets.sheets.draw(
            Sheet::Traps,
            MINE_FRAME + look,
            at,
            TRAP_MIDDLE,
            Pose::default(),
        );
        x += 48.0;
    }
}

pub(super) fn draw_jelly(assets: &AssetManager, r: GameRect, compression: f32) {
    let frame = (compression.clamp(0.0, 1.0) * 3.0).round() as u32;
    let feet = vec2(r.center().x, r.bottom());
    assets
        .sheets
        .draw(Sheet::Jelly, frame, feet, vec2(36.0, 58.0), Pose::default());
}

/// Open sides of the pictures in the pipe sheet: 1 up, 2 right, 4 down, 8 left.
const PIPE_PIECES: [u8; 10] = [10, 5, 3, 6, 12, 9, 1, 2, 4, 8];

fn side_of(dir: GameVec2) -> u8 {
    match (dir.x, dir.y) {
        (_, y) if y < -0.5 => 1,
        (x, _) if x > 0.5 => 2,
        (_, y) if y > 0.5 => 4,
        _ => 8,
    }
}

/// `rider` is how far Jakob has come in it; the pipe bulges there.
pub(super) fn draw_flush_pipe(assets: &AssetManager, pipe: &FlushPipe, rider: Option<f32>) {
    const PIECE: f32 = 48.0;
    let draw = |sides: u8, at: GameVec2, size: f32| {
        let frame = PIPE_PIECES.iter().position(|&s| s == sides).unwrap_or(0) as u32;
        let pose = Pose {
            scale: (size, size),
            ..Default::default()
        };
        let at = vec2(at.x, at.y);
        assets
            .sheets
            .draw(Sheet::Pipes, frame, at, vec2(28.0, 28.0), pose);
    };
    for (i, leg) in pipe.path.windows(2).enumerate() {
        let dir = (leg[1] - leg[0]).normalized_or_zero();
        let straight = side_of(dir) | side_of(dir * -1.0);
        // From the bend backwards; the first piece may hide in the foot of the toilet.
        let nearest = if i == 0 { 20.0 } else { PIECE * 0.5 };
        let mut way = leg[0].distance(leg[1]) - PIECE;
        while way > nearest {
            draw(straight, leg[0] + dir * way, 1.0);
            way -= PIECE;
        }
        // Bend to the next leg, or the mouth at the end.
        let sides = match pipe.path.get(i + 2) {
            Some(&next) => side_of(dir * -1.0) | side_of(next - leg[1]),
            None => side_of(dir * -1.0),
        };
        draw(sides, leg[1], 1.0);
    }
    if let Some((at, dir)) = rider.and_then(|way| pipe.at(way)) {
        draw(side_of(dir) | side_of(dir * -1.0), at, 1.35);
    }
    let foot = pipe.path[0] + GameVec2::new(0.0, FlushPipe::BOWL_HEIGHT);
    let busy = rider.is_some_and(|way| way < 420.0);
    assets.sheets.draw(
        Sheet::Toilet,
        busy as u32,
        vec2(foot.x, foot.y),
        vec2(32.0, 60.0),
        Pose::default(),
    );
}

/// Chains and wheels behind the cabins of a paternoster.
pub(super) fn draw_paternoster_works(assets: &AssetManager, cabin: &MovingPlatform, time: f32) {
    let middle = cabin.size.x * 0.5;
    let (left, right) = (cabin.start.x + middle, cabin.end.x + middle);
    // The chain is hooked to the middle of the cabins.
    let (top, bottom) = (cabin.end.y - 36.0, cabin.start.y - 36.0);
    for x in [left, right] {
        draw_chain(assets, vec2(x, top), vec2(x, bottom));
    }
    let turning = 1 + frame_at(time, 9.0, 3);
    for (x, y) in [(left, top), (right, top), (left, bottom), (right, bottom)] {
        let pose = Pose {
            flip: y == bottom,
            tint: Color::from_rgba(190, 176, 200, 255),
            ..Default::default()
        };
        assets.sheets.draw(
            Sheet::Paternoster,
            turning,
            vec2(x, y),
            vec2(48.0, 50.0),
            pose,
        );
    }
}

/// Cabbage leaf on the sludge; it rocks a little and looks up in horror while it goes down.
pub(super) fn draw_leaf(assets: &AssetManager, top: GameRect, sinking: bool, time: f32) {
    let pose = Pose {
        rotation: (time * 1.7 + top.x).sin() * 0.03,
        ..Default::default()
    };
    let at = vec2(top.center().x, top.y);
    assets
        .sheets
        .draw(Sheet::Leaf, sinking as u32, at, vec2(60.0, 12.0), pose);
}

pub(super) fn draw_cabin(assets: &AssetManager, floor: GameRect) {
    let at = vec2(floor.center().x, floor.y);
    assets
        .sheets
        .draw(Sheet::Paternoster, 0, at, vec2(48.0, 85.0), Pose::default());
}

pub(super) fn draw_trumpet(assets: &AssetManager, trumpet: &Trumpet, time: f32) {
    let state = trumpet.state();
    let frame = match state {
        TrumpetState::Asleep => frame_at(time, 1.5, 2),
        TrumpetState::BreathingIn => 2,
        TrumpetState::Blowing => 3 + frame_at(time, 16.0, 3),
    };
    let feet = vec2(trumpet.pos.x, trumpet.pos.y);
    assets.sheets.draw(
        Sheet::Trumpet,
        frame,
        feet,
        vec2(36.0, 62.0),
        Pose::default(),
    );
    if state != TrumpetState::Blowing {
        return;
    }
    // Rings and notes ride up on the air, get wider and fade.
    const PIECES: u32 = 6;
    const RIDE_SECS: f32 = 0.6;
    let age = trumpet.timer - Trumpet::BLOWS_AT;
    for i in 0..PIECES {
        let start = i as f32 / PIECES as f32 * RIDE_SECS;
        if age < start {
            continue;
        }
        let t = (age - start) / RIDE_SECS;
        let ride = t.fract();
        let note = i % 3 == 1;
        let sway = if note {
            (time * 9.0 + i as f32 * 2.0).sin() * 14.0
        } else {
            0.0
        };
        let size = 0.75 + ride * if note { 0.15 } else { 0.55 };
        let picture = if note { 7 + i / 3 } else { 6 };
        assets.sheets.draw(
            Sheet::Trumpet,
            picture,
            feet - vec2(sway, 48.0 + ride * (Trumpet::REACH - 48.0)),
            vec2(36.0, 36.0),
            Pose {
                scale: (size, size),
                tint: Color::new(1.0, 1.0, 1.0, ((1.0 - ride) * 2.0).min(0.9)),
                ..Default::default()
            },
        );
    }
}

/// Hydrant that swells up and then spouts a fountain.
pub(super) fn draw_hydrant(assets: &AssetManager, hydrant: &Trumpet, time: f32) {
    /// First picture of the hydrant among the decoration.
    const FIRST: u32 = 2 * DECOR_FRAMES;
    /// Height of its nozzle.
    const NOZZLE: f32 = 66.0;
    let state = hydrant.state();
    let feet = vec2(hydrant.pos.x, hydrant.pos.y + 2.0);
    let (fps, swell) = match state {
        TrumpetState::Asleep => (7.0, 0.0),
        TrumpetState::BreathingIn => (24.0, 0.14 + (time * 60.0).sin() * 0.05),
        TrumpetState::Blowing => (30.0, -0.12 + (time * 45.0).sin() * 0.04),
    };
    if state == TrumpetState::Blowing {
        let age = hydrant.timer - Trumpet::BLOWS_AT;
        // Rises fast, collapses at the end.
        let height = (age * 5.0).min(1.0) * (Trumpet::REACH - NOZZLE);
        let puff = |frame: u32, at: Vec2, size: (f32, f32), rotation: f32, tint: Color| {
            let pose = Pose {
                scale: size,
                rotation,
                tint,
                ..Default::default()
            };
            assets
                .sheets
                .draw(Sheet::Effects, frame, at, vec2(24.0, 24.0), pose);
        };
        for i in 0..22 {
            let up = (i as f32 / 22.0 + time * 1.9).fract();
            let sway = (up * 9.0 - time * 14.0).sin() * 4.0 * up;
            let at = feet - vec2(sway, NOZZLE + up * height);
            let wide = 0.55 + up * 0.55;
            let blue = Color::new(0.45 + up * 0.35, 0.75 + up * 0.2, 1.0, 0.85);
            puff(25 + i % 2, at, (wide, 0.9), i as f32 * 1.7, blue);
        }
        // Crown of foam and drops that rain down at the sides.
        let top = feet - vec2(0.0, NOZZLE + height);
        for i in 0..14 {
            let seed = i as f32 * 2.399;
            let fall = (time * 1.4 + seed * 0.37).fract();
            let side = seed.sin() * (20.0 + fall * 52.0);
            let at = top + vec2(side, -14.0 + fall * fall * 150.0);
            let clear = Color::new(0.75, 0.95, 1.0, 1.0 - fall);
            puff(28, at, (0.22, 0.34), 0.0, clear);
            if i % 3 == 0 {
                let at = top + vec2(seed.cos() * 20.0, (time * 11.0 + seed).sin() * 5.0);
                puff(25, at, (0.8, 0.7), seed + time * 4.0, WHITE);
            }
        }
    }
    assets.sheets.draw(
        Sheet::Decor(Skin::Planet),
        FIRST + frame_at(time, fps, DECOR_FRAMES),
        feet,
        vec2(48.0, 95.0),
        Pose {
            scale: (1.0 + swell, 1.0 - swell * 0.8),
            ..Default::default()
        },
    );
}

pub(super) fn draw_mallet(assets: &AssetManager, head: GameRect, top_y: f32, furious: bool) {
    let x = head.center().x;
    for side in [-1.0, 1.0] {
        let hook = vec2(x + side * head.w * 0.4, head.y + 4.0);
        draw_chain(assets, vec2(hook.x, top_y), hook);
    }
    assets.sheets.draw(
        Sheet::Mallet,
        furious as u32,
        vec2(x, head.bottom()),
        vec2(48.0, 58.0),
        Pose {
            scale: (head.w / 78.0, 1.0),
            ..Default::default()
        },
    );
}

/// Flying ironing board with two humming leaf rotors.
pub(super) fn draw_ironing_board(assets: &AssetManager, r: GameRect, time: f32) {
    let pose = Pose {
        scale: (r.w / 112.0, 1.0),
        ..Default::default()
    };
    let frame = 1 + frame_at(time, 24.0, 4);
    let at = vec2(r.center().x, r.y);
    assets
        .sheets
        .draw(Sheet::Planks, frame, at, vec2(72.0, 15.0), pose);
}
