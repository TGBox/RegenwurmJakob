//! Extras of the compost cellar: the tuber king's mound and the projectiles of that stage.

use super::*;
use crate::assets::sheets::{Pose, Sheet};
use crate::game::boss::ChuckBoss;

const MIDDLE: Vec2 = Vec2::new(24.0, 24.0);

/// Dirt mound shown above the tuber king while it is burrowing or erupting.
/// Drawn after the platforms so it sits on top of the floor.
pub(super) fn draw_tuber_mound(boss: &ChuckBoss, assets: &AssetManager, time: f32) {
    if boss.burrow_depth <= 0.05 {
        return;
    }
    let center = boss.bounds().center().x;
    let size = 0.55 + boss.burrow_depth * 0.35;
    for i in 0..9 {
        let side = i as f32 - 4.0;
        let hop = (time * 19.0 + i as f32 * 2.1).sin().max(0.0) * 7.0;
        let at = vec2(
            center + side * 11.0,
            boss.floor_y + 1.0 - hop - (4.0 - side.abs()) * 2.5,
        );
        let pose = Pose {
            scale: (size, size),
            rotation: i as f32 + hop * 0.05,
            ..Default::default()
        };
        assets
            .sheets
            .draw(Sheet::Effects, 34 + i % 2, at, MIDDLE, pose);
    }
}

/// Spore puff that grins until it fades away.
pub(super) fn draw_spore(assets: &AssetManager, proj: &Projectile, time: f32) {
    let size = (proj.radius + 5.0) / 15.0;
    let pose = Pose {
        scale: (size, size),
        tint: Color::new(1.0, 1.0, 1.0, (proj.lifetime * 1.6).clamp(0.0, 1.0)),
        ..Default::default()
    };
    let frame = 29 + (time * 8.0) as u32 % 4;
    let at = vec2(proj.pos.x, proj.pos.y);
    assets.sheets.draw(Sheet::Effects, frame, at, MIDDLE, pose);
}

/// Sprout projectile: tumbling potato with green shoots.
pub(super) fn draw_sprout(assets: &AssetManager, proj: &Projectile, time: f32) {
    let size = (proj.radius + 2.0) / 12.0;
    let pose = Pose {
        scale: (size, size),
        rotation: time * 9.0 * proj.vel.x.signum(),
        ..Default::default()
    };
    let at = vec2(proj.pos.x, proj.pos.y);
    assets.sheets.draw(Sheet::Effects, 33, at, MIDDLE, pose);
}
