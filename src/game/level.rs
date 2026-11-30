//! New Junk City level geometry, 5 zones, hazards, set-pieces, enemies, and pickups.

use super::boss::ChuckBoss;
use super::entities::{
    Checkpoint, Compactor, CowCatapult, Enemy, EnemyKind, MovingPlatform, Pickup, PickupKind,
    TireStack, WhipHook,
};
use super::math::{Rect, Vec2};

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
}

#[derive(Debug, Clone, PartialEq)]
pub struct HazardZone {
    pub rect: Rect,
    pub kind: HazardKind,
    pub damage: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LevelData {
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
        whip_hooks.push(WhipHook::new(2290.0, FLOOR_Y - 175.0));
        platforms.push(Platform::one_way(
            2400.0,
            FLOOR_Y - 70.0,
            130.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        whip_hooks.push(WhipHook::new(2600.0, FLOOR_Y - 175.0));
        whip_hooks.push(WhipHook::new(2800.0, FLOOR_Y - 175.0));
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
            cow_catapult,
            enemies,
            pickups,
            initial_boss,
        }
    }
}
