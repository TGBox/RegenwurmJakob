//! Pure-Rust 16-bit PCM WAV synthesizer for retro Earthworm Jim SFX and chiptune BGM fallbacks.

use std::f32::consts::TAU;

use super::music::{render_tune, Tune};

const SAMPLE_RATE: u32 = 22_050;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoundKey {
    Plasma,
    MegaPlasma,
    Whip,
    WhipLatch,
    Jump,
    TireBounce,
    EnemyHit,
    EnemyDefeat,
    PlayerHurt,
    FallApart,
    Chatter,
    Sneeze,
    Pickup,
    Checkpoint,
    CowMoo,
    CompactorSlam,
    BossRoar,
    BossDefeat,
    GroovyFanfare,
    RocketBoost,
    Fireball,
    AcidSpit,
    SporePuff,
    Splash,
    TrumpetBlast,
    Gust,
    Flush,
    SubBump,
    BungeeSnap,
    PeterWhipped,
    PeterMonster,
    DecorSqueak,
    TailThrow,
    TailJoin,
    TailSpring,
    BeetleBite,
    GateMove,
    Dig,
    MoleRumble,
    RoomCleared,
    MenuMove,
    MenuSelect,
    BgmNewJunkCity,
    BgmAndyAsteroids,
    BgmWhatTheHeck,
    BgmDownTheTubes,
    BgmSnotAProblem,
    BgmLevelFive,
    BgmForPetesSake,
    BgmButtville,
    BgmCompostCellar,
    BgmGarden,
    BgmBoss,
}

impl SoundKey {
    pub const ALL: [SoundKey; 53] = [
        SoundKey::Plasma,
        SoundKey::MegaPlasma,
        SoundKey::Whip,
        SoundKey::WhipLatch,
        SoundKey::Jump,
        SoundKey::TireBounce,
        SoundKey::EnemyHit,
        SoundKey::EnemyDefeat,
        SoundKey::PlayerHurt,
        SoundKey::FallApart,
        SoundKey::Chatter,
        SoundKey::Sneeze,
        SoundKey::Pickup,
        SoundKey::Checkpoint,
        SoundKey::CowMoo,
        SoundKey::CompactorSlam,
        SoundKey::BossRoar,
        SoundKey::BossDefeat,
        SoundKey::GroovyFanfare,
        SoundKey::RocketBoost,
        SoundKey::Fireball,
        SoundKey::AcidSpit,
        SoundKey::SporePuff,
        SoundKey::Splash,
        SoundKey::TrumpetBlast,
        SoundKey::Gust,
        SoundKey::Flush,
        SoundKey::SubBump,
        SoundKey::BungeeSnap,
        SoundKey::PeterWhipped,
        SoundKey::PeterMonster,
        SoundKey::DecorSqueak,
        SoundKey::TailThrow,
        SoundKey::TailJoin,
        SoundKey::TailSpring,
        SoundKey::BeetleBite,
        SoundKey::GateMove,
        SoundKey::Dig,
        SoundKey::MoleRumble,
        SoundKey::RoomCleared,
        SoundKey::MenuMove,
        SoundKey::MenuSelect,
        SoundKey::BgmNewJunkCity,
        SoundKey::BgmAndyAsteroids,
        SoundKey::BgmWhatTheHeck,
        SoundKey::BgmDownTheTubes,
        SoundKey::BgmSnotAProblem,
        SoundKey::BgmLevelFive,
        SoundKey::BgmForPetesSake,
        SoundKey::BgmButtville,
        SoundKey::BgmCompostCellar,
        SoundKey::BgmGarden,
        SoundKey::BgmBoss,
    ];

