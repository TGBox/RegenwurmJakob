//! Spritesheet atlas configuration parser (`assets/sprites/atlas.cfg`).

use std::collections::HashMap;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpriteKey {
    JimIdle,
    JimRun1,
    JimRun2,
    JimJump,
    JimFall,
    JimHeli1,
    JimHeli2,
    JimCrouch,
    JimWhip,
    JimHurt,
    Crow1,
    Crow2,
    Dog1,
    Dog2,
    Tire,
    ChuckIdle,
    ChuckMouth,
    ChuckSlam,
    Cow,
    Fridge,
    Hook,
    Atom,
    SuperAtom,
    PlasmaCell,
    MegaPack,
    ExtraLife,
    CheckpointOff,
    CheckpointOn,
}

impl SpriteKey {
    pub const ALL: [SpriteKey; 28] = [
        SpriteKey::JimIdle,
        SpriteKey::JimRun1,
        SpriteKey::JimRun2,
        SpriteKey::JimJump,
        SpriteKey::JimFall,
        SpriteKey::JimHeli1,
        SpriteKey::JimHeli2,
        SpriteKey::JimCrouch,
        SpriteKey::JimWhip,
        SpriteKey::JimHurt,
        SpriteKey::Crow1,
        SpriteKey::Crow2,
        SpriteKey::Dog1,
        SpriteKey::Dog2,
        SpriteKey::Tire,
        SpriteKey::ChuckIdle,
        SpriteKey::ChuckMouth,
        SpriteKey::ChuckSlam,
        SpriteKey::Cow,
        SpriteKey::Fridge,
        SpriteKey::Hook,
        SpriteKey::Atom,
        SpriteKey::SuperAtom,
        SpriteKey::PlasmaCell,
        SpriteKey::MegaPack,
        SpriteKey::ExtraLife,
        SpriteKey::CheckpointOff,
        SpriteKey::CheckpointOn,
    ];

