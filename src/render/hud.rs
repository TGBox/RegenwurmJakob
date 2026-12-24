//! German HUD, boss health bars, Andy Asteroids HUD, level select, highscores, and debug inspector.

use macroquad::prelude::*;

use super::actors::{draw_gadget, draw_gnome};
use super::bosses::{draw_boss_marching, draw_boss_result};
use super::hero::{dizzy_frame, idle_frame, rotor_frame, FEET_ANCHOR};
use super::overlays::{prompt_label, KeyPrompt};
use super::world::{draw_special, CENTER, FEET};
use crate::assets::sheets::{Pose, Sheet, Skin};
use crate::assets::AssetManager;
use crate::game::boss::{BossAction, BossKind, BossPhase};
use crate::game::constants::{
    DUEL_SIGN_SECS, ENTRANCE_BACK_SECS, ENTRANCE_ROAR_SECS, ENTRANCE_SECS, UI_TITLE_SUBTITLE,
    VIRTUAL_HEIGHT,
};
use crate::game::gnomes;
use crate::game::level::StageId;
use crate::game::medals::Lid;
use crate::game::tips;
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
        GameScreen::GardenTitle => super::garden::draw_garden_title(state, assets, view_w),
        GameScreen::Garden => super::garden::draw_garden_hud(state, assets, view_w),
        GameScreen::Paused => {
            match state.paused_from_screen {
                GameScreen::AndyAsteroids => draw_asteroids_hud(state, assets, view_w),
                GameScreen::SnotAProblem => draw_snot_hud(state, assets, view_w),
                GameScreen::Garden => super::garden::draw_garden_hud(state, assets, view_w),
                _ => draw_playing_hud(state, assets, view_w),
            }
            draw_pause_overlay(state, assets, view_w);
        }
        GameScreen::Title => draw_title_screen(state, assets, view_w),
        GameScreen::LevelSelect => draw_level_select_screen(state, assets, view_w),
        GameScreen::HighScores => draw_high_scores_screen(state, assets, view_w),
        GameScreen::Controls => draw_controls_screen(state, assets, view_w),
        GameScreen::Settings => draw_settings_screen(state, assets, view_w),
        GameScreen::GameOver => draw_game_over_screen(state, assets, view_w),
        GameScreen::LevelClear if state.current_stage == StageId::Garden => {
            super::garden::draw_garden_ending(state, assets, view_w)
        }
        GameScreen::LevelClear => draw_level_clear_screen(state, assets, view_w),
        GameScreen::CampaignClear => draw_campaign_clear_screen(state, assets, view_w),
    }

    if matches!(
        state.screen,
        GameScreen::Playing | GameScreen::AndyAsteroids | GameScreen::SnotAProblem
    ) {
        draw_stage_sign(state, assets, view_w);
    }

    if let Some((msg, _)) = &state.toast_message {
        let tw = (assets.font.measure_width(msg, 1.05) + 24.0).max(160.0);
        let tx = (view_w - tw) * 0.5;
        draw_rectangle(tx, 42.0, tw, 22.0, Color::from_rgba(14, 24, 38, 225));
        draw_rectangle_lines(
            tx,
            42.0,
            tw,
            22.0,
            1.5,
            Color::from_rgba(115, 255, 145, 255),
        );
        assets.font.draw_centered_shadow(
            msg,
            view_w * 0.5,
            48.0,
            1.05,
            Color::from_rgba(145, 255, 165, 255),
        );
    }

    if state.display.debug_overlay {
        draw_debug_inspector(state, assets, view_w);
    }

    if state.display.crt_scanlines {
        draw_crt_overlay(view_w);
    }

    set_default_camera();
}

/// Sign that swings in with the name of the stage and leaves again.
fn draw_stage_sign(state: &GameState, assets: &AssetManager, view_w: f32) {
    // Resting place, hidden place and time on the screen. In the race the first obstacles come
    // right at Jakob, so it stays at the lower edge there.
    let (rest, hidden, shown_secs) = match state.screen {
        GameScreen::AndyAsteroids => (258.0, VIRTUAL_HEIGHT + 12.0, 2.6),
        GameScreen::SnotAProblem => (78.0, -90.0, DUEL_SIGN_SECS),
        _ => (78.0, -90.0, 2.6),
    };
    let age = state.elapsed_time;
    if age >= shown_secs {
        return;
    }
    let (kind, name) = state
        .current_stage
        .title_de()
        .split_once(": ")
        .unwrap_or_default();
    let y = rest + sign_away(age, shown_secs) * (hidden - rest);
    draw_sign(assets, view_w, [kind, name, state.current_stage.motto()], y);
}

/// How far a sign is from its place (0 to 1) while it swings in and out.
fn sign_away(age: f32, shown_secs: f32) -> f32 {
    const SWING_SECS: f32 = 0.35;
    let away = (1.0 - age / SWING_SECS)
        .max((age - shown_secs) / SWING_SECS + 1.0)
        .clamp(0.0, 1.0);
    away * away
}

/// Board with a small line, a large name and a motto.
fn draw_sign(assets: &AssetManager, view_w: f32, [kind, name, motto]: [&str; 3], y: f32) {
    let font = &assets.font;
    let text_w = font
        .measure_width(name, 1.8)
        .max(font.measure_width(motto, 0.9));
    let w = (text_w + 44.0).min(view_w - 12.0);
    draw_board(assets, Rect::new((view_w - w) * 0.5, y, w, 70.0));
    let middle = view_w * 0.5;
    let yellow = Color::from_rgba(255, 225, 95, 255);
    let blue = Color::from_rgba(130, 230, 255, 255);
    font.draw_centered_shadow(kind, middle, y + 10.0, 0.9, blue);
    font.draw_centered_shadow(name, middle, y + 26.0, 1.8, yellow);
    font.draw_centered_shadow(motto, middle, y + 52.0, 0.9, WHITE);
}

