//! Monkey test: random input through every stage and menu must never crash or leak.

use super::level::StageId;
use super::math::Vec2;
use super::{GameScreen, GameState, InputState};

const FRAME: f32 = 1.0 / 60.0;
const RUNS: u32 = 6;
const SECONDS: f32 = 45.0;

struct Random(u32);

impl Random {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }

    fn one_in(&mut self, n: u32) -> bool {
        (self.next() >> 8).is_multiple_of(n)
    }

    /// Mostly runs to the right, so that runs get somewhere.
    fn input(&mut self) -> InputState {
        let right = !self.one_in(4);
        InputState {
            right,
            left: !right,
            up: self.one_in(4),
            down: self.one_in(5),
            up_pressed: self.one_in(12),
            down_pressed: self.one_in(12),
            left_pressed: !right,
            right_pressed: right,
            jump_pressed: self.one_in(4),
            jump_held: self.one_in(2),
            jump_released: self.one_in(5),
            shoot_held: self.one_in(2),
            shoot_pressed: self.one_in(6),
            mega_pressed: self.one_in(12),
            whip_pressed: self.one_in(6),
            whip_held: self.one_in(3),
            pause_pressed: self.one_in(400),
            confirm_pressed: self.one_in(10),
            restart_pressed: self.one_in(900),
        }
    }
}

#[test]
fn test_random_input_never_crashes_any_stage() {
    let mut random = Random(0x9E37_79B9);
    for stage in StageId::ALL {
        for run in 0..RUNS {
            let mut state = GameState::new();
            state.start_stage(stage, run % 2 == 0);
            if run % 3 == 1 {
                // Straight to a nearly defeated boss.
                let boss = &mut state.boss;
                boss.hp = 12;
                state.player.pos = Vec2::new(boss.pos.x - 200.0, boss.floor_y - 60.0);
            }
            let mut input = InputState::default();
            let mut idle_frames = 0;
            let mut played = 0;
            let total = (SECONDS / FRAME) as u32;
            for frame in 0..total {
                if frame % 6 == 0 {
                    input = random.input();
                }
                state.step(FRAME, &input);
                state.drain_events();
                let playing = matches!(
                    state.screen,
                    GameScreen::Playing
                        | GameScreen::AndyAsteroids
                        | GameScreen::SnotAProblem
                        | GameScreen::Garden
                );
                played += playing as u32;
                idle_frames = if playing { 0 } else { idle_frames + 1 };
                if idle_frames > 60 {
                    state.start_stage(stage, run % 2 == 0);
                }
                let pos = state.player.pos;
                assert!(pos.x.is_finite() && pos.y.is_finite(), "{stage:?} {run}");
                assert!(state.projectiles.len() < 300, "{stage:?} {run}");
                assert!(state.effects.particles.len() < 4000, "{stage:?} {run}");
            }
            assert!(played > total / 2, "{stage:?} {run} mostly sat in menus");
        }
    }
}
