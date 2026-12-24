//! Jakob, the worm in a watering can: animation choice, rubber-neck head attack and aiming spout.

use super::*;
use crate::assets::sheets::{Pose, Sheet};
use crate::game::constants::{
    DEATH_SECS, PLAYER_HEIGHT, VIRTUAL_HEIGHT, WHIP_DURATION, WHIP_REACH,
};
use crate::game::player::Player;

/// Point of the sheet frame that stands on the ground below Jakob's center.
pub(super) const FEET_ANCHOR: Vec2 = Vec2::new(39.4, 93.5);
/// Frame of the head sheet with one ring of the neck.
const HEAD_ANCHOR: Vec2 = Vec2::new(24.0, 30.0);
/// Size of the head that golden gnomes unlock.
const BIG_HEAD: f32 = 2.0;

fn cycle(time: f32, fps: f32, first: u32, count: u32) -> u32 {
    first + (time * fps) as u32 % count
}

/// Jakob gets bored: every few seconds of standing still his head goes exploring.
/// Returns the head position relative to the neck root and the direction it looks at.
fn boredom(p: &Player) -> Option<(Vec2, Vec2)> {
    const WAIT: f32 = 5.0;
    const SHOW: f32 = 3.2;
    if p.idle_time < WAIT {
        return None;
    }
    let since = p.idle_time - WAIT;
    let t = since % (SHOW + WAIT);
    if t > SHOW {
        return None;
    }
    let stretch = (t / SHOW * std::f32::consts::PI).sin().powf(0.6);
    let sign = p.facing.sign();
    let round = (since / (SHOW + WAIT)) as u32;
    Some(if round.is_multiple_of(2) {
        // Periscope: far up, looking left and right.
        let look = (t * 4.0).sin();
        let head = vec2(look * 16.0 * stretch, -12.0 - 62.0 * stretch);
        (head, vec2(if look < 0.0 { -1.0 } else { 1.0 }, 0.15))
    } else {
        // Loop: the head flies a circle around the watering can.
        let a = t / SHOW * std::f32::consts::TAU * 2.0;
        let head = vec2(sign * a.sin() * 46.0 * stretch, -12.0 - 34.0 * stretch);
        let head = vec2(head.x, head.y - a.cos() * 22.0 * stretch);
        (head, vec2(sign * a.cos(), a.sin()))
    })
}

fn body_frame(p: &Player) -> u32 {
    let headless = p.whip_timer > 0.0 || p.swing.is_some() || boredom(p).is_some();
    if headless {
        return if p.crouching {
            42
        } else if p.on_ground {
            40
        } else {
            41
        };
    }
    match p.anim_state {
        PlayerAnimState::Idle | PlayerAnimState::Whip | PlayerAnimState::WhipSwing => {
            idle_frame(p.anim_time)
        }
        PlayerAnimState::Run => run_frame(p.pos.x * p.facing.sign()),
        PlayerAnimState::Jump => {
            if p.vel.y < -160.0 {
                24
            } else {
                25
            }
        }
        PlayerAnimState::Fall => fall_frame(p.anim_time),
        PlayerAnimState::Helicopter => rotor_frame(p.anim_time),
        PlayerAnimState::Crouch => cycle(p.anim_time, 3.0, 32, 2),
        PlayerAnimState::Hurt => cycle(p.anim_time, 14.0, 34, 2),
        PlayerAnimState::Dead => dizzy_frame(p.anim_time),
    }
}

pub(super) fn idle_frame(time: f32) -> u32 {
    cycle(time, 9.0, 0, 12)
}

/// The steps follow the distance covered, so the boots never slide over the ground.
pub(super) fn run_frame(distance: f32) -> u32 {
    /// Ground covered by a left and a right step.
    const STRIDE: f32 = 76.0;
    12 + ((distance / STRIDE).rem_euclid(1.0) * 12.0) as u32 % 12
}

