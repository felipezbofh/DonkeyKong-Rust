use crate::assets::fonts::TextColor;
use crate::assets::sprites::{draw_sprite, SpriteId};
use crate::backend::Renderer;
use crate::core::input::{Action, InputState};
use crate::core::math::Vec2f;

#[derive(Debug, Clone, Default)]
pub struct TitleState {
    flash_state: bool,
    flash_counter: i32,
    clock_s: f32,
    skip_requested: bool,
}

impl TitleState {
    const FLASH_COUNT: i32 = 21;
    const FLASH_DURATION_S: f32 = 0.05;
    const TITLE_DURATION_S: f32 = 3.0;

    pub fn new() -> Self {
        Self::default()
    }

    pub fn on_enter(&mut self) {
        self.clock_s = 0.0;
        self.flash_state = false;
        self.flash_counter = 0;
        self.skip_requested = false;
    }

    pub fn handle_input(&mut self, input: &InputState) {
        if input.is_action_triggered(Action::MenuEnter)
            || input.is_action_triggered(Action::SkipCutscene)
        {
            self.skip_requested = true;
        }
    }

    pub fn update(&mut self, dt_s: f32) {
        self.clock_s += dt_s;
        if self.clock_s > Self::FLASH_DURATION_S && self.flash_counter < Self::FLASH_COUNT {
            self.flash_state = !self.flash_state;
            self.flash_counter += 1;
            self.clock_s = 0.0;
        }
    }

    pub fn draw(&self, renderer: &mut dyn Renderer) {
        let (donkey_sid, kong_sid, copy_sid, txt_color) = if self.flash_state {
            (
                SpriteId::BlueTitleDonkey,
                SpriteId::BlueTitleKong,
                SpriteId::GoldCopy,
                TextColor::Yellow,
            )
        } else {
            (
                SpriteId::RedTitleDonkey,
                SpriteId::RedTitleKong,
                SpriteId::CyanCopy,
                TextColor::Cyan,
            )
        };
        draw_sprite(renderer, donkey_sid, Vec2f::new(8.0, 64.0), false, false);
        draw_sprite(renderer, kong_sid, Vec2f::new(32.0, 120.0), false, false);
        draw_sprite(renderer, copy_sid, Vec2f::new(90.0, 216.0), false, false);
        draw_sprite(
            renderer,
            SpriteId::KongBeatChest,
            Vec2f::new(90.0, 175.0),
            true,
            false,
        );
        renderer.draw_text(100.0, 216.0, "1981", txt_color);
        renderer.draw_text(16.0, 226.0, "NINTENDO OF AMERICA INC.", txt_color);
        renderer.draw_text(4.0, 238.0, "REMAKE BY IANMURFINXYZ 2021", txt_color);
    }

    pub fn is_done(&self) -> bool {
        self.skip_requested || self.clock_s > Self::TITLE_DURATION_S
    }
}
