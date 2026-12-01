//! Macroquad entry point: window configuration, keyboard + gamepad polling,
//! game loop, persistent save I/O, audio sync, and rendering.

mod assets;
mod game;
mod gamepad;
mod render;
mod save_io;

use std::path::Path;

use assets::AssetManager;
use game::constants::{WINDOW_HEIGHT, WINDOW_TITLE, WINDOW_WIDTH};
use game::{GameScreen, GameState, InputState};
use gamepad::GamepadManager;
use macroquad::prelude::*;
use save_io::{load_save_data, write_save_data_atomic, DEFAULT_SAVE_PATH};

fn window_conf() -> Conf {
    Conf {
        window_title: WINDOW_TITLE.to_owned(),
        window_width: WINDOW_WIDTH as i32,
        window_height: WINDOW_HEIGHT as i32,
        window_resizable: true,
        fullscreen: false,
        ..Default::default()
    }
}

fn gather_keyboard_input() -> InputState {
    let jump_held = is_key_down(KeyCode::Space)
        || is_key_down(KeyCode::Z)
        || is_key_down(KeyCode::Y)
        || is_key_down(KeyCode::K);
    let jump_pressed = is_key_pressed(KeyCode::Space)
        || is_key_pressed(KeyCode::Z)
        || is_key_pressed(KeyCode::Y)
        || is_key_pressed(KeyCode::K);
    let jump_released = is_key_released(KeyCode::Space)
        || is_key_released(KeyCode::Z)
        || is_key_released(KeyCode::Y)
        || is_key_released(KeyCode::K);

    InputState {
        left: is_key_down(KeyCode::A) || is_key_down(KeyCode::Left),
        right: is_key_down(KeyCode::D) || is_key_down(KeyCode::Right),
        up: is_key_down(KeyCode::W) || is_key_down(KeyCode::Up),
        down: is_key_down(KeyCode::S) || is_key_down(KeyCode::Down),
        up_pressed: is_key_pressed(KeyCode::W) || is_key_pressed(KeyCode::Up),
        down_pressed: is_key_pressed(KeyCode::S) || is_key_pressed(KeyCode::Down),
        jump_held,
        jump_pressed,
        jump_released,
        shoot_held: is_key_down(KeyCode::X)
            || is_key_down(KeyCode::J)
            || is_key_down(KeyCode::LeftControl)
            || is_key_down(KeyCode::RightControl),
        shoot_pressed: is_key_pressed(KeyCode::X)
            || is_key_pressed(KeyCode::J)
            || is_key_pressed(KeyCode::LeftControl)
            || is_key_pressed(KeyCode::RightControl),
        mega_pressed: is_key_pressed(KeyCode::U)
            || is_key_pressed(KeyCode::V)
            || is_key_pressed(KeyCode::LeftShift)
            || is_key_pressed(KeyCode::RightShift),
        whip_pressed: is_key_pressed(KeyCode::E)
            || is_key_pressed(KeyCode::C)
            || is_key_pressed(KeyCode::L),
        pause_pressed: is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::P),
        confirm_pressed: is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space),
        restart_pressed: is_key_pressed(KeyCode::R),
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut assets = AssetManager::load().await;
    let mut pad = GamepadManager::new();
    let save_path = Path::new(DEFAULT_SAVE_PATH);

    let mut state = GameState::new();
    state.save_data = load_save_data(save_path);

    loop {
        if is_key_pressed(KeyCode::F11) {
            set_fullscreen(state.display.toggle_fullscreen());
        }
        if is_key_pressed(KeyCode::F10) {
            state.display.toggle_retro_4_3();
        }
        if is_key_pressed(KeyCode::F9) {
            state.display.toggle_crt_scanlines();
        }
        if is_key_pressed(KeyCode::F8) {
            state.display.toggle_debug_overlay();
        }
        if is_key_pressed(KeyCode::M) {
            state.display.toggle_muted();
        }

        let mut input = gather_keyboard_input();
        let pad_input = pad.poll();
        input.merge(&pad_input);
        state.gamepad_name = pad.connected_name();

        state.step(get_frame_time(), &input);

        if state.save_dirty {
            state.save_dirty = false;
            let _ = write_save_data_atomic(save_path, &state.save_data);
        }

        if state.request_fullscreen_toggle {
            state.request_fullscreen_toggle = false;
            set_fullscreen(state.display.toggle_fullscreen());
        }
        if state.should_exit {
            break;
        }

        let events = state.drain_events();
        assets.handle_events(&events, state.display.muted);
        assets.sync_bgm(
            state.screen,
            state.current_stage,
            state.boss.active,
            state.display.muted,
        );

        if state.screen == GameScreen::Title && is_key_pressed(KeyCode::Q) {
            break;
        }

        render::draw_frame(&state, &assets);
        next_frame().await;
    }
}