    pub fn stem(self) -> &'static str {
        match self {
            SoundKey::Plasma => "sfx_plasma",
            SoundKey::MegaPlasma => "sfx_mega_plasma",
            SoundKey::Whip => "sfx_whip",
            SoundKey::WhipLatch => "sfx_whip_latch",
            SoundKey::Jump => "sfx_jump",
            SoundKey::TireBounce => "sfx_tire_bounce",
            SoundKey::EnemyHit => "sfx_enemy_hit",
            SoundKey::EnemyDefeat => "sfx_enemy_defeat",
            SoundKey::PlayerHurt => "sfx_player_hurt",
            SoundKey::FallApart => "sfx_fall_apart",
            SoundKey::Chatter => "sfx_chatter",
            SoundKey::Sneeze => "sfx_sneeze",
            SoundKey::Pickup => "sfx_pickup",
            SoundKey::Checkpoint => "sfx_checkpoint",
            SoundKey::CowMoo => "sfx_cow_moo",
            SoundKey::CompactorSlam => "sfx_compactor_slam",
            SoundKey::BossRoar => "sfx_boss_roar",
            SoundKey::BossDefeat => "sfx_boss_defeat",
            SoundKey::GroovyFanfare => "sfx_groovy",
            SoundKey::RocketBoost => "sfx_rocket_boost",
            SoundKey::Fireball => "sfx_fireball",
            SoundKey::AcidSpit => "sfx_acid_spit",
            SoundKey::SporePuff => "sfx_spore_puff",
            SoundKey::Splash => "sfx_splash",
            SoundKey::TrumpetBlast => "sfx_trumpet_blast",
            SoundKey::Gust => "sfx_gust",
            SoundKey::Flush => "sfx_flush",
            SoundKey::SubBump => "sfx_sub_bump",
            SoundKey::BungeeSnap => "sfx_bungee_snap",
            SoundKey::PeterWhipped => "sfx_peter_whipped",
            SoundKey::PeterMonster => "sfx_peter_monster",
            SoundKey::DecorSqueak => "sfx_decor_squeak",
            SoundKey::TailThrow => "sfx_tail_throw",
            SoundKey::TailJoin => "sfx_tail_join",
            SoundKey::TailSpring => "sfx_tail_spring",
            SoundKey::BeetleBite => "sfx_beetle_bite",
            SoundKey::Dig => "sfx_dig",
            SoundKey::MoleRumble => "sfx_mole_rumble",
            SoundKey::RoomCleared => "sfx_room_cleared",
            SoundKey::GateMove => "sfx_gate_move",
            SoundKey::MenuMove => "sfx_menu_move",
            SoundKey::MenuSelect => "sfx_menu_select",
            SoundKey::BgmNewJunkCity => "bgm_new_junk_city",
            SoundKey::BgmAndyAsteroids => "bgm_andy_asteroids",
            SoundKey::BgmWhatTheHeck => "bgm_what_the_heck",
            SoundKey::BgmDownTheTubes => "bgm_down_the_tubes",
            SoundKey::BgmSnotAProblem => "bgm_snot_a_problem",
            SoundKey::BgmLevelFive => "bgm_level_five",
            SoundKey::BgmForPetesSake => "bgm_for_petes_sake",
            SoundKey::BgmButtville => "bgm_buttville",
            SoundKey::BgmGarden => "bgm_garden",
            SoundKey::BgmCompostCellar => "bgm_compost_cellar",
            SoundKey::BgmBoss => "bgm_boss",
        }
    }
}

/// Encodes signed 16-bit mono PCM samples into a valid RIFF/WAVE byte buffer.
pub fn encode_wav_pcm16(sample_rate: u32, samples: &[i16]) -> Vec<u8> {
    let data_bytes = (samples.len() * 2) as u32;
    let riff_size = 36 + data_bytes;
    let byte_rate = sample_rate * 2;
    let mut out = Vec::with_capacity(44 + data_bytes as usize);

    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_size.to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes()); // PCM chunk size
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM format
    out.extend_from_slice(&1u16.to_le_bytes()); // Mono
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes()); // Block align
    out.extend_from_slice(&16u16.to_le_bytes()); // Bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());

    for &s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

