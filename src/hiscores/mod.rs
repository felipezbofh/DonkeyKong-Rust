use std::path::{Path, PathBuf};

use crate::assets::fonts::TextColor;
use crate::assets::sprites::{draw_sprite_i, SpriteId};
use crate::backend::{Renderer, Rgb};
use crate::core::config::IniFile;
use crate::core::input::{Action, InputState};
use crate::core::log::{log, LogLevel};
use crate::core::math::Vec2i;
use crate::core::paths::resolve_hiscore_path;

pub const SCORE_NAME_LEN: usize = 3;
pub const HISCORE_TABLE_SIZE: usize = 5;
pub const HISCORE_FILEPATH: &str = "assets/hiscores.ini";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HiscoreEntry {
    pub name: String,
    pub value: i32,
}

impl Default for HiscoreEntry {
    fn default() -> Self {
        Self {
            name: "---".to_string(),
            value: 0,
        }
    }
}

pub type HiscoreTable = [HiscoreEntry; HISCORE_TABLE_SIZE];

#[derive(Debug, Clone)]
pub struct HiscoresState {
    table: HiscoreTable,
    filepath: PathBuf,
}

impl Default for HiscoresState {
    fn default() -> Self {
        Self::new(resolve_hiscore_path(HISCORE_FILEPATH))
    }
}

impl HiscoresState {
    pub fn new(filepath: impl Into<PathBuf>) -> Self {
        Self {
            table: std::array::from_fn(|_| HiscoreEntry::default()),
            filepath: filepath.into(),
        }
    }

    fn is_name_char(c: char) -> bool {
        c.is_ascii_uppercase() || c == '.' || c == '-'
    }

    pub fn load_hiscores(&mut self) -> &HiscoreTable {
        let Some(ini) = IniFile::load(&self.filepath) else {
            log(
                LogLevel::Warning,
                &format!(
                    "failed to load hiscores file; generating a new blank file at '{}'",
                    self.filepath.display()
                ),
            );
            for entry in &mut self.table {
                *entry = HiscoreEntry::default();
            }
            self.save_hiscores();
            return &self.table;
        };

        for i in 0..HISCORE_TABLE_SIZE {
            let name_key = format!("NAME{i}");
            let score_key = format!("SCORE{i}");
            let Some(name) = ini.get("", &name_key) else {
                log(
                    LogLevel::Warning,
                    &format!("failed to load hiscore {name_key}"),
                );
                self.table[i] = HiscoreEntry::default();
                continue;
            };
            if name.chars().count() != SCORE_NAME_LEN {
                log(
                    LogLevel::Warning,
                    &format!("loaded hiscore {name_key} not a valid name; must have 3 characters."),
                );
                self.table[i] = HiscoreEntry::default();
                continue;
            }
            if !name.chars().all(Self::is_name_char) {
                log(
                    LogLevel::Warning,
                    &format!(
                        "loaded hiscore {name_key} not a valid name; must only have characters [A-Z] or . or -"
                    ),
                );
                self.table[i] = HiscoreEntry::default();
                continue;
            }
            let Some(score_str) = ini.get("", &score_key) else {
                log(
                    LogLevel::Warning,
                    &format!("failed to load hiscore {score_key}"),
                );
                self.table[i] = HiscoreEntry::default();
                continue;
            };
            match score_str.parse::<i32>() {
                Ok(val) => {
                    self.table[i] = HiscoreEntry {
                        name: name.to_string(),
                        value: val,
                    };
                }
                Err(_) => {
                    log(
                        LogLevel::Warning,
                        &format!(
                            "failed to parse score value for hiscore {score_key}; must be a valid integer."
                        ),
                    );
                    self.table[i] = HiscoreEntry::default();
                }
            }
        }
        self.table.sort_by_key(|entry| entry.value);
        &self.table
    }

