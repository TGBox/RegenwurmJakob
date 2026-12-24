//! Rule tests and full bot playthroughs for "Jakobs Garten".

use std::collections::{HashSet, VecDeque};

use super::super::level::StageId;
use super::super::{GameScreen, GameState};
use super::room::Tile;
use super::*;

const DT: f32 = 1.0 / 120.0;

thread_local! {
    /// Difficulty of all rooms a bot enters on this test thread.
    static BOT_DIFFICULTY: std::cell::Cell<Difficulty> = const { std::cell::Cell::new(Difficulty::Normal) };
}

/// Drives a garden with readable commands, the way a player would.
struct Bot {
    g: GardenState,
    events: Vec<GameEvent>,
}

impl Bot {
    fn in_room(index: usize) -> Self {
        let mut bot = Self {
            g: GardenState::at_room(index),
            events: Vec::new(),
        };
        bot.g.difficulty = BOT_DIFFICULTY.with(|d| d.get());
        bot.wait(0.2);
        bot
    }

    fn tick(&mut self, input: &InputState) {
        self.g.step(DT, input, &mut self.events);
    }

    fn wait(&mut self, secs: f32) {
        for _ in 0..(secs / DT) as usize {
            self.tick(&InputState::default());
        }
    }

    /// Steers toward a point and lets go early enough to stop there.
    fn walking(&self, target_x: f32) -> InputState {
        let worm = &self.g.worm;
        let left_over = target_x - worm.feet.x;
        let braking = worm.vel.x * worm.vel.x / (2.0 * AIR_ACCEL);
        let coast = worm.vel.x * left_over > 0.0 && left_over.abs() <= braking;
        InputState {
            right: left_over > 0.0 && !coast,
            left: left_over < 0.0 && !coast,
            ..Default::default()
        }
    }

    fn plate_pressed(&self, channel: u8) -> bool {
        self.g
            .room
            .plates
            .iter()
            .any(|p| p.channel == channel && p.pressed)
    }

    /// Walks until Jakob's feet reach the column (in tiles).
    fn walk_to(&mut self, col: f32) {
        let target = col * TILE;
        for _ in 0..1800 {
            if (self.g.worm.feet.x - target).abs() < 2.5 {
                self.wait(0.12);
                return;
            }
            let input = self.walking(target);
            self.tick(&input);
        }
        panic!(
            "stuck at col {:.1}, row {:.1} on the way to {col}",
            self.g.worm.feet.x / TILE,
            self.g.worm.feet.y / TILE
        );
    }

    /// Jumps toward the column with the jump key held and walks on until it is reached.
    fn jump_to(&mut self, col: f32) {
        let mut input = self.walking(col * TILE);
        input.jump_held = true;
        input.jump_pressed = true;
        self.tick(&input);
        for _ in 0..600 {
            let near = (self.g.worm.feet.x - col * TILE).abs() < 3.0;
            if self.g.worm.on_ground && near {
                return;
            }
            let mut input = if near {
                InputState::default()
            } else {
                self.walking(col * TILE)
            };
            input.jump_held = true;
            self.tick(&input);
        }
        panic!(
            "jump to {col} ended at col {:.1}, row {:.1}, {} deaths, tail {:?}",
            self.g.worm.feet.x / TILE,
            self.g.worm.feet.y / TILE,
            self.g.deaths,
            self.g.tail
        );
    }

    fn throw(&mut self, high: bool) {
        let mut input = InputState {
            shoot_pressed: true,
            shoot_held: true,
            up: high,
            ..Default::default()
        };
        self.tick(&input);
        input.shoot_pressed = false;
        input.shoot_held = false;
        self.tick(&input);
        assert!(!self.g.worm.whole);
        self.wait(1.1);
    }

    /// Uses the aiming preview like a player: lines up the arc, then throws.
    fn throw_onto(&mut self, col: f32, high: bool) {
        // The arc can end in a pit once Jakob gets closer, so correct the aim a few times.
        for _ in 0..4 {
            self.face_right();
            let landing = self.g.throw_preview(high).last().unwrap().x;
            let offset = landing - self.g.worm.feet.x;
            self.walk_to(col - offset / TILE);
        }
        self.face_right();
        self.throw(high);
    }

    fn drop_tail(&mut self) {
        self.tick(&InputState {
            shoot_pressed: true,
            shoot_held: true,
            down: true,
            ..Default::default()
        });
        self.wait(0.6);
        assert!(self.g.worm.on_tail, "Jakob should stand on his rear half");
    }

    fn regrow(&mut self) {
        let mut input = InputState {
            down: true,
            down_pressed: true,
            ..Default::default()
        };
        self.tick(&input);
        input.down_pressed = false;
        for _ in 0..((REGROW_TIME + 0.6) / DT) as usize {
            self.tick(&input);
        }
        assert!(
            self.g.worm.whole,
            "regrowing failed at {:?}, dead_timer {}, deaths {}",
            self.g.worm.feet, self.g.dead_timer, self.g.deaths
        );
    }

    /// Holds down until Jakob has dropped through the loose soil and landed again.
    fn dig_down(&mut self) {
        let input = InputState {
            down: true,
            ..Default::default()
        };
        for _ in 0..300 {
            self.tick(&input);
        }
    }

    /// Jumps on the trampoline at one column and lets it throw him to the other one.
    fn bounce_to(&mut self, bouncer: f32, col: f32) {
        let mut target = bouncer;
        for tick in 0..900 {
            let mut input = self.walking(target * TILE);
            input.jump_pressed = tick == 0;
            input.jump_held = true;
            self.tick(&input);
            if self.g.worm.flung {
                target = col;
            }
            let near = (self.g.worm.feet.x - col * TILE).abs() < 5.0;
            if target == col && self.g.worm.on_ground && near {
                return;
            }
        }
        panic!(
            "bounce to {col} ended at col {:.1}, row {:.1}, {} deaths",
            self.g.worm.feet.x / TILE,
            self.g.worm.feet.y / TILE,
            self.g.deaths
        );
    }

    /// Steers the front half into the wind and hovers at its end.
    fn fly_up(&mut self, col: f32) {
        self.fly(col, |bot| {
            let feet = bot.g.worm.feet;
            let top = bot.g.room.wind_top(feet);
            top.is_some_and(|top| feet.y < top + HOVER_DEPTH + 7.0)
        });
    }

    fn jump_into_wind(&mut self, col: f32) {
        self.tick(&InputState {
            jump_pressed: true,
            jump_held: true,
            ..Default::default()
        });
        self.fly_up(col);
    }

    /// Lets the wind go and lands at another column.
    fn fly_to(&mut self, col: f32) {
        self.fly(col, |bot| bot.g.worm.on_ground);
    }

    fn fly(&mut self, col: f32, done: impl Fn(&Self) -> bool) {
        for tick in 0..900 {
            let input = self.walking(col * TILE);
            self.tick(&input);
            let near = (self.g.worm.feet.x - col * TILE).abs() < 5.0;
            if tick > 60 && near && done(self) {
                return;
            }
        }
        panic!(
            "flight to {col} ended at col {:.1}, row {:.1}, {} deaths",
            self.g.worm.feet.x / TILE,
            self.g.worm.feet.y / TILE,
            self.g.deaths
        );
    }

    /// Rides the rear half up in the wind until both hover.
    fn take_the_lift(&mut self, flower: f32) {
        self.walk_to(flower);
        self.drop_tail();
        self.wait(2.0);
        assert!(self.g.worm.on_tail, "{:?}", self.g.worm.feet);
    }

    /// Jumps on the floating rear half, wherever it is by now.
    fn board(&mut self) {
        for tick in 0..600 {
            let raft = self.g.tail.as_ref().expect("raft").feet.x;
            let mut input = self.walking(raft);
            input.jump_pressed = tick == 0;
            input.jump_held = true;
            self.tick(&input);
            if self.g.worm.on_tail {
                return;
            }
        }
        panic!(
            "missed the raft: {:?}, {} deaths",
            self.g.worm.feet, self.g.deaths
        );
    }

    fn ride_to(&mut self, col: f32) {
        for _ in 0..6000 {
            if self.g.worm.feet.x >= col * TILE {
                return;
            }
            self.tick(&InputState::default());
        }
        panic!(
            "raft stopped at col {:.1}, {} deaths",
            self.g.worm.feet.x / TILE,
            self.g.deaths
        );
    }

