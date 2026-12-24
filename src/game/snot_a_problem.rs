//! Snot a Problem — Level 4 vertical bungee-slime duel against Major Mucus.

use super::math::approach;
use super::{GameEvent, InputState};

/// Whoever loses the cord falls into the monster, is chewed and followed by a burp.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Meal {
    pub is_jakob: bool,
    pub age: f32,
}

impl Meal {
    pub const FALL_SECS: f32 = 0.6;
    pub const BURP_AT: f32 = 1.6;
    const TOTAL_SECS: f32 = 2.3;
}

#[derive(Debug, Clone, PartialEq)]
pub struct SnotAProblemState {
    pub round: u8,
    pub max_rounds: u8,
    pub round_intro_timer: f32,
    pub left_wall_x: f32,
    pub right_wall_x: f32,
    pub anchor_y: f32,
    pub rest_len: f32,
    pub jim_x: f32,
    pub jim_y: f32,
    pub jim_vx: f32,
    pub jim_vy: f32,
    pub jim_cord_hp: i32,
    pub jim_whip_timer: f32,
    pub jim_whip_cooldown: f32,
    /// How fast Sepp chases and how much hits wear down Jakob's cord, by difficulty.
    pub pace: f32,
    pub jim_invuln_timer: f32,
    pub mucus_x: f32,
    pub mucus_y: f32,
    pub mucus_vx: f32,
    pub mucus_vy: f32,
    pub mucus_cord_hp: i32,
    pub mucus_invuln_timer: f32,
    pub mucus_ai_timer: f32,
    pub monster_y: f32,
    pub monster_bite_timer: f32,
    pub score_gained: u32,
    pub finished: bool,
    pub player_won: bool,
    pub player_cord_snapped: bool,
    pub meal: Option<Meal>,
}

impl SnotAProblemState {
    pub fn new() -> Self {
        let mut state = Self {
            round: 1,
            max_rounds: 3,
            round_intro_timer: 0.7,
            left_wall_x: 64.0,
            right_wall_x: 576.0,
            anchor_y: 24.0,
            rest_len: 168.0,
            jim_x: 220.0,
            jim_y: 190.0,
            jim_vx: 0.0,
            jim_vy: 0.0,
            jim_cord_hp: 100,
            jim_whip_timer: 0.0,
            jim_whip_cooldown: 0.0,
            pace: 1.0,
            jim_invuln_timer: 0.0,
            mucus_x: 420.0,
            mucus_y: 190.0,
            mucus_vx: 0.0,
            mucus_vy: 0.0,
            mucus_cord_hp: 100,
            mucus_invuln_timer: 0.0,
            mucus_ai_timer: 0.0,
            monster_y: 334.0,
            monster_bite_timer: 0.0,
            score_gained: 0,
            finished: false,
            player_won: false,
            player_cord_snapped: false,
            meal: None,
        };
        state.reset_round(1);
        state
    }

    pub fn reset_round(&mut self, round: u8) {
        self.round = round;
        self.round_intro_timer = 0.65;
        self.jim_x = 220.0;
        self.jim_y = self.anchor_y + self.rest_len - 20.0;
        self.jim_vx = 0.0;
        self.jim_vy = 0.0;
        self.jim_cord_hp = 100;
        self.jim_whip_timer = 0.0;
        self.jim_whip_cooldown = 0.0;
        self.jim_invuln_timer = 0.5;
        self.mucus_x = 420.0;
        self.mucus_y = self.anchor_y + self.rest_len - 20.0;
        self.mucus_vx = -40.0;
        self.mucus_vy = 0.0;
        self.mucus_cord_hp = 100;
        self.mucus_invuln_timer = 0.5;
        self.mucus_ai_timer = 0.0;
        self.monster_bite_timer = 0.0;
        self.player_cord_snapped = false;
        self.meal = None;
    }

