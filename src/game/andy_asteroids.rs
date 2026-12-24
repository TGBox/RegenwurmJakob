//! Andy Asteroids! — Pseudo-3D wormhole tunnel race against Psy-Crow.

use super::math::approach;
use super::{GameEvent, InputState};

/// How long a hit slows Jakob down with and without a shield (seconds).
const SHIELDED_STUN: f32 = 0.45;
const BARE_STUN: f32 = 1.0;
/// Share of the difficulty's pace that the toaster gets.
const TOASTER_PACE: f32 = 0.8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TunnelObstacleKind {
    Asteroid,
    BoostSphere,
    ShieldOrb,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TunnelObject {
    /// Normalized tunnel coordinates (`-0.78..=0.78`).
    pub lane_x: f32,
    pub lane_y: f32,
    /// Depth into the tunnel (`1.0` = far horizon, `0.0` = player plane).
    pub z: f32,
    pub radius: f32,
    pub kind: TunnelObstacleKind,
    pub alive: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TunnelShot {
    pub lane_x: f32,
    pub lane_y: f32,
    pub z: f32,
    pub alive: bool,
}

/// At the finish the gullet draws breath and sneezes the racers out (seconds).
pub const SNEEZE_AT: f32 = 0.85;
pub const FINISH_SECS: f32 = 2.7;

#[derive(Debug, Clone, PartialEq)]
pub struct AndyAsteroidsState {
    pub jim_x: f32,
    pub jim_y: f32,
    pub jim_vx: f32,
    pub jim_vy: f32,
    pub jim_distance: f32,
    pub psycrow_distance: f32,
    pub finish_distance: f32,
    pub base_speed: f32,
    pub current_speed: f32,
    pub boost_charges: u32,
    pub boost_timer: f32,
    pub shield_hp: i32,
    pub hit_stun_timer: f32,
    pub shoot_cooldown: f32,
    pub tunnel_scroll: f32,
    pub objects: Vec<TunnelObject>,
    pub shots: Vec<TunnelShot>,
    pub spawn_timer: f32,
    pub score_gained: u32,
    pub finished: bool,
    pub player_won: bool,
    /// Time since the first racer reached the finish.
    pub finish_age: Option<f32>,
    /// How fast the toaster drives and how many rocks fly, by difficulty.
    pub pace: f32,
    rng_state: u32,
}

impl AndyAsteroidsState {
    pub fn new() -> Self {
        Self {
            jim_x: 0.0,
            jim_y: 0.15,
            jim_vx: 0.0,
            jim_vy: 0.0,
            jim_distance: 0.0,
            psycrow_distance: 120.0,
            finish_distance: 3600.0,
            base_speed: 105.0,
            current_speed: 105.0,
            boost_charges: 2,
            boost_timer: 0.0,
            shield_hp: 3,
            hit_stun_timer: 0.0,
            shoot_cooldown: 0.0,
            tunnel_scroll: 0.0,
            objects: Vec::new(),
            shots: Vec::new(),
            spawn_timer: 0.45,
            score_gained: 0,
            finished: false,
            player_won: false,
            finish_age: None,
            pace: 1.0,
            rng_state: 0xABCD_1234,
        }
    }

    fn next_unit(&mut self) -> f32 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = x;
        (x & 0xFFFF) as f32 / 65535.0
    }

    /// Advances the pseudo-3D race by `dt` seconds and emits triggered `GameEvent`s.
    pub fn step(&mut self, dt: f32, input: &InputState, events: &mut Vec<GameEvent>) {
        if self.finished {
            return;
        }
        if self.finish_age.is_some() {
            self.sneeze(dt, input, events);
            return;
        }

        // 1. 8-way rocket steering inside elliptical tunnel boundary.
        let move_x = (input.right as i8 - input.left as i8) as f32;
        let move_y = (input.down as i8 - input.up as i8) as f32;
        let len = (move_x * move_x + move_y * move_y).sqrt();
        let (nx, ny) = if len > 0.0 {
            (move_x / len, move_y / len)
        } else {
            (0.0, 0.0)
        };

        let target_vx = nx * 1.45;
        let target_vy = ny * 1.45;
        self.jim_vx = approach(self.jim_vx, target_vx, 7.5 * dt);
        self.jim_vy = approach(self.jim_vy, target_vy, 7.5 * dt);
        self.jim_x += self.jim_vx * dt;
        self.jim_y += self.jim_vy * dt;

        // Clamp inside circular tunnel wall (radius 0.85).
        let r_sq = self.jim_x * self.jim_x + self.jim_y * self.jim_y;
        const MAX_R: f32 = 0.85;
        if r_sq > MAX_R * MAX_R {
            let r = r_sq.sqrt();
            self.jim_x = (self.jim_x / r) * MAX_R;
            self.jim_y = (self.jim_y / r) * MAX_R;
        }

        // 2. Rocket Turbo Boost & Plasma Shot.
        if (input.jump_pressed || input.mega_pressed)
            && self.boost_charges > 0
            && self.boost_timer <= 0.0
        {
            self.boost_charges -= 1;
            self.boost_timer = 1.4;
            events.push(GameEvent::RocketBoost);
        }

        self.shoot_cooldown = (self.shoot_cooldown - dt).max(0.0);
        if (input.shoot_pressed || input.shoot_held) && self.shoot_cooldown <= 0.0 {
            self.shoot_cooldown = 0.18;
            self.shots.push(TunnelShot {
                lane_x: self.jim_x,
                lane_y: self.jim_y,
                z: 0.08,
                alive: true,
            });
            events.push(GameEvent::PlasmaFired);
        }

        // 3. Speed & rival Psy-Crow progression.
        self.boost_timer = (self.boost_timer - dt).max(0.0);
        self.hit_stun_timer = (self.hit_stun_timer - dt).max(0.0);

        let target_speed = if self.boost_timer > 0.0 {
            self.base_speed * 2.15
        } else if self.hit_stun_timer > 0.0 {
            self.base_speed * 0.45
        } else {
            self.base_speed
        };
        self.current_speed = approach(self.current_speed, target_speed, 320.0 * dt);
        self.jim_distance += self.current_speed * dt;
        self.tunnel_scroll += (self.current_speed / self.base_speed) * 2.8 * dt;

        // The toaster is a little faster than Jakob without turbo and hurries when he is ahead,
        // so the race stays close.
        let behind = self.jim_distance - self.psycrow_distance;
        let hurry = (behind / 900.0).clamp(0.0, 0.45);
        let psycrow_speed = self.base_speed * (1.10 + hurry + (self.pace - 1.0) * TOASTER_PACE);
        self.psycrow_distance += psycrow_speed * dt;

        // 4. Spawn approaching asteroids, boost spheres & shield orbs.
        self.spawn_timer -= dt;
        if self.spawn_timer <= 0.0 {
            let pause = if self.boost_timer > 0.0 { 0.24 } else { 0.36 };
            self.spawn_timer = pause / self.pace;
            let roll = self.next_unit();
            let lane_x = (self.next_unit() * 2.0 - 1.0) * 0.68;
            let lane_y = (self.next_unit() * 2.0 - 1.0) * 0.68;
            let (kind, radius) = if roll < 0.16 {
                (TunnelObstacleKind::BoostSphere, 0.16)
            } else if roll < 0.25 {
                (TunnelObstacleKind::ShieldOrb, 0.16)
            } else {
                (TunnelObstacleKind::Asteroid, 0.19)
            };
            self.objects.push(TunnelObject {
                lane_x,
                lane_y,
                z: 1.0,
                radius,
                kind,
                alive: true,
            });
        }

        // 5. Advance plasma shots down the tunnel & shatter asteroids.
        for shot in &mut self.shots {
            shot.z += 1.9 * dt;
            if shot.z > 1.02 {
                shot.alive = false;
                continue;
            }
            for obj in &mut self.objects {
                if !obj.alive || obj.kind != TunnelObstacleKind::Asteroid {
                    continue;
                }
                let dz = (shot.z - obj.z).abs();
                let dx = shot.lane_x - obj.lane_x;
                let dy = shot.lane_y - obj.lane_y;
                if dz < 0.09 && (dx * dx + dy * dy).sqrt() < obj.radius + 0.08 {
                    obj.alive = false;
                    shot.alive = false;
                    self.score_gained += 75;
                    events.push(GameEvent::EnemyDefeated);
                    break;
                }
            }
        }
        self.shots.retain(|s| s.alive);

        // 6. Advance tunnel objects toward Jim (`z -> 0`) and resolve collisions.
        let z_speed = (self.current_speed / self.base_speed) * 0.68;
        for obj in &mut self.objects {
            if !obj.alive {
                continue;
            }
            obj.z -= z_speed * dt;
            if obj.z <= 0.10 && obj.z >= -0.05 {
                let dx = self.jim_x - obj.lane_x;
                let dy = self.jim_y - obj.lane_y;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist <= obj.radius + 0.11 {
                    obj.alive = false;
                    match obj.kind {
                        TunnelObstacleKind::BoostSphere => {
                            self.boost_charges = (self.boost_charges + 1).min(9);
                            self.score_gained += 150;
                            events.push(GameEvent::PickupCollected);
                        }
                        TunnelObstacleKind::ShieldOrb => {
                            self.shield_hp = (self.shield_hp + 1).min(5);
                            self.score_gained += 200;
                            events.push(GameEvent::PickupCollected);
                        }
                        TunnelObstacleKind::Asteroid => {
                            if self.boost_timer <= 0.0 && self.hit_stun_timer <= 0.0 {
                                self.hit_stun_timer = if self.shield_hp > 0 {
                                    SHIELDED_STUN
                                } else {
                                    BARE_STUN
                                };
                                self.shield_hp = (self.shield_hp - 1).max(0);
                                events.push(GameEvent::PlayerHurt);
                            }
                        }
                    }
                }
            } else if obj.z < -0.08 {
                obj.alive = false;
            }
        }
        self.objects.retain(|o| o.alive);

        // 7. Check race finish condition.
        if self.jim_distance >= self.finish_distance
            || self.psycrow_distance >= self.finish_distance
        {
            self.finish_age = Some(0.0);
            self.objects.clear();
            self.shots.clear();
            self.player_won = self.jim_distance >= self.psycrow_distance;
            events.push(GameEvent::Sneeze);
        }
    }

    fn sneeze(&mut self, dt: f32, input: &InputState, events: &mut Vec<GameEvent>) {
        let Some(age) = &mut self.finish_age else {
            return;
        };
        let before = *age;
        *age += dt;
        // Drawn in with the breath, then shot out.
        self.tunnel_scroll += if *age < SNEEZE_AT { -1.6 } else { 15.0 } * dt;
        if before < SNEEZE_AT + 0.5 && *age >= SNEEZE_AT + 0.5 {
            events.push(GameEvent::RaceFinished);
        }
        let skipped = before > SNEEZE_AT && (input.jump_pressed || input.shoot_pressed);
        if *age >= FINISH_SECS || skipped {
            self.finished = true;
            self.score_gained += if self.player_won { 2000 } else { 500 };
        }
    }
}

impl Default for AndyAsteroidsState {
    fn default() -> Self {
        Self::new()
    }
}
