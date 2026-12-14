use crate::core::input::{Action, InputState};
use crate::core::log::{log, LogLevel};

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "windows")]
mod windows;
#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
mod stub;

/// Configured controller profile preference (`auto`, `ps5`, `xbox`, or `generic`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ControllerProfile {
    #[default]
    Auto,
    Ps5,
    Xbox,
    Generic,
}

impl ControllerProfile {
    pub const ALL: [Self; 4] = [Self::Auto, Self::Ps5, Self::Xbox, Self::Generic];

    pub fn parse_config(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "auto" => Some(Self::Auto),
            "ps5" | "dualsense" | "playstation" | "ps4" => Some(Self::Ps5),
            "xbox" | "xboxone" | "xbox360" | "xinput" => Some(Self::Xbox),
            "generic" | "hid" | "standard" => Some(Self::Generic),
            _ => None,
        }
    }

    pub fn as_config_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Ps5 => "ps5",
            Self::Xbox => "xbox",
            Self::Generic => "generic",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Auto => Self::Ps5,
            Self::Ps5 => Self::Xbox,
            Self::Xbox => Self::Generic,
            Self::Generic => Self::Auto,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::Auto => Self::Generic,
            Self::Ps5 => Self::Auto,
            Self::Xbox => Self::Ps5,
            Self::Generic => Self::Xbox,
        }
    }
}

/// Active hardware/binding profile resolved from config + connected controller.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ResolvedProfile {
    Ps5,
    Xbox,
    #[default]
    Generic,
}

impl ResolvedProfile {
    pub fn from_configured(profile: ControllerProfile, detected: Option<Self>) -> Self {
        match profile {
            ControllerProfile::Auto => detected.unwrap_or(Self::Generic),
            ControllerProfile::Ps5 => Self::Ps5,
            ControllerProfile::Xbox => Self::Xbox,
            ControllerProfile::Generic => Self::Generic,
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::Ps5 => "PS5",
            Self::Xbox => "XBOX",
            Self::Generic => "GEN",
        }
    }

    pub fn menu_play_prompt(self, configured: ControllerProfile, connected: bool) -> &'static str {
        if !connected && configured == ControllerProfile::Auto {
            return "PRESS ENTER TO PLAY";
        }
        match self {
            Self::Ps5 => "PRESS ENTER OR CROSS",
            Self::Xbox => "PRESS ENTER OR A",
            Self::Generic => "PRESS ENTER OR START",
        }
    }

    pub fn pause_hint_line(self) -> &'static str {
        match self {
            Self::Ps5 => "OPT:RESUME  CIR:MENU",
            Self::Xbox => "MENU:RESUME  B:MENU",
            Self::Generic => "START:RESUME SEL:MENU",
        }
    }

    pub fn jump_pressed(self, s: &GamepadSnapshot) -> bool {
        match self {
            Self::Ps5 | Self::Xbox => s.south || s.west,
            Self::Generic => s.south || s.west || s.east,
        }
    }

    pub fn confirm_pressed(self, s: &GamepadSnapshot) -> bool {
        s.south || s.start
    }

    pub fn menu_back_pressed(self, s: &GamepadSnapshot) -> bool {
        match self {
            // Two-button generic pads may label their secondary thumb button East; avoid false
            // Menu->Title exits on Generic by using Select for Menu-back while East works in NameReg.
            Self::Ps5 | Self::Xbox => s.east,
            Self::Generic => s.select,
        }
    }

    pub fn name_reg_rub_pressed(self, s: &GamepadSnapshot) -> bool {
        let _ = self;
        s.east
    }

    pub fn pause_back_to_menu_pressed(self, s: &GamepadSnapshot) -> bool {
        match self {
            Self::Ps5 | Self::Xbox => s.east || s.select,
            Self::Generic => s.select || s.north,
        }
    }
}

