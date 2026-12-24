//! Renderers for the non-platformer stages (tunnel race and bungee duel).

use super::*;
use crate::assets::sheets::{Pose, Sheet, Skin};
use crate::game::andy_asteroids::SNEEZE_AT;
use crate::game::boss_talk::{LINE_SECS, SEPP_ROUNDS, SEPP_WINS, TOASTER_START};
use crate::game::snot_a_problem::Meal;

/// Tunnel wall as textured rings that rush towards the camera.
fn draw_gullet(
    assets: &AssetManager,
    center: Vec2,
    reach: Vec2,
    scroll: f32,
    time: f32,
    tint: Color,
) {
    const RINGS: i32 = 74;
    const SECTORS: usize = 32;
    /// Rings and sectors that share one copy of the texture.
    const RINGS_PER_TILE: i32 = 16;
    const SECTORS_PER_TILE: usize = 16;
    const SPACING: f32 = 0.08;

    let Some(texture) = assets.sheets.texture(Sheet::Tunnel) else {
        return;
    };
    let depth = |ring: i32| 0.22 + (ring as f32 - scroll.fract()) * SPACING;
    let corner = |sector: usize, d: f32| {
        // The far end lags behind in its slow turn, so the tunnel seems to twist.
        let a = sector as f32 / SECTORS as f32 * std::f32::consts::TAU
            + time * 0.12
            + (time * 0.4).sin() * d * 0.10;
        let breath = 1.0 + (d * 5.0 + time * 2.6).sin() * 0.035;
        center + vec2(a.cos() * reach.x, a.sin() * reach.y) * (0.52 * breath / d)
    };
    let shade = |d: f32| {
        let k = (1.25 * (-(d - 0.22) * 0.62).exp()).min(1.0);
        // Fades into violet darkness.
        let fade = |c: f32, night: f32| c * k + night * (1.0 - k) * 0.5;
        Color::new(
            fade(tint.r, 0.10),
            fade(tint.g, 0.02),
            fade(tint.b, 0.20),
            1.0,
        )
    };
    for ring in (0..RINGS).rev() {
        let (near, far) = (depth(ring), depth(ring + 1));
        let row = (ring + scroll as i32).rem_euclid(RINGS_PER_TILE) as f32;
        // The picture's lower edge is the near one.
        let v = |r: f32| 1.0 - r / RINGS_PER_TILE as f32;
        let mut vertices = Vec::with_capacity(SECTORS * 4);
        let mut indices = Vec::with_capacity(SECTORS * 6);
        for sector in 0..SECTORS {
            let u = (sector % SECTORS_PER_TILE) as f32 / SECTORS_PER_TILE as f32;
            let u2 = u + 1.0 / SECTORS_PER_TILE as f32;
            let first = vertices.len() as u16;
            for (s, d, uv) in [
                (sector, near, vec2(u, v(row))),
                (sector + 1, near, vec2(u2, v(row))),
                (sector + 1, far, vec2(u2, v(row + 1.0))),
                (sector, far, vec2(u, v(row + 1.0))),
            ] {
                let at = corner(s, d);
                vertices.push(Vertex::new(at.x, at.y, 0.0, uv.x, uv.y, shade(d)));
            }
            indices.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
        }
        draw_mesh(&Mesh {
            vertices,
            indices,
            texture: Some(texture.clone()),
        });
    }
}

/// Cord of slime with knots that slide down.
fn draw_slime_cord(x: f32, bottom: f32, color: Color, time: f32) {
    let ink = Color::from_rgba(23, 13, 28, 255);
    let sway = |y: f32| x + (y * 0.05 + time * 5.0).sin() * 1.6 * (1.0 - y / bottom.max(1.0));
    let width = |y: f32| 2.4 + ((y * 0.09 - time * 3.0).sin().max(0.0)) * 2.2;
    let steps = (bottom / 4.0).max(1.0) as i32;
    let height = |i: i32| i as f32 * bottom / steps as f32;
    for i in 0..=steps {
        let y = height(i);
        draw_circle(sway(y), y, width(y) + 1.5, ink);
    }
    for i in 0..=steps {
        let y = height(i);
        draw_circle(sway(y), y, width(y), color);
    }
    for i in 0..=steps {
        let y = height(i);
        let shine = Color::from_rgba(245, 255, 220, 190);
        draw_rectangle(sway(y) - 1.6, y - 2.2, 1.2, 4.4, shine);
    }
}

