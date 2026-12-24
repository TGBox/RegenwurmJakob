//! Tests for pit rescue, checkpoint healing and score-based extra lives.

use super::constants::{EXTRA_LIFE_SCORE_STEP, FIXED_DT, START_HEALTH};
use super::level::StageId;
use super::save::{Difficulty, SaveData};
use super::{GameScreen, GameState, InputState};

fn settled_state(difficulty: Difficulty) -> GameState {
    let mut state = GameState::new();
    state.save_data.settings.difficulty = difficulty;
    state.start_new_game();
    for _ in 0..60 {
        state.step_fixed(FIXED_DT, &InputState::default());
    }
    assert!(state.player.on_ground);
    state
}

#[test]
fn test_safe_ground_is_tracked_while_standing() {
    let state = settled_state(Difficulty::Normal);
    let safe = state
        .last_safe_ground
        .expect("standing on ground records a safe spot");
    assert!((safe.x - state.player.pos.x).abs() < 1.0);
}

#[test]
fn test_pit_fall_rescues_on_normal_without_losing_a_life() {
    let mut state = settled_state(Difficulty::Normal);
    let safe = state.last_safe_ground.unwrap();
    let lives = state.player.lives;
    state.player.pos.y = state.level.height + 200.0;
    state.step_fixed(FIXED_DT, &InputState::default());

    assert_eq!(state.player.lives, lives);
    assert_eq!(state.player.health, START_HEALTH - 35);
    assert!((state.player.pos.x - safe.x).abs() < 1.0);
    assert!(state.player.invuln_timer > 1.0);
}

#[test]
fn test_pit_fall_is_instant_death_on_hard() {
    let mut state = settled_state(Difficulty::Hard);
    let lives = state.player.lives;
    state.player.pos.y = state.level.height + 200.0;
    state.step_fixed(FIXED_DT, &InputState::default());
    assert_eq!(state.player.lives, lives - 1);
}

#[test]
fn test_pit_fall_with_low_health_still_costs_a_life() {
    let mut state = settled_state(Difficulty::Easy);
    let lives = state.player.lives;
    state.player.health = 10;
    state.player.pos.y = state.level.height + 200.0;
    state.step_fixed(FIXED_DT, &InputState::default());
    assert_eq!(state.player.lives, lives - 1);
}

#[test]
fn test_checkpoint_heals_according_to_difficulty() {
    for (difficulty, expected) in [
        (Difficulty::Easy, 100),
        (Difficulty::Normal, 60),
        (Difficulty::Hard, 20),
    ] {
        let mut state = settled_state(difficulty);
        state.player.health = 20;
        let cp = state.level.checkpoints[0].pos;
        state.player.pos = cp;
        state.step_fixed(FIXED_DT, &InputState::default());
        assert!(state.level.checkpoints[0].activated);
        assert_eq!(state.player.health, expected, "{difficulty:?}");
    }
}

#[test]
fn test_score_thresholds_award_extra_lives_once_each() {
    let mut state = settled_state(Difficulty::Normal);
    let lives = state.player.lives;
    state.score = EXTRA_LIFE_SCORE_STEP * 2 + 5;
    state.step_fixed(FIXED_DT, &InputState::default());
    assert_eq!(state.player.lives, lives + 2);
    state.step_fixed(FIXED_DT, &InputState::default());
    assert_eq!(state.player.lives, lives + 2);
    assert_eq!(state.next_extra_life_score, EXTRA_LIFE_SCORE_STEP * 3);
}

#[test]
fn test_new_best_time_stores_ghost_and_next_attempt_replays_it() {
    use super::save::SaveData;
    let mut state = settled_state(Difficulty::Normal);
    for _ in 0..240 {
        state.step_fixed(
            FIXED_DT,
            &InputState {
                right: true,
                ..Default::default()
            },
        );
    }
    let run_time = state.elapsed_time;
    state.record_run(true);
    assert!(state.new_best_time);
    let ghost = state.save_data.ghosts[0].clone().expect("ghost saved");
    assert!((ghost.run_time - run_time).abs() < 1e-3);
    assert!(ghost.samples.len() > 40);

    // Persisted ghosts survive a save/load round trip.
    let reloaded = SaveData::deserialize(&state.save_data.serialize());
    let reloaded_ghost = reloaded.ghosts[0].as_ref().expect("ghost reloaded");
    assert_eq!(reloaded_ghost.samples, ghost.samples);
    assert!((reloaded_ghost.run_time - ghost.run_time).abs() < 0.01);

    // A slower clear keeps the old ghost.
    state.start_new_game();
    assert_eq!(state.ghost_playback.as_ref(), Some(&ghost));
    state.elapsed_time = run_time + 10.0;
    state.record_run(true);
    assert!(!state.new_best_time);
    assert_eq!(state.save_data.ghosts[0].as_ref(), Some(&ghost));
}

