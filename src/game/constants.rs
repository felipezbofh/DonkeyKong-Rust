use std::f32::consts::PI;
use std::sync::LazyLock;

use crate::core::math::Vec2f;
use crate::game::types::{CollectableType, MobType, TubType, WildType};

pub const BLOCK_SIZE_PX: i32 = 8;
pub const BLOCK_HALF_SIZE_PX: i32 = BLOCK_SIZE_PX / 2;

pub const GIRDER_UNIT_WIDTH_PX: i32 = 16;

pub const WORLD_WIDTH_PX: i32 = 224;
pub const WORLD_HEIGHT_PX: i32 = 256;
pub const WORLD_HALF_WIDTH_PX: i32 = WORLD_WIDTH_PX / 2;

pub const WORLD_WIDTH_BLOCKS: i32 = 224 / BLOCK_SIZE_PX;
pub const WORLD_HEIGHT_BLOCKS: i32 = 256 / BLOCK_SIZE_PX;

pub const DEATH_FREEZE_DURATION_S: f32 = 1.0;

pub const DEBUG_LINE_THICKNESS: f32 = 1.0;

pub const STARTING_LIFE_COUNT: i32 = 3;
pub const SCORE_FOR_EXTRA_LIFE: i32 = 10000;

pub const POPUP_OFFSET_PX: Vec2f = Vec2f::new(0.0, 10.0);
pub const POPUP_DURATION_S: f32 = 1.0;

pub const MIN_DIFFICULTY: i32 = 1;
pub const MAX_DIFFICULTY: usize = 5;
pub const DIFFICULTY_DELTA_S: f32 = 33.0;

pub const BONUS_DROP_PERIOD_S: f32 = 1.75;
pub const BONUS_DROP: i32 = 100;
pub const BONUS_BOX_TEXT_OFFSET: Vec2f = Vec2f::new(5.0, 8.0);

pub const GAME_OVER_DURATION_S: f32 = 4.0;
pub const INTERMISSION_DURATION_S: f32 = 2.6;

pub const DEATH_SOUND_GAIN: f32 = 0.6;
pub const SMASH_SOUND_GAIN: f32 = 0.6;
pub const SPRING_FALL_GAIN: f32 = 0.1;
pub const SPRING_BOUNCE_GAIN: f32 = 0.3;

pub const BARREL_LEVEL_MOB_COUNT: [usize; MAX_DIFFICULTY] = [3, 3, 4, 5, 5];
pub const BARREL_LEVEL_BLUE_SPAWN_INTERVAL_S: [f32; MAX_DIFFICULTY] =
    [20.0, 20.0, 20.0, 15.0, 12.0];

pub const FACTORY_LEVEL_MOB_COUNT: [usize; MAX_DIFFICULTY] = [3, 3, 4, 5, 5];
pub const FACTORY_LEVEL_TOP_CONVEYORS_TUB_COUNT: usize = 3;
pub const FACTORY_LEVEL_BOTTOM_CONVEYOR_TUB_COUNT: usize = 6;
pub const FACTORY_LEVEL_TUB_COUNT: usize =
    (FACTORY_LEVEL_TOP_CONVEYORS_TUB_COUNT * 2) + FACTORY_LEVEL_BOTTOM_CONVEYOR_TUB_COUNT;

pub const RIVETS_LEVEL_MOB_COUNT: usize = 5;
pub const RIVETS_LEVEL_MOB_SPAWN_INTERVAL_S: [f32; MAX_DIFFICULTY] = [2.0, 1.6, 1.2, 1.0, 0.6];

