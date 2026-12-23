//! Pure-Rust 16-bit PCM WAV synthesizer for retro Earthworm Jim SFX and chiptune BGM fallbacks.

use std::f32::consts::TAU;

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
    Pickup,
    Checkpoint,
    CowMoo,
    CompactorSlam,
    BossRoar,
    BossDefeat,
    GroovyFanfare,
    RocketBoost,
    Fireball,
    SubBump,
    BungeeSnap,
    PeterWhipped,
    PeterMonster,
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
    pub const ALL: [SoundKey; 43] = [
        SoundKey::Plasma,
        SoundKey::MegaPlasma,
        SoundKey::Whip,
        SoundKey::WhipLatch,
        SoundKey::Jump,
        SoundKey::TireBounce,
        SoundKey::EnemyHit,
        SoundKey::EnemyDefeat,
        SoundKey::PlayerHurt,
        SoundKey::Pickup,
        SoundKey::Checkpoint,
        SoundKey::CowMoo,
        SoundKey::CompactorSlam,
        SoundKey::BossRoar,
        SoundKey::BossDefeat,
        SoundKey::GroovyFanfare,
        SoundKey::RocketBoost,
        SoundKey::Fireball,
        SoundKey::SubBump,
        SoundKey::BungeeSnap,
        SoundKey::PeterWhipped,
        SoundKey::PeterMonster,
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
            SoundKey::Pickup => "sfx_pickup",
            SoundKey::Checkpoint => "sfx_checkpoint",
            SoundKey::CowMoo => "sfx_cow_moo",
            SoundKey::CompactorSlam => "sfx_compactor_slam",
            SoundKey::BossRoar => "sfx_boss_roar",
            SoundKey::BossDefeat => "sfx_boss_defeat",
            SoundKey::GroovyFanfare => "sfx_groovy",
            SoundKey::RocketBoost => "sfx_rocket_boost",
            SoundKey::Fireball => "sfx_fireball",
            SoundKey::SubBump => "sfx_sub_bump",
            SoundKey::BungeeSnap => "sfx_bungee_snap",
            SoundKey::PeterWhipped => "sfx_peter_whipped",
            SoundKey::PeterMonster => "sfx_peter_monster",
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
        SoundKey::Pickup => gen_arpeggio(&[523.25, 659.25, 783.99, 1046.5], 0.048, 0.26),
        SoundKey::Checkpoint => gen_arpeggio(&[440.0, 554.37, 659.25, 880.0], 0.08, 0.28),
        SoundKey::CowMoo => gen_cow_moo(),
        SoundKey::CompactorSlam => gen_explosion(0.24, 0.36),
        SoundKey::BossRoar => gen_sweep(0.55, 190.0, 72.0, Wave::Saw, 0.38),
        SoundKey::BossDefeat => gen_explosion(0.95, 0.42),
        SoundKey::GroovyFanfare => {
            gen_arpeggio(&[392.0, 493.88, 587.33, 783.99, 987.77], 0.11, 0.30)
        }
        SoundKey::RocketBoost => gen_sweep(0.32, 180.0, 960.0, Wave::Saw, 0.32),
        SoundKey::Fireball => gen_sweep(0.18, 420.0, 140.0, Wave::Saw, 0.28),
        SoundKey::SubBump => gen_sweep(0.16, 220.0, 95.0, Wave::Triangle, 0.36),
        SoundKey::BungeeSnap => gen_tire_bounce(),
        SoundKey::PeterWhipped => gen_arpeggio(&[587.33, 880.0], 0.05, 0.28),
        SoundKey::PeterMonster => gen_sweep(0.45, 240.0, 80.0, Wave::Saw, 0.36),
        SoundKey::TailThrow => gen_sweep(0.13, 520.0, 210.0, Wave::Triangle, 0.36),
        SoundKey::TailJoin => gen_arpeggio(&[392.0, 523.25, 659.25], 0.045, 0.24),
        SoundKey::TailSpring => gen_sweep(0.22, 190.0, 760.0, Wave::Triangle, 0.36),
        SoundKey::BeetleBite => gen_noise_burst(0.12, 0.30),
        SoundKey::Dig => gen_explosion(0.09, 0.22),
        SoundKey::MoleRumble => gen_mole_rumble(),
        SoundKey::RoomCleared => gen_room_cleared(),
        SoundKey::GateMove => gen_sweep(0.20, 130.0, 85.0, Wave::Square, 0.16),
        SoundKey::MenuMove => gen_sweep(0.05, 520.0, 660.0, Wave::Square, 0.18),
        SoundKey::MenuSelect => gen_arpeggio(&[523.25, 783.99], 0.06, 0.22),
        SoundKey::BgmNewJunkCity => gen_bgm_junkyard(),
        SoundKey::BgmAndyAsteroids => gen_bgm_asteroids(),
        SoundKey::BgmWhatTheHeck => gen_bgm_hell(),
        SoundKey::BgmDownTheTubes => gen_bgm_underwater(),
        SoundKey::BgmSnotAProblem => gen_bgm_snot(),
        SoundKey::BgmLevelFive => gen_bgm_lab(),
        SoundKey::BgmForPetesSake => gen_bgm_petes_sake(),
        SoundKey::BgmButtville => gen_bgm_buttville(),
        SoundKey::BgmCompostCellar => gen_bgm_compost_cellar(),
        SoundKey::BgmGarden => gen_bgm_garden(),
        SoundKey::BgmBoss => gen_bgm_boss(),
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
    let mut out = Vec::with_capacity(per_note * freqs.len());
    for &f in freqs {
        let mut phase = 0.0_f32;
        for i in 0..per_note {
            let t = i as f32 / per_note as f32;
            phase += f / SAMPLE_RATE as f32;
            let env = (1.0 - t * 0.7).max(0.0);
            out.push(to_i16(osc(phase, Wave::Square) * env * amp));
        }
    }
    out
}

