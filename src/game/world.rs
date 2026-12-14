use crate::assets::animations::{
    BLUE_BARREL_ROLLING, BLUE_WILD_ROLLING, COLD_FLAMES_ANIMATION, COMMON_BARREL_ROLLING,
    COMMON_WILD_ROLLING, CONVEYOR_LEFT_CAP_ANIMATION, CONVEYOR_RIGHT_CAP_ANIMATION, HIT_ANIMATION,
    HOT_FLAMES_ANIMATION, JM_IDLE_ANIMATIONS, KONG_FROWNY, MOB_NORMAL_ANIMATIONS,
    MOB_VULNERABLE_ANIMATIONS, PAULINE_WIGGLE_ANIMATION,
};
use crate::assets::fonts::TextColor;
use crate::assets::sounds::SoundId;
use crate::assets::sprites::SpriteId;
use crate::backend::Audio;
use crate::core::animation::{Animation, AnimationMode};
use crate::core::input::{Action, InputState};
use crate::core::math::{norm, Vec2f};
use crate::core::rand::Xorwow;
use crate::game::constants::*;
use crate::game::types::*;

pub fn update_jump_man_feet_box(jm: &mut JumpManData) {
    jm.feet_box.left = jm.center_px.x - JUMP_MAN_FEET_BOX_HALF_WIDTH_PX;
    jm.feet_box.right = jm.center_px.x + JUMP_MAN_FEET_BOX_HALF_WIDTH_PX;
    jm.feet_box.bottom =
        (jm.center_px.y + JUMP_MAN_HALF_HEIGHT_PX) - JUMP_MAN_FEET_BOX_HALF_HEIGHT_PX;
    jm.feet_box.top =
        (jm.center_px.y + JUMP_MAN_HALF_HEIGHT_PX) + JUMP_MAN_FEET_BOX_HALF_HEIGHT_PX;
}

pub fn update_jump_man_body_box(jm: &mut JumpManData) {
    jm.body_box.left = (jm.center_px.x - JUMP_MAN_HALF_WIDTH_PX) + JUMP_MAN_BODY_BOX_MARGIN_PX;
    jm.body_box.right = (jm.center_px.x + JUMP_MAN_HALF_WIDTH_PX) - JUMP_MAN_BODY_BOX_MARGIN_PX;
    jm.body_box.bottom = (jm.center_px.y - JUMP_MAN_HALF_HEIGHT_PX) + JUMP_MAN_BODY_BOX_MARGIN_PX;
    jm.body_box.top = (jm.center_px.y + JUMP_MAN_HALF_HEIGHT_PX) - JUMP_MAN_BODY_BOX_MARGIN_PX;
}

pub fn update_jump_man_leap_box(jm: &mut JumpManData, input: &InputState) {
    let box_half_width = if input.is_action_triggered(Action::MoveLeft)
        || input.is_action_triggered(Action::MoveRight)
    {
        JUMP_MAN_LEAP_WIDE_BOX_HALF_WIDTH_PX
    } else {
        JUMP_MAN_LEAP_BOX_HALF_WIDTH_PX
    };
    jm.leap_box.left = jm.center_px.x - box_half_width;
    jm.leap_box.right = jm.center_px.x + box_half_width;
    jm.leap_box.bottom = jm.center_px.y + JUMP_MAN_HALF_HEIGHT_PX;
    jm.leap_box.top = (jm.center_px.y + JUMP_MAN_HALF_HEIGHT_PX) + JUMP_MAN_LEAP_BOX_HEIGHT_PX;
}

pub fn update_jump_man_hammer_box(jm: &mut JumpManData) {
    if (jm.flags & FLAG_JM_HAMMERING) == 0 {
        return;
    }
    if (jm.animation.get_current_frame().flags & crate::core::animation::ANIM_FRAME_HAMMER_DOWN)
        != 0
    {
        let offset = if jm.look_dir == LookDirection::Left {
            -JUMP_MAN_HAMMER_DOWN_BOX_OFFSET_PX
        } else {
            JUMP_MAN_HAMMER_DOWN_BOX_OFFSET_PX
        };
        let hammer_center_x_px = jm.center_px.x + offset;
        jm.hammer_box.left = hammer_center_x_px - JUMP_MAN_HAMMER_HEAD_HALF_HEIGHT_PX;
        jm.hammer_box.right = hammer_center_x_px + JUMP_MAN_HAMMER_HEAD_HALF_HEIGHT_PX;
        jm.hammer_box.bottom = jm.center_px.y - JUMP_MAN_HAMMER_HEAD_HALF_WIDTH_PX;
        jm.hammer_box.top = jm.center_px.y + JUMP_MAN_HAMMER_HEAD_HALF_WIDTH_PX;
    } else {
        let hammer_center_y_px = jm.center_px.y - JUMP_MAN_HAMMER_UP_BOX_OFFSET_PX;
        jm.hammer_box.left = jm.center_px.x - JUMP_MAN_HAMMER_HEAD_HALF_WIDTH_PX;
        jm.hammer_box.right = jm.center_px.x + JUMP_MAN_HAMMER_HEAD_HALF_WIDTH_PX;
        jm.hammer_box.bottom = hammer_center_y_px - JUMP_MAN_HAMMER_HEAD_HALF_HEIGHT_PX;
        jm.hammer_box.top = hammer_center_y_px + JUMP_MAN_HAMMER_HEAD_HALF_HEIGHT_PX;
    }
}

