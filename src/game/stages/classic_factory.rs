use crate::assets::sprites::SpriteId;
use crate::backend::Audio;
use crate::core::input::InputState;
use crate::core::math::{is_collision, Aabb, Vec2f};
use crate::core::rand::Xorwow;
use crate::game::constants::*;
use crate::game::types::*;
use crate::game::world::*;

pub fn setup(gd: &mut GameData, input: &InputState, audio: &mut dyn Audio) {
    // flat ground girder.
    spawn_girder(gd, 0, 248, 28, GirderColor::Orange, FLAG_BOTTOM_GIRDER);
    // flat lady girder.
    spawn_girder(gd, 88, 56, 6, GirderColor::Orange, 0);
    // middle girders.
    spawn_girder(gd, 8, 168, 5, GirderColor::Orange, 0);
    spawn_girder(gd, 64, 168, 11, GirderColor::Orange, 0);
    spawn_girder(gd, 168, 168, 5, GirderColor::Orange, 0);

    spawn_ladder(gd, 24, 208, 5, LadderColor::White, 0);
    spawn_ladder(gd, 80, 208, 5, LadderColor::White, 0);
    spawn_ladder(gd, 136, 208, 5, LadderColor::White, 0);
    spawn_ladder(gd, 192, 208, 5, LadderColor::White, 0);
    spawn_ladder(gd, 64, 168, 5, LadderColor::White, 0);
    spawn_ladder(gd, 144, 168, 5, LadderColor::White, 0);
    spawn_ladder(gd, 24, 128, 5, LadderColor::White, 0);
    spawn_ladder(gd, 80, 128, 5, LadderColor::White, 0);
    spawn_ladder(gd, 136, 128, 5, LadderColor::White, 0);
    spawn_ladder(gd, 192, 128, 5, LadderColor::White, 0);
    spawn_ladder(gd, 128, 56, 4, LadderColor::White, 0);

    spawn_moving_ladder(gd, 200, 88, 2, 3, LadderColor::White);
    spawn_moving_ladder(gd, 16, 88, 2, 3, LadderColor::White);

    // full conveyors
    spawn_conveyor(
        gd,
        -10,
        WORLD_WIDTH_PX + 10,
        88,
        2,
        211,
        8,
        26,
        ConveyorColor::Orange,
    );

    // bottom conveyor with tubs that go fully left to right.
    spawn_conveyor(
        gd,
        -141,
        WORLD_WIDTH_PX + 141,
        208,
        2,
        211,
        8,
        26,
        ConveyorColor::Orange,
    );

    // half conveyors
    spawn_conveyor(gd, -141, 105, 128, -100, 95, 0, 12, ConveyorColor::Orange);
    spawn_conveyor(
        gd,
        119,
        WORLD_WIDTH_PX + 141,
        128,
        119,
        -100,
        128,
        12,
        ConveyorColor::Orange,
    );

    // exit ladders are props so nothing can climb them.
    for i in 0..7 {
        spawn_prop(gd, SpriteId::LadderWhite, 64.0, (32 + (i * 8)) as f32, true, 0);
        spawn_prop(gd, SpriteId::LadderWhite, 80.0, (32 + (i * 8)) as f32, true, 0);
    }

    spawn_prop(gd, SpriteId::WireFence, 96.0, 144.0, true, 0);
    spawn_oil_can(gd, 104, 128, false);
    light_oil_can(&mut gd.oil_can, false, audio);
    spawn_kong(gd, Vec2f::new(50.0, 72.0), true);
    spawn_pauline(gd, Vec2f::new(96.0, 45.0), HelpColor::White, false);
    spawn_jump_man(gd, Vec2f::new(20.0, 240.0), input);
    spawn_collectable(gd, Vec2f::new(196.0, 152.0), CollectableType::Parasol);
    spawn_collectable(gd, Vec2f::new(61.0, 159.0), CollectableType::Hat);
    spawn_collectable(gd, Vec2f::new(119.0, 238.0), CollectableType::Bag);
    spawn_hammer(gd, Vec2f::new(104.0, 178.0), HammerNumber::Hammer0);
    spawn_hammer(gd, Vec2f::new(16.0, 139.0), HammerNumber::Hammer1);
    spawn_bonus_box(gd, Vec2f::new(171.0, 40.0), BonusBoxColor::Orange);
}

pub fn reset(gd: &mut GameData, input: &InputState) {
    spawn_collectable(gd, Vec2f::new(196.0, 152.0), CollectableType::Parasol);
    spawn_collectable(gd, Vec2f::new(61.0, 159.0), CollectableType::Hat);
    spawn_collectable(gd, Vec2f::new(119.0, 238.0), CollectableType::Bag);
    spawn_hammer(gd, Vec2f::new(104.0, 178.0), HammerNumber::Hammer0);
    spawn_hammer(gd, Vec2f::new(16.0, 139.0), HammerNumber::Hammer1);
    spawn_jump_man(gd, Vec2f::new(20.0, 240.0), input);
    spawn_tub(gd, 45, 112, TubType::Cement);
}

