use std::collections::{HashMap, VecDeque};
use std::fs;
use std::io::Cursor;

use quad_snd::{AudioContext, PlaySoundParams, Playback, Sound};

use crate::assets::fallback::synthesize_fallback_wav;
use crate::backend::Audio;
use crate::core::log::{log, LogLevel, FMT_BOLD, FMT_CLEAR};
use crate::core::paths::resolve_asset_path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum SoundId {
    Music1 = 0,
    Music2,
    MusicHammer,
    Death,
    Smash,
    HowHigh,
    Intro,
    Jump,
    Score,
    Run,
    Fall,
    Win1,
    Win2,
    LevelWin,
    SpringBounce,
    SpringFall,
    OilLight,
    Boot,
    Countdown,
    Count,
}

impl SoundId {
    pub const COUNT: usize = Self::Count as usize;
    pub const ALL: [Self; Self::COUNT] = [
        Self::Music1,
        Self::Music2,
        Self::MusicHammer,
        Self::Death,
        Self::Smash,
        Self::HowHigh,
        Self::Intro,
        Self::Jump,
        Self::Score,
        Self::Run,
        Self::Fall,
        Self::Win1,
        Self::Win2,
        Self::LevelWin,
        Self::SpringBounce,
        Self::SpringFall,
        Self::OilLight,
        Self::Boot,
        Self::Countdown,
    ];
}

pub const SND_FILENAMES: [&str; SoundId::COUNT] = [
    "music_1.wav",
    "music_2.wav",
    "music_hammer.wav",
    "death.wav",
    "smash.wav",
    "how_high.wav",
    "intro.wav",
    "jump.wav",
    "score.wav",
    "run.wav",
    "fall.wav",
    "win_1.wav",
    "win_2.wav",
    "win_level.wav",
    "spring_bounce.wav",
    "spring_fall.wav",
    "oil_light.wav",
    "boot.wav",
    "countdown.wav",
];

pub const SND_PATH: &str = "assets/sounds/";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SoundPlayId(pub u64);

pub fn load_sound_bytes() -> [Vec<u8>; SoundId::COUNT] {
    log(LogLevel::Info, "loading sounds");
    let mut raw_files = Vec::with_capacity(SoundId::COUNT);
    for (snd, filename) in SoundId::ALL.into_iter().zip(SND_FILENAMES.into_iter()) {
        log(
            LogLevel::Info,
            &format!("loading sound '{FMT_BOLD}{filename}{FMT_CLEAR}'."),
        );
        let full_path = resolve_asset_path(&format!("{SND_PATH}{filename}"));
        match fs::read(&full_path) {
            Ok(bytes) => raw_files.push(bytes),
            Err(_) => {
                log(
                    LogLevel::Warning,
                    &format!(
                        "failed to load sound '{FMT_BOLD}{filename}{FMT_CLEAR}'; using procedural fallback audio."
                    ),
                );
                raw_files.push(synthesize_fallback_wav(snd));
            }
        }
    }
    raw_files
        .try_into()
        .unwrap_or_else(|_| unreachable!("sound count matches"))
}

/// Resamples a WAV byte stream by `speed` (e.g. `0.8` produces a slower/lower-pitched WAV)
/// so playback rate control matches Allegro's `al_play_sample` speed parameter.
pub fn resample_wav_bytes(wav_bytes: &[u8], speed: f32) -> Result<Vec<u8>, ()> {
    if (speed - 1.0).abs() < 0.001 {
        return Ok(wav_bytes.to_vec());
    }
    if speed <= 0.01 {
        return Err(());
    }

    let mut reader = hound::WavReader::new(Cursor::new(wav_bytes)).map_err(|_| ())?;
    let spec = reader.spec();
    let channels = spec.channels as usize;
    if channels == 0 {
        return Err(());
    }

    let samples: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => reader
            .samples::<f32>()
            .collect::<Result<Vec<f32>, _>>()
            .map_err(|_| ())?,
        hound::SampleFormat::Int => {
            let max_val = ((1i64 << (spec.bits_per_sample.saturating_sub(1).min(30))) - 1) as f32;
            let denom = if max_val > 0.0 { max_val } else { 1.0 };
            reader
                .samples::<i32>()
                .map(|s| s.map(|v| (v as f32) / denom))
                .collect::<Result<Vec<f32>, _>>()
                .map_err(|_| ())?
        }
    };

    let in_frames = samples.len() / channels;
    if in_frames == 0 {
        return Ok(wav_bytes.to_vec());
    }
    let out_frames = ((in_frames as f64) / (speed as f64)).round().max(1.0) as usize;

    let out_spec = hound::WavSpec {
        channels: spec.channels,
        sample_rate: spec.sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut out_buf = Cursor::new(Vec::new());
    {
        let mut writer = hound::WavWriter::new(&mut out_buf, out_spec).map_err(|_| ())?;
        for out_f in 0..out_frames {
            let src_pos = (out_f as f64) * (speed as f64);
            let idx0 = (src_pos.floor() as usize).min(in_frames - 1);
            let idx1 = (idx0 + 1).min(in_frames - 1);
            let frac = (src_pos - idx0 as f64) as f32;
            for ch in 0..channels {
                let s0 = samples[idx0 * channels + ch];
                let s1 = samples[idx1 * channels + ch];
                let interp = (s0 + (s1 - s0) * frac).clamp(-1.0, 1.0);
                let q = (interp * i16::MAX as f32).round() as i16;
                writer.write_sample(q).map_err(|_| ())?;
            }
        }
        writer.finalize().map_err(|_| ())?;
    }

    Ok(out_buf.into_inner())
}

