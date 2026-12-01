//! Game constants, physics parameters, combat tuning, and German UI labels.

pub const WINDOW_TITLE: &str = "RegenwurmJakob — New Junk City";
pub const WINDOW_WIDTH: u32 = 1280;
pub const WINDOW_HEIGHT: u32 = 720;

/// Logical 16:9 viewport size used for consistent gameplay and camera framing.
pub const VIRTUAL_WIDTH: f32 = 640.0;
pub const VIRTUAL_HEIGHT: f32 = 360.0;

/// Classic SNES 4:3 viewport width when retro aspect ratio mode is enabled.
pub const RETRO_4_3_WIDTH: f32 = 480.0;

/// Fixed simulation timestep (120 Hz) for deterministic, frame-rate independent physics.
pub const FIXED_DT: f32 = 1.0 / 120.0;
pub const MAX_FRAME_DT: f32 = 0.05;

// --- Feel-Derived Platformer Physics ---
// Derived from desired jump arc: h = (g * t^2) / 2, v0 = -2h / t.
pub const JUMP_HEIGHT: f32 = 122.0;
pub const TIME_TO_APEX: f32 = 0.36;
pub const RISE_GRAVITY: f32 = (2.0 * JUMP_HEIGHT) / (TIME_TO_APEX * TIME_TO_APEX);
pub const JUMP_VELOCITY: f32 = -(2.0 * JUMP_HEIGHT) / TIME_TO_APEX;
pub const FALL_GRAVITY: f32 = RISE_GRAVITY * 1.75;
pub const APEX_GRAVITY_MULT: f32 = 0.55;
pub const APEX_VEL_THRESHOLD: f32 = 48.0;
pub const MAX_FALL_SPEED: f32 = 560.0;
pub const HELI_MAX_FALL_SPEED: f32 = 78.0;

pub const COYOTE_TIME: f32 = 0.10;
pub const JUMP_BUFFER_TIME: f32 = 0.12;
pub const VARIABLE_JUMP_CUT: f32 = 0.45;
pub const DROP_THROUGH_TIME: f32 = 0.18;
pub const CORNER_CORRECTION_PX: f32 = 4.0;

pub const PLAYER_RUN_SPEED: f32 = 235.0;
pub const PLAYER_CROUCH_SPEED_MULT: f32 = 0.0;
pub const GROUND_ACCEL: f32 = 2200.0;
pub const GROUND_DECEL: f32 = 2400.0;
pub const AIR_ACCEL: f32 = 1500.0;
pub const AIR_DECEL: f32 = 650.0;

pub const PLAYER_WIDTH: f32 = 26.0;
pub const PLAYER_HEIGHT: f32 = 44.0;
pub const PLAYER_CROUCH_HEIGHT: f32 = 28.0;

// --- Combat & Signature Moves ---
pub const PLASMA_SPEED: f32 = 540.0;
pub const PLASMA_COOLDOWN: f32 = 0.13;
pub const PLASMA_DAMAGE: i32 = 1;
pub const PLASMA_REGEN_CAP: i32 = 100;
pub const PLASMA_MAX: i32 = 1000;
pub const PLASMA_REGEN_PER_SEC: f32 = 14.0;

pub const MEGA_SPEED: f32 = 460.0;
pub const MEGA_COOLDOWN: f32 = 0.32;
pub const MEGA_DAMAGE: i32 = 5;

pub const WHIP_DURATION: f32 = 0.24;
pub const WHIP_ACTIVE_START: f32 = 0.05;
pub const WHIP_ACTIVE_END: f32 = 0.18;
pub const WHIP_COOLDOWN: f32 = 0.30;
pub const WHIP_REACH: f32 = 76.0;
pub const WHIP_DAMAGE: i32 = 3;

pub const WHIP_SWING_LATCH_RADIUS: f32 = 165.0;
pub const WHIP_SWING_GRAVITY: f32 = 920.0;
pub const WHIP_SWING_PUMP: f32 = 8.5;
pub const WHIP_SWING_DAMPING: f32 = 0.997;
pub const WHIP_SWING_COOLDOWN: f32 = 0.22;
pub const WHIP_SWING_MIN_HOLD_TIME: f32 = 0.22;

pub const TIRE_BOUNCE_VEL: f32 = -820.0;
pub const TIRE_SUPER_BOUNCE_VEL: f32 = -1020.0;

pub const START_HEALTH: i32 = 100;
pub const MAX_SUPER_HEALTH: i32 = 200;
pub const START_LIVES: i32 = 3;
pub const INVULN_DURATION: f32 = 1.2;
/// Every time the stage score crosses another multiple of this, the player earns a life.
pub const EXTRA_LIFE_SCORE_STEP: u32 = 20_000;
/// Short grace period after a pit rescue so the player can re-orient.
pub const PIT_RESCUE_INVULN: f32 = 1.6;
pub const HURT_DURATION: f32 = 0.28;

// --- German User-Facing UI Labels ---
pub const UI_TITLE_SUBTITLE: &str = "Earthworm Jim — New Junk City (1:1 MVP)";
pub const UI_GROOVY: &str = "GROOVY!";
pub const UI_COW_LAUNCHED: &str = "KUH IN DEN ORBIT!";
pub const UI_CHECKPOINT_HIT: &str = "CHECKPOINT!";
pub const UI_EXTRA_LIFE: &str = "EXTRALEBEN!";
pub const UI_PIT_RESCUE: &str = "AUTSCH! ZURÜCK AUF FESTEM BODEN";
