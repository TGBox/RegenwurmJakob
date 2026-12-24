//! Animation of the bosses, driven by what each one is really doing.

use super::*;
use crate::assets::sheets::{Pose, Sheet};
use crate::game::boss::{ChuckBoss, SLAM_WINDUP};

fn cycle(time: f32, fps: f32, first: u32, count: u32) -> u32 {
    first + (time.max(0.0) * fps) as u32 % count
}

/// Eight steps that follow the ground covered; walking backwards also plays backwards.
fn walk_frame(boss: &ChuckBoss, time: f32, first: u32, stride: f32) -> u32 {
    if boss.vel.x.abs() < 5.0 {
        return cycle(time, 8.0, first, 8);
    }
    let distance = boss.pos.x * boss.facing.sign();
    first + ((distance / stride).rem_euclid(1.0) * 8.0) as u32 % 8
}

/// Picks the sheet frame from what the boss is really doing, so attacks can be read in time.
fn horst_frame(boss: &ChuckBoss, time: f32) -> u32 {
    if boss.phase == BossPhase::Defeated {
        let progress = 1.0 - (boss.defeat_timer / 1.6).clamp(0.0, 1.0);
        return 35 + ((progress * 6.0) as u32).min(5);
    }
    match boss.action {
        BossAction::Intro if boss.active => cycle(time, 14.0, 16, 6),
        BossAction::Intro => cycle(time, 8.0, 0, 8),
        BossAction::Patrol => walk_frame(boss, time, 8, 56.0),
        BossAction::SpitFish | BossAction::FlameDash => {
            // `sub_timer` jumps up with every shot and then counts down to the next one.
            if boss.shots_remaining == 0 {
                if boss.sub_timer > 0.12 {
                    19
                } else {
                    21
                }
            } else if boss.sub_timer > 0.24 {
                18
            } else if boss.sub_timer > 0.12 {
                16
            } else {
                17
            }
        }
        BossAction::ThrowTire => match boss.action_timer {
            t if t > 0.70 => 22,
            t if t > 0.58 => 23,
            t if t > 0.45 => cycle(time, 18.0, 24, 2),
            t if t > 0.22 => 26,
            _ => 27,
        },
        BossAction::JumpSlam => {
            if boss.on_ground {
                28
            } else if boss.vel.y < 0.0 {
                29
            } else {
                30
            }
        }
        BossAction::Recover if boss.action_timer > 0.25 => 31,
        // The special attacks belong to the other bosses.
        BossAction::Recover
        | BossAction::Burrow
        | BossAction::PaperRain
        | BossAction::Hop
        | BossAction::SoupBombs
        | BossAction::Summon => cycle(time, 8.0, 32, 3),
    }
}

/// The other bosses share one frame layout: 0-7 walk, 8-11 spit, 12-15 throw, 16 squat, 17 air,
/// 18 impact, 19-25 falling apart.
fn boss_frame(boss: &ChuckBoss, time: f32) -> u32 {
    if boss.phase == BossPhase::Defeated {
        let progress = 1.0 - (boss.defeat_timer / 1.6).clamp(0.0, 1.0);
        return 19 + ((progress * 7.0) as u32).min(6);
    }
    match boss.action {
        BossAction::Intro if boss.active => cycle(time, 12.0, 8, 4),
        BossAction::Intro => cycle(time, 6.0, 0, 8),
        BossAction::Patrol => walk_frame(boss, time, 0, 46.0),
        BossAction::Burrow => cycle(time, 11.0, 0, 8),
        BossAction::SpitFish if boss.shots_remaining == 0 => 11,
        BossAction::SpitFish if boss.sub_timer > 0.1 => 10,
        BossAction::SpitFish => 9,
        BossAction::FlameDash => cycle(time, 20.0, 9, 2),
        BossAction::PaperRain => cycle(time, 18.0, 9, 2),
        BossAction::Summon => cycle(time, 12.0, 8, 4),
        BossAction::ThrowTire | BossAction::SoupBombs => match boss.action_timer {
            t if t > 0.60 => 12,
            t if t > 0.45 => 13,
            t if t > 0.25 => 14,
            _ => 15,
        },
        BossAction::JumpSlam | BossAction::Hop if boss.on_ground => 16,
        BossAction::JumpSlam | BossAction::Hop => 17,
        BossAction::Recover if boss.action_timer > 0.25 => 18,
        BossAction::Recover => cycle(time, 6.0, 0, 8),
    }
}

