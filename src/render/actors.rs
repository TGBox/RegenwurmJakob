//! Actor layer: pickups, enemies, bosses, player, projectiles and particles.

use super::*;
use crate::assets::sheets::{Pose, Sheet};
use crate::game::entities::SHOT_WINDUP;
use crate::game::terrain::{lift_at, tilt_at, walks_on_hills};
pub(super) fn draw_pickups(state: &GameState, assets: &AssetManager) {
    for p in &state.level.pickups {
        if p.collected {
            continue;
        }
        let bob_y = (p.bob_phase).sin() * 4.0;
        if p.kind == PickupKind::ExtraLife {
            let at = vec2(p.pos.x, p.pos.y + bob_y);
            let pose = Pose {
                scale: (0.8, 0.8),
                ..Default::default()
            };
            assets
                .sheets
                .draw(Sheet::HeroHead, 1, at, vec2(26.0, 24.0), pose);
            continue;
        }
        let (frame, scale) = match p.kind {
            PickupKind::Atom => (27, 0.32),
            PickupKind::SuperAtom => (28, 0.42),
            PickupKind::PlasmaCell => (29, 0.42),
            PickupKind::MegaPlasmaPack | PickupKind::ExtraLife => (30, 0.42),
        };
        draw_special(
            assets,
            frame,
            vec2(p.pos.x, p.pos.y + bob_y),
            CENTER,
            Pose {
                scale: (scale, scale),
                ..Default::default()
            },
        );
    }
}

pub(super) fn draw_enemies(state: &GameState, assets: &AssetManager) {
    for enemy in &state.level.enemies {
        if !enemy.alive && enemy.tumble <= 0.0 {
            continue;
        }
        draw_animated_enemy(state, enemy, assets);
    }
}

/// Picture of the action an enemy is in: 0 winding up, 1 and 2 attacking, 3 being hit.
fn enemy_action(enemy: &Enemy, distance: f32, time: f32) -> Option<u32> {
    if enemy.flash_timer > 0.0 || !enemy.alive {
        return Some(3);
    }
    if let Some((range, pause)) = enemy.shot_timing() {
        return if enemy.attack_cooldown > pause - 0.28 {
            Some(1)
        } else if enemy.attack_cooldown <= SHOT_WINDUP && distance < range {
            Some(0)
        } else {
            None
        };
    }
    let snapping = match enemy.kind {
        EnemyKind::PsychoCrow | EnemyKind::DemonImp => enemy.aggro,
        EnemyKind::TubeFish | EnemyKind::HiveWasp => distance < 120.0,
        EnemyKind::GuardDog | EnemyKind::LabMutant => distance < 85.0,
        _ => false,
    };
    snapping.then(|| 1 + (time * 9.0) as u32 % 2)
}

