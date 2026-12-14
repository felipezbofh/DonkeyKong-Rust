use crate::assets::sprites::{draw_sprite, SpriteId};
use crate::backend::Renderer;
use crate::core::math::{lerp, Vec2f};

pub const FLIP_FRAME_X: u32 = 0b01;
pub const FLIP_FRAME_Y: u32 = 0b10;

/// Static frames don't move.
#[derive(Debug, Clone, Copy)]
pub struct StaticFrame {
    pub sid: SpriteId,
    pub t0_s: f32,
    pub t1_s: f32,
    pub p0_px: Vec2f,
    pub z_index: i32,
    pub flags: u32,
}

/// Moving frames lerp between p0 and p1 between t0 and t1.
#[derive(Debug, Clone, Copy)]
pub struct MovingFrame {
    pub sid: SpriteId,
    pub t0_s: f32,
    pub t1_s: f32,
    pub p0_px: Vec2f,
    pub z_index: i32,
    pub flags: u32,
    pub p1_px: Vec2f,
}

/// When building cutscenes it is expected that the frames are ordered by ascending `t0_s`.
#[derive(Debug, Clone, Copy)]
pub struct CutsceneFrames {
    pub static_frames: &'static [StaticFrame],
    pub moving_frames: &'static [MovingFrame],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CutsceneState {
    Playing,
    Done,
}

#[derive(Debug, Clone)]
struct MovingRunData {
    frame: &'static MovingFrame,
    p_px: Vec2f,
}

#[derive(Debug, Clone)]
pub struct Cutscene {
    cutscene_frames: Option<&'static CutsceneFrames>,
    rd_static_frames: Vec<&'static StaticFrame>,
    rd_moving_frames: Vec<MovingRunData>,
    next_static_frame: usize,
    next_moving_frame: usize,
    clock_s: f32,
    frames_done: usize,
    frame_count: usize,
    state: CutsceneState,
}

impl Default for Cutscene {
    fn default() -> Self {
        Self {
            cutscene_frames: None,
            rd_static_frames: Vec::new(),
            rd_moving_frames: Vec::new(),
            next_static_frame: 0,
            next_moving_frame: 0,
            clock_s: 0.0,
            frames_done: 0,
            frame_count: 0,
            state: CutsceneState::Done,
        }
    }
}

impl Cutscene {
    pub fn initialise(&mut self, frames: &'static CutsceneFrames) {
        self.cutscene_frames = Some(frames);
        self.rd_static_frames.clear();
        self.rd_moving_frames.clear();
        self.next_static_frame = 0;
        self.next_moving_frame = 0;
        self.clock_s = 0.0;
        self.frames_done = 0;
        self.frame_count = frames.static_frames.len() + frames.moving_frames.len();
        self.state = if self.frame_count > 0 {
            CutsceneState::Playing
        } else {
            CutsceneState::Done
        };
    }

    pub fn update(&mut self, dt_s: f32) {
        if self.state == CutsceneState::Done {
            return;
        }
        let Some(cf) = self.cutscene_frames else {
            return;
        };

        let time_s = self.clock_s + dt_s;

        // Remove expired static frames.
        let before_static = self.rd_static_frames.len();
        self.rd_static_frames.retain(|frame| time_s <= frame.t1_s);
        self.frames_done += before_static - self.rd_static_frames.len();

        // Remove expired moving frames.
        let before_moving = self.rd_moving_frames.len();
        self.rd_moving_frames.retain(|rd| time_s <= rd.frame.t1_s);
        self.frames_done += before_moving - self.rd_moving_frames.len();

        // Add static frames that have become due.
        let mut dirty_flag = false;
        while self.next_static_frame < cf.static_frames.len()
            && time_s > cf.static_frames[self.next_static_frame].t0_s
        {
            self.rd_static_frames
                .push(&cf.static_frames[self.next_static_frame]);
            self.next_static_frame += 1;
            dirty_flag = true;
        }
        if dirty_flag {
            self.rd_static_frames.sort_by_key(|f| f.z_index);
        }

        // Add moving frames that have become due.
        dirty_flag = false;
        while self.next_moving_frame < cf.moving_frames.len()
            && time_s > cf.moving_frames[self.next_moving_frame].t0_s
        {
            let frame = &cf.moving_frames[self.next_moving_frame];
            let t = (time_s - frame.t0_s) / (frame.t1_s - frame.t0_s);
            if t < 1.0 {
                let p_px = Vec2f::new(
                    lerp(frame.p0_px.x, frame.p1_px.x, t),
                    lerp(frame.p0_px.y, frame.p1_px.y, t),
                );
                self.rd_moving_frames.push(MovingRunData { frame, p_px });
                dirty_flag = true;
            } else {
                // Match C++ behavior where frames skipped past t1 count as done.
                self.frames_done += 1;
            }
            self.next_moving_frame += 1;
        }
        if dirty_flag {
            self.rd_moving_frames.sort_by_key(|rd| rd.frame.z_index);
        }

        // Integrate moving frames.
        for rd in &mut self.rd_moving_frames {
            let t = ((time_s - rd.frame.t0_s) / (rd.frame.t1_s - rd.frame.t0_s)).min(1.0);
            rd.p_px.x = lerp(rd.frame.p0_px.x, rd.frame.p1_px.x, t);
            rd.p_px.y = lerp(rd.frame.p0_px.y, rd.frame.p1_px.y, t);
        }

        if self.frames_done >= self.frame_count {
            self.state = CutsceneState::Done;
        }

        self.clock_s = time_s;
    }

    pub fn draw(&self, renderer: &mut dyn Renderer) {
        for frame in &self.rd_static_frames {
            draw_sprite(
                renderer,
                frame.sid,
                frame.p0_px,
                (frame.flags & FLIP_FRAME_X) != 0,
                (frame.flags & FLIP_FRAME_Y) != 0,
            );
        }
        for rd in &self.rd_moving_frames {
            let frame = rd.frame;
            draw_sprite(
                renderer,
                frame.sid,
                rd.p_px,
                (frame.flags & FLIP_FRAME_X) != 0,
                (frame.flags & FLIP_FRAME_Y) != 0,
            );
        }
    }

    pub fn is_done(&self) -> bool {
        self.state == CutsceneState::Done
    }
}