    pub fn save_hiscores(&self) {
        let mut ini = IniFile::default();
        for i in 0..HISCORE_TABLE_SIZE {
            ini.set("", format!("NAME{i}"), &self.table[i].name);
            ini.set("", format!("SCORE{i}"), self.table[i].value.to_string());
        }
        if let Err(err) = ini.save(&self.filepath) {
            log(
                LogLevel::Warning,
                &format!(
                    "failed to save hiscores to '{}': {err}",
                    self.filepath.display()
                ),
            );
        }
    }

    pub fn get_hiscore_table(&self) -> &HiscoreTable {
        &self.table
    }

    pub fn get_top_hiscore(&self) -> i32 {
        self.table[HISCORE_TABLE_SIZE - 1].value
    }

    pub fn is_hiscore(&self, new_score: i32) -> bool {
        new_score > self.table[0].value
    }

    pub fn insert_hiscore(&mut self, name: String, new_score: i32) {
        if !self.is_hiscore(new_score) {
            return;
        }
        let mut table_pos = 0usize;
        while table_pos < HISCORE_TABLE_SIZE && new_score > self.table[table_pos].value {
            table_pos += 1;
        }
        let insert_idx = table_pos.saturating_sub(1).min(HISCORE_TABLE_SIZE - 1);
        for i in 0..insert_idx {
            self.table[i] = self.table[i + 1].clone();
        }
        self.table[insert_idx] = HiscoreEntry {
            name,
            value: new_score,
        };
    }

    pub fn log_hiscores(&self) {
        log(LogLevel::Info, "hiscore table");
        log(LogLevel::Info, "-------------");
        for score in &self.table {
            log(LogLevel::Info, &format!("{} : {}", score.name, score.value));
        }
    }

    pub fn draw_hiscore_table(&self, renderer: &mut dyn Renderer, left_px: i32, bottom_px: i32) {
        const PREFIXES: [&str; HISCORE_TABLE_SIZE] = ["1ST", "2ND", "3RD", "4TH", "5TH"];
        for (i, prefix) in PREFIXES.iter().enumerate() {
            let txt_color = if i < HISCORE_TABLE_SIZE / 2 {
                TextColor::Yellow
            } else {
                TextColor::Red
            };
            let y_px = bottom_px + (i as i32 * 16);
            let table_index = HISCORE_TABLE_SIZE - 1 - i;
            renderer.draw_text(left_px as f32, y_px as f32, prefix, txt_color);
            let score_str = format!("{:07}", self.table[table_index].value.max(0));
            renderer.draw_text((left_px + 35) as f32, y_px as f32, &score_str, txt_color);
            renderer.draw_text(
                (left_px + 100) as f32,
                y_px as f32,
                &self.table[table_index].name,
                txt_color,
            );
        }
    }

    pub fn filepath(&self) -> &Path {
        &self.filepath
    }
}

#[derive(Debug, Clone, Copy)]
struct KeypadKey {
    position_px: Vec2i,
    key: char,
}

const CHAR_KEY_COUNT: usize = 26;
const SYM_KEY_COUNT: usize = 2; // '.' and '-'
const CTRL_KEY_COUNT: usize = 2; // 'r' (rub) and 'e' (end)
const KEY_COUNT: usize = CHAR_KEY_COUNT + SYM_KEY_COUNT + CTRL_KEY_COUNT;

const KEYS_PER_ROW: usize = 10;
const KEY_SPACING: i32 = 13;
const KEY_SIZE: i32 = 8;
const RUB_END_WIDTH_PX: f32 = 14.0;
const RUB_END_HEIGHT_PX: f32 = 5.0;
const FOCUS_BOX_PADDING: i32 = 2;
const KEY_REPEAT_PERIOD_S: f32 = 0.1;
const REG_TIME_PERIOD_S: f32 = 30.0;
const SIGNAL_SUCCESS_PERIOD_S: f32 = 3.0;