/// Sheet of a boss and the point between its feet.
fn figure(kind: BossKind) -> (Sheet, Vec2) {
    match kind {
        BossKind::Chuck => (Sheet::BossHorst, vec2(98.0, 172.0)),
        BossKind::EvilTheCat => (Sheet::BossLocher, vec2(80.0, 156.0)),
        BossKind::MechaFeline => (Sheet::BossQuietsch, vec2(80.0, 140.0)),
        BossKind::ProfessorChicken => (Sheet::BossSuppe, vec2(98.0, 140.0)),
        BossKind::QueenSlugForAButt => (Sheet::BossSchmalz, vec2(80.0, 140.0)),
        BossKind::TuberKing => (Sheet::BossKnoll, vec2(98.0, 140.0)),
    }
}

/// A boss that marches along on the credits or far away.
pub(super) fn draw_boss_marching(
    assets: &AssetManager,
    kind: BossKind,
    feet: Vec2,
    time: f32,
    scale: f32,
    tint: Color,
) {
    let (sheet, foot) = figure(kind);
    let first = if kind == BossKind::Chuck { 8 } else { 0 };
    let pose = Pose {
        scale: (scale, scale),
        tint,
        rotation: (time * 6.0).sin() * 0.05,
        ..Default::default()
    };
    let frame = cycle(time, 11.0, first, 8);
    assets.sheets.draw(sheet, frame, feet, foot, pose);
}

/// The boss on the result screens: cracked and dizzy after its defeat, laughing after its victory.
pub(super) fn draw_boss_result(state: &GameState, assets: &AssetManager, feet: Vec2) {
    let (boss, time) = (&state.boss, state.sim_time);
    let beaten = boss.phase == BossPhase::Defeated;
    if !beaten && !boss.active {
        return;
    }
    let (sheet, foot) = figure(boss.kind);
    let horst = boss.kind == BossKind::Chuck;
    let frame = match (beaten, horst) {
        (true, true) => 38,
        (true, false) => 22,
        (false, true) => cycle(time, 14.0, 16, 6),
        (false, false) => cycle(time, 12.0, 8, 4),
    };
    let sway = if beaten {
        (time * 3.0).sin() * 0.05
    } else {
        0.0
    };
    let pose = Pose {
        rotation: sway,
        ..Default::default()
    };
    assets.sheets.draw(sheet, frame, feet, foot, pose);
    for i in 0..if beaten { 4 } else { 0 } {
        const STAR_FRAME: u32 = 24;
        let a = time * 3.2 + i as f32 * std::f32::consts::FRAC_PI_2;
        let at = feet + vec2(a.cos() * 44.0, a.sin() * 9.0 - 124.0);
        let near = 0.42 + 0.12 * a.sin();
        let star = Pose {
            tint: Color::from_rgba(255, 226, 90, 255),
            rotation: a,
            scale: (near, near),
            ..Default::default()
        };
        assets
            .sheets
            .draw(Sheet::Effects, STAR_FRAME, at, vec2(24.0, 24.0), star);
    }
}

/// What the boss says, above its head.
pub(super) fn draw_boss_talk(
    state: &GameState,
    assets: &AssetManager,
    view_left: f32,
    view_w: f32,
) {
    let (boss, talk) = (&state.boss, &state.boss_talk);
    if talk.left > 0.0 && !boss.is_burrowed() {
        let tip = vec2(boss.center().x, boss.bounds().bottom() - 138.0);
        draw_bubble(assets, talk.line, talk.age(), tip, (view_left, view_w));
    }
}

pub(super) fn draw_boss(state: &GameState, assets: &AssetManager) {
    let boss = &state.boss;
    let time = state.sim_time;
    // Shakes while winding up a slam, while falling apart and with rage in the last phase.
    let winding_up = boss.action == BossAction::JumpSlam && boss.on_ground;
    let shake = if boss.phase == BossPhase::Defeated {
        3.0
    } else if winding_up {
        2.4 * (1.0 - (boss.sub_timer / SLAM_WINDUP).clamp(0.0, 1.0)) + 0.6
    } else if boss.phase == BossPhase::Phase3 {
        0.9
    } else {
        0.0
    };
    let at = vec2(
        boss.center().x + (time * 71.0).sin() * shake,
        // A burrowing boss sinks behind the floor, which is drawn afterwards.
        boss.bounds().bottom() + boss.burrow_depth * 130.0,
    );
    let tint = if boss.flash_timer > 0.0 {
        Color::from_rgba(255, 120, 120, 255)
    } else if boss.phase == BossPhase::Phase3 {
        Color::from_rgba(255, 205, 195, 255)
    } else {
        WHITE
    };
    let (sheet, foot) = figure(boss.kind);
    let frame = if boss.kind == BossKind::Chuck {
        horst_frame(boss, time)
    } else {
        boss_frame(boss, time)
    };
    assets.sheets.draw(
        sheet,
        frame,
        at,
        foot,
        Pose {
            flip: boss.facing == Facing::Right,
            tint,
            ..Default::default()
        },
    );
}
