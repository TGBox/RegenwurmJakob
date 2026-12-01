//! World renderer: parallax layers (Junkyard & Hell), pseudo-3D Andy Asteroids tunnel,
//! set-pieces, entities, Chuck & Evil the Cat bosses, FX, and F8 debug hitboxes.

pub mod hud;

use macroquad::prelude::*;

use crate::assets::atlas::SpriteKey;
use crate::assets::AssetManager;
use crate::game::andy_asteroids::TunnelObstacleKind;
use crate::game::boss::{BossAction, BossKind, BossPhase};
use crate::game::constants::{RETRO_4_3_WIDTH, VIRTUAL_HEIGHT, VIRTUAL_WIDTH};
use crate::game::entities::{CatapultState, CompactorState, EnemyKind, PickupKind, ProjectileKind};
use crate::game::level::{HazardKind, PlatformKind, PlatformStyle, StageTheme};
use crate::game::math::Vec2 as GameVec2;
use crate::game::player::{Facing, PlayerAnimState};
use crate::game::{GameScreen, GameState};

/// Computes the largest centered viewport rect preserving either 4:3 or 16:9 aspect ratio.
fn compute_viewport(screen_w: f32, screen_h: f32, retro_4_3: bool) -> (f32, (i32, i32, i32, i32)) {
    let virtual_w = if retro_4_3 {
        RETRO_4_3_WIDTH
    } else {
        VIRTUAL_WIDTH
    };
    let target_aspect = virtual_w / VIRTUAL_HEIGHT;
    let screen_aspect = screen_w / screen_h.max(1.0);

    let (vp_w, vp_h) = if screen_aspect > target_aspect {
        (screen_h * target_aspect, screen_h)
    } else {
        (screen_w, screen_w / target_aspect)
    };
    let vp_x = ((screen_w - vp_w) * 0.5).round() as i32;
    let vp_y = ((screen_h - vp_h) * 0.5).round() as i32;
    (
        virtual_w,
        (vp_x, vp_y, vp_w.round() as i32, vp_h.round() as i32),
    )
}

pub fn draw_frame(state: &GameState, assets: &AssetManager) {
    clear_background(Color::from_rgba(8, 8, 14, 255));

    let sw = screen_width();
    let sh = screen_height();
    let (view_w, viewport) = compute_viewport(sw, sh, state.display.retro_4_3);

    let in_asteroids = state.screen == GameScreen::AndyAsteroids
        || (state.screen == GameScreen::Paused
            && state.paused_from_screen == GameScreen::AndyAsteroids);
    let in_snot = state.screen == GameScreen::SnotAProblem
        || (state.screen == GameScreen::Paused
            && state.paused_from_screen == GameScreen::SnotAProblem);

    if in_asteroids {
        draw_andy_asteroids(state, assets, view_w, viewport);
    } else if in_snot {
        draw_snot_a_problem(state, assets, view_w, viewport);
    } else {
        let origin = state.camera.render_origin();
        let world_cam = Camera2D {
            zoom: vec2(2.0 / view_w, 2.0 / VIRTUAL_HEIGHT),
            target: vec2(origin.x + view_w * 0.5, origin.y + VIRTUAL_HEIGHT * 0.5),
            viewport: Some(viewport),
            ..Default::default()
        };

        set_camera(&world_cam);
        draw_parallax_background(state.level.theme, origin, view_w, state.sim_time);
        draw_platforms(state, origin.x, view_w);
        draw_hazards(state, origin.x, view_w);
        draw_set_pieces(state, assets);
        draw_pickups(state, assets);
        draw_enemies(state, assets);
        draw_boss_and_finale(state, assets);
        draw_player(state, assets);
        draw_projectiles(state);
        draw_particles_and_texts(state, assets);
        draw_dark_corridor_spotlight(state, origin, view_w);
        if state.display.debug_overlay {
            draw_world_hitboxes(state);
        }
    }

    hud::draw_hud_and_screens(state, assets, view_w, viewport);
}