    fn face_right(&mut self) {
        self.g.worm.facing = Facing::Right;
    }

    fn wait_until(&mut self, what: &str, done: impl Fn(&GardenState) -> bool) {
        for _ in 0..2400 {
            if done(&self.g) {
                return;
            }
            self.tick(&InputState::default());
        }
        panic!("never happened: {what}");
    }

    fn is_chewing(g: &GardenState) -> bool {
        g.beetles
            .iter()
            .any(|b| matches!(b.mood, BeetleMood::Chewing(_)))
    }

    fn assert_cleared(&self) {
        assert!(self.g.clear_timer > 0.0, "exit was not reached");
        assert_eq!(self.g.deaths, 0);
    }

    /// Walks into the exit without waiting for it to count as "reached".
    fn enter_exit(&mut self) {
        for _ in 0..1200 {
            if self.g.clear_timer > 0.0 {
                return;
            }
            let input = self.walking(self.g.room.exit.center().x);
            self.tick(&input);
        }
    }
}

#[test]
fn test_all_rooms_parse_and_are_winnable_in_principle() {
    for i in 0..ROOM_COUNT {
        let room = Room::load(i).unwrap_or_else(|e| panic!("room {i}: {e}"));
        assert!(!room.blocks(body_rect(room.spawn, WHOLE_SIZE)), "room {i}");
        for gate in &room.gates {
            assert!(room.plates.iter().any(|p| p.channel == gate.channel));
        }
        for m in &room.mushrooms {
            assert!(
                !room.blocks(body_rect(m.feet, WHOLE_SIZE)),
                "room {i}: Jakob must fit whole at every checkpoint"
            );
        }
    }
    assert!(matches!(
        Room::load(ROOM_COUNT),
        Err(room::RoomError::UnknownRoom(_))
    ));
}

#[test]
fn test_parser_reports_broken_maps() {
    use room::{RoomError, ROOM_ROWS};
    assert_eq!(
        Room::parse("title: X\nmap:\n##"),
        Err(RoomError::RowCount(1))
    );
    assert!(matches!(Room::parse("quatsch"), Err(RoomError::Header(_))));
    let mut rows = vec!["####"; ROOM_ROWS];
    rows[3] = "#?.#";
    let source = format!("title: X\nmap:\n{}", rows.join("\n"));
    assert_eq!(Room::parse(&source), Err(RoomError::UnknownTile('?', 3)));
}

#[test]
fn test_bot_solves_room_one_with_the_switches() {
    let mut bot = Bot::in_room(0);
    bot.walk_to(9.5);
    bot.jump_to(12.5);
    bot.walk_to(15.0);
    bot.throw_onto(21.5, false);
    assert!(bot.plate_pressed(0), "tail at {:?}", bot.g.tail);
    bot.walk_to(32.5);
    bot.regrow();
    bot.wait(0.5);
    assert!(bot.g.room.gates[0].is_solid(), "gate closes behind Jakob");
    bot.walk_to(38.0);
    bot.throw(false);
    bot.walk_to(54.5);
    bot.regrow();
    bot.throw_onto(65.5, true);
    assert!(bot.plate_pressed(1), "tail at {:?}", bot.g.tail);
    bot.enter_exit();
    bot.assert_cleared();
}

#[test]
fn test_bot_solves_room_three_with_the_lure() {
    let mut bot = Bot::in_room(2);
    bot.throw_onto(16.0, false);
    bot.wait_until("first beetle bites", Bot::is_chewing);
    bot.walk_to(32.0);
    bot.jump_to(35.5);
    bot.regrow();
    bot.throw_onto(44.0, false);
    assert!(bot.plate_pressed(1));
    bot.wait_until("second beetle bites", Bot::is_chewing);
    bot.walk_to(52.5);
    bot.jump_to(56.0);
    bot.enter_exit();
    bot.assert_cleared();
}

#[test]
fn test_bot_solves_room_two_with_the_step() {
    let mut bot = Bot::in_room(1);
    bot.walk_to(12.7);
    bot.drop_tail();
    bot.jump_to(15.0);
    bot.walk_to(34.5);
    bot.walk_to(41.5);
    bot.regrow();
    bot.throw_onto(50.0, false);
    bot.walk_to(45.6);
    bot.jump_to(50.0);
    bot.jump_to(55.5);
    bot.walk_to(58.5);
    bot.regrow();
    bot.walk_to(64.7);
    bot.drop_tail();
    bot.jump_to(67.0);
    bot.enter_exit();
    bot.assert_cleared();
}

#[test]
fn test_bot_solves_room_four_with_everything() {
    let mut bot = Bot::in_room(3);
    bot.throw_onto(15.0, false);
    bot.walk_to(10.6);
    bot.jump_to(15.0);
    bot.jump_to(20.5);
    bot.walk_to(23.5);
    bot.regrow();
    bot.throw_onto(29.0, false);
    bot.wait_until("beetle bites", Bot::is_chewing);
    bot.walk_to(43.0);
    bot.jump_to(46.5);
    bot.regrow();
    bot.walk_to(50.7);
    bot.drop_tail();
    bot.jump_to(53.0);
    bot.walk_to(66.5);
    bot.walk_to(70.5);
    bot.regrow();
    bot.throw_onto(78.0, true);
    assert!(bot.plate_pressed(0), "tail at {:?}", bot.g.tail);
    bot.walk_to(90.0);
    bot.jump_to(94.0);
    bot.enter_exit();
    bot.assert_cleared();
}

/// Explores everything a never-splitting Jakob can reach.
fn reachable_without_splitting(room_index: usize) -> bool {
    const HOLD: usize = 10;
    let mut start = Bot::in_room(room_index).g;
    start.effects = EffectsState::new();
    let key = |g: &GardenState| {
        let q = |v: f32, step: f32| (v / step).round() as i32;
        (
            q(g.worm.feet.x, 4.0),
            q(g.worm.feet.y, 4.0),
            q(g.worm.vel.x, 65.0),
            q(g.worm.vel.y, 60.0),
            g.worm.on_ground,
            g.mole.as_ref().map(|m| q(m.x, 16.0)),
            g.beetles
                .iter()
                .map(|b| (q(b.feet.x, 16.0), b.facing == Facing::Left))
                .collect::<Vec<_>>(),
        )
    };
    let mut seen = HashSet::from([key(&start)]);
    let mut queue = VecDeque::from([start]);
    let mut events = Vec::new();
    while let Some(state) = queue.pop_front() {
        for (dir, jump) in [(0, false), (1, false), (-1, false), (1, true), (-1, true)] {
            let mut g = state.clone();
            for i in 0..HOLD {
                let input = InputState {
                    right: dir > 0,
                    left: dir < 0,
                    jump_held: jump,
                    jump_pressed: jump && i == 0,
                    ..Default::default()
                };
                g.step(DT, &input, &mut events);
            }
            events.clear();
            if g.clear_timer > 0.0 {
                return true;
            }
            g.effects = EffectsState::new();
            // A hit forces a split, which counts as using the mechanic.
            if g.worm.whole && g.dead_timer <= 0.0 && seen.insert(key(&g)) {
                queue.push_back(g);
            }
        }
    }
    assert!(seen.len() > 200, "search must actually explore the room");
    false
}

#[test]
fn test_no_room_can_be_cleared_without_splitting() {
    for i in 0..ROOM_COUNT {
        assert!(!reachable_without_splitting(i), "room {i} needs no split");
    }
}

#[test]
fn test_split_makes_jakob_smaller_and_join_restores_him() {
    let mut bot = Bot::in_room(0);
    let before = bot.g.worm.rect();
    bot.drop_tail();
    assert!(bot.g.worm.rect().w < before.w && bot.g.worm.rect().h < before.h);
    bot.tick(&InputState {
        shoot_pressed: true,
        shoot_held: true,
        ..Default::default()
    });
    assert!(bot.g.worm.whole && bot.g.tail.is_none());
    // The join press must not immediately throw the rear half again.
    bot.wait(0.3);
    assert!(bot.g.worm.whole);
}

