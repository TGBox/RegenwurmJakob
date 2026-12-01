//! Cross-platform gamepad driver built on `gilrs` (native) with clean WASM fallback stub.

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use gilrs::{Axis, Button, Event, EventType, GamepadId, Gilrs};

    use crate::game::InputState;

    const STICK_DEADZONE: f32 = 0.25;

    #[derive(Debug, Default, Clone, Copy)]
    struct PrevPadButtons {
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
            }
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
            let radial_ok = (sx * sx + sy * sy).sqrt() > STICK_DEADZONE;

            let left = gp.is_pressed(Button::DPadLeft) || dx < -0.5 || (radial_ok && sx < -0.35);
            let right = gp.is_pressed(Button::DPadRight) || dx > 0.5 || (radial_ok && sx > 0.35);
            let up = gp.is_pressed(Button::DPadUp) || dy > 0.5 || (radial_ok && sy > 0.40);
            let down = gp.is_pressed(Button::DPadDown) || dy < -0.5 || (radial_ok && sy < -0.40);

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
                up_pressed: up && !self.prev.up,
                down_pressed: down && !self.prev.down,
                jump_held,
                jump_pressed: jump_held && !self.prev.jump,
                jump_released: !jump_held && self.prev.jump,
                shoot_held,
                shoot_pressed: shoot_held && !self.prev.shoot,
                mega_pressed: mega_held && !self.prev.mega,
                whip_pressed: whip_held && !self.prev.whip,
                pause_pressed: pause_held && !self.prev.pause,
                confirm_pressed: (jump_held && !self.prev.jump) || (pause_held && !self.prev.pause),
                restart_pressed: restart_held && !self.prev.restart,
            };

            self.prev = PrevPadButtons {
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

    pub struct GamepadManager;

    impl GamepadManager {
        pub fn new() -> Self {
            Self
        }

        pub fn connected_name(&self) -> Option<String> {
            None
        }

        pub fn poll(&mut self) -> InputState {
            InputState::default()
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
