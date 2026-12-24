//! Stage layout builder for the original bonus stage "Der Kompostkeller".

use super::*;

impl LevelData {
    /// Constructs the bonus stage: a damp compost cellar with rot-sludge pools, root ledges,
    /// whip-hook crossings, mold spores, armored woodlice and the tuber king boss.
    pub fn build_compost_cellar() -> Self {
        const FLOOR_Y: f32 = 860.0;
        const WORLD_W: f32 = 7800.0;
        const WORLD_H: f32 = 1080.0;
        const SLUDGE_DAMAGE: i32 = 18;

        let mut platforms = Vec::new();
        let mut hazards = Vec::new();
        let mut whip_hooks = Vec::new();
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
        let ground = |platforms: &mut Vec<Platform>, x: f32, w: f32, y: f32| {
            platforms.push(Platform::solid(
                x,
                y,
                w,
                WORLD_H - y + 40.0,
                PlatformStyle::ScrapGround,
            ));
        };
        // Sludge pool: the hazard fills the bottom 30 px above the pool bed at `bed_y`.
        let sludge = |hazards: &mut Vec<HazardZone>, x: f32, w: f32, bed_y: f32| {
            hazards.push(HazardZone {
                rect: Rect::new(x, bed_y - 30.0, w, 30.0),
                kind: HazardKind::RotSludge,
                damage: SLUDGE_DAMAGE,
            });
        };

        // Left boundary wall.
        ground(&mut platforms, -40.0, 40.0, 0.0);

        // ZONE 1 (0..2000): cellar stairs and the first sludge pools.
        ground(&mut platforms, 0.0, 900.0, FLOOR_Y);
        sludge(&mut hazards, 900.0, 260.0, FLOOR_Y + 70.0);
        ground(&mut platforms, 900.0, 260.0, FLOOR_Y + 70.0);
        ground(&mut platforms, 1160.0, 840.0, FLOOR_Y);
        add_enemy(EnemyKind::Woodlouse, 520.0, FLOOR_Y - 22.0, 300.0, 860.0);
        add_enemy(EnemyKind::MoldSpore, 1030.0, FLOOR_Y - 150.0, 920.0, 1140.0);
        add_enemy(EnemyKind::Woodlouse, 1500.0, FLOOR_Y - 22.0, 1200.0, 1960.0);
        add_enemy(
            EnemyKind::MoldSpore,
            1800.0,
            FLOOR_Y - 190.0,
            1620.0,
            1960.0,
        );
        pickups.push(Pickup::new(
            Vec2::new(1030.0, FLOOR_Y - 70.0),
            PickupKind::Atom,
            0.0,
        ));
        pickups.push(Pickup::new(
            Vec2::new(1720.0, FLOOR_Y - 40.0),
            PickupKind::PlasmaCell,
            0.0,
        ));

        // ZONE 2 (2000..4300): the great sludge basin, crossed by root ledges and whip hooks.
        checkpoints.push(Checkpoint::new(2040.0, FLOOR_Y));
        ground(&mut platforms, 2000.0, 220.0, FLOOR_Y);
        sludge(&mut hazards, 2220.0, 1840.0, FLOOR_Y + 70.0);
        ground(&mut platforms, 2220.0, 1840.0, FLOOR_Y + 70.0);
        for (x, y, w) in [
            (2300.0, FLOOR_Y - 70.0, 150.0),
            (2560.0, FLOOR_Y - 140.0, 130.0),
            (3420.0, FLOOR_Y - 120.0, 140.0),
            (3720.0, FLOOR_Y - 60.0, 160.0),
        ] {
            platforms.push(Platform::one_way(x, y, w, 18.0, PlatformStyle::SteelGirder));
        }
        whip_hooks.push(WhipHook::new(2880.0, FLOOR_Y - 330.0));
        whip_hooks.push(WhipHook::new(3170.0, FLOOR_Y - 320.0));
        add_enemy(
            EnemyKind::MoldSpore,
            2620.0,
            FLOOR_Y - 260.0,
            2480.0,
            2760.0,
        );
        add_enemy(
            EnemyKind::MoldSpore,
            3300.0,
            FLOOR_Y - 250.0,
            3180.0,
            3460.0,
        );
        add_enemy(EnemyKind::Woodlouse, 3760.0, FLOOR_Y - 82.0, 3720.0, 3860.0);
        pickups.push(Pickup::new(
            Vec2::new(3030.0, FLOOR_Y - 380.0),
            PickupKind::ExtraLife,
            0.0,
        ));
        // Cabbage leaves: whoever stands still sinks into the sludge.
        for x in [2720.0, 2880.0, 3040.0, 3200.0, 3570.0, 3900.0] {
            moving_platforms.push(MovingPlatform::leaf(Vec2::new(x, FLOOR_Y + 9.0)));
        }
        for x in [2932.0, 3252.0, 3622.0] {
            pickups.push(Pickup::new(
                Vec2::new(x, FLOOR_Y - 34.0),
                PickupKind::Atom,
                x * 0.01,
            ));
        }
        ground(&mut platforms, 4060.0, 240.0, FLOOR_Y);

        // ZONE 3 (4300..6300): root terraces stepping up toward the tuber chamber.
        checkpoints.push(Checkpoint::new(4140.0, FLOOR_Y));
        ground(&mut platforms, 4300.0, 520.0, FLOOR_Y - 60.0);
        // Shallow pool: both banks stay within a single jump.
        sludge(&mut hazards, 4820.0, 200.0, FLOOR_Y + 10.0);
        ground(&mut platforms, 4820.0, 200.0, FLOOR_Y + 10.0);
        ground(&mut platforms, 5020.0, 460.0, FLOOR_Y - 90.0);
        platforms.push(Platform::one_way(
            5160.0,
            FLOOR_Y - 220.0,
            170.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));
        ground(&mut platforms, 5480.0, 820.0, FLOOR_Y);
        add_enemy(EnemyKind::Woodlouse, 4560.0, FLOOR_Y - 82.0, 4340.0, 4790.0);
        add_enemy(
            EnemyKind::MoldSpore,
            4920.0,
            FLOOR_Y - 210.0,
            4840.0,
            5000.0,
        );
        add_enemy(
            EnemyKind::Woodlouse,
            5250.0,
            FLOOR_Y - 112.0,
            5040.0,
            5460.0,
        );
        add_enemy(EnemyKind::Woodlouse, 5800.0, FLOOR_Y - 22.0, 5520.0, 6250.0);
        add_enemy(
            EnemyKind::MoldSpore,
            6050.0,
            FLOOR_Y - 180.0,
            5900.0,
            6260.0,
        );
        pickups.push(Pickup::new(
            Vec2::new(5240.0, FLOOR_Y - 260.0),
            PickupKind::MegaPlasmaPack,
            0.0,
        ));
        pickups.push(Pickup::new(
            Vec2::new(6150.0, FLOOR_Y - 40.0),
            PickupKind::Atom,
            0.0,
        ));

        // ZONE 4 (6300..7800): the tuber chamber (boss arena).
        checkpoints.push(Checkpoint::new(6360.0, FLOOR_Y));
        let arena_min_x = 6500.0;
        let arena_max_x = WORLD_W - 40.0;
        ground(&mut platforms, 6300.0, WORLD_W - 6300.0, FLOOR_Y);
        ground(&mut platforms, WORLD_W - 40.0, 40.0, 0.0);
        for x in [6640.0, 7380.0] {
            platforms.push(Platform::one_way(
                x,
                FLOOR_Y - 110.0,
                150.0,
                18.0,
                PlatformStyle::SteelGirder,
            ));
        }
        platforms.push(Platform::one_way(
            7000.0,
            FLOOR_Y - 210.0,
            170.0,
            18.0,
            PlatformStyle::SteelGirder,
        ));

        let initial_boss =
            ChuckBoss::new_tuber_king(7300.0, FLOOR_Y, arena_min_x + 10.0, arena_max_x - 20.0);

        Self {
            theme: StageTheme::CompostCellar,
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
            moving_platforms,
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
