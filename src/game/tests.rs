use super::boss::{BossPhase, BossStepSignal};
use super::constants::{
    FIXED_DT, HELI_MAX_FALL_SPEED, JUMP_VELOCITY, PLAYER_HEIGHT, TIRE_BOUNCE_VEL,
    TIRE_SUPER_BOUNCE_VEL,
};
use super::entities::{CatapultState, CompactorState, EnemyKind, Pickup, PickupKind};
use super::math::{Rect, Vec2};
use super::player::{AimDir, Facing, Player};
use super::{GameEvent, GameScreen, GameState, InputState};

fn step_seconds(state: &mut GameState, seconds: f32, input: &InputState) {
    let steps = (seconds / FIXED_DT).round() as usize;
    for _ in 0..steps {
        state.step_fixed(FIXED_DT, input);
    }
}

#[test]
fn test_platformer_jump_coyote_buffer_and_variable_height() {
    let mut state = GameState::new();
    state.start_new_game();
    // Settle onto ground.
    step_seconds(&mut state, 0.25, &InputState::default());
    assert!(state.player.on_ground);

    // Jump press initiates upward velocity.
    let mut jump_in = InputState {
        jump_pressed: true,
        jump_held: true,
        ..Default::default()
    };
    state.step_fixed(FIXED_DT, &jump_in);
    assert!(state.player.vel.y < -600.0);
    assert!(!state.player.on_ground);

    // Releasing jump early cuts upward velocity.
    jump_in.jump_pressed = false;
    jump_in.jump_held = false;
    jump_in.jump_released = true;
    let vel_before_cut = state.player.vel.y;
    state.step_fixed(FIXED_DT, &jump_in);
    assert!(state.player.vel.y > vel_before_cut * 0.6);

    // Coyote time: simulate just stepping off ledge with coyote_timer > 0.
    state.player.on_ground = false;
    state.player.vel.y = 0.0;
    state.player.coyote_timer = 0.08;
    state.step_fixed(
        FIXED_DT,
        &InputState {
            jump_pressed: true,
            jump_held: true,
            ..Default::default()
        },
    );
    assert!(state.player.vel.y <= JUMP_VELOCITY + 50.0);

    // Jump buffer: press jump slightly above ground, then land.
    state.player.on_ground = false;
    state.player.coyote_timer = 0.0;
    state.player.pos = Vec2::new(120.0, 860.0 - PLAYER_HEIGHT - 3.0);
    state.player.vel = Vec2::new(0.0, 260.0);
    state.step_fixed(
        FIXED_DT,
        &InputState {
            jump_pressed: true,
            ..Default::default()
        },
    );
    step_seconds(&mut state, 0.08, &InputState::default());
    assert!(state.player.vel.y < 0.0);
}

#[test]
fn test_one_way_platform_landing_and_drop_through() {
    let mut state = GameState::new();
    state.start_new_game();
    // Place player right above the Zone 1 one-way girder at x=540..700, y=712 (860 - 148).
    let plat_y = 860.0 - 148.0;
    state.player.pos = Vec2::new(580.0, plat_y - PLAYER_HEIGHT - 6.0);
    state.player.vel = Vec2::new(0.0, 180.0);

    step_seconds(&mut state, 0.2, &InputState::default());
    assert!(state.player.on_ground);
    assert!((state.player.hitbox().bottom() - plat_y).abs() < 1.0);

    // Press Down + Jump to drop through one-way platform.
    state.step_fixed(
        FIXED_DT,
        &InputState {
            down: true,
            jump_pressed: true,
            jump_held: true,
            ..Default::default()
        },
    );
    step_seconds(
        &mut state,
        0.25,
        &InputState {
            down: true,
            ..Default::default()
        },
    );
    assert!(state.player.pos.y > plat_y);
}

#[test]
fn test_helicopter_head_glide_caps_fall_speed() {
    let mut state = GameState::new();
    state.start_new_game();
    state.player.pos = Vec2::new(120.0, 300.0);
    state.player.on_ground = false;
    state.player.vel.y = 220.0;

    step_seconds(
        &mut state,
        0.35,
        &InputState {
            jump_held: true,
            ..Default::default()
        },
    );
    assert!(state.player.helicopter_active);
    assert!(state.player.vel.y <= HELI_MAX_FALL_SPEED + 1.0);
}

#[test]
fn test_eight_way_aim_and_plasma_regen() {
    assert_eq!(
        Player::resolve_aim_dir(0, -1, true, Facing::Right),
        AimDir::Up
    );
    assert_eq!(
        Player::resolve_aim_dir(1, -1, true, Facing::Right),
        AimDir::UpRight
    );
    assert_eq!(
        Player::resolve_aim_dir(-1, -1, false, Facing::Left),
        AimDir::UpLeft
    );
    assert_eq!(
        Player::resolve_aim_dir(0, 1, false, Facing::Right),
        AimDir::Down
    );
    assert_eq!(
        Player::resolve_aim_dir(0, 1, true, Facing::Left),
        AimDir::Left
    );

    let mut state = GameState::new();
    state.start_new_game();
    state.player.plasma_ammo = 10.0;
    state.step_fixed(
        FIXED_DT,
        &InputState {
            up: true,
            right: true,
            shoot_pressed: true,
            ..Default::default()
        },
    );
    assert_eq!(state.projectiles.len(), 1);
    assert!(state.projectiles[0].vel.x > 0.0 && state.projectiles[0].vel.y < 0.0);
    assert!(state.player.plasma_ammo < 10.0);

    // Let plasma regenerate over 1 second.
    let ammo_after_shot = state.player.plasma_ammo;
    step_seconds(&mut state, 1.0, &InputState::default());
    assert!(state.player.plasma_ammo > ammo_after_shot + 10.0);
}

#[test]
fn test_mega_plasma_fires_and_consumes_ammo() {
    let mut state = GameState::new();
    state.start_new_game();
    let initial_mega = state.player.mega_ammo;
    state.step_fixed(
        FIXED_DT,
        &InputState {
            mega_pressed: true,
            ..Default::default()
        },
    );
    assert_eq!(state.player.mega_ammo, initial_mega - 1);
    assert_eq!(state.projectiles.len(), 1);
    assert_eq!(state.projectiles[0].damage, 5);
}

#[test]
fn test_whip_attack_damages_enemy() {
    let mut state = GameState::new();
    state.start_new_game();
    step_seconds(&mut state, 0.2, &InputState::default());
    let enemy_start_hp = state.level.enemies[0].hp;
    state.level.enemies[0].pos = Vec2::new(state.player.pos.x + 54.0, state.player.pos.y + 4.0);
    state.level.enemies[0].vel = Vec2::zero();

    state.step_fixed(
        FIXED_DT,
        &InputState {
            whip_pressed: true,
            ..Default::default()
        },
    );
    step_seconds(&mut state, 0.12, &InputState::default());
    assert!(
        !state.level.enemies[0].alive || state.level.enemies[0].hp < enemy_start_hp,
        "Whip should damage or defeat adjacent enemy"
    );
}