    /// Advances the bungee-slime duel by `dt` seconds and emits triggered `GameEvent`s.
    pub fn step(&mut self, dt: f32, input: &InputState, events: &mut Vec<GameEvent>) {
        if self.finished || self.player_cord_snapped {
            return;
        }
        if self.meal.is_some() {
            self.serve_meal(dt, input, events);
            return;
        }

        self.round_intro_timer = (self.round_intro_timer - dt).max(0.0);
        self.jim_whip_timer = (self.jim_whip_timer - dt).max(0.0);
        self.jim_whip_cooldown = (self.jim_whip_cooldown - dt).max(0.0);
        self.jim_invuln_timer = (self.jim_invuln_timer - dt).max(0.0);
        self.mucus_invuln_timer = (self.mucus_invuln_timer - dt).max(0.0);
        self.monster_bite_timer = (self.monster_bite_timer - dt).max(0.0);

        // Sepp gets tougher with every round: his cord lasts longer and he shoves harder.
        let later = f32::from(self.round) - 1.0;
        let wear = 22 - 3 * i32::from(self.round);

        // 1. Player horizontal steering, bounce kick, and whip slam.
        let move_x = (input.right as i8 - input.left as i8) as f32;
        self.jim_vx = approach(self.jim_vx, move_x * 265.0, 920.0 * dt);
        if input.jump_pressed {
            self.jim_vy -= 210.0;
            events.push(GameEvent::Jump);
        }
        if (input.whip_pressed || input.shoot_pressed) && self.jim_whip_cooldown <= 0.0 {
            self.jim_whip_timer = 0.22;
            self.jim_whip_cooldown = 0.35;
            events.push(GameEvent::WhipCrack);

            let dx = self.mucus_x - self.jim_x;
            let dy = (self.mucus_y - self.jim_y).abs();
            if dx.abs() <= 96.0 && dy <= 52.0 {
                let push_dir = if dx >= 0.0 { 1.0 } else { -1.0 };
                self.mucus_vx += push_dir * (310.0 - 35.0 * later);
                self.mucus_vy -= 120.0;
                self.score_gained += 100;
                events.push(GameEvent::EnemyHit);
            }
        }

        // 2. Major Mucus AI steering (gets faster each round).
        self.mucus_ai_timer += dt;
        let ai_speed = (135.0 + later * 35.0) * self.pace;
        let to_jim = (self.jim_x - self.mucus_x).signum();
        let target_vx = if self.mucus_ai_timer.sin() > -0.4 {
            to_jim * ai_speed
        } else {
            -to_jim * ai_speed * 0.6
        };
        self.mucus_vx = approach(self.mucus_vx, target_vx, 420.0 * dt);
        if (self.mucus_ai_timer * 2.3).sin() > 0.96 {
            self.mucus_vy -= 45.0;
        }

        // 3. Elastic vertical bungee spring physics for both fighters.
        const GRAVITY: f32 = 540.0;
        const SPRING_K: f32 = 7.2;
        const DAMPING: f32 = 0.45;

        for (x, y, vx, vy) in [
            (
                &mut self.jim_x,
                &mut self.jim_y,
                &mut self.jim_vx,
                &mut self.jim_vy,
            ),
            (
                &mut self.mucus_x,
                &mut self.mucus_y,
                &mut self.mucus_vx,
                &mut self.mucus_vy,
            ),
        ] {
            let stretch = (*y - (self.anchor_y + self.rest_len)).max(-60.0);
            let ay = GRAVITY - SPRING_K * stretch - DAMPING * (*vy);
            *vy = (*vy + ay * dt).clamp(-460.0, 460.0);
            *x += *vx * dt;
            *y += *vy * dt;
            let highest = self.anchor_y + 24.0;
            if *y < highest {
                // Bumps his head and drops again at once.
                *y = highest;
                *vy = vy.abs() * 0.35;
            }
            *y = y.min(self.monster_y + 8.0);
        }

        // 4. Body-to-body elastic slam between Jim and Major Mucus.
        let dx = self.mucus_x - self.jim_x;
        let dy = self.mucus_y - self.jim_y;
        let dist = (dx * dx + dy * dy).sqrt();
        if dist < 44.0 && dist > 1e-4 {
            let nx = dx / dist;
            let ny = dy / dist;
            let overlap = 44.0 - dist;
            self.jim_x -= nx * overlap * 0.5;
            self.jim_y -= ny * overlap * 0.5;
            self.mucus_x += nx * overlap * 0.5;
            self.mucus_y += ny * overlap * 0.5;

            let rel_vx = self.jim_vx - self.mucus_vx;
            let impulse = (rel_vx * nx).max(115.0);
            self.mucus_vx += nx * impulse * (1.15 - 0.15 * later);
            self.jim_vx -= nx * impulse * (0.7 + 0.35 * later);
            events.push(GameEvent::BungeeSnap);
        }

        // 5. Wall spike collisions!
        if self.mucus_x <= self.left_wall_x + 18.0 {
            self.mucus_x = self.left_wall_x + 20.0;
            self.mucus_vx = 240.0;
            if self.mucus_invuln_timer <= 0.0 {
                self.mucus_cord_hp = (self.mucus_cord_hp - wear).max(0);
                self.mucus_invuln_timer = 0.45;
                self.score_gained += 250;
                events.push(GameEvent::BungeeSnap);
                events.push(GameEvent::EnemyHit);
            }
        } else if self.mucus_x >= self.right_wall_x - 18.0 {
            self.mucus_x = self.right_wall_x - 20.0;
            self.mucus_vx = -240.0;
            if self.mucus_invuln_timer <= 0.0 {
                self.mucus_cord_hp = (self.mucus_cord_hp - wear).max(0);
                self.mucus_invuln_timer = 0.45;
                self.score_gained += 250;
                events.push(GameEvent::BungeeSnap);
                events.push(GameEvent::EnemyHit);
            }
        }

        if self.jim_x <= self.left_wall_x + 18.0 {
            self.jim_x = self.left_wall_x + 20.0;
            self.jim_vx = 220.0;
            if self.jim_invuln_timer <= 0.0 {
                self.jim_cord_hp = (self.jim_cord_hp - (17.0 * self.pace) as i32).max(0);
                self.jim_invuln_timer = 0.6;
                events.push(GameEvent::PlayerHurt);
            }
        } else if self.jim_x >= self.right_wall_x - 18.0 {
            self.jim_x = self.right_wall_x - 20.0;
            self.jim_vx = -220.0;
            if self.jim_invuln_timer <= 0.0 {
                self.jim_cord_hp = (self.jim_cord_hp - (17.0 * self.pace) as i32).max(0);
                self.jim_invuln_timer = 0.6;
                events.push(GameEvent::PlayerHurt);
            }
        }

        // 6. Bottom Giant Slime Monster chomp!
        if self.jim_y >= self.monster_y - 34.0 {
            self.jim_vy = -340.0;
            self.monster_bite_timer = 0.35;
            if self.jim_invuln_timer <= 0.0 {
                self.jim_cord_hp = (self.jim_cord_hp - (13.0 * self.pace) as i32).max(0);
                self.jim_invuln_timer = 0.65;
                events.push(GameEvent::PlayerHurt);
            }
        }
        if self.mucus_y >= self.monster_y - 34.0 {
            self.mucus_vy = -340.0;
            self.monster_bite_timer = 0.35;
            if self.mucus_invuln_timer <= 0.0 {
                self.mucus_cord_hp = (self.mucus_cord_hp - wear * 3 / 4).max(0);
                self.mucus_invuln_timer = 0.5;
                self.score_gained += 200;
                events.push(GameEvent::EnemyHit);
            }
        }

        // 7. Whoever has no cord left goes to the monster.
        let is_jakob = self.jim_cord_hp <= 0 && self.mucus_cord_hp > 0;
        if is_jakob || self.mucus_cord_hp <= 0 {
            self.meal = Some(Meal { is_jakob, age: 0.0 });
            events.push(GameEvent::BungeeSnap);
            events.push(if is_jakob {
                GameEvent::PlayerDied
            } else {
                GameEvent::EnemyDefeated
            });
        }
    }

    /// The monster eats; afterwards the round is over.
    fn serve_meal(&mut self, dt: f32, input: &InputState, events: &mut Vec<GameEvent>) {
        let Some(meal) = &mut self.meal else {
            return;
        };
        let before = meal.age;
        meal.age += dt;
        let passed = |at: f32| before < at && meal.age >= at;
        if passed(Meal::FALL_SECS) {
            events.push(GameEvent::CompactorSlam);
        }
        if passed(Meal::BURP_AT) {
            events.push(GameEvent::BossRoar);
        }
        let skipped = before > Meal::FALL_SECS && (input.jump_pressed || input.shoot_pressed);
        if meal.age < Meal::TOTAL_SECS && !skipped {
            return;
        }
        if meal.is_jakob {
            self.player_cord_snapped = true;
        } else if self.round < self.max_rounds {
            self.score_gained += 1000;
            self.reset_round(self.round + 1);
        } else {
            self.score_gained += 2500;
            self.finished = true;
            self.player_won = true;
            events.push(GameEvent::RaceFinished);
        }
    }
}

impl Default for SnotAProblemState {
    fn default() -> Self {
        Self::new()
    }
}