fn gen_cow_moo() -> Vec<i16> {
    let dur = 0.65;
    let n = (dur * SAMPLE_RATE as f32) as usize;
    let mut out = Vec::with_capacity(n);
    let mut phase = 0.0_f32;
    for i in 0..n {
        let t = i as f32 / n as f32;
        // Classic comedic "Moooo-wheee!" pitch bend at the end.
        let freq = if t < 0.68 {
            135.0 - t * 22.0 + (t * 28.0).sin() * 4.0
        } else {
            135.0 + (t - 0.68) * 1400.0
        };
        phase += freq / SAMPLE_RATE as f32;
        let env = (t * 8.0).min(1.0) * (1.0 - t * 0.75);
        out.push(to_i16(osc(phase, Wave::Saw) * env * 0.30));
    }
    out
}

fn midi_to_hz(midi: i32) -> f32 {
    440.0 * 2.0_f32.powf((midi - 69) as f32 / 12.0)
}

fn gen_bgm_junkyard() -> Vec<i16> {
    // 32 sixteenth-style steps @ ~136 BPM -> ~7.06s seamless funky bass + lead + percussion loop.
    let step_dur = 0.22;
    let step_samples = (step_dur * SAMPLE_RATE as f32) as usize;
    let bass_notes: [i32; 32] = [
        40, 40, 43, 40, 45, 43, 40, 38, 40, 40, 47, 45, 43, 40, 38, 43, 40, 40, 43, 40, 48, 47, 45,
        43, 45, 45, 47, 45, 43, 40, 38, 43,
    ];
    let lead_notes: [i32; 32] = [
        64, -1, 67, 64, 71, -1, 67, 64, 69, -1, 67, 64, 62, -1, 64, -1, 64, 67, 71, -1, 72, 71, 69,
        67, 69, -1, 67, 64, 62, 64, 67, -1,
    ];

    let total = step_samples * bass_notes.len();
    let mut out = Vec::with_capacity(total);
    let mut bass_phase = 0.0_f32;
    let mut lead_phase = 0.0_f32;

    for step in 0..bass_notes.len() {
        let bass_hz = midi_to_hz(bass_notes[step]);
        let lead_midi = lead_notes[step];
        for i in 0..step_samples {
            let t = i as f32 / step_samples as f32;
            bass_phase += bass_hz / SAMPLE_RATE as f32;
            let bass = osc(bass_phase, Wave::Triangle) * 0.18 * (1.0 - t * 0.45);

            let lead = if lead_midi >= 0 {
                lead_phase += midi_to_hz(lead_midi) / SAMPLE_RATE as f32;
                osc(lead_phase, Wave::Square) * 0.09 * (1.0 - t * 0.65)
            } else {
                0.0
            };

            // Crisp hi-hat/snare pulse on beats.
            let hat = if i < 700 {
                pseudo_noise(i + step * 997) * 0.06 * (1.0 - i as f32 / 700.0)
            } else {
                0.0
            };

            out.push(to_i16(bass + lead + hat));
        }
    }
    out
}

