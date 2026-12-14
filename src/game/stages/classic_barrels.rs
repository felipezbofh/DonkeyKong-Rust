use crate::assets::sprites::SpriteId;
use crate::backend::Audio;
use crate::core::input::InputState;
use crate::core::math::{is_collision, Aabb, Vec2f};
use crate::core::rand::Xorwow;
use crate::game::constants::*;
use crate::game::types::*;
use crate::game::world::*;

pub fn setup(gd: &mut GameData, input: &InputState, _audio: &mut dyn Audio) {
    // flat ground girder.
    spawn_girder(gd, 0, 248, 14, GirderColor::Red, FLAG_BOTTOM_GIRDER);
    spawn_girder(gd, 112, 247, 2, GirderColor::Red, FLAG_BOTTOM_GIRDER);
    spawn_girder(gd, 128, 246, 2, GirderColor::Red, FLAG_BOTTOM_GIRDER);
    spawn_girder(gd, 144, 245, 2, GirderColor::Red, FLAG_BOTTOM_GIRDER);
    spawn_girder(gd, 160, 244, 2, GirderColor::Red, FLAG_BOTTOM_GIRDER);
    spawn_girder(gd, 176, 243, 2, GirderColor::Red, FLAG_BOTTOM_GIRDER);
    spawn_girder(gd, 192, 242, 2, GirderColor::Red, FLAG_BOTTOM_GIRDER);
    spawn_girder(gd, 208, 241, 2, GirderColor::Red, FLAG_BOTTOM_GIRDER);

    // flat top girder.
    spawn_girder(gd, 0, 84, 18, GirderColor::Red, 0);

    // flat lady girder.
    spawn_girder(gd, 88, 56, 6, GirderColor::Red, 0);

    // sloping platforms.
    struct Platform {
        left_px: i32,
        top_px: i32,
        width_girder_units: i32,
        unit_y_offset: i32,
    }
    const PLATFORMS: [Platform; 5] = [
        Platform {
            left_px: 0,
            top_px: 208,
            width_girder_units: 13,
            unit_y_offset: 1,
        },
        Platform {
            left_px: 16,
            top_px: 187,
            width_girder_units: 13,
            unit_y_offset: -1,
        },
        Platform {
            left_px: 0,
            top_px: 142,
            width_girder_units: 13,
            unit_y_offset: 1,
        },
        Platform {
            left_px: 16,
            top_px: 121,
            width_girder_units: 13,
            unit_y_offset: -1,
        },
        Platform {
            left_px: 144,
            top_px: 85,
            width_girder_units: 4,
            unit_y_offset: 1,
        },
    ];
    for p in PLATFORMS {
        for i in 0..p.width_girder_units {
            let left_px = p.left_px + (GIRDER_UNIT_WIDTH_PX * i);
            let top_px = p.top_px + (p.unit_y_offset * i);
            spawn_girder(gd, left_px, top_px, 2, GirderColor::Red, 0);
        }
    }

    // static ladders.
    spawn_ladder(gd, 184, 219, 3, LadderColor::Cyan, 0);
    spawn_ladder(gd, 32, 186, 3, LadderColor::Cyan, 0);
    spawn_ladder(gd, 96, 182, 4, LadderColor::Cyan, 0);
    spawn_ladder(gd, 112, 149, 4, LadderColor::Cyan, 0);
    spawn_ladder(gd, 72, 118, 4, LadderColor::Cyan, 0);
    spawn_ladder(gd, 184, 153, 3, LadderColor::Cyan, 0);
    spawn_ladder(gd, 32, 120, 3, LadderColor::Cyan, 0);
    spawn_ladder(gd, 184, 87, 3, LadderColor::Cyan, 0);
    spawn_ladder(gd, 128, 56, 4, LadderColor::Cyan, 0);

    // topless ladders.
    spawn_ladder(gd, 80, 220, 1, LadderColor::Cyan, FLAG_CLIMBABLE_NO_TOP);
    spawn_ladder(gd, 80, 240, 1, LadderColor::Cyan, FLAG_CLIMBABLE_NO_TOP);
    spawn_ladder(gd, 64, 176, 1, LadderColor::Cyan, FLAG_CLIMBABLE_NO_TOP);
    spawn_ladder(gd, 64, 152, 1, LadderColor::Cyan, FLAG_CLIMBABLE_NO_TOP);
    spawn_ladder(gd, 168, 144, 1, LadderColor::Cyan, FLAG_CLIMBABLE_NO_TOP);
    spawn_ladder(gd, 168, 112, 2, LadderColor::Cyan, FLAG_CLIMBABLE_NO_TOP);
    spawn_ladder(gd, 88, 104, 2, LadderColor::Cyan, FLAG_CLIMBABLE_NO_TOP);
    spawn_ladder(gd, 88, 88, 1, LadderColor::Cyan, FLAG_CLIMBABLE_NO_TOP);

    // exit ladders are props so nothing can climb them.
    for i in 0..7 {
        spawn_prop(gd, SpriteId::LadderCyan, 64.0, (32 + (i * 8)) as f32, true, 0);
        spawn_prop(gd, SpriteId::LadderCyan, 80.0, (32 + (i * 8)) as f32, true, 0);
    }

    spawn_pauline(gd, Vec2f::new(96.0, 45.0), HelpColor::Cyan, false);
    spawn_prop(gd, SpriteId::BarrelStack, 0.0, 51.0, false, 0);
    spawn_oil_can(gd, 16, 232, false);
    spawn_jump_man(gd, Vec2f::new(20.0, 240.0), input);
    spawn_barrel_kong(
        gd,
        Vec2f::new(43.0, 68.0),
        LookDirection::Right,
        true,
        true,
        true,
    );
    spawn_hammer(gd, Vec2f::new(17.0, 98.0), HammerNumber::Hammer0);
    spawn_hammer(gd, Vec2f::new(165.0, 195.0), HammerNumber::Hammer1);
    spawn_bonus_box(gd, Vec2f::new(171.0, 40.0), BonusBoxColor::Pink);

    gd.mob_spawn_clock_s = 0.0;
}

pub fn reset(gd: &mut GameData, input: &InputState) {
    spawn_hammer(gd, Vec2f::new(17.0, 98.0), HammerNumber::Hammer0);
    spawn_hammer(gd, Vec2f::new(165.0, 195.0), HammerNumber::Hammer1);
    spawn_jump_man(gd, Vec2f::new(20.0, 240.0), input);
    spawn_barrel_kong(
        gd,
        Vec2f::new(47.0, 68.0),
        LookDirection::Right,
        true,
        true,
        true,
    );
    gd.oil_can.state = OilCanState::NotLit;
    gd.mob_spawn_clock_s = 0.0;
}

pub fn update(gd: &mut GameData, dt_s: f32, _rng: &mut Xorwow, _audio: &mut dyn Audio) {
    let diff_idx = gd.difficulty_index();
    if gd.mobs.len() < BARREL_LEVEL_MOB_COUNT[diff_idx] {
        gd.mob_spawn_clock_s += dt_s;
        if gd.mob_spawn_clock_s > BARREL_LEVEL_BLUE_SPAWN_INTERVAL_S[diff_idx] {
            gd.barrel_kong.flags |= FLAG_BARREL_KONG_FORCE_BLUE_BARREL;
            gd.mob_spawn_clock_s = 0.0;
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
