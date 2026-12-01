//! World entities: projectiles, enemies, pickups, tire stacks, whip hooks, compactors,
//! moving crane platforms, checkpoints, and the iconic Cow & Fridge catapult.

use super::math::{Rect, Vec2};
use super::player::Facing;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectileKind {
    Plasma,
    MegaPlasma,
    ChuckFish,
    CrowScrap,
    Shockwave,
    Fireball,
    Torpedo,
    AcidBlob,
    /// Lingering spore puff released by a bursting mold spore.
    Spore,
    /// Sprouting potato eye hurled by the tuber king.
    Sprout,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Projectile {
    pub pos: Vec2,
    pub vel: Vec2,
    pub radius: f32,
    pub kind: ProjectileKind,
    pub damage: i32,
    pub from_player: bool,
    pub lifetime: f32,
    pub gravity_scale: f32,
    pub alive: bool,
}

impl Projectile {
    pub fn bounds(&self) -> Rect {
        Rect::from_center(self.pos, self.radius * 2.0, self.radius * 2.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyKind {
    PsychoCrow,
    GuardDog,
    RollingTire,
    Snowman,
    DemonImp,
    TubeFish,
    LabMutant,
    Eyeball,
    HiveWasp,
    /// Drifting mold spore that bursts into a spore cloud when the player gets close.
    MoldSpore,
    /// Armored woodlouse; curls into an invulnerable ball when attacked from the front.
    Woodlouse,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Enemy {
    pub id: usize,
    pub kind: EnemyKind,
    pub pos: Vec2,
    pub vel: Vec2,
    pub size: Vec2,
    pub hp: i32,
    pub max_hp: i32,
    pub facing: Facing,
    pub patrol_min_x: f32,
    pub patrol_max_x: f32,
    pub home_pos: Vec2,
    pub state_timer: f32,
    pub attack_cooldown: f32,
    pub flash_timer: f32,
    pub alive: bool,
    pub score_value: u32,
    pub aggro: bool,
}

impl Enemy {
    pub fn new(
        id: usize,
        kind: EnemyKind,
        pos: Vec2,
        patrol_min_x: f32,
        patrol_max_x: f32,
    ) -> Self {
        let (size, hp, score_value) = match kind {
            EnemyKind::PsychoCrow => (Vec2::new(34.0, 28.0), 3, 150),
            EnemyKind::GuardDog => (Vec2::new(40.0, 30.0), 5, 250),
            EnemyKind::RollingTire => (Vec2::new(30.0, 30.0), 4, 200),
            EnemyKind::Snowman => (Vec2::new(34.0, 42.0), 6, 300),
            EnemyKind::DemonImp => (Vec2::new(34.0, 28.0), 4, 200),
            EnemyKind::TubeFish => (Vec2::new(34.0, 26.0), 4, 180),
            EnemyKind::LabMutant => (Vec2::new(34.0, 40.0), 5, 260),
            EnemyKind::Eyeball => (Vec2::new(30.0, 30.0), 4, 220),
            EnemyKind::HiveWasp => (Vec2::new(34.0, 26.0), 4, 240),
            EnemyKind::MoldSpore => (Vec2::new(30.0, 30.0), 3, 200),
            EnemyKind::Woodlouse => (Vec2::new(40.0, 22.0), 6, 280),
        };
        Self {
            id,
            kind,
            pos,
            vel: Vec2::new(
                match kind {
                    EnemyKind::PsychoCrow | EnemyKind::DemonImp | EnemyKind::Eyeball => 75.0,
                    EnemyKind::GuardDog | EnemyKind::LabMutant => 68.0,
                    EnemyKind::RollingTire => -145.0,
                    EnemyKind::Snowman => 35.0,
                    EnemyKind::TubeFish => 90.0,
                    EnemyKind::HiveWasp => 88.0,
                    EnemyKind::MoldSpore => 40.0,
                    EnemyKind::Woodlouse => 55.0,
                },
                0.0,
            ),
            size,
            hp,
            max_hp: hp,
            facing: Facing::Left,
            patrol_min_x,
            patrol_max_x,
            home_pos: pos,
            state_timer: 0.0,
            attack_cooldown: 1.0,
            flash_timer: 0.0,
            alive: true,
            score_value,
            aggro: false,
        }
    }

    pub fn bounds(&self) -> Rect {
        Rect::new(self.pos.x, self.pos.y, self.size.x, self.size.y)
    }

    pub fn center(&self) -> Vec2 {
        self.bounds().center()
    }

    /// True while a woodlouse is curled up into its armored ball.
    pub fn is_curled(&self) -> bool {
        self.kind == EnemyKind::Woodlouse && self.aggro
    }

    pub fn damage(&mut self, amount: i32) -> bool {
        if !self.alive {
            return false;
        }
        if self.is_curled() {
            // Shell deflects everything; only a brief flash as feedback.
            self.flash_timer = 0.06;
            return false;
        }
        self.hp -= amount;
        self.flash_timer = 0.12;
        if self.hp <= 0 {
            self.alive = false;
            true
        } else {
            if self.kind == EnemyKind::Woodlouse {
                // Curl up and roll for a moment after every hit that does not kill it.
                self.aggro = true;
                self.state_timer = 0.0;
            }
            false
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickupKind {
    Atom,
    SuperAtom,
    PlasmaCell,
    MegaPlasmaPack,
    ExtraLife,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pickup {
    pub pos: Vec2,
    pub kind: PickupKind,
    pub bob_phase: f32,
    pub collected: bool,
}

impl Pickup {
    pub fn new(pos: Vec2, kind: PickupKind, bob_phase: f32) -> Self {
        Self {
            pos,
            kind,
            bob_phase,
            collected: false,
        }
    }

    pub fn bounds(&self) -> Rect {
        Rect::from_center(self.pos, 22.0, 22.0)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TireStack {
    pub rect: Rect,
    /// Visual squash amount (`0.0..=1.0`) when Jim bounces off the tires.
    pub compression: f32,
}

impl TireStack {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self {
            rect: Rect::new(x, y, w, h),
            compression: 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct WhipHook {
    pub pos: Vec2,
    pub active_highlight: f32,
}

impl WhipHook {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            pos: Vec2::new(x, y),
            active_highlight: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompactorState {
    Idle,
    Telegraph,
    Slam,
    Hold,
    Retract,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Compactor {
    pub base_rect: Rect,
    pub head_y: f32,
    pub travel_distance: f32,
    pub phase_offset: f32,
    pub cycle_time: f32,
    pub timer: f32,
    pub state: CompactorState,
}

impl Compactor {
    pub fn new(
        x: f32,
        top_y: f32,
        w: f32,
        head_h: f32,
        travel_distance: f32,
        phase_offset: f32,
    ) -> Self {
        Self {
            base_rect: Rect::new(x, top_y, w, head_h),
            head_y: top_y,
            travel_distance,
            phase_offset,
            cycle_time: 2.8,
            timer: phase_offset,
            state: CompactorState::Idle,
        }
    }

    pub fn current_head_rect(&self) -> Rect {
        Rect::new(
            self.base_rect.x,
            self.head_y,
            self.base_rect.w,
            self.base_rect.h,
        )
    }

    /// Advances the crush cycle and returns `true` on the exact frame the crusher slams down.
    pub fn update(&mut self, dt: f32) -> bool {
        self.timer = (self.timer + dt) % self.cycle_time;
        let p = self.timer / self.cycle_time;
        let prev_state = self.state;

        if p < 0.35 {
            self.state = CompactorState::Idle;
            self.head_y = self.base_rect.y;
        } else if p < 0.50 {
            self.state = CompactorState::Telegraph;
            // Subtle warning rattle before dropping.
            let rattle = ((p * 90.0).sin()) * 2.0;
            self.head_y = self.base_rect.y + rattle;
        } else if p < 0.58 {
            self.state = CompactorState::Slam;
            let k = (p - 0.50) / 0.08;
            self.head_y = self.base_rect.y + self.travel_distance * (k * k);
        } else if p < 0.75 {
            self.state = CompactorState::Hold;
            self.head_y = self.base_rect.y + self.travel_distance;
        } else {
            self.state = CompactorState::Retract;
            let k = (p - 0.75) / 0.25;
            self.head_y = self.base_rect.y + self.travel_distance * (1.0 - k);
        }

        prev_state == CompactorState::Telegraph && self.state == CompactorState::Slam
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MovingPlatform {
    pub start: Vec2,
    pub end: Vec2,
    pub size: Vec2,
    pub speed: f32,
    pub t: f32,
    pub forward: bool,
    pub pos: Vec2,
    pub prev_pos: Vec2,
}

impl MovingPlatform {
    pub fn new(start: Vec2, end: Vec2, size: Vec2, speed: f32) -> Self {
        Self {
            start,
            end,
            size,
            speed,
            t: 0.0,
            forward: true,
            pos: start,
            prev_pos: start,
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.prev_pos = self.pos;
        let dist = self.start.distance(self.end).max(1.0);
        let step = (self.speed * dt) / dist;
        if self.forward {
            self.t += step;
            if self.t >= 1.0 {
                self.t = 1.0;
                self.forward = false;
            }
        } else {
            self.t -= step;
            if self.t <= 0.0 {
                self.t = 0.0;
                self.forward = true;
            }
        }
        self.pos = Vec2::new(
            self.start.x + (self.end.x - self.start.x) * self.t,
            self.start.y + (self.end.y - self.start.y) * self.t,
        );
    }

    pub fn rect(&self) -> Rect {
        Rect::new(self.pos.x, self.pos.y, self.size.x, self.size.y)
    }

    pub fn delta(&self) -> Vec2 {
        self.pos - self.prev_pos
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatapultState {
    Ready,
    FridgeFalling,
    CowLaunching,
    CowInOrbit,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CowCatapult {
    pub pulley_rect: Rect,
    pub fridge_pos: Vec2,
    pub fridge_vel_y: f32,
    pub seesaw_pos: Vec2,
    pub cow_pos: Vec2,
    pub cow_vel: Vec2,
    pub cow_angle: f32,
    pub state: CatapultState,
}

impl CowCatapult {
    pub fn new(seesaw_x: f32, floor_y: f32) -> Self {
        Self {
            pulley_rect: Rect::new(seesaw_x - 8.0, floor_y - 245.0, 36.0, 36.0),
            fridge_pos: Vec2::new(seesaw_x - 16.0, floor_y - 205.0),
            fridge_vel_y: 0.0,
            seesaw_pos: Vec2::new(seesaw_x, floor_y - 18.0),
            cow_pos: Vec2::new(seesaw_x + 76.0, floor_y - 46.0),
            cow_vel: Vec2::zero(),
            cow_angle: 0.0,
            state: CatapultState::Ready,
        }
    }

    pub fn trigger(&mut self) -> bool {
        if self.state == CatapultState::Ready {
            self.state = CatapultState::FridgeFalling;
            self.fridge_vel_y = 60.0;
            true
        } else {
            false
        }
    }

    /// Updates the catapult sequence and returns `true` on the frame the cow blasts off!
    pub fn update(&mut self, dt: f32) -> bool {
        match self.state {
            CatapultState::Ready | CatapultState::CowInOrbit => false,
            CatapultState::FridgeFalling => {
                self.fridge_vel_y += 1400.0 * dt;
                self.fridge_pos.y += self.fridge_vel_y * dt;
                if self.fridge_pos.y + 42.0 >= self.seesaw_pos.y {
                    self.fridge_pos.y = self.seesaw_pos.y - 42.0;
                    self.fridge_vel_y = 0.0;
                    self.state = CatapultState::CowLaunching;
                    self.cow_vel = Vec2::new(140.0, -760.0);
                    return true;
                }
                false
            }
            CatapultState::CowLaunching => {
                self.cow_pos += self.cow_vel * dt;
                self.cow_angle += 8.5 * dt;
                if self.cow_pos.y < -180.0 {
                    self.state = CatapultState::CowInOrbit;
                }
                false
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Checkpoint {
    pub pos: Vec2,
    pub activated: bool,
    pub spin_timer: f32,
}

impl Checkpoint {
    pub fn new(x: f32, floor_y: f32) -> Self {
        Self {
            pos: Vec2::new(x, floor_y - 48.0),
            activated: false,
            spin_timer: 0.0,
        }
    }

    pub fn bounds(&self) -> Rect {
        Rect::new(self.pos.x, self.pos.y, 32.0, 48.0)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct AirStation {
    pub rect: Rect,
    pub pulse: f32,
}

impl AirStation {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            rect: Rect::new(x, y, 42.0, 56.0),
            pulse: 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SubmarineDock {
    pub rect: Rect,
    pub enter: bool,
    pub used: bool,
}

impl SubmarineDock {
    pub fn new(x: f32, floor_y: f32, enter: bool) -> Self {
        Self {
            rect: Rect::new(x, floor_y - 68.0, 56.0, 68.0),
            enter,
            used: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct HamsterMount {
    pub rect: Rect,
    pub mount: bool,
    pub used: bool,
}

impl HamsterMount {
    pub fn new(x: f32, floor_y: f32, mount: bool) -> Self {
        Self {
            rect: Rect::new(x, floor_y - 44.0, 48.0, 44.0),
            mount,
            used: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PeterPuppy {
    pub pos: Vec2,
    pub vel: Vec2,
    pub size: Vec2,
    pub monster_timer: f32,
    pub attack_cooldown: f32,
    pub safe_pos: Vec2,
    pub house_x: f32,
    pub reached_house: bool,
    pub on_ground: bool,
    pub whip_cooldown: f32,
}

impl PeterPuppy {
    pub fn new(spawn_x: f32, floor_y: f32, house_x: f32) -> Self {
        let size = Vec2::new(32.0, 28.0);
        let pos = Vec2::new(spawn_x, floor_y - size.y);
        Self {
            pos,
            vel: Vec2::new(74.0, 0.0),
            size,
            monster_timer: 0.0,
            attack_cooldown: 0.0,
            safe_pos: pos,
            house_x,
            reached_house: false,
            on_ground: true,
            whip_cooldown: 0.0,
        }
    }

    pub fn bounds(&self) -> Rect {
        Rect::new(self.pos.x, self.pos.y, self.size.x, self.size.y)
    }

    pub fn center(&self) -> Vec2 {
        self.bounds().center()
    }
}