fn gen_bgm_boss() -> Vec<i16> {
    let step_dur = 0.16;
    let step_samples = (step_dur * SAMPLE_RATE as f32) as usize;
    let bass_notes: [i32; 32] = [
        36, 36, 48, 36, 39, 36, 43, 36, 36, 36, 48, 36, 41, 39, 38, 43, 36, 36, 48, 36, 39, 43, 44,
        43, 41, 41, 43, 41, 39, 38, 36, 43,
    ];
    let lead_notes: [i32; 32] = [
        60, 63, 67, 63, 72, -1, 70, 67, 60, 63, 67, 70, 68, 67, 65, 63, 60, 63, 67, 72, 75, -1, 72,
        70, 68, 67, 65, 63, 62, 65, 67, -1,
    ];

    let mut out = Vec::with_capacity(step_samples * bass_notes.len());
    let mut bass_phase = 0.0_f32;
    let mut lead_phase = 0.0_f32;

    for step in 0..bass_notes.len() {
        let bass_hz = midi_to_hz(bass_notes[step]);
        let lead_midi = lead_notes[step];
        for i in 0..step_samples {
            let t = i as f32 / step_samples as f32;
            bass_phase += bass_hz / SAMPLE_RATE as f32;
            let bass = osc(bass_phase, Wave::Saw) * 0.13 * (1.0 - t * 0.4);

            let lead = if lead_midi >= 0 {
                lead_phase += midi_to_hz(lead_midi) / SAMPLE_RATE as f32;
                osc(lead_phase, Wave::Square) * 0.10 * (1.0 - t * 0.55)
            } else {
                0.0
            };

            let kick = if i < 900 && step % 2 == 0 {
                pseudo_noise(i + step * 521) * 0.08 * (1.0 - i as f32 / 900.0)
            } else {
                0.0
            };
            out.push(to_i16(bass + lead + kick));
        }
    }
    out
}

fn gen_bgm_asteroids() -> Vec<i16> {
    let step_dur = 0.15;
    let step_samples = (step_dur * SAMPLE_RATE as f32) as usize;
    let bass_notes: [i32; 32] = [
        45, 45, 57, 45, 48, 45, 52, 45, 43, 43, 55, 43, 47, 43, 50, 43, 45, 45, 57, 45, 50, 52, 55,
        52, 48, 47, 45, 43, 45, 48, 52, 57,
    ];
    let lead_notes: [i32; 32] = [
        69, 72, 76, -1, 79, 76, 72, 69, 67, 71, 74, -1, 79, 74, 71, 67, 69, 72, 76, 81, 79, 76, 74,
        72, 71, 69, 67, 69, 72, 76, 79, -1,
    ];
    synth_loop(
        &bass_notes,
        &lead_notes,
        step_samples,
        Wave::Square,
        Wave::Triangle,
        0.14,
        0.09,
    )
}

fn gen_bgm_hell() -> Vec<i16> {
    let step_dur = 0.21;
    let step_samples = (step_dur * SAMPLE_RATE as f32) as usize;
    let bass_notes: [i32; 32] = [
        38, 38, 41, 38, 44, 43, 41, 38, 38, 38, 45, 44, 41, 38, 37, 38, 38, 38, 41, 44, 45, 44, 41,
        38, 43, 41, 40, 38, 37, 38, 41, 44,
    ];
    let lead_notes: [i32; 32] = [
        62, -1, 65, 68, 69, -1, 68, 65, 62, 65, 69, -1, 68, 65, 64, 61, 62, 65, 68, 74, 73, -1, 69,
        68, 67, 65, 64, 62, 61, 62, 65, -1,
    ];
    synth_loop(
        &bass_notes,
        &lead_notes,
        step_samples,
        Wave::Saw,
        Wave::Square,
        0.13,
        0.09,
    )
}

fn gen_bgm_underwater() -> Vec<i16> {
    let step_dur = 0.24;
    let step_samples = (step_dur * SAMPLE_RATE as f32) as usize;
    let bass_notes: [i32; 32] = [
        43, -1, 47, 50, 48, -1, 47, 43, 45, -1, 48, 52, 50, -1, 48, 45, 43, -1, 47, 50, 52, -1, 50,
        48, 47, -1, 45, 43, 45, 47, 50, -1,
    ];
    let lead_notes: [i32; 32] = [
        67, 71, 74, -1, 72, 71, 67, -1, 69, 72, 76, -1, 74, 72, 69, -1, 67, 71, 74, 79, 76, 74, 72,
        -1, 71, 69, 67, -1, 69, 71, 74, -1,
    ];
    synth_loop(
        &bass_notes,
        &lead_notes,
        step_samples,
        Wave::Sine,
        Wave::Triangle,
        0.16,
        0.09,
    )
}