pub fn update_barrel_body_box(bd: &mut BarrelData) {
    let offset_x = (BARREL_WIDTH_PX - BARREL_BOX_WIDTH_PX) / 2.0;
    let offset_y = BARREL_HEIGHT_PX - BARREL_BOX_HEIGHT_PX;
    bd.body_box.left = bd.position_px.x + offset_x;
    bd.body_box.bottom = bd.position_px.y + offset_y;
    bd.body_box.right = bd.body_box.left + BARREL_BOX_WIDTH_PX;
    bd.body_box.top = bd.body_box.bottom + BARREL_BOX_HEIGHT_PX;
}

pub fn update_barrel_ladder_box(bd: &mut BarrelData) {
    let offset_x = (BARREL_WIDTH_PX - BARREL_LADDER_BOX_WIDTH_PX) / 2.0;
    let offset_y = BARREL_HEIGHT_PX / 2.0;
    bd.ladder_box.left = bd.position_px.x + offset_x;
    bd.ladder_box.bottom = bd.position_px.y + offset_y;
    bd.ladder_box.right = bd.ladder_box.left + BARREL_LADDER_BOX_WIDTH_PX;
    bd.ladder_box.top = bd.ladder_box.bottom + BARREL_LADDER_BOX_HEIGHT_PX;
}

pub fn update_wild_body_box(wd: &mut WildData) {
    wd.body_box.left = wd.position_px.x + WILD_BODY_MARGIN_PX;
    wd.body_box.right = (wd.position_px.x + BARREL_WILD_WIDTH_PX) - WILD_BODY_MARGIN_PX;
    wd.body_box.bottom = wd.position_px.y + WILD_BODY_MARGIN_PX;
    wd.body_box.top = wd.position_px.y + BARREL_WILD_HEIGHT_PX;
}

pub fn update_mob_aabbs(mob: &mut MobData) {
    let mt = mob.mob_type as usize;
    mob.body_box.left = (mob.center_px.x - MOB_HALF_WIDTH_PX[mt]) + MOB_BODY_MARGIN_PX;
    mob.body_box.right = (mob.center_px.x + MOB_HALF_WIDTH_PX[mt]) - MOB_BODY_MARGIN_PX;
    mob.body_box.bottom = (mob.center_px.y - MOB_HALF_HEIGHT_PX[mt]) + MOB_BODY_MARGIN_PX;
    mob.body_box.top = mob.center_px.y + MOB_HALF_HEIGHT_PX[mt];

    mob.ladder_box.left = mob.center_px.x - MOB_LADDER_BOX_HALF_WIDTH_PX;
    mob.ladder_box.right = mob.center_px.x + MOB_LADDER_BOX_HALF_WIDTH_PX;
    mob.ladder_box.bottom = mob.center_px.y + MOB_HALF_HEIGHT_PX[mt] - 2.0;
    mob.ladder_box.top = mob.ladder_box.bottom + MOB_LADDER_BOX_HEIGHT_PX;

    mob.left_feeler.left =
        mob.center_px.x - MOB_HALF_WIDTH_PX[mt] - MOB_FEELER_RANGE_PX - MOB_FEELER_BOX_WIDTH_PX;
    mob.left_feeler.right = mob.left_feeler.left + MOB_FEELER_BOX_WIDTH_PX;
    mob.left_feeler.bottom = mob.center_px.y;
    mob.left_feeler.top = mob.center_px.y + MOB_HALF_HEIGHT_PX[mt] + MOB_FEELER_EXTENSION_PX;

    mob.right_feeler.left = mob.center_px.x + MOB_HALF_WIDTH_PX[mt] + MOB_FEELER_RANGE_PX;
    mob.right_feeler.right = mob.right_feeler.left + MOB_FEELER_BOX_WIDTH_PX;
    mob.right_feeler.bottom = mob.left_feeler.bottom;
    mob.right_feeler.top = mob.left_feeler.top;
}

