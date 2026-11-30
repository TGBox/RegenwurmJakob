//! World renderer: parallax New Junk City layers, platforms, set-pieces, entities, boss, and FX.

pub mod hud;

use macroquad::prelude::*;

use crate::assets::atlas::SpriteKey;
use crate::assets::AssetManager;
use crate::game::boss::BossPhase;
use crate::game::constants::{RETRO_4_3_WIDTH, VIRTUAL_HEIGHT, VIRTUAL_WIDTH};
use crate::game::entities::{CatapultState, CompactorState, EnemyKind, PickupKind, ProjectileKind};
use crate::game::level::{HazardKind, PlatformKind, PlatformStyle};
use crate::game::math::Vec2 as GameVec2;
use crate::game::player::{Facing, PlayerAnimState};
use crate::game::GameState;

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

    let origin = state.camera.render_origin();
    let world_cam = Camera2D {
        zoom: vec2(2.0 / view_w, 2.0 / VIRTUAL_HEIGHT),
        target: vec2(origin.x + view_w * 0.5, origin.y + VIRTUAL_HEIGHT * 0.5),
        viewport: Some(viewport),
        ..Default::default()
    };

    // Background & world pass.
    set_camera(&world_cam);
    draw_parallax_background(origin, view_w, state.sim_time);
    draw_platforms(state, origin.x, view_w);
    draw_hazards(state, origin.x, view_w);
    draw_set_pieces(state, assets);
    draw_pickups(state, assets);
    draw_enemies(state, assets);
    draw_boss_and_finale(state, assets);
    draw_player(state, assets);
    draw_projectiles(state);
    draw_particles_and_texts(state, assets);

    // Screen-space HUD, flash & menu overlays inside the exact same aspect-preserving viewport.
    hud::draw_hud_and_screens(state, assets, view_w, viewport);
}