/// Canonical controller state across all platforms (`+Y = Up`, `left_stick_x` `+1 = Right`).
#[derive(Debug, Clone, Default)]
pub struct GamepadSnapshot {
    pub name: String,
    pub detected_profile: ResolvedProfile,
    pub left_stick_x: f32,
    pub left_stick_y: f32,
    pub dpad_up: bool,
    pub dpad_down: bool,
    pub dpad_left: bool,
    pub dpad_right: bool,
    pub south: bool,
    pub east: bool,
    pub west: bool,
    pub north: bool,
    pub l1: bool,
    pub r1: bool,
    pub l2: bool,
    pub r2: bool,
    pub start: bool,
    pub select: bool,
    pub home: bool,
    pub l3: bool,
    pub r3: bool,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct CanonicalButtons {
    pub south: bool,
    pub east: bool,
    pub west: bool,
    pub north: bool,
    pub l1: bool,
    pub r1: bool,
    pub l2: bool,
    pub r2: bool,
    pub start: bool,
    pub select: bool,
    pub home: bool,
    pub l3: bool,
    pub r3: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GamepadSystemEvents {
    pub pause_toggle: bool,
    pub resume_with_confirm: bool,
    pub back_to_menu: bool,
    pub toggle_stats: bool,
    pub toggle_debug: bool,
    pub quit_app: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct RawSystemButtons {
    pause_toggle: bool,
    resume_with_confirm: bool,
    back_to_menu: bool,
    toggle_stats: bool,
    toggle_debug: bool,
    quit_app: bool,
}

pub const VENDOR_SONY: u16 = 0x054C;
pub const VENDOR_MICROSOFT: u16 = 0x045E;

pub const STICK_X_DEADZONE: f32 = 0.35;
pub const STICK_Y_DEADZONE: f32 = 0.50;
pub const STICK_Y_AXIS_DOMINANCE: f32 = 0.65;

pub fn detect_profile(
    vendor_id: u16,
    _product_id: u16,
    category: &str,
    name: &str,
) -> ResolvedProfile {
    let cat = category.to_ascii_lowercase();
    let dev = name.to_ascii_lowercase();

    if vendor_id == VENDOR_SONY
        || cat.contains("dualsense")
        || cat.contains("dualshock")
        || dev.contains("dualsense")
        || dev.contains("dualshock")
        || dev.contains("playstation")
        || dev.contains("ps5")
        || dev.contains("ps4")
    {
        return ResolvedProfile::Ps5;
    }

    if vendor_id == VENDOR_MICROSOFT
        || cat.contains("xbox")
        || dev.contains("xbox")
        || dev.contains("x-box")
        || dev.contains("xinput")
    {
        return ResolvedProfile::Xbox;
    }

    ResolvedProfile::Generic
}

pub fn normalize_axis(value: i32, logical_min: i32, logical_max: i32) -> f32 {
    if logical_max <= logical_min {
        return 0.0;
    }
    let span = (logical_max - logical_min) as f32;
    let normalized = ((value - logical_min) as f32 / span) * 2.0 - 1.0;
    normalized.clamp(-1.0, 1.0)
}

/// Convert an 8-way HID hat switch value (`0..=7` or `1..=8` based on `logical_min`) into `(up, down, left, right)`.
pub fn hat_to_dpad(value: i32, logical_min: i32, logical_max: i32) -> (bool, bool, bool, bool) {
    if value < logical_min || value > logical_max {
        return (false, false, false, false);
    }
    match value - logical_min {
        0 => (true, false, false, false),  // N
        1 => (true, false, false, true),   // NE
        2 => (false, false, false, true),  // E
        3 => (false, true, false, true),   // SE
        4 => (false, true, false, false),  // S
        5 => (false, true, true, false),   // SW
        6 => (false, false, true, false),  // W
        7 => (true, false, true, false),   // NW
        _ => (false, false, false, false),
    }
}

/// Map 0-indexed HID Button usages (Usage 1 at index 0, Usage 2 at index 1, etc.) to canonical buttons.
pub fn map_raw_hid_buttons(
    profile: ResolvedProfile,
    vendor_id: u16,
    raw_by_usage_idx: &[bool],
) -> CanonicalButtons {
    let btn = |idx: usize| raw_by_usage_idx.get(idx).copied().unwrap_or(false);
    let effective = match profile {
        ResolvedProfile::Generic if vendor_id == VENDOR_SONY => ResolvedProfile::Ps5,
        ResolvedProfile::Generic if vendor_id == VENDOR_MICROSOFT => ResolvedProfile::Xbox,
        other => other,
    };

    match effective {
        ResolvedProfile::Ps5 => CanonicalButtons {
            west: btn(0),   // Square
            south: btn(1),  // Cross
            east: btn(2),   // Circle
            north: btn(3),  // Triangle
            l1: btn(4),
            r1: btn(5),
            l2: btn(6),
            r2: btn(7),
            select: btn(8), // Create / Share
            start: btn(9),  // Options
            l3: btn(10),
            r3: btn(11),
            home: btn(12),  // PS button
        },
        ResolvedProfile::Xbox => {
            // Xbox BT HID (15+ usages) leaves gaps at index 2, 5, 8, 9, while USB/360 is dense 0..9.
            let is_bt_sparse = raw_by_usage_idx.len() >= 14
                && !btn(2)
                && !btn(5)
                && (btn(3) || btn(4) || btn(6) || btn(7) || btn(10) || btn(11) || raw_by_usage_idx.len() >= 15);
            if is_bt_sparse && raw_by_usage_idx.len() >= 15 && !raw_by_usage_idx[2] && !raw_by_usage_idx[5] {
                CanonicalButtons {
                    south: btn(0),
                    east: btn(1),
                    west: btn(3),
                    north: btn(4),
                    l1: btn(6),
                    r1: btn(7),
                    select: btn(10) || btn(15),
                    start: btn(11),
                    home: btn(12),
                    l3: btn(13),
                    r3: btn(14),
                    l2: false,
                    r2: false,
                }
            } else {
                CanonicalButtons {
                    south: btn(0),
                    east: btn(1),
                    west: btn(2),
                    north: btn(3),
                    l1: btn(4),
                    r1: btn(5),
                    select: btn(6),
                    start: btn(7),
                    l3: btn(8),
                    r3: btn(9),
                    home: btn(10),
                    l2: false,
                    r2: false,
                }
            }
        }
        ResolvedProfile::Generic => {
            // Standard generic USB pads place Start/Select at 8/9 (Logitech/SNES-USB) or 6/7.
            let has_extended_menu = raw_by_usage_idx.len() >= 10;
            CanonicalButtons {
                south: btn(0),
                east: btn(1),
                west: btn(2),
                north: btn(3),
                l1: btn(4),
                r1: btn(5),
                select: if has_extended_menu { btn(8) || btn(6) } else { btn(6) },
                start: if has_extended_menu { btn(9) || btn(7) } else { btn(7) },
                l2: has_extended_menu && btn(6),
                r2: has_extended_menu && btn(7),
                l3: btn(10),
                r3: btn(11),
                home: btn(12),
            }
        }
    }
}

pub fn directional_axes(s: &GamepadSnapshot) -> (bool, bool, bool, bool) {
    let left = s.dpad_left || s.left_stick_x <= -STICK_X_DEADZONE;
    let right = s.dpad_right || s.left_stick_x >= STICK_X_DEADZONE;
    let x_abs = s.left_stick_x.abs();
    let up = s.dpad_up
        || (s.left_stick_y >= STICK_Y_DEADZONE
            && s.left_stick_y >= x_abs * STICK_Y_AXIS_DOMINANCE);
    let down = s.dpad_down
        || (s.left_stick_y <= -STICK_Y_DEADZONE
            && (-s.left_stick_y) >= x_abs * STICK_Y_AXIS_DOMINANCE);
    (left, right, up, down)
}

#[derive(Debug, Clone)]
pub struct ControllerStatusSnapshot {
    pub configured_profile: ControllerProfile,
    pub active_profile: ResolvedProfile,
    pub connected_count: usize,
    pub primary_name: String,
}

trait GamepadBackend {
    fn poll(&mut self) -> Vec<GamepadSnapshot>;
}

#[cfg(target_os = "macos")]
type ActiveBackend = macos::MacGamepadBackend;
#[cfg(target_os = "linux")]
type ActiveBackend = linux::LinuxGamepadBackend;
#[cfg(target_os = "windows")]
type ActiveBackend = windows::WindowsGamepadBackend;
#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
type ActiveBackend = stub::StubGamepadBackend;

pub struct GamepadManager {
    backend: Box<dyn GamepadBackend>,
    configured_profile: ControllerProfile,
    connected: Vec<GamepadSnapshot>,
    prev_actions: [bool; Action::COUNT],
    prev_sys: RawSystemButtons,
    last_logged_name: Option<String>,
}

impl Default for GamepadManager {
    fn default() -> Self {
        Self::new(ControllerProfile::Auto)
    }
}

impl GamepadManager {
    pub fn new(configured_profile: ControllerProfile) -> Self {
        Self {
            backend: Box::new(ActiveBackend::new()),
            configured_profile,
            connected: Vec::new(),
            prev_actions: [false; Action::COUNT],
            prev_sys: RawSystemButtons::default(),
            last_logged_name: None,
        }
    }

    #[cfg(test)]
    fn with_mock(configured_profile: ControllerProfile) -> Self {
        struct MockBackend;
        impl GamepadBackend for MockBackend {
            fn poll(&mut self) -> Vec<GamepadSnapshot> {
                Vec::new()
            }
        }
        Self {
            backend: Box::new(MockBackend),
            configured_profile,
            connected: Vec::new(),
            prev_actions: [false; Action::COUNT],
            prev_sys: RawSystemButtons::default(),
            last_logged_name: None,
        }
    }

    pub fn set_configured_profile(&mut self, profile: ControllerProfile) {
        self.configured_profile = profile;
    }

    pub fn configured_profile(&self) -> ControllerProfile {
        self.configured_profile
    }

    pub fn active_profile(&self) -> ResolvedProfile {
        let detected = self.connected.first().map(|c| c.detected_profile);
        ResolvedProfile::from_configured(self.configured_profile, detected)
    }

    pub fn status(&self) -> ControllerStatusSnapshot {
        ControllerStatusSnapshot {
            configured_profile: self.configured_profile,
            active_profile: self.active_profile(),
            connected_count: self.connected.len(),
            primary_name: self
                .connected
                .first()
                .map(|c| c.name.clone())
                .unwrap_or_default(),
        }
    }

    pub fn poll(
        &mut self,
        input: &mut InputState,
        in_game: bool,
        is_paused: bool,
    ) -> GamepadSystemEvents {
        let snapshots = self.backend.poll();
        self.process_snapshots(snapshots, input, in_game, is_paused)
    }

    pub fn process_snapshots(
        &mut self,
        snapshots: Vec<GamepadSnapshot>,
        input: &mut InputState,
        in_game: bool,
        is_paused: bool,
    ) -> GamepadSystemEvents {
        self.connected = snapshots;
        let profile = self.active_profile();

        let current_name = self.connected.first().map(|c| c.name.clone());
        if current_name != self.last_logged_name {
            match &current_name {
                Some(name) => log(
                    LogLevel::Info,
                    &format!(
                        "controller connected: '{name}' (profile: {})",
                        profile.short_label()
                    ),
                ),
                None if self.last_logged_name.is_some() => {
                    log(LogLevel::Info, "controller disconnected.");
                }
                None => {}
            }
            self.last_logged_name = current_name;
        }

        let mut next_actions = [false; Action::COUNT];
        let mut raw_sys = RawSystemButtons::default();

        for pad in &self.connected {
            let (left, right, up, down) = directional_axes(pad);
            let jump = profile.jump_pressed(pad);
            let confirm = profile.confirm_pressed(pad);

            if is_paused {
                raw_sys.pause_toggle |= pad.start;
                raw_sys.resume_with_confirm |= pad.south;
                raw_sys.back_to_menu |= profile.pause_back_to_menu_pressed(pad);
            } else {
                next_actions[Action::MoveLeft as usize] |= left;
                next_actions[Action::MoveRight as usize] |= right;
                next_actions[Action::ClimbUp as usize] |= up;
                next_actions[Action::ClimbDown as usize] |= down;
                next_actions[Action::Jump as usize] |= jump;
                next_actions[Action::MenuPrev as usize] |= left || (!in_game && pad.l1);
                next_actions[Action::MenuNext as usize] |=
                    right || (!in_game && (pad.r1 || pad.select));
                next_actions[Action::MenuUp as usize] |= up;
                next_actions[Action::MenuDown as usize] |= down;
                next_actions[Action::MenuEnter as usize] |= confirm;
                next_actions[Action::MenuBack as usize] |= if in_game {
                    profile.name_reg_rub_pressed(pad)
                } else {
                    profile.menu_back_pressed(pad)
                };
                next_actions[Action::SkipCutscene as usize] |= jump || pad.start;
                next_actions[Action::ForceNextLvl as usize] |= pad.north;

                if in_game {
                    raw_sys.pause_toggle |= pad.start;
                }
            }

            raw_sys.toggle_stats |= pad.r3;
            raw_sys.toggle_debug |= pad.l3;
            raw_sys.quit_app |= (pad.select && pad.start) || pad.home;
        }

        for (idx, (&prev, &curr)) in self
            .prev_actions
            .iter()
            .zip(next_actions.iter())
            .enumerate()
        {
            if !prev && curr {
                input.record_gamepad_action_pressed_idx(idx);
            } else if prev && !curr {
                input.record_gamepad_action_released_idx(idx);
            }
        }
        self.prev_actions = next_actions;

        let events = GamepadSystemEvents {
            pause_toggle: raw_sys.pause_toggle && !self.prev_sys.pause_toggle,
            resume_with_confirm: raw_sys.resume_with_confirm && !self.prev_sys.resume_with_confirm,
            back_to_menu: raw_sys.back_to_menu && !self.prev_sys.back_to_menu,
            toggle_stats: raw_sys.toggle_stats && !self.prev_sys.toggle_stats,
            toggle_debug: raw_sys.toggle_debug && !self.prev_sys.toggle_debug,
            quit_app: raw_sys.quit_app && !self.prev_sys.quit_app,
        };
        self.prev_sys = raw_sys;
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_detection_recognizes_ps5_xbox_and_generic() {
        assert_eq!(
            detect_profile(VENDOR_SONY, 0x0CE6, "DualSense", "DualSense Wireless Controller"),
            ResolvedProfile::Ps5
        );
        assert_eq!(
            detect_profile(0, 0, "DualSense", "Controller"),
            ResolvedProfile::Ps5
        );
        assert_eq!(
            detect_profile(VENDOR_MICROSOFT, 0x0B13, "Xbox One", "Xbox Wireless Controller"),
            ResolvedProfile::Xbox
        );
        assert_eq!(
            detect_profile(0, 0, "Xbox One", "Controller"),
            ResolvedProfile::Xbox
        );
        assert_eq!(
            detect_profile(0x046D, 0xC216, "HID", "Logitech Dual Action"),
            ResolvedProfile::Generic
        );
    }

    #[test]
    fn raw_hid_mapping_distinguishes_ps5_xbox_and_generic_buttons() {
        let mut ps5_raw = [false; 14];
        ps5_raw[1] = true; // HID usage 2 = Cross on DualSense
        ps5_raw[9] = true; // HID usage 10 = Options on DualSense
        let ps5 = map_raw_hid_buttons(ResolvedProfile::Ps5, VENDOR_SONY, &ps5_raw);
        assert!(ps5.south);
        assert!(ps5.start);
        assert!(!ps5.east);

        let mut xbox_bt_raw = [false; 16];
        xbox_bt_raw[0] = true; // A
        xbox_bt_raw[3] = true; // X
        xbox_bt_raw[11] = true; // Menu
        let xbox = map_raw_hid_buttons(ResolvedProfile::Xbox, VENDOR_MICROSOFT, &xbox_bt_raw);
        assert!(xbox.south);
        assert!(xbox.west);
        assert!(xbox.start);

        let mut gen_raw = [false; 10];
        gen_raw[0] = true;
        gen_raw[8] = true;
        gen_raw[9] = true;
        let gen = map_raw_hid_buttons(ResolvedProfile::Generic, 0x0810, &gen_raw);
        assert!(gen.south);
        assert!(gen.select);
        assert!(gen.start);
    }

    #[test]
    fn hat_switch_decodes_both_zero_and_one_based_pov() {
        assert_eq!(hat_to_dpad(0, 0, 7), (true, false, false, false));
        assert_eq!(hat_to_dpad(3, 0, 7), (false, true, false, true));
        assert_eq!(hat_to_dpad(8, 0, 7), (false, false, false, false));
        assert_eq!(hat_to_dpad(1, 1, 8), (true, false, false, false));
        assert_eq!(hat_to_dpad(7, 1, 8), (false, false, true, false));
        assert_eq!(hat_to_dpad(0, 1, 8), (false, false, false, false));
    }

    #[test]
    fn stick_deadzone_prevents_accidental_ladder_grab_when_running() {
        let shallow_diag = GamepadSnapshot {
            left_stick_x: 0.90,
            left_stick_y: 0.38,
            ..Default::default()
        };
        assert_eq!(
            directional_axes(&shallow_diag),
            (false, true, false, false)
        );

        let steep_up = GamepadSnapshot {
            left_stick_x: 0.15,
            left_stick_y: 0.85,
            ..Default::default()
        };
        assert_eq!(directional_axes(&steep_up), (false, false, true, false));
    }

    #[test]
    fn edge_latch_survives_zero_tick_frames_and_triggers_once() {
        let mut mgr = GamepadManager::with_mock(ControllerProfile::Auto);
        let mut input = InputState::new();

        let ps5_press = GamepadSnapshot {
            name: "DualSense Wireless Controller".to_string(),
            detected_profile: ResolvedProfile::Ps5,
            south: true,
            ..Default::default()
        };
        // Poll 1: pressed (no simulation tick ran yet)
        mgr.process_snapshots(vec![ps5_press.clone()], &mut input, true, false);
        // Poll 2: released before simulation tick ran (e.g., high-refresh frame)
        mgr.process_snapshots(
            vec![GamepadSnapshot {
                detected_profile: ResolvedProfile::Ps5,
                ..Default::default()
            }],
            &mut input,
            true,
            false,
        );
        // Tick 1 still sees the Jump edge!
        assert!(input.is_action_triggered(Action::Jump));
        input.update_key_states();
        // Tick 2 does not re-trigger Jump
        assert!(!input.is_action_triggered(Action::Jump));
    }

    #[test]
    fn select_plus_start_triggers_quit_and_menu_start_starts_game() {
        let mut mgr = GamepadManager::with_mock(ControllerProfile::Xbox);
        let mut input = InputState::new();

        let xbox_menu = GamepadSnapshot {
            detected_profile: ResolvedProfile::Xbox,
            south: true,
            ..Default::default()
        };
        mgr.process_snapshots(vec![xbox_menu], &mut input, false, false);
        assert!(input.is_action_triggered(Action::MenuEnter));
        input.update_key_states();

        let xbox_quit = GamepadSnapshot {
            detected_profile: ResolvedProfile::Xbox,
            select: true,
            start: true,
            ..Default::default()
        };
        let ev = mgr.process_snapshots(vec![xbox_quit.clone()], &mut input, true, false);
        assert!(ev.quit_app);
        let ev2 = mgr.process_snapshots(vec![xbox_quit], &mut input, true, false);
        assert!(!ev2.quit_app);
    }

    #[test]
    fn pause_resume_and_back_to_menu_respect_profiles() {
        let mut mgr = GamepadManager::with_mock(ControllerProfile::Auto);
        let mut input = InputState::new();

        // Start (Options) pauses gameplay without triggering Jump/SkipCutscene
        let ev = mgr.process_snapshots(
            vec![GamepadSnapshot {
                detected_profile: ResolvedProfile::Ps5,
                start: true,
                ..Default::default()
            }],
            &mut input,
            true,
            false,
        );
        assert!(ev.pause_toggle);
        assert!(!input.is_action_triggered(Action::Jump));

        // While paused, Circle triggers back_to_menu, Cross triggers resume_with_confirm
        let ev_back = mgr.process_snapshots(
            vec![GamepadSnapshot {
                detected_profile: ResolvedProfile::Ps5,
                east: true,
                ..Default::default()
            }],
            &mut input,
            true,
            true,
        );
        assert!(ev_back.back_to_menu);

        let ev_resume = mgr.process_snapshots(
            vec![GamepadSnapshot {
                detected_profile: ResolvedProfile::Ps5,
                south: true,
                ..Default::default()
            }],
            &mut input,
            true,
            true,
        );
        assert!(ev_resume.resume_with_confirm);
        input.clear_gamepad_presses();
        assert!(!input.is_action_triggered(Action::Jump));
    }

    #[test]
    fn menu_navigation_and_generic_jump_bindings_work() {
        let mut mgr = GamepadManager::with_mock(ControllerProfile::Generic);
        let mut input = InputState::new();

        // Generic 2-button pad: East still jumps during gameplay, Select (not East) goes MenuBack
        mgr.process_snapshots(
            vec![GamepadSnapshot {
                east: true,
                ..Default::default()
            }],
            &mut input,
            false,
            false,
        );
        assert!(!input.is_action_triggered(Action::MenuBack));
        input.update_key_states();

        // Release before pressing East again during active gameplay
        mgr.process_snapshots(vec![GamepadSnapshot::default()], &mut input, false, false);
        input.update_key_states();

        mgr.process_snapshots(
            vec![GamepadSnapshot {
                east: true,
                ..Default::default()
            }],
            &mut input,
            true,
            false,
        );
        assert!(input.is_action_triggered(Action::Jump));
        input.update_key_states();

        // Menu L1/R1 triggers profile nav
        mgr.process_snapshots(
            vec![GamepadSnapshot {
                r1: true,
                ..Default::default()
            }],
            &mut input,
            false,
            false,
        );
        assert!(input.is_action_triggered(Action::MenuNext));
    }
}
