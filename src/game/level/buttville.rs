//! Stage layout builder.

use super::*;

impl LevelData {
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
        checkpoints.push(Checkpoint::new(1900.0, FLOOR_Y));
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
        checkpoints.push(Checkpoint::new(4240.0, FLOOR_Y));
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
            ChuckBoss::new_queen_slug(9310.0, boss_floor_y, arena_min_x + 10.0, arena_max_x - 20.0);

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
            trumpets: Vec::new(),
            pipes: Vec::new(),
            dark_zones: Vec::new(),
            cow_catapult: CowCatapult::new(-2000.0, FLOOR_Y),
            enemies,
            pickups,
            initial_boss,
        }
    }
}
