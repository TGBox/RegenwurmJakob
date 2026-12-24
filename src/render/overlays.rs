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

    const SPOT_RADIUS: f32 = 98.0;
    const ROW: f32 = 2.0;
    let dark = Color::from_rgba(6, 10, 18, 215);
    let right = origin.x + view_w;
    let mut y = origin.y;
    while y < origin.y + VIRTUAL_HEIGHT {
        let dy = y + ROW * 0.5 - py;
        // Half width of the light in this row; a slight flicker makes it feel like a torch.
        let radius = SPOT_RADIUS + (state.sim_time * 9.0).sin() * 1.5;
        let half = (radius * radius - dy * dy).max(0.0).sqrt();
        let left_end = (px - half).clamp(origin.x, right);
        let right_start = (px + half).clamp(origin.x, right);
        draw_rectangle(origin.x, y, left_end - origin.x, ROW, dark);
        draw_rectangle(right_start, y, right - right_start, ROW, dark);
        y += ROW;
    }
    // Whatever lurks in the dark is given away by its glowing eyes.
    let blink = (state.sim_time * 0.7).fract() < 0.06;
    for enemy in state.level.enemies.iter().filter(|e| e.alive && !blink) {
        let c = enemy.center();
        if (c.x - px).hypot(c.y - py) < SPOT_RADIUS + 14.0 {
            continue;
        }
        let look = if c.x > px { -1.0 } else { 1.0 };
        for side in [-5.0, 5.0] {
            let glow = Color::from_rgba(255, 220, 70, 255);
            draw_circle(c.x + side, c.y - 4.0, 3.6, glow);
            draw_circle(
                c.x + side + look,
                c.y - 4.0,
                1.5,
                Color::from_rgba(120, 10, 20, 255),
            );
        }
    }
}

pub(super) fn draw_world_hitboxes(state: &GameState) {
    let pb = state.player.hitbox();
    draw_rectangle_lines(pb.x, pb.y, pb.w, pb.h, 1.5, GREEN);
    if let Some(wb) = state.player.whip_hitbox() {
        for s in wb.squares {
            draw_rectangle_lines(s.x, s.y, s.w, s.h, 1.5, MAGENTA);
        }
    }
    for e in &state.level.enemies {
        if e.alive {
            let eb = e.bounds();
            draw_rectangle_lines(eb.x, eb.y, eb.w, eb.h, 1.5, RED);
            let hb = e.hurtbox();
            draw_rectangle_lines(hb.x, hb.y, hb.w, hb.h, 1.0, YELLOW);
        }
    }
    if state.boss.active && state.boss.phase != BossPhase::Defeated {
        let bb = state.boss.bounds();
        draw_rectangle_lines(bb.x, bb.y, bb.w, bb.h, 1.5, ORANGE);
        let hb = state.boss.hurtbox();
        draw_rectangle_lines(hb.x, hb.y, hb.w, hb.h, 1.0, YELLOW);
    }
}

/// Actions whose key or button is shown inside the game world.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum KeyPrompt {
    Head,
    Shoot,
    /// Jump, which also confirms in menus.
    Jump,
    Mega,
}

/// Label for the device used last: keyboard key of the active scheme or gamepad button.
pub(super) fn prompt_label(state: &GameState, prompt: KeyPrompt) -> &'static str {
    use crate::game::save::ControlScheme;
    if state.uses_gamepad {
        let sony = state.gamepad_name.as_deref().is_some_and(|name| {
            let name = name.to_lowercase();
            ["sony", "playstation", "dualshock", "dualsense"]
                .iter()
                .any(|s| name.contains(s))
        });
        return match (prompt, sony) {
            (KeyPrompt::Head, false) => "B",
            (KeyPrompt::Head, true) => "KREIS",
            (KeyPrompt::Shoot, false) => "X",
            (KeyPrompt::Shoot, true) => "QUADRAT",
            (KeyPrompt::Jump, false) => "A",
            (KeyPrompt::Jump, true) => "X",
            (KeyPrompt::Mega, false) => "Y",
            (KeyPrompt::Mega, true) => "DREIECK",
        };
    }
    match (prompt, state.save_data.settings.control_scheme) {
        (KeyPrompt::Head, ControlScheme::Standard) => "E",
        (KeyPrompt::Head, ControlScheme::ClassicArrows) => "C",
        (KeyPrompt::Head, ControlScheme::LeftHanded) => "D",
        (KeyPrompt::Shoot, ControlScheme::LeftHanded) => "A",
        (KeyPrompt::Shoot, _) => "X",
        (KeyPrompt::Jump, _) => "LEERTASTE",
        (KeyPrompt::Mega, ControlScheme::Standard) => "U",
        (KeyPrompt::Mega, ControlScheme::ClassicArrows) => "V",
        (KeyPrompt::Mega, ControlScheme::LeftHanded) => "S",
    }
}

