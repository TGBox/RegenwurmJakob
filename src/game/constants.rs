//! Game constants, physics parameters, combat tuning, and German UI labels.

/// The duel begins when the sign has left; it would hide the fighters.
pub const DUEL_SIGN_SECS: f32 = 1.7;
/// Entrance of a boss: whole length, when it roars, how long before the end the camera returns.
pub const ENTRANCE_SECS: f32 = 2.4;
pub const ENTRANCE_ROAR_SECS: f32 = 0.55;
pub const ENTRANCE_BACK_SECS: f32 = 0.45;

pub const WINDOW_TITLE: &str = "Regenwurm Jakob";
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
/// Deceleration of a fast fall by the rotor, gravity included.
pub const HELI_BRAKE: f32 = 5500.0;

pub const COYOTE_TIME: f32 = 0.10;
pub const JUMP_BUFFER_TIME: f32 = 0.12;
pub const VARIABLE_JUMP_CUT: f32 = 0.45;
pub const DROP_THROUGH_TIME: f32 = 0.18;
pub const CORNER_CORRECTION_PX: f32 = 4.0;

pub const PLAYER_RUN_SPEED: f32 = 235.0;
pub const GROUND_ACCEL: f32 = 2200.0;
pub const GROUND_DECEL: f32 = 2400.0;
pub const AIR_ACCEL: f32 = 1500.0;
pub const AIR_DECEL: f32 = 650.0;
/// Slow loss of a speed above the running speed.
pub const AIR_DRAG: f32 = 160.0;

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
/// Bosses take less from the head, otherwise mashing the button beats them within seconds.
pub const WHIP_BOSS_DAMAGE: i32 = 2;

pub const WHIP_SWING_LATCH_RADIUS: f32 = 165.0;
pub const WHIP_SWING_GRAVITY: f32 = 920.0;
/// Sideways push in px/s² while a direction is held.
pub const WHIP_SWING_PUMP: f32 = 430.0;
/// Share of the swing that is lost per second.
pub const WHIP_SWING_DRAG: f32 = 0.10;
/// Slowest start of a swing in px/s.
pub const WHIP_SWING_KICK: f32 = 230.0;
/// Highest point of a swing, a little above the horizontal.
pub const WHIP_SWING_TOP: f32 = 1.75;
pub const WHIP_SWING_MIN_LEN: f32 = 38.0;
pub const WHIP_SWING_MAX_LEN: f32 = 128.0;
pub const WHIP_SWING_COOLDOWN: f32 = 0.22;
pub const WHIP_SWING_MIN_HOLD_TIME: f32 = 0.22;

/// Speed of the dumpling after a head attack. One hit close to the edge carries it over the
/// widest crater.
pub const DUMPLING_KICK_X: f32 = 330.0;
pub const DUMPLING_KICK_Y: f32 = -470.0;
pub const DUMPLING_GRAVITY: f32 = 980.0;
/// A hydrant only tosses it a little, below all flying enemies.
pub const DUMPLING_HYDRANT_HOP: f32 = -330.0;

/// The submarine takes damage from bumping into something faster than this.
pub const SUB_SAFE_SPEED: f32 = 90.0;

/// Speed inside of a drain pipe, at its outlet, and the color of what comes with Jakob.
pub const FLUSH_SPEED: f32 = 640.0;
pub const FLUSH_EXIT_SPEED: f32 = 700.0;
pub const FLUSH_WATER: [u8; 3] = [120, 215, 235];

/// Speed Jakob reaches in the air of a trumpet and how fast he gets there.
pub const TRUMPET_SPEED: f32 = 430.0;
pub const TRUMPET_PUSH: f32 = 5200.0;

pub const TIRE_BOUNCE_VEL: f32 = -820.0;
pub const TIRE_SUPER_BOUNCE_VEL: f32 = -1020.0;

pub const START_HEALTH: i32 = 100;
pub const MAX_SUPER_HEALTH: i32 = 200;
pub const START_LIVES: i32 = 3;
pub const INVULN_DURATION: f32 = 1.0;
/// Speed at which a hit throws Jakob back; far enough that running through costs the way too.
pub const KNOCKBACK_X: f32 = 260.0;
pub const KNOCKBACK_Y: f32 = -230.0;
/// Damage from touching an enemy.
pub const TOUCH_DAMAGE: i32 = 20;
/// After a lost life: enough to look around, step aside or fight whoever waits at the checkpoint.
pub const RESPAWN_INVULN: f32 = 2.8;
/// The dumpling comes home: whole scene, when it lands in its pot.
pub const HOMECOMING_SECS: f32 = 2.4;
pub const HOMECOMING_SPLASH: f32 = 0.6;
/// Jakob loses a life: whole scene, from when on it can be skipped, how long the iris takes.
pub const DEATH_SECS: f32 = 1.7;
pub const DEATH_SKIP_SECS: f32 = 0.5;
pub const IRIS_SECS: f32 = 0.4;
/// Every time the stage score crosses another multiple of this, the player earns a life.
pub const EXTRA_LIFE_SCORE_STEP: u32 = 20_000;
/// Short grace period after a pit rescue so the player can re-orient.
pub const PIT_RESCUE_INVULN: f32 = 1.6;
pub const HURT_DURATION: f32 = 0.28;

// --- German User-Facing UI Labels ---
pub const UI_TITLE_SUBTITLE: &str = "EIN WURM. EINE GIESSKANNE. KEIN PLAN.";
pub const UI_GROOVY: &str = "WURMIG GUT!";
pub const UI_COW_LAUNCHED: &str = "ZWERG IN DEN ORBIT!";
pub const UI_CHECKPOINT_HIT: &str = "CHECKPOINT!";
pub const UI_EXTRA_LIFE: &str = "EXTRALEBEN!";
pub const UI_PIT_RESCUE: &str = "AUTSCH! ZURÜCK AUF FESTEM BODEN";