/// All enemies share one sheet with eight frames each, looking to the right.
fn draw_animated_enemy(state: &GameState, enemy: &Enemy, assets: &AssetManager) {
    let tint = if enemy.flash_timer > 0.0 {
        Color::from_rgba(255, 160, 160, 255)
    } else {
        WHITE
    };
    let b = enemy.bounds();
    let time = state.sim_time + enemy.id as f32 * 0.37;
    let ground = vec2(b.center().x, b.bottom());
    let middle = vec2(b.center().x, b.center().y);
    let looped = |kind: u32, fps: f32| (kind, (time * fps * 2.0) as u32 % 8);
    // Steps and rolls follow the distance, so nothing slides over the ground.
    let rolling = |kind: u32, step: f32| {
        let distance = enemy.pos.x * enemy.facing.sign() / step;
        (kind, distance.rem_euclid(8.0) as u32 % 8)
    };
    // Place on the sheet and picture of the loop.
    let (kind, step) = match enemy.kind {
        EnemyKind::Snowman => looped(0, 8.0),
        EnemyKind::DemonImp => looped(1, 14.0),
        EnemyKind::TubeFish => looped(2, 10.0),
        EnemyKind::LabMutant => looped(3, 9.0),
        EnemyKind::Eyeball => looped(4, 9.0),
        EnemyKind::HiveWasp => looped(5, 20.0),
        EnemyKind::MoldSpore => looped(6, 5.0),
        EnemyKind::Woodlouse if enemy.is_curled() => looped(8, 16.0),
        EnemyKind::Woodlouse => looped(7, 14.0),
        EnemyKind::PsychoCrow => looped(9, 13.0),
        EnemyKind::GuardDog => rolling(10, 6.0),
        EnemyKind::RollingTire => rolling(11, 15.5),
    };
    let on_ground = matches!(
        enemy.kind,
        EnemyKind::Snowman
            | EnemyKind::LabMutant
            | EnemyKind::Woodlouse
            | EnemyKind::GuardDog
            | EnemyKind::RollingTire
    );
    let distance = enemy.center().distance(state.player.center());
    // Actions stand on their own sheet with bigger cells, four pictures for each kind.
    let (sheet, frame, border) = match enemy_action(enemy, distance, time) {
        Some(action) => (Sheet::MobActs, kind * 4 + action, 8.0),
        None => (Sheet::Mobs, kind * 8 + step, 0.0),
    };
    let (at, anchor) = if on_ground {
        (ground, vec2(40.0 + border, 74.0 + border))
    } else {
        (middle, vec2(40.0 + border, 42.0 + border))
    };
    // Defeated enemies stretch, spin and fall out of the picture.
    let gone = if enemy.alive {
        0.0
    } else {
        1.0 - enemy.tumble / TUMBLE_TIME
    };
    let slope = if enemy.alive && walks_on_hills(enemy.kind) {
        tilt_at(&state.hills, GameVec2::new(ground.x, ground.y)) * 0.8
    } else {
        0.0
    };
    let wobble = (gone * 40.0).sin() * 0.25 * f32::from(!enemy.alive);
    let pose = Pose {
        flip: enemy.facing == Facing::Left,
        tint,
        rotation: slope - enemy.facing.sign() * gone * 9.0,
        scale: (1.0 + wobble, 1.0 - wobble),
    };
    let (at, anchor) = if enemy.alive {
        (at, anchor)
    } else {
        (middle, vec2(40.0 + border, 40.0 + border))
    };
    assets.sheets.draw(sheet, frame, at, anchor, pose);
}

pub(super) fn draw_boss_and_finale(state: &GameState, assets: &AssetManager) {
    let boss = &state.boss;
    if boss.phase != BossPhase::Defeated || boss.defeat_timer > 0.0 {
        // While burrowed it has already been drawn behind the floor.
        if boss.burrow_depth <= 0.0 {
            draw_boss(state, assets);
        }
        if boss.kind == BossKind::TuberKing {
            draw_tuber_mound(boss, assets, state.sim_time);
        }
        if boss.kind == BossKind::MechaFeline {
            // Kevin, the angry bar of soap, cheers the admiral on.
            let bob_y = (state.sim_time * 3.0).sin() * 6.0;
            let at = vec2(boss.arena_max_x - 40.0, boss.floor_y - 160.0 + bob_y);
            let pose = Pose {
                flip: true,
                scale: (0.7, 0.7),
                ..Default::default()
            };
            let frame = 14 + (state.sim_time * 6.0) as u32 % 2;
            draw_special(assets, frame, at, CENTER, pose);
        }
    }

    if state.cow_finale.active {
        let spin = if state.cow_finale.landed {
            0.0
        } else {
            state.sim_time * 9.0
        };
        assets.sheets.draw(
            Sheet::Props,
            1,
            vec2(state.cow_finale.pos.x + 26.0, state.cow_finale.pos.y + 6.0),
            vec2(32.0, 32.0),
            Pose {
                rotation: spin,
                scale: (1.5, 1.5),
                ..Default::default()
            },
        );
    }
}

