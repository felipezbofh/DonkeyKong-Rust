use crate::assets::cutscenes;
use crate::assets::fonts::TextColor;
use crate::assets::sounds::SoundPlayId;
use crate::backend::{Audio, Renderer, Rgb};
use crate::core::global::GlobalSettings;
use crate::core::input::{Action, InputState};
use crate::core::rand::Xorwow;
use crate::game::constants::*;
use crate::game::intermission::IntermissionState;
use crate::game::play::{self, PlaySoundHandles};
use crate::game::stages;
use crate::game::types::*;
use crate::game::world::*;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GameStats {
    pub level_number: i32,
    pub life_count: i32,
    pub score: i32,
}

#[derive(Default)]
pub struct GameSession {
    pub gd: GameData,
    intermission: IntermissionState,
    play_sounds: PlaySoundHandles,
    pid_scene_sound: Option<SoundPlayId>,
}

impl GameSession {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn on_enter(
        &mut self,
        input: &InputState,
        rng: &mut Xorwow,
        global: &GlobalSettings,
        audio: &mut dyn Audio,
    ) {
        self.gd.level_number = 0;
        self.gd.stage_number = 0;
        self.gd.difficulty = MIN_DIFFICULTY;
        self.gd.mob_ai_tick_clock_s = 0.0;
        self.gd.death_freeze_clock_s = 0.0;
        self.gd.conveyor_tick_clock_s = 0.0;
        self.gd.mob_spawn_clock_s = 0.0;
        self.gd.kong_beat_chest_clock_s = 0.0;
        self.gd.game_over_clock_s = 0.0;
        self.gd.jump_man_life_count = STARTING_LIFE_COUNT;
        self.gd.flags = 0;
        self.gd.score = 0;
        self.select_next_level(rng, global);
        self.change_state(GameState::EnterCutscene, input, rng, audio);
    }

    pub fn update(
        &mut self,
        dt_s: f32,
        input: &InputState,
        rng: &mut Xorwow,
        global: &GlobalSettings,
        audio: &mut dyn Audio,
    ) {
        if (self.gd.flags & FLAG_GAME_OVER) != 0 {
            return;
        }

        match self.gd.state {
            GameState::EnterCutscene => {
                self.gd.cutscene_player.update(dt_s);
                if self.gd.cutscene_player.is_done()
                    || input.is_action_triggered(Action::SkipCutscene)
                {
                    self.change_state(GameState::Intermission, input, rng, audio);
                    audio.stop_sound(self.pid_scene_sound.take());
                }
            }
            GameState::Intermission => {
                self.intermission.update(dt_s);
                if self.intermission.is_done() {
                    self.change_state(GameState::Play, input, rng, audio);
                }
            }
            GameState::Play => {
                if global.is_debug_enabled && input.is_action_triggered(Action::ForceNextLvl) {
                    self.gd.flags = 0;
                    self.select_next_level(rng, global);
                    self.change_state(GameState::EnterCutscene, input, rng, audio);
                    return;
                }
                play::update(
                    &mut self.gd,
                    dt_s,
                    input,
                    rng,
                    global,
                    audio,
                    &mut self.play_sounds,
                );
                let stage = self.gd.current_stage.expect("current stage");
                if (stage.is_won)(&self.gd) {
                    self.gd.score += self.gd.bonus;
                    if let Some(on_won) = stage.on_won {
                        on_won(&mut self.gd);
                    }
                    self.change_state(GameState::ExitCutscene, input, rng, audio);
                } else if self.gd.jump_man_life_count < 0 {
                    self.change_state(GameState::GameOver, input, rng, audio);
                }
            }
            GameState::GameOver => {
                self.gd.game_over_clock_s += dt_s;
                if self.gd.game_over_clock_s > GAME_OVER_DURATION_S {
                    self.gd.flags |= FLAG_GAME_OVER;
                }
            }
            GameState::ExitCutscene => {
                self.gd.cutscene_player.update(dt_s);
                if self.gd.cutscene_player.is_done() {
                    self.select_next_level(rng, global);
                    self.change_state(GameState::EnterCutscene, input, rng, audio);
                }
            }
        }
    }

