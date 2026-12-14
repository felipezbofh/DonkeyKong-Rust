use std::collections::HashMap;
use std::fs;

use macroquad::prelude::{
    draw_texture_ex, Color, DrawTextureParams, FilterMode, Image, Rect, Texture2D, Vec2,
};

use crate::assets::fallback::fallback_font_glyph;
use crate::backend::Rgb;
use crate::core::log::{log, LogLevel};
use crate::core::paths::resolve_asset_path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum TextColor {
    White = 0,
    Red,
    Blue,
    Green,
    Yellow,
    Cyan,
    Orange,
    Pink,
    Count,
}

impl TextColor {
    pub const COUNT: usize = Self::Count as usize;
}

pub const TEXT_COLOR_PALETTE: [Rgb; TextColor::COUNT] = [
    Rgb::new(255, 255, 255), // White
    Rgb::new(255, 0, 0),     // Red
    Rgb::new(0, 0, 170),     // Blue
    Rgb::new(0, 255, 0),     // Green
    Rgb::new(255, 184, 0),   // Yellow
    Rgb::new(0, 255, 255),   // Cyan
    Rgb::new(255, 121, 0),   // Orange
    Rgb::new(255, 33, 85),   // Pink
];

pub const FONT_PATH: &str = "assets/fonts/PressStart2P-Regular.ttf";

#[derive(Debug, Clone, Copy)]
struct GlyphEntry {
    src: Rect,
    x_offset: f32,
    y_offset: f32,
    advance: f32,
}

/// Crisp monochrome bitmap atlas rasterized from `PressStart2P-Regular.ttf` at 8px,
/// matching Allegro5's `al_load_ttf_font(..., 8, ALLEGRO_TTF_MONOCHROME)` top-left alignment.
pub struct BitmapFont {
    atlas: Texture2D,
    glyphs: HashMap<char, GlyphEntry>,
}

pub fn load_font_bytes_or_none() -> Option<Vec<u8>> {
    let font_path = resolve_asset_path(FONT_PATH);
    match fs::read(&font_path) {
        Ok(bytes) => Some(bytes),
        Err(_) => {
            log(
                LogLevel::Warning,
                &format!("failed to load game font '{FONT_PATH}'; using built-in 8x8 pixel font."),
            );
            None
        }
    }
}

impl BitmapFont {
    pub fn from_bytes_or_fallback(bytes: Option<&[u8]>) -> Self {
        if let Some(raw) = bytes {
            match Self::from_bytes(raw) {
                Ok(font) => return font,
                Err(_) => {
                    log(
                        LogLevel::Warning,
                        &format!("failed to parse game font '{FONT_PATH}'; using built-in 8x8 pixel font."),
                    );
                }
            }
        }
        Self::fallback()
    }

    pub fn fallback() -> Self {
        let cell = 16usize;
        let cols = 16usize;
        let rows = 8usize;
        let atlas_w = (cell * cols) as u16;
        let atlas_h = (cell * rows) as u16;
        let mut img = Image::gen_image_color(atlas_w, atlas_h, Color::from_rgba(0, 0, 0, 0));
        let mut glyphs = HashMap::new();

        for code in 32u8..=126u8 {
            let ch = code as char;
            let idx = (code - 32) as usize;
            let ox = (idx % cols) * cell;
            let oy = (idx / cols) * cell;
            let rows_bits = fallback_font_glyph(code);

            for (y, &bits) in rows_bits.iter().enumerate() {
                for x in 0..8 {
                    if (bits & (1 << (7 - x))) != 0 {
                        img.set_pixel(
                            (ox + x) as u32,
                            (oy + y) as u32,
                            Color::from_rgba(255, 255, 255, 255),
                        );
                    }
                }
            }

            glyphs.insert(
                ch,
                GlyphEntry {
                    src: Rect::new(ox as f32, oy as f32, 8.0, 8.0),
                    x_offset: 0.0,
                    y_offset: 0.0,
                    advance: 8.0,
                },
            );
        }

        let atlas = Texture2D::from_image(&img);
        atlas.set_filter(FilterMode::Nearest);
        Self { atlas, glyphs }
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, &'static str> {
        let font = fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default())
            .map_err(|_| "invalid font bytes")?;
        let px_size = 8.0f32;
        let ascent = font
            .horizontal_line_metrics(px_size)
            .map(|m| m.ascent.round())
            .unwrap_or(8.0);

        let cell = 16usize;
        let cols = 16usize;
        let rows = 8usize;
        let atlas_w = (cell * cols) as u16;
        let atlas_h = (cell * rows) as u16;
        let mut img = Image::gen_image_color(atlas_w, atlas_h, Color::from_rgba(0, 0, 0, 0));
        let mut glyphs = HashMap::new();

        for code in 32u8..=126u8 {
            let ch = code as char;
            let idx = (code - 32) as usize;
            let col = idx % cols;
            let row = idx / cols;
            let ox = col * cell;
            let oy = row * cell;

            let (metrics, bitmap) = font.rasterize(ch, px_size);
            for y in 0..metrics.height {
                for x in 0..metrics.width {
                    let coverage = bitmap[y * metrics.width + x];
                    if coverage >= 128 {
                        img.set_pixel(
                            (ox + x) as u32,
                            (oy + y) as u32,
                            Color::from_rgba(255, 255, 255, 255),
                        );
                    }
                }
            }
            let top_offset = ascent - metrics.height as f32 - metrics.ymin as f32;
            glyphs.insert(
                ch,
                GlyphEntry {
                    src: Rect::new(ox as f32, oy as f32, metrics.width as f32, metrics.height as f32),
                    x_offset: metrics.xmin as f32,
                    y_offset: top_offset,
                    advance: metrics.advance_width.round(),
                },
            );
        }

        let atlas = Texture2D::from_image(&img);
        atlas.set_filter(FilterMode::Nearest);
        Ok(Self { atlas, glyphs })
    }

    pub fn draw(&self, left_px: f32, top_px: f32, text: &str, color: TextColor) {
        let rgb = TEXT_COLOR_PALETTE[color as usize];
        let mq_color = Color::from_rgba(rgb.r, rgb.g, rgb.b, 255);
        let mut cursor_x = left_px;
        for ch in text.chars() {
            if let Some(g) = self.glyphs.get(&ch).or_else(|| self.glyphs.get(&' ')) {
                if g.src.w > 0.0 && g.src.h > 0.0 {
                    draw_texture_ex(
                        &self.atlas,
                        cursor_x + g.x_offset,
                        top_px + g.y_offset,
                        mq_color,
                        DrawTextureParams {
                            dest_size: Some(Vec2::new(g.src.w, g.src.h)),
                            source: Some(g.src),
                            ..Default::default()
                        },
                    );
                }
                cursor_x += g.advance;
            }
        }
    }
}
