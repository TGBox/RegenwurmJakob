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
fn test_swing_turns_smoothly_and_keeps_its_momentum() {
    use super::player::WhipSwing;
    for rope_len in [40.0, 80.0, 126.0_f32] {
        for push in [0.0, 1.0, -1.0] {
            let mut swing = WhipSwing {
                hook_index: 0,
                rope_len,
                angle: 0.0,
                angular_vel: 400.0 / rope_len,
                hold_timer: 0.0,
            };
            let (mut hanging, mut longest_hang, mut late_reach) = (0.0_f32, 0.0_f32, 0.0_f32);
            for step in 0..1200 {
                swing.step_pendulum(push, FIXED_DT);
                let still = (swing.angular_vel * rope_len).abs() < 45.0;
                hanging = if still { hanging + FIXED_DT } else { 0.0 };
                longest_hang = longest_hang.max(hanging);
                if step > 840 {
                    late_reach = late_reach.max(swing.angle.abs());
                }
            }
            // A thrown ball needs just as long for its turn at the top.
            assert!(
                longest_hang < 0.16,
                "hangs {longest_hang} s at {rope_len}, {push}"
            );
            assert!(
                late_reach > 0.6,
                "dies down: {late_reach} at {rope_len}, {push}"
            );
        }
    }
}

#[test]
fn test_speed_from_a_swing_carries_through_the_air() {
    let mut state = GameState::new();
    state.start_new_game();
    state.player.pos.y -= 200.0;
    state.player.on_ground = false;
    state.player.vel = Vec2::new(360.0, -200.0);
    let along = InputState {
        right: true,
        ..Default::default()
    };
    step_seconds(&mut state, 0.4, &along);
    assert!(state.player.vel.x > 280.0, "{:?}", state.player.vel);
    // Steering back still works at once.
    let back = InputState {
        left: true,
        ..Default::default()
    };
    step_seconds(&mut state, 0.3, &back);
    assert!(state.player.vel.x < 0.0);
}

#[test]
fn test_aiming_down_while_running_does_not_stop_him() {
    let mut state = GameState::new();
    state.start_new_game();
    step_seconds(&mut state, 0.5, &InputState::default());
    let mut input = InputState {
        right: true,
        down: true,
        ..Default::default()
    };
    step_seconds(&mut state, 0.4, &input);
    assert!(state.player.on_ground && !state.player.crouching);
    assert!(state.player.vel.x > 200.0);
    input.right = false;
    step_seconds(&mut state, 0.4, &input);
    assert!(state.player.crouching && state.player.vel.x == 0.0);
}

#[test]
fn test_picture_does_not_bob_with_every_jump() {
    let mut state = GameState::new();
    state.start_new_game();
    state.level.enemies.clear();
    step_seconds(&mut state, 2.0, &InputState::default());
    let (level, ground) = (state.camera.pos.y, state.player.pos.y);
    let (mut highest, mut moved) = (0.0_f32, 0.0_f32);
    for step in 0..240 {
        let input = InputState {
            jump_pressed: step % 120 == 0,
            jump_held: step % 120 < 60,
            ..Default::default()
        };
        state.step_fixed(FIXED_DT, &input);
        highest = highest.max(ground - state.player.pos.y);
        moved = moved.max((state.camera.pos.y - level).abs());
        // His head has to fit below the HUD even if it shoots up diagonally.
        let neck = super::constants::WHIP_REACH * std::f32::consts::FRAC_1_SQRT_2;
        let head = state.player.pos.y - state.camera.pos.y - neck;
        assert!(head > 34.0, "{head}");
    }
    assert!(highest > 100.0 && moved < 4.0, "{highest} {moved}");
    // A fall is followed at once.
    state.player.pos.y -= 400.0;
    state.player.on_ground = false;
    step_seconds(&mut state, 1.5, &InputState::default());
    let feet = state.player.pos.y - state.camera.pos.y;
    assert!((120.0..260.0).contains(&feet), "{feet}");
}

#[test]
fn test_bosses_get_tougher_with_the_difficulty() {
    use super::save::Difficulty;
    let health = |difficulty| {
        let mut state = GameState::new();
        state.save_data.settings.difficulty = difficulty;
        state.start_stage(super::level::StageId::Buttville, false);
        assert_eq!(state.boss.hp, state.boss.max_hp);
        assert_eq!(
            state.level.initial_boss.hp, state.boss.hp,
            "after a retry too"
        );
        state.boss.hp
    };
    let [easy, normal, hard] = [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard].map(health);
    assert!(easy < normal && normal < hard);
}

#[test]
fn test_picture_stays_calm_while_swinging() {
    let mut state = GameState::new();
    state.start_new_game();
    state.level.enemies.clear();
    let hook = state.level.whip_hooks[0].pos;
    state.player.pos = hook + Vec2::new(-100.0, 40.0);
    state.player.on_ground = false;
    state.camera = super::camera::GameCamera::new(state.player.pos);
    let (mut lowest, mut highest) = (f32::MAX, f32::MIN);
    for step in 0..720 {
        let right = state.player.swing.is_none_or(|s| s.angular_vel > 0.0);
        let input = InputState {
            whip_pressed: step == 0,
            right,
            left: !right,
            ..Default::default()
        };
        state.step_fixed(FIXED_DT, &input);
        let on_screen = state.player.center() - state.camera.pos;
        assert!((20.0..620.0).contains(&on_screen.x) && (20.0..340.0).contains(&on_screen.y));
        if step > 240 {
            lowest = lowest.min(state.camera.pos.x);
            highest = highest.max(state.camera.pos.x);
        }
    }
    assert!(highest - lowest < 50.0, "sways by {}", highest - lowest);
}

#[test]
fn test_bungee_never_sticks_to_the_ceiling() {
    let mut duel = super::snot_a_problem::SnotAProblemState::default();
    let highest = duel.anchor_y + 24.0;
    let (mut stuck, mut events) = (0, Vec::new());
    for step in 0..2400 {
        let input = InputState {
            jump_pressed: step % 30 == 0,
            ..Default::default()
        };
        duel.step(FIXED_DT, &input, &mut events);
        stuck = if duel.jim_y <= highest { stuck + 1 } else { 0 };
        assert!(stuck < 4, "hangs at the top");
    }
}

