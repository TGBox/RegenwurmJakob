//! Search bot: every platformer stage must be passable from the start to the boss.
//!
//! It keeps the healthiest state per place, continues from there with random input and so finds
//! a way without knowing the level.

use std::collections::BTreeMap;

use super::constants::{FIXED_DT, PLAYER_HEIGHT};
use super::entities::{Enemy, EnemyKind};
use super::level::{PlatformKind, StageId};
use super::math::Vec2;
use super::population::CEILING_Y;
use super::save::Difficulty;
use super::{GameScreen, GameState, InputState};

const MAX_TRIES: u32 = 12_000;
const CELL: f32 = 60.0;

fn find_way(stage: StageId, difficulty: Difficulty) -> Option<u32> {
    let mut state = GameState::new();
    state.save_data.settings.difficulty = difficulty;
    state.start_stage(stage, false);
    find_way_from(state)
}

fn find_way_from(state: GameState) -> Option<u32> {
    let mut seed = 0xA5A5_1234_u32;
    let mut random = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed >> 4
    };
    let goal = if state.peter_puppy.is_some() {
        state.level.width - 200.0
    } else {
        state.boss.arena_min_x
    };
    let cell = |s: &GameState| {
        let pos = s.player.pos;
        ((pos.x / CELL) as i32, (pos.y / CELL) as i32)
    };
    let mut known = BTreeMap::from([(cell(&state), state)]);
    for attempt in 0..MAX_TRIES {
        // Mostly continue from the places furthest to the right.
        let range = if random() % 3 == 0 {
            known.len()
        } else {
            known.len().min(12)
        };
        let back = random() as usize % range;
        let mut state = known.values().nth_back(back)?.clone();
        let lives = state.player.lives;
        let mut input = InputState::default();
        for step in 0..240 {
            if step % 14 == 0 {
                let r = random();
                let right = r % 8 != 0;
                input = InputState {
                    right,
                    left: !right,
                    up: r & 0x30 == 0,
                    down: r & 0xC0 == 0,
                    jump_pressed: r & 0x100 == 0,
                    jump_held: r & 0x600 != 0,
                    shoot_held: r & 0x800 != 0,
                    whip_pressed: r & 0x3000 == 0,
                    whip_held: r & 0x4000 != 0,
                    ..Default::default()
                };
            } else {
                input.jump_pressed = false;
                input.whip_pressed = false;
            }
            // Like a player it follows the key hint above a toilet, if not every time.
            let at_bowl = state.level.pipes.iter().any(|pipe| {
                let dx = pipe.bowl().center().x - state.player.center().x;
                (20.0..60.0).contains(&dx.abs()) && (dx > 0.0) == input.right
            });
            if at_bowl && state.player.on_ground && attempt % 2 == 0 {
                input.jump_pressed = true;
                input.jump_held = true;
            }
            state.step_fixed(FIXED_DT, &input);
            state.drain_events();
            if state.player.lives < lives || state.screen != GameScreen::Playing {
                break;
            }
            if step % 20 == 0 && state.player.invuln_timer <= 0.0 {
                if state.player.pos.x >= goal {
                    return Some(attempt);
                }
                let better = known
                    .get(&cell(&state))
                    .is_none_or(|old| state.player.health > old.player.health);
                if better {
                    known.insert(cell(&state), state.clone());
                }
            }
        }
    }
    None
}