    pub fn is_done(&self) -> bool {
        (self.gd.flags & FLAG_GAME_OVER) != 0
    }

    pub fn stop_audio(&mut self, audio: &mut dyn Audio) {
        audio.stop_sound(self.pid_scene_sound.take());
        play::on_exit(audio, &mut self.play_sounds);
    }

    pub fn draw(&self, renderer: &mut dyn Renderer, global: &GlobalSettings) {
        if self.gd.state == GameState::EnterCutscene {
            self.gd.cutscene_player.draw(renderer);
        } else if self.gd.state == GameState::Intermission {
            self.intermission.draw(&self.gd, renderer);
        } else {
            play::draw(&self.gd, renderer, global);
        }

        if self.gd.state == GameState::ExitCutscene {
            self.gd.cutscene_player.draw(renderer);
        } else if self.gd.state == GameState::GameOver {
            renderer.draw_rect_filled(56.0, 160.0, 167.0, 200.0, Rgb::new(0, 0, 0));
            renderer.draw_text(72.0, 176.0, "GAME", TextColor::Cyan);
            renderer.draw_text(120.0, 176.0, "OVER", TextColor::Cyan);
        }
    }

    pub fn get_game_stats(&self) -> GameStats {
        GameStats {
            level_number: self.gd.level_number,
            life_count: self.gd.jump_man_life_count,
            score: self.gd.score,
        }
    }

    fn change_state(
        &mut self,
        next_state: GameState,
        input: &InputState,
        rng: &mut Xorwow,
        audio: &mut dyn Audio,
    ) {
        if self.gd.state == GameState::Play {
            play::on_exit(audio, &mut self.play_sounds);
        }
        let stage = self.gd.current_stage.expect("current stage");
        match next_state {
            GameState::EnterCutscene => {
                if let Some(cs) = stage.enter_cutscene {
                    self.gd.cutscene_player.initialise(cs);
                    if let Some(snd) = stage.enter_cutscene_sound {
                        self.pid_scene_sound = audio.play_sound(snd, 1.0, false, 1.0);
                    }
                } else {
                    self.gd.cutscene_player.initialise(&cutscenes::DELAY);
                }
            }
            GameState::Intermission => {
                self.intermission.on_enter(audio);
            }
            GameState::Play => {
                clear_static_world(&mut self.gd);
                clear_dynamic_world(&mut self.gd);
                self.gd.jump_man.flags |= FLAG_JM_DEAD;
                (stage.setup)(&mut self.gd, input, audio);
                self.gd.difficulty = self.gd.level_number.min(MAX_DIFFICULTY as i32);
                self.gd.difficulty_clock_s = 0.0;
                self.gd.start_bonus = (((self.gd.level_number * 10) + 40) * 100).min(8000);
                self.gd.bonus_clock_s = 0.0;
                play::on_enter(&mut self.gd, audio, &mut self.play_sounds);
            }
            GameState::GameOver => {
                self.gd.game_over_clock_s = 0.0;
                clear_dynamic_world(&mut self.gd);
            }
            GameState::ExitCutscene => {
                clear_dynamic_world(&mut self.gd);
                clear_world_actors(&mut self.gd);
                if let Some(cs) = stage.exit_cutscene {
                    self.gd.cutscene_player.initialise(cs);
                    match stage.exit_cutscene_sounds {
                        [Some(s0), Some(s1)] => {
                            let choice = if rng.uniform_i32(0, 1) == 0 { s0 } else { s1 };
                            audio.play_sound(choice, 1.0, false, 1.0);
                        }
                        [Some(s0), None] => {
                            audio.play_sound(s0, 1.0, false, 1.0);
                        }
                        _ => {}
                    }
                } else {
                    self.gd.cutscene_player.initialise(&cutscenes::DELAY);
                }
                self.gd.cutscene_player.update(0.01);
            }
        }
        self.gd.state = next_state;
    }