#[test]
fn test_latching_a_hook_keeps_place_and_speed() {
    let mut state = GameState::new();
    state.start_new_game();
    let hook = state.level.whip_hooks[0].pos;
    state.player.pos = Vec2::new(hook.x - 130.0, hook.y + 20.0);
    state.player.vel = Vec2::new(150.0, 280.0);
    state.player.on_ground = false;
    let (before, speed) = (state.player.center(), state.player.vel.length());
    state.step_fixed(
        FIXED_DT,
        &InputState {
            whip_pressed: true,
            right: true,
            ..Default::default()
        },
    );
    assert!(state.player.swing.is_some());
    assert!(before.distance(state.player.center()) < 8.0, "no jerk");
    assert!(state.player.vel.length() > speed * 0.8, "no lost swing");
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
    sit_out_death(&mut state);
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

    state.boss_entrance = Some(0.0);
    assert!(state.boss_arena_locked);
    assert!(state.boss.active);
    assert_eq!(state.boss.phase, BossPhase::Phase1);

    // Damage through Phase 2 & Phase 3.
    assert!(!state.boss.take_damage(state.boss.max_hp / 2));
    assert_eq!(state.boss.phase, BossPhase::Phase2);
    assert!(!state.boss.take_damage(state.boss.max_hp / 3));
    assert_eq!(state.boss.phase, BossPhase::Phase3);

    // Final blow defeats Chuck -> triggers explosions -> CowOrbitFinale -> LevelClear.
    let mut projs = Vec::new();
    assert!(state.boss.take_damage(state.boss.max_hp));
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
    sit_out_death(&mut state);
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
    assert_eq!(lvl.checkpoints.len(), 4);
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
    step_seconds(&mut state, 5.6, &InputState::default());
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
    assert!(race.player_won && !race.finished);
    // Nothing is decided any more, not even by a rival that arrives a little later.
    race.psycrow_distance = race.finish_distance + 50.0;
    let mut secs = 0.0;
    while !race.finished {
        race.step(FIXED_DT, &InputState::default(), &mut events);
        secs += FIXED_DT;
        assert!(secs < 4.0);
    }
    assert!(secs > super::andy_asteroids::SNEEZE_AT);
    assert!(race.player_won);
    assert!(events.contains(&GameEvent::Sneeze));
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
    assert!(!state.boss.take_damage(state.boss.max_hp / 2));
    assert_eq!(state.boss.phase, BossPhase::Phase2);
    assert!(!state.boss.take_damage(state.boss.max_hp / 3));
    assert_eq!(state.boss.phase, BossPhase::Phase3);
    assert!(state.boss.take_damage(state.boss.max_hp));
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
    assert_eq!(state.screen, GameScreen::AndyAsteroids);
    let clock = state.elapsed_time;
    for _ in 0..180 {
        state.step(0.016, &InputState::default());
    }
    assert_eq!(state.elapsed_time, clock);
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
    step_seconds(&mut state, 5.2, &InputState::default());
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
    state.player.pos = Vec2::new(4640.0, 451.0);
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
    step_seconds(&mut state, 4.9, &InputState::default());
    assert!(state
        .projectiles
        .iter()
        .any(|p| p.kind == ProjectileKind::Torpedo));

    // Phase transitions -> defeat -> Cow Orbit finale -> LevelClear.
    assert!(!state.boss.take_damage(state.boss.max_hp / 2));
    assert_eq!(state.boss.phase, BossPhase::Phase2);
    assert!(!state.boss.take_damage(state.boss.max_hp / 3));
    assert_eq!(state.boss.phase, BossPhase::Phase3);
    assert!(state.boss.take_damage(state.boss.max_hp));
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
    state.elapsed_time = 5.0;
    state.player.lives = 2;

    // Force Jim into left wall spikes with low cord HP -> snaps cord & loses 1 life.
    state.snot_duel.jim_cord_hp = 10;
    state.snot_duel.jim_invuln_timer = 0.0;
    state.snot_duel.jim_x = state.snot_duel.left_wall_x + 14.0;
    state.step(0.016, &InputState::default());
    assert!(state.snot_duel.meal.is_some_and(|meal| meal.is_jakob));
    for _ in 0..150 {
        state.step(0.016, &InputState::default());
    }
    assert_eq!(state.player.lives, 1);
    assert_eq!(state.screen, GameScreen::SnotAProblem);
    assert_eq!(state.snot_duel.jim_cord_hp, 100);

    // Snap last life -> transitions to GameOver.
    state.snot_duel.jim_cord_hp = 10;
    state.snot_duel.jim_invuln_timer = 0.0;
    state.snot_duel.jim_x = state.snot_duel.left_wall_x + 14.0;
    state.step(0.016, &InputState::default());
    assert!(state.snot_duel.meal.is_some_and(|meal| meal.is_jakob));
    for _ in 0..150 {
        state.step(0.016, &InputState::default());
    }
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
    state.boss_entrance = Some(0.0);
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
    step_seconds(&mut state, 4.9, &InputState::default());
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
    assert_eq!(state.homecoming, Some(0.0));
    // It jumps into the pot first, without costing time.
    let clock = state.elapsed_time;
    state.drain_events();
    let mut steps = 0;
    while state.screen == GameScreen::Playing && steps < 1000 {
        state.step_fixed(FIXED_DT, &InputState::default());
        steps += 1;
    }
    assert!(steps > 200);
    assert_eq!(state.elapsed_time, clock);
    assert!(state.drain_events().contains(&GameEvent::Splash));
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

    // Row 8 (below vibration, picture format, tube filter and giant head) reloads the sounds.
    for _ in 0..5 {
        state.step(
            0.016,
            &InputState {
                down_pressed: true,
                ..Default::default()
            },
        );
    }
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

#[test]
fn test_head_attack_hits_in_all_reachable_directions() {
    // (up, down, left, right, airborne, enemy offset from Jakob's center)
    let cases = [
        (true, false, false, false, false, Vec2::new(0.0, -70.0)),
        (true, false, false, true, false, Vec2::new(50.0, -50.0)),
        (true, false, true, false, false, Vec2::new(-50.0, -50.0)),
        (false, false, true, false, false, Vec2::new(-70.0, 0.0)),
        (false, true, false, false, true, Vec2::new(0.0, 70.0)),
        (false, true, false, true, true, Vec2::new(50.0, 50.0)),
        (false, true, true, false, true, Vec2::new(-50.0, 50.0)),
    ];
    for (up, down, left, right, airborne, offset) in cases {
        let mut state = GameState::new();
        state.start_new_game();
        state.level.whip_hooks.clear();
        step_seconds(&mut state, 0.25, &InputState::default());
        if airborne {
            state.player.pos.y -= 200.0;
            state.player.on_ground = false;
        }
        let aim = InputState {
            up,
            down,
            left,
            right,
            ..Default::default()
        };
        let strike = InputState {
            whip_pressed: true,
            ..aim
        };
        state.step_fixed(FIXED_DT, &strike);
        let mut hit = false;
        for _ in 0..24 {
            let center = state.player.center() + offset;
            if let Some(area) = state.player.whip_hitbox() {
                hit |= area.intersects(Rect::from_center(center, 24.0, 24.0));
                let behind = state.player.center() - offset;
                assert!(!area.intersects(Rect::from_center(behind, 24.0, 24.0)));
            }
            state.step_fixed(FIXED_DT, &aim);
        }
        assert!(hit, "up {up} down {down} left {left} right {right}");
    }
}

#[test]
fn test_button_prompts_follow_the_device_used_last() {
    let mut state = GameState::new();
    let idle = InputState::default();
    let press = InputState {
        jump_pressed: true,
        ..Default::default()
    };
    assert!(!state.uses_gamepad);
    state.note_input_device(&idle, &press);
    assert!(state.uses_gamepad);
    state.note_input_device(&idle, &idle);
    assert!(state.uses_gamepad, "no input keeps the last device");
    state.note_input_device(&press, &idle);
    assert!(!state.uses_gamepad);
}

#[test]
fn test_first_boss_uses_all_its_attacks_without_being_hit() {
    use super::boss::{BossAction, BossKind};
    let mut state = GameState::new();
    state.start_new_game();
    assert_eq!(state.boss.kind, BossKind::Chuck);
    state.player.pos.x = state.boss.pos.x - 200.0;
    state.player.on_ground = false;
    state.boss.hp = state.boss.max_hp / 2;
    state.boss.phase = BossPhase::Phase2;
    let mut seen = [false; 3];
    let mut squat_steps = 0;
    for _ in 0..(20.0 / FIXED_DT) as usize {
        state.player.health = 100;
        state.player.invuln_timer = 1.0;
        state.step_fixed(FIXED_DT, &InputState::default());
        match state.boss.action {
            BossAction::SpitFish => seen[0] = true,
            BossAction::ThrowTire => seen[1] = true,
            BossAction::JumpSlam => {
                seen[2] = true;
                if state.boss.on_ground {
                    squat_steps += 1;
                }
            }
            _ => {}
        }
    }
    assert_eq!(seen, [true; 3], "spit, throw and slam");
    assert!(squat_steps > 40, "the slam is announced by a visible squat");
}

#[test]
fn test_shooting_the_boss_dead_among_its_projectiles_does_not_crash() {
    use super::entities::{Projectile, ProjectileKind};
    let mut state = GameState::new();
    state.start_new_game();
    state.boss.active = true;
    state.boss.hp = 1;
    let target = state.boss.center();
    let shot = |from_player: bool, pos: Vec2| Projectile {
        pos,
        vel: Vec2::zero(),
        radius: 5.0,
        kind: ProjectileKind::Plasma,
        damage: 5,
        from_player,
        lifetime: 5.0,
        gravity_scale: 0.0,
        alive: true,
    };
    for k in 0..4 {
        let away = Vec2::new(target.x - 300.0, target.y - 300.0 - 20.0 * k as f32);
        state.projectiles.push(shot(false, away));
    }
    state.projectiles.push(shot(true, target));
    state.step_fixed(FIXED_DT, &InputState::default());
    assert_eq!(state.boss.phase, BossPhase::Defeated);
    assert!(state.projectiles.iter().all(|p| p.from_player));
}

#[test]
fn test_gamepad_head_button_goes_back_in_menus() {
    let back = InputState {
        whip_pressed: true,
        ..Default::default()
    };
    for (pad, expected) in [(true, GameScreen::Title), (false, GameScreen::Controls)] {
        let mut state = GameState::new();
        state.screen = GameScreen::Controls;
        state.uses_gamepad = pad;
        state.step(1.0 / 60.0, &back);
        assert_eq!(state.screen, expected);
    }
}

#[test]
fn test_decor_complains_when_hit_and_never_blocks_shots() {
    let mut state = GameState::new();
    state.start_new_game();
    step_seconds(&mut state, 0.25, &InputState::default());
    state.level.enemies.clear();
    let base = state.player.center() + Vec2::new(90.0, 10.0);
    state.decor.truncate(1);
    state.decor[0].base = base;
    state.effects.floating_texts.clear();
    let shoot = InputState {
        shoot_held: true,
        ..Default::default()
    };
    step_seconds(&mut state, 0.3, &shoot);
    assert!(state.decor[0].bounce_timer > 0.0);
    assert_eq!(
        state.effects.floating_texts.len(),
        1,
        "one shout per bounce"
    );
    let passed = |p: &super::entities::Projectile| p.pos.x > base.x + 40.0;
    assert!(state.projectiles.iter().any(passed));
}

#[test]
fn test_every_level_has_decor_on_the_ground() {
    use super::level::StageId;
    for stage in StageId::ALL {
        let mut state = GameState::new();
        state.start_stage(stage, false);
        if state.screen != GameScreen::Playing {
            continue;
        }
        assert!(state.decor.len() >= 8, "{stage:?}: {}", state.decor.len());
        for piece in &state.decor {
            let supported = state.level.platforms.iter().any(|p| {
                let lift = super::terrain::lift_at(&state.hills, piece.base.x, p.rect.y);
                p.rect.y - lift == piece.base.y && p.rect.x < piece.base.x
            });
            assert!(supported, "{stage:?} {piece:?}");
        }
    }
}

#[test]
fn test_quiet_stretches_are_filled_by_difficulty() {
    use super::level::StageId;
    use super::save::Difficulty;
    for stage in StageId::ALL {
        let mut counts = Vec::new();
        for difficulty in [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard] {
            let mut state = GameState::new();
            state.save_data.settings.difficulty = difficulty;
            state.start_stage(stage, false);
            if state.screen != GameScreen::Playing {
                continue;
            }
            counts.push(state.level.enemies.len());
            for enemy in &state.level.enemies {
                assert!(enemy.patrol_min_x <= enemy.pos.x && enemy.pos.x <= enemy.patrol_max_x);
                let distance = (enemy.pos.x - state.level.player_spawn.x).abs();
                assert!(distance > 180.0, "{stage:?} enemy on top of the spawn");
            }
            let mut ids: Vec<usize> = state.level.enemies.iter().map(|e| e.id).collect();
            ids.sort_unstable();
            ids.dedup();
            assert_eq!(ids.len(), state.level.enemies.len(), "{stage:?} ids");
        }
        // The compost cellar is crowded enough on normal already.
        assert!(counts.is_sorted(), "{stage:?} {counts:?}");
        assert!(
            counts.first() < counts.last() || counts.is_empty(),
            "{stage:?}"
        );
    }
}

#[test]
fn test_hills_carry_the_player_up_and_down() {
    use super::level::StageId;
    use super::terrain::lift_at;
    for stage in StageId::ALL {
        let mut state = GameState::new();
        state.start_stage(stage, false);
        if state.screen != GameScreen::Playing {
            continue;
        }
        assert!(state.hills.len() >= 3, "{stage:?} {}", state.hills.len());
        state.level.enemies.clear();
        state.level.tire_stacks.clear();
        for hill in state.hills.clone() {
            state.player.pos = Vec2::new(hill.x, hill.ground_y - PLAYER_HEIGHT);
            state.player.vel = Vec2::zero();
            state.player.on_ground = true;
            state.player.health = 100;
            state.effects.hit_stop_timer = 0.0;
            let run = InputState {
                right: true,
                ..Default::default()
            };
            let mut highest = 0.0_f32;
            for _ in 0..(4.0 / FIXED_DT) as usize {
                state.step_fixed(FIXED_DT, &run);
                let feet = state.player.hitbox().bottom();
                let x = state.player.center().x;
                if x > hill.x + hill.w {
                    break;
                }
                let surface = hill.ground_y - lift_at(&state.hills, x, hill.ground_y);
                assert!((feet - surface).abs() < 1.5, "{stage:?} {feet} {surface}");
                assert!(state.player.on_ground, "{stage:?} must not hop downhill");
                highest = highest.max(hill.ground_y - feet);
            }
            assert!(highest > hill.h * 0.95, "{stage:?} {highest} of {}", hill.h);
        }
    }
}

#[test]
fn test_slopes_tilt_only_figures_that_stand_on_them() {
    use super::terrain::{tilt_at, Hill};
    let hills = [Hill {
        x: 100.0,
        w: 200.0,
        h: 30.0,
        ground_y: 500.0,
        plateau: 0.0,
    }];
    let on = |x: f32| {
        let lift = super::terrain::lift_at(&hills, x, 500.0);
        tilt_at(&hills, Vec2::new(x, 500.0 - lift))
    };
    assert!(
        on(150.0) < -0.2,
        "uphill to the right turns counterclockwise"
    );
    assert!(on(250.0) > 0.2);
    assert!(on(200.0).abs() < 0.01, "level on the top");
    assert_eq!(on(50.0), 0.0);
    assert_eq!(tilt_at(&hills, Vec2::new(150.0, 380.0)), 0.0, "in the air");
}

#[test]
fn test_jakob_straightens_up_smoothly_after_leaving_a_slope() {
    let mut state = GameState::new();
    state.start_stage(super::level::StageId::NewJunkCity, false);
    state.level.enemies.clear();
    let hill = state.hills[0];
    // The steepest point is halfway up the slope.
    let steepest = hill.x + hill.w * (1.0 - hill.plateau) * 0.25;
    let half = state.player.center().x - state.player.pos.x;
    state.player.pos = Vec2::new(steepest - half, hill.ground_y - 100.0);
    for _ in 0..90 {
        state.step_fixed(FIXED_DT, &InputState::default());
    }
    let standing = state.player.lean;
    assert!(standing < -0.05, "leans uphill: {standing}");
    state.step_fixed(
        FIXED_DT,
        &InputState {
            jump_pressed: true,
            jump_held: true,
            ..InputState::default()
        },
    );
    assert!(
        (state.player.lean - standing).abs() < 0.03,
        "no sudden jerk"
    );
    for _ in 0..40 {
        state.step_fixed(
            FIXED_DT,
            &InputState {
                jump_held: true,
                ..InputState::default()
            },
        );
    }
    assert!(state.player.lean.abs() < 0.01, "upright in the air");
}

#[test]
fn test_shots_hit_the_head_of_tall_enemies_but_touching_needs_the_body() {
    let dog = super::entities::Enemy::new(
        1,
        EnemyKind::GuardDog,
        Vec2::new(300.0, 200.0),
        200.0,
        400.0,
    );
    let shot = Rect::from_center(Vec2::new(320.0, dog.bounds().y - 24.0), 8.0, 8.0);
    assert!(shot.intersects(dog.hurtbox()));
    assert!(!shot.intersects(dog.bounds()));
}

#[test]
fn test_no_boss_arena_has_a_corner_that_is_safe() {
    use super::level::StageId;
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
        state.player.pos = Vec2::new(state.boss.pos.x - 330.0, state.boss.floor_y - 60.0);
        let hide_left = InputState {
            left: true,
            ..Default::default()
        };
        let mut hits = 0;
        for _ in 0..120 * 60 {
            state.step_fixed(FIXED_DT, &hide_left);
            hits += (state.player.health < 100) as i32;
            state.player.health = 100;
        }
        assert!(hits >= 25, "{stage:?}: {hits}");
    }
}