/// Round colored gamepad button or square key cap, centered on the given point.
pub(super) fn draw_key_prompt(
    state: &GameState,
    assets: &AssetManager,
    prompt: KeyPrompt,
    x: f32,
    y: f32,
) {
    let label = prompt_label(state, prompt);
    let half = (assets.font.measure_width(label, 1.0) * 0.5 + 4.0).max(8.5);
    let ink = Color::from_rgba(23, 13, 28, 255);
    let (fill, text) = match (state.uses_gamepad, prompt) {
        (true, KeyPrompt::Head) => (Color::from_rgba(214, 48, 52, 255), WHITE),
        (true, KeyPrompt::Jump) => (Color::from_rgba(70, 160, 60, 255), WHITE),
        (true, KeyPrompt::Mega) => (Color::from_rgba(226, 170, 30, 255), ink),
        (true, KeyPrompt::Shoot) => (Color::from_rgba(44, 110, 214, 255), WHITE),
        (false, _) => (Color::from_rgba(240, 236, 220, 255), ink),
    };
    if state.uses_gamepad && label.len() == 1 {
        draw_circle(x, y, 10.0, ink);
        draw_circle(x, y, 8.5, fill);
    } else {
        draw_rectangle(x - half - 1.5, y - 10.0, half * 2.0 + 3.0, 20.0, ink);
        draw_rectangle(x - half, y - 8.5, half * 2.0, 17.0, fill);
    }
    let w = assets.font.measure_width(label, 1.0);
    assets
        .font
        .draw_text(label, x - w * 0.5 + 0.5, y - 3.5, 1.0, text);
}

/// Speech bubble with its tail at `tip`; it pops up and stays inside the picture.
pub(super) fn draw_bubble(
    assets: &AssetManager,
    line: &str,
    age: f32,
    tip: Vec2,
    (view_left, view_w): (f32, f32),
) {
    const SCALE: f32 = 0.95;
    const HEIGHT: f32 = 22.0;
    let grow = (age * 9.0).clamp(0.0, 1.0);
    let w = (assets.font.measure_width(line, SCALE) + 22.0) * grow;
    let h = HEIGHT * grow;
    let half = w * 0.5 + 8.0;
    let x = tip.x.clamp(view_left + half, view_left + view_w - half);
    let bottom = tip.y - 10.0;
    let (ink, paper) = (
        Color::from_rgba(23, 13, 28, 255),
        Color::from_rgba(250, 240, 214, 255),
    );
    // Dark first, then the paper on top of it, so everything has one outline.
    for (grown, color) in [(2.0, ink), (0.0, paper)] {
        let left = x - w * 0.5;
        let slab = |inset_x: f32, inset_y: f32| {
            draw_rectangle(
                left + inset_x - grown,
                bottom - h + inset_y - grown,
                w - inset_x * 2.0 + grown * 2.0,
                h - inset_y * 2.0 + grown * 2.0,
                color,
            );
        };
        // Stepped corners like the rest of the pixels.
        slab(4.0, 0.0);
        slab(2.0, 2.0);
        slab(0.0, 4.0);
        let tail = tip.x.clamp(left + 14.0, left + (w - 14.0).max(14.0));
        for step in 0..5 {
            let wide = 12.0 - step as f32 * 2.0;
            draw_rectangle(
                tail - wide * 0.5 - grown,
                bottom + step as f32 * 2.0 - 1.0,
                wide + grown * 2.0,
                2.0 + grown,
                color,
            );
        }
    }
    if grow >= 1.0 {
        let y = bottom - HEIGHT * 0.5 - 4.0;
        let text_x = x - assets.font.measure_width(line, SCALE) * 0.5;
        assets.font.draw_text(line, text_x, y, SCALE, ink);
    }
}