pub const JUMP_MAN_GRAVITY_PX_PER_S2: f32 = 300.0;
pub const JUMP_MAN_RUN_SPEED_PX_PER_S: f32 = 50.0;
pub const JUMP_MAN_JUMP_SPEED_PX_PER_S: f32 = 96.0;
pub const JUMP_MAN_JUMP_X_SPEED_SCALE: f32 = 0.7;
pub const JUMP_MAN_CLIMB_SPEED_PX_PER_S: f32 = 25.0;
pub const JUMP_MAN_SPLAT_HEIGHT_PX: f32 = 20.0;
pub const JUMP_MAN_WIDTH_PX: f32 = 12.0;
pub const JUMP_MAN_HALF_WIDTH_PX: f32 = JUMP_MAN_WIDTH_PX / 2.0;
pub const JUMP_MAN_HEIGHT_PX: f32 = 16.0;
pub const JUMP_MAN_HALF_HEIGHT_PX: f32 = JUMP_MAN_HEIGHT_PX / 2.0;
pub const JUMP_MAN_FEET_BOX_WIDTH_PX: f32 = 6.0;
pub const JUMP_MAN_FEET_BOX_HALF_WIDTH_PX: f32 = JUMP_MAN_FEET_BOX_WIDTH_PX / 2.0;
pub const JUMP_MAN_FEET_BOX_HEIGHT_PX: f32 = 8.0;
pub const JUMP_MAN_FEET_BOX_HALF_HEIGHT_PX: f32 = JUMP_MAN_FEET_BOX_HEIGHT_PX / 2.0;
pub const JUMP_MAN_LEAP_BOX_WIDTH_PX: f32 = 10.0;
pub const JUMP_MAN_LEAP_BOX_HALF_WIDTH_PX: f32 = JUMP_MAN_LEAP_BOX_WIDTH_PX / 2.0;
pub const JUMP_MAN_LEAP_WIDE_BOX_WIDTH_PX: f32 = 38.0;
pub const JUMP_MAN_LEAP_WIDE_BOX_HALF_WIDTH_PX: f32 = JUMP_MAN_LEAP_WIDE_BOX_WIDTH_PX / 2.0;
pub const JUMP_MAN_LEAP_BOX_HEIGHT_PX: f32 = 10.0;
pub const JUMP_MAN_BODY_BOX_MARGIN_PX: f32 = 3.0;
pub const JUMP_MAN_RUN_FRAME_DELTA_S: f32 = 0.07;
pub const JUMP_MAN_RUN_HAMMERING_FRAME_DELTA_S: f32 = 0.04;
pub const JUMP_MAN_HAMMER_SWING_DELTA_S: f32 = JUMP_MAN_RUN_HAMMERING_FRAME_DELTA_S * 4.0;
pub const JUMP_MAN_HAMMER_TOTAL_DURATION_S: f32 = 12.0;
pub const JUMP_MAN_HAMMER_EXPIRING_DURATION_S: f32 = 6.0;
pub const JUMP_MAN_HAMMER_UP_BOX_OFFSET_PX: f32 = 14.0;
pub const JUMP_MAN_HAMMER_DOWN_BOX_OFFSET_PX: f32 = 17.0;
pub const JUMP_MAN_HAMMER_HEAD_WIDTH_PX: f32 = 8.0;
pub const JUMP_MAN_HAMMER_HEAD_HEIGHT_PX: f32 = 6.0;
pub const JUMP_MAN_HAMMER_HEAD_HALF_WIDTH_PX: f32 = JUMP_MAN_HAMMER_HEAD_WIDTH_PX / 2.0;
pub const JUMP_MAN_HAMMER_HEAD_HALF_HEIGHT_PX: f32 = JUMP_MAN_HAMMER_HEAD_HEIGHT_PX / 2.0;

pub const KONG_BODY_WIDTH_PX: f32 = 28.0;
pub const KONG_BODY_HEIGHT_PX: f32 = 36.0;
pub const KONG_BODY_HALF_WIDTH_PX: f32 = KONG_BODY_WIDTH_PX / 2.0;
pub const KONG_BODY_HALF_HEIGHT_PX: f32 = KONG_BODY_HEIGHT_PX / 2.0;
pub const KONG_BEAT_CHEST_INTERVAL_S: f32 = 3.0;
pub const KONG_SCREEN_MARGIN_PX: f32 = 40.0;

pub const ORANGUTAN_HEIGHT_PX: i32 = 32;

