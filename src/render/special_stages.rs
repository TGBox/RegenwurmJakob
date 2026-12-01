//! Renderers for the non-platformer stages (tunnel race and bungee duel).

use super::*;
pub(super) fn draw_andy_asteroids(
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

pub(super) fn draw_snot_a_problem(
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