#[test]
fn test_joining_from_far_away_is_refused() {
    let mut bot = Bot::in_room(0);
    bot.throw(false);
    bot.tick(&InputState {
        shoot_pressed: true,
        shoot_held: true,
        ..Default::default()
    });
    assert!(!bot.g.worm.whole && bot.g.tail.is_some());
}

#[test]
fn test_no_regrowing_inside_a_narrow_tunnel() {
    let mut bot = Bot::in_room(1);
    bot.g.worm.whole = false;
    bot.g.worm.feet = Vec2::new(30.0 * TILE, 13.0 * TILE);
    bot.wait(0.1);
    let mut input = InputState {
        down: true,
        down_pressed: true,
        ..Default::default()
    };
    for _ in 0..200 {
        bot.tick(&input);
        input.down_pressed = false;
    }
    assert!(!bot.g.worm.whole);
    assert!(!bot.g.room.blocks(bot.g.worm.rect()));
}

#[test]
fn test_beetle_hit_costs_the_tail_first_then_the_checkpoint() {
    let mut bot = Bot::in_room(2);
    bot.g.worm.feet = bot.g.beetles[0].feet;
    bot.tick(&InputState::default());
    assert!(!bot.g.worm.whole && bot.g.tail.is_some());
    assert_eq!(bot.g.deaths, 0);

    bot.g.tail = None;
    bot.g.worm.invuln = 0.0;
    bot.g.worm.feet = bot.g.beetles[0].feet;
    bot.tick(&InputState::default());
    assert_eq!(bot.g.deaths, 1);
    bot.wait(1.0);
    assert!(bot.g.worm.whole, "Jakob respawns in one piece");
}

#[test]
fn test_gate_never_closes_on_jakob() {
    let mut bot = Bot::in_room(0);
    let gate = bot.g.room.gates[0].rect;
    bot.g.room.gates[0].openness = 1.0;
    bot.g.worm.whole = false;
    bot.g.worm.feet = Vec2::new(gate.center().x, gate.bottom());
    bot.wait(1.0);
    assert!(!bot.g.room.gates[0].is_solid());
    bot.walk_to(31.0);
    bot.wait(0.5);
    assert!(bot.g.room.gates[0].is_solid());
}

#[test]
fn test_preview_matches_the_real_throw() {
    for high in [false, true] {
        let mut bot = Bot::in_room(0);
        let predicted = *bot.g.throw_preview(high).last().unwrap();
        let mut input = InputState {
            shoot_pressed: true,
            shoot_held: true,
            up: high,
            ..Default::default()
        };
        bot.tick(&input);
        input.shoot_pressed = false;
        input.shoot_held = false;
        bot.tick(&input);
        bot.wait_until("tail lands", |g| {
            g.tail.as_ref().is_some_and(|t| t.on_ground)
        });
        let landed = bot.g.tail.as_ref().unwrap().rect().center();
        assert!(landed.distance(predicted) < 1.0, "{landed:?} {predicted:?}");
    }
}

#[test]
fn test_room_restart_gives_back_dewdrops() {
    let mut g = GardenState::at_room(0);
    g.dewdrops = 1;
    g.score = DEWDROP_SCORE;
    g.restart_room();
    assert_eq!((g.dewdrops, g.score), (0, 0));
}

#[test]
fn test_garden_runs_as_a_stage_and_records_the_best_time() {
    let mut state = GameState::new();
    state.campaign_mode = false;
    state.start_stage(StageId::Garden, false);
    assert_eq!(state.screen, GameScreen::Garden);

    state.garden = GardenState::at_room(ROOM_COUNT - 1);
    state.garden.time = 42.0;
    state.garden.worm.feet = state.garden.room.exit.center();
    for _ in 0..200 {
        state.step(DT, &InputState::default());
    }
    assert_eq!(state.screen, GameScreen::LevelClear);
    let index = StageId::Garden.index();
    assert!(state.save_data.completed_stages[index]);
    assert!(state.save_data.best_stage_times[index].is_some_and(|t| t > 42.0));
}

#[test]
fn test_restart_key_restarts_only_the_current_room() {
    let mut state = GameState::new();
    state.start_stage(StageId::Garden, false);
    state.garden = GardenState::at_room(2);
    state.step(
        DT,
        &InputState {
            restart_pressed: true,
            ..Default::default()
        },
    );
    assert_eq!(state.screen, GameScreen::Garden);
    assert_eq!(state.garden.room_index, 2);
}

#[test]
fn test_dropping_with_down_held_does_not_regrow_until_released() {
    let mut bot = Bot::in_room(0);
    let mut input = InputState {
        shoot_pressed: true,
        shoot_held: true,
        down: true,
        ..Default::default()
    };
    bot.tick(&input);
    input.shoot_pressed = false;
    for _ in 0..300 {
        bot.tick(&input);
    }
    assert!(!bot.g.worm.whole && bot.g.worm.on_tail);
    bot.wait(0.1);
    bot.regrow();
}

#[test]
fn test_bot_solves_room_five_by_digging() {
    let mut bot = Bot::in_room(4);
    bot.walk_to(9.0);
    bot.throw(false);
    bot.walk_to(22.5);
    bot.regrow();
    bot.walk_to(28.7);
    bot.drop_tail();
    bot.jump_to(31.0);
    bot.walk_to(43.0);
    bot.dig_down();
    bot.walk_to(60.5);
    bot.regrow();
    bot.throw_onto(67.0, false);
    bot.wait_until("beetle bites", Bot::is_chewing);
    bot.walk_to(81.0);
    bot.jump_to(84.0);
    bot.enter_exit();
    bot.assert_cleared();
}

#[test]
fn test_bot_solves_room_six_on_the_compost_hill() {
    let mut bot = Bot::in_room(5);
    bot.throw_onto(14.0, true);
    assert!(bot.plate_pressed(0), "tail at {:?}", bot.g.tail);
    bot.walk_to(25.5);
    bot.regrow();
    bot.throw_onto(37.0, false);
    bot.walk_to(32.6);
    bot.jump_to(37.0);
    bot.jump_to(42.5);
    bot.walk_to(43.5);
    bot.regrow();
    bot.throw(false);
    bot.walk_to(57.5);
    bot.regrow();
    bot.throw_onto(64.0, false);
    bot.wait_until("beetle bites", Bot::is_chewing);
    bot.walk_to(72.5);
    bot.jump_to(76.0);
    bot.walk_to(83.5);
    bot.regrow();
    bot.walk_to(88.7);
    bot.drop_tail();
    bot.jump_to(91.0);
    bot.walk_to(107.0);
    bot.dig_down();
    bot.enter_exit();
    bot.assert_cleared();
}

#[test]
fn test_only_the_front_half_digs() {
    let mut bot = Bot::in_room(4);
    let right = InputState {
        right: true,
        ..Default::default()
    };
    for _ in 0..360 {
        bot.tick(&right);
    }
    assert!(bot.g.worm.feet.x < 13.0 * TILE, "whole Jakob is stopped");
    bot.g.worm.whole = false;
    for _ in 0..360 {
        bot.tick(&right);
    }
    assert!(bot.g.worm.feet.x > 14.0 * TILE);
    bot.g.restart_room();
    assert_eq!(bot.g.room, Room::load(4).unwrap(), "restart refills soil");
}

#[test]
fn test_reached_rooms_are_saved_and_selectable() {
    let mut state = GameState::new();
    state.start_stage(StageId::Garden, false);
    state.garden = GardenState::at_room(2);
    state.step(DT, &InputState::default());
    assert_eq!(state.save_data.garden_room, 2);
    let saved = crate::game::save::SaveData::deserialize(&state.save_data.serialize());
    assert_eq!(saved.garden_room, 2);

    state.screen = GameScreen::LevelSelect;
    state.menu_cursor = StageId::Garden.index();
    let confirm = InputState {
        confirm_pressed: true,
        ..Default::default()
    };
    state.step(DT, &confirm);
    assert_eq!(state.screen, GameScreen::GardenTitle);
    state.menu_cursor = 1;
    let right = InputState {
        right_pressed: true,
        ..Default::default()
    };
    for _ in 0..5 {
        state.step(DT, &right);
    }
    assert_eq!(state.garden_start_room, 2, "locked rooms stay locked");
    state.step(DT, &confirm);
    assert_eq!(state.screen, GameScreen::Garden);
    assert_eq!(state.garden.room_index, 2);

    // A partial run completes the stage but must not set a best time.
    state.garden = GardenState::at_room(ROOM_COUNT - 1);
    state.garden.worm.feet = state.garden.room.exit.center();
    for _ in 0..200 {
        state.step(DT, &InputState::default());
    }
    let index = StageId::Garden.index();
    assert!(state.save_data.completed_stages[index]);
    assert_eq!(state.save_data.best_stage_times[index], None);
}

