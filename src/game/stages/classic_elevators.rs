use crate::assets::sprites::SpriteId;
use crate::backend::Audio;
use crate::core::input::InputState;
use crate::core::math::{is_collision, Aabb, Vec2f};
use crate::core::rand::Xorwow;
use crate::game::types::*;
use crate::game::world::*;

static SPRING_PATH: &[PathPoint] = &[
    PathPoint {
        position_px: Vec2f::new(-24.0, 83.0),
        flags: 0,
    },
    PathPoint {
        position_px: Vec2f::new(-20.0, 74.0),
        flags: 0,
    },
    PathPoint {
        position_px: Vec2f::new(-14.0, 67.0),
        flags: FLAG_OPEN_SPRING,
    },
    PathPoint {
        position_px: Vec2f::new(1.0, 62.0),
        flags: 0,
    },
    PathPoint {
        position_px: Vec2f::new(16.0, 67.0),
        flags: FLAG_CLOSE_SPRING,
    },
    PathPoint {
        position_px: Vec2f::new(22.0, 74.0),
        flags: 0,
    },
    PathPoint {
        position_px: Vec2f::new(26.0, 83.0),
        flags: 0,
    },
    PathPoint {
        position_px: Vec2f::new(30.0, 74.0),
        flags: 0,
    },
    PathPoint {
        position_px: Vec2f::new(36.0, 67.0),
        flags: FLAG_OPEN_SPRING,
    },
    PathPoint {
        position_px: Vec2f::new(51.0, 62.0),
        flags: 0,
    },
    PathPoint {
        position_px: Vec2f::new(66.0, 67.0),
        flags: FLAG_CLOSE_SPRING,
    },
    PathPoint {
        position_px: Vec2f::new(72.0, 74.0),
        flags: 0,
    },
    PathPoint {
        position_px: Vec2f::new(76.0, 83.0),
        flags: 0,
    },
    PathPoint {
        position_px: Vec2f::new(81.0, 74.0),
        flags: 0,
    },
    PathPoint {
        position_px: Vec2f::new(87.0, 67.0),
        flags: FLAG_OPEN_SPRING,
    },
    PathPoint {
        position_px: Vec2f::new(103.0, 62.0),
        flags: 0,
    },
    PathPoint {
        position_px: Vec2f::new(118.0, 67.0),
        flags: FLAG_CLOSE_SPRING,
    },
    PathPoint {
        position_px: Vec2f::new(124.0, 74.0),
        flags: 0,
    },
    PathPoint {
        position_px: Vec2f::new(128.0, 83.0),
        flags: 0,
    },
    PathPoint {
        position_px: Vec2f::new(132.0, 74.0),
        flags: 0,
    },
    PathPoint {
        position_px: Vec2f::new(138.0, 67.0),
        flags: FLAG_OPEN_SPRING,
    },
    PathPoint {
        position_px: Vec2f::new(154.0, 62.0),
        flags: 0,
    },
    PathPoint {
        position_px: Vec2f::new(169.0, 67.0),
        flags: FLAG_CLOSE_SPRING,
    },
    PathPoint {
        position_px: Vec2f::new(175.0, 74.0),
        flags: 0,
    },
    PathPoint {
        position_px: Vec2f::new(179.0, 83.0),
        flags: FLAG_OPEN_SPRING | FLAG_FALL_SPRING,
    },
    PathPoint {
        position_px: Vec2f::new(179.0, 261.0),
        flags: 0,
    },
];