/// Searches from the ground near a pickup for a way to grab it.
fn can_grab(state: &GameState, index: usize) -> bool {
    let target = state.level.pickups[index].pos;
    let mut seed = 0x1234_5678_u32 + index as u32;
    let mut random = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed >> 4
    };
    let solid = |x: f32| {
        state.level.platforms.iter().find(|p| {
            p.kind == PlatformKind::Solid
                && p.rect.y > CEILING_Y
                && p.rect.x < x - 20.0
                && p.rect.right() > x + 50.0
                && !state
                    .level
                    .hazards
                    .iter()
                    .any(|h| h.rect.x < x + 50.0 && h.rect.right() > x - 20.0)
        })
    };
    let starts = (0..40).flat_map(|i| [-1.0, 1.0].map(|side| target.x + side * i as f32 * 40.0));
    let Some((x, ground)) = starts
        .filter_map(|x| solid(x).map(|p| (x, p.rect.y)))
        .next()
    else {
        return false;
    };
    let mut start = state.clone();
    start.level.enemies.clear();
    start.player.pos = Vec2::new(x, ground - 90.0);
    let cell = |s: &GameState| {
        let pos = s.player.pos;
        ((pos.x / CELL) as i32, (pos.y / CELL) as i32)
    };
    let mut known = BTreeMap::from([(cell(&start), start)]);
    for _ in 0..20_000 {
        let pick = random() as usize % known.len();
        let Some(mut state) = known.values().nth(pick).cloned() else {
            return false;
        };
        let mut input = InputState::default();
        for step in 0..150 {
            if step % 14 == 0 {
                let r = random();
                let right = (r % 4 != 0) == (state.player.pos.x < target.x);
                input = InputState {
                    right,
                    left: !right,
                    up: r & 0x30 == 0,
                    jump_pressed: r & 0x100 == 0,
                    jump_held: r & 0x600 != 0,
                    whip_pressed: r & 0x3000 == 0,
                    whip_held: r & 0x4000 != 0,
                    ..Default::default()
                };
            } else {
                input.jump_pressed = false;
                input.whip_pressed = false;
            }
            state.step_fixed(FIXED_DT, &input);
            state.drain_events();
            state.player.health = 100;
            if state.level.pickups[index].collected {
                return true;
            }
            if (state.player.pos.x - target.x).abs() > 1000.0 {
                break;
            }
            if step % 20 == 0 {
                known.entry(cell(&state)).or_insert_with(|| state.clone());
            }
        }
    }
    false
}

#[test]
fn test_every_pickup_can_be_reached() {
    for stage in [
        StageId::NewJunkCity,
        StageId::WhatTheHeck,
        StageId::DownTheTubes,
        StageId::LevelFive,
        StageId::ForPetesSake,
        StageId::Buttville,
        StageId::CompostCellar,
    ] {
        let mut state = GameState::new();
        state.start_stage(stage, false);
        state.boss_entrance = Some(0.0);
        let missed: Vec<_> = (0..state.level.pickups.len())
            .filter(|&i| {
                // Between the docks Jakob steers a submarine and gets everywhere.
                let x = state.level.pickups[i].pos.x;
                let docks = &state.level.submarine_docks;
                let left = docks.iter().any(|d| d.rect.x < x);
                let right = docks.iter().any(|d| d.rect.x > x);
                !(left && right) && !can_grab(&state, i)
            })
            .map(|i| state.level.pickups[i].pos)
            .collect();
        assert!(missed.is_empty(), "{stage:?}: {missed:?}");
    }
}

#[test]
fn test_every_stage_can_be_passed_on_every_difficulty() {
    for stage in [
        StageId::NewJunkCity,
        StageId::WhatTheHeck,
        StageId::DownTheTubes,
        StageId::LevelFive,
        StageId::ForPetesSake,
        StageId::Buttville,
        StageId::CompostCellar,
    ] {
        for difficulty in [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard] {
            let tries = find_way(stage, difficulty);
            println!("{stage:?} {difficulty:?}: {tries:?}");
            assert!(tries.is_some(), "{stage:?} {difficulty:?}: no way found");
        }
    }
}

