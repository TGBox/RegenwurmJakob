//! Player entity state, 8-way aiming, whip combat, swing pendulum, and health/ammo logic.

use super::constants::{
    HURT_DURATION, INVULN_DURATION, KNOCKBACK_X, KNOCKBACK_Y, MAX_SUPER_HEALTH, PLASMA_REGEN_CAP,
    PLAYER_CROUCH_HEIGHT, PLAYER_HEIGHT, PLAYER_WIDTH, RESPAWN_INVULN, START_HEALTH, START_LIVES,
    WHIP_ACTIVE_END, WHIP_ACTIVE_START, WHIP_DURATION, WHIP_REACH, WHIP_SWING_DRAG,
    WHIP_SWING_GRAVITY, WHIP_SWING_MAX_LEN, WHIP_SWING_MIN_LEN, WHIP_SWING_PUMP, WHIP_SWING_TOP,
};
use super::gadgets::Gadget;
use super::math::{approach, Rect, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Facing {
    Left,
    Right,
}

impl Facing {
    pub fn sign(self) -> f32 {
        match self {
            Facing::Left => -1.0,
            Facing::Right => 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AimDir {
    Right,
    UpRight,
    Up,
    UpLeft,
    Left,
    DownLeft,
    Down,
    DownRight,
}

impl AimDir {
    /// Returns the normalized direction vector corresponding to this 8-way aim direction.
    pub fn vector(self) -> Vec2 {
        const DIAG: f32 = std::f32::consts::FRAC_1_SQRT_2;
        match self {
            AimDir::Right => Vec2::new(1.0, 0.0),
            AimDir::UpRight => Vec2::new(DIAG, -DIAG),
            AimDir::Up => Vec2::new(0.0, -1.0),
            AimDir::UpLeft => Vec2::new(-DIAG, -DIAG),
            AimDir::Left => Vec2::new(-1.0, 0.0),
            AimDir::DownLeft => Vec2::new(-DIAG, DIAG),
            AimDir::Down => Vec2::new(0.0, 1.0),
            AimDir::DownRight => Vec2::new(DIAG, DIAG),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerAnimState {
    Idle,
    Run,
    Jump,
    Fall,
    Helicopter,
    Crouch,
    Whip,
    WhipSwing,
    Hurt,
    Dead,
}

/// Hit area of the head attack: a chain of squares from the body along the attack direction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WhipArea {
    pub squares: [Rect; 4],
}

impl WhipArea {
    fn new(from: Vec2, dir: Vec2) -> Self {
        const SIZE: f32 = 28.0;
        let first = PLAYER_WIDTH * 0.5 + SIZE * 0.5 - 4.0;
        let last = PLAYER_WIDTH * 0.5 + WHIP_REACH - SIZE * 0.5 - 4.0;
        let squares = std::array::from_fn(|i| {
            let along = first + (last - first) * i as f32 / 3.0;
            Rect::from_center(from + dir * along, SIZE, SIZE)
        });
        Self { squares }
    }

    pub fn intersects(&self, other: Rect) -> bool {
        self.squares.iter().any(|s| s.intersects(other))
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WhipSwing {
    pub hook_index: usize,
    pub rope_len: f32,
    /// Angle in radians measured downward from the hook (`0.0` = straight down, `+PI/2` = right).
    pub angle: f32,
    pub angular_vel: f32,
    pub hold_timer: f32,
}

impl WhipSwing {
    /// Pixels per second when the neck changes its length by itself.
    const REEL_SPEED: f32 = 420.0;

    /// Up and down change the length of the neck, a length out of range is pulled in quickly.
    pub fn reel_neck(&mut self, climb: f32, dt: f32) {
        const CLIMB_SPEED: f32 = 95.0;
        let range = WHIP_SWING_MIN_LEN..=WHIP_SWING_MAX_LEN;
        let before = self.rope_len;
        if range.contains(&before) {
            let wanted = before + climb * CLIMB_SPEED * dt;
            self.rope_len = wanted.clamp(*range.start(), *range.end());
        } else {
            let wanted = before.clamp(*range.start(), *range.end());
            self.rope_len = approach(before, wanted, Self::REEL_SPEED * dt);
        }
        // The speed along the arc stays the same.
        self.angular_vel *= before / self.rope_len;
    }

    pub fn shorten_neck(&mut self, dt: f32) {
        let before = self.rope_len;
        self.rope_len = (before - 2.0 * Self::REEL_SPEED * dt).max(before.min(WHIP_SWING_MIN_LEN));
        self.angular_vel *= before / self.rope_len;
    }

    /// Free pendulum: gravity alone turns him around, a held direction gives it a push.
    pub fn step_pendulum(&mut self, push: f32, dt: f32) {
        // Holding on against the swing brakes only a little, so it never dies.
        let with_swing = push * self.angular_vel >= 0.0;
        let push = push * WHIP_SWING_PUMP * if with_swing { 1.0 } else { 0.2 };
        let (sin, cos) = self.angle.sin_cos();
        let pull = push * cos.max(0.0) - WHIP_SWING_GRAVITY * sin;
        self.angular_vel += pull / self.rope_len * dt;
        self.angular_vel *= 1.0 - WHIP_SWING_DRAG * dt;
        // Never faster than a fall from the highest point allows.
        let height = (cos - WHIP_SWING_TOP.cos()).max(0.0);
        let fastest = (2.0 * WHIP_SWING_GRAVITY / self.rope_len * height).sqrt();
        if self.angle.abs() < WHIP_SWING_TOP {
            self.angular_vel = self.angular_vel.clamp(-fastest, fastest);
        }
        self.angle += self.angular_vel * dt;
    }
}

/// Jakob on his way through a `FlushPipe` of the level.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PipeRide {
    pub index: usize,
    pub way: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Player {
    pub pos: Vec2,
    pub vel: Vec2,
    pub facing: Facing,
    pub aim_dir: AimDir,
    pub on_ground: bool,
    pub crouching: bool,
    pub helicopter_active: bool,
    pub coyote_timer: f32,
    pub jump_buffer_timer: f32,
    pub drop_through_timer: f32,
    pub shoot_cooldown: f32,
    pub mega_cooldown: f32,
    pub whip_timer: f32,
    pub whip_cooldown: f32,
    pub whip_hit_used: bool,
    /// The current strike has a target, so no hook may interrupt it.
    pub whip_has_target: bool,
    /// Direction of the current head attack, fixed when it starts.
    pub whip_dir: AimDir,
    pub swing: Option<WhipSwing>,
    pub swing_cooldown: f32,
    /// Hook he let go of last, until he lands.
    pub left_hook: Option<usize>,
    pub health: i32,
    pub lives: i32,
    pub plasma_ammo: f32,
    pub mega_ammo: u32,
    /// Special ammunition in the blaster and how many shots of it are left.
    pub gadget: Option<(Gadget, u32)>,
    pub gadget_cooldown: f32,
    pub invuln_timer: f32,
    pub hurt_timer: f32,
    pub anim_state: PlayerAnimState,
    pub anim_time: f32,
    /// How long Jakob has been standing around without doing anything.
    pub idle_time: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    /// Visual tilt that follows the slope under Jakob's feet with a short delay.
    pub lean: f32,
    pub muzzle_flash_timer: f32,
    pub pipe: Option<PipeRide>,
    pub in_submarine: bool,
    pub sub_oxygen: f32,
    pub sub_hull: f32,
    pub sub_wall_cooldown: f32,
    pub on_hamster: bool,
    /// Enemies swallowed in a row during the current ride.
    pub slurped: u32,
}

impl Player {
    pub fn new(spawn: Vec2) -> Self {
        Self {
            pos: spawn,
            vel: Vec2::zero(),
            facing: Facing::Right,
            aim_dir: AimDir::Right,
            on_ground: false,
            crouching: false,
            helicopter_active: false,
            coyote_timer: 0.0,
            jump_buffer_timer: 0.0,
            drop_through_timer: 0.0,
            shoot_cooldown: 0.0,
            mega_cooldown: 0.0,
            whip_timer: 0.0,
            whip_cooldown: 0.0,
            whip_hit_used: false,
            whip_has_target: false,
            whip_dir: AimDir::Right,
            swing: None,
            swing_cooldown: 0.0,
            left_hook: None,
            health: START_HEALTH,
            lives: START_LIVES,
            plasma_ammo: PLASMA_REGEN_CAP as f32,
            mega_ammo: 3,
            gadget: None,
            gadget_cooldown: 0.0,
            invuln_timer: 0.0,
            hurt_timer: 0.0,
            anim_state: PlayerAnimState::Idle,
            anim_time: 0.0,
            idle_time: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            lean: 0.0,
            muzzle_flash_timer: 0.0,
            pipe: None,
            in_submarine: false,
            sub_oxygen: 100.0,
            sub_hull: 100.0,
            sub_wall_cooldown: 0.0,
            on_hamster: false,
            slurped: 0,
        }
    }

    /// Resets transient combat/physics state when respawning at a checkpoint while preserving lives.
    pub fn respawn_at(&mut self, spawn: Vec2) {
        self.pos = spawn;
        self.vel = Vec2::zero();
        self.facing = Facing::Right;
        self.aim_dir = AimDir::Right;
        self.on_ground = false;
        self.crouching = false;
        self.helicopter_active = false;
        self.coyote_timer = 0.0;
        self.jump_buffer_timer = 0.0;
        self.drop_through_timer = 0.0;
        self.whip_timer = 0.0;
        self.whip_cooldown = 0.0;
        self.swing = None;
        self.health = START_HEALTH;
        self.plasma_ammo = self.plasma_ammo.max(PLASMA_REGEN_CAP as f32);
        self.invuln_timer = RESPAWN_INVULN;
        self.hurt_timer = 0.0;
        self.anim_state = PlayerAnimState::Idle;
        self.scale_x = 1.0;
        self.scale_y = 1.0;
        self.pipe = None;
        self.in_submarine = false;
        self.sub_oxygen = 100.0;
        self.sub_hull = 100.0;
        self.sub_wall_cooldown = 0.0;
        self.on_hamster = false;
        self.slurped = 0;
    }

    pub fn current_height(&self) -> f32 {
        if self.crouching {
            PLAYER_CROUCH_HEIGHT
        } else {
            PLAYER_HEIGHT
        }
    }

    pub fn hitbox(&self) -> Rect {
        let h = self.current_height();
        let y_offset = PLAYER_HEIGHT - h;
        Rect::new(self.pos.x, self.pos.y + y_offset, PLAYER_WIDTH, h)
    }

    pub fn center(&self) -> Vec2 {
        self.hitbox().center()
    }

    /// Computes 8-way aim direction from movement input, ground state, and facing.
    pub fn resolve_aim_dir(move_x: i8, move_y: i8, on_ground: bool, facing: Facing) -> AimDir {
        match (move_x, move_y) {
            (0, -1) => AimDir::Up,
            (1, -1) => AimDir::UpRight,
            (-1, -1) => AimDir::UpLeft,
            (1, 1) => AimDir::DownRight,
            (-1, 1) => AimDir::DownLeft,
            (0, 1) => {
                if on_ground {
                    match facing {
                        Facing::Right => AimDir::Right,
                        Facing::Left => AimDir::Left,
                    }
                } else {
                    AimDir::Down
                }
            }
            (1, 0) => AimDir::Right,
            (-1, 0) => AimDir::Left,
            _ => match facing {
                Facing::Right => AimDir::Right,
                Facing::Left => AimDir::Left,
            },
        }
    }

    pub fn muzzle_position(&self) -> Vec2 {
        let c = self.hitbox().center();
        let dir = self.aim_dir.vector();
        Vec2::new(c.x + dir.x * 16.0, c.y - 4.0 + dir.y * 14.0)
    }

    /// Direction of a head attack: like aiming, but "down" on the ground hits diagonally.
    pub fn resolve_whip_dir(move_x: i8, move_y: i8, on_ground: bool, facing: Facing) -> AimDir {
        if on_ground && move_y > 0 {
            return match facing {
                Facing::Right => AimDir::DownRight,
                Facing::Left => AimDir::DownLeft,
            };
        }
        Self::resolve_aim_dir(move_x, move_y, on_ground, facing)
    }

    /// Returns the area hit by the head attack during its strike window.
    pub fn whip_hitbox(&self) -> Option<WhipArea> {
        if self.whip_timer <= 0.0 || self.swing.is_some() {
            return None;
        }
        let elapsed = WHIP_DURATION - self.whip_timer;
        if !(WHIP_ACTIVE_START..=WHIP_ACTIVE_END).contains(&elapsed) {
            return None;
        }
        Some(self.whip_area(self.whip_dir))
    }

    /// Area a head attack in this direction would hit.
    pub fn whip_area(&self, dir: AimDir) -> WhipArea {
        WhipArea::new(self.center(), dir.vector())
    }

    /// Applies damage if the player is vulnerable; returns `true` when hit.
    pub fn take_damage(&mut self, amount: i32, knockback_dir: f32) -> bool {
        if self.invuln_timer > 0.0 || self.health <= 0 {
            return false;
        }
        self.health = (self.health - amount).max(0);
        self.invuln_timer = INVULN_DURATION;
        self.hurt_timer = HURT_DURATION;
        self.swing = None;
        self.helicopter_active = false;
        self.whip_timer = 0.0;
        let dir = if knockback_dir >= 0.0 { 1.0 } else { -1.0 };
        self.vel = Vec2::new(dir * KNOCKBACK_X, KNOCKBACK_Y);
        self.on_ground = false;
        self.scale_x = 1.28;
        self.scale_y = 0.75;
        true
    }

    /// Restores suit health up to `cap` (either 100% standard or 200% super atom).
    pub fn heal(&mut self, amount: i32, cap: i32) {
        let clamped_cap = cap.min(MAX_SUPER_HEALTH);
        if self.health < clamped_cap {
            self.health = (self.health + amount).min(clamped_cap);
        }
    }

    /// Updates visual squash-and-stretch spring recovery and animation state.
    pub fn update_visual_state(&mut self, dt: f32) {
        self.scale_x = approach(self.scale_x, 1.0, 5.5 * dt);
        self.scale_y = approach(self.scale_y, 1.0, 5.5 * dt);
        self.anim_time += dt;

        self.anim_state = if self.health <= 0 {
            PlayerAnimState::Dead
        } else if self.hurt_timer > 0.0 {
            PlayerAnimState::Hurt
        } else if self.swing.is_some() {
            PlayerAnimState::WhipSwing
        } else if self.whip_timer > 0.0 {
            PlayerAnimState::Whip
        } else if self.helicopter_active {
            PlayerAnimState::Helicopter
        } else if !self.on_ground {
            if self.vel.y < 0.0 {
                PlayerAnimState::Jump
            } else {
                PlayerAnimState::Fall
            }
        } else if self.crouching {
            PlayerAnimState::Crouch
        } else if self.vel.x.abs() > 14.0 {
            PlayerAnimState::Run
        } else {
            PlayerAnimState::Idle
        };
        let busy = self.anim_state != PlayerAnimState::Idle || self.muzzle_flash_timer > 0.0;
        self.idle_time = if busy { 0.0 } else { self.idle_time + dt };
    }
}