pub(super) fn fall_frame(time: f32) -> u32 {
    cycle(time, 9.0, 26, 2)
}

/// Leaves spinning as a rotor.
pub(super) fn rotor_frame(time: f32) -> u32 {
    cycle(time, 22.0, 28, 4)
}

pub(super) fn dizzy_frame(time: f32) -> u32 {
    cycle(time, 8.0, 36, 4)
}

/// Neck as one bent strip of skin with a wave that calms down when fully stretched.
pub(super) fn draw_neck(assets: &AssetManager, from: Vec2, to: Vec2, wobble: f32) {
    const WIDTH: f32 = 18.0;
    /// Length of the picture; every piece shows a quarter of it.
    const PICTURE: f32 = 32.0;
    const PIECE: f32 = 8.0;
    let Some(texture) = assets.sheets.texture(Sheet::Neck) else {
        return;
    };
    let delta = to - from;
    let len = delta.length().max(1.0);
    let along = delta / len;
    let side = along.perp();
    let bend = |d: f32| {
        let t = d / len;
        let wave = (t * 9.0).sin() * (t * std::f32::consts::PI).sin() * wobble;
        from + along * d + side * wave
    };
    // Left and right edge, across the direction the neck takes there.
    let edges = |d: f32| {
        let dir = (bend(d + 2.0) - bend(d - 2.0)).normalize_or_zero();
        let half = dir.perp() * WIDTH * 0.5;
        (bend(d) - half, bend(d) + half)
    };
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for i in 0..(len / PIECE).ceil() as u16 {
        let near = f32::from(i) * PIECE;
        let far = (near + PIECE).min(len);
        let v = f32::from(i % 4) * PIECE / PICTURE;
        let v2 = v + (far - near) / PICTURE;
        let ((a, b), (c, d)) = (edges(near), edges(far));
        for (at, u, v) in [(a, 0.0, v), (b, 1.0, v), (d, 1.0, v2), (c, 0.0, v2)] {
            vertices.push(Vertex::new(at.x, at.y, 0.0, u, v, WHITE));
        }
        indices.extend([0, 1, 2, 0, 2, 3].map(|k| i * 4 + k));
    }
    draw_mesh(&Mesh {
        vertices,
        indices,
        texture: Some(texture.clone()),
    });
}

/// Head turned toward a direction; flipping keeps the acorn cap on top.
pub(super) fn draw_flying_head(assets: &AssetManager, at: Vec2, dir: Vec2, open: bool, size: f32) {
    let flip = dir.x < -0.01;
    let angle = if flip {
        -dir.y.atan2(-dir.x)
    } else {
        dir.y.atan2(dir.x)
    };
    let pose = Pose {
        flip,
        rotation: angle,
        scale: (size, size),
        ..Default::default()
    };
    assets
        .sheets
        .draw(Sheet::HeroHead, open as u32, at, HEAD_ANCHOR, pose);
}

/// Stars that fly around the ramming head and a puff of dust behind it.
fn draw_impact(assets: &AssetManager, at: Vec2, dir: Vec2, time: f32) {
    const CLOUD: u32 = 27;
    const STAR: u32 = 24;
    let middle = vec2(24.0, 24.0);
    let puff = Pose {
        scale: (0.9, 0.9),
        rotation: time * 9.0,
        tint: Color::new(1.0, 1.0, 1.0, 0.7),
        ..Default::default()
    };
    let behind = at - dir * 20.0;
    assets
        .sheets
        .draw(Sheet::Effects, CLOUD, behind, middle, puff);
    for i in 0..4 {
        let angle = time * 16.0 + i as f32 * std::f32::consts::FRAC_PI_2;
        let star = Pose {
            scale: (0.34, 0.34),
            rotation: angle,
            tint: Color::from_rgba(255, 226, 90, 255),
            ..Default::default()
        };
        let place = at + dir * 6.0 + Vec2::from_angle(angle) * 21.0;
        assets
            .sheets
            .draw(Sheet::Effects, STAR, place, middle, star);
    }
}