/// Crooked tooth that grows sideways out of the wall at `x`.
fn draw_wall_tooth(assets: &AssetManager, x: f32, y: f32, length: f32) {
    // The fang on the sheet is 25 pixels long and points upwards.
    let pose = Pose {
        rotation: length.signum() * std::f32::consts::FRAC_PI_2,
        scale: (1.1, length.abs() / 25.0),
        ..Default::default()
    };
    let at = vec2(x - length.signum() * 2.0, y);
    assets.sheets.draw(
        Sheet::Traps,
        scenery::FANG_FRAME,
        at,
        vec2(32.0, 33.0),
        pose,
    );
}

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

    let boosting = race.boost_timer > 0.0;
    let tint = if boosting {
        Color::from_rgba(120, 180, 230, 255)
    } else {
        // Dimmed, so that rocks and rings stand out.
        Color::from_rgba(186, 172, 196, 255)
    };
    let reach = vec2(max_rx, max_ry);
    draw_gullet(
        assets,
        vec2(cx, cy),
        reach,
        race.tunnel_scroll,
        state.sim_time,
        tint,
    );
    // Faint light at the far end.
    for i in 0..5 {
        let r = 5.0 + i as f32 * 5.0;
        draw_ellipse(cx, cy, r * 1.3, r, 0.0, Color::new(0.85, 0.55, 1.0, 0.10));
    }
    // Spit flies past; in turbo it turns into long streaks.
    for i in 0..26 {
        let seed = i as f32 * 2.399;
        let speed = if boosting { 1.9 } else { 0.7 };
        let life = (state.sim_time * speed + seed * 0.618).fract();
        let out = 0.08 + life * life * 1.5;
        let tail = out * if boosting { 0.72 } else { 0.93 };
        let dir = vec2(seed.cos() * max_rx, seed.sin() * max_ry);
        let (a, b) = (vec2(cx, cy) + dir * tail, vec2(cx, cy) + dir * out);
        let color = if boosting {
            Color::new(0.65, 1.0, 1.0, life * 0.85)
        } else {
            Color::new(1.0, 0.80, 0.85, life * 0.55)
        };
        draw_line(a.x, a.y, b.x, b.y, 1.0 + life * 2.0, color);
    }

    // Psy-Crow rival scooter scaled by relative distance.
    let rel = (race.psycrow_distance - race.jim_distance).clamp(-220.0, 320.0);
    if rel > -120.0 && race.finish_age.is_none() {
        let crow_scale = (1.0 - ((rel + 120.0) / 480.0)).clamp(0.28, 1.15);
        let crow_x = cx + (state.sim_time * 1.9).sin() * 65.0 * crow_scale;
        let crow_y = cy - 35.0 * crow_scale + (state.sim_time * 3.1).cos() * 18.0;
        let size = 48.0 * crow_scale;
        draw_special(
            assets,
            16 + (state.sim_time * 12.0) as u32 % 2,
            vec2(crow_x, crow_y),
            CENTER,
            Pose {
                scale: (size / 70.0, size / 70.0),
                ..Default::default()
            },
        );
        // After the sign at the start has left.
        let age = state.elapsed_time - 2.8;
        if (0.0..LINE_SECS).contains(&age) {
            let tip = vec2(crow_x, crow_y - size * 0.6);
            draw_bubble(assets, TOASTER_START, age, tip, (0.0, view_w));
        }
    }

    // Depth-sorted tunnel objects (far to near).
    let mut sorted = race.objects.clone();
    sorted.sort_by(|a, b| b.z.total_cmp(&a.z));
    for obj in &sorted {
        let persp = (1.15 - obj.z).clamp(0.18, 1.15);
        let sx = cx + obj.lane_x * max_rx * persp;
        let sy = cy + obj.lane_y * max_ry * persp;
        let size = 56.0 * persp;
        let first = match obj.kind {
            TunnelObstacleKind::Asteroid => 18,
            TunnelObstacleKind::BoostSphere | TunnelObstacleKind::ShieldOrb => 20,
        };
        let tint = match obj.kind {
            TunnelObstacleKind::ShieldOrb => Color::from_rgba(120, 255, 160, 255),
            _ => WHITE,
        };
        draw_special(
            assets,
            first + (state.sim_time * 5.0) as u32 % 2,
            vec2(sx, sy),
            CENTER,
            Pose {
                scale: (size / 74.0, size / 74.0),
                tint,
                ..Default::default()
            },
        );
    }

    // Plasma shots traveling down the tunnel.
    for shot in &race.shots {
        let persp = (1.15 - shot.z).clamp(0.15, 1.15);
        let sx = cx + shot.lane_x * max_rx * persp;
        let sy = cy + shot.lane_y * max_ry * persp;
        let size = 0.9 * persp;
        assets.sheets.draw(
            Sheet::Effects,
            6 + (state.sim_time * 14.0) as u32 % 4,
            vec2(sx, sy),
            vec2(24.0, 24.0),
            Pose {
                scale: (size, size),
                rotation: -std::f32::consts::FRAC_PI_2,
                ..Default::default()
            },
        );
    }

    if let Some(age) = race.finish_age {
        draw_sneeze(state, assets, vec2(cx, cy), reach, age);
        return;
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
    assets.sheets.draw(
        Sheet::HeroBarrow,
        (state.sim_time * 12.0) as u32 % 4,
        vec2(jx, jy),
        vec2(38.0, 42.0),
        Pose {
            tint: rocket_tint,
            ..Default::default()
        },
    );
}

