//! Engine-independent game state, fixed-timestep simulation loop, physics, combat, and AI.

pub mod boss;
pub mod camera;
pub mod constants;
pub mod effects;
pub mod entities;
pub mod level;
pub mod math;
pub mod player;

#[cfg(test)]
mod tests;

use boss::{BossPhase, BossStepSignal, ChuckBoss, CowOrbitFinale};
use camera::GameCamera;
use constants::{
    AIR_ACCEL, AIR_DECEL, APEX_GRAVITY_MULT, APEX_VEL_THRESHOLD, CORNER_CORRECTION_PX, COYOTE_TIME,
    DROP_THROUGH_TIME, FALL_GRAVITY, FIXED_DT, GROUND_ACCEL, GROUND_DECEL, HELI_MAX_FALL_SPEED,
    JUMP_BUFFER_TIME, JUMP_VELOCITY, MAX_FALL_SPEED, MAX_FRAME_DT, MAX_SUPER_HEALTH, MEGA_COOLDOWN,
    MEGA_DAMAGE, MEGA_SPEED, PLASMA_COOLDOWN, PLASMA_DAMAGE, PLASMA_MAX, PLASMA_REGEN_CAP,
    PLASMA_REGEN_PER_SEC, PLASMA_SPEED, PLAYER_CROUCH_SPEED_MULT, PLAYER_HEIGHT, PLAYER_RUN_SPEED,
    PLAYER_WIDTH, RETRO_4_3_WIDTH, RISE_GRAVITY, TIRE_BOUNCE_VEL, TIRE_SUPER_BOUNCE_VEL,
    UI_CHECKPOINT_HIT, UI_COW_LAUNCHED, UI_GROOVY, VARIABLE_JUMP_CUT, VIRTUAL_WIDTH, WHIP_COOLDOWN,
    WHIP_DAMAGE, WHIP_DURATION, WHIP_SWING_COOLDOWN, WHIP_SWING_DAMPING, WHIP_SWING_GRAVITY,
    WHIP_SWING_LATCH_RADIUS, WHIP_SWING_PUMP,
};
use effects::{EffectsState, ParticleKind};
use entities::{EnemyKind, PickupKind, Projectile, ProjectileKind};
use level::{LevelData, PlatformKind};
use math::{approach, Rect, Vec2};
use player::{Facing, Player, WhipSwing};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameScreen {
    Title,
    Controls,
    Playing,
    Paused,
    LevelClear,
    GameOver,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameEvent {
    PlasmaFired,
    MegaFired,
    WhipCrack,
    WhipLatch,
    Jump,
    HelicopterLoop,
    TireBounce,
    EnemyHit,
    EnemyDefeated,
    PlayerHurt,
    PlayerDied,
    PickupCollected,
    CheckpointActivated,
    CowLaunched,
    CompactorSlam,
    BossRoar,
    BossHit,
    BossDefeated,
    CowOrbitLanded,
    MenuMove,
    MenuSelect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DisplaySettings {
    pub is_fullscreen: bool,
    pub retro_4_3: bool,
    pub crt_scanlines: bool,
    pub muted: bool,
}

impl DisplaySettings {
    pub fn toggle_fullscreen(&mut self) -> bool {
        self.is_fullscreen = !self.is_fullscreen;
        self.is_fullscreen
    }

    pub fn toggle_retro_4_3(&mut self) -> bool {
        self.retro_4_3 = !self.retro_4_3;
        self.retro_4_3
    }

    pub fn toggle_crt_scanlines(&mut self) -> bool {
        self.crt_scanlines = !self.crt_scanlines;
        self.crt_scanlines
    }

    pub fn toggle_muted(&mut self) -> bool {
        self.muted = !self.muted;
        self.muted
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct InputState {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub up_pressed: bool,
    pub down_pressed: bool,
    pub jump_held: bool,
    pub jump_pressed: bool,
    pub jump_released: bool,
    pub shoot_held: bool,
    pub shoot_pressed: bool,
    pub mega_pressed: bool,
    pub whip_pressed: bool,
    pub pause_pressed: bool,
    pub confirm_pressed: bool,
    pub restart_pressed: bool,
}

impl InputState {
    fn merge_latched(&mut self, other: &Self) {
        self.up_pressed |= other.up_pressed;
        self.down_pressed |= other.down_pressed;
        self.jump_pressed |= other.jump_pressed;
        self.jump_released |= other.jump_released;
        self.shoot_pressed |= other.shoot_pressed;
        self.mega_pressed |= other.mega_pressed;
        self.whip_pressed |= other.whip_pressed;
        self.pause_pressed |= other.pause_pressed;
        self.confirm_pressed |= other.confirm_pressed;
        self.restart_pressed |= other.restart_pressed;
    }

    fn consume_edges(&mut self) {
        self.up_pressed = false;
        self.down_pressed = false;
        self.jump_pressed = false;
        self.jump_released = false;
        self.shoot_pressed = false;
        self.mega_pressed = false;
        self.whip_pressed = false;
        self.pause_pressed = false;
        self.confirm_pressed = false;
        self.restart_pressed = false;
    }
}

#[derive(Debug, Clone)]
pub struct GameState {
    pub screen: GameScreen,
    pub display: DisplaySettings,
    pub level: LevelData,
    pub player: Player,
    pub boss: ChuckBoss,
    pub cow_finale: CowOrbitFinale,
    pub camera: GameCamera,
    pub effects: EffectsState,
    pub projectiles: Vec<Projectile>,
    pub events: Vec<GameEvent>,
    pub score: u32,
    pub elapsed_time: f32,
    pub enemies_defeated: u32,
    pub cow_launched: bool,
    pub current_checkpoint: Vec2,
    pub boss_arena_locked: bool,
    pub menu_cursor: usize,
    pub should_exit: bool,
    pub request_fullscreen_toggle: bool,
    pub sim_time: f32,
    accumulator: f32,
    latched_input: InputState,
    heli_sfx_timer: f32,
}

impl GameState {
    pub fn new() -> Self {
        let level = LevelData::build_new_junk_city();
        let player = Player::new(level.player_spawn);
        let boss = level.initial_boss.clone();
        let camera = GameCamera::new(player.center());
        let current_checkpoint = level.player_spawn;
        Self {
            screen: GameScreen::Title,
            display: DisplaySettings::default(),
            level,
            player,
            boss,
            cow_finale: CowOrbitFinale::new(),
            camera,
            effects: EffectsState::new(),
            projectiles: Vec::new(),
            events: Vec::new(),
            score: 0,
            elapsed_time: 0.0,
            enemies_defeated: 0,
            cow_launched: false,
            current_checkpoint,
            boss_arena_locked: false,
            menu_cursor: 0,
            should_exit: false,
            request_fullscreen_toggle: false,
            sim_time: 0.0,
            accumulator: 0.0,
            latched_input: InputState::default(),
            heli_sfx_timer: 0.0,
        }
    }

    /// Resets New Junk City and begins active gameplay.
    pub fn start_new_game(&mut self) {
        self.reset_level();
        self.screen = GameScreen::Playing;
    }

    pub fn reset_level(&mut self) {
        self.level = LevelData::build_new_junk_city();
        self.player = Player::new(self.level.player_spawn);
        self.boss = self.level.initial_boss.clone();
        self.cow_finale = CowOrbitFinale::new();
        self.camera = GameCamera::new(self.player.center());
        self.effects = EffectsState::new();
        self.projectiles.clear();
        self.score = 0;
        self.elapsed_time = 0.0;
        self.enemies_defeated = 0;
        self.cow_launched = false;
        self.current_checkpoint = self.level.player_spawn;
        self.boss_arena_locked = false;
        self.menu_cursor = 0;
        self.accumulator = 0.0;
        self.latched_input = InputState::default();
        self.heli_sfx_timer = 0.0;
    }

    pub fn drain_events(&mut self) -> Vec<GameEvent> {
        std::mem::take(&mut self.events)
    }

    pub fn current_zone(&self) -> u8 {
        let x = self.player.pos.x;
        if x < 1900.0 {
            1
        } else if x < 3960.0 {
            2
        } else if x < 5720.0 {
            3
        } else if x < 8480.0 {
            4
        } else {
            5
        }
    }

    /// Advances menus or fixed-timestep gameplay using `dt` in seconds.
    pub fn step(&mut self, dt: f32, input: &InputState) {
        let clamped_dt = dt.clamp(0.0, MAX_FRAME_DT);

        match self.screen {
            GameScreen::Title => self.step_title_menu(input),
            GameScreen::Controls => self.step_controls_screen(input),
            GameScreen::Paused => self.step_pause_menu(input),
            GameScreen::GameOver | GameScreen::LevelClear => self.step_end_screen(input),
            GameScreen::Playing => {
                if input.pause_pressed {
                    self.screen = GameScreen::Paused;
                    self.menu_cursor = 0;
                    self.events.push(GameEvent::MenuSelect);
                    return;
                }
                if input.restart_pressed {
                    self.start_new_game();
                    self.events.push(GameEvent::MenuSelect);
                    return;
                }

                self.latched_input.merge_latched(input);
                self.accumulator += clamped_dt;

                while self.accumulator >= FIXED_DT {
                    let mut step_input = *input;
                    step_input.merge_latched(&self.latched_input);
                    self.latched_input.consume_edges();
                    self.step_fixed(FIXED_DT, &step_input);
                    self.accumulator -= FIXED_DT;
                    if self.screen != GameScreen::Playing {
                        break;
                    }
                }
            }
        }
    }

    fn step_title_menu(&mut self, input: &InputState) {
        const ITEM_COUNT: usize = 4;
        if input.up_pressed {
            self.menu_cursor = (self.menu_cursor + ITEM_COUNT - 1) % ITEM_COUNT;
            self.events.push(GameEvent::MenuMove);
        }
        if input.down_pressed {
            self.menu_cursor = (self.menu_cursor + 1) % ITEM_COUNT;
            self.events.push(GameEvent::MenuMove);
        }
        if input.pause_pressed {
            self.should_exit = true;
            return;
        }
        if input.confirm_pressed {
            self.events.push(GameEvent::MenuSelect);
            match self.menu_cursor {
                0 => self.start_new_game(),
                1 => self.screen = GameScreen::Controls,
                2 => self.request_fullscreen_toggle = true,
                _ => self.should_exit = true,
            }
        }
    }

    fn step_controls_screen(&mut self, input: &InputState) {
        if input.pause_pressed || input.confirm_pressed {
            self.screen = GameScreen::Title;
            self.events.push(GameEvent::MenuSelect);
        }
    }

    fn step_pause_menu(&mut self, input: &InputState) {
        const ITEM_COUNT: usize = 5;
        if input.pause_pressed {
            self.screen = GameScreen::Playing;
            self.events.push(GameEvent::MenuSelect);
            return;
        }
        if input.up_pressed {
            self.menu_cursor = (self.menu_cursor + ITEM_COUNT - 1) % ITEM_COUNT;
            self.events.push(GameEvent::MenuMove);
        }
        if input.down_pressed {
            self.menu_cursor = (self.menu_cursor + 1) % ITEM_COUNT;
            self.events.push(GameEvent::MenuMove);
        }
        if input.confirm_pressed {
            self.events.push(GameEvent::MenuSelect);
            match self.menu_cursor {
                0 => self.screen = GameScreen::Playing,
                1 => self.start_new_game(),
                2 => self.request_fullscreen_toggle = true,
                3 => {
                    self.display.toggle_muted();
                }
                _ => {
                    self.screen = GameScreen::Title;
                    self.menu_cursor = 0;
                }
            }
        }
    }

    fn step_end_screen(&mut self, input: &InputState) {
        const ITEM_COUNT: usize = 2;
        if input.up_pressed || input.down_pressed {
            self.menu_cursor = (self.menu_cursor + 1) % ITEM_COUNT;
            self.events.push(GameEvent::MenuMove);
        }
        if input.restart_pressed {
            self.start_new_game();
            self.events.push(GameEvent::MenuSelect);
            return;
        }
        if input.confirm_pressed {
            self.events.push(GameEvent::MenuSelect);
            if self.menu_cursor == 0 {
                self.start_new_game();
            } else {
                self.screen = GameScreen::Title;
                self.menu_cursor = 0;
            }
        }
    }

    /// Executes one deterministic fixed-timestep simulation tick (`FIXED_DT`).
    pub fn step_fixed(&mut self, dt: f32, input: &InputState) {
        self.sim_time += dt;

        // Tick camera & transient effects even during brief hit-stop freezes.
        let world_bounds = Rect::new(0.0, 0.0, self.level.width, self.level.height);
        self.effects.update(dt);
        self.camera.view_size.x = if self.display.retro_4_3 {
            RETRO_4_3_WIDTH
        } else {
            VIRTUAL_WIDTH
        };
        self.camera
            .update(self.player.center(), self.player.facing, world_bounds, dt);

        if self.effects.hit_stop_timer > 0.0 {
            self.effects.hit_stop_timer = (self.effects.hit_stop_timer - dt).max(0.0);
            return;
        }

        if self.boss.phase != BossPhase::Defeated {
            self.elapsed_time += dt;
        }

        self.update_moving_platforms_and_compactors(dt);
        self.update_player(dt, input);
        self.update_cow_catapult(dt);
        self.update_pickups_and_checkpoints(dt);
        self.update_projectiles(dt);
        self.update_enemies(dt);
        self.update_boss_and_finale(dt);
        self.handle_player_death_check();
    }

    fn update_moving_platforms_and_compactors(&mut self, dt: f32) {
        let player_box = self.player.hitbox();
        for plat in &mut self.level.moving_platforms {
            plat.update(dt);
            // Carry player if standing cleanly on top of this moving platform.
            let prev_rect = Rect::new(plat.prev_pos.x, plat.prev_pos.y, plat.size.x, plat.size.y);
            let on_top = self.player.on_ground
                && self.player.swing.is_none()
                && player_box.right() > prev_rect.x + 2.0
                && player_box.x < prev_rect.right() - 2.0
                && (player_box.bottom() - prev_rect.y).abs() <= 4.5;
            if on_top {
                self.player.pos += plat.delta();
            }
        }

        for tire in &mut self.level.tire_stacks {
            tire.compression = approach(tire.compression, 0.0, 4.5 * dt);
        }

        for comp in &mut self.level.compactors {
            if comp.update(dt) && (comp.base_rect.x - self.player.pos.x).abs() < 640.0 {
                self.events.push(GameEvent::CompactorSlam);
                self.camera.add_trauma(0.22);
                self.effects.spawn_burst(
                    Vec2::new(comp.base_rect.center().x, comp.head_y + comp.base_rect.h),
                    8,
                    ParticleKind::Dust,
                    [180, 175, 165],
                    (40.0, 130.0),
                    0.38,
                    280.0,
                );
            }
        }
    }

    fn update_player(&mut self, dt: f32, input: &InputState) {
        let move_x: i8 = (input.right as i8) - (input.left as i8);
        let move_y: i8 = (input.down as i8) - (input.up as i8);

        // Decrement timers & regenerate plasma up to 100.
        self.player.shoot_cooldown = (self.player.shoot_cooldown - dt).max(0.0);
        self.player.mega_cooldown = (self.player.mega_cooldown - dt).max(0.0);
        self.player.whip_cooldown = (self.player.whip_cooldown - dt).max(0.0);
        self.player.swing_cooldown = (self.player.swing_cooldown - dt).max(0.0);
        self.player.drop_through_timer = (self.player.drop_through_timer - dt).max(0.0);
        self.player.invuln_timer = (self.player.invuln_timer - dt).max(0.0);
        self.player.hurt_timer = (self.player.hurt_timer - dt).max(0.0);
        self.player.muzzle_flash_timer = (self.player.muzzle_flash_timer - dt).max(0.0);

        if (self.player.plasma_ammo as i32) < PLASMA_REGEN_CAP {
            self.player.plasma_ammo =
                (self.player.plasma_ammo + PLASMA_REGEN_PER_SEC * dt).min(PLASMA_REGEN_CAP as f32);
        }

        if move_x > 0 {
            self.player.facing = Facing::Right;
        } else if move_x < 0 {
            self.player.facing = Facing::Left;
        }
        self.player.aim_dir =
            Player::resolve_aim_dir(move_x, move_y, self.player.on_ground, self.player.facing);

        // Update hook highlights when player is near an overhead WhipHook.
        let p_center = self.player.center();
        for hook in &mut self.level.whip_hooks {
            let d = p_center.distance(hook.pos);
            hook.active_highlight = if d <= WHIP_SWING_LATCH_RADIUS {
                1.0 - (d / WHIP_SWING_LATCH_RADIUS) * 0.4
            } else {
                0.0
            };
        }

        // Whip strike OR Hook Latch!
        if input.whip_pressed && self.player.hurt_timer <= 0.0 {
            if self.player.swing.is_some() {
                self.release_whip_swing(false);
            } else if !self.player.on_ground
                && self.player.swing_cooldown <= 0.0
                && self.try_latch_whip_hook()
            {
                self.events.push(GameEvent::WhipLatch);
            } else if self.player.whip_cooldown <= 0.0 {
                self.player.whip_timer = WHIP_DURATION;
                self.player.whip_cooldown = WHIP_COOLDOWN;
                self.player.whip_hit_used = false;
                self.events.push(GameEvent::WhipCrack);
            }
        }

        if self.player.whip_timer > 0.0 {
            self.player.whip_timer = (self.player.whip_timer - dt).max(0.0);
            self.resolve_whip_attack_hits();
        }

        // Blaster & Mega Plasma firing (allowed while running, jumping, crouching, or swinging).
        if (input.shoot_held || input.shoot_pressed) && self.player.hurt_timer <= 0.0 {
            self.try_fire_plasma();
        }
        if input.mega_pressed && self.player.hurt_timer <= 0.0 {
            self.try_fire_mega_plasma();
        }

        // Movement: either Whip-Swing Pendulum OR standard Platformer Physics.
        if self.player.swing.is_some() {
            self.update_whip_swing_physics(dt, move_x, input);
        } else {
            self.update_platformer_physics(dt, move_x, move_y, input);
        }

        self.check_environmental_interactions();
        self.player.update_visual_state(dt);
    }

    fn try_latch_whip_hook(&mut self) -> bool {
        let p_center = self.player.center();
        let mut best: Option<(usize, f32)> = None;
        for (idx, hook) in self.level.whip_hooks.iter().enumerate() {
            let dist = p_center.distance(hook.pos);
            if dist <= WHIP_SWING_LATCH_RADIUS && hook.pos.y <= p_center.y + 36.0 {
                match best {
                    None => best = Some((idx, dist)),
                    Some((_, best_dist)) if dist < best_dist => best = Some((idx, dist)),
                    _ => {}
                }
            }
        }

        if let Some((hook_idx, dist)) = best {
            let hook_pos = self.level.whip_hooks[hook_idx].pos;
            let rope_len = dist.clamp(46.0, 94.0);
            let rel = p_center - hook_pos;
            let angle = rel.x.atan2(rel.y).clamp(-1.35, 1.35);
            let tangential_vel = self.player.vel.x * angle.cos() - self.player.vel.y * angle.sin();
            let angular_vel = (tangential_vel / rope_len).clamp(-6.0, 6.0);
            self.player.swing = Some(WhipSwing {
                hook_index: hook_idx,
                rope_len,
                angle,
                angular_vel,
            });
            self.player.helicopter_active = false;
            self.player.crouching = false;
            self.player.whip_timer = 0.0;
            true
        } else {
            false
        }
    }

    fn release_whip_swing(&mut self, with_jump_boost: bool) {
        if let Some(swing) = self.player.swing.take() {
            let vx = swing.angular_vel * swing.rope_len * swing.angle.cos();
            let vy = -swing.angular_vel * swing.rope_len * swing.angle.sin();
            self.player.vel.x = (vx * 1.15).clamp(-360.0, 360.0);
            self.player.vel.y = if with_jump_boost {
                (vy.min(-180.0) - 210.0).max(JUMP_VELOCITY * 1.05)
            } else {
                vy.min(120.0)
            };
            self.player.swing_cooldown = WHIP_SWING_COOLDOWN;
            if with_jump_boost {
                self.player.scale_x = 0.78;
                self.player.scale_y = 1.25;
                self.events.push(GameEvent::Jump);
            }
        }
    }

    fn update_whip_swing_physics(&mut self, dt: f32, move_x: i8, input: &InputState) {
        if input.jump_pressed {
            self.release_whip_swing(true);
            return;
        }
        if let Some(mut swing) = self.player.swing {
            let hook_pos = self.level.whip_hooks[swing.hook_index].pos;
            let angular_acc = -(WHIP_SWING_GRAVITY / swing.rope_len) * swing.angle.sin()
                + (move_x as f32) * WHIP_SWING_PUMP;
            swing.angular_vel = (swing.angular_vel + angular_acc * dt) * WHIP_SWING_DAMPING;
            swing.angular_vel = swing.angular_vel.clamp(-6.5, 6.5);
            swing.angle = (swing.angle + swing.angular_vel * dt).clamp(-1.45, 1.45);

            let target_center = Vec2::new(
                hook_pos.x + swing.rope_len * swing.angle.sin(),
                hook_pos.y + swing.rope_len * swing.angle.cos(),
            );
            self.player.pos = Vec2::new(
                target_center.x - PLAYER_WIDTH * 0.5,
                target_center.y - PLAYER_HEIGHT * 0.5,
            );
            self.player.vel = Vec2::new(
                swing.angular_vel * swing.rope_len * swing.angle.cos(),
                -swing.angular_vel * swing.rope_len * swing.angle.sin(),
            );
            self.player.swing = Some(swing);
        }
    }

    fn update_platformer_physics(&mut self, dt: f32, move_x: i8, move_y: i8, input: &InputState) {
        // Crouching on ground & dropping through one-way platforms (Down + Jump).
        self.player.crouching = self.player.on_ground && move_y > 0;
        if self.player.on_ground && move_y > 0 && input.jump_pressed && self.standing_on_one_way() {
            self.player.drop_through_timer = DROP_THROUGH_TIME;
            self.player.on_ground = false;
            self.player.crouching = false;
            self.player.coyote_timer = 0.0;
            self.player.jump_buffer_timer = 0.0;
            self.player.pos.y += 2.0;
        } else {
            // Coyote time & jump buffering.
            if self.player.on_ground {
                self.player.coyote_timer = COYOTE_TIME;
                self.player.helicopter_active = false;
            } else {
                self.player.coyote_timer = (self.player.coyote_timer - dt).max(0.0);
            }

            if input.jump_pressed {
                self.player.jump_buffer_timer = JUMP_BUFFER_TIME;
            } else {
                self.player.jump_buffer_timer = (self.player.jump_buffer_timer - dt).max(0.0);
            }

            if self.player.jump_buffer_timer > 0.0
                && self.player.coyote_timer > 0.0
                && self.player.hurt_timer <= 0.0
            {
                self.player.vel.y = JUMP_VELOCITY;
                self.player.on_ground = false;
                self.player.crouching = false;
                self.player.coyote_timer = 0.0;
                self.player.jump_buffer_timer = 0.0;
                self.player.scale_x = 0.76;
                self.player.scale_y = 1.28;
                self.effects.spawn_burst(
                    Vec2::new(self.player.center().x, self.player.hitbox().bottom()),
                    5,
                    ParticleKind::Dust,
                    [200, 195, 185],
                    (35.0, 95.0),
                    0.26,
                    180.0,
                );
                self.events.push(GameEvent::Jump);
            }
        }

        // Variable jump cut when releasing Jump early while ascending.
        if input.jump_released && self.player.vel.y < 0.0 {
            self.player.vel.y *= VARIABLE_JUMP_CUT;
        }

        // Horizontal accel/decel.
        if self.player.hurt_timer <= 0.0 {
            let speed_mult = if self.player.crouching {
                PLAYER_CROUCH_SPEED_MULT
            } else {
                1.0
            };
            let target_vx = (move_x as f32) * PLAYER_RUN_SPEED * speed_mult;
            let accel = match (self.player.on_ground, move_x != 0) {
                (true, true) => GROUND_ACCEL,
                (true, false) => GROUND_DECEL,
                (false, true) => AIR_ACCEL,
                (false, false) => AIR_DECEL,
            };
            self.player.vel.x = approach(self.player.vel.x, target_vx, accel * dt);
        }

        // Helicopter-Head Glide: holding Jump while descending slows fall speed!
        self.player.helicopter_active = !self.player.on_ground
            && input.jump_held
            && self.player.vel.y > 10.0
            && self.player.hurt_timer <= 0.0;

        if self.player.helicopter_active {
            self.heli_sfx_timer -= dt;
            if self.heli_sfx_timer <= 0.0 {
                self.heli_sfx_timer = 0.16;
                self.events.push(GameEvent::HelicopterLoop);
            }
        } else {
            self.heli_sfx_timer = 0.0;
        }

        // Asymmetric gravity + apex hang.
        let mut g = if self.player.vel.y > 0.0 {
            FALL_GRAVITY
        } else {
            RISE_GRAVITY
        };
        if !self.player.on_ground && self.player.vel.y.abs() < APEX_VEL_THRESHOLD {
            g *= APEX_GRAVITY_MULT;
        }
        self.player.vel.y += g * dt;

        let max_fall = if self.player.helicopter_active {
            HELI_MAX_FALL_SPEED
        } else {
            MAX_FALL_SPEED
        };
        self.player.vel.y = self.player.vel.y.min(max_fall);

        self.move_and_collide_player(dt);
    }

    fn standing_on_one_way(&self) -> bool {
        let foot_y = self.player.hitbox().bottom();
        let left = self.player.pos.x + 2.0;
        let right = self.player.pos.x + PLAYER_WIDTH - 2.0;
        let on_plat = self.level.platforms.iter().any(|p| {
            p.kind == PlatformKind::OneWay
                && right > p.rect.x
                && left < p.rect.right()
                && (foot_y - p.rect.y).abs() <= 3.5
        });
        let on_moving = self.level.moving_platforms.iter().any(|mp| {
            let r = mp.rect();
            right > r.x && left < r.right() && (foot_y - r.y).abs() <= 4.5
        });
        on_plat || on_moving
    }

    fn move_and_collide_player(&mut self, dt: f32) {
        let was_on_ground = self.player.on_ground;
        let prev_vy = self.player.vel.y;

        // Horizontal movement + Solid wall resolution.
        self.player.pos.x += self.player.vel.x * dt;
        let mut p_box = self.player.hitbox();

        for plat in &self.level.platforms {
            if plat.kind == PlatformKind::Solid && p_box.intersects(plat.rect) {
                if self.player.vel.x > 0.0 {
                    self.player.pos.x = plat.rect.x - PLAYER_WIDTH;
                    self.player.vel.x = 0.0;
                } else if self.player.vel.x < 0.0 {
                    self.player.pos.x = plat.rect.right();
                    self.player.vel.x = 0.0;
                }
                p_box = self.player.hitbox();
            }
        }

        // Boss arena clamping once Boss fight starts.
        if self.boss_arena_locked {
            let min_x = self.level.boss_arena_bounds.x;
            let max_x = self.level.boss_arena_bounds.right() - PLAYER_WIDTH;
            if self.player.pos.x < min_x {
                self.player.pos.x = min_x;
                self.player.vel.x = self.player.vel.x.max(0.0);
            } else if self.player.pos.x > max_x {
                self.player.pos.x = max_x;
                self.player.vel.x = self.player.vel.x.min(0.0);
            }
        }

        // Vertical movement + Solid & One-Way resolution.
        let prev_bottom = self.player.hitbox().bottom();
        self.player.pos.y += self.player.vel.y * dt;
        self.player.on_ground = false;
        let mut p_box = self.player.hitbox();
        let y_offset = PLAYER_HEIGHT - p_box.h;

        for plat in &self.level.platforms {
            if !p_box.intersects(plat.rect) {
                continue;
            }
            match plat.kind {
                PlatformKind::Solid => {
                    if self.player.vel.y >= 0.0 {
                        self.player.pos.y = plat.rect.y - PLAYER_HEIGHT;
                        self.player.vel.y = 0.0;
                        self.player.on_ground = true;
                    } else if self.player.vel.y < 0.0 {
                        // Subtle corner correction if player barely clips a ceiling corner.
                        if p_box.right() - plat.rect.x <= CORNER_CORRECTION_PX {
                            self.player.pos.x = plat.rect.x - PLAYER_WIDTH;
                        } else if plat.rect.right() - p_box.x <= CORNER_CORRECTION_PX {
                            self.player.pos.x = plat.rect.right();
                        } else {
                            self.player.pos.y = plat.rect.bottom() - y_offset;
                            self.player.vel.y = 0.0;
                        }
                    }
                    p_box = self.player.hitbox();
                }
                PlatformKind::OneWay => {
                    if self.player.drop_through_timer <= 0.0
                        && self.player.vel.y >= 0.0
                        && prev_bottom <= plat.rect.y + 6.0
                    {
                        self.player.pos.y = plat.rect.y - PLAYER_HEIGHT;
                        self.player.vel.y = 0.0;
                        self.player.on_ground = true;
                        p_box = self.player.hitbox();
                    }
                }
            }
        }

        // Moving crane platforms act as one-way surfaces.
        for mp in &self.level.moving_platforms {
            let r = mp.rect();
            if self.player.drop_through_timer <= 0.0
                && self.player.vel.y >= 0.0
                && prev_bottom <= r.y + 7.0
                && p_box.intersects(r)
            {
                self.player.pos.y = r.y - PLAYER_HEIGHT;
                self.player.vel.y = 0.0;
                self.player.on_ground = true;
                p_box = self.player.hitbox();
            }
        }

        // Landing squash feedback.
        if !was_on_ground && self.player.on_ground && prev_vy > 180.0 {
            self.player.scale_x = 1.24;
            self.player.scale_y = 0.78;
            self.effects.spawn_burst(
                Vec2::new(self.player.center().x, self.player.hitbox().bottom()),
                4,
                ParticleKind::Dust,
                [195, 190, 180],
                (25.0, 80.0),
                0.22,
                160.0,
            );
        }
    }

    fn check_environmental_interactions(&mut self) {
        let p_box = self.player.hitbox();

        // Tire Stack bouncing!
        for tire in &mut self.level.tire_stacks {
            if self.player.vel.y >= -40.0 && p_box.intersects(tire.rect) {
                let super_jump =
                    self.player.jump_buffer_timer > 0.0 || self.player.coyote_timer > 0.0;
                self.player.pos.y = tire.rect.y - PLAYER_HEIGHT;
                self.player.vel.y = if super_jump {
                    TIRE_SUPER_BOUNCE_VEL
                } else {
                    TIRE_BOUNCE_VEL
                };
                self.player.on_ground = false;
                self.player.helicopter_active = false;
                self.player.scale_x = 0.72;
                self.player.scale_y = 1.34;
                tire.compression = 1.0;
                self.effects.spawn_burst(
                    Vec2::new(tire.rect.center().x, tire.rect.y),
                    7,
                    ParticleKind::Smoke,
                    [70, 72, 82],
                    (40.0, 120.0),
                    0.3,
                    200.0,
                );
                self.events.push(GameEvent::TireBounce);
            }
        }

        // Compactor crush checks.
        let mut compactor_hit = None;
        for comp in &self.level.compactors {
            let head = comp.current_head_rect();
            if p_box.intersects(head) {
                let dir = if self.player.center().x < head.center().x {
                    -1.0
                } else {
                    1.0
                };
                compactor_hit = Some(dir);
                break;
            }
        }
        if let Some(dir) = compactor_hit {
            self.damage_player(25, dir);
        }

        // Hazard zones (Electric Scrap / Toxic Oil).
        let mut hazard_damage = None;
        for haz in &self.level.hazards {
            if p_box.intersects(haz.rect) {
                hazard_damage = Some(haz.damage);
                break;
            }
        }
        if let Some(dmg) = hazard_damage {
            let dir = -self.player.facing.sign();
            if self.damage_player(dmg, dir) {
                self.player.vel.y = -390.0;
            }
        }

        // Fall out of bottom of world -> instant death.
        if self.player.pos.y > self.level.height + 60.0 {
            self.player.health = 0;
        }
    }

    fn try_fire_plasma(&mut self) {
        if self.player.shoot_cooldown > 0.0 || self.player.plasma_ammo < 1.0 {
            return;
        }
        self.player.plasma_ammo -= 1.0;
        self.player.shoot_cooldown = PLASMA_COOLDOWN;
        self.player.muzzle_flash_timer = 0.06;

        let dir = self.player.aim_dir.vector();
        let muzzle = self.player.muzzle_position();
        self.projectiles.push(Projectile {
            pos: muzzle,
            vel: dir * PLASMA_SPEED,
            radius: 5.5,
            kind: ProjectileKind::Plasma,
            damage: PLASMA_DAMAGE,
            from_player: true,
            lifetime: 1.4,
            gravity_scale: 0.0,
            alive: true,
        });
        self.events.push(GameEvent::PlasmaFired);
    }

    fn try_fire_mega_plasma(&mut self) {
        if self.player.mega_cooldown > 0.0 || self.player.mega_ammo == 0 {
            return;
        }
        self.player.mega_ammo -= 1;
        self.player.mega_cooldown = MEGA_COOLDOWN;
        self.player.muzzle_flash_timer = 0.11;

        let dir = self.player.aim_dir.vector();
        let muzzle = self.player.muzzle_position();
        self.projectiles.push(Projectile {
            pos: muzzle,
            vel: dir * MEGA_SPEED,
            radius: 10.5,
            kind: ProjectileKind::MegaPlasma,
            damage: MEGA_DAMAGE,
            from_player: true,
            lifetime: 1.8,
            gravity_scale: 0.0,
            alive: true,
        });
        self.camera.add_trauma(0.24);
        self.events.push(GameEvent::MegaFired);
    }

    fn resolve_whip_attack_hits(&mut self) {
        let Some(whip_box) = self.player.whip_hitbox() else {
            return;
        };

        // Deflect enemy projectiles.
        for proj in &mut self.projectiles {
            if !proj.from_player && proj.alive && whip_box.intersects(proj.bounds()) {
                proj.from_player = true;
                proj.vel.x = -proj.vel.x * 1.3;
                proj.vel.y = -80.0;
                proj.damage = WHIP_DAMAGE;
            }
        }

        // Trigger Cow Catapult pulley if whipped!
        if whip_box.intersects(self.level.cow_catapult.pulley_rect)
            && self.level.cow_catapult.trigger()
        {
            self.effects.spawn_burst(
                self.level.cow_catapult.pulley_rect.center(),
                10,
                ParticleKind::Spark,
                [255, 220, 80],
                (60.0, 180.0),
                0.35,
                250.0,
            );
        }

        if self.player.whip_hit_used {
            return;
        }

        let mut hit_enemy = None;
        for enemy in &mut self.level.enemies {
            if enemy.alive && whip_box.intersects(enemy.bounds()) {
                self.player.whip_hit_used = true;
                let killed = enemy.damage(WHIP_DAMAGE);
                hit_enemy = Some((enemy.center(), enemy.score_value, killed));
                break;
            }
        }
        if let Some((center, score_value, killed)) = hit_enemy {
            self.on_enemy_damaged(center, score_value, killed);
            return;
        }

        if self.boss.active
            && self.boss.phase != BossPhase::Defeated
            && whip_box.intersects(self.boss.bounds())
        {
            self.player.whip_hit_used = true;
            let defeated = self.boss.take_damage(WHIP_DAMAGE);
            self.on_boss_damaged(defeated);
        }
    }

    fn update_cow_catapult(&mut self, dt: f32) {
        if self.level.cow_catapult.update(dt) {
            self.cow_launched = true;
            self.score += 1000;
            self.camera.add_trauma(0.55);
            self.effects.trigger_hit_stop(0.06);
            self.effects.spawn_burst(
                self.level.cow_catapult.seesaw_pos,
                18,
                ParticleKind::Dust,
                [245, 240, 210],
                (80.0, 240.0),
                0.55,
                300.0,
            );
            self.effects.spawn_floating_text(
                self.level.cow_catapult.cow_pos,
                UI_COW_LAUNCHED,
                [255, 235, 90],
                1.4,
            );
            self.events.push(GameEvent::CowLaunched);
        }
    }

    fn update_pickups_and_checkpoints(&mut self, dt: f32) {
        let p_box = self.player.hitbox();

        for cp in &mut self.level.checkpoints {
            if cp.spin_timer > 0.0 {
                cp.spin_timer = (cp.spin_timer - dt).max(0.0);
            }
            if !cp.activated && p_box.intersects(cp.bounds()) {
                cp.activated = true;
                cp.spin_timer = 1.2;
                self.current_checkpoint = Vec2::new(cp.pos.x, cp.bounds().bottom() - PLAYER_HEIGHT);
                self.score += 250;
                self.effects.spawn_burst(
                    cp.bounds().center(),
                    12,
                    ParticleKind::Star,
                    [255, 215, 70],
                    (50.0, 150.0),
                    0.5,
                    120.0,
                );
                self.effects
                    .spawn_floating_text(cp.pos, UI_CHECKPOINT_HIT, [110, 255, 160], 1.1);
                self.events.push(GameEvent::CheckpointActivated);
            }
        }

        for pickup in &mut self.level.pickups {
            pickup.bob_phase += dt * 3.5;
            if pickup.collected || !p_box.intersects(pickup.bounds()) {
                continue;
            }
            pickup.collected = true;
            match pickup.kind {
                PickupKind::Atom => {
                    self.player.heal(15, 100);
                    self.score += 100;
                    self.effects
                        .spawn_floating_text(pickup.pos, "+15%", [100, 245, 140], 0.8);
                }
                PickupKind::SuperAtom => {
                    self.player.heal(100, MAX_SUPER_HEALTH);
                    self.score += 500;
                    self.effects.spawn_floating_text(
                        pickup.pos,
                        "SUPER 200%!",
                        [255, 120, 240],
                        1.1,
                    );
                }
                PickupKind::PlasmaCell => {
                    self.player.plasma_ammo =
                        (self.player.plasma_ammo + 50.0).min(PLASMA_MAX as f32);
                    self.score += 100;
                    self.effects
                        .spawn_floating_text(pickup.pos, "+50 PLASMA", [90, 220, 255], 0.8);
                }
                PickupKind::MegaPlasmaPack => {
                    self.player.mega_ammo = (self.player.mega_ammo + 5).min(99);
                    self.score += 300;
                    self.effects
                        .spawn_floating_text(pickup.pos, "+5 MEGA", [255, 180, 60], 0.9);
                }
                PickupKind::ExtraLife => {
                    self.player.lives += 1;
                    self.score += 1000;
                    self.effects
                        .spawn_floating_text(pickup.pos, "+1 LEBEN!", [255, 245, 100], 1.2);
                }
            }
            self.effects.spawn_burst(
                pickup.pos,
                8,
                ParticleKind::Star,
                [140, 240, 255],
                (45.0, 130.0),
                0.35,
                80.0,
            );
            self.events.push(GameEvent::PickupCollected);
        }
    }

    fn update_projectiles(&mut self, dt: f32) {
        let mut i = 0;
        while i < self.projectiles.len() {
            let mut p = self.projectiles[i].clone();
            p.lifetime -= dt;
            if p.lifetime <= 0.0 {
                p.alive = false;
            } else {
                p.vel.y += FALL_GRAVITY * p.gravity_scale * dt;
                p.pos += p.vel * dt;
            }

            let p_rect = p.bounds();

            // World collision (except Shockwaves which skim the floor).
            if p.alive && p.kind != ProjectileKind::Shockwave {
                for plat in &self.level.platforms {
                    if plat.kind == PlatformKind::Solid && p_rect.intersects(plat.rect) {
                        p.alive = false;
                        self.effects.spawn_burst(
                            p.pos,
                            4,
                            ParticleKind::Plasma,
                            [110, 230, 255],
                            (40.0, 120.0),
                            0.2,
                            120.0,
                        );
                        break;
                    }
                }
            }

            if p.alive && p.from_player {
                // Shoot Cow Catapult pulley.
                if p_rect.intersects(self.level.cow_catapult.pulley_rect)
                    && self.level.cow_catapult.trigger()
                {
                    p.alive = false;
                    self.effects.spawn_burst(
                        p.pos,
                        10,
                        ParticleKind::Spark,
                        [255, 220, 80],
                        (60.0, 180.0),
                        0.35,
                        250.0,
                    );
                }

                // Hit enemies.
                if p.alive {
                    for enemy in &mut self.level.enemies {
                        if enemy.alive && p_rect.intersects(enemy.bounds()) {
                            let killed = enemy.damage(p.damage);
                            let center = enemy.center();
                            let pts = enemy.score_value;
                            p.alive = false;
                            self.on_enemy_damaged(center, pts, killed);
                            break;
                        }
                    }
                }

                // Hit Chuck Boss.
                if p.alive
                    && self.boss.active
                    && self.boss.phase != BossPhase::Defeated
                    && p_rect.intersects(self.boss.bounds())
                {
                    p.alive = false;
                    let defeated = self.boss.take_damage(p.damage);
                    self.on_boss_damaged(defeated);
                }
            } else if p.alive && !p.from_player && p_rect.intersects(self.player.hitbox()) {
                p.alive = false;
                let dir = if p.vel.x >= 0.0 { 1.0 } else { -1.0 };
                self.damage_player(p.damage, dir);
            }

            self.projectiles[i] = p;
            i += 1;
        }
        self.projectiles.retain(|p| p.alive);
    }

    fn update_enemies(&mut self, dt: f32) {
        let player_center = self.player.center();
        let player_box = self.player.hitbox();
        let mut contact_damage_dir = None;

        for enemy in &mut self.level.enemies {
            if !enemy.alive {
                continue;
            }
            if enemy.flash_timer > 0.0 {
                enemy.flash_timer = (enemy.flash_timer - dt).max(0.0);
            }
            enemy.state_timer += dt;
            enemy.attack_cooldown = (enemy.attack_cooldown - dt).max(0.0);

            match enemy.kind {
                EnemyKind::PsychoCrow => {
                    let dist = enemy.center().distance(player_center);
                    if dist < 240.0 && enemy.attack_cooldown <= 0.0 {
                        enemy.aggro = true;
                    }
                    if enemy.aggro {
                        let target = Vec2::new(player_center.x, player_center.y - 18.0);
                        let dir = (target - enemy.center()).normalized_or_zero();
                        enemy.vel = dir * 165.0;
                        enemy.pos += enemy.vel * dt;
                        enemy.facing = if enemy.vel.x >= 0.0 {
                            Facing::Right
                        } else {
                            Facing::Left
                        };
                        if dist < 52.0 || enemy.state_timer > 2.2 {
                            enemy.aggro = false;
                            enemy.attack_cooldown = 1.6;
                            enemy.state_timer = 0.0;
                        }
                    } else {
                        // Patrol horizontally with sinusoidal flap bob back toward home elevation.
                        if enemy.pos.x <= enemy.patrol_min_x {
                            enemy.vel.x = 75.0;
                        } else if enemy.pos.x >= enemy.patrol_max_x {
                            enemy.vel.x = -75.0;
                        } else if enemy.vel.x.abs() < 10.0 {
                            enemy.vel.x = 75.0;
                        }
                        enemy.pos.x += enemy.vel.x * dt;
                        let target_y = enemy.home_pos.y + (enemy.state_timer * 3.5).sin() * 14.0;
                        enemy.pos.y = approach(enemy.pos.y, target_y, 90.0 * dt);
                        enemy.facing = if enemy.vel.x >= 0.0 {
                            Facing::Right
                        } else {
                            Facing::Left
                        };
                    }
                }
                EnemyKind::GuardDog => {
                    let same_level = (enemy.center().y - player_center.y).abs() < 85.0;
                    let horiz_dist = (enemy.center().x - player_center.x).abs();
                    if same_level && horiz_dist < 220.0 {
                        let chase_dir = if player_center.x > enemy.center().x {
                            1.0
                        } else {
                            -1.0
                        };
                        enemy.vel.x = chase_dir * 155.0;
                    } else if enemy.pos.x <= enemy.patrol_min_x {
                        enemy.vel.x = 65.0;
                    } else if enemy.pos.x >= enemy.patrol_max_x {
                        enemy.vel.x = -65.0;
                    }
                    enemy.pos.x = (enemy.pos.x + enemy.vel.x * dt)
                        .clamp(enemy.patrol_min_x, enemy.patrol_max_x);
                    enemy.facing = if enemy.vel.x >= 0.0 {
                        Facing::Right
                    } else {
                        Facing::Left
                    };
                }
                EnemyKind::RollingTire => {
                    if enemy.pos.x <= enemy.patrol_min_x {
                        enemy.vel.x = 150.0;
                    } else if enemy.pos.x >= enemy.patrol_max_x {
                        enemy.vel.x = -150.0;
                    }
                    enemy.pos.x += enemy.vel.x * dt;
                    enemy.pos.y = enemy.home_pos.y - (enemy.state_timer * 5.0).sin().abs() * 26.0;
                    enemy.facing = if enemy.vel.x >= 0.0 {
                        Facing::Right
                    } else {
                        Facing::Left
                    };
                }
            }

            if player_box.intersects(enemy.bounds()) && contact_damage_dir.is_none() {
                let dir = if player_center.x < enemy.center().x {
                    -1.0
                } else {
                    1.0
                };
                contact_damage_dir = Some(dir);
            }
        }

        if let Some(dir) = contact_damage_dir {
            self.damage_player(15, dir);
        }
    }

    fn update_boss_and_finale(&mut self, dt: f32) {
        if !self.boss_arena_locked
            && self.boss.phase != BossPhase::Defeated
            && self.player.pos.x >= self.level.boss_trigger_x
        {
            self.boss_arena_locked = true;
            self.camera.locked_bounds = Some(self.level.boss_arena_bounds);
            if self.boss.activate() {
                self.events.push(GameEvent::BossRoar);
                self.camera.add_trauma(0.45);
            }
        }

        let signal = self
            .boss
            .update(dt, self.player.center(), &mut self.projectiles);
        match signal {
            BossStepSignal::None => {}
            BossStepSignal::Roar => {
                self.events.push(GameEvent::BossRoar);
                self.camera.add_trauma(0.35);
            }
            BossStepSignal::SlamShockwave => {
                self.events.push(GameEvent::CompactorSlam);
                self.camera.add_trauma(0.5);
                self.effects.spawn_burst(
                    Vec2::new(self.boss.center().x, self.boss.floor_y),
                    14,
                    ParticleKind::Dust,
                    [200, 190, 170],
                    (70.0, 210.0),
                    0.45,
                    260.0,
                );
            }
            BossStepSignal::DefeatExplosion => {
                self.camera.add_trauma(0.45);
                self.effects.spawn_burst(
                    self.boss.center(),
                    16,
                    ParticleKind::Explosion,
                    [255, 160, 50],
                    (70.0, 250.0),
                    0.45,
                    200.0,
                );
            }
            BossStepSignal::FinaleReady => {
                self.cow_finale
                    .trigger(self.boss.center().x, self.boss.floor_y);
            }
        }

        // Boss contact damage while active and alive.
        if self.boss.active
            && self.boss.phase != BossPhase::Defeated
            && self.player.hitbox().intersects(self.boss.bounds())
        {
            let dir = if self.player.center().x < self.boss.center().x {
                -1.0
            } else {
                1.0
            };
            self.damage_player(20, dir);
        }

        let (just_landed, finale_done) = self.cow_finale.update(dt);
        if just_landed {
            self.camera.add_trauma(0.8);
            self.effects.trigger_flash(0.35);
            self.effects.spawn_burst(
                Vec2::new(self.cow_finale.pos.x + 24.0, self.boss.floor_y),
                22,
                ParticleKind::Star,
                [255, 240, 110],
                (80.0, 260.0),
                0.65,
                220.0,
            );
            self.effects
                .spawn_floating_text(self.cow_finale.pos, UI_GROOVY, [120, 255, 140], 1.6);
            self.events.push(GameEvent::CowOrbitLanded);
        }
        if finale_done {
            self.screen = GameScreen::LevelClear;
            self.menu_cursor = 0;
        }
    }

    fn on_enemy_damaged(&mut self, center: Vec2, score_value: u32, killed: bool) {
        if killed {
            self.score += score_value;
            self.enemies_defeated += 1;
            self.effects.trigger_hit_stop(0.035);
            self.camera.add_trauma(0.2);
            self.effects.spawn_burst(
                center,
                14,
                ParticleKind::Explosion,
                [255, 180, 65],
                (60.0, 210.0),
                0.42,
                240.0,
            );
            self.effects.spawn_floating_text(
                center,
                format!("+{score_value}"),
                [255, 240, 120],
                0.75,
            );
            self.events.push(GameEvent::EnemyDefeated);
        } else {
            self.effects.spawn_burst(
                center,
                5,
                ParticleKind::Feather,
                [220, 140, 255],
                (40.0, 130.0),
                0.28,
                180.0,
            );
            self.events.push(GameEvent::EnemyHit);
        }
    }

    fn on_boss_damaged(&mut self, defeated: bool) {
        if defeated {
            self.score += 3000;
            self.enemies_defeated += 1;
            self.projectiles.retain(|p| p.from_player);
            self.camera.add_trauma(0.7);
            self.effects.trigger_hit_stop(0.09);
            self.effects.trigger_flash(0.45);
            self.events.push(GameEvent::BossDefeated);
        } else {
            self.score += 25;
            self.effects.spawn_burst(
                self.boss.center(),
                6,
                ParticleKind::Spark,
                [255, 220, 90],
                (50.0, 160.0),
                0.25,
                200.0,
            );
            self.events.push(GameEvent::BossHit);
        }
    }

    fn damage_player(&mut self, amount: i32, knockback_dir: f32) -> bool {
        if self.player.take_damage(amount, knockback_dir) {
            self.camera.add_trauma(0.42);
            self.effects.trigger_hit_stop(0.05);
            self.effects.trigger_flash(0.22);
            self.effects.spawn_burst(
                self.player.center(),
                10,
                ParticleKind::Spark,
                [255, 95, 95],
                (60.0, 180.0),
                0.32,
                240.0,
            );
            self.events.push(GameEvent::PlayerHurt);
            true
        } else {
            false
        }
    }

    fn handle_player_death_check(&mut self) {
        if self.player.health > 0 {
            return;
        }
        self.events.push(GameEvent::PlayerDied);
        self.player.lives -= 1;
        if self.player.lives > 0 {
            self.player.respawn_at(self.current_checkpoint);
            self.projectiles.clear();
            // If player died in boss arena, reset boss to start of fight cleanly.
            if self.boss_arena_locked {
                self.boss = self.level.initial_boss.clone();
                self.boss.activate();
            }
        } else {
            self.screen = GameScreen::GameOver;
            self.menu_cursor = 0;
        }
    }
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}
