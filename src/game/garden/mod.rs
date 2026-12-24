//! "Jakobs Garten": an original puzzle platformer about an earthworm who can split in two.
//!
//! Jakob throws off his rear half and continues as a small, quick front half. The loose rear
//! half presses pebbles, lures beetles and works as a springy step. Engine-independent.

pub mod room;
#[cfg(test)]
mod tests;

use room::{Room, RoomError, ROOM_COUNT, TILE};

use super::camera::GameCamera;
use super::effects::{EffectsState, ParticleKind};
use super::math::{approach, Rect, Vec2};
use super::player::Facing;
use super::save::Difficulty;
use super::{GameEvent, InputState};

// --- Body sizes ---
pub const WHOLE_SIZE: Vec2 = Vec2::new(28.0, 20.0);
pub const FRONT_SIZE: Vec2 = Vec2::new(14.0, 14.0);
pub const TAIL_SIZE: Vec2 = Vec2::new(18.0, 12.0);
pub const BEETLE_SIZE: Vec2 = Vec2::new(28.0, 20.0);

// --- Movement (derived from jump height and time to apex) ---
const JUMP_HEIGHT: f32 = 54.0;
const SPRING_HEIGHT: f32 = 100.0;
const TIME_TO_APEX: f32 = 0.32;
const RISE_GRAVITY: f32 = 2.0 * JUMP_HEIGHT / (TIME_TO_APEX * TIME_TO_APEX);
const FALL_GRAVITY: f32 = RISE_GRAVITY * 1.5;
const JUMP_SPEED: f32 = 2.0 * JUMP_HEIGHT / TIME_TO_APEX;
const MAX_FALL_SPEED: f32 = 460.0;
const JUMP_CUT: f32 = 0.45;
const COYOTE_TIME: f32 = 0.10;
const JUMP_BUFFER_TIME: f32 = 0.12;
const WHOLE_RUN_SPEED: f32 = 130.0;
const FRONT_RUN_SPEED: f32 = 175.0;
const GROUND_ACCEL: f32 = 1300.0;
const AIR_ACCEL: f32 = 1250.0;
/// Horizontal speed kept when landing on the small rear half, so Jakob does not slide off.
const TAIL_LANDING_GRIP: f32 = 0.25;

// --- Rear half ---
const TAIL_GRAVITY: f32 = 900.0;
const TAIL_GROUND_FRICTION: f32 = 1500.0;
const THROW_FLAT: Vec2 = Vec2::new(215.0, -170.0);
const THROW_HIGH: Vec2 = Vec2::new(120.0, -410.0);
const DROP_HOP_SPEED: f32 = 205.0;
const JOIN_REACH: f32 = 26.0;
pub const REGROW_TIME: f32 = 1.1;
/// How high a trampoline mushroom throws the whole worm, his light front half and the rear half.
const BOUNCE_WHOLE: f32 = 76.0;
const BOUNCE_FRONT: f32 = 128.0;
const BOUNCE_TAIL: f32 = 120.0;
/// Sideways speed the rear half keeps when it bounces.
const BOUNCE_GRIP: f32 = 0.6;
/// How long the crust carries the whole worm.
const CRUST_HOLD: f32 = 0.14;

// --- Blowing flower ---
const WIND_ACCEL: f32 = 2600.0;
const WIND_FRONT_SPEED: f32 = 190.0;
const WIND_TAIL_SPEED: f32 = 95.0;
/// The rear half gets going slowly, so Jakob can hop on top of it.
const WIND_TAIL_ACCEL: f32 = 260.0;
/// A thrown rear half that crosses the wind is shot far up.
const WIND_THROW_SPEED: f32 = 430.0;
/// How far below the end of the wind a body hovers.
const HOVER_DEPTH: f32 = 8.0;
/// Slower than this, the rear half stays in the wind instead of being blown across.
const HOVER_CATCH: f32 = 30.0;

// --- Raft ---
/// How deep the floating rear half lies in the water.
const RAFT_DRAUGHT: f32 = 2.5;
/// Slow current that carries an empty raft.
const RAFT_DRIFT: f32 = 20.0;
/// Share of a throw's speed that is left after the splash.
const SPLASH_GRIP: f32 = 0.2;
/// Speed with Jakob on board.
const RAFT_SPEED: f32 = 58.0;

/// Time the front half needs to dig through one tile of loose soil.
pub const DIG_TIME: f32 = 0.16;

// --- Beetles ---
const BEETLE_PATROL_SPEED: f32 = 48.0;
const BEETLE_LURED_SPEED: f32 = 95.0;
/// How far a beetle strays from its home spot when nothing smells tasty.
const BEETLE_HOME_RANGE: f32 = 48.0;
const BEETLE_SMELL_RANGE: f32 = 150.0;
const CHEW_TIME: f32 = 4.0;
const BEETLE_REST_TIME: f32 = 1.5;
const BEETLE_CONFUSED_TIME: f32 = 0.6;

// --- Mole chase ---
const MOLE_SPEED: f32 = 74.0;
/// Distance behind the checkpoint at which the mole lurks after a respawn.
const MOLE_START_GAP: f32 = 200.0;
/// The hunt begins once Jakob is this far past the checkpoint.
const MOLE_WAKE_DISTANCE: f32 = 32.0;
pub const MOLE_SNACK_TIME: f32 = 2.5;

