//! Asset manager: embedded sprite sheets, bitmap font and audio with synthesized fallbacks.

pub mod font;
mod music;
pub mod sheets;
pub mod synth_audio;

use std::collections::HashMap;
use std::path::Path;

use macroquad::audio::{load_sound_from_bytes, play_sound, stop_sound, PlaySoundParams, Sound};
use macroquad::prelude::*;

use crate::game::level::StageId;
use crate::game::{GameEvent, GameScreen};
use font::PixelFont;
use sheets::SheetSet;
use synth_audio::{generate_wav, SoundKey};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BgmTrack {
    NewJunkCity,
    AndyAsteroids,
    WhatTheHeck,
    DownTheTubes,
    SnotAProblem,
    LevelFive,
    ForPetesSake,
    Buttville,
    CompostCellar,
    Garden,
    Boss,
}

pub struct AssetManager {
    pub sheets: SheetSet,
    pub font: PixelFont,
    pub sounds: HashMap<SoundKey, Sound>,
    pub external_audio_loaded: usize,
    active_bgm: Option<BgmTrack>,
    active_bgm_volume: u8,
}

impl AssetManager {
    /// Loads sheets, font and audio (`.wav`/`.ogg` with synthesized fallbacks) once at startup.
    pub async fn load() -> Self {
        let mut sounds = HashMap::new();
        let mut external_audio_loaded = 0usize;
        for key in SoundKey::ALL {
            let wav_path = Path::new("assets/audio").join(format!("{}.wav", key.stem()));
            let ogg_path = Path::new("assets/audio").join(format!("{}.ogg", key.stem()));
            let disk_bytes = std::fs::read(&wav_path).or_else(|_| std::fs::read(&ogg_path));

            if let Ok(bytes) = disk_bytes {
                if let Ok(sound) = load_sound_from_bytes(&bytes).await {
                    sounds.insert(key, sound);
                    external_audio_loaded += 1;
                    continue;
                }
            }

            let synth_bytes = generate_wav(key);
            if let Ok(sound) = load_sound_from_bytes(&synth_bytes).await {
                sounds.insert(key, sound);
            }
        }

        Self {
            sheets: SheetSet::load(),
            font: PixelFont::build(),
            sounds,
            external_audio_loaded,
            active_bgm: None,
            active_bgm_volume: 50,
        }
    }

    pub fn play_sfx(&self, key: SoundKey, muted: bool, sfx_volume: u8) {
        if muted || sfx_volume == 0 {
            return;
        }
        if let Some(sound) = self.sounds.get(&key) {
            let vol = (sfx_volume.min(100) as f32 / 100.0) * 0.9;
            play_sound(
                sound,
                PlaySoundParams {
                    looped: false,
                    volume: vol,
                },
            );
        }
    }

    pub fn handle_events(&self, events: &[GameEvent], muted: bool, sfx_volume: u8) {
        for &ev in events {
            let sfx = match ev {
                GameEvent::PlasmaFired => SoundKey::Plasma,
                GameEvent::MegaFired => SoundKey::MegaPlasma,
                GameEvent::WhipCrack | GameEvent::SockThrown => SoundKey::Whip,
                GameEvent::DenturesWound => SoundKey::Chatter,
                GameEvent::WhipLatch => SoundKey::WhipLatch,
                GameEvent::Jump => SoundKey::Jump,
                GameEvent::HelicopterLoop => SoundKey::MenuMove,
                GameEvent::TireBounce => SoundKey::TireBounce,
                GameEvent::EnemyHit | GameEvent::BossHit => SoundKey::EnemyHit,
                GameEvent::EnemyDefeated => SoundKey::EnemyDefeat,
                GameEvent::PlayerHurt => SoundKey::PlayerHurt,
                GameEvent::PlayerDied => SoundKey::FallApart,
                GameEvent::PickupCollected => SoundKey::Pickup,
                GameEvent::CheckpointActivated => SoundKey::Checkpoint,
                GameEvent::CowLaunched | GameEvent::CowOrbitLanded => SoundKey::CowMoo,
                GameEvent::CompactorSlam => SoundKey::CompactorSlam,
                GameEvent::BossRoar => SoundKey::BossRoar,
                GameEvent::BossDefeated => SoundKey::BossDefeat,
                GameEvent::RocketBoost => SoundKey::RocketBoost,
                GameEvent::FireballFired => SoundKey::Fireball,
                GameEvent::AcidSpat => SoundKey::AcidSpit,
                GameEvent::SporesPuffed => SoundKey::SporePuff,
                GameEvent::Splash => SoundKey::Splash,
                GameEvent::Flushed => SoundKey::Flush,
                GameEvent::TrumpetBlast => SoundKey::TrumpetBlast,
                GameEvent::WindGust => SoundKey::Gust,
                GameEvent::RaceFinished => SoundKey::GroovyFanfare,
                GameEvent::Sneeze => SoundKey::Sneeze,
                GameEvent::SubBump => SoundKey::SubBump,
                GameEvent::BungeeSnap => SoundKey::BungeeSnap,
                GameEvent::PeterWhipped => SoundKey::PeterWhipped,
                GameEvent::PeterMonster => SoundKey::PeterMonster,
                GameEvent::DecorHit => SoundKey::DecorSqueak,
                GameEvent::TailThrown => SoundKey::TailThrow,
                GameEvent::TailJoined => SoundKey::TailJoin,
                GameEvent::TailSpring => SoundKey::TailSpring,
                GameEvent::BeetleBite => SoundKey::BeetleBite,
                GameEvent::RoomCleared => SoundKey::RoomCleared,
                GameEvent::MoleRoar => SoundKey::MoleRumble,
                GameEvent::SoilDug => SoundKey::Dig,
                GameEvent::GateMoved => SoundKey::GateMove,
                GameEvent::MenuMove => SoundKey::MenuMove,
                GameEvent::AssetReloaded | GameEvent::MenuSelect => SoundKey::MenuSelect,
            };
            self.play_sfx(sfx, muted, sfx_volume);
            if ev == GameEvent::CowOrbitLanded {
                self.play_sfx(SoundKey::GroovyFanfare, muted, sfx_volume);
            }
        }
    }

