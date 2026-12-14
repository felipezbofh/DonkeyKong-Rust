use std::time::Instant;

use macroquad::prelude::*;

use donkey_kong_1981::assets::fonts::{load_font_bytes_or_none, BitmapFont, TextColor};
use donkey_kong_1981::assets::sounds::{load_sound_bytes, QuadSndAudio, SoundId};
use donkey_kong_1981::assets::sprites::{load_sprite_sheets, LoadedSpriteSheet, SpriteSheetId};
use donkey_kong_1981::backend::{Audio, Renderer, Rgb};
use donkey_kong_1981::core::config::load_config;
use donkey_kong_1981::core::gamepad::GamepadManager;
use donkey_kong_1981::core::global::GlobalSettings;
use donkey_kong_1981::core::input::{InputState, Key};
use donkey_kong_1981::core::log::{log, LogLevel};
use donkey_kong_1981::core::math::{IRect, Rect as DkRect, Vec2f};
use donkey_kong_1981::core::paths::resolve_config_path;
use donkey_kong_1981::core::rand::Xorwow;
use donkey_kong_1981::game::constants::{WORLD_HEIGHT_PX, WORLD_WIDTH_PX};
use donkey_kong_1981::game::GameSession;
use donkey_kong_1981::hiscores::{HiscoresState, NameRegState};
use donkey_kong_1981::hud::{HudState, HudStats};
use donkey_kong_1981::menu::MenuState;
use donkey_kong_1981::title::TitleState;

const CONFIG_FILEPATH: &str = "assets/dk_config.ini";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AppState {
    Title,
    Menu,
    Game,
    HiScore,
}

struct MacroquadRenderer<'a> {
    sheets: &'a [Texture2D; SpriteSheetId::COUNT],
    font: &'a BitmapFont,
}

impl<'a> Renderer for MacroquadRenderer<'a> {
    fn draw_sprite_region(
        &mut self,
        sheet: SpriteSheetId,
        clip: DkRect,
        dest: Vec2f,
        flip_x: bool,
        flip_y: bool,
    ) {
        draw_texture_ex(
            &self.sheets[sheet as usize],
            dest.x,
            dest.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(clip.w, clip.h)),
                source: Some(Rect::new(clip.x, clip.y, clip.w, clip.h)),
                flip_x,
                flip_y,
                ..Default::default()
            },
        );
    }

    fn draw_text(&mut self, left_px: f32, top_px: f32, text: &str, color: TextColor) {
        self.font.draw(left_px, top_px, text, color);
    }

    fn draw_line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, thickness: f32, color: Rgb) {
        draw_line(
            x1,
            y1,
            x2,
            y2,
            thickness,
            Color::from_rgba(color.r, color.g, color.b, 255),
        );
    }

    fn draw_rect_outline(
        &mut self,
        left: f32,
        top: f32,
        right: f32,
        bottom: f32,
        thickness: f32,
        color: Rgb,
    ) {
        let min_x = left.min(right);
        let min_y = top.min(bottom);
        let w = (right - left).abs();
        let h = (bottom - top).abs();
        draw_rectangle_lines(
            min_x,
            min_y,
            w,
            h,
            thickness,
            Color::from_rgba(color.r, color.g, color.b, 255),
        );
    }

    fn draw_rect_filled(&mut self, left: f32, top: f32, right: f32, bottom: f32, color: Rgb) {
        let min_x = left.min(right);
        let min_y = top.min(bottom);
        let w = (right - left).abs();
        let h = (bottom - top).abs();
        draw_rectangle(
            min_x,
            min_y,
            w,
            h,
            Color::from_rgba(color.r, color.g, color.b, 255),
        );
    }
}