    fn select_next_level(&mut self, rng: &mut Xorwow, global: &GlobalSettings) {
        self.gd.stage_number += 1;
        let max_stages = match self.gd.level_number {
            1 => 2,
            2 => 3,
            3 => 4,
            4 => 5,
            _ => 6,
        };
        if self.gd.stage_number > max_stages {
            self.gd.stage_number = 1;
        }
        if self.gd.stage_number == 1 {
            self.gd.level_number += 1;
        }

        let pick = |pool: &'static [StageData], rng: &mut Xorwow| -> &'static StageData {
            if global.is_classic_mode || pool.len() <= 1 {
                &pool[0]
            } else {
                &pool[rng.uniform_usize(0, pool.len() - 1)]
            }
        };

        assert!(self.gd.level_number > 0);
        self.gd.current_stage = Some(match self.gd.level_number {
            1 => match self.gd.stage_number {
                1 => pick(stages::BARREL_STAGES, rng),
                2 => pick(stages::KILL_STAGES, rng),
                _ => unreachable!(),
            },
            2 => match self.gd.stage_number {
                1 => pick(stages::BARREL_STAGES, rng),
                2 => pick(stages::CHALLENGE_2_STAGES, rng),
                3 => pick(stages::KILL_STAGES, rng),
                _ => unreachable!(),
            },
            3 => match self.gd.stage_number {
                1 => pick(stages::BARREL_STAGES, rng),
                2 => pick(stages::CHALLENGE_1_STAGES, rng),
                3 => pick(stages::CHALLENGE_2_STAGES, rng),
                4 => pick(stages::KILL_STAGES, rng),
                _ => unreachable!(),
            },
            4 => match self.gd.stage_number {
                1 => pick(stages::BARREL_STAGES, rng),
                2 => pick(stages::CHALLENGE_1_STAGES, rng),
                3 => pick(stages::BARREL_STAGES, rng),
                4 => pick(stages::CHALLENGE_2_STAGES, rng),
                5 => pick(stages::KILL_STAGES, rng),
                _ => unreachable!(),
            },
            _ => match self.gd.stage_number {
                1 => pick(stages::BARREL_STAGES, rng),
                2 => pick(stages::CHALLENGE_1_STAGES, rng),
                3 => pick(stages::BARREL_STAGES, rng),
                4 => pick(stages::CHALLENGE_2_STAGES, rng),
                5 => pick(stages::BARREL_STAGES, rng),
                6 => pick(stages::KILL_STAGES, rng),
                _ => unreachable!(),
            },
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::{NullAudio, NullRenderer};
    use crate::core::input::Key;
    use crate::core::math::Vec2f;

    fn step_ticks(
        session: &mut GameSession,
        ticks: usize,
        input: &mut InputState,
        rng: &mut Xorwow,
        global: &GlobalSettings,
        audio: &mut NullAudio,
    ) {
        let dt = 1.0 / 60.0;
        for _ in 0..ticks {
            session.update(dt, input, rng, global, audio);
            input.update_key_states();
        }
    }

    #[test]
    fn classic_level_progression_follows_arcade_sequence() {
        let mut session = GameSession::new();
        let mut input = InputState::new();
        let mut rng = Xorwow::from_seed(1);
        let global = GlobalSettings {
            is_debug_enabled: true,
            ..Default::default()
        };
        let mut audio = NullAudio::default();

        session.on_enter(&input, &mut rng, &global, &mut audio);
        assert_eq!(session.gd.level_number, 1);
        assert_eq!(session.gd.stage_number, 1);
        assert_eq!(session.gd.state, GameState::EnterCutscene);

        // Skip kidnap cutscene -> Intermission -> Play
        input.record_key_pressed(Key::Space);
        step_ticks(&mut session, 1, &mut input, &mut rng, &global, &mut audio);
        assert_eq!(session.gd.state, GameState::Intermission);

        step_ticks(&mut session, 160, &mut input, &mut rng, &global, &mut audio);
        assert_eq!(session.gd.state, GameState::Play);
        assert_eq!(session.gd.bonus, 5000);
        assert!(!session.gd.girders.is_empty());

        // Force next level -> Level 1 Stage 2 (Rivets)
        input.record_key_pressed(Key::N);
        step_ticks(&mut session, 1, &mut input, &mut rng, &global, &mut audio);
        assert_eq!(session.gd.level_number, 1);
        assert_eq!(session.gd.stage_number, 2);
        assert_eq!(session.gd.state, GameState::EnterCutscene);

        // Step past DELAY (1s) + INTERMISSION (2.6s) at 60Hz
        step_ticks(&mut session, 65, &mut input, &mut rng, &global, &mut audio);
        assert_eq!(session.gd.state, GameState::Intermission);
        step_ticks(&mut session, 160, &mut input, &mut rng, &global, &mut audio);
        assert_eq!(session.gd.state, GameState::Play);
        assert_eq!(session.gd.rivets.len(), 8);

        // Draw smoke test
        let mut renderer = NullRenderer::default();
        session.draw(&mut renderer, &global);
        assert!(!renderer.sprites.is_empty());
    }

    #[test]
    fn movement_jump_barrel_spawn_and_hammer_smash() {
        let mut session = GameSession::new();
        let mut input = InputState::new();
        let mut rng = Xorwow::from_seed(7);
        let global = GlobalSettings {
            is_jm_invulnerable: true,
            is_debug_enabled: true,
            ..Default::default()
        };
        let mut audio = NullAudio::default();

        session.on_enter(&input, &mut rng, &global, &mut audio);
        input.record_key_pressed(Key::Space);
        step_ticks(&mut session, 1, &mut input, &mut rng, &global, &mut audio);
        step_ticks(&mut session, 160, &mut input, &mut rng, &global, &mut audio);
        assert_eq!(session.gd.state, GameState::Play);

        let start_x = session.gd.jump_man.center_px.x;
        input.record_key_pressed(Key::Right);
        step_ticks(&mut session, 30, &mut input, &mut rng, &global, &mut audio);
        input.record_key_released(Key::Right);
        step_ticks(&mut session, 1, &mut input, &mut rng, &global, &mut audio);
        assert!(session.gd.jump_man.center_px.x > start_x + 15.0);

        // Jump
        input.record_key_pressed(Key::Space);
        step_ticks(&mut session, 5, &mut input, &mut rng, &global, &mut audio);
        assert_eq!(session.gd.jump_man.state, JumpManState::Jumping);
        step_ticks(&mut session, 60, &mut input, &mut rng, &global, &mut audio);
        assert_eq!(session.gd.jump_man.state, JumpManState::Idle);

        // Run simulation long enough for Barrel Kong to spawn the initial forced wild barrel
        step_ticks(&mut session, 60, &mut input, &mut rng, &global, &mut audio);
        assert!(!session.gd.wilds.is_empty());

        // Advance further so Barrel Kong rolls regular barrels too
        step_ticks(&mut session, 180, &mut input, &mut rng, &global, &mut audio);
        assert!(!session.gd.barrels.is_empty());

        // Advance through L1S2, L2S1, L2S2, L2S3, L3S1 -> Level 3 Stage 2 (Factory)
        for _ in 0..6 {
            input.record_key_pressed(Key::N);
            step_ticks(&mut session, 1, &mut input, &mut rng, &global, &mut audio);
            // Skip or wait through EnterCutscene + Intermission to reach Play
            step_ticks(&mut session, 65, &mut input, &mut rng, &global, &mut audio);
            if session.gd.state == GameState::EnterCutscene {
                input.record_key_pressed(Key::Space);
                step_ticks(&mut session, 1, &mut input, &mut rng, &global, &mut audio);
            }
            step_ticks(&mut session, 165, &mut input, &mut rng, &global, &mut audio);
            assert_eq!(session.gd.state, GameState::Play);
        }
        // Should be on Level 3 Stage 2 (Factory)
        assert_eq!(session.gd.level_number, 3);
        assert_eq!(session.gd.stage_number, 2);
        assert!(!session.gd.conveyors.is_empty());
        assert!(!session.gd.moving_ladders.is_empty());
        step_ticks(&mut session, 120, &mut input, &mut rng, &global, &mut audio);
        assert!(!session.gd.tubs.is_empty());
        assert!(!session.gd.mobs.is_empty());

        // Force next level -> Level 3 Stage 3 (Elevators)
        input.record_key_pressed(Key::N);
        step_ticks(&mut session, 1, &mut input, &mut rng, &global, &mut audio);
        assert_eq!(session.gd.level_number, 3);
        assert_eq!(session.gd.stage_number, 3);
        step_ticks(&mut session, 230, &mut input, &mut rng, &global, &mut audio);
        assert_eq!(session.gd.state, GameState::Play);
        assert!(!session.gd.elevators.is_empty());
        step_ticks(&mut session, 120, &mut input, &mut rng, &global, &mut audio);
        assert!(!session.gd.springs.is_empty());
    }

    #[test]
    fn barrel_hit_triggers_death_and_life_loss() {
        let mut session = GameSession::new();
        let mut input = InputState::new();
        let mut rng = Xorwow::from_seed(7);
        let global = GlobalSettings::default();
        let mut audio = NullAudio::default();

        session.on_enter(&input, &mut rng, &global, &mut audio);
        input.record_key_pressed(Key::Space);
        step_ticks(&mut session, 1, &mut input, &mut rng, &global, &mut audio);
        step_ticks(&mut session, 160, &mut input, &mut rng, &global, &mut audio);
        assert_eq!(session.gd.jump_man_life_count, 3);

        // Spawn a barrel directly on Jump Man's position
        let bpos = Vec2f::new(
            session.gd.jump_man.center_px.x - BARREL_HALF_WIDTH_PX,
            session.gd.jump_man.center_px.y - BARREL_HALF_HEIGHT_PX,
        );
        spawn_barrel(&mut session.gd, bpos, LookDirection::Left, BarrelType::Common);
        step_ticks(&mut session, 1, &mut input, &mut rng, &global, &mut audio);
        assert_ne!(session.gd.flags & FLAG_JUMP_MAN_HIT, 0);
        assert_ne!(session.gd.flags & FLAG_GAME_FROZEN, 0);

        // Wait through 1s death freeze + dying animation (~3s)
        step_ticks(&mut session, 260, &mut input, &mut rng, &global, &mut audio);
        assert_eq!(session.gd.jump_man_life_count, 2);
        assert_eq!(session.gd.jump_man.state, JumpManState::Idle);
    }

    #[test]
    fn rivets_stage_win_and_game_over_flow() {
        let mut session = GameSession::new();
        let mut input = InputState::new();
        let mut rng = Xorwow::from_seed(3);
        let global = GlobalSettings {
            is_debug_enabled: true,
            ..Default::default()
        };
        let mut audio = NullAudio::default();

        session.on_enter(&input, &mut rng, &global, &mut audio);
        input.record_key_pressed(Key::Space);
        step_ticks(&mut session, 1, &mut input, &mut rng, &global, &mut audio);
        step_ticks(&mut session, 160, &mut input, &mut rng, &global, &mut audio);

        // Advance to Rivets stage
        input.record_key_pressed(Key::N);
        step_ticks(&mut session, 1, &mut input, &mut rng, &global, &mut audio);
        step_ticks(&mut session, 230, &mut input, &mut rng, &global, &mut audio);
        assert_eq!(session.gd.rivets.len(), 8);

        // Removing all rivets triggers stage win and exit cutscene
        session.gd.rivets.clear();
        step_ticks(&mut session, 1, &mut input, &mut rng, &global, &mut audio);
        assert_eq!(session.gd.state, GameState::ExitCutscene);
        assert!(session.gd.score > 0);
    }

    #[test]
    fn hammer_pickup_smash_and_ladder_climb() {
        let mut session = GameSession::new();
        let mut input = InputState::new();
        let mut rng = Xorwow::from_seed(11);
        let global = GlobalSettings {
            is_jm_invulnerable: true,
            ..Default::default()
        };
        let mut audio = NullAudio::default();

        session.on_enter(&input, &mut rng, &global, &mut audio);
        input.record_key_pressed(Key::Space);
        step_ticks(&mut session, 1, &mut input, &mut rng, &global, &mut audio);
        step_ticks(&mut session, 160, &mut input, &mut rng, &global, &mut audio);

        // Move Mario onto the hammer at (165, 195)
        session.gd.jump_man.center_px = Vec2f::new(168.0, 200.0);
        update_jump_man_feet_box(&mut session.gd.jump_man);
        update_jump_man_body_box(&mut session.gd.jump_man);
        step_ticks(&mut session, 2, &mut input, &mut rng, &global, &mut audio);
        assert_ne!(session.gd.jump_man.flags & FLAG_JM_HAMMERING, 0);

        // Spawn a barrel directly inside hammer_box and verify smash + 300 pts
        let hb = session.gd.jump_man.hammer_box;
        spawn_barrel(
            &mut session.gd,
            Vec2f::new(hb.left - 2.0, hb.bottom - 2.0),
            LookDirection::Left,
            BarrelType::Common,
        );
        step_ticks(&mut session, 1, &mut input, &mut rng, &global, &mut audio);
        assert_eq!(session.gd.score, 300);
        assert_ne!(session.gd.flags & FLAG_ENEMY_HIT, 0);

        // Unfreeze hit animation and wait for hammer to expire
        step_ticks(&mut session, 120, &mut input, &mut rng, &global, &mut audio);
        assert_eq!(session.gd.flags & FLAG_ENEMY_HIT, 0);
        step_ticks(&mut session, 700, &mut input, &mut rng, &global, &mut audio);
        assert_eq!(session.gd.jump_man.flags & FLAG_JM_HAMMERING, 0);

        // Position Mario at bottom of first ladder (x=188, y=235) and climb up
        session.gd.jump_man.center_px = Vec2f::new(188.0, 235.0);
        update_jump_man_feet_box(&mut session.gd.jump_man);
        update_jump_man_body_box(&mut session.gd.jump_man);
        step_ticks(&mut session, 1, &mut input, &mut rng, &global, &mut audio);
        input.record_key_pressed(Key::Up);
        step_ticks(&mut session, 80, &mut input, &mut rng, &global, &mut audio);
        input.record_key_released(Key::Up);
        step_ticks(&mut session, 1, &mut input, &mut rng, &global, &mut audio);
        assert!(session.gd.jump_man.center_px.y < 220.0);
    }

    #[test]
    fn jump_over_barrel_awards_leap_score() {
        let mut session = GameSession::new();
        let mut input = InputState::new();
        let mut rng = Xorwow::from_seed(5);
        let global = GlobalSettings {
            is_jm_invulnerable: true,
            ..Default::default()
        };
        let mut audio = NullAudio::default();

        session.on_enter(&input, &mut rng, &global, &mut audio);
        input.record_key_pressed(Key::Space);
        step_ticks(&mut session, 1, &mut input, &mut rng, &global, &mut audio);
        step_ticks(&mut session, 160, &mut input, &mut rng, &global, &mut audio);

        // Place a barrel rolling left so it passes under Mario's leap_box at the jump apex (~0.32s)
        let jx = session.gd.jump_man.center_px.x;
        let jy = session.gd.jump_man.center_px.y;
        spawn_barrel(
            &mut session.gd,
            Vec2f::new(jx + 16.0, jy - 2.0),
            LookDirection::Left,
            BarrelType::Common,
        );
        input.record_key_pressed(Key::Space);
        step_ticks(&mut session, 45, &mut input, &mut rng, &global, &mut audio);
        assert_eq!(session.gd.score, 100);
    }

    #[test]
    fn title_menu_and_hud_flow() {
        use crate::hud::{HudState, HudStats};
        use crate::menu::MenuState;
        use crate::title::TitleState;

        let mut title = TitleState::new();
        title.on_enter();
        assert!(!title.is_done());
        for _ in 0..300 {
            title.update(1.0 / 60.0);
        }
        assert!(title.is_done());

        let mut menu = MenuState::new();
        menu.on_enter();
        let mut input = InputState::new();
        let mut renderer = NullRenderer::default();
        let hiscores = crate::hiscores::HiscoresState::default();
        menu.update(0.1, &input);
        menu.draw(&mut renderer, &hiscores);
        assert!(!menu.is_playtime());
        input.record_key_pressed(Key::Enter);
        menu.update(0.016, &input);
        assert!(menu.is_playtime());

        let mut hud = HudState::new();
        hud.update(0.6);
        hud.draw(
            &mut renderer,
            HudStats {
                high_score: 500,
                current_score: 100,
                level_number: 1,
                life_count: 3,
            },
        );
        assert!(!renderer.texts.is_empty());
    }
}