pub const BARREL_KONG_STATE_DURATION_S: [f32; MAX_DIFFICULTY] = [0.6, 0.6, 0.5, 0.5, 0.4];
pub const BARREL_KONG_DROP_WILD_CHANCE: i32 = 10;
pub const BARREL_KONG_WILD_CHOICE: [WildType; MAX_DIFFICULTY] = [
    WildType::Calm,
    WildType::Calm,
    WildType::Crazy,
    WildType::Crazy,
    WildType::Homing,
];
pub const BARREL_KONG_ROLLING_BARREL_OFFSET: Vec2f = Vec2f::new(-34.0, 5.0);
pub const BARREL_KONG_WILD_BARREL_OFFSET: Vec2f = Vec2f::new(-8.0, 3.0);
pub const BARREL_KONG_WILD_ROLL_CHANCE: i32 = 16;
pub const BARREL_KONG_FIST_PUMP_CHANCE: i32 = 3;

pub const RIVET_WIDTH_PX: i32 = 8;
pub const RIVET_HIT_BOX_WIDTH_PX: f32 = 3.0;
pub const RIVET_HIT_BOX_HEIGHT_PX: f32 = 4.0;
pub const RIVET_HIT_BOX_MARGIN_PX: f32 = 3.0;
pub const RIVET_HIT_JUMP_OFFSET_Y_PX: f32 = -15.0;

pub const CONVEYOR_REVERSE_CHANCE: i32 = 20;
pub const CONVEYOR_TICK_INTERVAL_S: f32 = 0.5;
pub const CONVEYOR_BELT_SPEED_PX_PER_S: f32 = 20.0;

pub const MOVING_LADDER_SPEED_PX_PER_S: f32 = 10.0;
pub const WIDE_LADDER_BLOCK_WIDTH_PX: f32 = 10.0;
pub const MOVING_LADDER_REST_DURATION_S: f32 = 1.0;

pub const ELEVATOR_SPEED_PX_PER_S: f32 = 30.0;
pub const ELEVATOR_REST_DURATION_S: f32 = 1.0;

pub const SPRING_SPEED_PX_PER_S: f32 = 100.0;
pub const SPRING_BODY_BOX_WIDTH_PX: f32 = 6.0;
pub const SPRING_BODY_BOX_HEIGHT_PX: f32 = 8.0;
pub const SPRING_BODY_BOX_HALF_WIDTH_PX: f32 = SPRING_BODY_BOX_WIDTH_PX / 2.0;
pub const SPRING_BODY_BOX_HALF_HEIGHT_PX: f32 = SPRING_BODY_BOX_HEIGHT_PX / 2.0;
pub const SPRING_MAX_PATH_SHIFT_X_PX: i32 = 5;

pub const BARREL_BOUNCE_COUNT: i32 = 3;
pub const BARREL_GRAVITY_PX_PER_S2: f32 = 600.0;
pub const BARREL_SPEED_PX_PER_S: f32 = 70.0;
pub const BARREL_BOUNCE_SPEED_PX_PER_S: f32 = 60.0;
pub const BARREL_ON_FALL_SPEED_REDUCTION: f32 = 0.5;
pub const BARREL_LADDER_SPEED_PX_PER_S: f32 = 70.0;
pub const BARREL_WIDTH_PX: f32 = 12.0;
pub const BARREL_HEIGHT_PX: f32 = 10.0;
pub const BARREL_HALF_WIDTH_PX: f32 = BARREL_WIDTH_PX / 2.0;
pub const BARREL_HALF_HEIGHT_PX: f32 = BARREL_HEIGHT_PX / 2.0;
pub const BARREL_WILD_WIDTH_PX: f32 = 16.0;
pub const BARREL_WILD_HEIGHT_PX: f32 = 10.0;
pub const BARREL_WILD_HALF_WIDTH_PX: f32 = BARREL_WILD_WIDTH_PX / 2.0;
pub const BARREL_WILD_HALF_HEIGHT_PX: f32 = BARREL_WILD_HEIGHT_PX / 2.0;
pub const BARREL_BOX_WIDTH_PX: f32 = 8.0;
pub const BARREL_BOX_HEIGHT_PX: f32 = 8.0;
pub const BARREL_LADDER_BOX_WIDTH_PX: f32 = 4.0;
pub const BARREL_LADDER_BOX_HEIGHT_PX: f32 = 10.0;
pub const BARREL_MIN_FALL_HEIGHT_TO_REDUCE_SPEED: f32 = 3.0;
pub const BARREL_MIN_FALL_HEIGHT_TO_REVERSE: f32 = 10.0;
pub const BARREL_MIN_LADDER_FALL_PX: f32 = 20.0;