#[test]
fn test_shooters_wind_up_before_their_first_shot() {
    let mut state = GameState::new();
    state.start_stage(super::level::StageId::NewJunkCity, false);
    let at = state.player.pos + Vec2::new(200.0, 0.0);
    let mut coffee = super::entities::Enemy::new(1, EnemyKind::Snowman, at, at.x, at.x + 1.0);
    coffee.attack_cooldown = 0.0;
    // Far away the machine stays loaded, but it may not fire the moment Jakob appears.
    coffee.pos.x += 2000.0;
    coffee.patrol_min_x += 2000.0;
    coffee.patrol_max_x += 2000.0;
    state.level.enemies = vec![coffee];
    step_seconds(&mut state, 0.5, &InputState::default());
    let enemy = &mut state.level.enemies[0];
    enemy.pos.x -= 2000.0;
    enemy.patrol_min_x -= 2000.0;
    enemy.patrol_max_x -= 2000.0;
    step_seconds(&mut state, 0.2, &InputState::default());
    assert!(state.projectiles.is_empty());
    step_seconds(&mut state, 0.2, &InputState::default());
    assert_eq!(state.projectiles.len(), 1);
}

#[test]
fn test_falling_into_a_liquid_splashes_once() {
    let mut state = GameState::new();
    state.start_stage(super::level::StageId::WhatTheHeck, false);
    state.level.enemies.clear();
    let lava = state
        .level
        .hazards
        .iter()
        .find(|h| h.kind == super::level::HazardKind::Lava)
        .map(|h| h.rect);
    let Some(lava) = lava else {
        panic!("no lava");
    };
    state.player.pos = Vec2::new(lava.center().x, lava.y - PLAYER_HEIGHT + 4.0);
    state.step_fixed(FIXED_DT, &InputState::default());
    let splashes = |s: &GameState| s.events.iter().filter(|e| **e == GameEvent::Splash).count();
    assert_eq!(splashes(&state), 1);
    assert!(!state.effects.particles.is_empty());
}

