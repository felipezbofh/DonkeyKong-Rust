use crate::assets::animations::{
    BLUE_BARREL_ROLLING, COLD_FLAMES_ANIMATION, COMMON_BARREL_ROLLING, KONG_BEAT_CHEST, KONG_FROWNY,
};
use crate::assets::sounds::{SoundId, SoundPlayId};
use crate::assets::sprites::{draw_centered_sprite, draw_sprite, SpriteId};
use crate::backend::{Audio, Renderer, Rgb};
use crate::core::animation::{
    AnimationMode, ANIM_FRAME_FLIP_X, ANIM_FRAME_FLIP_Y,
};
use crate::core::global::GlobalSettings;
use crate::core::input::{Action, InputState};
use crate::core::math::{
    is_collision, is_collision_hline, is_collision_point, norm, Aabb, Vec2f,
};
use crate::core::rand::Xorwow;
use crate::game::constants::*;
use crate::game::types::*;
use crate::game::world::*;

#[derive(Debug, Default)]
pub struct PlaySoundHandles {
    pid_music: Option<SoundPlayId>,
    pid_run: Option<SoundPlayId>,
    pid_countdown: Option<SoundPlayId>,
}

impl PlaySoundHandles {
    pub fn stop_music(&mut self, audio: &mut dyn Audio) {
        audio.stop_sound(self.pid_music.take());
    }

    pub fn play_music(&mut self, track: MusicTrack, audio: &mut dyn Audio) {
        self.stop_music(audio);
        let snd = match track {
            MusicTrack::One => SoundId::Music1,
            MusicTrack::Two => SoundId::Music2,
            MusicTrack::Hammer => SoundId::MusicHammer,
        };
        self.pid_music = audio.play_sound(snd, 1.0, true, 1.0);
    }

    pub fn stop_run_sound(&mut self, audio: &mut dyn Audio) {
        audio.stop_sound(self.pid_run.take());
    }

    pub fn start_run_sound(&mut self, audio: &mut dyn Audio) {
        self.stop_run_sound(audio);
        self.pid_run = audio.play_sound(SoundId::Run, 1.0, true, 1.0);
    }

    pub fn stop_climb_sound(&mut self, audio: &mut dyn Audio) {
        audio.stop_sound(self.pid_run.take());
    }

    pub fn start_climb_sound(&mut self, audio: &mut dyn Audio) {
        self.stop_climb_sound(audio);
        self.pid_run = audio.play_sound(SoundId::Run, 0.8, true, 1.0);
    }

    pub fn stop_countdown_sound(&mut self, audio: &mut dyn Audio) {
        audio.stop_sound(self.pid_countdown.take());
    }

