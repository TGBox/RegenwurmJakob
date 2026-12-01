//! Spritesheet atlas configuration parser (`assets/sprites/atlas.cfg`)
//! supporting both exact pixel rects and `grid(...)` cell slicing.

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
    // Level 2 (What the Heck?) & Andy Asteroids!
    Snowman,
    DemonImp1,
    DemonImp2,
    EvilCatIdle,
    EvilCatAttack,
    EvilCatLeap,
    RocketJim,
    PsyCrowShip,
    Asteroid,
    BoostRing,
    HellBell,
    // Level 3 (Down the Tubes) & Level 4 (Snot a Problem)
    Submarine,
    TubeFish1,
    TubeFish2,
    MechaCatIdle,
    MechaCatAttack,
    GoldfishBob,
    AirStation,
    MajorMucus,
    SlimeMonster,
    // Level 5, For Pete's Sake! (Level 6) & Buttville (Level 7)
    HamsterMount,
    LabMutant,
    Eyeball,
    ProfessorChicken,
    PeterPuppy,
    PeterMonster,
    DogHouse,
    HiveWasp,
    QueenSlug,
    PrincessWhatsHerName,
}

impl SpriteKey {
    pub const ALL: [SpriteKey; 58] = [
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
        SpriteKey::Snowman,
        SpriteKey::DemonImp1,
        SpriteKey::DemonImp2,
        SpriteKey::EvilCatIdle,
        SpriteKey::EvilCatAttack,
        SpriteKey::EvilCatLeap,
        SpriteKey::RocketJim,
        SpriteKey::PsyCrowShip,
        SpriteKey::Asteroid,
        SpriteKey::BoostRing,
        SpriteKey::HellBell,
        SpriteKey::Submarine,
        SpriteKey::TubeFish1,
        SpriteKey::TubeFish2,
        SpriteKey::MechaCatIdle,
        SpriteKey::MechaCatAttack,
        SpriteKey::GoldfishBob,
        SpriteKey::AirStation,
        SpriteKey::MajorMucus,
        SpriteKey::SlimeMonster,
        SpriteKey::HamsterMount,
        SpriteKey::LabMutant,
        SpriteKey::Eyeball,
        SpriteKey::ProfessorChicken,
        SpriteKey::PeterPuppy,
        SpriteKey::PeterMonster,
        SpriteKey::DogHouse,
        SpriteKey::HiveWasp,
        SpriteKey::QueenSlug,
        SpriteKey::PrincessWhatsHerName,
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
            "snowman" => Some(Self::Snowman),
            "demon_imp_0" => Some(Self::DemonImp1),
            "demon_imp_1" => Some(Self::DemonImp2),
            "evil_cat_idle" => Some(Self::EvilCatIdle),
            "evil_cat_attack" => Some(Self::EvilCatAttack),
            "evil_cat_leap" => Some(Self::EvilCatLeap),
            "rocket_jim" => Some(Self::RocketJim),
            "psycrow_ship" => Some(Self::PsyCrowShip),
            "asteroid" => Some(Self::Asteroid),
            "boost_ring" => Some(Self::BoostRing),
            "hell_bell" => Some(Self::HellBell),
            "submarine" => Some(Self::Submarine),
            "tube_fish_0" => Some(Self::TubeFish1),
            "tube_fish_1" => Some(Self::TubeFish2),
            "mecha_cat_idle" => Some(Self::MechaCatIdle),
            "mecha_cat_attack" => Some(Self::MechaCatAttack),
            "goldfish_bob" => Some(Self::GoldfishBob),
            "air_station" => Some(Self::AirStation),
            "major_mucus" => Some(Self::MajorMucus),
            "slime_monster" => Some(Self::SlimeMonster),
            "hamster_mount" => Some(Self::HamsterMount),
            "lab_mutant" => Some(Self::LabMutant),
            "eyeball" => Some(Self::Eyeball),
            "professor_chicken" => Some(Self::ProfessorChicken),
            "peter_puppy" => Some(Self::PeterPuppy),
            "peter_monster" => Some(Self::PeterMonster),
            "dog_house" => Some(Self::DogHouse),
            "hive_wasp" => Some(Self::HiveWasp),
            "queen_slug" => Some(Self::QueenSlug),
            "princess_whats_her_name" => Some(Self::PrincessWhatsHerName),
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
    #[error("Zeile {line}: Ungültige Syntax (erwartet `key = file, x, y, w, h[, #RRGGBB]` oder `grid(...)`)")]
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

            let rhs = raw_rhs.trim();
            let region =
                if let Some(inner) = rhs.strip_prefix("grid(").and_then(|s| s.strip_suffix(')')) {
                    parse_grid_region(inner, line_no)?
                } else {
                    parse_rect_region(rhs, line_no)?
                };

            entries.insert(sprite_key, region);
        }
        Ok(entries)
    }
}