/// The dumpling walks by itself; the bot has to stay close and knock it over the craters.
fn escort_dumpling(difficulty: Difficulty, mut seed: u32) -> Option<f32> {
    let mut random = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed >> 4
    };
    let mut state = GameState::new();
    state.save_data.settings.difficulty = difficulty;
    state.start_stage(StageId::ForPetesSake, false);
    let mut known = BTreeMap::from([(0, state)]);
    for _ in 0..6_000 {
        let back = random() as usize % known.len().min(8);
        let mut state = known.values().nth_back(back)?.clone();
        let lives = state.player.lives;
        let mut input = InputState::default();
        for step in 0..240 {
            let dumpling = state.peter_puppy.as_ref()?.center();
            if step % 14 == 0 {
                let r = random();
                // Mostly just behind it, that is where a whip helps.
                let behind = state.player.center().x < dumpling.x - 40.0;
                let right = behind != (r % 5 == 0);
                input = InputState {
                    right: right && r & 0x30 != 0,
                    left: !right && r & 0x30 != 0,
                    up: r & 0xC0 == 0,
                    jump_pressed: r & 0x300 == 0,
                    jump_held: r & 0x400 != 0,
                    shoot_held: r & 0x800 != 0,
                    whip_pressed: r & 0x3000 == 0,
                    ..Default::default()
                };
            } else {
                input.jump_pressed = false;
                input.whip_pressed = false;
            }
            // It follows the key hint above the dumpling, with a human delay.
            input.whip_pressed |= step % 24 == 0 && state.dumpling_wants_kick();
            state.step_fixed(FIXED_DT, &input);
            state.drain_events();
            if state.homecoming.is_some() {
                return Some(state.elapsed_time);
            }
            if state.player.lives < lives || state.screen != GameScreen::Playing {
                break;
            }
            let dumpling = state.peter_puppy.as_ref()?;
            let close = (dumpling.pos.x - state.player.pos.x).abs() < 160.0;
            if step % 20 == 0 && close && dumpling.monster_timer <= 0.0 && dumpling.on_ground {
                let place = (dumpling.pos.x / CELL) as i32;
                let better = known
                    .get(&place)
                    .is_none_or(|old| state.player.health > old.player.health);
                if better {
                    known.insert(place, state.clone());
                }
            }
        }
    }
    None
}

#[test]
fn test_dumpling_can_be_brought_home_on_every_difficulty() {
    for difficulty in [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard] {
        // One search in twelve gets stuck by bad luck alone.
        let secs = [0x5EED, 7919, 15838]
            .into_iter()
            .find_map(|seed| escort_dumpling(difficulty, seed));
        println!("{difficulty:?}: {secs:?}");
        assert!(secs.is_some(), "{difficulty:?}");
    }
}

#[test]
fn test_one_kick_carries_the_dumpling_over_every_crater() {
    let mut state = GameState::new();
    state.start_stage(StageId::ForPetesSake, false);
    state.level.enemies.clear();
    let craters: Vec<_> = state.level.hazards.iter().map(|h| h.rect).collect();
    assert_eq!(craters.len(), 3);
    for crater in craters {
        // As soon as the key hint shows up, and at the last moment.
        for wait in [0.0, 0.7] {
            let mut state = state.clone();
            let ground = crater.y - 42.0;
            if let Some(dumpling) = &mut state.peter_puppy {
                dumpling.pos = Vec2::new(crater.x - 220.0, ground - dumpling.size.y);
            }
            let mut shown = 0.0;
            for _ in 0..8 * 120 {
                let Some(dumpling) = &state.peter_puppy else {
                    panic!("no dumpling");
                };
                assert!(dumpling.monster_timer <= 0.0, "{crater:?} {wait}");
                if dumpling.on_ground && dumpling.pos.x > crater.right() - 32.0 {
                    break;
                }
                state.player.pos = Vec2::new(dumpling.pos.x - 40.0, dumpling.pos.y - 14.0);
                state.player.health = 100;
                shown += FIXED_DT * state.dumpling_wants_kick() as i32 as f32;
                let input = InputState {
                    whip_pressed: state.dumpling_wants_kick() && shown > wait,
                    ..Default::default()
                };
                state.step_fixed(FIXED_DT, &input);
                state.drain_events();
            }
            assert!(state
                .peter_puppy
                .is_some_and(|d| d.pos.x > crater.right() - 32.0));
        }
    }
}

