use crate::assets::fonts::TextColor;
use crate::assets::sounds::SoundId;
use crate::assets::sprites::{draw_sprite, SpriteId};
use crate::backend::{Audio, Renderer};
use crate::core::math::Vec2f;
use crate::game::constants::{INTERMISSION_DURATION_S, ORANGUTAN_HEIGHT_PX};
use crate::game::types::GameData;

const METER_TEXT: [&str; 6] = [" 25 m", " 50 m", " 75 m", "100 m", "125 m", "150 m"];

#[derive(Debug, Clone, Default)]
pub struct IntermissionState {
    clock_s: f32,
}

impl IntermissionState {
    pub fn on_enter(&mut self, audio: &mut dyn Audio) {
        self.clock_s = 0.0;
        audio.play_sound(SoundId::HowHigh, 1.0, false, 1.0);
    }

    pub fn update(&mut self, dt_s: f32) {
        self.clock_s += dt_s;
    }

    pub fn is_done(&self) -> bool {
        self.clock_s > INTERMISSION_DURATION_S
    }

    pub fn draw(&self, gd: &GameData, renderer: &mut dyn Renderer) {
        assert!((1..=6).contains(&gd.stage_number));
        for stage in 0..gd.stage_number {
            let orangutan_pos =
                Vec2f::new(89.0, (200 - (stage * ORANGUTAN_HEIGHT_PX)) as f32);
            draw_sprite(renderer, SpriteId::Orangutan, orangutan_pos, false, false);

            let meter_y = (225 - (stage * ORANGUTAN_HEIGHT_PX)) as f32;
            renderer.draw_text(32.0, meter_y, METER_TEXT[stage as usize], TextColor::White);
            renderer.draw_text(25.0, 240.0, "HOW HIGH CAN YOU GET ?", TextColor::White);
        }
    }
}
