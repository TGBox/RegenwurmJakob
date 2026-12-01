//! Overlays: dark-corridor spotlight and debug hitboxes.

use super::*;
pub(super) fn draw_dark_corridor_spotlight(state: &GameState, origin: GameVec2, view_w: f32) {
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

pub(super) fn draw_world_hitboxes(state: &GameState) {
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