#[test]
fn test_losing_a_life_in_a_vehicle_does_not_block_the_stage() {
    for (stage, x) in [
        (StageId::DownTheTubes, 5200.0),
        (StageId::LevelFive, 5400.0),
    ] {
        let mut state = GameState::new();
        state.start_stage(stage, false);
        state.player.lives = 3;
        let checkpoint = state
            .level
            .checkpoints
            .iter()
            .filter(|c| c.pos.x < x)
            .map(|c| c.pos)
            .next_back();
        let Some(checkpoint) = checkpoint else {
            panic!("{stage:?} has no checkpoint");
        };
        state.player.pos = checkpoint + Vec2::new(-60.0, -60.0);
        let right = InputState {
            right: true,
            ..Default::default()
        };
        let riding = |s: &GameState| s.player.in_submarine || s.player.on_hamster;
        for _ in 0..10 * 120 {
            state.step_fixed(FIXED_DT, &right);
            state.player.health = 100;
            if riding(&state) {
                break;
            }
        }
        assert!(riding(&state), "{stage:?}");
        state.player.health = 0;
        super::tests::sit_out_death(&mut state);
        assert!(!riding(&state) && state.player.lives == 2);
        // The search only builds on places where Jakob can be hurt; let the respite pass.
        state.player.invuln_timer = 0.0;
        assert!(find_way_from(state).is_some(), "{stage:?}: stuck");
    }
}

#[test]
fn test_dying_in_the_boss_arena_leads_back_to_the_fight() {
    for stage in [
        StageId::NewJunkCity,
        StageId::WhatTheHeck,
        StageId::DownTheTubes,
        StageId::LevelFive,
        StageId::Buttville,
        StageId::CompostCellar,
    ] {
        let mut state = GameState::new();
        state.start_stage(stage, false);
        state.level.enemies.clear();
        let last = state.level.checkpoints.iter().map(|c| c.pos).next_back();
        if let Some(checkpoint) = last {
            state.player.pos = checkpoint + Vec2::new(0.0, -44.0);
        }
        let right = InputState {
            right: true,
            ..Default::default()
        };
        let walk_in = |state: &mut GameState| {
            for step in 0..12 * 120 {
                let input = InputState {
                    jump_pressed: step % 90 == 0,
                    jump_held: step % 90 < 40,
                    ..right
                };
                state.step_fixed(FIXED_DT, &input);
                state.player.health = 100;
                if state.boss.active && state.player.pos.x > state.boss.arena_min_x + 60.0 {
                    return true;
                }
            }
            false
        };
        assert!(walk_in(&mut state), "{stage:?}: never got in");
        state.boss.hp -= 10;
        state.player.lives = 3;
        state.player.health = 0;
        super::tests::sit_out_death(&mut state);
        assert_eq!(state.boss.hp, state.boss.max_hp);
        assert!(walk_in(&mut state), "{stage:?}: locked out");
        assert!(state.boss.active);
    }
}

#[test]
fn test_submarine_cannot_sail_past_its_exit() {
    let mut state = GameState::new();
    state.start_stage(StageId::DownTheTubes, false);
    state.level.enemies.clear();
    let exit = state.level.submarine_docks[1].rect;
    state.player.in_submarine = true;
    state.player.pos = Vec2::new(exit.x - 200.0, exit.y - 260.0);
    let up_and_away = InputState {
        right: true,
        up: true,
        ..Default::default()
    };
    for step in 0..20 * 120 {
        let input = InputState {
            jump_pressed: step % 90 == 0,
            jump_held: step % 90 < 40,
            ..up_and_away
        };
        state.step_fixed(FIXED_DT, &input);
        state.player.health = 100;
        state.player.sub_oxygen = 100.0;
        state.player.sub_hull = 100.0;
    }
    assert!(!state.player.in_submarine);
    assert!(state.boss.active && state.player.pos.x < state.level.width);
}

/// Swings as wildly as possible on every hook.
#[test]
fn test_swinging_jakob_never_sinks_into_the_ground() {
    for stage in StageId::ALL {
        let mut fresh = GameState::new();
        fresh.start_stage(stage, false);
        fresh.level.enemies.clear();
        for hook in fresh.level.whip_hooks.clone() {
            for (side, down) in [(-1.0, false), (-1.0, true), (1.0, false), (1.0, true)] {
                let mut state = fresh.clone();
                state.player.pos = hook.pos + Vec2::new(side * 120.0 - 12.0, 40.0);
                state.player.on_ground = false;
                let mut inside = 0;
                for step in 0..600 {
                    let right = state
                        .player
                        .swing
                        .map_or(side < 0.0, |s| s.angular_vel > 0.0);
                    let input = InputState {
                        whip_pressed: step == 0,
                        right,
                        left: !right,
                        down,
                        ..Default::default()
                    };
                    state.step_fixed(FIXED_DT, &input);
                    if state.player.swing.is_none() {
                        break;
                    }
                    let body = state.player.hitbox();
                    let sunk = state
                        .level
                        .platforms
                        .iter()
                        .any(|p| p.kind == PlatformKind::Solid && body.intersects(p.rect));
                    inside = if sunk { inside + 1 } else { 0 };
                    assert!(inside < 9, "{stage:?}: {:?} at {:?}", hook.pos, body);
                }
            }
        }
    }
}