fn draw_andy_asteroids(
    state: &GameState,
    assets: &AssetManager,
    view_w: f32,
    viewport: (i32, i32, i32, i32),
) {
    let cam = Camera2D {
        zoom: vec2(2.0 / view_w, 2.0 / VIRTUAL_HEIGHT),
        target: vec2(view_w * 0.5, VIRTUAL_HEIGHT * 0.5),
        viewport: Some(viewport),
        ..Default::default()
    };
    set_camera(&cam);

    let race = &state.andy_race;
    let cx = view_w * 0.5;
    let cy = VIRTUAL_HEIGHT * 0.52;
    let max_rx = view_w * 0.44;
    let max_ry = VIRTUAL_HEIGHT * 0.44;

    draw_rectangle(
        0.0,
        0.0,
        view_w,
        VIRTUAL_HEIGHT,
        Color::from_rgba(12, 8, 28, 255),
    );

    // Perspective wormhole rings scrolling toward the camera.
    let ring_count = 14;
    let scroll_fract = race.tunnel_scroll.fract();
    for i in 0..ring_count {
        let z = ((i as f32 + (1.0 - scroll_fract)) / ring_count as f32).clamp(0.05, 1.0);
        let scale = 1.0 / (0.18 + z * 2.4);
        let rx = (max_rx * scale * 0.45).min(max_rx * 1.35);
        let ry = (max_ry * scale * 0.45).min(max_ry * 1.35);
        let pulse = ((state.sim_time * 4.0 + i as f32 * 0.7).sin() * 0.5 + 0.5) * 90.0;
        let col = if race.boost_timer > 0.0 {
            Color::from_rgba(80 + pulse as u8, 225, 255, 180)
        } else {
            Color::from_rgba(130 + pulse as u8, 65, 210, 170)
        };
        draw_ellipse_lines(cx, cy, rx, ry, 0.0, 2.0, col);
    }

    // Tunnel depth spokes.
    for angle_i in 0..8 {
        let ang = (angle_i as f32) * std::f32::consts::FRAC_PI_4 + state.sim_time * 0.2;
        draw_line(
            cx + ang.cos() * 24.0,
            cy + ang.sin() * 18.0,
            cx + ang.cos() * max_rx * 1.2,
            cy + ang.sin() * max_ry * 1.2,
            1.2,
            Color::from_rgba(90, 55, 150, 90),
        );
    }

    // Psy-Crow rival scooter scaled by relative distance.
    let rel = (race.psycrow_distance - race.jim_distance).clamp(-220.0, 320.0);
    if rel > -120.0 {
        let crow_scale = (1.0 - ((rel + 120.0) / 480.0)).clamp(0.28, 1.15);
        let crow_x = cx + (state.sim_time * 1.9).sin() * 65.0 * crow_scale;
        let crow_y = cy - 35.0 * crow_scale + (state.sim_time * 3.1).cos() * 18.0;
        let size = 48.0 * crow_scale;
        assets.draw_sprite(
            SpriteKey::PsyCrowShip,
            crow_x - size * 0.5,
            crow_y - size * 0.5,
            size,
            size,
            false,
            WHITE,
        );
    }

    // Depth-sorted tunnel objects (far to near).
    let mut sorted = race.objects.clone();
    sorted.sort_by(|a, b| b.z.total_cmp(&a.z));
    for obj in &sorted {
        let persp = (1.15 - obj.z).clamp(0.18, 1.15);
        let sx = cx + obj.lane_x * max_rx * persp;
        let sy = cy + obj.lane_y * max_ry * persp;
        let size = 56.0 * persp;
        let key = match obj.kind {
            TunnelObstacleKind::Asteroid => SpriteKey::Asteroid,
            TunnelObstacleKind::BoostSphere | TunnelObstacleKind::ShieldOrb => SpriteKey::BoostRing,
        };
        let tint = match obj.kind {
            TunnelObstacleKind::ShieldOrb => Color::from_rgba(120, 255, 160, 255),
            _ => WHITE,
        };
        assets.draw_sprite(
            key,
            sx - size * 0.5,
            sy - size * 0.5,
            size,
            size,
            false,
            tint,
        );
    }

    // Plasma shots traveling down the tunnel.
    for shot in &race.shots {
        let persp = (1.15 - shot.z).clamp(0.15, 1.15);
        let sx = cx + shot.lane_x * max_rx * persp;
        let sy = cy + shot.lane_y * max_ry * persp;
        draw_circle(sx, sy, 6.0 * persp, Color::from_rgba(110, 245, 255, 255));
    }

    // Jim's Pocket Rocket in foreground.
    let jx = cx + race.jim_x * max_rx * 0.88;
    let jy = cy + race.jim_y * max_ry * 0.88;
    if race.boost_timer > 0.0 {
        draw_circle(
            jx,
            jy + 22.0,
            16.0 + (state.sim_time * 35.0).sin() * 4.0,
            Color::from_rgba(90, 240, 255, 210),
        );
    }
    let rocket_tint = if race.hit_stun_timer > 0.0 {
        Color::from_rgba(255, 120, 120, 255)
    } else {
        WHITE
    };
    assets.draw_sprite(
        SpriteKey::RocketJim,
        jx - 28.0,
        jy - 28.0,
        56.0,
        56.0,
        false,
        rocket_tint,
    );
}

fn draw_snot_a_problem(
    state: &GameState,
    assets: &AssetManager,
    view_w: f32,
    viewport: (i32, i32, i32, i32),
) {
    let cam = Camera2D {
        zoom: vec2(2.0 / view_w, 2.0 / VIRTUAL_HEIGHT),
        target: vec2(view_w * 0.5, VIRTUAL_HEIGHT * 0.5),
        viewport: Some(viewport),
        ..Default::default()
    };
    set_camera(&cam);

    let duel = &state.snot_duel;
    let x_scale = view_w / VIRTUAL_WIDTH;
    let left_x = duel.left_wall_x * x_scale;
    let right_x = duel.right_wall_x * x_scale;

    // Slime chasm gradient background.
    draw_rectangle(
        0.0,
        0.0,
        view_w,
        VIRTUAL_HEIGHT,
        Color::from_rgba(24, 42, 26, 255),
    );
    draw_rectangle(
        left_x,
        0.0,
        right_x - left_x,
        VIRTUAL_HEIGHT,
        Color::from_rgba(32, 62, 42, 255),
    );

    // Jagged spike walls left & right.
    draw_rectangle(
        0.0,
        0.0,
        left_x,
        VIRTUAL_HEIGHT,
        Color::from_rgba(68, 42, 58, 255),
    );
    draw_rectangle(
        right_x,
        0.0,
        view_w - right_x,
        VIRTUAL_HEIGHT,
        Color::from_rgba(68, 42, 58, 255),
    );
    let mut sy = 20.0;
    while sy < VIRTUAL_HEIGHT - 20.0 {
        draw_triangle(
            vec2(left_x, sy),
            vec2(left_x, sy + 18.0),
            vec2(left_x + 14.0, sy + 9.0),
            Color::from_rgba(195, 210, 120, 255),
        );
        draw_triangle(
            vec2(right_x, sy),
            vec2(right_x, sy + 18.0),
            vec2(right_x - 14.0, sy + 9.0),
            Color::from_rgba(195, 210, 120, 255),
        );
        sy += 24.0;
    }

    // Elastic bungee cords from ceiling anchors.
    let jx = duel.jim_x * x_scale;
    let mx = duel.mucus_x * x_scale;
    draw_line(
        jx,
        0.0,
        jx,
        duel.jim_y - 16.0,
        3.5,
        Color::from_rgba(130, 245, 110, 255),
    );
    draw_line(
        mx,
        0.0,
        mx,
        duel.mucus_y - 18.0,
        3.5,
        Color::from_rgba(170, 255, 85, 255),
    );

    // Major Mucus & Jim.
    let mucus_tint = if duel.mucus_invuln_timer > 0.0 {
        Color::from_rgba(255, 150, 150, 255)
    } else {
        WHITE
    };
    assets.draw_sprite(
        SpriteKey::MajorMucus,
        mx - 23.0,
        duel.mucus_y - 26.0,
        46.0,
        52.0,
        jx < mx,
        mucus_tint,
    );

    let jim_tint = if duel.jim_invuln_timer > 0.0 {
        Color::from_rgba(255, 150, 150, 255)
    } else {
        WHITE
    };
    assets.draw_sprite(
        SpriteKey::JimFall,
        jx - 18.0,
        duel.jim_y - 24.0,
        36.0,
        48.0,
        mx < jx,
        jim_tint,
    );

    if duel.jim_whip_timer > 0.0 {
        let dir = if mx >= jx { 1.0 } else { -1.0 };
        draw_line(
            jx,
            duel.jim_y,
            jx + dir * 72.0,
            duel.jim_y - 6.0,
            4.0,
            Color::from_rgba(255, 165, 210, 255),
        );
    }

    // Giant Slime Monster snapping at the bottom!
    let bite_offset = if duel.monster_bite_timer > 0.0 {
        -10.0
    } else {
        (state.sim_time * 3.0).sin() * 3.0
    };
    assets.draw_sprite(
        SpriteKey::SlimeMonster,
        view_w * 0.5 - 64.0,
        duel.monster_y - 24.0 + bite_offset,
        128.0,
        54.0,
        false,
        WHITE,
    );
}

