//! German HUD, boss health bars, Andy Asteroids HUD, level select, highscores, and debug inspector.

use macroquad::prelude::*;

use crate::assets::atlas::SpriteKey;
use crate::assets::AssetManager;
use crate::game::boss::{BossKind, BossPhase};
use crate::game::constants::{UI_TITLE_SUBTITLE, VIRTUAL_HEIGHT};
use crate::game::level::StageId;
use crate::game::{GameScreen, GameState};

pub fn draw_hud_and_screens(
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
        GameScreen::AndyAsteroids => draw_asteroids_hud(state, assets, view_w),
        GameScreen::SnotAProblem => draw_snot_hud(state, assets, view_w),
        GameScreen::Paused => {
            match state.paused_from_screen {
                GameScreen::AndyAsteroids => draw_asteroids_hud(state, assets, view_w),
                GameScreen::SnotAProblem => draw_snot_hud(state, assets, view_w),
                _ => draw_playing_hud(state, assets, view_w),
            }
            draw_pause_overlay(state, assets, view_w);
        }
        GameScreen::Title => draw_title_screen(state, assets, view_w),
        GameScreen::LevelSelect => draw_level_select_screen(state, assets, view_w),
        GameScreen::HighScores => draw_high_scores_screen(state, assets, view_w),
        GameScreen::Controls => draw_controls_screen(assets, view_w),
        GameScreen::GameOver => draw_game_over_screen(state, assets, view_w),
        GameScreen::LevelClear => draw_level_clear_screen(state, assets, view_w),
        GameScreen::CampaignClear => draw_campaign_clear_screen(state, assets, view_w),
    }

    if state.display.debug_overlay {
        draw_debug_inspector(state, assets, view_w);
    }

    if state.display.crt_scanlines {
        draw_crt_overlay(view_w);
    }

    set_default_camera();
}