#[test]
fn test_whip_swing_latch_pendulum_and_release_jump() {
    let mut state = GameState::new();
    state.start_new_game();
    // Place Jim just below/left of the first WhipHook at (2290, 860 - 175 = 685).
    let hook = state.level.whip_hooks[0].pos;
    state.player.pos = Vec2::new(hook.x - 45.0, hook.y + 52.0);
    state.player.on_ground = false;

    state.step_fixed(
        FIXED_DT,
        &InputState {
            whip_pressed: true,
            ..Default::default()
        },
    );
    assert!(state.player.swing.is_some());
    assert!(state.drain_events().contains(&GameEvent::WhipLatch));

    step_seconds(
        &mut state,
        0.25,
        &InputState {
            right: true,
            ..Default::default()
        },
    );
    assert!(state.player.swing.is_some());

    // Jump releases swing with upward boost.
    state.step_fixed(
        FIXED_DT,
        &InputState {
            jump_pressed: true,
            ..Default::default()
        },
    );
    assert!(state.player.swing.is_none());
    assert!(state.player.vel.y < -150.0);
}

#[test]
fn test_tire_stack_bounce_and_super_bounce() {
    let mut state = GameState::new();
    state.start_new_game();
    let tire = state.level.tire_stacks[0].rect;
    state.player.pos = Vec2::new(tire.x + 10.0, tire.y - PLAYER_HEIGHT - 2.0);
    state.player.vel = Vec2::new(0.0, 200.0);
    state.player.on_ground = false;

    step_seconds(&mut state, 0.05, &InputState::default());
    assert!(state.player.vel.y <= TIRE_BOUNCE_VEL + 120.0);
    assert!(state.level.tire_stacks[0].compression > 0.0);

    // Super bounce when jump is buffered.
    state.player.pos = Vec2::new(tire.x + 10.0, tire.y - PLAYER_HEIGHT - 2.0);
    state.player.vel = Vec2::new(0.0, 200.0);
    state.player.jump_buffer_timer = 0.1;
    step_seconds(&mut state, 0.04, &InputState::default());
    assert!(state.player.vel.y <= TIRE_SUPER_BOUNCE_VEL + 140.0);
}

#[test]
fn test_cow_catapult_sequence_launches_cow() {
    let mut state = GameState::new();
    state.start_new_game();
    let pulley = state.level.cow_catapult.pulley_rect;
    state.player.pos = Vec2::new(pulley.x - 60.0, pulley.y);
    state.player.facing = Facing::Right;

    state.step_fixed(
        FIXED_DT,
        &InputState {
            shoot_pressed: true,
            ..Default::default()
        },
    );
    step_seconds(&mut state, 1.0, &InputState::default());
    assert!(state.cow_launched);
    assert!(matches!(
        state.level.cow_catapult.state,
        CatapultState::CowLaunching | CatapultState::CowInOrbit
    ));
    assert!(state.drain_events().contains(&GameEvent::CowLaunched));
}

#[test]
fn test_checkpoint_activation_and_respawn() {
    let mut state = GameState::new();
    state.start_new_game();
    let cp = state.level.checkpoints[0].pos;
    state.player.pos = cp;

    step_seconds(&mut state, 0.05, &InputState::default());
    assert!(state.level.checkpoints[0].activated);
    assert!((state.current_checkpoint.x - cp.x).abs() < 1.0);

    // Kill player -> respawns at checkpoint with 2 lives left.
    state.player.health = 0;
    state.step_fixed(FIXED_DT, &InputState::default());
    assert_eq!(state.player.lives, 2);
    assert_eq!(state.screen, GameScreen::Playing);
    assert!((state.player.pos.x - cp.x).abs() < 1.0);
}

#[test]
fn test_compactor_cycles_and_crushes_player() {
    let mut state = GameState::new();
    state.start_new_game();
    let mut saw_slam = false;
    for _ in 0..350 {
        if state.level.compactors[0].update(FIXED_DT) {
            saw_slam = true;
        }
    }
    assert!(saw_slam);
    state.level.compactors[0].state = CompactorState::Hold;
    let head = state.level.compactors[0].current_head_rect();
    state.player.pos = Vec2::new(head.x + 10.0, head.y + 4.0);
    state.player.invuln_timer = 0.0;
    state.step_fixed(FIXED_DT, &InputState::default());
    assert!(state.player.health < 100);
}

#[test]
fn test_moving_platform_carries_standing_player() {
    let mut state = GameState::new();
    state.start_new_game();
    let mp = &state.level.moving_platforms[0];
    let start_x = mp.pos.x + 20.0;
    state.player.pos = Vec2::new(start_x, mp.pos.y - PLAYER_HEIGHT);
    state.player.on_ground = true;
    state.player.vel = Vec2::zero();

    step_seconds(&mut state, 0.5, &InputState::default());
    assert!(state.player.pos.x > start_x + 30.0);
}

#[test]
fn test_pickups_apply_all_effects() {
    let mut state = GameState::new();
    state.start_new_game();
    state.player.health = 50;
    state.player.plasma_ammo = 20.0;
    let base_mega = state.player.mega_ammo;
    let base_lives = state.player.lives;

    let p = state.player.center();
    state.level.pickups = vec![
        Pickup::new(p, PickupKind::Atom, 0.0),
        Pickup::new(p, PickupKind::PlasmaCell, 0.0),
        Pickup::new(p, PickupKind::MegaPlasmaPack, 0.0),
        Pickup::new(p, PickupKind::ExtraLife, 0.0),
        Pickup::new(p, PickupKind::SuperAtom, 0.0),
    ];
    state.step_fixed(FIXED_DT, &InputState::default());

    assert!(state.player.health > 100);
    assert!(state.player.plasma_ammo >= 70.0);
    assert_eq!(state.player.mega_ammo, base_mega + 5);
    assert_eq!(state.player.lives, base_lives + 1);
}