const HURT_INVULN: f32 = 1.0;
const RESPAWN_DELAY: f32 = 0.7;
const ROOM_CLEAR_DELAY: f32 = 1.1;
const GATE_SPEED: f32 = 4.0;

pub const DEWDROP_SCORE: u32 = 250;
pub const ROOM_SCORE: u32 = 1000;

/// Rectangle of a body whose position is the middle of its bottom edge.
fn body_rect(feet: Vec2, size: Vec2) -> Rect {
    Rect::new(feet.x - size.x * 0.5, feet.y - size.y, size.x, size.y)
}

/// Speed the wind gives a body: up to its end, where the body hovers.
fn wind_speed(feet_y: f32, top: f32, fastest: f32) -> f32 {
    ((top + HOVER_DEPTH - feet_y) * 6.0).clamp(-fastest, fastest)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Worm {
    /// Middle of the bottom edge.
    pub feet: Vec2,
    pub vel: Vec2,
    pub facing: Facing,
    pub whole: bool,
    pub on_ground: bool,
    pub on_tail: bool,
    pub aiming: bool,
    /// Whether releasing the throw key right now picks the steep arc.
    pub aim_high: bool,
    /// Progress of growing a new rear half (`0.0..REGROW_TIME`).
    pub regrow: f32,
    /// Progress on the loose soil Jakob is digging into (`0.0..DIG_TIME`).
    pub dig: f32,
    pub invuln: f32,
    pub anim_time: f32,
    pub squash: f32,
    /// Set by "down + throw" so the same key press does not start regrowing at once.
    wait_for_down_release: bool,
    coyote: f32,
    jump_buffer: f32,
    /// Thrown up by a trampoline: letting go of the jump key does not shorten the flight.
    flung: bool,
    /// The wind carries him right now.
    in_wind: bool,
    /// Time the whole worm has been standing on crust.
    crust_time: f32,
}

impl Worm {
    pub fn new(feet: Vec2) -> Self {
        Self {
            feet,
            vel: Vec2::zero(),
            facing: Facing::Right,
            whole: true,
            on_ground: false,
            on_tail: false,
            aiming: false,
            aim_high: false,
            regrow: 0.0,
            dig: 0.0,
            invuln: 0.0,
            anim_time: 0.0,
            squash: 0.0,
            wait_for_down_release: false,
            coyote: 0.0,
            jump_buffer: 0.0,
            flung: false,
            in_wind: false,
            crust_time: 0.0,
        }
    }

    pub fn size(&self) -> Vec2 {
        if self.whole {
            WHOLE_SIZE
        } else {
            FRONT_SIZE
        }
    }

    pub fn rect(&self) -> Rect {
        body_rect(self.feet, self.size())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tail {
    pub feet: Vec2,
    pub vel: Vec2,
    pub on_ground: bool,
    /// Spring compression after Jakob jumped off (visual only).
    pub squash: f32,
    pub in_wind: bool,
}

impl Tail {
    pub fn rect(&self) -> Rect {
        body_rect(self.feet, TAIL_SIZE)
    }

    /// `ridden`: Jakob sits on it, which makes a floating rear half travel.
    fn step(&mut self, room: &mut Room, ridden: bool, dt: f32) -> TailHit {
        self.squash = approach(self.squash, 0.0, 4.0 * dt);
        if let Some(surface) = room.water_surface(Vec2::new(self.feet.x, self.feet.y - 1.0)) {
            let splash = !self.on_ground;
            self.on_ground = true;
            if splash {
                self.vel.x *= SPLASH_GRIP;
            }
            let speed = if ridden { RAFT_SPEED } else { RAFT_DRIFT };
            self.vel.x = approach(self.vel.x, speed, 260.0 * dt);
            self.vel.y = (surface + RAFT_DRAUGHT - self.feet.y) * 9.0;
            move_body(room, &mut self.feet, &mut self.vel, TAIL_SIZE, dt);
            return if splash {
                TailHit::Water
            } else {
                TailHit::Nothing
            };
        }
        if let Some(top) = room.wind_top(self.feet) {
            let speed = wind_speed(self.feet.y, top, WIND_TAIL_SPEED);
            self.on_ground = self.vel.x.abs() < HOVER_CATCH;
            if self.on_ground {
                self.vel = Vec2::new(0.0, approach(self.vel.y, speed, WIND_TAIL_ACCEL * dt));
            } else {
                self.vel.y = approach(self.vel.y, -WIND_THROW_SPEED, WIND_ACCEL * dt);
            }
            move_body(room, &mut self.feet, &mut self.vel, TAIL_SIZE, dt);
            let entered = !std::mem::replace(&mut self.in_wind, true);
            return if entered {
                TailHit::Wind
            } else {
                TailHit::Nothing
            };
        }
        self.in_wind = false;
        self.vel.y = (self.vel.y + TAIL_GRAVITY * dt).min(MAX_FALL_SPEED);
        if self.on_ground {
            self.vel.x = approach(self.vel.x, 0.0, TAIL_GROUND_FRICTION * dt);
        }
        let prev_bottom = self.feet.y;
        let falling = self.vel.y > 60.0;
        let hit = move_body(room, &mut self.feet, &mut self.vel, TAIL_SIZE, dt);
        self.on_ground = hit.floor;
        if falling {
            if let Some(bouncer) = room.bouncer_under(self.rect(), prev_bottom) {
                bouncer.squash = 1.0;
                self.feet.y = bouncer.rect.y;
                self.vel.y = -(2.0 * TAIL_GRAVITY * BOUNCE_TAIL).sqrt();
                self.vel.x *= BOUNCE_GRIP;
                self.on_ground = false;
                return TailHit::Bouncer;
            }
        }
        TailHit::Nothing
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TailHit {
    Nothing,
    Water,
    Bouncer,
    Wind,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BeetleMood {
    Patrol,
    Lured,
    Chewing(f32),
    /// Harmless pause after a meal or a stolen snack.
    Resting(f32),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Beetle {
    pub feet: Vec2,
    home_x: f32,
    pub facing: Facing,
    pub mood: BeetleMood,
    pub anim_time: f32,
}

impl Beetle {
    fn new(feet: Vec2) -> Self {
        Self {
            feet,
            home_x: feet.x,
            facing: Facing::Left,
            mood: BeetleMood::Patrol,
            anim_time: 0.0,
        }
    }

    pub fn rect(&self) -> Rect {
        body_rect(self.feet, BEETLE_SIZE)
    }

    pub fn is_dangerous(&self) -> bool {
        matches!(self.mood, BeetleMood::Patrol | BeetleMood::Lured)
    }

    /// Walks forward unless a wall, ledge or thorn bed is ahead. Returns `false` when blocked.
    fn walk(&mut self, room: &Room, speed: f32, dt: f32) -> bool {
        let dir = self.facing.sign();
        let next = Vec2::new(self.feet.x + dir * speed * dt, self.feet.y);
        let probe = Rect::new(next.x + dir * BEETLE_SIZE.x * 0.5 - 1.0, next.y, 2.0, 2.0);
        if room.blocks(body_rect(next, BEETLE_SIZE)) || !room.blocks(probe) {
            return false;
        }
        self.feet = next;
        true
    }
}

/// Digs steadily toward Jakob through everything; only the rear half can distract it.
#[derive(Debug, Clone, PartialEq)]
pub struct Mole {
    /// Tip of the snout.
    pub x: f32,
    pub awake: bool,
    /// Remaining time spent eating a rear half.
    pub snack: f32,
}

impl Mole {
    fn behind(checkpoint: Vec2) -> Self {
        Self {
            x: checkpoint.x - MOLE_START_GAP,
            awake: false,
            snack: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct MoveHit {
    floor: bool,
}

/// Moves a body axis by axis and stops it at soil and closed gates.
fn move_body(room: &Room, feet: &mut Vec2, vel: &mut Vec2, size: Vec2, dt: f32) -> MoveHit {
    let mut hit = MoveHit::default();
    let next_x = Vec2::new(feet.x + vel.x * dt, feet.y);
    if room.blocks(body_rect(next_x, size)) {
        // Close the last sub-step gap so bodies rest flush against walls.
        let half = size.x * 0.5;
        let edge = if vel.x > 0.0 {
            ((next_x.x + half) / TILE).floor() * TILE - half
        } else {
            ((next_x.x - half) / TILE).ceil() * TILE + half
        };
        let snapped = Vec2::new(edge, feet.y);
        if !room.blocks(body_rect(snapped, size)) {
            *feet = snapped;
        }
        vel.x = 0.0;
    } else {
        *feet = next_x;
    }

    let next_y = Vec2::new(feet.x, feet.y + vel.y * dt);
    if room.blocks(body_rect(next_y, size)) {
        let edge = if vel.y > 0.0 {
            hit.floor = true;
            (next_y.y / TILE).floor() * TILE
        } else {
            ((next_y.y - size.y) / TILE).ceil() * TILE + size.y
        };
        let snapped = Vec2::new(feet.x, edge);
        if !room.blocks(body_rect(snapped, size)) {
            *feet = snapped;
        }
        vel.y = 0.0;
    } else {
        *feet = next_y;
    }
    hit
}

#[derive(Debug, Clone)]
pub struct GardenState {
    pub room_index: usize,
    pub room: Room,
    pub worm: Worm,
    pub tail: Option<Tail>,
    pub beetles: Vec<Beetle>,
    pub mole: Option<Mole>,
    pub camera: GameCamera,
    pub effects: EffectsState,
    /// Changes the mole's speed and how long beetles chew.
    pub difficulty: Difficulty,
    /// Easiest difficulty used since entering the room; room records count for this one.
    pub easiest: Option<Difficulty>,
    pub time: f32,
    /// Time spent in the current room since entering or restarting it.
    pub room_time: f32,
    /// Set for one tick when a room is cleared: room index and its time.
    pub cleared_room: Option<(usize, f32)>,
    /// Live-edited maps do not count for room records.
    edited: bool,
    pub deaths: u32,
    pub splits: u32,
    pub dewdrops: u32,
    pub score: u32,
    /// Runs while Jakob is respawning.
    pub dead_timer: f32,
    /// Runs after reaching the exit burrow.
    pub clear_timer: f32,
    pub finished: bool,
    checkpoint: Vec2,
    /// Untouched copy of the current map, used for restarts.
    pristine: Room,
    /// Dewdrops collected before the current room, restored when the room restarts.
    dewdrops_at_entry: u32,
}

impl GardenState {
    pub fn new() -> Self {
        Self::at_room(0)
    }

    pub fn at_room(index: usize) -> Self {
        Self::with_room(
            index,
            Room::load(index).unwrap_or_else(|_| Room::fallback()),
        )
    }

    fn with_room(index: usize, room: Room) -> Self {
        let mut state = Self {
            room_index: index,
            worm: Worm::new(room.spawn),
            checkpoint: room.spawn,
            camera: GameCamera::new(room.spawn),
            pristine: room.clone(),
            room,
            tail: None,
            beetles: Vec::new(),
            mole: None,
            effects: EffectsState::new(),
            difficulty: Difficulty::Normal,
            easiest: None,
            time: 0.0,
            room_time: 0.0,
            cleared_room: None,
            edited: false,
            deaths: 0,
            splits: 0,
            dewdrops: 0,
            score: 0,
            dead_timer: 0.0,
            clear_timer: 0.0,
            finished: false,
            dewdrops_at_entry: 0,
        };
        state.respawn_enemies();
        state
    }

    fn enter_room(&mut self, fresh: Self) {
        *self = Self {
            difficulty: self.difficulty,
            time: self.time,
            deaths: self.deaths,
            splits: self.splits,
            dewdrops: self.dewdrops,
            dewdrops_at_entry: self.dewdrops,
            score: self.score,
            camera: GameCamera {
                view_size: self.camera.view_size,
                ..fresh.camera
            },
            ..fresh
        };
    }

    /// Seconds a beetle needs to eat the rear half.
    pub fn chew_time(&self) -> f32 {
        match self.difficulty {
            Difficulty::Easy => CHEW_TIME * 1.4,
            Difficulty::Normal => CHEW_TIME,
            Difficulty::Hard => CHEW_TIME * 0.8,
        }
    }

    fn mole_speed(&self) -> f32 {
        let speed = match self.difficulty {
            Difficulty::Easy => MOLE_SPEED * 0.75,
            Difficulty::Normal => MOLE_SPEED,
            Difficulty::Hard => MOLE_SPEED * 1.2,
        };
        speed * self.room.mole_pace
    }

    /// Collected and existing dewdrops of the current room.
    pub fn room_dewdrops(&self) -> (usize, usize) {
        let drops = &self.room.dewdrops;
        (drops.iter().filter(|d| d.taken).count(), drops.len())
    }

    /// Restarts the current room and gives back the dewdrops found in it.
    pub fn restart_room(&mut self) {
        let lost = self.dewdrops - self.dewdrops_at_entry;
        self.dewdrops = self.dewdrops_at_entry;
        self.score -= lost * DEWDROP_SCORE;
        let edited = self.edited;
        self.enter_room(Self::with_room(self.room_index, self.pristine.clone()));
        self.edited = edited;
    }

    /// Replaces the current room with an edited map. A broken map changes nothing.
    pub fn reload_room(&mut self, source: &str) -> Result<(), RoomError> {
        self.pristine = Room::parse(source)?;
        self.edited = Room::load(self.room_index).as_ref() != Ok(&self.pristine);
        self.restart_room();
        Ok(())
    }

    fn respawn_enemies(&mut self) {
        self.mole = self.room.has_mole.then(|| Mole::behind(self.checkpoint));
        self.beetles = self
            .room
            .beetle_spawns
            .iter()
            .map(|&feet| Beetle::new(feet))
            .collect();
    }

    /// Advances the garden by one fixed tick.
    pub fn step(&mut self, dt: f32, input: &InputState, events: &mut Vec<GameEvent>) {
        if self.finished {
            return;
        }
        self.time += dt;
        if self.clear_timer <= 0.0 {
            self.room_time += dt;
            let current = self.difficulty;
            self.easiest = match self.easiest {
                Some(easiest) if easiest.index() <= current.index() => Some(easiest),
                _ => Some(current),
            };
        }
        self.effects.update(dt);
        let bounds = Rect::new(0.0, 0.0, self.room.width(), self.room.height());
        self.camera
            .update(self.worm.rect().center(), self.worm.facing, bounds, dt);

        if self.clear_timer > 0.0 {
            self.clear_timer -= dt;
            if self.clear_timer <= 0.0 {
                if self.room_index + 1 < ROOM_COUNT {
                    self.enter_room(Self::at_room(self.room_index + 1));
                } else {
                    self.finished = true;
                }
            }
            return;
        }

        if self.dead_timer > 0.0 {
            self.dead_timer -= dt;
            if self.dead_timer <= 0.0 {
                self.worm = Worm::new(self.checkpoint);
                self.tail = None;
                self.room.mend_crust(&self.pristine);
                self.respawn_enemies();
            }
            return;
        }

        self.update_split_and_join(dt, input, events);
        self.update_digging(dt, input, events);
        self.update_worm(dt, input, events);
        self.update_tail(dt, events);
        self.update_crust(dt, events);
        self.update_beetles(dt, events);
        self.update_mole(dt, events);
        if self.dead_timer > 0.0 {
            return;
        }
        self.update_plates_and_gates(dt, events);
        self.update_contacts(events);
    }

    fn update_split_and_join(&mut self, dt: f32, input: &InputState, events: &mut Vec<GameEvent>) {
        if self.worm.whole {
            if input.shoot_pressed {
                if input.down {
                    self.drop_tail(events);
                    return;
                }
                self.worm.aiming = true;
            }
            self.worm.aim_high = input.up;
            if self.worm.aiming && !input.shoot_held {
                self.throw_tail(input.up, events);
            }
            return;
        }

        if input.shoot_pressed {
            self.try_join(events);
        }

        // Holding "down" while standing still grows a new rear half.
        if !input.down {
            self.worm.wait_for_down_release = false;
        }
        let still = self.worm.on_ground && !input.left && !input.right && !input.jump_held;
        // Loose soil below turns "down" into digging instead.
        let growing = input.down
            && still
            && !self.worm.wait_for_down_release
            && !self.room.touches_loose(self.below_worm());
        if !growing || self.worm.whole {
            self.worm.regrow = 0.0;
            return;
        }
        self.worm.regrow += dt;
        if self.worm.regrow >= REGROW_TIME {
            self.worm.regrow = 0.0;
            self.worm.wait_for_down_release = true;
            if self.make_whole() {
                if let Some(old) = self.tail.take() {
                    self.burst(old.rect().center(), 8, [150, 110, 80]);
                }
                self.say(self.worm.feet, "NACHGEWACHSEN!", [170, 235, 130]);
                events.push(GameEvent::TailJoined);
            }
        }
    }

    fn below_worm(&self) -> Rect {
        let body = self.worm.rect();
        Rect::new(body.x, body.bottom(), body.w, 2.0)
    }

    /// Only the small front half can dig: sideways while pushing, downwards while holding down.
    fn update_digging(&mut self, dt: f32, input: &InputState, events: &mut Vec<GameEvent>) {
        let body = self.worm.rect();
        let target = if input.right && !input.left {
            Rect::new(body.right(), body.y, 2.0, body.h)
        } else if input.left && !input.right {
            Rect::new(body.x - 2.0, body.y, 2.0, body.h)
        } else {
            self.below_worm()
        };
        let digging = !self.worm.whole
            && self.worm.on_ground
            && (input.left || input.right || input.down)
            && self.room.touches_loose(target);
        if !digging {
            self.worm.dig = 0.0;
            return;
        }
        self.worm.dig += dt;
        if self.worm.dig >= DIG_TIME {
            self.worm.dig = 0.0;
            for center in self.room.dig(target) {
                self.burst(center, 6, [176, 128, 84]);
            }
            events.push(GameEvent::SoilDug);
        }
    }

    fn throw_tail(&mut self, high: bool, events: &mut Vec<GameEvent>) {
        self.tail = Some(self.launch_tail(high));
        self.worm.whole = false;
        self.worm.aiming = false;
        self.worm.squash = 1.0;
        self.splits += 1;
        events.push(GameEvent::TailThrown);
    }

    /// Leaves the rear half on the spot and hops on top of it.
    fn drop_tail(&mut self, events: &mut Vec<GameEvent>) {
        self.tail = Some(Tail {
            feet: self.worm.feet,
            vel: Vec2::new(0.0, self.worm.vel.y.max(0.0)),
            on_ground: self.worm.on_ground,
            squash: 0.0,
            in_wind: false,
        });
        self.worm.whole = false;
        self.worm.aiming = false;
        self.worm.wait_for_down_release = true;
        self.worm.vel.x = 0.0;
        if self.worm.on_ground {
            self.worm.vel.y = -DROP_HOP_SPEED;
        }
        self.worm.on_ground = false;
        self.worm.coyote = 0.0;
        self.splits += 1;
        events.push(GameEvent::TailThrown);
    }

    fn launch_tail(&self, high: bool) -> Tail {
        let speed = if high { THROW_HIGH } else { THROW_FLAT };
        Tail {
            feet: Vec2::new(self.worm.feet.x, self.worm.feet.y - 6.0),
            vel: Vec2::new(speed.x * self.worm.facing.sign(), speed.y),
            on_ground: false,
            squash: 0.0,
            in_wind: false,
        }
    }

    /// Flight path the rear half would take right now, for the aiming preview.
    pub fn throw_preview(&self, high: bool) -> Vec<Vec2> {
        const PREVIEW_DT: f32 = 1.0 / 120.0;
        let mut tail = self.launch_tail(high);
        // Mushrooms are pressed only in this copy.
        let mut room = self.room.clone();
        let mut path = Vec::new();
        for i in 0..400 {
            tail.step(&mut room, false, PREVIEW_DT);
            if i % 6 == 0 || tail.on_ground {
                path.push(tail.rect().center());
            }
            if tail.on_ground {
                break;
            }
        }
        path
    }

    fn try_join(&mut self, events: &mut Vec<GameEvent>) {
        let Some(tail) = &self.tail else {
            self.say(self.worm.feet, "RUNTER HALTEN!", [235, 215, 160]);
            return;
        };
        if self.worm.rect().center().distance(tail.rect().center()) > JOIN_REACH {
            self.say(self.worm.feet, "ZU WEIT WEG", [235, 215, 160]);
            return;
        }
        if self.make_whole() {
            self.tail = None;
            self.burst(self.worm.rect().center(), 6, [230, 190, 140]);
            events.push(GameEvent::TailJoined);
        }
    }

    /// Switches to the full body if there is room for it nearby.
    fn make_whole(&mut self) -> bool {
        for offset in [0.0, 4.0, -4.0, 8.0, -8.0, 14.0, -14.0] {
            let feet = Vec2::new(self.worm.feet.x + offset, self.worm.feet.y);
            if !self.room.blocks(body_rect(feet, WHOLE_SIZE)) {
                self.worm.feet = feet;
                self.worm.whole = true;
                self.worm.squash = 1.0;
                return true;
            }
        }
        self.say(self.worm.feet, "ZU ENG HIER", [235, 215, 160]);
        false
    }

    fn update_worm(&mut self, dt: f32, input: &InputState, events: &mut Vec<GameEvent>) {
        let worm = &mut self.worm;
        worm.anim_time += dt;
        worm.invuln = (worm.invuln - dt).max(0.0);
        worm.squash = approach(worm.squash, 0.0, 5.0 * dt);
        worm.coyote = if worm.on_ground {
            COYOTE_TIME
        } else {
            (worm.coyote - dt).max(0.0)
        };
        worm.jump_buffer = if input.jump_pressed {
            JUMP_BUFFER_TIME
        } else {
            (worm.jump_buffer - dt).max(0.0)
        };

        let move_x = (input.right as i8 - input.left as i8) as f32;
        if move_x > 0.0 {
            worm.facing = Facing::Right;
        } else if move_x < 0.0 {
            worm.facing = Facing::Left;
        }
        let top_speed = if worm.whole {
            WHOLE_RUN_SPEED
        } else {
            FRONT_RUN_SPEED
        };
        let accel = if worm.on_ground {
            GROUND_ACCEL
        } else {
            AIR_ACCEL
        };
        worm.vel.x = approach(worm.vel.x, move_x * top_speed, accel * dt);

        if worm.jump_buffer > 0.0 && worm.coyote > 0.0 {
            worm.jump_buffer = 0.0;
            worm.coyote = 0.0;
            worm.on_ground = false;
            if worm.on_tail {
                worm.vel.y = -(2.0 * RISE_GRAVITY * SPRING_HEIGHT).sqrt();
                if let Some(tail) = &mut self.tail {
                    tail.squash = 1.0;
                }
                events.push(GameEvent::TailSpring);
            } else {
                worm.vel.y = -JUMP_SPEED;
                events.push(GameEvent::Jump);
            }
        }
        if input.jump_released && worm.vel.y < 0.0 && !worm.flung {
            worm.vel.y *= JUMP_CUT;
        }
        worm.flung &= worm.vel.y < 0.0;

        let gravity = if worm.vel.y > 0.0 {
            FALL_GRAVITY
        } else {
            RISE_GRAVITY
        };
        // The rear half below him keeps the wind off, and the whole worm is too heavy for it.
        let wind = self.room.wind_top(worm.feet);
        let shielded = self.tail.as_ref().is_some_and(|t| {
            let same_wind = self.room.wind_top(t.feet) == wind;
            same_wind && (t.feet.x - worm.feet.x).abs() < TILE && t.feet.y > worm.feet.y
        });
        let lifting = wind.filter(|_| !worm.whole && !shielded);
        if lifting.is_some() && !worm.in_wind {
            events.push(GameEvent::WindGust);
        }
        worm.in_wind = lifting.is_some();
        match lifting {
            Some(top) => {
                let speed = wind_speed(worm.feet.y, top, WIND_FRONT_SPEED);
                worm.vel.y = approach(worm.vel.y, speed, WIND_ACCEL * dt);
                worm.flung = true;
            }
            None => worm.vel.y = (worm.vel.y + gravity * dt).min(MAX_FALL_SPEED),
        }

        let was_on_ground = worm.on_ground;
        let fall_speed = worm.vel.y;
        let prev_bottom = worm.feet.y;
        let size = worm.size();
        let hit = move_body(&self.room, &mut worm.feet, &mut worm.vel, size, dt);
        worm.on_ground = hit.floor;
        if hit.floor {
            worm.on_tail = false;
        }

        // The loose rear half carries Jakob from above but never blocks him sideways.
        if let Some(tail) = &self.tail {
            let top = tail.rect().y;
            let overlaps = worm.rect().right() > tail.rect().x - 2.0
                && worm.rect().x < tail.rect().right() + 2.0;
            let lands = overlaps
                && tail.on_ground
                && worm.vel.y >= 0.0
                && prev_bottom <= top + 3.0
                && worm.feet.y >= top;
            if lands {
                // Lifted right below the ceiling, there may be no room left above it.
                let on_top = Vec2::new(worm.feet.x, top);
                if !self.room.blocks(body_rect(on_top, size)) {
                    worm.feet = on_top;
                }
                worm.vel.y = 0.0;
                if !was_on_ground {
                    worm.vel.x *= TAIL_LANDING_GRIP;
                }
                worm.on_ground = true;
                worm.on_tail = true;
            }
        } else {
            worm.on_tail = false;
        }

        if fall_speed > 60.0 {
            if let Some(bouncer) = self.room.bouncer_under(worm.rect(), prev_bottom) {
                bouncer.squash = 1.0;
                worm.feet.y = bouncer.rect.y;
                let height = if worm.whole {
                    BOUNCE_WHOLE
                } else {
                    BOUNCE_FRONT
                };
                worm.vel.y = -(2.0 * RISE_GRAVITY * height).sqrt();
                worm.flung = true;
                worm.on_ground = false;
                worm.on_tail = false;
                worm.coyote = 0.0;
                worm.squash = 1.0;
                events.push(GameEvent::TailSpring);
                return;
            }
        }

        if worm.on_ground && !was_on_ground && fall_speed > 170.0 {
            worm.squash = 0.7;
            // A hard landing breaks the crust at once.
            worm.crust_time = CRUST_HOLD;
            let feet = worm.feet;
            self.burst(feet, 4, [150, 115, 85]);
        }
    }

    fn update_tail(&mut self, dt: f32, events: &mut Vec<GameEvent>) {
        for bouncer in &mut self.room.bouncers {
            bouncer.squash = approach(bouncer.squash, 0.0, 5.0 * dt);
        }
        let ridden = self.worm.on_tail && self.worm.on_ground;
        let Some(tail) = &mut self.tail else {
            return;
        };
        let before = tail.feet;
        match tail.step(&mut self.room, ridden, dt) {
            TailHit::Nothing => {}
            TailHit::Water => events.push(GameEvent::Splash),
            TailHit::Bouncer => events.push(GameEvent::TailSpring),
            TailHit::Wind => events.push(GameEvent::WindGust),
        }
        if ridden {
            // The raft takes its passenger along, unless something is in his way.
            let feet = self.worm.feet + (tail.feet - before);
            if !self.room.blocks(body_rect(feet, self.worm.size())) {
                self.worm.feet = feet;
            } else if tail.feet.y < before.y {
                // His head is at the ceiling, so nobody rises any further.
                tail.feet.y = before.y;
            }
        }
    }

    /// The crust carries both halves but not the whole worm.
    fn update_crust(&mut self, dt: f32, events: &mut Vec<GameEvent>) {
        let below = self.below_worm();
        if !(self.worm.whole && self.worm.on_ground && self.room.touches_crust(below)) {
            self.worm.crust_time = 0.0;
            return;
        }
        self.worm.crust_time += dt;
        if self.worm.crust_time >= CRUST_HOLD {
            self.worm.crust_time = 0.0;
            for center in self.room.break_crust(below) {
                self.burst(center, 7, [214, 182, 164]);
            }
            events.push(GameEvent::SoilDug);
        }
    }

    fn update_beetles(&mut self, dt: f32, events: &mut Vec<GameEvent>) {
        let mut eaten = false;
        let chew_time = self.chew_time();
        for beetle in &mut self.beetles {
            beetle.anim_time += dt;
            // Only a rear half lying on the beetle's own level can be smelled.
            let snack = self.tail.as_ref().filter(|t| {
                t.on_ground
                    && (t.feet.x - beetle.feet.x).abs() <= BEETLE_SMELL_RANGE
                    && (t.feet.y - beetle.feet.y).abs() <= TILE
            });
            match (beetle.mood, snack) {
                (BeetleMood::Resting(left), _) => {
                    beetle.mood = if left > dt {
                        BeetleMood::Resting(left - dt)
                    } else {
                        BeetleMood::Patrol
                    };
                }
                (BeetleMood::Chewing(_), None) => {
                    beetle.mood = BeetleMood::Resting(BEETLE_CONFUSED_TIME);
                }
                (BeetleMood::Chewing(chewed), Some(_)) => {
                    if chewed + dt >= chew_time {
                        beetle.mood = BeetleMood::Resting(BEETLE_REST_TIME);
                        eaten = true;
                    } else {
                        beetle.mood = BeetleMood::Chewing(chewed + dt);
                    }
                }
                (BeetleMood::Patrol | BeetleMood::Lured, Some(tail)) => {
                    let dx = tail.feet.x - beetle.feet.x;
                    if dx.abs() <= 6.0 {
                        beetle.mood = BeetleMood::Chewing(0.0);
                        events.push(GameEvent::BeetleBite);
                    } else {
                        beetle.mood = BeetleMood::Lured;
                        beetle.facing = if dx > 0.0 {
                            Facing::Right
                        } else {
                            Facing::Left
                        };
                        beetle.walk(&self.room, BEETLE_LURED_SPEED, dt);
                    }
                }
                (BeetleMood::Patrol | BeetleMood::Lured, None) => {
                    beetle.mood = BeetleMood::Patrol;
                    let from_home = beetle.feet.x - beetle.home_x;
                    if from_home.abs() > BEETLE_HOME_RANGE {
                        beetle.facing = if from_home > 0.0 {
                            Facing::Left
                        } else {
                            Facing::Right
                        };
                    }
                    if !beetle.walk(&self.room, BEETLE_PATROL_SPEED, dt) {
                        beetle.facing = match beetle.facing {
                            Facing::Left => Facing::Right,
                            Facing::Right => Facing::Left,
                        };
                    }
                }
            }
        }
        if eaten {
            if let Some(tail) = self.tail.take() {
                self.say(tail.feet, "MJAM!", [255, 215, 120]);
                self.burst(tail.rect().center(), 8, [200, 140, 100]);
            }
        }
    }

    fn update_mole(&mut self, dt: f32, events: &mut Vec<GameEvent>) {
        let speed = self.mole_speed();
        let Some(mole) = &mut self.mole else {
            return;
        };
        if !mole.awake {
            if self.worm.feet.x > self.checkpoint.x + MOLE_WAKE_DISTANCE {
                mole.awake = true;
                self.camera.add_trauma(0.5);
                events.push(GameEvent::MoleRoar);
            }
            return;
        }
        if mole.snack > 0.0 {
            mole.snack -= dt;
            return;
        }
        mole.x += speed * dt;
        let snout = mole.x;
        if self.tail.as_ref().is_some_and(|t| t.rect().x <= snout) {
            mole.snack = MOLE_SNACK_TIME;
            if let Some(tail) = self.tail.take() {
                self.say(tail.feet, "SCHMATZ!", [255, 215, 120]);
                self.burst(tail.rect().center(), 10, [200, 140, 100]);
            }
            events.push(GameEvent::BeetleBite);
        } else if self.worm.rect().x + 4.0 <= snout {
            self.die(events);
        }
    }

    fn update_plates_and_gates(&mut self, dt: f32, events: &mut Vec<GameEvent>) {
        let mut bodies = vec![self.worm.rect()];
        bodies.extend(self.tail.as_ref().map(Tail::rect));
        bodies.extend(self.beetles.iter().map(Beetle::rect));

        for plate in &mut self.room.plates {
            let pressed = bodies.iter().any(|b| b.intersects(plate.rect));
            if pressed != plate.pressed {
                plate.pressed = pressed;
                events.push(GameEvent::GateMoved);
            }
        }
        for gate in &mut self.room.gates {
            let open = self
                .room
                .plates
                .iter()
                .any(|p| p.channel == gate.channel && p.pressed);
            // A gate never closes on top of somebody.
            let occupied = bodies.iter().any(|b| b.intersects(gate.rect));
            let target = if open || (occupied && !gate.is_solid()) {
                1.0
            } else {
                0.0
            };
            gate.openness = approach(gate.openness, target, GATE_SPEED * dt);
        }
    }

    fn update_contacts(&mut self, events: &mut Vec<GameEvent>) {
        let body = self.worm.rect();

        for drop in &mut self.room.dewdrops {
            if !drop.taken && Rect::from_center(drop.center, 16.0, 16.0).intersects(body) {
                drop.taken = true;
                self.dewdrops += 1;
                self.score += DEWDROP_SCORE;
                self.effects.spawn_burst(
                    drop.center,
                    8,
                    ParticleKind::Star,
                    [140, 215, 255],
                    (30.0, 100.0),
                    0.5,
                    90.0,
                );
                events.push(GameEvent::PickupCollected);
            }
        }

        let mut lit = None;
        for mushroom in &mut self.room.mushrooms {
            if !mushroom.lit && body_rect(mushroom.feet, Vec2::new(18.0, 40.0)).intersects(body) {
                mushroom.lit = true;
                lit = Some(mushroom.feet);
            }
        }
        if let Some(feet) = lit {
            // A mushroom skipped earlier still lights up, but never moves the respawn back.
            if feet.x > self.checkpoint.x {
                self.checkpoint = feet;
            }
            self.burst(Vec2::new(feet.x, feet.y - 18.0), 10, [255, 225, 130]);
            events.push(GameEvent::CheckpointActivated);
        }

        if self.room.touches_water(body) {
            events.push(GameEvent::Splash);
            self.die(events);
            return;
        }
        if self.room.touches_thorns(body) {
            self.die(events);
            return;
        }

        let attacker = self
            .beetles
            .iter()
            .find(|b| b.is_dangerous() && b.rect().intersects(body))
            .map(|b| b.feet.x);
        if let (Some(beetle_x), true) = (attacker, self.worm.invuln <= 0.0) {
            let away = if self.worm.feet.x >= beetle_x {
                1.0
            } else {
                -1.0
            };
            self.hurt(away, events);
            return;
        }

        if self.room.exit.intersects(body) {
            self.score += ROOM_SCORE;
            self.clear_timer = ROOM_CLEAR_DELAY;
            if !self.edited {
                self.cleared_room = Some((self.room_index, self.room_time));
            }
            self.say(self.worm.feet, "GESCHAFFT!", [255, 235, 150]);
            events.push(GameEvent::RoomCleared);
        }
    }

    /// A hit knocks the rear half off; without one, Jakob goes back to the last mushroom.
    fn hurt(&mut self, away: f32, events: &mut Vec<GameEvent>) {
        if !self.worm.whole {
            self.die(events);
            return;
        }
        self.tail = Some(Tail {
            feet: self.worm.feet,
            vel: Vec2::new(-away * 40.0, -110.0),
            on_ground: false,
            squash: 0.0,
            in_wind: false,
        });
        self.worm.whole = false;
        self.worm.aiming = false;
        self.worm.invuln = HURT_INVULN;
        self.worm.vel = Vec2::new(away * 170.0, -170.0);
        self.worm.on_ground = false;
        self.camera.add_trauma(0.35);
        events.push(GameEvent::PlayerHurt);
    }

    fn die(&mut self, events: &mut Vec<GameEvent>) {
        self.deaths += 1;
        self.dead_timer = RESPAWN_DELAY;
        self.camera.add_trauma(0.45);
        self.burst(self.worm.rect().center(), 14, [215, 140, 105]);
        events.push(GameEvent::PlayerHurt);
    }

    fn burst(&mut self, at: Vec2, count: usize, color: [u8; 3]) {
        self.effects.spawn_burst(
            at,
            count,
            ParticleKind::Dust,
            color,
            (25.0, 95.0),
            0.35,
            220.0,
        );
    }

    fn say(&mut self, feet: Vec2, text: &str, color: [u8; 3]) {
        self.effects.floating_texts.clear();
        self.effects
            .spawn_floating_text(Vec2::new(feet.x, feet.y - 30.0), text, color, 0.9);
    }
}

/// Name of one built-in room.
pub fn room_title(index: usize) -> String {
    Room::load(index).map_or_else(|_| String::new(), |room| room.title)
}

/// Number of dewdrops hidden in one built-in room.
pub fn dewdrops_in_room(index: usize) -> usize {
    Room::load(index).map_or(0, |room| room.dewdrops.len())
}

/// Number of dewdrops hidden from the given room to the end of the garden.
pub fn dewdrops_from_room(first: usize) -> usize {
    (first..ROOM_COUNT).map(dewdrops_in_room).sum()
}

impl Default for GardenState {
    fn default() -> Self {
        Self::new()
    }
}
