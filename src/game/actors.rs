//! World actors: enemies, pickups, set pieces, escort and boss updates.

use super::boss::BossAction;
use super::constants::{
    DUMPLING_GRAVITY, DUMPLING_HYDRANT_HOP, DUMPLING_KICK_X, DUMPLING_KICK_Y, ENTRANCE_ROAR_SECS,
    ENTRANCE_SECS, HOMECOMING_SECS, HOMECOMING_SPLASH, TOUCH_DAMAGE,
};
use super::entities::{Enemy, TrumpetState, POUNCE_PAUSE, SHOT_WINDUP};
use super::save::Difficulty;
use super::*;

/// How long a hit woodlouse stays curled up (and invulnerable) before uncurling.
const WOODLOUSE_CURL_TIME: f32 = 1.4;
/// Height of a pounce and the distance from which enemies try it.
const POUNCE_HEIGHT: f32 = 66.0;
const POUNCE_REACH: f32 = 130.0;
/// Chasers keep this distance from a Jakob who was just hit.
const RESPECT_DISTANCE: f32 = 46.0;

impl GameState {
    pub(super) fn update_cow_catapult(&mut self, dt: f32) {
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

    pub(super) fn update_pickups_and_checkpoints(&mut self, dt: f32) {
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
                let heal_floor = self.save_data.settings.difficulty.checkpoint_heal_floor();
                if self.player.health < heal_floor {
                    self.player.health = heal_floor;
                }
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

        let mut gnome = None;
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
                PickupKind::Gnome(index) => gnome = Some((index, pickup.pos)),
                PickupKind::Gadget(gadget) => {
                    // More of the same adds up, anything else is swapped.
                    let left = match self.player.gadget {
                        Some((owned, left)) if owned == gadget => left,
                        _ => 0,
                    };
                    self.player.gadget = Some((gadget, (left + gadget.supply()).min(99)));
                    self.score += 200;
                    self.effects.spawn_floating_text(
                        pickup.pos,
                        format!("{}!", gadget.name()),
                        [255, 150, 190],
                        1.2,
                    );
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
        if let Some((index, pos)) = gnome {
            self.collect_gnome(index, pos);
        }
    }

    pub(super) fn update_enemies(&mut self, dt: f32) {
        let player_center = self.player.center();
        let player_box = self.player.hitbox();
        let on_hamster = self.player.on_hamster;
        let airborne = !self.player.on_ground;
        let untouchable = self.player.invuln_timer > 0.0;
        let difficulty = self.save_data.settings.difficulty;
        let pace = difficulty.enemy_pace();
        let pounces = difficulty != Difficulty::Easy;
        let mut contact_damage_dir = None;
        let mut new_projectiles: Vec<Projectile> = Vec::new();
        let mut shot_sounds = Vec::new();
        let mut trampled_hits: Vec<(Vec2, u32, bool)> = Vec::new();

        for enemy in &mut self.level.enemies {
            if !enemy.alive {
                if enemy.tumble > 0.0 {
                    enemy.tumble -= dt;
                    enemy.vel.y += 1100.0 * dt;
                    enemy.pos += enemy.vel * dt;
                }
                continue;
            }
            if enemy.flash_timer > 0.0 {
                enemy.flash_timer = (enemy.flash_timer - dt).max(0.0);
            }
            enemy.state_timer += dt;
            let had_crouched = enemy.pounce().is_some_and(|t| t < 0.0);
            enemy.attack_cooldown = (enemy.attack_cooldown - dt).max(0.0);
            let distance = enemy.center().distance(player_center);
            let crouches = enemy.pounce().is_some_and(|t| t < 0.0);
            if had_crouched && !crouches {
                let feet = Vec2::new(enemy.center().x, enemy.bounds().bottom());
                self.effects.spawn_burst(
                    feet,
                    8,
                    ParticleKind::Dust,
                    [214, 200, 176],
                    (40.0, 120.0),
                    0.35,
                    160.0,
                );
            }
            let waits = crouches || (untouchable && distance < RESPECT_DISTANCE);
            let chase = if waits { 0.0 } else { pace };
            let mut fires = false;
            if let Some((range, pause)) = enemy.shot_timing() {
                if distance >= range {
                    // Whoever comes into range first sees the shooter wind up.
                    enemy.attack_cooldown = enemy.attack_cooldown.max(SHOT_WINDUP);
                } else if enemy.attack_cooldown <= 0.0 {
                    enemy.attack_cooldown = pause / pace;
                    fires = true;
                }
            }

            match enemy.kind {
                EnemyKind::PsychoCrow | EnemyKind::DemonImp => {
                    let swoop_speed = if enemy.kind == EnemyKind::DemonImp {
                        185.0
                    } else {
                        165.0
                    };
                    if distance < 245.0 && enemy.attack_cooldown <= 0.0 {
                        enemy.aggro = true;
                    }
                    if enemy.aggro {
                        let target = Vec2::new(player_center.x, player_center.y - 18.0);
                        let dir = (target - enemy.center()).normalized_or_zero();
                        enemy.vel = dir * swoop_speed * pace;
                        enemy.pos += enemy.vel * dt;
                        enemy.facing = if enemy.vel.x >= 0.0 {
                            Facing::Right
                        } else {
                            Facing::Left
                        };
                        if distance < 52.0 || enemy.state_timer > 2.2 {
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
                        enemy.vel.x = chase_dir * 155.0 * chase;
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
                    let ground_y = enemy.home_pos.y + enemy.size.y;
                    let lift = terrain::lift_at(&self.hills, enemy.center().x, ground_y);
                    let hop = (enemy.state_timer * 5.0).sin().abs() * 26.0;
                    enemy.pos.y = enemy.home_pos.y - hop - lift;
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
                    if fires {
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
                        shot_sounds.push(GameEvent::FireballFired);
                    }
                }
                EnemyKind::TubeFish => {
                    if distance < 210.0 {
                        let dir = (player_center - enemy.center()).normalized_or_zero();
                        enemy.vel = dir * 130.0 * chase;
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
                        enemy.vel.x = chase_dir * 125.0 * chase;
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
                    if fires {
                        shot_sounds.push(GameEvent::AcidSpat);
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
                EnemyKind::MoldSpore => {
                    if enemy.pos.x <= enemy.patrol_min_x {
                        enemy.vel.x = 40.0;
                    } else if enemy.pos.x >= enemy.patrol_max_x {
                        enemy.vel.x = -40.0;
                    }
                    enemy.pos.x += enemy.vel.x * dt;
                    enemy.pos.y = enemy.home_pos.y + (enemy.state_timer * 1.8).sin() * 24.0;
                    if fires {
                        shot_sounds.push(GameEvent::SporesPuffed);
                        for i in 0..6 {
                            let angle = i as f32 * std::f32::consts::TAU / 6.0;
                            new_projectiles.push(Projectile {
                                pos: enemy.center(),
                                vel: Vec2::new(angle.cos() * 95.0, angle.sin() * 95.0),
                                radius: 8.0,
                                kind: ProjectileKind::Spore,
                                damage: 10,
                                from_player: false,
                                lifetime: 1.3,
                                gravity_scale: 0.0,
                                alive: true,
                            });
                        }
                    }
                }
                EnemyKind::Woodlouse => {
                    let speed = if enemy.aggro {
                        if enemy.state_timer >= WOODLOUSE_CURL_TIME {
                            enemy.aggro = false;
                        }
                        // Rolling ball charges toward the player.
                        let dir = (player_center.x - enemy.center().x).signum();
                        enemy.vel.x = approach(enemy.vel.x, dir * 230.0, 900.0 * dt);
                        enemy.vel.x.abs()
                    } else {
                        55.0
                    };
                    if !enemy.aggro {
                        if enemy.pos.x <= enemy.patrol_min_x {
                            enemy.vel.x = speed;
                        } else if enemy.pos.x >= enemy.patrol_max_x {
                            enemy.vel.x = -speed;
                        } else if enemy.vel.x.abs() != speed {
                            enemy.vel.x = enemy.vel.x.signum() * speed;
                        }
                    }
                    enemy.pos.x += enemy.vel.x * dt;
                    enemy.pos.x = enemy.pos.x.clamp(
                        enemy.patrol_min_x,
                        enemy.patrol_max_x.max(enemy.patrol_min_x),
                    );
                    enemy.facing = if enemy.vel.x >= 0.0 {
                        Facing::Right
                    } else {
                        Facing::Left
                    };
                }
                EnemyKind::HiveWasp => {
                    if distance < 240.0 {
                        let dir = (player_center - enemy.center()).normalized_or_zero();
                        enemy.vel = dir * 175.0 * chase;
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

            let across = (enemy.center().x - player_center.x).abs();
            let above = (0.0..POUNCE_REACH).contains(&(enemy.center().y - player_center.y));
            if pounces
                && enemy.pounces()
                && airborne
                && above
                && !untouchable
                && across < POUNCE_REACH
                && enemy.attack_cooldown <= 0.0
            {
                enemy.attack_cooldown = POUNCE_PAUSE;
            }

            if terrain::walks_on_hills(enemy.kind) {
                let ground_y = enemy.home_pos.y + enemy.size.y;
                let lift = terrain::lift_at(&self.hills, enemy.center().x, ground_y);
                // The mutant has just set its hop above level ground, the others never leave it.
                let level_y = if enemy.kind == EnemyKind::LabMutant {
                    enemy.pos.y
                } else {
                    enemy.home_pos.y
                };
                let height = enemy.pounce().map_or(0.0, |t| {
                    (t.max(0.0) * std::f32::consts::PI).sin() * POUNCE_HEIGHT
                });
                enemy.pos.y = level_y - lift - height;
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
        self.events.append(&mut shot_sounds);

        for (center, score_value, killed) in trampled_hits {
            self.on_enemy_damaged(center, score_value, killed);
            if killed {
                self.player.slurped += 1;
                let bonus = 50 * self.player.slurped;
                self.score += bonus;
                // Only the newest count stays readable.
                self.effects
                    .floating_texts
                    .retain(|t| !t.text.starts_with("SCHLÜRF"));
                self.effects.spawn_floating_text(
                    self.player.center() - Vec2::new(0.0, 62.0),
                    format!("SCHLÜRF x{}! +{bonus}", self.player.slurped),
                    [255, 215, 110],
                    0.9,
                );
            }
        }

        if let Some(dir) = contact_damage_dir {
            self.damage_player(TOUCH_DAMAGE, dir);
        }
    }

    /// True while a head attack would carry the dumpling over the crater ahead of it.
    pub fn dumpling_wants_kick(&self) -> bool {
        const AIR_SECS: f32 = -2.0 * DUMPLING_KICK_Y / DUMPLING_GRAVITY;
        let Some(dumpling) = &self.peter_puppy else {
            return false;
        };
        let body = dumpling.bounds();
        dumpling.on_ground
            && dumpling.monster_timer <= 0.0
            && self.level.hazards.iter().any(|h| {
                let lands_at = body.right() + DUMPLING_KICK_X * AIR_SECS;
                body.x < h.rect.x && lands_at > h.rect.right() + 8.0
            })
    }

    /// Alone it does not dare to step into a crater and stops at the edge until Jakob is back.
    fn dumpling_waits(&self, dumpling: &PeterPuppy) -> bool {
        const EDGE: f32 = 45.0;
        const ALONE: f32 = 300.0;
        let body = dumpling.bounds();
        (self.player.center().x - body.center().x).abs() > ALONE
            && self
                .level
                .hazards
                .iter()
                .any(|h| (0.0..EDGE).contains(&(h.rect.x - body.right())))
    }

    pub(super) fn update_peter_puppy(&mut self, dt: f32) {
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
            peter.vel.y = (peter.vel.y + DUMPLING_GRAVITY * dt).min(540.0);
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
                    peter.vel = Vec2::new(DUMPLING_KICK_X, DUMPLING_KICK_Y);
                    peter.on_ground = false;
                    self.score += 150;
                    self.effects.spawn_floating_text(
                        peter.center(),
                        "PLOPP! +150",
                        [255, 225, 120],
                        0.85,
                    );
                    self.events.push(GameEvent::PeterWhipped);
                }
            }
        }

        if peter.on_ground {
            let pace = if self.dumpling_waits(&peter) {
                0.0
            } else {
                74.0
            };
            peter.vel.x = approach(peter.vel.x, pace, 420.0 * dt);
        }
        let sprayed = self.level.trumpets.iter().any(|hydrant| {
            hydrant.state() == TrumpetState::Blowing && hydrant.column().intersects(peter.bounds())
        });
        if sprayed && peter.on_ground {
            peter.vel.y = DUMPLING_HYDRANT_HOP;
        }
        peter.vel.y = (peter.vel.y + DUMPLING_GRAVITY * dt).min(560.0);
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

        // Hills lift him like everybody else.
        for plat in &self.level.platforms {
            let lift = terrain::lift_at(&self.hills, peter.center().x, plat.rect.y);
            let surface = plat.rect.y - lift;
            let feet = peter.bounds().bottom();
            let close = feet <= plat.rect.y + 2.0 && feet >= surface - terrain::STICK;
            if lift > 0.0 && close && peter.vel.y >= 0.0 {
                peter.pos.y = surface - peter.size.y;
                peter.vel.y = 0.0;
                peter.on_ground = true;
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
                "GRRR! MONSTER-KNÖDEL!",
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
            self.show_toast("KNÖDEL GERETTET!", 2.5);
            self.events.push(GameEvent::PeterWhipped);
            self.homecoming = Some(0.0);
        }

        self.peter_puppy = Some(peter);
    }

    /// The dumpling jumps into its pot while everything else waits. Returns whether it does.
    pub(super) fn run_homecoming(&mut self, dt: f32, input: &InputState) -> bool {
        let Some(before) = self.homecoming else {
            return false;
        };
        let age = before + dt;
        self.homecoming = Some(age);
        if before < HOMECOMING_SPLASH && age >= HOMECOMING_SPLASH {
            self.events.push(GameEvent::Splash);
            self.camera.add_trauma(0.4);
            if let Some(dumpling) = &self.peter_puppy {
                let pot = Vec2::new(dumpling.house_x + 28.0, dumpling.pos.y - 48.0);
                let above = pot - Vec2::new(0.0, 46.0);
                for (color, speed) in [([255, 190, 95], 340.0), ([250, 235, 200], 220.0)] {
                    self.effects.spawn_burst(
                        pot,
                        14,
                        ParticleKind::Plasma,
                        color,
                        (70.0, speed),
                        0.8,
                        420.0,
                    );
                }
                self.effects
                    .spawn_floating_text(above, "PLATSCH! DAHEIM!", [255, 235, 120], 1.7);
            }
        }
        let skipped = before > HOMECOMING_SPLASH && (input.jump_pressed || input.shoot_pressed);
        if age >= HOMECOMING_SECS || skipped {
            self.events.push(GameEvent::BossDefeated);
            self.record_run(true);
            self.screen = GameScreen::LevelClear;
            self.menu_cursor = 0;
        }
        true
    }

    /// Two wasps for the queen, as long as there are not too many of them.
    fn summon_wasps(&mut self) {
        const MOST: usize = 3;
        let arena = (self.boss.arena_min_x, self.boss.arena_max_x);
        for side in [-1.0, 1.0] {
            let flying =
                |e: &&Enemy| e.alive && e.kind == EnemyKind::HiveWasp && e.home_pos.x > arena.0;
            if self.level.enemies.iter().filter(flying).count() >= MOST {
                return;
            }
            let id = self.level.enemies.iter().map(|e| e.id).max().unwrap_or(0) + 1;
            let at = Vec2::new(
                (self.boss.center().x + side * 90.0).clamp(arena.0 + 10.0, arena.1 - 40.0),
                self.boss.floor_y - 165.0,
            );
            let wasp = Enemy::new(id, EnemyKind::HiveWasp, at, arena.0 + 10.0, arena.1 - 40.0);
            self.level.enemies.push(wasp);
        }
        self.events.push(GameEvent::BossRoar);
    }

    /// The world stands still while the camera visits the boss. Returns whether it does.
    pub(super) fn run_boss_entrance(&mut self, dt: f32) -> bool {
        let Some(left) = self.boss_entrance.filter(|left| *left > 0.0) else {
            return false;
        };
        let after = (left - dt).max(0.0);
        self.boss_entrance = Some(after);
        let roar_at = ENTRANCE_SECS - ENTRANCE_ROAR_SECS;
        if left > roar_at && after <= roar_at {
            self.events.push(GameEvent::BossRoar);
            self.camera.add_trauma(0.55);
        }
        true
    }

    pub(super) fn update_boss_and_finale(&mut self, dt: f32) {
        if !self.boss_arena_locked
            && self.boss.phase != BossPhase::Defeated
            && self.player.pos.x >= self.level.boss_trigger_x
        {
            self.boss_arena_locked = true;
            self.camera.locked_bounds = Some(self.level.boss_arena_bounds);
            if self.boss.activate() && self.boss_entrance.is_some() {
                self.events.push(GameEvent::BossRoar);
                self.camera.add_trauma(0.45);
            }
        }
        // Not in mid-air, Jakob would hang there all the time.
        if self.boss_entrance.is_none()
            && self.player.on_ground
            && self.boss.active
            && self.boss.action == BossAction::Intro
        {
            self.boss_entrance = Some(ENTRANCE_SECS);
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
            BossStepSignal::Hopped => {
                self.events.push(GameEvent::DecorHit);
            }
            BossStepSignal::Summon => self.summon_wasps(),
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
                if self.boss.kind == BossKind::TuberKing {
                    self.finish_compost_cellar();
                    return;
                }
                self.cow_finale
                    .trigger(self.boss.center().x, self.boss.floor_y);
            }
        }

        self.boss_talk.update(dt, &self.boss);

        // Boss contact damage while active and alive.
        if self.boss.active
            && self.boss.phase != BossPhase::Defeated
            && !self.boss.is_burrowed()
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
}