fn draw_parallax_background(theme: StageTheme, origin: GameVec2, view_w: f32, time: f32) {
    let band_colors = match theme {
        StageTheme::Junkyard => [
            Color::from_rgba(32, 20, 48, 255),
            Color::from_rgba(58, 30, 68, 255),
            Color::from_rgba(98, 46, 72, 255),
            Color::from_rgba(148, 72, 60, 255),
            Color::from_rgba(182, 106, 64, 255),
        ],
        StageTheme::Hell => [
            Color::from_rgba(24, 8, 18, 255),
            Color::from_rgba(54, 14, 26, 255),
            Color::from_rgba(98, 22, 24, 255),
            Color::from_rgba(154, 42, 24, 255),
            Color::from_rgba(208, 76, 30, 255),
        ],
        StageTheme::Underwater => [
            Color::from_rgba(8, 24, 48, 255),
            Color::from_rgba(12, 42, 74, 255),
            Color::from_rgba(18, 66, 102, 255),
            Color::from_rgba(24, 92, 128, 255),
            Color::from_rgba(32, 118, 148, 255),
        ],
        StageTheme::Laboratory => [
            Color::from_rgba(18, 24, 34, 255),
            Color::from_rgba(26, 38, 52, 255),
            Color::from_rgba(34, 54, 68, 255),
            Color::from_rgba(44, 74, 82, 255),
            Color::from_rgba(52, 96, 92, 255),
        ],
        StageTheme::PlanetSurface => [
            Color::from_rgba(16, 14, 38, 255),
            Color::from_rgba(36, 26, 68, 255),
            Color::from_rgba(72, 44, 98, 255),
            Color::from_rgba(118, 66, 118, 255),
            Color::from_rgba(154, 88, 124, 255),
        ],
        StageTheme::Buttville => [
            Color::from_rgba(30, 12, 24, 255),
            Color::from_rgba(58, 22, 34, 255),
            Color::from_rgba(92, 36, 40, 255),
            Color::from_rgba(132, 58, 42, 255),
            Color::from_rgba(168, 88, 44, 255),
        ],
    };
    let band_h = VIRTUAL_HEIGHT / band_colors.len() as f32;
    for (i, &col) in band_colors.iter().enumerate() {
        draw_rectangle(
            origin.x - 10.0,
            origin.y + i as f32 * band_h,
            view_w + 20.0,
            band_h + 2.0,
            col,
        );
    }

    // Layer 1: Distant silhouettes (factories vs jagged obsidian spires & magma falls).
    let span = 220.0;
    let scroll1 = origin.x * 0.15;
    let first1 = ((origin.x - scroll1) / span).floor() as i32 - 1;
    for k in first1..(first1 + 8) {
        let bx = origin.x + (k as f32 * span - (scroll1 % span));
        let h = 95.0 + ((k * 37).abs() % 55) as f32;
        let by = origin.y + VIRTUAL_HEIGHT - h - 55.0;
        match theme {
            StageTheme::Junkyard => {
                draw_rectangle(bx, by, 140.0, h + 60.0, Color::from_rgba(44, 28, 52, 210));
                draw_rectangle(
                    bx + 24.0,
                    by - 36.0,
                    18.0,
                    38.0,
                    Color::from_rgba(38, 24, 46, 220),
                );
                let puff_x = bx + 32.0 + (time * 18.0 + k as f32 * 9.0).sin() * 10.0;
                draw_circle(puff_x, by - 48.0, 12.0, Color::from_rgba(120, 92, 110, 90));
            }
            StageTheme::Hell => {
                draw_triangle(
                    vec2(bx, origin.y + VIRTUAL_HEIGHT),
                    vec2(bx + 130.0, origin.y + VIRTUAL_HEIGHT),
                    vec2(bx + 65.0, by - 25.0),
                    Color::from_rgba(48, 14, 22, 225),
                );
                // Distant lava fall glow.
                draw_rectangle(
                    bx + 60.0,
                    by + 15.0,
                    10.0,
                    h + 45.0,
                    Color::from_rgba(245, 110, 35, 140),
                );
            }
            StageTheme::Underwater => {
                // Distant underwater glass tube arches & rising bubbles.
                draw_rectangle(
                    bx + 20.0,
                    origin.y,
                    18.0,
                    VIRTUAL_HEIGHT,
                    Color::from_rgba(26, 86, 122, 120),
                );
                let bub_y =
                    origin.y + VIRTUAL_HEIGHT - ((time * 32.0 + k as f32 * 47.0) % VIRTUAL_HEIGHT);
                draw_circle_lines(
                    bx + 90.0,
                    bub_y,
                    7.0,
                    1.5,
                    Color::from_rgba(155, 240, 255, 140),
                );
            }
            StageTheme::Laboratory => {
                draw_rectangle(
                    bx + 14.0,
                    by,
                    96.0,
                    h + 60.0,
                    Color::from_rgba(32, 52, 68, 210),
                );
                draw_rectangle(
                    bx + 36.0,
                    by + 18.0,
                    52.0,
                    22.0,
                    Color::from_rgba(90, 235, 150, 90),
                );
            }
            StageTheme::PlanetSurface => {
                draw_circle(
                    bx + 54.0,
                    origin.y + 62.0,
                    14.0,
                    Color::from_rgba(220, 175, 255, 75),
                );
                draw_triangle(
                    vec2(bx, origin.y + VIRTUAL_HEIGHT),
                    vec2(bx + 140.0, origin.y + VIRTUAL_HEIGHT),
                    vec2(bx + 70.0, by - 18.0),
                    Color::from_rgba(48, 30, 68, 215),
                );
            }
            StageTheme::Buttville => {
                draw_circle(
                    bx + 70.0,
                    by + 26.0,
                    32.0,
                    Color::from_rgba(116, 62, 34, 165),
                );
                draw_circle_lines(
                    bx + 70.0,
                    by + 26.0,
                    22.0,
                    2.0,
                    Color::from_rgba(220, 152, 64, 120),
                );
            }
        }
    }

    // Layer 2: Mid-ground silhouettes (parallax 0.35).
    let span2 = 260.0;
    let scroll2 = origin.x * 0.35;
    let first2 = ((origin.x - scroll2) / span2).floor() as i32 - 1;
    for k in first2..(first2 + 7) {
        let bx = origin.x + (k as f32 * span2 - (scroll2 % span2));
        let by = origin.y + VIRTUAL_HEIGHT - 85.0;
        let col = match theme {
            StageTheme::Junkyard => Color::from_rgba(62, 42, 46, 225),
            StageTheme::Hell => Color::from_rgba(72, 24, 26, 230),
            StageTheme::Underwater => Color::from_rgba(18, 62, 92, 200),
            StageTheme::Laboratory => Color::from_rgba(28, 46, 58, 220),
            StageTheme::PlanetSurface => Color::from_rgba(58, 36, 78, 220),
            StageTheme::Buttville => Color::from_rgba(76, 36, 30, 225),
        };
        draw_rectangle(bx, by, 190.0, 90.0, col);
        draw_rectangle(bx + 18.0, by - 28.0, 74.0, 30.0, col);
    }
}

