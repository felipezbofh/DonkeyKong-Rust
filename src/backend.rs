use crate::assets::fonts::TextColor;
use crate::assets::sounds::{SoundId, SoundPlayId};
use crate::assets::sprites::SpriteSheetId;
use crate::core::math::{Rect, Vec2f};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

pub trait Renderer {
    fn draw_sprite_region(
        &mut self,
        sheet: SpriteSheetId,
        clip: Rect,
        dest: Vec2f,
        flip_x: bool,
        flip_y: bool,
    );
    fn draw_text(&mut self, left_px: f32, top_px: f32, text: &str, color: TextColor);
    fn draw_line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, thickness: f32, color: Rgb);
    fn draw_rect_outline(
        &mut self,
        left: f32,
        top: f32,
        right: f32,
        bottom: f32,
        thickness: f32,
        color: Rgb,
    );
    fn draw_rect_filled(&mut self, left: f32, top: f32, right: f32, bottom: f32, color: Rgb);
}

pub trait Audio {
    fn play_sound(
        &mut self,
        snd: SoundId,
        speed: f32,
        looped: bool,
        gain: f32,
    ) -> Option<SoundPlayId>;
    fn stop_sound(&mut self, id: Option<SoundPlayId>);
}

/// No-op audio backend for headless tests.
#[derive(Debug, Default)]
pub struct NullAudio {
    next_id: u64,
    pub played: Vec<(SoundId, f32, bool, f32)>,
    pub stopped: Vec<SoundPlayId>,
}

impl Audio for NullAudio {
    fn play_sound(
        &mut self,
        snd: SoundId,
        speed: f32,
        looped: bool,
        gain: f32,
    ) -> Option<SoundPlayId> {
        self.played.push((snd, speed, looped, gain));
        self.next_id += 1;
        Some(SoundPlayId(self.next_id))
    }

    fn stop_sound(&mut self, id: Option<SoundPlayId>) {
        if let Some(pid) = id {
            self.stopped.push(pid);
        }
    }
}

/// No-op / recording renderer for headless tests.
#[derive(Debug, Default)]
pub struct NullRenderer {
    pub texts: Vec<(f32, f32, String, TextColor)>,
    pub sprites: Vec<(SpriteSheetId, Rect, Vec2f, bool, bool)>,
}

impl Renderer for NullRenderer {
    fn draw_sprite_region(
        &mut self,
        sheet: SpriteSheetId,
        clip: Rect,
        dest: Vec2f,
        flip_x: bool,
        flip_y: bool,
    ) {
        self.sprites.push((sheet, clip, dest, flip_x, flip_y));
    }

    fn draw_text(&mut self, left_px: f32, top_px: f32, text: &str, color: TextColor) {
        self.texts.push((left_px, top_px, text.to_string(), color));
    }

    fn draw_line(&mut self, _x1: f32, _y1: f32, _x2: f32, _y2: f32, _thickness: f32, _color: Rgb) {}

    fn draw_rect_outline(
        &mut self,
        _left: f32,
        _top: f32,
        _right: f32,
        _bottom: f32,
        _thickness: f32,
        _color: Rgb,
    ) {
    }

    fn draw_rect_filled(&mut self, _left: f32, _top: f32, _right: f32, _bottom: f32, _color: Rgb) {}
}