fn gen_bgm_snot() -> Vec<i16> {
    let step_dur = 0.18;
    let step_samples = (step_dur * SAMPLE_RATE as f32) as usize;
    let bass_notes: [i32; 32] = [
        41, 41, 45, 48, 41, 45, 46, 48, 43, 43, 47, 50, 43, 47, 48, 50, 41, 41, 45, 48, 50, 48, 46,
        45, 43, 45, 46, 48, 50, 48, 45, 43,
    ];
    let lead_notes: [i32; 32] = [
        65, 69, 72, -1, 74, 72, 69, 65, 67, 71, 74, -1, 76, 74, 71, 67, 65, 69, 72, 77, 76, 74, 72,
        69, 71, 69, 67, 69, 71, 74, 72, -1,
    ];
    synth_loop(
        &bass_notes,
        &lead_notes,
        step_samples,
        Wave::Triangle,
        Wave::Square,
        0.15,
        0.09,
    )
}

fn gen_bgm_lab() -> Vec<i16> {
    let step_dur = 0.20;
    let step_samples = (step_dur * SAMPLE_RATE as f32) as usize;
    let bass_notes: [i32; 32] = [
        40, 40, 43, 47, 45, 45, 48, 52, 43, 43, 47, 50, 42, 45, 47, 50, 40, 40, 43, 47, 48, 47, 45,
        43, 42, 43, 45, 47, 50, 47, 45, 42,
    ];
    let lead_notes: [i32; 32] = [
        64, -1, 67, 71, 72, 71, 69, 67, 66, -1, 69, 71, 74, 71, 69, 66, 64, 67, 71, 76, 74, 72, 71,
        69, 67, 69, 71, 74, 72, 71, 67, -1,
    ];
    synth_loop(
        &bass_notes,
        &lead_notes,
        step_samples,
        Wave::Square,
        Wave::Sine,
        0.14,
        0.10,
    )
}

fn gen_bgm_petes_sake() -> Vec<i16> {
    let step_dur = 0.17;
    let step_samples = (step_dur * SAMPLE_RATE as f32) as usize;
    let bass_notes: [i32; 32] = [
        48, 48, 52, 55, 50, 50, 53, 57, 48, 52, 55, 60, 55, 53, 52, 50, 48, 48, 52, 55, 57, 55, 53,
        52, 50, 52, 53, 55, 57, 55, 52, 48,
    ];
    let lead_notes: [i32; 32] = [
        72, 76, 79, -1, 77, 76, 74, 72, 74, 77, 81, -1, 79, 77, 76, 74, 72, 74, 76, 79, 84, 81, 79,
        76, 74, 76, 77, 79, 76, 74, 72, -1,
    ];
    synth_loop(
        &bass_notes,
        &lead_notes,
        step_samples,
        Wave::Triangle,
        Wave::Square,
        0.14,
        0.09,
    )
}

/// Original murky, bouncy groove in D minor for the compost cellar bonus stage.
fn gen_bgm_compost_cellar() -> Vec<i16> {
    let step_dur = 0.18;
    let step_samples = (step_dur * SAMPLE_RATE as f32) as usize;
    let bass_notes: [i32; 32] = [
        38, -1, 38, 45, 41, -1, 40, 38, 34, -1, 34, 41, 38, -1, 36, 34, 36, -1, 36, 43, 40, -1, 38,
        36, 33, -1, 33, 40, 37, 38, 40, 37,
    ];
    let lead_notes: [i32; 32] = [
        62, -1, 65, 64, 62, -1, 57, -1, 58, -1, 62, 60, 58, 57, -1, -1, 60, -1, 64, 62, 60, -1, 55,
        -1, 57, 58, 60, 61, 64, -1, 61, -1,
    ];
    synth_loop(
        &bass_notes,
        &lead_notes,
        step_samples,
        Wave::Triangle,
        Wave::Square,
        0.18,
        0.08,
    )
}

/// Earth trembling in slow scoops: filtered noise over a low, sinking hum.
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

/// Short closing phrase in G major, the key of the garden theme.
fn gen_room_cleared() -> Vec<i16> {
    let step_samples = (0.10 * SAMPLE_RATE as f32) as usize;
    let bass_notes: [i32; 8] = [43, 43, 50, 50, 47, 47, 55, 55];
    let lead_notes: [i32; 8] = [74, 71, 76, 74, -1, 78, 79, 79];
    soft_loop(&bass_notes, &lead_notes, step_samples)
}

