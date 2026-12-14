use crate::assets::cutscenes;
use crate::assets::fonts::TextColor;
use crate::backend::Renderer;
use crate::core::cutscene::Cutscene;
use crate::core::gamepad::{ControllerProfile, ControllerStatusSnapshot, ResolvedProfile};
use crate::core::input::{Action, InputState};
use crate::game::constants::WORLD_WIDTH_PX;
use crate::hiscores::HiscoresState;

#[derive(Debug, Clone, Default)]
pub struct MenuState {
    clock_s: f32,
    is_play_triggered: bool,
    is_back_triggered: bool,
    prev_nav_held: bool,
    next_nav_held: bool,
    pending_profile_delta: i8,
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
        self.is_back_triggered = false;
        self.prev_nav_held = false;
        self.next_nav_held = false;
        self.pending_profile_delta = 0;
        self.cutscene_player.initialise(&cutscenes::MENU_BARREL_JUMP);
    }

    pub fn update(&mut self, dt_s: f32, input: &InputState) {
        self.clock_s += dt_s;

        let prev_down = input.is_action_triggered(Action::MenuPrev);
        let next_down = input.is_action_triggered(Action::MenuNext);
        if prev_down && !self.prev_nav_held {
            self.pending_profile_delta = -1;
            self.clock_s = 0.0;
        } else if next_down && !self.next_nav_held {
            self.pending_profile_delta = 1;
            self.clock_s = 0.0;
        }
        self.prev_nav_held = prev_down;
        self.next_nav_held = next_down;

        if input.is_action_triggered(Action::MenuEnter) {
            self.is_play_triggered = true;
        } else if input.is_action_triggered(Action::MenuBack) {
            self.is_back_triggered = true;
        }

        self.cutscene_player.update(dt_s);
        if self.cutscene_player.is_done() {
            self.cutscene_player.initialise(&cutscenes::MENU_BARREL_JUMP);
            self.cutscene_player.update(0.001);
        }
    }

    pub fn take_profile_delta(&mut self) -> i8 {
        let delta = self.pending_profile_delta;
        self.pending_profile_delta = 0;
        delta
    }

    pub fn draw(&self, renderer: &mut dyn Renderer, hiscores: &HiscoresState) {
        let default_status = ControllerStatusSnapshot {
            configured_profile: ControllerProfile::Auto,
            active_profile: ResolvedProfile::Generic,
            connected_count: 0,
            primary_name: String::new(),
        };
        self.draw_with_controller(renderer, hiscores, &default_status);
    }

    pub fn draw_with_controller(
        &self,
        renderer: &mut dyn Renderer,
        hiscores: &HiscoresState,
        status: &ControllerStatusSnapshot,
    ) {
        let connected = status.connected_count > 0;
        let prompt = status
            .active_profile
            .menu_play_prompt(status.configured_profile, connected);
        let prompt_x = ((WORLD_WIDTH_PX - (prompt.len() as i32 * 8)) / 2).max(0) as f32;
        renderer.draw_text(prompt_x, 48.0, prompt, TextColor::Cyan);

        let pad_state = if connected { "OK" } else { "--" };
        let profile_line = match status.configured_profile {
            ControllerProfile::Auto => format!(
                "PAD:AUTO({}) {} <L/R>",
                status.active_profile.short_label(),
                pad_state
            ),
            _ => format!(
                "PAD:{} {} <L/R>",
                status.active_profile.short_label(),
                pad_state
            ),
        };
        let profile_x = ((WORLD_WIDTH_PX - (profile_line.len() as i32 * 8)) / 2).max(0) as f32;
        renderer.draw_text(profile_x, 62.0, &profile_line, TextColor::Yellow);

        renderer.draw_text(66.0, 144.0, "LEADERBOARD", TextColor::Cyan);
        hiscores.draw_hiscore_table(renderer, 48, 160);
        self.cutscene_player.draw(renderer);
    }

    pub fn is_title_time(&self) -> bool {
        self.is_back_triggered || self.clock_s > Self::WAIT_PERIOD_S
    }

    pub fn is_playtime(&self) -> bool {
        self.is_play_triggered
    }
}
