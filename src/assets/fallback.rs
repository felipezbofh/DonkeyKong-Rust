use std::fs;
use std::io::Cursor;
use std::path::Path;

use crate::assets::sounds::{SoundId, SND_FILENAMES};
use crate::assets::sprites::{SpriteSheetId, SPRITES};
use crate::core::math::Rect;

#[derive(Clone, Copy)]
struct Rgba {
    r: u8,
    g: u8,
    b: u8,
    a: u8,
}

impl Rgba {
    const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }
}

const WHITE: Rgba = Rgba::rgb(252, 252, 252);
const BLACK: Rgba = Rgba::rgb(0, 0, 0);
const INK: Rgba = Rgba::rgb(12, 8, 16);
const RED: Rgba = Rgba::rgb(236, 28, 36);
const BRIGHT_RED: Rgba = Rgba::rgb(252, 64, 56);
const DARK_RED: Rgba = Rgba::rgb(148, 16, 44);
const PINK: Rgba = Rgba::rgb(252, 68, 148);
const LIGHT_PINK: Rgba = Rgba::rgb(252, 164, 212);
const DARK_PINK: Rgba = Rgba::rgb(168, 24, 88);
const ORANGE: Rgba = Rgba::rgb(252, 136, 20);
const DARK_ORANGE: Rgba = Rgba::rgb(168, 68, 8);
const YELLOW: Rgba = Rgba::rgb(252, 224, 32);
const GOLD: Rgba = Rgba::rgb(216, 152, 24);
const GREEN: Rgba = Rgba::rgb(32, 188, 48);
const CYAN: Rgba = Rgba::rgb(0, 236, 252);
const LIGHT_CYAN: Rgba = Rgba::rgb(160, 252, 252);
const BLUE: Rgba = Rgba::rgb(24, 96, 252);
const LIGHT_BLUE: Rgba = Rgba::rgb(88, 168, 252);
const DARK_BLUE: Rgba = Rgba::rgb(12, 44, 148);
const SKIN: Rgba = Rgba::rgb(252, 184, 140);
const TAN_SHADOW: Rgba = Rgba::rgb(216, 136, 84);
const BROWN: Rgba = Rgba::rgb(144, 60, 12);
const DARK_BROWN: Rgba = Rgba::rgb(84, 32, 4);
const TAN: Rgba = Rgba::rgb(220, 148, 68);
const GRAY: Rgba = Rgba::rgb(176, 184, 200);
const DARK_GRAY: Rgba = Rgba::rgb(84, 92, 112);

struct Canvas {
    w: usize,
    h: usize,
    pixels: Vec<u8>,
}

impl Canvas {
    fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            pixels: vec![0; w * h * 4],
        }
    }

    fn set(&mut self, x: i32, y: i32, c: Rgba) {
        if x < 0 || y < 0 {
            return;
        }
        let (ux, uy) = (x as usize, y as usize);
        if ux >= self.w || uy >= self.h {
            return;
        }
        let idx = (uy * self.w + ux) * 4;
        self.pixels[idx] = c.r;
        self.pixels[idx + 1] = c.g;
        self.pixels[idx + 2] = c.b;
        self.pixels[idx + 3] = c.a;
    }
}

struct SubCanvas<'a> {
    canvas: &'a mut Canvas,
    ox: i32,
    oy: i32,
    w: i32,
    h: i32,
}

impl<'a> SubCanvas<'a> {
    fn from_clip(canvas: &'a mut Canvas, clip: Rect) -> Self {
        Self {
            canvas,
            ox: clip.x.round() as i32,
            oy: clip.y.round() as i32,
            w: clip.w.round() as i32,
            h: clip.h.round() as i32,
        }
    }

    fn set(&mut self, x: i32, y: i32, c: Rgba) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.canvas.set(self.ox + x, self.oy + y, c);
        }
    }

    fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgba) {
        for dy in 0..h {
            for dx in 0..w {
                self.set(x + dx, y + dy, c);
            }
        }
    }

    fn fill_ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: Rgba) {
        let min_x = (cx - rx).floor() as i32;
        let max_x = (cx + rx).ceil() as i32;
        let min_y = (cy - ry).floor() as i32;
        let max_y = (cy + ry).ceil() as i32;
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let nx = (x as f32 + 0.5 - cx) / rx.max(0.5);
                let ny = (y as f32 + 0.5 - cy) / ry.max(0.5);
                if nx * nx + ny * ny <= 1.0 {
                    self.set(x, y, c);
                }
            }
        }
    }

    fn hline(&mut self, x0: i32, x1: i32, y: i32, c: Rgba) {
        let (a, b) = if x0 <= x1 { (x0, x1) } else { (x1, x0) };
        for x in a..=b {
            self.set(x, y, c);
        }
    }

    fn vline(&mut self, x: i32, y0: i32, y1: i32, c: Rgba) {
        let (a, b) = if y0 <= y1 { (y0, y1) } else { (y1, y0) };
        for y in a..=b {
            self.set(x, y, c);
        }
    }

    fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: Rgba) {
        let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let x = (x0 as f32 + (x1 - x0) as f32 * t).round() as i32;
            let y = (y0 as f32 + (y1 - y0) as f32 * t).round() as i32;
            self.set(x, y, c);
        }
    }

    fn draw_ascii<F>(&mut self, x0: i32, y0: i32, rows: &[&str], map: F)
    where
        F: Fn(u8) -> Option<Rgba>,
    {
        for (ry, row) in rows.iter().enumerate() {
            for (rx, ch) in row.bytes().enumerate() {
                if let Some(col) = map(ch) {
                    self.set(x0 + rx as i32, y0 + ry as i32, col);
                }
            }
        }
    }

    fn draw_mini_text(&mut self, x: i32, y: i32, text: &str, c: Rgba) {
        let mut cx = x;
        for ch in text.bytes() {
            if let Some(glyph) = mini_glyph_4x5(ch) {
                for (row, bits) in glyph.iter().enumerate() {
                    for col in 0..4 {
                        if (bits & (1 << (3 - col))) != 0 {
                            self.set(cx + col, y + row as i32, c);
                        }
                    }
                }
            }
            cx += 5;
        }
    }
}

fn mini_glyph_4x5(ch: u8) -> Option<[u8; 5]> {
    Some(match ch {
        b'0' => [0b0110, 0b1001, 0b1001, 0b1001, 0b0110],
        b'1' => [0b0100, 0b1100, 0b0100, 0b0100, 0b1110],
        b'2' => [0b1110, 0b0001, 0b0110, 0b1000, 0b1111],
        b'3' => [0b1110, 0b0001, 0b0110, 0b0001, 0b1110],
        b'5' => [0b1111, 0b1000, 0b1110, 0b0001, 0b1110],
        b'8' => [0b0110, 0b1001, 0b0110, 0b1001, 0b0110],
        b'B' => [0b1110, 0b1001, 0b1110, 0b1001, 0b1110],
        b'C' => [0b0111, 0b1000, 0b1000, 0b1000, 0b0111],
        b'E' => [0b1111, 0b1000, 0b1110, 0b1000, 0b1111],
        b'H' => [0b1001, 0b1001, 0b1111, 0b1001, 0b1001],
        b'I' => [0b1110, 0b0100, 0b0100, 0b0100, 0b1110],
        b'L' => [0b1000, 0b1000, 0b1000, 0b1000, 0b1111],
        b'N' => [0b1001, 0b1101, 0b1011, 0b1001, 0b1001],
        b'O' => [0b0110, 0b1001, 0b1001, 0b1001, 0b0110],
        b'P' => [0b1110, 0b1001, 0b1110, 0b1000, 0b1000],
        b'S' => [0b0111, 0b1000, 0b0110, 0b0001, 0b1110],
        b'U' => [0b1001, 0b1001, 0b1001, 0b1001, 0b0110],
        b'!' => [0b0100, 0b0100, 0b0100, 0b0000, 0b0100],
        _ => return None,
    })
}

pub fn sheet_dimensions(ssid: SpriteSheetId) -> (u16, u16) {
    match ssid {
        SpriteSheetId::JumpMan => (520, 56),
        SpriteSheetId::World => (256, 120),
        SpriteSheetId::Kong => (514, 42),
        SpriteSheetId::Title => (392, 84),
        SpriteSheetId::Count => unreachable!(),
    }
}

pub fn build_fallback_sheet(ssid: SpriteSheetId) -> (u16, u16, Vec<u8>) {
    let (w, h) = sheet_dimensions(ssid);
    let mut canvas = Canvas::new(w as usize, h as usize);
    for (idx, meta) in SPRITES.iter().enumerate() {
        if meta.ssid != ssid {
            continue;
        }
        let mut sub = SubCanvas::from_clip(&mut canvas, meta.clip);
        match ssid {
            SpriteSheetId::JumpMan => paint_jumpman_sprite(&mut sub, idx),
            SpriteSheetId::World => paint_world_sprite(&mut sub, idx),
            SpriteSheetId::Kong => paint_kong_sprite(&mut sub, idx),
            SpriteSheetId::Title => paint_title_sprite(&mut sub, idx),
            SpriteSheetId::Count => {}
        }
    }
    (w, h, canvas.pixels)
}

// ============================================================================
// JumpMan (Mario & Luigi) detailed 1x pixel-art poses (facing LEFT natively)
// Palette keys: C=cap/shirt, B=overalls, S=skin, H=hair/boots, G=gold button,
//               W=glove/highlight, K=eye/dark
// ============================================================================
fn hero_palette(ch: u8, cap: Rgba, overalls: Rgba) -> Option<Rgba> {
    Some(match ch {
        b'C' => cap,
        b'B' => overalls,
        b'S' => SKIN,
        b'H' => BROWN,
        b'G' => YELLOW,
        b'W' => WHITE,
        b'K' => INK,
        b'R' => RED,
        b'Y' => YELLOW,
        b'D' => DARK_RED,
        b'O' => GOLD,
        b'T' => TAN,
        _ => return None,
    })
}

#[rustfmt::skip]
const HERO_IDLE: [&str; 16] = [
    "....CCCCCC....",
    "...CCCCCCCC...",
    "..CCCCCCCCCC..",
    "..HHHSSKS.....",
    ".HHSSSSKSSSS..",
    ".HHSSHHKKKK...",
    "...SSSSSSSS...",
    "....CCCCB.....",
    "...CCCCCCBC...",
    "..CCBBBBBBBB..",
    "..WWBGGBGBWW..",
    "...BBBBBBBB...",
    "...BBB..BBB...",
    "..HHHH..HHHH..",
    ".HHHHH..HHHHH.",
    "..............",
];

#[rustfmt::skip]
const HERO_RUN0: [&str; 16] = [
    ".....CCCCCC...",
    "....CCCCCCCC..",
    "...CCCCCCCCCC.",
    "...HHHSSKS....",
    "..HHSSSSKSSSS.",
    "..HHSSHHKKKK..",
    "....SSSSSSSS..",
    "..WWCCCCCCCC..",
    ".WWCCCCBBBB...",
    "....CCBBGBBBW.",
    "...BBBBBBBBWW.",
    "..BBBB..BBBB..",
    ".HHH.....BBBB.",
    ".HHHH....HHH..",
    "..........HHH.",
    "..............",
];

