//! Stage layout builder.

use super::*;

impl LevelData {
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
        checkpoints.push(Checkpoint::new(2060.0, FLOOR_Y));
        checkpoints.push(Checkpoint::new(4260.0, FLOOR_Y));

        // ZONE 3 (4400..7000): Pocket-Hamster Sprint Track!
        // Spilled soup to jump over, tables in the way, and rows of brains for the vacuum cleaner.
        const POOLS: [(f32, f32); 4] = [
            (5010.0, 130.0),
            (5560.0, 150.0),
            (6130.0, 140.0),
            (6560.0, 150.0),
        ];
        let mut belt_x = 4400.0;
        for (x, w) in POOLS.into_iter().chain([(7000.0, 0.0)]) {
            platforms.push(Platform::solid(
                belt_x,
                FLOOR_Y,
                x - belt_x,
                220.0,
                PlatformStyle::Conveyor,
            ));
            belt_x = x + w;
            if w == 0.0 {
                break;
            }
            platforms.push(Platform::solid(
                x,
                FLOOR_Y + 55.0,
                w,
                165.0,
                PlatformStyle::ScrapGround,
            ));
            hazards.push(HazardZone {
                rect: Rect::new(x, FLOOR_Y + 26.0, w, 32.0),
                kind: HazardKind::AcidVat,
                damage: 20,
            });
        }
        for x in [5330.0, 5880.0, 6380.0] {
            platforms.push(Platform::solid(
                x,
                FLOOR_Y - 56.0,
                64.0,
                56.0,
                PlatformStyle::CarPile,
            ));
        }
        hamster_mounts.push(HamsterMount::new(4520.0, FLOOR_Y, true));
        hamster_mounts.push(HamsterMount::new(6840.0, FLOOR_Y, false));
        // (first of the row, how many)
        for (row_x, count) in [
            (4730.0, 3),
            (5180.0, 2),
            (5440.0, 2),
            (5740.0, 2),
            (5990.0, 2),
            (6300.0, 1),
            (6470.0, 1),
        ] {
            for i in 0..count {
                let x = row_x + i as f32 * 58.0;
                add_enemy(EnemyKind::LabMutant, x, FLOOR_Y - 40.0, x - 14.0, x + 14.0);
            }
        }
        add_enemy(EnemyKind::Eyeball, 5075.0, FLOOR_Y - 175.0, 4960.0, 5190.0);
        add_enemy(EnemyKind::Eyeball, 6200.0, FLOOR_Y - 185.0, 6080.0, 6320.0);
        pickups.push(Pickup::new(
            Vec2::new(5635.0, FLOOR_Y - 118.0),
            PickupKind::PlasmaCell,
            0.5,
        ));
        pickups.push(Pickup::new(
            Vec2::new(6200.0, FLOOR_Y - 118.0),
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
        checkpoints.push(Checkpoint::new(7070.0, FLOOR_Y));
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
            arena_min_x + 10.0,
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
            trumpets: Vec::new(),
            pipes: Vec::new(),
            dark_zones: vec![(2250.0, 4250.0)],
            cow_catapult: CowCatapult::new(-2000.0, FLOOR_Y),
            enemies,
            pickups,
            initial_boss,
        }
    }
}
