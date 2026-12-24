//! Stage layout builder.

use super::*;

impl LevelData {
    /// Constructs Level 2 ("What the Heck?"), an office of several floors above a lake of lava:
    /// filing towers block the ground, paternosters carry Jakob over them.
    pub fn build_what_the_heck() -> Self {
        const FLOOR_Y: f32 = 860.0;
        const WORLD_W: f32 = 9600.0;
        const WORLD_H: f32 = 1080.0;

        let mut platforms = Vec::new();
        let mut hazards = Vec::new();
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
        // Heights are measured upwards from the ground floor.
        let ground = |platforms: &mut Vec<Platform>, x: f32, w: f32, height: f32| {
            let y = FLOOR_Y - height;
            let style = PlatformStyle::ScrapGround;
            platforms.push(Platform::solid(x, y, w, WORLD_H - y, style));
        };
        let tower = |platforms: &mut Vec<Platform>, x: f32, w: f32, foot: f32, h: f32| {
            let y = FLOOR_Y - foot - h;
            platforms.push(Platform::solid(x, y, w, h, PlatformStyle::CarPile));
        };
        let gallery = |platforms: &mut Vec<Platform>, x: f32, height: f32, w: f32| {
            let style = PlatformStyle::SteelGirder;
            platforms.push(Platform::one_way(x, FLOOR_Y - height, w, 18.0, style));
        };
        let mut lava = |platforms: &mut Vec<Platform>, x: f32, w: f32| {
            ground(platforms, x, w, -60.0);
            hazards.push(HazardZone {
                rect: Rect::new(x, FLOOR_Y + 34.0, w, 30.0),
                kind: HazardKind::Lava,
                damage: 25,
            });
        };
        let mut paternoster = |x: f32, low: f32, high: f32, w: f32| {
            let from = Vec2::new(x, FLOOR_Y - low);
            let to = Vec2::new(x + w, FLOOR_Y - high);
            moving_platforms.extend(MovingPlatform::paternoster(from, to));
        };
        let mut loot = |x: f32, height: f32, kind: PickupKind| {
            let phase = pickups.len() as f32 * 0.7;
            pickups.push(Pickup::new(Vec2::new(x, FLOOR_Y - height), kind, phase));
        };

        platforms.push(Platform::solid(
            -32.0,
            0.0,
            32.0,
            WORLD_H,
            PlatformStyle::SteelGirder,
        ));

        // ZONE 1 (0..2050): waiting room. The first filing tower is too high to jump.
        ground(&mut platforms, 0.0, 2050.0, 0.0);
        tower(&mut platforms, 420.0, 150.0, 0.0, 74.0);
        gallery(&mut platforms, 630.0, 152.0, 160.0);
        loot(710.0, 184.0, PickupKind::Atom);
        paternoster(860.0, 14.0, 330.0, 170.0);
        loot(987.0, 400.0, PickupKind::MegaPlasmaPack);
        tower(&mut platforms, 1180.0, 120.0, 0.0, 300.0);
        gallery(&mut platforms, 1340.0, 235.0, 250.0);
        gallery(&mut platforms, 1660.0, 235.0, 230.0);
        gallery(&mut platforms, 1500.0, 118.0, 190.0);
        loot(1465.0, 267.0, PickupKind::PlasmaCell);
        loot(1595.0, 150.0, PickupKind::Atom);
        loot(1840.0, 267.0, PickupKind::PlasmaCell);
        add_enemy(EnemyKind::Snowman, 710.0, FLOOR_Y - 42.0, 600.0, 820.0);
        add_enemy(EnemyKind::DemonImp, 640.0, FLOOR_Y - 235.0, 440.0, 820.0);
        add_enemy(EnemyKind::Snowman, 1760.0, FLOOR_Y - 277.0, 1665.0, 1850.0);
        add_enemy(EnemyKind::GuardDog, 1500.0, FLOOR_Y - 30.0, 1330.0, 1880.0);

        // ZONE 2 (2050..3960): paternoster above the lava, then the filing department.
        lava(&mut platforms, 2050.0, 700.0);
        gallery(&mut platforms, 2130.0, 50.0, 110.0);
        paternoster(2290.0, 14.0, 270.0, 180.0);
        loot(2422.0, 345.0, PickupKind::Atom);
        gallery(&mut platforms, 2620.0, 70.0, 100.0);
        ground(&mut platforms, 2750.0, 580.0, 110.0);
        tower(&mut platforms, 2960.0, 160.0, 110.0, 84.0);
        gallery(&mut platforms, 2790.0, 290.0, 150.0);
        loot(3040.0, 226.0, PickupKind::PlasmaCell);
        loot(2865.0, 322.0, PickupKind::SuperAtom);
        lava(&mut platforms, 3330.0, 260.0);
        whip_hooks.push(WhipHook::new(3460.0, FLOOR_Y - 270.0));
        ground(&mut platforms, 3590.0, 370.0, 0.0);
        add_enemy(EnemyKind::DemonImp, 2560.0, FLOOR_Y - 215.0, 2300.0, 2720.0);
        add_enemy(EnemyKind::GuardDog, 3180.0, FLOOR_Y - 140.0, 3130.0, 3300.0);
        add_enemy(EnemyKind::Snowman, 3680.0, FLOOR_Y - 42.0, 3610.0, 3780.0);
        checkpoints.push(Checkpoint::new(1960.0, FLOOR_Y));
        checkpoints.push(Checkpoint::new(3820.0, FLOOR_Y));

        // ZONE 3 (3960..5720): catapult, and an attic that only the paternoster reaches.
        ground(&mut platforms, 3960.0, 1760.0, 0.0);
        paternoster(4160.0, 14.0, 430.0, 170.0);
        gallery(&mut platforms, 4460.0, 410.0, 320.0);
        loot(4560.0, 442.0, PickupKind::ExtraLife);
        loot(4700.0, 442.0, PickupKind::MegaPlasmaPack);
        gallery(&mut platforms, 4680.0, 165.0, 170.0);
        let cow_catapult = CowCatapult::new(4900.0, FLOOR_Y);
        tower(&mut platforms, 5230.0, 110.0, 0.0, 100.0);
        tower(&mut platforms, 5340.0, 120.0, 0.0, 200.0);
        loot(5400.0, 232.0, PickupKind::PlasmaCell);
        loot(5560.0, 34.0, PickupKind::Atom);
        add_enemy(EnemyKind::DemonImp, 4640.0, FLOOR_Y - 500.0, 4400.0, 4800.0);
        add_enemy(EnemyKind::Snowman, 4560.0, FLOOR_Y - 42.0, 4440.0, 4800.0);
        add_enemy(EnemyKind::DemonImp, 5560.0, FLOOR_Y - 200.0, 5470.0, 5690.0);

        // ZONE 4 (5720..8480): hall of stamps that come down in a wave, then the lava lake.
        platforms.push(Platform::solid(
            5720.0,
            FLOOR_Y,
            1180.0,
            220.0,
            PlatformStyle::Conveyor,
        ));
        platforms.push(Platform::solid(
            5830.0,
            FLOOR_Y - 240.0,
            980.0,
            26.0,
            PlatformStyle::SteelGirder,
        ));
        for i in 0..5 {
            let x = 5890.0 + i as f32 * 185.0;
            let phase = 2.8 - i as f32 * 0.38;
            compactors.push(Compactor::new(x, FLOOR_Y - 214.0, 78.0, 46.0, 168.0, phase));
        }
        loot(6020.0, 34.0, PickupKind::Atom);
        loot(6390.0, 34.0, PickupKind::PlasmaCell);
        lava(&mut platforms, 6900.0, 800.0);
        paternoster(6960.0, 14.0, 280.0, 190.0);
        loot(7097.0, 355.0, PickupKind::Atom);
        whip_hooks.push(WhipHook::new(7390.0, FLOOR_Y - 270.0));
        gallery(&mut platforms, 7530.0, 110.0, 120.0);
        ground(&mut platforms, 7700.0, 780.0, 60.0);
        tower(&mut platforms, 7870.0, 150.0, 60.0, 80.0);
        gallery(&mut platforms, 8050.0, 235.0, 160.0);
        loot(8130.0, 267.0, PickupKind::SuperAtom);
        loot(8210.0, 94.0, PickupKind::MegaPlasmaPack);
        add_enemy(EnemyKind::Snowman, 6840.0, FLOOR_Y - 42.0, 6820.0, 6890.0);
        add_enemy(EnemyKind::DemonImp, 7480.0, FLOOR_Y - 230.0, 7260.0, 7680.0);
        add_enemy(EnemyKind::GuardDog, 8160.0, FLOOR_Y - 90.0, 8040.0, 8390.0);
        checkpoints.push(Checkpoint::new(5620.0, FLOOR_Y));
        checkpoints.push(Checkpoint::new(8320.0, FLOOR_Y - 60.0));

        // ZONE 5 (8480..9600): the office of Oberamtsrat Locher.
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
            arena_min_x + 10.0,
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
            tire_stacks: Vec::new(),
            whip_hooks,
            compactors,
            moving_platforms,
            checkpoints,
            air_stations: Vec::new(),
            submarine_docks: Vec::new(),
            hamster_mounts: Vec::new(),
            peter_spawn: None,
            trumpets: Vec::new(),
            pipes: Vec::new(),
            dark_zones: Vec::new(),
            cow_catapult,
            enemies,
            pickups,
            initial_boss,
        }
    }
}