#[test]
fn test_whole_campaign_leads_from_the_title_to_the_credits() {
    let press = |state: &mut GameState| {
        let confirm = InputState {
            confirm_pressed: true,
            ..Default::default()
        };
        state.step(FIXED_DT, &confirm);
        state.step(FIXED_DT, &InputState::default());
    };
    let mut state = GameState::new();
    press(&mut state);
    let mut visited = Vec::new();
    let mut total = 0;
    for _ in 0..StageId::ALL.len() {
        visited.push(state.current_stage);
        state.player.lives = 2 + visited.len() as i32;
        let lives = state.player.lives;
        match state.screen {
            GameScreen::Playing => {
                state.level.enemies.clear();
                if let Some(dumpling) = &mut state.peter_puppy {
                    dumpling.pos.x = dumpling.house_x + 1.0;
                } else {
                    state.player.pos.x = state.level.boss_trigger_x + 10.0;
                    state.step_fixed(FIXED_DT, &InputState::default());
                    let rest = state.boss.hp;
                    let defeated = state.boss.take_damage(rest);
                    state.on_boss_damaged(defeated);
                }
            }
            GameScreen::AndyAsteroids => {
                state.andy_race.jim_distance = state.andy_race.finish_distance;
            }
            GameScreen::SnotAProblem => {
                state.snot_duel.round = state.snot_duel.max_rounds;
                state.snot_duel.mucus_cord_hp = 0;
            }
            other => panic!("{other:?} after {visited:?}"),
        }
        let stage = state.screen;
        for _ in 0..20 * 120 {
            state.step(FIXED_DT, &InputState::default());
            if state.screen != stage {
                break;
            }
        }
        total += state.score;
        if state.screen == GameScreen::CampaignClear {
            break;
        }
        assert_eq!(state.screen, GameScreen::LevelClear, "{visited:?}");
        press(&mut state);
        assert!(state.player.lives >= lives, "{visited:?}");
    }
    let mut expected = vec![StageId::NewJunkCity];
    while let Some(next) = expected.last().and_then(|stage| stage.next()) {
        expected.push(next);
    }
    assert_eq!(visited, expected);
    assert_eq!(state.screen, GameScreen::CampaignClear);
    assert_eq!(state.campaign_score, total);
}

#[test]
fn test_campaign_goes_on_after_closing_the_game() {
    let press = |state: &mut GameState, input: InputState| {
        state.step(FIXED_DT, &input);
        state.step(FIXED_DT, &InputState::default());
    };
    let confirm = InputState {
        confirm_pressed: true,
        ..Default::default()
    };
    let mut state = GameState::new();
    state.start_new_game();
    state.score = 1_234;
    state.player.lives = 5;
    state.player.mega_ammo = 7;
    state.record_run(true);

    let mut reopened = GameState::new();
    reopened.apply_save(SaveData::deserialize(&state.save_data.serialize()));
    press(&mut reopened, confirm);
    assert_eq!(reopened.current_stage, StageId::AndyAsteroids);
    assert!(reopened.campaign_mode);
    assert_eq!(reopened.campaign_score, 1_234);
    assert_eq!(reopened.player.lives, 5);
    // A lost race does not stop the campaign.
    reopened.record_run(false);
    let saved = reopened.save_data.campaign.map(|c| (c.stage, c.mega));
    assert_eq!(saved, Some((StageId::WhatTheHeck.index(), 7)));

    // Left or right on the title page chooses a fresh start instead.
    let mut fresh = GameState::new();
    fresh.apply_save(reopened.save_data.clone());
    press(
        &mut fresh,
        InputState {
            right_pressed: true,
            ..Default::default()
        },
    );
    press(&mut fresh, confirm);
    assert_eq!(fresh.current_stage, StageId::NewJunkCity);
    assert_eq!(fresh.campaign_score, 0);

    // The finale ends the campaign, single levels never touch it.
    let before = fresh.save_data.campaign;
    fresh.campaign_mode = false;
    fresh.record_run(true);
    assert_eq!(fresh.save_data.campaign, before);
    fresh.campaign_mode = true;
    fresh.current_stage = StageId::Buttville;
    fresh.record_run(true);
    assert_eq!(fresh.save_data.campaign, None);
}

#[test]
fn test_damaged_campaign_lines_are_ignored() {
    for line in [
        "campaign,0,3,3,0",
        "campaign,8,3,3,0",
        "campaign,99,3,3,0",
        "campaign,x,3,3,0",
    ] {
        assert_eq!(SaveData::deserialize(line).campaign, None, "{line}");
    }
}

#[test]
fn test_older_saves_go_on_after_the_cleared_levels() {
    let load = |lines: &str| {
        let mut state = GameState::new();
        state.apply_save(SaveData::deserialize(lines));
        state.save_data.campaign.map(|c| c.stage)
    };
    assert_eq!(load(""), None);
    assert_eq!(load("stage,0,1,11800,240.49"), Some(1));
    assert_eq!(load("stage,0,1,5,9.0\nstage,1,1,5,9.0"), Some(2));
    // Single levels cleared out of order, and a finished game, start from the beginning.
    assert_eq!(load("stage,3,1,5,9.0"), None);
    assert_eq!(load("stage,0,1,5,9.0\nstage,7,1,5,9.0"), None);
}