    pub fn from_key_str(s: &str) -> Option<Self> {
        match s.trim() {
            "jim_idle_0" => Some(Self::JimIdle),
            "jim_run_0" => Some(Self::JimRun1),
            "jim_run_1" => Some(Self::JimRun2),
            "jim_jump" => Some(Self::JimJump),
            "jim_fall" => Some(Self::JimFall),
            "jim_heli_0" => Some(Self::JimHeli1),
            "jim_heli_1" => Some(Self::JimHeli2),
            "jim_crouch" => Some(Self::JimCrouch),
            "jim_whip" => Some(Self::JimWhip),
            "jim_hurt" => Some(Self::JimHurt),
            "crow_fly_0" => Some(Self::Crow1),
            "crow_fly_1" => Some(Self::Crow2),
            "dog_run_0" => Some(Self::Dog1),
            "dog_run_1" => Some(Self::Dog2),
            "tire" => Some(Self::Tire),
            "chuck_idle" => Some(Self::ChuckIdle),
            "chuck_mouth" => Some(Self::ChuckMouth),
            "chuck_slam" => Some(Self::ChuckSlam),
            "cow_idle" => Some(Self::Cow),
            "fridge" => Some(Self::Fridge),
            "hook" => Some(Self::Hook),
            "atom" => Some(Self::Atom),
            "super_atom" => Some(Self::SuperAtom),
            "plasma_cell" => Some(Self::PlasmaCell),
            "mega_pack" => Some(Self::MegaPack),
            "extra_life" => Some(Self::ExtraLife),
            "checkpoint_0" => Some(Self::CheckpointOff),
            "checkpoint_1" => Some(Self::CheckpointOn),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpriteRegion {
    pub file: String,
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    pub chroma_key: Option<[u8; 3]>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum AtlasError {
    #[error("Zeile {line}: Ungültige Syntax (erwartet `key = file, x, y, w, h[, #RRGGBB]`)")]
    InvalidSyntax { line: usize },
    #[error("Zeile {line}: Unbekannter Sprite-Schlüssel `{key}`")]
    UnknownSpriteKey { line: usize, key: String },
    #[error("Zeile {line}: Ungültige Zahl in den Koordinaten")]
    InvalidCoordinate { line: usize },
    #[error("Zeile {line}: Breite/Höhe muss größer als 0 sein")]
    ZeroDimensions { line: usize },
    #[error("Zeile {line}: Ungültiger Chroma-Key `{value}` (erwartet `#RRGGBB`)")]
    InvalidChromaKey { line: usize, value: String },
}

pub struct AtlasConfig;

impl AtlasConfig {
    /// Parses an `atlas.cfg` file into a map of `SpriteKey -> SpriteRegion`.
    pub fn parse(content: &str) -> Result<HashMap<SpriteKey, SpriteRegion>, AtlasError> {
        let mut entries = HashMap::new();
        for (idx, raw_line) in content.lines().enumerate() {
            let line_no = idx + 1;
            let trimmed = raw_line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let Some((raw_key, raw_rhs)) = trimmed.split_once('=') else {
                return Err(AtlasError::InvalidSyntax { line: line_no });
            };
            let key_str = raw_key.trim();
            let Some(sprite_key) = SpriteKey::from_key_str(key_str) else {
                return Err(AtlasError::UnknownSpriteKey {
                    line: line_no,
                    key: key_str.to_owned(),
                });
            };

            let parts: Vec<&str> = raw_rhs.split(',').map(|p| p.trim()).collect();
            if parts.len() != 5 && parts.len() != 6 {
                return Err(AtlasError::InvalidSyntax { line: line_no });
            }
            let file = parts[0].to_owned();
            if file.is_empty() {
                return Err(AtlasError::InvalidSyntax { line: line_no });
            }

            let x = parts[1]
                .parse::<u32>()
                .map_err(|_| AtlasError::InvalidCoordinate { line: line_no })?;
            let y = parts[2]
                .parse::<u32>()
                .map_err(|_| AtlasError::InvalidCoordinate { line: line_no })?;
            let w = parts[3]
                .parse::<u32>()
                .map_err(|_| AtlasError::InvalidCoordinate { line: line_no })?;
            let h = parts[4]
                .parse::<u32>()
                .map_err(|_| AtlasError::InvalidCoordinate { line: line_no })?;
            if w == 0 || h == 0 {
                return Err(AtlasError::ZeroDimensions { line: line_no });
            }

            let chroma_key = if parts.len() == 6 {
                Some(parse_hex_rgb(parts[5], line_no)?)
            } else {
                None
            };

            entries.insert(
                sprite_key,
                SpriteRegion {
                    file,
                    x,
                    y,
                    w,
                    h,
                    chroma_key,
                },
            );
        }
        Ok(entries)
    }
}

fn parse_hex_rgb(raw: &str, line: usize) -> Result<[u8; 3], AtlasError> {
    let hex = raw.strip_prefix('#').unwrap_or(raw);
    if hex.len() != 6 {
        return Err(AtlasError::InvalidChromaKey {
            line,
            value: raw.to_owned(),
        });
    }
    let r = u8::from_str_radix(&hex[0..2], 16).map_err(|_| AtlasError::InvalidChromaKey {
        line,
        value: raw.to_owned(),
    })?;
    let g = u8::from_str_radix(&hex[2..4], 16).map_err(|_| AtlasError::InvalidChromaKey {
        line,
        value: raw.to_owned(),
    })?;
    let b = u8::from_str_radix(&hex[4..6], 16).map_err(|_| AtlasError::InvalidChromaKey {
        line,
        value: raw.to_owned(),
    })?;
    Ok([r, g, b])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_valid_atlas_with_comments_and_chroma_key() {
        let cfg = r#"
            # Comment line
            jim_idle_0 = jim_sheet.png, 4, 8, 40, 48, #FF00FF
            crow_fly_0 = enemies.png, 0, 16, 32, 28
        "#;
        let map = AtlasConfig::parse(cfg).expect("valid atlas should parse");
        assert_eq!(map.len(), 2);
        assert_eq!(
            map[&SpriteKey::JimIdle],
            SpriteRegion {
                file: "jim_sheet.png".to_owned(),
                x: 4,
                y: 8,
                w: 40,
                h: 48,
                chroma_key: Some([255, 0, 255]),
            }
        );
        assert_eq!(map[&SpriteKey::Crow1].chroma_key, None);
    }

    #[test]
    fn test_parse_errors_are_reported_cleanly() {
        assert!(matches!(
            AtlasConfig::parse("unknown_key = sheet.png, 0, 0, 10, 10"),
            Err(AtlasError::UnknownSpriteKey { line: 1, .. })
        ));
        assert!(matches!(
            AtlasConfig::parse("jim_idle_0 = sheet.png, 0, 0, 0, 10"),
            Err(AtlasError::ZeroDimensions { line: 1 })
        ));
        assert!(matches!(
            AtlasConfig::parse("jim_idle_0 = sheet.png, 0, 0, 10, 10, #ZZZZZZ"),
            Err(AtlasError::InvalidChromaKey { line: 1, .. })
        ));
    }
}