#[rustfmt::skip]
const HERO_RUN1: [&str; 16] = [
    "....CCCCCC....",
    "...CCCCCCCC...",
    "..CCCCCCCCCC..",
    "..HHHSSKS.....",
    ".HHSSSSKSSSS..",
    ".HHSSHHKKKK...",
    "...SSSSSSSS...",
    "....CCCCCCCC..",
    "...CCCCCCBBCC.",
    "..WWBBBGBBBBB.",
    "...WBBBBBBBB..",
    "....BBBBBBB...",
    "...HHHHBBBB...",
    "..HHHH..HHH...",
    "..............",
    "..............",
];

#[rustfmt::skip]
const HERO_JUMP: [&str; 15] = [
    ".WW...CCCCCC....",
    ".WW..CCCCCCCC...",
    "..CC.CCCCCCCCC..",
    "..CCCHHHSSKS....",
    "...CHHSSSSKSSSS.",
    "....HHSSHHKKKK..",
    "......SSSSSSSS..",
    ".....CCCCCCCC...",
    "....BBBBBBBBCC..",
    "...BBBBGBGBBBWW.",
    "..HHBBBBBBBB....",
    "..HH.BBBB..HHH..",
    "......BBB..HHH..",
    "................",
    "................",
];

#[rustfmt::skip]
const HERO_CLIMB_IDLE: [&str; 15] = [
    ".WW...CCCCCC..WW",
    ".WW..CCCCCCCC.WW",
    "..CC.CCCCCCCCCC.",
    "..CCCHHHHHHHHCC.",
    "...CCCHHHHHHCCC.",
    "....BBBBBBBBBB..",
    "....BBBBBBBBBB..",
    "....BBBGGBGBBB..",
    "....BBBBBBBBBB..",
    "....BBBB..BBBB..",
    "....HHH....HHH..",
    "...HHHH....HHHH.",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
const HERO_CLIMBING: [&str; 16] = [
    ".WW...CCCCCC....",
    ".WW..CCCCCCCC...",
    "..CC.CCCCCCCC...",
    "..CCCHHHHHHHH...",
    "...CCCBBBBBBCC..",
    "....BBBBBBBBCCC.",
    "....BBBGGBGBBWW.",
    "....BBBBBBBBBWW.",
    "....BBBB.BBBB...",
    "....HHH..HHHH...",
    "...HHHH.........",
    "................",
    "................",
    "................",
    "................",
    "................",
];

fn paint_hammer_head(s: &mut SubCanvas<'_>, x: i32, y: i32, vertical: bool, yellow: bool) {
    let (hi, mid, rim) = if yellow {
        (WHITE, YELLOW, GOLD)
    } else {
        (BRIGHT_RED, RED, DARK_RED)
    };
    if vertical {
        // Horizontal mallet head above handle
        s.fill_rect(x, y, 10, 6, mid);
        s.hline(x, x + 9, y, hi);
        s.hline(x, x + 9, y + 5, rim);
        s.vline(x, y, y + 5, rim);
        s.vline(x + 9, y, y + 5, rim);
        s.fill_rect(x + 2, y + 2, 2, 2, hi);
    } else {
        // Vertical mallet head swung down in front (left side)
        s.fill_rect(x, y, 7, 10, mid);
        s.hline(x, x + 6, y, hi);
        s.hline(x, x + 6, y + 9, rim);
        s.vline(x, y, y + 9, rim);
        s.vline(x + 6, y, y + 9, rim);
        s.fill_rect(x + 2, y + 2, 2, 3, hi);
    }
}

fn paint_jumpman_sprite(s: &mut SubCanvas<'_>, idx: usize) {
    let is_luigi = idx >= 25;
    let local = idx % 25;
    let cap = if is_luigi { GREEN } else { RED };
    let overalls = if is_luigi { DARK_BLUE } else { BLUE };
    let map = |ch| hero_palette(ch, cap, overalls);
    let w = s.w;
    let h = s.h;

    match local {
        0 => s.draw_ascii(0, 0, &HERO_IDLE, map),
        1 => s.draw_ascii(1, 0, &HERO_RUN0, map),
        2 => s.draw_ascii(1, 0, &HERO_RUN1, map),
        3 => {
            // ClimbOff0 (17x15) — keep col 16 clear for x=68 overlap
            s.draw_ascii(1, 0, &HERO_CLIMB_IDLE, map);
        }
        4 => {
            // ClimbOff1 (19x11) — keep col 0 clear for x=68 overlap
            s.fill_rect(5, 0, 9, 3, cap);
            s.fill_rect(3, 1, 2, 3, WHITE);
            s.fill_rect(14, 1, 2, 3, WHITE);
            s.fill_rect(4, 3, 11, 4, overalls);
            s.set(7, 4, YELLOW);
            s.set(11, 4, YELLOW);
            s.fill_rect(4, 7, 4, 4, BROWN);
            s.fill_rect(11, 7, 4, 4, BROWN);
        }
        5 => {
            // ClimbOff2 (18x15)
            s.draw_ascii(1, 0, &HERO_CLIMB_IDLE, map);
        }
        6 => s.draw_ascii(0, 0, &HERO_CLIMB_IDLE, map),
        7 => s.draw_ascii(0, 0, &HERO_CLIMBING, map),
        8 => s.draw_ascii(1, 0, &HERO_JUMP, map),
        9 => {
            // Hit / stopping
            s.draw_ascii(1, 0, &HERO_RUN0, map);
            s.set(2, 2, YELLOW);
            s.set(15, 2, YELLOW);
            s.set(1, 5, WHITE);
        }
        10..=12 => {
            // Dying tumble frames; keep LuigiDying2 strictly cols 1..8 (x<220) to avoid overlap with LuigiIdleRedHammerUp
            if is_luigi && local == 12 {
                s.fill_rect(2, 2, 6, 3, cap);
                s.fill_rect(2, 5, 6, 3, SKIN);
                s.set(4, 6, INK);
                s.fill_rect(2, 8, 6, 4, overalls);
                s.fill_rect(2, 12, 6, 3, BROWN);
            } else {
                let phase = (local - 10) as i32;
                let cx = w / 2;
                let cy = h / 2;
                s.fill_ellipse(cx as f32, cy as f32, 5.5, 5.5, overalls);
                match phase {
                    0 => {
                        s.fill_rect(cx - 4, 1, 8, 4, cap);
                        s.fill_rect(cx - 4, 11, 8, 4, BROWN);
                    }
                    1 => {
                        s.fill_rect(2, cy - 4, 4, 8, cap);
                        s.fill_rect(w - 6, cy - 4, 4, 8, BROWN);
                    }
                    _ => {
                        s.fill_rect(cx - 4, h - 5, 8, 4, cap);
                        s.fill_rect(cx - 4, 1, 8, 4, BROWN);
                    }
                }
                s.fill_rect(cx - 2, cy - 2, 5, 4, SKIN);
                s.set(cx - 1, cy - 1, INK);
                s.set(cx + 1, cy - 1, INK);
            }
        }
        13 | 15 | 17 | 19 | 21 | 23 => {
            // Hammer UP (h=26): hammer head y=0..6, shaft y=6..11, hero y=10..26
            let is_yellow = local >= 19;
            let body_x = if idx == 38 { 2 } else { 0 };
            let head_x = if idx == 38 { 2 } else { (w - 10).max(0) / 2 };
            paint_hammer_head(s, head_x, 0, true, is_yellow);
            s.fill_rect(head_x + 4, 6, 2, 5, TAN);
            let rows: &[&str] = match local {
                13 | 19 => &HERO_IDLE,
                15 | 21 => &HERO_RUN0,
                _ => &HERO_RUN1,
            };
            s.draw_ascii(body_x, 10, rows, map);
        }
        14 | 16 | 18 | 20 | 22 | 24 => {
            // Hammer DOWN (w=30..32, h=15..16): facing LEFT -> hammer left, hero right
            let is_yellow = local >= 20;
            let char_x = w - 16;
            paint_hammer_head(s, 0, 5, false, is_yellow);
            s.fill_rect(7, 9, (char_x - 3).max(4), 2, TAN);
            let rows: &[&str] = match local {
                14 | 20 => &HERO_IDLE,
                16 | 22 => &HERO_RUN0,
                _ => &HERO_RUN1,
            };
            s.draw_ascii(char_x, 0, rows, map);
        }
        _ => {}
    }
}

// ============================================================================
// World sprites (tiles, props, pickups, Pauline, flames, barrels, hazards)
// ============================================================================
fn world_palette(ch: u8) -> Option<Rgba> {
    Some(match ch {
        b'W' => WHITE,
        b'K' => INK,
        b'R' => RED,
        b'r' => BRIGHT_RED,
        b'd' => DARK_RED,
        b'P' => PINK,
        b'p' => LIGHT_PINK,
        b'D' => DARK_PINK,
        b'O' => ORANGE,
        b'o' => DARK_ORANGE,
        b'Y' => YELLOW,
        b'G' => GOLD,
        b'C' => CYAN,
        b'c' => LIGHT_CYAN,
        b'B' => BLUE,
        b'b' => LIGHT_BLUE,
        b'n' => DARK_BLUE,
        b'S' => SKIN,
        b's' => TAN_SHADOW,
        b'T' => TAN,
        b'H' => BROWN,
        b'h' => DARK_BROWN,
        b'Z' => GRAY,
        b'z' => DARK_GRAY,
        _ => return None,
    })
}

#[rustfmt::skip]
const PAULINE_IDLE: [&str; 22] = [
    ".....GGGGGG....",
    "....GGGGGGGG...",
    "....GGGSSSSG...",
    "....GGSSbSbS...",
    "....GGSSSSSS...",
    "....GGGSSSS....",
    ".....G.SSS.....",
    "....PPPPPpP....",
    "...PPPPPPPpPP..",
    "..SS.PPPPP.SS..",
    "..SS.PPPPp.SS..",
    "....PPPPPPP....",
    "....PPpPPpPP...",
    "...PPpPPPPpPP..",
    "...PPPPPPPPPP..",
    "...WWWWWWWWWW..",
    ".....SS..SS....",
    ".....SS..SS....",
    ".....SS..SS....",
    "....WWW..WWW...",
    "....PPP..PPP...",
    "...............",
];

#[rustfmt::skip]
const PAULINE_WIGGLE: [&str; 22] = [
    "....GGGGGGG....",
    "...GGGGGGGGG...",
    "...GGGGSSSSG...",
    "..SS.GSSbSbS.SS",
    "..SS.GSSSSSS.SS",
    "...SS.GSSSS.SS.",
    "....PPPPPpPPP..",
    ".....PPPPpPP...",
    ".....PPPPPP....",
    "....PPPPPPPP...",
    "....PPpPPpPP...",
    "...PPpPPPPpPP..",
    "...PPPPPPPPPP..",
    "...PPPPPPPPPP..",
    "...WWWWWWWWWW..",
    ".....SS..SS....",
    ".....SS..SS....",
    "....SS....SS...",
    "...WWW....WWW..",
    "...PPP....PPP..",
    "...............",
    "...............",
];

#[rustfmt::skip]
const PAULINE_RESCUED: [&str; 22] = [
    ".....GGGGGG.....",
    "....GGGGGGGG....",
    "....GGSSSSGG....",
    "....GSbSSbSG....",
    "....GSSSSSSG....",
    ".....GSSSSG.....",
    "...SSPPPPPPSS...",
    "..SS.PPpPPP.SS..",
    ".....PPPPPP.....",
    "....PPpPPpPP....",
    "....PPPPPPPP....",
    "...PPpPPPPpPP...",
    "...PPPPPPPPPP...",
    "...PPPPPPPPPP...",
    "...WWWWWWWWWW...",
    ".....SS..SS.....",
    ".....SS..SS.....",
    ".....SS..SS.....",
    "....WWW..WWW....",
    "....PPP..PPP....",
    "................",
    "................",
];

fn paint_barrel(s: &mut SubCanvas<'_>, is_blue: bool, is_wild: bool, frame: usize) {
    let w = s.w;
    let h = s.h;
    let (rim, body, hi, mark) = if is_blue {
        (DARK_BLUE, BLUE, CYAN, LIGHT_CYAN)
    } else {
        (BROWN, TAN, YELLOW, BROWN)
    };
    s.fill_rect(2, 0, w - 4, h, body);
    s.fill_rect(0, 2, w, h - 4, body);
    s.hline(2, w - 3, 0, rim);
    s.hline(1, w - 2, 1, hi);
    s.hline(2, w - 3, h - 1, rim);
    s.vline(0, 2, h - 3, rim);
    s.vline(w - 1, 2, h - 3, rim);

    if is_wild {
        // Side-on barrel stripes
        s.vline(3, 1, h - 2, rim);
        s.vline(w - 4, 1, h - 2, rim);
        let stripe_y = if frame == 0 { 3 } else { 5 };
        s.fill_rect(5, stripe_y, w - 10, 2, hi);
        s.hline(5, w - 6, stripe_y + 2, rim);
    } else {
        // Rotating diagonal slash & rim dot for 4 rolling frames
        match frame % 4 {
            0 => {
                s.fill_rect(4, 2, 2, 3, mark);
                s.fill_rect(6, 5, 2, 3, hi);
            }
            1 => {
                s.fill_rect(6, 2, 3, 2, hi);
                s.fill_rect(3, 6, 3, 2, mark);
            }
            2 => {
                s.fill_rect(6, 5, 2, 3, mark);
                s.fill_rect(4, 2, 2, 3, hi);
            }
            _ => {
                s.fill_rect(3, 2, 3, 2, mark);
                s.fill_rect(6, 6, 3, 2, hi);
            }
        }
    }
}

fn paint_world_sprite(s: &mut SubCanvas<'_>, idx: usize) {
    let w = s.w;
    let h = s.h;
    match idx {
        // GirderRed (8x8), GirderOrange (8x8), GirderBlue (8x8)
        50 => {
            #[rustfmt::skip]
            const G_RED: [&str; 8] = [
                "PPPPPPPP",
                "dDDDDDDd",
                ".P....P.",
                "..P..P..",
                "..P..P..",
                ".P....P.",
                "DDDDDDDD",
                "PPPPPPPP",
            ];
            s.draw_ascii(0, 0, &G_RED, world_palette);
        }
        51 => {
            #[rustfmt::skip]
            const G_ORG: [&str; 8] = [
                "OOOOOOOO",
                "oYYYYYYo",
                ".O....O.",
                "..O..O..",
                "..O..O..",
                ".O....O.",
                "YYYYYYYY",
                "OOOOOOOO",
            ];
            s.draw_ascii(0, 0, &G_ORG, world_palette);
        }
        52 => {
            #[rustfmt::skip]
            const G_BLU: [&str; 8] = [
                "CCCCCCCC",
                "BBBBBBBB",
                "BBKBBKBB",
                "BBKBBKBB",
                "BBBBBBBB",
                "BnnnnnnB",
                "BBBBBBBB",
                "CCCCCCCC",
            ];
            s.draw_ascii(0, 0, &G_BLU, world_palette);
        }
        // LadderCyan, LadderYellow, LadderWhite (8x8)
        53..=55 => {
            let (rail, hi) = match idx {
                53 => (CYAN, LIGHT_CYAN),
                54 => (YELLOW, WHITE),
                _ => (GRAY, WHITE),
            };
            s.vline(0, 0, 7, rail);
            s.vline(7, 0, 7, rail);
            s.hline(0, 7, 1, hi);
            s.hline(0, 7, 5, rail);
        }
        // Common & Blue rolling + wild barrels
        56..=67 => {
            let is_blue = idx >= 62;
            let is_wild = (idx % 6) >= 4;
            let frame = if is_wild { idx % 2 } else { (idx - 56) % 4 };
            paint_barrel(s, is_blue, is_wild, frame);
        }
        // HotFlame0..1, ColdFlame0..1 (16x16)
        68..=71 => {
            let is_cold = idx >= 70;
            let f = idx % 2;
            #[rustfmt::skip]
            const F0: [&str; 16] = [
                ".......r........",
                "......rr...r....",
                "...r..rO..rr....",
                "..rr.rOO..rO....",
                "..rO.OOY.rOY..r.",
                ".rOY.OYY.OYY.rr.",
                ".OYY.YYW.YYW.OY.",
                ".OYYOYYWYYYYOYY.",
                ".rYYYYWWWWYYYYO.",
                ".rOYYWWWWWWYYOr.",
                "..rOYWWWWWWYOr..",
                "..rOOYYYYYYOOr..",
                "...rrOOOOOOrr...",
                "....rrrrrrrr....",
                "................",
                "................",
            ];
            #[rustfmt::skip]
            const F1: [&str; 16] = [
                "....r...........",
                "....rr...r......",
                "....rO..rr...r..",
                ".r..OO..rO..rr..",
                "rr..OY.rOY..rO..",
                "rO.rYY.OYY.rOY..",
                "OY.OYYWYYW.OYY..",
                "OYYOYYWWWWYYYY..",
                "rOYYYWWWWWWYYO..",
                ".rOYWWWWWWWWYr..",
                ".rOOYYYYYYYYOr..",
                "..rrOOOOOOOOrr..",
                "...rrrrrrrrrr...",
                ".....rrrrrr.....",
                "................",
                "................",
            ];
            let grid = if f == 0 { &F0 } else { &F1 };
            s.draw_ascii(0, 0, grid, |ch| {
                if !is_cold {
                    world_palette(ch)
                } else {
                    Some(match ch {
                        b'r' => BLUE,
                        b'O' => LIGHT_BLUE,
                        b'Y' => CYAN,
                        b'W' => WHITE,
                        _ => return None,
                    })
                }
            });
        }
        // OilCan (16x16)
        72 => {
            #[rustfmt::skip]
            const OIL: [&str; 16] = [
                ".CCCCCCCCCCCCCC.",
                ".BBBBBBBBBBBBBB.",
                ".nBBBBBBBBBBBBn.",
                ".nbBCCCCCCCCBbn.",
                ".nbBBWWWWWWBBbn.",
                ".nbBWOOnnOOWBbn.",
                ".nbBWOnBBnOWBbn.",
                ".nbBWOnBBnOWBbn.",
                ".nbBWOOnnOOWBbn.",
                ".nbBBWWWWWWBBbn.",
                ".nbBCCCCCCCCBbn.",
                ".nBBBBBBBBBBBBn.",
                ".nBBBBBBBBBBBBn.",
                ".BBBBBBBBBBBBBB.",
                ".CCCCCCCCCCCCCC.",
                "................",
            ];
            s.draw_ascii(0, 0, &OIL, world_palette);
            s.draw_mini_text(2, 5, "OIL", WHITE);
        }
        // Rivet (8x9)
        73 => {
            #[rustfmt::skip]
            const RIVET: [&str; 9] = [
                ".YYYYYY.",
                "YYWWWWYY",
                "GGGGGGGG",
                ".GCCCCG.",
                ".BBBBBB.",
                "..GYYG..",
                "..GGGG..",
                "..GGGG..",
                "..hGGh..",
            ];
            s.draw_ascii(0, 0, &RIVET, world_palette);
        }
        // BarrelStack (20x32)
        74 => {
            for row in 0..2 {
                for col in 0..2 {
                    let x0 = col * 10;
                    let y0 = row * 16;
                    s.fill_rect(x0 + 1, y0, 8, 15, BROWN);
                    s.fill_rect(x0, y0 + 2, 10, 11, TAN);
                    s.hline(x0 + 1, x0 + 8, y0, YELLOW);
                    s.hline(x0, x0 + 9, y0 + 3, BROWN);
                    s.hline(x0, x0 + 9, y0 + 7, YELLOW);
                    s.hline(x0, x0 + 9, y0 + 11, BROWN);
                    s.hline(x0 + 1, x0 + 8, y0 + 14, DARK_BROWN);
                    s.vline(x0 + 2, y0 + 2, y0 + 12, YELLOW);
                }
            }
        }
        // RedFireball0..1, BlueFireball0..1 (16x16)
        75..=78 => {
            let is_blue = idx >= 77;
            let f = idx % 2;
            #[rustfmt::skip]
            const FB0: [&str; 16] = [
                "......r...r.....",
                "....rr...rr.....",
                "...rO...rO..r...",
                "..rOY..rOY.rr...",
                "..OOYYYYYYYO....",
                ".rOYYYYYYYYOr...",
                ".OYYWWYYWWYYO...",
                ".OYYWKYYWKYYO...",
                ".OYYWWYYWWYYO...",
                ".rOYYYYYYYYOr...",
                "..rOOOOOOOOOr...",
                "...rOOOOOOOr....",
                "....rrrrrrr.....",
                "................",
                "................",
                "................",
            ];
            #[rustfmt::skip]
            const FB1: [&str; 16] = [
                "....r....r......",
                "....rr..rr...r..",
                "..r..O..rO..rr..",
                ".rr.rOY.OY..O...",
                ".rO.OYYYYYYYO...",
                ".OOYYYYYYYYOOr..",
                ".OYYWWYYWWYYO...",
                ".OYYWKYYWKYYO...",
                ".OYYWWYYWWYYO...",
                ".rOYYYYYYYYOr...",
                "..rOOOOOOOOr....",
                "...rrrrrrrr.....",
                "................",
                "................",
                "................",
                "................",
            ];
            let grid = if f == 0 { &FB0 } else { &FB1 };
            s.draw_ascii(0, 0, grid, |ch| {
                if !is_blue {
                    world_palette(ch)
                } else {
                    Some(match ch {
                        b'r' => BLUE,
                        b'O' => LIGHT_BLUE,
                        b'Y' => CYAN,
                        b'W' => WHITE,
                        b'K' => INK,
                        _ => return None,
                    })
                }
            });
        }
        // RedFirefox0..1, BlueFirefox0..1 (15/16 x 12)
        79..=82 => {
            let is_blue = idx >= 81;
            let f = idx % 2;
            let body = if is_blue { LIGHT_BLUE } else { ORANGE };
            let crest = if is_blue { CYAN } else { RED };
            let core = if is_blue { WHITE } else { YELLOW };
            s.fill_ellipse(7.0, 6.5, 5.5, 3.6, body);
            s.fill_ellipse(7.0, 6.8, 3.5, 2.2, core);
            // Flame ears/tail flickers
            s.fill_rect(2 + f as i32, 1, 2, 3, crest);
            s.fill_rect(10 - f as i32, 1, 2, 3, crest);
            s.fill_rect(11, 3 + f as i32, 4, 2, crest);
            s.fill_rect(2 + f as i32, 9, 3, 3, crest);
            s.fill_rect(10 - f as i32, 9, 3, 3, crest);
            // Eyes
            s.fill_rect(4, 5, 2, 2, WHITE);
            s.fill_rect(8, 5, 2, 2, WHITE);
            s.set(4, 6, INK);
            s.set(8, 6, INK);
        }
        // SpringClosed (16x11)
        83 => {
            s.fill_rect(1, 0, 14, 2, LIGHT_CYAN);
            s.hline(2, 13, 2, GRAY);
            for y in [3, 6] {
                s.line(2, y, 13, y + 2, GRAY);
                s.line(13, y + 1, 2, y + 2, CYAN);
            }
            s.fill_rect(1, 9, 14, 2, CYAN);
        }
        // SpringOpen (12x15)
        84 => {
            s.fill_rect(0, 0, 12, 2, LIGHT_CYAN);
            for i in 0..3 {
                let y = 3 + i * 3;
                s.line(1, y, 10, y + 2, GRAY);
                s.line(10, y + 1, 1, y + 3, CYAN);
            }
            s.fill_rect(1, 13, 10, 2, CYAN);
        }
        // HammerPickup (9x10)
        85 => {
            #[rustfmt::skip]
            const HAM: [&str; 10] = [
                ".YYYYYYY.",
                "YYHHHHHYY",
                "GGGGGGGGG",
                ".hHHHHHh.",
                "...TTT...",
                "...TGT...",
                "...TTT...",
                "...TGT...",
                "...TTT...",
                "...hHh...",
            ];
            s.draw_ascii(0, 0, &HAM, world_palette);
        }
        // ParasolPickup (16x15)
        86 => {
            #[rustfmt::skip]
            const PARASOL: [&str; 15] = [
                ".......Y........",
                "....PPPPPPP.....",
                "..PPWWPPPWWPP...",
                ".PPWWPPPPPWWPP..",
                "PPWWPPPPPPPWWPP.",
                "PWWPPPPPPPPPWWP.",
                ".PP.P..Y..P.PP..",
                ".......Y........",
                ".......Y........",
                ".......Y........",
                ".......Y........",
                ".......Y........",
                ".......Y..Y.....",
                ".......YYYY.....",
                "........YY......",
            ];
            s.draw_ascii(0, 0, &PARASOL, world_palette);
        }
        // HatPickup (15x8)
        87 => {
            #[rustfmt::skip]
            const HAT: [&str; 8] = [
                "....PPPPPPP....",
                "...PPPpPPpPP...",
                "...PPPPPPPPP...",
                "...WWWWWWWWW...",
                "..PPPPPPPPPPP..",
                "PPPPPPPPPPPPPPP",
                ".DDDDDDDDDDDDD.",
                "...............",
            ];
            s.draw_ascii(0, 0, &HAT, world_palette);
        }
        // BagPickup (9x9)
        88 => {
            #[rustfmt::skip]
            const BAG: [&str; 9] = [
                "..YYYYY..",
                ".Y.....Y.",
                ".PPPPPPP.",
                "PPPPYPPPP",
                "PPPPPpPPP",
                "PPPPPPPPP",
                "PPPPpPPPP",
                ".DDDDDDD.",
                ".........",
            ];
            s.draw_ascii(0, 0, &BAG, world_palette);
        }
        // ConveyorOrange (8x8) & Caps (11x10)
        89 => {
            #[rustfmt::skip]
            const CONV: [&str; 8] = [
                "OOOOOOOO",
                "oYYYYYYo",
                "OKKKKKKO",
                "OKYKKYKO",
                "OKKKKKKO",
                "YYYYYYYY",
                "OOOOOOOO",
                "oOOOOOOo",
            ];
            s.draw_ascii(0, 0, &CONV, world_palette);
        }
        90..=92 => {
            s.fill_ellipse(5.0, 4.5, 4.8, 4.4, ORANGE);
            s.fill_ellipse(5.0, 4.5, 3.0, 2.8, DARK_ORANGE);
            s.fill_ellipse(5.0, 4.5, 1.5, 1.5, BLACK);
            match idx {
                90 => s.hline(2, 8, 4, YELLOW),
                91 => s.line(2, 2, 8, 7, YELLOW),
                _ => s.line(8, 2, 2, 7, YELLOW),
            }
        }
        // WireFence (32x24)
        93 => {
            for y in 0i32..24 {
                for x in 0i32..32 {
                    if (x + y) % 6 == 0 || (x - y).rem_euclid(6) == 0 {
                        s.set(x, y, ORANGE);
                    }
                }
            }
            s.hline(0, 31, 0, YELLOW);
            s.hline(0, 31, 23, DARK_ORANGE);
        }
        // HammerBlowTiny (6x6), Small (10x8), Big (14x12), Pop (16x14)
        94..=97 => {
            let cx = w as f32 * 0.5 - 0.5;
            let cy = h as f32 * 0.5 - 0.5;
            s.fill_ellipse(cx, cy, cx, cy, ORANGE);
            s.fill_ellipse(cx, cy, cx * 0.65, cy * 0.65, YELLOW);
            s.fill_ellipse(cx, cy, cx * 0.35, cy * 0.35, WHITE);
            if idx == 97 {
                s.draw_mini_text(1, 4, "300", WHITE);
            }
        }
        // HeartFull (15x13), HeartBroken (16x13)
        98 | 99 => {
            #[rustfmt::skip]
            const HEART: [&str; 13] = [
                "..PPP.....PPP..",
                ".PPpPP...PPpPP.",
                "PPpPPPP.PPPPPPP",
                "PPPPPPPPPPPPPPP",
                "PPPPPPPPPPPPPPP",
                ".PPPPPPPPPPPPP.",
                "..PPPPPPPPPPP..",
                "...PPPPPPPPP...",
                "....PPPPPPP....",
                ".....PPPPP.....",
                "......PPP......",
                ".......P.......",
                "...............",
            ];
            s.draw_ascii(0, 0, &HEART, world_palette);
            if idx == 99 {
                for y in 1..12 {
                    let zig = if (y / 2) % 2 == 0 { 7 } else { 8 };
                    s.set(zig, y, BLACK);
                    s.set(zig + 1, y, Rgba { r: 0, g: 0, b: 0, a: 0 });
                }
            }
        }
        // MarioLife (7x8), LuigiLife (7x8)
        100 | 101 => {
            let c = if idx == 100 { RED } else { GREEN };
            let map = |ch| match ch {
                b'C' => Some(c),
                b'S' => Some(SKIN),
                b'H' => Some(BROWN),
                b'K' => Some(INK),
                _ => None,
            };
            #[rustfmt::skip]
            const LIFE: [&str; 8] = [
                "..CCC..",
                ".CCCCC.",
                "CCCCCCC",
                ".HHSSK.",
                "HSSSSS.",
                ".SSSS..",
                "..HHH..",
                ".......",
            ];
            s.draw_ascii(0, 0, &LIFE, map);
        }
        // WideLadderWhite/Yellow/Cyan (10x8)
        102..=104 => {
            let (rail, hi) = match idx {
                102 => (GRAY, WHITE),
                103 => (YELLOW, WHITE),
                _ => (CYAN, LIGHT_CYAN),
            };
            s.vline(0, 0, 7, rail);
            s.vline(1, 0, 7, hi);
            s.vline(8, 0, 7, hi);
            s.vline(9, 0, 7, rail);
            s.hline(0, 9, 1, hi);
            s.hline(0, 9, 5, rail);
        }
        // CementTub (16x8)
        105 => {
            #[rustfmt::skip]
            const TUB: [&str; 8] = [
                ".....WWWWWW.....",
                "...WWTTTTTTWW...",
                ".CCCCCCCCCCCCCC.",
                ".BBBBBBBBBBBBBB.",
                "..BBBBBBBBBBBB..",
                "...nnnnnnnnnn...",
                "....nnnnnnnn....",
                "................",
            ];
            s.draw_ascii(0, 0, &TUB, world_palette);
        }
        // PinkBonus / BlueBonus / OrangeBonus (43x19) — matches authentic arcade bracket frame cleanly!
        106..=108 => {
            let border = match idx {
                106 => PINK,
                107 => CYAN,
                _ => ORANGE,
            };
            let title_col = match idx {
                106 => CYAN,
                107 => PINK,
                _ => ORANGE,
            };
            s.fill_rect(0, 4, w, h - 4, BLACK);
            // Outer bracket frame around lower score box
            s.hline(0, w - 1, 5, border);
            s.hline(0, w - 1, h - 1, border);
            s.vline(0, 5, h - 1, border);
            s.vline(w - 1, 5, h - 1, border);
            // Top bracket wings around "BONUS"
            s.hline(2, 7, 1, border);
            s.vline(2, 1, 4, border);
            s.hline(w - 8, w - 3, 1, border);
            s.vline(w - 3, 1, 4, border);
            // Centered "BONUS" (5 chars * 5 - 1 = 24px wide -> x = 9)
            s.fill_rect(9, 0, 25, 6, BLACK);
            s.draw_mini_text(9, 0, "BONUS", title_col);
        }
        // RedPole / CyanPole (2x32)
        109 | 110 => {
            let (a, b) = if idx == 109 { (RED, WHITE) } else { (CYAN, BLUE) };
            for y in 0..h {
                let c = if (y / 4) % 2 == 0 { a } else { b };
                s.set(0, y, c);
                s.set(1, y, c);
            }
        }
        // ElevatorBox (16x16)
        111 => {
            s.fill_rect(0, 0, 16, 16, ORANGE);
            s.hline(0, 15, 0, YELLOW);
            s.hline(0, 15, 15, DARK_ORANGE);
            s.vline(0, 0, 15, YELLOW);
            s.vline(15, 0, 15, DARK_ORANGE);
            s.fill_rect(2, 2, 12, 12, BLACK);
            s.hline(2, 13, 3, RED);
            s.hline(2, 13, 12, RED);
            s.fill_rect(5, 5, 6, 6, YELLOW);
            s.fill_rect(7, 7, 2, 2, BLACK);
        }
        124 => s.draw_ascii(0, 0, &PAULINE_IDLE, world_palette),
        125 => s.draw_ascii(0, 0, &PAULINE_WIGGLE, world_palette),
        126 => s.draw_ascii(0, 0, &PAULINE_RESCUED, world_palette),
        127 => {
            #[rustfmt::skip]
            const PAULINE_ARSE: [&str; 13] = [
                "....GGGGGGGG....",
                "...GGGSSSSGGG...",
                "...GGSSSSSSGG...",
                "..PPPPPPPPPPPP..",
                ".PPPPpPPPPpPPPP.",
                ".PPPPPPPPPPPPPP.",
                "..WWWWWWWWWWWW..",
                "....SS....SS....",
                "....SS....SS....",
                "...WWW....WWW...",
                "...PPP....PPP...",
                "................",
                "................",
            ];
            s.draw_ascii(0, 0, &PAULINE_ARSE, world_palette);
        }
        // HelpCyan/Blue/White + Flipped variants (24x8)
        128..=133 => {
            let c = match idx % 3 {
                2 => CYAN,
                0 => BLUE,
                _ => WHITE,
            };
            s.draw_mini_text(0, 1, "HELP!", c);
        }
        // Score100..Score800 (15x7)
        134..=138 => {
            let label = match idx {
                134 => "100",
                135 => "200",
                136 => "300",
                137 => "500",
                _ => "800",
            };
            let c = match idx {
                134 => WHITE,
                135 => YELLOW,
                136 => ORANGE,
                137 => CYAN,
                _ => PINK,
            };
            s.draw_mini_text(1, 1, label, c);
        }
        // BlackBox (50x16)
        145 => {
            s.fill_rect(0, 0, w, h, BLACK);
        }
        // Rub (14x5), End (14x5)
        146 | 147 => {
            s.fill_rect(0, 0, w, h, GRAY);
            s.hline(0, w - 1, 0, WHITE);
            s.hline(0, w - 1, h - 1, DARK_GRAY);
        }
        _ => {}
    }
}

// ============================================================================
// Kong detailed 1x pixel-art sprites
// ============================================================================
fn kong_palette(ch: u8, fur: Rgba, hi: Rgba, dark: Rgba) -> Option<Rgba> {
    Some(match ch {
        b'F' => fur,
        b'H' => hi,
        b'D' => dark,
        b'S' => SKIN,
        b'T' => TAN_SHADOW,
        b'W' => WHITE,
        b'K' => INK,
        b'P' => PINK,
        b'G' => GOLD,
        b'Y' => YELLOW,
        b'C' => CYAN,
        _ => return None,
    })
}

#[rustfmt::skip]
const KONG_FROWNY: [&str; 32] = [
    "...............HHHHHHHHHH...............",
    ".............HHFFFFFFFFFFHH.............",
    "...........HHFFFFFFFFFFFFFFHH...........",
    "..........HFFFDDDDDDDDDDDDFFFH..........",
    ".........HFFDSSSSSSSSSSSSSSDFFH.........",
    "........HFFSSWWKSWWSSSWKWWSSFFH.........",
    ".......HFFDSSWWKSWWSSSWKWWSSDFFH........",
    ".......HFFDSSSSSSSSSSSSSSSSSDFFH........",
    "........HFDSSKKKKKKKKKKKKKKSSDFH........",
    ".........HDSSSSSSSSSSSSSSSSSSDH.........",
    "......HHHHFDTTTTTTTTTTTTTTTTDFHHHH......",
    "....HHFFFFFFFDDDDSSSSSSDDDDFFFFFFFHH....",
    "...HFFFFFFFFFFHSSSSSSSSSSHFFFFFFFFFFH...",
    "..HFFFFFFFFFHHSTTTTTTTTTTSHHFFFFFFFFFH..",
    "..HFFFFFFFFHFFSTTTTTTTTTTSFFHFFFFFFFFH..",
    ".HFFFFFFFFHFFFSTTTTTTTTTTSFFFHFFFFFFFFH.",
    ".HFFFFFFFFHFFFSTTTTTTTTTTSFFFHFFFFFFFFH.",
    ".HFFFFFFFHFFFFFSSSSSSSSSSFHHHHFFFFFFFFH.",
    ".HFFFFFFFHFFFFFFDDDDDDDDDFFFFFHFFFFFFFH.",
    "..HFFFFFHFFFFFFFFFFFFFFFFFFFFFFHFFFFFH..",
    "..HFFFFH..HFFFFFFFFFFFFFFFFFFH..HFFFFH..",
    ".SSTTTTS..HFFFFFFFDDDDFFFFFFFH..STTTTSS.",
    ".STTTTSS..HFFFFFFH....HFFFFFFH..SSTTTTS.",
    ".SSTKKS...HFFFFFH......HFFFFFH...SKKTSS.",
    "..........HFFFFH........HFFFFH..........",
    ".........HFFFFFH........HFFFFFH.........",
    "........HFFFFFH..........HFFFFFH........",
    ".......SSTTTTTSS........SSTTTTTSS.......",
    "......SSTTTTTTTSS......SSTTTTTTTSS......",
    "......SKKSKKKSKKS......SKKSKKKSKKS......",
    "........................................",
    "........................................",
];

#[rustfmt::skip]
const KONG_BEAT_CHEST: [&str; 32] = [
    "..................HHHHHHHHHH..................",
    "................HHFFFFFFFFFFHH................",
    "..............HHFFFFFFFFFFFFFFHH..............",
    ".............HFFFDDDDDDDDDDDDFFFH.............",
    "............HFFDSSSSSSSSSSSSSSDFFH............",
    "...........HFFSSWWKSSWWSSSWKWSSFFH............",
    "..........HFFDSSSSSSSSSSSSSSSSSSDFFH..........",
    "..........HFFDSSKKKKKKKKKKKKKKSSDFFH..........",
    "...........HFDSSWWWWWWWWWWWWWWSSDFH...........",
    "............HDSSKKKKKKWWKKKKKKSSDH............",
    "........HHHHHFDSSSSSSSSSSSSSSSSDFHHHHH........",
    "......HHFFFFFFFDDDDSSSSSSSSDDDDFFFFFFFHH......",
    "....HFFFFFFFFFFHSSSSSTTTTSSSSSHFFFFFFFFFFH....",
    "...HFFFFFFFFFHHSTTTTTTTTTTTTTTSHHFFFFFFFFFH...",
    "..HFFFFFFFFHHFFSTTTTTTTTTTTTTTSFFHHFFFFFFFFH..",
    ".HFFFFFFFFHFFFFSTTTTTTTTTTTTTTSFFFFHFFFFFFFFH.",
    ".HFFFFFFFH..FFFSTTTTTTTTTTTTTTSFFF..HFFFFFFFH.",
    ".HFFFFFFH...SSSSSTTTTTTTTTTTTSSSSS...HFFFFFFH.",
    ".HFFFFFH...STTTSSDDDDDDDDDDDDSSTTTS...HFFFFFH.",
    "..HFFFFH...STTTSFFFFFFFFFFFFFSSTTTS...HFFFFH..",
    "..SSTTTS...SSSSFFFFFFFFFFFFFFFFSSSS...STTTSS..",
    "...SKKS....HFFFFFFFDDDDDDDDFFFFFFFH....SKKS...",
    "...........HFFFFFFH........HFFFFFFH...........",
    "..........HFFFFFFH..........HFFFFFFH..........",
    ".........HFFFFFFH............HFFFFFFH.........",
    "........HFFFFFFH..............HFFFFFFH........",
    ".......HFFFFFFH................HFFFFFFH.......",
    "......SSTTTTTSS................SSTTTTTSS......",
    ".....SSTTTTTTTSS..............SSTTTTTTTSS.....",
    ".....SKKSKKKSKKS..............SKKSKKKSKKS.....",
    "..............................................",
    "..............................................",
];

#[rustfmt::skip]
const KONG_SMILEY: [&str; 32] = [
    "SSTTTS.........HHHHHHHHHH.........STTTSS",
    "STTTTS.......HHFFFFFFFFFFHH.......STTTTS",
    "FFFFFH.....HHFFFFFFFFFFFFFFHH.....HFFFFF",
    "FFFFFH....HFFFDDDDDDDDDDDDFFFH....HFFFFF",
    "FFFFFFH..HFFDSSSSSSSSSSSSSSDFFH..HFFFFFF",
    ".FFFFFFHHFFSSWWKSWWSSSWKWWSSFFHHFFFFFFF.",
    ".FFFFFFFHFFDSSWWKSWWSSSWKWWSSDFFHFFFFFF.",
    "..FFFFFFHFFDSSSSSSSSSSSSSSSSSDFFHFFFFF..",
    "...FFFFFFHFDSSWWWWWWWWWWWWWWSSDFHFFFF...",
    "....FFFFFFHDSSKKKKKKKKKKKKKKSSDHFFF.....",
    ".....FFFFFFFDSSSSSSSSSSSSSSSSSDFFFF.....",
    "......FFFFFFFDDDDSSSSSSSSDDDDFFFFF......",
    ".......HHFFFFFFFHSSSSSSSSSSHFFFFHH......",
    ".........HFFFFFFSTTTTTTTTTTSFFFFH.......",
    "..........HFFFFFSTTTTTTTTTTSFFFH........",
    "..........HFFFFFSTTTTTTTTTTSFFFH........",
    "...........HFFFFSSSSSSSSSSSSFFFH........",
    "...........HFFFFFFDDDDDDDDDFFFFH........",
    "...........HFFFFFFFFFFFFFFFFFFFH........",
    "...........HFFFFFFFFDDDDFFFFFFFH........",
    "..........HFFFFFFFH......HFFFFFFH.......",
    ".........HFFFFFFFH........HFFFFFFH......",
    "........HFFFFFFFH..........HFFFFFFH.....",
    ".......HFFFFFFFH............HFFFFFFH....",
    ".......HFFFFFFH..............HFFFFFFH...",
    "......HFFFFFFH................HFFFFFFH..",
    ".....SSTTTTTSS................SSTTTTTSS.",
    "....SSTTTTTTTSS..............SSTTTTTTTSS",
    "....SKKSKKKSKKS..............SKKSKKKSKKS",
    "........................................",
    "........................................",
    "........................................",
];

fn paint_kong_sprite(s: &mut SubCanvas<'_>, idx: usize) {
    let w = s.w;
    let h = s.h;
    let is_gold = idx == 123;
    let (fur, hi, dark) = if is_gold {
        (TAN, YELLOW, BROWN)
    } else {
        (BROWN, BRIGHT_RED, DARK_BROWN)
    };
    let map = |ch| kong_palette(ch, fur, hi, dark);
    let cx = w as f32 * 0.5;

    match idx {
        112 => s.draw_ascii(0, 0, &KONG_FROWNY, map),
        113 | 123 => s.draw_ascii(0, 0, &KONG_BEAT_CHEST, map),
        114 => s.draw_ascii(0, 0, &KONG_SMILEY, map),
        115 => {
            // KongWithBarrel (40x32)
            s.draw_ascii(0, 0, &KONG_FROWNY, map);
            // Barrel held prominently across torso
            s.fill_rect(12, 13, 16, 12, TAN);
            s.hline(12, 27, 13, YELLOW);
            s.hline(12, 27, 16, BROWN);
            s.hline(12, 27, 21, BROWN);
            s.hline(12, 27, 24, DARK_BROWN);
            s.vline(12, 13, 24, DARK_BROWN);
            s.vline(27, 13, 24, DARK_BROWN);
            s.fill_rect(8, 15, 4, 8, SKIN);
            s.fill_rect(28, 15, 4, 8, SKIN);
        }
        116 => {
            // KongRolling (43x32) - pushing barrel to right
            s.draw_ascii(1, 0, &KONG_FROWNY, map);
            s.fill_rect(29, 13, 13, 8, fur);
            s.fill_rect(37, 14, 5, 6, SKIN);
        }
        117 | 118 | 119 => {
            // Climbing back/side Kong & carrying Pauline
            s.fill_ellipse(cx, 18.0, 11.5, 10.5, fur);
            s.fill_ellipse(cx, 17.0, 9.0, 7.5, dark);
            s.fill_ellipse(cx, 8.0, 7.5, 6.0, fur);
            s.fill_ellipse(cx, 6.0, 5.5, 3.5, hi);
            s.fill_rect(2, 5, 6, 12, fur);
            s.fill_rect(2, 2, 5, 4, SKIN);
            s.fill_rect(w - 8, 9, 6, 12, fur);
            s.fill_rect(w - 7, 20, 5, 4, SKIN);
            s.fill_rect(6, h - 7, 7, 6, SKIN);
            s.fill_rect(w - 13, h - 7, 7, 6, SKIN);
            if idx != 117 {
                // Pauline held over shoulder
                s.fill_rect(w - 12, 0, 7, 4, GOLD);
                s.fill_rect(w - 11, 3, 5, 3, SKIN);
                s.fill_rect(w - 13, 5, 10, 8, PINK);
                s.hline(w - 13, w - 4, 12, WHITE);
            }
        }
        120..=122 => {
            // KongStun0..2 (40x38) — tumbling upside down + orbiting stars
            let phase = (idx - 120) as i32;
            s.fill_ellipse(cx, 18.0, 13.5, 11.0, fur);
            s.fill_ellipse(cx, 18.0, 8.5, 6.5, TAN_SHADOW);
            s.fill_ellipse(cx, 27.0, 8.0, 6.0, fur);
            s.fill_rect(cx as i32 - 5, 25, 10, 6, SKIN);
            // X eyes + open mouth
            s.set(cx as i32 - 3, 27, INK);
            s.set(cx as i32 + 2, 27, INK);
            s.hline(cx as i32 - 2, cx as i32 + 1, 29, INK);
            // Inverted legs kicked up
            s.fill_rect(7, 4, 7, 7, fur);
            s.fill_rect(7, 1, 7, 4, SKIN);
            s.fill_rect(w - 14, 4, 7, 7, fur);
            s.fill_rect(w - 14, 1, 7, 4, SKIN);
            // Orbiting stars
            let sx = 6 + phase * 10;
            let sx2 = w - 8 - phase * 9;
            s.fill_rect(sx, 2, 3, 1, YELLOW);
            s.fill_rect(sx + 1, 1, 1, 3, WHITE);
            s.fill_rect(sx2, 34, 3, 1, CYAN);
            s.fill_rect(sx2 + 1, 33, 1, 3, WHITE);
        }
        _ => {}
    }
}

// ============================================================================
// Full-Resolution 1px Beveled / Girder-Patterned Arcade Title Logo (200x40 / 174x40)
// ============================================================================
fn inside_stroke(ch: u8, u: f32, v: f32) -> bool {
    let t = 0.24f32;
    match ch {
        b'D' => {
            u < t
                || (v < t && u < 0.85)
                || (v > 1.0 - t && u < 0.85)
                || (u > 1.0 - t && v > 0.12 && v < 0.88)
        }
        b'O' => {
            (u < t && v > 0.1 && v < 0.9)
                || (u > 1.0 - t && v > 0.1 && v < 0.9)
                || (v < t && u > 0.1 && u < 0.9)
                || (v > 1.0 - t && u > 0.1 && u < 0.9)
        }
        b'N' => {
            u < t
                || u > 1.0 - t
                || ((v - u).abs() < 0.18 && u >= 0.14 && u <= 0.86)
        }
        b'K' => {
            let d_up = ((u - 0.22) - (0.52 - v)).abs();
            let d_dn = ((u - 0.22) - (v - 0.48)).abs();
            u < t || (u >= 0.20 && ((v <= 0.55 && d_up < 0.20) || (v >= 0.45 && d_dn < 0.20)))
        }
        b'E' => u < t || v < t || v > 1.0 - t || ((v - 0.5).abs() < t * 0.52 && u < 0.82),
        b'Y' => {
            (v <= 0.54 && (((u - 0.5 * v).abs() < 0.17) || (((1.0 - u) - 0.5 * v).abs() < 0.17)))
                || (v > 0.46 && (u - 0.5).abs() < t * 0.55)
        }
        b'G' => {
            (u < t && v > 0.1 && v < 0.9)
                || (v < t && u > 0.1 && u < 0.92)
                || (v > 1.0 - t && u > 0.1 && u < 0.92)
                || (u > 1.0 - t && v >= 0.46 && v < 0.9)
                || ((v - 0.52).abs() < t * 0.48 && u >= 0.48)
        }
        _ => false,
    }
}

fn draw_girder_word(
    s: &mut SubCanvas<'_>,
    word: &str,
    fg: Rgba,
    hi: Rgba,
    sh: Rgba,
    core: Rgba,
) {
    let count = word.len() as i32;
    let gap = 5i32;
    let char_w = ((s.w - 2 - (count - 1) * gap) / count).max(20);
    let char_h = s.h - 2;
    let total_w = count * char_w + (count - 1) * gap;
    let x_offset = (s.w - 2 - total_w).max(0) / 2;

    for (ci, ch) in word.bytes().enumerate() {
        let bx = x_offset + ci as i32 * (char_w + gap);
        // Pass 1: sharp 2px offset shadow
        for py in 0..char_h {
            let v = (py as f32 + 0.5) / char_h as f32;
            for px in 0..char_w {
                let u = (px as f32 + 0.5) / char_w as f32;
                if inside_stroke(ch, u, v) {
                    s.set(bx + px + 2, py + 2, sh);
                }
            }
        }
        // Pass 2: bright outer rim + recessed bolted girder core
        for py in 0..char_h {
            let v = (py as f32 + 0.5) / char_h as f32;
            for px in 0..char_w {
                let u = (px as f32 + 0.5) / char_w as f32;
                if !inside_stroke(ch, u, v) {
                    continue;
                }
                let up = py > 0 && inside_stroke(ch, u, (py as f32 - 0.5) / char_h as f32);
                let dn = py + 1 < char_h && inside_stroke(ch, u, (py as f32 + 1.5) / char_h as f32);
                let lf = px > 0 && inside_stroke(ch, (px as f32 - 0.5) / char_w as f32, v);
                let rt = px + 1 < char_w && inside_stroke(ch, (px as f32 + 1.5) / char_w as f32, v);

                let color = if !up || !lf {
                    hi
                } else if !dn || !rt {
                    fg
                } else {
                    // Interior girder lattice + dark circular bolt cutouts every 6px
                    let gx = px % 6;
                    let gy = py % 6;
                    let dx = gx as i32 - 3;
                    let dy = gy as i32 - 3;
                    if dx * dx + dy * dy <= 2 {
                        INK
                    } else if gy == 0 || gy == 5 {
                        fg
                    } else {
                        core
                    }
                };
                s.set(bx + px, py, color);
            }
        }
    }
}

fn paint_title_sprite(s: &mut SubCanvas<'_>, idx: usize) {
    match idx {
        // BlueTitleDonkey (200x40), BlueTitleKong (174x40)
        139 => draw_girder_word(s, "DONKEY", BLUE, CYAN, DARK_BLUE, DARK_BLUE),
        140 => draw_girder_word(s, "KONG", BLUE, CYAN, DARK_BLUE, DARK_BLUE),
        // RedTitleDonkey (200x40), RedTitleKong (174x40)
        141 => draw_girder_word(s, "DONKEY", RED, BRIGHT_RED, DARK_RED, DARK_RED),
        142 => draw_girder_word(s, "KONG", RED, BRIGHT_RED, DARK_RED, DARK_RED),
        // CyanCopy (9x8), GoldCopy (9x8)
        143 | 144 => {
            let c = if idx == 143 { CYAN } else { GOLD };
            s.hline(2, 6, 0, c);
            s.hline(2, 6, 7, c);
            s.vline(0, 2, 5, c);
            s.vline(8, 2, 5, c);
            s.set(1, 1, c);
            s.set(7, 1, c);
            s.set(1, 6, c);
            s.set(7, 6, c);
            s.set(3, 2, c);
            s.set(4, 2, c);
            s.set(5, 2, c);
            s.set(3, 3, c);
            s.set(3, 4, c);
            s.set(3, 5, c);
            s.set(4, 5, c);
            s.set(5, 5, c);
        }
        _ => {}
    }
}

// ============================================================================
// Bold Arcade 8x8 pixel bitmap font (printable ASCII 32..=126)
// Heavy 2px-wide vertical stems inspired by classic arcade bitmap fonts.
// ============================================================================
#[rustfmt::skip]
const FONT_8X8: [[u8; 8]; 95] = [
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00], // 32 ' '
    [0x18, 0x18, 0x18, 0x18, 0x00, 0x18, 0x18, 0x00], // 33 '!'
    [0x24, 0x36, 0x36, 0x00, 0x00, 0x00, 0x00, 0x00], // 34 '"'
    [0x6C, 0xFE, 0x6C, 0x6C, 0xFE, 0x6C, 0x6C, 0x00], // 35 '#'
    [0x18, 0x7E, 0xD8, 0x7C, 0x1E, 0xFC, 0x18, 0x00], // 36 '$'
    [0xCE, 0xCC, 0x18, 0x30, 0x66, 0xCE, 0x00, 0x00], // 37 '%'
    [0x38, 0x6C, 0x38, 0x76, 0xDC, 0xCC, 0x76, 0x00], // 38 '&'
    [0x18, 0x18, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00], // 39 '\''
    [0x1C, 0x38, 0x70, 0x70, 0x70, 0x38, 0x1C, 0x00], // 40 '('
    [0x70, 0x38, 0x1C, 0x1C, 0x1C, 0x38, 0x70, 0x00], // 41 ')'
    [0x00, 0x6C, 0x38, 0xFE, 0x38, 0x6C, 0x00, 0x00], // 42 '*'
    [0x00, 0x18, 0x18, 0x7E, 0x18, 0x18, 0x00, 0x00], // 43 '+'
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x30, 0x30, 0x10], // 44 ','
    [0x00, 0x00, 0x00, 0x7E, 0x00, 0x00, 0x00, 0x00], // 45 '-'
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x30, 0x30, 0x00], // 46 '.'
    [0x06, 0x0E, 0x1C, 0x38, 0x70, 0xE0, 0xC0, 0x00], // 47 '/'
    [0x1C, 0x26, 0x63, 0x63, 0x63, 0x32, 0x1C, 0x00], // 48 '0'
    [0x0C, 0x1C, 0x0C, 0x0C, 0x0C, 0x0C, 0x3F, 0x00], // 49 '1'
    [0x3E, 0x63, 0x07, 0x1E, 0x3C, 0x70, 0x7F, 0x00], // 50 '2'
    [0x3F, 0x06, 0x0C, 0x1E, 0x03, 0x63, 0x3E, 0x00], // 51 '3'
    [0x0E, 0x1E, 0x36, 0x66, 0x7F, 0x06, 0x06, 0x00], // 52 '4'
    [0x7E, 0x60, 0x7E, 0x03, 0x03, 0x63, 0x3E, 0x00], // 53 '5'
    [0x1E, 0x30, 0x60, 0x7E, 0x63, 0x63, 0x3E, 0x00], // 54 '6'
    [0x7F, 0x63, 0x06, 0x0C, 0x18, 0x18, 0x18, 0x00], // 55 '7'
    [0x3C, 0x62, 0x72, 0x3C, 0x4F, 0x43, 0x3E, 0x00], // 56 '8'
    [0x3E, 0x63, 0x63, 0x3F, 0x03, 0x06, 0x3C, 0x00], // 57 '9'
    [0x00, 0x00, 0x10, 0x00, 0x10, 0x00, 0x00, 0x00], // 58 ':'
    [0x00, 0x38, 0x38, 0x00, 0x38, 0x38, 0x70, 0x00], // 59 ';'
    [0x0C, 0x18, 0x30, 0x20, 0x30, 0x18, 0x0C, 0x00], // 60 '<'
    [0x00, 0x00, 0x7E, 0x00, 0x7E, 0x00, 0x00, 0x00], // 61 '='
    [0x30, 0x18, 0x0C, 0x04, 0x0C, 0x18, 0x30, 0x00], // 62 '>'
    [0x3C, 0x42, 0x02, 0x0C, 0x10, 0x00, 0x10, 0x00], // 63 '?'
    [0x7C, 0xC6, 0xDE, 0xDE, 0xDC, 0xC0, 0x7C, 0x00], // 64 '@'
    [0x1C, 0x36, 0x63, 0x63, 0x7F, 0x63, 0x63, 0x00], // 65 'A'
    [0x7E, 0x63, 0x63, 0x7E, 0x63, 0x63, 0x7E, 0x00], // 66 'B'
    [0x1E, 0x33, 0x60, 0x60, 0x60, 0x33, 0x1E, 0x00], // 67 'C'
    [0x7C, 0x66, 0x63, 0x63, 0x63, 0x66, 0x7C, 0x00], // 68 'D'
    [0x3F, 0x30, 0x30, 0x3E, 0x30, 0x30, 0x3F, 0x00], // 69 'E'
    [0x7F, 0x60, 0x60, 0x7E, 0x60, 0x60, 0x60, 0x00], // 70 'F'
    [0x1F, 0x30, 0x60, 0x67, 0x63, 0x33, 0x1F, 0x00], // 71 'G'
    [0x63, 0x63, 0x63, 0x7F, 0x63, 0x63, 0x63, 0x00], // 72 'H'
    [0x3F, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x3F, 0x00], // 73 'I'
    [0x03, 0x03, 0x03, 0x03, 0x03, 0x63, 0x3E, 0x00], // 74 'J'
    [0x63, 0x66, 0x6C, 0x78, 0x7C, 0x6E, 0x67, 0x00], // 75 'K'
    [0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x3F, 0x00], // 76 'L'
    [0x63, 0x77, 0x7F, 0x7F, 0x6B, 0x63, 0x63, 0x00], // 77 'M'
    [0x63, 0x73, 0x7B, 0x7F, 0x6F, 0x67, 0x63, 0x00], // 78 'N'
    [0x3E, 0x63, 0x63, 0x63, 0x63, 0x63, 0x3E, 0x00], // 79 'O'
    [0x7E, 0x63, 0x63, 0x63, 0x7E, 0x60, 0x60, 0x00], // 80 'P'
    [0x3E, 0x63, 0x63, 0x63, 0x6F, 0x66, 0x3D, 0x00], // 81 'Q'
    [0x7E, 0x63, 0x63, 0x67, 0x7C, 0x6E, 0x67, 0x00], // 82 'R'
    [0x3C, 0x66, 0x60, 0x3E, 0x03, 0x63, 0x3E, 0x00], // 83 'S'
    [0x3F, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x00], // 84 'T'
    [0x63, 0x63, 0x63, 0x63, 0x63, 0x63, 0x3E, 0x00], // 85 'U'
    [0x63, 0x63, 0x63, 0x77, 0x3E, 0x1C, 0x08, 0x00], // 86 'V'
    [0x63, 0x63, 0x6B, 0x7F, 0x7F, 0x36, 0x22, 0x00], // 87 'W'
    [0x63, 0x77, 0x3E, 0x1C, 0x3E, 0x77, 0x63, 0x00], // 88 'X'
    [0x33, 0x33, 0x12, 0x1E, 0x0C, 0x0C, 0x0C, 0x00], // 89 'Y'
    [0x7F, 0x07, 0x0E, 0x1C, 0x38, 0x70, 0x7F, 0x00], // 90 'Z'
    [0x78, 0x78, 0x60, 0x60, 0x60, 0x78, 0x78, 0x00], // 91 '['
    [0xC0, 0xE0, 0x70, 0x38, 0x1C, 0x0E, 0x06, 0x00], // 92 '\\'
    [0x3C, 0x3C, 0x0C, 0x0C, 0x0C, 0x3C, 0x3C, 0x00], // 93 ']'
    [0x38, 0x6C, 0xC6, 0x00, 0x00, 0x00, 0x00, 0x00], // 94 '^'
    [0x00, 0x00, 0x00, 0x00, 0x00, 0xFE, 0xFE, 0x00], // 95 '_'
    [0x60, 0x30, 0x18, 0x00, 0x00, 0x00, 0x00, 0x00], // 96 '`'
    [0x00, 0x00, 0x78, 0x0C, 0x7C, 0xCC, 0x7E, 0x00], // 97 'a'
    [0xC0, 0xC0, 0xF8, 0xCC, 0xCC, 0xCC, 0xF8, 0x00], // 98 'b'
    [0x00, 0x00, 0x7C, 0xC0, 0xC0, 0xCC, 0x7C, 0x00], // 99 'c'
    [0x0C, 0x0C, 0x7C, 0xCC, 0xCC, 0xCC, 0x7C, 0x00], // 100 'd'
    [0x00, 0x00, 0x7C, 0xCC, 0xFC, 0xC0, 0x7C, 0x00], // 101 'e'
    [0x3C, 0x60, 0xFC, 0x60, 0x60, 0x60, 0x60, 0x00], // 102 'f'
    [0x00, 0x00, 0x7C, 0xCC, 0x7C, 0x0C, 0x78, 0x00], // 103 'g'
    [0xC0, 0xC0, 0xF8, 0xCC, 0xCC, 0xCC, 0xCC, 0x00], // 104 'h'
    [0x38, 0x00, 0x78, 0x38, 0x38, 0x38, 0x7C, 0x00], // 105 'i'
    [0x1C, 0x00, 0x3C, 0x1C, 0x1C, 0xDC, 0x78, 0x00], // 106 'j'
    [0xC0, 0xC0, 0xCC, 0xD8, 0xF0, 0xD8, 0xCC, 0x00], // 107 'k'
    [0x70, 0x30, 0x30, 0x30, 0x30, 0x30, 0x7C, 0x00], // 108 'l'
    [0x00, 0x00, 0x76, 0x49, 0x49, 0x49, 0x49, 0x00], // 109 'm'
    [0x00, 0x00, 0xF8, 0xCC, 0xCC, 0xCC, 0xCC, 0x00], // 110 'n'
    [0x00, 0x00, 0x7C, 0xC6, 0xC6, 0xC6, 0x7C, 0x00], // 111 'o'
    [0x00, 0x00, 0xF8, 0xCC, 0xF8, 0xC0, 0xC0, 0x00], // 112 'p'
    [0x00, 0x00, 0x7C, 0xCC, 0x7C, 0x0C, 0x0C, 0x00], // 113 'q'
    [0x00, 0x00, 0xDC, 0xE6, 0xC0, 0xC0, 0xC0, 0x00], // 114 'r'
    [0x00, 0x00, 0x7C, 0xC0, 0x78, 0x0C, 0xF8, 0x00], // 115 's'
    [0x60, 0x60, 0xF8, 0x60, 0x60, 0x66, 0x3C, 0x00], // 116 't'
    [0x00, 0x00, 0xCC, 0xCC, 0xCC, 0xCC, 0x7E, 0x00], // 117 'u'
    [0x00, 0x00, 0xCC, 0xCC, 0xCC, 0x78, 0x30, 0x00], // 118 'v'
    [0x00, 0x00, 0xC6, 0xC6, 0xD6, 0xFE, 0x6C, 0x00], // 119 'w'
    [0x00, 0x00, 0xCC, 0x78, 0x30, 0x78, 0xCC, 0x00], // 120 'x'
    [0x00, 0x00, 0xCC, 0xCC, 0x7C, 0x0C, 0x78, 0x00], // 121 'y'
    [0x00, 0x00, 0xFC, 0x1C, 0x38, 0x70, 0xFC, 0x00], // 122 'z'
    [0x3C, 0x60, 0x60, 0xE0, 0x60, 0x60, 0x3C, 0x00], // 123 '{'
    [0x30, 0x30, 0x30, 0x00, 0x30, 0x30, 0x30, 0x00], // 124 '|'
    [0xF0, 0x18, 0x18, 0x1C, 0x18, 0x18, 0xF0, 0x00], // 125 '}'
    [0x76, 0xDC, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00], // 126 '~'
];