pub fn generate_wav(key: SoundKey) -> Vec<u8> {
    let samples = match key {
        SoundKey::Plasma => gen_sweep(0.11, 920.0, 260.0, Wave::Square, 0.28),
        SoundKey::MegaPlasma => gen_mega_plasma(),
        SoundKey::Whip => gen_whip(),
        SoundKey::WhipLatch => gen_sweep(0.09, 640.0, 1180.0, Wave::Triangle, 0.30),
        SoundKey::Jump => gen_sweep(0.14, 240.0, 620.0, Wave::Square, 0.24),
        SoundKey::TireBounce => gen_tire_bounce(),
        SoundKey::EnemyHit => gen_noise_burst(0.08, 0.28),
        SoundKey::EnemyDefeat => gen_explosion(0.32, 0.34),
        SoundKey::PlayerHurt => gen_sweep(0.24, 340.0, 110.0, Wave::Saw, 0.32),
        SoundKey::FallApart => gen_fall_apart(),
        SoundKey::Chatter => gen_chatter(),
        SoundKey::Sneeze => gen_sneeze(),
        SoundKey::Pickup => gen_arpeggio(&[523.25, 659.25, 783.99, 1046.5], 0.048, 0.26),
        SoundKey::Checkpoint => gen_arpeggio(&[440.0, 554.37, 659.25, 880.0], 0.08, 0.28),
        SoundKey::CowMoo => gen_gnome_yodel(),
        SoundKey::CompactorSlam => gen_explosion(0.24, 0.36),
        SoundKey::BossRoar => gen_sweep(0.55, 190.0, 72.0, Wave::Saw, 0.38),
        SoundKey::BossDefeat => gen_explosion(0.95, 0.42),
        SoundKey::GroovyFanfare => {
            gen_arpeggio(&[392.0, 493.88, 587.33, 783.99, 987.77], 0.11, 0.30)
        }
        SoundKey::RocketBoost => gen_sweep(0.32, 180.0, 960.0, Wave::Saw, 0.32),
        SoundKey::Fireball => gen_sweep(0.18, 420.0, 140.0, Wave::Saw, 0.28),
        SoundKey::AcidSpit => gen_sweep(0.14, 170.0, 620.0, Wave::Triangle, 0.30),
        SoundKey::SporePuff => gen_puff(),
        SoundKey::Splash => gen_splash(),
        SoundKey::TrumpetBlast => gen_trumpet_blast(),
        SoundKey::Gust => gen_gust(),
        SoundKey::Flush => gen_flush(),
        SoundKey::SubBump => gen_sweep(0.16, 220.0, 95.0, Wave::Triangle, 0.36),
        SoundKey::BungeeSnap => gen_tire_bounce(),
        SoundKey::PeterWhipped => gen_arpeggio(&[587.33, 880.0], 0.05, 0.28),
        SoundKey::PeterMonster => gen_sweep(0.45, 240.0, 80.0, Wave::Saw, 0.36),
        SoundKey::DecorSqueak => gen_squeak(),
        SoundKey::TailThrow => gen_sweep(0.13, 520.0, 210.0, Wave::Triangle, 0.36),
        SoundKey::TailJoin => gen_arpeggio(&[392.0, 523.25, 659.25], 0.045, 0.24),
        SoundKey::TailSpring => gen_sweep(0.22, 190.0, 760.0, Wave::Triangle, 0.36),
        SoundKey::BeetleBite => gen_noise_burst(0.12, 0.30),
        SoundKey::Dig => gen_explosion(0.09, 0.46),
        SoundKey::MoleRumble => gen_mole_rumble(),
        SoundKey::RoomCleared => gen_room_cleared(),
        SoundKey::GateMove => gen_sweep(0.20, 130.0, 85.0, Wave::Square, 0.27),
        SoundKey::MenuMove => gen_sweep(0.05, 520.0, 660.0, Wave::Square, 0.18),
        SoundKey::MenuSelect => gen_arpeggio(&[523.25, 783.99], 0.06, 0.22),
        SoundKey::BgmNewJunkCity => render_tune(Tune::Schrottopia, SAMPLE_RATE),
        SoundKey::BgmAndyAsteroids => render_tune(Tune::Rallye, SAMPLE_RATE),
        SoundKey::BgmWhatTheHeck => render_tune(Tune::Amt, SAMPLE_RATE),
        SoundKey::BgmDownTheTubes => render_tune(Tune::Rohrbruch, SAMPLE_RATE),
        SoundKey::BgmSnotAProblem => render_tune(Tune::Schnodder, SAMPLE_RATE),
        SoundKey::BgmLevelFive => render_tune(Tune::Suppenlabor, SAMPLE_RATE),
        SoundKey::BgmForPetesSake => render_tune(Tune::Knoedel, SAMPLE_RATE),
        SoundKey::BgmButtville => render_tune(Tune::Ohrwurmhausen, SAMPLE_RATE),
        SoundKey::BgmCompostCellar => render_tune(Tune::Kompostkeller, SAMPLE_RATE),
        SoundKey::BgmGarden => render_tune(Tune::Garten, SAMPLE_RATE),
        SoundKey::BgmBoss => render_tune(Tune::Boss, SAMPLE_RATE),
    };
    encode_wav_pcm16(SAMPLE_RATE, &samples)
}