#[test]
fn test_bot_solves_room_nine_with_the_mole_behind() {
    let mut bot = Bot::in_room(8);
    bot.walk_to(15.0);
    bot.jump_to(18.5);
    bot.walk_to(23.7);
    bot.jump_to(29.5);
    bot.throw(false);
    bot.walk_to(44.5);
    bot.regrow();
    bot.walk_to(53.7);
    bot.drop_tail();
    bot.jump_to(56.0);
    bot.walk_to(74.5);
    bot.regrow();
    bot.throw_onto(86.0, false);
    bot.walk_to(81.6);
    bot.jump_to(86.0);
    bot.jump_to(91.5);
    bot.enter_exit();
    bot.assert_cleared();
}

#[test]
fn test_mole_catches_a_waiting_jakob_and_retreats_after_respawn() {
    let mut bot = Bot::in_room(8);
    bot.wait(5.0);
    assert_eq!(bot.g.deaths, 0, "the mole sleeps until Jakob moves on");
    bot.walk_to(11.0);
    bot.wait_until("the mole catches Jakob", |g| g.deaths == 1);
    bot.wait(RESPAWN_DELAY + 0.1);
    let mole = bot.g.mole.as_ref().unwrap();
    assert!(!mole.awake && mole.x < bot.g.worm.feet.x - 150.0);
}

#[test]
fn test_mole_stops_to_eat_the_rear_half() {
    let mut bot = Bot::in_room(8);
    bot.walk_to(11.0);
    bot.throw(false);
    bot.walk_to(14.0);
    bot.g.worm.feet.x = 32.0 * TILE;
    bot.wait_until("the mole eats", |g| {
        g.mole.as_ref().is_some_and(|m| m.snack > 0.0)
    });
    assert!(bot.g.tail.is_none());
    let x = bot.g.mole.as_ref().unwrap().x;
    bot.wait(MOLE_SNACK_TIME - 0.2);
    assert_eq!(bot.g.mole.as_ref().unwrap().x, x);
}

/// Random input must never push a body into soil or leave Jakob without a way to recover.
#[test]
fn test_random_input_never_breaks_a_room() {
    for index in 0..ROOM_COUNT {
        for seed in 1..=12_u32 {
            let mut g = GardenState::at_room(index);
            let mut events = Vec::new();
            let mut rng = seed.wrapping_mul(0x9E37_79B9) ^ index as u32;
            let mut held = 0_u32;
            for tick in 0..14_400 {
                let before = held;
                if tick % 14 == 0 {
                    rng ^= rng << 13;
                    rng ^= rng >> 17;
                    rng ^= rng << 5;
                    held = rng;
                }
                let on = |bits: u32, value: u32| value & bits == bits;
                let pressed = |bits: u32| on(bits, held) && !on(bits, before);
                let input = InputState {
                    // Biased to the right so the runs get past the first obstacle.
                    right: on(1, held) || on(2, held),
                    left: on(12, held),
                    up: on(16, held),
                    down: on(96, held),
                    down_pressed: pressed(96),
                    jump_held: on(128, held),
                    jump_pressed: pressed(128),
                    jump_released: !on(128, held) && on(128, before),
                    shoot_held: on(256, held),
                    shoot_pressed: pressed(256),
                    ..Default::default()
                };
                g.step(DT, &input, &mut events);
                events.clear();
                if g.room_index != index || g.clear_timer > 0.0 {
                    break;
                }
                let at = (index, seed, tick);
                assert!(g.worm.feet.x.is_finite() && g.worm.feet.y.is_finite());
                assert!(
                    !g.room.blocks(g.worm.rect()),
                    "Jakob in soil {at:?}: {:?}",
                    g.worm
                );
                if let Some(tail) = &g.tail {
                    assert!(!g.room.blocks(tail.rect()), "tail in soil {at:?}: {tail:?}");
                    assert!(!g.worm.whole, "two rear halves {at:?}");
                }
                for b in &g.beetles {
                    assert!(!g.room.blocks(b.rect()), "beetle in soil {at:?}");
                }
            }
        }
    }
}

/// Tries jumps from every nearby surface, also off a dropped rear half.
fn dewdrop_is_reachable(index: usize, drop: usize) -> bool {
    let fresh = GardenState::at_room(index);
    let target = fresh.room.dewdrops[drop].center;
    let col = (target.x / TILE) as i32;
    for start in col - 7..=col + 7 {
        for row in 3..room::ROOM_ROWS as i32 {
            let feet = Vec2::new((start as f32 + 0.5) * TILE, row as f32 * TILE);
            let floor = Rect::new(feet.x - 4.0, feet.y, 8.0, 2.0);
            // On water he can only stand on his raft.
            let afloat = fresh.room.tile(start, row) == Tile::Water
                && fresh.room.tile(start, row - 1) == Tile::Air;
            let stands = afloat || fresh.room.blocks(floor);
            if fresh.room.blocks(body_rect(feet, FRONT_SIZE)) || !stands {
                continue;
            }
            // The first room does not teach the step yet.
            let steps: &[bool] = match (index, afloat) {
                (0, _) => &[false],
                (_, true) => &[true],
                (_, false) => &[false, true],
            };
            for &on_tail in steps {
                let mut bot = Bot::in_room(index);
                bot.g.beetles.clear();
                bot.g.mole = None;
                bot.g.worm.whole = false;
                bot.g.worm.feet = feet;
                if on_tail {
                    bot.g.tail = Some(Tail {
                        feet,
                        vel: Vec2::zero(),
                        on_ground: true,
                        squash: 0.0,
                        in_wind: false,
                    });
                    bot.g.worm.feet.y -= TAIL_SIZE.y;
                }
                bot.wait(0.1);
                for tick in 0..120 {
                    let mut input = bot.walking(target.x);
                    input.jump_held = true;
                    input.jump_pressed = tick == 0;
                    bot.tick(&input);
                    if bot.g.room.dewdrops[drop].taken {
                        return true;
                    }
                }
            }
        }
    }
    false
}

#[test]
fn test_every_dewdrop_can_be_collected() {
    for index in 0..ROOM_COUNT {
        let count = Room::load(index).unwrap().dewdrops.len();
        for drop in 0..count {
            assert!(
                dewdrop_is_reachable(index, drop),
                "room {index}, dewdrop {drop} is out of reach"
            );
        }
    }
}

#[test]
fn test_edited_room_is_reloaded_and_survives_a_restart() {
    let source = include_str!("rooms/1_schalter.txt");
    let mut g = GardenState::at_room(0);
    g.time = 9.0;
    let edited = source.replace("DER SCHALTER", "MEIN RAUM");
    g.reload_room(&edited).unwrap();
    g.restart_room();
    assert_eq!((g.room.title.as_str(), g.room_index), ("MEIN RAUM", 0));
    assert_eq!(g.time, 9.0);

    let err = g.reload_room(&source.replace('S', "?")).unwrap_err();
    assert!(!err.to_string().is_empty());
    assert_eq!(g.room.title, "MEIN RAUM", "a broken map changes nothing");
}

#[test]
fn test_room_files_exist_where_live_reloading_looks_for_them() {
    for i in 0..ROOM_COUNT {
        let path = std::path::Path::new(room::ROOM_DIR).join(Room::file_name(i).unwrap());
        assert!(path.is_file(), "{path:?}");
    }
}