#[test]
fn test_chuck_boss_phases_defeat_and_cow_finale_level_clear() {
    let mut state = GameState::new();
    state.start_new_game();
    // Move player past boss_trigger_x.
    state.player.pos = Vec2::new(
        state.level.boss_trigger_x + 30.0,
        state.boss.floor_y - PLAYER_HEIGHT,
    );
    state.step_fixed(FIXED_DT, &InputState::default());

    assert!(state.boss_arena_locked);
    assert!(state.boss.active);
    assert_eq!(state.boss.phase, BossPhase::Phase1);

    // Damage through Phase 2 & Phase 3.
    assert!(!state.boss.take_damage(45));
    assert_eq!(state.boss.phase, BossPhase::Phase2);
    assert!(!state.boss.take_damage(30));
    assert_eq!(state.boss.phase, BossPhase::Phase3);

    // Final blow defeats Chuck -> triggers explosions -> CowOrbitFinale -> LevelClear.
    let mut projs = Vec::new();
    assert!(state.boss.take_damage(30));
    assert_eq!(state.boss.phase, BossPhase::Defeated);

    let mut saw_finale = false;
    for _ in 0..240 {
        if state
            .boss
            .update(FIXED_DT, state.player.center(), &mut projs)
            == BossStepSignal::FinaleReady
        {
            saw_finale = true;
            break;
        }
    }
    assert!(saw_finale);

    step_seconds(&mut state, 4.0, &InputState::default());
    assert_eq!(state.screen, GameScreen::LevelClear);
}

#[test]
fn test_game_over_when_zero_lives_remain() {
    let mut state = GameState::new();
    state.start_new_game();
    state.player.lives = 1;
    state.player.health = 0;
    state.step_fixed(FIXED_DT, &InputState::default());
    assert_eq!(state.screen, GameScreen::GameOver);
}

#[test]
fn test_display_toggles_and_camera_clamping() {
    let mut state = GameState::new();
    assert!(state.display.toggle_fullscreen());
    assert!(state.display.toggle_retro_4_3());
    assert!(state.display.toggle_crt_scanlines());
    assert!(state.display.toggle_muted());

    state.camera.add_trauma(0.8);
    let world = Rect::new(0.0, 0.0, 9600.0, 1080.0);
    state
        .camera
        .update(Vec2::new(10.0, 10.0), Facing::Left, world, 0.05);
    assert!(state.camera.pos.x >= 0.0);
    assert!(state.camera.pos.y >= 0.0);
    assert!(state.camera.trauma < 0.8);
}

#[test]
fn test_level_layout_sanity_and_enemy_presence() {
    let lvl = super::level::LevelData::build_new_junk_city();
    assert_eq!(lvl.checkpoints.len(), 2);
    assert!(lvl.tire_stacks.len() >= 3);
    assert!(lvl.whip_hooks.len() >= 6);
    assert!(lvl.compactors.len() >= 3);
    assert!(lvl.moving_platforms.len() >= 2);
    assert!(lvl.enemies.iter().any(|e| e.kind == EnemyKind::PsychoCrow));
    assert!(lvl.enemies.iter().any(|e| e.kind == EnemyKind::GuardDog));
    assert!(lvl.enemies.iter().any(|e| e.kind == EnemyKind::RollingTire));
}

#[test]
fn test_whip_deflects_enemy_projectile_and_kills_crow_with_score() {
    let mut state = GameState::new();
    state.start_new_game();
    step_seconds(&mut state, 0.2, &InputState::default());

    state.projectiles.push(super::entities::Projectile {
        pos: Vec2::new(state.player.pos.x + 56.0, state.player.pos.y + 18.0),
        vel: Vec2::new(-180.0, 0.0),
        radius: 8.0,
        kind: super::entities::ProjectileKind::ChuckFish,
        damage: 15,
        from_player: false,
        lifetime: 2.0,
        gravity_scale: 0.0,
        alive: true,
    });

    state.step_fixed(
        FIXED_DT,
        &InputState {
            whip_pressed: true,
            ..Default::default()
        },
    );
    step_seconds(&mut state, 0.1, &InputState::default());
    assert!(state.projectiles[0].from_player);
    assert!(state.projectiles[0].vel.x > 0.0);

    // Defeat a PsychoCrow with Mega Plasma -> awards score & increments kill counter.
    let crow = state
        .level
        .enemies
        .iter_mut()
        .find(|e| e.kind == EnemyKind::PsychoCrow)
        .expect("crow exists");
    crow.pos = Vec2::new(state.player.pos.x + 80.0, state.player.pos.y + 8.0);
    crow.vel = Vec2::zero();

    state.step_fixed(
        FIXED_DT,
        &InputState {
            mega_pressed: true,
            ..Default::default()
        },
    );
    step_seconds(&mut state, 0.2, &InputState::default());
    assert!(state.enemies_defeated >= 1);
    assert!(state.score >= 150);
}

#[test]
fn test_menu_navigation_and_frame_dt_accumulator() {
    let mut state = GameState::new();
    assert_eq!(state.screen, GameScreen::Title);

    // Navigate to LevelSelect -> Title -> HighScores -> Title -> Controls -> Title.
    state.menu_cursor = 1; // JAKOBS GARTEN sits above the level select
    state.step(
        0.016,
        &InputState {
            down_pressed: true,
            ..Default::default()
        },
    );
    state.step(
        0.016,
        &InputState {
            confirm_pressed: true,
            ..Default::default()
        },
    );
    assert_eq!(state.screen, GameScreen::LevelSelect);
    state.step(
        0.016,
        &InputState {
            pause_pressed: true,
            ..Default::default()
        },
    );
    assert_eq!(state.screen, GameScreen::Title);

    state.menu_cursor = 3;
    state.step(
        0.016,
        &InputState {
            confirm_pressed: true,
            ..Default::default()
        },
    );
    assert_eq!(state.screen, GameScreen::HighScores);
    state.step(
        0.016,
        &InputState {
            pause_pressed: true,
            ..Default::default()
        },
    );
    assert_eq!(state.screen, GameScreen::Title);

    state.menu_cursor = 4;
    state.step(
        0.016,
        &InputState {
            confirm_pressed: true,
            ..Default::default()
        },
    );
    assert_eq!(state.screen, GameScreen::Controls);

    state.step(
        0.016,
        &InputState {
            pause_pressed: true,
            ..Default::default()
        },
    );
    assert_eq!(state.screen, GameScreen::Title);

    // Select Start New Game.
    state.menu_cursor = 0;
    state.step(
        0.016,
        &InputState {
            confirm_pressed: true,
            ..Default::default()
        },
    );
    assert_eq!(state.screen, GameScreen::Playing);

    // Verify high-framerate (0.002s) latched jump press isn't dropped across tiny frames.
    step_seconds(&mut state, 0.25, &InputState::default());
    state.step(
        0.002,
        &InputState {
            jump_pressed: true,
            jump_held: true,
            ..Default::default()
        },
    );
    state.step(
        0.010,
        &InputState {
            jump_held: true,
            ..Default::default()
        },
    );
    assert!(state.player.vel.y < -500.0);

    // Pause and resume.
    state.step(
        0.016,
        &InputState {
            pause_pressed: true,
            ..Default::default()
        },
    );
    assert_eq!(state.screen, GameScreen::Paused);
    state.step(
        0.016,
        &InputState {
            pause_pressed: true,
            ..Default::default()
        },
    );
    assert_eq!(state.screen, GameScreen::Playing);
}

