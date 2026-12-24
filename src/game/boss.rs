//! Boss 3-phase AI (Chuck & Evil the Cat) and the iconic Cow-from-Orbit finale.

use super::constants::FALL_GRAVITY;
use super::entities::{Projectile, ProjectileKind};
use super::math::{Rect, Vec2};
use super::player::Facing;

/// Total duration of the tuber king's burrow attack and its dig/erupt sub-phases (seconds).
const TUBER_BURROW_TOTAL: f32 = 2.1;
const TUBER_BURROW_DIG: f32 = 0.45;
const TUBER_BURROW_ERUPT: f32 = 0.5;

/// Paper rain: flight time of a disc in seconds, height it is spat to, discs per rain.
const PAPER_FLIGHT: f32 = 1.7;
const PAPER_HEIGHT: f32 = 300.0;
const PAPER_COUNT: u8 = 8;

/// The rubber duck: jumps in a row and their speed upwards.
const HOPS: u8 = 3;
const HOP_SPEED: f32 = 540.0;

/// Visible squat before a jump slam (seconds).
pub const SLAM_WINDUP: f32 = 0.42;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossKind {
    Chuck,
    EvilTheCat,
    MechaFeline,
    ProfessorChicken,
    QueenSlugForAButt,
    /// Original bonus boss: a giant potato tuber that burrows through the compost.
    TuberKing,
}