fn draw_parallax_background(origin: GameVec2, view_w: f32, time: f32) {
    // Layer 0: Toxic amber/purple junkyard sunset sky bands.
    let band_colors = [
        Color::from_rgba(32, 20, 48, 255),
        Color::from_rgba(58, 30, 68, 255),
        Color::from_rgba(98, 46, 72, 255),
        Color::from_rgba(148, 72, 60, 255),
        Color::from_rgba(182, 106, 64, 255),
    ];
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

    // Layer 1: Distant smoky factories (parallax 0.15).
    let span = 220.0;
    let scroll1 = origin.x * 0.15;
    let first1 = ((origin.x - scroll1) / span).floor() as i32 - 1;
    for k in first1..(first1 + 8) {
        let bx = origin.x + (k as f32 * span - (scroll1 % span));
        let h = 95.0 + ((k * 37).abs() % 55) as f32;
        let by = origin.y + VIRTUAL_HEIGHT - h - 55.0;
        draw_rectangle(bx, by, 140.0, h + 60.0, Color::from_rgba(44, 28, 52, 210));
        // Smokestack.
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

    // Layer 2: Mid-distant junk car piles & cranes (parallax 0.35).
    let span2 = 260.0;
    let scroll2 = origin.x * 0.35;
    let first2 = ((origin.x - scroll2) / span2).floor() as i32 - 1;
    for k in first2..(first2 + 7) {
        let bx = origin.x + (k as f32 * span2 - (scroll2 % span2));
        let by = origin.y + VIRTUAL_HEIGHT - 85.0;
        draw_rectangle(bx, by, 190.0, 90.0, Color::from_rgba(62, 42, 46, 225));
        draw_rectangle(
            bx + 18.0,
            by - 28.0,
            74.0,
            30.0,
            Color::from_rgba(78, 52, 54, 230),
        );
        draw_line(
            bx + 130.0,
            by,
            bx + 150.0,
            by - 125.0,
            3.0,
            Color::from_rgba(52, 36, 42, 220),
        );
    }
}

fn draw_platforms(state: &GameState, cam_x: f32, view_w: f32) {
    for plat in &state.level.platforms {
        if plat.rect.right() < cam_x - 40.0 || plat.rect.x > cam_x + view_w + 40.0 {
            continue;
        }
        let r = plat.rect;
        match plat.style {
            PlatformStyle::ScrapGround | PlatformStyle::BossFloor => {
                draw_rectangle(r.x, r.y, r.w, r.h, Color::from_rgba(74, 58, 52, 255));
                draw_rectangle(r.x, r.y, r.w, 12.0, Color::from_rgba(124, 96, 76, 255));
                draw_line(
                    r.x,
                    r.y,
                    r.right(),
                    r.y,
                    2.0,
                    Color::from_rgba(178, 146, 108, 255),
                );
                // Scrap panel seams.
                let mut sx = r.x + 32.0;
                while sx < r.right() {
                    draw_line(
                        sx,
                        r.y + 12.0,
                        sx,
                        r.y + 52.0,
                        1.5,
                        Color::from_rgba(52, 40, 36, 255),
                    );
                    sx += 64.0;
                }
            }
            PlatformStyle::CarPile => {
                draw_rectangle(r.x, r.y, r.w, r.h, Color::from_rgba(92, 66, 62, 255));
                draw_rectangle(
                    r.x + 6.0,
                    r.y + 6.0,
                    r.w - 12.0,
                    14.0,
                    Color::from_rgba(164, 82, 68, 255),
                );
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, Color::from_rgba(36, 24, 24, 255));
            }
            PlatformStyle::SteelGirder => {
                let col = if plat.kind == PlatformKind::OneWay {
                    Color::from_rgba(178, 134, 48, 255)
                } else {
                    Color::from_rgba(94, 106, 122, 255)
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
                        Color::from_rgba(52, 46, 36, 180),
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
        }
    }
}

fn draw_set_pieces(state: &GameState, assets: &AssetManager) {
    // Tire Stacks (squash visually on bounce!).
    for tire in &state.level.tire_stacks {
        let squash = tire.compression * 10.0;
        let r = tire.rect;
        let h = r.h - squash;
        let y = r.y + squash;
        for layer in 0..3 {
            let ly = y + (layer as f32) * (h / 3.0);
            draw_rectangle(
                r.x + (layer as f32 % 2.0) * 2.0,
                ly,
                r.w - 4.0,
                (h / 3.0) - 2.0,
                Color::from_rgba(38, 40, 48, 255),
            );
            draw_rectangle_lines(
                r.x + (layer as f32 % 2.0) * 2.0,
                ly,
                r.w - 4.0,
                (h / 3.0) - 2.0,
                1.5,
                Color::from_rgba(110, 118, 134, 255),
            );
        }
    }

    // Overhead Whip Hooks + glowing latch range ring.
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

    // Scrap Compactors.
    for comp in &state.level.compactors {
        let head = comp.current_head_rect();
        // Hydraulic piston shaft.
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
        // Hazard stripes.
        draw_rectangle(
            head.x + 4.0,
            head.bottom() - 10.0,
            head.w - 8.0,
            8.0,
            YELLOW,
        );
    }

    // Moving Crane Platforms.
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

    // Checkpoints.
    for cp in &state.level.checkpoints {
        let key = if cp.activated {
            SpriteKey::CheckpointOn
        } else {
            SpriteKey::CheckpointOff
        };
        assets.draw_sprite(key, cp.pos.x, cp.pos.y, 32.0, 48.0, false, WHITE);
    }

    // Cow & Refrigerator Catapult Set-Piece!
    let cat = &state.level.cow_catapult;
    // Wooden seesaw plank.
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
    // Pulley rope & wheel.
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
    assets.draw_sprite(
        SpriteKey::Fridge,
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
        let key = match boss.action {
            crate::game::boss::BossAction::SpitFish => SpriteKey::ChuckMouth,
            crate::game::boss::BossAction::JumpSlam => SpriteKey::ChuckSlam,
            _ => SpriteKey::ChuckIdle,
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

    // Blink during post-damage invulnerability frames.
    if p.invuln_timer > 0.0 && ((state.sim_time * 24.0) as u32).is_multiple_of(2) {
        return;
    }

    // Draw whip-swing rope attached to active hook.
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
    assets.draw_sprite(key, draw_x, draw_y, base_w, base_h, flip, WHITE);

    // Whip attack visual lash!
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

    // Muzzle flash when firing blaster.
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