#[test]
fn test_solid_wall_and_no_floor_tunneling() {
    let mut state = GameState::new();
    state.start_new_game();
    step_seconds(
        &mut state,
        1.0,
        &InputState {
            left: true,
            ..Default::default()
        },
    );
    assert!(state.player.pos.x >= 0.0);

    state.player.pos = Vec2::new(150.0, 100.0);
    state.player.vel = Vec2::new(0.0, 600.0);
    step_seconds(&mut state, 2.0, &InputState::default());
    assert!(state.player.on_ground);
    assert!((state.player.hitbox().bottom() - 860.0).abs() < 1.0);
}

#[test]
fn test_guard_dog_chases_player_on_same_elevation() {
    let mut state = GameState::new();
    state.start_new_game();
    let dog_idx = state
        .level
        .enemies
        .iter()
        .position(|e| e.kind == EnemyKind::GuardDog)
        .expect("guard dog should exist");
    let dog_pos = state.level.enemies[dog_idx].pos;
    state.player.pos = Vec2::new(dog_pos.x + 120.0, dog_pos.y - 10.0);
    step_seconds(&mut state, 0.25, &InputState::default());
    assert!(state.level.enemies[dog_idx].vel.x.abs() > 100.0);
}

#[test]
fn test_chuck_boss_attacks_spawn_projectiles() {
    let mut state = GameState::new();
    state.start_new_game();
    state.player.pos = Vec2::new(
        state.level.boss_trigger_x + 40.0,
        state.boss.floor_y - PLAYER_HEIGHT,
    );
    state.player.invuln_timer = 10.0;
    step_seconds(&mut state, 3.2, &InputState::default());
    assert!(state.boss.active);
    assert!(
        !state.projectiles.is_empty(),
        "Chuck should spawn projectiles after intro and patrol"
    );
}

#[test]
fn test_retro_4_3_updates_camera_view_width() {
    let mut state = GameState::new();
    state.start_new_game();
    state.display.toggle_retro_4_3();
    state.step_fixed(FIXED_DT, &InputState::default());
    assert_eq!(state.camera.view_size.x, super::constants::RETRO_4_3_WIDTH);
}

#[test]
fn test_whip_swing_rope_climb_up_and_down() {
    let mut state = GameState::new();
    state.start_new_game();
    let hook = state.level.whip_hooks[0].pos;
    state.player.pos = Vec2::new(hook.x - 10.0, hook.y + 68.0);
    state.player.on_ground = false;

    state.step_fixed(
        FIXED_DT,
        &InputState {
            whip_pressed: true,
            ..Default::default()
        },
    );
    let initial_len = state.player.swing.expect("latched").rope_len;
    step_seconds(
        &mut state,
        0.25,
        &InputState {
            up: true,
            ..Default::default()
        },
    );
    let shorter_len = state.player.swing.expect("still latched").rope_len;
    assert!(shorter_len < initial_len);

    step_seconds(
        &mut state,
        0.35,
        &InputState {
            down: true,
            ..Default::default()
        },
    );
    let longer_len = state.player.swing.expect("still latched").rope_len;
    assert!(longer_len > shorter_len);
}

#[test]
fn test_andy_asteroids_tunnel_boost_plasma_and_finish() {
    use super::andy_asteroids::{AndyAsteroidsState, TunnelObject, TunnelObstacleKind};
    let mut race = AndyAsteroidsState::new();
    let mut events = Vec::new();

    // Tunnel steering stays bounded within 0.85 radius.
    for _ in 0..120 {
        race.step(
            FIXED_DT,
            &InputState {
                right: true,
                down: true,
                ..Default::default()
            },
            &mut events,
        );
    }
    let rad = (race.jim_x * race.jim_x + race.jim_y * race.jim_y).sqrt();
    assert!(rad <= 0.86);

    // Boost turbo increases speed and emits RocketBoost event.
    let initial_charges = race.boost_charges;
    race.step(
        FIXED_DT,
        &InputState {
            jump_pressed: true,
            ..Default::default()
        },
        &mut events,
    );
    assert_eq!(race.boost_charges, initial_charges - 1);
    assert!(race.boost_timer > 0.0);
    assert!(events.contains(&GameEvent::RocketBoost));

    // Plasma shot shatters asteroid directly ahead.
    race.objects.clear();
    race.objects.push(TunnelObject {
        lane_x: race.jim_x,
        lane_y: race.jim_y,
        z: 0.25,
        radius: 0.2,
        kind: TunnelObstacleKind::Asteroid,
        alive: true,
    });
    race.shoot_cooldown = 0.0;
    race.step(
        FIXED_DT,
        &InputState {
            shoot_pressed: true,
            ..Default::default()
        },
        &mut events,
    );
    for _ in 0..30 {
        race.step(FIXED_DT, &InputState::default(), &mut events);
    }
    assert!(race.score_gained >= 75);

    // Reaching finish distance awards victory bonus when ahead of Psy-Crow.
    race.jim_distance = race.finish_distance - 1.0;
    race.psycrow_distance = 1000.0;
    race.step(FIXED_DT, &InputState::default(), &mut events);
    assert!(race.finished);
    assert!(race.player_won);
    assert!(events.contains(&GameEvent::RaceFinished));
}