pub fn fallback_font_glyph(code: u8) -> &'static [u8; 8] {
    let idx = (code.saturating_sub(32) as usize).min(FONT_8X8.len() - 1);
    &FONT_8X8[idx]
}

// ============================================================================
// Procedural 16-bit mono 44100 Hz WAV chiptune / SFX synthesizer
// ============================================================================
const FALLBACK_SAMPLE_RATE: u32 = 44100;

#[derive(Clone, Copy)]
enum Wave {
    Square,
    Triangle,
    Sine,
    Noise,
}

fn osc(wave: Wave, phase: f32, noise_state: &mut u32) -> f32 {
    match wave {
        Wave::Square => {
            if phase.fract() < 0.5 {
                1.0
            } else {
                -1.0
            }
        }
        Wave::Triangle => {
            let f = phase.fract();
            if f < 0.25 {
                f * 4.0
            } else if f < 0.75 {
                2.0 - f * 4.0
            } else {
                f * 4.0 - 4.0
            }
        }
        Wave::Sine => (phase * std::f32::consts::TAU).sin(),
        Wave::Noise => {
            let mut x = *noise_state;
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            *noise_state = x;
            ((x & 0xFFFF) as f32 / 32768.0) - 1.0
        }
    }
}

fn encode_wav(samples: &[f32]) -> Vec<u8> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: FALLBACK_SAMPLE_RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut cursor = Cursor::new(Vec::new());
    {
        let mut writer = hound::WavWriter::new(&mut cursor, spec).expect("wav writer");
        for &s in samples {
            let q = (s.clamp(-1.0, 1.0) * i16::MAX as f32).round() as i16;
            writer.write_sample(q).expect("write wav sample");
        }
        writer.finalize().expect("finalize wav");
    }
    cursor.into_inner()
}

