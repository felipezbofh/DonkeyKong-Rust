pub mod classic_barrels;
pub mod classic_elevators;
pub mod classic_factory;
pub mod classic_rivets;

use crate::assets::cutscenes;
use crate::assets::sounds::SoundId;
use crate::game::types::{MusicTrack, StageData};

pub static BARREL_STAGES: &[StageData] = &[StageData {
    setup: classic_barrels::setup,
    reset: classic_barrels::reset,
    update: classic_barrels::update,
    is_won: classic_barrels::is_won,
    on_won: None,
    enter_cutscene: Some(&cutscenes::CLASSIC_PAULINE_KIDNAP),
    exit_cutscene: Some(&cutscenes::CLASSIC_MARIO_HEART_BREAK_HI),
    enter_cutscene_sound: Some(SoundId::Intro),
    exit_cutscene_sounds: [Some(SoundId::LevelWin), None],
    music_track: MusicTrack::One,
}];

pub static CHALLENGE_1_STAGES: &[StageData] = &[StageData {
    setup: classic_factory::setup,
    reset: classic_factory::reset,
    update: classic_factory::update,
    is_won: classic_factory::is_won,
    on_won: None,
    enter_cutscene: None,
    exit_cutscene: Some(&cutscenes::CLASSIC_MARIO_HEART_BREAK_LO),
    enter_cutscene_sound: None,
    exit_cutscene_sounds: [Some(SoundId::LevelWin), None],
    music_track: MusicTrack::One,
}];

pub static CHALLENGE_2_STAGES: &[StageData] = &[StageData {
    setup: classic_elevators::setup,
    reset: classic_elevators::reset,
    update: classic_elevators::update,
    is_won: classic_elevators::is_won,
    on_won: None,
    enter_cutscene: None,
    exit_cutscene: Some(&cutscenes::CLASSIC_MARIO_HEART_BREAK_LO),
    enter_cutscene_sound: None,
    exit_cutscene_sounds: [Some(SoundId::LevelWin), None],
    music_track: MusicTrack::One,
}];

pub static KILL_STAGES: &[StageData] = &[StageData {
    setup: classic_rivets::setup,
    reset: classic_rivets::reset,
    update: classic_rivets::update,
    is_won: classic_rivets::is_won,
    on_won: Some(classic_rivets::on_won),
    enter_cutscene: None,
    exit_cutscene: Some(&cutscenes::CLASSIC_KONG_FALL),
    enter_cutscene_sound: None,
    exit_cutscene_sounds: [Some(SoundId::Win1), Some(SoundId::Win2)],
    music_track: MusicTrack::Two,
}];