fn build_keypad() -> [KeypadKey; KEY_COUNT] {
    let mut keys = [KeypadKey {
        position_px: Vec2i::new(0, 0),
        key: 'A',
    }; KEY_COUNT];
    for (i, slot) in keys.iter_mut().take(CHAR_KEY_COUNT).enumerate() {
        let col = (i % KEYS_PER_ROW) as i32;
        let row = (i / KEYS_PER_ROW) as i32;
        slot.position_px = Vec2i::new(48 + col * KEY_SPACING, 88 + row * KEY_SPACING);
        slot.key = (b'A' + i as u8) as char;
    }
    let mut index = CHAR_KEY_COUNT;
    keys[index] = KeypadKey {
        position_px: Vec2i::new(126, 114),
        key: '.',
    };
    index += 1;
    keys[index] = KeypadKey {
        position_px: Vec2i::new(139, 114),
        key: '-',
    };
    index += 1;
    keys[index] = KeypadKey {
        position_px: Vec2i::new(152, 115),
        key: 'r',
    };
    index += 1;
    keys[index] = KeypadKey {
        position_px: Vec2i::new(170, 115),
        key: 'e',
    };
    keys
}

#[derive(Debug, Clone)]
pub struct NameRegState {
    key_pad: [KeypadKey; KEY_COUNT],
    focused_key_index: usize,
    key_repeat_clock_s: f32,
    input_name: String,
    input_hiscore: i32,
    expiration_clock_s: f32,
    score_registered: bool,
    reg_done: bool,
}

impl Default for NameRegState {
    fn default() -> Self {
        Self::new()
    }
}

impl NameRegState {
    pub fn new() -> Self {
        Self {
            key_pad: build_keypad(),
            focused_key_index: 0,
            key_repeat_clock_s: 0.0,
            input_name: String::new(),
            input_hiscore: 0,
            expiration_clock_s: 0.0,
            score_registered: false,
            reg_done: false,
        }
    }

    pub fn on_enter(&mut self, new_hiscore: i32) {
        self.focused_key_index = 0;
        self.input_name.clear();
        self.input_hiscore = new_hiscore;
        self.key_repeat_clock_s = 0.0;
        self.expiration_clock_s = 0.0;
        self.score_registered = false;
        self.reg_done = false;
    }

    pub fn update(&mut self, dt_s: f32, input: &InputState, hiscores: &mut HiscoresState) {
        self.expiration_clock_s += dt_s;
        self.key_repeat_clock_s += dt_s;
        if (self.score_registered && self.expiration_clock_s > SIGNAL_SUCCESS_PERIOD_S)
            || (!self.score_registered && self.expiration_clock_s > REG_TIME_PERIOD_S)
        {
            self.reg_done = true;
        }
        if self.key_repeat_clock_s > KEY_REPEAT_PERIOD_S {
            if input.is_action_triggered(Action::MenuPrev) {
                self.key_repeat_clock_s = 0.0;
                self.focused_key_index = if self.focused_key_index == 0 {
                    KEY_COUNT - 1
                } else {
                    self.focused_key_index - 1
                };
            }
            if input.is_action_triggered(Action::MenuNext) {
                self.key_repeat_clock_s = 0.0;
                self.focused_key_index = (self.focused_key_index + 1) % KEY_COUNT;
            }
            if input.is_action_triggered(Action::MenuUp) {
                self.key_repeat_clock_s = 0.0;
                self.focused_key_index = (self.focused_key_index + KEY_COUNT - KEYS_PER_ROW) % KEY_COUNT;
            }
            if input.is_action_triggered(Action::MenuDown) {
                self.key_repeat_clock_s = 0.0;
                self.focused_key_index = (self.focused_key_index + KEYS_PER_ROW) % KEY_COUNT;
            }
        }
        if input.is_action_triggered(Action::MenuBack) && !self.score_registered {
            self.input_name.pop();
        }
        if input.is_action_triggered(Action::MenuEnter) && self.input_name.len() < SCORE_NAME_LEN {
            let input_key = self.key_pad[self.focused_key_index].key;
            if input_key == 'r' {
                self.input_name.pop();
            } else if input_key == 'e' {
                while self.input_name.len() < SCORE_NAME_LEN {
                    self.input_name.push('-');
                }
            } else {
                self.input_name.push(input_key);
            }

            if self.input_name.len() >= SCORE_NAME_LEN {
                hiscores.insert_hiscore(self.input_name.clone(), self.input_hiscore);
                hiscores.save_hiscores();
                self.score_registered = true;
                self.expiration_clock_s = 0.0;
            }
        }
    }