#[test]
fn test_what_the_heck_level_snowman_fireballs_and_evil_the_cat() {
    use super::boss::{BossKind, BossPhase};
    use super::entities::ProjectileKind;
    use super::level::{HazardKind, StageId, StageTheme};

    let mut state = GameState::new();
    state.start_stage(StageId::WhatTheHeck, false);
    assert_eq!(state.level.theme, StageTheme::Hell);
    assert_eq!(state.boss.kind, BossKind::EvilTheCat);
    assert!(state
        .level
        .hazards
        .iter()
        .any(|h| h.kind == HazardKind::Lava));
    assert!(state
        .level
        .enemies
        .iter()
        .any(|e| e.kind == EnemyKind::Snowman));
    assert!(state
        .level
        .enemies
        .iter()
        .any(|e| e.kind == EnemyKind::DemonImp));

    // Snowman throws Fireball projectile when Jim approaches on open ground.
    let sm_pos = state
        .level
        .enemies
        .iter()
        .find(|e| e.kind == EnemyKind::Snowman)
        .expect("snowman exists")
        .pos;
    state.player.pos = Vec2::new(sm_pos.x + 130.0, sm_pos.y);
    state.player.invuln_timer = 10.0;
    step_seconds(&mut state, 1.2, &InputState::default());
    assert!(
        state
            .projectiles
            .iter()
            .any(|p| p.kind == ProjectileKind::Fireball),
        "Snowman should throw Fireballs at Jim"
    );

    // Evil the Cat boss phases and defeat transition.
    state.projectiles.clear();
    state.player.pos = Vec2::new(
        state.level.boss_trigger_x + 40.0,
        state.boss.floor_y - PLAYER_HEIGHT,
    );
    state.step_fixed(FIXED_DT, &InputState::default());
    assert!(state.boss.active);
    assert!(!state.boss.take_damage(55));
    assert_eq!(state.boss.phase, BossPhase::Phase2);
    assert!(!state.boss.take_damage(35));
    assert_eq!(state.boss.phase, BossPhase::Phase3);
    assert!(state.boss.take_damage(35));
    assert_eq!(state.boss.phase, BossPhase::Defeated);
}

#[test]
fn test_campaign_progression_through_all_three_stages_and_save_record() {
    use super::level::StageId;

    let mut state = GameState::new();
    state.start_new_game();
    assert_eq!(state.current_stage, StageId::NewJunkCity);
    assert!(state.campaign_mode);

    // Simulate clearing New Junk City -> advance into Andy Asteroids!
    state.score = 4500;
    state.screen = GameScreen::LevelClear;
    state.menu_cursor = 0;
    state.step(
        0.016,
        &InputState {
            confirm_pressed: true,
            ..Default::default()
        },
    );
    assert_eq!(state.screen, GameScreen::AndyAsteroids);
    assert_eq!(state.current_stage, StageId::AndyAsteroids);
    assert_eq!(state.campaign_score, 4500);

    // Finish Andy Asteroids -> LevelClear -> advance into What the Heck?
    state.andy_race.jim_distance = state.andy_race.finish_distance - 1.0;
    state.andy_race.psycrow_distance = 500.0;
    state.step(0.02, &InputState::default());
    assert_eq!(state.screen, GameScreen::LevelClear);
    assert_eq!(state.player.lives, 4);

    state.step(
        0.016,
        &InputState {
            confirm_pressed: true,
            ..Default::default()
        },
    );
    assert_eq!(state.screen, GameScreen::Playing);
    assert_eq!(state.current_stage, StageId::WhatTheHeck);
    assert_eq!(state.player.lives, 4);
}

#[test]
fn test_input_merge_and_debug_toggle() {
    let mut kb = InputState {
        left: true,
        ..Default::default()
    };
    let pad = InputState {
        jump_pressed: true,
        jump_held: true,
        whip_pressed: true,
        ..Default::default()
    };
    kb.merge(&pad);
    assert!(kb.left);
    assert!(kb.jump_pressed);
    assert!(kb.jump_held);
    assert!(kb.whip_pressed);

    let mut state = GameState::new();
    assert!(state.display.toggle_debug_overlay());
    assert!(state.display.debug_overlay);
    assert!(!state.display.toggle_debug_overlay());
}

#[test]
fn test_andy_asteroids_boost_shield_pickups_and_asteroid_stun() {
    use super::andy_asteroids::{AndyAsteroidsState, TunnelObject, TunnelObstacleKind};
    let mut race = AndyAsteroidsState::new();
    let mut events = Vec::new();

    // Collect BoostSphere & ShieldOrb.
    race.objects.push(TunnelObject {
        lane_x: race.jim_x,
        lane_y: race.jim_y,
        z: 0.05,
        radius: 0.2,
        kind: TunnelObstacleKind::BoostSphere,
        alive: true,
    });
    race.objects.push(TunnelObject {
        lane_x: race.jim_x,
        lane_y: race.jim_y,
        z: 0.05,
        radius: 0.2,
        kind: TunnelObstacleKind::ShieldOrb,
        alive: true,
    });
    let base_charges = race.boost_charges;
    let base_shield = race.shield_hp;
    race.step(FIXED_DT, &InputState::default(), &mut events);
    assert_eq!(race.boost_charges, base_charges + 1);
    assert_eq!(race.shield_hp, base_shield + 1);
    assert!(race.score_gained >= 350);

    // Colliding with Asteroid triggers stun & reduces shield.
    race.objects.push(TunnelObject {
        lane_x: race.jim_x,
        lane_y: race.jim_y,
        z: 0.05,
        radius: 0.2,
        kind: TunnelObstacleKind::Asteroid,
        alive: true,
    });
    race.step(FIXED_DT, &InputState::default(), &mut events);
    assert!(race.hit_stun_timer > 0.0);
    assert_eq!(race.shield_hp, base_shield);
    assert!(events.contains(&GameEvent::PlayerHurt));
}

#[test]
fn test_evil_the_cat_flame_dash_advances_to_down_the_tubes() {
    use super::level::StageId;

    let mut state = GameState::new();
    state.start_new_game();
    state.campaign_score = 8000;
    state.start_stage(StageId::WhatTheHeck, true);

    // Trigger Evil the Cat into Phase 2 and step until projectiles spawn.
    state.player.pos = Vec2::new(
        state.level.boss_trigger_x + 40.0,
        state.boss.floor_y - PLAYER_HEIGHT,
    );
    state.player.invuln_timer = 12.0;
    state.step_fixed(FIXED_DT, &InputState::default());
    assert!(!state.boss.take_damage(55));
    step_seconds(&mut state, 2.8, &InputState::default());
    assert!(!state.projectiles.is_empty());

    // Defeat Evil the Cat in campaign mode -> transitions to LevelClear and advances to Down the Tubes.
    state.score = 3500;
    state.boss.take_damage(100);
    step_seconds(&mut state, 4.8, &InputState::default());
    assert_eq!(state.screen, GameScreen::LevelClear);
    assert!(state.save_dirty);
    assert!(state.save_data.completed_stages[2]);

    state.step(
        0.016,
        &InputState {
            confirm_pressed: true,
            ..Default::default()
        },
    );
    assert_eq!(state.screen, GameScreen::Playing);
    assert_eq!(state.current_stage, StageId::DownTheTubes);
    assert_eq!(state.campaign_score, 11500);
}

#[test]
fn test_level_select_launches_chosen_stage() {
    use super::level::StageId;

    let mut state = GameState::new();
    state.screen = GameScreen::LevelSelect;
    state.menu_cursor = 2; // What the Heck?
    state.step(
        0.016,
        &InputState {
            confirm_pressed: true,
            ..Default::default()
        },
    );
    assert_eq!(state.screen, GameScreen::Playing);
    assert_eq!(state.current_stage, StageId::WhatTheHeck);
    assert!(!state.campaign_mode);
}