impl BossKind {
    /// Name and what is written below it.
    pub fn title(self) -> (&'static str, &'static str) {
        match self {
            BossKind::Chuck => ("SCHLEUDER-HORST", "1400 UMDREHUNGEN WAHNSINN"),
            BossKind::EvilTheCat => ("OBERAMTSRAT LOCHER", "ANTRAG ABGELEHNT"),
            BossKind::MechaFeline => ("ADMIRAL QUIETSCH", "MIT KERNSEIFE KEVIN"),
            BossKind::ProfessorChicken => ("PROFESSOR SUPPENHIRN", "LEICHT KÖCHELND"),
            BossKind::QueenSlugForAButt => ("KÖNIGIN OHRENSCHMALZ", "FINALE"),
            BossKind::TuberKing => ("KÖNIG KNOLLGRIMM", "HERR DES KOMPOSTS"),
        }
    }
}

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
    FlameDash,
    /// Tuber king digs underground and erupts beneath the player.
    Burrow,
    /// The hole puncher spits its waste upwards, it rains down all over the arena.
    PaperRain,
    /// The rubber duck bounces towards the player, who can run through below it.
    Hop,
    /// The soup brain tips out soup that stays on the floor as hot puddles.
    SoupBombs,
    /// The queen calls wasps.
    Summon,
    Recover,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChuckBoss {
    pub kind: BossKind,
    pub pos: Vec2,
    pub vel: Vec2,
    pub size: Vec2,
    pub hp: i32,
    pub max_hp: i32,
    pub active: bool,
    /// Speed by difficulty.
    pub pace: f32,
    pub phase: BossPhase,
    pub action: BossAction,
    pub action_timer: f32,
    pub sub_timer: f32,
    /// Attacks started so far; the first boss alternates by it instead of by its health.
    pub attack_count: u32,
    pub shots_remaining: u8,
    pub facing: Facing,
    pub flash_timer: f32,
    pub defeat_timer: f32,
    pub explosion_accum: f32,
    pub arena_min_x: f32,
    pub arena_max_x: f32,
    pub floor_y: f32,
    pub on_ground: bool,
    /// 0.0 = fully above ground, 1.0 = fully buried (tuber king burrow attack).
    pub burrow_depth: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossStepSignal {
    None,
    Roar,
    SlamShockwave,
    Fireball,
    Hopped,
    Summon,
    DefeatExplosion,
    FinaleReady,
}

impl ChuckBoss {
    pub fn new(spawn_x: f32, floor_y: f32, arena_min_x: f32, arena_max_x: f32) -> Self {
        let size = Vec2::new(76.0, 84.0);
        Self {
            kind: BossKind::Chuck,
            pos: Vec2::new(spawn_x, floor_y - size.y),
            vel: Vec2::zero(),
            size,
            hp: 90,
            max_hp: 90,
            active: false,
            pace: 1.0,
            phase: BossPhase::Phase1,
            action: BossAction::Intro,
            action_timer: 1.0,
            sub_timer: 0.0,
            attack_count: 0,
            shots_remaining: 0,
            facing: Facing::Left,
            flash_timer: 0.0,
            defeat_timer: 0.0,
            explosion_accum: 0.0,
            arena_min_x,
            arena_max_x,
            floor_y,
            on_ground: true,
            burrow_depth: 0.0,
        }
    }

    pub fn new_evil_the_cat(
        spawn_x: f32,
        floor_y: f32,
        arena_min_x: f32,
        arena_max_x: f32,
    ) -> Self {
        let size = Vec2::new(74.0, 82.0);
        Self {
            kind: BossKind::EvilTheCat,
            pos: Vec2::new(spawn_x, floor_y - size.y),
            vel: Vec2::zero(),
            size,
            hp: 110,
            max_hp: 110,
            active: false,
            pace: 1.0,
            phase: BossPhase::Phase1,
            action: BossAction::Intro,
            action_timer: 0.85,
            sub_timer: 0.0,
            attack_count: 0,
            shots_remaining: 0,
            facing: Facing::Left,
            flash_timer: 0.0,
            defeat_timer: 0.0,
            explosion_accum: 0.0,
            arena_min_x,
            arena_max_x,
            floor_y,
            on_ground: true,
            burrow_depth: 0.0,
        }
    }

    pub fn new_mecha_feline(
        spawn_x: f32,
        floor_y: f32,
        arena_min_x: f32,
        arena_max_x: f32,
    ) -> Self {
        let size = Vec2::new(78.0, 86.0);
        Self {
            kind: BossKind::MechaFeline,
            pos: Vec2::new(spawn_x, floor_y - size.y),
            vel: Vec2::zero(),
            size,
            hp: 120,
            max_hp: 120,
            active: false,
            pace: 1.0,
            phase: BossPhase::Phase1,
            action: BossAction::Intro,
            action_timer: 0.85,
            sub_timer: 0.0,
            attack_count: 0,
            shots_remaining: 0,
            facing: Facing::Left,
            flash_timer: 0.0,
            defeat_timer: 0.0,
            explosion_accum: 0.0,
            arena_min_x,
            arena_max_x,
            floor_y,
            on_ground: true,
            burrow_depth: 0.0,
        }
    }

    pub fn new_professor_chicken(
        spawn_x: f32,
        floor_y: f32,
        arena_min_x: f32,
        arena_max_x: f32,
    ) -> Self {
        let size = Vec2::new(80.0, 86.0);
        Self {
            kind: BossKind::ProfessorChicken,
            pos: Vec2::new(spawn_x, floor_y - size.y),
            vel: Vec2::zero(),
            size,
            hp: 130,
            max_hp: 130,
            active: false,
            pace: 1.0,
            phase: BossPhase::Phase1,
            action: BossAction::Intro,
            action_timer: 0.85,
            sub_timer: 0.0,
            attack_count: 0,
            shots_remaining: 0,
            facing: Facing::Left,
            flash_timer: 0.0,
            defeat_timer: 0.0,
            explosion_accum: 0.0,
            arena_min_x,
            arena_max_x,
            floor_y,
            on_ground: true,
            burrow_depth: 0.0,
        }
    }

    /// Original bonus boss of the compost cellar: a huge, grumpy potato that burrows.
    pub fn new_tuber_king(spawn_x: f32, floor_y: f32, arena_min_x: f32, arena_max_x: f32) -> Self {
        let size = Vec2::new(96.0, 84.0);
        Self {
            kind: BossKind::TuberKing,
            pos: Vec2::new(spawn_x, floor_y - size.y),
            vel: Vec2::zero(),
            size,
            hp: 150,
            max_hp: 150,
            active: false,
            pace: 1.0,
            phase: BossPhase::Phase1,
            action: BossAction::Intro,
            action_timer: 0.9,
            sub_timer: 0.0,
            attack_count: 0,
            shots_remaining: 0,
            facing: Facing::Left,
            flash_timer: 0.0,
            defeat_timer: 0.0,
            explosion_accum: 0.0,
            arena_min_x,
            arena_max_x,
            floor_y,
            on_ground: true,
            burrow_depth: 0.0,
        }
    }

    /// True while the boss is (mostly) underground: it can neither be hit nor touch the player.
    pub fn is_burrowed(&self) -> bool {
        self.burrow_depth > 0.6
    }

    pub fn new_queen_slug(spawn_x: f32, floor_y: f32, arena_min_x: f32, arena_max_x: f32) -> Self {
        let size = Vec2::new(86.0, 92.0);
        Self {
            kind: BossKind::QueenSlugForAButt,
            pos: Vec2::new(spawn_x, floor_y - size.y),
            vel: Vec2::zero(),
            size,
            hp: 160,
            max_hp: 160,
            active: false,
            pace: 1.0,
            phase: BossPhase::Phase1,
            action: BossAction::Intro,
            action_timer: 0.85,
            sub_timer: 0.0,
            attack_count: 0,
            shots_remaining: 0,
            facing: Facing::Left,
            flash_timer: 0.0,
            defeat_timer: 0.0,
            explosion_accum: 0.0,
            arena_min_x,
            arena_max_x,
            floor_y,
            on_ground: true,
            burrow_depth: 0.0,
        }
    }

    /// Where shots and head attacks hit. The figures are drawn larger than the body that
    /// touches Jakob, so everything that looks like a hit counts.
    pub fn hurtbox(&self) -> Rect {
        let b = self.bounds();
        Rect::new(b.x - 14.0, b.y - 38.0, b.w + 28.0, b.h + 38.0)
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
    /// Returns `true` if this hit defeated the boss.
    pub fn take_damage(&mut self, amount: i32) -> bool {
        if !self.active || self.phase == BossPhase::Defeated || self.is_burrowed() {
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

    /// Updates boss state machine, physics, and projectile attacks.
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

        if self.action != BossAction::FlameDash {
            self.facing = if player_center.x < self.center().x {
                Facing::Left
            } else {
                Facing::Right
            };
        }

        let base_mult = match self.kind {
            BossKind::Chuck => 1.0,
            BossKind::EvilTheCat => 1.18,
            BossKind::MechaFeline => 1.24,
            BossKind::ProfessorChicken => 1.28,
            BossKind::QueenSlugForAButt => 1.35,
            BossKind::TuberKing => 1.2,
        };
        let speed_mult = base_mult
            * self.pace
            * match self.phase {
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
                    self.action_timer = 1.2;
                    signal = BossStepSignal::Roar;
                }
            }
            BossAction::Patrol => {
                let target_dir = self.facing.sign();
                self.vel.x = target_dir * 108.0 * speed_mult;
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
                        BossPhase::Phase3 => 0.25,
                        _ => 0.38,
                    };
                    let dir_sign = self.facing.sign();
                    let spread = self.shots_remaining as f32 * 55.0;
                    match self.kind {
                        BossKind::Chuck => {
                            projectiles.push(Projectile {
                                pos: Vec2::new(
                                    self.center().x + dir_sign * 26.0,
                                    self.pos.y + 30.0,
                                ),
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
                        BossKind::EvilTheCat => {
                            let to_player = (player_center - self.center()).normalized_or_zero();
                            let angle_bias = (self.shots_remaining as f32 - 1.0) * 95.0;
                            projectiles.push(Projectile {
                                pos: Vec2::new(
                                    self.center().x + dir_sign * 28.0,
                                    self.pos.y + 28.0,
                                ),
                                vel: Vec2::new(
                                    to_player.x * 310.0 + dir_sign * 40.0,
                                    to_player.y * 260.0 + angle_bias - 40.0,
                                ),
                                radius: 10.0,
                                kind: ProjectileKind::Fireball,
                                damage: 18,
                                from_player: false,
                                lifetime: 3.2,
                                gravity_scale: 0.14,
                                alive: true,
                            });
                            signal = BossStepSignal::Fireball;
                        }
                        BossKind::MechaFeline => {
                            let to_player = (player_center - self.center()).normalized_or_zero();
                            let spread_y = (self.shots_remaining as f32 - 1.0) * 65.0;
                            projectiles.push(Projectile {
                                pos: Vec2::new(
                                    self.center().x + dir_sign * 28.0,
                                    self.pos.y + 32.0,
                                ),
                                vel: Vec2::new(
                                    to_player.x * 330.0 + dir_sign * 30.0,
                                    to_player.y * 240.0 + spread_y,
                                ),
                                radius: 9.5,
                                kind: ProjectileKind::Torpedo,
                                damage: 18,
                                from_player: false,
                                lifetime: 3.4,
                                gravity_scale: 0.0,
                                alive: true,
                            });
                        }
                        BossKind::ProfessorChicken
                        | BossKind::QueenSlugForAButt
                        | BossKind::TuberKing => {
                            let to_player = (player_center - self.center()).normalized_or_zero();
                            let spread_y = (self.shots_remaining as f32 - 1.0) * 85.0;
                            projectiles.push(Projectile {
                                pos: Vec2::new(
                                    self.center().x + dir_sign * 30.0,
                                    self.pos.y + 30.0,
                                ),
                                vel: Vec2::new(
                                    to_player.x * 310.0 + dir_sign * 45.0,
                                    to_player.y * 230.0 + spread_y - 35.0,
                                ),
                                radius: 10.5,
                                kind: if self.kind == BossKind::TuberKing {
                                    ProjectileKind::Sprout
                                } else {
                                    ProjectileKind::AcidBlob
                                },
                                damage: 18,
                                from_player: false,
                                lifetime: 3.4,
                                gravity_scale: 0.22,
                                alive: true,
                            });
                            if self.kind == BossKind::QueenSlugForAButt {
                                signal = BossStepSignal::Fireball;
                            }
                        }
                    }
                }
                if self.action_timer <= 0.0 {
                    self.action = BossAction::Patrol;
                    self.action_timer = 1.0 / speed_mult;
                }
            }
            BossAction::ThrowTire => {
                self.vel.x = 0.0;
                if self.shots_remaining > 0 && self.action_timer <= 0.45 {
                    self.shots_remaining = 0;
                    let dir_sign = self.facing.sign();
                    let kind = match self.kind {
                        BossKind::Chuck => ProjectileKind::CrowScrap,
                        BossKind::EvilTheCat | BossKind::QueenSlugForAButt => {
                            ProjectileKind::Fireball
                        }
                        BossKind::MechaFeline => ProjectileKind::Torpedo,
                        BossKind::ProfessorChicken => ProjectileKind::AcidBlob,
                        BossKind::TuberKing => ProjectileKind::Sprout,
                    };
                    if kind == ProjectileKind::Fireball {
                        signal = BossStepSignal::Fireball;
                    }
                    projectiles.push(Projectile {
                        pos: Vec2::new(self.center().x + dir_sign * 30.0, self.floor_y - 22.0),
                        vel: Vec2::new(dir_sign * 270.0 * speed_mult, -140.0),
                        radius: 13.0,
                        kind,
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
            BossAction::FlameDash => {
                let dash_dir = self.facing.sign();
                self.vel.x = dash_dir * 380.0;
                self.sub_timer -= dt;
                // The duck has nothing hot to lose.
                let trail = match self.kind {
                    BossKind::MechaFeline => None,
                    BossKind::ProfessorChicken => Some(ProjectileKind::AcidBlob),
                    _ => Some(ProjectileKind::Fireball),
                };
                if let (true, Some(kind)) = (self.sub_timer <= 0.0, trail) {
                    self.sub_timer = 0.22;
                    projectiles.push(Projectile {
                        pos: Vec2::new(self.center().x, self.floor_y - 16.0),
                        vel: Vec2::new(-dash_dir * 60.0, -180.0),
                        radius: 9.0,
                        kind,
                        damage: 15,
                        from_player: false,
                        lifetime: 1.4,
                        gravity_scale: 0.4,
                        alive: true,
                    });
                    if kind == ProjectileKind::Fireball {
                        signal = BossStepSignal::Fireball;
                    }
                }
                if self.action_timer <= 0.0 {
                    self.vel.x = 0.0;
                    self.action = BossAction::Recover;
                    self.action_timer = 0.55;
                }
            }
            BossAction::JumpSlam => {
                let winding_up = self.on_ground && self.sub_timer > 0.0;
                self.sub_timer -= dt;
                if winding_up {
                    self.vel.x = 0.0;
                } else if self.on_ground && self.action_timer > 0.35 {
                    let jump_dir = (player_center.x - self.center().x).clamp(-260.0, 260.0);
                    self.vel.x = jump_dir * 1.45;
                    self.vel.y = -590.0;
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
                    self.action_timer = 0.6 / speed_mult;
                }
            }
            BossAction::PaperRain => {
                self.vel.x = 0.0;
                self.sub_timer -= dt;
                if self.sub_timer <= 0.0 && self.shots_remaining > 0 {
                    self.shots_remaining -= 1;
                    self.sub_timer = 0.11;
                    let from = Vec2::new(self.center().x, self.pos.y - 10.0);
                    // Every second rain falls into the gaps of the one before.
                    let shift = 0.25 + 0.5 * (self.attack_count % 2) as f32;
                    let place = (self.shots_remaining as f32 + shift) / PAPER_COUNT as f32;
                    let target = self.arena_min_x + (self.arena_max_x - self.arena_min_x) * place;
                    let gravity = 8.0 * PAPER_HEIGHT / (PAPER_FLIGHT * PAPER_FLIGHT);
                    projectiles.push(Projectile {
                        pos: from,
                        vel: Vec2::new(
                            (target - from.x) / PAPER_FLIGHT,
                            -gravity * PAPER_FLIGHT * 0.5,
                        ),
                        radius: 10.0,
                        kind: ProjectileKind::Paper,
                        damage: 15,
                        from_player: false,
                        lifetime: 4.0,
                        gravity_scale: gravity / FALL_GRAVITY,
                        alive: true,
                    });
                }
                if self.action_timer <= 0.0 {
                    self.action = BossAction::Patrol;
                    self.action_timer = 1.0 / speed_mult;
                }
            }
            BossAction::Hop => {
                if self.on_ground {
                    self.vel.x = 0.0;
                    self.sub_timer -= dt;
                    if self.shots_remaining == 0 {
                        self.action = BossAction::Recover;
                        self.action_timer = 0.6;
                    } else if self.sub_timer <= 0.0 {
                        self.shots_remaining -= 1;
                        self.vel = Vec2::new(self.facing.sign() * 215.0, -HOP_SPEED);
                        self.on_ground = false;
                        signal = BossStepSignal::Hopped;
                    }
                } else {
                    self.vel.y += 1450.0 * dt;
                    if self.pos.y + self.size.y >= self.floor_y && self.vel.y > 0.0 {
                        self.vel = Vec2::zero();
                        self.on_ground = true;
                        self.sub_timer = 0.2;
                    }
                }
            }
            BossAction::SoupBombs => {
                self.vel.x = 0.0;
                if self.shots_remaining > 0 && self.action_timer <= 0.45 {
                    let from = Vec2::new(self.center().x, self.pos.y + 6.0);
                    let gravity = FALL_GRAVITY * 0.4;
                    const FLIGHT: f32 = 1.05;
                    for i in 0..self.shots_remaining {
                        // One where the player stands, the others to its left and right.
                        let beside = [0.0, -125.0, 125.0][i as usize % 3];
                        let target = (player_center.x + beside)
                            .clamp(self.arena_min_x + 20.0, self.arena_max_x - 20.0);
                        projectiles.push(Projectile {
                            pos: from,
                            vel: Vec2::new((target - from.x) / FLIGHT, -gravity * FLIGHT * 0.42),
                            radius: 10.5,
                            kind: ProjectileKind::SoupBomb,
                            damage: 15,
                            from_player: false,
                            lifetime: 4.0,
                            gravity_scale: 0.4,
                            alive: true,
                        });
                    }
                    self.shots_remaining = 0;
                }
                if self.action_timer <= 0.0 {
                    self.action = BossAction::Patrol;
                    self.action_timer = 1.0 / speed_mult;
                }
            }
            BossAction::Summon => {
                self.vel.x = 0.0;
                if self.shots_remaining > 0 && self.action_timer <= 0.5 {
                    self.shots_remaining = 0;
                    signal = BossStepSignal::Summon;
                }
                if self.action_timer <= 0.0 {
                    self.action = BossAction::Patrol;
                    self.action_timer = 1.0 / speed_mult;
                }
            }
            BossAction::Burrow => {
                signal = self.update_burrow(player_center, speed_mult, projectiles);
            }
            BossAction::Recover => {
                self.vel.x = 0.0;
                if self.action_timer <= 0.0 {
                    self.action = BossAction::Patrol;
                    self.action_timer = 1.0 / speed_mult;
                }
            }
        }

        // Integrate boss position and clamp inside boss arena.
        self.pos += self.vel * dt;
        // A slam lands in its own branch, which needs the falling speed to trigger the shockwave.
        let slamming =
            matches!(self.action, BossAction::JumpSlam | BossAction::Hop) && !self.on_ground;
        if self.pos.y + self.size.y >= self.floor_y && !slamming {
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

    /// The attack nobody else has.
    fn start_special(&mut self) {
        let (action, shots, sub_timer, action_timer) = match self.kind {
            BossKind::EvilTheCat => (BossAction::PaperRain, PAPER_COUNT, 0.35, 1.7),
            BossKind::MechaFeline => (BossAction::Hop, HOPS, 0.35, 0.0),
            BossKind::ProfessorChicken => (BossAction::SoupBombs, 3, 0.0, 0.95),
            BossKind::QueenSlugForAButt => (BossAction::Summon, 1, 0.0, 1.1),
            // These two have their own in the tables below.
            BossKind::Chuck | BossKind::TuberKing => (BossAction::ThrowTire, 1, 0.0, 0.8),
        };
        self.action = action;
        self.shots_remaining = shots;
        self.sub_timer = sub_timer;
        self.action_timer = action_timer;
    }

    fn choose_next_attack(&mut self) {
        let turn = self.attack_count;
        self.attack_count += 1;
        match (self.kind, self.phase) {
            (BossKind::Chuck, BossPhase::Phase1) => {
                if turn.is_multiple_of(2) {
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
            (BossKind::Chuck, BossPhase::Phase2) => {
                if turn.is_multiple_of(3) {
                    self.action = BossAction::JumpSlam;
                    self.sub_timer = SLAM_WINDUP;
                    self.action_timer = 0.8 + SLAM_WINDUP;
                } else if turn % 3 == 1 {
                    self.action = BossAction::ThrowTire;
                    self.shots_remaining = 1;
                    self.action_timer = 0.85;
                } else {
                    self.action = BossAction::SpitFish;
                    self.shots_remaining = 3;
                    self.sub_timer = 0.15;
                    self.action_timer = 1.4;
                }
            }
            (BossKind::Chuck, BossPhase::Phase3) => {
                if turn.is_multiple_of(2) {
                    self.action = BossAction::JumpSlam;
                    self.sub_timer = SLAM_WINDUP;
                    self.action_timer = 0.75 + SLAM_WINDUP;
                } else {
                    self.action = BossAction::SpitFish;
                    self.shots_remaining = 3;
                    self.sub_timer = 0.12;
                    self.action_timer = 1.0;
                }
            }
            (
                BossKind::EvilTheCat
                | BossKind::MechaFeline
                | BossKind::ProfessorChicken
                | BossKind::QueenSlugForAButt,
                BossPhase::Phase1,
            ) => {
                if turn.is_multiple_of(2) {
                    self.action = BossAction::SpitFish;
                    self.shots_remaining = 2;
                    self.sub_timer = 0.16;
                    self.action_timer = 1.1;
                } else {
                    self.action = BossAction::ThrowTire;
                    self.shots_remaining = 1;
                    self.action_timer = 0.75;
                }
            }
            (
                BossKind::EvilTheCat
                | BossKind::MechaFeline
                | BossKind::ProfessorChicken
                | BossKind::QueenSlugForAButt,
                BossPhase::Phase2,
            ) => match turn % 3 {
                0 => {
                    self.action = BossAction::FlameDash;
                    self.sub_timer = 0.12;
                    self.action_timer = 0.95;
                }
                1 => self.start_special(),
                _ => {
                    self.action = BossAction::SpitFish;
                    self.shots_remaining = 3;
                    self.sub_timer = 0.14;
                    self.action_timer = 1.2;
                }
            },
            (
                BossKind::EvilTheCat
                | BossKind::MechaFeline
                | BossKind::ProfessorChicken
                | BossKind::QueenSlugForAButt,
                BossPhase::Phase3,
            ) => match turn % 4 {
                0 => self.start_special(),
                1 => {
                    self.action = BossAction::JumpSlam;
                    self.sub_timer = SLAM_WINDUP;
                    self.action_timer = 0.7 + SLAM_WINDUP;
                }
                2 => {
                    self.action = BossAction::FlameDash;
                    self.sub_timer = 0.10;
                    self.action_timer = 0.9;
                }
                _ => {
                    self.action = BossAction::SpitFish;
                    self.shots_remaining = 3;
                    self.sub_timer = 0.12;
                    self.action_timer = 1.0;
                }
            },
            (BossKind::TuberKing, phase) => {
                let pick = self.hp % 3;
                let (shots, burrow_chance) = match phase {
                    BossPhase::Phase1 => (2, pick == 0),
                    BossPhase::Phase2 => (3, pick != 2),
                    _ => (3, true),
                };
                if burrow_chance && self.action != BossAction::Burrow {
                    self.action = BossAction::Burrow;
                    self.action_timer = TUBER_BURROW_TOTAL;
                    self.shots_remaining = 1;
                } else if pick == 1 {
                    self.action = BossAction::ThrowTire;
                    self.shots_remaining = 1;
                    self.action_timer = 0.8;
                } else {
                    self.action = BossAction::SpitFish;
                    self.shots_remaining = shots;
                    self.sub_timer = 0.18;
                    self.action_timer = 1.2;
                }
            }
            (_, BossPhase::Defeated) => {}
        }
    }

    /// Burrow attack: sink into the compost, tunnel toward the player, then erupt with sprouts.
    fn update_burrow(
        &mut self,
        player_center: Vec2,
        speed_mult: f32,
        projectiles: &mut Vec<Projectile>,
    ) -> BossStepSignal {
        let elapsed = TUBER_BURROW_TOTAL - self.action_timer;
        let dig_end = TUBER_BURROW_DIG;
        let erupt_start = TUBER_BURROW_TOTAL - TUBER_BURROW_ERUPT;
        if elapsed < dig_end {
            self.vel.x = 0.0;
            self.burrow_depth = (elapsed / dig_end).clamp(0.0, 1.0);
        } else if elapsed < erupt_start {
            self.burrow_depth = 1.0;
            let dx = player_center.x - self.center().x;
            self.vel.x = dx.signum() * 240.0 * speed_mult;
            if dx.abs() < 8.0 {
                self.vel.x = 0.0;
            }
        } else {
            self.vel.x = 0.0;
            let t = (elapsed - erupt_start) / TUBER_BURROW_ERUPT;
            self.burrow_depth = (1.0 - t * 2.0).clamp(0.0, 1.0);
            if self.shots_remaining > 0 && self.burrow_depth < 0.5 {
                self.shots_remaining = 0;
                for i in 0..5 {
                    let angle = -std::f32::consts::FRAC_PI_2 + (i as f32 - 2.0) * 0.38;
                    projectiles.push(Projectile {
                        pos: Vec2::new(self.center().x, self.floor_y - 30.0),
                        vel: Vec2::new(angle.cos() * 300.0, angle.sin() * 420.0),
                        radius: 9.0,
                        kind: ProjectileKind::Sprout,
                        damage: 14,
                        from_player: false,
                        lifetime: 2.6,
                        gravity_scale: 0.6,
                        alive: true,
                    });
                }
                return BossStepSignal::SlamShockwave;
            }
        }
        if self.action_timer <= 0.0 {
            self.burrow_depth = 0.0;
            self.action = BossAction::Recover;
            self.action_timer = 0.7 / speed_mult;
        }
        BossStepSignal::None
    }
}

/// Classic Earthworm Jim ending gag: the cow launched earlier in the level plummets from orbit
/// onto the defeated boss's spot!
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
            if self.splat_timer <= 0.0 {
                self.active = false;
                (false, true)
            } else {
                (false, false)
            }
        }
    }
}

impl Default for CowOrbitFinale {
    fn default() -> Self {
        Self::new()
    }
}
