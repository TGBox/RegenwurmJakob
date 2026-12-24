//! Cross-platform gamepad driver built on `gilrs` (native) with clean WASM fallback stub.

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use std::time::{Duration, Instant};

    use gilrs::ff::{
        BaseEffect, BaseEffectType, Effect, EffectBuilder, Envelope, Repeat, Replay, Ticks,
    };
    use gilrs::{Axis, Button, Event, EventType, GamepadId, Gilrs};

    use crate::game::InputState;

    /// Left, right, up and down of the stick, where up is positive.
    /// Straight up and down get wide sectors: a thumb rarely hits them exactly.
    fn stick_directions(x: f32, y: f32) -> [bool; 4] {
        let sideways = x.abs() > 0.35 && x.abs() > 0.6 * y.abs();
        let upright = y.abs() > 0.40;
        [
            sideways && x < 0.0,
            sideways && x > 0.0,
            upright && y > 0.0,
            upright && y < 0.0,
        ]
    }

    #[test]
    fn test_stick_sectors() {
        let at = |degrees: f32| {
            let a = degrees.to_radians();
            stick_directions(a.cos(), a.sin())
        };
        for (degrees, wanted) in [
            (0.0, [false, true, false, false]),
            (20.0, [false, true, false, false]),
            (45.0, [false, true, true, false]),
            (65.0, [false, false, true, false]),
            (180.0, [true, false, false, false]),
            (225.0, [true, false, false, true]),
            (245.0, [false, false, false, true]),
            (295.0, [false, false, false, true]),
        ] {
            assert_eq!(at(degrees), wanted, "{degrees}");
        }
        assert_eq!(stick_directions(0.2, -0.2), [false; 4]);
    }

    #[derive(Debug, Default, Clone, Copy)]
    struct PrevPadButtons {
        left: bool,
        right: bool,
        up: bool,
        down: bool,
        jump: bool,
        shoot: bool,
        mega: bool,
        whip: bool,
        pause: bool,
        restart: bool,
    }

    pub struct GamepadManager {
        gilrs: Option<Gilrs>,
        active_id: Option<GamepadId>,
        prev: PrevPadButtons,
        jolt: Option<Jolt>,
    }

    /// A running vibration. It ends by itself, even if the game should hang.
    struct Jolt {
        strength: f32,
        until: Instant,
        /// Dropping it would end the vibration.
        _effect: Effect,
    }

    impl GamepadManager {
        pub fn new() -> Self {
            let gilrs = Gilrs::new().ok();
            let active_id = gilrs.as_ref().and_then(|g| {
                g.gamepads()
                    .find(|(_, gp)| gp.is_connected())
                    .map(|(id, _)| id)
            });
            Self {
                gilrs,
                active_id,
                prev: PrevPadButtons::default(),
                jolt: None,
            }
        }

        /// Shakes the pad in use, from 0 (not at all) to 1; pads without motors stay still.
        pub fn rumble(&mut self, strength: f32) {
            let now = Instant::now();
            let weaker = |jolt: &Jolt| jolt.until > now && jolt.strength > strength;
            if strength <= 0.0 || self.jolt.as_ref().is_some_and(weaker) {
                return;
            }
            let (Some(gilrs), Some(id)) = (self.gilrs.as_mut(), self.active_id) else {
                return;
            };
            if !gilrs
                .connected_gamepad(id)
                .is_some_and(|pad| pad.is_ff_supported())
            {
                return;
            }
            let millis = (90.0 + 330.0 * strength) as u32;
            let magnitude = |share: f32| (strength * share * f32::from(u16::MAX)) as u16;
            let fading = |kind: BaseEffectType| BaseEffect {
                kind,
                scheduling: Replay {
                    play_for: Ticks::from_ms(millis),
                    ..Default::default()
                },
                envelope: Envelope {
                    fade_length: Ticks::from_ms(millis / 2),
                    fade_level: 0.0,
                    ..Default::default()
                },
            };
            let effect = EffectBuilder::new()
                .add_effect(fading(BaseEffectType::Strong {
                    magnitude: magnitude(0.9),
                }))
                .add_effect(fading(BaseEffectType::Weak {
                    magnitude: magnitude(0.6),
                }))
                .repeat(Repeat::For(Ticks::from_ms(millis)))
                .gamepads(&[id])
                .finish(gilrs);
            // Without vibration the game goes on as before.
            self.jolt = effect
                .ok()
                .filter(|effect| effect.play().is_ok())
                .map(|effect| Jolt {
                    strength,
                    until: now + Duration::from_millis(u64::from(millis)),
                    _effect: effect,
                });
        }

        pub fn connected_name(&self) -> Option<String> {
            let gilrs = self.gilrs.as_ref()?;
            let id = self.active_id?;
            let gp = gilrs.connected_gamepad(id)?;
            Some(gp.name().to_owned())
        }

        pub fn poll(&mut self) -> InputState {
            let Some(gilrs) = self.gilrs.as_mut() else {
                return InputState::default();
            };

            while let Some(Event { id, event, .. }) = gilrs.next_event() {
                match event {
                    EventType::Disconnected => {
                        if self.active_id == Some(id) {
                            self.active_id = gilrs
                                .gamepads()
                                .find(|(gid, gp)| *gid != id && gp.is_connected())
                                .map(|(gid, _)| gid);
                        }
                    }
                    _ => {
                        self.active_id = Some(id);
                    }
                }
            }

            let Some(id) = self.active_id else {
                self.prev = PrevPadButtons::default();
                return InputState::default();
            };
            let Some(gp) = gilrs.connected_gamepad(id) else {
                self.prev = PrevPadButtons::default();
                return InputState::default();
            };

            let sx = gp.value(Axis::LeftStickX);
            let sy = gp.value(Axis::LeftStickY);
            let dx = gp.value(Axis::DPadX);
            let dy = gp.value(Axis::DPadY);
            let [stick_left, stick_right, stick_up, stick_down] = stick_directions(sx, sy);

            let left = gp.is_pressed(Button::DPadLeft) || dx < -0.5 || stick_left;
            let right = gp.is_pressed(Button::DPadRight) || dx > 0.5 || stick_right;
            let up = gp.is_pressed(Button::DPadUp) || dy > 0.5 || stick_up;
            let down = gp.is_pressed(Button::DPadDown) || dy < -0.5 || stick_down;

            let jump_held = gp.is_pressed(Button::South);
            let shoot_held = gp.is_pressed(Button::West) || gp.is_pressed(Button::RightTrigger2);
            let mega_held = gp.is_pressed(Button::North) || gp.is_pressed(Button::RightTrigger);
            let whip_held = gp.is_pressed(Button::East);
            let pause_held = gp.is_pressed(Button::Start);
            let restart_held = gp.is_pressed(Button::Select);

            let state = InputState {
                left,
                right,
                up,
                down,
                left_pressed: left && !self.prev.left,
                right_pressed: right && !self.prev.right,
                up_pressed: up && !self.prev.up,
                down_pressed: down && !self.prev.down,
                jump_held,
                jump_pressed: jump_held && !self.prev.jump,
                jump_released: !jump_held && self.prev.jump,
                shoot_held,
                shoot_pressed: shoot_held && !self.prev.shoot,
                mega_pressed: mega_held && !self.prev.mega,
                whip_held,
                whip_pressed: whip_held && !self.prev.whip,
                pause_pressed: pause_held && !self.prev.pause,
                confirm_pressed: (jump_held && !self.prev.jump) || (pause_held && !self.prev.pause),
                restart_pressed: restart_held && !self.prev.restart,
            };

            self.prev = PrevPadButtons {
                left,
                right,
                up,
                down,
                jump: jump_held,
                shoot: shoot_held,
                mega: mega_held,
                whip: whip_held,
                pause: pause_held,
                restart: restart_held,
            };

            state
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod wasm {
    use crate::game::InputState;

    #[link(wasm_import_module = "env")]
    extern "C" {
        fn rwj_gamepad_poll() -> u32;
    }

    pub struct GamepadManager {
        connected: bool,
        prev_mask: u32,
    }

    impl GamepadManager {
        pub fn new() -> Self {
            Self {
                connected: false,
                prev_mask: 0,
            }
        }

        /// The browser version does not vibrate.
        pub fn rumble(&mut self, _strength: f32) {}

        pub fn connected_name(&self) -> Option<String> {
            if self.connected {
                Some("BROWSER GAMEPAD".to_owned())
            } else {
                None
            }
        }

        pub fn poll(&mut self) -> InputState {
            let mask = unsafe { rwj_gamepad_poll() };
            self.connected = (mask & 1) != 0;
            if !self.connected {
                self.prev_mask = 0;
                return InputState::default();
            }

            let bit = |b: u32| (mask & b) != 0;
            let edge = |b: u32| (mask & b) != 0 && (self.prev_mask & b) == 0;

            let left = bit(1 << 1);
            let right = bit(1 << 2);
            let up = bit(1 << 3);
            let down = bit(1 << 4);
            let jump_held = bit(1 << 5);
            let shoot_held = bit(1 << 6);
            let whip_held = bit(1 << 8);
            let prev_jump = (self.prev_mask & (1 << 5)) != 0;

            let state = InputState {
                left,
                right,
                up,
                down,
                left_pressed: edge(1 << 1),
                right_pressed: edge(1 << 2),
                up_pressed: edge(1 << 3),
                down_pressed: edge(1 << 4),
                jump_held,
                jump_pressed: edge(1 << 5),
                jump_released: !jump_held && prev_jump,
                shoot_held,
                shoot_pressed: edge(1 << 6),
                mega_pressed: edge(1 << 7),
                whip_held,
                whip_pressed: edge(1 << 8),
                pause_pressed: edge(1 << 9),
                confirm_pressed: edge(1 << 5) || edge(1 << 9),
                restart_pressed: edge(1 << 10),
            };
            self.prev_mask = mask;
            state
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub use native::GamepadManager;
#[cfg(target_arch = "wasm32")]
pub use wasm::GamepadManager;

impl Default for GamepadManager {
    fn default() -> Self {
        Self::new()
    }
}