fn draw_platforms(state: &GameState, cam_x: f32, view_w: f32) {
    let hell = state.level.theme == StageTheme::Hell;
    for plat in &state.level.platforms {
        if plat.rect.right() < cam_x - 40.0 || plat.rect.x > cam_x + view_w + 40.0 {
            continue;
        }
        let r = plat.rect;
        match plat.style {
            PlatformStyle::ScrapGround | PlatformStyle::BossFloor => {
                let base = if hell {
                    Color::from_rgba(52, 28, 36, 255)
                } else {
                    Color::from_rgba(74, 58, 52, 255)
                };
                let cap = if hell {
                    Color::from_rgba(116, 44, 48, 255)
                } else {
                    Color::from_rgba(124, 96, 76, 255)
                };
                let rim = if hell {
                    Color::from_rgba(218, 92, 56, 255)
                } else {
                    Color::from_rgba(178, 146, 108, 255)
                };
                draw_rectangle(r.x, r.y, r.w, r.h, base);
                draw_rectangle(r.x, r.y, r.w, 12.0, cap);
                draw_line(r.x, r.y, r.right(), r.y, 2.0, rim);
            }
            PlatformStyle::CarPile => {
                let body = if hell {
                    Color::from_rgba(78, 34, 40, 255)
                } else {
                    Color::from_rgba(92, 66, 62, 255)
                };
                let top = if hell {
                    Color::from_rgba(176, 64, 46, 255)
                } else {
                    Color::from_rgba(164, 82, 68, 255)
                };
                draw_rectangle(r.x, r.y, r.w, r.h, body);
                draw_rectangle(r.x + 6.0, r.y + 6.0, r.w - 12.0, 14.0, top);
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, Color::from_rgba(32, 18, 22, 255));
            }
            PlatformStyle::SteelGirder => {
                let col = match (hell, plat.kind) {
                    (true, PlatformKind::OneWay) => Color::from_rgba(205, 95, 42, 255),
                    (true, PlatformKind::Solid) => Color::from_rgba(86, 48, 62, 255),
                    (false, PlatformKind::OneWay) => Color::from_rgba(178, 134, 48, 255),
                    (false, PlatformKind::Solid) => Color::from_rgba(94, 106, 122, 255),
                };
                draw_rectangle(r.x, r.y, r.w, r.h, col);
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.5, Color::from_rgba(28, 30, 38, 255));
                let mut gx = r.x + 12.0;
                while gx < r.right() - 8.0 {
                    draw_line(
                        gx,
                        r.y + 2.0,
                        gx + 10.0,
                        r.bottom() - 2.0,
                        1.5,
                        Color::from_rgba(52, 40, 36, 180),
                    );
                    gx += 24.0;
                }
            }
            PlatformStyle::Conveyor => {
                draw_rectangle(r.x, r.y, r.w, r.h, Color::from_rgba(62, 68, 80, 255));
                draw_rectangle(r.x, r.y, r.w, 10.0, Color::from_rgba(104, 114, 132, 255));
            }
        }
    }
}