/// Leaves the first hook after `wait` steps, by a jump or with the head button, holds the head button and hopes for the second.
fn catches_next_hook(fresh: &GameState, from: Vec2, wait: u32, jump: bool) -> bool {
    let mut state = fresh.clone();
    state.player.pos = from + Vec2::new(-100.0, 40.0);
    state.player.vel = Vec2::new(200.0, 0.0);
    state.player.on_ground = false;
    for step in 0..wait + 150 {
        let input = InputState {
            right: true,
            whip_pressed: step == 0 || (step == wait && !jump),
            whip_held: step > wait,
            jump_pressed: step == wait && jump,
            jump_held: step >= wait && jump,
            ..Default::default()
        };
        state.step_fixed(FIXED_DT, &input);
        let hook = state.player.swing.map(|s| s.hook_index);
        if let (true, Some(hook)) = (step > wait, hook) {
            return state.level.whip_hooks[hook].pos.x > from.x;
        }
    }
    false
}

#[test]
fn test_jakob_can_swing_from_hook_to_hook() {
    for stage in StageId::ALL {
        let mut fresh = GameState::new();
        fresh.start_stage(stage, false);
        fresh.level.enemies.clear();
        fresh.level.hazards.clear();
        let mut hooks: Vec<_> = fresh.level.whip_hooks.iter().map(|h| h.pos).collect();
        hooks.sort_by(|a, b| a.x.total_cmp(&b.x));
        for pair in hooks.windows(2).filter(|p| p[1].x - p[0].x < 420.0) {
            for jump in [true, false] {
                // A quarter of a second to let go is generous enough.
                let mut window = 0;
                let mut longest = 0;
                for wait in (20..200).step_by(6) {
                    let caught = catches_next_hook(&fresh, pair[0], wait, jump);
                    window = if caught { window + 6 } else { 0 };
                    longest = longest.max(window);
                }
                // The widest gaps need the higher jump.
                let wide = pair[1].x - pair[0].x > 310.0;
                assert!(
                    longest >= 30 || (wide && !jump),
                    "{stage:?} {:?}, jump {jump}: {longest} steps",
                    pair[0]
                );
            }
        }
    }
}

/// Plays the duel by simply going for Sepp with the head; every start is a little different.
fn wins_duel(round: u8, start: u32, fights: bool, difficulty: Difficulty) -> bool {
    let mut duel = super::snot_a_problem::SnotAProblemState::new();
    duel.pace = difficulty.enemy_pace();
    duel.reset_round(round);
    let mut events = Vec::new();
    for step in 0..120 * 120 {
        let reach = duel.mucus_x - duel.jim_x;
        let think = step > start && step % 24 == 0;
        let input = InputState {
            right: fights && step > start && reach > 0.0,
            left: fights && step > start && reach < 0.0,
            whip_pressed: fights && think && reach.abs() < 96.0,
            jump_pressed: fights && think && duel.jim_y > duel.monster_y - 90.0,
            ..Default::default()
        };
        duel.step(FIXED_DT, &input, &mut events);
        if let Some(meal) = &duel.meal {
            return !meal.is_jakob;
        }
    }
    false
}

#[test]
fn test_duel_is_won_by_fighting_and_gets_harder() {
    let wins = |round| {
        (0..60)
            .filter(|i| wins_duel(round, i * 2, true, Difficulty::Normal))
            .count()
    };
    let won = [1, 2, 3].map(wins);
    assert!(won[0] > 50 && won[2] > 25 && won[2] <= won[0], "{won:?}");
    for round in 1..=3 {
        assert!(
            !wins_duel(round, 0, false, Difficulty::Normal),
            "round {round} wins itself"
        );
    }
}

