//! Transient juice & visual feedback: particles, floating score/status popups, and hit-stop.

use super::math::Vec2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticleKind {
    Spark,
    Plasma,
    Dust,
    Feather,
    Smoke,
    Explosion,
    Star,
}

/// Explosion particles from this size on are drawn as one animated blast.
pub const BLAST_SIZE: f32 = 40.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Particle {
    pub pos: Vec2,
    pub vel: Vec2,
    pub size: f32,
    pub kind: ParticleKind,
    pub color_rgb: [u8; 3],
    pub lifetime: f32,
    pub max_lifetime: f32,
    pub gravity: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FloatingText {
    pub pos: Vec2,
    pub vel_y: f32,
    pub text: String,
    pub color_rgb: [u8; 3],
    pub lifetime: f32,
    pub max_lifetime: f32,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct EffectsState {
    pub particles: Vec<Particle>,
    pub floating_texts: Vec<FloatingText>,
    pub hit_stop_timer: f32,
    pub flash_alpha: f32,
    rng_state: u32,
}

impl EffectsState {
    pub fn new() -> Self {
        Self {
            particles: Vec::new(),
            floating_texts: Vec::new(),
            hit_stop_timer: 0.0,
            flash_alpha: 0.0,
            rng_state: 0x1357_2468,
        }
    }

    fn next_unit(&mut self) -> f32 {
        // Deterministic xorshift32 PRNG to keep simulation reproducible.
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = x;
        (x & 0xFFFF) as f32 / 65535.0
    }

    /// Drops that shoot up out of a surface and fall back.
    pub fn spawn_fountain(&mut self, origin: Vec2, color_rgb: [u8; 3]) {
        const LIFETIME: f32 = 0.75;
        for i in 0..26 {
            let angle = -(0.15 + 0.70 * self.next_unit()) * std::f32::consts::PI;
            let speed = 130.0 + self.next_unit() * 270.0;
            let size = 3.0 + self.next_unit() * 5.0;
            self.particles.push(Particle {
                pos: origin + Vec2::new((i % 7) as f32 * 5.0 - 15.0, 0.0),
                vel: Vec2::new(angle.cos() * speed, angle.sin() * speed),
                size,
                kind: ParticleKind::Spark,
                color_rgb,
                lifetime: LIFETIME,
                max_lifetime: LIFETIME,
                gravity: 820.0,
            });
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn spawn_burst(
        &mut self,
        origin: Vec2,
        count: usize,
        kind: ParticleKind,
        color_rgb: [u8; 3],
        speed_range: (f32, f32),
        lifetime: f32,
        gravity: f32,
    ) {
        if kind == ParticleKind::Explosion {
            // The flash in the middle; the other particles are its smoke.
            self.particles.push(Particle {
                pos: origin,
                vel: Vec2::zero(),
                size: BLAST_SIZE + count as f32 * 1.6,
                kind,
                color_rgb,
                lifetime: 0.36,
                max_lifetime: 0.36,
                gravity: 0.0,
            });
        }
        for _ in 0..count {
            let angle = self.next_unit() * std::f32::consts::TAU;
            let speed = speed_range.0 + self.next_unit() * (speed_range.1 - speed_range.0);
            let size = 2.0 + self.next_unit() * 3.5;
            self.particles.push(Particle {
                pos: origin,
                vel: Vec2::new(angle.cos() * speed, angle.sin() * speed - 35.0),
                size,
                kind,
                color_rgb,
                lifetime,
                max_lifetime: lifetime,
                gravity,
            });
        }
    }

    pub fn spawn_floating_text(
        &mut self,
        pos: Vec2,
        text: impl Into<String>,
        color_rgb: [u8; 3],
        lifetime: f32,
    ) {
        self.floating_texts.push(FloatingText {
            pos,
            vel_y: -42.0,
            text: text.into(),
            color_rgb,
            lifetime,
            max_lifetime: lifetime,
        });
    }

    pub fn trigger_hit_stop(&mut self, duration: f32) {
        self.hit_stop_timer = self.hit_stop_timer.max(duration);
    }

    pub fn trigger_flash(&mut self, alpha: f32) {
        self.flash_alpha = self.flash_alpha.max(alpha.clamp(0.0, 1.0));
    }

    pub fn update(&mut self, dt: f32) {
        if self.flash_alpha > 0.0 {
            self.flash_alpha = (self.flash_alpha - 2.8 * dt).max(0.0);
        }

        for p in &mut self.particles {
            p.vel.y += p.gravity * dt;
            p.pos += p.vel * dt;
            p.lifetime -= dt;
        }
        self.particles.retain(|p| p.lifetime > 0.0);

        for ft in &mut self.floating_texts {
            ft.pos.y += ft.vel_y * dt;
            ft.lifetime -= dt;
        }
        self.floating_texts.retain(|ft| ft.lifetime > 0.0);
    }
}