fn draw_hazards(state: &GameState, cam_x: f32, view_w: f32) {
    for haz in &state.level.hazards {
        if haz.rect.right() < cam_x - 30.0 || haz.rect.x > cam_x + view_w + 30.0 {
            continue;
        }
        let r = haz.rect;
        match haz.kind {
            HazardKind::ElectricScrap => {
                draw_rectangle(r.x, r.y, r.w, r.h, Color::from_rgba(40, 88, 122, 220));
                let mut x = r.x;
                while x < r.right() - 12.0 {
                    let wave = ((state.sim_time * 16.0 + x * 0.1).sin()) * 5.0;
                    draw_line(
                        x,
                        r.y + 8.0 + wave,
                        x + 14.0,
                        r.y + 8.0 - wave,
                        2.0,
                        Color::from_rgba(120, 245, 255, 255),
                    );
                    x += 18.0;
                }
            }
            HazardKind::ToxicOil => {
                draw_rectangle(r.x, r.y, r.w, r.h, Color::from_rgba(58, 96, 36, 235));
                let mut x = r.x + 16.0;
                while x < r.right() - 12.0 {
                    let r_bub = 3.0 + ((state.sim_time * 4.0 + x).sin().abs()) * 4.0;
                    draw_circle(x, r.y + 6.0, r_bub, Color::from_rgba(155, 235, 70, 210));
                    x += 42.0;
                }
            }
            HazardKind::Lava => {
                draw_rectangle(r.x, r.y, r.w, r.h, Color::from_rgba(210, 58, 22, 240));
                let mut x = r.x + 14.0;
                while x < r.right() - 12.0 {
                    let r_bub = 3.5 + ((state.sim_time * 5.2 + x * 0.2).sin().abs()) * 4.5;
                    draw_circle(x, r.y + 6.0, r_bub, Color::from_rgba(255, 205, 65, 230));
                    x += 36.0;
                }
            }
            HazardKind::UnderwaterMine => {
                let mut x = r.x + 22.0;
                while x < r.right() - 12.0 {
                    let bob = (state.sim_time * 3.0 + x * 0.05).sin() * 4.0;
                    draw_circle(x, r.y + 12.0 + bob, 9.0, Color::from_rgba(52, 58, 72, 255));
                    draw_circle(
                        x - 3.0,
                        r.y + 9.0 + bob,
                        2.5,
                        Color::from_rgba(255, 85, 85, 255),
                    );
                    x += 48.0;
                }
            }
            HazardKind::AcidVat => {
                draw_rectangle(r.x, r.y, r.w, r.h, Color::from_rgba(68, 196, 48, 235));
                let mut x = r.x + 14.0;
                while x < r.right() - 12.0 {
                    let r_bub = 3.5 + ((state.sim_time * 5.0 + x * 0.15).sin().abs()) * 4.0;
                    draw_circle(x, r.y + 6.0, r_bub, Color::from_rgba(195, 255, 110, 235));
                    x += 34.0;
                }
            }
            HazardKind::MeteorCrater => {
                draw_rectangle(r.x, r.y, r.w, r.h, Color::from_rgba(95, 36, 78, 235));
                let mut x = r.x + 10.0;
                while x < r.right() - 10.0 {
                    draw_triangle(
                        vec2(x, r.y + 8.0),
                        vec2(x + 12.0, r.y + 8.0),
                        vec2(x + 6.0, r.y - 6.0),
                        Color::from_rgba(255, 118, 92, 240),
                    );
                    x += 22.0;
                }
            }
            HazardKind::HiveThorns => {
                draw_rectangle(r.x, r.y, r.w, r.h, Color::from_rgba(128, 76, 32, 240));
                let mut x = r.x + 8.0;
                while x < r.right() - 10.0 {
                    draw_triangle(
                        vec2(x, r.y + 10.0),
                        vec2(x + 12.0, r.y + 10.0),
                        vec2(x + 6.0, r.y - 8.0),
                        Color::from_rgba(235, 185, 62, 255),
                    );
                    x += 18.0;
                }
            }
        }
    }
}

fn draw_set_pieces(state: &GameState, assets: &AssetManager) {
    let hell = state.level.theme == StageTheme::Hell;

    for tire in &state.level.tire_stacks {
        let squash = tire.compression * 10.0;
        let r = tire.rect;
        let h = r.h - squash;
        let y = r.y + squash;
        for layer in 0..3 {
            let ly = y + (layer as f32) * (h / 3.0);
            let fill = if hell {
                Color::from_rgba(110, 42, 32, 255)
            } else {
                Color::from_rgba(38, 40, 48, 255)
            };
            let border = if hell {
                Color::from_rgba(235, 130, 55, 255)
            } else {
                Color::from_rgba(110, 118, 134, 255)
            };
            draw_rectangle(
                r.x + (layer as f32 % 2.0) * 2.0,
                ly,
                r.w - 4.0,
                (h / 3.0) - 2.0,
                fill,
            );
            draw_rectangle_lines(
                r.x + (layer as f32 % 2.0) * 2.0,
                ly,
                r.w - 4.0,
                (h / 3.0) - 2.0,
                1.5,
                border,
            );
        }
    }

    for hook in &state.level.whip_hooks {
        draw_line(
            hook.pos.x,
            hook.pos.y - 110.0,
            hook.pos.x,
            hook.pos.y,
            2.5,
            Color::from_rgba(120, 130, 145, 255),
        );
        if hook.active_highlight > 0.0 {
            draw_circle_lines(
                hook.pos.x,
                hook.pos.y + 6.0,
                18.0 + (state.sim_time * 8.0).sin() * 2.0,
                2.0,
                Color::from_rgba(255, 145, 210, (hook.active_highlight * 230.0) as u8),
            );
            if state.player.swing.is_none() {
                assets.font.draw_centered_shadow(
                    "E",
                    hook.pos.x,
                    hook.pos.y - 20.0,
                    1.1,
                    Color::from_rgba(255, 235, 110, 255),
                );
            }
        }
        assets.draw_sprite(
            SpriteKey::Hook,
            hook.pos.x - 12.0,
            hook.pos.y - 6.0,
            24.0,
            28.0,
            false,
            WHITE,
        );
    }

    for comp in &state.level.compactors {
        let head = comp.current_head_rect();
        let shaft_h = (head.y - (comp.base_rect.y - 26.0)).max(8.0);
        draw_rectangle(
            head.x + head.w * 0.35,
            comp.base_rect.y - 26.0,
            head.w * 0.3,
            shaft_h,
            Color::from_rgba(125, 132, 144, 255),
        );
        let head_col = if comp.state == CompactorState::Telegraph {
            Color::from_rgba(235, 175, 55, 255)
        } else {
            Color::from_rgba(148, 86, 62, 255)
        };
        draw_rectangle(head.x, head.y, head.w, head.h, head_col);
        draw_rectangle_lines(head.x, head.y, head.w, head.h, 2.0, BLACK);
        draw_rectangle(
            head.x + 4.0,
            head.bottom() - 10.0,
            head.w - 8.0,
            8.0,
            YELLOW,
        );
    }

    for mp in &state.level.moving_platforms {
        let r = mp.rect();
        draw_line(
            r.center().x,
            r.y - 160.0,
            r.center().x,
            r.y,
            2.0,
            Color::from_rgba(130, 140, 155, 220),
        );
        draw_rectangle(r.x, r.y, r.w, r.h, Color::from_rgba(210, 150, 50, 255));
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, Color::from_rgba(32, 24, 18, 255));
    }

    for cp in &state.level.checkpoints {
        let key = if cp.activated {
            SpriteKey::CheckpointOn
        } else {
            SpriteKey::CheckpointOff
        };
        assets.draw_sprite(key, cp.pos.x, cp.pos.y, 32.0, 48.0, false, WHITE);
    }

    for dock in &state.level.submarine_docks {
        let col = if dock.enter {
            Color::from_rgba(235, 195, 55, 220)
        } else {
            Color::from_rgba(95, 240, 155, 220)
        };
        draw_rectangle_lines(dock.rect.x, dock.rect.y, dock.rect.w, dock.rect.h, 2.5, col);
        assets.draw_sprite(
            SpriteKey::Submarine,
            dock.rect.x + 6.0,
            dock.rect.y + 12.0,
            44.0,
            40.0,
            false,
            if dock.used {
                Color::from_rgba(120, 120, 120, 150)
            } else {
                WHITE
            },
        );
    }

    for st in &state.level.air_stations {
        assets.draw_sprite(
            SpriteKey::AirStation,
            st.rect.x,
            st.rect.y,
            st.rect.w,
            st.rect.h,
            false,
            WHITE,
        );
    }

    for dock in &state.level.hamster_mounts {
        assets.draw_sprite(
            SpriteKey::HamsterMount,
            dock.rect.x,
            dock.rect.y + 6.0,
            48.0,
            36.0,
            false,
            if dock.used {
                Color::from_rgba(120, 120, 120, 140)
            } else {
                WHITE
            },
        );
    }

    if let Some((_, house_x)) = state.level.peter_spawn {
        assets.draw_sprite(
            SpriteKey::DogHouse,
            house_x,
            860.0 - 52.0,
            56.0,
            52.0,
            false,
            WHITE,
        );
    }

    if let Some(peter) = &state.peter_puppy {
        let key = if peter.monster_timer > 0.0 {
            SpriteKey::PeterMonster
        } else {
            SpriteKey::PeterPuppy
        };
        let (pw, ph) = if peter.monster_timer > 0.0 {
            (40.0, 36.0)
        } else {
            (32.0, 28.0)
        };
        assets.draw_sprite(
            key,
            peter.pos.x,
            peter.pos.y + (peter.size.y - ph),
            pw,
            ph,
            peter.vel.x < 0.0,
            WHITE,
        );
    }

    // Cow & Fridge (or Hell-Bell in Level 2) Catapult!
    let cat = &state.level.cow_catapult;
    let tilt = if cat.state == CatapultState::Ready {
        0.0
    } else {
        -12.0
    };
    draw_line(
        cat.seesaw_pos.x - 16.0,
        cat.seesaw_pos.y + tilt,
        cat.seesaw_pos.x + 112.0,
        cat.seesaw_pos.y - tilt,
        7.0,
        Color::from_rgba(168, 108, 56, 255),
    );
    draw_triangle(
        vec2(cat.seesaw_pos.x + 36.0, cat.seesaw_pos.y + 18.0),
        vec2(cat.seesaw_pos.x + 58.0, cat.seesaw_pos.y + 18.0),
        vec2(cat.seesaw_pos.x + 47.0, cat.seesaw_pos.y),
        Color::from_rgba(120, 74, 40, 255),
    );
    if cat.state == CatapultState::Ready {
        draw_line(
            cat.pulley_rect.center().x,
            cat.pulley_rect.center().y,
            cat.fridge_pos.x + 16.0,
            cat.fridge_pos.y,
            2.0,
            Color::from_rgba(210, 195, 155, 255),
        );
    }
    draw_circle(
        cat.pulley_rect.center().x,
        cat.pulley_rect.center().y,
        14.0,
        if cat.state == CatapultState::Ready {
            Color::from_rgba(245, 195, 55, 255)
        } else {
            Color::from_rgba(120, 120, 130, 255)
        },
    );
    let weight_key = if hell {
        SpriteKey::HellBell
    } else {
        SpriteKey::Fridge
    };
    assets.draw_sprite(
        weight_key,
        cat.fridge_pos.x,
        cat.fridge_pos.y,
        32.0,
        42.0,
        false,
        WHITE,
    );
    if cat.state != CatapultState::CowInOrbit {
        if let Some(drawable) = assets.sprites.get(&SpriteKey::Cow) {
            draw_texture_ex(
                &drawable.texture,
                cat.cow_pos.x,
                cat.cow_pos.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(48.0, 36.0)),
                    source: drawable.source,
                    rotation: cat.cow_angle,
                    ..Default::default()
                },
            );
        }
    }
}