#[derive(Clone, Copy)]
enum Wave {
    Square,
    Saw,
    Triangle,
    Sine,
}

fn osc(phase: f32, wave: Wave) -> f32 {
    let p = phase.fract();
    match wave {
        Wave::Square => {
            if p < 0.5 {
                1.0
            } else {
                -1.0
            }
        }
        Wave::Saw => p * 2.0 - 1.0,
        Wave::Triangle => 1.0 - 4.0 * (p - 0.5).abs(),
        Wave::Sine => (p * TAU).sin(),
    }
}

fn pseudo_noise(idx: usize) -> f32 {
    let mut x = (idx as u32)
        .wrapping_mul(747_796_405)
        .wrapping_add(2_891_336_453);
    x = ((x >> ((x >> 28) + 4)) ^ x).wrapping_mul(277_803_737);
    x ^= x >> 22;
    (x as f32 / u32::MAX as f32) * 2.0 - 1.0
}

fn to_i16(v: f32) -> i16 {
    (v.clamp(-0.98, 0.98) * i16::MAX as f32) as i16
}

fn gen_sweep(dur: f32, f0: f32, f1: f32, wave: Wave, amp: f32) -> Vec<i16> {
    let n = (dur * SAMPLE_RATE as f32) as usize;
    let mut out = Vec::with_capacity(n);
    let mut phase = 0.0_f32;
    for i in 0..n {
        let t = i as f32 / n.max(1) as f32;
        let freq = f0 + (f1 - f0) * t;
        let env = (1.0 - t).powf(0.6);
        phase += freq / SAMPLE_RATE as f32;
        out.push(to_i16(osc(phase, wave) * env * amp));
    }
    out
}

fn gen_mega_plasma() -> Vec<i16> {
    let dur = 0.24;
    let n = (dur * SAMPLE_RATE as f32) as usize;
    let mut out = Vec::with_capacity(n);
    let mut p1 = 0.0_f32;
    let mut p2 = 0.0_f32;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let f = 480.0 * (1.0 - t * 0.72);
        p1 += f / SAMPLE_RATE as f32;
        p2 += (f * 0.5) / SAMPLE_RATE as f32;
        let env = (1.0 - t).powf(0.5);
        let s = (osc(p1, Wave::Saw) * 0.6
            + osc(p2, Wave::Square) * 0.4
            + pseudo_noise(i) * 0.25 * (1.0 - t))
            * env
            * 0.36;
        out.push(to_i16(s));
    }
    out
}

/// A slide whistle goes up with the head and sails down with it while the can rattles away.
fn gen_fall_apart() -> Vec<i16> {
    const RISE: f32 = 0.42;
    const TOTAL: f32 = 1.45;
    const CLANKS: [(f32, f32); 4] = [(0.0, 610.0), (0.21, 480.0), (0.39, 540.0), (0.62, 390.0)];
    let mut phase = 0.0_f32;
    (0..(TOTAL * SAMPLE_RATE as f32) as usize)
        .map(|i| {
            let t = i as f32 / SAMPLE_RATE as f32;
            let freq = if t < RISE {
                320.0 + 900.0 * (t / RISE).powf(0.7)
            } else {
                let down = (t - RISE) / (TOTAL - RISE);
                (1220.0 - 980.0 * down) * (1.0 + 0.07 * ((t - RISE) * 11.0).sin())
            };
            phase += freq / SAMPLE_RATE as f32;
            let env = (t * 40.0).min(1.0) * ((TOTAL - t) * 5.0).min(1.0);
            let whistle = osc(phase, Wave::Sine) + 0.25 * osc(phase * 2.0, Wave::Sine);
            let clank: f32 = CLANKS
                .iter()
                .filter(|(at, _)| t >= *at)
                .map(|(at, pitch)| {
                    let since = t - at;
                    // Tones that do not fit together sound like sheet metal.
                    let metal = osc(since * pitch, Wave::Triangle)
                        + osc(since * pitch * 2.76, Wave::Triangle);
                    (metal + 0.4 * pseudo_noise(i)) * (-since * 22.0).exp()
                })
                .sum();
            to_i16(whistle * env * 0.15 + clank * 0.17)
        })
        .collect()
}

