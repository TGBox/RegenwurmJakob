//! Asset manager loading optional local SNES spritesheets & audio with procedural fallbacks.

pub mod atlas;
pub mod procedural_art;
pub mod synth_audio;

use std::collections::HashMap;
use std::path::Path;

use macroquad::audio::{load_sound_from_bytes, play_sound, stop_sound, PlaySoundParams, Sound};
use macroquad::prelude::*;

use crate::game::level::StageId;
use crate::game::{GameEvent, GameScreen};
use atlas::{AtlasConfig, SpriteKey};
use procedural_art::{generate_procedural_sprite, PixelFont};
use synth_audio::{generate_wav, SoundKey};

#[derive(Clone)]
pub struct SpriteDrawable {
    pub texture: Texture2D,
    pub source: Option<Rect>,
}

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
    pub sprites: HashMap<SpriteKey, SpriteDrawable>,
    pub font: PixelFont,
    pub sounds: HashMap<SoundKey, Sound>,
    pub external_sprites_loaded: usize,
    pub external_audio_loaded: usize,
    active_bgm: Option<BgmTrack>,
    active_bgm_volume: u8,
}

impl AssetManager {
    /// Loads sprites (`atlas.cfg` + PNGs), audio (`.wav`/`.ogg`), and procedural fallbacks once at startup.
    pub async fn load() -> Self {
        let mut sprites = HashMap::new();
        let mut external_sprites_loaded = 0usize;

        // 1. Optional external spritesheets via `assets/sprites/atlas.cfg`.
        if let Ok(cfg_text) = std::fs::read_to_string("assets/sprites/atlas.cfg") {
            if let Ok(regions) = AtlasConfig::parse(&cfg_text) {
                let mut sheet_cache: HashMap<(String, Option<[u8; 3]>), Texture2D> = HashMap::new();
                for (key, region) in regions {
                    let cache_key = (region.file.clone(), region.chroma_key);
                    let tex = if let Some(existing) = sheet_cache.get(&cache_key) {
                        Some(existing.clone())
                    } else {
                        let path = Path::new("assets/sprites").join(&region.file);
                        load_png_with_chroma(&path, region.chroma_key).inspect(|t| {
                            sheet_cache.insert(cache_key, t.clone());
                        })
                    };
                    if let Some(texture) = tex {
                        sprites.insert(
                            key,
                            SpriteDrawable {
                                texture,
                                source: Some(Rect::new(
                                    region.x as f32,
                                    region.y as f32,
                                    region.w as f32,
                                    region.h as f32,
                                )),
                            },
                        );
                        external_sprites_loaded += 1;
                    }
                }
            }
        }

        // Fill every missing sprite key with 16-bit procedural pixel art.
        for key in SpriteKey::ALL {
            sprites.entry(key).or_insert_with(|| SpriteDrawable {
                texture: generate_procedural_sprite(key),
                source: None,
            });
        }

        // 2. Load audio (.wav or .ogg in `assets/audio/`), falling back to synthesized WAVs.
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
            sprites,
            font: PixelFont::build(),
            sounds,
            external_sprites_loaded,
            external_audio_loaded,
            active_bgm: None,
            active_bgm_volume: 50,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_sprite(
        &self,
        key: SpriteKey,
        dest_x: f32,
        dest_y: f32,
        dest_w: f32,
        dest_h: f32,
        flip_x: bool,
        tint: Color,
    ) {
        if let Some(drawable) = self.sprites.get(&key) {
            draw_texture_ex(
                &drawable.texture,
                dest_x,
                dest_y,
                tint,
                DrawTextureParams {
                    dest_size: Some(vec2(dest_w, dest_h)),
                    source: drawable.source,
                    flip_x,
                    ..Default::default()
                },
            );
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
                GameEvent::WhipCrack => SoundKey::Whip,
                GameEvent::WhipLatch => SoundKey::WhipLatch,
                GameEvent::Jump => SoundKey::Jump,
                GameEvent::HelicopterLoop => SoundKey::MenuMove,
                GameEvent::TireBounce => SoundKey::TireBounce,
                GameEvent::EnemyHit | GameEvent::BossHit => SoundKey::EnemyHit,
                GameEvent::EnemyDefeated => SoundKey::EnemyDefeat,
                GameEvent::PlayerHurt | GameEvent::PlayerDied => SoundKey::PlayerHurt,
                GameEvent::PickupCollected => SoundKey::Pickup,
                GameEvent::CheckpointActivated => SoundKey::Checkpoint,
                GameEvent::CowLaunched | GameEvent::CowOrbitLanded => SoundKey::CowMoo,
                GameEvent::CompactorSlam => SoundKey::CompactorSlam,
                GameEvent::BossRoar => SoundKey::BossRoar,
                GameEvent::BossDefeated => SoundKey::BossDefeat,
                GameEvent::RocketBoost => SoundKey::RocketBoost,
                GameEvent::FireballFired => SoundKey::Fireball,
                GameEvent::RaceFinished => SoundKey::GroovyFanfare,
                GameEvent::SubBump => SoundKey::SubBump,
                GameEvent::BungeeSnap => SoundKey::BungeeSnap,
                GameEvent::PeterWhipped => SoundKey::PeterWhipped,
                GameEvent::PeterMonster => SoundKey::PeterMonster,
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

fn load_png_with_chroma(path: &Path, chroma_key: Option<[u8; 3]>) -> Option<Texture2D> {
    let bytes = std::fs::read(path).ok()?;
    let mut img = Image::from_file_with_format(&bytes, Some(ImageFormat::Png)).ok()?;
    if let Some([kr, kg, kb]) = chroma_key {
        for px in img.bytes.as_chunks_mut::<4>().0 {
            if px[0] == kr && px[1] == kg && px[2] == kb {
                px[3] = 0;
            }
        }
    }
    let tex = Texture2D::from_image(&img);
    tex.set_filter(FilterMode::Nearest);
    Some(tex)
}