fn draw_pickups(state: &GameState, assets: &AssetManager) {
    for p in &state.level.pickups {
        if p.collected {
            continue;
        }
        let bob_y = (p.bob_phase).sin() * 4.0;
        let (key, size) = match p.kind {
            PickupKind::Atom => (SpriteKey::Atom, 20.0),
            PickupKind::SuperAtom => (SpriteKey::SuperAtom, 24.0),
            PickupKind::PlasmaCell => (SpriteKey::PlasmaCell, 22.0),
            PickupKind::MegaPlasmaPack => (SpriteKey::MegaPack, 22.0),
            PickupKind::ExtraLife => (SpriteKey::ExtraLife, 24.0),
        };
        assets.draw_sprite(
            key,
            p.pos.x - size * 0.5,
            p.pos.y - size * 0.5 + bob_y,
            size,
            size,
            false,
            WHITE,
        );
    }
}

fn draw_enemies(state: &GameState, assets: &AssetManager) {
    for enemy in &state.level.enemies {
        if !enemy.alive {
            continue;
        }
        let flip = enemy.facing == Facing::Left;
        let tint = if enemy.flash_timer > 0.0 {
            Color::from_rgba(255, 160, 160, 255)
        } else {
            WHITE
        };
        let frame_even = ((state.sim_time * 8.0) as u32).is_multiple_of(2);
        let key = match enemy.kind {
            EnemyKind::PsychoCrow => {
                if frame_even {
                    SpriteKey::Crow1
                } else {
                    SpriteKey::Crow2
                }
            }
            EnemyKind::GuardDog => {
                if frame_even {
                    SpriteKey::Dog1
                } else {
                    SpriteKey::Dog2
                }
            }
            EnemyKind::RollingTire => SpriteKey::Tire,
            EnemyKind::Snowman => SpriteKey::Snowman,
            EnemyKind::DemonImp => {
                if frame_even {
                    SpriteKey::DemonImp1
                } else {
                    SpriteKey::DemonImp2
                }
            }
            EnemyKind::TubeFish => {
                if frame_even {
                    SpriteKey::TubeFish1
                } else {
                    SpriteKey::TubeFish2
                }
            }
            EnemyKind::LabMutant => SpriteKey::LabMutant,
            EnemyKind::Eyeball => SpriteKey::Eyeball,
            EnemyKind::HiveWasp => SpriteKey::HiveWasp,
        };
        assets.draw_sprite(
            key,
            enemy.pos.x,
            enemy.pos.y,
            enemy.size.x,
            enemy.size.y,
            flip,
            tint,
        );
    }
}