/// Shoulder of the gun arm.
fn shoulder(p: &Player, feet: Vec2) -> Vec2 {
    let height = if p.crouching { 33.0 } else { 42.0 };
    let offset = vec2(p.facing.sign() * 11.0, -height);
    feet + Vec2::from_angle(p.lean).rotate(offset)
}

/// Boots of the leaning body: on the ground it tilts around them, in the air around its middle.
fn boots(p: &Player, feet: Vec2) -> Vec2 {
    if p.on_ground {
        return feet;
    }
    let below = vec2(0.0, PLAYER_HEIGHT * 0.5);
    feet - below + Vec2::from_angle(p.lean).rotate(below)
}

pub(super) fn gun_tip(p: &Player, feet: Vec2) -> Vec2 {
    let feet = boots(p, feet);
    let v = p.aim_dir.vector();
    shoulder(p, feet) + vec2(v.x * 34.0, v.y * 34.0 + 4.0 + 5.0 * v.x.abs())
}

fn draw_spout(assets: &AssetManager, p: &Player, feet: Vec2) {
    let sign = p.facing.sign();
    let aim = p.aim_dir.vector();
    let frame = match (aim.x * sign, aim.y) {
        (x, y) if x.abs() < 0.1 && y < 0.0 => 0,
        (x, y) if x.abs() < 0.1 && y > 0.0 => 4,
        (_, y) if y < -0.1 => 1,
        (_, y) if y > 0.1 => 3,
        _ => 2,
    };
    let pose = Pose {
        flip: sign < 0.0,
        ..Default::default()
    };
    let at = shoulder(p, feet);
    assets
        .sheets
        .draw(Sheet::HeroSpout, frame, at, vec2(41.0, 41.0), pose);
}

/// Where a dying Jakob falls apart, also visible if he fell out of the world.
fn breaking_point(state: &GameState) -> Vec2 {
    let at = state.player.center();
    let lowest = state.camera.pos.y + VIRTUAL_HEIGHT - 16.0;
    vec2(at.x, at.y.min(lowest))
}

/// Position and tilt of the head that has left the can: up like a cork, down like a leaf.
pub(super) fn lost_head(state: &GameState) -> (Vec2, f32) {
    const RISE_SECS: f32 = 0.45;
    let t = DEATH_SECS - state.death_scene.unwrap_or(DEATH_SECS);
    let rise = (t / RISE_SECS).min(1.0);
    let glide = (t - RISE_SECS).max(0.0);
    let height = 118.0 * (rise * std::f32::consts::FRAC_PI_2).sin() - glide * 62.0;
    let swing = glide * 5.5;
    let offset = vec2(swing.sin() * 34.0, -20.0 - height - swing.cos().abs() * 7.0);
    let tilt = if glide > 0.0 {
        swing.cos() * 0.55
    } else {
        rise * std::f32::consts::TAU
    };
    (breaking_point(state) + offset, tilt)
}

/// The can tumbles out of the picture without its head, which sails after it.
pub(super) fn draw_falling_apart(state: &GameState, assets: &AssetManager) {
    let t = DEATH_SECS - state.death_scene.unwrap_or(DEATH_SECS);
    let sign = state.player.facing.sign();
    let can = breaking_point(state) + vec2(-sign * 60.0 * t, -230.0 * t + 560.0 * t * t);
    let pose = Pose {
        flip: sign < 0.0,
        rotation: -sign * 7.0 * t,
        ..Default::default()
    };
    assets
        .sheets
        .draw(Sheet::Hero, 41, can, FEET_ANCHOR - vec2(0.0, 24.0), pose);
    let (head, rotation) = lost_head(state);
    let pose = Pose {
        flip: sign < 0.0,
        rotation,
        ..Default::default()
    };
    assets
        .sheets
        .draw(Sheet::HeroHead, 1, head, HEAD_ANCHOR, pose);
}