/// Lead of Jakob over the toaster at the finish. A careful driver collects turbos and dodges.
fn race_lead(start_x: f32, careful: bool, difficulty: Difficulty) -> f32 {
    use super::andy_asteroids::{AndyAsteroidsState, TunnelObstacleKind};
    let mut race = AndyAsteroidsState::new();
    race.pace = difficulty.enemy_pace();
    race.jim_x = start_x;
    let mut events = Vec::new();
    let mut input = InputState::default();
    for step in 0.. {
        input.jump_pressed = false;
        if careful && step % 30 == 0 {
            let is = |rock: bool| {
                move |o: &&super::andy_asteroids::TunnelObject| {
                    (o.kind == TunnelObstacleKind::Asteroid) == rock
                }
            };
            let treat = race.objects.iter().filter(is(false)).find(|o| o.z > 0.1);
            let mut way = treat.map_or((0.0, 0.0), |o| {
                (o.lane_x - race.jim_x, o.lane_y - race.jim_y)
            });
            for rock in race.objects.iter().filter(is(true)).filter(|o| o.z < 0.45) {
                let (dx, dy) = (race.jim_x - rock.lane_x, race.jim_y - rock.lane_y);
                if dx.hypot(dy) < 0.4 {
                    way = (dx, dy);
                }
            }
            input = InputState {
                right: way.0 > 0.06,
                left: way.0 < -0.06,
                down: way.1 > 0.06,
                up: way.1 < -0.06,
                jump_pressed: race.boost_charges > 0,
                shoot_held: true,
                ..Default::default()
            };
        }
        race.step(FIXED_DT, &input, &mut events);
        if race.finish_age.is_some() {
            break;
        }
    }
    race.jim_distance - race.psycrow_distance
}

#[test]
fn test_race_is_won_by_collecting_turbos_and_stays_close() {
    let leads: Vec<_> = (0..20)
        .map(|i| race_lead(i as f32 * 0.02 - 0.2, true, Difficulty::Normal))
        .collect();
    assert!(
        leads.iter().filter(|lead| **lead > 0.0).count() >= 18,
        "{leads:?}"
    );
    let average = leads.iter().sum::<f32>() / leads.len() as f32;
    assert!(average < 650.0, "no race any more: {average}");
    assert!(
        race_lead(0.0, false, Difficulty::Normal) < -300.0,
        "wins itself"
    );
}

/// Runs to the right through every enemy of a stage without attacking: (enemies, passed, hits).
fn run_past_enemies(stage: StageId) -> (u32, u32, u32) {
    let mut start = GameState::new();
    start.save_data.settings.difficulty = Difficulty::Normal;
    start.start_stage(stage, false);
    let (mut met, mut passed, mut hits) = (0, 0, 0);
    let run = InputState {
        right: true,
        ..Default::default()
    };
    for (i, enemy) in start.level.enemies.iter().enumerate() {
        let from = enemy.home_pos.x - 230.0;
        let ground = start
            .level
            .platforms
            .iter()
            .map(|p| p.rect)
            .filter(|r| r.y >= enemy.home_pos.y && r.x <= from)
            .filter(|r| r.right() >= enemy.home_pos.x + 200.0)
            .map(|r| r.y)
            .reduce(f32::min);
        let Some(ground) = ground else {
            continue;
        };
        let mut state = start.clone();
        state.player.pos = Vec2::new(from, ground - PLAYER_HEIGHT);
        state.level.compactors.clear();
        met += 1;
        for _ in 0..360 {
            let health = state.player.health;
            state.step_fixed(FIXED_DT, &run);
            hits += (state.player.health < health) as u32;
            if state.player.health <= 0 {
                break;
            }
            let enemy_x = state.level.enemies[i].pos.x.max(enemy.home_pos.x);
            if state.player.pos.x > enemy_x + 120.0 {
                passed += 1;
                break;
            }
        }
    }
    (met, passed, hits)
}