fn draw_boss_and_finale(state: &GameState, assets: &AssetManager) {
    let boss = &state.boss;
    if boss.phase != BossPhase::Defeated || boss.defeat_timer > 0.0 {
        let key = match boss.kind {
            BossKind::Chuck => match boss.action {
                BossAction::SpitFish => SpriteKey::ChuckMouth,
                BossAction::JumpSlam => SpriteKey::ChuckSlam,
                _ => SpriteKey::ChuckIdle,
            },
            BossKind::EvilTheCat => match boss.action {
                BossAction::SpitFish | BossAction::FlameDash => SpriteKey::EvilCatAttack,
                BossAction::JumpSlam => SpriteKey::EvilCatLeap,
                _ => SpriteKey::EvilCatIdle,
            },
            BossKind::MechaFeline => match boss.action {
                BossAction::SpitFish | BossAction::FlameDash | BossAction::JumpSlam => {
                    SpriteKey::MechaCatAttack
                }
                _ => SpriteKey::MechaCatIdle,
            },
            BossKind::ProfessorChicken => SpriteKey::ProfessorChicken,
            BossKind::QueenSlugForAButt => SpriteKey::QueenSlug,
        };
        let tint = if boss.flash_timer > 0.0 {
            Color::from_rgba(255, 130, 130, 255)
        } else {
            WHITE
        };
        assets.draw_sprite(
            key,
            boss.pos.x,
            boss.pos.y,
            boss.size.x,
            boss.size.y,
            boss.facing == Facing::Left,
            tint,
        );
        if boss.kind == BossKind::MechaFeline {
            // Bob the Killer Goldfish floating menacingly beside the Mecha-Feline arena!
            let bob_y = (state.sim_time * 3.0).sin() * 6.0;
            assets.draw_sprite(
                SpriteKey::GoldfishBob,
                boss.arena_max_x - 54.0,
                boss.floor_y - 175.0 + bob_y,
                34.0,
                34.0,
                true,
                WHITE,
            );
        }
    }

    if state.cow_finale.active {
        assets.draw_sprite(
            SpriteKey::Cow,
            state.cow_finale.pos.x,
            state.cow_finale.pos.y,
            52.0,
            38.0,
            false,
            WHITE,
        );
    }
}

fn draw_player(state: &GameState, assets: &AssetManager) {
    let p = &state.player;

    if p.invuln_timer > 0.0 && ((state.sim_time * 24.0) as u32).is_multiple_of(2) {
        return;
    }

    if let Some(swing) = p.swing {
        let hook_pos = state.level.whip_hooks[swing.hook_index].pos;
        let hand = p.center();
        draw_line(
            hook_pos.x,
            hook_pos.y + 6.0,
            hand.x,
            hand.y - 12.0,
            3.5,
            Color::from_rgba(248, 150, 180, 255),
        );
    }

    let flip = p.facing == Facing::Left;
    if p.in_submarine {
        let dir_sign = p.facing.sign();
        draw_triangle(
            vec2(p.center().x + dir_sign * 18.0, p.center().y),
            vec2(p.center().x + dir_sign * 92.0, p.center().y - 26.0),
            vec2(p.center().x + dir_sign * 92.0, p.center().y + 26.0),
            Color::from_rgba(255, 245, 160, 48),
        );
        assets.draw_sprite(
            SpriteKey::Submarine,
            p.center().x - 24.0,
            p.center().y - 22.0,
            48.0,
            44.0,
            flip,
            WHITE,
        );
        return;
    }

    let frame_even = ((p.anim_time * 10.0) as u32).is_multiple_of(2);
    let key = match p.anim_state {
        PlayerAnimState::Idle | PlayerAnimState::Dead => SpriteKey::JimIdle,
        PlayerAnimState::Run => {
            if frame_even {
                SpriteKey::JimRun1
            } else {
                SpriteKey::JimRun2
            }
        }
        PlayerAnimState::Jump => SpriteKey::JimJump,
        PlayerAnimState::Fall => SpriteKey::JimFall,
        PlayerAnimState::Helicopter => {
            if ((p.anim_time * 18.0) as u32).is_multiple_of(2) {
                SpriteKey::JimHeli1
            } else {
                SpriteKey::JimHeli2
            }
        }
        PlayerAnimState::Crouch => SpriteKey::JimCrouch,
        PlayerAnimState::Whip | PlayerAnimState::WhipSwing => SpriteKey::JimWhip,
        PlayerAnimState::Hurt => SpriteKey::JimHurt,
    };

    let base_w = 36.0 * p.scale_x;
    let base_h = 48.0 * p.scale_y;
    let draw_x = p.center().x - base_w * 0.5;
    let draw_y = p.hitbox().bottom() - base_h;
    if p.on_hamster {
        assets.draw_sprite(
            SpriteKey::HamsterMount,
            p.center().x - 24.0,
            p.hitbox().bottom() - 32.0,
            48.0,
            34.0,
            flip,
            WHITE,
        );
        assets.draw_sprite(key, draw_x, draw_y - 14.0, base_w, base_h, flip, WHITE);
    } else {
        assets.draw_sprite(key, draw_x, draw_y, base_w, base_h, flip, WHITE);
    }

    if let Some(whip_box) = p.whip_hitbox() {
        let start_x = if p.facing == Facing::Right {
            whip_box.x
        } else {
            whip_box.right()
        };
        let end_x = if p.facing == Facing::Right {
            whip_box.right()
        } else {
            whip_box.x
        };
        let mid_y = whip_box.center().y;
        draw_line(
            start_x,
            mid_y,
            (start_x + end_x) * 0.5,
            mid_y - 7.0,
            5.0,
            Color::from_rgba(250, 150, 180, 255),
        );
        draw_line(
            (start_x + end_x) * 0.5,
            mid_y - 7.0,
            end_x,
            mid_y + 2.0,
            3.5,
            Color::from_rgba(255, 220, 235, 255),
        );
        draw_circle(
            end_x,
            mid_y + 2.0,
            4.5,
            Color::from_rgba(255, 240, 140, 255),
        );
    }

    if p.muzzle_flash_timer > 0.0 {
        let m = p.muzzle_position();
        draw_circle(m.x, m.y, 7.0, Color::from_rgba(120, 245, 255, 220));
        draw_circle(m.x, m.y, 3.5, WHITE);
    }
}