#[test]
fn test_trumpet_lifts_jakob_only_while_it_blows() {
    use super::entities::{Trumpet, TrumpetState};
    let mut state = GameState::new();
    state.start_stage(super::level::StageId::Buttville, false);
    state.level.enemies.clear();
    let foot = state.level.trumpets[0].pos;
    state.player.pos = Vec2::new(foot.x - 13.0, foot.y - PLAYER_HEIGHT);
    let idle = InputState::default();
    while state.level.trumpets[0].state() != TrumpetState::Blowing {
        state.step_fixed(FIXED_DT, &idle);
        assert!(state.player.pos.y > foot.y - PLAYER_HEIGHT - 2.0);
    }
    assert!(state.events.contains(&GameEvent::TrumpetBlast));
    let mut highest = foot.y;
    while state.level.trumpets[0].state() == TrumpetState::Blowing {
        state.step_fixed(FIXED_DT, &idle);
        highest = highest.min(state.player.pos.y + PLAYER_HEIGHT);
    }
    let height = foot.y - highest;
    assert!(
        (Trumpet::REACH - 20.0..Trumpet::REACH + 60.0).contains(&height),
        "{height}"
    );
    step_seconds(&mut state, 0.9, &idle);
    assert!(state.player.on_ground);
}

#[test]
fn test_head_attack_prefers_an_enemy_in_reach_to_a_hook() {
    let mut state = GameState::new();
    state.start_stage(super::level::StageId::Buttville, false);
    let hook = state.level.whip_hooks[0].pos;
    let whip = InputState {
        whip_pressed: true,
        whip_held: true,
        ..Default::default()
    };
    // (enemy in reach, feet on the ground, Jakob strikes)
    for (with_enemy, on_ground, strikes) in [
        (true, true, true),
        (false, true, false),
        (true, false, false),
    ] {
        let mut state = state.clone();
        state.level.enemies.clear();
        state.player.pos = hook + Vec2::new(-60.0, 60.0);
        state.player.on_ground = on_ground;
        if with_enemy {
            let at = state.player.pos + Vec2::new(60.0, 0.0);
            let enemy = super::entities::Enemy::new(1, EnemyKind::LabMutant, at, at.x, at.x + 1.0);
            state.level.enemies.push(enemy);
        }
        state.step_fixed(FIXED_DT, &whip);
        assert_eq!(state.player.swing.is_none(), strikes);
        if strikes {
            let held = InputState {
                whip_pressed: false,
                ..whip
            };
            let full = state.level.enemies[0].hp;
            for _ in 0..12 {
                state.step_fixed(FIXED_DT, &held);
            }
            assert!(state.level.enemies[0].hp < full);
        }
    }
}

#[test]
fn test_dumpling_waits_at_the_crater_until_jakob_is_back() {
    let mut state = GameState::new();
    state.start_stage(super::level::StageId::ForPetesSake, false);
    state.level.enemies.clear();
    let edge = state.level.hazards[0].rect.x;
    let place = |s: &GameState| s.peter_puppy.as_ref().map_or(0.0, |d| d.pos.x);
    if let Some(dumpling) = &mut state.peter_puppy {
        dumpling.pos.x = edge - 200.0;
    }
    step_seconds(&mut state, 12.0, &InputState::default());
    assert!(!state.events.contains(&GameEvent::PeterMonster));
    let waiting = place(&state);
    assert!((edge - 80.0..edge).contains(&waiting), "{waiting}");
    state.player.pos.x = waiting - 60.0;
    step_seconds(&mut state, 0.3, &InputState::default());
    assert!(place(&state) > waiting + 5.0);
}

#[test]
fn test_falling_together_with_the_boss_counts_as_a_win() {
    let mut state = GameState::new();
    state.start_stage(super::level::StageId::NewJunkCity, false);
    state.level.enemies.clear();
    state.player.lives = 1;
    state.player.pos.x = state.level.boss_trigger_x + 10.0;
    state.step_fixed(FIXED_DT, &InputState::default());
    assert!(state.boss.active);
    let rest = state.boss.hp;
    assert!(state.boss.take_damage(rest));
    state.on_boss_damaged(true);
    state.player.health = 0;
    step_seconds(&mut state, 12.0, &InputState::default());
    assert_eq!(state.boss.phase, super::boss::BossPhase::Defeated);
    assert_eq!(state.screen, GameScreen::LevelClear);
}

