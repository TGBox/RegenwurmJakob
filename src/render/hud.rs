//! German HUD, boss health bar, and retro menu overlays rendered using PixelFont.

use macroquad::prelude::*;

use crate::assets::atlas::SpriteKey;
use crate::assets::AssetManager;
use crate::game::boss::BossPhase;
use crate::game::constants::{UI_TITLE_SUBTITLE, VIRTUAL_HEIGHT};
use crate::game::{GameScreen, GameState};

pub fn draw_hud_and_screens(
    state: &GameState,
    assets: &AssetManager,
    view_w: f32,
    viewport: (i32, i32, i32, i32),
) {
    // Switch to crisp virtual screen-space camera matching the active aspect ratio (4:3 or 16:9).
    let cam = Camera2D {
        zoom: vec2(2.0 / view_w, 2.0 / VIRTUAL_HEIGHT),
        target: vec2(view_w * 0.5, VIRTUAL_HEIGHT * 0.5),
        viewport: Some(viewport),
        ..Default::default()
    };
    set_camera(&cam);

    if state.effects.flash_alpha > 0.0 {
        draw_rectangle(
            0.0,
            0.0,
            view_w,
            VIRTUAL_HEIGHT,
            Color::new(1.0, 1.0, 1.0, state.effects.flash_alpha),
        );
    }

    match state.screen {
        GameScreen::Playing => draw_playing_hud(state, assets, view_w),
        GameScreen::Paused => {
            draw_playing_hud(state, assets, view_w);
            draw_pause_overlay(state, assets, view_w);
        }
        GameScreen::Title => draw_title_screen(state, assets, view_w),
        GameScreen::Controls => draw_controls_screen(assets, view_w),
        GameScreen::GameOver => draw_game_over_screen(state, assets, view_w),
        GameScreen::LevelClear => draw_level_clear_screen(state, assets, view_w),
    }

    if state.display.crt_scanlines {
        draw_crt_overlay(view_w);
    }

    set_default_camera();
}