fn parse_rect_region(rhs: &str, line_no: usize) -> Result<SpriteRegion, AtlasError> {
    let parts: Vec<&str> = rhs.split(',').map(|p| p.trim()).collect();
    if parts.len() != 5 && parts.len() != 6 {
        return Err(AtlasError::InvalidSyntax { line: line_no });
    }
    let file = parts[0].to_owned();
    if file.is_empty() {
        return Err(AtlasError::InvalidSyntax { line: line_no });
    }

    let x = parse_u32(parts[1], line_no)?;
    let y = parse_u32(parts[2], line_no)?;
    let w = parse_u32(parts[3], line_no)?;
    let h = parse_u32(parts[4], line_no)?;
    if w == 0 || h == 0 {
        return Err(AtlasError::ZeroDimensions { line: line_no });
    }

    let chroma_key = if parts.len() == 6 {
        Some(parse_hex_rgb(parts[5], line_no)?)
    } else {
        None
    };

    Ok(SpriteRegion {
        file,
        x,
        y,
        w,
        h,
        chroma_key,
    })
}

/// Parses `sheet.png, col, row, cell_w, cell_h[, pad_x, pad_y][, #RRGGBB]`.
fn parse_grid_region(inner: &str, line_no: usize) -> Result<SpriteRegion, AtlasError> {
    let parts: Vec<&str> = inner.split(',').map(|p| p.trim()).collect();
    if !(5..=8).contains(&parts.len()) {
        return Err(AtlasError::InvalidSyntax { line: line_no });
    }
    let file = parts[0].to_owned();
    if file.is_empty() {
        return Err(AtlasError::InvalidSyntax { line: line_no });
    }

    let col = parse_u32(parts[1], line_no)?;
    let row = parse_u32(parts[2], line_no)?;
    let cell_w = parse_u32(parts[3], line_no)?;
    let cell_h = parse_u32(parts[4], line_no)?;
    if cell_w == 0 || cell_h == 0 {
        return Err(AtlasError::ZeroDimensions { line: line_no });
    }

    let (pad_x, pad_y, chroma_key) = match parts.len() {
        5 => (0, 0, None),
        6 => {
            if parts[5].starts_with('#') {
                (0, 0, Some(parse_hex_rgb(parts[5], line_no)?))
            } else {
                return Err(AtlasError::InvalidSyntax { line: line_no });
            }
        }
        7 => (
            parse_u32(parts[5], line_no)?,
            parse_u32(parts[6], line_no)?,
            None,
        ),
        8 => (
            parse_u32(parts[5], line_no)?,
            parse_u32(parts[6], line_no)?,
            Some(parse_hex_rgb(parts[7], line_no)?),
        ),
        _ => return Err(AtlasError::InvalidSyntax { line: line_no }),
    };

    let x = col
        .checked_mul(cell_w + pad_x)
        .ok_or(AtlasError::InvalidCoordinate { line: line_no })?;
    let y = row
        .checked_mul(cell_h + pad_y)
        .ok_or(AtlasError::InvalidCoordinate { line: line_no })?;

    Ok(SpriteRegion {
        file,
        x,
        y,
        w: cell_w,
        h: cell_h,
        chroma_key,
    })
}

fn parse_u32(raw: &str, line: usize) -> Result<u32, AtlasError> {
    raw.parse::<u32>()
        .map_err(|_| AtlasError::InvalidCoordinate { line })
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
    fn test_parse_grid_slice_syntax_with_and_without_padding() {
        let cfg = r#"
            jim_run_0   = grid(jim_grid.png, 2, 1, 48, 48)
            demon_imp_0 = grid(hell.png, 3, 2, 32, 28, 2, 4, #00FF00)
            evil_cat_idle = grid(cat.png, 1, 0, 76, 84, #FF00FF)
        "#;
        let map = AtlasConfig::parse(cfg).expect("grid atlas should parse");
        assert_eq!(
            map[&SpriteKey::JimRun1],
            SpriteRegion {
                file: "jim_grid.png".to_owned(),
                x: 96,
                y: 48,
                w: 48,
                h: 48,
                chroma_key: None,
            }
        );
        assert_eq!(
            map[&SpriteKey::DemonImp1],
            SpriteRegion {
                file: "hell.png".to_owned(),
                x: 3 * 34,
                y: 2 * 32,
                w: 32,
                h: 28,
                chroma_key: Some([0, 255, 0]),
            }
        );
        assert_eq!(
            map[&SpriteKey::EvilCatIdle],
            SpriteRegion {
                file: "cat.png".to_owned(),
                x: 76,
                y: 0,
                w: 76,
                h: 84,
                chroma_key: Some([255, 0, 255]),
            }
        );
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
        assert!(matches!(
            AtlasConfig::parse("jim_idle_0 = grid(sheet.png, 0, 0, 0, 48)"),
            Err(AtlasError::ZeroDimensions { line: 1 })
        ));
        assert!(matches!(
            AtlasConfig::parse("jim_idle_0 = grid(sheet.png, 0, 0, 48, 48, 4)"),
            Err(AtlasError::InvalidSyntax { line: 1 })
        ));
    }
}