pub const WILD_REBOUND_DURATION_S: f32 = 0.01;
pub const WILD_SLOW_SPEED_PX_PER_S: f32 = 80.0;
pub const WILD_FAST_SPEED_PX_PER_S: f32 = 120.0;
pub const WILD_ACCELERATION_PX_PER_S2: f32 = 130.0;
pub const WILD_SPEED_START_PERCENTAGE: f32 = 0.2;
pub const WILD_SPEED_BOUNCE_REDUCTION: f32 = 0.2;
pub const WILD_DROP_HIT_CHANCE: i32 = 10;
pub const WILD_BODY_MARGIN_PX: f32 = 3.0;

pub const WILD_SPEEDS: [f32; WildType::COUNT] = [
    WILD_FAST_SPEED_PX_PER_S, // Drop
    WILD_SLOW_SPEED_PX_PER_S, // Calm
    WILD_FAST_SPEED_PX_PER_S, // Crazy
    WILD_SLOW_SPEED_PX_PER_S, // Homing
];

pub const WILD_MARGIN_WIDTH_PX: f32 = 60.0;
pub const WILD_LEFT_MARGIN_X: f32 = WILD_MARGIN_WIDTH_PX;
pub const WILD_RIGHT_MARGIN_X: f32 = WORLD_WIDTH_PX as f32 - WILD_MARGIN_WIDTH_PX;

pub const WILD_HOMING_REGION_WIDTH_PX: f32 = 30.0;

pub const WIDE_REBOUND_DIRS_COUNT: usize = 9;
pub const WIDE_REBOUND_DOWN: usize = WIDE_REBOUND_DIRS_COUNT / 2;
pub const WD_T: f32 = (0.8 * PI) / WIDE_REBOUND_DIRS_COUNT as f32;

pub static WIDE_REBOUND_DIRS: LazyLock<[Vec2f; WIDE_REBOUND_DIRS_COUNT]> = LazyLock::new(|| {
    [
        Vec2f::new((4.0 * -WD_T).sin(), (4.0 * -WD_T).cos()),
        Vec2f::new((3.0 * -WD_T).sin(), (3.0 * -WD_T).cos()),
        Vec2f::new((2.0 * -WD_T).sin(), (2.0 * -WD_T).cos()),
        Vec2f::new((1.0 * -WD_T).sin(), (1.0 * -WD_T).cos()),
        Vec2f::new(0.0, 1.0),
        Vec2f::new((1.0 * WD_T).sin(), (1.0 * WD_T).cos()),
        Vec2f::new((2.0 * WD_T).sin(), (2.0 * WD_T).cos()),
        Vec2f::new((3.0 * WD_T).sin(), (3.0 * WD_T).cos()),
        Vec2f::new((4.0 * WD_T).sin(), (4.0 * WD_T).cos()),
    ]
});

pub const NARROW_REBOUND_DIRS_COUNT: usize = 5;
pub const NARROW_REBOUND_DOWN: usize = NARROW_REBOUND_DIRS_COUNT / 2;
pub const ND_T: f32 = (0.4 * PI) / NARROW_REBOUND_DIRS_COUNT as f32;

pub static NARROW_REBOUND_DIRS: LazyLock<[Vec2f; NARROW_REBOUND_DIRS_COUNT]> =
    LazyLock::new(|| {
        [
            Vec2f::new((2.0 * -ND_T).sin(), (2.0 * -ND_T).cos()),
            Vec2f::new((1.0 * -ND_T).sin(), (1.0 * -ND_T).cos()),
            Vec2f::new(0.0, 1.0),
            Vec2f::new((1.0 * ND_T).sin(), (1.0 * ND_T).cos()),
            Vec2f::new((2.0 * ND_T).sin(), (2.0 * ND_T).cos()),
        ]
    });