fn draw_playing_hud(state: &GameState, assets: &AssetManager, view_w: f32) {
    let font = &assets.font;
    let compact = view_w < 560.0;
    // Semi-transparent top HUD bar.
    draw_rectangle(0.0, 0.0, view_w, 34.0, Color::from_rgba(12, 14, 24, 185));
    draw_line(
        0.0,
        34.0,
        view_w,
        34.0,
        1.5,
        Color::from_rgba(78, 92, 128, 220),
    );

    // Left: Extra life worm icon + lives + suit health bar.
    assets.draw_sprite(SpriteKey::ExtraLife, 8.0, 5.0, 18.0, 20.0, false, WHITE);
    font.draw_text_shadow(
        &format!("x{}", state.player.lives),
        28.0,
        10.0,
        1.5,
        Color::from_rgba(255, 225, 110, 255),
    );

    let hp = state.player.health;
    let hp_color = if hp > 100 {
        Color::from_rgba(255, 120, 240, 255)
    } else if hp >= 50 {
        Color::from_rgba(95, 240, 130, 255)
    } else if hp >= 25 {
        Color::from_rgba(255, 205, 70, 255)
    } else {
        Color::from_rgba(255, 75, 75, 255)
    };
    let suit_bar_w = if compact { 78.0 } else { 100.0 };
    font.draw_text_shadow(
        &format!("ANZUG {hp}%"),
        62.0,
        5.0,
        if compact { 0.95 } else { 1.15 },
        WHITE,
    );
    draw_rectangle(
        62.0,
        18.0,
        suit_bar_w,
        8.0,
        Color::from_rgba(32, 34, 48, 255),
    );
    let bar_fill = (hp.min(100) as f32 / 100.0) * (suit_bar_w - 2.0);
    draw_rectangle(63.0, 19.0, bar_fill, 6.0, hp_color);
    if hp > 100 {
        let super_fill = ((hp - 100) as f32 / 100.0) * (suit_bar_w - 2.0);
        draw_rectangle(
            63.0,
            19.0,
            super_fill,
            6.0,
            Color::from_rgba(255, 125, 245, 230),
        );
    }

    // Center: Zone & Score.
    let zone = state.current_zone();
    let zone_label = if compact {
        format!("ZONE {zone}")
    } else {
        format!("NEW JUNK CITY — ZONE {zone}")
    };
    let center_scale = if compact { 0.9 } else { 1.1 };
    font.draw_centered_shadow(
        &zone_label,
        view_w * 0.5,
        5.0,
        center_scale,
        Color::from_rgba(255, 215, 100, 255),
    );
    font.draw_centered_shadow(
        &format!("PUNKTE {:06}", state.score),
        view_w * 0.5,
        18.0,
        if compact { 0.95 } else { 1.2 },
        WHITE,
    );

    // Right: Plasma & Mega Plasma ammo + optional flags.
    let plasma = state.player.plasma_ammo as i32;
    let right_x = if compact {
        view_w - 126.0
    } else {
        view_w - 154.0
    };
    let plasma_bar_w = if compact { 70.0 } else { 86.0 };
    font.draw_text_shadow(
        &format!("PLASMA {plasma:3}"),
        right_x,
        5.0,
        if compact { 0.95 } else { 1.1 },
        Color::from_rgba(95, 230, 255, 255),
    );
    draw_rectangle(
        right_x,
        18.0,
        plasma_bar_w,
        7.0,
        Color::from_rgba(28, 34, 46, 255),
    );
    let plasma_w = ((plasma.min(100) as f32) / 100.0) * (plasma_bar_w - 2.0);
    draw_rectangle(
        right_x + 1.0,
        19.0,
        plasma_w,
        5.0,
        Color::from_rgba(80, 225, 255, 255),
    );
    font.draw_text_shadow(
        &format!("MEGA {}", state.player.mega_ammo),
        if compact {
            view_w - 50.0
        } else {
            view_w - 60.0
        },
        10.0,
        if compact { 0.95 } else { 1.15 },
        Color::from_rgba(255, 175, 65, 255),
    );

    // Quick status badges (Mute / 4:3).
    if state.display.muted {
        font.draw_text_shadow(
            "STUMM",
            8.0,
            38.0,
            1.0,
            Color::from_rgba(255, 120, 120, 255),
        );
    }

    // Boss health bar at bottom center when Chuck is active.
    if state.boss.active && state.boss.phase != BossPhase::Defeated {
        let bw = 280.0;
        let bx = (view_w - bw) * 0.5;
        let by = VIRTUAL_HEIGHT - 30.0;
        draw_rectangle(
            bx - 4.0,
            by - 14.0,
            bw + 8.0,
            28.0,
            Color::from_rgba(14, 14, 22, 210),
        );
        font.draw_centered_shadow(
            "CHUCK — SCHROTTPLATZ-KÖNIG",
            view_w * 0.5,
            by - 11.0,
            1.1,
            Color::from_rgba(255, 110, 95, 255),
        );
        draw_rectangle(bx, by, bw, 10.0, Color::from_rgba(45, 22, 26, 255));
        let fill = (state.boss.hp as f32 / state.boss.max_hp as f32) * (bw - 2.0);
        let boss_bar_col = match state.boss.phase {
            BossPhase::Phase1 => Color::from_rgba(130, 225, 85, 255),
            BossPhase::Phase2 => Color::from_rgba(255, 185, 45, 255),
            _ => Color::from_rgba(255, 65, 65, 255),
        };
        draw_rectangle(bx + 1.0, by + 1.0, fill, 8.0, boss_bar_col);
    }
}

