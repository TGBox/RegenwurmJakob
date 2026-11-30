mod game;

use game::{GameState, CONTROLS_HINT, PLAYER_SIZE, WINDOW_HEIGHT, WINDOW_TITLE, WINDOW_WIDTH};
use macroquad::prelude::*;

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

#[macroquad::main(window_conf)]
async fn main() {
    let mut state = GameState::new(WINDOW_WIDTH as f32 / 2.0, WINDOW_HEIGHT as f32 / 2.0);
    let bg_color = Color::from_rgba(26, 27, 38, 255);
    let player_color = Color::from_rgba(122, 162, 247, 255);
    let text_color = Color::from_rgba(192, 202, 245, 255);

    loop {
        if is_key_pressed(KeyCode::Escape) {
            break;
        }
        if is_key_pressed(KeyCode::F11) {
            set_fullscreen(state.toggle_fullscreen());
        }

        let mut dir_x = 0.0_f32;
        let mut dir_y = 0.0_f32;
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            dir_x -= 1.0;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            dir_x += 1.0;
        }
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            dir_y -= 1.0;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            dir_y += 1.0;
        }

        let half = PLAYER_SIZE / 2.0;
        let max_x = (screen_width() - half).max(half);
        let max_y = (screen_height() - half).max(half);
        state.move_player(dir_x, dir_y, get_frame_time(), half, max_x, half, max_y);

        clear_background(bg_color);
        draw_rectangle(
            state.player_x - half,
            state.player_y - half,
            PLAYER_SIZE,
            PLAYER_SIZE,
            player_color,
        );
        draw_text("Willkommen bei RegenwurmJakob!", 24.0, 40.0, 28.0, WHITE);
        draw_text(CONTROLS_HINT, 24.0, 72.0, 20.0, text_color);

        next_frame().await;
    }
}