#[test]
fn test_every_later_boss_has_an_attack_of_its_own() {
    use super::boss::BossAction;
    use super::entities::ProjectileKind;
    use super::level::StageId;
    for (stage, special) in [
        (StageId::WhatTheHeck, BossAction::PaperRain),
        (StageId::DownTheTubes, BossAction::Hop),
        (StageId::LevelFive, BossAction::SoupBombs),
        (StageId::Buttville, BossAction::Summon),
    ] {
        let mut state = GameState::new();
        state.start_stage(stage, false);
        state.level.enemies.clear();
        state.player.pos.x = state.level.boss_trigger_x + 60.0;
        state.boss.hp = state.boss.max_hp / 2;
        state.boss.phase = super::boss::BossPhase::Phase2;
        let (mut seen, mut papers, mut puddles, mut highest) = (Vec::new(), 0, 0, 0.0_f32);
        for _ in 0..25 * 120 {
            state.step_fixed(FIXED_DT, &InputState::default());
            state.player.health = 100;
            if seen.last() != Some(&state.boss.action) {
                seen.push(state.boss.action);
            }
            let count = |kind| state.projectiles.iter().filter(|p| p.kind == kind).count();
            papers = papers.max(count(ProjectileKind::Paper));
            puddles = puddles.max(count(ProjectileKind::Puddle));
            let lift = state.boss.floor_y - state.boss.bounds().bottom();
            highest = highest.max(lift);
        }
        assert!(seen.contains(&special), "{stage:?}: {seen:?}");
        let wasps = state.level.enemies.iter().filter(|e| e.alive).count();
        match special {
            BossAction::PaperRain => assert!(papers >= 6, "{papers}"),
            // Room enough for Jakob to run through below the duck.
            BossAction::Hop => assert!(highest > PLAYER_HEIGHT + 30.0, "{highest}"),
            BossAction::SoupBombs => assert!(puddles >= 2, "{puddles}"),
            _ => assert!((2..=3).contains(&wasps), "{wasps}"),
        }
        // Every hop ends, the boss comes back to the ground and to its other attacks.
        assert!(seen.contains(&BossAction::FlameDash) && seen.contains(&BossAction::SpitFish));
    }
}

#[test]
fn test_paternoster_carries_jakob_up_over_the_top_and_down_again() {
    let mut state = GameState::new();
    state.start_stage(super::level::StageId::WhatTheHeck, false);
    state.level.enemies.clear();
    state.projectiles.clear();
    let cabins = state.level.moving_platforms.iter().filter(|m| m.circles);
    assert!(cabins.count() >= 16);
    // A cabin that has just started on its way up.
    let first = state.level.moving_platforms[0].clone();
    state.player.pos = Vec2::new(first.pos.x + 29.0, first.pos.y - PLAYER_HEIGHT - 2.0);
    let (mut highest, mut furthest) = (f32::MAX, 0.0_f32);
    for _ in 0..10 * 120 {
        state.step_fixed(FIXED_DT, &InputState::default());
        highest = highest.min(state.player.pos.y + PLAYER_HEIGHT);
        furthest = furthest.max(state.player.pos.x);
    }
    assert!((highest - first.end.y).abs() < 6.0, "{highest}");
    assert!(furthest > first.end.x + 10.0, "{furthest}");
    assert_eq!(state.player.health, 100);
}

#[test]
fn test_toilet_flushes_jakob_under_the_tower_and_spits_him_out() {
    let mut state = GameState::new();
    state.start_stage(super::level::StageId::DownTheTubes, false);
    state.level.enemies.clear();
    let pipe = state.level.pipes[0].clone();
    let (outlet, _) = pipe.outlet();
    // Walking past is harmless, only a jump into the bowl counts.
    let foot = pipe.path[0].y + super::entities::FlushPipe::BOWL_HEIGHT;
    state.player.pos = Vec2::new(pipe.path[0].x - 60.0, foot - PLAYER_HEIGHT);
    let right = InputState {
        right: true,
        ..Default::default()
    };
    for _ in 0..70 {
        state.step_fixed(FIXED_DT, &right);
        assert!(state.player.pipe.is_none());
    }
    state.player.pos = Vec2::new(pipe.path[0].x - 13.0, foot - 130.0);
    state.player.vel = Vec2::zero();
    let mut inside = 0;
    for _ in 0..4 * 120 {
        state.step_fixed(FIXED_DT, &InputState::default());
        inside += state.player.pipe.is_some() as i32;
        if inside > 0 && state.player.pipe.is_none() {
            break;
        }
    }
    assert!(state.events.contains(&GameEvent::Flushed));
    assert!((80..240).contains(&inside), "{inside}");
    assert!((state.player.center().x - outlet.x).abs() < 3.0);
    assert!(state.player.vel.y < -400.0);
    assert_eq!(state.player.health, 100);
}

#[test]
fn test_vacuum_cleaner_counts_what_it_swallows_until_the_ride_ends() {
    let mut state = GameState::new();
    state.start_stage(super::level::StageId::LevelFive, false);
    state.player.pos = Vec2::new(4470.0, 780.0);
    let right = InputState {
        right: true,
        ..Default::default()
    };
    while state.player.pos.x < 4870.0 {
        state.step_fixed(FIXED_DT, &right);
    }
    assert!(state.player.on_hamster);
    assert_eq!(state.player.slurped, 3);
    let counts = state.effects.floating_texts.iter();
    assert_eq!(counts.filter(|t| t.text.contains("SCHLÜRF")).count(), 1);
    state.player.pos.x = 6850.0;
    state.step_fixed(FIXED_DT, &right);
    assert!(!state.player.on_hamster);
    assert_eq!(state.player.slurped, 0);
}

#[test]
fn test_a_lost_life_never_costs_more_than_a_good_quarter_of_the_level() {
    use super::level::StageId;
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
        let level = &state.level;
        let mut last = level.player_spawn.x;
        for checkpoint in &level.checkpoints {
            let at = checkpoint.bounds();
            // Between the docks there is no checkpoint, the submarine starts at the first one.
            let ride = level
                .submarine_docks
                .iter()
                .any(|d| d.enter && d.rect.x > last)
                && at.x > level.submarine_docks[1].rect.x;
            assert!(at.x > last, "{stage:?}: order at {}", at.x);
            assert!(ride || at.x - last < 2850.0, "{stage:?}: {last}..{}", at.x);
            // It stands free and on the ground.
            let below = Rect::new(at.x, at.bottom() + 1.0, at.w, 4.0);
            assert!(level.platforms.iter().any(|p| p.rect.intersects(below)));
            assert!(!level.platforms.iter().any(|p| p.rect.intersects(at)));
            assert!(!level
                .compactors
                .iter()
                .any(|c| (c.base_rect.x - at.x).abs() < 120.0));
            last = at.x;
        }
        let goal = level.boss_trigger_x.min(level.width);
        assert!(goal - last < 2850.0, "{stage:?}: {last}..{goal}");
    }
}

#[test]
fn test_life_lost_in_the_submarine_goes_on_at_the_last_air_station() {
    let mut state = GameState::new();
    state.start_stage(super::level::StageId::DownTheTubes, false);
    state.level.enemies.clear();
    state.player.lives = 3;
    state.player.in_submarine = true;
    let station = state.level.air_stations[2].rect.center();
    state.player.pos = station;
    state.step_fixed(FIXED_DT, &InputState::default());
    state.player.pos.x += 400.0;
    state.player.health = 0;
    sit_out_death(&mut state);
    assert_eq!(state.player.lives, 2);
    assert!(state.player.in_submarine);
    assert!(state.player.center().distance(station) < 5.0);
    assert!(state.player.sub_oxygen > 95.0);
    // Out of the water everything is as usual.
    state.player.in_submarine = false;
    state.player.health = 0;
    sit_out_death(&mut state);
    assert!(state.player.center().x < station.x - 400.0);
}

