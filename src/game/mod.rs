//! Engine-independent game state, fixed-timestep simulation loop, physics, combat, and AI.

mod actors;
pub mod andy_asteroids;
pub mod boss;
pub mod boss_talk;
pub mod camera;
mod combat;
pub mod constants;
pub mod decor;
pub mod effects;
pub mod entities;
pub mod gadgets;
pub mod garden;
pub mod ghost;
pub mod gnomes;
pub mod level;
pub mod math;
pub mod medals;
mod menus;
pub mod player;
mod player_physics;
mod population;
mod progression;
pub mod save;
pub mod snot_a_problem;
pub mod terrain;
pub mod tips;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_compost;
#[cfg(test)]
mod tests_explore;
#[cfg(test)]
mod tests_monkey;
#[cfg(test)]
mod tests_progression;

use andy_asteroids::AndyAsteroidsState;
use boss::{BossKind, BossPhase, BossStepSignal, ChuckBoss, CowOrbitFinale};
use boss_talk::BossTalk;
use camera::GameCamera;
use constants::{
    AIR_ACCEL, AIR_DECEL, AIR_DRAG, APEX_GRAVITY_MULT, APEX_VEL_THRESHOLD, CORNER_CORRECTION_PX,
    COYOTE_TIME, DROP_THROUGH_TIME, DUEL_SIGN_SECS, ENTRANCE_BACK_SECS, EXTRA_LIFE_SCORE_STEP,
    FALL_GRAVITY, FIXED_DT, GROUND_ACCEL, GROUND_DECEL, HELI_BRAKE, HELI_MAX_FALL_SPEED,
    JUMP_BUFFER_TIME, JUMP_HEIGHT, JUMP_VELOCITY, MAX_FALL_SPEED, MAX_FRAME_DT, MAX_SUPER_HEALTH,
    MEGA_COOLDOWN, MEGA_DAMAGE, MEGA_SPEED, PLASMA_COOLDOWN, PLASMA_DAMAGE, PLASMA_MAX,
    PLASMA_REGEN_CAP, PLASMA_REGEN_PER_SEC, PLASMA_SPEED, PLAYER_HEIGHT, PLAYER_RUN_SPEED,
    PLAYER_WIDTH, RETRO_4_3_WIDTH, RISE_GRAVITY, START_LIVES, TIRE_BOUNCE_VEL,
    TIRE_SUPER_BOUNCE_VEL, UI_CHECKPOINT_HIT, UI_COW_LAUNCHED, UI_GROOVY, VARIABLE_JUMP_CUT,
    VIRTUAL_WIDTH, WHIP_BOSS_DAMAGE, WHIP_COOLDOWN, WHIP_DAMAGE, WHIP_DURATION,
    WHIP_SWING_COOLDOWN, WHIP_SWING_KICK, WHIP_SWING_LATCH_RADIUS, WHIP_SWING_MIN_HOLD_TIME,
    WHIP_SWING_MIN_LEN,
};
use effects::{EffectsState, ParticleKind};
use entities::{EnemyKind, PeterPuppy, PickupKind, Projectile, ProjectileKind};
use garden::GardenState;
use ghost::{GhostRecorder, GhostTrack};
use level::{LevelData, Platform, PlatformKind, StageId};
use math::{approach, Rect, Vec2};
use player::{Facing, Player, WhipSwing};
use save::{CampaignProgress, SaveData};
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
    /// Original puzzle game "Jakobs Garten".
    Garden,
    /// Title page of "Jakobs Garten" with room choice.
    GardenTitle,
    Paused,
    LevelClear,
    CampaignClear,
    GameOver,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameEvent {
    PlasmaFired,
    DenturesWound,
    SockThrown,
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
    AcidSpat,
    SporesPuffed,
    Splash,
    TrumpetBlast,
    /// A blowing flower lifts one half of the worm.
    WindGust,
    Flushed,
    RaceFinished,
    /// The gullet draws breath and sneezes.
    Sneeze,
    SubBump,
    BungeeSnap,
    PeterWhipped,
    PeterMonster,
    DecorHit,
    TailThrown,
    TailJoined,
    TailSpring,
    BeetleBite,
    GateMoved,
    SoilDug,
    MoleRoar,
    RoomCleared,
    AssetReloaded,
    MenuMove,
    MenuSelect,
}