fn calculate_world_bitmap_blit_rect(
    global: &mut GlobalSettings,
    new_width_px: i32,
    new_height_px: i32,
) -> IRect {
    global.window_width_px = new_width_px;
    global.window_height_px = new_height_px;

    assert!(global.window_width_px >= WORLD_WIDTH_PX);
    assert!(global.window_height_px >= WORLD_HEIGHT_PX);

    let mut scale_x = 1;
    while (WORLD_WIDTH_PX * (scale_x + 1)) <= global.window_width_px {
        scale_x += 1;
    }
    let mut scale_y = 1;
    while (WORLD_HEIGHT_PX * (scale_y + 1)) <= global.window_height_px {
        scale_y += 1;
    }
    let world_bitmap_draw_scale = scale_x.min(scale_y);

    let drawn_world_width_px = WORLD_WIDTH_PX * world_bitmap_draw_scale;
    let drawn_world_height_px = WORLD_HEIGHT_PX * world_bitmap_draw_scale;

    IRect {
        x: (global.window_width_px - drawn_world_width_px) / 2,
        y: (global.window_height_px - drawn_world_height_px) / 2,
        w: drawn_world_width_px,
        h: drawn_world_height_px,
    }
}

fn draw_filled_rounded_rect(x1: f32, y1: f32, x2: f32, y2: f32, r: f32, color: Color) {
    let w = x2 - x1;
    let h = y2 - y1;
    let r = r.min(w * 0.5).min(h * 0.5);
    draw_rectangle(x1 + r, y1, w - 2.0 * r, h, color);
    draw_rectangle(x1, y1 + r, w, h - 2.0 * r, color);
    draw_circle(x1 + r, y1 + r, r, color);
    draw_circle(x2 - r, y1 + r, r, color);
    draw_circle(x1 + r, y2 - r, r, color);
    draw_circle(x2 - r, y2 - r, r, color);
}

const KEY_MAPPINGS: [(KeyCode, Key); 16] = [
    (KeyCode::N, Key::N),
    (KeyCode::A, Key::A),
    (KeyCode::D, Key::D),
    (KeyCode::W, Key::W),
    (KeyCode::S, Key::S),
    (KeyCode::Left, Key::Left),
    (KeyCode::Right, Key::Right),
    (KeyCode::Up, Key::Up),
    (KeyCode::Down, Key::Down),
    (KeyCode::Enter, Key::Enter),
    (KeyCode::Space, Key::Space),
    (KeyCode::Backspace, Key::Backspace),
    (KeyCode::Escape, Key::Escape),
    (KeyCode::Tab, Key::Tab),
    (KeyCode::O, Key::O),
    (KeyCode::P, Key::P),
];

fn toggle_debug_draw(global: &mut GlobalSettings) {
    global.is_debug_draw = !global.is_debug_draw;
    let state_str = if global.is_debug_draw { "on" } else { "off" };
    log(LogLevel::Info, &format!("debug mode {state_str}"));
}

fn toggle_pause_state(is_paused: &mut bool) {
    *is_paused = !*is_paused;
    let pause_str = if *is_paused {
        "paused game"
    } else {
        "unpaused game"
    };
    log(LogLevel::Info, pause_str);
}

fn toggle_stats_overlay(is_stat_draw: &mut bool) {
    *is_stat_draw = !*is_stat_draw;
    let stats_str = if *is_stat_draw { "enabling" } else { "disabling" };
    log(LogLevel::Info, &format!("{stats_str} runtime stats output"));
}