    pub fn start_countdown_sound(&mut self, audio: &mut dyn Audio) {
        self.stop_run_sound(audio);
        self.stop_countdown_sound(audio);
        self.pid_countdown = audio.play_sound(SoundId::Countdown, 1.0, true, 1.0);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SupportType {
    None,
    Girder,
    Conveyor,
}

#[derive(Debug, Clone, Copy)]
struct Support {
    support_type: SupportType,
    surface_px: i32,
    surface_velocity: Vec2f,
    flags: u32,
}

impl Default for Support {
    fn default() -> Self {
        Self {
            support_type: SupportType::None,
            surface_px: 0,
            surface_velocity: Vec2f::default(),
            flags: 0,
        }
    }
}

fn find_support(gd: &GameData, supported: &Aabb) -> Support {
    for conveyor in &gd.conveyors {
        if is_collision_hline(
            supported,
            conveyor.left_px as f32,
            conveyor.right_px as f32,
            conveyor.surface_px as f32,
        ) {
            let belt_speed_x = if conveyor.belt_dir == LookDirection::Left {
                -CONVEYOR_BELT_SPEED_PX_PER_S
            } else {
                CONVEYOR_BELT_SPEED_PX_PER_S
            };
            return Support {
                support_type: SupportType::Conveyor,
                surface_px: conveyor.surface_px,
                surface_velocity: Vec2f::new(belt_speed_x, 0.0),
                flags: 0,
            };
        }
    }

    for elevator in &gd.elevators {
        if is_collision_hline(
            supported,
            elevator.left_px as f32,
            elevator.right_px as f32,
            elevator.surface_px as f32,
        ) {
            return Support {
                support_type: SupportType::Girder,
                surface_px: elevator.surface_px,
                surface_velocity: Vec2f::default(),
                flags: 0,
            };
        }
    }

    for rivet in &gd.rivets {
        if is_collision_hline(
            supported,
            rivet.left_px as f32,
            (rivet.left_px + RIVET_WIDTH_PX) as f32,
            rivet.surface_px as f32,
        ) {
            return Support {
                support_type: SupportType::Girder,
                surface_px: rivet.surface_px,
                surface_velocity: Vec2f::default(),
                flags: 0,
            };
        }
    }

    let mut active_girder: Option<&GirderData> = None;
    for girder in &gd.girders {
        if is_collision_hline(
            supported,
            girder.left_px as f32,
            girder.right_px as f32,
            girder.surface_px as f32,
        ) {
            match active_girder {
                None => active_girder = Some(girder),
                Some(prev) if girder.surface_px < prev.surface_px => {
                    active_girder = Some(girder);
                    break;
                }
                _ => {}
            }
        }
    }
    if let Some(girder) = active_girder {
        return Support {
            support_type: SupportType::Girder,
            surface_px: girder.surface_px,
            surface_velocity: Vec2f::default(),
            flags: girder.flags,
        };
    }

    Support::default()
}

/// Returns `(Some(ladder_idx), is_at_bottom)`.
fn find_ladder(ladders: &[LadderData], climber: &Aabb) -> (Option<usize>, bool) {
    for (idx, ladder) in ladders.iter().enumerate() {
        if is_collision_point(
            climber,
            Vec2f::new(ladder.spine_px as f32, ladder.top_px as f32),
        ) {
            return (Some(idx), true);
        }
        if is_collision_point(
            climber,
            Vec2f::new(ladder.spine_px as f32, ladder.bottom_px as i32 as f32),
        ) {
            return (Some(idx), false);
        }
    }
    (None, false)
}

/// Returns `(Some(ClimbableRef), is_at_bottom)`.
fn find_climbable(gd: &GameData, climber: &Aabb) -> (Option<ClimbableRef>, bool) {
    for (idx, ladder) in gd.ladders.iter().enumerate() {
        if is_collision_point(
            climber,
            Vec2f::new(ladder.spine_px as f32, ladder.top_px as f32),
        ) {
            return (Some(ClimbableRef::Ladder(idx)), true);
        }
        if is_collision_point(
            climber,
            Vec2f::new(ladder.spine_px as f32, ladder.bottom_px as i32 as f32),
        ) {
            return (Some(ClimbableRef::Ladder(idx)), false);
        }
    }

    for (idx, ladder) in gd.moving_ladders.iter().enumerate() {
        if is_collision_point(
            climber,
            Vec2f::new(ladder.spine_px as f32, ladder.top_px as f32),
        ) {
            return (Some(ClimbableRef::MovingLadder(idx)), true);
        }
        if is_collision_point(
            climber,
            Vec2f::new(ladder.spine_px as f32, ladder.bottom_px as i32 as f32),
        ) {
            return (Some(ClimbableRef::MovingLadder(idx)), false);
        }
    }

    (None, false)
}

fn jm_support_required(jm: &JumpManData) -> bool {
    matches!(
        jm.state,
        JumpManState::Idle | JumpManState::Running | JumpManState::Jumping
    )
}

fn jm_ladder_required(jm: &JumpManData) -> bool {
    matches!(jm.state, JumpManState::Idle | JumpManState::Running)
}

fn jm_start_idle(jm: &mut JumpManData) {
    use crate::assets::animations::{
        JM_IDLE_ANIMATIONS, JM_IDLE_EXPIRING_HAMMERING_ANIMATIONS, JM_IDLE_HAMMERING_ANIMATIONS,
    };
    jm.velocity.zero();
    let ch = jm.character as usize;
    let frames = if (jm.flags & FLAG_JM_HAMMERING) != 0 {
        if (jm.flags & FLAG_JM_HAMMER_EXPIRING) != 0 {
            JM_IDLE_EXPIRING_HAMMERING_ANIMATIONS[ch]
        } else {
            JM_IDLE_HAMMERING_ANIMATIONS[ch]
        }
    } else {
        JM_IDLE_ANIMATIONS[ch]
    };
    jm.animation.initialise_loop(frames);
    jm.state = JumpManState::Idle;
}

fn jm_start_run_right(jm: &mut JumpManData) {
    use crate::assets::animations::{
        JM_RUN_ANIMATIONS, JM_RUN_EXPIRING_HAMMERING_ANIMATIONS, JM_RUN_HAMMERING_ANIMATIONS,
    };
    jm.velocity = Vec2f::new(JUMP_MAN_RUN_SPEED_PX_PER_S, 0.0);
    let ch = jm.character as usize;
    let frames = if (jm.flags & FLAG_JM_HAMMERING) != 0 {
        if (jm.flags & FLAG_JM_HAMMER_EXPIRING) != 0 {
            JM_RUN_EXPIRING_HAMMERING_ANIMATIONS[ch]
        } else {
            JM_RUN_HAMMERING_ANIMATIONS[ch]
        }
    } else {
        JM_RUN_ANIMATIONS[ch]
    };
    jm.animation.initialise_loop(frames);
    jm.look_dir = LookDirection::Right;
    jm.state = JumpManState::Running;
}

fn jm_start_run_left(jm: &mut JumpManData) {
    use crate::assets::animations::{
        JM_RUN_ANIMATIONS, JM_RUN_EXPIRING_HAMMERING_ANIMATIONS, JM_RUN_HAMMERING_ANIMATIONS,
    };
    jm.velocity = Vec2f::new(-JUMP_MAN_RUN_SPEED_PX_PER_S, 0.0);
    let ch = jm.character as usize;
    let frames = if (jm.flags & FLAG_JM_HAMMERING) != 0 {
        if (jm.flags & FLAG_JM_HAMMER_EXPIRING) != 0 {
            JM_RUN_EXPIRING_HAMMERING_ANIMATIONS[ch]
        } else {
            JM_RUN_HAMMERING_ANIMATIONS[ch]
        }
    } else {
        JM_RUN_ANIMATIONS[ch]
    };
    jm.animation.initialise_loop(frames);
    jm.look_dir = LookDirection::Left;
    jm.state = JumpManState::Running;
}

fn jm_start_dying(jm: &mut JumpManData) {
    use crate::assets::animations::JM_DYING_ANIMATIONS;
    jm.velocity.zero();
    jm.animation
        .initialise(JM_DYING_ANIMATIONS[jm.character as usize], AnimationMode::Once);
    jm.state = JumpManState::Dying;
}

fn jm_start_climbing_up(jm: &mut JumpManData, ladder_spine_px: i32) {
    use crate::assets::animations::JM_CLIMBING_ANIMATIONS;
    jm.center_px.x = ladder_spine_px as f32;
    jm.animation
        .initialise_loop(JM_CLIMBING_ANIMATIONS[jm.character as usize]);
    jm.velocity = Vec2f::new(0.0, -JUMP_MAN_CLIMB_SPEED_PX_PER_S);
    jm.state = JumpManState::Climbing;
}

fn jm_start_climbing_down(jm: &mut JumpManData) {
    use crate::assets::animations::JM_CLIMBING_ANIMATIONS;
    jm.animation
        .initialise_loop(JM_CLIMBING_ANIMATIONS[jm.character as usize]);
    jm.velocity = Vec2f::new(0.0, JUMP_MAN_CLIMB_SPEED_PX_PER_S);
    jm.state = JumpManState::Climbing;
}

fn jm_start_climb_idle(jm: &mut JumpManData) {
    use crate::assets::animations::JM_CLIMB_IDLE_ANIMATIONS;
    jm.animation
        .initialise_loop(JM_CLIMB_IDLE_ANIMATIONS[jm.character as usize]);
    jm.velocity.zero();
    jm.state = JumpManState::ClimbingIdle;
}

fn jm_stand_on_support(jm: &mut JumpManData, s: Support) {
    jm.center_px.y = s.surface_px as f32 - JUMP_MAN_HALF_HEIGHT_PX;
}

fn is_jm_above_barrel(jm: &JumpManData, bd: &BarrelData, height_offset_px: f32) -> bool {
    jm.center_px.y - JUMP_MAN_HALF_HEIGHT_PX
        < (bd.position_px.y + BARREL_HEIGHT_PX) - height_offset_px
}

fn use_ladder(
    gd: &GameData,
    bd: &BarrelData,
    ld: &LadderData,
    input: &InputState,
    rng: &mut Xorwow,
) -> bool {
    if gd.oil_can.state == OilCanState::NotLit {
        return true;
    }
    if is_jm_above_barrel(&gd.jump_man, bd, 0.0) {
        return false;
    }
    let r = rng.uniform_i32(0, 255);
    if (r % 4) >= (gd.difficulty / 2) + 1 {
        return false;
    }
    let is_move_left = input.is_action_triggered(Action::MoveLeft);
    let is_move_right = input.is_action_triggered(Action::MoveRight);
    if ld.spine_px as f32 == gd.jump_man.center_px.x
        || (bd.position_px.x < gd.jump_man.center_px.x && is_move_left)
        || (bd.position_px.x > gd.jump_man.center_px.x && is_move_right)
    {
        return true;
    }
    (r & 0x18) == 0
}

fn reverse_barrel(barrel: &mut BarrelData) {
    barrel.look_dir = if barrel.look_dir == LookDirection::Left {
        LookDirection::Right
    } else {
        LookDirection::Left
    };
    barrel.velocity.x = if barrel.look_dir == LookDirection::Left {
        -BARREL_SPEED_PX_PER_S
    } else {
        BARREL_SPEED_PX_PER_S
    };
    let anim_mode = if barrel.look_dir == LookDirection::Left {
        AnimationMode::ReverseLoop
    } else {
        AnimationMode::Loop
    };
    let frames = match barrel.barrel_type {
        BarrelType::Common => &COMMON_BARREL_ROLLING,
        BarrelType::Blue => &BLUE_BARREL_ROLLING,
    };
    barrel.animation.initialise(frames, anim_mode);
}

fn reverse_mob(mob: &mut MobData, mob_roam_speed_px_per_s: f32) {
    mob.look_dir = if mob.look_dir == LookDirection::Left {
        LookDirection::Right
    } else {
        LookDirection::Left
    };
    mob.velocity.x = if mob.look_dir == LookDirection::Left {
        -mob_roam_speed_px_per_s
    } else {
        mob_roam_speed_px_per_s
    };
}

fn update_conveyors(gd: &mut GameData, dt_s: f32, rng: &mut Xorwow) {
    use crate::assets::animations::{CONVEYOR_LEFT_CAP_ANIMATION, CONVEYOR_RIGHT_CAP_ANIMATION};
    if gd.conveyors.is_empty() {
        return;
    }
    for conveyor in &mut gd.conveyors {
        conveyor.left_cap_anim.update(dt_s);
        conveyor.right_cap_anim.update(dt_s);
    }
    gd.conveyor_tick_clock_s += dt_s;
    if gd.conveyor_tick_clock_s > CONVEYOR_TICK_INTERVAL_S {
        gd.conveyor_tick_clock_s = 0.0;
        for conveyor in &mut gd.conveyors {
            if rng.uniform_i32(1, CONVEYOR_REVERSE_CHANCE) == 1 {
                conveyor.belt_dir = if conveyor.belt_dir == LookDirection::Left {
                    LookDirection::Right
                } else {
                    LookDirection::Left
                };
                let anim_mode = if conveyor.belt_dir == LookDirection::Left {
                    AnimationMode::ReverseLoop
                } else {
                    AnimationMode::Loop
                };
                conveyor
                    .left_cap_anim
                    .initialise(&CONVEYOR_LEFT_CAP_ANIMATION, anim_mode);
                conveyor
                    .right_cap_anim
                    .initialise(&CONVEYOR_RIGHT_CAP_ANIMATION, anim_mode);
            }
        }
    }
}

fn update_moving_ladders(gd: &mut GameData, dt_s: f32) {
    for ladder in &mut gd.moving_ladders {
        ladder.bottom_px += MOVING_LADDER_SPEED_PX_PER_S * (ladder.move_dir as f32) * dt_s;
        if ladder.move_dir > 0 {
            if ladder.bottom_px > ladder.bottom_contracted_px as f32 {
                ladder.bottom_px = ladder.bottom_contracted_px as f32;
                ladder.last_move_dir = ladder.move_dir;
                ladder.move_dir = 0;
                ladder.rest_clock_s = 0.0;
            }
        } else if ladder.move_dir < 0 {
            if ladder.bottom_px < ladder.bottom_extended_px as f32 {
                ladder.bottom_px = ladder.bottom_extended_px as f32;
                ladder.last_move_dir = ladder.move_dir;
                ladder.move_dir = 0;
                ladder.rest_clock_s = 0.0;
                ladder.flags = 0;
            }
        } else {
            ladder.rest_clock_s += dt_s;
            if ladder.rest_clock_s > MOVING_LADDER_REST_DURATION_S {
                ladder.move_dir = ladder.last_move_dir * -1;
                ladder.flags |= FLAG_CLIMBABLE_NO_TOP;
            }
        }
    }
}

fn update_elevators(gd: &mut GameData, dt_s: f32) {
    for elevator in &mut gd.elevators {
        elevator.move_pos_px += ELEVATOR_SPEED_PX_PER_S * (elevator.move_dir as f32) * dt_s;
        if elevator.move_dir > 0 {
            if elevator.move_pos_px > elevator.move_max_px as f32 {
                if elevator.mode == ElevatorMode::Repeat {
                    elevator.move_pos_px = elevator.move_min_px as f32
                        + (elevator.move_pos_px - elevator.move_max_px as f32);
                } else {
                    elevator.last_move_dir = elevator.move_dir;
                    elevator.move_dir = 0;
                    elevator.move_pos_px = elevator.move_max_px as f32;
                }
            }
        } else if elevator.move_dir < 0 {
            if elevator.move_pos_px < elevator.move_min_px as f32 {
                if elevator.mode == ElevatorMode::Repeat {
                    elevator.move_pos_px = elevator.move_max_px as f32
                        + (elevator.move_pos_px - elevator.move_min_px as f32);
                } else {
                    elevator.last_move_dir = elevator.move_dir;
                    elevator.move_dir = 0;
                    elevator.move_pos_px = elevator.move_min_px as f32;
                }
            }
        } else {
            elevator.rest_clock_s += dt_s;
            if elevator.rest_clock_s > ELEVATOR_REST_DURATION_S {
                elevator.move_dir = elevator.last_move_dir * -1;
                elevator.rest_clock_s = 0.0;
            }
        }
        if elevator.dir == ElevatorDir::Vertical {
            elevator.surface_px = elevator.move_pos_px.round() as i32;
        } else {
            elevator.left_px = elevator.move_pos_px.round() as i32;
            elevator.right_px = elevator.left_px + (elevator.width_blocks * BLOCK_SIZE_PX);
        }
    }
}

fn update_springs(gd: &mut GameData, dt_s: f32, audio: &mut dyn Audio) {
    for spring in &mut gd.springs {
        let distance = SPRING_SPEED_PX_PER_S * dt_s;
        if distance >= spring.target_distance_px {
            let overflow = distance - spring.target_distance_px;
            spring.center_px += spring.target_dir * spring.target_distance_px;
            let point_flags = spring.path[spring.target_index].flags;
            if (point_flags & FLAG_OPEN_SPRING) != 0 {
                spring.sid = SpriteId::SpringOpen;
            } else if (point_flags & FLAG_CLOSE_SPRING) != 0 {
                spring.sid = SpriteId::SpringClosed;
            }
            if (point_flags & FLAG_CLOSE_SPRING) != 0 {
                audio.play_sound(SoundId::SpringBounce, 1.0, false, SPRING_BOUNCE_GAIN);
            } else if (point_flags & FLAG_FALL_SPRING) != 0 {
                audio.play_sound(SoundId::SpringFall, 1.0, false, SPRING_FALL_GAIN);
            }
            spring.target_index += 1;
            if spring.target_index >= spring.path.len() {
                spring.target_index = 1;
                spring.center_px = spring.path[0].position_px;
            }
            let displacement = spring.path[spring.target_index].position_px - spring.center_px;
            spring.target_dir = norm(displacement);
            spring.target_distance_px = displacement.length() - overflow;
            spring.center_px += spring.target_dir * overflow;
        } else {
            spring.center_px += spring.target_dir * distance;
            spring.target_distance_px -= distance;
        }
        update_spring_body_box(spring);
    }
}

fn update_tubs(gd: &mut GameData, dt_s: f32) {
    for i in 0..gd.tubs.len() {
        let support = find_support(gd, &gd.tubs[i].body_box);
        let tub = &mut gd.tubs[i];
        if support.support_type != SupportType::None {
            tub.state = TubState::Resting;
            tub.position_px.y = support.surface_px as f32 - TUB_HEIGHT_PX[tub.tub_type as usize] as f32;
            tub.velocity.y = 0.0;
        } else {
            tub.state = TubState::Falling;
        }
        if tub.state == TubState::Falling {
            tub.velocity.y += TUB_GRAVITY_PX_PER_S2 * dt_s;
        }
        let mut net_velocity = tub.velocity;
        if support.support_type == SupportType::Conveyor {
            net_velocity += support.surface_velocity;
        }
        tub.position_px += net_velocity * dt_s;
        update_tub_aabb(tub);
    }

    gd.tubs.retain(|tub| {
        !(tub.state == TubState::Falling
            && (tub.position_px.x < 0.0 || tub.position_px.x > WORLD_WIDTH_PX as f32))
    });
}

fn update_jump_man(
    gd: &mut GameData,
    dt_s: f32,
    input: &InputState,
    global: &GlobalSettings,
    audio: &mut dyn Audio,
    snd_handles: &mut PlaySoundHandles,
) {
    use crate::assets::animations::{
        JM_CLIMB_OFF_ANIMATIONS, JM_HIT_ANIMATIONS, JM_IDLE_ANIMATIONS,
        JM_IDLE_EXPIRING_HAMMERING_ANIMATIONS, JM_JUMP_ANIMATIONS, JM_RUN_ANIMATIONS,
        JM_RUN_EXPIRING_HAMMERING_ANIMATIONS,
    };

    let last_state = gd.jump_man.state;

    let support = if jm_support_required(&gd.jump_man) {
        find_support(gd, &gd.jump_man.feet_box)
    } else {
        Support::default()
    };

    let mut is_at_climbable_bottom = false;
    if jm_ladder_required(&gd.jump_man) {
        let (climbable, at_bottom) = find_climbable(gd, &gd.jump_man.feet_box);
        gd.active_climbable = climbable;
        is_at_climbable_bottom = at_bottom;
    }

    let climbable_view = gd.active_climbable.map(|cref| gd.get_climbable(cref));

    let jm = &mut gd.jump_man;
    match jm.state {
        JumpManState::Idle | JumpManState::Running => {
            let mut is_state_change = false;
            if support.support_type != SupportType::None {
                jm_stand_on_support(jm, support);
            } else {
                jm.state = JumpManState::Jumping;
                jm.fall_start_y_px = jm.center_px.y;
                jm.velocity.x = 0.0;
                if (jm.flags & FLAG_JM_HAMMERING) == 0 {
                    jm.animation
                        .initialise_loop(JM_JUMP_ANIMATIONS[jm.character as usize]);
                }
                is_state_change = true;
            }

            if !is_state_change
                && (jm.flags & FLAG_JM_HAMMERING) == 0
                && input.is_action_triggered(Action::Jump)
            {
                jm.velocity += Vec2f::new(0.0, -1.0) * JUMP_MAN_JUMP_SPEED_PX_PER_S;
                jm.velocity.x *= JUMP_MAN_JUMP_X_SPEED_SCALE;
                jm.animation
                    .initialise_loop(JM_JUMP_ANIMATIONS[jm.character as usize]);
                jm.fall_start_y_px = jm.center_px.y;
                jm.state = JumpManState::Jumping;
                audio.play_sound(SoundId::Jump, 1.0, false, 1.0);
            }

            if !is_state_change && (jm.flags & FLAG_JM_HAMMERING) == 0 {
                if let Some(climbable) = climbable_view {
                    if is_at_climbable_bottom && input.is_action_triggered(Action::ClimbUp) {
                        jm_start_climbing_up(jm, climbable.spine_px);
                        is_state_change = true;
                    } else if !is_at_climbable_bottom
                        && input.is_action_triggered(Action::ClimbDown)
                    {
                        jm.velocity.zero();
                        jm.center_px.x = climbable.spine_px as f32;
                        jm.center_px.y = climbable.bottom_px;
                        jm.animation.initialise(
                            JM_CLIMB_OFF_ANIMATIONS[jm.character as usize],
                            AnimationMode::ReverseOnce,
                        );
                        jm.state = JumpManState::ClimbingOnTop;
                        is_state_change = true;
                    }
                }
            }
            let _ = is_state_change;

            let is_move_left = input.is_action_triggered(Action::MoveLeft);
            let is_move_right = input.is_action_triggered(Action::MoveRight);
            if jm.state == JumpManState::Idle {
                if is_move_left && !is_move_right {
                    jm_start_run_left(jm);
                } else if !is_move_left && is_move_right {
                    jm_start_run_right(jm);
                }
            } else if jm.state == JumpManState::Running {
                if is_move_left == is_move_right {
                    jm_start_idle(jm);
                } else if is_move_left && jm.look_dir == LookDirection::Right {
                    jm_start_run_left(jm);
                } else if is_move_right && jm.look_dir == LookDirection::Left {
                    jm_start_run_right(jm);
                }
            }
        }
        JumpManState::Jumping => {
            if support.support_type != SupportType::None && jm.velocity.y > 0.0 {
                jm_stand_on_support(jm, support);
                let mut fall_y_delta_px = jm.center_px.y - jm.fall_start_y_px;
                if global.is_jm_invulnerable {
                    fall_y_delta_px = 0.0;
                }
                if fall_y_delta_px > JUMP_MAN_SPLAT_HEIGHT_PX {
                    gd.flags |= FLAG_JUMP_MAN_HIT | FLAG_GAME_FROZEN;
                    jm.animation
                        .initialise_loop(JM_HIT_ANIMATIONS[jm.character as usize]);
                    snd_handles.stop_music(audio);
                    snd_handles.stop_run_sound(audio);
                    audio.play_sound(SoundId::Fall, 1.0, false, 1.0);
                    audio.play_sound(SoundId::Death, 1.0, false, DEATH_SOUND_GAIN);
                } else {
                    jm_start_idle(jm);
                }
            }
        }
        JumpManState::ClimbingIdle => {
            let is_climb_up = input.is_action_triggered(Action::ClimbUp);
            let is_climb_down = input.is_action_triggered(Action::ClimbDown);
            let climbable = climbable_view.expect("active climbable must exist while climbing");
            if jm.center_px.y <= climbable.bottom_px {
                jm.center_px.y = climbable.bottom_px;
            }
            if is_climb_up && !is_climb_down {
                jm_start_climbing_up(jm, climbable.spine_px);
            } else if is_climb_down && !is_climb_up {
                jm_start_climbing_down(jm);
            }
        }
        JumpManState::Climbing => {
            let is_climb_up = input.is_action_triggered(Action::ClimbUp);
            let is_climb_down = input.is_action_triggered(Action::ClimbDown);
            let climbable = climbable_view.expect("active climbable must exist while climbing");
            if is_climb_up == is_climb_down {
                jm_start_climb_idle(jm);
            } else if is_climb_up {
                if jm.center_px.y <= climbable.bottom_px {
                    if (climbable.flags & FLAG_CLIMBABLE_NO_TOP) != 0 {
                        jm.center_px.y = climbable.bottom_px;
                    } else {
                        jm.velocity.zero();
                        jm.animation.initialise(
                            JM_CLIMB_OFF_ANIMATIONS[jm.character as usize],
                            AnimationMode::Once,
                        );
                        jm.state = JumpManState::ClimbingOffTop;
                    }
                }
            } else if jm.feet_box.top >= climbable.top_px as f32 {
                jm_start_idle(jm);
                gd.active_climbable = None;
            }
        }
        JumpManState::ClimbingOnTop => {
            if jm.animation.is_done() {
                jm_start_climbing_down(jm);
            }
        }
        JumpManState::ClimbingOffTop => {
            if jm.animation.is_done() {
                let climbable =
                    climbable_view.expect("active climbable must exist while climbing off top");
                jm.center_px.y = climbable.bottom_px - JUMP_MAN_HALF_HEIGHT_PX;
                jm_start_idle(jm);
                gd.active_climbable = None;
            }
        }
        JumpManState::Dying => {}
    }

    // Handle hammer countdown.
    if (gd.jump_man.flags & FLAG_JM_HAMMERING) != 0 {
        gd.jump_man.hammer_timer_s -= dt_s;
        if gd.jump_man.hammer_timer_s < 0.0 {
            gd.jump_man.flags &= !(FLAG_JM_HAMMERING | FLAG_JM_HAMMER_EXPIRING);
            snd_handles.stop_music(audio);
            let track = gd.current_stage.expect("current stage").music_track;
            snd_handles.play_music(track, audio);
            set_mob_vulnerability(gd, false);
            let ch = gd.jump_man.character as usize;
            let frames = if gd.jump_man.state == JumpManState::Running {
                JM_RUN_ANIMATIONS[ch]
            } else {
                JM_IDLE_ANIMATIONS[ch]
            };
            gd.jump_man.animation.initialise_loop(frames);
            if gd.jump_man.state == JumpManState::Running {
                snd_handles.start_run_sound(audio);
            }
        } else if (gd.jump_man.flags & FLAG_JM_HAMMER_EXPIRING) == 0
            && gd.jump_man.hammer_timer_s < JUMP_MAN_HAMMER_EXPIRING_DURATION_S
        {
            let ch = gd.jump_man.character as usize;
            let frames = if gd.jump_man.state == JumpManState::Running
                || gd.jump_man.state == JumpManState::Jumping
            {
                JM_RUN_EXPIRING_HAMMERING_ANIMATIONS[ch]
            } else {
                JM_IDLE_EXPIRING_HAMMERING_ANIMATIONS[ch]
            };
            gd.jump_man.animation.initialise_loop(frames);
            gd.jump_man.flags |= FLAG_JM_HAMMER_EXPIRING;
        }
    }

    let new_state = gd.jump_man.state;
    if last_state != new_state {
        if last_state == JumpManState::Running {
            snd_handles.stop_run_sound(audio);
        }
        if new_state == JumpManState::Running {
            snd_handles.start_run_sound(audio);
        }
        if last_state == JumpManState::Climbing {
            snd_handles.stop_climb_sound(audio);
        }
        if new_state == JumpManState::Climbing {
            snd_handles.start_climb_sound(audio);
        }
    }

    let jm = &mut gd.jump_man;
    jm.animation.update(dt_s);

    if jm.state == JumpManState::Jumping {
        jm.velocity.y += JUMP_MAN_GRAVITY_PX_PER_S2 * dt_s;
        if (jm.center_px.x - JUMP_MAN_HALF_WIDTH_PX < 0.0 && jm.velocity.x < 0.0)
            || (jm.center_px.x + JUMP_MAN_HALF_WIDTH_PX > WORLD_WIDTH_PX as f32
                && jm.velocity.x > 0.0)
        {
            jm.velocity.x *= -1.0;
            jm.look_dir = if jm.look_dir == LookDirection::Left {
                LookDirection::Right
            } else {
                LookDirection::Left
            };
        }
    }
    let mut net_velocity = jm.velocity;
    if support.support_type == SupportType::Conveyor {
        net_velocity += support.surface_velocity;
    }
    if (jm.center_px.x - JUMP_MAN_HALF_WIDTH_PX < 0.0 && net_velocity.x < 0.0)
        || (jm.center_px.x + JUMP_MAN_HALF_WIDTH_PX > WORLD_WIDTH_PX as f32
            && net_velocity.x > 0.0)
    {
        net_velocity.x = 0.0;
    }
    jm.center_px += net_velocity * dt_s;
    update_jump_man_feet_box(jm);
    update_jump_man_body_box(jm);
    update_jump_man_leap_box(jm, input);
    update_jump_man_hammer_box(jm);
}

fn update_pauline(gd: &mut GameData, dt_s: f32, rng: &mut Xorwow) {
    if (gd.pauline.flags & FLAG_PAULINE_VISIBLE) == 0 {
        return;
    }
    if gd.pauline.state == PaulineState::Idle {
        gd.pauline.help_clock_s += dt_s;
        if gd.pauline.help_clock_s > PAULINE_HELP_INTERVAL_S {
            gd.pauline.state = PaulineState::CallingHelp;
            gd.pauline.help_clock_s = 0.0;
            gd.pauline.wiggle_anim.reset();
        }
    } else {
        gd.pauline.wiggle_anim.update(dt_s);
        if gd.pauline.wiggle_anim.is_done() {
            gd.pauline.state = PaulineState::Idle;
        }
    }
    if (gd.pauline.flags & FLAG_PAULINE_CAN_FLIP) != 0
        && rng.uniform_i32(1, PAULINE_FLIP_CHANCE) == 1
    {
        if (gd.pauline.flags & FLAG_PAULINE_FLIPPED) != 0 {
            gd.pauline.flags &= !FLAG_PAULINE_FLIPPED;
        } else {
            gd.pauline.flags |= FLAG_PAULINE_FLIPPED;
        }
    }
}

fn update_pickups(gd: &mut GameData, audio: &mut dyn Audio, snd_handles: &mut PlaySoundHandles) {
    use crate::assets::animations::{JM_IDLE_HAMMERING_ANIMATIONS, JM_RUN_HAMMERING_ANIMATIONS};
    let can_pickup = matches!(
        gd.jump_man.state,
        JumpManState::Idle | JumpManState::Running | JumpManState::Jumping
    );
    if !can_pickup {
        return;
    }

    let mut got_hammer = false;
    let mut score_popup_to_spawn: Option<(Vec2f, ScoreValue)> = None;

    for pickup in &mut gd.pickups {
        if is_collision(&pickup.collect_box, &gd.jump_man.body_box) {
            if pickup.pickup_type == PickupType::Hammer
                && (gd.jump_man.flags & FLAG_JM_HAMMERING) == 0
            {
                let ch = gd.jump_man.character as usize;
                let frames = if gd.jump_man.state == JumpManState::Running
                    || gd.jump_man.state == JumpManState::Jumping
                {
                    JM_RUN_HAMMERING_ANIMATIONS[ch]
                } else {
                    JM_IDLE_HAMMERING_ANIMATIONS[ch]
                };
                gd.jump_man.animation.initialise_loop(frames);
                gd.jump_man.flags |= FLAG_JM_HAMMERING;
                gd.jump_man.hammer_timer_s = JUMP_MAN_HAMMER_TOTAL_DURATION_S;
                pickup.flags |= FLAG_PICKUP_COLLECTED;
                snd_handles.stop_music(audio);
                snd_handles.play_music(MusicTrack::Hammer, audio);
                got_hammer = true;
            } else if pickup.pickup_type == PickupType::Collectable {
                pickup.flags |= FLAG_PICKUP_COLLECTED;
                let popup_pos = gd.jump_man.center_px + POPUP_OFFSET_PX;
                if gd.level_number == 1 {
                    gd.score += 300;
                    score_popup_to_spawn = Some((popup_pos, ScoreValue::Score300));
                } else if gd.level_number == 2 {
                    gd.score += 500;
                    score_popup_to_spawn = Some((popup_pos, ScoreValue::Score500));
                } else if gd.level_number >= 3 {
                    gd.score += 800;
                    score_popup_to_spawn = Some((popup_pos, ScoreValue::Score800));
                }
                audio.play_sound(SoundId::Score, 1.0, false, 1.0);
            }
        }
    }

    if got_hammer {
        set_mob_vulnerability(gd, true);
    }
    if let Some((pos, val)) = score_popup_to_spawn {
        spawn_score_popup(gd, pos, val);
    }

    gd.pickups
        .retain(|p| (p.flags & FLAG_PICKUP_COLLECTED) == 0);
}

fn update_rivets(gd: &mut GameData, audio: &mut dyn Audio) {
    let mut collected_count = 0;
    for rivet in &mut gd.rivets {
        let body_hit = is_collision(&rivet.hit_body_box, &gd.jump_man.feet_box);
        if body_hit && (rivet.flags & FLAG_RIVET_HIT) == 0 {
            rivet.flags |= FLAG_RIVET_HIT;
        } else if !body_hit && (rivet.flags & FLAG_RIVET_HIT) != 0 {
            rivet.flags |= FLAG_RIVET_COLLECTED;
        } else if is_collision(&rivet.hit_jump_box, &gd.jump_man.feet_box)
            && gd.jump_man.state == JumpManState::Jumping
        {
            rivet.flags |= FLAG_RIVET_COLLECTED;
        }
        if (rivet.flags & FLAG_RIVET_COLLECTED) != 0 {
            gd.score += 200;
            collected_count += 1;
            audio.play_sound(SoundId::Score, 1.0, false, 1.0);
        }
    }
    for _ in 0..collected_count {
        let popup_pos = gd.jump_man.center_px + POPUP_OFFSET_PX;
        spawn_score_popup(gd, popup_pos, ScoreValue::Score100);
    }
    gd.rivets.retain(|r| (r.flags & FLAG_RIVET_COLLECTED) == 0);
}

fn update_animated_props(gd: &mut GameData, dt_s: f32) {
    for prop in &mut gd.animated_props {
        prop.animation.update(dt_s);
    }
}

fn update_popups(gd: &mut GameData, dt_s: f32) {
    gd.popups.retain_mut(|pd| {
        pd.popup_clock_s += dt_s;
        pd.popup_clock_s <= POPUP_DURATION_S
    });
}

fn update_oil_can(gd: &mut GameData, dt_s: f32, rng: &mut Xorwow) {
    if gd.oil_can.state == OilCanState::LitHot {
        gd.oil_can.hot_clock_s += dt_s;
        if gd.oil_can.hot_clock_s > OIL_CAN_MOB_FORGE_DURATION_S {
            if (gd.oil_can.flags & FLAG_OIL_CAN_BIRTH_FIREBALL) != 0 {
                let launch_dir = if rng.uniform_i32(0, 1) == 0 {
                    -1.0
                } else {
                    1.0
                };
                let mob_spawn_px = Vec2f::new(
                    gd.oil_can.position_px.x + OIL_CAN_HALF_WIDTH_PX as f32,
                    gd.oil_can.position_px.y,
                );
                spawn_mob(
                    gd,
                    MobType::Fireball,
                    mob_spawn_px,
                    LookDirection::Left,
                    Vec2f::new(
                        launch_dir * MOB_LAUNCH_SPEED_X_PX_PER_S,
                        MOB_LAUNCH_SPEED_Y_PX_PER_S,
                    ),
                );
                gd.oil_can.flags &= !FLAG_OIL_CAN_BIRTH_FIREBALL;
            }
            gd.oil_can.state = OilCanState::LitCold;
            gd.oil_can
                .flames_anim
                .initialise_loop(&COLD_FLAMES_ANIMATION);
        }
    }
    gd.oil_can.flames_anim.update(dt_s);
}

fn update_kong(gd: &mut GameData, dt_s: f32) {
    if (gd.kong.flags & FLAG_KONG_ALIVE) == 0 {
        return;
    }
    gd.kong.animation.update(dt_s);

    if gd.kong.state == KongState::Frowny {
        gd.kong_beat_chest_clock_s += dt_s;
        if gd.kong_beat_chest_clock_s > KONG_BEAT_CHEST_INTERVAL_S {
            gd.kong
                .animation
                .initialise(&KONG_BEAT_CHEST, AnimationMode::Once);
            gd.kong.state = KongState::ChestBeating;
            gd.kong_beat_chest_clock_s = 0.0;
        }
    } else if gd.kong.animation.is_done() {
        gd.kong.animation.initialise_loop(&KONG_FROWNY);
        gd.kong.state = KongState::Frowny;
    }

    if (gd.kong.flags & FLAG_KONG_ON_CONVEYOR) != 0 {
        let support = find_support(gd, &gd.kong.body_box);
        if support.support_type == SupportType::Conveyor {
            gd.kong.center_px += support.surface_velocity * dt_s;
            update_kong_aabb(&mut gd.kong);
        }
        if gd.kong.center_px.x - KONG_SCREEN_MARGIN_PX < 0.0 {
            gd.kong.center_px.x = KONG_SCREEN_MARGIN_PX;
        } else if gd.kong.center_px.x + KONG_SCREEN_MARGIN_PX > WORLD_WIDTH_PX as f32 {
            gd.kong.center_px.x = WORLD_WIDTH_PX as f32 - KONG_SCREEN_MARGIN_PX;
        }
    }
}

fn update_barrel_kong(gd: &mut GameData, dt_s: f32, rng: &mut Xorwow) {
    if (gd.barrel_kong.flags & FLAG_BARREL_KONG_ALIVE) == 0 {
        return;
    }
    let diff_idx = gd.difficulty_index();
    gd.barrel_kong.state_clock_s += dt_s;
    if gd.barrel_kong.state_clock_s < BARREL_KONG_STATE_DURATION_S[diff_idx] {
        return;
    }
    gd.barrel_kong.state_clock_s = 0.0;

    match gd.barrel_kong.state {
        BarrelKongState::Rest => {
            let bk = &mut gd.barrel_kong;
            bk.kong_sid = SpriteId::KongRolling;
            bk.barrel_type = if (bk.flags & FLAG_BARREL_KONG_FORCE_BLUE_BARREL) != 0 {
                BarrelType::Blue
            } else {
                BarrelType::Common
            };
            bk.flags &= !FLAG_BARREL_KONG_FORCE_BLUE_BARREL;
            bk.barrel_sid = if bk.barrel_type == BarrelType::Common {
                SpriteId::CommonBarrel0
            } else {
                SpriteId::BlueBarrel0
            };
            bk.barrel_position_px = BARREL_KONG_ROLLING_BARREL_OFFSET;
            if bk.roll_dir == LookDirection::Right {
                bk.flags &= !FLAG_BARREL_KONG_FLIP_X;
            } else {
                bk.flags |= FLAG_BARREL_KONG_FLIP_X;
                bk.barrel_position_px.x *= -1.0;
                bk.barrel_position_px.x -= BARREL_WIDTH_PX + 1.0;
            }
            bk.barrel_position_px += bk.center_px;
            bk.state = BarrelKongState::Grab;
        }
        BarrelKongState::Grab => {
            let bk = &mut gd.barrel_kong;
            bk.kong_sid = SpriteId::KongWithBarrel;
            bk.barrel_sid = if bk.barrel_type == BarrelType::Common {
                SpriteId::CommonBarrelWild0
            } else {
                SpriteId::BlueBarrelWild0
            };
            bk.barrel_position_px = bk.center_px + BARREL_KONG_WILD_BARREL_OFFSET;
            bk.flags &= !FLAG_BARREL_KONG_FLIP_X;
            bk.state = BarrelKongState::Wild;
        }
        BarrelKongState::Wild => {
            if (gd.barrel_kong.flags & FLAG_BARREL_KONG_FORCE_WILD_ROLL) != 0
                || rng.uniform_i32(1, BARREL_KONG_WILD_ROLL_CHANCE) == 1
            {
                gd.barrel_kong.kong_sid = SpriteId::KongFrowny;
                let wild_choice =
                    if (gd.barrel_kong.flags & FLAG_BARREL_KONG_FORCE_DROP_WILD) != 0
                        || rng.uniform_i32(1, BARREL_KONG_DROP_WILD_CHANCE) == 1
                    {
                        WildType::Drop
                    } else {
                        BARREL_KONG_WILD_CHOICE[diff_idx]
                    };
                let bpos = gd.barrel_kong.barrel_position_px;
                let btype = gd.barrel_kong.barrel_type;
                spawn_wild(gd, bpos.x, bpos.y - 1.0, btype, wild_choice, rng);
                gd.barrel_kong.flags &= !FLAG_BARREL_KONG_FORCE_DROP_WILD;
                gd.barrel_kong.flags &= !FLAG_BARREL_KONG_FORCE_WILD_ROLL;
                gd.barrel_kong.barrel_position_px.x = -100.0;
                gd.barrel_kong.state = BarrelKongState::Rest;
            } else {
                let bk = &mut gd.barrel_kong;
                bk.kong_sid = SpriteId::KongRolling;
                bk.barrel_sid = if bk.barrel_type == BarrelType::Common {
                    SpriteId::CommonBarrel0
                } else {
                    SpriteId::BlueBarrel0
                };
                bk.barrel_position_px = BARREL_KONG_ROLLING_BARREL_OFFSET;
                if bk.roll_dir == LookDirection::Right {
                    bk.flags |= FLAG_BARREL_KONG_FLIP_X;
                    bk.barrel_position_px.x *= -1.0;
                    bk.barrel_position_px.x -= BARREL_WIDTH_PX + 1.0;
                } else {
                    bk.flags &= !FLAG_BARREL_KONG_FLIP_X;
                }
                bk.barrel_position_px += bk.center_px;
                bk.state = BarrelKongState::Roll;
            }
        }
        BarrelKongState::Roll => {
            let dice_roll = rng.uniform_i32(1, BARREL_KONG_FIST_PUMP_CHANCE);
            let pump_fist = dice_roll == 1;
            gd.barrel_kong.kong_sid = if pump_fist {
                SpriteId::KongBeatChest
            } else {
                SpriteId::KongFrowny
            };
            gd.barrel_kong.flags &= !FLAG_BARREL_KONG_FLIP_X;
            if pump_fist && (dice_roll % 2 == 0) {
                gd.barrel_kong.flags |= FLAG_BARREL_KONG_FLIP_X;
            }
            let bpos = gd.barrel_kong.barrel_position_px;
            let roll_dir = gd.barrel_kong.roll_dir;
            let btype = gd.barrel_kong.barrel_type;
            spawn_barrel(gd, bpos, roll_dir, btype);
            gd.barrel_kong.barrel_position_px.x = -100.0;
            gd.barrel_kong.state = BarrelKongState::Rest;
        }
    }
}

fn update_barrels(gd: &mut GameData, dt_s: f32, input: &InputState, rng: &mut Xorwow) {
    use crate::assets::animations::{BLUE_WILD_ROLLING, COMMON_WILD_ROLLING};
    for i in 0..gd.barrels.len() {
        let support = find_support(gd, &gd.barrels[i].body_box);
        let (ladder_idx_opt, is_at_bottom) = find_ladder(&gd.ladders, &gd.barrels[i].ladder_box);
        let should_use_ladder = match (ladder_idx_opt, is_at_bottom) {
            (Some(lidx), false) => {
                use_ladder(gd, &gd.barrels[i], &gd.ladders[lidx], input, rng)
            }
            _ => false,
        };
        let ladder_spine = ladder_idx_opt.map(|idx| gd.ladders[idx].spine_px);
        let jm_snapshot = gd.jump_man.clone();
        let barrel = &mut gd.barrels[i];

        match barrel.state {
            BarrelState::Rolling => {
                if support.support_type != SupportType::None {
                    barrel.position_px.y = support.surface_px as f32 - BARREL_HEIGHT_PX;
                    if should_use_ladder {
                        if let Some(spine_px) = ladder_spine {
                            barrel.position_px.x = spine_px as f32 - BARREL_WILD_HALF_WIDTH_PX;
                            barrel.velocity.x = 0.0;
                            barrel.velocity.y = BARREL_LADDER_SPEED_PX_PER_S;
                            barrel.start_ladder_y_px = barrel.position_px.y;
                            let frames = if barrel.barrel_type == BarrelType::Common {
                                &COMMON_WILD_ROLLING
                            } else {
                                &BLUE_WILD_ROLLING
                            };
                            barrel.animation.initialise_loop(frames);
                            barrel.state = BarrelState::OnLadder;
                        }
                    }
                } else {
                    barrel.bounces_remaining = BARREL_BOUNCE_COUNT;
                    barrel.fall_start_y = barrel.position_px.y;
                    barrel.speed_reduced = false;
                    barrel.state = BarrelState::Falling;
                }
            }
            BarrelState::Falling => {
                if (barrel.position_px.y - barrel.fall_start_y
                    > BARREL_MIN_FALL_HEIGHT_TO_REDUCE_SPEED)
                    && !barrel.speed_reduced
                {
                    barrel.velocity.x *= BARREL_ON_FALL_SPEED_REDUCTION;
                    barrel.speed_reduced = true;
                }
                if support.support_type != SupportType::None && barrel.velocity.y > 0.0 {
                    barrel.position_px.y = support.surface_px as f32 - BARREL_HEIGHT_PX;
                    let fall_height_px = barrel.position_px.y - barrel.fall_start_y;
                    if fall_height_px > BARREL_MIN_FALL_HEIGHT_TO_REVERSE {
                        if barrel.bounces_remaining == BARREL_BOUNCE_COUNT {
                            if !is_jm_above_barrel(&jm_snapshot, barrel, 40.0) {
                                reverse_barrel(barrel);
                            }
                            barrel.velocity.y = 0.0;
                        }
                        if barrel.bounces_remaining > 0 {
                            barrel.velocity.y -= BARREL_BOUNCE_SPEED_PX_PER_S;
                            barrel.state = BarrelState::Falling;
                            barrel.bounces_remaining -= 1;
                        } else {
                            barrel.velocity.y = 0.0;
                            barrel.state = BarrelState::Rolling;
                        }
                    } else {
                        barrel.velocity.y = 0.0;
                        barrel.state = BarrelState::Rolling;
                    }
                }
            }
            BarrelState::OnLadder => {
                if support.support_type != SupportType::None
                    && (barrel.position_px.y - barrel.start_ladder_y_px)
                        > BARREL_MIN_LADDER_FALL_PX
                {
                    barrel.velocity.zero();
                    barrel.state = BarrelState::Rolling;
                    reverse_barrel(barrel);
                }
            }
        }

        barrel.animation.update(dt_s);
        if barrel.state == BarrelState::Falling {
            barrel.velocity.y += BARREL_GRAVITY_PX_PER_S2 * dt_s;
        }
        barrel.position_px += barrel.velocity * dt_s;
        update_barrel_body_box(barrel);
        update_barrel_ladder_box(barrel);
    }

    gd.barrels.retain(|barrel| {
        const MARGIN_PX: f32 = 10.0;
        !((barrel.position_px.x < 0.0 - BARREL_WIDTH_PX - MARGIN_PX)
            || (barrel.position_px.x > WORLD_WIDTH_PX as f32 + MARGIN_PX)
            || (barrel.position_px.y < 0.0 - BARREL_HEIGHT_PX - MARGIN_PX)
            || (barrel.position_px.y > WORLD_HEIGHT_PX as f32 + MARGIN_PX))
    });
}

fn update_wilds(gd: &mut GameData, dt_s: f32, rng: &mut Xorwow) {
    let mut spawned_barrels: Vec<BarrelData> = Vec::new();
    for i in 0..gd.wilds.len() {
        gd.wilds[i].animation.update(dt_s);
        if gd.wilds[i].state == WildState::Falling {
            let can_rebound = {
                let wild = &gd.wilds[i];
                wild.position_px.y > (wild.last_rebound_y + BARREL_WILD_HEIGHT_PX + 4.0)
                    && ((wild.wild_type == WildType::Drop
                        && wild.rebound_count < 1
                        && rng.uniform_i32(1, WILD_DROP_HIT_CHANCE) == 1)
                        || wild.wild_type != WildType::Drop
                        || wild.position_px.y > WORLD_HEIGHT_PX as f32 - 30.0
                        || (wild.position_px.x > WILD_RIGHT_MARGIN_X && wild.speed_dir.x > 0.0)
                        || (wild.position_px.x < WILD_LEFT_MARGIN_X && wild.speed_dir.x < 0.0))
            };
            if can_rebound {
                let support = find_support(gd, &gd.wilds[i].body_box);
                if support.support_type != SupportType::None {
                    if support.support_type == SupportType::Girder
                        && (support.flags & FLAG_BOTTOM_GIRDER) != 0
                    {
                        let wild = &mut gd.wilds[i];
                        let frames = if wild.barrel_type == BarrelType::Common {
                            &COMMON_BARREL_ROLLING
                        } else {
                            &BLUE_BARREL_ROLLING
                        };
                        let mut animation = crate::core::animation::Animation::default();
                        animation.initialise(frames, AnimationMode::ReverseLoop);
                        let mut barrel = BarrelData {
                            position_px: Vec2f::new(
                                wild.position_px.x,
                                support.surface_px as f32 - BARREL_WILD_HEIGHT_PX,
                            ),
                            velocity: Vec2f::new(-BARREL_SPEED_PX_PER_S, 0.0),
                            animation,
                            look_dir: LookDirection::Left,
                            bounces_remaining: BARREL_BOUNCE_COUNT - 1,
                            fall_start_y: 0.0,
                            barrel_type: wild.barrel_type,
                            state: BarrelState::Falling,
                            body_box: Default::default(),
                            ladder_box: Default::default(),
                            speed_reduced: true,
                            start_ladder_y_px: 0.0,
                        };
                        update_barrel_body_box(&mut barrel);
                        update_barrel_ladder_box(&mut barrel);
                        spawned_barrels.push(barrel);
                        wild.flags |= FLAG_WILD_DEAD;
                    } else {
                        let new_dir =
                            select_wild_rebound_dir(&gd.wilds[i], &gd.jump_man, rng);
                        let wild = &mut gd.wilds[i];
                        wild.position_px.y = support.surface_px as f32 - BARREL_WILD_HEIGHT_PX;
                        wild.last_rebound_y = wild.position_px.y;
                        wild.rebound_count += 1;
                        wild.speed_dir = new_dir;
                        wild.speed *= WILD_SPEED_BOUNCE_REDUCTION;
                        wild.rebound_clock_s = 0.0;
                        wild.state = WildState::Rebounding;
                    }
                    continue;
                }
            }
            let wild = &mut gd.wilds[i];
            let target_speed = WILD_SPEEDS[wild.wild_type as usize];
            if wild.speed < target_speed {
                wild.speed =
                    (wild.speed + (WILD_ACCELERATION_PX_PER_S2 * dt_s)).min(target_speed);
            }
            wild.position_px += wild.speed_dir * (wild.speed * dt_s);
            update_wild_body_box(wild);
        } else {
            let wild = &mut gd.wilds[i];
            wild.rebound_clock_s += dt_s;
            if wild.rebound_clock_s > WILD_REBOUND_DURATION_S {
                wild.state = WildState::Falling;
            }
        }
    }

    gd.barrels.extend(spawned_barrels);
    gd.wilds
        .retain(|w| (w.flags & FLAG_WILD_DEAD) == 0 && w.position_px.y <= WORLD_HEIGHT_PX as f32);
}

fn update_mobs(gd: &mut GameData, dt_s: f32, rng: &mut Xorwow) {
    let diff_idx = gd.difficulty_index();
    let roam_speed = MOB_ROAM_SPEED_PX_PER_S[diff_idx];

    gd.mob_ai_tick_clock_s += dt_s;
    if gd.mob_ai_tick_clock_s > MOB_AI_TICK_INTERVAL_S {
        for i in 0..gd.mobs.len() {
            if gd.mobs[i].state == MobState::Roaming {
                if gd.mobs[i].center_px.x < 0.0 {
                    gd.mobs[i].look_dir = LookDirection::Right;
                    gd.mobs[i].velocity.x = roam_speed;
                    continue;
                }
                if gd.mobs[i].center_px.x > WORLD_WIDTH_PX as f32 {
                    gd.mobs[i].look_dir = LookDirection::Left;
                    gd.mobs[i].velocity.x = -roam_speed;
                    continue;
                }
                if rng.uniform_i32(1, MOB_CLIMB_CHANCE) == 1 {
                    gd.mobs[i].flags |= FLAG_MOB_CLIMB_NEXT_LADDER;
                }
                let feeler = if gd.mobs[i].look_dir == LookDirection::Left {
                    gd.mobs[i].left_feeler
                } else {
                    gd.mobs[i].right_feeler
                };
                let felt_support = find_support(gd, &feeler);
                if felt_support.support_type == SupportType::None {
                    reverse_mob(&mut gd.mobs[i], roam_speed);
                    continue;
                }
                if rng.uniform_i32(1, MOB_REVERSE_CHANCE) == 1 {
                    reverse_mob(&mut gd.mobs[i], roam_speed);
                }
            }
        }
        gd.mob_ai_tick_clock_s = 0.0;
    }

    for i in 0..gd.mobs.len() {
        let mut support = find_support(gd, &gd.mobs[i].body_box);
        let mt = gd.mobs[i].mob_type as usize;
        match gd.mobs[i].state {
            MobState::Roaming => {
                if support.support_type != SupportType::None {
                    gd.mobs[i].center_px.y = support.surface_px as f32 - MOB_HALF_HEIGHT_PX[mt];
                    if (gd.mobs[i].flags & FLAG_MOB_CLIMB_NEXT_LADDER) != 0 {
                        let (active_ladder, is_at_bottom) =
                            find_ladder(&gd.ladders, &gd.mobs[i].ladder_box);
                        if let Some(lidx) = active_ladder {
                            if is_at_bottom || gd.mobs[i].center_px.y < gd.jump_man.center_px.y {
                                let spine = gd.ladders[lidx].spine_px as f32;
                                let mob = &mut gd.mobs[i];
                                mob.center_px.x = spine;
                                mob.velocity.x = 0.0;
                                mob.velocity.y = if is_at_bottom {
                                    -MOB_CLIMB_SPEED_PX_PER_S
                                } else {
                                    MOB_CLIMB_SPEED_PX_PER_S
                                };
                                mob.climb_start_y_px = mob.center_px.y;
                                mob.state = MobState::Climbing;
                                mob.flags &= !FLAG_MOB_CLIMB_NEXT_LADDER;
                            }
                        }
                    }
                } else {
                    gd.mobs[i].state = MobState::Falling;
                }
            }
            MobState::Climbing => {
                let climbed_dist = (gd.mobs[i].center_px.y - gd.mobs[i].climb_start_y_px).abs();
                if climbed_dist > MOB_HEIGHT_PX[mt] + 2.0 {
                    support = if gd.mobs[i].velocity.y > 0.0 {
                        find_support(gd, &gd.mobs[i].body_box)
                    } else {
                        find_support(gd, &gd.mobs[i].ladder_box)
                    };
                    if support.support_type != SupportType::None {
                        let mob = &mut gd.mobs[i];
                        mob.center_px.y = support.surface_px as f32 - MOB_HALF_HEIGHT_PX[mt];
                        mob.velocity.x = if mob.look_dir == LookDirection::Left {
                            -roam_speed
                        } else {
                            roam_speed
                        };
                        mob.velocity.y = 0.0;
                        mob.state = MobState::Roaming;
                    }
                }
            }
            MobState::Falling => {
                if support.support_type != SupportType::None {
                    let mob = &mut gd.mobs[i];
                    mob.center_px.y = support.surface_px as f32 - MOB_HALF_HEIGHT_PX[mt];
                    mob.velocity.y = 0.0;
                    mob.state = MobState::Roaming;
                }
            }
        }

        let mob = &mut gd.mobs[i];
        mob.animation.update(dt_s);

        if mob.state != MobState::Falling {
            mob.bounce_y_px += MOB_BOUNCE_SPEED_PX_PER_S * (mob.bounce_dir as f32);
            if mob.bounce_y_px < MOB_BOUNCE_LO_PX {
                mob.bounce_dir = 1;
            }
            if mob.bounce_y_px > MOB_BOUNCE_HI_PX {
                mob.bounce_dir = -1;
            }
        }

        if mob.state == MobState::Falling {
            mob.velocity.y += MOB_GRAVITY_PX_PER_S2 * dt_s;
        }
        let mut net_velocity = mob.velocity;
        if mob.state != MobState::Climbing && support.support_type == SupportType::Conveyor {
            net_velocity += support.surface_velocity;
        }
        mob.center_px += net_velocity * dt_s;
        update_mob_aabbs(mob);
    }
}

fn handle_collisions(
    gd: &mut GameData,
    rng: &mut Xorwow,
    global: &GlobalSettings,
    audio: &mut dyn Audio,
    snd_handles: &mut PlaySoundHandles,
) {
    use crate::assets::animations::JM_HIT_ANIMATIONS;
    let mut gd_flags = 0u32;

    let mut rand_score = || -> (i32, ScoreValue) {
        match rng.uniform_i32(1, 3) {
            1 => (300, ScoreValue::Score300),
            2 => (500, ScoreValue::Score500),
            3 => (800, ScoreValue::Score800),
            _ => unreachable!(),
        }
    };

    if (gd.jump_man.flags & FLAG_JM_HAMMERING) != 0 {
        if let Some(idx) = gd
            .barrels
            .iter()
            .position(|b| is_collision(&b.body_box, &gd.jump_man.hammer_box))
        {
            let b = gd.barrels.remove(idx);
            gd_flags |= FLAG_GAME_FROZEN | FLAG_ENEMY_HIT;
            let (pts, val) = if b.barrel_type == BarrelType::Common {
                (300, ScoreValue::Score300)
            } else {
                rand_score()
            };
            gd.score += pts;
            spawn_score_popup(gd, gd.jump_man.center_px + POPUP_OFFSET_PX, val);
            spawn_hit_anim(
                gd,
                Vec2f::new(
                    b.position_px.x + BARREL_HALF_WIDTH_PX,
                    b.position_px.y + BARREL_HALF_HEIGHT_PX,
                ),
            );
        }
        if gd_flags == 0 {
            if let Some(idx) = gd
                .wilds
                .iter()
                .position(|w| is_collision(&w.body_box, &gd.jump_man.hammer_box))
            {
                let w = gd.wilds.remove(idx);
                gd_flags |= FLAG_GAME_FROZEN | FLAG_ENEMY_HIT;
                let (pts, val) = if w.barrel_type == BarrelType::Common {
                    (300, ScoreValue::Score300)
                } else {
                    rand_score()
                };
                gd.score += pts;
                spawn_score_popup(gd, gd.jump_man.center_px + POPUP_OFFSET_PX, val);
                spawn_hit_anim(
                    gd,
                    Vec2f::new(
                        w.position_px.x + BARREL_HALF_WIDTH_PX,
                        w.position_px.y + BARREL_HALF_HEIGHT_PX,
                    ),
                );
            }
        }
        if gd_flags == 0 {
            if let Some(idx) = gd
                .mobs
                .iter()
                .position(|m| is_collision(&m.body_box, &gd.jump_man.hammer_box))
            {
                let m = gd.mobs.remove(idx);
                gd_flags |= FLAG_GAME_FROZEN | FLAG_ENEMY_HIT;
                let (pts, val) = rand_score();
                gd.score += pts;
                spawn_score_popup(gd, gd.jump_man.center_px + POPUP_OFFSET_PX, val);
                spawn_hit_anim(gd, m.center_px);
            }
        }
        if gd_flags == 0 {
            if let Some(idx) = gd
                .tubs
                .iter()
                .position(|t| is_collision(&t.body_box, &gd.jump_man.hammer_box))
            {
                let t = gd.tubs.remove(idx);
                gd_flags |= FLAG_GAME_FROZEN | FLAG_ENEMY_HIT;
                let (pts, val) = rand_score();
                gd.score += pts;
                spawn_score_popup(gd, gd.jump_man.center_px + POPUP_OFFSET_PX, val);
                spawn_hit_anim(
                    gd,
                    Vec2f::new(
                        (t.position_px.x + (TUB_WIDTH_PX[t.tub_type as usize] / 2) as f32).round(),
                        (t.position_px.y + (TUB_HEIGHT_PX[t.tub_type as usize] / 2) as f32)
                            .round(),
                    ),
                );
            }
        }
        if (gd_flags & FLAG_ENEMY_HIT) != 0 {
            snd_handles.stop_run_sound(audio);
            audio.play_sound(SoundId::Smash, 1.0, false, SMASH_SOUND_GAIN);
        }
    }

    if !global.is_jm_invulnerable {
        let jm_box = gd.jump_man.body_box;
        let hit_enemy = gd.barrels.iter().any(|b| is_collision(&b.body_box, &jm_box))
            || gd.wilds.iter().any(|w| is_collision(&w.body_box, &jm_box))
            || gd.mobs.iter().any(|m| is_collision(&m.body_box, &jm_box))
            || gd.tubs.iter().any(|t| is_collision(&t.body_box, &jm_box))
            || gd.springs.iter().any(|s| is_collision(&s.body_box, &jm_box))
            || ((gd.kong.flags & FLAG_KONG_ALIVE) != 0
                && is_collision(&jm_box, &gd.kong.body_box))
            || ((gd.barrel_kong.flags & FLAG_BARREL_KONG_ALIVE) != 0
                && is_collision(&jm_box, &gd.barrel_kong.body_box));

        if gd_flags == 0 && hit_enemy {
            gd_flags |= FLAG_GAME_FROZEN | FLAG_JUMP_MAN_HIT;
            gd.jump_man
                .animation
                .initialise_loop(JM_HIT_ANIMATIONS[gd.jump_man.character as usize]);
            snd_handles.stop_music(audio);
            snd_handles.stop_run_sound(audio);
            audio.play_sound(SoundId::Death, 1.0, false, DEATH_SOUND_GAIN);
        }
    }

    if let Some(idx) = gd
        .tubs
        .iter()
        .position(|t| is_collision(&gd.oil_can.body_box, &t.body_box))
    {
        light_oil_can(&mut gd.oil_can, false, audio);
        gd.tubs.remove(idx);
    }
    if let Some(idx) = gd
        .barrels
        .iter()
        .position(|b| b.barrel_type == BarrelType::Blue && is_collision(&b.body_box, &gd.oil_can.body_box))
    {
        light_oil_can(&mut gd.oil_can, true, audio);
        gd.barrels.remove(idx);
    }

    gd.flags |= gd_flags;
}

fn scan_for_jumps(gd: &mut GameData, audio: &mut dyn Audio) {
    if gd.jump_man.state != JumpManState::Jumping {
        return;
    }

    if gd.jump_man.velocity.y > 0.0 && gd.jump_man.last_y_vel < 0.0 {
        let mut jump_count = 0;
        let leap = gd.jump_man.leap_box;
        for barrel in &gd.barrels {
            if is_collision(&leap, &barrel.body_box) {
                jump_count += 1;
            }
        }
        for wild in &gd.wilds {
            if is_collision(&leap, &wild.body_box) {
                jump_count += 1;
            }
        }
        for mob in &gd.mobs {
            if is_collision(&leap, &mob.body_box) {
                jump_count += 1;
            }
        }
        if (gd.kong.flags & FLAG_KONG_ALIVE) != 0 && is_collision(&leap, &gd.kong.body_box) {
            jump_count += 1;
        }
        let popup_pos = gd.jump_man.center_px + POPUP_OFFSET_PX;
        if jump_count == 1 {
            gd.score += 100;
            spawn_score_popup(gd, popup_pos, ScoreValue::Score100);
        } else if jump_count == 2 {
            gd.score += 300;
            spawn_score_popup(gd, popup_pos, ScoreValue::Score300);
        } else if jump_count >= 3 {
            gd.score += 500;
            spawn_score_popup(gd, popup_pos, ScoreValue::Score500);
        }
        if jump_count > 0 {
            audio.play_sound(SoundId::Score, 1.0, false, 1.0);
        }
    }

    gd.jump_man.last_y_vel = gd.jump_man.velocity.y;
}

pub fn on_enter(gd: &mut GameData, audio: &mut dyn Audio, snd_handles: &mut PlaySoundHandles) {
    let stage = gd.current_stage.expect("current stage must be set");
    snd_handles.play_music(stage.music_track, audio);
    gd.bonus = gd.start_bonus;
}

pub fn on_exit(audio: &mut dyn Audio, snd_handles: &mut PlaySoundHandles) {
    snd_handles.stop_run_sound(audio);
    snd_handles.stop_climb_sound(audio);
    snd_handles.stop_music(audio);
    snd_handles.stop_countdown_sound(audio);
}

#[allow(clippy::too_many_arguments)]
pub fn update(
    gd: &mut GameData,
    dt_s: f32,
    input: &InputState,
    rng: &mut Xorwow,
    global: &GlobalSettings,
    audio: &mut dyn Audio,
    snd_handles: &mut PlaySoundHandles,
) {
    use crate::assets::animations::JM_HIT_ANIMATIONS;
    let stage = gd.current_stage.expect("current stage must be set");

    if (gd.flags & FLAG_ENEMY_HIT) != 0 {
        gd.hit_anim.animation.update(dt_s);
        if gd.hit_anim.animation.is_done() {
            gd.flags &= !(FLAG_ENEMY_HIT | FLAG_GAME_FROZEN);
        }
    }

    if (gd.flags & FLAG_JUMP_MAN_HIT) != 0 {
        gd.death_freeze_clock_s += dt_s;
        if gd.death_freeze_clock_s > DEATH_FREEZE_DURATION_S {
            gd.death_freeze_clock_s = 0.0;
            gd.flags &= !FLAG_JUMP_MAN_HIT;
            clear_dynamic_world(gd);
            jm_start_dying(&mut gd.jump_man);
        }
    }

    if gd.jump_man.state == JumpManState::Dying {
        gd.jump_man.animation.update(dt_s);
        if gd.jump_man.animation.is_done() {
            gd.flags = 0;
            gd.jump_man_life_count -= 1;
            gd.jump_man.flags |= FLAG_JM_DEAD;
            if gd.jump_man_life_count >= 0 {
                snd_handles.play_music(stage.music_track, audio);
                gd.bonus = gd.start_bonus;
                (stage.reset)(gd, input);
            }
            return;
        }
    }

    if (gd.flags & FLAG_GAME_FROZEN) == 0 {
        gd.bonus_clock_s += dt_s;
        if gd.bonus_clock_s > BONUS_DROP_PERIOD_S {
            gd.bonus_clock_s = 0.0;
            gd.bonus -= BONUS_DROP;
            if gd.bonus == 900 {
                snd_handles.start_countdown_sound(audio);
                snd_handles.stop_music(audio);
            }
            if gd.bonus <= 0 {
                gd.flags |= FLAG_GAME_FROZEN | FLAG_JUMP_MAN_HIT;
                gd.jump_man
                    .animation
                    .initialise_loop(JM_HIT_ANIMATIONS[gd.jump_man.character as usize]);
                snd_handles.stop_countdown_sound(audio);
                snd_handles.stop_music(audio);
                snd_handles.stop_run_sound(audio);
                audio.play_sound(SoundId::Death, 1.0, false, DEATH_SOUND_GAIN);
                return;
            }
        }

        (stage.update)(gd, dt_s, rng, audio);

        if gd.difficulty < MAX_DIFFICULTY as i32 {
            gd.difficulty_clock_s += dt_s;
            if gd.difficulty_clock_s > DIFFICULTY_DELTA_S {
                gd.difficulty += 1;
                gd.difficulty_clock_s = 0.0;
            }
        }

        update_conveyors(gd, dt_s, rng);
        update_moving_ladders(gd, dt_s);
        update_elevators(gd, dt_s);
        update_springs(gd, dt_s, audio);
        update_tubs(gd, dt_s);
        update_jump_man(gd, dt_s, input, global, audio, snd_handles);
        update_pauline(gd, dt_s, rng);
        update_pickups(gd, audio, snd_handles);
        update_rivets(gd, audio);
        update_animated_props(gd, dt_s);
        update_popups(gd, dt_s);
        update_oil_can(gd, dt_s, rng);
        update_kong(gd, dt_s);
        update_barrel_kong(gd, dt_s, rng);
        update_barrels(gd, dt_s, input, rng);
        update_wilds(gd, dt_s, rng);
        update_mobs(gd, dt_s, rng);
        handle_collisions(gd, rng, global, audio, snd_handles);
        scan_for_jumps(gd, audio);

        if gd.score >= SCORE_FOR_EXTRA_LIFE && (gd.flags & FLAG_EXTRA_LIFE_EARNED) == 0 {
            gd.jump_man_life_count += 1;
            gd.flags |= FLAG_EXTRA_LIFE_EARNED;
        }
    }
}

pub fn draw(gd: &GameData, renderer: &mut dyn Renderer, global: &GlobalSettings) {
    for prop in &gd.bg_props {
        draw_sprite(
            renderer,
            prop.sid,
            prop.position_px,
            (prop.flags & PROP_FLIP_X) != 0,
            (prop.flags & PROP_FLIP_Y) != 0,
        );
    }
    for ladder in &gd.ladders {
        for i in 0..ladder.height_blocks {
            draw_sprite(
                renderer,
                ladder.sid,
                Vec2f::new(
                    ladder.left_px as f32,
                    ladder.bottom_px + (BLOCK_SIZE_PX * i) as f32,
                ),
                false,
                false,
            );
        }
    }
    for mover in &gd.moving_ladders {
        for i in 1..=mover.static_height_blocks {
            draw_sprite(
                renderer,
                mover.base_sid,
                Vec2f::new(
                    mover.left_px as f32,
                    (mover.top_px - (BLOCK_SIZE_PX * i)) as f32,
                ),
                false,
                false,
            );
        }
        let offset_x = (WIDE_LADDER_BLOCK_WIDTH_PX - BLOCK_SIZE_PX as f32) / 2.0;
        for i in 0..mover.moving_height_blocks {
            draw_sprite(
                renderer,
                mover.wide_sid,
                Vec2f::new(
                    mover.left_px as f32 - offset_x,
                    mover.bottom_px.round() + (BLOCK_SIZE_PX * i) as f32,
                ),
                false,
                false,
            );
        }
    }
    for girder in &gd.girders {
        for i in 0..girder.width_blocks {
            draw_sprite(
                renderer,
                girder.sid,
                Vec2f::new(
                    (girder.left_px + (BLOCK_SIZE_PX * i)) as f32,
                    girder.surface_px as f32,
                ),
                false,
                false,
            );
        }
    }
    for elevator in &gd.elevators {
        for i in 0..elevator.width_blocks {
            draw_sprite(
                renderer,
                elevator.sid,
                Vec2f::new(
                    (elevator.left_px + (BLOCK_SIZE_PX * i)) as f32,
                    elevator.surface_px as f32,
                ),
                false,
                false,
            );
        }
    }
    for conveyor in &gd.conveyors {
        for i in 0..conveyor.belt_width_blocks {
            draw_sprite(
                renderer,
                conveyor.belt_block_sid,
                Vec2f::new(
                    (conveyor.belt_left_px + (BLOCK_SIZE_PX * i)) as f32,
                    conveyor.surface_px as f32,
                ),
                false,
                false,
            );
        }
        draw_sprite(
            renderer,
            conveyor.left_cap_anim.get_current_frame().sid,
            Vec2f::new(
                conveyor.left_cap_left_px as f32,
                (conveyor.surface_px - 1) as f32,
            ),
            false,
            false,
        );
        draw_sprite(
            renderer,
            conveyor.right_cap_anim.get_current_frame().sid,
            Vec2f::new(
                conveyor.right_cap_left_px as f32,
                (conveyor.surface_px - 1) as f32,
            ),
            true,
            false,
        );
    }
    for rivet in &gd.rivets {
        draw_sprite(
            renderer,
            rivet.sid,
            Vec2f::new(rivet.left_px as f32, rivet.bottom_px as f32),
            false,
            false,
        );
    }
    for prop in &gd.animated_props {
        draw_centered_sprite(
            renderer,
            prop.animation.get_current_frame().sid,
            prop.center_px,
            false,
            false,
        );
    }
    for tub in &gd.tubs {
        draw_sprite(renderer, tub.sid, tub.position_px, false, false);
    }
    if (gd.kong.flags & FLAG_KONG_ALIVE) != 0 {
        let frame = gd.kong.animation.get_current_frame();
        draw_centered_sprite(
            renderer,
            frame.sid,
            gd.kong.center_px,
            (frame.flags & ANIM_FRAME_FLIP_X) != 0,
            false,
        );
    }
    if (gd.barrel_kong.flags & FLAG_BARREL_KONG_ALIVE) != 0 {
        draw_centered_sprite(
            renderer,
            gd.barrel_kong.kong_sid,
            gd.barrel_kong.center_px,
            (gd.barrel_kong.flags & FLAG_BARREL_KONG_FLIP_X) != 0,
            false,
        );
        draw_sprite(
            renderer,
            gd.barrel_kong.barrel_sid,
            gd.barrel_kong.barrel_position_px,
            false,
            false,
        );
    }
    for pickup in &gd.pickups {
        draw_sprite(renderer, pickup.sid, pickup.position_px, false, false);
    }
    if (gd.pauline.flags & FLAG_PAULINE_VISIBLE) != 0 {
        let pauline_flipped = (gd.pauline.flags & FLAG_PAULINE_FLIPPED) != 0;
        if gd.pauline.state == PaulineState::Idle {
            draw_centered_sprite(
                renderer,
                gd.pauline.idle_sid,
                gd.pauline.center_px,
                pauline_flipped,
                false,
            );
        } else {
            draw_centered_sprite(
                renderer,
                gd.pauline.wiggle_anim.get_current_frame().sid,
                gd.pauline.center_px,
                pauline_flipped,
                false,
            );
            let help_sid = if pauline_flipped {
                gd.pauline.help_flipped_sid
            } else {
                gd.pauline.help_sid
            };
            let help_offset_x = if pauline_flipped {
                -PAULINE_HELP_OFFSET.x - PAULINE_HELP_SIGN_WIDTH_PX
            } else {
                PAULINE_HELP_OFFSET.x
            };
            draw_sprite(
                renderer,
                help_sid,
                Vec2f::new(
                    gd.pauline.center_px.x + help_offset_x,
                    gd.pauline.center_px.y + PAULINE_HELP_OFFSET.y,
                ),
                false,
                false,
            );
        }
    }
    for barrel in &gd.barrels {
        draw_sprite(
            renderer,
            barrel.animation.get_current_frame().sid,
            barrel.position_px,
            false,
            false,
        );
    }
    for wild in &gd.wilds {
        draw_sprite(
            renderer,
            wild.animation.get_current_frame().sid,
            wild.position_px,
            false,
            false,
        );
    }
    for spring in &gd.springs {
        draw_centered_sprite(
            renderer,
            spring.sid,
            Vec2f::new(spring.center_px.x + spring.shift_x_px, spring.center_px.y),
            false,
            false,
        );
    }
    for mob in &gd.mobs {
        draw_centered_sprite(
            renderer,
            mob.animation.get_current_frame().sid,
            Vec2f::new(mob.center_px.x, mob.center_px.y - mob.bounce_y_px),
            mob.look_dir == LookDirection::Right,
            false,
        );
    }
    draw_sprite(
        renderer,
        gd.oil_can.can_sid,
        gd.oil_can.position_px,
        false,
        false,
    );
    if gd.oil_can.state != OilCanState::NotLit {
        draw_sprite(
            renderer,
            gd.oil_can.flames_anim.get_current_frame().sid,
            Vec2f::new(
                gd.oil_can.position_px.x,
                gd.oil_can.position_px.y - OIL_CAN_FLAMES_HEIGHT_PX as f32,
            ),
            false,
            false,
        );
    }
    if (gd.jump_man.flags & FLAG_JM_DEAD) == 0 {
        let jm = &gd.jump_man;
        let mut flip_x = matches!(
            jm.state,
            JumpManState::Idle | JumpManState::Running | JumpManState::Jumping | JumpManState::Dying
        ) || (gd.flags & FLAG_JUMP_MAN_HIT) != 0;
        flip_x = flip_x && jm.look_dir == LookDirection::Right;
        let mut flip_y = false;
        let frame = jm.animation.get_current_frame();
        if frame.flags != 0 {
            if (frame.flags & ANIM_FRAME_FLIP_X) != 0 {
                flip_x = !flip_x;
            }
            if (frame.flags & ANIM_FRAME_FLIP_Y) != 0 {
                flip_y = !flip_y;
            }
        }
        draw_centered_sprite(renderer, frame.sid, jm.center_px, flip_x, flip_y);
    }
    if (gd.flags & FLAG_ENEMY_HIT) != 0 {
        draw_centered_sprite(
            renderer,
            gd.hit_anim.animation.get_current_frame().sid,
            gd.hit_anim.center_px,
            false,
            false,
        );
    }
    for prop in &gd.fg_props {
        draw_sprite(
            renderer,
            prop.sid,
            prop.position_px,
            (prop.flags & PROP_FLIP_X) != 0,
            (prop.flags & PROP_FLIP_Y) != 0,
        );
    }
    for popup in &gd.popups {
        draw_centered_sprite(renderer, popup.sid, popup.center_px, false, false);
    }
    {
        draw_sprite(
            renderer,
            gd.bonus_box.sid,
            gd.bonus_box.position_px,
            false,
            false,
        );
        let txt_pos = gd.bonus_box.position_px + BONUS_BOX_TEXT_OFFSET;
        let bonus_str = format!("{:04}", gd.bonus.max(0));
        let txt_color = if gd.bonus < 1000 {
            gd.bonus_box.warning_txt_color
        } else {
            gd.bonus_box.normal_txt_color
        };
        renderer.draw_text(txt_pos.x, txt_pos.y, &bonus_str, txt_color);
    }
    if global.is_debug_draw {
        draw_debug(gd, renderer);
    }
}

fn draw_debug(gd: &GameData, renderer: &mut dyn Renderer) {
    let white = Rgb::new(255, 255, 255);
    let orange = Rgb::new(255, 120, 0);
    let green = Rgb::new(0, 255, 0);
    let pink = Rgb::new(255, 85, 180);
    let blue = Rgb::new(0, 0, 255);
    let cyan = Rgb::new(0, 255, 255);
    let magenta = Rgb::new(255, 0, 255);
    let yellow = Rgb::new(255, 255, 0);
    let dark_gray = Rgb::new(40, 40, 40);
    let mid_gray = Rgb::new(100, 100, 100);

    for girder in &gd.girders {
        renderer.draw_line(
            girder.left_px as f32,
            girder.surface_px as f32,
            girder.right_px as f32,
            girder.surface_px as f32,
            DEBUG_LINE_THICKNESS,
            white,
        );
    }
    for elevator in &gd.elevators {
        renderer.draw_line(
            elevator.left_px as f32,
            elevator.surface_px as f32,
            elevator.right_px as f32,
            elevator.surface_px as f32,
            DEBUG_LINE_THICKNESS,
            white,
        );
    }
    for conveyor in &gd.conveyors {
        renderer.draw_line(
            conveyor.left_px as f32,
            conveyor.surface_px as f32,
            conveyor.right_px as f32,
            conveyor.surface_px as f32,
            DEBUG_LINE_THICKNESS,
            white,
        );
    }
    for rivet in &gd.rivets {
        renderer.draw_rect_outline(
            rivet.hit_body_box.left,
            rivet.hit_body_box.bottom,
            rivet.hit_body_box.right,
            rivet.hit_body_box.top,
            DEBUG_LINE_THICKNESS,
            orange,
        );
        renderer.draw_rect_outline(
            rivet.hit_jump_box.left,
            rivet.hit_jump_box.bottom,
            rivet.hit_jump_box.right,
            rivet.hit_jump_box.top,
            DEBUG_LINE_THICKNESS,
            orange,
        );
    }
    for spring in &gd.springs {
        renderer.draw_rect_outline(
            spring.body_box.left,
            spring.body_box.bottom,
            spring.body_box.right,
            spring.body_box.top,
            DEBUG_LINE_THICKNESS,
            green,
        );
    }
    for tub in &gd.tubs {
        renderer.draw_rect_outline(
            tub.body_box.left,
            tub.body_box.bottom,
            tub.body_box.right,
            tub.body_box.top,
            DEBUG_LINE_THICKNESS,
            white,
        );
    }
    for ladder in &gd.ladders {
        renderer.draw_line(
            ladder.spine_px as f32,
            ladder.bottom_px,
            ladder.spine_px as f32,
            ladder.top_px as f32,
            DEBUG_LINE_THICKNESS,
            white,
        );
    }
    for ladder in &gd.moving_ladders {
        renderer.draw_line(
            ladder.spine_px as f32,
            ladder.bottom_px,
            ladder.spine_px as f32,
            ladder.top_px as f32,
            DEBUG_LINE_THICKNESS,
            white,
        );
    }
    renderer.draw_rect_outline(
        gd.oil_can.body_box.left,
        gd.oil_can.body_box.top,
        gd.oil_can.body_box.right,
        gd.oil_can.body_box.bottom,
        DEBUG_LINE_THICKNESS,
        white,
    );
    for pickup in &gd.pickups {
        renderer.draw_rect_outline(
            pickup.collect_box.left,
            pickup.collect_box.top,
            pickup.collect_box.right,
            pickup.collect_box.bottom,
            DEBUG_LINE_THICKNESS,
            blue,
        );
    }
    if (gd.kong.flags & FLAG_KONG_ALIVE) != 0 {
        renderer.draw_rect_outline(
            gd.kong.body_box.left,
            gd.kong.body_box.top,
            gd.kong.body_box.right,
            gd.kong.body_box.bottom,
            DEBUG_LINE_THICKNESS,
            pink,
        );
    }
    if (gd.barrel_kong.flags & FLAG_BARREL_KONG_ALIVE) != 0 {
        renderer.draw_rect_outline(
            gd.barrel_kong.body_box.left,
            gd.barrel_kong.body_box.top,
            gd.barrel_kong.body_box.right,
            gd.barrel_kong.body_box.bottom,
            DEBUG_LINE_THICKNESS,
            pink,
        );
    }
    let jm = &gd.jump_man;
    renderer.draw_rect_outline(
        jm.body_box.left,
        jm.body_box.top,
        jm.body_box.right,
        jm.body_box.bottom,
        DEBUG_LINE_THICKNESS,
        pink,
    );
    renderer.draw_rect_outline(
        jm.feet_box.left,
        jm.feet_box.top,
        jm.feet_box.right,
        jm.feet_box.bottom,
        DEBUG_LINE_THICKNESS,
        white,
    );
    renderer.draw_rect_outline(
        jm.leap_box.left,
        jm.leap_box.top,
        jm.leap_box.right,
        jm.leap_box.bottom,
        DEBUG_LINE_THICKNESS,
        green,
    );
    if (jm.flags & FLAG_JM_HAMMERING) != 0 {
        renderer.draw_rect_outline(
            jm.hammer_box.left,
            jm.hammer_box.top,
            jm.hammer_box.right,
            jm.hammer_box.bottom,
            DEBUG_LINE_THICKNESS,
            green,
        );
    }
    for barrel in &gd.barrels {
        renderer.draw_rect_outline(
            barrel.body_box.left,
            barrel.body_box.top,
            barrel.body_box.right,
            barrel.body_box.bottom,
            DEBUG_LINE_THICKNESS,
            blue,
        );
        renderer.draw_rect_outline(
            barrel.ladder_box.left,
            barrel.ladder_box.top,
            barrel.ladder_box.right,
            barrel.ladder_box.bottom,
            DEBUG_LINE_THICKNESS,
            cyan,
        );
    }
    renderer.draw_line(
        WILD_LEFT_MARGIN_X,
        0.0,
        WILD_LEFT_MARGIN_X,
        WORLD_HEIGHT_PX as f32,
        DEBUG_LINE_THICKNESS,
        dark_gray,
    );
    renderer.draw_line(
        WILD_RIGHT_MARGIN_X,
        0.0,
        WILD_RIGHT_MARGIN_X,
        WORLD_HEIGHT_PX as f32,
        DEBUG_LINE_THICKNESS,
        dark_gray,
    );
    const DIR_LEN: f32 = 20.0;
    for wild in &gd.wilds {
        renderer.draw_rect_outline(
            wild.body_box.left,
            wild.body_box.top,
            wild.body_box.right,
            wild.body_box.bottom,
            DEBUG_LINE_THICKNESS,
            magenta,
        );
        let x0 = wild.position_px.x + BARREL_WILD_HALF_WIDTH_PX;
        let y0 = wild.position_px.y + BARREL_WILD_HEIGHT_PX;
        if wild.wild_type == WildType::Calm {
            for dir in NARROW_REBOUND_DIRS.iter() {
                renderer.draw_line(
                    x0,
                    y0,
                    x0 + (dir.x * DIR_LEN),
                    y0 + (dir.y * DIR_LEN),
                    DEBUG_LINE_THICKNESS,
                    mid_gray,
                );
            }
        } else {
            for dir in WIDE_REBOUND_DIRS.iter() {
                renderer.draw_line(
                    x0,
                    y0,
                    x0 + (dir.x * DIR_LEN),
                    y0 + (dir.y * DIR_LEN),
                    DEBUG_LINE_THICKNESS,
                    mid_gray,
                );
            }
        }
        renderer.draw_line(
            x0,
            y0,
            x0 + (wild.speed_dir.x * DIR_LEN),
            y0 + (wild.speed_dir.y * DIR_LEN),
            DEBUG_LINE_THICKNESS,
            yellow,
        );
    }
    for mob in &gd.mobs {
        renderer.draw_rect_outline(
            mob.body_box.left,
            mob.body_box.top,
            mob.body_box.right,
            mob.body_box.bottom,
            DEBUG_LINE_THICKNESS,
            white,
        );
        renderer.draw_rect_outline(
            mob.ladder_box.left,
            mob.ladder_box.top,
            mob.ladder_box.right,
            mob.ladder_box.bottom,
            DEBUG_LINE_THICKNESS,
            yellow,
        );
        renderer.draw_rect_outline(
            mob.left_feeler.left,
            mob.left_feeler.top,
            mob.left_feeler.right,
            mob.left_feeler.bottom,
            DEBUG_LINE_THICKNESS,
            green,
        );
        renderer.draw_rect_outline(
            mob.right_feeler.left,
            mob.right_feeler.top,
            mob.right_feeler.right,
            mob.right_feeler.bottom,
            DEBUG_LINE_THICKNESS,
            green,
        );
    }
}