/// Wheezing breath in jerks that get higher, then a wet blast.
fn gen_sneeze() -> Vec<i16> {
    const BLAST: f32 = crate::game::andy_asteroids::SNEEZE_AT;
    const TOTAL: f32 = 1.5;
    let mut phase = 0.0_f32;
    let mut low = 0.0_f32;
    (0..(TOTAL * SAMPLE_RATE as f32) as usize)
        .map(|i| {
            let t = i as f32 / SAMPLE_RATE as f32;
            let noise = pseudo_noise(i);
            let (freq, voice, hiss, env) = if t < BLAST {
                let u = t / BLAST;
                let jerk = (u * 3.0 * std::f32::consts::PI).sin().abs();
                (170.0 + 210.0 * u, 0.35, 0.3, jerk * u)
            } else {
                let since = t - BLAST;
                (420.0 - 260.0 * since, 0.45, 1.0, (-since * 6.5).exp())
            };
            phase += freq / SAMPLE_RATE as f32;
            // Without the highest hiss it sounds like air and not like a radio.
            low += (noise - low) * 0.35;
            let end = ((TOTAL - t) * 12.0).min(1.0);
            to_i16((osc(phase, Wave::Saw) * voice + low * hiss) * env * end * 0.42)
        })
        .collect()
}

/// Teeth clack against each other, faster and faster, while a spring whirs.
fn gen_chatter() -> Vec<i16> {
    const TOTAL: f32 = 0.42;
    let mut phase = 0.0_f32;
    (0..(TOTAL * SAMPLE_RATE as f32) as usize)
        .map(|i| {
            let t = i as f32 / SAMPLE_RATE as f32;
            phase += (15.0 + 30.0 * t) / SAMPLE_RATE as f32;
            let since = phase.fract() / 20.0;
            let clack = osc(t * 1850.0, Wave::Triangle) + 0.6 * pseudo_noise(i);
            let whir = osc(t * (240.0 + 300.0 * t), Wave::Saw) * 0.12;
            let end = ((TOTAL - t) * 14.0).min(1.0);
            to_i16((clack * (-since * 260.0).exp() + whir) * end * 0.3)
        })
        .collect()
}

fn gen_whip() -> Vec<i16> {
    let dur = 0.16;
    let n = (dur * SAMPLE_RATE as f32) as usize;
    let mut out = Vec::with_capacity(n);
    let mut phase = 0.0_f32;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let freq = 220.0 + t * 980.0;
        phase += freq / SAMPLE_RATE as f32;
        let crack = if t > 0.45 && t < 0.75 {
            pseudo_noise(i) * 0.7
        } else {
            pseudo_noise(i) * 0.2
        };
        let env = (1.0 - t).powf(0.5);
        out.push(to_i16(
            (osc(phase, Wave::Triangle) * 0.45 + crack) * env * 0.34,
        ));
    }
    out
}

fn gen_tire_bounce() -> Vec<i16> {
    let dur = 0.22;
    let n = (dur * SAMPLE_RATE as f32) as usize;
    let mut out = Vec::with_capacity(n);
    let mut phase = 0.0_f32;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let freq = 140.0 + (t * TAU * 3.0).sin() * 45.0 + t * 340.0;
        phase += freq / SAMPLE_RATE as f32;
        let env = (1.0 - t).powf(0.6);
        out.push(to_i16(osc(phase, Wave::Sine) * env * 0.35));
    }
    out
}