fn draw_projectiles(state: &GameState) {
    for proj in &state.projectiles {
        match proj.kind {
            ProjectileKind::Plasma => {
                draw_circle(
                    proj.pos.x,
                    proj.pos.y,
                    proj.radius + 2.0,
                    Color::from_rgba(40, 180, 255, 160),
                );
                draw_circle(
                    proj.pos.x,
                    proj.pos.y,
                    proj.radius,
                    Color::from_rgba(160, 250, 255, 255),
                );
            }
            ProjectileKind::MegaPlasma => {
                draw_circle(
                    proj.pos.x,
                    proj.pos.y,
                    proj.radius + 4.0,
                    Color::from_rgba(255, 120, 35, 175),
                );
                draw_circle(
                    proj.pos.x,
                    proj.pos.y,
                    proj.radius,
                    Color::from_rgba(255, 235, 110, 255),
                );
            }
            ProjectileKind::ChuckFish => {
                draw_circle(
                    proj.pos.x,
                    proj.pos.y,
                    proj.radius,
                    Color::from_rgba(110, 220, 145, 255),
                );
                draw_circle(proj.pos.x + 3.0, proj.pos.y - 2.0, 3.0, WHITE);
            }
            ProjectileKind::CrowScrap => {
                draw_circle(
                    proj.pos.x,
                    proj.pos.y,
                    proj.radius,
                    Color::from_rgba(52, 54, 66, 255),
                );
                draw_circle(
                    proj.pos.x,
                    proj.pos.y,
                    5.0,
                    Color::from_rgba(150, 158, 174, 255),
                );
            }
            ProjectileKind::Shockwave => {
                draw_rectangle(
                    proj.pos.x - 10.0,
                    proj.pos.y - 8.0,
                    20.0,
                    16.0,
                    Color::from_rgba(255, 195, 55, 235),
                );
            }
            ProjectileKind::Fireball => {
                draw_circle(
                    proj.pos.x,
                    proj.pos.y,
                    proj.radius + 3.0,
                    Color::from_rgba(255, 85, 25, 190),
                );
                draw_circle(
                    proj.pos.x,
                    proj.pos.y,
                    proj.radius,
                    Color::from_rgba(255, 220, 80, 255),
                );
            }
            ProjectileKind::Torpedo => {
                draw_rectangle(
                    proj.pos.x - 10.0,
                    proj.pos.y - 4.0,
                    20.0,
                    8.0,
                    Color::from_rgba(245, 95, 75, 255),
                );
                draw_circle(
                    proj.pos.x,
                    proj.pos.y,
                    4.0,
                    Color::from_rgba(255, 235, 130, 255),
                );
            }
            ProjectileKind::AcidBlob => {
                draw_circle(
                    proj.pos.x,
                    proj.pos.y,
                    proj.radius + 2.0,
                    Color::from_rgba(95, 235, 70, 210),
                );
                draw_circle(
                    proj.pos.x - 2.0,
                    proj.pos.y - 2.0,
                    proj.radius * 0.45,
                    Color::from_rgba(220, 255, 150, 255),
                );
            }
        }
    }
}

fn draw_particles_and_texts(state: &GameState, assets: &AssetManager) {
    for pt in &state.effects.particles {
        let alpha = ((pt.lifetime / pt.max_lifetime).clamp(0.0, 1.0) * 255.0) as u8;
        let col = Color::from_rgba(pt.color_rgb[0], pt.color_rgb[1], pt.color_rgb[2], alpha);
        draw_rectangle(
            pt.pos.x - pt.size * 0.5,
            pt.pos.y - pt.size * 0.5,
            pt.size,
            pt.size,
            col,
        );
    }

    for ft in &state.effects.floating_texts {
        let alpha = ((ft.lifetime / ft.max_lifetime).clamp(0.0, 1.0) * 255.0) as u8;
        let col = Color::from_rgba(ft.color_rgb[0], ft.color_rgb[1], ft.color_rgb[2], alpha);
        assets
            .font
            .draw_centered_shadow(&ft.text, ft.pos.x, ft.pos.y, 1.15, col);
    }
}

fn draw_dark_corridor_spotlight(state: &GameState, origin: GameVec2, view_w: f32) {
    let px = state.player.center().x;
    let py = state.player.center().y;
    let in_dark = state
        .level
        .dark_zones
        .iter()
        .any(|&(min_x, max_x)| px >= min_x && px <= max_x);
    if !in_dark {
        return;
    }

    let spot_r = 98.0;
    let sx0 = origin.x;
    let sy0 = origin.y;
    let dark = Color::from_rgba(6, 10, 18, 215);
    let left_w = (px - spot_r - sx0).max(0.0);
    let right_x = (px + spot_r).min(sx0 + view_w);
    let right_w = ((sx0 + view_w) - right_x).max(0.0);
    let top_h = (py - spot_r - sy0).max(0.0);
    let bot_y = (py + spot_r).min(sy0 + VIRTUAL_HEIGHT);
    let bot_h = ((sy0 + VIRTUAL_HEIGHT) - bot_y).max(0.0);

    if left_w > 0.0 {
        draw_rectangle(sx0, sy0, left_w, VIRTUAL_HEIGHT, dark);
    }
    if right_w > 0.0 {
        draw_rectangle(right_x, sy0, right_w, VIRTUAL_HEIGHT, dark);
    }
    if top_h > 0.0 {
        draw_rectangle(px - spot_r, sy0, spot_r * 2.0, top_h, dark);
    }
    if bot_h > 0.0 {
        draw_rectangle(px - spot_r, bot_y, spot_r * 2.0, bot_h, dark);
    }
    draw_circle_lines(px, py, spot_r, 3.0, Color::from_rgba(180, 240, 255, 110));
}

fn draw_world_hitboxes(state: &GameState) {
    let pb = state.player.hitbox();
    draw_rectangle_lines(pb.x, pb.y, pb.w, pb.h, 1.5, GREEN);
    if let Some(wb) = state.player.whip_hitbox() {
        draw_rectangle_lines(wb.x, wb.y, wb.w, wb.h, 1.5, MAGENTA);
    }
    for e in &state.level.enemies {
        if e.alive {
            let eb = e.bounds();
            draw_rectangle_lines(eb.x, eb.y, eb.w, eb.h, 1.5, RED);
        }
    }
    if state.boss.active && state.boss.phase != BossPhase::Defeated {
        let bb = state.boss.bounds();
        draw_rectangle_lines(bb.x, bb.y, bb.w, bb.h, 1.5, ORANGE);
    }
}
