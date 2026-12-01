//! Stage layout builder.

use super::*;

impl LevelData {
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
}
