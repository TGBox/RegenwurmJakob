//! Living decoration: stands around, minds its own business and complains loudly when hit.

use super::level::{LevelData, PlatformKind, PlatformStyle, StageTheme};
use super::math::{Rect, Vec2};
use super::terrain::{lift_at, Hill};
use super::{GameEvent, GameState, ParticleKind};

/// Seconds a piece keeps bouncing after a hit; it can't be hit again meanwhile.
pub const DECOR_BOUNCE_TIME: f32 = 0.9;

#[derive(Debug, Clone, PartialEq)]
pub struct Decor {
    /// Point on the ground below the middle of the piece.
    pub base: Vec2,
    pub kind: u32,
    pub flip: bool,
    /// Shifts the idle animation, so that neighbours do not move in step.
    pub phase: f32,
    pub bounce_timer: f32,
    /// Direction of the last hit (-1 or 1), decides the lean.
    pub hit_dir: f32,
}

impl Decor {
    pub fn hitbox(&self) -> Rect {
        Rect::new(self.base.x - 26.0, self.base.y - 72.0, 52.0, 70.0)
    }
}

/// What the pieces of a theme shout, in the order of the frames in the decoration sheet.
fn shouts(theme: StageTheme) -> &'static [&'static str] {
    match theme {
        StageTheme::Junkyard => &[
            "MEIN AUGE!",
            "BLUBB?!",
            "HÄNDE WEG!",
            "WERBEPAUSE!",
            "PIKS SELBER!",
            "NICHT UMRÜHREN!",
            "FALSCHE RICHTUNG!",
            "PLING PLONG!",
        ],
        StageTheme::Hell => &[
            "ALLES NEU SORTIEREN!",
            "SCHUBLADE ZU!",
            "ICH ARBEITE HIER!",
            "ABGELEHNT!",
            "NUMMER ZIEHEN!",
        ],
        StageTheme::Underwater => &[
            "TROPF!",
            "NICHT KITZELN!",
            "WIR SEHEN ALLES!",
            "ICH SCHÄUME!",
            "STÖPSEL DRIN LASSEN!",
        ],
        StageTheme::Laboratory => &[
            "EXPLOSIV!",
            "DENKPAUSE!",
            "BZZZT!",
            "LÖFFEL ABGEBEN?",
            "HATSCHI!",
        ],
        StageTheme::PlanetSurface => &[
            "KNACKS!",
            "FÜNF MINUTEN NOCH!",
            "WASSER MARSCH!",
            "NICHT PFLÜCKEN!",
            "KLAPPER!",
        ],
        StageTheme::Buttville => &[
            "WAS? LAUTER!",
            "RÖÖÖHR!",
            "SAUBER BLEIBEN!",
            "LA LA LA!",
            "HEISS!",
        ],
        StageTheme::CompostCellar => &[
            "GIFTIG!",
            "FAULE AUSREDE!",
            "ICH RUTSCH AUS!",
            "WURZELBEHANDLUNG!",
            "PILZKOPF!",
        ],
    }
}

pub fn noise(seed: i32) -> f32 {
    let mut h = (seed as u32).wrapping_mul(374_761_393) ^ 0x5bd1_e995;
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) & 0xFFFF) as f32 / 65535.0
}

/// Spreads decoration over wide open ground, never in front of something important.
pub fn place_decor(level: &LevelData, hills: &[Hill]) -> Vec<Decor> {
    let kinds = shouts(level.theme).len() as f32;
    let mut decor = Vec::new();
    for (index, plat) in level.platforms.iter().enumerate() {
        let r = plat.rect;
        let ground = matches!(
            plat.style,
            PlatformStyle::ScrapGround | PlatformStyle::BossFloor
        );
        let has_hazard = level
            .hazards
            .iter()
            .any(|h| h.rect.x < r.right() && h.rect.right() > r.x && h.rect.bottom() >= r.y - 8.0);
        if !ground || r.w < 180.0 || has_hazard {
            continue;
        }
        let mut x = r.x + 60.0;
        let mut n = index as i32 * 31;
        while x < r.right() - 50.0 {
            n += 1;
            let spot = Rect::new(x - 44.0, r.y - 90.0, 88.0, 86.0);
            let blocked = level
                .platforms
                .iter()
                .any(|p| p.kind == PlatformKind::Solid && p.rect.intersects(spot))
                || level.tire_stacks.iter().any(|t| t.rect.intersects(spot))
                || level
                    .moving_platforms
                    .iter()
                    .any(|m| m.sweep().intersects(spot))
                || level
                    .pipes
                    .iter()
                    .any(|p| p.path.iter().any(|at| (at.x - x).abs() < 80.0))
                || level.trumpets.iter().any(|t| t.column().intersects(spot))
                || level
                    .checkpoints
                    .iter()
                    .any(|c| (c.pos.x + 16.0 - x).abs() < 70.0)
                || (level.cow_catapult.seesaw_pos.x + 45.0 - x).abs() < 130.0;
            if !blocked {
                decor.push(Decor {
                    base: Vec2::new(x, r.y - lift_at(hills, x, r.y)),
                    kind: (noise(n * 7) * kinds).min(kinds - 1.0) as u32,
                    flip: noise(n * 3) > 0.5,
                    phase: noise(n) * 3.0,
                    bounce_timer: 0.0,
                    hit_dir: 1.0,
                });
            }
            x += 190.0 + noise(n * 13) * 200.0;
        }
    }
    decor
}

impl GameState {
    /// Head attacks and shots make decoration bounce and shout. Shots fly on, so that decoration
    /// never protects an enemy.
    pub(super) fn update_decor(&mut self, dt: f32) {
        let whip = self.player.whip_hitbox();
        for piece in &mut self.decor {
            if piece.bounce_timer > 0.0 {
                piece.bounce_timer -= dt;
                continue;
            }
            let hitbox = piece.hitbox();
            let shot = self
                .projectiles
                .iter()
                .find(|p| p.from_player && p.bounds().intersects(hitbox));
            let dir = if let Some(shot) = shot {
                shot.vel.x
            } else if whip.is_some_and(|area| area.intersects(hitbox)) {
                piece.base.x - self.player.center().x
            } else {
                continue;
            };
            piece.bounce_timer = DECOR_BOUNCE_TIME;
            piece.hit_dir = if dir < 0.0 { -1.0 } else { 1.0 };
            let top = Vec2::new(piece.base.x, piece.base.y - 88.0);
            let texts = shouts(self.level.theme);
            if let Some(text) = texts.get(piece.kind as usize) {
                self.effects
                    .spawn_floating_text(top, *text, [255, 235, 120], 1.1);
            }
            self.effects.spawn_burst(
                hitbox.center(),
                9,
                ParticleKind::Star,
                [255, 210, 90],
                (60.0, 190.0),
                0.4,
                320.0,
            );
            self.events.push(GameEvent::DecorHit);
        }
    }
}