#[test]
fn test_running_through_enemies_does_not_pay() {
    let (mut met, mut passed, mut hits) = (0, 0, 0);
    for stage in [
        StageId::NewJunkCity,
        StageId::WhatTheHeck,
        StageId::DownTheTubes,
        StageId::LevelFive,
        StageId::Buttville,
        StageId::CompostCellar,
    ] {
        let run = run_past_enemies(stage);
        println!("{stage:?}: {run:?}");
        met += run.0;
        passed += run.1;
        hits += run.2;
    }
    assert!(met >= 60, "{met}");
    assert!(passed * 3 < met, "{passed} of {met}");
    assert!(hits * 2 > met * 3, "{hits} hits, {met} enemies");
}

/// Jakob next to a dog that stands still, on level ground.
fn beside_a_dog() -> GameState {
    let mut state = GameState::new();
    state.save_data.settings.difficulty = Difficulty::Normal;
    state.start_stage(StageId::NewJunkCity, false);
    state.level.moving_platforms.clear();
    let ground = state.player.pos.y + PLAYER_HEIGHT;
    let at = Vec2::new(state.player.pos.x + 60.0, ground - 30.0);
    state.level.enemies = vec![Enemy::new(1, EnemyKind::GuardDog, at, at.x, at.x)];
    state
}

#[test]
fn test_untouchable_jakob_cannot_walk_through_an_enemy_but_over_it() {
    let mut state = beside_a_dog();
    let dog_x = state.level.enemies[0].pos.x;
    state.player.invuln_timer = 99.0;
    let mut run = InputState {
        right: true,
        ..Default::default()
    };
    for _ in 0..120 {
        state.step_fixed(FIXED_DT, &run);
    }
    assert!(state.player.pos.x < dog_x, "{}", state.player.pos.x);
    run.jump_pressed = true;
    run.jump_held = true;
    state.step_fixed(FIXED_DT, &run);
    run.jump_pressed = false;
    for _ in 0..90 {
        state.step_fixed(FIXED_DT, &run);
    }
    assert!(state.player.pos.x > dog_x + 40.0);
    assert_eq!(state.player.health, 100);
}

#[test]
fn test_dog_pounces_at_a_jumping_jakob_except_on_easy() {
    for (difficulty, pounces) in [(Difficulty::Easy, false), (Difficulty::Normal, true)] {
        let mut state = beside_a_dog();
        state.save_data.settings.difficulty = difficulty;
        state.level.enemies[0].attack_cooldown = 0.0;
        let ground = state.level.enemies[0].pos.y;
        let mut jump = InputState {
            jump_pressed: true,
            jump_held: true,
            ..Default::default()
        };
        let mut highest = 0.0_f32;
        for _ in 0..80 {
            state.step_fixed(FIXED_DT, &jump);
            jump.jump_pressed = false;
            highest = highest.max(ground - state.level.enemies[0].pos.y);
        }
        assert_eq!(highest > 50.0, pounces, "{difficulty:?}: {highest}");
    }
}

#[test]
fn test_duel_and_race_get_harder_with_the_difficulty_but_stay_winnable() {
    let duel = |difficulty| {
        (0..60)
            .filter(|i| wins_duel(3, i * 2, true, difficulty))
            .count()
    };
    let race = |difficulty| {
        (0..20)
            .map(|i| race_lead(i as f32 * 0.02 - 0.2, true, difficulty))
            .sum::<f32>()
            / 20.0
    };
    let duels = [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard].map(duel);
    let races = [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard].map(race);
    assert!(duels[2] < duels[0] && duels[2] > 30, "{duels:?}");
    assert!(races[2] < races[0] && races[2] > 0.0, "{races:?}");
}

#[test]
fn test_bonus_stages_take_over_the_difficulty() {
    let mut state = GameState::new();
    state.save_data.settings.difficulty = Difficulty::Hard;
    state.start_stage(StageId::AndyAsteroids, false);
    state.start_stage(StageId::SnotAProblem, false);
    let pace = Difficulty::Hard.enemy_pace();
    assert_eq!((state.andy_race.pace, state.snot_duel.pace), (pace, pace));
}
