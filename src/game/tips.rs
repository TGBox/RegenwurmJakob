//! Short tips where a move is useful for the first time: in the first level and in the duel.

use super::level::StageId;
use super::GameState;

/// `{A}`, `{B}`, `{X}` and `{Y}` stand for the buttons of the device in use.
const ON_THE_WAY: [(f32, &str); 4] = [
    (340.0, "{A}: SPRINGEN • IM FALLEN HALTEN: PROPELLER"),
    (770.0, "{X}: SCHIESSEN • {B} + RICHTUNG: KOPFSTOSS"),
    (1100.0, "RUNTER + {A}: DURCH DÜNNE STEGE FALLEN"),
    (1420.0, "{Y}: MEGA-PLASMA"),
];
const DUEL: &str = "{B}: RAMMEN • {A}: HOCHSCHNELLEN • SCHUBS SEPP IN DIE STACHELN!";
const ON_A_HOOK: &str = "{A}: ABSPRINGEN • {B} HALTEN: NÄCHSTER HAKEN";

/// Tip for the place where Jakob is right now. Those who know the level only get the one for hooks.
pub fn tip(state: &GameState) -> Option<&'static str> {
    if state.current_stage == StageId::SnotAProblem {
        return (state.snot_duel.round == 1).then_some(DUEL);
    }
    let stage = StageId::NewJunkCity;
    if state.current_stage != stage || state.player.health <= 0 {
        return None;
    }
    if state.player.swing.is_some() {
        return Some(ON_A_HOOK);
    }
    if state.save_data.completed_stages[stage.index()] {
        return None;
    }
    let x = state.player.pos.x;
    let next = ON_THE_WAY.iter().find(|(end, _)| x < *end);
    next.map(|(_, text)| *text)
}

#[test]
fn test_tips_follow_the_way_through_the_first_level() {
    let mut state = GameState::new();
    state.start_new_game();
    let at = |state: &mut GameState, x: f32| {
        state.player.pos.x = x;
        tip(state)
    };
    assert!(at(&mut state, 60.0).is_some_and(|t| t.contains("SPRINGEN")));
    assert!(at(&mut state, 500.0).is_some_and(|t| t.contains("KOPFSTOSS")));
    assert_eq!(at(&mut state, 3000.0), None);
    state.save_data.completed_stages[0] = true;
    assert_eq!(at(&mut state, 60.0), None, "he knows it by now");
    state.start_stage(StageId::WhatTheHeck, false);
    assert_eq!(at(&mut state, 60.0), None);
    state.start_stage(StageId::SnotAProblem, false);
    assert!(tip(&state).is_some_and(|t| t.contains("RAMMEN")));
    state.snot_duel.reset_round(2);
    assert_eq!(tip(&state), None);
}
