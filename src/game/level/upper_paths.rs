//! Optional routes above the long flat stretches of the later stages: ledges, lifts and hooks
//! that lead to loot. The ground below stays passable on its own.

use super::*;

/// All stages with upper paths share this ground line.
const FLOOR_Y: f32 = 860.0;
/// Speed of the lifts in pixels per second.
const LIFT_SPEED: f32 = 85.0;

/// Heights are measured upwards from the ground, x is the left edge or the center of a point.
#[derive(Default)]
struct UpperPath {
    /// x, height, width
    ledges: &'static [(f32, f32, f32)],
    /// Leftmost x, rightmost x, height
    lifts: &'static [(f32, f32, f32)],
    hooks: &'static [(f32, f32)],
    /// x and the moment of its rhythm it starts with
    trumpets: &'static [(f32, f32)],
    loot: &'static [(f32, f32, PickupKind)],
    /// Kind, x, height of the ledge, patrol range
    guards: &'static [(EnemyKind, f32, f32, f32, f32)],
}

fn upper_path(theme: StageTheme) -> UpperPath {
    use PickupKind::*;
    match theme {
        StageTheme::Laboratory => UpperPath {
            ledges: &[
                (380.0, 112.0, 150.0),
                (600.0, 200.0, 180.0),
                (1620.0, 112.0, 150.0),
                (1840.0, 200.0, 220.0),
                // Out of the dark, up to where the light is.
                (3580.0, 180.0, 160.0),
                (3820.0, 250.0, 200.0),
            ],
            hooks: &[(3030.0, 260.0)],
            loot: &[
                (690.0, 232.0, Atom),
                (1700.0, 144.0, Atom),
                (2000.0, 232.0, PlasmaCell),
                (3030.0, 150.0, Atom),
                (3660.0, 212.0, PlasmaCell),
                (3920.0, 282.0, MegaPlasmaPack),
                (5075.0, 110.0, Atom),
                (5912.0, 130.0, Atom),
                (6635.0, 118.0, Atom),
                (7690.0, 190.0, Atom),
                (8090.0, 34.0, PlasmaCell),
            ],
            guards: &[(EnemyKind::LabMutant, 1980.0, 200.0, 1850.0, 2020.0)],
            ..Default::default()
        },
        StageTheme::PlanetSurface => UpperPath {
            ledges: &[
                (620.0, 112.0, 150.0),
                (840.0, 200.0, 170.0),
                (1180.0, 112.0, 150.0),
                (1980.0, 112.0, 150.0),
                (2200.0, 200.0, 170.0),
                (2760.0, 112.0, 160.0),
                (3860.0, 112.0, 150.0),
                (4080.0, 200.0, 170.0),
                (4580.0, 112.0, 150.0),
                (5380.0, 112.0, 150.0),
            ],
            lifts: &[(2420.0, 2640.0, 210.0)],
            // Hydrants that spray everybody into the air, the dumpling as well.
            trumpets: &[
                (440.0, 0.0),
                (805.0, 1.2),
                (2700.0, 0.6),
                (3060.0, 0.0),
                (4370.0, 1.6),
                (5720.0, 0.8),
            ],
            loot: &[
                (695.0, 144.0, Atom),
                (925.0, 232.0, MegaPlasmaPack),
                (1255.0, 144.0, PlasmaCell),
                (2055.0, 144.0, Atom),
                (2285.0, 232.0, Atom),
                (2840.0, 144.0, PlasmaCell),
                (4165.0, 232.0, ExtraLife),
                (4655.0, 144.0, Atom),
                (5455.0, 144.0, Atom),
                // Only the hydrants reach these.
                (440.0, 330.0, Atom),
                (805.0, 330.0, PlasmaCell),
                (2700.0, 330.0, Atom),
                (3060.0, 330.0, MegaPlasmaPack),
                (4370.0, 330.0, Atom),
                (5720.0, 330.0, PlasmaCell),
            ],
            ..Default::default()
        },
        StageTheme::Buttville => UpperPath {
            ledges: &[
                (320.0, 112.0, 150.0),
                (540.0, 200.0, 170.0),
                (980.0, 112.0, 160.0),
                (2060.0, 112.0, 150.0),
                (2280.0, 200.0, 220.0),
                (2660.0, 112.0, 160.0),
                (4140.0, 112.0, 160.0),
                (5180.0, 112.0, 150.0),
                (5400.0, 200.0, 200.0),
                (5900.0, 200.0, 190.0),
                (6700.0, 112.0, 150.0),
                (6920.0, 200.0, 170.0),
                (7480.0, 200.0, 220.0),
            ],
            lifts: &[(7110.0, 7350.0, 200.0)],
            hooks: &[(5750.0, 350.0)],
            trumpets: &[
                (860.0, 0.0),
                (2960.0, 0.0),
                (4380.0, 0.0),
                (5080.0, 1.5),
                (6560.0, 0.0),
                (7850.0, 0.0),
                (8060.0, 1.5),
            ],
            loot: &[
                (395.0, 144.0, Atom),
                (625.0, 232.0, PlasmaCell),
                (1060.0, 144.0, Atom),
                (2135.0, 144.0, Atom),
                (2440.0, 232.0, MegaPlasmaPack),
                (2740.0, 144.0, Atom),
                (3615.0, 190.0, Atom),
                (4220.0, 144.0, PlasmaCell),
                (5255.0, 144.0, Atom),
                (5995.0, 232.0, SuperAtom),
                (6775.0, 144.0, Atom),
                (7590.0, 232.0, MegaPlasmaPack),
                // Only the trumpets reach these.
                (860.0, 330.0, Atom),
                (2960.0, 330.0, PlasmaCell),
                (4380.0, 330.0, Atom),
                (6560.0, 330.0, PlasmaCell),
                (7850.0, 330.0, Atom),
                (8060.0, 330.0, MegaPlasmaPack),
            ],
            guards: &[
                (EnemyKind::LabMutant, 2400.0, 200.0, 2290.0, 2460.0),
                (EnemyKind::LabMutant, 7600.0, 200.0, 7490.0, 7660.0),
            ],
        },
        StageTheme::CompostCellar => UpperPath {
            ledges: &[
                (420.0, 112.0, 150.0),
                (640.0, 200.0, 160.0),
                (1320.0, 112.0, 150.0),
                (1540.0, 200.0, 170.0),
                (5620.0, 112.0, 150.0),
                (5840.0, 200.0, 190.0),
            ],
            loot: &[
                (495.0, 144.0, Atom),
                (720.0, 232.0, PlasmaCell),
                (1395.0, 144.0, Atom),
                (1625.0, 232.0, MegaPlasmaPack),
                (2625.0, 172.0, Atom),
                (3490.0, 152.0, PlasmaCell),
                (4560.0, 140.0, Atom),
                (5695.0, 144.0, Atom),
                (5935.0, 232.0, SuperAtom),
            ],
            guards: &[(EnemyKind::Woodlouse, 5960.0, 200.0, 5850.0, 5990.0)],
            ..Default::default()
        },
        // These are dense already.
        StageTheme::Junkyard | StageTheme::Hell | StageTheme::Underwater => UpperPath::default(),
    }
}

