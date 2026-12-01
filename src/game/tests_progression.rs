//! Tests for pit rescue, checkpoint healing and score-based extra lives.

use super::constants::{EXTRA_LIFE_SCORE_STEP, FIXED_DT, START_HEALTH};
use super::save::Difficulty;
use super::{GameState, InputState};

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