pub(super) fn draw_player(state: &GameState, assets: &AssetManager) {
    let p = &state.player;
    if state.death_scene.is_some() {
        draw_falling_apart(state, assets);
        return;
    }

    // Blinks only after the iris has opened on him.
    let blinks = 0.0 < p.invuln_timer && p.invuln_timer < RESPAWN_INVULN - IRIS_SECS;
    if blinks && ((state.sim_time * 24.0) as u32).is_multiple_of(2) {
        return;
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
        draw_special(
            assets,
            (state.sim_time * 14.0) as u32 % 2,
            vec2(p.center().x, p.center().y),
            vec2(48.0, 52.0),
            Pose {
                flip,
                scale: (0.8, 0.8),
                ..Default::default()
            },
        );
        return;
    }

    let mut feet = vec2(p.center().x, p.hitbox().bottom());
    if p.on_hamster {
        draw_special(
            assets,
            3 + (p.anim_time * 12.0) as u32 % 2,
            vec2(p.center().x, p.hitbox().bottom()),
            FEET,
            Pose {
                flip,
                scale: (0.75, 0.75),
                ..Default::default()
            },
        );
        feet.y -= 24.0;
    }
    draw_hero(state, assets, feet);

    if p.muzzle_flash_timer > 0.0 {
        let m = gun_tip(p, feet);
        draw_circle(m.x, m.y, 9.0, Color::from_rgba(255, 190, 60, 150));
        draw_circle(m.x, m.y, 6.0, Color::from_rgba(150, 255, 190, 230));
        draw_circle(m.x, m.y, 3.0, WHITE);
    }
}

pub(super) fn draw_projectiles(state: &GameState, assets: &AssetManager) {
    for proj in &state.projectiles {
        match proj.kind {
            ProjectileKind::Spore => draw_spore(assets, proj, state.sim_time),
            ProjectileKind::Sprout => draw_sprout(assets, proj, state.sim_time),
            // Fresh shots are still inside the barrel.
            ProjectileKind::Plasma if proj.from_player && proj.lifetime > 1.36 => {}
            ProjectileKind::MegaPlasma if proj.from_player && proj.lifetime > 1.76 => {}
            ProjectileKind::Plasma => draw_shot(state, assets, proj, 6, 1.0),
            ProjectileKind::MegaPlasma => draw_shot(state, assets, proj, 10, 1.15),
            ProjectileKind::ChuckFish | ProjectileKind::CrowScrap | ProjectileKind::Shockwave => {
                let step = (state.sim_time * 14.0) as u32;
                let (frame, anchor) = match proj.kind {
                    ProjectileKind::ChuckFish => (6 + step % 4, vec2(32.0, 32.0)),
                    ProjectileKind::CrowScrap => (10 + step % 4, vec2(32.0, 32.0)),
                    _ => (14 + step % 2, vec2(32.0, 52.0)),
                };
                let at = vec2(proj.pos.x, proj.pos.y);
                assets
                    .sheets
                    .draw(Sheet::Props, frame, at, anchor, Pose::default());
            }
            ProjectileKind::Fireball => draw_shot(state, assets, proj, 14, 1.0),
            ProjectileKind::Torpedo => draw_shot(state, assets, proj, 18, 1.0),
            ProjectileKind::AcidBlob => draw_shot(state, assets, proj, 20, 1.0),
            ProjectileKind::SoupBomb => draw_shot(state, assets, proj, 20, 1.25),
            ProjectileKind::Paper => {
                let frame = (state.sim_time * 11.0 + proj.vel.x * 0.05).rem_euclid(4.0) as u32;
                let at = vec2(proj.pos.x, proj.pos.y);
                assets.sheets.draw(
                    Sheet::BossShots,
                    frame,
                    at,
                    vec2(32.0, 16.0),
                    Pose::default(),
                );
            }
            ProjectileKind::Puddle => {
                // Dries up at the end.
                let size = (proj.lifetime / 0.4).min(1.0);
                assets.sheets.draw(
                    Sheet::BossShots,
                    4 + (state.sim_time * 7.0) as u32 % 4,
                    vec2(proj.pos.x, proj.pos.y + proj.radius + 1.0),
                    vec2(32.0, 25.0),
                    Pose {
                        scale: (size, size),
                        ..Default::default()
                    },
                );
            }
        }
    }
}