pub const PAULINE_HELP_OFFSET: Vec2f = Vec2f::new(8.0, -13.0);
pub const PAULINE_HELP_INTERVAL_S: f32 = 8.0;
pub const PAULINE_HELP_SIGN_WIDTH_PX: f32 = 24.0;
pub const PAULINE_FLIP_CHANCE: i32 = 200;

pub const OIL_CAN_WIDTH_PX: i32 = 16;
pub const OIL_CAN_HALF_WIDTH_PX: i32 = OIL_CAN_WIDTH_PX / 2;
pub const OIL_CAN_HEIGHT_PX: i32 = 16;
pub const OIL_CAN_MARGIN_PX: i32 = 4;
pub const OIL_CAN_FLAMES_WIDTH_PX: i32 = 15;
pub const OIL_CAN_FLAMES_HEIGHT_PX: i32 = 16;
pub const OIL_CAN_MOB_FORGE_DURATION_S: f32 = 2.0;

pub const TUB_GRAVITY_PX_PER_S2: f32 = 200.0;
pub const TUB_WIDTH_PX: [i32; TubType::COUNT] = [16];
pub const TUB_HEIGHT_PX: [i32; TubType::COUNT] = [8];
pub const TUB_MARGIN_PX: [i32; TubType::COUNT] = [2];

pub const MOB_AI_TICK_INTERVAL_S: f32 = 1.0 / 20.0;
pub const MOB_CLIMB_SPEED_PX_PER_S: f32 = 30.0;
pub const MOB_ROAM_SPEED_PX_PER_S: [f32; MAX_DIFFICULTY] = [20.0, 30.0, 30.0, 40.0, 40.0];
pub const MOB_BODY_MARGIN_PX: f32 = 3.0;
pub const MOB_LADDER_BOX_WIDTH_PX: f32 = 4.0;
pub const MOB_LADDER_BOX_HALF_WIDTH_PX: f32 = MOB_LADDER_BOX_WIDTH_PX / 2.0;
pub const MOB_LADDER_BOX_HEIGHT_PX: f32 = 6.0;
pub const MOB_FEELER_BOX_WIDTH_PX: f32 = 1.0;
pub const MOB_FEELER_EXTENSION_PX: f32 = 6.0;
pub const MOB_FEELER_RANGE_PX: f32 = -2.0;
pub const MOB_GRAVITY_PX_PER_S2: f32 = 200.0;
pub const MOB_BOUNCE_LO_PX: f32 = 0.0;
pub const MOB_BOUNCE_HI_PX: f32 = 3.0;
pub const MOB_BOUNCE_SPEED_PX_PER_S: f32 = 0.2;

pub const MOB_MIN_SPAWN_INTERVAL_S: f32 = 1.5;
pub const MOB_LAUNCH_SPEED_X_PX_PER_S: f32 = MOB_ROAM_SPEED_PX_PER_S[1];
pub const MOB_LAUNCH_SPEED_Y_PX_PER_S: f32 = -60.0;

pub const MOB_CLIMB_CHANCE: i32 = 50;
pub const MOB_REVERSE_CHANCE: i32 = 40;

pub const MOB_WIDTH_PX: [f32; MobType::COUNT] = [14.0, 16.0];
pub const MOB_HALF_WIDTH_PX: [f32; MobType::COUNT] =
    [MOB_WIDTH_PX[0] / 2.0, MOB_WIDTH_PX[1] / 2.0];
pub const MOB_HEIGHT_PX: [f32; MobType::COUNT] = [14.0, 14.0];
pub const MOB_HALF_HEIGHT_PX: [f32; MobType::COUNT] =
    [MOB_HEIGHT_PX[0] / 2.0, MOB_HEIGHT_PX[1] / 2.0];

pub const PICKUP_COLLECT_MARGIN_PX: f32 = 2.0;
pub const HAMMER_PICKUP_WIDTH_PX: f32 = 9.0;
pub const HAMMER_PICKUP_HEIGHT_PX: f32 = 10.0;
pub const COLLECTABLE_WIDTH_PX: [f32; CollectableType::COUNT] = [16.0, 15.0, 9.0];
pub const COLLECTABLE_HEIGHT_PX: [f32; CollectableType::COUNT] = [15.0, 8.0, 9.0];