/// The gullet sneezes: the winner flies into the light, the loser tumbles past the viewer.
fn draw_sneeze(state: &GameState, assets: &AssetManager, center: Vec2, reach: Vec2, age: f32) {
    let race = &state.andy_race;
    let since = (age - SNEEZE_AT).max(0.0);
    let gather = (age / SNEEZE_AT).min(1.0);
    let shiver = vec2((age * 71.0).sin(), (age * 53.0).cos()) * gather * 3.0;
    let start = |side: f32| center + vec2(side * 74.0, 46.0) + shiver;
    // Place, size and rotation of a racer.
    let flight = |won: bool, side: f32| {
        let u = (since / 1.1).min(1.0);
        if won {
            let ease = 1.0 - (1.0 - u) * (1.0 - u);
            (
                start(side).lerp(center, ease),
                1.0 - 0.96 * ease,
                since * 9.0,
            )
        } else {
            let away = vec2(side * 330.0, 260.0) * u * u;
            (start(side) + away, 1.0 + 3.0 * u * u, -since * 5.0 * side)
        }
    };
    let draw_jakob = || {
        let from = center + vec2(race.jim_x * reach.x, race.jim_y * reach.y) * 0.88;
        let (at, size, rotation) = flight(race.player_won, -1.0);
        let pose = Pose {
            scale: (size, size),
            rotation,
            ..Default::default()
        };
        let at = from.lerp(at, (gather * 1.6).min(1.0));
        let frame = (state.sim_time * 12.0) as u32 % 4;
        let anchor = vec2(38.0, 42.0);
        assets
            .sheets
            .draw(Sheet::HeroBarrow, frame, at, anchor, pose);
    };
    let draw_toaster = || {
        let (at, size, rotation) = flight(!race.player_won, 1.0);
        let pose = Pose {
            scale: (size * 0.8, size * 0.8),
            rotation,
            ..Default::default()
        };
        let frame = 16 + (state.sim_time * 12.0) as u32 % 2;
        draw_special(assets, frame, at, CENTER, pose);
    };
    if race.player_won {
        draw_jakob();
    } else {
        draw_toaster();
    }
    for i in 0..46 {
        let seed = i as f32 * 2.399;
        let t = since - i as f32 * 0.008;
        if !(0.0..1.2).contains(&t) || since <= 0.0 {
            continue;
        }
        // Slime comes towards the viewer: outwards and bigger.
        let out = 0.06 + t * t * (1.3 + (seed * 5.0).sin().abs() * 1.6);
        let at = center + vec2(seed.cos() * reach.x, seed.sin() * reach.y) * out;
        let green = 0.75 + (seed * 3.0).sin() * 0.2;
        let pose = Pose {
            scale: (0.4 + out * 1.1, 0.5 + out * 1.7),
            rotation: seed + std::f32::consts::FRAC_PI_2,
            tint: Color::new(0.66, green, 0.12, 1.0),
            ..Default::default()
        };
        let frame = if i % 6 == 0 { 28 } else { 25 + i as u32 % 3 };
        assets
            .sheets
            .draw(Sheet::Effects, frame, at, vec2(24.0, 24.0), pose);
    }
    if race.player_won {
        draw_toaster();
    } else {
        draw_jakob();
    }

    let yellow = Color::from_rgba(255, 235, 110, 255);
    let (word, size) = if since > 0.0 {
        ("HATSCHI!", 1.6 + 2.0 * (since * 7.0).min(1.0))
    } else if gather < 0.45 {
        ("HA...", 1.2)
    } else {
        ("HAAA...", 1.6 + gather * 0.6)
    };
    let word_y = center.y - 112.0 + shiver.y;
    let print = |text: &str, y: f32, size: f32, color: Color| {
        assets
            .font
            .draw_centered_shadow(text, center.x, y, size, color);
    };
    print(word, word_y, size, yellow);
    if since > 0.5 {
        let result = if race.player_won {
            "JAKOB GEWINNT!"
        } else {
            "DER TOASTER GEWINNT!"
        };
        print(result, word_y + 46.0, 1.5, WHITE);
    }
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

    // Snot chasm: the soup sky seen through a green haze, between walls of old rubbish.
    let haze = Color::from_rgba(150, 235, 120, 255);
    let sky = Rect::new(0.0, 0.0, view_w, VIRTUAL_HEIGHT);
    assets.sheets.fill(Sheet::Far(Skin::Suppe), 0, sky, haze);
    let plate = Pose {
        tint: haze,
        ..Default::default()
    };
    let picture = scenery::sky_picture(state.sim_time);
    assets.sheets.draw(
        Sheet::Sky(Skin::Suppe),
        picture,
        scenery::SKY_CORNER,
        Vec2::ZERO,
        plate,
    );
    for (x, w) in [(0.0, left_x), (right_x, view_w - right_x)] {
        let wall = Rect::new(x, 0.0, w, VIRTUAL_HEIGHT);
        assets
            .sheets
            .fill(Sheet::Deep(Skin::Schrott), 0, wall, haze);
    }
    let mut row = 0;
    while row * 24 < VIRTUAL_HEIGHT as i32 - 40 {
        let y = 30.0 + row as f32 * 24.0;
        let length = 14.0 + (row * 7 % 3) as f32 * 3.5;
        draw_wall_tooth(assets, left_x, y, length);
        draw_wall_tooth(assets, right_x, y + 9.0, -length);
        row += 1;
    }

    let jx = duel.jim_x * x_scale;
    let mx = duel.mucus_x * x_scale;
    let mouth = vec2(view_w * 0.5, duel.monster_y + 6.0);
    // Way of the one whose cord tore: a last hop, then down into the mouth, ever smaller.
    let fall = |is_jakob: bool, from: Vec2| -> Option<(Vec2, f32, f32)> {
        let Some(meal) = duel.meal.filter(|meal| meal.is_jakob == is_jakob) else {
            return Some((from, 1.0, 0.0));
        };
        let t = meal.age / Meal::FALL_SECS;
        let hop = vec2(0.0, -60.0 * (t * std::f32::consts::PI).sin());
        (t < 1.0).then(|| (from.lerp(mouth, t * t) + hop, 1.0 - 0.55 * t * t, t * 7.0))
    };
    let jakob = fall(true, vec2(jx, duel.jim_y));
    let sepp = fall(false, vec2(mx, duel.mucus_y));

    // Elastic slime cords from the ceiling; a torn one snaps back.
    let (green, lime) = (
        Color::from_rgba(80, 205, 110, 255),
        Color::from_rgba(160, 225, 50, 255),
    );
    let cord_end = |is_jakob: bool, y: f32| match duel.meal {
        Some(meal) if meal.is_jakob == is_jakob => y * (1.0 - meal.age * 5.0).max(0.12),
        _ => y,
    };
    let time = state.sim_time;
    draw_slime_cord(jx, cord_end(true, duel.jim_y - 16.0), green, time);
    draw_slime_cord(mx, cord_end(false, duel.mucus_y - 40.0), lime, time + 1.0);

    if duel.meal.is_some() {
        draw_snot_monster(state, assets, view_w);
    }

    // Major Mucus & Jim.
    // The respite at the start of a round does not come from a hit.
    let struck = duel.meal.is_none() && duel.mucus_ai_timer > 0.5;
    let mucus_tint = if duel.mucus_invuln_timer > 0.0 && struck {
        Color::from_rgba(255, 150, 150, 255)
    } else {
        WHITE
    };
    if let Some((at, size, rotation)) = sepp {
        assets.sheets.draw(
            Sheet::Sepp,
            (state.sim_time * 9.0) as u32 % 8,
            at,
            // The cord ends at the tip of his funnel.
            vec2(50.0, 48.0),
            Pose {
                flip: jx < mx,
                tint: mucus_tint,
                scale: (size, size),
                rotation,
            },
        );
    }

    let jim_tint = if duel.jim_invuln_timer > 0.0 && struck {
        Color::from_rgba(255, 150, 150, 255)
    } else {
        WHITE
    };
    if let Some((at, size, rotation)) = jakob {
        // The anchor is at his feet, he turns around his middle.
        let feet = at + Vec2::from_angle(rotation).rotate(vec2(0.0, 26.0 * size));
        assets.sheets.draw(
            Sheet::Hero,
            if duel.meal.is_some_and(|meal| meal.is_jakob) {
                34
            } else if duel.jim_whip_timer > 0.0 {
                41
            } else {
                fall_frame(state.sim_time)
            },
            feet,
            FEET_ANCHOR,
            Pose {
                flip: mx < jx,
                tint: jim_tint,
                scale: (size, size),
                rotation,
            },
        );
    }

    if duel.jim_whip_timer > 0.0 && duel.meal.is_none() {
        let dir = if mx >= jx { 1.0 } else { -1.0 };
        let from = vec2(jx, duel.jim_y - 8.0);
        let to = vec2(jx + dir * 72.0, duel.jim_y - 6.0);
        draw_neck(assets, from, to, 0.0);
        draw_flying_head(assets, to, vec2(dir, 0.0), true, 1.0);
    }

    if duel.meal.is_none() {
        draw_snot_monster(state, assets, view_w);
    }
    if let Some(meal) = duel.meal.filter(|meal| meal.age > Meal::FALL_SECS) {
        draw_leftovers(assets, mouth, &meal);
    }
    let speech = match duel.meal {
        // This clock starts anew with every round.
        None => Some((SEPP_ROUNDS[duel.round as usize - 1], duel.mucus_ai_timer)),
        Some(meal) if meal.is_jakob => Some((SEPP_WINS, meal.age - Meal::FALL_SECS)),
        Some(_) => None,
    };
    if let Some((line, age)) = speech.filter(|(_, age)| *age > 0.0 && *age < LINE_SECS) {
        // Beside his head, the cord is above it.
        let tip = vec2(mx, duel.mucus_y - 44.0);
        draw_bubble(assets, line, age, tip, (0.0, view_w));
    }
}

