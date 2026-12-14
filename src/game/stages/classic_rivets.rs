use crate::assets::sprites::SpriteId;
use crate::backend::Audio;
use crate::core::input::InputState;
use crate::core::math::Vec2f;
use crate::core::rand::Xorwow;
use crate::game::constants::*;
use crate::game::types::*;
use crate::game::world::*;

fn spawn_rivets(gd: &mut GameData) {
    spawn_rivet(gd, 56, 87);
    spawn_rivet(gd, 160, 87);
    spawn_rivet(gd, 56, 127);
    spawn_rivet(gd, 160, 127);
    spawn_rivet(gd, 56, 167);
    spawn_rivet(gd, 160, 167);
    spawn_rivet(gd, 56, 207);
    spawn_rivet(gd, 160, 207);
}

fn spawn_collectables(gd: &mut GameData) {
    spawn_collectable(gd, Vec2f::new(28.0, 72.0), CollectableType::Parasol);
    spawn_collectable(gd, Vec2f::new(197.0, 199.0), CollectableType::Hat);
    spawn_collectable(gd, Vec2f::new(127.0, 238.0), CollectableType::Bag);
    spawn_hammer(gd, Vec2f::new(105.0, 98.0), HammerNumber::Hammer0);
    spawn_hammer(gd, Vec2f::new(8.0, 138.0), HammerNumber::Hammer1);
}

pub fn setup(gd: &mut GameData, input: &InputState, _audio: &mut dyn Audio) {
    // flat ground girder.
    spawn_girder(gd, 0, 248, 28, GirderColor::Blue, FLAG_BOTTOM_GIRDER);
    // lady girder.
    spawn_girder(gd, 56, 48, 14, GirderColor::Blue, 0);

    spawn_girder(gd, 8, 208, 6, GirderColor::Blue, 0);
    spawn_girder(gd, 64, 208, 12, GirderColor::Blue, 0);
    spawn_girder(gd, 168, 208, 6, GirderColor::Blue, 0);

    spawn_girder(gd, 16, 168, 5, GirderColor::Blue, 0);
    spawn_girder(gd, 64, 168, 12, GirderColor::Blue, 0);
    spawn_girder(gd, 168, 168, 5, GirderColor::Blue, 0);

    spawn_girder(gd, 24, 128, 4, GirderColor::Blue, 0);
    spawn_girder(gd, 64, 128, 12, GirderColor::Blue, 0);
    spawn_girder(gd, 168, 128, 4, GirderColor::Blue, 0);

    spawn_girder(gd, 32, 88, 3, GirderColor::Blue, 0);
    spawn_girder(gd, 64, 88, 12, GirderColor::Blue, 0);
    spawn_girder(gd, 168, 88, 3, GirderColor::Blue, 0);

    spawn_ladder(gd, 32, 88, 5, LadderColor::Yellow, 0);
    spawn_ladder(gd, 64, 88, 5, LadderColor::Yellow, 0);
    spawn_ladder(gd, 152, 88, 5, LadderColor::Yellow, 0);
    spawn_ladder(gd, 184, 88, 5, LadderColor::Yellow, 0);

    spawn_ladder(gd, 24, 128, 5, LadderColor::Yellow, 0);
    spawn_ladder(gd, 104, 128, 5, LadderColor::Yellow, 0);
    spawn_ladder(gd, 192, 128, 5, LadderColor::Yellow, 0);

    spawn_ladder(gd, 16, 168, 5, LadderColor::Yellow, 0);
    spawn_ladder(gd, 72, 168, 5, LadderColor::Yellow, 0);
    spawn_ladder(gd, 144, 168, 5, LadderColor::Yellow, 0);
    spawn_ladder(gd, 200, 168, 5, LadderColor::Yellow, 0);

    spawn_ladder(gd, 8, 208, 5, LadderColor::Yellow, 0);
    spawn_ladder(gd, 104, 208, 5, LadderColor::Yellow, 0);
    spawn_ladder(gd, 208, 208, 5, LadderColor::Yellow, 0);

    spawn_rivets(gd);

    spawn_kong(gd, Vec2f::new(112.0, 72.0), false);
    spawn_prop(gd, SpriteId::CyanPole, 71.0, 56.0, true, 0);
    spawn_prop(gd, SpriteId::CyanPole, 151.0, 56.0, true, 0);

    spawn_pauline(gd, Vec2f::new(112.0, 37.0), HelpColor::Blue, true);
    spawn_jump_man(gd, Vec2f::new(42.0, 232.0), input);

    spawn_collectables(gd);

    spawn_bonus_box(gd, Vec2f::new(171.0, 40.0), BonusBoxColor::Blue);

    gd.mob_spawn_clock_s = 0.0;
}

