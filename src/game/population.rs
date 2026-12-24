//! Fills quiet stretches of a level with extra enemies, more of them on higher difficulty.

use super::entities::{Enemy, EnemyKind};
use super::level::{LevelData, PlatformKind, PlatformStyle, StageTheme};
use super::math::{Rect, Vec2};
use super::save::Difficulty;

const STEP: f32 = 40.0;
const PATROL: f32 = 110.0;
const FLIGHT_HEIGHT: f32 = 135.0;
/// Ground blocks above this line are cave ceilings.
pub const CEILING_Y: f32 = 450.0;

/// Walking and flying enemies that belong to a theme.
fn cast(theme: StageTheme) -> (&'static [EnemyKind], &'static [EnemyKind]) {
    use EnemyKind::*;
    match theme {
        StageTheme::Junkyard => (&[RollingTire, GuardDog], &[PsychoCrow]),
        StageTheme::Hell => (&[Snowman, GuardDog], &[DemonImp]),
        StageTheme::Underwater => (&[GuardDog, RollingTire], &[TubeFish]),
        StageTheme::Laboratory => (&[LabMutant], &[Eyeball]),
        // Nothing on the ground: it would block the dumpling, who can't dodge.
        StageTheme::PlanetSurface => (&[], &[Eyeball, PsychoCrow]),
        StageTheme::Buttville => (&[LabMutant, RollingTire], &[HiveWasp]),
        StageTheme::CompostCellar => (&[Woodlouse], &[MoldSpore]),
    }
}

/// Smallest distance to the next enemy; `None` leaves the level as it is.
fn spacing(theme: StageTheme, difficulty: Difficulty) -> Option<f32> {
    let base = match difficulty {
        Difficulty::Easy => return None,
        Difficulty::Normal => 330.0,
        Difficulty::Hard => 230.0,
    };
    // The nervous dumpling has to be escorted there, so it stays calmer.
    let calm = if theme == StageTheme::PlanetSurface {
        1.7
    } else {
        1.0
    };
    Some(base * calm)
}

fn is_free(level: &LevelData, area: Rect) -> bool {
    let solid = level
        .platforms
        .iter()
        .any(|p| p.kind == PlatformKind::Solid && p.rect.intersects(area));
    let danger = level.hazards.iter().any(|h| h.rect.intersects(area));
    let press = level.compactors.iter().any(|c| {
        let r = c.base_rect;
        area.x < r.right() + 30.0 && area.right() > r.x - 30.0
    });
    !solid && !danger && !press
}

/// Appends extra enemies; hand-placed ones keep their order and position.
pub fn populate(level: &mut LevelData, difficulty: Difficulty) {
    let Some(gap) = spacing(level.theme, difficulty) else {
        return;
    };
    let (walkers, flyers) = cast(level.theme);
    let arena_x = level.initial_boss.arena_min_x;
    let grounds: Vec<Rect> = level
        .platforms
        .iter()
        .filter(|p| {
            // High slabs are cave ceilings; nobody would ever see an enemy up there.
            matches!(p.style, PlatformStyle::ScrapGround)
                && p.rect.w >= 180.0
                && p.rect.y > CEILING_Y
        })
        .map(|p| p.rect)
        .collect();
    let mut taken: Vec<Vec2> = level.enemies.iter().map(|e| e.home_pos).collect();
    let mut next_id = level.enemies.iter().map(|e| e.id).max().unwrap_or(0) + 1;
    let mut placed = 0;
    for ground in grounds {
        let mut x = ground.x + 60.0;
        while x < ground.right() - 60.0 {
            let here = x;
            x += STEP;
            let crowded = taken
                .iter()
                .any(|p| (p.x - here).abs() < gap && (p.y - ground.y).abs() < 400.0);
            let calm_zone = (here - level.player_spawn.x).abs() < 420.0
                || level
                    .checkpoints
                    .iter()
                    .any(|c| (c.pos.x - here).abs() < 170.0)
                || level
                    .peter_spawn
                    .is_some_and(|(_, house_x)| (house_x - here).abs() < 500.0)
                || here > arena_x - 160.0;
            if crowded || calm_zone {
                continue;
            }
            let flying = placed % 2 == 1 || walkers.is_empty();
            let pool = if flying { flyers } else { walkers };
            let kind = pool[placed / 2 % pool.len()];
            let mut enemy = Enemy::new(next_id, kind, Vec2::zero(), here, here);
            let lift = if flying { FLIGHT_HEIGHT } else { 0.0 };
            let y = ground.y - enemy.size.y - lift;
            let clear = |from: f32, to: f32| {
                let body = Rect::new(from, y - 8.0, to - from + enemy.size.x, enemy.size.y + 6.0);
                is_free(level, body)
            };
            // Shrink the patrol until it fits between walls and stays on this ground.
            let Some((min_x, max_x)) = [PATROL, PATROL * 0.7, PATROL * 0.4]
                .into_iter()
                .map(|reach| {
                    let left = (here - reach).max(ground.x + 6.0);
                    let right = (here + reach).min(ground.right() - enemy.size.x - 6.0);
                    (left, right)
                })
                .find(|&(left, right)| right - left > 60.0 && clear(left, right))
            else {
                continue;
            };
            enemy.pos = Vec2::new(here.clamp(min_x, max_x), y);
            enemy.home_pos = enemy.pos;
            enemy.patrol_min_x = min_x;
            enemy.patrol_max_x = max_x;
            taken.push(enemy.home_pos);
            level.enemies.push(enemy);
            next_id += 1;
            placed += 1;
        }
    }
}