#[test]
fn test_pause_menu_restarts_only_the_current_room() {
    let mut state = GameState::new();
    state.start_stage(StageId::Garden, false);
    state.garden = GardenState::at_room(3);
    state.garden.time = 60.0;
    state.garden.worm.feet.x += 40.0;
    state.step(
        DT,
        &InputState {
            pause_pressed: true,
            ..Default::default()
        },
    );
    assert_eq!(state.screen, GameScreen::Paused);
    state.menu_cursor = 1;
    state.step(
        DT,
        &InputState {
            confirm_pressed: true,
            ..Default::default()
        },
    );
    assert_eq!(state.screen, GameScreen::Garden);
    assert_eq!(state.garden.room_index, 3);
    assert_eq!(state.garden.worm.feet, state.garden.room.spawn);
    assert_eq!(state.garden.time, 60.0, "the clock keeps running");
}

#[test]
fn test_dewdrop_counts_match_the_maps() {
    let mut g = GardenState::at_room(0);
    let (_, hidden) = g.room_dewdrops();
    assert!(hidden > 0);
    g.worm.feet = g.room.dewdrops[0].center;
    g.step(DT, &InputState::default(), &mut Vec::new());
    assert_eq!(g.room_dewdrops(), (1, hidden));
    assert_eq!(dewdrops_from_room(0), hidden + dewdrops_from_room(1));
    assert_eq!(dewdrops_from_room(ROOM_COUNT), 0);
}

#[test]
fn test_room_records_keep_the_fastest_time_and_survive_saving() {
    let clear_room_two = |state: &mut GameState, secs: f32, edited: bool| {
        state.start_stage(StageId::Garden, false);
        state.garden = GardenState::at_room(2);
        state.garden.edited = edited;
        state.garden.room_time = secs;
        state.garden.worm.feet = state.garden.room.exit.center();
        for _ in 0..4 {
            state.step(DT, &InputState::default());
        }
    };
    let mut state = GameState::new();
    clear_room_two(&mut state, 5.0, true);
    assert_eq!(
        state.save_data.garden_best[1][2], None,
        "edited maps do not count"
    );
    clear_room_two(&mut state, 30.0, false);
    clear_room_two(&mut state, 20.0, false);
    clear_room_two(&mut state, 40.0, false);
    let best = state.save_data.garden_best[1][2].unwrap();
    assert!((20.0..20.5).contains(&best));

    let saved = crate::game::save::SaveData::deserialize(&state.save_data.serialize());
    assert!((saved.garden_best[1][2].unwrap() - best).abs() < 0.01);
    assert_eq!(saved.garden_best[1][0], None);
}

#[test]
fn test_restarting_a_room_resets_its_clock_only() {
    let mut bot = Bot::in_room(1);
    bot.wait(2.0);
    bot.g.restart_room();
    assert_eq!(bot.g.room_time, 0.0);
    assert!(bot.g.time > 2.0);
}

#[test]
fn test_bot_solves_room_seven_through_the_window() {
    let mut bot = Bot::in_room(6);
    // Too close to the wall the tail bounces off, so stand back for the window.
    bot.walk_to(17.3);
    bot.throw(true);
    assert!(bot.plate_pressed(0), "tail at {:?}", bot.g.tail);
    bot.walk_to(31.5);
    bot.regrow();
    bot.throw_onto(43.0, false);
    bot.walk_to(38.6);
    bot.jump_to(43.0);
    bot.jump_to(48.5);
    bot.walk_to(49.5);
    bot.regrow();
    bot.throw(false);
    bot.walk_to(62.5);
    bot.regrow();
    bot.walk_to(70.3);
    bot.throw(true);
    assert!(bot.plate_pressed(1), "tail at {:?}", bot.g.tail);
    bot.wait_until("beetle bites", Bot::is_chewing);
    bot.enter_exit();
    bot.assert_cleared();
}

#[test]
fn test_main_menu_opens_the_garden_and_back_returns_there() {
    let mut state = GameState::new();
    state.menu_cursor = 1;
    let confirm = InputState {
        confirm_pressed: true,
        ..Default::default()
    };
    state.step(DT, &confirm);
    assert_eq!(state.screen, GameScreen::GardenTitle);
    let back = InputState {
        pause_pressed: true,
        ..Default::default()
    };
    state.step(DT, &back);
    assert_eq!((state.screen, state.menu_cursor), (GameScreen::Title, 1));
    assert!(!state.should_exit);
}

#[test]
fn test_touching_a_skipped_mushroom_never_moves_the_checkpoint_back() {
    let mut bot = Bot::in_room(5);
    let first = bot.g.room.mushrooms[0].feet;
    let mut far = first;
    for m in &bot.g.room.mushrooms {
        if m.feet.x > far.x {
            far = m.feet;
        }
    }
    bot.g.worm.feet = far;
    bot.wait(0.1);
    bot.g.worm.feet = first;
    bot.wait(0.1);
    assert!(bot.g.room.mushrooms.iter().filter(|m| m.lit).count() >= 2);
    assert_eq!(bot.g.checkpoint, far);
}

#[test]
fn test_leaving_through_the_pause_menu_offers_the_same_room_again() {
    let mut state = GameState::new();
    state.start_stage(StageId::Garden, false);
    state.garden = GardenState::at_room(4);
    state.step(DT, &InputState::default());
    let pause = InputState {
        pause_pressed: true,
        ..Default::default()
    };
    let confirm = InputState {
        confirm_pressed: true,
        ..Default::default()
    };
    state.step(DT, &pause);
    state.menu_cursor = 5; // HAUPTMENÜ
    state.step(DT, &confirm);
    assert_eq!((state.screen, state.menu_cursor), (GameScreen::Title, 1));
    state.step(DT, &confirm);
    state.step(DT, &confirm);
    assert_eq!(state.screen, GameScreen::Garden);
    assert_eq!(state.garden.room_index, 4);
}

#[test]
fn test_last_garden_room_survives_quitting_the_game() {
    use crate::game::save::SaveData;
    let mut state = GameState::new();
    state.start_stage(StageId::Garden, false);
    state.garden = GardenState::at_room(3);
    state.step(DT, &InputState::default());
    state.paused_from_screen = GameScreen::Garden;
    state.screen = GameScreen::Paused;
    state.menu_cursor = 5;
    let confirm = InputState {
        confirm_pressed: true,
        ..Default::default()
    };
    state.step(DT, &confirm);
    assert!(state.save_dirty);

    let mut next = GameState::new();
    next.apply_save(SaveData::deserialize(&state.save_data.serialize()));
    assert_eq!(next.garden_start_room, 3);

    // A tampered or old file never unlocks rooms.
    let odd = SaveData::deserialize("garden,1\ngarden_last,99\n");
    assert_eq!(odd.garden_last, 1);
    assert_eq!(SaveData::deserialize("").garden_last, 0);
}

#[test]
fn test_entering_a_room_saves_the_place_and_finishing_resets_it() {
    let mut state = GameState::new();
    state.start_stage(StageId::Garden, false);
    state.garden.worm.feet = state.garden.room.exit.center();
    for _ in 0..200 {
        state.step(DT, &InputState::default());
    }
    assert_eq!(state.garden.room_index, 1);
    assert_eq!(state.save_data.garden_last, 1);
    assert!(state.save_dirty);

    state.garden = GardenState::at_room(ROOM_COUNT - 1);
    state.garden.worm.feet = state.garden.room.exit.center();
    for _ in 0..200 {
        state.step(DT, &InputState::default());
    }
    assert_eq!(state.screen, GameScreen::LevelClear);
    assert_eq!(state.save_data.garden_last, 0);
}

#[test]
fn test_most_dewdrops_per_room_are_remembered_on_clear() {
    use crate::game::save::SaveData;
    let clear_first_room = |state: &mut GameState, take: usize| {
        state.garden_start_room = 0;
        state.start_stage(StageId::Garden, false);
        for drop in state.garden.room.dewdrops.iter_mut().take(take) {
            drop.taken = true;
        }
        state.garden.worm.feet = state.garden.room.exit.center();
        for _ in 0..4 {
            state.step(DT, &InputState::default());
        }
    };
    let mut state = GameState::new();
    clear_first_room(&mut state, 2);
    clear_first_room(&mut state, 1);
    assert_eq!(
        state.save_data.garden_dew[0], 2,
        "a worse run keeps the maximum"
    );
    let saved = SaveData::deserialize(&state.save_data.serialize());
    assert_eq!(saved.garden_dew, state.save_data.garden_dew);
    assert_eq!(dewdrops_in_room(0), 2);
}

