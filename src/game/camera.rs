//! Smooth look-ahead camera with clamping, arena locking, and trauma-based screen shake.

use super::constants::{VIRTUAL_HEIGHT, VIRTUAL_WIDTH};
use super::math::{approach, Rect, Vec2};
use super::player::Facing;

/// Where Jakob stands in the picture, from the top: room above for jumps with a head attack.
const EYE_LEVEL: f32 = 0.64;

#[derive(Debug, Clone, PartialEq)]
pub struct GameCamera {
    pub pos: Vec2,
    pub view_size: Vec2,
    pub look_ahead_x: f32,
    pub trauma: f32,
    pub shake_time: f32,
    pub locked_bounds: Option<Rect>,
    /// Calm point the picture rests on while Jakob swings around it, and how much (0 to 1).
    pub rest_point: Vec2,
    pub rest: f32,
    /// Height the picture is levelled at; an ordinary jump leaves it alone.
    pub level_y: f32,
}

impl GameCamera {
    pub fn new(initial_target: Vec2) -> Self {
        let view_size = Vec2::new(VIRTUAL_WIDTH, VIRTUAL_HEIGHT);
        Self {
            pos: Vec2::new(
                (initial_target.x - view_size.x * 0.35).max(0.0),
                (initial_target.y - view_size.y * EYE_LEVEL).max(0.0),
            ),
            view_size,
            look_ahead_x: 56.0,
            trauma: 0.0,
            shake_time: 0.0,
            locked_bounds: None,
            rest_point: initial_target,
            rest: 0.0,
            level_y: initial_target.y,
        }
    }

    pub fn add_trauma(&mut self, amount: f32) {
        self.trauma = (self.trauma + amount).clamp(0.0, 1.0);
    }

    /// The hook Jakob hangs on, if any; call it before `update`.
    pub fn rest_on(&mut self, hook: Option<Vec2>, dt: f32) {
        if let Some(hook) = hook {
            self.rest_point = hook + Vec2::new(0.0, 70.0);
        }
        let wanted = if hook.is_some() { 1.0 } else { 0.0 };
        self.rest = approach(self.rest, wanted, 2.5 * dt);
    }

    /// Point to look at so that the world does not bob up and down with every jump: in the air
    /// the height stays the same unless he falls below it or rises further than `room` allows.
    pub fn level_out(&mut self, center: Vec2, room: Option<f32>) -> Vec2 {
        self.level_y = if let Some(room) = room {
            self.level_y.clamp(center.y, center.y + room)
        } else {
            center.y
        };
        Vec2::new(center.x, self.level_y)
    }

    pub fn update(&mut self, target_center: Vec2, facing: Facing, world_bounds: Rect, dt: f32) {
        // Swinging back and forth does not turn the view around.
        if self.rest < 1.0 {
            let desired_look = facing.sign() * 58.0;
            self.look_ahead_x = approach(self.look_ahead_x, desired_look, 210.0 * dt);
        }
        // Smooth start and end, and he still pulls the picture along a little.
        let rest = self.rest * self.rest * (3.0 - 2.0 * self.rest) * 0.85;
        let target_center = target_center + (self.rest_point - target_center) * rest;

        let desired_x = target_center.x + self.look_ahead_x - self.view_size.x * 0.5;
        let desired_y = target_center.y - self.view_size.y * EYE_LEVEL;

        let blend_x = (8.5 * dt).min(1.0);
        let blend_y = (6.5 * dt).min(1.0);
        self.pos.x += (desired_x - self.pos.x) * blend_x;
        self.pos.y += (desired_y - self.pos.y) * blend_y;

        let bounds = self.locked_bounds.unwrap_or(world_bounds);
        let max_x = (bounds.right() - self.view_size.x).max(bounds.x);
        let max_y = (bounds.bottom() - self.view_size.y).max(bounds.y);
        self.pos.x = self.pos.x.clamp(bounds.x, max_x);
        self.pos.y = self.pos.y.clamp(bounds.y, max_y);

        if self.trauma > 0.0 {
            self.trauma = (self.trauma - 1.5 * dt).max(0.0);
            self.shake_time += dt * 36.0;
        }
    }

    pub fn shake_offset(&self) -> Vec2 {
        if self.trauma <= 0.0 {
            return Vec2::zero();
        }
        let shake = self.trauma * self.trauma;
        Vec2::new(
            11.0 * shake * (self.shake_time * 1.7).sin(),
            8.0 * shake * (self.shake_time * 2.3).sin(),
        )
    }

    pub fn render_origin(&self) -> Vec2 {
        self.pos + self.shake_offset()
    }
}
