//! Combat: plasma shots, whip hits, projectiles and damage handling.

use super::constants::{DEATH_SECS, DEATH_SKIP_SECS, IRIS_SECS};
use super::entities::{Pickup, PickupKind};
use super::*;

/// How long spilled soup stays hot.
const PUDDLE_SECS: f32 = 2.8;
/// Every few defeated enemies leave something that repairs the suit.
const KILLS_PER_DROP: u32 = 3;

impl GameState {
    pub(super) fn try_fire_plasma(&mut self) {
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

    pub(super) fn try_fire_mega_plasma(&mut self) {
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

    pub(super) fn resolve_whip_attack_hits(&mut self) {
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
            if enemy.alive && whip_box.intersects(enemy.hurtbox()) {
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
            && whip_box.intersects(self.boss.hurtbox())
        {
            self.player.whip_hit_used = true;
            let defeated = self.boss.take_damage(WHIP_BOSS_DAMAGE);
            self.on_boss_damaged(defeated);
        }
    }

    pub(super) fn update_projectiles(&mut self, dt: f32) {
        // Defeating a boss or losing a life clears projectiles, so both are applied after the loop.
        let mut boss_hits = Vec::new();
        let mut player_hits = Vec::new();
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
            match p.kind {
                ProjectileKind::Dentures => {
                    Self::hop_dentures(&mut p, dt, &self.level, &self.hills);
                }
                ProjectileKind::Sock => Self::steer_sock(&mut p, dt),
                _ => {}
            }

            let p_rect = p.bounds();

            // World collision (except Shockwaves which skim the floor).
            let passes_walls = matches!(
                p.kind,
                ProjectileKind::Shockwave
                    | ProjectileKind::Puddle
                    | ProjectileKind::Dentures
                    | ProjectileKind::Sock
            );
            if p.alive && !passes_walls {
                for plat in &self.level.platforms {
                    if plat.kind == PlatformKind::Solid && p_rect.intersects(plat.rect) {
                        if p.kind == ProjectileKind::SoupBomb && !p.from_player {
                            p.kind = ProjectileKind::Puddle;
                            p.vel = Vec2::zero();
                            p.gravity_scale = 0.0;
                            p.lifetime = PUDDLE_SECS;
                            p.pos.y = plat.rect.y - p.radius;
                            break;
                        }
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
                        if enemy.alive
                            && p_rect.intersects(enemy.hurtbox())
                            && Self::strikes(&p, enemy.hurtbox().center(), dt)
                        {
                            let killed = enemy.damage(p.damage);
                            let center = enemy.center();
                            let pts = enemy.score_value;
                            Self::spend(&mut p);
                            self.on_enemy_damaged(center, pts, killed);
                            break;
                        }
                    }
                }

                // Hit Chuck Boss.
                if p.alive
                    && self.boss.active
                    && self.boss.phase != BossPhase::Defeated
                    && p_rect.intersects(self.boss.hurtbox())
                    && Self::strikes(&p, self.boss.hurtbox().center(), dt)
                {
                    Self::spend(&mut p);
                    boss_hits.push(self.boss.take_damage(p.damage));
                }
                if p.kind == ProjectileKind::Sock
                    && Self::comes_back(&p)
                    && p_rect.intersects(self.player.hitbox())
                {
                    p.alive = false;
                    self.catch_sock();
                }
            } else if p.alive && !p.from_player && p_rect.intersects(self.player.hitbox()) {
                p.alive = false;
                let dir = if p.vel.x >= 0.0 { 1.0 } else { -1.0 };
                player_hits.push((p.damage, dir));
            }

            self.projectiles[i] = p;
            i += 1;
        }
        self.projectiles.retain(|p| p.alive);
        for defeated in boss_hits {
            self.on_boss_damaged(defeated);
        }
        for (damage, dir) in player_hits {
            self.damage_player(damage, dir);
        }
    }

    pub(super) fn on_enemy_damaged(&mut self, center: Vec2, score_value: u32, killed: bool) {
        if killed {
            self.score += score_value;
            self.enemies_defeated += 1;
            if self.enemies_defeated.is_multiple_of(KILLS_PER_DROP) {
                self.level
                    .pickups
                    .push(Pickup::new(center, PickupKind::Atom, 0.0));
            }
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

    pub(super) fn on_boss_damaged(&mut self, defeated: bool) {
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

    pub(super) fn damage_player(&mut self, amount: i32, knockback_dir: f32) -> bool {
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
            self.boss_talk.gloat(&self.boss);
            true
        } else {
            false
        }
    }

    pub(super) fn handle_player_death_check(&mut self) {
        if self.player.health > 0 {
            return;
        }
        // Whoever falls together with the boss has still won.
        if self.boss_arena_locked && self.boss.phase == BossPhase::Defeated {
            self.player.health = 1;
            return;
        }
        self.events.push(GameEvent::PlayerDied);
        self.player.lives -= 1;
        self.death_scene = Some(DEATH_SECS);
        self.camera.add_trauma(0.5);
        self.effects.spawn_burst(
            self.player.center(),
            14,
            ParticleKind::Star,
            [255, 235, 120],
            (90.0, 260.0),
            0.6,
            320.0,
        );
    }

    /// The world stands still while Jakob falls apart. Returns whether it does.
    pub(super) fn run_death_scene(&mut self, dt: f32, input: &InputState) -> bool {
        let Some(left) = self.death_scene else {
            return false;
        };
        let mut after = left - dt;
        if DEATH_SECS - left > DEATH_SKIP_SECS && (input.jump_pressed || input.shoot_pressed) {
            after = after.min(IRIS_SECS);
        }
        self.death_scene = Some(after.max(0.0));
        if after <= 0.0 {
            self.go_on_after_death();
        }
        true
    }

    fn go_on_after_death(&mut self) {
        if self.player.lives > 0 {
            self.death_scene = None;
            match self.last_air_station.filter(|_| self.player.in_submarine) {
                Some(station) => {
                    self.player
                        .respawn_at(station - Vec2::new(13.0, PLAYER_HEIGHT * 0.5));
                    self.player.in_submarine = true;
                }
                None => {
                    self.player.respawn_at(self.current_checkpoint);
                    self.level.ready_vehicles_after(self.current_checkpoint.x);
                }
            }
            // Behind the closed iris, so it does not have to rush there.
            let locked = self.camera.locked_bounds;
            self.camera = GameCamera::new(self.player.center());
            self.camera.locked_bounds = locked;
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
