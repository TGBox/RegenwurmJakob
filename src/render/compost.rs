//! Primitive-based renderers for the original compost-cellar bonus stage:
//! mold spores, woodlice, the tuber king, its projectiles and the cellar backdrop.

use super::*;
use crate::game::boss::ChuckBoss;
use crate::game::entities::Enemy;
use crate::game::math::Rect as GameRect;

fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color::from_rgba(r, g, b, a)
}

/// Fuzzy, pulsing mold spore with a ring of little stalks.
pub(super) fn draw_mold_spore(enemy: &Enemy, hit: bool, time: f32) {
    let c = enemy.center();
    let r = enemy.size.x * 0.42 * (1.0 + (time * 5.0 + enemy.id as f32).sin() * 0.06);
    let body = if hit {
        rgba(255, 200, 200, 255)
    } else {
        rgba(150, 170, 90, 255)
    };
    for i in 0..10 {
        let a = i as f32 * std::f32::consts::TAU / 10.0 + time * 0.8;
        let tip = (c.x + a.cos() * r * 1.45, c.y + a.sin() * r * 1.45);
        draw_line(c.x, c.y, tip.0, tip.1, 1.5, rgba(120, 140, 70, 220));
        draw_circle(tip.0, tip.1, 2.2, rgba(210, 220, 140, 230));
    }
    draw_circle(c.x, c.y, r, body);
    draw_circle(
        c.x - r * 0.3,
        c.y - r * 0.3,
        r * 0.35,
        rgba(200, 215, 140, 200),
    );
    // Sleepy eyes that open as the spore gets ready to puff.
    let open = if enemy.attack_cooldown <= 0.3 {
        3.0
    } else {
        1.0
    };
    draw_rectangle(c.x - 6.0, c.y - 1.0, 4.0, open, rgba(40, 45, 20, 255));
    draw_rectangle(c.x + 2.0, c.y - 1.0, 4.0, open, rgba(40, 45, 20, 255));
}

/// Segmented grey woodlouse; curls into a spinning armored ball when hit.
pub(super) fn draw_woodlouse(enemy: &Enemy, hit: bool, time: f32) {
    let shell = if hit {
        rgba(255, 190, 190, 255)
    } else {
        rgba(120, 128, 140, 255)
    };
    let seam = rgba(70, 76, 88, 255);
    if enemy.is_curled() {
        let c = enemy.center();
        let r = enemy.size.y * 0.62;
        let spin = enemy.pos.x * 0.08;
        draw_circle(c.x, c.y + 2.0, r, shell);
        for i in 0..4 {
            let a = spin + i as f32 * std::f32::consts::FRAC_PI_4;
            draw_line(
                c.x - a.cos() * r,
                c.y + 2.0 - a.sin() * r,
                c.x + a.cos() * r,
                c.y + 2.0 + a.sin() * r,
                1.5,
                seam,
            );
        }
        draw_circle_lines(c.x, c.y + 2.0, r, 1.5, seam);
        return;
    }
    let b = enemy.bounds();
    let dir = if enemy.facing == Facing::Left {
        -1.0
    } else {
        1.0
    };
    // Little legs scurrying underneath.
    for i in 0..6 {
        let lx = b.x + 5.0 + i as f32 * (b.w - 10.0) / 5.0;
        let wiggle = (time * 18.0 + i as f32 * 1.3).sin() * 2.0;
        draw_line(lx, b.y + b.h - 4.0, lx + wiggle, b.y + b.h + 1.0, 1.5, seam);
    }
    draw_ellipse(
        b.center().x,
        b.y + b.h * 0.55,
        b.w * 0.5,
        b.h * 0.5,
        0.0,
        shell,
    );
    for i in 1..5 {
        let sx = b.x + i as f32 * b.w / 5.0;
        draw_line(sx, b.y + 3.0, sx, b.y + b.h - 3.0, 1.5, seam);
    }
    let head_x = b.center().x + dir * b.w * 0.48;
    draw_circle(head_x, b.y + b.h * 0.62, 5.0, rgba(95, 100, 112, 255));
    draw_line(
        head_x,
        b.y + b.h * 0.5,
        head_x + dir * 9.0,
        b.y + b.h * 0.2,
        1.2,
        seam,
    );
    draw_circle(
        head_x + dir * 2.0,
        b.y + b.h * 0.58,
        1.3,
        rgba(15, 15, 20, 255),
    );
}

