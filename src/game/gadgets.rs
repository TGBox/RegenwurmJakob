//! Special ammunition: wind-up dentures that hop along and bite, and a smelly sock that comes
//! back. While there are some left, one flies along with the plasma every now and then.

use super::entities::PickupKind;
use super::terrain::{lift_at, Hill};
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gadget {
    Dentures,
    Sock,
}

const DENTURES_DAMAGE: i32 = 4;
const DENTURES_SPEED: f32 = 235.0;
const DENTURES_SECS: f32 = 3.6;
const DENTURES_HOP: f32 = -215.0;
/// Every bite wears the spring out.
const BITE_COST: f32 = 0.7;
/// Height of a step it climbs without turning round.
const DENTURES_STEP: f32 = 16.0;

const SOCK_DAMAGE: i32 = 3;
const SOCK_SPEED: f32 = 500.0;
const SOCK_SECS: f32 = 1.7;
/// Remaining lifetimes between which it turns round.
const SOCK_TURNS: f32 = 1.25;
const SOCK_BACK: f32 = 0.85;

impl Gadget {
    pub fn name(self) -> &'static str {
        match self {
            Gadget::Dentures => "KLAPPERGEBISS",
            Gadget::Sock => "STINKESOCKE",
        }
    }

    /// Shots in one pickup.
    pub fn supply(self) -> u32 {
        match self {
            Gadget::Dentures => 12,
            Gadget::Sock => 10,
        }
    }

    fn cooldown(self) -> f32 {
        match self {
            Gadget::Dentures => 0.7,
            Gadget::Sock => 0.6,
        }
    }

    fn projectile(self) -> ProjectileKind {
        match self {
            Gadget::Dentures => ProjectileKind::Dentures,
            Gadget::Sock => ProjectileKind::Sock,
        }
    }
}

impl LevelData {
    /// Turns some of the plasma cells into gadgets, those are all in places Jakob can reach.
    pub fn hide_gadgets(&mut self) {
        let mut cells: Vec<_> = self
            .pickups
            .iter_mut()
            .filter(|pickup| pickup.kind == PickupKind::PlasmaCell)
            .collect();
        cells.sort_by(|a, b| a.pos.x.total_cmp(&b.pos.x));
        let gadgets = [Gadget::Dentures, Gadget::Sock].into_iter().cycle();
        for (cell, gadget) in cells.into_iter().step_by(2).zip(gadgets) {
            cell.kind = PickupKind::Gadget(gadget);
        }
    }
}

impl GameState {
    /// Fires special ammunition on top of the plasma, so picking it up never is a drawback.
    pub(super) fn try_fire_gadget(&mut self) {
        let Some((gadget, left)) = self.player.gadget else {
            return;
        };
        if self.player.gadget_cooldown > 0.0 || self.player.in_submarine {
            return;
        }
        let used = u32::from(!self.save_data.has_endless_gadgets());
        self.player.gadget = (left > used).then_some((gadget, left - used));
        self.player.gadget_cooldown = gadget.cooldown();
        self.player.muzzle_flash_timer = 0.06;
        let dir = self.player.aim_dir.vector();
        let (vel, radius, damage, lifetime, gravity_scale) = match gadget {
            Gadget::Dentures => {
                // Straight up or down it still has to walk somewhere.
                let ahead = if dir.x.abs() < 0.1 {
                    self.player.facing.sign() * 0.5
                } else {
                    dir.x
                };
                let vel = Vec2::new(ahead * DENTURES_SPEED, dir.y * 330.0 - 120.0);
                (vel, 13.0, DENTURES_DAMAGE, DENTURES_SECS, 0.5)
            }
            Gadget::Sock => (dir * SOCK_SPEED, 12.0, SOCK_DAMAGE, SOCK_SECS, 0.0),
        };
        self.projectiles.push(Projectile {
            pos: self.player.muzzle_position(),
            vel,
            radius,
            kind: gadget.projectile(),
            damage,
            from_player: true,
            lifetime,
            gravity_scale,
            alive: true,
        });
        self.events.push(match gadget {
            Gadget::Dentures => GameEvent::DenturesWound,
            Gadget::Sock => GameEvent::SockThrown,
        });
    }

    /// Moves the dentures over the ground: they hop, climb small steps and turn round at walls.
    pub(super) fn hop_dentures(p: &mut Projectile, dt: f32, level: &LevelData, hills: &[Hill]) {
        let feet_before = p.pos.y - p.vel.y * dt + p.radius;
        for plat in &level.platforms {
            let within = p.pos.x > plat.rect.x - 4.0 && p.pos.x < plat.rect.right() + 4.0;
            let solid = plat.kind == PlatformKind::Solid;
            let lift = if solid {
                lift_at(hills, p.pos.x, plat.rect.y)
            } else {
                0.0
            };
            let top = plat.rect.y - lift;
            let step = if solid { DENTURES_STEP } else { 2.0 };
            let feet = p.pos.y + p.radius;
            if within && p.vel.y >= 0.0 && feet >= top && feet_before <= top + step {
                p.pos.y = top - p.radius;
                p.vel.y = DENTURES_HOP;
            } else if solid && feet > top + step && p.bounds().intersects(plat.rect) {
                p.vel.x = p.vel.x.abs() * (p.pos.x - plat.rect.center().x).signum();
            }
        }
    }

    /// The sock slows down, turns round and flies back the way it came.
    pub(super) fn steer_sock(p: &mut Projectile, dt: f32) {
        let turned =
            |lifetime: f32| ((SOCK_TURNS - lifetime) / (SOCK_TURNS - SOCK_BACK)).clamp(0.0, 1.0);
        let (before, after) = (turned(p.lifetime + dt), turned(p.lifetime));
        if before == after {
            return;
        }
        let mut along = p.vel.normalized_or_zero();
        if before < 0.5 && after >= 0.5 {
            along = along * -1.0;
        }
        // Never quite zero, or it would forget where it came from.
        p.vel = along * (SOCK_SPEED * (1.0 - 2.0 * after).abs().max(0.04));
    }

    pub(super) fn comes_back(sock: &Projectile) -> bool {
        sock.lifetime < SOCK_BACK
    }

    /// Whether a shot that touches a target hurts it now. The sock flies through and does so once
    /// on every pass, when it gets past the middle; everything else at the first touch.
    pub(super) fn strikes(p: &Projectile, target: Vec2, dt: f32) -> bool {
        let ahead = |pos: Vec2| {
            let to_target = target - pos;
            to_target.x * p.vel.x + to_target.y * p.vel.y > 0.0
        };
        p.kind != ProjectileKind::Sock || (ahead(p.pos - p.vel * dt) && !ahead(p.pos))
    }

    /// What a hit does to a shot: plasma is gone, the sock flies on, the dentures bounce off
    /// and run in the other direction.
    pub(super) fn spend(p: &mut Projectile) {
        match p.kind {
            ProjectileKind::Dentures => {}
            ProjectileKind::Sock => return,
            _ => {
                p.alive = false;
                return;
            }
        }
        p.lifetime -= BITE_COST;
        p.vel.x = -p.vel.x;
        p.vel.y = DENTURES_HOP * 1.2;
        p.alive = p.lifetime > 0.0;
    }

    /// Whoever catches the returning sock may throw it again.
    pub(super) fn catch_sock(&mut self) {
        let left = match self.player.gadget {
            Some((Gadget::Sock, left)) => left,
            Some(_) => return,
            None => 0,
        };
        self.player.gadget = Some((Gadget::Sock, left + 1));
    }
}