#[test]
fn test_bots_solve_every_room_on_easy_and_hard() {
    for difficulty in [Difficulty::Easy, Difficulty::Hard] {
        BOT_DIFFICULTY.with(|d| d.set(difficulty));
        test_bot_solves_room_one_with_the_switches();
        test_bot_solves_room_two_with_the_step();
        test_bot_solves_room_three_with_the_lure();
        test_bot_solves_room_four_with_everything();
        test_bot_solves_room_five_by_digging();
        test_bot_solves_room_six_on_the_compost_hill();
        test_bot_solves_room_nine_with_the_mole_behind();
        test_bot_solves_room_seven_through_the_window();
        test_bot_solves_room_eight_down_the_shaft();
        test_bot_solves_room_ten_with_the_trampoline();
        test_bot_solves_room_eleven_on_the_crust();
        test_bot_solves_room_twelve_on_the_raft();
        test_bot_solves_room_thirteen_up_the_tower();
        test_bot_solves_room_fourteen_over_thin_ground();
        test_bot_solves_room_fifteen_down_the_river();
        test_bot_escapes_the_mole_in_room_sixteen();
        test_bot_solves_room_seventeen_with_the_flower();
        test_bot_solves_room_eighteen_from_wind_to_wind();
        test_bot_solves_room_nineteen_with_the_flying_bait();
        test_bot_solves_room_twenty_with_all_elements();
        test_bot_solves_room_twenty_one_up_to_the_attic();
        test_bot_solves_room_twenty_two_through_the_locks();
        test_bot_escapes_the_mole_in_room_twenty_three();
        test_bot_solves_room_twenty_four_while_the_beetle_chews();
        test_bot_solves_room_twenty_five_with_a_long_breath();
    }
}

#[test]
fn test_difficulty_setting_reaches_the_garden_and_survives_a_restart() {
    let mut state = GameState::new();
    state.save_data.settings.difficulty = Difficulty::Hard;
    state.start_stage(StageId::Garden, false);
    state.step(DT, &InputState::default());
    let hard = (state.garden.chew_time(), state.garden.mole_speed());
    state.garden.restart_room();
    assert_eq!(state.garden.difficulty, Difficulty::Hard);
    state.garden.difficulty = Difficulty::Easy;
    assert!(state.garden.chew_time() > hard.0 && state.garden.mole_speed() < hard.1);
}

#[test]
fn test_room_records_are_separate_per_difficulty() {
    use crate::game::save::SaveData;
    let mut data = SaveData::default();
    assert!(data.record_garden_room(Difficulty::Easy, 0, 10.0));
    assert!(data.record_garden_room(Difficulty::Hard, 0, 25.0));
    assert!(!data.record_garden_room(Difficulty::Hard, 0, 30.0));
    let saved = SaveData::deserialize(&data.serialize());
    assert_eq!(saved.garden_best, data.garden_best);
    assert_eq!(saved.garden_best[1][0], None);

    let old = SaveData::deserialize("garden_best,3,48.26\ngarden_best,0,5.0,9\n");
    assert_eq!(
        old.garden_best[1][3],
        Some(48.26),
        "old files count as normal"
    );
    assert!(old.garden_best.iter().all(|rooms| rooms[0].is_none()));
}

#[test]
fn test_switching_to_hard_at_the_exit_does_not_earn_a_hard_record() {
    let mut state = GameState::new();
    state.save_data.settings.difficulty = Difficulty::Easy;
    state.start_stage(StageId::Garden, false);
    state.step(DT, &InputState::default());
    state.save_data.settings.difficulty = Difficulty::Hard;
    state.garden.worm.feet = state.garden.room.exit.center();
    for _ in 0..4 {
        state.step(DT, &InputState::default());
    }
    assert!(state.save_data.garden_best[0][0].is_some());
    assert_eq!(state.save_data.garden_best[2][0], None);

    state.garden.restart_room();
    assert_eq!(state.garden.easiest, None, "a restart gives a fresh chance");
}

#[test]
fn test_bot_solves_room_eight_down_the_shaft() {
    let mut bot = Bot::in_room(7);
    bot.throw_onto(21.0, false);
    assert!(bot.plate_pressed(0), "tail at {:?}", bot.g.tail);
    bot.walk_to(18.8);
    bot.jump_to(23.5);
    bot.walk_to(34.5);
    bot.regrow();
    bot.walk_to(49.5);
    bot.throw_onto(59.0, false);
    bot.walk_to(54.6);
    bot.jump_to(59.0);
    bot.jump_to(64.5);
    bot.enter_exit();
    bot.assert_cleared();
}

#[test]
fn test_jakob_can_climb_out_of_the_shaft_again() {
    let mut bot = Bot::in_room(7);
    bot.g.worm.feet = Vec2::new(21.0 * TILE, 18.0 * TILE);
    bot.wait(0.1);
    bot.drop_tail();
    bot.jump_to(18.5);
    assert!(
        bot.g.worm.feet.y <= 13.0 * TILE + 1.0,
        "{:?}",
        bot.g.worm.feet
    );
}

#[test]
fn test_room_file_numbers_match_the_play_order() {
    for i in 0..ROOM_COUNT {
        let name = Room::file_name(i).unwrap();
        let number = name.split('_').next().and_then(|n| n.parse::<usize>().ok());
        // Own rooms may use any name; numbered files must sit at their number.
        assert!(
            number.is_none_or(|n| n == i + 1),
            "{name} is room {}",
            i + 1
        );
    }
}

/// One run through the whole garden: collects every dewdrop and walks out of each room.
#[test]
fn test_full_run_from_first_room_to_the_ending() {
    use crate::game::save::SaveData;
    let mut state = GameState::new();
    state.start_stage(StageId::Garden, false);
    let mut visited = Vec::new();
    while state.screen == GameScreen::Garden {
        let index = state.garden.room_index;
        assert!(visited.len() < ROOM_COUNT, "rooms repeat: {visited:?}");
        visited.push(index);
        assert!(state.garden.worm.whole && state.garden.tail.is_none());
        for i in 0..state.garden.room.dewdrops.len() {
            state.garden.worm.feet = state.garden.room.dewdrops[i].center;
            state.garden.worm.vel = Vec2::zero();
            state.step(DT, &InputState::default());
        }
        state.garden.worm.feet = state.garden.room.exit.center();
        state.garden.worm.vel = Vec2::zero();
        for _ in 0..400 {
            state.step(DT, &InputState::default());
            if state.screen != GameScreen::Garden || state.garden.room_index != index {
                break;
            }
        }
    }
    assert_eq!(visited, (0..ROOM_COUNT).collect::<Vec<_>>());
    assert_eq!(state.screen, GameScreen::LevelClear);
    assert_eq!(state.garden.deaths, 0);
    assert_eq!(state.garden.dewdrops as usize, state.garden_dewdrop_total);
    assert_eq!(
        state.score,
        ROOM_COUNT as u32 * ROOM_SCORE + state.garden.dewdrops * DEWDROP_SCORE
    );
    assert!(state.new_best_time);

    let saved = SaveData::deserialize(&state.save_data.serialize());
    assert_eq!((saved.garden_room, saved.garden_last), (ROOM_COUNT - 1, 0));
    for i in 0..ROOM_COUNT {
        assert_eq!(saved.garden_dew[i], dewdrops_in_room(i), "room {i}");
        assert!(saved.garden_best[1][i].is_some(), "room {i}");
    }
    assert!(saved.best_stage_times[StageId::Garden.index()].is_some());
}

#[test]
fn test_bot_solves_room_ten_with_the_trampoline() {
    let mut bot = Bot::in_room(9);
    bot.walk_to(8.0);
    bot.bounce_to(11.0, 16.0);
    bot.walk_to(29.0);
    bot.drop_tail();
    bot.bounce_to(33.0, 38.0);
    bot.walk_to(46.5);
    bot.regrow();
    bot.walk_to(51.7);
    bot.throw(false);
    bot.wait(1.0);
    assert!(bot.plate_pressed(0), "tail at {:?}", bot.g.tail);
    bot.enter_exit();
    bot.assert_cleared();
}