pub fn reset(gd: &mut GameData, input: &InputState) {
    spawn_rivets(gd);
    spawn_collectables(gd);
    spawn_jump_man(gd, Vec2f::new(42.0, 232.0), input);
    gd.mob_spawn_clock_s = 0.0;
}

pub fn update(gd: &mut GameData, dt_s: f32, rng: &mut Xorwow, _audio: &mut dyn Audio) {
    const LEFT_SPAWN_POS: [Vec2f; 4] = [
        Vec2f::new(8.0, 240.0),
        Vec2f::new(14.0, 200.0),
        Vec2f::new(23.0, 160.0),
        Vec2f::new(31.0, 120.0),
    ];
    const RIGHT_SPAWN_POS: [Vec2f; 4] = [
        Vec2f::new(216.0, 240.0),
        Vec2f::new(205.0, 200.0),
        Vec2f::new(197.0, 160.0),
        Vec2f::new(189.0, 120.0),
    ];
    let diff_idx = gd.difficulty_index();
    if gd.mobs.len() < RIVETS_LEVEL_MOB_COUNT {
        gd.mob_spawn_clock_s += dt_s;
        if gd.mob_spawn_clock_s > RIVETS_LEVEL_MOB_SPAWN_INTERVAL_S[diff_idx] {
            let spawn_choice = rng.uniform_usize(0, 3);
            if gd.jump_man.center_px.x <= WORLD_HALF_WIDTH_PX as f32 {
                spawn_mob(
                    gd,
                    MobType::Firefox,
                    RIGHT_SPAWN_POS[spawn_choice],
                    LookDirection::Left,
                    Vec2f::default(),
                );
            } else {
                spawn_mob(
                    gd,
                    MobType::Firefox,
                    LEFT_SPAWN_POS[spawn_choice],
                    LookDirection::Right,
                    Vec2f::default(),
                );
            }
            gd.mob_spawn_clock_s = 0.0;
        }
    }
}

pub fn is_won(gd: &GameData) -> bool {
    gd.rivets.is_empty() && gd.jump_man.state != JumpManState::Dying
}

pub fn on_won(gd: &mut GameData) {
    clear_static_world(gd);
    spawn_girder(gd, 0, 248, 28, GirderColor::Blue, FLAG_BOTTOM_GIRDER);

    spawn_girder(gd, 8, 208, 6, GirderColor::Blue, 0);
    spawn_girder(gd, 168, 208, 6, GirderColor::Blue, 0);

    spawn_girder(gd, 16, 168, 5, GirderColor::Blue, 0);
    spawn_girder(gd, 168, 168, 5, GirderColor::Blue, 0);

    spawn_girder(gd, 24, 128, 4, GirderColor::Blue, 0);
    spawn_girder(gd, 168, 128, 4, GirderColor::Blue, 0);

    spawn_girder(gd, 32, 88, 3, GirderColor::Blue, 0);
    spawn_girder(gd, 168, 88, 3, GirderColor::Blue, 0);

    spawn_ladder(gd, 32, 88, 5, LadderColor::Yellow, 0);
    spawn_ladder(gd, 184, 88, 5, LadderColor::Yellow, 0);

    spawn_ladder(gd, 24, 128, 5, LadderColor::Yellow, 0);
    spawn_ladder(gd, 192, 128, 5, LadderColor::Yellow, 0);

    spawn_ladder(gd, 16, 168, 5, LadderColor::Yellow, 0);
    spawn_ladder(gd, 200, 168, 5, LadderColor::Yellow, 0);

    spawn_ladder(gd, 8, 208, 5, LadderColor::Yellow, 0);
    spawn_ladder(gd, 208, 208, 5, LadderColor::Yellow, 0);
}