fn draw_playing_hud(state: &GameState, assets: &AssetManager, view_w: f32) {
    let font = &assets.font;
    let compact = view_w < 560.0;
    draw_rectangle(0.0, 0.0, view_w, 34.0, Color::from_rgba(12, 14, 24, 185));
    draw_line(
        0.0,
        34.0,
        view_w,
        34.0,
        1.5,
        Color::from_rgba(78, 92, 128, 220),
    );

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

    let zone = state.current_zone();
    let stage_short = match state.current_stage {
        StageId::NewJunkCity => "NEW JUNK CITY",
        StageId::AndyAsteroids => "ANDY ASTEROIDS",
        StageId::WhatTheHeck => "WHAT THE HECK?",
        StageId::DownTheTubes => "DOWN THE TUBES",
        StageId::SnotAProblem => "SNOT A PROBLEM",
    };
    let zone_label = if compact {
        format!("ZONE {zone}")
    } else {
        format!("{stage_short} — ZONE {zone}")
    };
    font.draw_centered_shadow(
        &zone_label,
        view_w * 0.5,
        5.0,
        if compact { 0.9 } else { 1.05 },
        Color::from_rgba(255, 215, 100, 255),
    );
    let shown_score = if state.campaign_mode {
        state.campaign_score + state.score
    } else {
        state.score
    };
    font.draw_centered_shadow(
        &format!("PUNKTE {:06}", shown_score),
        view_w * 0.5,
        18.0,
        if compact { 0.95 } else { 1.2 },
        WHITE,
    );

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

    if state.display.muted {
        font.draw_text_shadow(
            "STUMM",
            8.0,
            38.0,
            1.0,
            Color::from_rgba(255, 120, 120, 255),
        );
    }

    if state.player.in_submarine {
        let sub_y = if state.display.muted { 54.0 } else { 38.0 };
        let bar_w = if compact { 84.0 } else { 104.0 };
        let oxy = state.player.sub_oxygen.clamp(0.0, 100.0);
        let hull = state.player.sub_hull.clamp(0.0, 100.0);
        draw_rectangle(
            6.0,
            sub_y - 2.0,
            bar_w * 2.0 + 26.0,
            24.0,
            Color::from_rgba(8, 20, 34, 190),
        );
        font.draw_text_shadow(
            &format!("SAUERSTOFF {}%", oxy.round() as i32),
            10.0,
            sub_y,
            0.9,
            Color::from_rgba(120, 235, 255, 255),
        );
        draw_rectangle(
            10.0,
            sub_y + 11.0,
            bar_w,
            6.0,
            Color::from_rgba(20, 34, 48, 255),
        );
        draw_rectangle(
            11.0,
            sub_y + 12.0,
            (oxy / 100.0) * (bar_w - 2.0),
            4.0,
            if oxy < 25.0 {
                Color::from_rgba(255, 85, 85, 255)
            } else {
                Color::from_rgba(80, 225, 255, 255)
            },
        );

        let hull_x = 18.0 + bar_w;
        font.draw_text_shadow(
            &format!("HÜLLE {}%", hull.round() as i32),
            hull_x,
            sub_y,
            0.9,
            Color::from_rgba(255, 190, 95, 255),
        );
        draw_rectangle(
            hull_x,
            sub_y + 11.0,
            bar_w,
            6.0,
            Color::from_rgba(40, 26, 20, 255),
        );
        draw_rectangle(
            hull_x + 1.0,
            sub_y + 12.0,
            (hull / 100.0) * (bar_w - 2.0),
            4.0,
            Color::from_rgba(255, 155, 65, 255),
        );
    }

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
        let boss_title = match state.boss.kind {
            BossKind::Chuck => "CHUCK — SCHROTTPLATZ-KÖNIG",
            BossKind::EvilTheCat => "EVIL THE CAT — HÖLLENFÜRST",
            BossKind::MechaFeline => "MECHA-KATZE & BOB DER GOLDFISCH",
        };
        font.draw_centered_shadow(
            boss_title,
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

fn draw_snot_hud(state: &GameState, assets: &AssetManager, view_w: f32) {
    let font = &assets.font;
    let duel = &state.snot_duel;
    let compact = view_w < 560.0;
    draw_rectangle(0.0, 0.0, view_w, 38.0, Color::from_rgba(14, 24, 16, 205));
    draw_line(
        0.0,
        38.0,
        view_w,
        38.0,
        1.5,
        Color::from_rgba(115, 230, 95, 220),
    );

    assets.draw_sprite(SpriteKey::ExtraLife, 8.0, 7.0, 18.0, 20.0, false, WHITE);
    font.draw_text_shadow(
        &format!("x{}", state.player.lives),
        28.0,
        11.0,
        1.4,
        Color::from_rgba(255, 225, 110, 255),
    );

    let bar_w = if compact { 90.0 } else { 115.0 };
    let jim_hp = duel.jim_cord_hp.clamp(0, 100);
    font.draw_text_shadow(
        &format!("JIM SEIL {jim_hp}%"),
        62.0,
        6.0,
        0.95,
        Color::from_rgba(130, 240, 255, 255),
    );
    draw_rectangle(62.0, 20.0, bar_w, 8.0, Color::from_rgba(28, 32, 42, 255));
    draw_rectangle(
        63.0,
        21.0,
        (jim_hp as f32 / 100.0) * (bar_w - 2.0),
        6.0,
        if jim_hp <= 30 {
            Color::from_rgba(255, 80, 80, 255)
        } else {
            Color::from_rgba(95, 240, 130, 255)
        },
    );

    font.draw_centered_shadow(
        &format!("SNOT A PROBLEM — RUNDE {}/{}", duel.round, duel.max_rounds),
        view_w * 0.5,
        6.0,
        if compact { 0.95 } else { 1.1 },
        Color::from_rgba(180, 255, 135, 255),
    );
    font.draw_centered_shadow(
        &format!("PUNKTE: {:06}", state.score),
        view_w * 0.5,
        21.0,
        1.0,
        WHITE,
    );

    let mucus_hp = duel.mucus_cord_hp.clamp(0, 100);
    let rx = view_w - bar_w - 10.0;
    font.draw_text_shadow(
        &format!("MAJOR MUCUS {mucus_hp}%"),
        rx,
        6.0,
        0.95,
        Color::from_rgba(175, 255, 95, 255),
    );
    draw_rectangle(rx, 20.0, bar_w, 8.0, Color::from_rgba(28, 38, 24, 255));
    draw_rectangle(
        rx + 1.0,
        21.0,
        (mucus_hp as f32 / 100.0) * (bar_w - 2.0),
        6.0,
        Color::from_rgba(155, 240, 75, 255),
    );
}

fn draw_asteroids_hud(state: &GameState, assets: &AssetManager, view_w: f32) {
    let font = &assets.font;
    let race = &state.andy_race;
    draw_rectangle(0.0, 0.0, view_w, 36.0, Color::from_rgba(12, 14, 28, 200));

    font.draw_text_shadow(
        &format!("SCHILD {}", race.shield_hp),
        10.0,
        8.0,
        1.1,
        Color::from_rgba(110, 245, 155, 255),
    );
    font.draw_text_shadow(
        &format!("TURBO x{}", race.boost_charges),
        10.0,
        21.0,
        1.1,
        Color::from_rgba(95, 230, 255, 255),
    );

    // Center race progress bar showing Jim vs Psy-Crow!
    let bar_w = if view_w < 560.0 { 170.0 } else { 240.0 };
    let bx = (view_w - bar_w) * 0.5;
    font.draw_centered_shadow(
        "ANDY ASTEROIDS! — RENNEN",
        view_w * 0.5,
        4.0,
        0.95,
        Color::from_rgba(255, 220, 80, 255),
    );
    draw_rectangle(bx, 19.0, bar_w, 9.0, Color::from_rgba(32, 34, 52, 255));
    let crow_p = (race.psycrow_distance / race.finish_distance).clamp(0.0, 1.0);
    let jim_p = (race.jim_distance / race.finish_distance).clamp(0.0, 1.0);
    draw_circle(
        bx + crow_p * bar_w,
        23.5,
        5.0,
        Color::from_rgba(255, 90, 90, 255),
    );
    draw_circle(
        bx + jim_p * bar_w,
        23.5,
        5.0,
        Color::from_rgba(110, 250, 160, 255),
    );

    let shown_score = if state.campaign_mode {
        state.campaign_score + race.score_gained
    } else {
        race.score_gained
    };
    font.draw_text_shadow(
        &format!("PUNKTE {:06}", shown_score),
        view_w - 118.0,
        12.0,
        1.1,
        WHITE,
    );

    font.draw_centered_shadow(
        "STEUERN: WASD/STICK • TURBO: LEERTASTE/A • PLASMA: X/J",
        view_w * 0.5,
        VIRTUAL_HEIGHT - 16.0,
        0.85,
        Color::from_rgba(195, 210, 240, 215),
    );
}

fn draw_title_screen(state: &GameState, assets: &AssetManager, view_w: f32) {
    let font = &assets.font;
    draw_rectangle(
        0.0,
        0.0,
        view_w,
        VIRTUAL_HEIGHT,
        Color::from_rgba(10, 12, 22, 180),
    );

    let bob = (state.sim_time * 3.0).sin() * 4.0;
    assets.draw_sprite(
        SpriteKey::JimIdle,
        view_w * 0.5 - 22.0,
        22.0 + bob,
        44.0,
        62.0,
        false,
        WHITE,
    );

    font.draw_centered_shadow(
        "REGENWURM JAKOB",
        view_w * 0.5,
        92.0,
        2.3,
        Color::from_rgba(255, 220, 75, 255),
    );
    font.draw_centered_shadow(
        UI_TITLE_SUBTITLE,
        view_w * 0.5,
        120.0,
        1.1,
        Color::from_rgba(130, 230, 255, 255),
    );

    let items = [
        "KAMPAGNE STARTEN",
        "LEVEL-AUSWAHL",
        "BESTENLISTE",
        "STEUERUNG",
        if state.display.is_fullscreen {
            "FENSTERMODUS (F11)"
        } else {
            "VOLLBILD (F11)"
        },
        "BEENDEN",
    ];
    for (idx, label) in items.iter().enumerate() {
        let y = 148.0 + idx as f32 * 23.0;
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
        font.draw_centered_shadow(&text, view_w * 0.5, y, 1.35, color);
    }

    let info_scale = if view_w < 560.0 { 0.72 } else { 0.92 };
    let pad_info = match &state.gamepad_name {
        Some(name) => format!("GAMEPAD: {name}"),
        None => "GAMEPAD: NICHT ANGESCHLOSSEN (TASTATUR AKTIV)".to_owned(),
    };
    font.draw_centered_shadow(
        &pad_info,
        view_w * 0.5,
        296.0,
        info_scale,
        Color::from_rgba(145, 235, 185, 255),
    );
    let asset_info = if assets.external_sprites_loaded > 0 || assets.external_audio_loaded > 0 {
        format!(
            "ASSETS: {} SPRITES • {} AUDIO GELADEN",
            assets.external_sprites_loaded, assets.external_audio_loaded
        )
    } else {
        "MODUS: 16-BIT PROZEDURAL-GRAFIK & SYNTH-AUDIO (F8: INSPEKTOR)".to_owned()
    };
    font.draw_centered_shadow(
        &asset_info,
        view_w * 0.5,
        314.0,
        info_scale,
        Color::from_rgba(165, 175, 200, 255),
    );
    font.draw_centered_shadow(
        "F11: VOLLBILD • F10: 4:3 • F9: CRT • F8: DEBUG",
        view_w * 0.5,
        334.0,
        info_scale,
        Color::from_rgba(195, 205, 230, 255),
    );
}

fn draw_level_select_screen(state: &GameState, assets: &AssetManager, view_w: f32) {
    let font = &assets.font;
    let compact = view_w < 560.0;
    draw_rectangle(
        0.0,
        0.0,
        view_w,
        VIRTUAL_HEIGHT,
        Color::from_rgba(10, 12, 24, 225),
    );
    font.draw_centered_shadow(
        "LEVEL-AUSWAHL",
        view_w * 0.5,
        32.0,
        1.9,
        Color::from_rgba(255, 220, 75, 255),
    );

    for (idx, stage) in StageId::ALL.iter().enumerate() {
        let y = 66.0 + idx as f32 * 40.0;
        let selected = state.menu_cursor == idx;
        let col = if selected {
            Color::from_rgba(115, 255, 145, 255)
        } else {
            WHITE
        };
        let done_tag = if state.save_data.completed_stages[idx] {
            "[GESCHAFFT]"
        } else {
            "[OFFEN]"
        };
        let title = if selected {
            format!("> {} <", stage.title_de())
        } else {
            stage.title_de().to_owned()
        };
        font.draw_centered_shadow(
            &title,
            view_w * 0.5,
            y,
            if compact { 1.05 } else { 1.2 },
            col,
        );

        let best_score = state.save_data.best_stage_scores[idx];
        let best_time = match state.save_data.best_stage_times[idx] {
            Some(t) => format!("{:02}:{:02}", (t as u32) / 60, (t as u32) % 60),
            None => "--:--".to_owned(),
        };
        font.draw_centered_shadow(
            &format!("{done_tag}  REKORD: {best_score:06}  BESTZEIT: {best_time}"),
            view_w * 0.5,
            y + 17.0,
            if compact { 0.78 } else { 0.9 },
            Color::from_rgba(170, 200, 235, 255),
        );
    }

    let back_selected = state.menu_cursor == StageId::ALL.len();
    let back_text = if back_selected {
        "> ZURÜCK <"
    } else {
        "ZURÜCK"
    };
    font.draw_centered_shadow(
        back_text,
        view_w * 0.5,
        292.0,
        1.35,
        if back_selected {
            Color::from_rgba(115, 255, 145, 255)
        } else {
            WHITE
        },
    );
}

fn draw_high_scores_screen(state: &GameState, assets: &AssetManager, view_w: f32) {
    let font = &assets.font;
    let compact = view_w < 560.0;
    draw_rectangle(
        0.0,
        0.0,
        view_w,
        VIRTUAL_HEIGHT,
        Color::from_rgba(10, 14, 24, 225),
    );
    font.draw_centered_shadow(
        "BESTENLISTE — TOP 5",
        view_w * 0.5,
        32.0,
        1.9,
        Color::from_rgba(255, 220, 75, 255),
    );

    if state.save_data.high_scores.is_empty() {
        font.draw_centered_shadow(
            "NOCH KEINE EINTRÄGE — STARTE EIN LEVEL!",
            view_w * 0.5,
            150.0,
            if compact { 0.95 } else { 1.2 },
            Color::from_rgba(200, 210, 230, 255),
        );
    } else {
        for (i, entry) in state.save_data.high_scores.iter().enumerate() {
            let y = 94.0 + i as f32 * 34.0;
            let stage_name = match entry.stage_index {
                0 => "NEW JUNK CITY",
                1 => "ANDY ASTEROIDS",
                2 => "WHAT THE HECK?",
                3 => "DOWN THE TUBES",
                _ => "SNOT A PROBLEM",
            };
            let mins = (entry.elapsed_secs as u32) / 60;
            let secs = (entry.elapsed_secs as u32) % 60;
            let cow = if entry.cow_launched { " • KUH!" } else { "" };
            let line = format!(
                "{}. {:06} PUNKTE  •  {}  •  {:02}:{:02}{}",
                i + 1,
                entry.score,
                stage_name,
                mins,
                secs,
                cow
            );
            font.draw_centered_shadow(
                &line,
                view_w * 0.5,
                y,
                if compact { 0.85 } else { 1.1 },
                if i == 0 {
                    Color::from_rgba(255, 225, 95, 255)
                } else {
                    WHITE
                },
            );
        }
    }

    font.draw_centered_shadow(
        "ENTER oder ESC DRÜCKEN FÜR ZURÜCK",
        view_w * 0.5,
        318.0,
        1.2,
        Color::from_rgba(115, 255, 145, 255),
    );
}

fn draw_controls_screen(assets: &AssetManager, view_w: f32) {
    let font = &assets.font;
    let compact = view_w < 560.0;
    let row_scale = if compact { 0.82 } else { 1.05 };
    let left_x = if compact { 12.0 } else { 36.0 };
    let right_x = if compact {
        view_w * 0.52
    } else {
        view_w * 0.50
    };
    draw_rectangle(
        0.0,
        0.0,
        view_w,
        VIRTUAL_HEIGHT,
        Color::from_rgba(10, 12, 22, 225),
    );
    font.draw_centered_shadow(
        "STEUERUNG (TASTATUR & GAMEPAD)",
        view_w * 0.5,
        24.0,
        if compact { 1.45 } else { 1.75 },
        Color::from_rgba(255, 220, 75, 255),
    );

    let rows = [
        ("BEWEGEN / ZIELEN / SEIL", "WASD / PFEILE • STICK / D-PAD"),
        ("DUCKEN / DURCHFALLEN", "S / RUNTER • STICK RUNTER"),
        ("SPRINGEN / HELI / TURBO", "SPACE/Z/Y/K • PAD SOUTH (A)"),
        ("PLASMA-BLASTER", "X / J / STRG • PAD WEST (X) / RT"),
        ("MEGA-PLASMA", "U / V / SHIFT • PAD NORTH (Y) / RB"),
        ("PEITSCHE / HAKEN-SCHWUNG", "E / C / L • PAD EAST (B)"),
        ("PAUSE / NEUSTART", "ESC / P / R • START / SELECT"),
        (
            "VOLLBILD / 4:3 / CRT / DEBUG",
            "F11 / F10 / F9 / F8 (M: STUMM)",
        ),
    ];
    for (i, (action, keys)) in rows.iter().enumerate() {
        let y = 70.0 + i as f32 * 27.0;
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
            "{}  •  PUNKTE: {:06}",
            state.current_stage.title_de(),
            state.score
        ),
        view_w * 0.5,
        132.0,
        1.1,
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
        44.0,
        1.9,
        Color::from_rgba(115, 255, 145, 255),
    );

    let subtitle = match state.current_stage {
        StageId::NewJunkCity => "NEW JUNK CITY ABGESCHLOSSEN — CHUCK BESIEGT!",
        StageId::AndyAsteroids => {
            if state.andy_race.player_won {
                "PSY-CROW BESIEGT! (+1 EXTRALEBEN & +2000 PUNKTE)"
            } else {
                "TUNNELRENNEN BEENDET — AUF ZU LEVEL 2!"
            }
        }
        StageId::WhatTheHeck => "WHAT THE HECK? ABGESCHLOSSEN — EVIL THE CAT BESIEGT!",
        StageId::DownTheTubes => "DOWN THE TUBES ABGESCHLOSSEN — MECHA-KATZE BESIEGT!",
        StageId::SnotAProblem => "SNOT A PROBLEM ABGESCHLOSSEN — MAJOR MUCUS BESIEGT!",
    };
    font.draw_centered_shadow(
        subtitle,
        view_w * 0.5,
        84.0,
        if view_w < 560.0 { 0.85 } else { 1.1 },
        Color::from_rgba(255, 225, 95, 255),
    );

    let mins = (state.elapsed_time as u32) / 60;
    let secs = (state.elapsed_time as u32) % 60;
    let stats = [
        format!("LEVEL-PUNKTE: {:06}", state.score),
        format!("ZEIT:         {:02}:{:02}", mins, secs),
        format!("GEGNER:       {}", state.enemies_defeated),
    ];
    for (i, line) in stats.iter().enumerate() {
        font.draw_centered_shadow(line, view_w * 0.5, 128.0 + i as f32 * 24.0, 1.25, WHITE);
    }

    let primary_label = if state.campaign_mode && state.current_stage.next().is_some() {
        "NÄCHSTES LEVEL"
    } else {
        "NOCHMAL SPIELEN"
    };
    for (idx, label) in [primary_label, "HAUPTMENÜ"].iter().enumerate() {
        let y = 236.0 + idx as f32 * 30.0;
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

fn draw_campaign_clear_screen(state: &GameState, assets: &AssetManager, view_w: f32) {
    let font = &assets.font;
    draw_rectangle(
        0.0,
        0.0,
        view_w,
        VIRTUAL_HEIGHT,
        Color::from_rgba(16, 14, 30, 230),
    );
    font.draw_centered_shadow(
        "GROOVY! KAMPAGNE GESCHAFFT!",
        view_w * 0.5,
        52.0,
        1.8,
        Color::from_rgba(115, 255, 145, 255),
    );
    font.draw_centered_shadow(
        "ALLE 5 LEVEL & BOSSE GESCHAFFT!",
        view_w * 0.5,
        96.0,
        1.2,
        Color::from_rgba(255, 225, 95, 255),
    );
    font.draw_centered_shadow(
        &format!("GESAMTPUNKTE: {:06}", state.campaign_score),
        view_w * 0.5,
        148.0,
        1.5,
        WHITE,
    );
    font.draw_centered_shadow(
        &format!("VERBLEIBENDE LEBEN: {}", state.player.lives),
        view_w * 0.5,
        178.0,
        1.2,
        Color::from_rgba(130, 230, 255, 255),
    );

    for (idx, label) in ["NEUE KAMPAGNE", "HAUPTMENÜ"].iter().enumerate() {
        let y = 238.0 + idx as f32 * 30.0;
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

fn draw_debug_inspector(state: &GameState, assets: &AssetManager, _view_w: f32) {
    let font = &assets.font;
    draw_rectangle(6.0, 40.0, 290.0, 80.0, Color::from_rgba(0, 0, 0, 195));
    draw_rectangle_lines(
        6.0,
        40.0,
        290.0,
        80.0,
        1.0,
        Color::from_rgba(110, 255, 145, 220),
    );
    let fps = get_fps();
    let lines = [
        format!("DEBUG (F8) | FPS: {fps}"),
        format!(
            "POS: ({:.1}, {:.1}) VEL: ({:.0}, {:.0})",
            state.player.pos.x, state.player.pos.y, state.player.vel.x, state.player.vel.y
        ),
        format!(
            "ASSETS: {} EXT-SPRITES | {} EXT-AUDIO",
            assets.external_sprites_loaded, assets.external_audio_loaded
        ),
        format!("PAD: {}", state.gamepad_name.as_deref().unwrap_or("KEINS")),
    ];
    for (i, line) in lines.iter().enumerate() {
        font.draw_text_shadow(
            line,
            12.0,
            46.0 + i as f32 * 16.0,
            0.85,
            Color::from_rgba(140, 255, 165, 255),
        );
    }
}

fn draw_crt_overlay(view_w: f32) {
    let mut y = 0.0;
    while y < VIRTUAL_HEIGHT {
        draw_line(0.0, y, view_w, y, 1.0, Color::from_rgba(0, 0, 0, 52));
        y += 3.0;
    }
}