#[test]
fn test_shield_softens_hits_in_the_race() {
    use super::andy_asteroids::{AndyAsteroidsState, TunnelObject, TunnelObstacleKind};
    let slowed_for = |shield: i32| {
        let mut race = AndyAsteroidsState::new();
        race.shield_hp = shield;
        race.spawn_timer = 99.0;
        race.objects.push(TunnelObject {
            lane_x: race.jim_x,
            lane_y: race.jim_y,
            z: 0.05,
            radius: 0.19,
            kind: TunnelObstacleKind::Asteroid,
            alive: true,
        });
        race.step(FIXED_DT, &InputState::default(), &mut Vec::new());
        assert_eq!(race.shield_hp, (shield - 1).max(0));
        race.hit_stun_timer
    };
    assert!(slowed_for(1) > 0.0);
    assert!(slowed_for(0) > slowed_for(1) * 2.0);
}

#[test]
fn test_submarine_only_suffers_from_real_impacts() {
    let mut state = GameState::new();
    state.start_stage(super::level::StageId::DownTheTubes, false);
    state.level.enemies.clear();
    state.player.in_submarine = true;
    state.player.pos = Vec2::new(4640.0, 640.0);
    let up = InputState {
        up: true,
        ..Default::default()
    };
    step_seconds(&mut state, 3.0, &up);
    let after_impact = state.player.sub_hull;
    assert!(
        after_impact < 100.0,
        "hitting the ceiling at full speed has to hurt"
    );
    step_seconds(&mut state, 4.0, &up);
    assert_eq!(state.player.sub_hull, after_impact);
    assert!(state.player.health > 0);
}

#[test]
fn test_enemy_at_the_checkpoint_cannot_hurt_jakob_right_after_a_lost_life() {
    let mut state = GameState::new();
    state.start_stage(super::level::StageId::NewJunkCity, false);
    state.player.lives = 3;
    state.current_checkpoint = state.level.checkpoints[0].pos;
    state.player.health = 0;
    sit_out_death(&mut state);
    // The nastiest place: right on top of him, all the time.
    let mut dog = state.level.enemies[0].clone();
    dog.patrol_min_x = state.player.pos.x;
    dog.patrol_max_x = state.player.pos.x + 1.0;
    dog.pos = state.player.pos;
    dog.home_pos = dog.pos;
    state.level.enemies = vec![dog];
    let full = state.player.health;
    step_seconds(&mut state, 2.5, &InputState::default());
    assert_eq!(state.player.health, full);
}

#[test]
fn test_every_stage_has_a_sign_that_fits_the_narrow_screen() {
    for stage in super::level::StageId::ALL {
        if stage == super::level::StageId::Garden {
            continue;
        }
        let (kind, name) = stage.title_de().split_once(": ").expect("kind and name");
        assert!(!kind.is_empty() && !stage.motto().is_empty());
        // 8 pixels per letter on a screen of 480 pixels, with the frame around it.
        assert!(name.chars().count() as f32 * 8.0 * 1.8 < 430.0, "{name}");
        assert!(stage.motto().chars().count() as f32 * 8.0 * 0.9 < 430.0);
    }
}

#[test]
fn test_boss_entrance_shows_the_boss_once_and_nothing_can_happen_meanwhile() {
    use super::constants::{ENTRANCE_SECS, RETRO_4_3_WIDTH};
    use super::level::StageId;
    let boss_stages = StageId::ALL.into_iter().filter(|stage| {
        let mut state = GameState::new();
        state.start_stage(*stage, false);
        state.screen == GameScreen::Playing && state.level.boss_trigger_x < state.level.width
    });
    let mut seen = 0;
    for stage in boss_stages {
        seen += 1;
        let mut state = GameState::new();
        state.display.retro_4_3 = true;
        state.start_stage(stage, false);
        let entry = Vec2::new(
            state.level.boss_trigger_x + 4.0,
            state.boss.floor_y - PLAYER_HEIGHT,
        );
        state.player.pos = entry;
        let idle = InputState::default();
        while state.boss_entrance.is_none() {
            state.step_fixed(FIXED_DT, &idle);
        }
        let (at, clock, boss) = (state.player.pos, state.elapsed_time, state.boss.clone());
        state.drain_events();
        let run = InputState {
            right: true,
            ..InputState::default()
        };
        step_seconds(&mut state, ENTRANCE_SECS * 0.5, &run);
        assert_eq!(
            (state.player.pos, state.elapsed_time, &state.boss),
            (at, clock, &boss)
        );
        let view = state.camera.pos.x..state.camera.pos.x + RETRO_4_3_WIDTH;
        assert!(view.contains(&state.boss.bounds().x), "{stage:?}");
        assert!(view.contains(&state.boss.bounds().right()), "{stage:?}");
        assert!(state.drain_events().contains(&GameEvent::BossRoar));

        step_seconds(&mut state, ENTRANCE_SECS * 0.5 + 0.05, &idle);
        let view = state.camera.pos.x..state.camera.pos.x + RETRO_4_3_WIDTH;
        assert!(view.contains(&state.player.center().x), "{stage:?}");
        assert!(state.elapsed_time > clock);

        // After a lost life the fight goes on without it.
        state.player.health = 0;
        sit_out_death(&mut state);
        assert!(state.boss.active);
        state.player.pos = entry;
        let clock = state.elapsed_time;
        step_seconds(&mut state, 0.5, &idle);
        assert!(state.elapsed_time > clock + 0.45, "{stage:?}");
    }
    assert_eq!(seen, 6);
}

/// Waits until Jakob has fallen apart and goes on (or the game is over).
pub(super) fn sit_out_death(state: &mut GameState) {
    state.step_fixed(FIXED_DT, &InputState::default());
    while state.death_scene.is_some_and(|left| left > 0.0) {
        state.step_fixed(FIXED_DT, &InputState::default());
    }
}

#[test]
fn test_losing_a_life_is_shown_and_can_be_skipped() {
    use super::constants::{DEATH_SECS, IRIS_SECS};
    let jump = InputState {
        jump_pressed: true,
        ..InputState::default()
    };
    let steps = |input: &InputState| {
        let mut state = GameState::new();
        state.start_new_game();
        step_seconds(&mut state, 1.0, &InputState::default());
        state.player.pos.x += 300.0;
        let at = state.player.pos.x;
        let (lives, clock) = (state.player.lives, state.elapsed_time);
        state.player.health = 0;
        state.step_fixed(FIXED_DT, input);
        assert_eq!(state.player.lives, lives - 1);
        let mut count = 0;
        while state.death_scene.is_some() {
            assert_eq!(state.player.pos.x, at);
            state.step_fixed(FIXED_DT, input);
            count += 1;
        }
        assert!(state.elapsed_time < clock + 0.02);
        assert_eq!(state.player.lives, lives - 1);
        assert!(state.player.health > 0 && state.player.pos.x < at);
        count as f32 * FIXED_DT
    };
    let (watched, skipped) = (steps(&InputState::default()), steps(&jump));
    assert!((watched - DEATH_SECS).abs() < 0.05, "{watched}");
    assert!(skipped < 1.0 && skipped > IRIS_SECS, "{skipped}");
}

#[test]
fn test_loser_of_a_duel_round_is_eaten_before_it_goes_on() {
    use super::snot_a_problem::Meal;
    let meal_secs = |input: &InputState| {
        let mut state = GameState::new();
        state.start_stage(super::level::StageId::SnotAProblem, false);
        state.elapsed_time = 5.0;
        state.snot_duel.mucus_cord_hp = 0;
        let mut secs = 0.0;
        let mut clock = None;
        while state.snot_duel.round == 1 {
            state.step(FIXED_DT, input);
            secs += FIXED_DT;
            // Nobody loses time while the monster chews.
            let at = *clock.get_or_insert(state.elapsed_time);
            assert!(state.elapsed_time < at + 0.05);
            assert!(secs < 5.0);
        }
        let events = state.drain_events();
        assert!(events.contains(&GameEvent::EnemyDefeated));
        assert!(events.contains(&GameEvent::CompactorSlam));
        assert_eq!(state.snot_duel.meal, None);
        assert_eq!(state.snot_duel.mucus_cord_hp, 100);
        (secs, events.contains(&GameEvent::BossRoar))
    };
    let (watched, burped) = meal_secs(&InputState::default());
    assert!(watched > Meal::BURP_AT && burped);
    let shoot = InputState {
        shoot_pressed: true,
        ..InputState::default()
    };
    let (skipped, burped) = meal_secs(&shoot);
    assert!((Meal::FALL_SECS..1.0).contains(&skipped) && !burped);
}