pub struct QuadSndAudio {
    ctx: AudioContext,
    raw_wavs: [Vec<u8>; SoundId::COUNT],
    loaded: HashMap<(SoundId, u32), Sound>,
    playbacks: HashMap<u64, Playback>,
    playback_order: VecDeque<u64>,
    next_play_id: u64,
}

impl QuadSndAudio {
    pub fn from_raw_wavs(raw_wavs: [Vec<u8>; SoundId::COUNT]) -> Self {
        let ctx = AudioContext::new();
        let mut loaded = HashMap::new();
        for (snd_id, bytes) in SoundId::ALL.into_iter().zip(raw_wavs.iter()) {
            loaded.insert((snd_id, 1000), Sound::load(&ctx, bytes));
        }
        if let Ok(climb_wav) = resample_wav_bytes(&raw_wavs[SoundId::Run as usize], 0.8) {
            loaded.insert((SoundId::Run, 800), Sound::load(&ctx, &climb_wav));
        }

        Self {
            ctx,
            raw_wavs,
            loaded,
            playbacks: HashMap::new(),
            playback_order: VecDeque::new(),
            next_play_id: 1,
        }
    }

    pub fn unload(&mut self) {
        log(LogLevel::Info, "unloading sounds");
        for (_, pb) in self.playbacks.drain() {
            pb.stop(&self.ctx);
        }
        self.playback_order.clear();
        for (_, sound) in self.loaded.drain() {
            sound.delete(&self.ctx);
        }
    }
}

impl Audio for QuadSndAudio {
    fn play_sound(
        &mut self,
        snd: SoundId,
        speed: f32,
        looped: bool,
        gain: f32,
    ) -> Option<SoundPlayId> {
        let speed = speed.clamp(0.0, 1.0);
        if speed <= 0.01 {
            return None;
        }
        let speed_key = (speed * 1000.0).round() as u32;
        if !self.loaded.contains_key(&(snd, speed_key)) {
            let wav = resample_wav_bytes(&self.raw_wavs[snd as usize], speed).ok()?;
            self.loaded
                .insert((snd, speed_key), Sound::load(&self.ctx, &wav));
        }

        let sound = self.loaded.get(&(snd, speed_key))?;
        let playback = sound.play(
            &self.ctx,
            PlaySoundParams {
                looped,
                volume: gain.max(0.0),
            },
        );
        let id = self.next_play_id;
        self.next_play_id += 1;
        self.playbacks.insert(id, playback);
        self.playback_order.push_back(id);
        while self.playback_order.len() > 256 {
            if let Some(oldest) = self.playback_order.pop_front() {
                // Only prune old entries from the handle map if we've exceeded cap;
                // active looping handles are tiny and few.
                if self.playbacks.len() > 256 {
                    self.playbacks.remove(&oldest);
                }
            }
        }
        Some(SoundPlayId(id))
    }

    fn stop_sound(&mut self, id: Option<SoundPlayId>) {
        let Some(pid) = id else {
            return;
        };
        if let Some(playback) = self.playbacks.remove(&pid.0) {
            playback.stop(&self.ctx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resample_wav_preserves_valid_header_and_scales_length() {
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 8000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut w = hound::WavWriter::new(&mut cursor, spec).unwrap();
            for i in 0..800 {
                w.write_sample((i % 100) as i16 * 100).unwrap();
            }
            w.finalize().unwrap();
        }
        let orig = cursor.into_inner();
        let resampled = resample_wav_bytes(&orig, 0.8).unwrap();
        let reader = hound::WavReader::new(Cursor::new(resampled)).unwrap();
        assert_eq!(reader.len(), 1000);
    }
}
