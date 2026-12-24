//! Rolling hills on top of the flat ground blocks.
//!
//! The blocks stay plain rectangles for collisions; hills only lift the walkable line above
//! them. They keep clear of everything that relies on level ground.

use super::decor::noise;
use super::entities::EnemyKind;
use super::level::{LevelData, PlatformKind, PlatformStyle};
use super::math::{Rect, Vec2};
use super::population::CEILING_Y;

/// Free height a hill needs above the ground.
const HEADROOM: f32 = 130.0;
/// How far walkers are pulled down to follow a slope instead of hopping off it.
pub const STICK: f32 = 9.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hill {
    pub x: f32,
    pub w: f32,
    pub h: f32,
    /// Top edge of the ground block the hill stands on.
    pub ground_y: f32,
    /// Share of the width that is flat on top (0 is a dome).
    pub plateau: f32,
}

impl Hill {
    fn lift(&self, x: f32) -> f32 {
        let t = (x - self.x) / self.w;
        if !(0.0..=1.0).contains(&t) {
            return 0.0;
        }
        let slope = (1.0 - self.plateau) * 0.5;
        let u = (t.min(1.0 - t) / slope).min(1.0);
        self.h * u * u * (3.0 - 2.0 * u)
    }
}

/// Height of the hills above a ground line at the given place.
pub fn lift_at(hills: &[Hill], x: f32, ground_y: f32) -> f32 {
    hills
        .iter()
        .filter(|hill| (hill.ground_y - ground_y).abs() < 3.0)
        .map(|hill| hill.lift(x))
        .fold(0.0, f32::max)
}

/// Slope angle under feet that stand on a hill, 0 anywhere else. Negative means uphill to the
/// right, which is the direction a figure has to be turned on screen.
pub fn tilt_at(hills: &[Hill], feet: Vec2) -> f32 {
    const REACH: f32 = 8.0;
    hills
        .iter()
        .find(|hill| {
            let lift = hill.lift(feet.x);
            lift > 0.0 && (hill.ground_y - lift - feet.y).abs() < 6.0
        })
        .map_or(0.0, |hill| {
            let rise = hill.lift(feet.x + REACH) - hill.lift(feet.x - REACH);
            -(rise / (2.0 * REACH)).atan()
        })
}

pub fn walks_on_hills(kind: EnemyKind) -> bool {
    matches!(
        kind,
        EnemyKind::GuardDog | EnemyKind::Snowman | EnemyKind::LabMutant | EnemyKind::Woodlouse
    )
}

fn needs_level_ground(level: &LevelData, area: Rect, own: Rect) -> bool {
    let near = |x: f32, reach: f32| x > area.x - reach && x < area.right() + reach;
    let cat = level.cow_catapult.seesaw_pos.x + 45.0;
    level.platforms.iter().any(|p| {
        let r = p.rect;
        // One-way ledges may hang above, as long as Jakob fits underneath.
        let margin = if p.kind == PlatformKind::Solid {
            14.0
        } else {
            0.0
        };
        r != own
            && r.x < area.right() + margin
            && r.right() > area.x - margin
            && r.y < area.bottom()
            && r.bottom() > area.y
    }) || level.hazards.iter().any(|h| h.rect.intersects(area))
        || level.tire_stacks.iter().any(|t| t.rect.intersects(area))
        || level.trumpets.iter().any(|t| near(t.pos.x, 45.0))
        || level
            .pipes
            .iter()
            .any(|p| p.path.iter().any(|at| near(at.x, 40.0)))
        || level.checkpoints.iter().any(|c| near(c.pos.x + 16.0, 45.0))
        || level
            .compactors
            .iter()
            .any(|c| near(c.base_rect.center().x, 90.0))
        || level
            .moving_platforms
            .iter()
            .any(|m| m.sweep().intersects(area))
        || level.air_stations.iter().any(|a| a.rect.intersects(area))
        || level
            .submarine_docks
            .iter()
            .any(|d| near(d.rect.center().x, 60.0))
        || level
            .hamster_mounts
            .iter()
            .any(|d| near(d.rect.center().x, 60.0))
        || level
            .peter_spawn
            .is_some_and(|(start, house_x)| near(house_x, 160.0) || near(start.x, 60.0))
        || near(level.player_spawn.x, 60.0)
        || near(cat, 170.0)
        || area.right() > level.boss_trigger_x.min(level.boss_arena_bounds.x) - 40.0
}

/// Finds room for hills and lifts pickups that lie in their way.
pub fn raise_hills(level: &mut LevelData) -> Vec<Hill> {
    let mut hills: Vec<Hill> = Vec::new();
    for (index, plat) in level.platforms.iter().enumerate() {
        let r = plat.rect;
        if !matches!(plat.style, PlatformStyle::ScrapGround) || r.w < 200.0 || r.y < CEILING_Y {
            continue;
        }
        let mut x = r.x + 24.0;
        let mut n = index as i32 * 53;
        while x < r.right() - 150.0 {
            n += 1;
            let wish = 190.0 + noise(n * 5) * 230.0;
            let fitting = [wish, wish * 0.75, 150.0].into_iter().find(|&w| {
                let area = Rect::new(x, r.y - HEADROOM, w, HEADROOM - 1.0);
                x + w < r.right() - 16.0 && !needs_level_ground(level, area, r)
            });
            let Some(w) = fitting else {
                x += 24.0;
                continue;
            };
            hills.push(Hill {
                x,
                w,
                // Wide hills may be higher; no slope gets steeper than about 25 degrees.
                h: (w * (0.09 + noise(n * 11) * 0.06)).min(38.0),
                ground_y: r.y,
                plateau: noise(n * 17) * 0.45,
            });
            x += w + noise(n * 3) * 60.0;
        }
    }
    for pickup in &mut level.pickups {
        let below = hills
            .iter()
            .map(|h| h.ground_y)
            .find(|&y| pickup.pos.y < y && pickup.pos.y > y - HEADROOM);
        if let Some(ground_y) = below {
            pickup.pos.y -= lift_at(&hills, pickup.pos.x, ground_y);
        }
    }
    hills
}