/// Calm, slightly sneaky theme in G major for "Jakobs Garten": 64 steps, no harsh waves.
fn gen_bgm_garden() -> Vec<i16> {
    let step_samples = (0.19 * SAMPLE_RATE as f32) as usize;
    let bass_notes: [i32; 64] = [
        43, 43, 50, 50, 47, 47, 50, 50, 40, 40, 47, 47, 43, 43, 47, 47, 36, 36, 43, 43, 40, 40, 43,
        43, 38, 38, 45, 45, 42, 42, 45, 45, 43, 43, 50, 50, 47, 47, 50, 50, 45, 45, 52, 52, 48, 48,
        52, 52, 38, 38, 45, 45, 36, 36, 42, 42, 43, 43, 50, 47, 43, 43, 38, 38,
    ];
    let lead_notes: [i32; 64] = [
        67, -1, 71, 74, -1, 72, 71, -1, 71, -1, 67, 64, -1, -1, 66, 67, 64, -1, 67, 72, -1, 71, 69,
        -1, 69, -1, 66, 62, -1, -1, 64, 66, 67, -1, 71, 74, -1, 76, 74, -1, 72, -1, 69, 64, -1, -1,
        71, 72, 74, 72, 71, 69, -1, 66, 69, -1, 67, -1, -1, 62, 67, -1, -1, -1,
    ];
    soft_loop(&bass_notes, &lead_notes, step_samples)
}

/// Loop for soft waves: every note fades in and out briefly, so neither note changes
/// nor the loop point click.
fn soft_loop(bass_notes: &[i32], lead_notes: &[i32], step_samples: usize) -> Vec<i16> {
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

fn gen_bgm_buttville() -> Vec<i16> {
    let step_dur = 0.16;
    let step_samples = (step_dur * SAMPLE_RATE as f32) as usize;
    let bass_notes: [i32; 32] = [
        36, 36, 43, 42, 41, 36, 43, 41, 39, 39, 46, 44, 43, 41, 39, 38, 36, 36, 43, 48, 46, 44, 43,
        41, 39, 41, 43, 44, 46, 44, 43, 39,
    ];
    let lead_notes: [i32; 32] = [
        60, 63, 67, -1, 72, 70, 67, 63, 65, 68, 72, -1, 75, 74, 72, 68, 67, 70, 72, 79, 77, 75, 72,
        70, 68, 67, 65, 67, 68, 70, 72, -1,
    ];
    synth_loop(
        &bass_notes,
        &lead_notes,
        step_samples,
        Wave::Saw,
        Wave::Square,
        0.15,
        0.10,
    )
}

fn synth_loop(
    bass_notes: &[i32],
    lead_notes: &[i32],
    step_samples: usize,
    bass_wave: Wave,
    lead_wave: Wave,
    bass_amp: f32,
    lead_amp: f32,
) -> Vec<i16> {
    let mut out = Vec::with_capacity(step_samples * bass_notes.len());
    let mut bass_phase = 0.0_f32;
    let mut lead_phase = 0.0_f32;

    for step in 0..bass_notes.len() {
        let bass_hz = midi_to_hz(bass_notes[step]);
        let lead_midi = lead_notes[step];
        for i in 0..step_samples {
            let t = i as f32 / step_samples as f32;
            bass_phase += bass_hz / SAMPLE_RATE as f32;
            let bass = osc(bass_phase, bass_wave) * bass_amp * (1.0 - t * 0.45);
            let lead = if lead_midi >= 0 {
                lead_phase += midi_to_hz(lead_midi) / SAMPLE_RATE as f32;
                osc(lead_phase, lead_wave) * lead_amp * (1.0 - t * 0.6)
            } else {
                0.0
            };
            let hat = if i < 650 {
                pseudo_noise(i + step * 733) * 0.055 * (1.0 - i as f32 / 650.0)
            } else {
                0.0
            };
            out.push(to_i16(bass + lead + hat));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_garden_music_loops_without_clicks() {
        let samples = gen_bgm_garden();
        let jump = |a: i16, b: i16| (a as i32 - b as i32).abs();
        let largest = samples.windows(2).map(|w| jump(w[0], w[1])).max().unwrap();
        // A hard cut of these soft waves would jump by several thousand.
        assert!(largest < 2_500, "largest step {largest}");
        assert!(jump(samples[0], samples[samples.len() - 1]) < 100);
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
