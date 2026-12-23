//! Actor layer: pickups, enemies, bosses, player, projectiles and particles.

use super::*;
pub(super) fn draw_pickups(state: &GameState, assets: &AssetManager) {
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

pub(super) fn draw_enemies(state: &GameState, assets: &AssetManager) {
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
            EnemyKind::MoldSpore => {
                draw_mold_spore(enemy, enemy.flash_timer > 0.0, state.sim_time);
                continue;
            }
            EnemyKind::Woodlouse => {
                draw_woodlouse(enemy, enemy.flash_timer > 0.0, state.sim_time);
                continue;
            }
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

pub(super) fn draw_boss_and_finale(state: &GameState, assets: &AssetManager) {
    let boss = &state.boss;
    if boss.kind == BossKind::TuberKing {
        if boss.phase != BossPhase::Defeated || boss.defeat_timer > 0.0 {
            if boss.burrow_depth <= 0.0 {
                draw_tuber_king(boss, boss.flash_timer > 0.0, state.sim_time);
            }
            draw_tuber_mound(boss, state.sim_time);
        }
        return;
    }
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
            BossKind::TuberKing => return,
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

pub(super) fn draw_player(state: &GameState, assets: &AssetManager) {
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

pub(super) fn draw_projectiles(state: &GameState) {
    for proj in &state.projectiles {
        match proj.kind {
            ProjectileKind::Spore => draw_spore(proj.pos, proj.radius, proj.lifetime),
            ProjectileKind::Sprout => draw_sprout(proj.pos, proj.radius, state.sim_time),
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

/// Draws particles and floating texts of any effects state in world space.
pub(super) fn draw_effects(effects: &EffectsState, assets: &AssetManager) {
    for pt in &effects.particles {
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

    for ft in &effects.floating_texts {
        let alpha = ((ft.lifetime / ft.max_lifetime).clamp(0.0, 1.0) * 255.0) as u8;
        let col = Color::from_rgba(ft.color_rgb[0], ft.color_rgb[1], ft.color_rgb[2], alpha);
        assets
            .font
            .draw_centered_shadow(&ft.text, ft.pos.x, ft.pos.y, 1.15, col);
    }
}

/// Draws the best-time ghost as an abstract translucent wisp with a short trail.
pub(super) fn draw_ghost(state: &GameState) {
    if state.display.hide_ghost {
        return;
    }
    let Some(track) = &state.ghost_playback else {
        return;
    };
    let w = crate::game::constants::PLAYER_WIDTH;
    let h = crate::game::constants::PLAYER_HEIGHT;
    for i in (0..5).rev() {
        let t = state.elapsed_time - i as f32 * 0.06;
        let Some(p) = track.position_at(t) else {
            continue;
        };
        let fade = 1.0 - i as f32 / 5.0;
        let cx = p.x + w * 0.5;
        let cy = p.y + h * 0.5;
        let pulse = 1.0 + (state.sim_time * 6.0).sin() * 0.06;
        let alpha = (90.0 * fade) as u8;
        draw_ellipse(
            cx,
            cy,
            w * 0.55 * pulse,
            h * 0.5 * pulse,
            0.0,
            Color::from_rgba(150, 220, 255, alpha / 2),
        );
        if i == 0 {
            draw_ellipse_lines(
                cx,
                cy,
                w * 0.55 * pulse,
                h * 0.5 * pulse,
                0.0,
                1.5,
                Color::from_rgba(200, 245, 255, 170),
            );
            draw_circle(
                cx - 4.0,
                cy - 8.0,
                2.0,
                Color::from_rgba(235, 250, 255, 200),
            );
            draw_circle(
                cx + 4.0,
                cy - 8.0,
                2.0,
                Color::from_rgba(235, 250, 255, 200),
            );
        }
    }
}

/// Draws a burrowing boss behind the level geometry so the floor occludes its buried part.
pub(super) fn draw_buried_boss(state: &GameState) {
    let boss = &state.boss;
    if boss.kind == BossKind::TuberKing && boss.burrow_depth > 0.0 {
        draw_tuber_king(boss, boss.flash_timer > 0.0, state.sim_time);
    }
}