    pub fn sync_bgm(
        &mut self,
        screen: GameScreen,
        stage: StageId,
        boss_active: bool,
        muted: bool,
        bgm_volume: u8,
    ) {
        let vol_pct = bgm_volume.min(100);
        let desired = if muted || vol_pct == 0 {
            None
        } else {
            match screen {
                GameScreen::AndyAsteroids => Some(BgmTrack::AndyAsteroids),
                GameScreen::SnotAProblem => Some(BgmTrack::SnotAProblem),
                GameScreen::Garden | GameScreen::GardenTitle => Some(BgmTrack::Garden),
                GameScreen::Playing => Some(if boss_active {
                    BgmTrack::Boss
                } else {
                    match stage {
                        StageId::NewJunkCity => BgmTrack::NewJunkCity,
                        StageId::AndyAsteroids => BgmTrack::AndyAsteroids,
                        StageId::WhatTheHeck => BgmTrack::WhatTheHeck,
                        StageId::DownTheTubes => BgmTrack::DownTheTubes,
                        StageId::SnotAProblem => BgmTrack::SnotAProblem,
                        StageId::LevelFive => BgmTrack::LevelFive,
                        StageId::ForPetesSake => BgmTrack::ForPetesSake,
                        StageId::Buttville => BgmTrack::Buttville,
                        StageId::CompostCellar => BgmTrack::CompostCellar,
                        StageId::Garden => BgmTrack::Garden,
                    }
                }),
                GameScreen::Paused | GameScreen::Settings => self.active_bgm,
                GameScreen::LevelClear if stage == StageId::Garden => Some(BgmTrack::Garden),
                GameScreen::Title
                | GameScreen::LevelSelect
                | GameScreen::HighScores
                | GameScreen::Controls
                | GameScreen::LevelClear
                | GameScreen::CampaignClear
                | GameScreen::GameOver => None,
            }
        };

        if desired == self.active_bgm && (desired.is_none() || vol_pct == self.active_bgm_volume) {
            return;
        }

        if let Some(prev) = self.active_bgm {
            let prev_key = track_to_sound_key(prev);
            if let Some(s) = self.sounds.get(&prev_key) {
                stop_sound(s);
            }
        }

        if let Some(next) = desired {
            let next_key = track_to_sound_key(next);
            if let Some(s) = self.sounds.get(&next_key) {
                play_sound(
                    s,
                    PlaySoundParams {
                        looped: true,
                        volume: (vol_pct as f32 / 100.0) * 0.80,
                    },
                );
            }
        }

        self.active_bgm = desired;
        self.active_bgm_volume = vol_pct;
    }
}

fn track_to_sound_key(track: BgmTrack) -> SoundKey {
    match track {
        BgmTrack::NewJunkCity => SoundKey::BgmNewJunkCity,
        BgmTrack::AndyAsteroids => SoundKey::BgmAndyAsteroids,
        BgmTrack::WhatTheHeck => SoundKey::BgmWhatTheHeck,
        BgmTrack::DownTheTubes => SoundKey::BgmDownTheTubes,
        BgmTrack::SnotAProblem => SoundKey::BgmSnotAProblem,
        BgmTrack::LevelFive => SoundKey::BgmLevelFive,
        BgmTrack::ForPetesSake => SoundKey::BgmForPetesSake,
        BgmTrack::Buttville => SoundKey::BgmButtville,
        BgmTrack::CompostCellar => SoundKey::BgmCompostCellar,
        BgmTrack::Garden => SoundKey::BgmGarden,
        BgmTrack::Boss => SoundKey::BgmBoss,
    }
}
