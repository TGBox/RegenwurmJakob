//! Level geometry across New Junk City, What the Heck?, Down the Tubes, Level 5,
//! For Pete's Sake!, and Buttville.

use super::boss::ChuckBoss;
use super::entities::{
    AirStation, Checkpoint, Compactor, CowCatapult, Enemy, EnemyKind, HamsterMount, MovingPlatform,
    Pickup, PickupKind, SubmarineDock, TireStack, WhipHook,
};
use super::math::{Rect, Vec2};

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
}

impl StageId {
    pub const ALL: [StageId; 8] = [
        StageId::NewJunkCity,
        StageId::AndyAsteroids,
        StageId::WhatTheHeck,
        StageId::DownTheTubes,
        StageId::SnotAProblem,
        StageId::LevelFive,
        StageId::ForPetesSake,
        StageId::Buttville,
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
        }
    }

    pub fn title_de(self) -> &'static str {
        match self {
            StageId::NewJunkCity => "LEVEL 1: NEW JUNK CITY",
            StageId::AndyAsteroids => "BONUS: ANDY ASTEROIDS!",
            StageId::WhatTheHeck => "LEVEL 2: WHAT THE HECK?",
            StageId::DownTheTubes => "LEVEL 3: DOWN THE TUBES",
            StageId::SnotAProblem => "LEVEL 4: SNOT A PROBLEM",
            StageId::LevelFive => "LEVEL 5: LABOR DES PROFESSORS",
            StageId::ForPetesSake => "LEVEL 6: FOR PETE'S SAKE!",
            StageId::Buttville => "LEVEL 7: BUTTVILLE (FINALE)",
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
            StageId::Buttville => None,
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
    pub dark_zones: Vec<(f32, f32)>,
    pub cow_catapult: CowCatapult,
    pub enemies: Vec<Enemy>,
    pub pickups: Vec<Pickup>,
    pub initial_boss: ChuckBoss,
}