impl GameEvent {
    /// How much the gamepad shakes along, from 0 to 1.
    pub fn rumble(self) -> f32 {
        match self {
            GameEvent::PlayerDied | GameEvent::BossDefeated | GameEvent::CowOrbitLanded => 1.0,
            GameEvent::BossRoar | GameEvent::RaceFinished => 0.75,
            GameEvent::PlayerHurt | GameEvent::PeterMonster | GameEvent::MegaFired => 0.6,
            GameEvent::CompactorSlam
            | GameEvent::TrumpetBlast
            | GameEvent::Flushed
            | GameEvent::BungeeSnap
            | GameEvent::CowLaunched
            | GameEvent::RocketBoost => 0.45,
            GameEvent::EnemyDefeated | GameEvent::SubBump | GameEvent::Splash => 0.3,
            GameEvent::BossHit | GameEvent::PeterWhipped => 0.18,
            _ => 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DisplaySettings {
    pub is_fullscreen: bool,
    pub retro_4_3: bool,
    pub crt_scanlines: bool,
    pub muted: bool,
    pub debug_overlay: bool,
    /// Hides the best-time speedrun ghost (toggled with `F7`).
    pub hide_ghost: bool,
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

    pub fn toggle_ghost(&mut self) -> bool {
        self.hide_ghost = !self.hide_ghost;
        !self.hide_ghost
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
    pub garden: GardenState,
    /// Room chosen on the level select; later rooms unlock by reaching them.
    pub garden_start_room: usize,
    /// Dewdrops that were available in the finished garden run.
    pub garden_dewdrop_total: usize,
    pub peter_puppy: Option<PeterPuppy>,
    pub camera: GameCamera,
    pub effects: EffectsState,
    pub projectiles: Vec<Projectile>,
    pub events: Vec<GameEvent>,
    pub save_data: SaveData,
    pub save_dirty: bool,
    pub hills: Vec<terrain::Hill>,
    pub decor: Vec<decor::Decor>,
    pub gamepad_name: Option<String>,
    /// Whether the last input came from the gamepad; decides which buttons are shown.
    pub uses_gamepad: bool,
    pub score: u32,
    pub campaign_score: u32,
    /// Choice on the title page: start over although there is saved progress.
    pub campaign_from_start: bool,
    pub elapsed_time: f32,
    pub enemies_defeated: u32,
    pub cow_launched: bool,
    pub current_checkpoint: Vec2,
    pub boss_arena_locked: bool,
    /// Time since the dumpling reached its pot.
    pub homecoming: Option<f32>,
    /// Seconds left of the scene in which Jakob loses a life.
    pub death_scene: Option<f32>,
    pub boss_talk: BossTalk,
    /// Seconds left of the boss's entrance; `None` until it has begun in this run.
    pub boss_entrance: Option<f32>,
    pub paused_from_screen: GameScreen,
    pub settings_return_screen: GameScreen,
    pub menu_cursor: usize,
    pub should_exit: bool,
    pub request_fullscreen_toggle: bool,
    pub request_asset_reload: bool,
    pub toast_message: Option<(String, f32)>,
    pub sim_time: f32,
    /// Last position where the player stood on stable, hazard-free ground (pit rescue target).
    pub last_safe_ground: Option<Vec2>,
    /// Air station visited last; a life lost in the submarine goes on from there.
    pub last_air_station: Option<Vec2>,
    /// Stage score at which the next bonus life is awarded.
    pub next_extra_life_score: u32,
    /// Path of the current attempt, saved as the stage ghost when it sets a new best time.
    pub ghost_recorder: GhostRecorder,
    /// Best-time ghost replayed alongside the current attempt, if one exists.
    pub ghost_playback: Option<GhostTrack>,
    /// Set on level clear when this run replaced the stored best time.
    pub new_best_time: bool,
    accumulator: f32,
    latched_input: InputState,
    heli_sfx_timer: f32,
}

impl GameState {
    pub fn new() -> Self {
        let mut level = LevelData::build_new_junk_city();
        let hills = terrain::raise_hills(&mut level);
        let player = Player::new(level.player_spawn);
        let boss = level.initial_boss.clone();
        let camera = GameCamera::new(player.center());
        let current_checkpoint = level.player_spawn;
        let decor = decor::place_decor(&level, &hills);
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
            garden: GardenState::new(),
            garden_start_room: 0,
            garden_dewdrop_total: 0,
            peter_puppy: None,
            camera,
            effects: EffectsState::new(),
            projectiles: Vec::new(),
            events: Vec::new(),
            save_data: SaveData::default(),
            save_dirty: false,
            hills,
            decor,
            gamepad_name: None,
            uses_gamepad: false,
            score: 0,
            campaign_score: 0,
            campaign_from_start: false,
            elapsed_time: 0.0,
            enemies_defeated: 0,
            cow_launched: false,
            current_checkpoint,
            boss_arena_locked: false,
            boss_entrance: None,
            boss_talk: BossTalk::default(),
            death_scene: None,
            homecoming: None,
            paused_from_screen: GameScreen::Playing,
            settings_return_screen: GameScreen::Title,
            menu_cursor: 0,
            should_exit: false,
            request_fullscreen_toggle: false,
            request_asset_reload: false,
            toast_message: None,
            sim_time: 0.0,
            last_safe_ground: None,
            last_air_station: None,
            next_extra_life_score: EXTRA_LIFE_SCORE_STEP,
            ghost_recorder: GhostRecorder::new(),
            ghost_playback: None,
            new_best_time: false,
            accumulator: 0.0,
            latched_input: InputState::default(),
            heli_sfx_timer: 0.0,
        }
    }

    /// Takes over loaded save data, including the garden room to continue with.
    pub fn apply_save(&mut self, data: SaveData) {
        self.garden_start_room = data.garden_last;
        self.save_data = data;
        if self.save_data.campaign.is_none() {
            self.save_data.campaign = self.progress_of_older_saves();
        }
    }

    /// Files from before the campaign was saved only know the cleared stages: go on after them.
    fn progress_of_older_saves(&self) -> Option<CampaignProgress> {
        let done = &self.save_data.completed_stages;
        let finale = StageId::Buttville.index();
        if !done[0] || done[finale] {
            return None;
        }
        let stage = (1..=finale).find(|&i| !done[i])?;
        Some(CampaignProgress {
            stage,
            lives: self.save_data.settings.difficulty.start_lives().max(1),
            mega: 3,
            score: 0,
        })
    }

    /// Remembers which device was used last. Without any input nothing changes.
    pub fn note_input_device(&mut self, keyboard: &InputState, gamepad: &InputState) {
        let idle = InputState::default();
        if *gamepad != idle {
            self.uses_gamepad = true;
        } else if *keyboard != idle {
            self.uses_gamepad = false;
        }
    }

    pub fn show_toast(&mut self, msg: impl Into<String>, secs: f32) {
        self.toast_message = Some((msg.into(), secs.max(0.1)));
    }

    /// Starts the full 8-stage campaign from Level 1 (New Junk City).
    pub fn start_new_game(&mut self) {
        self.campaign_mode = true;
        self.campaign_score = 0;
        self.campaign_from_start = false;
        self.start_stage(StageId::NewJunkCity, false);
    }

    /// Goes on with the saved campaign, or starts it if there is none.
    pub fn continue_campaign(&mut self) {
        let Some(progress) = self.save_data.campaign else {
            self.start_new_game();
            return;
        };
        self.campaign_mode = true;
        self.campaign_score = progress.score;
        self.player.lives = progress.lives;
        self.player.mega_ammo = progress.mega;
        self.start_stage(StageId::ALL[progress.stage], true);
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
        self.last_safe_ground = None;
        self.last_air_station = None;
        self.next_extra_life_score = EXTRA_LIFE_SCORE_STEP;
        self.ghost_recorder = GhostRecorder::new();
        self.ghost_playback = self.save_data.ghosts[stage.index()].clone();
        self.new_best_time = false;

        match stage {
            StageId::NewJunkCity
            | StageId::WhatTheHeck
            | StageId::DownTheTubes
            | StageId::LevelFive
            | StageId::ForPetesSake
            | StageId::Buttville
            | StageId::CompostCellar => {
                self.level = match stage {
                    StageId::NewJunkCity => LevelData::build_new_junk_city(),
                    StageId::WhatTheHeck => LevelData::build_what_the_heck(),
                    StageId::DownTheTubes => LevelData::build_down_the_tubes(),
                    StageId::LevelFive => LevelData::build_level_five(),
                    StageId::ForPetesSake => LevelData::build_for_petes_sake(),
                    StageId::Buttville => LevelData::build_buttville(),
                    StageId::CompostCellar => LevelData::build_compost_cellar(),
                    StageId::AndyAsteroids | StageId::SnotAProblem | StageId::Garden => {
                        unreachable!()
                    }
                };
                self.player = Player::new(self.level.player_spawn);
                self.player.lives = prev_lives;
                self.player.mega_ammo = prev_mega;
                if let Some((peter_pos, house_x)) = self.level.peter_spawn {
                    self.peter_puppy =
                        Some(PeterPuppy::new(peter_pos.x, peter_pos.y + 28.0, house_x));
                }
                self.level.add_upper_path();
                self.level.hide_gadgets();
                self.level.hide_gnomes(stage);
                population::populate(&mut self.level, self.save_data.settings.difficulty);
                self.hills = terrain::raise_hills(&mut self.level);
                self.decor = decor::place_decor(&self.level, &self.hills);
                let difficulty = self.save_data.settings.difficulty;
                let share = difficulty.boss_health_share();
                let boss = &mut self.level.initial_boss;
                boss.max_hp = (boss.max_hp as f32 * share) as i32;
                boss.hp = boss.max_hp;
                boss.pace = difficulty.enemy_pace();
                self.boss = boss.clone();
                self.cow_finale = CowOrbitFinale::new();
                self.camera = GameCamera::new(self.player.center());
                self.effects = EffectsState::new();
                self.projectiles.clear();
                self.current_checkpoint = self.level.player_spawn;
                self.boss_arena_locked = false;
                self.boss_entrance = None;
                self.boss_talk = BossTalk::default();
                self.death_scene = None;
                self.homecoming = None;
                self.screen = GameScreen::Playing;
            }
            StageId::AndyAsteroids => {
                self.player.lives = prev_lives;
                self.andy_race = AndyAsteroidsState::new();
                self.andy_race.pace = self.save_data.settings.difficulty.enemy_pace();
                self.screen = GameScreen::AndyAsteroids;
            }
            StageId::SnotAProblem => {
                self.player.lives = prev_lives;
                self.snot_duel = SnotAProblemState::new();
                self.snot_duel.pace = self.save_data.settings.difficulty.enemy_pace();
                self.screen = GameScreen::SnotAProblem;
            }
            StageId::Garden => {
                self.garden = GardenState::at_room(self.garden_start_room);
                self.garden_dewdrop_total = garden::dewdrops_from_room(self.garden_start_room);
                self.screen = GameScreen::Garden;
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
        let stage_index = self.current_stage.index();
        let beats_best = self.save_data.best_stage_times[stage_index]
            .is_none_or(|best| self.elapsed_time < best);
        self.new_best_time = cleared && beats_best;
        if self.new_best_time && !self.ghost_recorder.is_empty() {
            let track = self.ghost_recorder.finish(self.elapsed_time);
            self.save_data.ghosts[stage_index] = Some(track);
        }
        self.save_data.record_run(
            stage_index,
            total,
            self.elapsed_time,
            self.cow_launched,
            cleared,
        );
        // The race goes on either way, everything else has to be won.
        if self.campaign_mode && (cleared || self.current_stage == StageId::AndyAsteroids) {
            self.save_data.campaign = self.current_stage.next().map(|next| CampaignProgress {
                stage: next.index(),
                lives: self.player.lives,
                mega: self.player.mega_ammo,
                score: total,
            });
        }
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
            GameScreen::GardenTitle => {
                self.sim_time += clamped_dt;
                self.step_garden_title(input);
            }
            GameScreen::HighScores => self.step_high_scores(input),
            GameScreen::Controls => self.step_controls_screen(input),
            GameScreen::Settings => self.step_settings_menu(input),
            GameScreen::Paused => self.step_pause_menu(input),
            GameScreen::GameOver | GameScreen::LevelClear | GameScreen::CampaignClear => {
                self.sim_time += clamped_dt;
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
                    if self.andy_race.finish_age.is_none() {
                        self.elapsed_time += FIXED_DT;
                    }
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
                    if self.snot_duel.meal.is_none() {
                        self.elapsed_time += FIXED_DT;
                    }
                    if self.elapsed_time >= DUEL_SIGN_SECS {
                        self.snot_duel.step(FIXED_DT, &step_input, &mut self.events);
                    }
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
            GameScreen::Garden => {
                self.sim_time += clamped_dt;
                if input.pause_pressed {
                    self.paused_from_screen = GameScreen::Garden;
                    self.screen = GameScreen::Paused;
                    self.menu_cursor = 0;
                    self.events.push(GameEvent::MenuSelect);
                    return;
                }
                if input.restart_pressed {
                    self.garden.restart_room();
                    self.events.push(GameEvent::MenuSelect);
                    return;
                }

                self.garden.difficulty = self.save_data.settings.difficulty;
                self.garden.camera.view_size.x = if self.display.retro_4_3 {
                    RETRO_4_3_WIDTH
                } else {
                    VIRTUAL_WIDTH
                };
                self.latched_input.merge_latched(input);
                self.accumulator += clamped_dt;
                while self.accumulator >= FIXED_DT {
                    let mut step_input = *input;
                    step_input.merge_latched(&self.latched_input);
                    self.latched_input.consume_edges();
                    self.garden.step(FIXED_DT, &step_input, &mut self.events);
                    self.accumulator -= FIXED_DT;
                }
                self.elapsed_time = self.garden.time;
                self.score = self.garden.score;
                if let Some((room, time)) = self.garden.cleared_room.take() {
                    let level = self.garden.easiest.unwrap_or(self.garden.difficulty);
                    let (found, _) = self.garden.room_dewdrops();
                    if self.save_data.record_garden_dew(room, found) {
                        self.save_dirty = true;
                    }
                    if self.save_data.record_garden_room(level, room, time) {
                        self.save_dirty = true;
                        self.show_toast(format!("RAUM-BESTZEIT {time:.1} S"), 2.0);
                    }
                }
                if self.garden.room_index > self.save_data.garden_room {
                    self.save_data.garden_room = self.garden.room_index;
                    self.save_dirty = true;
                }
                // Saved on entering, so closing the window keeps the place as well.
                let resume_at = if self.garden.finished {
                    0
                } else {
                    self.garden.room_index
                };
                if self.save_data.garden_last != resume_at {
                    self.save_data.garden_last = resume_at;
                    self.save_dirty = true;
                }
                if self.garden.finished {
                    // Best times only count for runs through the whole garden.
                    if self.garden_start_room == 0 {
                        self.record_run(true);
                    } else {
                        self.new_best_time = false;
                        self.save_data.completed_stages[self.current_stage.index()] = true;
                        self.save_dirty = true;
                    }
                    self.screen = GameScreen::LevelClear;
                    self.menu_cursor = 0;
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
        let (focus, facing) = if self
            .boss_entrance
            .is_some_and(|left| left > ENTRANCE_BACK_SECS)
        {
            // Lifts the boss above the plate with its name.
            let below = Vec2::new(0.0, 52.0);
            (self.boss.center() + below, Facing::Left)
        } else {
            let p = &self.player;
            let jumping = !p.on_ground && !p.in_submarine && p.swing.is_none() && p.pipe.is_none();
            // Springs and trumpets take him higher than his own legs, there the picture follows.
            let center = p.center();
            let to_come = p.vel.y.min(0.0).powi(2) / (2.0 * RISE_GRAVITY);
            let lifted = self.camera.level_y - center.y + to_come > JUMP_HEIGHT + 8.0;
            let room = jumping.then_some(if lifted { 20.0 } else { JUMP_HEIGHT + 8.0 });
            let mut focus = self.camera.level_out(center, room);
            if p.in_submarine {
                // Dives in every direction, so it stays in the middle.
                focus.y += 50.0;
            }
            let fighting = self.boss_arena_locked && self.boss.phase != BossPhase::Defeated;
            if fighting {
                // Keeps both in the picture and does not turn around with every step.
                let to_boss = self.boss.center().x - focus.x;
                let room = (self.camera.view_size.x * 0.5 - 118.0).max(0.0);
                let shift = Vec2::new((to_boss * 0.5).clamp(-room, room), 0.0);
                let facing = if to_boss < 0.0 {
                    Facing::Left
                } else {
                    Facing::Right
                };
                (focus + shift, facing)
            } else {
                (focus, p.facing)
            }
        };
        let hook = self
            .player
            .swing
            .map(|s| self.level.whip_hooks[s.hook_index].pos);
        self.camera.rest_on(hook, dt);
        self.camera.update(focus, facing, world_bounds, dt);

        if self.run_death_scene(dt, input)
            || self.run_boss_entrance(dt)
            || self.run_homecoming(dt, input)
        {
            return;
        }

        if self.effects.hit_stop_timer > 0.0 {
            self.effects.hit_stop_timer = (self.effects.hit_stop_timer - dt).max(0.0);
            return;
        }

        if self.boss.phase != BossPhase::Defeated {
            self.elapsed_time += dt;
            self.ghost_recorder
                .record(self.elapsed_time, self.player.pos);
        }

        self.update_moving_platforms_and_compactors(dt);
        self.update_player(dt, input);
        self.track_safe_ground();
        self.update_cow_catapult(dt);
        self.update_pickups_and_checkpoints(dt);
        self.update_decor(dt);
        self.update_projectiles(dt);
        self.update_enemies(dt);
        self.update_peter_puppy(dt);
        self.update_boss_and_finale(dt);
        self.award_score_extra_lives();
        self.handle_player_death_check();
    }
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}