/// Dirt mound shown above the tuber king while it is burrowing or erupting.
/// Drawn after the platforms so it sits on top of the floor.
pub(super) fn draw_tuber_mound(boss: &ChuckBoss, time: f32) {
    if boss.burrow_depth > 0.05 {
        let b = boss.bounds();
        let wobble = (time * 22.0).sin() * 2.0;
        for i in 0..5 {
            let x = b.center().x + (i as f32 - 2.0) * 14.0;
            draw_circle(
                x,
                boss.floor_y + 2.0 + wobble * (i % 2) as f32,
                9.0 + boss.burrow_depth * 4.0,
                rgba(92, 62, 38, 255),
            );
        }
    }
}

/// The tuber king: a lumpy giant potato with sprouting eyes and a root-twig crown.
/// While burrowing this is drawn *before* the platforms, so the floor hides the buried part.
pub(super) fn draw_tuber_king(boss: &ChuckBoss, hit: bool, time: f32) {
    let sink = boss.burrow_depth * boss.size.y;
    let b = GameRect::new(boss.pos.x, boss.pos.y + sink, boss.size.x, boss.size.y);
    if boss.burrow_depth >= 0.99 {
        return;
    }

    let skin = if hit {
        rgba(255, 200, 170, 255)
    } else {
        rgba(196, 150, 92, 255)
    };
    let shade = rgba(150, 108, 62, 255);
    let c = b.center();
    let bob = (time * 2.4).sin() * 2.0;
    draw_ellipse(c.x, c.y + bob, b.w * 0.5, b.h * 0.5, 0.0, skin);
    draw_ellipse(
        c.x - b.w * 0.18,
        c.y + b.h * 0.18 + bob,
        b.w * 0.26,
        b.h * 0.24,
        0.0,
        shade,
    );
    // Potato "eyes" (dimples) with little sprouts.
    for (dx, dy) in [(-0.3, -0.15), (0.28, 0.1), (0.05, 0.3), (-0.08, -0.32)] {
        let ex = c.x + dx * b.w;
        let ey = c.y + dy * b.h + bob;
        draw_circle(ex, ey, 2.5, shade);
        let sway = (time * 3.0 + dx * 10.0).sin() * 2.0;
        draw_line(ex, ey, ex + sway, ey - 7.0, 1.5, rgba(140, 200, 90, 255));
    }
    // Grumpy face.
    let face_dir = if boss.facing == Facing::Left {
        -1.0
    } else {
        1.0
    };
    let fx = c.x + face_dir * b.w * 0.12;
    let fy = c.y - b.h * 0.08 + bob;
    let angry = matches!(boss.phase, BossPhase::Phase3);
    for side in [-1.0, 1.0] {
        let ex = fx + side * 12.0;
        draw_circle(ex, fy, 6.0, rgba(250, 245, 225, 255));
        draw_circle(ex + face_dir * 2.0, fy + 1.0, 2.8, rgba(30, 20, 10, 255));
        let brow_tilt = if angry { 5.0 } else { 3.0 };
        draw_line(
            ex - 7.0,
            fy - 8.0 - side * brow_tilt * 0.5,
            ex + 7.0,
            fy - 8.0 + side * brow_tilt * 0.5,
            2.5,
            rgba(90, 60, 30, 255),
        );
    }
    let mouth_open = matches!(boss.action, BossAction::SpitFish | BossAction::ThrowTire);
    let mouth_h = if mouth_open { 9.0 } else { 3.0 };
    draw_rectangle(fx - 10.0, fy + 14.0, 20.0, mouth_h, rgba(70, 35, 20, 255));
    // Crown of twisted root twigs.
    let top = b.y + bob + 4.0;
    for i in 0..5 {
        let x = c.x - 20.0 + i as f32 * 10.0;
        let h = if i % 2 == 0 { 18.0 } else { 12.0 };
        draw_line(x, top + 4.0, x + 3.0, top - h, 3.0, rgba(120, 82, 46, 255));
        draw_circle(x + 3.0, top - h, 2.5, rgba(240, 200, 80, 255));
    }
}

