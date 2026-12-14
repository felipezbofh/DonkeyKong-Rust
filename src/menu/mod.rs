use crate::assets::cutscenes;
use crate::assets::fonts::TextColor;
use crate::backend::Renderer;
use crate::core::cutscene::Cutscene;
use crate::core::input::{Action, InputState};
use crate::hiscores::HiscoresState;

#[derive(Debug, Clone, Default)]
pub struct MenuState {
    clock_s: f32,
    is_play_triggered: bool,
    cutscene_player: Cutscene,
}

impl MenuState {
    const WAIT_PERIOD_S: f32 = 10.0;

    pub fn new() -> Self {
        Self::default()
    }

    pub fn on_enter(&mut self) {
        self.clock_s = 0.0;
        self.is_play_triggered = false;
        self.cutscene_player.initialise(&cutscenes::MENU_BARREL_JUMP);
    }

    pub fn update(&mut self, dt_s: f32, input: &InputState) {
        self.clock_s += dt_s;

        if input.is_action_triggered(Action::MenuEnter) {
            self.is_play_triggered = true;
        }

        self.cutscene_player.update(dt_s);
        if self.cutscene_player.is_done() {
            self.cutscene_player.initialise(&cutscenes::MENU_BARREL_JUMP);
            self.cutscene_player.update(0.001);
        }
    }

    pub fn draw(&self, renderer: &mut dyn Renderer, hiscores: &HiscoresState) {
        renderer.draw_text(32.0, 56.0, "PRESS ENTER TO PLAY", TextColor::Cyan);
        renderer.draw_text(66.0, 144.0, "LEADERBOARD", TextColor::Cyan);
        hiscores.draw_hiscore_table(renderer, 48, 160);
        self.cutscene_player.draw(renderer);
    }

    pub fn is_title_time(&self) -> bool {
        self.clock_s > Self::WAIT_PERIOD_S
    }

    pub fn is_playtime(&self) -> bool {
        self.is_play_triggered
    }
}