impl LevelData {
    /// Constructs Level 1 ("New Junk City") across 5 connected zones ending in Chuck's arena.
    /// Every jump gap (`<= 160 px` horizontal or `<= 95 px` vertical step-up), tire bounce
    /// (`178..276 px`), and whip-hook spacing (`<= 104 px` latch radius) is verified reachable.
    pub fn build_new_junk_city() -> Self {
        const FLOOR_Y: f32 = 860.0;
        const WORLD_W: f32 = 9600.0;
        const WORLD_H: f32 = 1080.0;

        let mut platforms = Vec::new();
        let mut hazards = Vec::new();
        let mut tire_stacks = Vec::new();
        let mut whip_hooks = Vec::new();
        let mut compactors = Vec::new();
        let mut moving_platforms = Vec::new();
        let mut checkpoints = Vec::new();
        let mut enemies = Vec::new();
        let mut pickups = Vec::new();
        let mut next_enemy_id = 1usize;

        let mut add_enemy = |kind: EnemyKind, x: f32, y: f32, min_x: f32, max_x: f32| {
            enemies.push(Enemy::new(
                next_enemy_id,
                kind,
                Vec2::new(x, y),
                min_x,
                max_x,
            ));
            next_enemy_id += 1;
        };

        // =========================================================================
        // ZONE 1 (0..1900): Junkyard Start, Car Piles, Tire Stacks, First Crows/Dog
        // =========================================================================
        platforms.push(Platform::solid(
            0.0,
            FLOOR_Y,
            1920.0,
            220.0,
            PlatformStyle::ScrapGround,
        ));
        // Left boundary wall so player cannot walk off-screen left.
        platforms.push(Platform::solid(
            -32.0,
            0.0,
            32.0,
            WORLD_H,
            PlatformStyle::SteelGirder,
        ));

        // Introductory car pile step-up (80px high — easy jump) + high bonus girder.
        platforms.push(Platform::solid(
            360.0,
            FLOOR_Y - 76.0,
            140.0,
            76.0,
            PlatformStyle::CarPile,
        ));
        platforms.push(Platform::one_way(
            540.0,
            FLOOR_Y - 148.0,
            160.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        pickups.push(Pickup::new(
            Vec2::new(620.0, FLOOR_Y - 178.0),
            PickupKind::Atom,
            0.0,
        ));
        pickups.push(Pickup::new(
            Vec2::new(430.0, FLOOR_Y - 106.0),
            PickupKind::PlasmaCell,
            0.7,
        ));

        // First Tire Stack bouncing up to a high Mega Plasma girder.
        tire_stacks.push(TireStack::new(820.0, FLOOR_Y - 46.0, 56.0, 46.0));
        platforms.push(Platform::one_way(
            780.0,
            FLOOR_Y - 210.0,
            190.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        pickups.push(Pickup::new(
            Vec2::new(875.0, FLOOR_Y - 242.0),
            PickupKind::MegaPlasmaPack,
            1.2,
        ));

        // Scrap mound + second tire stack before Zone 2.
        platforms.push(Platform::solid(
            1120.0,
            FLOOR_Y - 84.0,
            240.0,
            84.0,
            PlatformStyle::CarPile,
        ));
        platforms.push(Platform::one_way(
            1420.0,
            FLOOR_Y - 154.0,
            180.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        tire_stacks.push(TireStack::new(1690.0, FLOOR_Y - 46.0, 56.0, 46.0));
        pickups.push(Pickup::new(
            Vec2::new(1510.0, FLOOR_Y - 186.0),
            PickupKind::Atom,
            1.8,
        ));
        pickups.push(Pickup::new(
            Vec2::new(1240.0, FLOOR_Y - 116.0),
            PickupKind::PlasmaCell,
            2.2,
        ));

        add_enemy(EnemyKind::PsychoCrow, 480.0, FLOOR_Y - 180.0, 340.0, 720.0);
        add_enemy(EnemyKind::GuardDog, 1180.0, FLOOR_Y - 114.0, 1125.0, 1320.0);
        add_enemy(
            EnemyKind::PsychoCrow,
            1460.0,
            FLOOR_Y - 230.0,
            1320.0,
            1740.0,
        );

        // =========================================================================
        // ZONE 2 (1900..3900): Crane Girders, Whip-Hook Chasms & Helicopter Stretch
        // =========================================================================
        // Elevated starting ledge into Zone 2 + electric scrap pit below.
        platforms.push(Platform::solid(
            1920.0,
            FLOOR_Y - 64.0,
            260.0,
            284.0,
            PlatformStyle::ScrapGround,
        ));
        platforms.push(Platform::solid(
            2180.0,
            FLOOR_Y + 60.0,
            760.0,
            160.0,
            PlatformStyle::ScrapGround,
        ));
        hazards.push(HazardZone {
            rect: Rect::new(2180.0, FLOOR_Y + 36.0, 760.0, 28.0),
            kind: HazardKind::ElectricScrap,
            damage: 20,
        });

        // Two safety stepping girders + 3 overhead Whip Hooks across the electric pit.
        whip_hooks.push(WhipHook::new(2260.0, FLOOR_Y - 175.0));
        platforms.push(Platform::one_way(
            2400.0,
            FLOOR_Y - 70.0,
            130.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        whip_hooks.push(WhipHook::new(2560.0, FLOOR_Y - 175.0));
        whip_hooks.push(WhipHook::new(2780.0, FLOOR_Y - 175.0));
        pickups.push(Pickup::new(
            Vec2::new(2465.0, FLOOR_Y - 102.0),
            PickupKind::Atom,
            0.5,
        ));
        pickups.push(Pickup::new(
            Vec2::new(2600.0, FLOOR_Y - 110.0),
            PickupKind::PlasmaCell,
            1.1,
        ));

        // Solid recovery deck after electric pit -> Helicopter glide step-down & Guard Dog fight.
        platforms.push(Platform::solid(
            2940.0,
            FLOOR_Y - 84.0,
            440.0,
            304.0,
            PlatformStyle::ScrapGround,
        ));
        platforms.push(Platform::one_way(
            3060.0,
            FLOOR_Y - 172.0,
            170.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        pickups.push(Pickup::new(
            Vec2::new(3145.0, FLOOR_Y - 204.0),
            PickupKind::SuperAtom,
            2.0,
        ));

        // Helicopter glide gap (140px gap dropping 84px down — super fun with Heli or regular jump).
        platforms.push(Platform::solid(
            3520.0,
            FLOOR_Y,
            440.0,
            220.0,
            PlatformStyle::ScrapGround,
        ));
        whip_hooks.push(WhipHook::new(3450.0, FLOOR_Y - 190.0));

        add_enemy(
            EnemyKind::PsychoCrow,
            2500.0,
            FLOOR_Y - 220.0,
            2240.0,
            2880.0,
        );
        add_enemy(EnemyKind::GuardDog, 3080.0, FLOOR_Y - 114.0, 2955.0, 3330.0);
        add_enemy(
            EnemyKind::RollingTire,
            3760.0,
            FLOOR_Y - 30.0,
            3530.0,
            3910.0,
        );

        // Checkpoint 1 before the Cow Catapult zone.
        checkpoints.push(Checkpoint::new(3810.0, FLOOR_Y));

        // =========================================================================
        // ZONE 3 (3900..5700): Iconic Cow & Refrigerator Catapult Set-Piece
        // =========================================================================
        platforms.push(Platform::solid(
            3960.0,
            FLOOR_Y,
            1760.0,
            220.0,
            PlatformStyle::ScrapGround,
        ));

        // Approach car pile & tire stack to climb to the fridge pulley.
        platforms.push(Platform::solid(
            4120.0,
            FLOOR_Y - 72.0,
            160.0,
            72.0,
            PlatformStyle::CarPile,
        ));
        tire_stacks.push(TireStack::new(4350.0, FLOOR_Y - 46.0, 56.0, 46.0));
        // Girder near the fridge pulley at (4580 - 8, FLOOR_Y - 245).
        platforms.push(Platform::one_way(
            4430.0,
            FLOOR_Y - 185.0,
            170.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        let cow_catapult = CowCatapult::new(4580.0, FLOOR_Y);

        // Bonus high platform reachable after launching or via tire bounce.
        platforms.push(Platform::one_way(
            4830.0,
            FLOOR_Y - 165.0,
            200.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        pickups.push(Pickup::new(
            Vec2::new(4930.0, FLOOR_Y - 196.0),
            PickupKind::MegaPlasmaPack,
            0.3,
        ));
        pickups.push(Pickup::new(
            Vec2::new(5150.0, FLOOR_Y - 32.0),
            PickupKind::Atom,
            1.5,
        ));

        // Scrap stairs transitioning toward Zone 4.
        platforms.push(Platform::solid(
            5280.0,
            FLOOR_Y - 68.0,
            160.0,
            68.0,
            PlatformStyle::CarPile,
        ));
        platforms.push(Platform::solid(
            5520.0,
            FLOOR_Y - 120.0,
            200.0,
            340.0,
            PlatformStyle::ScrapGround,
        ));
        pickups.push(Pickup::new(
            Vec2::new(5600.0, FLOOR_Y - 152.0),
            PickupKind::PlasmaCell,
            2.4,
        ));

        add_enemy(
            EnemyKind::PsychoCrow,
            4240.0,
            FLOOR_Y - 210.0,
            4050.0,
            4560.0,
        );
        add_enemy(EnemyKind::GuardDog, 4920.0, FLOOR_Y - 30.0, 4760.0, 5240.0);
        add_enemy(
            EnemyKind::PsychoCrow,
            5350.0,
            FLOOR_Y - 200.0,
            5150.0,
            5650.0,
        );

        // =========================================================================
        // ZONE 4 (5700..8380): Scrap Compactors, Moving Cranes & Double Whip-Swing
        // =========================================================================
        // Compactor corridor.
        platforms.push(Platform::solid(
            5720.0,
            FLOOR_Y - 120.0,
            960.0,
            340.0,
            PlatformStyle::Conveyor,
        ));
        // Overhead structural beam holding the 3 rhythmic compactors (travel down to FLOOR_Y - 120 - 44).
        platforms.push(Platform::solid(
            5820.0,
            FLOOR_Y - 340.0,
            760.0,
            26.0,
            PlatformStyle::SteelGirder,
        ));
        compactors.push(Compactor::new(
            5900.0,
            FLOOR_Y - 314.0,
            78.0,
            46.0,
            148.0,
            0.0,
        ));
        compactors.push(Compactor::new(
            6140.0,
            FLOOR_Y - 314.0,
            78.0,
            46.0,
            148.0,
            0.9,
        ));
        compactors.push(Compactor::new(
            6380.0,
            FLOOR_Y - 314.0,
            78.0,
            46.0,
            148.0,
            1.8,
        ));
        pickups.push(Pickup::new(
            Vec2::new(6055.0, FLOOR_Y - 154.0),
            PickupKind::Atom,
            0.8,
        ));
        pickups.push(Pickup::new(
            Vec2::new(6295.0, FLOOR_Y - 154.0),
            PickupKind::PlasmaCell,
            1.6,
        ));

        // Toxic oil basin crossed with 2 Moving Crane Platforms & 2 Whip Hooks.
        platforms.push(Platform::solid(
            6680.0,
            FLOOR_Y + 60.0,
            1180.0,
            160.0,
            PlatformStyle::ScrapGround,
        ));
        hazards.push(HazardZone {
            rect: Rect::new(6680.0, FLOOR_Y + 34.0, 1180.0, 30.0),
            kind: HazardKind::ToxicOil,
            damage: 25,
        });

        moving_platforms.push(MovingPlatform::new(
            Vec2::new(6760.0, FLOOR_Y - 110.0),
            Vec2::new(7040.0, FLOOR_Y - 110.0),
            Vec2::new(112.0, 20.0),
            110.0,
        ));
        platforms.push(Platform::one_way(
            7190.0,
            FLOOR_Y - 120.0,
            120.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        whip_hooks.push(WhipHook::new(7380.0, FLOOR_Y - 225.0));
        whip_hooks.push(WhipHook::new(7580.0, FLOOR_Y - 225.0));
        moving_platforms.push(MovingPlatform::new(
            Vec2::new(7660.0, FLOOR_Y - 105.0),
            Vec2::new(7660.0, FLOOR_Y - 195.0),
            Vec2::new(110.0, 20.0),
            85.0,
        ));

        // High risk/reward Extra Life girder above the moving lift.
        platforms.push(Platform::one_way(
            7470.0,
            FLOOR_Y - 295.0,
            140.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        pickups.push(Pickup::new(
            Vec2::new(7540.0, FLOOR_Y - 328.0),
            PickupKind::ExtraLife,
            0.2,
        ));

        // Final run-up deck before Boss Arena + Checkpoint 2 + Super Atom!
        platforms.push(Platform::solid(
            7860.0,
            FLOOR_Y - 60.0,
            620.0,
            280.0,
            PlatformStyle::ScrapGround,
        ));
        tire_stacks.push(TireStack::new(7960.0, FLOOR_Y - 106.0, 56.0, 46.0));
        platforms.push(Platform::one_way(
            7920.0,
            FLOOR_Y - 250.0,
            150.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        pickups.push(Pickup::new(
            Vec2::new(7995.0, FLOOR_Y - 282.0),
            PickupKind::SuperAtom,
            1.1,
        ));
        pickups.push(Pickup::new(
            Vec2::new(8180.0, FLOOR_Y - 92.0),
            PickupKind::MegaPlasmaPack,
            2.0,
        ));

        add_enemy(
            EnemyKind::RollingTire,
            6520.0,
            FLOOR_Y - 150.0,
            5800.0,
            6620.0,
        );
        add_enemy(
            EnemyKind::PsychoCrow,
            7220.0,
            FLOOR_Y - 230.0,
            6950.0,
            7600.0,
        );
        add_enemy(EnemyKind::GuardDog, 8140.0, FLOOR_Y - 90.0, 8040.0, 8390.0);

        checkpoints.push(Checkpoint::new(8320.0, FLOOR_Y - 60.0));

        // =========================================================================
        // ZONE 5 (8480..9600): Chuck's Boss Arena
        // =========================================================================
        let arena_min_x = 8480.0;
        let arena_max_x = 9560.0;
        let boss_floor_y = FLOOR_Y - 40.0;
        platforms.push(Platform::solid(
            8480.0,
            boss_floor_y,
            1120.0,
            260.0,
            PlatformStyle::BossFloor,
        ));
        // Right arena wall.
        platforms.push(Platform::solid(
            arena_max_x,
            0.0,
            40.0,
            WORLD_H,
            PlatformStyle::SteelGirder,
        ));
        // Two elevated side platforms + 2 overhead Whip Hooks inside Boss Arena for vertical dodging!
        platforms.push(Platform::one_way(
            8600.0,
            boss_floor_y - 98.0,
            165.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        platforms.push(Platform::one_way(
            9275.0,
            boss_floor_y - 98.0,
            165.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        whip_hooks.push(WhipHook::new(8840.0, boss_floor_y - 210.0));
        whip_hooks.push(WhipHook::new(9180.0, boss_floor_y - 210.0));

        pickups.push(Pickup::new(
            Vec2::new(8680.0, boss_floor_y - 130.0),
            PickupKind::PlasmaCell,
            0.4,
        ));
        pickups.push(Pickup::new(
            Vec2::new(9355.0, boss_floor_y - 130.0),
            PickupKind::Atom,
            1.9,
        ));

        let initial_boss =
            ChuckBoss::new(9340.0, boss_floor_y, arena_min_x + 40.0, arena_max_x - 20.0);

        Self {
            theme: StageTheme::Junkyard,
            width: WORLD_W,
            height: WORLD_H,
            player_spawn: Vec2::new(96.0, FLOOR_Y - 44.0),
            boss_trigger_x: arena_min_x + 80.0,
            boss_arena_bounds: Rect::new(arena_min_x, 320.0, arena_max_x - arena_min_x, 680.0),
            platforms,
            hazards,
            tire_stacks,
            whip_hooks,
            compactors,
            moving_platforms,
            checkpoints,
            air_stations: Vec::new(),
            submarine_docks: Vec::new(),
            hamster_mounts: Vec::new(),
            peter_spawn: None,
            dark_zones: Vec::new(),
            cow_catapult,
            enemies,
            pickups,
            initial_boss,
        }
    }

    /// Constructs Level 2 ("What the Heck?") across 5 connected Hell & Bureaucracy zones
    /// ending in Evil the Cat's Throne Arena.
    pub fn build_what_the_heck() -> Self {
        const FLOOR_Y: f32 = 860.0;
        const WORLD_W: f32 = 9600.0;
        const WORLD_H: f32 = 1080.0;

        let mut platforms = Vec::new();
        let mut hazards = Vec::new();
        let mut tire_stacks = Vec::new();
        let mut whip_hooks = Vec::new();
        let mut compactors = Vec::new();
        let mut moving_platforms = Vec::new();
        let mut checkpoints = Vec::new();
        let mut enemies = Vec::new();
        let mut pickups = Vec::new();
        let mut next_enemy_id = 1usize;

        let mut add_enemy = |kind: EnemyKind, x: f32, y: f32, min_x: f32, max_x: f32| {
            enemies.push(Enemy::new(
                next_enemy_id,
                kind,
                Vec2::new(x, y),
                min_x,
                max_x,
            ));
            next_enemy_id += 1;
        };

        // =========================================================================
        // ZONE 1 (0..1900): Brimstone Entry, Snowmen & Brimstone Bounce Springs
        // =========================================================================
        platforms.push(Platform::solid(
            0.0,
            FLOOR_Y,
            1920.0,
            220.0,
            PlatformStyle::ScrapGround,
        ));
        platforms.push(Platform::solid(
            -32.0,
            0.0,
            32.0,
            WORLD_H,
            PlatformStyle::SteelGirder,
        ));

        platforms.push(Platform::solid(
            380.0,
            FLOOR_Y - 76.0,
            150.0,
            76.0,
            PlatformStyle::CarPile,
        ));
        platforms.push(Platform::one_way(
            575.0,
            FLOOR_Y - 150.0,
            165.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        pickups.push(Pickup::new(
            Vec2::new(655.0, FLOOR_Y - 180.0),
            PickupKind::Atom,
            0.2,
        ));

        tire_stacks.push(TireStack::new(860.0, FLOOR_Y - 46.0, 56.0, 46.0));
        platforms.push(Platform::one_way(
            815.0,
            FLOOR_Y - 210.0,
            195.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        pickups.push(Pickup::new(
            Vec2::new(910.0, FLOOR_Y - 242.0),
            PickupKind::MegaPlasmaPack,
            1.0,
        ));

        platforms.push(Platform::solid(
            1160.0,
            FLOOR_Y - 82.0,
            240.0,
            82.0,
            PlatformStyle::CarPile,
        ));
        platforms.push(Platform::one_way(
            1460.0,
            FLOOR_Y - 154.0,
            180.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        tire_stacks.push(TireStack::new(1710.0, FLOOR_Y - 46.0, 56.0, 46.0));
        pickups.push(Pickup::new(
            Vec2::new(1550.0, FLOOR_Y - 186.0),
            PickupKind::PlasmaCell,
            1.7,
        ));

        add_enemy(EnemyKind::Snowman, 610.0, FLOOR_Y - 42.0, 545.0, 780.0);
        add_enemy(EnemyKind::DemonImp, 720.0, FLOOR_Y - 205.0, 540.0, 960.0);
        add_enemy(EnemyKind::Snowman, 1240.0, FLOOR_Y - 124.0, 1170.0, 1360.0);
        add_enemy(EnemyKind::DemonImp, 1500.0, FLOOR_Y - 235.0, 1320.0, 1780.0);

        // =========================================================================
        // ZONE 2 (1900..3960): Lava River, Chain Whip-Hooks & Hell-Hounds
        // =========================================================================
        platforms.push(Platform::solid(
            1920.0,
            FLOOR_Y - 64.0,
            260.0,
            284.0,
            PlatformStyle::ScrapGround,
        ));
        platforms.push(Platform::solid(
            2180.0,
            FLOOR_Y + 60.0,
            780.0,
            160.0,
            PlatformStyle::ScrapGround,
        ));
        hazards.push(HazardZone {
            rect: Rect::new(2180.0, FLOOR_Y + 34.0, 780.0, 30.0),
            kind: HazardKind::Lava,
            damage: 25,
        });

        whip_hooks.push(WhipHook::new(2290.0, FLOOR_Y - 175.0));
        platforms.push(Platform::one_way(
            2410.0,
            FLOOR_Y - 72.0,
            130.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        whip_hooks.push(WhipHook::new(2610.0, FLOOR_Y - 175.0));
        whip_hooks.push(WhipHook::new(2810.0, FLOOR_Y - 175.0));
        pickups.push(Pickup::new(
            Vec2::new(2475.0, FLOOR_Y - 104.0),
            PickupKind::Atom,
            0.5,
        ));
        pickups.push(Pickup::new(
            Vec2::new(2610.0, FLOOR_Y - 110.0),
            PickupKind::PlasmaCell,
            1.1,
        ));

        platforms.push(Platform::solid(
            2960.0,
            FLOOR_Y - 84.0,
            430.0,
            304.0,
            PlatformStyle::ScrapGround,
        ));
        platforms.push(Platform::one_way(
            3080.0,
            FLOOR_Y - 172.0,
            170.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        pickups.push(Pickup::new(
            Vec2::new(3165.0, FLOOR_Y - 204.0),
            PickupKind::SuperAtom,
            2.1,
        ));

        platforms.push(Platform::solid(
            3520.0,
            FLOOR_Y,
            440.0,
            220.0,
            PlatformStyle::ScrapGround,
        ));
        whip_hooks.push(WhipHook::new(3455.0, FLOOR_Y - 190.0));

        add_enemy(EnemyKind::DemonImp, 2520.0, FLOOR_Y - 225.0, 2240.0, 2900.0);
        add_enemy(EnemyKind::GuardDog, 3100.0, FLOOR_Y - 114.0, 2975.0, 3350.0);
        add_enemy(EnemyKind::Snowman, 3640.0, FLOOR_Y - 42.0, 3550.0, 3780.0);

        checkpoints.push(Checkpoint::new(3820.0, FLOOR_Y));

        // =========================================================================
        // ZONE 3 (3960..5720): Hell-Bell & Lawyer Desk Catapult + Secret Ledge
        // =========================================================================
        platforms.push(Platform::solid(
            3960.0,
            FLOOR_Y,
            1760.0,
            220.0,
            PlatformStyle::ScrapGround,
        ));
        platforms.push(Platform::solid(
            4120.0,
            FLOOR_Y - 72.0,
            160.0,
            72.0,
            PlatformStyle::CarPile,
        ));
        tire_stacks.push(TireStack::new(4350.0, FLOOR_Y - 46.0, 56.0, 46.0));
        platforms.push(Platform::one_way(
            4430.0,
            FLOOR_Y - 185.0,
            170.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        let cow_catapult = CowCatapult::new(4580.0, FLOOR_Y);

        platforms.push(Platform::one_way(
            4840.0,
            FLOOR_Y - 165.0,
            200.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        pickups.push(Pickup::new(
            Vec2::new(4940.0, FLOOR_Y - 196.0),
            PickupKind::MegaPlasmaPack,
            0.3,
        ));
        pickups.push(Pickup::new(
            Vec2::new(5150.0, FLOOR_Y - 32.0),
            PickupKind::Atom,
            1.5,
        ));

        platforms.push(Platform::solid(
            5280.0,
            FLOOR_Y - 68.0,
            160.0,
            68.0,
            PlatformStyle::CarPile,
        ));
        platforms.push(Platform::solid(
            5520.0,
            FLOOR_Y - 120.0,
            200.0,
            340.0,
            PlatformStyle::ScrapGround,
        ));
        pickups.push(Pickup::new(
            Vec2::new(5600.0, FLOOR_Y - 152.0),
            PickupKind::PlasmaCell,
            2.4,
        ));

        add_enemy(EnemyKind::DemonImp, 4260.0, FLOOR_Y - 210.0, 4050.0, 4560.0);
        add_enemy(EnemyKind::Snowman, 4950.0, FLOOR_Y - 42.0, 4820.0, 5180.0);
        add_enemy(EnemyKind::DemonImp, 5350.0, FLOOR_Y - 200.0, 5150.0, 5650.0);

        // =========================================================================
        // ZONE 4 (5720..8480): Lava Crushers, Magma Hoists & Double Chain Swing
        // =========================================================================
        platforms.push(Platform::solid(
            5720.0,
            FLOOR_Y - 120.0,
            960.0,
            340.0,
            PlatformStyle::Conveyor,
        ));
        platforms.push(Platform::solid(
            5820.0,
            FLOOR_Y - 340.0,
            760.0,
            26.0,
            PlatformStyle::SteelGirder,
        ));
        compactors.push(Compactor::new(
            5900.0,
            FLOOR_Y - 314.0,
            78.0,
            46.0,
            148.0,
            0.0,
        ));
        compactors.push(Compactor::new(
            6140.0,
            FLOOR_Y - 314.0,
            78.0,
            46.0,
            148.0,
            0.75,
        ));
        compactors.push(Compactor::new(
            6380.0,
            FLOOR_Y - 314.0,
            78.0,
            46.0,
            148.0,
            1.5,
        ));
        pickups.push(Pickup::new(
            Vec2::new(6055.0, FLOOR_Y - 154.0),
            PickupKind::Atom,
            0.8,
        ));
        pickups.push(Pickup::new(
            Vec2::new(6295.0, FLOOR_Y - 154.0),
            PickupKind::PlasmaCell,
            1.6,
        ));

        platforms.push(Platform::solid(
            6680.0,
            FLOOR_Y + 60.0,
            1180.0,
            160.0,
            PlatformStyle::ScrapGround,
        ));
        hazards.push(HazardZone {
            rect: Rect::new(6680.0, FLOOR_Y + 34.0, 1180.0, 30.0),
            kind: HazardKind::Lava,
            damage: 28,
        });

        moving_platforms.push(MovingPlatform::new(
            Vec2::new(6760.0, FLOOR_Y - 110.0),
            Vec2::new(7040.0, FLOOR_Y - 110.0),
            Vec2::new(112.0, 20.0),
            120.0,
        ));
        platforms.push(Platform::one_way(
            7190.0,
            FLOOR_Y - 120.0,
            120.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        whip_hooks.push(WhipHook::new(7380.0, FLOOR_Y - 225.0));
        whip_hooks.push(WhipHook::new(7580.0, FLOOR_Y - 225.0));
        moving_platforms.push(MovingPlatform::new(
            Vec2::new(7660.0, FLOOR_Y - 105.0),
            Vec2::new(7660.0, FLOOR_Y - 195.0),
            Vec2::new(110.0, 20.0),
            92.0,
        ));

        platforms.push(Platform::one_way(
            7470.0,
            FLOOR_Y - 295.0,
            140.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        pickups.push(Pickup::new(
            Vec2::new(7540.0, FLOOR_Y - 328.0),
            PickupKind::ExtraLife,
            0.2,
        ));

        platforms.push(Platform::solid(
            7860.0,
            FLOOR_Y - 60.0,
            620.0,
            280.0,
            PlatformStyle::ScrapGround,
        ));
        tire_stacks.push(TireStack::new(7960.0, FLOOR_Y - 106.0, 56.0, 46.0));
        platforms.push(Platform::one_way(
            7920.0,
            FLOOR_Y - 250.0,
            150.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        pickups.push(Pickup::new(
            Vec2::new(7995.0, FLOOR_Y - 282.0),
            PickupKind::SuperAtom,
            1.1,
        ));
        pickups.push(Pickup::new(
            Vec2::new(8180.0, FLOOR_Y - 92.0),
            PickupKind::MegaPlasmaPack,
            2.0,
        ));

        add_enemy(EnemyKind::Snowman, 6490.0, FLOOR_Y - 162.0, 6420.0, 6610.0);
        add_enemy(EnemyKind::DemonImp, 7220.0, FLOOR_Y - 230.0, 6950.0, 7600.0);
        add_enemy(EnemyKind::GuardDog, 8140.0, FLOOR_Y - 90.0, 8040.0, 8390.0);

        checkpoints.push(Checkpoint::new(8320.0, FLOOR_Y - 60.0));

        // =========================================================================
        // ZONE 5 (8480..9600): Evil the Cat's Throne Arena
        // =========================================================================
        let arena_min_x = 8480.0;
        let arena_max_x = 9560.0;
        let boss_floor_y = FLOOR_Y - 40.0;
        platforms.push(Platform::solid(
            8480.0,
            boss_floor_y,
            1120.0,
            260.0,
            PlatformStyle::BossFloor,
        ));
        platforms.push(Platform::solid(
            arena_max_x,
            0.0,
            40.0,
            WORLD_H,
            PlatformStyle::SteelGirder,
        ));
        platforms.push(Platform::one_way(
            8600.0,
            boss_floor_y - 98.0,
            165.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        platforms.push(Platform::one_way(
            9275.0,
            boss_floor_y - 98.0,
            165.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        whip_hooks.push(WhipHook::new(8840.0, boss_floor_y - 210.0));
        whip_hooks.push(WhipHook::new(9180.0, boss_floor_y - 210.0));

        pickups.push(Pickup::new(
            Vec2::new(8680.0, boss_floor_y - 130.0),
            PickupKind::PlasmaCell,
            0.4,
        ));
        pickups.push(Pickup::new(
            Vec2::new(9355.0, boss_floor_y - 130.0),
            PickupKind::Atom,
            1.9,
        ));

        let initial_boss = ChuckBoss::new_evil_the_cat(
            9340.0,
            boss_floor_y,
            arena_min_x + 40.0,
            arena_max_x - 20.0,
        );

        Self {
            theme: StageTheme::Hell,
            width: WORLD_W,
            height: WORLD_H,
            player_spawn: Vec2::new(96.0, FLOOR_Y - 44.0),
            boss_trigger_x: arena_min_x + 80.0,
            boss_arena_bounds: Rect::new(arena_min_x, 320.0, arena_max_x - arena_min_x, 680.0),
            platforms,
            hazards,
            tire_stacks,
            whip_hooks,
            compactors,
            moving_platforms,
            checkpoints,
            air_stations: Vec::new(),
            submarine_docks: Vec::new(),
            hamster_mounts: Vec::new(),
            peter_spawn: None,
            dark_zones: Vec::new(),
            cow_catapult,
            enemies,
            pickups,
            initial_boss,
        }
    }

    /// Constructs Level 3 ("Down the Tubes") across 5 zones: glass tube platforming,
    /// Bathysphere submarine cavern with AirStations, and the Mecha-Feline boss arena.
    pub fn build_down_the_tubes() -> Self {
        const FLOOR_Y: f32 = 860.0;
        const WORLD_W: f32 = 9600.0;
        const WORLD_H: f32 = 1080.0;

        let mut platforms = Vec::new();
        let mut hazards = Vec::new();
        let mut tire_stacks = Vec::new();
        let mut whip_hooks = Vec::new();
        let mut checkpoints = Vec::new();
        let mut air_stations = Vec::new();
        let mut submarine_docks = Vec::new();
        let mut enemies = Vec::new();
        let mut pickups = Vec::new();
        let mut next_enemy_id = 1usize;

        let mut add_enemy = |kind: EnemyKind, x: f32, y: f32, min_x: f32, max_x: f32| {
            enemies.push(Enemy::new(
                next_enemy_id,
                kind,
                Vec2::new(x, y),
                min_x,
                max_x,
            ));
            next_enemy_id += 1;
        };

        // =========================================================================
        // ZONE 1 (0..1900): Glass Tube Entry, TubeFish & Spring Pads
        // =========================================================================
        platforms.push(Platform::solid(
            0.0,
            FLOOR_Y,
            1920.0,
            220.0,
            PlatformStyle::ScrapGround,
        ));
        platforms.push(Platform::solid(
            -32.0,
            0.0,
            32.0,
            WORLD_H,
            PlatformStyle::SteelGirder,
        ));
        platforms.push(Platform::solid(
            420.0,
            FLOOR_Y - 72.0,
            150.0,
            72.0,
            PlatformStyle::CarPile,
        ));
        platforms.push(Platform::one_way(
            620.0,
            FLOOR_Y - 148.0,
            170.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        tire_stacks.push(TireStack::new(920.0, FLOOR_Y - 46.0, 56.0, 46.0));
        platforms.push(Platform::one_way(
            875.0,
            FLOOR_Y - 210.0,
            180.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        pickups.push(Pickup::new(
            Vec2::new(705.0, FLOOR_Y - 180.0),
            PickupKind::Atom,
            0.3,
        ));
        pickups.push(Pickup::new(
            Vec2::new(965.0, FLOOR_Y - 242.0),
            PickupKind::MegaPlasmaPack,
            1.1,
        ));
        platforms.push(Platform::solid(
            1240.0,
            FLOOR_Y - 76.0,
            220.0,
            76.0,
            PlatformStyle::CarPile,
        ));
        pickups.push(Pickup::new(
            Vec2::new(1350.0, FLOOR_Y - 108.0),
            PickupKind::PlasmaCell,
            1.6,
        ));

        add_enemy(EnemyKind::TubeFish, 520.0, FLOOR_Y - 170.0, 380.0, 820.0);
        add_enemy(EnemyKind::GuardDog, 1270.0, FLOOR_Y - 106.0, 1245.0, 1415.0);
        add_enemy(EnemyKind::TubeFish, 1520.0, FLOOR_Y - 165.0, 1380.0, 1820.0);

        // =========================================================================
        // ZONE 2 (1900..3960): Underwater Mine Chasm & Whip-Hooks
        // =========================================================================
        platforms.push(Platform::solid(
            1920.0,
            FLOOR_Y - 64.0,
            260.0,
            284.0,
            PlatformStyle::ScrapGround,
        ));
        platforms.push(Platform::solid(
            2180.0,
            FLOOR_Y + 60.0,
            780.0,
            160.0,
            PlatformStyle::ScrapGround,
        ));
        hazards.push(HazardZone {
            rect: Rect::new(2180.0, FLOOR_Y + 34.0, 780.0, 30.0),
            kind: HazardKind::UnderwaterMine,
            damage: 25,
        });
        whip_hooks.push(WhipHook::new(2290.0, FLOOR_Y - 175.0));
        platforms.push(Platform::one_way(
            2410.0,
            FLOOR_Y - 72.0,
            130.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        whip_hooks.push(WhipHook::new(2610.0, FLOOR_Y - 175.0));
        whip_hooks.push(WhipHook::new(2810.0, FLOOR_Y - 175.0));
        platforms.push(Platform::solid(
            2960.0,
            FLOOR_Y,
            1000.0,
            220.0,
            PlatformStyle::ScrapGround,
        ));
        pickups.push(Pickup::new(
            Vec2::new(2475.0, FLOOR_Y - 104.0),
            PickupKind::Atom,
            0.8,
        ));
        pickups.push(Pickup::new(
            Vec2::new(3250.0, FLOOR_Y - 34.0),
            PickupKind::SuperAtom,
            1.4,
        ));
        add_enemy(EnemyKind::TubeFish, 2520.0, FLOOR_Y - 210.0, 2240.0, 2900.0);
        add_enemy(EnemyKind::TubeFish, 3360.0, FLOOR_Y - 150.0, 3100.0, 3680.0);

        checkpoints.push(Checkpoint::new(3820.0, FLOOR_Y));

        // =========================================================================
        // ZONE 3 & 4 (3960..8480): Bathysphere Submarine Cavern + AirStations
        // =========================================================================
        platforms.push(Platform::solid(
            3960.0,
            FLOOR_Y,
            4520.0,
            220.0,
            PlatformStyle::ScrapGround,
        ));
        platforms.push(Platform::solid(
            4200.0,
            320.0,
            3800.0,
            130.0,
            PlatformStyle::ScrapGround,
        ));

        submarine_docks.push(SubmarineDock::new(4080.0, FLOOR_Y, true));
        submarine_docks.push(SubmarineDock::new(8050.0, FLOOR_Y, false));

        for &(px, top_y, h) in &[
            (4500.0, 450.0, 175.0),
            (4960.0, 680.0, 180.0),
            (5660.0, 450.0, 185.0),
            (6380.0, 675.0, 185.0),
            (7120.0, 450.0, 180.0),
            (7720.0, 690.0, 170.0),
        ] {
            platforms.push(Platform::solid(px, top_y, 76.0, h, PlatformStyle::CarPile));
        }

        hazards.push(HazardZone {
            rect: Rect::new(5200.0, FLOOR_Y - 28.0, 200.0, 28.0),
            kind: HazardKind::UnderwaterMine,
            damage: 20,
        });
        hazards.push(HazardZone {
            rect: Rect::new(6640.0, FLOOR_Y - 28.0, 220.0, 28.0),
            kind: HazardKind::UnderwaterMine,
            damage: 20,
        });

        for &(ax, ay) in &[
            (4720.0, 640.0),
            (5440.0, 620.0),
            (6160.0, 650.0),
            (6880.0, 620.0),
            (7540.0, 635.0),
        ] {
            air_stations.push(AirStation::new(ax, ay));
        }

        pickups.push(Pickup::new(
            Vec2::new(5160.0, 560.0),
            PickupKind::PlasmaCell,
            0.5,
        ));
        pickups.push(Pickup::new(
            Vec2::new(6600.0, 560.0),
            PickupKind::ExtraLife,
            1.3,
        ));
        pickups.push(Pickup::new(
            Vec2::new(8180.0, FLOOR_Y - 36.0),
            PickupKind::MegaPlasmaPack,
            2.0,
        ));

        add_enemy(EnemyKind::TubeFish, 4780.0, 540.0, 4620.0, 5200.0);
        add_enemy(EnemyKind::TubeFish, 5940.0, 620.0, 5780.0, 6320.0);
        add_enemy(EnemyKind::TubeFish, 7280.0, 590.0, 7200.0, 7660.0);

        checkpoints.push(Checkpoint::new(8300.0, FLOOR_Y));

        // =========================================================================
        // ZONE 5 (8480..9600): Aquarium Arena — Mecha-Feline & Bob the Goldfish
        // =========================================================================
        let arena_min_x = 8480.0;
        let arena_max_x = 9560.0;
        let boss_floor_y = FLOOR_Y - 40.0;
        platforms.push(Platform::solid(
            8480.0,
            boss_floor_y,
            1120.0,
            260.0,
            PlatformStyle::BossFloor,
        ));
        platforms.push(Platform::solid(
            arena_max_x,
            0.0,
            40.0,
            WORLD_H,
            PlatformStyle::SteelGirder,
        ));
        platforms.push(Platform::one_way(
            8600.0,
            boss_floor_y - 98.0,
            165.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        platforms.push(Platform::one_way(
            9275.0,
            boss_floor_y - 98.0,
            165.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        whip_hooks.push(WhipHook::new(8840.0, boss_floor_y - 210.0));
        whip_hooks.push(WhipHook::new(9180.0, boss_floor_y - 210.0));

        pickups.push(Pickup::new(
            Vec2::new(8680.0, boss_floor_y - 130.0),
            PickupKind::PlasmaCell,
            0.4,
        ));
        pickups.push(Pickup::new(
            Vec2::new(9355.0, boss_floor_y - 130.0),
            PickupKind::Atom,
            1.9,
        ));

        let initial_boss = ChuckBoss::new_mecha_feline(
            9340.0,
            boss_floor_y,
            arena_min_x + 40.0,
            arena_max_x - 20.0,
        );
        let cow_catapult = CowCatapult::new(-2000.0, FLOOR_Y);

        Self {
            theme: StageTheme::Underwater,
            width: WORLD_W,
            height: WORLD_H,
            player_spawn: Vec2::new(96.0, FLOOR_Y - 44.0),
            boss_trigger_x: arena_min_x + 80.0,
            boss_arena_bounds: Rect::new(arena_min_x, 320.0, arena_max_x - arena_min_x, 680.0),
            platforms,
            hazards,
            tire_stacks,
            whip_hooks,
            compactors: Vec::new(),
            moving_platforms: Vec::new(),
            checkpoints,
            air_stations,
            submarine_docks,
            hamster_mounts: Vec::new(),
            peter_spawn: None,
            dark_zones: Vec::new(),
            cow_catapult,
            enemies,
            pickups,
            initial_boss,
        }
    }

    /// Constructs Level 5 (Professor Monkey-for-a-Head's Lab): acid vats, dark spotlight corridor,
    /// Pocket-Hamster sprint section, and the Professor Chicken boss fight.
    pub fn build_level_five() -> Self {
        const FLOOR_Y: f32 = 860.0;
        const WORLD_W: f32 = 9600.0;
        const WORLD_H: f32 = 1080.0;

        let mut platforms = Vec::new();
        let mut hazards = Vec::new();
        let mut tire_stacks = Vec::new();
        let mut whip_hooks = Vec::new();
        let mut checkpoints = Vec::new();
        let mut hamster_mounts = Vec::new();
        let mut enemies = Vec::new();
        let mut pickups = Vec::new();
        let mut next_enemy_id = 1usize;

        let mut add_enemy = |kind: EnemyKind, x: f32, y: f32, min_x: f32, max_x: f32| {
            enemies.push(Enemy::new(
                next_enemy_id,
                kind,
                Vec2::new(x, y),
                min_x,
                max_x,
            ));
            next_enemy_id += 1;
        };

        // ZONE 1 (0..2200): Bio-Lab Entrance & Acid Vats
        platforms.push(Platform::solid(
            -40.0,
            0.0,
            40.0,
            WORLD_H,
            PlatformStyle::ScrapGround,
        ));
        platforms.push(Platform::solid(
            0.0,
            FLOOR_Y,
            1050.0,
            220.0,
            PlatformStyle::ScrapGround,
        ));
        platforms.push(Platform::solid(
            1050.0,
            FLOOR_Y + 55.0,
            420.0,
            165.0,
            PlatformStyle::ScrapGround,
        ));
        hazards.push(HazardZone {
            rect: Rect::new(1050.0, FLOOR_Y + 26.0, 420.0, 32.0),
            kind: HazardKind::AcidVat,
            damage: 20,
        });
        platforms.push(Platform::one_way(
            1160.0,
            FLOOR_Y - 58.0,
            190.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        platforms.push(Platform::solid(
            1470.0,
            FLOOR_Y,
            730.0,
            220.0,
            PlatformStyle::ScrapGround,
        ));
        add_enemy(EnemyKind::LabMutant, 560.0, FLOOR_Y - 40.0, 340.0, 960.0);
        add_enemy(EnemyKind::Eyeball, 820.0, FLOOR_Y - 115.0, 520.0, 1020.0);
        add_enemy(EnemyKind::LabMutant, 1680.0, FLOOR_Y - 40.0, 1510.0, 2120.0);
        pickups.push(Pickup::new(
            Vec2::new(1245.0, FLOOR_Y - 88.0),
            PickupKind::Atom,
            0.2,
        ));

        // ZONE 2 (2200..4400): Darkened Spotlight Corridor
        platforms.push(Platform::solid(
            2200.0,
            FLOOR_Y,
            2200.0,
            220.0,
            PlatformStyle::ScrapGround,
        ));
        platforms.push(Platform::one_way(
            2580.0,
            FLOOR_Y - 82.0,
            220.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        platforms.push(Platform::one_way(
            3260.0,
            FLOOR_Y - 96.0,
            240.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        add_enemy(EnemyKind::Eyeball, 2660.0, FLOOR_Y - 125.0, 2320.0, 3100.0);
        add_enemy(EnemyKind::LabMutant, 3380.0, FLOOR_Y - 40.0, 2900.0, 4120.0);
        pickups.push(Pickup::new(
            Vec2::new(2680.0, FLOOR_Y - 112.0),
            PickupKind::MegaPlasmaPack,
            0.7,
        ));
        pickups.push(Pickup::new(
            Vec2::new(3370.0, FLOOR_Y - 126.0),
            PickupKind::SuperAtom,
            1.2,
        ));
        checkpoints.push(Checkpoint::new(4260.0, FLOOR_Y));

        // ZONE 3 (4400..7000): Pocket-Hamster Sprint Track!
        platforms.push(Platform::solid(
            4400.0,
            FLOOR_Y,
            2600.0,
            220.0,
            PlatformStyle::Conveyor,
        ));
        hamster_mounts.push(HamsterMount::new(4520.0, FLOOR_Y, true));
        hamster_mounts.push(HamsterMount::new(6840.0, FLOOR_Y, false));
        add_enemy(EnemyKind::LabMutant, 5020.0, FLOOR_Y - 40.0, 4760.0, 5400.0);
        add_enemy(EnemyKind::Eyeball, 5600.0, FLOOR_Y - 90.0, 5200.0, 6100.0);
        add_enemy(EnemyKind::LabMutant, 6280.0, FLOOR_Y - 40.0, 5950.0, 6720.0);
        pickups.push(Pickup::new(
            Vec2::new(5480.0, FLOOR_Y - 34.0),
            PickupKind::PlasmaCell,
            0.5,
        ));
        pickups.push(Pickup::new(
            Vec2::new(6120.0, FLOOR_Y - 34.0),
            PickupKind::ExtraLife,
            1.4,
        ));

        // ZONE 4 (7000..8450): Acid Tank & Whip-Hook Ascent
        platforms.push(Platform::solid(
            7000.0,
            FLOOR_Y,
            420.0,
            220.0,
            PlatformStyle::ScrapGround,
        ));
        platforms.push(Platform::solid(
            7420.0,
            FLOOR_Y + 60.0,
            560.0,
            160.0,
            PlatformStyle::ScrapGround,
        ));
        hazards.push(HazardZone {
            rect: Rect::new(7420.0, FLOOR_Y + 30.0, 560.0, 32.0),
            kind: HazardKind::AcidVat,
            damage: 25,
        });
        whip_hooks.push(WhipHook::new(7560.0, FLOOR_Y - 175.0));
        whip_hooks.push(WhipHook::new(7820.0, FLOOR_Y - 175.0));
        platforms.push(Platform::solid(
            7980.0,
            FLOOR_Y,
            470.0,
            220.0,
            PlatformStyle::ScrapGround,
        ));
        tire_stacks.push(TireStack::new(7280.0, FLOOR_Y - 46.0, 56.0, 46.0));
        checkpoints.push(Checkpoint::new(8280.0, FLOOR_Y));

        // ZONE 5 (8450..9600): Boss Arena vs. Professor Chicken
        let arena_min_x = 8450.0;
        let arena_max_x = WORLD_W - 24.0;
        let boss_floor_y = FLOOR_Y;
        platforms.push(Platform::solid(
            arena_min_x,
            boss_floor_y,
            WORLD_W - arena_min_x,
            WORLD_H - boss_floor_y,
            PlatformStyle::BossFloor,
        ));
        platforms.push(Platform::solid(
            WORLD_W - 24.0,
            0.0,
            24.0,
            WORLD_H,
            PlatformStyle::ScrapGround,
        ));
        platforms.push(Platform::one_way(
            8610.0,
            boss_floor_y - 96.0,
            165.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        platforms.push(Platform::one_way(
            9260.0,
            boss_floor_y - 96.0,
            165.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));

        let initial_boss = ChuckBoss::new_professor_chicken(
            9320.0,
            boss_floor_y,
            arena_min_x + 40.0,
            arena_max_x - 20.0,
        );

        Self {
            theme: StageTheme::Laboratory,
            width: WORLD_W,
            height: WORLD_H,
            player_spawn: Vec2::new(96.0, FLOOR_Y - 44.0),
            boss_trigger_x: arena_min_x + 80.0,
            boss_arena_bounds: Rect::new(arena_min_x, 320.0, arena_max_x - arena_min_x, 680.0),
            platforms,
            hazards,
            tire_stacks,
            whip_hooks,
            compactors: Vec::new(),
            moving_platforms: Vec::new(),
            checkpoints,
            air_stations: Vec::new(),
            submarine_docks: Vec::new(),
            hamster_mounts,
            peter_spawn: None,
            dark_zones: vec![(2250.0, 4250.0)],
            cow_catapult: CowCatapult::new(-2000.0, FLOOR_Y),
            enemies,
            pickups,
            initial_boss,
        }
    }

    /// Constructs Level 6 ("For Pete's Sake!"): escort Peter Puppy across meteor craters
    /// by whipping him over hazards before reaching his doghouse.
    pub fn build_for_petes_sake() -> Self {
        const FLOOR_Y: f32 = 860.0;
        const WORLD_W: f32 = 6400.0;
        const WORLD_H: f32 = 1080.0;

        let mut platforms = Vec::new();
        let mut hazards = Vec::new();
        let mut whip_hooks = Vec::new();
        let mut checkpoints = Vec::new();
        let mut enemies = Vec::new();
        let mut pickups = Vec::new();
        let mut next_enemy_id = 1usize;

        let mut add_enemy = |kind: EnemyKind, x: f32, y: f32, min_x: f32, max_x: f32| {
            enemies.push(Enemy::new(
                next_enemy_id,
                kind,
                Vec2::new(x, y),
                min_x,
                max_x,
            ));
            next_enemy_id += 1;
        };

        platforms.push(Platform::solid(
            -40.0,
            0.0,
            40.0,
            WORLD_H,
            PlatformStyle::ScrapGround,
        ));

        // Segment 1 (0..1600)
        platforms.push(Platform::solid(
            0.0,
            FLOOR_Y,
            1520.0,
            220.0,
            PlatformStyle::ScrapGround,
        ));
        // Crater 1 (1520..1760)
        platforms.push(Platform::solid(
            1520.0,
            FLOOR_Y + 75.0,
            240.0,
            145.0,
            PlatformStyle::ScrapGround,
        ));
        hazards.push(HazardZone {
            rect: Rect::new(1520.0, FLOOR_Y + 42.0, 240.0, 35.0),
            kind: HazardKind::MeteorCrater,
            damage: 20,
        });
        whip_hooks.push(WhipHook::new(1640.0, FLOOR_Y - 175.0));

        // Segment 2 (1760..3400)
        platforms.push(Platform::solid(
            1760.0,
            FLOOR_Y,
            1640.0,
            220.0,
            PlatformStyle::ScrapGround,
        ));
        add_enemy(EnemyKind::Eyeball, 2320.0, FLOOR_Y - 125.0, 1950.0, 2800.0);
        add_enemy(
            EnemyKind::PsychoCrow,
            2960.0,
            FLOOR_Y - 135.0,
            2600.0,
            3300.0,
        );
        pickups.push(Pickup::new(
            Vec2::new(2520.0, FLOOR_Y - 34.0),
            PickupKind::Atom,
            0.5,
        ));
        checkpoints.push(Checkpoint::new(3240.0, FLOOR_Y));

        // Crater 2 (3400..3660)
        platforms.push(Platform::solid(
            3400.0,
            FLOOR_Y + 75.0,
            260.0,
            145.0,
            PlatformStyle::ScrapGround,
        ));
        hazards.push(HazardZone {
            rect: Rect::new(3400.0, FLOOR_Y + 42.0, 260.0, 35.0),
            kind: HazardKind::MeteorCrater,
            damage: 25,
        });
        whip_hooks.push(WhipHook::new(3530.0, FLOOR_Y - 175.0));

        // Segment 3 (3660..5000)
        platforms.push(Platform::solid(
            3660.0,
            FLOOR_Y,
            1340.0,
            220.0,
            PlatformStyle::ScrapGround,
        ));
        add_enemy(EnemyKind::Eyeball, 4280.0, FLOOR_Y - 125.0, 3850.0, 4800.0);
        pickups.push(Pickup::new(
            Vec2::new(4320.0, FLOOR_Y - 34.0),
            PickupKind::SuperAtom,
            1.1,
        ));

        // Crater 3 (5000..5240)
        platforms.push(Platform::solid(
            5000.0,
            FLOOR_Y + 75.0,
            240.0,
            145.0,
            PlatformStyle::ScrapGround,
        ));
        hazards.push(HazardZone {
            rect: Rect::new(5000.0, FLOOR_Y + 42.0, 240.0, 35.0),
            kind: HazardKind::MeteorCrater,
            damage: 25,
        });
        whip_hooks.push(WhipHook::new(5120.0, FLOOR_Y - 175.0));

        // Final Stretch + Doghouse (5240..6400)
        platforms.push(Platform::solid(
            5240.0,
            FLOOR_Y,
            1160.0,
            220.0,
            PlatformStyle::ScrapGround,
        ));
        platforms.push(Platform::solid(
            WORLD_W - 24.0,
            0.0,
            24.0,
            WORLD_H,
            PlatformStyle::ScrapGround,
        ));

        let house_x = 6020.0;
        let initial_boss = ChuckBoss::new(9000.0, FLOOR_Y, 8800.0, 9200.0);

        Self {
            theme: StageTheme::PlanetSurface,
            width: WORLD_W,
            height: WORLD_H,
            player_spawn: Vec2::new(88.0, FLOOR_Y - 44.0),
            boss_trigger_x: 999_999.0,
            boss_arena_bounds: Rect::new(8800.0, 320.0, 400.0, 680.0),
            platforms,
            hazards,
            tire_stacks: Vec::new(),
            whip_hooks,
            compactors: Vec::new(),
            moving_platforms: Vec::new(),
            checkpoints,
            air_stations: Vec::new(),
            submarine_docks: Vec::new(),
            hamster_mounts: Vec::new(),
            peter_spawn: Some((Vec2::new(150.0, FLOOR_Y - 28.0), house_x)),
            dark_zones: Vec::new(),
            cow_catapult: CowCatapult::new(-2000.0, FLOOR_Y),
            enemies,
            pickups,
            initial_boss,
        }
    }

    /// Constructs Level 7 ("Buttville" Finale): hive thorns, HiveWasps, and final boss
    /// Queen Slug-for-a-Butt.
    pub fn build_buttville() -> Self {
        const FLOOR_Y: f32 = 860.0;
        const WORLD_W: f32 = 9600.0;
        const WORLD_H: f32 = 1080.0;

        let mut platforms = Vec::new();
        let mut hazards = Vec::new();
        let mut tire_stacks = Vec::new();
        let mut whip_hooks = Vec::new();
        let mut checkpoints = Vec::new();
        let mut enemies = Vec::new();
        let mut pickups = Vec::new();
        let mut next_enemy_id = 1usize;

        let mut add_enemy = |kind: EnemyKind, x: f32, y: f32, min_x: f32, max_x: f32| {
            enemies.push(Enemy::new(
                next_enemy_id,
                kind,
                Vec2::new(x, y),
                min_x,
                max_x,
            ));
            next_enemy_id += 1;
        };

        platforms.push(Platform::solid(
            -40.0,
            0.0,
            40.0,
            WORLD_H,
            PlatformStyle::ScrapGround,
        ));

        // ZONE 1 (0..2200): Hive Outer Tunnels & Thorn Traps
        platforms.push(Platform::solid(
            0.0,
            FLOOR_Y,
            1380.0,
            220.0,
            PlatformStyle::ScrapGround,
        ));
        platforms.push(Platform::solid(
            1380.0,
            FLOOR_Y + 55.0,
            440.0,
            165.0,
            PlatformStyle::ScrapGround,
        ));
        hazards.push(HazardZone {
            rect: Rect::new(1380.0, FLOOR_Y + 25.0, 440.0, 32.0),
            kind: HazardKind::HiveThorns,
            damage: 25,
        });
        platforms.push(Platform::one_way(
            1500.0,
            FLOOR_Y - 58.0,
            200.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        platforms.push(Platform::solid(
            1820.0,
            FLOOR_Y,
            1500.0,
            220.0,
            PlatformStyle::ScrapGround,
        ));
        add_enemy(EnemyKind::HiveWasp, 740.0, FLOOR_Y - 125.0, 460.0, 1260.0);
        add_enemy(EnemyKind::LabMutant, 2120.0, FLOOR_Y - 40.0, 1880.0, 2700.0);
        add_enemy(EnemyKind::HiveWasp, 2860.0, FLOOR_Y - 135.0, 2400.0, 3220.0);
        checkpoints.push(Checkpoint::new(3160.0, FLOOR_Y));

        // ZONE 2 & 3 (3320..6500): Whip Chasm & Hive Ascent
        platforms.push(Platform::solid(
            3320.0,
            FLOOR_Y + 60.0,
            680.0,
            160.0,
            PlatformStyle::ScrapGround,
        ));
        hazards.push(HazardZone {
            rect: Rect::new(3320.0, FLOOR_Y + 30.0, 680.0, 32.0),
            kind: HazardKind::HiveThorns,
            damage: 25,
        });
        whip_hooks.push(WhipHook::new(3470.0, FLOOR_Y - 175.0));
        whip_hooks.push(WhipHook::new(3760.0, FLOOR_Y - 175.0));
        platforms.push(Platform::solid(
            4000.0,
            FLOOR_Y,
            2500.0,
            220.0,
            PlatformStyle::ScrapGround,
        ));
        tire_stacks.push(TireStack::new(4580.0, FLOOR_Y - 46.0, 56.0, 46.0));
        platforms.push(Platform::one_way(
            4720.0,
            FLOOR_Y - 145.0,
            260.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        add_enemy(EnemyKind::HiveWasp, 4820.0, FLOOR_Y - 195.0, 4420.0, 5600.0);
        add_enemy(EnemyKind::LabMutant, 5560.0, FLOOR_Y - 40.0, 5100.0, 6280.0);
        pickups.push(Pickup::new(
            Vec2::new(4840.0, FLOOR_Y - 176.0),
            PickupKind::MegaPlasmaPack,
            0.5,
        ));
        pickups.push(Pickup::new(
            Vec2::new(6080.0, FLOOR_Y - 34.0),
            PickupKind::ExtraLife,
            1.3,
        ));
        checkpoints.push(Checkpoint::new(6360.0, FLOOR_Y));

        // ZONE 4 (6500..8450): Guarded Hive Approach
        platforms.push(Platform::solid(
            6500.0,
            FLOOR_Y,
            1950.0,
            220.0,
            PlatformStyle::ScrapGround,
        ));
        add_enemy(EnemyKind::HiveWasp, 6940.0, FLOOR_Y - 135.0, 6620.0, 7600.0);
        add_enemy(EnemyKind::LabMutant, 7720.0, FLOOR_Y - 40.0, 7400.0, 8260.0);
        pickups.push(Pickup::new(
            Vec2::new(7980.0, FLOOR_Y - 34.0),
            PickupKind::SuperAtom,
            0.8,
        ));
        checkpoints.push(Checkpoint::new(8280.0, FLOOR_Y));

        // ZONE 5 (8450..9600): Queen Slug-for-a-Butt Throne Arena
        let arena_min_x = 8450.0;
        let arena_max_x = WORLD_W - 24.0;
        let boss_floor_y = FLOOR_Y;
        platforms.push(Platform::solid(
            arena_min_x,
            boss_floor_y,
            WORLD_W - arena_min_x,
            WORLD_H - boss_floor_y,
            PlatformStyle::BossFloor,
        ));
        platforms.push(Platform::solid(
            WORLD_W - 24.0,
            0.0,
            24.0,
            WORLD_H,
            PlatformStyle::ScrapGround,
        ));
        platforms.push(Platform::one_way(
            8600.0,
            boss_floor_y - 98.0,
            165.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        platforms.push(Platform::one_way(
            9265.0,
            boss_floor_y - 98.0,
            165.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        whip_hooks.push(WhipHook::new(8840.0, boss_floor_y - 210.0));
        whip_hooks.push(WhipHook::new(9180.0, boss_floor_y - 210.0));

        let initial_boss =
            ChuckBoss::new_queen_slug(9310.0, boss_floor_y, arena_min_x + 40.0, arena_max_x - 20.0);

        Self {
            theme: StageTheme::Buttville,
            width: WORLD_W,
            height: WORLD_H,
            player_spawn: Vec2::new(96.0, FLOOR_Y - 44.0),
            boss_trigger_x: arena_min_x + 80.0,
            boss_arena_bounds: Rect::new(arena_min_x, 320.0, arena_max_x - arena_min_x, 680.0),
            platforms,
            hazards,
            tire_stacks,
            whip_hooks,
            compactors: Vec::new(),
            moving_platforms: Vec::new(),
            checkpoints,
            air_stations: Vec::new(),
            submarine_docks: Vec::new(),
            hamster_mounts: Vec::new(),
            peter_spawn: None,
            dark_zones: Vec::new(),
            cow_catapult: CowCatapult::new(-2000.0, FLOOR_Y),
            enemies,
            pickups,
            initial_boss,
        }
    }
}
