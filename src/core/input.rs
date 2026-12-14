#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum Key {
    N,
    A,
    D,
    W,
    S,
    Left,
    Right,
    Up,
    Down,
    Enter,
    Space,
    Backspace,
    Escape,
    Tab,
    O,
    P,
    Count,
}

impl Key {
    pub const COUNT: usize = Self::Count as usize;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum Action {
    ForceNextLvl = 0,
    MoveLeft,
    MoveRight,
    ClimbUp,
    ClimbDown,
    Jump,
    MenuPrev,
    MenuNext,
    MenuUp,
    MenuDown,
    MenuEnter,
    MenuBack,
    SkipCutscene,
    Count,
}

impl Action {
    pub const COUNT: usize = Self::Count as usize;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionTrigger {
    OnPress,
    WhileDown,
}

pub const ACTION_TRIGGERS: [ActionTrigger; Action::COUNT] = [
    ActionTrigger::OnPress,   // ForceNextLvl
    ActionTrigger::WhileDown, // MoveLeft
    ActionTrigger::WhileDown, // MoveRight
    ActionTrigger::WhileDown, // ClimbUp
    ActionTrigger::WhileDown, // ClimbDown
    ActionTrigger::OnPress,   // Jump
    ActionTrigger::WhileDown, // MenuPrev
    ActionTrigger::WhileDown, // MenuNext
    ActionTrigger::WhileDown, // MenuUp
    ActionTrigger::WhileDown, // MenuDown
    ActionTrigger::OnPress,   // MenuEnter
    ActionTrigger::OnPress,   // MenuBack
    ActionTrigger::OnPress,   // SkipCutscene
];

pub type ControlScheme = [Key; Action::COUNT];

pub const WASD_CONTROL_SCHEME: ControlScheme = [
    Key::N,         // ForceNextLvl
    Key::A,         // MoveLeft
    Key::D,         // MoveRight
    Key::W,         // ClimbUp
    Key::S,         // ClimbDown
    Key::W,         // Jump
    Key::Left,      // MenuPrev
    Key::Right,     // MenuNext
    Key::Up,        // MenuUp
    Key::Down,      // MenuDown
    Key::Enter,     // MenuEnter
    Key::Backspace, // MenuBack
    Key::Space,     // SkipCutscene
];

pub const ARROWS_CONTROL_SCHEME: ControlScheme = [
    Key::N,         // ForceNextLvl
    Key::Left,      // MoveLeft
    Key::Right,     // MoveRight
    Key::Up,        // ClimbUp
    Key::Down,      // ClimbDown
    Key::Space,     // Jump
    Key::Left,      // MenuPrev
    Key::Right,     // MenuNext
    Key::Up,        // MenuUp
    Key::Down,      // MenuDown
    Key::Enter,     // MenuEnter
    Key::Backspace, // MenuBack
    Key::Space,     // SkipCutscene
];

#[derive(Debug, Clone, Copy)]
struct KeyState {
    is_pressed: bool,
    is_released: bool,
    is_down: bool,
    is_seen: bool,
}

impl Default for KeyState {
    fn default() -> Self {
        Self {
            is_pressed: false,
            is_released: false,
            is_down: false,
            is_seen: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct InputState {
    key_states: [KeyState; Key::COUNT],
    gamepad_states: [KeyState; Action::COUNT],
    control_scheme: &'static ControlScheme,
}

impl Default for InputState {
    fn default() -> Self {
        Self {
            key_states: [KeyState::default(); Key::COUNT],
            gamepad_states: [KeyState::default(); Action::COUNT],
            control_scheme: &ARROWS_CONTROL_SCHEME,
        }
    }
}

impl InputState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_action_triggered(&self, action: Action) -> bool {
        let action_idx = action as usize;
        let key_idx = self.control_scheme[action_idx] as usize;
        match ACTION_TRIGGERS[action_idx] {
            ActionTrigger::OnPress => {
                self.key_states[key_idx].is_pressed || self.gamepad_states[action_idx].is_pressed
            }
            ActionTrigger::WhileDown => {
                self.key_states[key_idx].is_down || self.gamepad_states[action_idx].is_down
            }
        }
    }

    pub fn record_key_pressed(&mut self, key: Key) {
        let state = &mut self.key_states[key as usize];
        state.is_pressed = true;
        state.is_down = true;
        state.is_seen = false;
    }

    pub fn record_key_released(&mut self, key: Key) {
        let state = &mut self.key_states[key as usize];
        if !state.is_seen {
            state.is_released = true;
        } else {
            state.is_down = false;
        }
    }

    pub fn record_gamepad_action_pressed(&mut self, action: Action) {
        self.record_gamepad_action_pressed_idx(action as usize);
    }

    pub fn record_gamepad_action_pressed_idx(&mut self, idx: usize) {
        if let Some(state) = self.gamepad_states.get_mut(idx) {
            state.is_pressed = true;
            state.is_down = true;
            state.is_seen = false;
        }
    }

    pub fn record_gamepad_action_released(&mut self, action: Action) {
        self.record_gamepad_action_released_idx(action as usize);
    }

    pub fn record_gamepad_action_released_idx(&mut self, idx: usize) {
        if let Some(state) = self.gamepad_states.get_mut(idx) {
            if !state.is_seen {
                state.is_released = true;
            } else {
                state.is_down = false;
            }
        }
    }

    pub fn clear_gamepad_presses(&mut self) {
        for state in &mut self.gamepad_states {
            state.is_pressed = false;
            state.is_seen = true;
        }
    }

    pub fn set_control_scheme(&mut self, scheme: &'static ControlScheme) {
        self.control_scheme = scheme;
    }

    pub fn control_scheme(&self) -> &'static ControlScheme {
        self.control_scheme
    }

    /// Required to be called every tick to clear edge triggers and process latched releases.
    pub fn update_key_states(&mut self) {
        for state in &mut self.key_states {
            state.is_pressed = false;
            state.is_seen = true;
            if state.is_released {
                state.is_down = false;
                state.is_released = false;
            }
        }
        for state in &mut self.gamepad_states {
            state.is_pressed = false;
            state.is_seen = true;
            if state.is_released {
                state.is_down = false;
                state.is_released = false;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn press_and_release_in_same_tick_still_registers() {
        let mut input = InputState::new();
        input.record_key_pressed(Key::Space);
        input.record_key_released(Key::Space);
        assert!(input.is_action_triggered(Action::Jump));
        input.update_key_states();
        assert!(!input.is_action_triggered(Action::Jump));
    }

    #[test]
    fn wasd_scheme_maps_movement_and_jump() {
        let mut input = InputState::new();
        input.set_control_scheme(&WASD_CONTROL_SCHEME);
        input.record_key_pressed(Key::A);
        input.record_key_pressed(Key::W);
        assert!(input.is_action_triggered(Action::MoveLeft));
        assert!(input.is_action_triggered(Action::Jump));
        input.update_key_states();
        assert!(input.is_action_triggered(Action::MoveLeft));
        assert!(!input.is_action_triggered(Action::Jump));
    }
}
