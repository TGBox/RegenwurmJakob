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
use game::garden::room::{Room, ROOM_DIR};
use game::save::ControlScheme;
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

fn gather_keyboard_input(scheme: ControlScheme) -> InputState {
    let (left, left_pressed, right, right_pressed, up, up_pressed, down, down_pressed) =
        match scheme {
            ControlScheme::Standard => (
                is_key_down(KeyCode::A) || is_key_down(KeyCode::Left),
                is_key_pressed(KeyCode::A) || is_key_pressed(KeyCode::Left),
                is_key_down(KeyCode::D) || is_key_down(KeyCode::Right),
                is_key_pressed(KeyCode::D) || is_key_pressed(KeyCode::Right),
                is_key_down(KeyCode::W) || is_key_down(KeyCode::Up),
                is_key_pressed(KeyCode::W) || is_key_pressed(KeyCode::Up),
                is_key_down(KeyCode::S) || is_key_down(KeyCode::Down),
                is_key_pressed(KeyCode::S) || is_key_pressed(KeyCode::Down),
            ),
            ControlScheme::ClassicArrows => (
                is_key_down(KeyCode::Left),
                is_key_pressed(KeyCode::Left),
                is_key_down(KeyCode::Right),
                is_key_pressed(KeyCode::Right),
                is_key_down(KeyCode::Up),
                is_key_pressed(KeyCode::Up),
                is_key_down(KeyCode::Down),
                is_key_pressed(KeyCode::Down),
            ),
            ControlScheme::LeftHanded => (
                is_key_down(KeyCode::J) || is_key_down(KeyCode::Left),
                is_key_pressed(KeyCode::J) || is_key_pressed(KeyCode::Left),
                is_key_down(KeyCode::L) || is_key_down(KeyCode::Right),
                is_key_pressed(KeyCode::L) || is_key_pressed(KeyCode::Right),
                is_key_down(KeyCode::I) || is_key_down(KeyCode::Up),
                is_key_pressed(KeyCode::I) || is_key_pressed(KeyCode::Up),
                is_key_down(KeyCode::K) || is_key_down(KeyCode::Down),
                is_key_pressed(KeyCode::K) || is_key_pressed(KeyCode::Down),
            ),
        };

    let (
        jump_held,
        jump_pressed,
        jump_released,
        shoot_held,
        shoot_pressed,
        mega_pressed,
        whip_held,
        whip_pressed,
    ) = match scheme {
        ControlScheme::Standard => (
            is_key_down(KeyCode::Space)
                || is_key_down(KeyCode::Z)
                || is_key_down(KeyCode::Y)
                || is_key_down(KeyCode::K),
            is_key_pressed(KeyCode::Space)
                || is_key_pressed(KeyCode::Z)
                || is_key_pressed(KeyCode::Y)
                || is_key_pressed(KeyCode::K),
            is_key_released(KeyCode::Space)
                || is_key_released(KeyCode::Z)
                || is_key_released(KeyCode::Y)
                || is_key_released(KeyCode::K),
            is_key_down(KeyCode::X)
                || is_key_down(KeyCode::J)
                || is_key_down(KeyCode::LeftControl)
                || is_key_down(KeyCode::RightControl),
            is_key_pressed(KeyCode::X)
                || is_key_pressed(KeyCode::J)
                || is_key_pressed(KeyCode::LeftControl)
                || is_key_pressed(KeyCode::RightControl),
            is_key_pressed(KeyCode::U)
                || is_key_pressed(KeyCode::V)
                || is_key_pressed(KeyCode::LeftShift)
                || is_key_pressed(KeyCode::RightShift),
            is_key_down(KeyCode::E) || is_key_down(KeyCode::C) || is_key_down(KeyCode::L),
            is_key_pressed(KeyCode::E) || is_key_pressed(KeyCode::C) || is_key_pressed(KeyCode::L),
        ),
        ControlScheme::ClassicArrows => (
            is_key_down(KeyCode::Z) || is_key_down(KeyCode::Y) || is_key_down(KeyCode::Space),
            is_key_pressed(KeyCode::Z)
                || is_key_pressed(KeyCode::Y)
                || is_key_pressed(KeyCode::Space),
            is_key_released(KeyCode::Z)
                || is_key_released(KeyCode::Y)
                || is_key_released(KeyCode::Space),
            is_key_down(KeyCode::X),
            is_key_pressed(KeyCode::X),
            is_key_pressed(KeyCode::V) || is_key_pressed(KeyCode::LeftShift),
            is_key_down(KeyCode::C),
            is_key_pressed(KeyCode::C),
        ),
        ControlScheme::LeftHanded => (
            is_key_down(KeyCode::Space),
            is_key_pressed(KeyCode::Space),
            is_key_released(KeyCode::Space),
            is_key_down(KeyCode::A) || is_key_down(KeyCode::F),
            is_key_pressed(KeyCode::A) || is_key_pressed(KeyCode::F),
            is_key_pressed(KeyCode::S) || is_key_pressed(KeyCode::G),
            is_key_down(KeyCode::D) || is_key_down(KeyCode::E),
            is_key_pressed(KeyCode::D) || is_key_pressed(KeyCode::E),
        ),
    };

    InputState {
        left,
        right,
        up,
        down,
        left_pressed,
        right_pressed,
        up_pressed,
        down_pressed,
        jump_held,
        jump_pressed,
        jump_released,
        shoot_held,
        shoot_pressed,
        mega_pressed,
        whip_held,
        whip_pressed,
        pause_pressed: is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::P),
        confirm_pressed: is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space),
        restart_pressed: is_key_pressed(KeyCode::R),
    }
}

