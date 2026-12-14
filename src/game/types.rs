use crate::assets::fonts::TextColor;
use crate::assets::sounds::SoundId;
use crate::assets::sprites::SpriteId;
use crate::core::animation::Animation;
use crate::core::cutscene::{Cutscene, CutsceneFrames};
use crate::core::math::{Aabb, Vec2f};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LookDirection {
    Left,
    Right,
}

impl Default for LookDirection {
    fn default() -> Self {
        Self::Right
    }
}

pub const FLAG_CLIMBABLE_NO_TOP: u32 = 0b01;

#[derive(Debug, Clone, Copy)]
pub struct ClimbableView {
    pub left_px: i32,
    pub bottom_px: f32,
    pub top_px: i32,
    pub spine_px: i32,
    pub flags: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClimbableRef {
    Ladder(usize),
    MovingLadder(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LadderColor {
    Cyan,
    Yellow,
    White,
}

#[derive(Debug, Clone)]
pub struct LadderData {
    pub left_px: i32,
    pub bottom_px: f32,
    pub top_px: i32,
    pub spine_px: i32,
    pub flags: u32,
    pub sid: SpriteId,
    pub height_blocks: i32,
}

#[derive(Debug, Clone)]
pub struct MovingLadderData {
    pub left_px: i32,
    pub bottom_px: f32,
    pub top_px: i32,
    pub spine_px: i32,
    pub flags: u32,
    pub base_sid: SpriteId,
    pub wide_sid: SpriteId,
    pub static_height_blocks: i32,
    pub moving_height_blocks: i32,
    pub bottom_extended_px: i32,
    pub bottom_contracted_px: i32,
    pub last_move_dir: i32,
    pub move_dir: i32,
    pub rest_clock_s: f32,
}

pub const FLAG_BOTTOM_GIRDER: u32 = 0b01;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GirderColor {
    Red,
    Blue,
    Orange,
}

#[derive(Debug, Clone)]
pub struct GirderData {
    pub sid: SpriteId,
    pub left_px: i32,
    pub right_px: i32,
    pub surface_px: i32,
    pub width_blocks: i32,
    pub flags: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElevatorDir {
    Vertical,
    Horizontal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElevatorMode {
    Repeat,
    Alternate,
}

#[derive(Debug, Clone)]
pub struct ElevatorData {
    pub sid: SpriteId,
    pub left_px: i32,
    pub right_px: i32,
    pub surface_px: i32,
    pub width_blocks: i32,
    pub flags: u32,
    pub dir: ElevatorDir,
    pub mode: ElevatorMode,
    pub move_pos_px: f32,
    pub move_min_px: i32,
    pub move_max_px: i32,
    pub last_move_dir: i32,
    pub move_dir: i32,
    pub rest_clock_s: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConveyorColor {
    Orange,
}

#[derive(Debug, Clone)]
pub struct ConveyorData {
    pub left_cap_anim: Animation,
    pub right_cap_anim: Animation,
    pub belt_block_sid: SpriteId,
    pub left_px: i32,
    pub right_px: i32,
    pub surface_px: i32,
    pub left_cap_left_px: i32,
    pub right_cap_left_px: i32,
    pub belt_left_px: i32,
    pub belt_width_blocks: i32,
    pub belt_dir: LookDirection,
}

pub const FLAG_RIVET_HIT: u32 = 0b01;
pub const FLAG_RIVET_COLLECTED: u32 = 0b10;

#[derive(Debug, Clone)]
pub struct RivetData {
    pub sid: SpriteId,
    pub left_px: i32,
    pub bottom_px: i32,
    pub surface_px: i32,
    pub hit_body_box: Aabb,
    pub hit_jump_box: Aabb,
    pub flags: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct PathPoint {
    pub position_px: Vec2f,
    pub flags: u32,
}

pub type PathData = [PathPoint];

pub const FLAG_OPEN_SPRING: u32 = 0b001;
pub const FLAG_CLOSE_SPRING: u32 = 0b010;
pub const FLAG_FALL_SPRING: u32 = 0b100;

#[derive(Debug, Clone)]
pub struct SpringData {
    pub sid: SpriteId,
    pub body_box: Aabb,
    pub center_px: Vec2f,
    pub target_dir: Vec2f,
    pub target_distance_px: f32,
    pub shift_x_px: f32,
    pub path: &'static PathData,
    pub target_index: usize,
}

pub const PROP_FLIP_X: u32 = 0b01;
pub const PROP_FLIP_Y: u32 = 0b10;

#[derive(Debug, Clone)]
pub struct Prop {
    pub position_px: Vec2f,
    pub sid: SpriteId,
    pub flags: u32,
}

#[derive(Debug, Clone, Default)]
pub struct AnimatedPropData {
    pub center_px: Vec2f,
    pub animation: Animation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarrelState {
    Rolling,
    Falling,
    OnLadder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarrelType {
    Common,
    Blue,
}

#[derive(Debug, Clone)]
pub struct BarrelData {
    pub position_px: Vec2f,
    pub velocity: Vec2f,
    pub animation: Animation,
    pub look_dir: LookDirection,
    pub bounces_remaining: i32,
    pub fall_start_y: f32,
    pub barrel_type: BarrelType,
    pub state: BarrelState,
    pub body_box: Aabb,
    pub ladder_box: Aabb,
    pub speed_reduced: bool,
    pub start_ladder_y_px: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum WildType {
    Drop = 0,
    Calm,
    Crazy,
    Homing,
    Count,
}

impl WildType {
    pub const COUNT: usize = Self::Count as usize;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WildState {
    Rebounding,
    Falling,
}

pub const FLAG_WILD_DEAD: u32 = 0b01;

#[derive(Debug, Clone)]
pub struct WildData {
    pub state: WildState,
    pub wild_type: WildType,
    pub barrel_type: BarrelType,
    pub position_px: Vec2f,
    pub speed_dir: Vec2f,
    pub speed: f32,
    pub animation: Animation,
    pub body_box: Aabb,
    pub last_rebound_y: f32,
    pub rebound_clock_s: f32,
    pub rebound_count: i32,
    pub flags: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum TubType {
    Cement = 0,
    Count,
}

impl TubType {
    pub const COUNT: usize = Self::Count as usize;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TubState {
    Resting,
    Falling,
}

#[derive(Debug, Clone)]
pub struct TubData {
    pub tub_type: TubType,
    pub state: TubState,
    pub sid: SpriteId,
    pub position_px: Vec2f,
    pub velocity: Vec2f,
    pub body_box: Aabb,
}

pub const FLAG_OIL_CAN_BIRTH_FIREBALL: u32 = 0b01;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OilCanState {
    NotLit,
    LitCold,
    LitHot,
}

#[derive(Debug, Clone)]
pub struct OilCanData {
    pub position_px: Vec2f,
    pub can_sid: SpriteId,
    pub flames_anim: Animation,
    pub state: OilCanState,
    pub body_box: Aabb,
    pub hot_clock_s: f32,
    pub flags: u32,
}

impl Default for OilCanData {
    fn default() -> Self {
        Self {
            position_px: Vec2f::default(),
            can_sid: SpriteId::OilCan,
            flames_anim: Animation::default(),
            state: OilCanState::NotLit,
            body_box: Aabb::default(),
            hot_clock_s: 0.0,
            flags: 0,
        }
    }
}

pub const FLAG_PICKUP_COLLECTED: u32 = 0b001;
pub const FLAG_PICKUP_HAMMER_0: u32 = 0b010;
pub const FLAG_PICKUP_HAMMER_1: u32 = 0b100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickupType {
    Hammer,
    Collectable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HammerNumber {
    Hammer0,
    Hammer1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum CollectableType {
    Parasol = 0,
    Hat,
    Bag,
    Count,
}

impl CollectableType {
    pub const COUNT: usize = Self::Count as usize;
}

#[derive(Debug, Clone)]
pub struct PickupData {
    pub pickup_type: PickupType,
    pub position_px: Vec2f,
    pub sid: SpriteId,
    pub collect_box: Aabb,
    pub flags: u32,
}

pub const FLAG_MOB_VULNERABLE: u32 = 0b01;
pub const FLAG_MOB_CLIMB_NEXT_LADDER: u32 = 0b10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum MobType {
    Fireball = 0,
    Firefox,
    Count,
}

impl MobType {
    pub const COUNT: usize = Self::Count as usize;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MobState {
    Roaming,
    Climbing,
    Falling,
}

#[derive(Debug, Clone)]
pub struct MobData {
    pub mob_type: MobType,
    pub state: MobState,
    pub animation: Animation,
    pub center_px: Vec2f,
    pub velocity: Vec2f,
    pub look_dir: LookDirection,
    pub body_box: Aabb,
    pub ladder_box: Aabb,
    pub left_feeler: Aabb,
    pub right_feeler: Aabb,
    pub bounce_y_px: f32,
    pub bounce_dir: i32,
    pub climb_start_y_px: f32,
    pub flags: u32,
}

pub const FLAG_KONG_ALIVE: u32 = 0b01;
pub const FLAG_KONG_ON_CONVEYOR: u32 = 0b10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KongState {
    Frowny,
    ChestBeating,
}

#[derive(Debug, Clone)]
pub struct KongData {
    pub state: KongState,
    pub animation: Animation,
    pub center_px: Vec2f,
    pub body_box: Aabb,
    pub flags: u32,
}

impl Default for KongData {
    fn default() -> Self {
        Self {
            state: KongState::Frowny,
            animation: Animation::default(),
            center_px: Vec2f::default(),
            body_box: Aabb::default(),
            flags: 0,
        }
    }
}

pub const FLAG_BARREL_KONG_ALIVE: u32 = 0b00001;
pub const FLAG_BARREL_KONG_FLIP_X: u32 = 0b00010;
pub const FLAG_BARREL_KONG_FORCE_WILD_ROLL: u32 = 0b00100;
pub const FLAG_BARREL_KONG_FORCE_BLUE_BARREL: u32 = 0b01000;
pub const FLAG_BARREL_KONG_FORCE_DROP_WILD: u32 = 0b10000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarrelKongState {
    Rest,
    Grab,
    Wild,
    Roll,
}

#[derive(Debug, Clone)]
pub struct BarrelKongData {
    pub state: BarrelKongState,
    pub roll_dir: LookDirection,
    pub kong_sid: SpriteId,
    pub barrel_sid: SpriteId,
    pub center_px: Vec2f,
    pub barrel_position_px: Vec2f,
    pub barrel_type: BarrelType,
    pub body_box: Aabb,
    pub state_clock_s: f32,
    pub flags: u32,
}

impl Default for BarrelKongData {
    fn default() -> Self {
        Self {
            state: BarrelKongState::Rest,
            roll_dir: LookDirection::Right,
            kong_sid: SpriteId::KongFrowny,
            barrel_sid: SpriteId::CommonBarrel0,
            center_px: Vec2f::default(),
            barrel_position_px: Vec2f::default(),
            barrel_type: BarrelType::Common,
            body_box: Aabb::default(),
            state_clock_s: 0.0,
            flags: 0,
        }
    }
}

pub const FLAG_PAULINE_VISIBLE: u32 = 0b001;
pub const FLAG_PAULINE_CAN_FLIP: u32 = 0b010;
pub const FLAG_PAULINE_FLIPPED: u32 = 0b100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaulineState {
    Idle,
    CallingHelp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelpColor {
    Cyan,
    Blue,
    White,
}

#[derive(Debug, Clone)]
pub struct PaulineData {
    pub state: PaulineState,
    pub idle_sid: SpriteId,
    pub help_sid: SpriteId,
    pub help_flipped_sid: SpriteId,
    pub wiggle_anim: Animation,
    pub center_px: Vec2f,
    pub help_clock_s: f32,
    pub flags: u32,
}

impl Default for PaulineData {
    fn default() -> Self {
        Self {
            state: PaulineState::Idle,
            idle_sid: SpriteId::PaulineIdle,
            help_sid: SpriteId::HelpCyan,
            help_flipped_sid: SpriteId::HelpFlippedCyan,
            wiggle_anim: Animation::default(),
            center_px: Vec2f::default(),
            help_clock_s: 0.0,
            flags: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScoreValue {
    Score100,
    Score200,
    Score300,
    Score500,
    Score800,
}

#[derive(Debug, Clone)]
pub struct PopupData {
    pub sid: SpriteId,
    pub center_px: Vec2f,
    pub popup_clock_s: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum Character {
    Mario = 0,
    Luigi,
    Count,
}

impl Character {
    pub const COUNT: usize = Self::Count as usize;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JumpManState {
    Idle,
    Running,
    Jumping,
    ClimbingIdle,
    Climbing,
    ClimbingOnTop,
    ClimbingOffTop,
    Dying,
}

pub const FLAG_JM_DEAD: u32 = 0b001;
pub const FLAG_JM_HAMMERING: u32 = 0b010;
pub const FLAG_JM_HAMMER_EXPIRING: u32 = 0b100;

#[derive(Debug, Clone)]
pub struct JumpManData {
    pub character: Character,
    pub state: JumpManState,
    pub look_dir: LookDirection,
    pub center_px: Vec2f,
    pub velocity: Vec2f,
    pub animation: Animation,
    pub feet_box: Aabb,
    pub body_box: Aabb,
    pub leap_box: Aabb,
    pub hammer_box: Aabb,
    pub fall_start_y_px: f32,
    pub hammer_timer_s: f32,
    pub last_y_vel: f32,
    pub flags: u32,
}

impl Default for JumpManData {
    fn default() -> Self {
        Self {
            character: Character::Mario,
            state: JumpManState::Idle,
            look_dir: LookDirection::Right,
            center_px: Vec2f::default(),
            velocity: Vec2f::default(),
            animation: Animation::default(),
            feet_box: Aabb::default(),
            body_box: Aabb::default(),
            leap_box: Aabb::default(),
            hammer_box: Aabb::default(),
            fall_start_y_px: 0.0,
            hammer_timer_s: 0.0,
            last_y_vel: 0.0,
            flags: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MusicTrack {
    One,
    Two,
    Hammer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BonusBoxColor {
    Pink,
    Blue,
    Orange,
}

#[derive(Debug, Clone)]
pub struct BonusBoxData {
    pub sid: SpriteId,
    pub position_px: Vec2f,
    pub normal_txt_color: TextColor,
    pub warning_txt_color: TextColor,
}

impl Default for BonusBoxData {
    fn default() -> Self {
        Self {
            sid: SpriteId::PinkBonus,
            position_px: Vec2f::default(),
            normal_txt_color: TextColor::Cyan,
            warning_txt_color: TextColor::Pink,
        }
    }
}

pub struct StageData {
    pub setup: fn(&mut GameData, &crate::core::input::InputState, &mut dyn crate::backend::Audio),
    pub reset: fn(&mut GameData, &crate::core::input::InputState),
    pub update: fn(
        &mut GameData,
        f32,
        &mut crate::core::rand::Xorwow,
        &mut dyn crate::backend::Audio,
    ),
    pub is_won: fn(&GameData) -> bool,
    pub on_won: Option<fn(&mut GameData)>,
    pub enter_cutscene: Option<&'static CutsceneFrames>,
    pub exit_cutscene: Option<&'static CutsceneFrames>,
    pub enter_cutscene_sound: Option<SoundId>,
    pub exit_cutscene_sounds: [Option<SoundId>; 2],
    pub music_track: MusicTrack,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameState {
    EnterCutscene,
    Intermission,
    Play,
    GameOver,
    ExitCutscene,
}

impl Default for GameState {
    fn default() -> Self {
        Self::EnterCutscene
    }
}

pub const FLAG_GAME_FROZEN: u32 = 0b0000000001;
pub const FLAG_ENEMY_HIT: u32 = 0b0000000010;
pub const FLAG_JUMP_MAN_HIT: u32 = 0b0000000100;
pub const FLAG_GAME_OVER: u32 = 0b0100000000;
pub const FLAG_EXTRA_LIFE_EARNED: u32 = 0b1000000000;

pub struct GameData {
    pub current_stage: Option<&'static StageData>,
    pub girders: Vec<GirderData>,
    pub elevators: Vec<ElevatorData>,
    pub springs: Vec<SpringData>,
    pub ladders: Vec<LadderData>,
    pub moving_ladders: Vec<MovingLadderData>,
    pub conveyors: Vec<ConveyorData>,
    pub tubs: Vec<TubData>,
    pub fg_props: Vec<Prop>,
    pub bg_props: Vec<Prop>,
    pub animated_props: Vec<AnimatedPropData>,
    pub barrels: Vec<BarrelData>,
    pub wilds: Vec<WildData>,
    pub mobs: Vec<MobData>,
    pub pickups: Vec<PickupData>,
    pub popups: Vec<PopupData>,
    pub rivets: Vec<RivetData>,
    pub oil_can: OilCanData,
    pub jump_man: JumpManData,
    pub kong: KongData,
    pub barrel_kong: BarrelKongData,
    pub pauline: PaulineData,
    pub hit_anim: AnimatedPropData,
    pub bonus_box: BonusBoxData,
    pub cutscene_player: Cutscene,
    pub state: GameState,
    pub level_number: i32,
    pub stage_number: i32,
    pub active_climbable: Option<ClimbableRef>,
    pub difficulty: i32,
    pub difficulty_clock_s: f32,
    pub mob_ai_tick_clock_s: f32,
    pub death_freeze_clock_s: f32,
    pub conveyor_tick_clock_s: f32,
    pub mob_spawn_clock_s: f32,
    pub spring_spawn_clock_s: f32,
    pub kong_beat_chest_clock_s: f32,
    pub game_over_clock_s: f32,
    pub bonus_clock_s: f32,
    pub jump_man_life_count: i32,
    pub score: i32,
    pub start_bonus: i32,
    pub bonus: i32,
    pub flags: u32,
}

impl Default for GameData {
    fn default() -> Self {
        Self {
            current_stage: None,
            girders: Vec::new(),
            elevators: Vec::new(),
            springs: Vec::new(),
            ladders: Vec::new(),
            moving_ladders: Vec::new(),
            conveyors: Vec::new(),
            tubs: Vec::new(),
            fg_props: Vec::new(),
            bg_props: Vec::new(),
            animated_props: Vec::new(),
            barrels: Vec::new(),
            wilds: Vec::new(),
            mobs: Vec::new(),
            pickups: Vec::new(),
            popups: Vec::new(),
            rivets: Vec::new(),
            oil_can: OilCanData::default(),
            jump_man: JumpManData::default(),
            kong: KongData::default(),
            barrel_kong: BarrelKongData::default(),
            pauline: PaulineData::default(),
            hit_anim: AnimatedPropData::default(),
            bonus_box: BonusBoxData::default(),
            cutscene_player: Cutscene::default(),
            state: GameState::EnterCutscene,
            level_number: 0,
            stage_number: 0,
            active_climbable: None,
            difficulty: 1,
            difficulty_clock_s: 0.0,
            mob_ai_tick_clock_s: 0.0,
            death_freeze_clock_s: 0.0,
            conveyor_tick_clock_s: 0.0,
            mob_spawn_clock_s: 0.0,
            spring_spawn_clock_s: 10.0,
            kong_beat_chest_clock_s: 0.0,
            game_over_clock_s: 0.0,
            bonus_clock_s: 0.0,
            jump_man_life_count: 0,
            score: 0,
            start_bonus: 0,
            bonus: 0,
            flags: 0,
        }
    }
}

impl GameData {
    pub fn get_climbable(&self, cref: ClimbableRef) -> ClimbableView {
        match cref {
            ClimbableRef::Ladder(idx) => {
                let l = &self.ladders[idx];
                ClimbableView {
                    left_px: l.left_px,
                    bottom_px: l.bottom_px,
                    top_px: l.top_px,
                    spine_px: l.spine_px,
                    flags: l.flags,
                }
            }
            ClimbableRef::MovingLadder(idx) => {
                let l = &self.moving_ladders[idx];
                ClimbableView {
                    left_px: l.left_px,
                    bottom_px: l.bottom_px,
                    top_px: l.top_px,
                    spine_px: l.spine_px,
                    flags: l.flags,
                }
            }
        }
    }

    pub fn difficulty_index(&self) -> usize {
        (self.difficulty - 1).clamp(0, (crate::game::constants::MAX_DIFFICULTY - 1) as i32)
            as usize
    }
}
