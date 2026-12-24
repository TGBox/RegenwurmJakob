//! Stage layout builder.

use super::*;

impl LevelData {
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
        checkpoints.push(Checkpoint::new(1090.0, FLOOR_Y));
        checkpoints.push(Checkpoint::new(3240.0, FLOOR_Y));
        checkpoints.push(Checkpoint::new(4460.0, FLOOR_Y));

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
