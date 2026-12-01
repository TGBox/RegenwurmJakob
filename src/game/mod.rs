//! Engine-independent game state, fixed-timestep simulation loop, physics, combat, and AI.

pub mod andy_asteroids;
pub mod boss;
pub mod camera;
pub mod constants;
pub mod effects;
pub mod entities;
pub mod level;
pub mod math;
pub mod player;
pub mod save;
pub mod snot_a_problem;

#[cfg(test)]
mod tests;

use andy_asteroids::AndyAsteroidsState;
use boss::{BossPhase, BossStepSignal, ChuckBoss, CowOrbitFinale};
use camera::GameCamera;
use constants::{
    AIR_ACCEL, AIR_DECEL, APEX_GRAVITY_MULT, APEX_VEL_THRESHOLD, CORNER_CORRECTION_PX, COYOTE_TIME,
    DROP_THROUGH_TIME, FALL_GRAVITY, FIXED_DT, GROUND_ACCEL, GROUND_DECEL, HELI_MAX_FALL_SPEED,
    JUMP_BUFFER_TIME, JUMP_VELOCITY, MAX_FALL_SPEED, MAX_FRAME_DT, MAX_SUPER_HEALTH, MEGA_COOLDOWN,
    MEGA_DAMAGE, MEGA_SPEED, PLASMA_COOLDOWN, PLASMA_DAMAGE, PLASMA_MAX, PLASMA_REGEN_CAP,
    PLASMA_REGEN_PER_SEC, PLASMA_SPEED, PLAYER_CROUCH_SPEED_MULT, PLAYER_HEIGHT, PLAYER_RUN_SPEED,
    PLAYER_WIDTH, RETRO_4_3_WIDTH, RISE_GRAVITY, START_LIVES, TIRE_BOUNCE_VEL,
    TIRE_SUPER_BOUNCE_VEL, UI_CHECKPOINT_HIT, UI_COW_LAUNCHED, UI_GROOVY, VARIABLE_JUMP_CUT,
    VIRTUAL_WIDTH, WHIP_COOLDOWN, WHIP_DAMAGE, WHIP_DURATION, WHIP_SWING_COOLDOWN,
    WHIP_SWING_DAMPING, WHIP_SWING_GRAVITY, WHIP_SWING_LATCH_RADIUS, WHIP_SWING_MIN_HOLD_TIME,
    WHIP_SWING_PUMP,
};
use effects::{EffectsState, ParticleKind};
use entities::{EnemyKind, PeterPuppy, PickupKind, Projectile, ProjectileKind};
use level::{LevelData, PlatformKind, StageId};
use math::{approach, Rect, Vec2};
use player::{Facing, Player, WhipSwing};
use save::SaveData;
use snot_a_problem::SnotAProblemState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameScreen {
    Title,
    LevelSelect,
    HighScores,
    Controls,
    Settings,
    Playing,
    AndyAsteroids,
    SnotAProblem,
    Paused,
    LevelClear,
    CampaignClear,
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
    RocketBoost,
    FireballFired,
    RaceFinished,
    SubBump,
    BungeeSnap,
    PeterWhipped,
    PeterMonster,
    AssetReloaded,
    MenuMove,
    MenuSelect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DisplaySettings {
    pub is_fullscreen: bool,
    pub retro_4_3: bool,
    pub crt_scanlines: bool,
    pub muted: bool,
    pub debug_overlay: bool,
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

    pub fn toggle_debug_overlay(&mut self) -> bool {
        self.debug_overlay = !self.debug_overlay;
        self.debug_overlay
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct InputState {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub left_pressed: bool,
    pub right_pressed: bool,
    pub up_pressed: bool,
    pub down_pressed: bool,
    pub jump_held: bool,
    pub jump_pressed: bool,
    pub jump_released: bool,
    pub shoot_held: bool,
    pub shoot_pressed: bool,
    pub mega_pressed: bool,
    pub whip_held: bool,
    pub whip_pressed: bool,
    pub pause_pressed: bool,
    pub confirm_pressed: bool,
    pub restart_pressed: bool,
}

impl InputState {
    /// Combines another input source (e.g. Gamepad) into this frame's input state.
    pub fn merge(&mut self, other: &Self) {
        self.left |= other.left;
        self.right |= other.right;
        self.up |= other.up;
        self.down |= other.down;
        self.jump_held |= other.jump_held;
        self.shoot_held |= other.shoot_held;
        self.whip_held |= other.whip_held;
        self.merge_latched(other);
    }

    fn merge_latched(&mut self, other: &Self) {
        self.left_pressed |= other.left_pressed;
        self.right_pressed |= other.right_pressed;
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
        self.left_pressed = false;
        self.right_pressed = false;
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
    pub current_stage: StageId,
    pub campaign_mode: bool,
    pub level: LevelData,
    pub player: Player,
    pub boss: ChuckBoss,
    pub cow_finale: CowOrbitFinale,
    pub andy_race: AndyAsteroidsState,
    pub snot_duel: SnotAProblemState,
    pub peter_puppy: Option<PeterPuppy>,
    pub camera: GameCamera,
    pub effects: EffectsState,
    pub projectiles: Vec<Projectile>,
    pub events: Vec<GameEvent>,
    pub save_data: SaveData,
    pub save_dirty: bool,
    pub gamepad_name: Option<String>,
    pub score: u32,
    pub campaign_score: u32,
    pub elapsed_time: f32,
    pub enemies_defeated: u32,
    pub cow_launched: bool,
    pub current_checkpoint: Vec2,
    pub boss_arena_locked: bool,
    pub paused_from_screen: GameScreen,
    pub settings_return_screen: GameScreen,
    pub menu_cursor: usize,
    pub should_exit: bool,
    pub request_fullscreen_toggle: bool,
    pub request_asset_reload: bool,
    pub toast_message: Option<(String, f32)>,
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
            current_stage: StageId::NewJunkCity,
            campaign_mode: true,
            level,
            player,
            boss,
            cow_finale: CowOrbitFinale::new(),
            andy_race: AndyAsteroidsState::new(),
            snot_duel: SnotAProblemState::new(),
            peter_puppy: None,
            camera,
            effects: EffectsState::new(),
            projectiles: Vec::new(),
            events: Vec::new(),
            save_data: SaveData::default(),
            save_dirty: false,
            gamepad_name: None,
            score: 0,
            campaign_score: 0,
            elapsed_time: 0.0,
            enemies_defeated: 0,
            cow_launched: false,
            current_checkpoint,
            boss_arena_locked: false,
            paused_from_screen: GameScreen::Playing,
            settings_return_screen: GameScreen::Title,
            menu_cursor: 0,
            should_exit: false,
            request_fullscreen_toggle: false,
            request_asset_reload: false,
            toast_message: None,
            sim_time: 0.0,
            accumulator: 0.0,
            latched_input: InputState::default(),
            heli_sfx_timer: 0.0,
        }
    }

    pub fn show_toast(&mut self, msg: impl Into<String>, secs: f32) {
        self.toast_message = Some((msg.into(), secs.max(0.1)));
    }

    /// Starts the full 8-stage campaign from Level 1 (New Junk City).
    pub fn start_new_game(&mut self) {
        self.campaign_mode = true;
        self.campaign_score = 0;
        self.start_stage(StageId::NewJunkCity, false);
    }

    /// Loads a specific stage; when `carry_campaign` is true, keeps remaining player lives & score.
    pub fn start_stage(&mut self, stage: StageId, carry_campaign: bool) {
        let difficulty_lives = self.save_data.settings.difficulty.start_lives().max(1);
        let prev_lives = if carry_campaign {
            self.player.lives.max(1)
        } else {
            difficulty_lives.max(START_LIVES - 3 + difficulty_lives)
        };
        let prev_mega = if carry_campaign {
            self.player.mega_ammo
        } else {
            3
        };

        self.current_stage = stage;
        self.paused_from_screen = GameScreen::Playing;
        self.accumulator = 0.0;
        self.latched_input = InputState::default();
        self.heli_sfx_timer = 0.0;
        self.menu_cursor = 0;
        self.elapsed_time = 0.0;
        self.score = 0;
        self.enemies_defeated = 0;
        self.cow_launched = false;
        self.peter_puppy = None;

        match stage {
            StageId::NewJunkCity
            | StageId::WhatTheHeck
            | StageId::DownTheTubes
            | StageId::LevelFive
            | StageId::ForPetesSake
            | StageId::Buttville => {
                self.level = match stage {
                    StageId::NewJunkCity => LevelData::build_new_junk_city(),
                    StageId::WhatTheHeck => LevelData::build_what_the_heck(),
                    StageId::DownTheTubes => LevelData::build_down_the_tubes(),
                    StageId::LevelFive => LevelData::build_level_five(),
                    StageId::ForPetesSake => LevelData::build_for_petes_sake(),
                    StageId::Buttville => LevelData::build_buttville(),
                    StageId::AndyAsteroids | StageId::SnotAProblem => unreachable!(),
                };
                self.player = Player::new(self.level.player_spawn);
                self.player.lives = prev_lives;
                self.player.mega_ammo = prev_mega;
                if let Some((peter_pos, house_x)) = self.level.peter_spawn {
                    self.peter_puppy =
                        Some(PeterPuppy::new(peter_pos.x, peter_pos.y + 28.0, house_x));
                }
                self.boss = self.level.initial_boss.clone();
                self.cow_finale = CowOrbitFinale::new();
                self.camera = GameCamera::new(self.player.center());
                self.effects = EffectsState::new();
                self.projectiles.clear();
                self.current_checkpoint = self.level.player_spawn;
                self.boss_arena_locked = false;
                self.screen = GameScreen::Playing;
            }
            StageId::AndyAsteroids => {
                self.player.lives = prev_lives;
                self.andy_race = AndyAsteroidsState::new();
                self.screen = GameScreen::AndyAsteroids;
            }
            StageId::SnotAProblem => {
                self.player.lives = prev_lives;
                self.snot_duel = SnotAProblemState::new();
                self.screen = GameScreen::SnotAProblem;
            }
        }
    }

    pub fn reset_level(&mut self) {
        self.start_stage(self.current_stage, false);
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

    fn record_run(&mut self, cleared: bool) {
        let total = if self.campaign_mode {
            self.campaign_score + self.score
        } else {
            self.score
        };
        self.save_data.record_run(
            self.current_stage.index(),
            total,
            self.elapsed_time,
            self.cow_launched,
            cleared,
        );
        self.save_dirty = true;
    }

    /// Advances menus or fixed-timestep gameplay using `dt` in seconds.
    pub fn step(&mut self, dt: f32, input: &InputState) {
        let clamped_dt = dt.clamp(0.0, MAX_FRAME_DT);
        if let Some((_, remaining)) = &mut self.toast_message {
            *remaining -= clamped_dt;
            if *remaining <= 0.0 {
                self.toast_message = None;
            }
        }

        match self.screen {
            GameScreen::Title => self.step_title_menu(input),
            GameScreen::LevelSelect => self.step_level_select(input),
            GameScreen::HighScores => self.step_high_scores(input),
            GameScreen::Controls => self.step_controls_screen(input),
            GameScreen::Settings => self.step_settings_menu(input),
            GameScreen::Paused => self.step_pause_menu(input),
            GameScreen::GameOver | GameScreen::LevelClear | GameScreen::CampaignClear => {
                self.step_end_screen(input)
            }
            GameScreen::AndyAsteroids => {
                self.sim_time += clamped_dt;
                if input.pause_pressed {
                    self.paused_from_screen = GameScreen::AndyAsteroids;
                    self.screen = GameScreen::Paused;
                    self.menu_cursor = 0;
                    self.events.push(GameEvent::MenuSelect);
                    return;
                }
                if input.restart_pressed {
                    self.start_stage(StageId::AndyAsteroids, false);
                    self.events.push(GameEvent::MenuSelect);
                    return;
                }

                self.latched_input.merge_latched(input);
                self.accumulator += clamped_dt;
                while self.accumulator >= FIXED_DT {
                    let mut step_input = *input;
                    step_input.merge_latched(&self.latched_input);
                    self.latched_input.consume_edges();
                    self.elapsed_time += FIXED_DT;
                    self.andy_race.step(FIXED_DT, &step_input, &mut self.events);
                    self.score = self.andy_race.score_gained;
                    self.accumulator -= FIXED_DT;
                    if self.andy_race.finished {
                        if self.andy_race.player_won {
                            self.player.lives += 1;
                        }
                        self.record_run(self.andy_race.player_won);
                        self.screen = GameScreen::LevelClear;
                        self.menu_cursor = 0;
                        break;
                    }
                }
            }
            GameScreen::SnotAProblem => {
                self.sim_time += clamped_dt;
                if input.pause_pressed {
                    self.paused_from_screen = GameScreen::SnotAProblem;
                    self.screen = GameScreen::Paused;
                    self.menu_cursor = 0;
                    self.events.push(GameEvent::MenuSelect);
                    return;
                }
                if input.restart_pressed {
                    self.start_stage(StageId::SnotAProblem, false);
                    self.events.push(GameEvent::MenuSelect);
                    return;
                }

                self.latched_input.merge_latched(input);
                self.accumulator += clamped_dt;
                while self.accumulator >= FIXED_DT {
                    let mut step_input = *input;
                    step_input.merge_latched(&self.latched_input);
                    self.latched_input.consume_edges();
                    self.elapsed_time += FIXED_DT;
                    self.snot_duel.step(FIXED_DT, &step_input, &mut self.events);
                    self.score = self.snot_duel.score_gained;
                    self.accumulator -= FIXED_DT;
                    if self.snot_duel.player_cord_snapped {
                        self.player.lives -= 1;
                        if self.player.lives > 0 {
                            let cur_round = self.snot_duel.round;
                            self.snot_duel.reset_round(cur_round);
                        } else {
                            self.record_run(false);
                            self.screen = GameScreen::GameOver;
                            self.menu_cursor = 0;
                        }
                        break;
                    }
                    if self.snot_duel.finished {
                        self.record_run(true);
                        self.screen = GameScreen::LevelClear;
                        self.menu_cursor = 0;
                        break;
                    }
                }
            }
            GameScreen::Playing => {
                if input.pause_pressed {
                    self.paused_from_screen = GameScreen::Playing;
                    self.screen = GameScreen::Paused;
                    self.menu_cursor = 0;
                    self.events.push(GameEvent::MenuSelect);
                    return;
                }
                if input.restart_pressed {
                    self.reset_level();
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
        const ITEM_COUNT: usize = 7;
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
                1 => {
                    self.screen = GameScreen::LevelSelect;
                    self.menu_cursor = 0;
                }
                2 => {
                    self.screen = GameScreen::HighScores;
                    self.menu_cursor = 0;
                }
                3 => self.screen = GameScreen::Controls,
                4 => {
                    self.settings_return_screen = GameScreen::Title;
                    self.screen = GameScreen::Settings;
                    self.menu_cursor = 0;
                }
                5 => self.request_fullscreen_toggle = true,
                _ => self.should_exit = true,
            }
        }
    }

    fn step_level_select(&mut self, input: &InputState) {
        let item_count = StageId::ALL.len() + 1; // 8 stages + Back
        if input.up_pressed {
            self.menu_cursor = (self.menu_cursor + item_count - 1) % item_count;
            self.events.push(GameEvent::MenuMove);
        }
        if input.down_pressed {
            self.menu_cursor = (self.menu_cursor + 1) % item_count;
            self.events.push(GameEvent::MenuMove);
        }
        if input.pause_pressed {
            self.screen = GameScreen::Title;
            self.menu_cursor = 1;
            self.events.push(GameEvent::MenuSelect);
            return;
        }
        if input.confirm_pressed {
            self.events.push(GameEvent::MenuSelect);
            if self.menu_cursor < StageId::ALL.len() {
                self.campaign_mode = false;
                self.campaign_score = 0;
                self.start_stage(StageId::ALL[self.menu_cursor], false);
            } else {
                self.screen = GameScreen::Title;
                self.menu_cursor = 1;
            }
        }
    }

    fn step_high_scores(&mut self, input: &InputState) {
        if input.pause_pressed || input.confirm_pressed {
            self.screen = GameScreen::Title;
            self.menu_cursor = 2;
            self.events.push(GameEvent::MenuSelect);
        }
    }

    fn step_controls_screen(&mut self, input: &InputState) {
        if input.pause_pressed || input.confirm_pressed {
            self.screen = GameScreen::Title;
            self.menu_cursor = 3;
            self.events.push(GameEvent::MenuSelect);
        }
    }

    fn step_settings_menu(&mut self, input: &InputState) {
        const ITEM_COUNT: usize = 6;
        if input.pause_pressed {
            self.screen = self.settings_return_screen;
            self.menu_cursor = 0;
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

        let delta: i8 = if input.left_pressed {
            -1
        } else if input.right_pressed || input.confirm_pressed {
            1
        } else {
            0
        };
        if delta != 0 {
            self.events.push(GameEvent::MenuSelect);
            match self.menu_cursor {
                0 => {
                    self.save_data.settings.difficulty =
                        self.save_data.settings.difficulty.cycle(delta);
                    self.save_dirty = true;
                }
                1 => {
                    let cur = self.save_data.settings.sfx_volume as i16;
                    let step = if input.left_pressed { -10 } else { 10 };
                    self.save_data.settings.sfx_volume =
                        if input.confirm_pressed && !input.right_pressed && cur >= 100 {
                            0
                        } else {
                            (cur + step).clamp(0, 100) as u8
                        };
                    self.save_dirty = true;
                }
                2 => {
                    let cur = self.save_data.settings.bgm_volume as i16;
                    let step = if input.left_pressed { -10 } else { 10 };
                    self.save_data.settings.bgm_volume =
                        if input.confirm_pressed && !input.right_pressed && cur >= 100 {
                            0
                        } else {
                            (cur + step).clamp(0, 100) as u8
                        };
                    self.save_dirty = true;
                }
                3 => {
                    self.save_data.settings.control_scheme =
                        self.save_data.settings.control_scheme.cycle(delta);
                    self.save_dirty = true;
                }
                4 if input.confirm_pressed => {
                    self.request_asset_reload = true;
                    self.events.push(GameEvent::AssetReloaded);
                }
                5 if input.confirm_pressed => {
                    self.screen = self.settings_return_screen;
                    self.menu_cursor = 0;
                }
                _ => {}
            }
        }
    }

    fn step_pause_menu(&mut self, input: &InputState) {
        const ITEM_COUNT: usize = 6;
        let resume_screen = self.paused_from_screen;
        if input.pause_pressed {
            self.screen = resume_screen;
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
                0 => self.screen = resume_screen,
                1 => self.reset_level(),
                2 => {
                    self.settings_return_screen = GameScreen::Paused;
                    self.screen = GameScreen::Settings;
                    self.menu_cursor = 0;
                }
                3 => self.request_fullscreen_toggle = true,
                4 => {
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
            self.reset_level();
            self.events.push(GameEvent::MenuSelect);
            return;
        }
        if input.confirm_pressed {
            self.events.push(GameEvent::MenuSelect);
            if self.menu_cursor == 0 {
                match self.screen {
                    GameScreen::LevelClear if self.campaign_mode => {
                        if let Some(next_stage) = self.current_stage.next() {
                            self.campaign_score += self.score;
                            self.start_stage(next_stage, true);
                        } else {
                            self.start_new_game();
                        }
                    }
                    GameScreen::CampaignClear => self.start_new_game(),
                    _ => self.reset_level(),
                }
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
        self.update_peter_puppy(dt);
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

        // Whip strike OR Hook Latch (works from both ground & air!).
        if input.whip_pressed && self.player.hurt_timer <= 0.0 {
            if let Some(swing) = self.player.swing {
                if swing.hold_timer >= WHIP_SWING_MIN_HOLD_TIME {
                    self.release_whip_swing(false);
                }
            } else if self.player.swing_cooldown <= 0.0 && self.try_latch_whip_hook() {
                self.events.push(GameEvent::WhipLatch);
            } else if self.player.whip_cooldown <= 0.0 {
                self.player.whip_timer = WHIP_DURATION;
                self.player.whip_cooldown = WHIP_COOLDOWN;
                self.player.whip_hit_used = false;
                self.events.push(GameEvent::WhipCrack);
            }
        }

        // Auto-latch if player holds whip OR swings into hook range during whip animation.
        if self.player.swing.is_none()
            && self.player.swing_cooldown <= 0.0
            && self.player.hurt_timer <= 0.0
            && (input.whip_held || self.player.whip_timer > 0.0)
            && self.try_latch_whip_hook()
        {
            self.events.push(GameEvent::WhipLatch);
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

        // Movement: Submarine 360° thruster, Whip-Swing Pendulum, OR standard Platformer Physics.
        if self.player.in_submarine {
            self.update_submarine_physics(dt, move_x, move_y);
        } else if self.player.swing.is_some() {
            self.update_whip_swing_physics(dt, move_x, move_y, input);
        } else {
            self.update_platformer_physics(dt, move_x, move_y, input);
        }

        self.check_environmental_interactions();
        self.player.update_visual_state(dt);
    }

    fn update_submarine_physics(&mut self, dt: f32, move_x: i8, move_y: i8) {
        self.player.sub_wall_cooldown = (self.player.sub_wall_cooldown - dt).max(0.0);
        self.player.sub_oxygen = (self.player.sub_oxygen - 6.5 * dt).max(0.0);
        if self.player.sub_oxygen <= 0.0 || self.player.sub_hull <= 0.0 {
            self.player.health = 0;
            return;
        }

        let dir = Vec2::new(move_x as f32, move_y as f32).normalized_or_zero();
        let target_vx = dir.x * 235.0;
        let target_vy = dir.y * 210.0;
        self.player.vel.x = approach(self.player.vel.x, target_vx, 720.0 * dt);
        self.player.vel.y = approach(self.player.vel.y, target_vy, 720.0 * dt);
        self.player.on_ground = false;
        self.player.crouching = false;
        self.player.helicopter_active = false;

        let mut bumped = false;
        self.player.pos.x += self.player.vel.x * dt;
        let mut p_box = self.player.hitbox();
        for plat in &self.level.platforms {
            if plat.kind == PlatformKind::Solid && p_box.intersects(plat.rect) {
                if self.player.vel.x > 0.0 {
                    self.player.pos.x = plat.rect.x - PLAYER_WIDTH;
                } else {
                    self.player.pos.x = plat.rect.right();
                }
                self.player.vel.x = -self.player.vel.x * 0.55;
                bumped = true;
                p_box = self.player.hitbox();
            }
        }

        self.player.pos.y += self.player.vel.y * dt;
        p_box = self.player.hitbox();
        for plat in &self.level.platforms {
            if plat.kind == PlatformKind::Solid && p_box.intersects(plat.rect) {
                if self.player.vel.y > 0.0 {
                    self.player.pos.y = plat.rect.y - PLAYER_HEIGHT;
                } else {
                    self.player.pos.y = plat.rect.bottom();
                }
                self.player.vel.y = -self.player.vel.y * 0.55;
                bumped = true;
                p_box = self.player.hitbox();
            }
        }

        if bumped && self.player.sub_wall_cooldown <= 0.0 {
            self.player.sub_wall_cooldown = 0.55;
            self.player.sub_hull = (self.player.sub_hull - 18.0).max(0.0);
            self.camera.add_trauma(0.32);
            self.events.push(GameEvent::SubBump);
            if self.player.sub_hull <= 0.0 {
                self.player.health = 0;
            }
        }
    }

    fn try_latch_whip_hook(&mut self) -> bool {
        let p_center = self.player.center();
        let mut best: Option<(usize, f32)> = None;
        for (idx, hook) in self.level.whip_hooks.iter().enumerate() {
            let dist = p_center.distance(hook.pos);
            if dist <= WHIP_SWING_LATCH_RADIUS && hook.pos.y <= p_center.y + 42.0 {
                match best {
                    None => best = Some((idx, dist)),
                    Some((_, best_dist)) if dist < best_dist => best = Some((idx, dist)),
                    _ => {}
                }
            }
        }

        if let Some((hook_idx, dist)) = best {
            let hook_pos = self.level.whip_hooks[hook_idx].pos;
            let rope_len = dist.clamp(48.0, 126.0);
            let rel = p_center - hook_pos;
            let angle = rel.x.atan2(rel.y).clamp(-1.35, 1.35);
            let tangential_vel = self.player.vel.x * angle.cos() - self.player.vel.y * angle.sin();
            let raw_angular = tangential_vel / rope_len;
            let angular_vel = if raw_angular.abs() < 1.2 {
                self.player.facing.sign() * 2.4
            } else {
                raw_angular.clamp(-6.0, 6.0)
            };
            self.player.swing = Some(WhipSwing {
                hook_index: hook_idx,
                rope_len,
                angle,
                angular_vel,
                hold_timer: 0.0,
            });
            self.player.on_ground = false;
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
                vy.min(-120.0)
            };
            self.player.swing_cooldown = WHIP_SWING_COOLDOWN;
            if with_jump_boost {
                self.player.scale_x = 0.78;
                self.player.scale_y = 1.25;
                self.events.push(GameEvent::Jump);
            }
        }
    }

    fn update_whip_swing_physics(&mut self, dt: f32, move_x: i8, move_y: i8, input: &InputState) {
        if input.jump_pressed {
            self.release_whip_swing(true);
            return;
        }
        if let Some(mut swing) = self.player.swing {
            swing.hold_timer += dt;
            let hook_pos = self.level.whip_hooks[swing.hook_index].pos;
            // Up/Down climbs up or lowers down the whip rope!
            if move_y != 0 {
                swing.rope_len = (swing.rope_len + (move_y as f32) * 85.0 * dt).clamp(38.0, 128.0);
            }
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
                let jump_mult = if self.player.on_hamster { 1.12 } else { 1.0 };
                self.player.vel.y = JUMP_VELOCITY * jump_mult;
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
            } else if self.player.on_hamster {
                1.45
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

        // Bathysphere Submarine Docks & AirStations (Down the Tubes).
        for dock in &mut self.level.submarine_docks {
            if !dock.used && p_box.intersects(dock.rect) {
                dock.used = true;
                self.player.in_submarine = dock.enter;
                if dock.enter {
                    self.player.sub_oxygen = 100.0;
                    self.player.sub_hull = 100.0;
                    self.player.swing = None;
                    self.effects.spawn_floating_text(
                        self.player.center(),
                        "U-BOOT AKTIV!",
                        [110, 240, 255],
                        1.2,
                    );
                } else {
                    self.effects.spawn_floating_text(
                        self.player.center(),
                        "U-BOOT VERLASSEN",
                        [110, 255, 160],
                        1.1,
                    );
                }
                self.events.push(GameEvent::CheckpointActivated);
            }
        }

        if self.player.in_submarine {
            for station in &self.level.air_stations {
                if p_box.intersects(station.rect)
                    && (self.player.sub_oxygen < 99.0 || self.player.sub_hull < 99.0)
                {
                    self.player.sub_oxygen = 100.0;
                    self.player.sub_hull = (self.player.sub_hull + 25.0).min(100.0);
                    self.effects.spawn_floating_text(
                        station.rect.center(),
                        "LUFT 100%!",
                        [115, 255, 200],
                        1.0,
                    );
                    self.events.push(GameEvent::PickupCollected);
                }
            }
        }

        // Pocket-Hamster Mount Docks (Level 5).
        for dock in &mut self.level.hamster_mounts {
            if !dock.used && p_box.intersects(dock.rect) {
                dock.used = true;
                self.player.on_hamster = dock.mount;
                self.effects.spawn_floating_text(
                    self.player.center(),
                    if dock.mount {
                        "TASCHEN-HAMSTER!"
                    } else {
                        "HAMSTER VERLASSEN"
                    },
                    [255, 215, 110],
                    1.1,
                );
                self.events.push(GameEvent::CheckpointActivated);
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
        let on_hamster = self.player.on_hamster;
        let mut contact_damage_dir = None;
        let mut new_projectiles: Vec<Projectile> = Vec::new();
        let mut fired_fireball = false;
        let mut trampled_hits: Vec<(Vec2, u32, bool)> = Vec::new();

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
                EnemyKind::PsychoCrow | EnemyKind::DemonImp => {
                    let dist = enemy.center().distance(player_center);
                    let swoop_speed = if enemy.kind == EnemyKind::DemonImp {
                        185.0
                    } else {
                        165.0
                    };
                    if dist < 245.0 && enemy.attack_cooldown <= 0.0 {
                        enemy.aggro = true;
                    }
                    if enemy.aggro {
                        let target = Vec2::new(player_center.x, player_center.y - 18.0);
                        let dir = (target - enemy.center()).normalized_or_zero();
                        enemy.vel = dir * swoop_speed;
                        enemy.pos += enemy.vel * dt;
                        enemy.facing = if enemy.vel.x >= 0.0 {
                            Facing::Right
                        } else {
                            Facing::Left
                        };
                        if dist < 52.0 || enemy.state_timer > 2.2 {
                            enemy.aggro = false;
                            enemy.attack_cooldown = 1.5;
                            enemy.state_timer = 0.0;
                        }
                    } else {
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
                EnemyKind::Snowman => {
                    if enemy.pos.x <= enemy.patrol_min_x {
                        enemy.vel.x = 35.0;
                    } else if enemy.pos.x >= enemy.patrol_max_x {
                        enemy.vel.x = -35.0;
                    }
                    enemy.pos.x = (enemy.pos.x + enemy.vel.x * dt)
                        .clamp(enemy.patrol_min_x, enemy.patrol_max_x);
                    enemy.facing = if player_center.x >= enemy.center().x {
                        Facing::Right
                    } else {
                        Facing::Left
                    };
                    if enemy.center().distance(player_center) < 340.0
                        && enemy.attack_cooldown <= 0.0
                    {
                        enemy.attack_cooldown = 1.9;
                        let dir_sign = enemy.facing.sign();
                        new_projectiles.push(Projectile {
                            pos: Vec2::new(enemy.center().x + dir_sign * 14.0, enemy.pos.y + 14.0),
                            vel: Vec2::new(dir_sign * 215.0, -145.0),
                            radius: 7.5,
                            kind: ProjectileKind::Fireball,
                            damage: 15,
                            from_player: false,
                            lifetime: 2.8,
                            gravity_scale: 0.25,
                            alive: true,
                        });
                        fired_fireball = true;
                    }
                }
                EnemyKind::TubeFish => {
                    let dist = enemy.center().distance(player_center);
                    if dist < 210.0 {
                        let dir = (player_center - enemy.center()).normalized_or_zero();
                        enemy.vel = dir * 130.0;
                        enemy.pos += enemy.vel * dt;
                    } else {
                        if enemy.pos.x <= enemy.patrol_min_x {
                            enemy.vel.x = 90.0;
                        } else if enemy.pos.x >= enemy.patrol_max_x {
                            enemy.vel.x = -90.0;
                        } else if enemy.vel.x.abs() < 10.0 {
                            enemy.vel.x = 90.0;
                        }
                        enemy.pos.x += enemy.vel.x * dt;
                        let target_y = enemy.home_pos.y + (enemy.state_timer * 3.0).sin() * 18.0;
                        enemy.pos.y = approach(enemy.pos.y, target_y, 80.0 * dt);
                    }
                    enemy.facing = if enemy.vel.x >= 0.0 {
                        Facing::Right
                    } else {
                        Facing::Left
                    };
                }
                EnemyKind::LabMutant => {
                    if (enemy.center().x - player_center.x).abs() < 230.0 {
                        let chase_dir = if player_center.x >= enemy.center().x {
                            1.0
                        } else {
                            -1.0
                        };
                        enemy.vel.x = chase_dir * 125.0;
                    } else if enemy.pos.x <= enemy.patrol_min_x {
                        enemy.vel.x = 68.0;
                    } else if enemy.pos.x >= enemy.patrol_max_x {
                        enemy.vel.x = -68.0;
                    }
                    enemy.pos.x = (enemy.pos.x + enemy.vel.x * dt)
                        .clamp(enemy.patrol_min_x, enemy.patrol_max_x);
                    let hop = (enemy.state_timer * 4.5).sin().abs() * 14.0;
                    enemy.pos.y = enemy.home_pos.y - hop;
                    enemy.facing = if enemy.vel.x >= 0.0 {
                        Facing::Right
                    } else {
                        Facing::Left
                    };
                }
                EnemyKind::Eyeball => {
                    if enemy.pos.x <= enemy.patrol_min_x {
                        enemy.vel.x = 75.0;
                    } else if enemy.pos.x >= enemy.patrol_max_x {
                        enemy.vel.x = -75.0;
                    }
                    enemy.pos.x += enemy.vel.x * dt;
                    enemy.pos.y = enemy.home_pos.y + (enemy.state_timer * 3.2).sin() * 16.0;
                    enemy.facing = if player_center.x >= enemy.center().x {
                        Facing::Right
                    } else {
                        Facing::Left
                    };
                    if enemy.center().distance(player_center) < 330.0
                        && enemy.attack_cooldown <= 0.0
                    {
                        enemy.attack_cooldown = 2.0;
                        let dir = (player_center - enemy.center()).normalized_or_zero();
                        new_projectiles.push(Projectile {
                            pos: enemy.center() + dir * 16.0,
                            vel: Vec2::new(dir.x * 230.0, dir.y * 180.0 - 40.0),
                            radius: 7.5,
                            kind: ProjectileKind::AcidBlob,
                            damage: 15,
                            from_player: false,
                            lifetime: 2.8,
                            gravity_scale: 0.18,
                            alive: true,
                        });
                    }
                }
                EnemyKind::HiveWasp => {
                    let dist = enemy.center().distance(player_center);
                    if dist < 240.0 {
                        let dir = (player_center - enemy.center()).normalized_or_zero();
                        enemy.vel = dir * 175.0;
                        enemy.pos += enemy.vel * dt;
                    } else {
                        if enemy.pos.x <= enemy.patrol_min_x {
                            enemy.vel.x = 88.0;
                        } else if enemy.pos.x >= enemy.patrol_max_x {
                            enemy.vel.x = -88.0;
                        }
                        enemy.pos.x += enemy.vel.x * dt;
                        enemy.pos.y = enemy.home_pos.y + (enemy.state_timer * 4.2).sin() * 20.0;
                    }
                    enemy.facing = if enemy.vel.x >= 0.0 {
                        Facing::Right
                    } else {
                        Facing::Left
                    };
                }
            }

            if player_box.intersects(enemy.bounds()) {
                if on_hamster {
                    let killed = enemy.damage(3);
                    trampled_hits.push((enemy.center(), enemy.score_value, killed));
                } else if contact_damage_dir.is_none() {
                    let dir = if player_center.x < enemy.center().x {
                        -1.0
                    } else {
                        1.0
                    };
                    contact_damage_dir = Some(dir);
                }
            }
        }

        self.projectiles.extend(new_projectiles);
        if fired_fireball {
            self.events.push(GameEvent::FireballFired);
        }

        for (center, score_value, killed) in trampled_hits {
            self.on_enemy_damaged(center, score_value, killed);
        }

        if let Some(dir) = contact_damage_dir {
            self.damage_player(15, dir);
        }
    }

    fn update_peter_puppy(&mut self, dt: f32) {
        let mut peter = match self.peter_puppy.take() {
            Some(p) => p,
            None => return,
        };
        if peter.reached_house {
            self.peter_puppy = Some(peter);
            return;
        }

        peter.whip_cooldown = (peter.whip_cooldown - dt).max(0.0);
        peter.attack_cooldown = (peter.attack_cooldown - dt).max(0.0);

        if peter.monster_timer > 0.0 {
            peter.monster_timer = (peter.monster_timer - dt).max(0.0);
            let p_center = self.player.center();
            let chase_dir = if p_center.x >= peter.center().x {
                1.0
            } else {
                -1.0
            };
            peter.vel.x = approach(peter.vel.x, chase_dir * 205.0, 720.0 * dt);
            if peter.on_ground {
                peter.vel.y = -320.0;
                peter.on_ground = false;
            }
            peter.vel.y = (peter.vel.y + 980.0 * dt).min(540.0);
            peter.pos += peter.vel * dt;

            for plat in &self.level.platforms {
                if peter.bounds().intersects(plat.rect) && peter.vel.y >= 0.0 {
                    peter.pos.y = plat.rect.y - peter.size.y;
                    peter.vel.y = 0.0;
                    peter.on_ground = true;
                }
            }

            if peter.bounds().intersects(self.player.hitbox()) && peter.attack_cooldown <= 0.0 {
                peter.attack_cooldown = 0.85;
                self.damage_player(20, chase_dir);
            }

            if peter.monster_timer <= 0.0 {
                peter.pos = peter.safe_pos;
                peter.vel = Vec2::new(74.0, 0.0);
                peter.on_ground = true;
            }
            self.peter_puppy = Some(peter);
            return;
        }

        // Check whip launch by Jim over craters & obstacles!
        if peter.whip_cooldown <= 0.0 {
            if let Some(whip_box) = self.player.whip_hitbox() {
                if whip_box.intersects(peter.bounds()) {
                    peter.whip_cooldown = 0.45;
                    peter.vel = Vec2::new(225.0, -420.0);
                    peter.on_ground = false;
                    self.score += 150;
                    self.effects.spawn_floating_text(
                        peter.center(),
                        "WUFF! +150",
                        [255, 225, 120],
                        0.85,
                    );
                    self.events.push(GameEvent::PeterWhipped);
                }
            }
        }

        if peter.on_ground {
            peter.vel.x = approach(peter.vel.x, 74.0, 420.0 * dt);
        }
        peter.vel.y = (peter.vel.y + 980.0 * dt).min(560.0);
        peter.pos += peter.vel * dt;
        peter.on_ground = false;
        let p_rect = peter.bounds();
        for plat in &self.level.platforms {
            if p_rect.intersects(plat.rect)
                && peter.vel.y >= 0.0
                && p_rect.bottom() - peter.vel.y * dt <= plat.rect.y + 12.0
            {
                peter.pos.y = plat.rect.y - peter.size.y;
                peter.vel.y = 0.0;
                peter.on_ground = true;
                peter.safe_pos = Vec2::new((peter.pos.x - 16.0).max(80.0), peter.pos.y);
                break;
            }
        }

        // Hazard, bottom pit, or living enemy transforms Peter into Monster!
        let mut hurt_peter = peter.pos.y > self.level.height - 40.0;
        if !hurt_peter {
            let cur_bounds = peter.bounds();
            for haz in &self.level.hazards {
                if cur_bounds.intersects(haz.rect) {
                    hurt_peter = true;
                    break;
                }
            }
            if !hurt_peter {
                for enemy in &self.level.enemies {
                    if enemy.alive && cur_bounds.intersects(enemy.bounds()) {
                        hurt_peter = true;
                        break;
                    }
                }
            }
        }

        if hurt_peter {
            peter.monster_timer = 2.6;
            peter.vel.y = -240.0;
            peter.on_ground = false;
            self.effects.spawn_floating_text(
                peter.center(),
                "GRRR! MONSTER-PETE!",
                [255, 110, 110],
                1.2,
            );
            self.events.push(GameEvent::PeterMonster);
            self.peter_puppy = Some(peter);
            return;
        }

        if peter.pos.x >= peter.house_x {
            peter.reached_house = true;
            self.score += 2500;
            self.show_toast("PETER GERETTET!", 2.5);
            self.events.push(GameEvent::BossDefeated);
            self.record_run(true);
            self.screen = GameScreen::LevelClear;
            self.menu_cursor = 0;
        }

        self.peter_puppy = Some(peter);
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
            BossStepSignal::Fireball => {
                self.events.push(GameEvent::FireballFired);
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
            self.record_run(true);
            if self.campaign_mode && self.current_stage.next().is_none() {
                self.campaign_score += self.score;
                self.screen = GameScreen::CampaignClear;
            } else {
                self.screen = GameScreen::LevelClear;
            }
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
        let scaled_amount = ((amount as f32)
            * self.save_data.settings.difficulty.damage_multiplier())
        .round()
        .max(1.0) as i32;
        if self.player.take_damage(scaled_amount, knockback_dir) {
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
            self.record_run(false);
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