fn draw_playing_hud(state: &GameState, assets: &AssetManager, view_w: f32) {
    let font = &assets.font;
    let compact = view_w < 560.0;
    draw_hud_shade(view_w);
    if let Some(text) = tips::tip(state) {
        draw_tip(state, assets, text, view_w);
    }

    draw_life_icon(assets, 17.0, 5.0 + 13.0);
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
    let suit = hp.min(100) as f32 / 100.0;
    draw_meter(62.0, 18.0, suit_bar_w, 9.0, suit, hp_color);
    if hp > 100 {
        let extra = (hp - 100) as f32 / 100.0;
        let pink = Color::from_rgba(255, 125, 245, 255);
        draw_meter(62.0, 18.0, suit_bar_w * extra, 9.0, 1.0, pink);
    }

    let zone = state.current_zone();
    let stage_short = match state.current_stage {
        StageId::NewJunkCity => "SCHROTTOPIA",
        StageId::AndyAsteroids => "SCHUBKARREN-RALLYE",
        StageId::WhatTheHeck => "AMT DES GRAUENS",
        StageId::DownTheTubes => "ROHRBRUCH",
        StageId::SnotAProblem => "SCHNODDER-DUELL",
        StageId::LevelFive => "SUPPENLABOR",
        StageId::ForPetesSake => "GASSI MIT KNÖDEL",
        StageId::Buttville => "OHRWURMHAUSEN",
        StageId::CompostCellar => "KOMPOSTKELLER",
        StageId::Garden => "JAKOBS GARTEN",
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
    draw_speedrun_timer(state, assets, view_w);

    // Both counters end at the right edge and grow to the left, up to PLASMA 1000 and MEGA 99.
    let plasma = state.player.plasma_ammo as i32;
    let bar_w = if compact { 70.0 } else { 86.0 };
    let (plasma_size, mega_size) = if compact { (0.95, 0.95) } else { (1.1, 1.15) };
    let plasma_text = format!("PLASMA {plasma:3}");
    let mega_text = format!("MEGA {}", state.player.mega_ammo);
    let mega_x = view_w - 6.0 - font.measure_width(&mega_text, mega_size);
    let plasma_w = font.measure_width(&plasma_text, plasma_size);
    let plasma_x = mega_x - 10.0 - plasma_w.max(bar_w);
    font.draw_text_shadow(
        &plasma_text,
        plasma_x,
        5.0,
        plasma_size,
        Color::from_rgba(95, 230, 255, 255),
    );
    let charge = plasma.min(100) as f32 / 100.0;
    let cyan = Color::from_rgba(80, 225, 255, 255);
    draw_meter(plasma_x, 18.0, bar_w, 9.0, charge, cyan);
    font.draw_text_shadow(
        &mega_text,
        mega_x,
        10.0,
        mega_size,
        Color::from_rgba(255, 175, 65, 255),
    );

    if let Some((gadget, left)) = state.player.gadget.filter(|_| !state.player.in_submarine) {
        let mut y = if state.display.muted { 60.0 } else { 44.0 };
        if state.peter_puppy.is_some() {
            // Below the way of the dumpling.
            y += 26.0;
        }
        draw_gadget(assets, gadget, vec2(20.0, y), 0.6, state.sim_time);
        let pink = Color::from_rgba(255, 160, 195, 255);
        font.draw_text_shadow(&format!("x{left}"), 36.0, y - 5.0, 1.2, pink);
    }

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
        let air = if compact { "LUFT" } else { "SAUERSTOFF" };
        font.draw_text_shadow(
            &format!("{air} {}%", oxy.round() as i32),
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

    if let Some(peter) = &state.peter_puppy {
        let bar_y = if state.display.muted { 54.0 } else { 38.0 };
        let pct = (peter.pos.x / peter.house_x.max(1.0)).clamp(0.0, 1.0);
        let status_txt = if peter.monster_timer > 0.0 {
            "KNÖDEL: MONSTER!"
        } else {
            "KNÖDEL -> KOCHTOPF"
        };
        let status_col = if peter.monster_timer > 0.0 {
            Color::from_rgba(255, 95, 95, 255)
        } else {
            Color::from_rgba(145, 255, 165, 255)
        };
        draw_rectangle(
            6.0,
            bar_y - 2.0,
            180.0,
            22.0,
            Color::from_rgba(16, 20, 34, 195),
        );
        font.draw_text_shadow(status_txt, 10.0, bar_y, 0.88, status_col);
        draw_rectangle(
            10.0,
            bar_y + 11.0,
            170.0,
            5.0,
            Color::from_rgba(34, 38, 52, 255),
        );
        draw_rectangle(11.0, bar_y + 12.0, 168.0 * pct, 3.0, status_col);
    }

    if state.boss.active && state.boss.phase != BossPhase::Defeated {
        let bw = 280.0;
        let bx = (view_w - bw) * 0.5;
        let by = VIRTUAL_HEIGHT - 30.0;
        let (name, epithet) = state.boss.kind.title();
        let left = match state.boss_entrance {
            Some(left) => left,
            None if state.boss.action == BossAction::Intro => ENTRANCE_SECS,
            None => 0.0,
        };
        let age = ENTRANCE_SECS - left;
        // The sign comes with the roar, in front of the soil and not of the boss.
        let (sign_age, sign_secs) = (
            age - ENTRANCE_ROAR_SECS + 0.35,
            ENTRANCE_SECS - ENTRANCE_ROAR_SECS + 0.35,
        );
        if age < ENTRANCE_SECS && sign_age > 0.0 {
            let y = 246.0 + sign_away(sign_age, sign_secs) * 130.0;
            draw_sign(assets, view_w, ["BOSS", name, epithet], y);
        } else if left <= 0.0 {
            font.draw_centered_shadow(
                &format!("{name} — {epithet}"),
                view_w * 0.5,
                by - 13.0,
                1.1,
                Color::from_rgba(255, 110, 95, 255),
            );
        }
        let boss_bar_col = match state.boss.phase {
            BossPhase::Phase1 => Color::from_rgba(130, 225, 85, 255),
            BossPhase::Phase2 => Color::from_rgba(255, 185, 45, 255),
            _ => Color::from_rgba(255, 65, 65, 255),
        };
        // The bar fills up during the entrance.
        let left = (state.boss.hp as f32 / state.boss.max_hp as f32)
            .min(age / (ENTRANCE_SECS - ENTRANCE_BACK_SECS));
        draw_meter(bx, by, bw, 13.0, left, boss_bar_col);
    }
}

fn draw_snot_hud(state: &GameState, assets: &AssetManager, view_w: f32) {
    let font = &assets.font;
    let duel = &state.snot_duel;
    let compact = view_w < 560.0;
    draw_hud_shade(view_w);
    if let Some(text) = tips::tip(state) {
        draw_tip(state, assets, text, view_w);
    }

    draw_life_icon(assets, 17.0, 7.0 + 13.0);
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
        &format!("JAKOB SEIL {jim_hp}%"),
        62.0,
        6.0,
        0.95,
        Color::from_rgba(130, 240, 255, 255),
    );
    let cord = if jim_hp <= 30 {
        Color::from_rgba(255, 80, 80, 255)
    } else {
        Color::from_rgba(95, 240, 130, 255)
    };
    draw_meter(62.0, 20.0, bar_w, 8.0, jim_hp as f32 / 100.0, cord);

    font.draw_centered_shadow(
        &format!(
            "{}RUNDE {}/{}",
            if compact { "" } else { "SCHNODDER-DUELL — " },
            duel.round,
            duel.max_rounds
        ),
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
        &format!("SEPP {mucus_hp}%"),
        rx,
        6.0,
        0.95,
        Color::from_rgba(175, 255, 95, 255),
    );
    let slime = Color::from_rgba(155, 240, 75, 255);
    draw_meter(rx, 20.0, bar_w, 8.0, mucus_hp as f32 / 100.0, slime);
}

fn draw_asteroids_hud(state: &GameState, assets: &AssetManager, view_w: f32) {
    let font = &assets.font;
    let race = &state.andy_race;
    draw_hud_shade(view_w);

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
        "SCHUBKARREN-RALLYE",
        view_w * 0.5,
        4.0,
        0.95,
        Color::from_rgba(255, 220, 80, 255),
    );
    let crow_p = (race.psycrow_distance / race.finish_distance).clamp(0.0, 1.0);
    let jim_p = (race.jim_distance / race.finish_distance).clamp(0.0, 1.0);
    let track = Color::from_rgba(110, 250, 160, 255);
    draw_meter(bx, 20.0, bar_w, 7.0, jim_p, track);
    // Both racers sit on the track as little heads.
    assets.sheets.draw(
        Sheet::Special,
        16,
        vec2(bx + crow_p * bar_w, 23.0),
        vec2(48.0, 48.0),
        Pose {
            scale: (0.25, 0.25),
            ..Default::default()
        },
    );
    draw_life_icon(assets, bx + jim_p * bar_w, 24.0);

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

    for i in 0..6 {
        let h = 26.0 - i as f32 * 4.0;
        draw_rectangle(
            0.0,
            VIRTUAL_HEIGHT - h,
            view_w,
            h,
            Color::new(0.05, 0.02, 0.08, 0.22),
        );
    }
    font.draw_centered_shadow(
        &if state.uses_gamepad {
            format!(
                "ROSA RINGE: TURBO • GRÜNE: SCHILD • ZÜNDEN: {} • PLASMA: {}",
                prompt_label(state, KeyPrompt::Jump),
                prompt_label(state, KeyPrompt::Shoot)
            )
        } else {
            "ROSA RINGE: TURBO • GRÜNE: SCHILD • ZÜNDEN: LEERTASTE • PLASMA: X/J".to_owned()
        },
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
        Color::from_rgba(14, 6, 24, 120),
    );

    // Jakob poses next to the menu, twice as big as in the game.
    let big = Pose {
        scale: (2.0, 2.0),
        ..Default::default()
    };
    let place = vec2(view_w * 0.5 - (view_w * 0.36).min(205.0), 318.0);
    let frame = idle_frame(state.sim_time);
    assets
        .sheets
        .draw(Sheet::Hero, frame, place, FEET_ANCHOR, big);
    let gun = place + vec2(22.0, -84.0);
    assets
        .sheets
        .draw(Sheet::HeroSpout, 1, gun, vec2(41.0, 41.0), big);

    let bob = (state.sim_time * 2.0).sin() * 2.0;
    let logo = Pose {
        scale: (0.92, 0.92),
        rotation: (state.sim_time * 1.3).sin() * 0.012,
        ..Default::default()
    };
    let at = vec2(view_w * 0.5, 60.0 + bob);
    assets
        .sheets
        .draw(Sheet::Logo, 0, at, vec2(210.0, 62.0), logo);
    font.draw_centered_shadow(
        UI_TITLE_SUBTITLE,
        view_w * 0.5,
        120.0,
        1.1,
        Color::from_rgba(130, 230, 255, 255),
    );

    let saved = state.save_data.campaign;
    let campaign = match saved {
        Some(progress) if !state.campaign_from_start => {
            format!("WEITER: {}", StageId::ALL[progress.stage].title_de())
        }
        Some(_) => "KAMPAGNE NEU BEGINNEN".to_owned(),
        None => "KAMPAGNE STARTEN".to_owned(),
    };
    let items = [
        campaign.as_str(),
        "JAKOBS GARTEN",
        "LEVEL-AUSWAHL",
        "BESTENLISTE",
        "STEUERUNG",
        "EINSTELLUNGEN",
        &with_key(
            state,
            if state.display.is_fullscreen {
                "FENSTERMODUS"
            } else {
                "VOLLBILD"
            },
            "F11",
        ),
        "BEENDEN",
    ];
    for (idx, label) in items.iter().enumerate() {
        let y = 138.0 + idx as f32 * 19.0;
        let selected = state.menu_cursor == idx;
        let color = if selected {
            Color::from_rgba(115, 255, 145, 255)
        } else {
            Color::from_rgba(220, 224, 240, 255)
        };
        let text = match (selected, idx) {
            // Arrows that point outwards: left and right change the choice.
            (true, 0) if saved.is_some() => format!("< {label} >"),
            (true, _) => format!("> {label} <"),
            _ => (*label).to_owned(),
        };
        font.draw_centered_shadow(&text, view_w * 0.5, y, 1.25, color);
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
    let asset_info = if assets.external_audio_loaded > 0 {
        format!(
            "{} EIGENE AUDIODATEIEN GELADEN",
            assets.external_audio_loaded
        )
    } else {
        "KLANG: EIGENE MUSIK DES SPIELS".to_owned()
    };
    font.draw_centered_shadow(
        &asset_info,
        view_w * 0.5,
        314.0,
        info_scale,
        Color::from_rgba(165, 175, 200, 255),
    );
    let help = if state.uses_gamepad {
        format!(
            "STICK: AUSWÄHLEN • {}: BESTÄTIGEN",
            prompt_label(state, KeyPrompt::Jump)
        )
    } else {
        "F11: VOLLBILD • F10: 4:3 • F9: CRT • F8: DEBUG • F5: NEU LADEN".to_owned()
    };
    font.draw_centered_shadow(
        &help,
        view_w * 0.5,
        334.0,
        info_scale,
        Color::from_rgba(195, 205, 230, 255),
    );
}

/// Stages per column on the level-select screen (two columns).
const LEVEL_SELECT_ROWS: usize = 5;

fn draw_level_select_screen(state: &GameState, assets: &AssetManager, view_w: f32) {
    let font = &assets.font;
    let compact = view_w < 560.0;
    let slab = Rect::new(14.0, 40.0, view_w - 28.0, 270.0);
    draw_slab(assets, view_w, slab);
    font.draw_centered_shadow(
        "LEVEL-AUSWAHL",
        view_w * 0.5,
        12.0,
        if compact { 1.45 } else { 1.75 },
        Color::from_rgba(255, 220, 75, 255),
    );

    let ink = Color::from_rgba(23, 13, 28, 255);
    let column = slab.w * 0.5;
    for (idx, stage) in StageId::ALL.iter().enumerate() {
        let x = slab.x + 6.0 + (idx / LEVEL_SELECT_ROWS) as f32 * column;
        let y = slab.y + 6.0 + (idx % LEVEL_SELECT_ROWS) as f32 * 52.0;
        let selected = state.menu_cursor == idx;
        let done = state.save_data.completed_stages[idx];
        if selected {
            draw_choice(x - 3.0, y - 3.0, column - 6.0, 50.0, state.sim_time);
        }
        // Painted preview; stages that are not finished yet stay a little darker.
        draw_rectangle(x - 1.5, y - 1.5, 99.0, 47.0, ink);
        let light = if selected || done { 255 } else { 176 };
        let picture = Pose {
            tint: Color::from_rgba(light, light, light, 255),
            ..Default::default()
        };
        assets
            .sheets
            .draw(Sheet::Cards, idx as u32, vec2(x, y), Vec2::ZERO, picture);
        if done {
            let star = Pose {
                scale: (0.7, 0.7),
                tint: Color::from_rgba(255, 214, 60, 255),
                ..Default::default()
            };
            let at = vec2(x + 89.0, y + 7.0);
            assets
                .sheets
                .draw(Sheet::Effects, 24, at, vec2(24.0, 24.0), star);
        }

        if gnomes::live_in(*stage) {
            for gnome in 0..gnomes::PER_STAGE {
                let tint = if state.save_data.has_gnome(*stage, gnome) {
                    WHITE
                } else {
                    Color::from_rgba(22, 12, 26, 210)
                };
                let at = vec2(x + 9.0 + gnome as f32 * 13.0, y + 33.0);
                draw_gnome(assets, at, 0.33, 0.0, tint);
            }
        }

        let (kind, name) = stage.title_de().split_once(": ").unwrap_or_default();
        let tx = x + 104.0;
        let col = if selected {
            Color::from_rgba(150, 255, 165, 255)
        } else {
            WHITE
        };
        let name_scale = if compact { 0.72 } else { 0.95 };
        let small = if compact { 0.62 } else { 0.78 };
        let gold = Color::from_rgba(255, 196, 92, 255);
        font.draw_text_shadow(kind, tx, y + 3.0, small, gold);
        // Long names shrink to the width of their card.
        let room = column - 116.0;
        let fit = (room / font.measure_width(name, 1.0)).min(name_scale);
        font.draw_text_shadow(name, tx, y + 16.0, fit, col);
        let record = match state.save_data.best_stage_times[idx] {
            Some(t) => format!(
                "{:06}  {:02}:{:02}",
                state.save_data.best_stage_scores[idx],
                (t as u32) / 60,
                (t as u32) % 60
            ),
            None if done => "GESCHAFFT".to_owned(),
            None => "NOCH OFFEN".to_owned(),
        };
        let faint = Color::from_rgba(176, 188, 224, 255);
        font.draw_text_shadow(&record, tx, y + 32.0, small, faint);
        let best = state.save_data.best_stage_times[idx];
        if let Some(lid) = best.and_then(|time| Lid::earned(*stage, time)) {
            draw_lid(assets, lid, vec2(x + column - 25.0, y + 34.0), 0.4);
        }
    }

    let back_selected = state.menu_cursor == StageId::ALL.len();
    let (back_text, col) = if back_selected {
        ("> ZURÜCK <", Color::from_rgba(115, 255, 145, 255))
    } else {
        ("ZURÜCK", WHITE)
    };
    font.draw_centered_shadow(back_text, view_w * 0.5, 328.0, 1.35, col);
}

fn draw_settings_screen(state: &GameState, assets: &AssetManager, view_w: f32) {
    let font = &assets.font;
    let s = &state.save_data.settings;
    let slab_w = (view_w - 40.0).min(520.0);
    let slab = Rect::new((view_w - slab_w) * 0.5, 76.0, slab_w, 212.0);
    draw_slab(assets, view_w, slab);
    font.draw_centered_shadow(
        "EINSTELLUNGEN",
        view_w * 0.5,
        32.0,
        1.8,
        Color::from_rgba(255, 220, 75, 255),
    );

    let found = state.save_data.gnomes_found();
    let scheme = s.control_scheme.title_de();
    let scheme = match scheme.split_once('(') {
        // The single keys do not matter to someone holding a controller.
        Some((name, _)) if state.uses_gamepad => name,
        _ => scheme,
    };
    let rows = [
        format!("SCHWIERIGKEIT: < {} >", s.difficulty.title_de()),
        format!("GERÄUSCHE: < {}% >", s.sfx_volume),
        format!("MUSIK: < {}% >", s.bgm_volume),
        format!("TASTATUR: < {} >", scheme.trim_end()),
        format!("VIBRATION: < {} >", if s.rumble { "AN" } else { "AUS" }),
        format!(
            "BILD: < {} >",
            if state.display.retro_4_3 {
                "4:3"
            } else {
                "16:9"
            }
        ),
        format!(
            "RÖHRENFILTER: < {} >",
            if state.display.crt_scanlines {
                "AN"
            } else {
                "AUS"
            }
        ),
        if found >= gnomes::FOR_BIG_HEAD {
            format!("WASSERKOPF: < {} >", if s.big_head { "AN" } else { "AUS" })
        } else {
            format!("??? ({found}/{} GOLDZWERGE)", gnomes::FOR_BIG_HEAD)
        },
        with_key(state, "KLÄNGE NEU LADEN", "F5"),
        "ZURÜCK".to_owned(),
    ];
    let scale = if view_w < 560.0 { 0.88 } else { 1.1 };
    for (idx, line) in rows.iter().enumerate() {
        let y = 79.0 + idx as f32 * 21.5;
        let selected = state.menu_cursor == idx;
        if selected {
            draw_choice(slab.x + 6.0, y - 7.0, slab.w - 12.0, 21.0, state.sim_time);
        }
        let col = if selected {
            Color::from_rgba(115, 255, 145, 255)
        } else {
            WHITE
        };
        let display = if selected {
            format!("> {line} <")
        } else {
            line.clone()
        };
        font.draw_centered_shadow(&display, view_w * 0.5, y, scale, col);
    }

    font.draw_centered_shadow(
        &if state.uses_gamepad {
            format!(
                "LINKS/RECHTS: ÄNDERN • {}: BESTÄTIGEN • {}: ZURÜCK",
                prompt_label(state, KeyPrompt::Jump),
                prompt_label(state, KeyPrompt::Head)
            )
        } else {
            "LINKS/RECHTS: ÄNDERN • ENTER: BESTÄTIGEN • ESC: ZURÜCK".to_owned()
        },
        view_w * 0.5,
        312.0,
        if view_w < 560.0 { 0.75 } else { 0.92 },
        Color::from_rgba(165, 195, 225, 255),
    );
}

fn draw_high_scores_screen(state: &GameState, assets: &AssetManager, view_w: f32) {
    let font = &assets.font;
    let compact = view_w < 560.0;
    draw_slab(assets, view_w, Rect::new(20.0, 76.0, view_w - 40.0, 212.0));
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
                0 => "SCHROTTOPIA",
                1 => "SCHUBKARREN-RALLYE",
                2 => "AMT DES GRAUENS",
                3 => "ROHRBRUCH",
                4 => "SCHNODDER-DUELL",
                5 => "SUPPENLABOR",
                6 => "GASSI MIT KNÖDEL",
                _ => "OHRWURMHAUSEN",
            };
            let mins = (entry.elapsed_secs as u32) / 60;
            let secs = (entry.elapsed_secs as u32) % 60;
            let cow = if entry.cow_launched {
                " • ZWERG!"
            } else {
                ""
            };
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
        &back_hint(state),
        view_w * 0.5,
        318.0,
        1.2,
        Color::from_rgba(115, 255, 145, 255),
    );
}