#[test]
fn test_down_the_tubes_level_layout_and_entities() {
    use super::boss::BossKind;
    use super::entities::EnemyKind;
    use super::level::{HazardKind, StageId, StageTheme};

    let mut state = GameState::new();
    state.start_stage(StageId::DownTheTubes, false);
    assert_eq!(state.screen, GameScreen::Playing);
    assert_eq!(state.level.theme, StageTheme::Underwater);
    assert_eq!(state.boss.kind, BossKind::MechaFeline);
    assert!(!state.level.air_stations.is_empty());
    assert!(state.level.submarine_docks.iter().any(|d| d.enter));
    assert!(state.level.submarine_docks.iter().any(|d| !d.enter));
    assert!(state
        .level
        .hazards
        .iter()
        .any(|h| h.kind == HazardKind::UnderwaterMine));
    assert!(state
        .level
        .enemies
        .iter()
        .any(|e| e.kind == EnemyKind::TubeFish));
}

#[test]
fn test_bathysphere_submarine_entry_thrust_oxygen_air_station_and_exit() {
    use super::level::StageId;

    let mut state = GameState::new();
    state.start_stage(StageId::DownTheTubes, false);
    assert!(!state.player.in_submarine);

    // Move Jim onto the entry SubmarineDock -> enters Bathysphere.
    let entry_dock = state
        .level
        .submarine_docks
        .iter()
        .find(|d| d.enter)
        .expect("Down the Tubes must have an entry SubmarineDock")
        .rect;
    state.player.pos = Vec2::new(entry_dock.x + 8.0, entry_dock.y + 10.0);
    state.step_fixed(FIXED_DT, &InputState::default());
    assert!(state.player.in_submarine);

    // 360-degree thrust movement drains oxygen while moving horizontally and vertically.
    let start_pos = state.player.pos;
    let start_oxy = state.player.sub_oxygen;
    let thrust = InputState {
        right: true,
        up: true,
        ..Default::default()
    };
    step_seconds(&mut state, 0.5, &thrust);
    assert!(state.player.pos.x > start_pos.x);
    assert!(state.player.pos.y < start_pos.y);
    assert!(state.player.sub_oxygen < start_oxy);

    // Touch an AirStation while oxygen/hull are below full -> refills oxygen to 100%.
    state.player.sub_oxygen = 42.0;
    state.player.sub_hull = 60.0;
    let station_rect = state.level.air_stations[0].rect;
    state.player.pos = Vec2::new(station_rect.x + 4.0, station_rect.y + 4.0);
    state.events.clear();
    state.step_fixed(FIXED_DT, &InputState::default());
    assert!((state.player.sub_oxygen - 100.0).abs() < 0.25);
    assert!(state.player.sub_hull > 60.0);
    assert!(state.events.contains(&GameEvent::PickupCollected));

    // Bump into the solid ceiling platform at speed -> hull drops & SubBump fires.
    state.player.pos = Vec2::new(4500.0, 448.0);
    state.player.vel = Vec2::new(0.0, -200.0);
    state.player.sub_wall_cooldown = 0.0;
    state.events.clear();
    state.step_fixed(
        FIXED_DT,
        &InputState {
            up: true,
            ..Default::default()
        },
    );
    assert!(state.player.sub_hull < 100.0);
    assert!(state.events.contains(&GameEvent::SubBump));

    // Reach the exit SubmarineDock -> exits Bathysphere cleanly back to suit mode.
    let exit_dock = state
        .level
        .submarine_docks
        .iter()
        .find(|d| !d.enter)
        .expect("Down the Tubes must have an exit SubmarineDock")
        .rect;
    state.player.pos = Vec2::new(exit_dock.x + 8.0, exit_dock.y + 10.0);
    state.step_fixed(FIXED_DT, &InputState::default());
    assert!(!state.player.in_submarine);
}

#[test]
fn test_mecha_feline_boss_phases_torpedoes_and_defeat() {
    use super::boss::{BossKind, BossPhase};
    use super::entities::ProjectileKind;
    use super::level::StageId;

    let mut state = GameState::new();
    state.start_stage(StageId::DownTheTubes, false);
    assert_eq!(state.boss.kind, BossKind::MechaFeline);

    state.player.pos = Vec2::new(
        state.level.boss_trigger_x + 40.0,
        state.boss.floor_y - PLAYER_HEIGHT,
    );
    state.player.invuln_timer = 15.0;
    state.step_fixed(FIXED_DT, &InputState::default());
    assert!(state.boss.active);

    // Wait briefly so Mecha-Feline fires torpedoes.
    step_seconds(&mut state, 2.5, &InputState::default());
    assert!(state
        .projectiles
        .iter()
        .any(|p| p.kind == ProjectileKind::Torpedo));

    // Phase transitions -> defeat -> Cow Orbit finale -> LevelClear.
    assert!(!state.boss.take_damage(60));
    assert_eq!(state.boss.phase, BossPhase::Phase2);
    assert!(!state.boss.take_damage(40));
    assert_eq!(state.boss.phase, BossPhase::Phase3);
    assert!(state.boss.take_damage(60));
    assert_eq!(state.boss.phase, BossPhase::Defeated);

    step_seconds(&mut state, 4.8, &InputState::default());
    assert_eq!(state.screen, GameScreen::LevelClear);
    assert!(state.save_data.completed_stages[3]);
}

#[test]
fn test_snot_a_problem_elastic_physics_whip_slam_and_three_round_win() {
    use super::snot_a_problem::SnotAProblemState;

    let mut duel = SnotAProblemState::new();
    let mut events = Vec::new();
    let start_y = duel.jim_y;

    // Elastic bungee physics & horizontal steering work smoothly.
    for _ in 0..20 {
        duel.step(
            FIXED_DT,
            &InputState {
                right: true,
                ..Default::default()
            },
            &mut events,
        );
    }
    assert!(duel.jim_x > 220.0);
    assert!((duel.jim_y - start_y).abs() > 1.0);

    // Whip slam knocks Major Mucus away and scores points.
    duel.jim_x = duel.mucus_x - 36.0;
    duel.jim_y = duel.mucus_y;
    duel.jim_whip_cooldown = 0.0;
    let prev_vx = duel.mucus_vx;
    duel.step(
        FIXED_DT,
        &InputState {
            whip_pressed: true,
            ..Default::default()
        },
        &mut events,
    );
    assert!(duel.mucus_vx > prev_vx + 200.0);
    assert!(events.contains(&GameEvent::WhipCrack));

    // Push Major Mucus into wall spikes across all 3 rounds to win the duel.
    for expected_round in 1..=3 {
        assert_eq!(duel.round, expected_round);
        while duel.round == expected_round && !duel.finished {
            duel.mucus_invuln_timer = 0.0;
            duel.mucus_x = duel.right_wall_x - 16.0;
            duel.mucus_vx = 180.0;
            duel.step(FIXED_DT, &InputState::default(), &mut events);
        }
    }
    assert!(duel.finished);
    assert!(duel.player_won);
    assert!(duel.score_gained >= 3000);
}