    pub fn draw(&self, renderer: &mut dyn Renderer, hiscores: &HiscoresState) {
        renderer.draw_text(48.0, 48.0, "NAME REGISTRATION", TextColor::Red);
        renderer.draw_text(64.0, 64.0, "NAME:___", TextColor::Cyan);
        renderer.draw_text(104.0, 62.0, &self.input_name, TextColor::Cyan);

        if self.score_registered {
            renderer.draw_text(16.0, 144.0, "YOUR NAME WAS REGISTERED", TextColor::Cyan);
        } else {
            renderer.draw_text(55.0, 144.0, "REGI TIME", TextColor::Cyan);
            let remaining = (REG_TIME_PERIOD_S - self.expiration_clock_s).max(0.0) as i32;
            renderer.draw_text(140.0, 144.0, &format!("<{remaining}>"), TextColor::Cyan);
        }

        let mut buf = [0u8; 4];
        for key in &self.key_pad {
            if key.key == 'r' {
                draw_sprite_i(renderer, SpriteId::Rub, key.position_px, false, false);
            } else if key.key == 'e' {
                draw_sprite_i(renderer, SpriteId::End, key.position_px, false, false);
            } else {
                let s = key.key.encode_utf8(&mut buf);
                renderer.draw_text(
                    key.position_px.x as f32,
                    key.position_px.y as f32,
                    s,
                    TextColor::Green,
                );
            }
        }

        hiscores.draw_hiscore_table(renderer, 20, 160);

        let focused = self.key_pad[self.focused_key_index];
        let white = Rgb::new(255, 255, 255);
        if focused.key == 'r' || focused.key == 'e' {
            renderer.draw_rect_outline(
                (focused.position_px.x - FOCUS_BOX_PADDING) as f32,
                (focused.position_px.y - FOCUS_BOX_PADDING - 2) as f32,
                (focused.position_px.x as f32 + RUB_END_WIDTH_PX) + FOCUS_BOX_PADDING as f32,
                (focused.position_px.y as f32 + RUB_END_HEIGHT_PX) + FOCUS_BOX_PADDING as f32 + 1.0,
                1.0,
                white,
            );
        } else {
            renderer.draw_rect_outline(
                (focused.position_px.x - FOCUS_BOX_PADDING) as f32,
                (focused.position_px.y - FOCUS_BOX_PADDING - 1) as f32,
                (focused.position_px.x + KEY_SIZE + FOCUS_BOX_PADDING) as f32,
                (focused.position_px.y + KEY_SIZE + FOCUS_BOX_PADDING - 1) as f32,
                1.0,
                white,
            );
        }
    }

