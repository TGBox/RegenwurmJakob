//! Stage layout builder.

use super::*;

impl LevelData {
    /// Constructs Level 3 ("Down the Tubes") across 5 zones: toilets that flush Jakob through pipes,
    /// Bathysphere submarine cavern with AirStations, and the Mecha-Feline boss arena.
    pub fn build_down_the_tubes() -> Self {
        const FLOOR_Y: f32 = 860.0;
        const WORLD_W: f32 = 9600.0;
        const WORLD_H: f32 = 1080.0;

        let mut platforms = Vec::new();
        let mut hazards = Vec::new();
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

        // Heights are measured upwards from the ground.
        let ground = |platforms: &mut Vec<Platform>, x: f32, w: f32, height: f32| {
            let y = FLOOR_Y - height;
            let style = PlatformStyle::ScrapGround;
            platforms.push(Platform::solid(x, y, w, WORLD_H - y, style));
        };
        let tower = |platforms: &mut Vec<Platform>, x: f32, w: f32, h: f32| {
            let style = PlatformStyle::CarPile;
            platforms.push(Platform::solid(x, FLOOR_Y - h, w, h, style));
        };
        let gallery = |platforms: &mut Vec<Platform>, x: f32, height: f32, w: f32| {
            let style = PlatformStyle::SteelGirder;
            platforms.push(Platform::one_way(x, FLOOR_Y - height, w, 18.0, style));
        };
        let mut mines = |platforms: &mut Vec<Platform>, x: f32, w: f32| {
            ground(platforms, x, w, -60.0);
            hazards.push(HazardZone {
                rect: Rect::new(x, FLOOR_Y + 34.0, w, 30.0),
                kind: HazardKind::UnderwaterMine,
                damage: 25,
            });
        };
        let mut loot = |x: f32, height: f32, kind: PickupKind| {
            let phase = pickups.len() as f32 * 0.7;
            pickups.push(Pickup::new(Vec2::new(x, FLOOR_Y - height), kind, phase));
        };
        // Every pipe starts in a toilet on the ground and goes down first.
        let bowl_y = FLOOR_Y - FlushPipe::BOWL_HEIGHT;
        let flush = |x: f32, down: f32, across: f32, up: f32| {
            let bottom = bowl_y + down;
            FlushPipe::new(vec![
                Vec2::new(x, bowl_y),
                Vec2::new(x, bottom),
                Vec2::new(x + across, bottom),
                Vec2::new(x + across, bottom - up),
            ])
        };

        platforms.push(Platform::solid(
            -32.0,
            0.0,
            32.0,
            WORLD_H,
            PlatformStyle::SteelGirder,
        ));

        // ZONE 1 (0..2050): the first tower can only be passed through the drain.
        ground(&mut platforms, 0.0, 2050.0, 0.0);
        gallery(&mut platforms, 380.0, 110.0, 170.0);
        loot(465.0, 142.0, PickupKind::Atom);
        tower(&mut platforms, 780.0, 130.0, 300.0);
        gallery(&mut platforms, 1050.0, 310.0, 220.0);
        loot(1160.0, 342.0, PickupKind::MegaPlasmaPack);
        gallery(&mut platforms, 1310.0, 190.0, 170.0);
        loot(1395.0, 222.0, PickupKind::PlasmaCell);
        gallery(&mut platforms, 1730.0, 400.0, 230.0);
        loot(1770.0, 432.0, PickupKind::Atom);
        loot(1915.0, 432.0, PickupKind::SuperAtom);
        add_enemy(EnemyKind::TubeFish, 480.0, FLOOR_Y - 230.0, 330.0, 740.0);
        add_enemy(EnemyKind::GuardDog, 1240.0, FLOOR_Y - 30.0, 1130.0, 1420.0);
        add_enemy(EnemyKind::TubeFish, 1560.0, FLOOR_Y - 235.0, 1340.0, 1700.0);

        // ZONE 2 (2050..3960): mines around an island with two toilets. One leads on, the
        // other one back to the attic of zone 1.
        mines(&mut platforms, 2050.0, 330.0);
        ground(&mut platforms, 2380.0, 250.0, 0.0);
        mines(&mut platforms, 2630.0, 320.0);
        ground(&mut platforms, 2950.0, 1010.0, 0.0);
        loot(2215.0, 90.0, PickupKind::PlasmaCell);
        loot(2790.0, 90.0, PickupKind::Atom);
        tower(&mut platforms, 3290.0, 130.0, 96.0);
        gallery(&mut platforms, 3450.0, 185.0, 190.0);
        loot(3545.0, 217.0, PickupKind::SuperAtom);
        loot(3355.0, 128.0, PickupKind::PlasmaCell);
        add_enemy(EnemyKind::TubeFish, 2230.0, FLOOR_Y - 220.0, 2070.0, 2360.0);
        add_enemy(EnemyKind::TubeFish, 2790.0, FLOOR_Y - 200.0, 2650.0, 2940.0);
        add_enemy(EnemyKind::GuardDog, 3560.0, FLOOR_Y - 30.0, 3450.0, 3720.0);
        checkpoints.push(Checkpoint::new(1600.0, FLOOR_Y));
        checkpoints.push(Checkpoint::new(3820.0, FLOOR_Y));
        let pipes = vec![
            flush(620.0, 96.0, 384.0, 384.0),
            flush(1500.0, 96.0, 288.0, 528.0),
            flush(1960.0, 144.0, 528.0, 192.0),
            flush(2576.0, 144.0, 528.0, 192.0),
            flush(2424.0, 192.0, -528.0, 624.0),
        ];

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
            arena_min_x + 10.0,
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
            tire_stacks: Vec::new(),
            whip_hooks,
            compactors: Vec::new(),
            moving_platforms: Vec::new(),
            checkpoints,
            air_stations,
            submarine_docks,
            hamster_mounts: Vec::new(),
            peter_spawn: None,
            trumpets: Vec::new(),
            pipes,
            dark_zones: Vec::new(),
            cow_catapult,
            enemies,
            pickups,
            initial_boss,
        }
    }
}