fn render_sweep(dur_s: f32, f0: f32, f1: f32, wave: Wave, gain: f32) -> Vec<f32> {
    let n = ((dur_s * FALLBACK_SAMPLE_RATE as f32).round() as usize).max(1);
    let mut out = Vec::with_capacity(n);
    let mut phase = 0.0f32;
    let mut noise = 0xACE1_u32;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let freq = f0 + (f1 - f0) * t;
        phase += freq / FALLBACK_SAMPLE_RATE as f32;
        let fade_in = (i as f32 / 128.0).min(1.0);
        let fade_out = ((n - 1 - i) as f32 / 256.0).min(1.0);
        let env = fade_in * fade_out;
        out.push(osc(wave, phase, &mut noise) * gain * env);
    }
    out
}

fn render_notes(notes: &[(f32, f32)], wave: Wave, gain: f32) -> Vec<f32> {
    let mut out = Vec::new();
    let mut noise = 0x5EED_u32;
    for &(freq, dur_s) in notes {
        let n = ((dur_s * FALLBACK_SAMPLE_RATE as f32).round() as usize).max(1);
        let mut phase = 0.0f32;
        for i in 0..n {
            if freq <= 0.0 {
                out.push(0.0);
                continue;
            }
            phase += freq / FALLBACK_SAMPLE_RATE as f32;
            let fade_in = (i as f32 / 96.0).min(1.0);
            let fade_out = ((n - 1 - i) as f32 / 240.0).min(1.0);
            out.push(osc(wave, phase, &mut noise) * gain * fade_in * fade_out);
        }
    }
    out
}