/// Spore puff: soft translucent cloud.
pub(super) fn draw_spore(pos: GameVec2, radius: f32, lifetime: f32) {
    let alpha = (lifetime.clamp(0.0, 1.0) * 170.0) as u8;
    draw_circle(pos.x, pos.y, radius + 3.0, rgba(170, 190, 110, alpha / 2));
    draw_circle(pos.x, pos.y, radius * 0.7, rgba(210, 225, 150, alpha));
}

/// Sprout projectile: small potato chunk with a green shoot.
pub(super) fn draw_sprout(pos: GameVec2, radius: f32, time: f32) {
    draw_circle(pos.x, pos.y, radius, rgba(196, 150, 92, 255));
    draw_circle(
        pos.x - 2.0,
        pos.y - 2.0,
        radius * 0.35,
        rgba(230, 190, 130, 255),
    );
    let a = time * 9.0;
    draw_line(
        pos.x,
        pos.y,
        pos.x + a.cos() * (radius + 5.0),
        pos.y + a.sin() * (radius + 5.0),
        2.0,
        rgba(130, 200, 80, 255),
    );
}

/// Damp cellar backdrop: brick vaults, hanging roots and drifting motes.
pub(super) fn draw_cellar_background(origin: GameVec2, view_w: f32, time: f32) {
    draw_rectangle(
        origin.x,
        origin.y,
        view_w,
        VIRTUAL_HEIGHT,
        rgba(30, 22, 18, 255),
    );
    // Far brick arches (slow parallax).
    let far = origin.x * 0.3;
    let arch_w = 220.0;
    let start = (far / arch_w).floor() as i32 - 1;
    for i in start..start + (view_w / arch_w) as i32 + 3 {
        let x = origin.x + i as f32 * arch_w - far;
        let y = origin.y + 70.0;
        draw_rectangle(x + 10.0, y, arch_w - 20.0, 240.0, rgba(44, 32, 26, 255));
        draw_circle(
            x + arch_w * 0.5,
            y,
            arch_w * 0.5 - 10.0,
            rgba(44, 32, 26, 255),
        );
        for row in 0..8 {
            let by = y + 30.0 + row as f32 * 26.0;
            let off = if row % 2 == 0 { 0.0 } else { 20.0 };
            for col in 0..5 {
                draw_rectangle_lines(
                    x + 14.0 + off + col as f32 * 40.0,
                    by,
                    38.0,
                    24.0,
                    1.0,
                    rgba(58, 42, 34, 255),
                );
            }
        }
    }
    // Hanging roots (mid parallax).
    let mid = origin.x * 0.6;
    let root_gap = 130.0;
    let start = (mid / root_gap).floor() as i32 - 1;
    for i in start..start + (view_w / root_gap) as i32 + 3 {
        let x = origin.x + i as f32 * root_gap - mid;
        let len = 40.0 + ((i * 37).rem_euclid(60)) as f32;
        let sway = (time * 0.9 + i as f32).sin() * 3.0;
        draw_line(
            x,
            origin.y,
            x + sway,
            origin.y + len,
            3.0,
            rgba(96, 70, 44, 255),
        );
        draw_line(
            x + sway,
            origin.y + len,
            x + sway * 1.6 + 6.0,
            origin.y + len + 14.0,
            2.0,
            rgba(96, 70, 44, 255),
        );
    }
    // Drifting spore motes.
    for i in 0..24 {
        let seed = i as f32 * 12.9898;
        let x = origin.x + (seed * 47.0 + time * 9.0).rem_euclid(view_w);
        let y = origin.y + (seed * 23.0 - time * 6.0).rem_euclid(VIRTUAL_HEIGHT);
        draw_circle(x, y, 1.2, rgba(200, 210, 140, 90));
    }
}

/// Bubbling rot-sludge pool.
pub(super) fn draw_rot_sludge(rect: GameRect, time: f32) {
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, rgba(70, 82, 34, 235));
    draw_rectangle(rect.x, rect.y, rect.w, 4.0, rgba(120, 140, 60, 255));
    let bubbles = (rect.w / 40.0) as i32;
    for i in 0..bubbles {
        let phase = (time * 0.9 + i as f32 * 0.37).fract();
        let x = rect.x + 12.0 + i as f32 * 40.0 + (i as f32 * 1.7).sin() * 8.0;
        let y = rect.y + rect.h - phase * rect.h;
        draw_circle_lines(x, y, 2.0 + phase * 3.0, 1.0, rgba(160, 180, 80, 200));
    }
}
