use crate::assets::sprites::SpriteId;

pub const ANIM_FRAME_FLIP_X: u32 = 0b0001;
pub const ANIM_FRAME_FLIP_Y: u32 = 0b0010;
pub const ANIM_FRAME_HAMMER_UP: u32 = 0b0100;
pub const ANIM_FRAME_HAMMER_DOWN: u32 = 0b1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnimationFrame {
    pub sid: SpriteId,
    pub flags: u32,
}

#[derive(Debug, Clone)]
pub struct AnimationFrames {
    pub frames: &'static [AnimationFrame],
    pub frame_delta_s: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationPlayState {
    Playing,
    Done,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationMode {
    Loop,
    Once,
    ReverseLoop,
    ReverseOnce,
}

#[derive(Debug, Clone)]
pub struct Animation {
    frames: Option<&'static AnimationFrames>,
    state: AnimationPlayState,
    mode: AnimationMode,
    current_frame: usize,
    timer_s: f32,
}

impl Default for Animation {
    fn default() -> Self {
        Self {
            frames: None,
            state: AnimationPlayState::Done,
            mode: AnimationMode::Loop,
            current_frame: 0,
            timer_s: 0.0,
        }
    }
}

impl Animation {
    pub fn initialise(&mut self, frames: &'static AnimationFrames, mode: AnimationMode) {
        self.frames = Some(frames);
        self.mode = mode;
        self.reset();
    }

    pub fn initialise_loop(&mut self, frames: &'static AnimationFrames) {
        self.initialise(frames, AnimationMode::Loop);
    }

    pub fn reset(&mut self) {
        let frames = self.frames.expect("animation frames must be initialized");
        assert!(!frames.frames.is_empty());
        self.current_frame = match self.mode {
            AnimationMode::ReverseLoop | AnimationMode::ReverseOnce => frames.frames.len() - 1,
            AnimationMode::Loop | AnimationMode::Once => 0,
        };
        self.state = AnimationPlayState::Playing;
        self.timer_s = 0.0;
    }

    pub fn update(&mut self, dt_s: f32) {
        let frames = self.frames.expect("animation frames must be initialized");
        let size = frames.frames.len();
        assert!(size != 0);
        assert!(self.current_frame < size);
        if self.state == AnimationPlayState::Done {
            return;
        }
        self.timer_s += dt_s;
        let diff_s = self.timer_s - frames.frame_delta_s;
        if diff_s > 0.0 {
            self.timer_s = diff_s;
            match self.mode {
                AnimationMode::Loop => {
                    self.current_frame = (self.current_frame + 1) % size;
                }
                AnimationMode::Once => {
                    self.current_frame += 1;
                    if self.current_frame >= size {
                        self.state = AnimationPlayState::Done;
                        self.current_frame = size - 1;
                    }
                }
                AnimationMode::ReverseLoop => {
                    if self.current_frame == 0 {
                        self.current_frame = size - 1;
                    } else {
                        self.current_frame -= 1;
                    }
                }
                AnimationMode::ReverseOnce => {
                    if self.current_frame == 0 {
                        self.current_frame = 0;
                        self.state = AnimationPlayState::Done;
                    } else {
                        self.current_frame -= 1;
                    }
                }
            }
        }
    }

    pub fn get_current_frame(&self) -> AnimationFrame {
        let frames = self.frames.expect("animation frames must be initialized");
        assert!(!frames.frames.is_empty());
        frames.frames[self.current_frame]
    }

    pub fn is_done(&self) -> bool {
        self.state == AnimationPlayState::Done
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static FRAMES: AnimationFrames = AnimationFrames {
        frames: &[
            AnimationFrame {
                sid: SpriteId::MarioIdle,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::MarioRun0,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::MarioRun1,
                flags: 0,
            },
        ],
        frame_delta_s: 0.1,
    };

    #[test]
    fn reverse_loop_and_once_wrap_cleanly() {
        let mut anim = Animation::default();
        anim.initialise(&FRAMES, AnimationMode::ReverseLoop);
        assert_eq!(anim.get_current_frame().sid, SpriteId::MarioRun1);
        anim.update(0.11);
        assert_eq!(anim.get_current_frame().sid, SpriteId::MarioRun0);
        anim.update(0.11);
        assert_eq!(anim.get_current_frame().sid, SpriteId::MarioIdle);
        anim.update(0.11);
        assert_eq!(anim.get_current_frame().sid, SpriteId::MarioRun1);

        anim.initialise(&FRAMES, AnimationMode::ReverseOnce);
        anim.update(0.11);
        anim.update(0.11);
        anim.update(0.11);
        assert!(anim.is_done());
        assert_eq!(anim.get_current_frame().sid, SpriteId::MarioIdle);
    }
}