pub fn synthesize_fallback_wav(snd: SoundId) -> Vec<u8> {
    let samples = match snd {
        SoundId::Music1 => render_notes(
            &[
                (146.83, 0.16),
                (0.0, 0.08),
                (146.83, 0.16),
                (174.61, 0.16),
                (196.00, 0.24),
                (174.61, 0.16),
                (146.83, 0.16),
                (130.81, 0.16),
                (146.83, 0.24),
                (0.0, 0.16),
            ],
            Wave::Triangle,
            0.22,
        ),
        SoundId::Music2 => render_notes(
            &[
                (164.81, 0.14),
                (196.00, 0.14),
                (220.00, 0.14),
                (196.00, 0.14),
                (164.81, 0.14),
                (146.83, 0.14),
                (164.81, 0.14),
                (130.81, 0.14),
            ],
            Wave::Triangle,
            0.22,
        ),
        SoundId::MusicHammer => render_notes(
            &[
                (392.00, 0.09),
                (493.88, 0.09),
                (587.33, 0.09),
                (493.88, 0.09),
                (392.00, 0.09),
                (587.33, 0.09),
                (659.25, 0.12),
                (587.33, 0.09),
            ],
            Wave::Square,
            0.16,
        ),
        SoundId::Death => render_notes(
            &[
                (440.0, 0.12),
                (415.3, 0.12),
                (392.0, 0.12),
                (349.2, 0.12),
                (293.7, 0.16),
                (196.0, 0.35),
            ],
            Wave::Square,
            0.20,
        ),
        SoundId::Smash => render_sweep(0.28, 320.0, 75.0, Wave::Noise, 0.26),
        SoundId::HowHigh => render_notes(
            &[
                (196.00, 0.22),
                (0.0, 0.06),
                (233.08, 0.22),
                (0.0, 0.06),
                (261.63, 0.45),
            ],
            Wave::Square,
            0.20,
        ),
        SoundId::Intro => render_notes(
            &[
                (261.63, 0.15),
                (329.63, 0.15),
                (392.00, 0.15),
                (523.25, 0.28),
                (392.00, 0.15),
                (523.25, 0.45),
            ],
            Wave::Square,
            0.18,
        ),
        SoundId::Jump => render_sweep(0.18, 250.0, 620.0, Wave::Square, 0.18),
        SoundId::Score => render_notes(&[(784.0, 0.08), (1174.7, 0.14)], Wave::Square, 0.18),
        SoundId::Run => {
            let mut s = render_sweep(0.035, 220.0, 130.0, Wave::Triangle, 0.22);
            s.resize((0.11 * FALLBACK_SAMPLE_RATE as f32) as usize, 0.0);
            s
        }
        SoundId::Fall => render_sweep(0.40, 820.0, 190.0, Wave::Sine, 0.22),
        SoundId::Win1 => render_notes(
            &[
                (392.00, 0.12),
                (440.00, 0.12),
                (493.88, 0.12),
                (523.25, 0.24),
                (659.25, 0.36),
            ],
            Wave::Square,
            0.18,
        ),
        SoundId::Win2 => render_notes(
            &[
                (523.25, 0.14),
                (659.25, 0.14),
                (783.99, 0.14),
                (1046.50, 0.30),
                (783.99, 0.14),
                (1046.50, 0.45),
            ],
            Wave::Square,
            0.18,
        ),
        SoundId::LevelWin => render_notes(
            &[(440.0, 0.10), (554.37, 0.10), (659.25, 0.10), (880.0, 0.30)],
            Wave::Square,
            0.18,
        ),
        SoundId::SpringBounce => render_sweep(0.22, 220.0, 720.0, Wave::Sine, 0.24),
        SoundId::SpringFall => render_sweep(0.32, 680.0, 180.0, Wave::Sine, 0.22),
        SoundId::OilLight => render_sweep(0.32, 160.0, 560.0, Wave::Noise, 0.22),
        SoundId::Boot => render_notes(
            &[(523.25, 0.07), (659.25, 0.07), (783.99, 0.07), (1046.5, 0.18)],
            Wave::Square,
            0.18,
        ),
        SoundId::Countdown => render_notes(
            &[(330.0, 0.08), (0.0, 0.05), (330.0, 0.08), (0.0, 0.18)],
            Wave::Square,
            0.20,
        ),
        SoundId::Count => Vec::new(),
    };
    encode_wav(&samples)
}

