use crate::assets::fonts::TextColor;
use crate::assets::sprites::{draw_sprite_i, SpriteId};
use crate::backend::Renderer;
use crate::core::math::Vec2i;

#[derive(Debug, Clone, Copy, Default)]
pub struct HudStats {
    pub high_score: i32,
    pub current_score: i32,
    pub level_number: i32,
    pub life_count: i32,
}

#[derive(Debug, Clone)]
pub struct HudState {
    flash_clock_s: f32,
    show_player_up: bool,
}

impl Default for HudState {
    fn default() -> Self {
        Self::new()
    }
}

impl HudState {
    const FLASH_PERIOD_S: f32 = 0.5;

    pub fn new() -> Self {
        Self {
            flash_clock_s: 0.0,
            show_player_up: true,
        }
    }

    pub fn update(&mut self, dt_s: f32) {
        self.flash_clock_s += dt_s;
        if self.flash_clock_s > Self::FLASH_PERIOD_S {
            self.flash_clock_s = 0.0;
            self.show_player_up = !self.show_player_up;
        }
    }

    pub fn draw(&self, renderer: &mut dyn Renderer, stats: HudStats) {
        if self.show_player_up {
            renderer.draw_text(16.0, 0.0, "1UP", TextColor::Red);
        }
        renderer.draw_text(73.0, 0.0, "HIGH SCORE", TextColor::Red);
        renderer.draw_text(170.0, 24.0, "L=", TextColor::Blue);

        let cur_score_str = format!("{:07}", stats.current_score.max(0));
        renderer.draw_text(9.0, 8.0, &cur_score_str, TextColor::White);

        let high_score_str = format!("{:07}", stats.high_score.max(0));
        renderer.draw_text(89.0, 8.0, &high_score_str, TextColor::White);

        let level_str = format!("{:02}", stats.level_number.max(0));
        renderer.draw_text(186.0, 24.0, &level_str, TextColor::Blue);

        for i in 0..stats.life_count {
            draw_sprite_i(
                renderer,
                SpriteId::MarioLife,
                Vec2i::new(9 + (8 * i), 24),
                false,
                false,
            );
        }
    }
}