pub fn update_spring_body_box(sd: &mut SpringData) {
    sd.body_box.left = sd.shift_x_px + (sd.center_px.x - SPRING_BODY_BOX_HALF_WIDTH_PX);
    sd.body_box.right = sd.shift_x_px + (sd.center_px.x + SPRING_BODY_BOX_HALF_WIDTH_PX);
    sd.body_box.bottom = sd.center_px.y - SPRING_BODY_BOX_HALF_HEIGHT_PX;
    sd.body_box.top = sd.center_px.y + SPRING_BODY_BOX_HALF_HEIGHT_PX;
}

pub fn update_tub_aabb(tub: &mut TubData) {
    let tt = tub.tub_type as usize;
    let w = TUB_WIDTH_PX[tt] as f32;
    let h = TUB_HEIGHT_PX[tt] as f32;
    let m = TUB_MARGIN_PX[tt] as f32;
    tub.body_box.left = tub.position_px.x + m;
    tub.body_box.bottom = tub.position_px.y + m;
    tub.body_box.right = (tub.position_px.x + w) - m;
    tub.body_box.top = tub.position_px.y + h;
}

pub fn update_kong_aabb(kd: &mut KongData) {
    kd.body_box.left = kd.center_px.x - KONG_BODY_HALF_WIDTH_PX;
    kd.body_box.right = kd.center_px.x + KONG_BODY_HALF_WIDTH_PX;
    kd.body_box.bottom = kd.center_px.y - KONG_BODY_HALF_HEIGHT_PX;
    kd.body_box.top = kd.center_px.y + KONG_BODY_HALF_HEIGHT_PX;
}

pub fn update_barrel_kong_aabb(kd: &mut BarrelKongData) {
    kd.body_box.left = kd.center_px.x - KONG_BODY_HALF_WIDTH_PX;
    kd.body_box.right = kd.center_px.x + KONG_BODY_HALF_WIDTH_PX;
    kd.body_box.bottom = kd.center_px.y - KONG_BODY_HALF_HEIGHT_PX;
    kd.body_box.top = kd.center_px.y + KONG_BODY_HALF_HEIGHT_PX;
}

pub fn select_wild_rebound_dir(wd: &WildData, jm: &JumpManData, rng: &mut Xorwow) -> Vec2f {
    let is_left = (wd.position_px.x + BARREL_WILD_HALF_WIDTH_PX) < WILD_LEFT_MARGIN_X;
    let is_right = (wd.position_px.x + BARREL_WILD_HALF_WIDTH_PX) > WILD_RIGHT_MARGIN_X;
    match wd.wild_type {
        WildType::Calm => {
            let lo = if is_left { NARROW_REBOUND_DOWN } else { 0 };
            let hi = if is_right {
                NARROW_REBOUND_DOWN
            } else {
                NARROW_REBOUND_DIRS_COUNT - 1
            };
            NARROW_REBOUND_DIRS[rng.uniform_usize(lo, hi)]
        }
        WildType::Drop if wd.rebound_count == 0 => WIDE_REBOUND_DIRS[WIDE_REBOUND_DOWN],
        WildType::Drop | WildType::Crazy => {
            let lo = if is_left { WIDE_REBOUND_DOWN } else { 0 };
            let hi = if is_right {
                WIDE_REBOUND_DOWN
            } else {
                WIDE_REBOUND_DIRS_COUNT - 1
            };
            WIDE_REBOUND_DIRS[rng.uniform_usize(lo, hi)]
        }
        WildType::Homing => {
            let wx = wd.position_px.x + BARREL_WILD_HALF_WIDTH_PX;
            let jx = jm.center_px.x;
            if (wx - 2.0) <= jx && jx <= (wx + 2.0) {
                WIDE_REBOUND_DIRS[WIDE_REBOUND_DOWN]
            } else if jx < wx {
                let mut dir = Vec2f::default();
                let mut dir_index = (WIDE_REBOUND_DOWN as isize) - 1;
                let mut homing_region_border = wx;
                while jx < homing_region_border && dir_index >= 0 {
                    dir = WIDE_REBOUND_DIRS[dir_index as usize];
                    dir_index -= 1;
                    homing_region_border -= WILD_HOMING_REGION_WIDTH_PX;
                }
                dir
            } else {
                let mut dir = Vec2f::default();
                let mut dir_index = WIDE_REBOUND_DOWN + 1;
                let mut homing_region_border = wx;
                while jx > homing_region_border && dir_index < WIDE_REBOUND_DIRS_COUNT {
                    dir = WIDE_REBOUND_DIRS[dir_index];
                    dir_index += 1;
                    homing_region_border += WILD_HOMING_REGION_WIDTH_PX;
                }
                dir
            }
        }
        WildType::Count => unreachable!(),
    }
}