impl LevelData {
    pub fn add_upper_path(&mut self) {
        let path = upper_path(self.theme);
        for &(x, height, w) in path.ledges {
            let y = FLOOR_Y - height;
            self.platforms
                .push(Platform::one_way(x, y, w, 18.0, PlatformStyle::SteelGirder));
        }
        for &(from, to, height) in path.lifts {
            let y = FLOOR_Y - height;
            self.moving_platforms.push(MovingPlatform::new(
                Vec2::new(from, y),
                Vec2::new(to, y),
                Vec2::new(112.0, 20.0),
                LIFT_SPEED,
            ));
        }
        for &(x, height) in path.hooks {
            self.whip_hooks.push(WhipHook::new(x, FLOOR_Y - height));
        }
        for &(x, timer) in path.trumpets {
            self.trumpets
                .push(Trumpet::new(Vec2::new(x, FLOOR_Y), timer));
        }
        for (i, &(x, height, kind)) in path.loot.iter().enumerate() {
            let pos = Vec2::new(x, FLOOR_Y - height);
            self.pickups.push(Pickup::new(pos, kind, i as f32 * 0.7));
        }
        for &(kind, x, height, min_x, max_x) in path.guards {
            let id = self.enemies.iter().map(|e| e.id).max().unwrap_or(0) + 1;
            let mut guard = Enemy::new(id, kind, Vec2::zero(), min_x, max_x);
            guard.pos = Vec2::new(x, FLOOR_Y - height - guard.size.y);
            guard.home_pos = guard.pos;
            self.enemies.push(guard);
        }
    }
}