pub fn setup(gd: &mut GameData, input: &InputState, _audio: &mut dyn Audio) {
    // flat ground girder.
    spawn_girder(gd, 0, 248, 28, GirderColor::Red, FLAG_BOTTOM_GIRDER);
    // flat top girder.
    spawn_girder(gd, 0, 88, 21, GirderColor::Red, 0);
    // flat lady girder.
    spawn_girder(gd, 88, 56, 6, GirderColor::Red, 0);

    // middle girders.
    spawn_girder(gd, 0, 232, 3, GirderColor::Red, 0);
    spawn_girder(gd, 0, 192, 3, GirderColor::Red, 0);
    spawn_girder(gd, 0, 136, 3, GirderColor::Red, 0);
    spawn_girder(gd, 64, 208, 3, GirderColor::Red, 0);
    spawn_girder(gd, 56, 136, 4, GirderColor::Red, 0);
    spawn_girder(gd, 120, 232, 3, GirderColor::Red, 0);
    spawn_girder(gd, 128, 128, 3, GirderColor::Red, 0);
    spawn_girder(gd, 136, 160, 2, GirderColor::Red, 0);
    spawn_girder(gd, 152, 224, 2, GirderColor::Red, 0);
    spawn_girder(gd, 176, 216, 2, GirderColor::Red, 0);
    spawn_girder(gd, 160, 168, 2, GirderColor::Red, 0);
    spawn_girder(gd, 184, 176, 2, GirderColor::Red, 0);
    spawn_girder(gd, 200, 208, 3, GirderColor::Red, 0);
    spawn_girder(gd, 208, 184, 2, GirderColor::Red, 0);
    spawn_girder(gd, 184, 144, 5, GirderColor::Red, 0);
    spawn_girder(gd, 160, 120, 2, GirderColor::Red, 0);
    spawn_girder(gd, 184, 112, 2, GirderColor::Red, 0);
    spawn_girder(gd, 208, 104, 2, GirderColor::Red, 0);

    spawn_ladder(gd, 8, 192, 5, LadderColor::Cyan, 0);
    spawn_ladder(gd, 16, 136, 7, LadderColor::Cyan, 0);
    spawn_ladder(gd, 64, 136, 9, LadderColor::Cyan, 0);
    spawn_ladder(gd, 80, 136, 9, LadderColor::Cyan, 0);
    spawn_ladder(gd, 136, 128, 4, LadderColor::Cyan, 0);
    spawn_ladder(gd, 184, 144, 4, LadderColor::Cyan, 0);
    spawn_ladder(gd, 160, 88, 4, LadderColor::Cyan, 0);
    spawn_ladder(gd, 160, 88, 4, LadderColor::Cyan, 0);
    spawn_ladder(gd, 128, 56, 4, LadderColor::Cyan, 0);
    spawn_ladder(gd, 208, 184, 3, LadderColor::Cyan, 0);
    spawn_ladder(gd, 208, 104, 5, LadderColor::Cyan, 0);

    // left-most upward elevators
    spawn_elevator(
        gd,
        32,
        248,
        2,
        -152,
        0.0,
        GirderColor::Red,
        ElevatorDir::Vertical,
        ElevatorMode::Repeat,
    );
    spawn_elevator(
        gd,
        32,
        248,
        2,
        -152,
        0.33,
        GirderColor::Red,
        ElevatorDir::Vertical,
        ElevatorMode::Repeat,
    );
    spawn_elevator(
        gd,
        32,
        248,
        2,
        -152,
        0.66,
        GirderColor::Red,
        ElevatorDir::Vertical,
        ElevatorMode::Repeat,
    );

    // right-most downward elevators
    spawn_elevator(
        gd,
        96,
        96,
        2,
        152,
        0.0,
        GirderColor::Red,
        ElevatorDir::Vertical,
        ElevatorMode::Repeat,
    );
    spawn_elevator(
        gd,
        96,
        96,
        2,
        152,
        0.33,
        GirderColor::Red,
        ElevatorDir::Vertical,
        ElevatorMode::Repeat,
    );
    spawn_elevator(
        gd,
        96,
        96,
        2,
        152,
        0.66,
        GirderColor::Red,
        ElevatorDir::Vertical,
        ElevatorMode::Repeat,
    );

    // exit ladders are props so nothing can climb them.
    for i in 0..7 {
        spawn_prop(gd, SpriteId::LadderCyan, 64.0, (32 + (i * 8)) as f32, true, 0);
        spawn_prop(gd, SpriteId::LadderCyan, 80.0, (32 + (i * 8)) as f32, true, 0);
    }

    spawn_prop(gd, SpriteId::RedPole, 39.0, 96.0, true, 0);
    spawn_prop(gd, SpriteId::RedPole, 39.0, 128.0, true, 0);
    spawn_prop(gd, SpriteId::RedPole, 39.0, 160.0, true, 0);
    spawn_prop(gd, SpriteId::RedPole, 39.0, 192.0, true, 0);
    spawn_prop(gd, SpriteId::RedPole, 39.0, 224.0, true, 0);

    spawn_prop(gd, SpriteId::RedPole, 103.0, 96.0, true, 0);
    spawn_prop(gd, SpriteId::RedPole, 103.0, 128.0, true, 0);
    spawn_prop(gd, SpriteId::RedPole, 103.0, 160.0, true, 0);
    spawn_prop(gd, SpriteId::RedPole, 103.0, 192.0, true, 0);
    spawn_prop(gd, SpriteId::RedPole, 103.0, 224.0, true, 0);

    spawn_prop(gd, SpriteId::ElevatorBox, 32.0, 88.0, false, 0);
    spawn_prop(gd, SpriteId::ElevatorBox, 96.0, 88.0, false, 0);
    spawn_prop(gd, SpriteId::ElevatorBox, 32.0, 239.0, false, PROP_FLIP_Y);
    spawn_prop(gd, SpriteId::ElevatorBox, 96.0, 239.0, false, PROP_FLIP_Y);

    spawn_pauline(gd, Vec2f::new(96.0, 45.0), HelpColor::Cyan, false);
    spawn_kong(gd, Vec2f::new(44.0, 72.0), false);
    spawn_collectable(gd, Vec2f::new(4.0, 120.0), CollectableType::Parasol);
    spawn_collectable(gd, Vec2f::new(69.0, 199.0), CollectableType::Hat);
    spawn_collectable(gd, Vec2f::new(207.0, 94.0), CollectableType::Bag);
    spawn_mob(
        gd,
        MobType::Fireball,
        Vec2f::new(211.0, 87.0),
        LookDirection::Right,
        Vec2f::default(),
    );
    spawn_mob(
        gd,
        MobType::Fireball,
        Vec2f::new(69.0, 120.0),
        LookDirection::Right,
        Vec2f::default(),
    );
    spawn_jump_man(gd, Vec2f::new(2.0, 215.0), input);
    spawn_bonus_box(gd, Vec2f::new(171.0, 40.0), BonusBoxColor::Pink);
    gd.spring_spawn_clock_s = 10.0;
}

pub fn reset(gd: &mut GameData, input: &InputState) {
    spawn_collectable(gd, Vec2f::new(4.0, 120.0), CollectableType::Parasol);
    spawn_collectable(gd, Vec2f::new(69.0, 199.0), CollectableType::Hat);
    spawn_collectable(gd, Vec2f::new(207.0, 94.0), CollectableType::Bag);
    spawn_mob(
        gd,
        MobType::Fireball,
        Vec2f::new(211.0, 87.0),
        LookDirection::Right,
        Vec2f::default(),
    );
    spawn_mob(
        gd,
        MobType::Fireball,
        Vec2f::new(69.0, 120.0),
        LookDirection::Right,
        Vec2f::default(),
    );
    spawn_jump_man(gd, Vec2f::new(2.0, 215.0), input);
    gd.spring_spawn_clock_s = 10.0;
}

pub fn update(gd: &mut GameData, dt_s: f32, rng: &mut Xorwow, _audio: &mut dyn Audio) {
    if gd.springs.len() < 3 {
        gd.spring_spawn_clock_s += dt_s;
        if gd.spring_spawn_clock_s > 1.5 {
            spawn_spring(gd, SPRING_PATH, rng);
            gd.spring_spawn_clock_s = 0.0;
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