fn draw_controls_screen(state: &GameState, assets: &AssetManager, view_w: f32) {
    let font = &assets.font;
    let compact = view_w < 560.0;
    let row_scale = if compact { 0.82 } else { 1.05 };
    let left_x = if compact { 18.0 } else { 36.0 };
    let right_x = if compact {
        view_w * 0.52
    } else {
        view_w * 0.50
    };
    let slab = Rect::new(left_x - 6.0, 54.0, view_w - 2.0 * left_x + 12.0, 238.0);
    draw_slab(assets, view_w, slab);
    font.draw_centered_shadow(
        "STEUERUNG",
        view_w * 0.5,
        24.0,
        if compact { 1.45 } else { 1.75 },
        Color::from_rgba(255, 220, 75, 255),
    );

    let [jump, shoot, head] =
        [KeyPrompt::Jump, KeyPrompt::Shoot, KeyPrompt::Head].map(|p| prompt_label(state, p));
    let rows = if state.uses_gamepad {
        let sony = shoot != "X";
        let own = |name: &str| name.to_owned();
        [
            ("LAUFEN / ZIELEN", own("STICK / STEUERKREUZ")),
            ("DUCKEN", own("STICK RUNTER")),
            ("DURCHFALLEN", format!("STICK RUNTER + {jump}")),
            ("SPRINGEN / HELI / TURBO", own(jump)),
            (
                "PLASMA",
                format!("{shoot} / {}", if sony { "R2" } else { "RT" }),
            ),
            (
                "MEGA-PLASMA",
                own(if sony { "DREIECK / R1" } else { "Y / RB" }),
            ),
            ("KOPFSTOSS / HAKEN", own(head)),
            ("PAUSE / NEUSTART", own("START / SELECT")),
        ]
    } else {
        [
            ("LAUFEN / ZIELEN", "WASD / PFEILE"),
            ("DUCKEN / DURCHFALLEN", "S / RUNTER"),
            ("SPRINGEN / HELI / TURBO", "LEERTASTE / Z / Y / K"),
            ("PLASMA", "X / J / STRG"),
            ("MEGA-PLASMA", "U / V / SHIFT"),
            ("KOPFSTOSS / HAKEN", "E / C / L"),
            ("PAUSE / NEUSTART", "ESC / P / R"),
            (
                "VOLLBILD / 4:3 / CRT / DEBUG",
                "F11 / F10 / F9 / F8 (M: STUMM)",
            ),
        ]
        .map(|(action, keys)| (action, keys.to_owned()))
    };
    for (i, (action, keys)) in rows.iter().enumerate() {
        let y = 68.0 + i as f32 * 28.0;
        if i % 2 == 0 {
            let stripe = Color::new(1.0, 1.0, 1.0, 0.05);
            draw_rectangle(slab.x, y - 10.0, slab.w, 28.0, stripe);
        }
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
        &back_hint(state),
        view_w * 0.5,
        322.0,
        1.25,
        Color::from_rgba(115, 255, 145, 255),
    );
}

