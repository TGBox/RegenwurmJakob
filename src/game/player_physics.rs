//! Player movement: platforming, whip swing, submarine, collisions and level hazards.

use super::constants::{
    FLUSH_EXIT_SPEED, FLUSH_SPEED, FLUSH_WATER, SUB_SAFE_SPEED, TRUMPET_PUSH, TRUMPET_SPEED,
};
use super::entities::TrumpetState;
use super::level::HazardKind;
use super::level::StageTheme;
use super::player::{AimDir, PipeRide};
use super::*;

impl GameState {
    pub(super) fn update_moving_platforms_and_compactors(&mut self, dt: f32) {
        let player_box = self.player.hitbox();
        for plat in &mut self.level.moving_platforms {
            // Carry player if standing cleanly on top of this moving platform.
            let rect = plat.rect();
            let on_top = self.player.on_ground
                && self.player.swing.is_none()
                && player_box.right() > rect.x + 2.0
                && player_box.x < rect.right() - 2.0
                && (player_box.bottom() - rect.y).abs() <= 4.5;
            if plat.sinks {
                plat.sink(dt, on_top);
            } else {
                plat.update(dt);
            }
            if on_top {
                self.player.pos += plat.delta();
            }
        }

        for tire in &mut self.level.tire_stacks {
            tire.compression = approach(tire.compression, 0.0, 4.5 * dt);
        }

        for trumpet in &mut self.level.trumpets {
            if trumpet.update(dt) && (trumpet.pos.x - self.player.pos.x).abs() < 420.0 {
                self.events
                    .push(if self.level.theme == StageTheme::PlanetSurface {
                        GameEvent::Flushed
                    } else {
                        GameEvent::TrumpetBlast
                    });
            }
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

    /// Drops fly out of a liquid that Jakob falls into, sparks out of live scrap.
    fn splash(&mut self, kind: HazardKind, surface: f32) {
        let color = match kind {
            HazardKind::ToxicOil => [158, 235, 46],
            HazardKind::Lava => [255, 150, 40],
            HazardKind::AcidVat => [255, 200, 80],
            HazardKind::RotSludge => [150, 146, 56],
            HazardKind::ElectricScrap => [150, 235, 255],
            HazardKind::UnderwaterMine | HazardKind::MeteorCrater | HazardKind::HiveThorns => {
                return;
            }
        };
        if kind != HazardKind::ElectricScrap {
            self.events.push(GameEvent::Splash);
        }
        let origin = Vec2::new(self.player.center().x, surface - 6.0);
        self.effects.spawn_fountain(origin, color);
    }

    /// Rushes through a pipe and shoots out of its end.
    fn ride_pipe(&mut self, dt: f32, ride: PipeRide) {
        let way = ride.way + FLUSH_SPEED * dt;
        let pipe = &self.level.pipes[ride.index];
        let to_corner = self.player.pos - self.player.center();
        // Nobody can touch him in there, nor right after he has come out.
        self.player.invuln_timer = self.player.invuln_timer.max(0.35);
        if let Some((at, _)) = pipe.at(way) {
            self.player.pipe = Some(PipeRide { way, ..ride });
            self.player.pos = at + to_corner;
            self.player.vel = Vec2::zero();
            return;
        }
        let (at, dir) = pipe.outlet();
        self.player.pipe = None;
        self.player.pos = at + to_corner;
        self.player.vel = dir * FLUSH_EXIT_SPEED;
        self.player.on_ground = false;
        self.player.scale_x = 0.72;
        self.player.scale_y = 1.34;
        self.events.push(GameEvent::Splash);
        self.effects.spawn_fountain(at, FLUSH_WATER);
    }

    pub(super) fn update_player(&mut self, dt: f32, input: &InputState) {
        let move_x: i8 = (input.right as i8) - (input.left as i8);
        let move_y: i8 = (input.down as i8) - (input.up as i8);

        // Decrement timers & regenerate plasma up to 100.
        self.player.shoot_cooldown = (self.player.shoot_cooldown - dt).max(0.0);
        self.player.gadget_cooldown = (self.player.gadget_cooldown - dt).max(0.0);
        self.player.mega_cooldown = (self.player.mega_cooldown - dt).max(0.0);
        self.player.whip_cooldown = (self.player.whip_cooldown - dt).max(0.0);
        self.player.swing_cooldown = (self.player.swing_cooldown - dt).max(0.0);
        self.player.drop_through_timer = (self.player.drop_through_timer - dt).max(0.0);
        if self.player.on_ground {
            self.player.left_hook = None;
        }
        self.player.invuln_timer = (self.player.invuln_timer - dt).max(0.0);
        self.player.hurt_timer = (self.player.hurt_timer - dt).max(0.0);
        self.player.muzzle_flash_timer = (self.player.muzzle_flash_timer - dt).max(0.0);

        if (self.player.plasma_ammo as i32) < PLASMA_REGEN_CAP {
            self.player.plasma_ammo =
                (self.player.plasma_ammo + PLASMA_REGEN_PER_SEC * dt).min(PLASMA_REGEN_CAP as f32);
        }

        if let Some(ride) = self.player.pipe {
            self.ride_pipe(dt, ride);
            return;
        }

        if move_x > 0 {
            self.player.facing = Facing::Right;
        } else if move_x < 0 {
            self.player.facing = Facing::Left;
        }
        self.player.aim_dir =
            Player::resolve_aim_dir(move_x, move_y, self.player.on_ground, self.player.facing);

        // Only the hook he would grab lights up, also while he is still falling towards it.
        let next = self.hook_in_reach(false, WHIP_SWING_LATCH_RADIUS);
        for (idx, hook) in self.level.whip_hooks.iter_mut().enumerate() {
            hook.active_highlight = match next {
                Some((i, dist)) if i == idx => 1.0 - dist / WHIP_SWING_LATCH_RADIUS * 0.4,
                _ => 0.0,
            };
        }

        // Whip strike OR Hook Latch (works from both ground & air!).
        if input.whip_pressed && self.player.hurt_timer <= 0.0 {
            let dir =
                Player::resolve_whip_dir(move_x, move_y, self.player.on_ground, self.player.facing);
            // In the air the hook comes first: it may be all that is left above a pit.
            let has_target = self.player.on_ground && self.whip_finds_target(dir);
            if let Some(swing) = self.player.swing {
                if swing.hold_timer >= WHIP_SWING_MIN_HOLD_TIME {
                    self.release_whip_swing(false);
                }
            } else if !has_target
                && self.player.swing_cooldown <= 0.0
                && self.try_latch_whip_hook(false)
            {
                self.events.push(GameEvent::WhipLatch);
            } else if self.player.whip_cooldown <= 0.0 {
                self.player.whip_timer = WHIP_DURATION;
                self.player.whip_cooldown = WHIP_COOLDOWN;
                self.player.whip_hit_used = false;
                self.player.whip_has_target = has_target;
                self.player.whip_dir = dir;
                self.events.push(GameEvent::WhipCrack);
            }
        }

        // Auto-latch if player holds whip OR swings into hook range during whip animation.
        if self.player.swing.is_none()
            && self.player.swing_cooldown <= 0.0
            && self.player.hurt_timer <= 0.0
            && !(self.player.whip_timer > 0.0 && self.player.whip_has_target)
            && (input.whip_held || self.player.whip_timer > 0.0)
            && self.try_latch_whip_hook(true)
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
            self.try_fire_gadget();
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

        self.check_environmental_interactions(dt);
        self.player.update_visual_state(dt);
    }

    pub(super) fn update_submarine_physics(&mut self, dt: f32, move_x: i8, move_y: i8) {
        let pace = self.save_data.settings.difficulty.enemy_pace();
        self.player.sub_wall_cooldown = (self.player.sub_wall_cooldown - dt).max(0.0);
        self.player.sub_oxygen = (self.player.sub_oxygen - 6.5 * pace * dt).max(0.0);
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

        // Speed of the hardest contact; gliding along a wall does no harm.
        let mut impact = 0.0_f32;
        self.player.pos.x += self.player.vel.x * dt;
        let mut p_box = self.player.hitbox();
        for plat in &self.level.platforms {
            if plat.kind == PlatformKind::Solid && p_box.intersects(plat.rect) {
                if self.player.vel.x > 0.0 {
                    self.player.pos.x = plat.rect.x - PLAYER_WIDTH;
                } else {
                    self.player.pos.x = plat.rect.right();
                }
                impact = impact.max(self.player.vel.x.abs());
                self.player.vel.x = -self.player.vel.x * 0.55;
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
                impact = impact.max(self.player.vel.y.abs());
                self.player.vel.y = -self.player.vel.y * 0.55;
                p_box = self.player.hitbox();
            }
        }

        if impact > SUB_SAFE_SPEED && self.player.sub_wall_cooldown <= 0.0 {
            self.player.sub_wall_cooldown = 0.55;
            self.player.sub_hull = (self.player.sub_hull - 18.0 * pace).max(0.0);
            self.camera.add_trauma(0.32);
            self.events.push(GameEvent::SubBump);
            if self.player.sub_hull <= 0.0 {
                self.player.health = 0;
            }
        }
        self.follow_hills(false);
        self.player.on_ground = false;
    }

    /// True if a head attack in this direction would hit an enemy, the boss or the dumpling.
    fn whip_finds_target(&self, dir: AimDir) -> bool {
        let area = self.player.whip_area(dir);
        let boss = self.boss.active && self.boss.phase != BossPhase::Defeated;
        (boss && area.intersects(self.boss.hurtbox()))
            || self
                .level
                .enemies
                .iter()
                .any(|e| e.alive && area.intersects(e.hurtbox()))
            || self
                .peter_puppy
                .as_ref()
                .is_some_and(|d| d.monster_timer <= 0.0 && area.intersects(d.bounds()))
    }

    /// The closest hook and its distance, but rather the next one than the one he has just let
    /// go of. A button that is merely held (`onward`) never takes that one again before he lands.
    /// `above` is how far he may be above it.
    fn hook_in_reach(&self, onward: bool, above: f32) -> Option<(usize, f32)> {
        let center = self.player.center();
        let again = |i: usize| self.player.left_hook == Some(i);
        let hooks = self.level.whip_hooks.iter().enumerate();
        hooks
            .filter(|(i, hook)| !(onward && again(*i)) && hook.pos.y <= center.y + above)
            .map(|(i, hook)| (i, center.distance(hook.pos)))
            .filter(|(_, dist)| *dist <= WHIP_SWING_LATCH_RADIUS)
            .min_by(|a, b| again(a.0).cmp(&again(b.0)).then(a.1.total_cmp(&b.1)))
    }

    pub(super) fn try_latch_whip_hook(&mut self, onward: bool) -> bool {
        let p_center = self.player.center();
        if let Some((hook_idx, dist)) = self.hook_in_reach(onward, 42.0) {
            let hook_pos = self.level.whip_hooks[hook_idx].pos;
            // The neck catches him exactly where he is, `reel_neck` brings it to a good length.
            let rope_len = dist.max(12.0);
            let rel = p_center - hook_pos;
            let angle = rel.x.atan2(rel.y);
            let along = self.player.vel.x * angle.cos() - self.player.vel.y * angle.sin();
            let angular_vel = if along.abs() < WHIP_SWING_KICK {
                self.player.facing.sign() * WHIP_SWING_KICK / rope_len.max(WHIP_SWING_MIN_LEN)
            } else {
                along / rope_len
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

    pub(super) fn release_whip_swing(&mut self, with_jump_boost: bool) {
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
            self.player.left_hook = Some(swing.hook_index);
            if with_jump_boost {
                self.player.scale_x = 0.78;
                self.player.scale_y = 1.25;
                self.events.push(GameEvent::Jump);
            }
        }
    }

    pub(super) fn update_whip_swing_physics(
        &mut self,
        dt: f32,
        move_x: i8,
        move_y: i8,
        input: &InputState,
    ) {
        if input.jump_pressed {
            self.release_whip_swing(true);
            return;
        }
        if let Some(mut swing) = self.player.swing {
            swing.hold_timer += dt;
            let hook_pos = self.level.whip_hooks[swing.hook_index].pos;
            swing.reel_neck(move_y as f32, dt);
            swing.step_pendulum(move_x as f32, dt);

            let (sin, cos) = swing.angle.sin_cos();
            let center = hook_pos + Vec2::new(sin, cos) * swing.rope_len;
            self.player.pos = center - Vec2::new(PLAYER_WIDTH, PLAYER_HEIGHT) * 0.5;
            self.player.vel = Vec2::new(cos, -sin) * (swing.angular_vel * swing.rope_len);
            // Pulls his neck in to clear an edge.
            let body = self.player.hitbox();
            let touches = |p: &Platform| p.kind == PlatformKind::Solid && body.intersects(p.rect);
            if self.level.platforms.iter().any(touches) {
                swing.shorten_neck(dt);
            }
            // The body hangs in line with the neck and its boots trail a little behind.
            let hanging = -swing.angle + (swing.angular_vel * 0.09).clamp(-0.35, 0.35);
            self.player.lean += (hanging - self.player.lean) * (1.0 - (-16.0 * dt).exp());
            self.player.swing = Some(swing);
        }
    }

    pub(super) fn update_platformer_physics(
        &mut self,
        dt: f32,
        move_x: i8,
        move_y: i8,
        input: &InputState,
    ) {
        // Crouching on ground & dropping through one-way platforms (Down + Jump).
        // Whoever runs keeps running and aims at the ground instead.
        self.player.crouching = self.player.on_ground && move_y > 0 && move_x == 0;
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
            let speed_mult = if self.player.on_hamster { 1.45 } else { 1.0 };
            let target_vx = (move_x as f32) * PLAYER_RUN_SPEED * speed_mult;
            // Speed won on a hook carries on through the air as long as he steers along.
            let flying = !self.player.on_ground
                && self.player.vel.x * target_vx > 0.0
                && self.player.vel.x.abs() > target_vx.abs();
            let accel = match (self.player.on_ground, move_x != 0) {
                _ if flying => AIR_DRAG,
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
        // The rotor catches a fall within a moment instead of stopping it dead.
        self.player.vel.y = if self.player.helicopter_active {
            let caught = (self.player.vel.y - HELI_BRAKE * dt).max(max_fall);
            self.player.vel.y.min(caught)
        } else {
            self.player.vel.y.min(max_fall)
        };

        self.move_and_collide_player(dt);
    }

    /// Keeps Jakob on top of the hills: slopes push him up and he sticks to them on the way down.
    pub(super) fn follow_hills(&mut self, was_on_ground: bool) {
        let feet = self.player.hitbox().bottom();
        let x = self.player.center().x;
        // Blocks may overlap; the uppermost one is the ground Jakob stands on.
        let ground = self
            .level
            .platforms
            .iter()
            .map(|p| p.rect)
            .filter(|r| x > r.x && x < r.right() && feet <= r.y + 2.0 && feet > r.y - 60.0)
            .min_by(|a, b| a.y.total_cmp(&b.y));
        let Some(ground) = ground else {
            return;
        };
        let lift = terrain::lift_at(&self.hills, x, ground.y);
        if lift <= 0.0 {
            return;
        }
        let surface = ground.y - lift;
        let falling = self.player.vel.y >= 0.0;
        let reach = if was_on_ground && falling {
            terrain::STICK
        } else {
            0.0
        };
        if feet < surface - reach {
            return;
        }
        self.player.pos.y = surface - PLAYER_HEIGHT;
        if falling {
            self.player.vel.y = 0.0;
            self.player.on_ground = true;
        }
    }

    pub(super) fn standing_on_one_way(&self) -> bool {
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

    /// True if an enemy blocks a sideways step of the untouchable Jakob.
    fn enemy_in_the_way(&self, step: f32) -> bool {
        if step == 0.0 || self.player.invuln_timer <= 0.0 || self.player.on_hamster {
            return false;
        }
        let mut body = self.player.hitbox();
        body.x += step;
        self.level.enemies.iter().any(|enemy| {
            let ahead = (enemy.center().x - body.center().x) * step > 0.0;
            enemy.alive && ahead && body.intersects(enemy.bounds())
        })
    }

    pub(super) fn move_and_collide_player(&mut self, dt: f32) {
        let was_on_ground = self.player.on_ground;
        let prev_vy = self.player.vel.y;

        // Whoever was just hit takes no damage, but still can't run through an enemy.
        if self.enemy_in_the_way(self.player.vel.x * dt) {
            self.player.vel.x = 0.0;
        }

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
        self.follow_hills(was_on_ground);
        let feet = Vec2::new(self.player.center().x, self.player.hitbox().bottom());
        // Less than the slope: he keeps his balance.
        let lean = if self.player.on_ground {
            terrain::tilt_at(&self.hills, feet) * 0.5
        } else {
            0.0
        };
        // The further he leans, as after a swing, the quicker he straightens up.
        let turn = (self.player.lean.abs() * 6.0).max(1.8);
        self.player.lean = approach(self.player.lean, lean, turn * dt);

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

    pub(super) fn check_environmental_interactions(&mut self, dt: f32) {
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

        let blown = self.level.trumpets.iter().any(|t| {
            let air = t.column();
            t.state() == TrumpetState::Blowing && p_box.intersects(air) && p_box.bottom() > air.y
        });
        if blown && self.player.swing.is_none() {
            let faster = self.player.vel.y - TRUMPET_PUSH * dt;
            self.player.vel.y = faster.max(-TRUMPET_SPEED).min(self.player.vel.y);
            self.player.on_ground = false;
            self.player.helicopter_active = false;
        }

        let bowl = self.level.pipes.iter().position(|pipe| {
            self.player.vel.y >= 0.0
                && self.player.swing.is_none()
                && p_box.bottom() <= pipe.bowl().bottom() + 6.0
                && p_box.intersects(pipe.bowl())
        });
        if let Some(index) = bowl {
            self.player.pipe = Some(PipeRide { index, way: 0.0 });
            self.player.whip_timer = 0.0;
            self.player.helicopter_active = false;
            self.effects
                .spawn_fountain(self.level.pipes[index].path[0], FLUSH_WATER);
            self.events.push(GameEvent::Flushed);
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
        let mut touched = None;
        for haz in &self.level.hazards {
            if p_box.intersects(haz.rect) {
                touched = Some((haz.damage, haz.kind, haz.rect.y));
                break;
            }
        }
        if let Some((dmg, kind, surface)) = touched {
            let dir = -self.player.facing.sign();
            if self.damage_player(dmg, dir) {
                self.player.vel.y = -390.0;
                self.splash(kind, surface);
            }
        }

        // Bathysphere Submarine Docks & AirStations (Down the Tubes).
        // A ride ends at its dock at any height, otherwise Jakob could sail past it.
        let passed = |rect: Rect| p_box.center().x > rect.center().x;
        for dock in &mut self.level.submarine_docks {
            let leaves = !dock.enter && self.player.in_submarine && passed(dock.rect);
            if !dock.used && (leaves || p_box.intersects(dock.rect)) {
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
                if p_box.intersects(station.rect) {
                    self.last_air_station = Some(station.rect.center());
                }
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
            let leaves = !dock.mount && self.player.on_hamster && passed(dock.rect);
            if !dock.used && (leaves || p_box.intersects(dock.rect)) {
                dock.used = true;
                self.player.on_hamster = dock.mount;
                self.player.slurped = 0;
                self.effects.spawn_floating_text(
                    self.player.center(),
                    if dock.mount {
                        "STAUBSAUGER-RITT!"
                    } else {
                        "ABGESTIEGEN"
                    },
                    [255, 215, 110],
                    1.1,
                );
                self.events.push(GameEvent::CheckpointActivated);
            }
        }

        // Fall out of bottom of world: rescue on easier difficulties, instant death on Hard.
        if self.player.pos.y > self.level.height + 60.0 {
            self.handle_pit_fall();
        }
    }
}