#[test]
fn test_snot_a_problem_jim_cord_snap_reduces_life_and_game_over() {
    use super::level::StageId;

    let mut state = GameState::new();
    state.start_stage(StageId::SnotAProblem, false);
    assert_eq!(state.screen, GameScreen::SnotAProblem);
    state.player.lives = 2;

    // Force Jim into left wall spikes with low cord HP -> snaps cord & loses 1 life.
    state.snot_duel.jim_cord_hp = 10;
    state.snot_duel.jim_invuln_timer = 0.0;
    state.snot_duel.jim_x = state.snot_duel.left_wall_x + 14.0;
    state.step(0.016, &InputState::default());
    assert_eq!(state.player.lives, 1);
    assert_eq!(state.screen, GameScreen::SnotAProblem);
    assert_eq!(state.snot_duel.jim_cord_hp, 100);

    // Snap last life -> transitions to GameOver.
    state.snot_duel.jim_cord_hp = 10;
    state.snot_duel.jim_invuln_timer = 0.0;
    state.snot_duel.jim_x = state.snot_duel.left_wall_x + 14.0;
    state.step(0.016, &InputState::default());
    assert_eq!(state.player.lives, 0);
    assert_eq!(state.screen, GameScreen::GameOver);
}

#[test]
fn test_full_eight_stage_campaign_progression_to_campaign_clear() {
    use super::level::StageId;

    let mut state = GameState::new();
    state.start_new_game();

    let confirm = InputState {
        confirm_pressed: true,
        ..Default::default()
    };

    for expected_next in [
        StageId::AndyAsteroids,
        StageId::WhatTheHeck,
        StageId::DownTheTubes,
        StageId::SnotAProblem,
        StageId::LevelFive,
        StageId::ForPetesSake,
        StageId::Buttville,
    ] {
        state.score = 1000;
        state.screen = GameScreen::LevelClear;
        state.menu_cursor = 0;
        state.step(0.016, &confirm);
        assert_eq!(state.current_stage, expected_next);
    }
    assert_eq!(state.screen, GameScreen::Playing);
    assert_eq!(state.campaign_score, 7000);

    // Defeat Queen Slug-for-a-Butt in Buttville in campaign mode -> CampaignClear!
    state.player.pos = Vec2::new(
        state.level.boss_trigger_x + 40.0,
        state.boss.floor_y - PLAYER_HEIGHT,
    );
    state.player.invuln_timer = 15.0;
    state.step_fixed(FIXED_DT, &InputState::default());
    state.score = 3500;
    assert!(state.boss.take_damage(200));
    step_seconds(&mut state, 4.8, &InputState::default());

    assert_eq!(state.screen, GameScreen::CampaignClear);
    assert!(state.save_data.completed_stages[7]);
    assert!(state.campaign_score >= 10500);
    assert!(!state.save_data.high_scores.is_empty());
}

#[test]
fn test_whip_swing_latches_from_zone2_ledge_and_clears_first_electric_pit() {
    let mut state = GameState::new();
    state.start_new_game();

    // Exact Zone 2 scenario from user video: standing on ledge before first electric scrap pit.
    state.player.pos = Vec2::new(2132.0, 796.0 - PLAYER_HEIGHT);
    state.player.on_ground = true;
    state.player.facing = super::player::Facing::Right;

    // Even while standing on ground near the edge, whip latches right onto Hook 1!
    state.step_fixed(
        FIXED_DT,
        &InputState {
            whip_pressed: true,
            ..Default::default()
        },
    );
    assert!(
        state.player.swing.is_some(),
        "Jim must latch onto Hook 1 from Zone 2 ledge"
    );

    // Panic double-tap immediately does NOT drop Jim into the pit during hold grace period.
    state.step_fixed(
        FIXED_DT,
        &InputState {
            whip_pressed: true,
            ..Default::default()
        },
    );
    assert!(
        state.player.swing.is_some(),
        "Immediate double-tap must not drop Jim during hold grace period"
    );

    // Swinging right and jumping carries Jim cleanly past Hook 1 over the electric pit.
    step_seconds(
        &mut state,
        0.35,
        &InputState {
            right: true,
            ..Default::default()
        },
    );
    assert!(state.player.center().x > 2240.0);
    state.step_fixed(
        FIXED_DT,
        &InputState {
            jump_pressed: true,
            right: true,
            ..Default::default()
        },
    );
    assert!(state.player.swing.is_none());
    assert!(state.player.vel.x > 80.0);
    assert!(state.player.vel.y < -150.0);
}

#[test]
fn test_whip_hold_auto_latches_in_midair_when_entering_hook_range() {
    let mut state = GameState::new();
    state.start_new_game();

    // Jump off Zone 2 ledge slightly out of hook range while holding E.
    let hook = state.level.whip_hooks[0].pos;
    state.player.pos = Vec2::new(hook.x - 190.0, hook.y + 40.0);
    state.player.vel = Vec2::new(235.0, -40.0);
    state.player.on_ground = false;

    let hold_input = InputState {
        right: true,
        whip_held: true,
        ..Default::default()
    };
    step_seconds(&mut state, 0.25, &hold_input);
    assert!(
        state.player.swing.is_some(),
        "Holding whip while flying into hook range should auto-latch"
    );
}