fn draw_pause_overlay(state: &GameState, assets: &AssetManager, view_w: f32) {
    let font = &assets.font;
    let slab = Rect::new(view_w * 0.5 - 165.0, 66.0, 330.0, 232.0);
    draw_slab(assets, view_w, slab);

    font.draw_centered_shadow(
        "PAUSE",
        view_w * 0.5,
        82.0,
        2.0,
        Color::from_rgba(255, 220, 75, 255),
    );
    let items = [
        "WEITERSPIELEN",
        if state.paused_from_screen == GameScreen::Garden {
            "RAUM NEUSTARTEN"
        } else {
            "LEVEL NEUSTARTEN"
        },
        "EINSTELLUNGEN",
        &with_key(
            state,
            if state.display.is_fullscreen {
                "FENSTERMODUS"
            } else {
                "VOLLBILD"
            },
            "F11",
        ),
        &with_key(
            state,
            if state.display.muted {
                "TON: AUS"
            } else {
                "TON: AN"
            },
            "M",
        ),
        "HAUPTMENÜ",
    ];
    for (idx, label) in items.iter().enumerate() {
        let y = 122.0 + idx as f32 * 25.0;
        let selected = state.menu_cursor == idx;
        if selected {
            draw_choice(slab.x + 10.0, y - 6.0, slab.w - 20.0, 23.0, state.sim_time);
        }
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
    let slab = Rect::new(view_w * 0.5 - 180.0, 50.0, 360.0, 220.0);
    draw_slab(assets, view_w, slab);
    let frame = dizzy_frame(state.sim_time);
    draw_big_jakob(assets, frame, vec2(slab.x + 6.0, 338.0));
    let boss_x = (slab.right() + 36.0).min(view_w - 70.0);
    draw_boss_result(state, assets, vec2(boss_x, 338.0));
    font.draw_centered_shadow(
        "SPIEL VORBEI",
        view_w * 0.5,
        66.0,
        2.5,
        Color::from_rgba(255, 85, 85, 255),
    );
    font.draw_centered_shadow(
        state.current_stage.title_de(),
        view_w * 0.5,
        120.0,
        1.1,
        Color::from_rgba(255, 225, 95, 255),
    );
    font.draw_centered_shadow(
        &format!("PUNKTE: {:06}", state.score),
        view_w * 0.5,
        146.0,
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
    let slab = Rect::new(20.0, 30.0, view_w - 40.0, 276.0);
    draw_slab(assets, view_w, slab);
    // The helicopter leaves spin with joy.
    let hop = (state.sim_time * 5.0).sin().abs() * 14.0;
    let feet = vec2(slab.x + slab.w * 0.13, 300.0 - hop);
    draw_big_jakob(assets, rotor_frame(state.sim_time), feet);
    let floor = vec2(slab.right() - slab.w * 0.13, 298.0);
    draw_boss_result(state, assets, floor);
    font.draw_centered_shadow(
        "WURMIG GUT! LEVEL GESCHAFFT!",
        view_w * 0.5,
        44.0,
        1.9,
        Color::from_rgba(115, 255, 145, 255),
    );

    let subtitle = match state.current_stage {
        StageId::NewJunkCity => "SCHROTTOPIA ÜBERLEBT — SCHLEUDER-HORST IST AUSGESCHLEUDERT!",
        StageId::AndyAsteroids => {
            if state.andy_race.player_won {
                "TURBO-TOASTER ABGEHÄNGT! (+1 EXTRALEBEN & +2000 PUNKTE)"
            } else {
                "TUNNELRENNEN BEENDET — AUF ZU LEVEL 2!"
            }
        }
        StageId::WhatTheHeck => "FEIERABEND IM AMT — OBERAMTSRAT LOCHER IST ABGEHEFTET!",
        StageId::DownTheTubes => "ROHRBRUCH GEFLICKT — ADMIRAL QUIETSCH IST UNTERGEGANGEN!",
        StageId::SnotAProblem => "GESUNDHEIT! — SCHNODDER-SEPP IST WEGGEWISCHT!",
        StageId::LevelFive => "SUPPE AUSGELÖFFELT — PROFESSOR SUPPENHIRN IST GAR!",
        StageId::ForPetesSake => "GASSI GESCHAFFT — KNÖDEL IST SICHER IM TOPF!",
        StageId::Buttville => "OHRWURMHAUSEN — KÖNIGIN OHRENSCHMALZ IST GESCHMOLZEN!",
        StageId::CompostCellar => "KOMPOSTKELLER — KÖNIG KNOLLGRIMM IST MUS!",
        StageId::Garden => "ALLE RÄUME IN JAKOBS GARTEN GESCHAFFT!",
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
    let mut stats = vec![
        format!("LEVEL-PUNKTE: {:06}", state.score),
        format!("ZEIT: {:02}:{:02}", mins, secs),
        format!("GEGNER: {}", state.enemies_defeated),
    ];
    if gnomes::live_in(state.current_stage) {
        let found = state.save_data.gnomes_in(state.current_stage);
        stats.push(format!("GOLDZWERGE: {found}/{}", gnomes::PER_STAGE));
    }
    for (i, line) in stats.iter().enumerate() {
        font.draw_centered_shadow(line, view_w * 0.5, 116.0 + i as f32 * 21.0, 1.25, WHITE);
    }
    let (stage, time) = (state.current_stage, state.elapsed_time);
    let lid_at = vec2(slab.right() - slab.w * 0.13, 152.0);
    if let Some(lid) = Lid::earned(stage, time) {
        // Hangs loosely on its nail.
        let turn = (state.sim_time * 2.2).sin() * 0.12;
        draw_lid_turned(assets, lid, lid_at, 1.25, turn);
        let y = lid_at.y + 42.0;
        font.draw_centered_shadow(lid.title_de(), lid_at.x, y, 0.85, WHITE);
    }
    if let Some(next) = Lid::next(stage, time) {
        let limit = next.limit(stage).unwrap_or_default() as u32;
        let goal = format!(
            "{} BIS {:02}:{:02}",
            next.title_de(),
            limit / 60,
            limit % 60
        );
        let faint = Color::from_rgba(176, 188, 224, 255);
        font.draw_centered_shadow(&goal, lid_at.x, lid_at.y + 72.0, 0.72, faint);
    }
    if state.new_best_time {
        font.draw_centered_shadow(
            if view_w < 560.0 {
                "NEUE BESTZEIT!"
            } else {
                "NEUE BESTZEIT! SPEEDRUN-GEIST GESPEICHERT"
            },
            view_w * 0.5,
            204.0,
            0.95,
            Color::from_rgba(140, 230, 255, 255),
        );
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
    let narrow = view_w < 560.0;
    let slab = Rect::new(20.0, 38.0, view_w - 40.0, 262.0);
    draw_slab(assets, view_w, slab);
    draw_confetti(assets, state.sim_time, view_w);
    let hop = (state.sim_time * 5.0).sin().abs() * 14.0;
    let feet = vec2(slab.x + slab.w * 0.11, 294.0 - hop);
    draw_big_jakob(assets, rotor_frame(state.sim_time), feet);
    font.draw_centered_shadow(
        "WURMIG GUT! KAMPAGNE GESCHAFFT!",
        view_w * 0.5,
        52.0,
        if narrow { 1.5 } else { 1.8 },
        Color::from_rgba(115, 255, 145, 255),
    );
    font.draw_centered_shadow(
        "ALLE 8 LEVEL & KÖNIGIN OHRENSCHMALZ BESIEGT!",
        view_w * 0.5,
        88.0,
        if narrow { 0.92 } else { 1.15 },
        Color::from_rgba(255, 225, 95, 255),
    );
    draw_special(
        assets,
        24 + (state.sim_time * 5.0) as u32 % 2,
        vec2(view_w * 0.5, 131.0),
        CENTER,
        Pose {
            scale: (0.7, 0.7),
            rotation: (state.sim_time * 2.2).sin() * 0.12,
            ..Default::default()
        },
    );
    font.draw_centered_shadow(
        "DAS HEILIGE KÄSEBRÖTCHEN IST GERETTET!",
        view_w * if narrow { 0.57 } else { 0.5 },
        166.0,
        if narrow { 0.9 } else { 1.05 },
        Color::from_rgba(255, 165, 220, 255),
    );
    font.draw_centered_shadow(
        &format!("GESAMTPUNKTE: {:06}", state.campaign_score),
        view_w * 0.5,
        186.0,
        1.4,
        WHITE,
    );
    font.draw_centered_shadow(
        &format!("VERBLEIBENDE LEBEN: {}", state.player.lives),
        view_w * 0.5,
        212.0,
        1.15,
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
    draw_parade(state, assets, view_w);
}

/// Everybody Jakob has beaten marches past below.
fn draw_parade(state: &GameState, assets: &AssetManager, view_w: f32) {
    const GAP: f32 = 96.0;
    const BOSSES: [BossKind; 6] = [
        BossKind::Chuck,
        BossKind::EvilTheCat,
        BossKind::MechaFeline,
        BossKind::ProfessorChicken,
        BossKind::QueenSlugForAButt,
        BossKind::TuberKing,
    ];
    let time = state.sim_time;
    // Bosses, Sepp and the dumpling; the row starts again when the last one has left.
    let length = (BOSSES.len() + 2) as f32 * GAP;
    let round = length.max(view_w + GAP);
    let place = |i: usize| {
        let x = view_w + 60.0 + i as f32 * GAP - time * 42.0;
        vec2((x + GAP).rem_euclid(round) - GAP * 0.5, 354.0)
    };
    for (i, &kind) in BOSSES.iter().enumerate() {
        draw_boss_marching(assets, kind, place(i), time + i as f32 * 0.31, 0.46, WHITE);
    }
    let sepp = Pose {
        scale: (0.6, 0.6),
        ..Default::default()
    };
    let step = (time * 9.0) as u32;
    assets
        .sheets
        .draw(Sheet::Sepp, step % 8, place(6), vec2(54.0, 104.0), sepp);
    let dumpling = Pose {
        flip: true,
        scale: (0.9, 0.9),
        ..Default::default()
    };
    draw_special(assets, 6 + step % 4, place(7), FEET, dumpling);
}

/// Paper discs that tumble down behind the text.
fn draw_confetti(assets: &AssetManager, time: f32, view_w: f32) {
    for i in 0..26 {
        let seed = i as f32 * 47.3;
        let column = (i * 11 % 26) as f32 / 26.0 * view_w;
        let x = column + (time * 1.3 + seed).sin() * 24.0;
        let y = (seed * 7.9 + time * (34.0 + seed.rem_euclid(22.0))).rem_euclid(390.0) - 20.0;
        let pose = Pose {
            scale: (0.55, 0.55),
            tint: [
                Color::from_rgba(255, 170, 205, 235),
                Color::from_rgba(150, 235, 255, 235),
                Color::from_rgba(255, 228, 120, 235),
            ][i % 3],
            ..Default::default()
        };
        let frame = (time * 9.0 + seed) as u32 % 4;
        assets
            .sheets
            .draw(Sheet::BossShots, frame, vec2(x, y), vec2(32.0, 16.0), pose);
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
        format!("ASSETS: {} EXT-AUDIO", assets.external_audio_loaded),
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

/// Formats seconds as `M:SS.cc` for the speedrun timer.
fn format_run_time(secs: f32) -> String {
    let total_cs = (secs.max(0.0) * 100.0).round() as u32;
    format!(
        "{}:{:02}.{:02}",
        total_cs / 6000,
        (total_cs / 100) % 60,
        total_cs % 100
    )
}

/// Small timer below the HUD bar: current run time and the ghost's best time.
fn draw_speedrun_timer(state: &GameState, assets: &AssetManager, view_w: f32) {
    let font = &assets.font;
    // The dark plate keeps it readable in front of moon, duck and dumpling.
    let clock = format!("ZEIT {}", format_run_time(state.elapsed_time));
    let lines = 1.0 + f32::from(state.ghost_playback.is_some());
    let w = font.measure_width("GEIST 00:00.00", 0.9).max(100.0);
    let x = view_w - 10.0 - w;
    let plate = Color::from_rgba(12, 6, 20, 150);
    draw_rectangle(x - 5.0, 36.0, w + 9.0, 3.0 + lines * 12.0, plate);
    font.draw_text_shadow(&clock, x, 40.0, 0.9, Color::from_rgba(230, 235, 255, 230));
    if let Some(ghost) = &state.ghost_playback {
        let ahead = state.elapsed_time <= ghost.run_time;
        let col = if ahead {
            Color::from_rgba(140, 230, 255, 220)
        } else {
            Color::from_rgba(255, 140, 120, 220)
        };
        let label = if state.display.hide_ghost {
            "BEST"
        } else {
            "GEIST"
        };
        font.draw_text_shadow(
            &format!("{label} {}", format_run_time(ghost.run_time)),
            x,
            52.0,
            0.9,
            col,
        );
    }
}

/// Darkened level with a stone slab in front, the stage of every menu.
fn draw_slab(assets: &AssetManager, view_w: f32, r: Rect) {
    let night = Color::from_rgba(14, 6, 24, 150);
    draw_rectangle(0.0, 0.0, view_w, VIRTUAL_HEIGHT, night);
    draw_board(assets, r);
}

/// The slab alone, without darkening what is behind it.
fn draw_board(assets: &AssetManager, r: Rect) {
    let ink = Color::from_rgba(23, 13, 28, 255);
    let frame = |grow: f32, color: Color| {
        let size = (r.w + grow * 2.0, r.h + grow * 2.0);
        draw_rectangle(r.x - grow, r.y - grow, size.0, size.1, color);
    };
    draw_rectangle(
        r.x - 2.0,
        r.y + 2.0,
        r.w + 10.0,
        r.h + 8.0,
        Color::new(0.0, 0.0, 0.0, 0.4),
    );
    frame(6.0, ink);
    // Bevelled copper frame, lit from the upper left.
    frame(4.5, Color::from_rgba(120, 58, 38, 255));
    draw_rectangle(
        r.x - 4.5,
        r.y - 4.5,
        r.w + 9.0,
        2.0,
        Color::from_rgba(250, 178, 104, 255),
    );
    draw_rectangle(
        r.x - 4.5,
        r.y - 4.5,
        2.0,
        r.h + 9.0,
        Color::from_rgba(226, 138, 74, 255),
    );
    frame(1.5, ink);
    let stone = Color::from_rgba(92, 74, 112, 255);
    assets.sheets.fill(Sheet::Deep(Skin::Schrott), 0, r, stone);
    draw_rectangle(r.x, r.y, r.w, r.h, Color::from_rgba(20, 10, 34, 110));
    for (x, y) in [
        (r.x - 2.0, r.y - 2.0),
        (r.right() + 2.0, r.y - 2.0),
        (r.x - 2.0, r.bottom() + 2.0),
        (r.right() + 2.0, r.bottom() + 2.0),
    ] {
        draw_circle(x, y, 6.0, ink);
        draw_circle(x, y, 4.6, Color::from_rgba(198, 112, 60, 255));
        draw_circle(x - 1.2, y - 1.4, 1.8, Color::from_rgba(255, 220, 160, 255));
    }
}

/// Glowing bar behind the chosen menu line.
fn draw_choice(x: f32, y: f32, w: f32, h: f32, time: f32) {
    let pulse = 0.30 + (time * 4.0).sin() * 0.08;
    draw_rectangle(x, y, w, h, Color::new(0.35, 0.95, 0.45, pulse));
    draw_rectangle(x, y, w, 1.0, Color::new(0.85, 1.0, 0.70, 0.8));
    draw_rectangle(x, y + h - 1.0, w, 1.0, Color::new(0.10, 0.40, 0.20, 0.8));
}

/// Jakob on the end screens, twice his size in the game.
fn draw_big_jakob(assets: &AssetManager, frame: u32, feet: Vec2) {
    let pose = Pose {
        scale: (2.0, 2.0),
        ..Default::default()
    };
    assets
        .sheets
        .draw(Sheet::Hero, frame, feet, FEET_ANCHOR, pose);
}

/// Dark fade behind the status line instead of a hard panel.
fn draw_hud_shade(view_w: f32) {
    for i in 0..23 {
        let alpha = 200.0 * (1.0 - i as f32 / 23.0);
        let row = Color::from_rgba(12, 6, 20, alpha as u8);
        draw_rectangle(0.0, i as f32 * 2.0, view_w, 2.0, row);
    }
}

/// Glass tube with a glossy filling.
fn draw_meter(x: f32, y: f32, w: f32, h: f32, fraction: f32, fill: Color) {
    let ink = Color::from_rgba(23, 13, 28, 255);
    let shaded = |k: f32| Color::new(fill.r * k, fill.g * k, fill.b * k, 1.0);
    draw_rectangle(x - 1.5, y - 1.5, w + 3.0, h + 3.0, ink);
    draw_rectangle(
        x - 0.5,
        y - 0.5,
        w + 1.0,
        h + 1.0,
        Color::from_rgba(120, 112, 140, 255),
    );
    draw_rectangle(x, y, w, h, Color::from_rgba(38, 24, 46, 255));
    let filled = w * fraction.clamp(0.0, 1.0);
    draw_rectangle(x, y, filled, h, shaded(0.62));
    draw_rectangle(x, y, filled, h * 0.62, fill);
    draw_rectangle(
        x,
        y + 1.0,
        filled,
        h * 0.22,
        Color::from_rgba(255, 255, 255, 150),
    );
    let mut mark = 10.0;
    while mark < w - 2.0 {
        draw_rectangle(x + mark, y, 1.0, h, Color::from_rgba(23, 13, 28, 110));
        mark += 10.0;
    }
}

fn draw_life_icon(assets: &AssetManager, x: f32, y: f32) {
    let pose = Pose {
        scale: (0.55, 0.55),
        ..Default::default()
    };
    assets
        .sheets
        .draw(Sheet::HeroHead, 1, vec2(x, y), vec2(26.0, 24.0), pose);
}

fn back_hint(state: &GameState) -> String {
    if state.uses_gamepad {
        format!("{}: ZURÜCK", prompt_label(state, KeyPrompt::Head))
    } else {
        "ENTER ODER ESC: ZURÜCK".to_owned()
    }
}

/// Menu text with its keyboard shortcut, which only helps without a controller.
fn with_key(state: &GameState, label: &str, key: &str) -> String {
    if state.uses_gamepad {
        label.to_owned()
    } else {
        format!("{label} ({key})")
    }
}

fn draw_lid(assets: &AssetManager, lid: Lid, center: Vec2, scale: f32) {
    draw_lid_turned(assets, lid, center, scale, 0.0);
}

fn draw_lid_turned(assets: &AssetManager, lid: Lid, center: Vec2, scale: f32, rotation: f32) {
    let pose = Pose {
        scale: (scale, scale),
        rotation,
        ..Default::default()
    };
    let middle = vec2(28.0, 28.0);
    assets
        .sheets
        .draw(Sheet::Lids, lid as u32, center, middle, pose);
}

/// Tip at the lower edge with the buttons of the device in use.
fn draw_tip(state: &GameState, assets: &AssetManager, text: &str, view_w: f32) {
    let mut line = text.to_owned();
    for (sign, prompt) in [
        ("{A}", KeyPrompt::Jump),
        ("{B}", KeyPrompt::Head),
        ("{X}", KeyPrompt::Shoot),
        ("{Y}", KeyPrompt::Mega),
    ] {
        line = line.replace(sign, prompt_label(state, prompt));
    }
    // Long key names shrink to the width of the picture.
    let full = assets.font.measure_width(&line, 1.0);
    let scale = ((view_w - 30.0) / full).min(1.0);
    let width = full * scale + 20.0;
    let (x, y) = ((view_w - width) * 0.5, VIRTUAL_HEIGHT - 26.0);
    draw_rectangle(x, y, width, 19.0, Color::from_rgba(14, 8, 24, 190));
    let cream = Color::from_rgba(255, 236, 170, 255);
    assets
        .font
        .draw_centered_shadow(&line, view_w * 0.5, y + 6.0, scale, cream);
}
