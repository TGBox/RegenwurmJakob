//! Level geometry across New Junk City, What the Heck?, Down the Tubes, Level 5,
//! For Pete's Sake!, and Buttville.

use super::boss::ChuckBoss;
use super::entities::{
    AirStation, Checkpoint, Compactor, CowCatapult, Enemy, EnemyKind, FlushPipe, HamsterMount,
    MovingPlatform, Pickup, PickupKind, SubmarineDock, TireStack, Trumpet, WhipHook,
};
use super::math::{Rect, Vec2};

mod buttville;
mod compost_cellar;
mod down_the_tubes;
mod for_petes_sake;
mod level_five;
mod new_junk_city;
mod upper_paths;
mod what_the_heck;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StageId {
    NewJunkCity,
    AndyAsteroids,
    WhatTheHeck,
    DownTheTubes,
    SnotAProblem,
    LevelFive,
    ForPetesSake,
    Buttville,
    /// Original bonus stage, unlocked from the level select.
    CompostCellar,
    /// Original puzzle game with its own rules, see `game::garden`.
    Garden,
}

impl StageId {
    pub const ALL: [StageId; 10] = [
        StageId::NewJunkCity,
        StageId::AndyAsteroids,
        StageId::WhatTheHeck,
        StageId::DownTheTubes,
        StageId::SnotAProblem,
        StageId::LevelFive,
        StageId::ForPetesSake,
        StageId::Buttville,
        StageId::CompostCellar,
        StageId::Garden,
    ];

    pub fn index(self) -> usize {
        match self {
            StageId::NewJunkCity => 0,
            StageId::AndyAsteroids => 1,
            StageId::WhatTheHeck => 2,
            StageId::DownTheTubes => 3,
            StageId::SnotAProblem => 4,
            StageId::LevelFive => 5,
            StageId::ForPetesSake => 6,
            StageId::Buttville => 7,
            StageId::CompostCellar => 8,
            StageId::Garden => 9,
        }
    }

    pub fn title_de(self) -> &'static str {
        match self {
            StageId::NewJunkCity => "LEVEL 1: SCHROTTOPIA",
            StageId::AndyAsteroids => "BONUS: SCHUBKARREN-RALLYE",
            StageId::WhatTheHeck => "LEVEL 2: AMT DES GRAUENS",
            StageId::DownTheTubes => "LEVEL 3: ROHRBRUCH",
            StageId::SnotAProblem => "LEVEL 4: SCHNODDER-DUELL",
            StageId::LevelFive => "LEVEL 5: SUPPENLABOR",
            StageId::ForPetesSake => "LEVEL 6: GASSI MIT KNÖDEL",
            StageId::Buttville => "LEVEL 7: OHRWURMHAUSEN (FINALE)",
            StageId::CompostCellar => "BONUS: DER KOMPOSTKELLER",
            StageId::Garden => "NEU: JAKOBS GARTEN",
        }
    }

    /// Line below the name on the sign at the start of a stage.
    pub fn motto(self) -> &'static str {
        match self {
            StageId::NewJunkCity => "HIER LANDET, WAS KEINER MEHR WILL. AUCH DU.",
            StageId::AndyAsteroids => "DER TOASTER HAT VORFAHRT.",
            StageId::WhatTheHeck => "BITTE EINSTEIGEN. AUSSTIEG AUF EIGENE GEFAHR.",
            StageId::DownTheTubes => "SPRING REIN. DER REST ERGIBT SICH.",
            StageId::SnotAProblem => "WER RUNTERFÄLLT, WIRD GEKAUT.",
            StageId::LevelFive => "TAGESGERICHT: DU.",
            StageId::ForPetesSake => "KOPF BENUTZEN, BEVOR ER FÄLLT.",
            StageId::Buttville => "LAUTER! SIE HÖREN ALLES.",
            StageId::CompostCellar => "NICHT STEHEN BLEIBEN. ES ZIEHT RUNTER.",
            StageId::Garden => "",
        }
    }

    pub fn next(self) -> Option<Self> {
        match self {
            StageId::NewJunkCity => Some(StageId::AndyAsteroids),
            StageId::AndyAsteroids => Some(StageId::WhatTheHeck),
            StageId::WhatTheHeck => Some(StageId::DownTheTubes),
            StageId::DownTheTubes => Some(StageId::SnotAProblem),
            StageId::SnotAProblem => Some(StageId::LevelFive),
            StageId::LevelFive => Some(StageId::ForPetesSake),
            StageId::ForPetesSake => Some(StageId::Buttville),
            StageId::Buttville | StageId::CompostCellar | StageId::Garden => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StageTheme {
    Junkyard,
    Hell,
    Underwater,
    Laboratory,
    PlanetSurface,
    Buttville,
    CompostCellar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlatformKind {
    Solid,
    OneWay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlatformStyle {
    ScrapGround,
    SteelGirder,
    CarPile,
    Conveyor,
    BossFloor,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Platform {
    pub rect: Rect,
    pub kind: PlatformKind,
    pub style: PlatformStyle,
}

impl Platform {
    pub fn solid(x: f32, y: f32, w: f32, h: f32, style: PlatformStyle) -> Self {
        Self {
            rect: Rect::new(x, y, w, h),
            kind: PlatformKind::Solid,
            style,
        }
    }

    pub fn one_way(x: f32, y: f32, w: f32, h: f32, style: PlatformStyle) -> Self {
        Self {
            rect: Rect::new(x, y, w, h),
            kind: PlatformKind::OneWay,
            style,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HazardKind {
    ElectricScrap,
    ToxicOil,
    Lava,
    UnderwaterMine,
    AcidVat,
    MeteorCrater,
    HiveThorns,
    /// Bubbling rot sludge at the bottom of the compost cellar.
    RotSludge,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HazardZone {
    pub rect: Rect,
    pub kind: HazardKind,
    pub damage: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LevelData {
    pub theme: StageTheme,
    pub width: f32,
    pub height: f32,
    pub player_spawn: Vec2,
    pub boss_trigger_x: f32,
    pub boss_arena_bounds: Rect,
    pub platforms: Vec<Platform>,
    pub hazards: Vec<HazardZone>,
    pub tire_stacks: Vec<TireStack>,
    pub whip_hooks: Vec<WhipHook>,
    pub compactors: Vec<Compactor>,
    pub moving_platforms: Vec<MovingPlatform>,
    pub checkpoints: Vec<Checkpoint>,
    pub air_stations: Vec<AirStation>,
    pub submarine_docks: Vec<SubmarineDock>,
    pub hamster_mounts: Vec<HamsterMount>,
    pub peter_spawn: Option<(Vec2, f32)>,
    pub trumpets: Vec<Trumpet>,
    pub pipes: Vec<FlushPipe>,
    pub dark_zones: Vec<(f32, f32)>,
    pub cow_catapult: CowCatapult,
    pub enemies: Vec<Enemy>,
    pub pickups: Vec<Pickup>,
    pub initial_boss: ChuckBoss,
}

impl LevelData {
    /// A lost life ends every ride, so the vehicles beyond the checkpoint wait for Jakob again.
    /// Without the submarine the flooded cavern cannot be crossed.
    pub fn ready_vehicles_after(&mut self, x: f32) {
        for dock in &mut self.submarine_docks {
            dock.used &= dock.rect.x < x;
        }
        for mount in &mut self.hamster_mounts {
            mount.used &= mount.rect.x < x;
        }
    }
}
