//! Boss Chuck (New Junk City endboss) 3-phase AI and the iconic Cow-from-Orbit finale.

use super::entities::{Projectile, ProjectileKind};
use super::math::{Rect, Vec2};
use super::player::Facing;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossPhase {
    Phase1,
    Phase2,
    Phase3,
    Defeated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossAction {
    Intro,
    Patrol,
    SpitFish,
    ThrowTire,
    JumpSlam,
    Recover,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChuckBoss {
    pub pos: Vec2,
    pub vel: Vec2,
    pub size: Vec2,
    pub hp: i32,
    pub max_hp: i32,
    pub active: bool,
    pub phase: BossPhase,
    pub action: BossAction,
    pub action_timer: f32,
    pub sub_timer: f32,
    pub shots_remaining: u8,
    pub facing: Facing,
    pub flash_timer: f32,
    pub defeat_timer: f32,
    pub explosion_accum: f32,
    pub arena_min_x: f32,
    pub arena_max_x: f32,
    pub floor_y: f32,
    pub on_ground: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossStepSignal {
    None,
    Roar,
    SlamShockwave,
    DefeatExplosion,
    FinaleReady,
}

impl ChuckBoss {
    pub fn new(spawn_x: f32, floor_y: f32, arena_min_x: f32, arena_max_x: f32) -> Self {
        let size = Vec2::new(76.0, 84.0);
        Self {
            pos: Vec2::new(spawn_x, floor_y - size.y),
            vel: Vec2::zero(),
            size,
            hp: 90,
            max_hp: 90,
            active: false,
            phase: BossPhase::Phase1,
            action: BossAction::Intro,
            action_timer: 1.0,
            sub_timer: 0.0,
            shots_remaining: 0,
            facing: Facing::Left,
            flash_timer: 0.0,
            defeat_timer: 0.0,
            explosion_accum: 0.0,
            arena_min_x,
            arena_max_x,
            floor_y,
            on_ground: true,
        }
    }

    pub fn bounds(&self) -> Rect {
        Rect::new(self.pos.x, self.pos.y, self.size.x, self.size.y)
    }

    pub fn center(&self) -> Vec2 {
        self.bounds().center()
    }

    pub fn activate(&mut self) -> bool {
        if !self.active && self.phase != BossPhase::Defeated {
            self.active = true;
            self.action = BossAction::Intro;
            self.action_timer = 0.9;
            true
        } else {
            false
        }
    }

    /// Applies damage and updates boss phase thresholds (`100% -> 60% -> 25% -> 0%`).
    /// Returns `true` if this hit defeated Chuck.
    pub fn take_damage(&mut self, amount: i32) -> bool {
        if !self.active || self.phase == BossPhase::Defeated {
            return false;
        }
        self.hp = (self.hp - amount).max(0);
        self.flash_timer = 0.1;

        if self.hp == 0 {
            self.phase = BossPhase::Defeated;
            self.vel = Vec2::zero();
            self.defeat_timer = 1.6;
            self.explosion_accum = 0.0;
            return true;
        }

        let ratio = self.hp as f32 / self.max_hp as f32;
        self.phase = if ratio > 0.60 {
            BossPhase::Phase1
        } else if ratio > 0.25 {
            BossPhase::Phase2
        } else {
            BossPhase::Phase3
        };
        false
    }

    /// Updates Chuck's state machine, physics, and projectile attacks.
    pub fn update(
        &mut self,
        dt: f32,
        player_center: Vec2,
        projectiles: &mut Vec<Projectile>,
    ) -> BossStepSignal {
        if self.flash_timer > 0.0 {
            self.flash_timer = (self.flash_timer - dt).max(0.0);
        }
        if !self.active {
            return BossStepSignal::None;
        }

        if self.phase == BossPhase::Defeated {
            self.defeat_timer -= dt;
            self.explosion_accum += dt;
            if self.defeat_timer <= 0.0 {
                return BossStepSignal::FinaleReady;
            }
            if self.explosion_accum >= 0.22 {
                self.explosion_accum = 0.0;
                return BossStepSignal::DefeatExplosion;
            }
            return BossStepSignal::None;
        }

        self.facing = if player_center.x < self.center().x {
            Facing::Left
        } else {
            Facing::Right
        };

        let speed_mult = match self.phase {
            BossPhase::Phase1 => 1.0,
            BossPhase::Phase2 => 1.32,
            BossPhase::Phase3 => 1.65,
            BossPhase::Defeated => 0.0,
        };

        let mut signal = BossStepSignal::None;
        self.action_timer -= dt;

        match self.action {
            BossAction::Intro => {
                if self.action_timer <= 0.0 {
                    self.action = BossAction::Patrol;
                    self.action_timer = 1.4;
                    signal = BossStepSignal::Roar;
                }
            }
            BossAction::Patrol => {
                let target_dir = self.facing.sign();
                self.vel.x = target_dir * 105.0 * speed_mult;
                if self.action_timer <= 0.0 {
                    self.vel.x = 0.0;
                    self.choose_next_attack();
                }
            }
            BossAction::SpitFish => {
                self.vel.x = 0.0;
                self.sub_timer -= dt;
                if self.sub_timer <= 0.0 && self.shots_remaining > 0 {
                    self.shots_remaining -= 1;
                    self.sub_timer = match self.phase {
                        BossPhase::Phase3 => 0.28,
                        _ => 0.42,
                    };
                    let dir_sign = self.facing.sign();
                    let spread = self.shots_remaining as f32 * 55.0;
                    projectiles.push(Projectile {
                        pos: Vec2::new(self.center().x + dir_sign * 26.0, self.pos.y + 30.0),
                        vel: Vec2::new(dir_sign * (210.0 + spread), -360.0),
                        radius: 11.0,
                        kind: ProjectileKind::ChuckFish,
                        damage: 15,
                        from_player: false,
                        lifetime: 3.5,
                        gravity_scale: 0.48,
                        alive: true,
                    });
                }
                if self.action_timer <= 0.0 {
                    self.action = BossAction::Patrol;
                    self.action_timer = 1.1 / speed_mult;
                }
            }
            BossAction::ThrowTire => {
                self.vel.x = 0.0;
                if self.shots_remaining > 0 && self.action_timer <= 0.45 {
                    self.shots_remaining = 0;
                    let dir_sign = self.facing.sign();
                    projectiles.push(Projectile {
                        pos: Vec2::new(self.center().x + dir_sign * 30.0, self.floor_y - 18.0),
                        vel: Vec2::new(dir_sign * 260.0 * speed_mult, -120.0),
                        radius: 14.0,
                        kind: ProjectileKind::CrowScrap,
                        damage: 15,
                        from_player: false,
                        lifetime: 4.0,
                        gravity_scale: 0.35,
                        alive: true,
                    });
                }
                if self.action_timer <= 0.0 {
                    self.action = BossAction::Patrol;
                    self.action_timer = 1.0 / speed_mult;
                }
            }
            BossAction::JumpSlam => {
                if self.on_ground && self.action_timer > 0.35 {
                    // Leap toward player horizontally.
                    let jump_dir = (player_center.x - self.center().x).clamp(-240.0, 240.0);
                    self.vel.x = jump_dir * 1.4;
                    self.vel.y = -580.0;
                    self.on_ground = false;
                }
                if !self.on_ground {
                    self.vel.y += 1450.0 * dt;
                }
                if self.pos.y + self.size.y >= self.floor_y && self.vel.y > 0.0 {
                    self.pos.y = self.floor_y - self.size.y;
                    self.vel = Vec2::zero();
                    self.on_ground = true;
                    signal = BossStepSignal::SlamShockwave;
                    for dir in [-1.0_f32, 1.0_f32] {
                        projectiles.push(Projectile {
                            pos: Vec2::new(self.center().x + dir * 24.0, self.floor_y - 10.0),
                            vel: Vec2::new(dir * 270.0 * speed_mult, 0.0),
                            radius: 10.0,
                            kind: ProjectileKind::Shockwave,
                            damage: 15,
                            from_player: false,
                            lifetime: 2.0,
                            gravity_scale: 0.0,
                            alive: true,
                        });
                    }
                    self.action = BossAction::Recover;
                    self.action_timer = 0.65 / speed_mult;
                }
            }
            BossAction::Recover => {
                self.vel.x = 0.0;
                if self.action_timer <= 0.0 {
                    self.action = BossAction::Patrol;
                    self.action_timer = 1.1 / speed_mult;
                }
            }
        }

        // Integrate Chuck position and clamp inside boss arena.
        self.pos += self.vel * dt;
        if self.pos.y + self.size.y >= self.floor_y {
            self.pos.y = self.floor_y - self.size.y;
            if self.vel.y > 0.0 {
                self.vel.y = 0.0;
            }
            self.on_ground = true;
        }
        let max_x = (self.arena_max_x - self.size.x).max(self.arena_min_x);
        self.pos.x = self.pos.x.clamp(self.arena_min_x, max_x);

        signal
    }

    fn choose_next_attack(&mut self) {
        match self.phase {
            BossPhase::Phase1 => {
                if self.hp % 2 == 0 {
                    self.action = BossAction::SpitFish;
                    self.shots_remaining = 2;
                    self.sub_timer = 0.2;
                    self.action_timer = 1.25;
                } else {
                    self.action = BossAction::ThrowTire;
                    self.shots_remaining = 1;
                    self.action_timer = 0.85;
                }
            }
            BossPhase::Phase2 => {
                if self.hp % 3 == 0 {
                    self.action = BossAction::JumpSlam;
                    self.action_timer = 0.8;
                } else {
                    self.action = BossAction::SpitFish;
                    self.shots_remaining = 3;
                    self.sub_timer = 0.15;
                    self.action_timer = 1.4;
                }
            }
            BossPhase::Phase3 => {
                if self.hp % 2 == 0 {
                    self.action = BossAction::JumpSlam;
                    self.action_timer = 0.75;
                } else {
                    self.action = BossAction::SpitFish;
                    self.shots_remaining = 3;
                    self.sub_timer = 0.12;
                    self.action_timer = 1.0;
                }
            }
            BossPhase::Defeated => {}
        }
    }
}

/// Classic Earthworm Jim ending gag: the cow launched earlier in the level plummets from orbit
/// onto Chuck's defeated spot!
#[derive(Debug, Clone, PartialEq)]
pub struct CowOrbitFinale {
    pub active: bool,
    pub pos: Vec2,
    pub target_y: f32,
    pub vel_y: f32,
    pub landed: bool,
    pub splat_timer: f32,
}

impl CowOrbitFinale {
    pub fn new() -> Self {
        Self {
            active: false,
            pos: Vec2::zero(),
            target_y: 0.0,
            vel_y: 0.0,
            landed: false,
            splat_timer: 0.0,
        }
    }

    pub fn trigger(&mut self, boss_center_x: f32, floor_y: f32) {
        if !self.active {
            self.active = true;
            self.pos = Vec2::new(boss_center_x - 24.0, -140.0);
            self.target_y = floor_y - 36.0;
            self.vel_y = 260.0;
            self.landed = false;
            self.splat_timer = 0.0;
        }
    }

    /// Advances the falling cow; returns `(just_landed, finale_finished)`.
    pub fn update(&mut self, dt: f32) -> (bool, bool) {
        if !self.active {
            return (false, false);
        }
        if !self.landed {
            self.vel_y += 1200.0 * dt;
            self.pos.y += self.vel_y * dt;
            if self.pos.y >= self.target_y {
                self.pos.y = self.target_y;
                self.vel_y = 0.0;
                self.landed = true;
                self.splat_timer = 1.6;
                return (true, false);
            }
            (false, false)
        } else {
            self.splat_timer -= dt;
            (false, self.splat_timer <= 0.0)
        }
    }
}

impl Default for CowOrbitFinale {
    fn default() -> Self {
        Self::new()
    }
}