fn main() {
    let mut cfg = load_config(resolve_config_path(CONFIG_FILEPATH));
    let mut hiscores = HiscoresState::default();
    hiscores.load_hiscores();
    let mut top_hiscore = hiscores.get_top_hiscore();
    hiscores.log_hiscores();

    log(LogLevel::Info, "initialising game.");
    let sheet_sources = load_sprite_sheets();
    let font_bytes = load_font_bytes_or_none();
    let sound_bytes = load_sound_bytes();

    let conf = macroquad::conf::Conf {
        miniquad_conf: Conf {
            window_title: "Donkey Kong (1981)".to_owned(),
            window_width: cfg.global.window_width_px,
            window_height: cfg.global.window_height_px,
            fullscreen: cfg.is_fullscreen,
            window_resizable: true,
            high_dpi: true,
            ..Default::default()
        },
        default_filter_mode: FilterMode::Nearest,
        ..Default::default()
    };

    macroquad::Window::from_config(conf, async move {
        log(LogLevel::Info, "initialising core.");

        let world_target = render_target(WORLD_WIDTH_PX as u32, WORLD_HEIGHT_PX as u32);
        world_target.texture.set_filter(FilterMode::Nearest);
        let mut world_camera = Camera2D::from_display_rect(Rect::new(
            0.0,
            0.0,
            WORLD_WIDTH_PX as f32,
            WORLD_HEIGHT_PX as f32,
        ));
        world_camera.render_target = Some(world_target.clone());

        let init_w = screen_width().round() as i32;
        let init_h = screen_height().round() as i32;
        let (w, h) = if init_w >= WORLD_WIDTH_PX && init_h >= WORLD_HEIGHT_PX {
            (init_w, init_h)
        } else {
            (WORLD_WIDTH_PX, WORLD_HEIGHT_PX)
        };
        let mut world_bitmap_blit_rect =
            calculate_world_bitmap_blit_rect(&mut cfg.global, w, h);

        let mut rng = Xorwow::from_system_time();

        let sheets: [Texture2D; SpriteSheetId::COUNT] = sheet_sources.map(|src| {
            let tex = match src {
                LoadedSpriteSheet::Png(bytes) => {
                    Texture2D::from_file_with_format(&bytes, Some(ImageFormat::Png))
                }
                LoadedSpriteSheet::Rgba {
                    width,
                    height,
                    bytes,
                } => Texture2D::from_rgba8(width, height, &bytes),
            };
            tex.set_filter(FilterMode::Nearest);
            tex
        });
        let game_font = BitmapFont::from_bytes_or_fallback(font_bytes.as_deref());
        let mut audio = QuadSndAudio::from_raw_wavs(sound_bytes);

        let mut input = InputState::new();
        input.set_control_scheme(cfg.control_scheme);
        let mut gamepad = GamepadManager::new(cfg.controller_profile);

        let mut title = TitleState::new();
        let mut menu = MenuState::new();
        let mut name_reg = NameRegState::new();
        let mut hud = HudState::new();
        let mut game = GameSession::new();
        let mut app_state = AppState::Title;
        title.on_enter();

        audio.play_sound(SoundId::Boot, 1.0, false, 1.0);

        let target_fps_hz = cfg.target_fps_hz;
        let tick_delta_s = 1.0 / target_fps_hz;
        let mut real_time_s = 0.0f64;
        let mut game_time_s = 0.0f64;
        let mut is_paused = false;
        let mut is_stat_draw = false;
        let mut fps_tick_counter = 0i32;
        let mut tick_accumulator_s = 0.0f32;
        let mut fps_timer_s = 0.0f64;
        let mut fps = 0.0f64;
        let mut last_frame = Instant::now();
        let mut is_running = true;

        while is_running {
            let now = Instant::now();
            let frame_dt_s = (now - last_frame).as_secs_f32().min(0.25);
            last_frame = now;
            tick_accumulator_s += frame_dt_s;

            let cur_w = screen_width().round() as i32;
            let cur_h = screen_height().round() as i32;
            if (cur_w != cfg.global.window_width_px || cur_h != cfg.global.window_height_px)
                && cur_w >= WORLD_WIDTH_PX
                && cur_h >= WORLD_HEIGHT_PX
            {
                world_bitmap_blit_rect =
                    calculate_world_bitmap_blit_rect(&mut cfg.global, cur_w, cur_h);
            }

            for (mq_key, dk_key) in KEY_MAPPINGS {
                if is_key_pressed(mq_key) {
                    match mq_key {
                        KeyCode::Escape => is_running = false,
                        KeyCode::Tab => toggle_debug_draw(&mut cfg.global),
                        KeyCode::O => toggle_pause_state(&mut is_paused),
                        KeyCode::P => toggle_stats_overlay(&mut is_stat_draw),
                        _ => {}
                    }
                    input.record_key_pressed(dk_key);
                }
                if is_key_released(mq_key) {
                    input.record_key_released(dk_key);
                }
            }

            let in_game = app_state == AppState::Game;
            let pad_events = gamepad.poll(&mut input, in_game, is_paused);
            if pad_events.quit_app {
                is_running = false;
            }
            if pad_events.toggle_debug {
                toggle_debug_draw(&mut cfg.global);
            }
            if pad_events.toggle_stats {
                toggle_stats_overlay(&mut is_stat_draw);
            }
            if (in_game && pad_events.pause_toggle) || (is_paused && pad_events.resume_with_confirm)
            {
                toggle_pause_state(&mut is_paused);
                if !is_paused {
                    input.clear_gamepad_presses();
                }
            }
            if is_paused && pad_events.back_to_menu {
                is_paused = false;
                game.stop_audio(&mut audio);
                input.clear_gamepad_presses();
                menu.on_enter();
                app_state = AppState::Menu;
            }

            if !is_running {
                break;
            }

            const MAX_TICKS_PER_FRAME: i32 = 5;
            let mut ticks_done_this_frame = 0;
            while tick_accumulator_s >= tick_delta_s && ticks_done_this_frame < MAX_TICKS_PER_FRAME
            {
                real_time_s += tick_delta_s as f64;
                fps_timer_s += tick_delta_s as f64;
                tick_accumulator_s -= tick_delta_s;

                if !is_paused {
                    match app_state {
                        AppState::Title => {
                            title.handle_input(&input);
                            title.update(tick_delta_s);
                            if title.is_done() {
                                input.clear_gamepad_presses();
                                menu.on_enter();
                                app_state = AppState::Menu;
                            }
                        }
                        AppState::Menu => {
                            menu.update(tick_delta_s, &input);
                            let delta = menu.take_profile_delta();
                            if delta != 0 {
                                cfg.controller_profile = if delta < 0 {
                                    cfg.controller_profile.prev()
                                } else {
                                    cfg.controller_profile.next()
                                };
                                gamepad.set_configured_profile(cfg.controller_profile);
                                log(
                                    LogLevel::Info,
                                    &format!(
                                        "controller profile set to '{}'",
                                        cfg.controller_profile.as_config_str()
                                    ),
                                );
                            }
                            if menu.is_playtime() {
                                input.clear_gamepad_presses();
                                game.on_enter(&input, &mut rng, &cfg.global, &mut audio);
                                app_state = AppState::Game;
                            } else if menu.is_title_time() {
                                input.clear_gamepad_presses();
                                title.on_enter();
                                app_state = AppState::Title;
                            }
                        }
                        AppState::Game => {
                            game.update(tick_delta_s, &input, &mut rng, &cfg.global, &mut audio);
                            if game.is_done() {
                                let final_score = game.get_game_stats().score;
                                if hiscores.is_hiscore(final_score) {
                                    name_reg.on_enter(final_score);
                                    app_state = AppState::HiScore;
                                } else {
                                    title.on_enter();
                                    app_state = AppState::Title;
                                }
                            }
                        }
                        AppState::HiScore => {
                            name_reg.update(tick_delta_s, &input, &mut hiscores);
                            if name_reg.is_done() {
                                top_hiscore = hiscores.get_top_hiscore();
                                title.on_enter();
                                app_state = AppState::Title;
                            }
                        }
                    }
                    game_time_s += tick_delta_s as f64;
                }

                hud.update(tick_delta_s);
                input.update_key_states();
                ticks_done_this_frame += 1;
                fps_tick_counter += 1;
            }

            if fps_timer_s > 1.0 {
                fps = fps_tick_counter as f64 / fps_timer_s;
                fps_timer_s = 0.0;
                fps_tick_counter = 0;
            }

            let pad_status = gamepad.status();

            // Render 224x256 virtual world.
            set_camera(&world_camera);
            clear_background(BLACK);
            {
                let mut renderer = MacroquadRenderer {
                    sheets: &sheets,
                    font: &game_font,
                };
                match app_state {
                    AppState::Title => title.draw(&mut renderer),
                    AppState::Menu => menu.draw_with_controller(&mut renderer, &hiscores, &pad_status),
                    AppState::Game => game.draw(&mut renderer, &cfg.global),
                    AppState::HiScore => name_reg.draw(&mut renderer, &hiscores),
                }
                let stats = if app_state == AppState::Game {
                    game.get_game_stats()
                } else {
                    Default::default()
                };
                hud.draw(
                    &mut renderer,
                    HudStats {
                        high_score: top_hiscore,
                        current_score: stats.score,
                        level_number: stats.level_number,
                        life_count: stats.life_count,
                    },
                );
            }

            // Present scaled world onto window backbuffer.
            set_default_camera();
            clear_background(BLACK);
            draw_texture_ex(
                &world_target.texture,
                world_bitmap_blit_rect.x as f32,
                world_bitmap_blit_rect.y as f32,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(
                        world_bitmap_blit_rect.w as f32,
                        world_bitmap_blit_rect.h as f32,
                    )),
                    flip_y: true,
                    ..Default::default()
                },
            );

            if is_stat_draw {
                let box_w_px = 200.0;
                let box_h_px = 70.0;
                let win_h = screen_height();
                draw_rectangle(0.0, win_h - box_h_px, box_w_px, box_h_px, Color::from_rgba(0, 0, 255, 255));
                let stats_text = format!(
                    "real_time(secs)={:.3}\ngame_time(secs)={:.3}\nfps={:.3}\nticks_per_frame={}",
                    real_time_s, game_time_s, fps, ticks_done_this_frame
                );
                let box_padding_px = 10.0;
                draw_multiline_text(
                    &stats_text,
                    box_padding_px,
                    win_h - box_h_px + box_padding_px + 10.0,
                    14.0,
                    Some(1.0),
                    WHITE,
                );
            }

            if is_paused {
                let fg_color = Color::from_rgba(255, 0, 0, 255);
                let radius_px = 30.0;
                let diameter_px = radius_px * 2.0;
                let center_x_px = 20.0 + radius_px;
                let center_y_px = center_x_px;
                let border_thickness_px = 4.0;
                draw_circle_lines(center_x_px, center_y_px, radius_px, border_thickness_px, fg_color);

                let stripe_half_gap_px = (diameter_px * 0.06) as i32 as f32;
                let stripe_w_px = (diameter_px * 0.16) as i32 as f32;
                let stripe_h_px = (diameter_px * 0.4) as i32 as f32;
                let stripe_half_h_px = (stripe_h_px / 2.0) as i32 as f32;
                let stripe_border_radius_px = 2.0;

                draw_filled_rounded_rect(
                    center_x_px - stripe_half_gap_px - stripe_w_px,
                    center_y_px - stripe_half_h_px,
                    center_x_px - stripe_half_gap_px,
                    center_y_px + stripe_half_h_px,
                    stripe_border_radius_px,
                    fg_color,
                );
                draw_filled_rounded_rect(
                    center_x_px + stripe_half_gap_px,
                    center_y_px - stripe_half_h_px,
                    center_x_px + stripe_half_gap_px + stripe_w_px,
                    center_y_px + stripe_half_h_px,
                    stripe_border_radius_px,
                    fg_color,
                );
                if pad_status.connected_count > 0 {
                    let hint = pad_status.active_profile.pause_hint_line();
                    draw_rectangle(16.0, 88.0, (hint.len() as f32 * 8.5) + 12.0, 22.0, Color::from_rgba(0, 0, 0, 210));
                    draw_text(hint, 22.0, 104.0, 14.0, WHITE);
                }
            }

            next_frame().await;
        }

        log(LogLevel::Info, "shutting down game.");
        audio.unload();
        log(LogLevel::Info, "shutting down core.");
    });
}