pub fn update(gd: &mut GameData, dt_s: f32, rng: &mut Xorwow, audio: &mut dyn Audio) {
    let diff_idx = gd.difficulty_index();
    if gd.mobs.len() < FACTORY_LEVEL_MOB_COUNT[diff_idx] {
        gd.mob_spawn_clock_s += dt_s;
        if gd.mob_spawn_clock_s > MOB_MIN_SPAWN_INTERVAL_S {
            let launch_dir = if rng.uniform_i32(0, 1) == 0 {
                -1.0
            } else {
                1.0
            };
            spawn_mob(
                gd,
                MobType::Fireball,
                Vec2f::new(112.0, 122.0),
                LookDirection::Left,
                Vec2f::new(
                    launch_dir * MOB_LAUNCH_SPEED_X_PX_PER_S,
                    MOB_LAUNCH_SPEED_Y_PX_PER_S,
                ),
            );
            gd.mob_spawn_clock_s = 0.0;
            light_oil_can(&mut gd.oil_can, false, audio);
            if (gd.jump_man.flags & FLAG_JM_HAMMERING) != 0 {
                set_mob_vulnerability(gd, true);
            }
        }
    }

    if gd.tubs.len() < FACTORY_LEVEL_TUB_COUNT {
        const TUB_SEPARATION_PX: i32 = 62;
        let mut top_left_tubs_count = 0usize;
        let mut top_right_tubs_count = 0usize;
        let mut bottom_tubs_count = 0usize;
        let mut bottom_tub_min_x = 9999.0f32;
        let mut bottom_tub_max_x = -9999.0f32;
        for tub in &gd.tubs {
            if tub.position_px.y < 136.0 {
                if tub.position_px.x < 112.0 {
                    top_left_tubs_count += 1;
                } else {
                    top_right_tubs_count += 1;
                }
            } else {
                bottom_tubs_count += 1;
                bottom_tub_min_x = bottom_tub_min_x.min(tub.position_px.x);
                bottom_tub_max_x = bottom_tub_max_x.max(tub.position_px.x);
            }
        }
        let mut spawn_count = 0i32;
        if top_left_tubs_count == 0 {
            while top_left_tubs_count < FACTORY_LEVEL_TOP_CONVEYORS_TUB_COUNT {
                spawn_tub(
                    gd,
                    -16 + (spawn_count * -TUB_SEPARATION_PX),
                    120,
                    TubType::Cement,
                );
                top_left_tubs_count += 1;
                spawn_count += 1;
            }
        }
        spawn_count = 0;
        if top_right_tubs_count == 0 {
            while top_right_tubs_count < FACTORY_LEVEL_TOP_CONVEYORS_TUB_COUNT {
                spawn_tub(
                    gd,
                    WORLD_WIDTH_PX + (spawn_count * TUB_SEPARATION_PX),
                    120,
                    TubType::Cement,
                );
                top_right_tubs_count += 1;
                spawn_count += 1;
            }
        }
        if bottom_tubs_count < FACTORY_LEVEL_BOTTOM_CONVEYOR_TUB_COUNT {
            let bottom_dir = gd
                .conveyors
                .iter()
                .find(|c| c.surface_px == 208)
                .expect("bottom conveyor must exist")
                .belt_dir;

            if bottom_dir == LookDirection::Left
                && (bottom_tub_max_x < (WORLD_WIDTH_PX - TUB_SEPARATION_PX) as f32)
            {
                spawn_count = 0;
                while spawn_count < 3
                    && bottom_tubs_count < FACTORY_LEVEL_BOTTOM_CONVEYOR_TUB_COUNT
                {
                    spawn_tub(
                        gd,
                        WORLD_WIDTH_PX + (spawn_count * TUB_SEPARATION_PX),
                        200,
                        TubType::Cement,
                    );
                    spawn_count += 1;
                    bottom_tubs_count += 1;
                }
            }
            if bottom_dir == LookDirection::Right
                && (bottom_tub_min_x
                    > (TUB_SEPARATION_PX - TUB_WIDTH_PX[TubType::Cement as usize]) as f32)
            {
                spawn_count = 0;
                while spawn_count < 3
                    && bottom_tubs_count < FACTORY_LEVEL_BOTTOM_CONVEYOR_TUB_COUNT
                {
                    spawn_tub(
                        gd,
                        -TUB_WIDTH_PX[TubType::Cement as usize]
                            + (spawn_count * -TUB_SEPARATION_PX),
                        200,
                        TubType::Cement,
                    );
                    spawn_count += 1;
                    bottom_tubs_count += 1;
                }
            }
        }
    }
}

pub fn is_won(gd: &GameData) -> bool {
    const WIN_BOX: Aabb = Aabb {
        left: 121.0,
        right: 143.0,
        top: 48.0,
        bottom: 30.0,
    };
    is_collision(&gd.jump_man.body_box, &WIN_BOX)
}