#[test]
fn test_level_five_layout_hamster_mount_and_professor_chicken_boss() {
    use super::boss::{BossKind, BossPhase};
    use super::entities::{EnemyKind, ProjectileKind};
    use super::level::{HazardKind, StageId, StageTheme};

    let mut state = GameState::new();
    state.start_stage(StageId::LevelFive, false);
    assert_eq!(state.level.theme, StageTheme::Laboratory);
    assert_eq!(state.boss.kind, BossKind::ProfessorChicken);
    assert!(!state.level.dark_zones.is_empty());
    assert!(state
        .level
        .hazards
        .iter()
        .any(|h| h.kind == HazardKind::AcidVat));
    assert!(state
        .level
        .enemies
        .iter()
        .any(|e| e.kind == EnemyKind::LabMutant));
    assert!(state
        .level
        .enemies
        .iter()
        .any(|e| e.kind == EnemyKind::Eyeball));

    // Stepping onto HamsterMount mounts Pocket-Hamster & enables trampling enemies!
    let mount_rect = state
        .level
        .hamster_mounts
        .iter()
        .find(|m| m.mount)
        .expect("Level 5 needs entry HamsterMount")
        .rect;
    state.player.pos = Vec2::new(mount_rect.x + 4.0, mount_rect.y);
    state.step_fixed(FIXED_DT, &InputState::default());
    assert!(state.player.on_hamster);

    // Boss fires AcidBlob projectiles and transitions through phases cleanly.
    state.player.pos = Vec2::new(
        state.level.boss_trigger_x + 40.0,
        state.boss.floor_y - PLAYER_HEIGHT,
    );
    state.player.invuln_timer = 15.0;
    state.step_fixed(FIXED_DT, &InputState::default());
    assert!(state.boss.active);
    step_seconds(&mut state, 2.5, &InputState::default());
    assert!(state
        .projectiles
        .iter()
        .any(|p| p.kind == ProjectileKind::AcidBlob));
    assert!(state.boss.take_damage(150));
    assert_eq!(state.boss.phase, BossPhase::Defeated);
}

#[test]
fn test_for_petes_sake_peter_whip_launch_monster_rage_and_house_clear() {
    use super::level::StageId;

    let mut state = GameState::new();
    state.start_stage(StageId::ForPetesSake, false);
    assert!(state.peter_puppy.is_some());

    // Whipping Peter launches him up/forward and emits PeterWhipped.
    let peter_pos = state.peter_puppy.as_ref().expect("peter exists").pos;
    state.player.pos = Vec2::new(peter_pos.x - 28.0, peter_pos.y - 10.0);
    state.player.facing = super::player::Facing::Right;
    state.player.whip_cooldown = 0.0;
    state.events.clear();
    state.step_fixed(
        FIXED_DT,
        &InputState {
            whip_pressed: true,
            ..Default::default()
        },
    );
    step_seconds(&mut state, 0.08, &InputState::default());
    let peter = state.peter_puppy.as_ref().expect("peter still exists");
    assert!(peter.vel.y < -150.0);
    assert!(state.events.contains(&GameEvent::PeterWhipped));

    // Peter touching a MeteorCrater hazard triggers Monster-Pete rage!
    let haz = state.level.hazards[0].rect;
    if let Some(p) = &mut state.peter_puppy {
        p.monster_timer = 0.0;
        p.pos = Vec2::new(haz.x + 20.0, haz.y - 10.0);
    }
    state.events.clear();
    state.step_fixed(FIXED_DT, &InputState::default());
    assert!(state.events.contains(&GameEvent::PeterMonster));
    assert!(
        state
            .peter_puppy
            .as_ref()
            .expect("peter exists")
            .monster_timer
            > 0.0
    );

    // Reaching Peter's doghouse clears the stage cleanly!
    if let Some(p) = &mut state.peter_puppy {
        p.monster_timer = 0.0;
        p.pos.x = p.house_x + 4.0;
        p.pos.y = 860.0 - p.size.y;
    }
    state.step_fixed(FIXED_DT, &InputState::default());
    assert_eq!(state.screen, GameScreen::LevelClear);
    assert!(state.save_data.completed_stages[6]);
}

#[test]
fn test_buttville_layout_and_queen_slug_for_a_butt_final_boss() {
    use super::boss::BossKind;
    use super::entities::EnemyKind;
    use super::level::{HazardKind, StageId, StageTheme};

    let mut state = GameState::new();
    state.start_stage(StageId::Buttville, false);
    assert_eq!(state.level.theme, StageTheme::Buttville);
    assert_eq!(state.boss.kind, BossKind::QueenSlugForAButt);
    assert!(state
        .level
        .hazards
        .iter()
        .any(|h| h.kind == HazardKind::HiveThorns));
    assert!(state
        .level
        .enemies
        .iter()
        .any(|e| e.kind == EnemyKind::HiveWasp));
}

#[test]
fn test_settings_menu_difficulty_volume_control_scheme_and_f5_reload_toast() {
    use super::save::{ControlScheme, Difficulty};

    let mut state = GameState::new();
    state.screen = GameScreen::Title;
    state.menu_cursor = 5; // EINSTELLUNGEN
    state.step(
        0.016,
        &InputState {
            confirm_pressed: true,
            ..Default::default()
        },
    );
    assert_eq!(state.screen, GameScreen::Settings);

    // Change Difficulty: Normal -> Hard
    state.step(
        0.016,
        &InputState {
            right_pressed: true,
            ..Default::default()
        },
    );
    assert_eq!(state.save_data.settings.difficulty, Difficulty::Hard);
    assert!(state.save_dirty);

    // Move to SFX volume and decrease 80 -> 70
    state.step(
        0.016,
        &InputState {
            down_pressed: true,
            ..Default::default()
        },
    );
    state.step(
        0.016,
        &InputState {
            left_pressed: true,
            ..Default::default()
        },
    );
    assert_eq!(state.save_data.settings.sfx_volume, 70);

    // Move to BGM volume and increase 50 -> 60
    state.step(
        0.016,
        &InputState {
            down_pressed: true,
            ..Default::default()
        },
    );
    state.step(
        0.016,
        &InputState {
            right_pressed: true,
            ..Default::default()
        },
    );
    assert_eq!(state.save_data.settings.bgm_volume, 60);

    // Move to ControlScheme and cycle Standard -> ClassicArrows
    state.step(
        0.016,
        &InputState {
            down_pressed: true,
            ..Default::default()
        },
    );
    state.step(
        0.016,
        &InputState {
            right_pressed: true,
            ..Default::default()
        },
    );
    assert_eq!(
        state.save_data.settings.control_scheme,
        ControlScheme::ClassicArrows
    );

    // Row 4 triggers asset hot-reload request!
    state.step(
        0.016,
        &InputState {
            down_pressed: true,
            ..Default::default()
        },
    );
    state.step(
        0.016,
        &InputState {
            confirm_pressed: true,
            ..Default::default()
        },
    );
    assert!(state.request_asset_reload);

    // Toast expires cleanly after duration elapses.
    state.show_toast("ASSETS NEU GELADEN!", 0.1);
    assert!(state.toast_message.is_some());
    for _ in 0..4 {
        state.step(0.04, &InputState::default());
    }
    assert!(state.toast_message.is_none());

    // Hard difficulty scales starting lives to 2 and increases incoming damage!
    state.start_new_game();
    assert_eq!(state.player.lives, 2);
    let hurt_hp_before = state.player.health;
    state.damage_player(15, -1.0);
    assert_eq!(hurt_hp_before - state.player.health, 21);
}