fn gen_noise_burst(dur: f32, amp: f32) -> Vec<i16> {
    let n = (dur * SAMPLE_RATE as f32) as usize;
    (0..n)
        .map(|i| {
            let t = i as f32 / n as f32;
            to_i16(pseudo_noise(i) * (1.0 - t) * amp)
        })
        .collect()
}

fn gen_explosion(dur: f32, amp: f32) -> Vec<i16> {
    let n = (dur * SAMPLE_RATE as f32) as usize;
    let mut out = Vec::with_capacity(n);
    let mut low_phase = 0.0_f32;
    let mut filtered = 0.0_f32;
    for i in 0..n {
        let t = i as f32 / n as f32;
        low_phase += (95.0 * (1.0 - t * 0.6)) / SAMPLE_RATE as f32;
        filtered = filtered * 0.82 + pseudo_noise(i) * 0.18;
        let env = (1.0 - t).powf(0.8);
        out.push(to_i16(
            (filtered * 1.4 + osc(low_phase, Wave::Triangle) * 0.4) * env * amp,
        ));
    }
    out
}

fn gen_arpeggio(freqs: &[f32], note_dur: f32, amp: f32) -> Vec<i16> {
    let per_note = (note_dur * SAMPLE_RATE as f32) as usize;
    let mut out = Vec::with_capacity(per_note * (freqs.len() + 2));
    for (n, &f) in freqs.iter().enumerate() {
        // The last note rings out instead of being cut off.
        let last = n + 1 == freqs.len();
        let length = if last { per_note * 5 / 2 } else { per_note };
        let mut phase = 0.0_f32;
        for i in 0..length {
            let t = i as f32 / length as f32;
            phase += f / SAMPLE_RATE as f32;
            let env = if last {
                (1.0 - t).powf(1.6)
            } else {
                1.0 - t * 0.7
            };
            out.push(to_i16(osc(phase, Wave::Square) * env * amp));
        }
    }
    out
}

/// Yodel of the garden gnome on its way into orbit: the voice keeps flipping upwards.
fn gen_gnome_yodel() -> Vec<i16> {
    const NOTES: [f32; 7] = [294.0, 494.0, 392.0, 659.0, 494.0, 784.0, 1175.0];
    let n = (0.85 * SAMPLE_RATE as f32) as usize;
    let mut phase = 0.0_f32;
    (0..n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let at = t * NOTES.len() as f32;
            let vibrato = 1.0 + 0.02 * (t * 60.0).sin();
            phase += NOTES[(at as usize).min(NOTES.len() - 1)] * vibrato / SAMPLE_RATE as f32;
            let note_env = 0.55 + 0.45 * (at.fract() * std::f32::consts::PI).sin();
            let env = (t * 30.0).min(1.0) * ((1.0 - t) * 6.0).min(1.0) * note_env;
            let voice = osc(phase, Wave::Sine) + 0.4 * osc(phase * 2.0, Wave::Sine);
            to_i16(voice * env * 0.24)
        })
        .collect()
}

/// Rubbery squeak of offended decoration: up, down and up again.
fn gen_squeak() -> Vec<i16> {
    let n = (0.24 * SAMPLE_RATE as f32) as usize;
    let mut phase = 0.0_f32;
    (0..n)
        .map(|i| {
            let t = i as f32 / n as f32;
            phase += (780.0 + 420.0 * (t * 11.0).sin()) / SAMPLE_RATE as f32;
            let env = (t * std::f32::consts::PI).sin().powf(0.7);
            to_i16(osc(phase, Wave::Triangle) * env * 0.28)
        })
        .collect()
}

fn midi_to_hz(midi: i32) -> f32 {
    440.0 * 2.0_f32.powf((midi - 69) as f32 / 12.0)
}