#[test]
fn test_bot_solves_room_eleven_on_the_crust() {
    let mut bot = Bot::in_room(10);
    bot.walk_to(6.0);
    bot.throw(false);
    bot.walk_to(23.5);
    bot.regrow();
    bot.walk_to(30.5);
    bot.wait_until("the crust breaks", |g| g.worm.feet.y > 17.0 * TILE);
    bot.wait(0.6);
    bot.walk_to(41.0);
    bot.walk_to(45.5);
    bot.wait(0.8);
    bot.drop_tail();
    assert!(bot.plate_pressed(0));
    bot.jump_to(49.0);
    bot.enter_exit();
    bot.assert_cleared();
}

#[test]
fn test_bot_solves_room_twelve_on_the_raft() {
    let mut bot = Bot::in_room(11);
    bot.walk_to(9.0);
    bot.throw(false);
    bot.walk_to(11.2);
    bot.board();
    bot.ride_to(27.5);
    bot.jump_to(33.0);
    bot.regrow();
    bot.walk_to(39.0);
    bot.throw(false);
    bot.walk_to(41.2);
    bot.board();
    bot.ride_to(49.5);
    bot.jump_to(53.0);
    bot.wait_until("the raft is through", |g| {
        g.tail.as_ref().is_some_and(|t| t.feet.x > 55.0 * TILE)
    });
    bot.board();
    bot.ride_to(59.5);
    bot.jump_to(63.0);
    bot.wait_until("the raft is through", |g| {
        g.tail.as_ref().is_some_and(|t| t.feet.x > 65.0 * TILE)
    });
    bot.board();
    bot.ride_to(66.5);
    bot.jump_to(72.0);
    bot.enter_exit();
    bot.assert_cleared();
}

#[test]
fn test_bot_solves_room_thirteen_up_the_tower() {
    let mut bot = Bot::in_room(12);
    bot.walk_to(8.0);
    bot.bounce_to(12.0, 18.0);
    bot.walk_to(22.0);
    bot.drop_tail();
    bot.bounce_to(26.0, 32.0);
    bot.regrow();
    bot.walk_to(39.0);
    bot.face_right();
    bot.throw(false);
    bot.wait_until("the beetle bites", Bot::is_chewing);
    bot.enter_exit();
    bot.assert_cleared();
}

#[test]
fn test_bot_solves_room_fourteen_over_thin_ground() {
    let mut bot = Bot::in_room(13);
    bot.walk_to(8.0);
    bot.throw(false);
    bot.wait_until("the beetle bites", Bot::is_chewing);
    bot.walk_to(21.5);
    bot.regrow();
    bot.throw(false);
    bot.walk_to(24.2);
    bot.board();
    bot.ride_to(39.5);
    bot.jump_to(46.0);
    bot.walk_to(57.3);
    bot.bounce_to(59.0, 64.0);
    bot.enter_exit();
    bot.assert_cleared();
}

#[test]
fn test_bot_solves_room_fifteen_down_the_river() {
    let mut bot = Bot::in_room(14);
    bot.walk_to(9.0);
    bot.throw(false);
    bot.walk_to(11.2);
    bot.board();
    bot.ride_to(19.0);
    bot.jump_to(23.0);
    bot.wait_until("the raft is through", |g| {
        g.tail.as_ref().is_some_and(|t| t.feet.x > 25.0 * TILE)
    });
    bot.board();
    bot.ride_to(55.5);
    bot.jump_to(62.0);
    bot.bounce_to(68.0, 72.0);
    bot.enter_exit();
    bot.assert_cleared();
}

#[test]
fn test_bot_escapes_the_mole_in_room_sixteen() {
    let mut bot = Bot::in_room(15);
    bot.walk_to(18.0);
    bot.bounce_to(22.0, 27.0);
    bot.walk_to(37.0);
    bot.drop_tail();
    bot.walk_to(47.8);
    bot.bounce_to(51.0, 56.0);
    bot.walk_to(62.5);
    bot.regrow();
    bot.throw_onto(74.0, false);
    bot.walk_to(69.6);
    bot.jump_to(74.0);
    bot.jump_to(79.5);
    bot.enter_exit();
    bot.assert_cleared();
}

#[test]
fn test_bot_solves_room_seventeen_with_the_flower() {
    let mut bot = Bot::in_room(16);
    bot.walk_to(7.0);
    bot.throw(false);
    bot.fly_up(15.0);
    bot.fly_to(20.0);
    bot.walk_to(29.0);
    bot.regrow();
    bot.walk_to(33.0);
    bot.throw(true);
    bot.wait(0.8);
    assert!(bot.plate_pressed(0), "tail at {:?}", bot.g.tail);
    bot.walk_to(35.0);
    bot.fly_up(37.0);
    bot.fly_to(40.0);
    bot.walk_to(57.0);
    bot.regrow();
    bot.take_the_lift(63.0);
    bot.jump_to(69.0);
    bot.enter_exit();
    bot.assert_cleared();
}

#[test]
fn test_bot_solves_room_eighteen_from_wind_to_wind() {
    let mut bot = Bot::in_room(17);
    bot.walk_to(15.0);
    bot.wait(0.5);
    bot.throw(false);
    bot.fly_up(15.0);
    bot.fly_to(23.0);
    bot.walk_to(35.0);
    for flower in [40.0, 45.0, 50.0] {
        bot.fly_up(flower);
    }
    bot.fly_to(55.0);
    bot.enter_exit();
    bot.assert_cleared();
}

#[test]
fn test_bot_solves_room_nineteen_with_the_flying_bait() {
    let mut bot = Bot::in_room(18);
    bot.take_the_lift(18.0);
    bot.jump_to(14.0);
    bot.wait_until("the beetle waits on the pebble", |g| {
        g.room.plates[0].pressed
    });
    bot.jump_to(30.0);
    bot.walk_to(41.0);
    bot.regrow();
    bot.take_the_lift(48.0);
    bot.jump_to(55.0);
    bot.enter_exit();
    bot.assert_cleared();
}

#[test]
fn test_bot_solves_room_twenty_with_all_elements() {
    let mut bot = Bot::in_room(19);
    bot.walk_to(7.0);
    bot.bounce_to(11.0, 17.0);
    bot.walk_to(23.0);
    bot.wait(0.8);
    bot.throw(false);
    bot.fly_up(23.0);
    bot.fly_to(28.0);
    bot.walk_to(34.5);
    bot.regrow();
    bot.throw(false);
    bot.walk_to(37.2);
    bot.board();
    bot.ride_to(50.5);
    bot.jump_to(57.0);
    bot.regrow();
    bot.take_the_lift(65.0);
    bot.jump_to(61.0);
    bot.wait_until("the beetle waits on the pebble", |g| {
        g.room.plates[0].pressed
    });
    bot.jump_to(78.0);
    bot.walk_to(89.0);
    bot.jump_into_wind(95.0);
    bot.fly_to(102.0);
    bot.enter_exit();
    bot.assert_cleared();
}

#[test]
fn test_bot_solves_room_twenty_one_up_to_the_attic() {
    let mut bot = Bot::in_room(20);
    bot.throw(false);
    bot.fly_up(9.0);
    bot.fly_to(13.0);
    bot.fly_up(20.0);
    bot.fly_to(24.0);
    bot.enter_exit();
    bot.assert_cleared();
}

#[test]
fn test_bot_solves_room_twenty_two_through_the_locks() {
    let mut bot = Bot::in_room(21);
    bot.walk_to(9.0);
    bot.throw(false);
    bot.walk_to(11.2);
    bot.board();
    bot.ride_to(31.5);
    bot.jump_to(36.0);
    bot.walk_to(40.0);
    bot.wait_until("the raft is through the first lock", |g| {
        g.tail.as_ref().is_some_and(|t| t.feet.x > 42.0 * TILE)
    });
    bot.walk_to(44.0);
    bot.wait_until("the raft is below", |g| {
        g.tail.as_ref().is_some_and(|t| t.feet.x > 46.0 * TILE)
    });
    bot.board();
    bot.ride_to(51.5);
    bot.jump_to(56.0);
    bot.wait_until("the raft is through the second lock", |g| {
        g.tail.as_ref().is_some_and(|t| t.feet.x > 64.0 * TILE)
    });
    bot.walk_to(66.0);
    bot.wait_until("the raft is below", |g| {
        g.tail.as_ref().is_some_and(|t| t.feet.x > 68.0 * TILE)
    });
    bot.board();
    bot.ride_to(70.5);
    bot.jump_to(76.0);
    bot.enter_exit();
    bot.assert_cleared();
}