pub fn export_fallback_wavs_to(dir: &Path) -> std::io::Result<usize> {
    fs::create_dir_all(dir)?;
    let mut written = 0usize;
    for (snd, filename) in SoundId::ALL.into_iter().zip(SND_FILENAMES.into_iter()) {
        let wav = synthesize_fallback_wav(snd);
        fs::write(dir.join(filename), wav)?;
        written += 1;
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::sounds::resample_wav_bytes;

    #[test]
    fn fallback_sprite_sheets_cover_all_sprites_in_bounds() {
        let sheets: Vec<(u16, u16, Vec<u8>)> = [
            SpriteSheetId::JumpMan,
            SpriteSheetId::World,
            SpriteSheetId::Kong,
            SpriteSheetId::Title,
        ]
        .into_iter()
        .map(build_fallback_sheet)
        .collect();

        for (sid_idx, meta) in SPRITES.iter().enumerate() {
            let (sw, sh, pixels) = &sheets[meta.ssid as usize];
            assert_eq!(pixels.len(), (*sw as usize) * (*sh as usize) * 4);
            let x0 = meta.clip.x as usize;
            let y0 = meta.clip.y as usize;
            let cw = meta.clip.w as usize;
            let ch = meta.clip.h as usize;
            assert!(
                x0 + cw <= *sw as usize && y0 + ch <= *sh as usize,
                "sprite {sid_idx} clip {:?} exceeds sheet {}x{}",
                meta.clip,
                sw,
                sh
            );

            let mut opaque_count = 0usize;
            for y in y0..y0 + ch {
                for x in x0..x0 + cw {
                    let a = pixels[(y * (*sw as usize) + x) * 4 + 3];
                    if a > 0 {
                        opaque_count += 1;
                    }
                }
            }
            assert!(
                opaque_count > 0,
                "sprite {sid_idx} ({:?}) rendered zero opaque pixels",
                meta.ssid
            );
        }
    }

    #[test]
    fn fallback_font_has_ascii_printable_glyphs() {
        assert_eq!(fallback_font_glyph(b' '), &[0u8; 8]);
        for code in 33u8..=126u8 {
            let glyph = fallback_font_glyph(code);
            let lit: u32 = glyph.iter().map(|b| b.count_ones()).sum();
            assert!(lit > 0, "ASCII {code} ({}) has empty glyph", code as char);
        }
    }

    #[test]
    fn fallback_sounds_are_valid_wavs_and_resample_cleanly() {
        for (idx, snd) in SoundId::ALL.into_iter().enumerate() {
            let wav = synthesize_fallback_wav(snd);
            let reader = hound::WavReader::new(Cursor::new(&wav)).expect("valid wav");
            assert!(reader.len() > 0, "sound {idx} produced zero samples");
            assert_eq!(reader.spec().sample_rate, FALLBACK_SAMPLE_RATE);
            assert!(
                resample_wav_bytes(&wav, 0.8).is_ok(),
                "sound {idx} failed 0.8x resample"
            );
        }
    }

    #[test]
    fn export_fallback_wavs_writes_all_19_valid_files() {
        let dir = std::env::temp_dir().join(format!("dk_wav_export_{}", std::process::id()));
        let count = export_fallback_wavs_to(&dir).expect("export wavs");
        assert_eq!(count, SoundId::COUNT);
        for name in SND_FILENAMES {
            let bytes = fs::read(dir.join(name)).expect("read exported wav");
            let reader = hound::WavReader::new(Cursor::new(&bytes)).expect("valid wav");
            assert!(reader.len() > 0);
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn loaders_read_or_fall_back_cleanly() {
        let sheets = crate::assets::sprites::load_sprite_sheets();
        assert_eq!(sheets.len(), SpriteSheetId::COUNT);
        let sounds = crate::assets::sounds::load_sound_bytes();
        assert_eq!(sounds.len(), SoundId::COUNT);
        for wav in &sounds {
            assert!(hound::WavReader::new(Cursor::new(wav)).is_ok());
        }
    }
}