fn gen_mole_rumble() -> Vec<i16> {
    let n = (0.9 * SAMPLE_RATE as f32) as usize;
    let mut out = Vec::with_capacity(n);
    let (mut phase, mut low) = (0.0_f32, 0.0_f32);
    for i in 0..n {
        let t = i as f32 / n as f32;
        let secs = i as f32 / SAMPLE_RATE as f32;
        phase += (74.0 - 26.0 * t) / SAMPLE_RATE as f32;
        low = low * 0.94 + pseudo_noise(i) * 0.06;
        let scoops = 0.55 + 0.45 * (secs * TAU * 6.0).sin();
        let envelope = (t / 0.08).min(1.0) * (1.0 - t).powf(0.7);
        out.push(to_i16(
            (osc(phase, Wave::Triangle) * 0.30 + low * 1.5 * scoops) * envelope,
        ));
    }
    out
}

/// Soft cough of a mushroom: dull noise that swells and fades.
fn gen_puff() -> Vec<i16> {
    let n = (0.26 * SAMPLE_RATE as f32) as usize;
    let mut low = 0.0_f32;
    (0..n)
        .map(|i| {
            let t = i as f32 / n as f32;
            low = low * 0.90 + pseudo_noise(i) * 0.10;
            to_i16(low * 1.5 * (t / 0.15).min(1.0) * (1.0 - t))
        })
        .collect()
}

/// Something heavy falls into thick soup: a slap, followed by three rising bubbles.
fn gen_splash() -> Vec<i16> {
    let n = (0.62 * SAMPLE_RATE as f32) as usize;
    let mut out = Vec::with_capacity(n);
    let (mut low, mut phase) = (0.0_f32, 0.0_f32);
    for i in 0..n {
        let secs = i as f32 / SAMPLE_RATE as f32;
        // The slap gets duller while it fades.
        let open = 0.05 + 0.40 * (-secs * 14.0).exp();
        low += (pseudo_noise(i) - low) * open;
        let slap = low * (-secs * 9.0).exp() * 0.75;
        let bubble = (secs - 0.20) / 0.13;
        let blub = if (0.0..3.0).contains(&bubble) {
            let rise = bubble.fract();
            phase += (150.0 + 60.0 * bubble.floor() + 240.0 * rise * rise) / SAMPLE_RATE as f32;
            osc(phase, Wave::Triangle) * (rise * std::f32::consts::PI).sin() * 0.30
        } else {
            0.0
        };
        out.push(to_i16(slap + blub));
    }
    out
}

/// Toilet flush: rushing water that gurgles deeper and deeper.
fn gen_flush() -> Vec<i16> {
    let n = (1.1 * SAMPLE_RATE as f32) as usize;
    let (mut low, mut phase) = (0.0_f32, 0.0_f32);
    (0..n)
        .map(|i| {
            let t = i as f32 / n as f32;
            low += (pseudo_noise(i) - low) * (0.35 - 0.25 * t);
            let swirl = 0.7 + 0.3 * (t * t * 95.0).sin();
            phase += (260.0 - 170.0 * t) * (1.0 + 0.25 * (t * 70.0).sin()) / SAMPLE_RATE as f32;
            let gurgle = osc(phase, Wave::Triangle) * 0.20 * t;
            to_i16((low * 0.75 * swirl + gurgle) * (t / 0.04).min(1.0) * (1.0 - t).sqrt())
        })
        .collect()
}

/// Rude toot: a brassy tone that wobbles upwards, with air around it.
fn gen_trumpet_blast() -> Vec<i16> {
    let n = (0.85 * SAMPLE_RATE as f32) as usize;
    let (mut phase, mut air) = (0.0_f32, 0.0_f32);
    (0..n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let wobble = 1.0 + 0.05 * (t * 58.0).sin();
            phase += (105.0 + 60.0 * t) * wobble / SAMPLE_RATE as f32;
            air = air * 0.7 + pseudo_noise(i) * 0.3;
            let turn = phase.fract() * std::f32::consts::TAU;
            let brass = turn.sin() + 0.6 * (turn * 2.0).sin() + 0.4 * (turn * 3.0).sin();
            to_i16((brass * 0.17 + air * 0.16) * (t / 0.05).min(1.0) * (1.0 - t))
        })
        .collect()
}