/// Crumbs fly while it chews, then the monster says what it thinks of the meal.
fn draw_leftovers(assets: &AssetManager, mouth: Vec2, meal: &Meal) {
    let colors = if meal.is_jakob {
        [(222, 120, 70), (70, 150, 190), (120, 190, 60)]
    } else {
        [(160, 225, 50), (205, 60, 50), (240, 230, 190)]
    };
    let since = meal.age - Meal::FALL_SECS;
    let splash = |frame: u32, at: Vec2, size: f32, rotation: f32, tint: Color| {
        let pose = Pose {
            scale: (size, size),
            rotation,
            tint,
            ..Default::default()
        };
        assets
            .sheets
            .draw(Sheet::Effects, frame, at, vec2(24.0, 24.0), pose);
    };
    for i in 0..26 {
        let seed = i as f32 * 2.399;
        // One splash for each of the three bites.
        let t = since - (i / 9) as f32 * 0.28;
        if !(0.0..0.8).contains(&t) {
            continue;
        }
        let speed = 70.0 + (seed * 7.0).sin().abs() * 110.0;
        let vel = vec2(seed.sin() * speed, 330.0 * t - 190.0 - speed * 0.4);
        let (r, g, b) = colors[i % 3];
        let size = 0.35 + (seed * 3.0).cos().abs() * 0.3;
        // A drop, or a chunk of something.
        let frame = if i % 3 == 1 { 27 } else { 28 };
        let tint = Color::from_rgba(r, g, b, 255);
        splash(frame, mouth + vel * t, size, seed + t * 6.0, tint);
    }
    let burp = meal.age - Meal::BURP_AT;
    if burp > 0.0 {
        for i in 0..7 {
            let seed = i as f32 * 1.7;
            let out = burp.sqrt() * (50.0 + 13.0 * i as f32);
            let at = mouth + vec2(seed.sin() * out * 0.7, -out);
            let tint = Color::new(0.65, 0.9, 0.25, (0.85 - burp).max(0.0));
            splash(25 + i % 2, at, 0.8 + burp * 1.4, seed + burp, tint);
        }
        if meal.is_jakob {
            // The head tastes of nothing.
            let at = mouth + vec2(-330.0 * burp, (420.0 * burp - 520.0) * burp);
            draw_flying_head(assets, at, Vec2::from_angle(burp * 11.0), true, 1.0);
        }
    }
    let (word, age) = if meal.age < Meal::BURP_AT {
        ("HAPS!", since)
    } else {
        ("RÜLPS!", burp)
    };
    let size = 1.4 + 1.6 * (age * 7.0).min(1.0);
    let y = mouth.y - 104.0 - age * 22.0;
    let yellow = Color::from_rgba(255, 235, 110, 255);
    assets
        .font
        .draw_centered_shadow(word, mouth.x, y, size, yellow);
}

/// Giant slime monster snapping at the bottom.
fn draw_snot_monster(state: &GameState, assets: &AssetManager, view_w: f32) {
    let duel = &state.snot_duel;
    // Open for whoever falls and for the burp, in between it chews.
    let biting = match duel.meal {
        Some(meal) if meal.age < Meal::FALL_SECS || meal.age > Meal::BURP_AT => true,
        Some(meal) => ((meal.age - Meal::FALL_SECS) * 11.0) as u32 % 2 == 1,
        None => duel.monster_bite_timer > 0.0,
    };
    let chewing = duel.meal.is_some();
    let bite_offset = if biting {
        -10.0
    } else {
        (state.sim_time * 3.0).sin() * 3.0
    };
    draw_special(
        assets,
        22 + biting as u32,
        vec2(view_w * 0.5, duel.monster_y + 36.0 + bite_offset),
        FEET,
        Pose {
            // Cheeks go wide when the jaw closes.
            scale: if chewing && !biting {
                (2.05, 0.92)
            } else {
                (1.9, 1.3)
            },
            ..Default::default()
        },
    );
}