#[test]
fn test_vibration_can_be_switched_off_and_stays_off() {
    use super::save::SaveData;
    assert!(GameState::new().save_data.settings.rumble);
    let mut state = GameState::new();
    state.screen = GameScreen::Settings;
    state.menu_cursor = 4;
    let right = InputState {
        right_pressed: true,
        ..InputState::default()
    };
    state.step(0.016, &right);
    let stored = SaveData::deserialize(&state.save_data.serialize());
    assert!(!stored.settings.rumble && state.save_dirty);
    // Files from before the setting existed.
    assert!(SaveData::deserialize("settings,1,80,50,0").settings.rumble);
    // Switching it on can be felt at once.
    state.drain_events();
    state.step(0.016, &right);
    assert!(state.save_data.settings.rumble);
    assert!(state
        .drain_events()
        .iter()
        .any(|event| event.rumble() > 0.0));
    assert!(GameEvent::PlayerDied.rumble() > GameEvent::PlayerHurt.rumble());
    assert_eq!(GameEvent::Jump.rumble(), 0.0);
}

#[test]
fn test_no_iris_stays_over_the_title_after_the_game() {
    let confirm = InputState {
        confirm_pressed: true,
        ..InputState::default()
    };
    let mut state = GameState::new();
    state.start_new_game();
    state.player.lives = 1;
    state.player.health = 0;
    sit_out_death(&mut state);
    assert_eq!(state.screen, GameScreen::GameOver);
    // Black behind the result.
    assert_eq!(state.death_scene, Some(0.0));
    state.boss_talk.left = 2.0;
    state.menu_cursor = 1;
    state.step(0.016, &confirm);
    assert_eq!(state.screen, GameScreen::Title);
    state.step(0.016, &InputState::default());
    assert_eq!(state.death_scene, None);
    assert_eq!(state.boss_talk.left, 0.0);
    assert_eq!(state.player.invuln_timer, 0.0);
}

#[test]
fn test_hydrants_toss_the_dumpling_harmlessly_and_jakob_high_up() {
    use super::entities::TrumpetState;
    let mut state = GameState::new();
    state.start_stage(super::level::StageId::ForPetesSake, false);
    state.level.enemies.clear();
    let hydrant = state.level.trumpets[0].pos;
    state.player.pos = Vec2::new(hydrant.x - 13.0, hydrant.y - PLAYER_HEIGHT);
    let dumpling = state.peter_puppy.as_mut().expect("dumpling");
    dumpling.pos.x = hydrant.x - 20.0;
    while state.level.trumpets[0].state() != TrumpetState::Blowing {
        state.peter_puppy.as_mut().expect("dumpling").pos.x = hydrant.x - 20.0;
        state.step_fixed(FIXED_DT, &InputState::default());
    }
    assert!(state.drain_events().contains(&GameEvent::Flushed));
    let (mut dumpling_top, mut jakob_top) = (f32::MAX, f32::MAX);
    while state.level.trumpets[0].state() == TrumpetState::Blowing {
        state.step_fixed(FIXED_DT, &InputState::default());
        let dumpling = state.peter_puppy.as_ref().expect("dumpling");
        assert_eq!(dumpling.monster_timer, 0.0);
        dumpling_top = dumpling_top.min(dumpling.pos.y);
        jakob_top = jakob_top.min(state.player.pos.y);
    }
    let floor = hydrant.y - 28.0;
    assert!((30.0..90.0).contains(&(floor - dumpling_top)));
    assert!(hydrant.y - jakob_top > 230.0);
}

#[test]
fn test_bosses_comment_on_the_fight() {
    use super::boss::BossKind;
    use super::boss_talk::lines;
    use super::constants::RETRO_4_3_WIDTH;
    for kind in [
        BossKind::Chuck,
        BossKind::EvilTheCat,
        BossKind::MechaFeline,
        BossKind::ProfessorChicken,
        BossKind::QueenSlugForAButt,
        BossKind::TuberKing,
    ] {
        for line in lines(kind) {
            assert!(line.chars().count() as f32 * 7.6 < RETRO_4_3_WIDTH * 0.6);
        }
    }
    let mut state = GameState::new();
    state.start_new_game();
    let [first, second, _, last, mocking] = lines(BossKind::Chuck);
    state.player.pos.x = state.level.boss_trigger_x + 4.0;
    state.player.pos.y = state.boss.floor_y - PLAYER_HEIGHT;
    state.player.invuln_timer = 99.0;
    let idle = InputState::default();
    step_seconds(&mut state, 0.3, &idle);
    state.boss_entrance = Some(0.0);
    // It speaks when the entrance is over.
    assert_eq!(state.boss_talk.left, 0.0);
    step_seconds(&mut state, 1.0, &idle);
    assert_eq!(state.boss_talk.line, first);
    step_seconds(&mut state, 3.0, &idle);
    assert_eq!(state.boss_talk.left, 0.0);
    state.player.invuln_timer = 0.0;
    state.damage_player(1, 1.0);
    assert_eq!(state.boss_talk.line, mocking);
    state.player.invuln_timer = 99.0;
    state.boss.take_damage(45);
    step_seconds(&mut state, 0.1, &idle);
    assert_eq!(state.boss_talk.line, second);
    state.boss.take_damage(9999);
    step_seconds(&mut state, 0.1, &idle);
    assert_eq!(state.boss_talk.line, last);
}

#[test]
fn test_duel_waits_for_the_sign_to_leave() {
    use super::constants::DUEL_SIGN_SECS;
    let mut state = GameState::new();
    state.start_stage(super::level::StageId::SnotAProblem, false);
    let before = state.snot_duel.clone();
    let kick = InputState {
        whip_pressed: true,
        right: true,
        ..InputState::default()
    };
    while state.elapsed_time < DUEL_SIGN_SECS - 0.05 {
        state.step(FIXED_DT, &kick);
    }
    assert_eq!(state.snot_duel, before);
    for _ in 0..60 {
        state.step(FIXED_DT, &kick);
    }
    assert!(state.snot_duel.jim_x > before.jim_x);
}

/// Level ground without anybody on it, Jakob standing at its left.
fn empty_range() -> GameState {
    let mut state = GameState::new();
    state.start_new_game();
    state.level.enemies.clear();
    state.level.platforms.truncate(1);
    state.level.platforms[0].rect = Rect::new(0.0, 500.0, 2000.0, 100.0);
    state.level.hazards.clear();
    state.hills.clear();
    state.level.pickups.clear();
    state.player.pos = Vec2::new(300.0, 500.0 - PLAYER_HEIGHT);
    step_seconds(&mut state, 0.2, &InputState::default());
    // Only the gadgets, no plasma in between.
    state.player.plasma_ammo = 0.0;
    state
}

#[test]
fn test_every_level_hides_both_gadgets() {
    use super::gadgets::Gadget;
    for stage in super::level::StageId::ALL {
        let mut state = GameState::new();
        state.start_stage(stage, false);
        if state.screen != GameScreen::Playing {
            continue;
        }
        for gadget in [Gadget::Dentures, Gadget::Sock] {
            let kind = PickupKind::Gadget(gadget);
            assert!(
                state.level.pickups.iter().any(|pickup| pickup.kind == kind),
                "{stage:?} {gadget:?}"
            );
        }
    }
}

