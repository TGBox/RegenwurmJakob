//! Smooth look-ahead camera with clamping, arena locking, and trauma-based screen shake.

use super::constants::{VIRTUAL_HEIGHT, VIRTUAL_WIDTH};
use super::math::{approach, Rect, Vec2};
use super::player::Facing;

#[derive(Debug, Clone, PartialEq)]
pub struct GameCamera {
    pub pos: Vec2,
    pub view_size: Vec2,
    pub look_ahead_x: f32,
    pub trauma: f32,
    pub shake_time: f32,
    pub locked_bounds: Option<Rect>,
}

impl GameCamera {
    pub fn new(initial_target: Vec2) -> Self {
        let view_size = Vec2::new(VIRTUAL_WIDTH, VIRTUAL_HEIGHT);
        Self {
            pos: Vec2::new(
                (initial_target.x - view_size.x * 0.35).max(0.0),
                (initial_target.y - view_size.y * 0.55).max(0.0),
            ),
            view_size,
            look_ahead_x: 56.0,
            trauma: 0.0,
            shake_time: 0.0,
            locked_bounds: None,
        }
    }

    pub fn add_trauma(&mut self, amount: f32) {
        self.trauma = (self.trauma + amount).clamp(0.0, 1.0);
    }

    pub fn update(&mut self, target_center: Vec2, facing: Facing, world_bounds: Rect, dt: f32) {
        let desired_look = facing.sign() * 58.0;
        self.look_ahead_x = approach(self.look_ahead_x, desired_look, 210.0 * dt);

        let desired_x = target_center.x + self.look_ahead_x - self.view_size.x * 0.5;
        let desired_y = target_center.y - self.view_size.y * 0.56;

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
