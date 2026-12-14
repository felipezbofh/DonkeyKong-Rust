use crate::core::gamepad::{GamepadBackend, GamepadSnapshot};

pub struct StubGamepadBackend;

impl StubGamepadBackend {
    pub fn new() -> Self {
        Self
    }
}

impl GamepadBackend for StubGamepadBackend {
    fn poll(&mut self) -> Vec<GamepadSnapshot> {
        Vec::new()
    }
}