fn draw_title_screen(state: &GameState, assets: &AssetManager, view_w: f32) {
    let font = &assets.font;
    draw_rectangle(
        0.0,
        0.0,
        view_w,
        VIRTUAL_HEIGHT,
        Color::from_rgba(10, 12, 22, 170),
    );

    // Decorative Jim mascot sprite on title screen.
    let bob = (state.sim_time * 3.0).sin() * 4.0;
    assets.draw_sprite(
        SpriteKey::JimIdle,
        view_w * 0.5 - 24.0,
        42.0 + bob,
        48.0,
        68.0,
        false,
        WHITE,
    );

    font.draw_centered_shadow(
        "REGENWURM JAKOB",
        view_w * 0.5,
        118.0,
        2.5,
        Color::from_rgba(255, 220, 75, 255),
    );
    font.draw_centered_shadow(
        UI_TITLE_SUBTITLE,
        view_w * 0.5,
        148.0,
        1.25,
        Color::from_rgba(130, 230, 255, 255),
    );

    let items = [
        "NEUES SPIEL",
        "STEUERUNG",
        if state.display.is_fullscreen {
            "FENSTERMODUS (F11)"
        } else {
            "VOLLBILD (F11)"
        },
        "BEENDEN",
    ];
    for (idx, label) in items.iter().enumerate() {
        let y = 186.0 + idx as f32 * 26.0;
        let selected = state.menu_cursor == idx;
        let color = if selected {
            Color::from_rgba(115, 255, 145, 255)
        } else {
            Color::from_rgba(220, 224, 240, 255)
        };
        let text = if selected {
            format!("> {label} <")
        } else {
            (*label).to_owned()
        };
        font.draw_centered_shadow(&text, view_w * 0.5, y, 1.5, color);
    }

    let asset_info = if assets.external_sprites_loaded > 0 || assets.external_audio_loaded > 0 {
        format!(
            "ASSETS: {} SPRITES • {} AUDIO GELADEN",
            assets.external_sprites_loaded, assets.external_audio_loaded
        )
    } else {
        "MODUS: 16-BIT PROZEDURAL-GRAFIK & SYNTH-AUDIO (SIEHE assets/README.md)".to_owned()
    };
    let info_scale = if view_w < 560.0 { 0.72 } else { 0.95 };
    font.draw_centered_shadow(
        &asset_info,
        view_w * 0.5,
        304.0,
        info_scale,
        Color::from_rgba(165, 175, 200, 255),
    );
    font.draw_centered_shadow(
        "PFEILE/WASD: WÄHLEN • ENTER/LEERTASTE: BESTÄTIGEN • F10: 4:3 • F9: CRT",
        view_w * 0.5,
        332.0,
        info_scale,
        Color::from_rgba(195, 205, 230, 255),
    );
}

fn draw_controls_screen(assets: &AssetManager, view_w: f32) {
    let font = &assets.font;
    let compact = view_w < 560.0;
    let row_scale = if compact { 0.85 } else { 1.12 };
    let left_x = if compact { 14.0 } else { 44.0 };
    let right_x = if compact {
        view_w * 0.56
    } else {
        view_w * 0.53
    };
    draw_rectangle(
        0.0,
        0.0,
        view_w,
        VIRTUAL_HEIGHT,
        Color::from_rgba(10, 12, 22, 225),
    );
    font.draw_centered_shadow(
        "STEUERUNG — NEW JUNK CITY",
        view_w * 0.5,
        28.0,
        if compact { 1.55 } else { 1.8 },
        Color::from_rgba(255, 220, 75, 255),
    );

    let rows = [
        ("BEWEGEN / ZIELEN (8 WEGE)", "WASD oder PFEILTASTEN"),
        ("DUCKEN / DURCHFALLEN", "S / PFEIL RUNTER (+ SPRUNG)"),
        ("SPRINGEN / HELIKOPTER-KOPF", "LEERTASTE, Z, Y oder K"),
        ("PLASMA-BLASTER", "X, J oder STRG"),
        ("MEGA-PLASMA", "U, V oder UMSCHALT (SHIFT)"),
        ("KOPF-PEITSCHE & HAKEN-SCHWUNG", "E, C oder L"),
        ("PAUSE / MENÜ", "ESC oder P"),
        ("VOLLBILD / 4:3 / CRT / STUMM", "F11 / F10 / F9 / M"),
    ];
    for (i, (action, keys)) in rows.iter().enumerate() {
        let y = 76.0 + i as f32 * 27.0;
        font.draw_text_shadow(
            action,
            left_x,
            y,
            row_scale,
            Color::from_rgba(130, 230, 255, 255),
        );
        font.draw_text_shadow(keys, right_x, y, row_scale, WHITE);
    }

    font.draw_centered_shadow(
        "ENTER oder ESC DRÜCKEN FÜR ZURÜCK",
        view_w * 0.5,
        322.0,
        1.25,
        Color::from_rgba(115, 255, 145, 255),
    );
}

fn draw_pause_overlay(state: &GameState, assets: &AssetManager, view_w: f32) {
    let font = &assets.font;
    draw_rectangle(
        0.0,
        0.0,
        view_w,
        VIRTUAL_HEIGHT,
        Color::from_rgba(8, 10, 18, 180),
    );
    draw_rectangle(
        view_w * 0.5 - 165.0,
        74.0,
        330.0,
        214.0,
        Color::from_rgba(24, 28, 44, 240),
    );
    draw_rectangle_lines(
        view_w * 0.5 - 165.0,
        74.0,
        330.0,
        214.0,
        2.0,
        Color::from_rgba(110, 180, 255, 255),
    );

    font.draw_centered_shadow(
        "PAUSE",
        view_w * 0.5,
        90.0,
        2.0,
        Color::from_rgba(255, 220, 75, 255),
    );
    let items = [
        "WEITERSPIELEN",
        "LEVEL NEUSTARTEN",
        if state.display.is_fullscreen {
            "FENSTERMODUS (F11)"
        } else {
            "VOLLBILD (F11)"
        },
        if state.display.muted {
            "TON: AUS (M)"
        } else {
            "TON: AN (M)"
        },
        "HAUPTMENÜ",
    ];
    for (idx, label) in items.iter().enumerate() {
        let y = 132.0 + idx as f32 * 26.0;
        let selected = state.menu_cursor == idx;
        let color = if selected {
            Color::from_rgba(115, 255, 145, 255)
        } else {
            WHITE
        };
        let text = if selected {
            format!("> {label} <")
        } else {
            (*label).to_owned()
        };
        font.draw_centered_shadow(&text, view_w * 0.5, y, 1.35, color);
    }
}