pub fn set_mob_vulnerability(gd: &mut GameData, is_vulnerable: bool) {
    for mob in &mut gd.mobs {
        let frames = if is_vulnerable {
            MOB_VULNERABLE_ANIMATIONS[mob.mob_type as usize]
        } else {
            MOB_NORMAL_ANIMATIONS[mob.mob_type as usize]
        };
        mob.animation.initialise_loop(frames);
    }
}

pub fn light_oil_can(can: &mut OilCanData, birth_fireball: bool, audio: &mut dyn Audio) {
    can.state = OilCanState::LitHot;
    if birth_fireball {
        can.flags |= FLAG_OIL_CAN_BIRTH_FIREBALL;
    }
    can.flames_anim.initialise_loop(&HOT_FLAMES_ANIMATION);
    can.hot_clock_s = 0.0;
    audio.play_sound(SoundId::OilLight, 1.0, false, 1.0);
}

fn girder_sprite(color: GirderColor) -> SpriteId {
    match color {
        GirderColor::Red => SpriteId::GirderRed,
        GirderColor::Orange => SpriteId::GirderOrange,
        GirderColor::Blue => SpriteId::GirderBlue,
    }
}

pub fn spawn_girder(
    gd: &mut GameData,
    left_px: i32,
    surface_px: i32,
    width_blocks: i32,
    color: GirderColor,
    flags: u32,
) {
    gd.girders.push(GirderData {
        sid: girder_sprite(color),
        left_px,
        right_px: left_px + (width_blocks * BLOCK_SIZE_PX),
        surface_px,
        width_blocks,
        flags,
    });
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_elevator(
    gd: &mut GameData,
    left_px: i32,
    surface_px: i32,
    width_blocks: i32,
    move_displacement_px: i32,
    initial_phase: f32,
    color: GirderColor,
    dir: ElevatorDir,
    mode: ElevatorMode,
) {
    assert!(move_displacement_px != 0);
    let sid = girder_sprite(color);
    let initial_phase = initial_phase.clamp(0.0, 1.0);

    let (move_min_px, move_max_px, move_dir, move_pos_px) = match dir {
        ElevatorDir::Vertical => {
            if move_displacement_px > 0 {
                let min_p = surface_px;
                let max_p = surface_px + move_displacement_px;
                let pos = (min_p as f32 + (move_displacement_px as f32 * initial_phase)).round();
                (min_p, max_p, 1, pos)
            } else {
                let min_p = surface_px + move_displacement_px;
                let max_p = surface_px;
                let pos = (max_p as f32 + (move_displacement_px as f32 * initial_phase)).round();
                (min_p, max_p, -1, pos)
            }
        }
        ElevatorDir::Horizontal => {
            if move_displacement_px > 0 {
                let min_p = left_px;
                let max_p = left_px + move_displacement_px;
                let pos = (min_p as f32 + (move_displacement_px as f32 * initial_phase)).round();
                (min_p, max_p, 1, pos)
            } else {
                let min_p = left_px + move_displacement_px;
                let max_p = left_px;
                let pos = (max_p as f32 + (move_displacement_px as f32 * initial_phase)).round();
                (min_p, max_p, -1, pos)
            }
        }
    };

    let init_surface_px = if dir == ElevatorDir::Vertical {
        move_pos_px.round() as i32
    } else {
        surface_px
    };
    let init_left_px = if dir == ElevatorDir::Horizontal {
        move_pos_px.round() as i32
    } else {
        left_px
    };

    gd.elevators.push(ElevatorData {
        sid,
        left_px: init_left_px,
        right_px: init_left_px + (width_blocks * BLOCK_SIZE_PX),
        surface_px: init_surface_px,
        width_blocks,
        flags: 0,
        dir,
        mode,
        move_pos_px,
        move_min_px,
        move_max_px,
        last_move_dir: move_dir,
        move_dir,
        rest_clock_s: 0.0,
    });
}

pub fn spawn_ladder(
    gd: &mut GameData,
    left_px: i32,
    bottom_px: i32,
    height_blocks: i32,
    color: LadderColor,
    flags: u32,
) {
    let sid = match color {
        LadderColor::Cyan => SpriteId::LadderCyan,
        LadderColor::Yellow => SpriteId::LadderYellow,
        LadderColor::White => SpriteId::LadderWhite,
    };
    gd.ladders.push(LadderData {
        bottom_px: bottom_px as f32,
        top_px: bottom_px + (height_blocks * BLOCK_SIZE_PX),
        spine_px: left_px + BLOCK_HALF_SIZE_PX,
        flags,
        sid,
        left_px,
        height_blocks,
    });
}

pub fn spawn_moving_ladder(
    gd: &mut GameData,
    left_px: i32,
    bottom_px: i32,
    static_height_blocks: i32,
    moving_height_blocks: i32,
    color: LadderColor,
) {
    let (base_sid, wide_sid) = match color {
        LadderColor::Cyan => (SpriteId::LadderCyan, SpriteId::WideLadderCyan),
        LadderColor::Yellow => (SpriteId::LadderYellow, SpriteId::WideLadderYellow),
        LadderColor::White => (SpriteId::LadderWhite, SpriteId::WideLadderWhite),
    };
    gd.moving_ladders.push(MovingLadderData {
        left_px,
        top_px: bottom_px
            + (static_height_blocks * BLOCK_SIZE_PX)
            + (moving_height_blocks * BLOCK_SIZE_PX),
        spine_px: left_px + BLOCK_HALF_SIZE_PX,
        flags: 0,
        base_sid,
        wide_sid,
        static_height_blocks,
        moving_height_blocks,
        bottom_extended_px: bottom_px,
        bottom_contracted_px: bottom_px + (moving_height_blocks * BLOCK_SIZE_PX),
        bottom_px: bottom_px as f32,
        last_move_dir: -1,
        move_dir: 0,
        rest_clock_s: 0.0,
    });
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_conveyor(
    gd: &mut GameData,
    left_px: i32,
    right_px: i32,
    surface_px: i32,
    left_cap_left_px: i32,
    right_cap_left_px: i32,
    belt_left_px: i32,
    belt_width_blocks: i32,
    color: ConveyorColor,
) {
    assert!(left_px < right_px);
    let mut left_cap_anim = Animation::default();
    let mut right_cap_anim = Animation::default();
    let belt_block_sid = match color {
        ConveyorColor::Orange => {
            left_cap_anim.initialise_loop(&CONVEYOR_LEFT_CAP_ANIMATION);
            right_cap_anim.initialise_loop(&CONVEYOR_RIGHT_CAP_ANIMATION);
            SpriteId::ConveyorOrange
        }
    };
    gd.conveyors.push(ConveyorData {
        left_cap_anim,
        right_cap_anim,
        belt_block_sid,
        left_px,
        right_px,
        surface_px,
        left_cap_left_px,
        right_cap_left_px,
        belt_left_px,
        belt_width_blocks,
        belt_dir: LookDirection::Left,
    });
}

pub fn spawn_spring(gd: &mut GameData, path: &'static PathData, rng: &mut Xorwow) {
    assert!(path.len() >= 2);
    let displacement = path[1].position_px - path[0].position_px;
    let mut sd = SpringData {
        sid: SpriteId::SpringOpen,
        body_box: Default::default(),
        center_px: path[0].position_px,
        target_dir: norm(displacement),
        target_distance_px: displacement.length(),
        shift_x_px: rng.uniform_i32(-SPRING_MAX_PATH_SHIFT_X_PX, SPRING_MAX_PATH_SHIFT_X_PX)
            as f32,
        path,
        target_index: 0,
    };
    update_spring_body_box(&mut sd);
    gd.springs.push(sd);
}

pub fn spawn_tub(gd: &mut GameData, left_px: i32, bottom_px: i32, tub_type: TubType) {
    let sid = match tub_type {
        TubType::Cement => SpriteId::CementTub,
        TubType::Count => unreachable!(),
    };
    let mut td = TubData {
        tub_type,
        state: TubState::Resting,
        sid,
        position_px: Vec2f::new(left_px as f32, bottom_px as f32),
        velocity: Vec2f::default(),
        body_box: Default::default(),
    };
    update_tub_aabb(&mut td);
    gd.tubs.push(td);
}

pub fn spawn_prop(
    gd: &mut GameData,
    sid: SpriteId,
    left: f32,
    bottom: f32,
    is_bg: bool,
    flags: u32,
) {
    let p = Prop {
        sid,
        position_px: Vec2f::new(left, bottom),
        flags,
    };
    if is_bg {
        gd.bg_props.push(p);
    } else {
        gd.fg_props.push(p);
    }
}

pub fn spawn_barrel(
    gd: &mut GameData,
    position_px: Vec2f,
    look_dir: LookDirection,
    barrel_type: BarrelType,
) {
    let velocity = if look_dir == LookDirection::Left {
        Vec2f::new(-BARREL_SPEED_PX_PER_S, 0.0)
    } else {
        Vec2f::new(BARREL_SPEED_PX_PER_S, 0.0)
    };
    let animation_mode = if look_dir == LookDirection::Left {
        AnimationMode::ReverseLoop
    } else {
        AnimationMode::Loop
    };
    let anim_frames = match barrel_type {
        BarrelType::Common => &COMMON_BARREL_ROLLING,
        BarrelType::Blue => &BLUE_BARREL_ROLLING,
    };
    let mut animation = Animation::default();
    animation.initialise(anim_frames, animation_mode);
    let mut barrel = BarrelData {
        position_px,
        velocity,
        animation,
        look_dir,
        bounces_remaining: 0,
        fall_start_y: 0.0,
        barrel_type,
        state: BarrelState::Rolling,
        body_box: Default::default(),
        ladder_box: Default::default(),
        speed_reduced: false,
        start_ladder_y_px: 0.0,
    };
    update_barrel_body_box(&mut barrel);
    update_barrel_ladder_box(&mut barrel);
    gd.barrels.push(barrel);
}

pub fn spawn_wild(
    gd: &mut GameData,
    left_px: f32,
    bottom_px: f32,
    barrel_type: BarrelType,
    wild_type: WildType,
    rng: &mut Xorwow,
) {
    let mut wd = WildData {
        state: WildState::Falling,
        wild_type,
        barrel_type,
        position_px: Vec2f::new(left_px, bottom_px),
        speed_dir: Vec2f::default(),
        speed: WILD_SPEEDS[wild_type as usize] * WILD_SPEED_START_PERCENTAGE,
        animation: Animation::default(),
        body_box: Default::default(),
        last_rebound_y: 0.0,
        rebound_clock_s: 0.0,
        rebound_count: 0,
        flags: 0,
    };
    wd.speed_dir = select_wild_rebound_dir(&wd, &gd.jump_man, rng);
    let frames = match barrel_type {
        BarrelType::Common => &COMMON_WILD_ROLLING,
        BarrelType::Blue => &BLUE_WILD_ROLLING,
    };
    wd.animation.initialise_loop(frames);
    update_wild_body_box(&mut wd);
    gd.wilds.push(wd);
}

pub fn spawn_oil_can(gd: &mut GameData, left_px: i32, bottom_px: i32, start_lit: bool) {
    gd.oil_can.position_px = Vec2f::new(left_px as f32, bottom_px as f32);
    gd.oil_can.can_sid = SpriteId::OilCan;
    gd.oil_can.flames_anim.initialise_loop(&COLD_FLAMES_ANIMATION);
    gd.oil_can.state = if start_lit {
        OilCanState::LitCold
    } else {
        OilCanState::NotLit
    };
    gd.oil_can.hot_clock_s = 0.0;
    gd.oil_can.flags = 0;
    gd.oil_can.body_box.left = (left_px + OIL_CAN_MARGIN_PX) as f32;
    gd.oil_can.body_box.right = ((left_px + OIL_CAN_WIDTH_PX) - OIL_CAN_MARGIN_PX) as f32;
    gd.oil_can.body_box.bottom = (bottom_px + OIL_CAN_MARGIN_PX) as f32;
    gd.oil_can.body_box.top = (bottom_px + OIL_CAN_HEIGHT_PX) as f32;
}

pub fn spawn_hammer(gd: &mut GameData, position_px: Vec2f, num: HammerNumber) {
    let mut flags = 0;
    match num {
        HammerNumber::Hammer0 => flags |= FLAG_PICKUP_HAMMER_0,
        HammerNumber::Hammer1 => flags |= FLAG_PICKUP_HAMMER_1,
    }
    gd.pickups.push(PickupData {
        pickup_type: PickupType::Hammer,
        position_px,
        sid: SpriteId::HammerPickup,
        collect_box: crate::core::math::Aabb {
            left: position_px.x + PICKUP_COLLECT_MARGIN_PX,
            right: (position_px.x + HAMMER_PICKUP_WIDTH_PX) - PICKUP_COLLECT_MARGIN_PX,
            bottom: position_px.y + PICKUP_COLLECT_MARGIN_PX,
            top: (position_px.y + HAMMER_PICKUP_HEIGHT_PX) - PICKUP_COLLECT_MARGIN_PX,
        },
        flags,
    });
}

pub fn spawn_collectable(gd: &mut GameData, position_px: Vec2f, ctype: CollectableType) {
    let ct = ctype as usize;
    let sid = match ctype {
        CollectableType::Parasol => SpriteId::ParasolPickup,
        CollectableType::Bag => SpriteId::BagPickup,
        CollectableType::Hat => SpriteId::HatPickup,
        CollectableType::Count => unreachable!(),
    };
    gd.pickups.push(PickupData {
        pickup_type: PickupType::Collectable,
        position_px,
        sid,
        collect_box: crate::core::math::Aabb {
            left: position_px.x + PICKUP_COLLECT_MARGIN_PX,
            right: (position_px.x + COLLECTABLE_WIDTH_PX[ct]) - PICKUP_COLLECT_MARGIN_PX,
            bottom: position_px.y + PICKUP_COLLECT_MARGIN_PX,
            top: (position_px.y + COLLECTABLE_HEIGHT_PX[ct]) - PICKUP_COLLECT_MARGIN_PX,
        },
        flags: 0,
    });
}

pub fn spawn_mob(
    gd: &mut GameData,
    mob_type: MobType,
    center_px: Vec2f,
    look_dir: LookDirection,
    launch_velocity: Vec2f,
) {
    let mut animation = Animation::default();
    animation.initialise_loop(MOB_NORMAL_ANIMATIONS[mob_type as usize]);

    let (state, actual_dir, velocity) =
        if launch_velocity.x == 0.0 && launch_velocity.y == 0.0 {
            let speed = MOB_ROAM_SPEED_PX_PER_S[gd.difficulty_index()];
            let vx = if look_dir == LookDirection::Left {
                -speed
            } else {
                speed
            };
            (MobState::Roaming, look_dir, Vec2f::new(vx, 0.0))
        } else {
            let dir = if launch_velocity.x >= 0.0 {
                LookDirection::Right
            } else {
                LookDirection::Left
            };
            (MobState::Falling, dir, launch_velocity)
        };

    let mut mob = MobData {
        mob_type,
        state,
        animation,
        center_px,
        velocity,
        look_dir: actual_dir,
        body_box: Default::default(),
        ladder_box: Default::default(),
        left_feeler: Default::default(),
        right_feeler: Default::default(),
        bounce_y_px: 0.0,
        bounce_dir: 1,
        climb_start_y_px: 0.0,
        flags: 0,
    };
    update_mob_aabbs(&mut mob);
    gd.mobs.push(mob);
}

pub fn spawn_pauline(
    gd: &mut GameData,
    center_px: Vec2f,
    color: HelpColor,
    can_flip: bool,
) {
    gd.pauline.state = PaulineState::Idle;
    gd.pauline.idle_sid = SpriteId::PaulineIdle;
    gd.pauline
        .wiggle_anim
        .initialise(&PAULINE_WIGGLE_ANIMATION, AnimationMode::Once);
    gd.pauline.center_px = center_px;
    gd.pauline.help_clock_s = 0.0;
    gd.pauline.flags |= FLAG_PAULINE_VISIBLE;
    if can_flip {
        gd.pauline.flags |= FLAG_PAULINE_CAN_FLIP;
    }
    match color {
        HelpColor::Cyan => {
            gd.pauline.help_sid = SpriteId::HelpCyan;
            gd.pauline.help_flipped_sid = SpriteId::HelpFlippedCyan;
        }
        HelpColor::Blue => {
            gd.pauline.help_sid = SpriteId::HelpBlue;
            gd.pauline.help_flipped_sid = SpriteId::HelpFlippedBlue;
        }
        HelpColor::White => {
            gd.pauline.help_sid = SpriteId::HelpWhite;
            gd.pauline.help_flipped_sid = SpriteId::HelpFlippedWhite;
        }
    }
}

pub fn spawn_kong(gd: &mut GameData, center_px: Vec2f, on_conveyor: bool) {
    gd.kong.state = KongState::Frowny;
    gd.kong.animation.initialise_loop(&KONG_FROWNY);
    gd.kong.center_px = center_px;
    gd.kong.flags = if on_conveyor {
        FLAG_KONG_ALIVE | FLAG_KONG_ON_CONVEYOR
    } else {
        FLAG_KONG_ALIVE
    };
    update_kong_aabb(&mut gd.kong);
}

pub fn spawn_barrel_kong(
    gd: &mut GameData,
    center_px: Vec2f,
    roll_dir: LookDirection,
    force_blue: bool,
    force_wild: bool,
    force_drop_wild: bool,
) {
    gd.barrel_kong.state = BarrelKongState::Rest;
    gd.barrel_kong.kong_sid = SpriteId::KongFrowny;
    gd.barrel_kong.barrel_sid = SpriteId::CommonBarrel0;
    gd.barrel_kong.barrel_position_px = Vec2f::new(-100.0, 0.0);
    gd.barrel_kong.center_px = center_px;
    gd.barrel_kong.roll_dir = roll_dir;
    gd.barrel_kong.state_clock_s = 0.0;
    gd.barrel_kong.flags |= FLAG_BARREL_KONG_ALIVE;
    update_barrel_kong_aabb(&mut gd.barrel_kong);
    if force_blue {
        gd.barrel_kong.flags |= FLAG_BARREL_KONG_FORCE_BLUE_BARREL;
    }
    if force_wild {
        gd.barrel_kong.flags |= FLAG_BARREL_KONG_FORCE_WILD_ROLL;
    }
    if force_drop_wild {
        gd.barrel_kong.flags |= FLAG_BARREL_KONG_FORCE_DROP_WILD;
    }
}

pub fn spawn_jump_man(gd: &mut GameData, spawn_position_px: Vec2f, input: &InputState) {
    gd.jump_man.character = Character::Mario;
    gd.jump_man.state = JumpManState::Idle;
    gd.jump_man.look_dir = LookDirection::Right;
    gd.jump_man.center_px = spawn_position_px;
    gd.jump_man.velocity.zero();
    gd.jump_man.last_y_vel = 0.0;
    gd.jump_man.fall_start_y_px = spawn_position_px.y;
    gd.jump_man.hammer_timer_s = 0.0;
    gd.jump_man
        .animation
        .initialise_loop(JM_IDLE_ANIMATIONS[gd.jump_man.character as usize]);
    update_jump_man_feet_box(&mut gd.jump_man);
    update_jump_man_body_box(&mut gd.jump_man);
    update_jump_man_leap_box(&mut gd.jump_man, input);
    gd.jump_man.flags = 0;
    gd.active_climbable = None;
}

pub fn spawn_hit_anim(gd: &mut GameData, center_px: Vec2f) {
    gd.hit_anim.center_px = center_px;
    gd.hit_anim
        .animation
        .initialise(&HIT_ANIMATION, AnimationMode::Once);
}

pub fn spawn_score_popup(gd: &mut GameData, center_px: Vec2f, value: ScoreValue) {
    let sid = match value {
        ScoreValue::Score100 => SpriteId::Score100,
        ScoreValue::Score200 => SpriteId::Score200,
        ScoreValue::Score300 => SpriteId::Score300,
        ScoreValue::Score500 => SpriteId::Score500,
        ScoreValue::Score800 => SpriteId::Score800,
    };
    gd.popups.push(PopupData {
        sid,
        center_px,
        popup_clock_s: 0.0,
    });
}

pub fn spawn_bonus_box(gd: &mut GameData, position_px: Vec2f, color: BonusBoxColor) {
    gd.bonus_box.position_px = position_px;
    match color {
        BonusBoxColor::Pink => {
            gd.bonus_box.sid = SpriteId::PinkBonus;
            gd.bonus_box.normal_txt_color = TextColor::Cyan;
            gd.bonus_box.warning_txt_color = TextColor::Pink;
        }
        BonusBoxColor::Blue => {
            gd.bonus_box.sid = SpriteId::BlueBonus;
            gd.bonus_box.normal_txt_color = TextColor::Yellow;
            gd.bonus_box.warning_txt_color = TextColor::Blue;
        }
        BonusBoxColor::Orange => {
            gd.bonus_box.sid = SpriteId::OrangeBonus;
            gd.bonus_box.normal_txt_color = TextColor::White;
            gd.bonus_box.warning_txt_color = TextColor::Orange;
        }
    }
}

pub fn spawn_rivet(gd: &mut GameData, left_px: i32, bottom_px: i32) {
    let hit_body_box = crate::core::math::Aabb {
        left: left_px as f32 + RIVET_HIT_BOX_MARGIN_PX,
        right: left_px as f32 + RIVET_HIT_BOX_MARGIN_PX + RIVET_HIT_BOX_WIDTH_PX,
        bottom: bottom_px as f32 + RIVET_HIT_BOX_MARGIN_PX,
        top: bottom_px as f32 + RIVET_HIT_BOX_MARGIN_PX + RIVET_HIT_BOX_HEIGHT_PX,
    };
    let mut hit_jump_box = hit_body_box;
    hit_jump_box.bottom += RIVET_HIT_JUMP_OFFSET_Y_PX;
    hit_jump_box.top += RIVET_HIT_JUMP_OFFSET_Y_PX;

    gd.rivets.push(RivetData {
        sid: SpriteId::Rivet,
        left_px,
        bottom_px,
        surface_px: bottom_px + 1,
        hit_body_box,
        hit_jump_box,
        flags: 0,
    });
}

pub fn clear_static_world(gd: &mut GameData) {
    gd.girders.clear();
    gd.elevators.clear();
    gd.ladders.clear();
    gd.moving_ladders.clear();
    gd.conveyors.clear();
    gd.fg_props.clear();
    gd.bg_props.clear();
    gd.animated_props.clear();
    spawn_oil_can(gd, -100, -100, false);
    gd.kong.flags = 0;
    gd.barrel_kong.flags = 0;
    gd.pauline.flags = 0;
}

pub fn clear_dynamic_world(gd: &mut GameData) {
    gd.barrels.clear();
    gd.wilds.clear();
    gd.mobs.clear();
    gd.pickups.clear();
    gd.tubs.clear();
    gd.springs.clear();
    gd.popups.clear();
    gd.rivets.clear();
}

pub fn clear_world_actors(gd: &mut GameData) {
    gd.jump_man.flags |= FLAG_JM_DEAD;
    gd.kong.flags = 0;
    gd.barrel_kong.flags = 0;
    gd.pauline.flags = 0;
}