/// Draws Jakob with his feet at `feet`.
pub(super) fn draw_hero(state: &GameState, assets: &AssetManager, feet: Vec2) {
    let p = &state.player;
    let flip = p.facing == Facing::Left;
    let resting = matches!(p.anim_state, PlayerAnimState::Idle | PlayerAnimState::Run);
    let won = state.boss.phase == BossPhase::Defeated && resting && p.vel.x.abs() < 14.0;
    if won || state.homecoming.is_some() {
        // Arms up and hopping for joy.
        let hop = (state.sim_time * 9.0).sin().abs() * 15.0;
        let pose = Pose {
            flip,
            rotation: (state.sim_time * 9.0).sin() * 0.12,
            ..Default::default()
        };
        let at = feet - vec2(0.0, hop);
        assets.sheets.draw(
            Sheet::Hero,
            fall_frame(state.sim_time),
            at,
            FEET_ANCHOR,
            pose,
        );
        return;
    }
    let feet = boots(p, feet);
    let height = if p.crouching { 38.0 } else { 47.0 };
    let neck_root = feet + Vec2::from_angle(p.lean).rotate(vec2(0.0, -height));

    let mut attack_head = None;
    if let Some(swing) = p.swing {
        let hook = state.level.whip_hooks[swing.hook_index].pos;
        let hook = vec2(hook.x, hook.y + 14.0);
        draw_neck(assets, neck_root, hook, 1.0);
        attack_head = Some((hook, vec2(p.facing.sign(), -0.6), false));
    } else if p.whip_timer > 0.0 {
        let t = 1.0 - p.whip_timer / WHIP_DURATION;
        // Shoots out fast, stays for the hit window and snaps back.
        let reach = if t < 0.25 {
            (t / 0.25).sqrt()
        } else if t < 0.72 {
            1.0
        } else {
            ((1.0 - t) / 0.28).clamp(0.0, 1.0)
        };
        let v = p.whip_dir.vector();
        let dir = vec2(v.x, v.y);
        let head = neck_root + dir * (10.0 + reach * WHIP_REACH);
        draw_neck(assets, neck_root, head, 7.0 * (1.0 - reach));
        attack_head = Some((head, dir, reach > 0.4));
    } else if let Some((offset, look)) = boredom(p) {
        let head = neck_root + offset;
        draw_neck(assets, neck_root, head, 6.0);
        attack_head = Some((head, look, false));
    }

    assets.sheets.draw(
        Sheet::Hero,
        body_frame(p),
        feet,
        FEET_ANCHOR,
        Pose {
            flip,
            scale: (p.scale_x, p.scale_y),
            rotation: p.lean,
            ..Default::default()
        },
    );
    if p.hurt_timer <= 0.0 && p.health > 0 {
        draw_spout(assets, p, feet);
    }
    let big = state.save_data.wears_big_head();
    if big && attack_head.is_none() {
        // Wobbles behind his movements and hides the usual head.
        let wobble = (state.sim_time * 7.0).sin() * 0.05 - p.vel.x * 0.0004;
        let shift = vec2(p.facing.sign() * 3.0, -25.0);
        let at = neck_root + Vec2::from_angle(p.lean).rotate(shift);
        let pose = Pose {
            flip,
            rotation: p.lean + wobble,
            scale: (BIG_HEAD, BIG_HEAD),
            ..Default::default()
        };
        let open = p.hurt_timer > 0.0 || p.vel.y > 200.0;
        assets
            .sheets
            .draw(Sheet::HeroHead, u32::from(open), at, HEAD_ANCHOR, pose);
    }
    if let Some((at, dir, open)) = attack_head {
        draw_flying_head(assets, at, dir, open, if big { BIG_HEAD } else { 1.0 });
        if open {
            draw_impact(assets, at, dir, state.sim_time);
        }
    }
}