/// Reads the current garden room from disk again, so edited maps can be played at once.
fn reload_garden_room(state: &mut GameState) {
    let Some(name) = Room::file_name(state.garden.room_index) else {
        return;
    };
    let message = match std::fs::read_to_string(Path::new(ROOM_DIR).join(name)) {
        Err(_) => format!("{name} NICHT GEFUNDEN"),
        Ok(source) => match state.garden.reload_room(&source) {
            Ok(()) => "RAUM NEU GELADEN!".to_owned(),
            Err(err) => format!("KARTENFEHLER: {err}"),
        },
    };
    state.show_toast(message, 3.5);
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut assets = AssetManager::load().await;
    let mut pad = GamepadManager::new();
    let save_path = Path::new(DEFAULT_SAVE_PATH);

    let mut state = GameState::new();
    state.apply_save(load_save_data(save_path));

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
        if is_key_pressed(KeyCode::F7) {
            let visible = state.display.toggle_ghost();
            state.show_toast(
                if visible {
                    "SPEEDRUN-GEIST AN"
                } else {
                    "SPEEDRUN-GEIST AUS"
                },
                1.5,
            );
        }
        if is_key_pressed(KeyCode::F8) {
            state.display.toggle_debug_overlay();
        }
        if is_key_pressed(KeyCode::F5) {
            if state.screen == GameScreen::Garden {
                reload_garden_room(&mut state);
            } else {
                state.request_asset_reload = true;
            }
        }
        if is_key_pressed(KeyCode::M) {
            state.display.toggle_muted();
        }

        let mut input = gather_keyboard_input(state.save_data.settings.control_scheme);
        let pad_input = pad.poll();
        state.note_input_device(&input, &pad_input);
        input.merge(&pad_input);
        state.gamepad_name = pad.connected_name();

        state.step(get_frame_time(), &input);

        if state.request_asset_reload {
            state.request_asset_reload = false;
            assets = AssetManager::load().await;
            state.show_toast("ASSETS NEU GELADEN!", 2.2);
        }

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
        assets.handle_events(
            &events,
            state.display.muted,
            state.save_data.settings.sfx_volume,
        );
        if state.uses_gamepad && state.save_data.settings.rumble {
            let strongest = events.iter().map(|event| event.rumble());
            pad.rumble(strongest.fold(0.0, f32::max));
        }
        assets.sync_bgm(
            state.screen,
            state.current_stage,
            state.boss.active,
            state.display.muted,
            state.save_data.settings.bgm_volume,
        );

        if state.screen == GameScreen::Title && is_key_pressed(KeyCode::Q) {
            break;
        }

        render::draw_frame(&state, &assets);
        next_frame().await;
    }
}