/// The flower blows through pursed lips: a soft puff of air with a rising whistle in it.
fn gen_gust() -> Vec<i16> {
    let n = (0.55 * SAMPLE_RATE as f32) as usize;
    let (mut low, mut slow, mut phase) = (0.0_f32, 0.0_f32, 0.0_f32);
    (0..n)
        .map(|i| {
            let t = i as f32 / n as f32;
            // The air gets brighter as it rises; without its deepest part it does not rumble.
            low += (pseudo_noise(i) - low) * (0.08 + 0.22 * t);
            slow += (low - slow) * 0.02;
            phase += (310.0 + 260.0 * t) * (1.0 + 0.02 * (t * 60.0).sin()) / SAMPLE_RATE as f32;
            let whistle = osc(phase, Wave::Sine) * 0.09;
            let swell = (t / 0.18).min(1.0) * (1.0 - t).powf(1.3);
            to_i16(((low - slow) * 1.1 + whistle) * swell)
        })
        .collect()
}

/// Short closing phrase in G major, the key of the garden theme.
fn gen_room_cleared() -> Vec<i16> {
    let step_samples = (0.10 * SAMPLE_RATE as f32) as usize;
    let bass_notes: [i32; 8] = [43, 43, 50, 50, 47, 47, 55, 55];
    let lead_notes: [i32; 8] = [74, 71, 76, 74, -1, 78, 79, 79];
    soft_phrase(&bass_notes, &lead_notes, step_samples)
}

/// Soft waves for short phrases: every note fades in and out briefly, so nothing clicks.
fn soft_phrase(bass_notes: &[i32], lead_notes: &[i32], step_samples: usize) -> Vec<i16> {
    const FADE_SECS: f32 = 0.008;
    let fade = FADE_SECS * SAMPLE_RATE as f32;
    let mut out = Vec::with_capacity(step_samples * bass_notes.len());
    for (&bass_midi, &lead_midi) in bass_notes.iter().zip(lead_notes) {
        for i in 0..step_samples {
            let t = i as f32 / step_samples as f32;
            let edge = i.min(step_samples - 1 - i) as f32;
            let gate = (edge / fade).min(1.0);
            let secs = i as f32 / SAMPLE_RATE as f32;
            let tone = |midi: i32, wave: Wave, amp: f32, decay: f32| {
                if midi < 0 {
                    0.0
                } else {
                    osc(midi_to_hz(midi) * secs, wave) * amp * (1.0 - t * decay)
                }
            };
            let bass = tone(bass_midi, Wave::Sine, 0.20, 0.45);
            let lead = tone(lead_midi, Wave::Triangle, 0.13, 0.6);
            out.push(to_i16((bass + lead) * gate));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_note_sequences_ring_out_without_a_click() {
        for notes in [&[523.25, 783.99][..], &[440.0, 554.37, 659.25, 880.0][..]] {
            let samples = gen_arpeggio(notes, 0.06, 0.25);
            let loudest = |part: &[i16]| part.iter().map(|s| s.unsigned_abs()).max().unwrap();
            let end = loudest(&samples[samples.len() - SAMPLE_RATE as usize / 500..]);
            assert!(end * 20 < loudest(&samples), "ends at {end}");
        }
    }

    #[test]
    fn test_every_sound_is_listed_in_the_asset_guide() {
        let guide = include_str!("../../assets/README.md");
        for key in SoundKey::ALL {
            assert!(guide.contains(&format!("`{}.", key.stem())), "{key:?}");
        }
    }

    #[test]
    fn test_all_sound_keys_generate_valid_non_silent_wavs() {
        for key in SoundKey::ALL {
            let wav = generate_wav(key);
            assert!(wav.len() > 44, "WAV for {:?} should have PCM data", key);
            assert_eq!(&wav[0..4], b"RIFF");
            assert_eq!(&wav[8..12], b"WAVE");
            assert_eq!(&wav[36..40], b"data");

            let has_nonzero = wav[44..]
                .as_chunks::<2>()
                .0
                .iter()
                .any(|&b| i16::from_le_bytes(b) != 0);
            assert!(has_nonzero, "WAV for {:?} should not be silent", key);
        }
    }
}
