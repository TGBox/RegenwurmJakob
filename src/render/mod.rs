//! World renderer: parallax layers (Junkyard & Hell), pseudo-3D Andy Asteroids tunnel,
//! set-pieces, entities, Chuck & Evil the Cat bosses, FX, and F8 debug hitboxes.

mod actors;
mod compost;
mod garden;
pub mod hud;
mod overlays;
mod special_stages;
mod world;

use actors::*;
use compost::*;
use overlays::*;
use special_stages::*;
use world::*;

use macroquad::prelude::*;

use crate::assets::atlas::SpriteKey;
use crate::assets::AssetManager;
use crate::game::andy_asteroids::TunnelObstacleKind;
use crate::game::boss::{BossAction, BossKind, BossPhase};
use crate::game::constants::{RETRO_4_3_WIDTH, VIRTUAL_HEIGHT, VIRTUAL_WIDTH};
use crate::game::effects::EffectsState;
use crate::game::entities::{CatapultState, CompactorState, EnemyKind, PickupKind, ProjectileKind};
use crate::game::level::{HazardKind, PlatformKind, PlatformStyle, StageTheme};
use crate::game::math::Vec2 as GameVec2;
use crate::game::player::{Facing, PlayerAnimState};
use crate::game::{GameScreen, GameState};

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

    let in_asteroids = state.screen == GameScreen::AndyAsteroids
        || (state.screen == GameScreen::Paused
            && state.paused_from_screen == GameScreen::AndyAsteroids);
    let in_snot = state.screen == GameScreen::SnotAProblem
        || (state.screen == GameScreen::Paused
            && state.paused_from_screen == GameScreen::SnotAProblem);

    let in_garden = state.screen == GameScreen::Garden
        || (state.screen == GameScreen::Paused && state.paused_from_screen == GameScreen::Garden);

    if garden::shows_surface(state) {
        garden::draw_surface(state, view_w, viewport);
    } else if in_garden {
        garden::draw_garden(state, assets, view_w, viewport);
    } else if in_asteroids {
        draw_andy_asteroids(state, assets, view_w, viewport);
    } else if in_snot {
        draw_snot_a_problem(state, assets, view_w, viewport);
    } else {
        let origin = state.camera.render_origin();
        let world_cam = Camera2D {
            zoom: vec2(2.0 / view_w, 2.0 / VIRTUAL_HEIGHT),
            target: vec2(origin.x + view_w * 0.5, origin.y + VIRTUAL_HEIGHT * 0.5),
            viewport: Some(viewport),
            ..Default::default()
        };

        set_camera(&world_cam);
        draw_parallax_background(state.level.theme, origin, view_w, state.sim_time);
        draw_buried_boss(state);
        draw_platforms(state, origin.x, view_w);
        draw_hazards(state, origin.x, view_w);
        draw_set_pieces(state, assets);
        draw_pickups(state, assets);
        draw_enemies(state, assets);
        draw_boss_and_finale(state, assets);
        draw_ghost(state);
        draw_player(state, assets);
        draw_projectiles(state);
        draw_effects(&state.effects, assets);
        draw_dark_corridor_spotlight(state, origin, view_w);
        if state.display.debug_overlay {
            draw_world_hitboxes(state);
        }
    }

    hud::draw_hud_and_screens(state, assets, view_w, viewport);
}