#[test]
fn test_gadgets_fly_along_with_the_plasma_until_used_up() {
    use super::gadgets::Gadget;
    let mut state = empty_range();
    let at = state.player.center();
    for gadget in [Gadget::Sock, Gadget::Dentures, Gadget::Dentures] {
        state
            .level
            .pickups
            .push(Pickup::new(at, PickupKind::Gadget(gadget), 0.0));
    }
    state.step_fixed(FIXED_DT, &InputState::default());
    // The dentures push the sock out, the second set adds to the first.
    let supply = Gadget::Dentures.supply() * 2;
    assert_eq!(state.player.gadget, Some((Gadget::Dentures, supply)));
    state.player.gadget = Some((Gadget::Dentures, 2));
    state.player.plasma_ammo = 100.0;
    let shoot = InputState {
        shoot_held: true,
        ..InputState::default()
    };
    let mut fired = [0, 0];
    for _ in 0..240 {
        state.step_fixed(FIXED_DT, &shoot);
        for event in state.drain_events() {
            fired[0] += u32::from(event == GameEvent::PlasmaFired);
            fired[1] += u32::from(event == GameEvent::DenturesWound);
        }
    }
    // As much plasma as without them.
    assert!(fired[0] >= 14, "{fired:?}");
    assert_eq!(fired[1], 2);
    assert_eq!(state.player.gadget, None);
}

#[test]
fn test_dentures_hop_along_and_turn_round_at_walls() {
    use super::gadgets::Gadget;
    let mut state = empty_range();
    let mut wall = state.level.platforms[0].clone();
    wall.rect = Rect::new(700.0, 300.0, 60.0, 200.0);
    state.level.platforms.push(wall);
    state.player.gadget = Some((Gadget::Dentures, 1));
    let shoot = InputState {
        shoot_pressed: true,
        ..InputState::default()
    };
    state.step_fixed(FIXED_DT, &shoot);
    let (mut furthest, mut last, mut hops) = (0.0_f32, 0.0, 0);
    let mut rising = false;
    while let Some(teeth) = state.projectiles.first() {
        assert!(
            teeth.pos.y + teeth.radius <= 501.0,
            "stays above the ground"
        );
        assert!(teeth.pos.x < 710.0, "stays out of the wall");
        furthest = furthest.max(teeth.pos.x);
        last = teeth.pos.x;
        hops += u32::from(teeth.vel.y < 0.0 && !rising);
        rising = teeth.vel.y < 0.0;
        state.step_fixed(FIXED_DT, &InputState::default());
    }
    assert!(
        furthest > 670.0 && last < furthest - 150.0,
        "{furthest} {last}"
    );
    assert!(hops > 3, "{hops}");
}

#[test]
fn test_dentures_bite_several_times_and_the_sock_comes_back() {
    use super::entities::{Enemy, EnemyKind};
    use super::gadgets::Gadget;
    use super::ProjectileKind;
    let shoot = InputState {
        shoot_pressed: true,
        ..InputState::default()
    };
    let mut state = empty_range();
    let mut target = Enemy::new(1, EnemyKind::LabMutant, Vec2::new(520.0, 0.0), 520.0, 520.0);
    target.pos.y = 500.0 - target.size.y;
    target.home_pos = target.pos;
    target.hp = 50;
    state.level.enemies.push(target);
    state.player.gadget = Some((Gadget::Sock, 1));
    state.player.invuln_timer = 99.0;
    state.step_fixed(FIXED_DT, &shoot);
    assert_eq!(state.player.gadget, None);
    let idle = InputState::default();
    let mut hits = 0;
    let mut hp = 50;
    while !state.projectiles.is_empty() {
        state.step_fixed(FIXED_DT, &idle);
        state.projectiles.retain(|shot| shot.from_player);
        hits += u32::from(state.level.enemies[0].hp < hp);
        hp = state.level.enemies[0].hp;
    }
    // Once on the way out and once on the way back, then Jakob has caught it.
    assert_eq!(hits, 2);
    assert_eq!(state.player.gadget, Some((Gadget::Sock, 1)));

    state.player.gadget = Some((Gadget::Dentures, 1));
    state.step_fixed(FIXED_DT, &shoot);
    let hp = state.level.enemies[0].hp;
    step_seconds(&mut state, 1.2, &idle);
    assert!(state.level.enemies[0].hp < hp);
    assert!(state
        .projectiles
        .iter()
        .any(|shot| shot.kind == ProjectileKind::Dentures && shot.vel.x < 0.0));
}

#[test]
fn test_three_golden_gnomes_hide_in_every_level() {
    use super::gnomes::{live_in, PER_STAGE, TOTAL};
    let mut total = 0;
    for stage in super::level::StageId::ALL {
        let mut state = GameState::new();
        state.start_stage(stage, false);
        assert_eq!(live_in(stage), state.screen == GameScreen::Playing);
        if !live_in(stage) {
            continue;
        }
        let mut gnomes: Vec<_> = state
            .level
            .pickups
            .iter()
            .filter(|loot| matches!(loot.kind, PickupKind::Gnome(_)))
            .map(|loot| loot.pos)
            .collect();
        assert_eq!(gnomes.len(), PER_STAGE, "{stage:?}");
        gnomes.sort_by(|a, b| a.x.total_cmp(&b.x));
        assert!(gnomes.windows(2).all(|pair| pair[1].x - pair[0].x > 300.0));
        for gnome in &gnomes {
            let body = super::math::Rect::from_center(*gnome, 40.0, 60.0);
            let rock = state.level.platforms.iter().map(|p| p.rect);
            let danger = state.level.hazards.iter().map(|h| h.rect);
            let mut all = rock.chain(danger);
            assert!(!all.any(|r| r.intersects(body)), "{stage:?}: {gnome:?}");
        }
        for loot in &state.level.pickups {
            let away = |g: &Vec2| *g == loot.pos || g.distance(loot.pos) > 100.0;
            assert!(gnomes.iter().all(away), "{stage:?}: {:?}", loot.pos);
        }
        total += gnomes.len() as u32;
    }
    assert_eq!(total, TOTAL);
}

#[test]
fn test_gnomes_are_saved_and_unlock_rewards() {
    use super::gadgets::Gadget;
    use super::gnomes::{live_in, FOR_BIG_HEAD, TOTAL};
    use super::level::StageId;
    use super::save::SaveData;
    let mut state = GameState::new();
    state.start_new_game();
    let gnome = state
        .level
        .pickups
        .iter()
        .find(|loot| loot.kind == PickupKind::Gnome(1))
        .expect("gnome")
        .pos;
    state.level.enemies.clear();
    state.save_dirty = false;
    state.player.pos = gnome;
    state.step_fixed(FIXED_DT, &InputState::default());
    assert!(state.save_dirty && state.save_data.has_gnome(StageId::NewJunkCity, 1));
    let stored = SaveData::deserialize(&state.save_data.serialize());
    assert_eq!(stored.gnomes, state.save_data.gnomes);
    // The same one does not count twice.
    let score = state.score;
    state.collect_gnome(1, gnome);
    assert_eq!(state.save_data.gnomes_found(), 1);
    assert_eq!(state.score, score + 100);

    for stage in StageId::ALL.into_iter().filter(|stage| live_in(*stage)) {
        for index in 0..3 {
            state.current_stage = stage;
            state.collect_gnome(index, gnome);
            let found = state.save_data.gnomes_found();
            assert_eq!(state.save_data.wears_big_head(), found >= FOR_BIG_HEAD);
            assert_eq!(state.save_data.has_endless_gadgets(), found >= TOTAL);
        }
    }
    assert!(state.save_data.has_endless_gadgets());
    state.player.gadget = Some((Gadget::Sock, 1));
    state.player.gadget_cooldown = 0.0;
    state.try_fire_gadget();
    assert_eq!(state.player.gadget, Some((Gadget::Sock, 1)));
}