/// Animated shot, turned into its direction of flight.
fn draw_shot(state: &GameState, assets: &AssetManager, proj: &Projectile, first: u32, scale: f32) {
    let count = if proj.kind == ProjectileKind::Torpedo {
        2
    } else {
        4
    };
    let left = proj.vel.x < 0.0;
    // Mirrored instead of turned upside down when flying to the left.
    let rotation = if left {
        (-proj.vel.y).atan2(-proj.vel.x)
    } else {
        proj.vel.y.atan2(proj.vel.x)
    };
    let pose = Pose {
        flip: left,
        rotation,
        scale: (scale, scale),
        ..Default::default()
    };
    let frame = first + (state.sim_time * 18.0) as u32 % count;
    let at = vec2(proj.pos.x, proj.pos.y);
    assets
        .sheets
        .draw(Sheet::Effects, frame, at, vec2(24.0, 24.0), pose);
}

/// Draws particles and floating texts of any effects state in world space.
pub(super) fn draw_effects(effects: &EffectsState, assets: &AssetManager) {
    for pt in &effects.particles {
        let left = (pt.lifetime / pt.max_lifetime).clamp(0.0, 1.0);
        let gone = 1.0 - left;
        let [r, g, b] = pt.color_rgb;
        let tint = Color::from_rgba(r, g, b, (left.sqrt() * 255.0) as u8);
        let spin = pt.vel.x * 0.05 + gone * 6.0;
        // Frame, size on screen relative to the particle, tint and rotation.
        let (frame, size, tint, rotation) = match pt.kind {
            ParticleKind::Explosion if pt.size >= BLAST_SIZE => {
                (((gone * 6.0) as u32).min(5), pt.size, WHITE, 0.0)
            }
            ParticleKind::Dust | ParticleKind::Smoke | ParticleKind::Explosion => {
                let frame = 25 + ((gone * 3.0) as u32).min(2);
                (frame, pt.size * 4.5, tint, 0.0)
            }
            ParticleKind::Star => (24, pt.size * 4.0, tint, spin),
            ParticleKind::Spark | ParticleKind::Plasma | ParticleKind::Feather => {
                (28, pt.size * 3.4, tint, spin)
            }
        };
        let scale = size / 48.0;
        let pose = Pose {
            scale: (scale, scale),
            rotation,
            tint,
            ..Default::default()
        };
        let at = vec2(pt.pos.x, pt.pos.y);
        assets
            .sheets
            .draw(Sheet::Effects, frame, at, vec2(24.0, 24.0), pose);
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
pub(super) fn draw_ghost(state: &GameState, assets: &AssetManager) {
    if state.display.hide_ghost {
        return;
    }
    let Some(track) = &state.ghost_playback else {
        return;
    };
    const STEP: f32 = 0.06;
    let w = crate::game::constants::PLAYER_WIDTH;
    let h = crate::game::constants::PLAYER_HEIGHT;
    // Echoes first, the ghost itself last.
    for i in (0..4).rev() {
        let t = state.elapsed_time - i as f32 * STEP;
        let (Some(p), Some(before)) = (track.position_at(t), track.position_at(t - STEP)) else {
            continue;
        };
        let speed = (p.x - before.x, p.y - before.y);
        // Runs recorded before there were hills went along the flat ground line.
        let lift = state
            .hills
            .iter()
            .filter(|hill| (hill.ground_y - p.y - h).abs() < 2.0)
            .map(|hill| lift_at(&state.hills, p.x + w * 0.5, hill.ground_y))
            .fold(0.0, f32::max);
        let left = speed.0 < -0.5;
        let frame = if speed.1 < -1.5 && speed.0.abs() < 1.0 || speed.1 < -9.0 {
            24
        } else if speed.1 > 9.0 {
            fall_frame(t)
        } else if speed.0.abs() > 1.0 {
            run_frame(if left { -p.x } else { p.x })
        } else {
            idle_frame(t)
        };
        let alpha = [150, 60, 36, 18][i];
        assets.sheets.draw(
            Sheet::Hero,
            frame,
            vec2(p.x + w * 0.5, p.y + h - lift),
            FEET_ANCHOR,
            Pose {
                flip: left,
                tint: Color::from_rgba(110, 215, 255, alpha),
                ..Default::default()
            },
        );
    }
}

/// Draws a burrowing boss behind the level geometry so the floor occludes its buried part.
pub(super) fn draw_buried_boss(state: &GameState, assets: &AssetManager) {
    let boss = &state.boss;
    if boss.burrow_depth > 0.0 && boss.phase != BossPhase::Defeated {
        draw_boss(state, assets);
    }
}
