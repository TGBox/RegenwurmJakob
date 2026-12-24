//! Original animated sprite sheets, drawn by `tools/make_sprites.py` and embedded in the binary.
//!
//! Every sheet is one row of equally wide frames.

use std::collections::HashMap;

use macroquad::prelude::*;

/// Look of a level: every skin has its own backdrop, ground and decoration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Skin {
    Schrott,
    Amt,
    Rohr,
    Suppe,
    Planet,
    Ohr,
    Keller,
}

impl Skin {
    pub const ALL: [Skin; 7] = [
        Skin::Schrott,
        Skin::Amt,
        Skin::Rohr,
        Skin::Suppe,
        Skin::Planet,
        Skin::Ohr,
        Skin::Keller,
    ];

    /// Number of decoration kinds in the skin's sheet.
    pub fn decor_kinds(self) -> u32 {
        if self == Skin::Schrott {
            8
        } else {
            5
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sheet {
    Hero,
    HeroHead,
    Neck,
    HeroSpout,
    HeroBarrow,
    BossHorst,
    Props,
    Dentures,
    GnomeGold,
    Lids,
    Tongue,
    Jelly,
    Trumpet,
    BossShots,
    Paternoster,
    Leaf,
    Pipes,
    Toilet,
    Mallet,
    Traps,
    TrapTiles,
    Planks,
    Pools,
    Mobs,
    MobActs,
    BossLocher,
    BossQuietsch,
    BossSuppe,
    BossSchmalz,
    BossKnoll,
    Special,
    Effects,
    Logo,
    GardenSoil,
    GardenLoose,
    GardenCrust,
    GardenWater,
    GardenBouncer,
    GardenBlower,
    GardenWall,
    GardenCeiling,
    GardenParts,
    GardenGate,
    GardenGrass,
    GardenCave,
    GardenMeadow,
    GardenMobs,
    GardenMole,
    GardenWorm,
    Tunnel,
    Cards,
    Sepp,
    Far(Skin),
    Sky(Skin),
    Mid(Skin),
    Top(Skin),
    Deep(Skin),
    Side(Skin),
    Cube(Skin),
    Ledge(Skin),
    Decor(Skin),
}

macro_rules! sheet_png {
    ($name:literal) => {
        include_bytes!(concat!("../../assets/sheets/", $name, ".png"))
    };
}

macro_rules! skin_png {
    ($skin:expr, $part:literal) => {
        match $skin {
            Skin::Schrott => include_bytes!(concat!("../../assets/sheets/schrott_", $part, ".png")),
            Skin::Amt => include_bytes!(concat!("../../assets/sheets/amt_", $part, ".png")),
            Skin::Rohr => include_bytes!(concat!("../../assets/sheets/rohr_", $part, ".png")),
            Skin::Suppe => include_bytes!(concat!("../../assets/sheets/suppe_", $part, ".png")),
            Skin::Planet => include_bytes!(concat!("../../assets/sheets/planet_", $part, ".png")),
            Skin::Ohr => include_bytes!(concat!("../../assets/sheets/ohr_", $part, ".png")),
            Skin::Keller => include_bytes!(concat!("../../assets/sheets/keller_", $part, ".png")),
        }
    };
}

impl Sheet {
    const SHARED: [Sheet; 52] = [
        Sheet::GnomeGold,
        Sheet::Lids,
        Sheet::Dentures,
        Sheet::Hero,
        Sheet::HeroHead,
        Sheet::Neck,
        Sheet::HeroSpout,
        Sheet::HeroBarrow,
        Sheet::BossHorst,
        Sheet::Props,
        Sheet::Tongue,
        Sheet::Jelly,
        Sheet::Trumpet,
        Sheet::BossShots,
        Sheet::Paternoster,
        Sheet::Leaf,
        Sheet::Pipes,
        Sheet::Toilet,
        Sheet::Mallet,
        Sheet::Traps,
        Sheet::TrapTiles,
        Sheet::Planks,
        Sheet::Pools,
        Sheet::Mobs,
        Sheet::MobActs,
        Sheet::BossLocher,
        Sheet::BossQuietsch,
        Sheet::BossSuppe,
        Sheet::BossSchmalz,
        Sheet::BossKnoll,
        Sheet::Special,
        Sheet::Effects,
        Sheet::Logo,
        Sheet::GardenSoil,
        Sheet::GardenLoose,
        Sheet::GardenCrust,
        Sheet::GardenWater,
        Sheet::GardenBouncer,
        Sheet::GardenBlower,
        Sheet::GardenWall,
        Sheet::GardenCeiling,
        Sheet::GardenParts,
        Sheet::GardenGate,
        Sheet::GardenGrass,
        Sheet::GardenCave,
        Sheet::GardenMeadow,
        Sheet::GardenMobs,
        Sheet::GardenMole,
        Sheet::GardenWorm,
        Sheet::Tunnel,
        Sheet::Cards,
        Sheet::Sepp,
    ];

    pub fn all() -> impl Iterator<Item = Sheet> {
        let skinned = Skin::ALL.into_iter().flat_map(|skin| {
            [
                Sheet::Far(skin),
                Sheet::Sky(skin),
                Sheet::Mid(skin),
                Sheet::Top(skin),
                Sheet::Deep(skin),
                Sheet::Side(skin),
                Sheet::Cube(skin),
                Sheet::Ledge(skin),
                Sheet::Decor(skin),
            ]
        });
        Self::SHARED.into_iter().chain(skinned)
    }

    /// Embedded PNG and the number of animation frames in it.
    fn source(self) -> (&'static [u8], u32) {
        match self {
            Sheet::Hero => (sheet_png!("hero"), 43),
            Sheet::HeroHead => (sheet_png!("hero_head"), 6),
            Sheet::Neck => (sheet_png!("neck"), 1),
            Sheet::HeroSpout => (sheet_png!("hero_spout"), 5),
            Sheet::HeroBarrow => (sheet_png!("hero_barrow"), 4),
            Sheet::BossHorst => (sheet_png!("boss_horst"), 41),
            Sheet::Props => (sheet_png!("props"), 16),
            Sheet::Tongue => (sheet_png!("tongue"), 4),
            Sheet::GnomeGold => (sheet_png!("gnome_gold"), 8),
            Sheet::Lids => (sheet_png!("lids"), 3),
            Sheet::Dentures => (sheet_png!("dentures"), 6),
            Sheet::Jelly => (sheet_png!("jelly"), 4),
            Sheet::Trumpet => (sheet_png!("trumpet"), 9),
            Sheet::BossShots => (sheet_png!("boss_shots"), 8),
            Sheet::Paternoster => (sheet_png!("paternoster"), 4),
            Sheet::Leaf => (sheet_png!("leaf"), 2),
            Sheet::Pipes => (sheet_png!("pipes"), 10),
            Sheet::Toilet => (sheet_png!("toilet"), 2),
            Sheet::Mallet => (sheet_png!("mallet"), 2),
            Sheet::Traps => (sheet_png!("traps"), 12),
            Sheet::TrapTiles => (sheet_png!("trap_tiles"), 2),
            Sheet::Planks => (sheet_png!("planks"), 5),
            Sheet::Pools => (sheet_png!("pools"), 32),
            Sheet::MobActs => (sheet_png!("mob_acts"), 48),
            Sheet::Mobs => (sheet_png!("mobs"), 96),
            Sheet::BossLocher => (sheet_png!("boss_locher"), 26),
            Sheet::BossQuietsch => (sheet_png!("boss_quietsch"), 26),
            Sheet::BossSuppe => (sheet_png!("boss_suppe"), 26),
            Sheet::BossSchmalz => (sheet_png!("boss_schmalz"), 26),
            Sheet::BossKnoll => (sheet_png!("boss_knoll"), 26),
            Sheet::Special => (sheet_png!("special"), 31),
            Sheet::Effects => (sheet_png!("effects"), 36),
            Sheet::Logo => (sheet_png!("logo"), 1),
            Sheet::GardenSoil => (sheet_png!("garden_soil"), 1),
            Sheet::GardenLoose => (sheet_png!("garden_loose"), 1),
            Sheet::GardenCrust => (sheet_png!("garden_crust"), 1),
            Sheet::GardenWater => (sheet_png!("garden_water"), 8),
            Sheet::GardenBouncer => (sheet_png!("garden_bouncer"), 2),
            Sheet::GardenBlower => (sheet_png!("garden_blower"), 4),
            Sheet::GardenWall => (sheet_png!("garden_wall"), 8),
            Sheet::GardenCeiling => (sheet_png!("garden_ceiling"), 1),
            Sheet::GardenParts => (sheet_png!("garden_parts"), 15),
            Sheet::GardenGate => (sheet_png!("garden_gate"), 2),
            Sheet::GardenGrass => (sheet_png!("garden_grass"), 1),
            Sheet::GardenCave => (sheet_png!("garden_cave"), 1),
            Sheet::GardenMeadow => (sheet_png!("garden_meadow"), 1),
            Sheet::GardenMobs => (sheet_png!("garden_mobs"), 14),
            Sheet::GardenMole => (sheet_png!("garden_mole"), 8),
            Sheet::GardenWorm => (sheet_png!("garden_worm"), 4),
            Sheet::Tunnel => (sheet_png!("tunnel"), 1),
            Sheet::Cards => (sheet_png!("cards"), 10),
            Sheet::Sepp => (sheet_png!("sepp"), 8),
            Sheet::Far(skin) => (skin_png!(skin, "far"), 1),
            Sheet::Sky(skin) => (skin_png!(skin, "sky"), 8),
            Sheet::Mid(skin) => (skin_png!(skin, "mid"), 1),
            Sheet::Top(skin) => (skin_png!(skin, "top"), 1),
            Sheet::Deep(skin) => (skin_png!(skin, "deep"), 1),
            Sheet::Side(skin) => (skin_png!(skin, "side"), 1),
            Sheet::Cube(skin) => (skin_png!(skin, "cube"), 1),
            Sheet::Ledge(skin) => (skin_png!(skin, "ledge"), 1),
            Sheet::Decor(skin) => (skin_png!(skin, "decor"), skin.decor_kinds() * 8),
        }
    }
}

struct SheetTexture {
    texture: Texture2D,
    frame_w: f32,
    frame_h: f32,
    frames: u32,
}

/// How a frame is placed; the default draws it unrotated at its natural size.
#[derive(Debug, Clone, Copy)]
pub struct Pose {
    pub flip: bool,
    pub scale: (f32, f32),
    pub rotation: f32,
    pub tint: Color,
}

impl Default for Pose {
    fn default() -> Self {
        Self {
            flip: false,
            scale: (1.0, 1.0),
            rotation: 0.0,
            tint: WHITE,
        }
    }
}

pub struct SheetSet {
    textures: HashMap<Sheet, SheetTexture>,
}

impl SheetSet {
    pub fn load() -> Self {
        let mut textures = HashMap::new();
        for sheet in Sheet::all() {
            let (bytes, frames) = sheet.source();
            let Ok(image) = Image::from_file_with_format(bytes, Some(ImageFormat::Png)) else {
                continue;
            };
            let texture = Texture2D::from_image(&image);
            texture.set_filter(FilterMode::Nearest);
            let entry = SheetTexture {
                frame_w: texture.width() / frames as f32,
                frame_h: texture.height(),
                texture,
                frames,
            };
            textures.insert(sheet, entry);
        }
        Self { textures }
    }

    /// Draws a frame so that its `anchor` (in sheet pixels) lands on `at`.
    /// Mirrored frames mirror their anchor as well.
    pub fn draw(&self, sheet: Sheet, frame: u32, at: Vec2, anchor: Vec2, pose: Pose) {
        let Some(s) = self.textures.get(&sheet) else {
            return;
        };
        let (sx, sy) = pose.scale;
        let anchor_x = if pose.flip {
            s.frame_w - anchor.x
        } else {
            anchor.x
        };
        // The tiny inset keeps scaled drawing from sampling the neighbouring frame.
        const INSET: f32 = 0.02;
        draw_texture_ex(
            &s.texture,
            at.x - anchor_x * sx,
            at.y - anchor.y * sy,
            pose.tint,
            DrawTextureParams {
                dest_size: Some(vec2(s.frame_w * sx, s.frame_h * sy)),
                source: Some(Rect::new(
                    (frame % s.frames) as f32 * s.frame_w + INSET,
                    INSET,
                    s.frame_w - 2.0 * INSET,
                    s.frame_h - 2.0 * INSET,
                )),
                flip_x: pose.flip,
                rotation: pose.rotation,
                pivot: (pose.rotation != 0.0).then_some(at),
                ..Default::default()
            },
        );
    }

    /// Texture of a sheet, for meshes that bend it.
    pub fn texture(&self, sheet: Sheet) -> Option<&Texture2D> {
        self.textures.get(&sheet).map(|s| &s.texture)
    }

    /// Fills a rectangle with a repeating frame. The pattern starts at the top of the area and is
    /// fixed to world coordinates horizontally.
    pub fn fill(&self, sheet: Sheet, frame: u32, area: Rect, tint: Color) {
        self.fill_from(sheet, frame, area, area.y, tint);
    }

    /// Like `fill`, but the pattern starts at `top`, so that neighbouring areas fit together.
    pub fn fill_from(&self, sheet: Sheet, frame: u32, area: Rect, top: f32, tint: Color) {
        let Some(s) = self.textures.get(&sheet) else {
            return;
        };
        let (fw, fh) = (s.frame_w, s.frame_h);
        let mut y = area.y;
        while y < area.bottom() - 0.01 {
            let skip = (y - top).rem_euclid(fh);
            let h = (fh - skip).min(area.bottom() - y).max(0.01);
            let mut x = area.x;
            while x < area.right() - 0.01 {
                let offset = x.rem_euclid(fw);
                let w = (fw - offset).min(area.right() - x).max(0.01);
                draw_texture_ex(
                    &s.texture,
                    x,
                    y,
                    tint,
                    DrawTextureParams {
                        dest_size: Some(vec2(w, h)),
                        source: Some(Rect::new(
                            (frame % s.frames) as f32 * fw + offset + 0.01,
                            skip + 0.01,
                            (w - 0.02).max(0.01),
                            (h - 0.02).max(0.01),
                        )),
                        ..Default::default()
                    },
                );
                x += w;
            }
            y += h;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sheets_decode_and_divide_into_whole_frames() {
        for sheet in Sheet::all() {
            let (bytes, frames) = sheet.source();
            let image = Image::from_file_with_format(bytes, Some(ImageFormat::Png))
                .unwrap_or_else(|e| panic!("{sheet:?}: {e}"));
            assert_eq!(image.width as u32 % frames, 0, "{sheet:?}");
            // Older graphics chips refuse wider textures.
            assert!(image.width <= 8192, "{sheet:?}: {}", image.width);
        }
    }
}