    pub fn is_done(&self) -> bool {
        self.reg_done
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::input::Key;

    #[test]
    fn inserting_hiscore_keeps_sorted_ascending_order() {
        let mut hs = HiscoresState::new("/tmp/nonexistent_dk_test_hiscore.ini");
        hs.insert_hiscore("CAT".to_string(), 500);
        hs.insert_hiscore("DOG".to_string(), 300);
        hs.insert_hiscore("MUN".to_string(), 400);
        hs.insert_hiscore("TOP".to_string(), 900);
        assert_eq!(hs.get_top_hiscore(), 900);
        assert!(hs.is_hiscore(100));
        assert!(!hs.is_hiscore(0));
    }

    #[test]
    fn name_registration_handles_rub_and_end() {
        let path = std::env::temp_dir().join("dk_rust_test_reg_hiscore.ini");
        let _ = std::fs::remove_file(&path);
        let mut hs = HiscoresState::new(&path);
        hs.load_hiscores();

        let mut reg = NameRegState::new();
        reg.on_enter(1500);

        let mut input = InputState::new();
        // Enter 'A'
        input.record_key_pressed(Key::Enter);
        reg.update(0.016, &input, &mut hs);
        input.update_key_states();

        // Move to 'B'
        input.record_key_pressed(Key::Right);
        reg.update(0.2, &input, &mut hs);
        input.update_key_states();
        input.record_key_released(Key::Right);
        input.update_key_states();

        // Enter 'B'
        input.record_key_pressed(Key::Enter);
        reg.update(0.016, &input, &mut hs);
        input.update_key_states();

        // Move backwards twice -> 'A' -> 'e' (END)
        for _ in 0..2 {
            input.record_key_pressed(Key::Left);
            reg.update(0.2, &input, &mut hs);
            input.update_key_states();
            input.record_key_released(Key::Left);
            input.update_key_states();
        }
        // Enter END -> completes with "AB-"
        input.record_key_pressed(Key::Enter);
        reg.update(0.016, &input, &mut hs);
        assert_eq!(hs.get_top_hiscore(), 1500);
        assert_eq!(hs.get_hiscore_table()[HISCORE_TABLE_SIZE - 1].name, "AB-");

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn name_registration_supports_vertical_grid_and_gamepad_back() {
        let path = std::env::temp_dir().join("dk_rust_test_pad_reg_hiscore.ini");
        let _ = std::fs::remove_file(&path);
        let mut hs = HiscoresState::new(&path);
        hs.load_hiscores();

        let mut reg = NameRegState::new();
        reg.on_enter(2500);

        let mut input = InputState::new();
        // Enter 'A'
        input.record_gamepad_action_pressed(Action::MenuEnter);
        reg.update(0.016, &input, &mut hs);
        input.update_key_states();
        input.record_gamepad_action_released(Action::MenuEnter);
        input.update_key_states();

        // Move down 1 row ('A' -> 'K') and enter 'K'
        input.record_gamepad_action_pressed(Action::MenuDown);
        reg.update(0.2, &input, &mut hs);
        input.update_key_states();
        input.record_gamepad_action_released(Action::MenuDown);
        input.update_key_states();

        input.record_gamepad_action_pressed(Action::MenuEnter);
        reg.update(0.016, &input, &mut hs);
        input.update_key_states();
        input.record_gamepad_action_released(Action::MenuEnter);
        input.update_key_states();

        // Press MenuBack (RUB) to delete 'K', move down again ('K' -> 'U'), enter 'U' twice -> "AUU"
        input.record_gamepad_action_pressed(Action::MenuBack);
        reg.update(0.016, &input, &mut hs);
        input.update_key_states();
        input.record_gamepad_action_released(Action::MenuBack);
        input.update_key_states();

        input.record_gamepad_action_pressed(Action::MenuDown);
        reg.update(0.2, &input, &mut hs);
        input.update_key_states();
        input.record_gamepad_action_released(Action::MenuDown);
        input.update_key_states();

        input.record_gamepad_action_pressed(Action::MenuEnter);
        reg.update(0.016, &input, &mut hs);
        input.update_key_states();
        input.record_gamepad_action_released(Action::MenuEnter);
        input.update_key_states();

        input.record_gamepad_action_pressed(Action::MenuEnter);
        reg.update(0.016, &input, &mut hs);
        assert_eq!(hs.get_hiscore_table()[HISCORE_TABLE_SIZE - 1].name, "AUU");

        let _ = std::fs::remove_file(&path);
    }
}