fn draw_game_over_screen(state: &GameState, assets: &AssetManager, view_w: f32) {
    let font = &assets.font;
    draw_rectangle(
        0.0,
        0.0,
        view_w,
        VIRTUAL_HEIGHT,
        Color::from_rgba(18, 6, 10, 225),
    );
    font.draw_centered_shadow(
        "SPIEL VORBEI",
        view_w * 0.5,
        66.0,
        2.5,
        Color::from_rgba(255, 85, 85, 255),
    );
    font.draw_centered_shadow(
        &format!(
            "ERREICHTE ZONE: {}  •  PUNKTE: {:06}",
            state.current_zone(),
            state.score
        ),
        view_w * 0.5,
        132.0,
        1.25,
        WHITE,
    );

    for (idx, label) in ["NOCHMAL VERSUCHEN", "HAUPTMENÜ"].iter().enumerate() {
        let y = 196.0 + idx as f32 * 30.0;
        let selected = state.menu_cursor == idx;
        let col = if selected {
            Color::from_rgba(115, 255, 145, 255)
        } else {
            WHITE
        };
        let text = if selected {
            format!("> {label} <")
        } else {
            (*label).to_owned()
        };
        font.draw_centered_shadow(&text, view_w * 0.5, y, 1.5, col);
    }
}

fn draw_level_clear_screen(state: &GameState, assets: &AssetManager, view_w: f32) {
    let font = &assets.font;
    draw_rectangle(
        0.0,
        0.0,
        view_w,
        VIRTUAL_HEIGHT,
        Color::from_rgba(10, 18, 28, 225),
    );
    font.draw_centered_shadow(
        "GROOVY! LEVEL GESCHAFFT!",
        view_w * 0.5,
        48.0,
        2.0,
        Color::from_rgba(115, 255, 145, 255),
    );
    font.draw_centered_shadow(
        "NEW JUNK CITY ABGESCHLOSSEN — CHUCK BESIEGT!",
        view_w * 0.5,
        88.0,
        1.2,
        Color::from_rgba(255, 225, 95, 255),
    );

    let mins = (state.elapsed_time as u32) / 60;
    let secs = (state.elapsed_time as u32) % 60;
    let cow_status = if state.cow_launched {
        "JA (MUUUH!)"
    } else {
        "AUS DEM ORBIT GELANDET"
    };
    let stats = [
        format!("PUNKTE: {:06}", state.score),
        format!("ZEIT:   {:02}:{:02}", mins, secs),
        format!("GEGNER BESIEGT: {}", state.enemies_defeated),
        format!("KUH-KATAPULT: {cow_status}"),
    ];
    for (i, line) in stats.iter().enumerate() {
        font.draw_centered_shadow(line, view_w * 0.5, 128.0 + i as f32 * 22.0, 1.25, WHITE);
    }

    for (idx, label) in ["NOCHMAL SPIELEN", "HAUPTMENÜ"].iter().enumerate() {
        let y = 244.0 + idx as f32 * 30.0;
        let selected = state.menu_cursor == idx;
        let col = if selected {
            Color::from_rgba(115, 255, 145, 255)
        } else {
            WHITE
        };
        let text = if selected {
            format!("> {label} <")
        } else {
            (*label).to_owned()
        };
        font.draw_centered_shadow(&text, view_w * 0.5, y, 1.5, col);
    }
}

fn draw_crt_overlay(view_w: f32) {
    let mut y = 0.0;
    while y < VIRTUAL_HEIGHT {
        draw_line(0.0, y, view_w, y, 1.0, Color::from_rgba(0, 0, 0, 52));
        y += 3.0;
    }
}
