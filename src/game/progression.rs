//! Forgiveness & progression rules: safe-ground tracking, pit rescue and score-based extra lives.

use super::constants::{EXTRA_LIFE_SCORE_STEP, PIT_RESCUE_INVULN, UI_EXTRA_LIFE, UI_PIT_RESCUE};
use super::*;

/// Horizontal margin that must be free of hazards around a remembered safe spot.
const SAFE_GROUND_HAZARD_MARGIN: f32 = 28.0;

impl GameState {
    /// Remembers where the player last stood on stable ground, away from hazards and
    /// moving platforms, so a pit fall can put them back somewhere sensible.
    pub(super) fn track_safe_ground(&mut self) {
        let p = &self.player;
        if !p.on_ground || p.in_submarine || p.on_hamster || p.health <= 0 {
            return;
        }
        let feet = p.hitbox();
        let probe = Rect::new(
            feet.x - SAFE_GROUND_HAZARD_MARGIN,
            feet.y,
            feet.w + 2.0 * SAFE_GROUND_HAZARD_MARGIN,
            feet.h + 8.0,
        );
        if self.level.hazards.iter().any(|h| h.rect.intersects(probe)) {
            return;
        }
        if self
            .level
            .moving_platforms
            .iter()
            .any(|mp| mp.rect().intersects(probe))
        {
            return;
        }
        self.last_safe_ground = Some(p.pos);
    }

    /// Handles falling out of the bottom of the world.
    pub(super) fn handle_pit_fall(&mut self) {
        let Some(damage) = self.save_data.settings.difficulty.pit_fall_damage() else {
            self.player.health = 0;
            return;
        };
        if self.player.health <= damage {
            self.player.health = 0;
            return;
        }
        let target = self.last_safe_ground.unwrap_or(self.current_checkpoint);
        let health_after = self.player.health - damage;
        let lives = self.player.lives;
        let plasma = self.player.plasma_ammo;
        let mega = self.player.mega_ammo;
        self.player.respawn_at(target);
        self.player.health = health_after;
        self.player.lives = lives;
        self.player.plasma_ammo = plasma;
        self.player.mega_ammo = mega;
        self.player.invuln_timer = PIT_RESCUE_INVULN;
        self.camera.add_trauma(0.35);
        self.effects.trigger_flash(0.18);
        self.effects
            .spawn_floating_text(self.player.pos, UI_PIT_RESCUE, [255, 170, 90], 1.3);
        self.events.push(GameEvent::PlayerHurt);
    }

    /// Grants a bonus life each time the stage score passes another threshold.
    pub(super) fn award_score_extra_lives(&mut self) {
        while self.score >= self.next_extra_life_score {
            self.next_extra_life_score = self
                .next_extra_life_score
                .saturating_add(EXTRA_LIFE_SCORE_STEP);
            self.player.lives += 1;
            self.effects
                .spawn_floating_text(self.player.pos, UI_EXTRA_LIFE, [120, 255, 140], 1.4);
            self.events.push(GameEvent::PickupCollected);
        }
    }
}

impl GameState {
    /// Ending of the compost-cellar bonus stage: the defeated tuber king turns the compost
    /// into a flower bed, then the stage is cleared (always a standalone level clear).
    pub(super) fn finish_compost_cellar(&mut self) {
        let center = Vec2::new(self.boss.center().x, self.boss.floor_y - 10.0);
        self.score += 5000;
        self.camera.add_trauma(0.5);
        self.effects.trigger_flash(0.3);
        for color in [[255, 120, 170], [255, 225, 90], [150, 220, 255]] {
            self.effects.spawn_burst(
                center,
                12,
                ParticleKind::Star,
                color,
                (90.0, 260.0),
                0.9,
                220.0,
            );
        }
        self.effects
            .spawn_floating_text(center, "DER KOMPOST BLÜHT AUF!", [150, 255, 150], 2.0);
        self.events.push(GameEvent::BossDefeated);
        self.record_run(true);
        self.screen = GameScreen::LevelClear;
        self.menu_cursor = 0;
    }
}