#[test]
fn test_bot_escapes_the_mole_in_room_twenty_three() {
    let mut bot = Bot::in_room(22);
    bot.walk_to(16.0);
    bot.drop_tail();
    bot.fly_up(23.0);
    bot.fly_to(27.0);
    bot.walk_to(42.0);
    bot.jump_into_wind(48.0);
    bot.fly_to(56.0);
    bot.walk_to(76.0);
    bot.fly_up(78.0);
    bot.fly_to(82.0);
    bot.enter_exit();
    bot.assert_cleared();
}

#[test]
fn test_rear_half_on_another_floor_does_not_keep_the_wind_off() {
    let mut bot = Bot::in_room(20);
    bot.g.worm.whole = false;
    bot.g.worm.feet = Vec2::new(20.0 * TILE, 9.0 * TILE);
    bot.g.tail = Some(Tail {
        feet: Vec2::new(20.0 * TILE, 18.0 * TILE),
        vel: Vec2::zero(),
        on_ground: true,
        squash: 0.0,
        in_wind: false,
    });
    bot.wait(1.0);
    assert!(bot.g.worm.feet.y < 4.0 * TILE, "{:?}", bot.g.worm.feet);
}

#[test]
fn test_room_can_set_the_pace_of_its_mole() {
    let slow = GardenState::at_room(15).mole_speed();
    assert!(GardenState::at_room(22).mole_speed() > slow * 1.5);
    let source = include_str!("rooms/23_maulwurf_fliegt.txt");
    for broken in ["mole: schnell", "mole: 0", "mole: NaN"] {
        let map = source.replace("mole: 1.6", broken);
        assert!(matches!(Room::parse(&map), Err(room::RoomError::Header(_))));
    }
}

#[test]
fn test_wind_is_heard_once_for_each_half() {
    let mut bot = Bot::in_room(16);
    bot.walk_to(7.0);
    bot.throw(false);
    bot.events.clear();
    bot.fly_up(15.0);
    bot.wait(3.0);
    let gusts = |bot: &Bot| {
        let gust = |e: &&GameEvent| **e == GameEvent::WindGust;
        bot.events.iter().filter(gust).count()
    };
    assert_eq!(gusts(&bot), 1, "hovering stays quiet");
    let mut bot = Bot::in_room(16);
    bot.walk_to(15.0);
    assert_eq!(gusts(&bot), 0, "the whole worm feels nothing");
    bot.drop_tail();
    bot.wait(2.0);
    assert!((1..=2).contains(&gusts(&bot)), "{}", gusts(&bot));
}

/// Random play from one state that remembers one state for each place. Tells whether `done` came
/// true on the way.
fn wander(
    start: &GardenState,
    tries: u32,
    seed: u32,
    done: impl Fn(&GardenState) -> bool,
) -> (bool, Vec<GardenState>) {
    let place = |g: &GardenState| {
        let feet = g.worm.feet;
        let (col, row) = ((feet.x / TILE) as i32, (feet.y / TILE) as i32);
        (col, row, g.worm.whole)
    };
    let mut rng = seed;
    let mut random = move || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng >> 4
    };
    let mut known = std::collections::BTreeMap::from([(place(start), start.clone())]);
    let mut events = Vec::new();
    for _ in 0..tries {
        let pick = random() as usize % known.len();
        let mut g = known.values().nth(pick).unwrap().clone();
        let deaths = g.deaths;
        let mut input = InputState::default();
        for step in 0..200 {
            input.jump_pressed = false;
            input.shoot_pressed = false;
            if step % 20 == 0 {
                let r = random();
                let (jump, throw) = (r & 0x180 != 0, r & 0xE00 == 0);
                input = InputState {
                    down: true,
                    ..Default::default()
                };
                if r & 0x7000 != 0 {
                    input = InputState {
                        right: r & 3 < 2,
                        left: r & 3 == 2,
                        up: r & 0x10 == 0,
                        down: r & 0x60 == 0,
                        jump_pressed: jump,
                        jump_held: jump,
                        shoot_pressed: throw,
                        shoot_held: throw,
                        ..Default::default()
                    };
                }
            }
            g.step(DT, &input, &mut events);
            events.clear();
            if done(&g) {
                return (true, Vec::new());
            }
            if g.deaths > deaths || g.clear_timer > 0.0 {
                break;
            }
            assert!(!g.room.blocks(g.worm.rect()), "in the soil: {:?}", g.worm);
            if step % 10 == 0 && g.worm.on_ground {
                g.effects = EffectsState::new();
                known.entry(place(&g)).or_insert_with(|| g.clone());
            }
        }
    }
    (false, known.into_values().collect())
}

#[test]
fn test_jakob_never_gets_stuck() {
    for index in 0..ROOM_COUNT {
        let fresh = GardenState::at_room(index);
        let mut homes = vec![fresh.room.spawn];
        homes.extend(fresh.room.mushrooms.iter().map(|m| m.feet));
        for (i, &home) in homes.iter().enumerate() {
            let mut start = fresh.clone();
            start.worm.feet = home;
            for g in wander(&start, 700, 77 + i as u32, |_| false).1 {
                let deaths = g.deaths;
                // Back at a mushroom, at the exit or dead: the game goes on.
                let out = |g: &GardenState| {
                    let near = |h: &Vec2| h.distance(g.worm.feet) < 2.0 * TILE;
                    g.deaths > deaths || g.clear_timer > 0.0 || homes.iter().any(near)
                };
                // Out of the shaft of room eight only a dropped rear half helps, which has a
                // test of its own.
                let in_shaft = index == 7 && g.worm.feet.y > 17.0 * TILE;
                let free =
                    out(&g) || in_shaft || (1..5).any(|k| wander(&g, 400 * k * k, 991 * k, out).0);
                assert!(free, "room {}: {:?}, {:?}", index + 1, g.worm, g.tail);
            }
        }
    }
}

#[test]
fn test_lift_never_pushes_jakobs_head_into_the_ceiling() {
    let mut bot = Bot::in_room(20);
    bot.g.worm.whole = false;
    // Right below the ceiling, with the rear half rising from underneath.
    for gap in 0..14 {
        bot.g.worm.feet = Vec2::new(20.5 * TILE, 46.1);
        bot.g.worm.vel = Vec2::zero();
        bot.g.worm.on_ground = false;
        bot.g.tail = Some(Tail {
            feet: Vec2::new(20.4 * TILE, 57.0 + gap as f32 * 0.5),
            vel: Vec2::new(0.0, -67.0),
            on_ground: true,
            squash: 0.0,
            in_wind: true,
        });
        bot.wait(0.5);
        assert!(!bot.g.room.blocks(bot.g.worm.rect()), "{:?}", bot.g.worm);
        bot.walk_to(24.0);
    }
}

#[test]
fn test_bot_solves_room_twenty_four_while_the_beetle_chews() {
    let mut bot = Bot::in_room(23);
    bot.throw_onto(18.8, false);
    bot.wait_until("the beetle bites", Bot::is_chewing);
    bot.walk_to(31.5);
    bot.jump_to(38.0);
    bot.walk_to(48.0);
    assert!(bot.g.deaths == 0);
    bot.regrow();
    bot.take_the_lift(59.0);
    bot.jump_to(65.0);
    bot.enter_exit();
    bot.assert_cleared();
}

#[test]
fn test_bot_solves_room_twenty_five_with_a_long_breath() {
    let mut bot = Bot::in_room(24);
    bot.walk_to(8.0);
    bot.drop_tail();
    bot.walk_to(12.0);
    for flower in [17.0, 23.0, 28.0] {
        bot.fly_up(flower);
    }
    bot.fly_to(32.5);
    bot.walk_to(33.5);
    bot.jump_into_wind(40.0);
    bot.fly_to(46.0);
    bot.enter_exit();
    bot.assert_cleared();
}
