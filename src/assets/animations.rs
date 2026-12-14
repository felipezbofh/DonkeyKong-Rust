use crate::assets::sprites::SpriteId;
use crate::core::animation::{
    AnimationFrame, AnimationFrames, ANIM_FRAME_FLIP_X, ANIM_FRAME_FLIP_Y,
    ANIM_FRAME_HAMMER_DOWN, ANIM_FRAME_HAMMER_UP,
};
use crate::game::constants::{
    JUMP_MAN_HAMMER_SWING_DELTA_S, JUMP_MAN_RUN_FRAME_DELTA_S,
    JUMP_MAN_RUN_HAMMERING_FRAME_DELTA_S,
};
use crate::game::types::{Character, MobType};

pub const INFINITE_DELTA_S: f32 = 1.0e10;

pub mod mario {
    use super::*;

    pub static IDLE: AnimationFrames = AnimationFrames {
        frames: &[AnimationFrame {
            sid: SpriteId::MarioIdle,
            flags: 0,
        }],
        frame_delta_s: INFINITE_DELTA_S,
    };

    pub static RUN: AnimationFrames = AnimationFrames {
        frames: &[
            AnimationFrame {
                sid: SpriteId::MarioIdle,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::MarioRun0,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::MarioIdle,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::MarioRun1,
                flags: 0,
            },
        ],
        frame_delta_s: JUMP_MAN_RUN_FRAME_DELTA_S,
    };

    pub static JUMP: AnimationFrames = AnimationFrames {
        frames: &[AnimationFrame {
            sid: SpriteId::MarioJumping,
            flags: 0,
        }],
        frame_delta_s: INFINITE_DELTA_S,
    };

    pub static CLIMBING: AnimationFrames = AnimationFrames {
        frames: &[
            AnimationFrame {
                sid: SpriteId::MarioClimbing,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::MarioClimbing,
                flags: ANIM_FRAME_FLIP_X,
            },
        ],
        frame_delta_s: 0.2,
    };

    pub static CLIMB_IDLE: AnimationFrames = AnimationFrames {
        frames: &[AnimationFrame {
            sid: SpriteId::MarioClimbIdle,
            flags: 0,
        }],
        frame_delta_s: INFINITE_DELTA_S,
    };

    pub static CLIMB_OFF: AnimationFrames = AnimationFrames {
        frames: &[
            AnimationFrame {
                sid: SpriteId::MarioClimbOff0,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::MarioClimbOff1,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::MarioClimbOff2,
                flags: 0,
            },
        ],
        frame_delta_s: 0.10,
    };

    pub static HIT: AnimationFrames = AnimationFrames {
        frames: &[AnimationFrame {
            sid: SpriteId::MarioHit,
            flags: 0,
        }],
        frame_delta_s: INFINITE_DELTA_S,
    };

    pub static DYING: AnimationFrames = AnimationFrames {
        frames: &[
            AnimationFrame {
                sid: SpriteId::MarioDying0,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::MarioDying1,
                flags: ANIM_FRAME_FLIP_X,
            },
            AnimationFrame {
                sid: SpriteId::MarioDying0,
                flags: ANIM_FRAME_FLIP_Y,
            },
            AnimationFrame {
                sid: SpriteId::MarioDying1,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::MarioDying0,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::MarioDying1,
                flags: ANIM_FRAME_FLIP_X,
            },
            AnimationFrame {
                sid: SpriteId::MarioDying0,
                flags: ANIM_FRAME_FLIP_Y,
            },
            AnimationFrame {
                sid: SpriteId::MarioDying1,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::MarioDying0,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::MarioDying1,
                flags: ANIM_FRAME_FLIP_X,
            },
            AnimationFrame {
                sid: SpriteId::MarioDying0,
                flags: ANIM_FRAME_FLIP_Y,
            },
            AnimationFrame {
                sid: SpriteId::MarioDying1,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::MarioDying0,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::MarioDying2,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::MarioDying2,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::MarioDying2,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::MarioDying2,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::MarioDying2,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::MarioDying2,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::MarioDying2,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::MarioDying2,
                flags: 0,
            },
        ],
        frame_delta_s: 0.14,
    };

    pub static IDLE_HAMMERING: AnimationFrames = AnimationFrames {
        frames: &[
            AnimationFrame {
                sid: SpriteId::MarioIdleRedHammerUp,
                flags: ANIM_FRAME_HAMMER_UP,
            },
            AnimationFrame {
                sid: SpriteId::MarioIdleRedHammerDown,
                flags: ANIM_FRAME_HAMMER_DOWN,
            },
        ],
        frame_delta_s: JUMP_MAN_HAMMER_SWING_DELTA_S,
    };

    pub static RUN_HAMMERING: AnimationFrames = AnimationFrames {
        frames: &[
            AnimationFrame {
                sid: SpriteId::MarioIdleRedHammerUp,
                flags: ANIM_FRAME_HAMMER_UP,
            },
            AnimationFrame {
                sid: SpriteId::MarioRun0RedHammerUp,
                flags: ANIM_FRAME_HAMMER_UP,
            },
            AnimationFrame {
                sid: SpriteId::MarioIdleRedHammerUp,
                flags: ANIM_FRAME_HAMMER_UP,
            },
            AnimationFrame {
                sid: SpriteId::MarioRun1RedHammerUp,
                flags: ANIM_FRAME_HAMMER_UP,
            },
            AnimationFrame {
                sid: SpriteId::MarioIdleRedHammerDown,
                flags: ANIM_FRAME_HAMMER_DOWN,
            },
            AnimationFrame {
                sid: SpriteId::MarioRun0RedHammerDown,
                flags: ANIM_FRAME_HAMMER_DOWN,
            },
            AnimationFrame {
                sid: SpriteId::MarioIdleRedHammerDown,
                flags: ANIM_FRAME_HAMMER_DOWN,
            },
            AnimationFrame {
                sid: SpriteId::MarioRun1RedHammerDown,
                flags: ANIM_FRAME_HAMMER_DOWN,
            },
        ],
        frame_delta_s: JUMP_MAN_RUN_HAMMERING_FRAME_DELTA_S,
    };

    pub static IDLE_EXPIRING_HAMMERING: AnimationFrames = AnimationFrames {
        frames: &[
            AnimationFrame {
                sid: SpriteId::MarioIdleRedHammerUp,
                flags: ANIM_FRAME_HAMMER_UP,
            },
            AnimationFrame {
                sid: SpriteId::MarioIdleYellowHammerUp,
                flags: ANIM_FRAME_HAMMER_UP,
            },
            AnimationFrame {
                sid: SpriteId::MarioIdleRedHammerDown,
                flags: ANIM_FRAME_HAMMER_DOWN,
            },
            AnimationFrame {
                sid: SpriteId::MarioIdleYellowHammerDown,
                flags: ANIM_FRAME_HAMMER_DOWN,
            },
            AnimationFrame {
                sid: SpriteId::MarioIdleRedHammerUp,
                flags: ANIM_FRAME_HAMMER_UP,
            },
            AnimationFrame {
                sid: SpriteId::MarioIdleYellowHammerUp,
                flags: ANIM_FRAME_HAMMER_UP,
            },
            AnimationFrame {
                sid: SpriteId::MarioIdleRedHammerDown,
                flags: ANIM_FRAME_HAMMER_DOWN,
            },
            AnimationFrame {
                sid: SpriteId::MarioIdleYellowHammerDown,
                flags: ANIM_FRAME_HAMMER_DOWN,
            },
        ],
        frame_delta_s: JUMP_MAN_HAMMER_SWING_DELTA_S / 2.0,
    };

    pub static RUN_EXPIRING_HAMMERING: AnimationFrames = AnimationFrames {
        frames: &[
            AnimationFrame {
                sid: SpriteId::MarioIdleRedHammerUp,
                flags: ANIM_FRAME_HAMMER_UP,
            },
            AnimationFrame {
                sid: SpriteId::MarioRun0RedHammerUp,
                flags: ANIM_FRAME_HAMMER_UP,
            },
            AnimationFrame {
                sid: SpriteId::MarioIdleYellowHammerUp,
                flags: ANIM_FRAME_HAMMER_UP,
            },
            AnimationFrame {
                sid: SpriteId::MarioRun1YellowHammerUp,
                flags: ANIM_FRAME_HAMMER_UP,
            },
            AnimationFrame {
                sid: SpriteId::MarioIdleRedHammerDown,
                flags: ANIM_FRAME_HAMMER_DOWN,
            },
            AnimationFrame {
                sid: SpriteId::MarioRun0RedHammerDown,
                flags: ANIM_FRAME_HAMMER_DOWN,
            },
            AnimationFrame {
                sid: SpriteId::MarioIdleYellowHammerDown,
                flags: ANIM_FRAME_HAMMER_DOWN,
            },
            AnimationFrame {
                sid: SpriteId::MarioRun1YellowHammerDown,
                flags: ANIM_FRAME_HAMMER_DOWN,
            },
        ],
        frame_delta_s: JUMP_MAN_RUN_HAMMERING_FRAME_DELTA_S,
    };
}

pub mod luigi {
    use super::*;

    pub static IDLE: AnimationFrames = AnimationFrames {
        frames: &[AnimationFrame {
            sid: SpriteId::LuigiIdle,
            flags: 0,
        }],
        frame_delta_s: INFINITE_DELTA_S,
    };

    pub static RUN: AnimationFrames = AnimationFrames {
        frames: &[
            AnimationFrame {
                sid: SpriteId::LuigiIdle,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::LuigiRun0,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::LuigiIdle,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::LuigiRun1,
                flags: 0,
            },
        ],
        frame_delta_s: 0.15,
    };

    pub static JUMP: AnimationFrames = AnimationFrames {
        frames: &[AnimationFrame {
            sid: SpriteId::LuigiJumping,
            flags: 0,
        }],
        frame_delta_s: INFINITE_DELTA_S,
    };

    pub static CLIMBING: AnimationFrames = AnimationFrames {
        frames: &[
            AnimationFrame {
                sid: SpriteId::LuigiClimbing,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::LuigiClimbing,
                flags: ANIM_FRAME_FLIP_X,
            },
        ],
        frame_delta_s: 0.2,
    };

    pub static CLIMB_IDLE: AnimationFrames = AnimationFrames {
        frames: &[AnimationFrame {
            sid: SpriteId::LuigiClimbIdle,
            flags: 0,
        }],
        frame_delta_s: INFINITE_DELTA_S,
    };

    pub static CLIMB_OFF: AnimationFrames = AnimationFrames {
        frames: &[
            AnimationFrame {
                sid: SpriteId::LuigiClimbOff0,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::LuigiClimbOff1,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::LuigiClimbOff2,
                flags: 0,
            },
        ],
        frame_delta_s: 0.15,
    };

    pub static HIT: AnimationFrames = AnimationFrames {
        frames: &[AnimationFrame {
            sid: SpriteId::LuigiHit,
            flags: 0,
        }],
        frame_delta_s: INFINITE_DELTA_S,
    };

    pub static DYING: AnimationFrames = AnimationFrames {
        frames: &[
            AnimationFrame {
                sid: SpriteId::LuigiDying0,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::LuigiDying1,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::LuigiDying0,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::LuigiDying1,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::LuigiDying0,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::LuigiDying1,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::LuigiDying0,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::LuigiDying1,
                flags: 0,
            },
            AnimationFrame {
                sid: SpriteId::LuigiDying2,
                flags: 0,
            },
        ],
        frame_delta_s: 0.3,
    };

    pub static IDLE_HAMMERING: AnimationFrames = AnimationFrames {
        frames: &[
            AnimationFrame {
                sid: SpriteId::LuigiIdleRedHammerUp,
                flags: ANIM_FRAME_HAMMER_UP,
            },
            AnimationFrame {
                sid: SpriteId::LuigiIdleRedHammerDown,
                flags: ANIM_FRAME_HAMMER_DOWN,
            },
        ],
        frame_delta_s: JUMP_MAN_HAMMER_SWING_DELTA_S,
    };

    pub static RUN_HAMMERING: AnimationFrames = AnimationFrames {
        frames: &[
            AnimationFrame {
                sid: SpriteId::LuigiIdleRedHammerUp,
                flags: ANIM_FRAME_HAMMER_UP,
            },
            AnimationFrame {
                sid: SpriteId::LuigiRun0RedHammerUp,
                flags: ANIM_FRAME_HAMMER_UP,
            },
            AnimationFrame {
                sid: SpriteId::LuigiIdleRedHammerUp,
                flags: ANIM_FRAME_HAMMER_UP,
            },
            AnimationFrame {
                sid: SpriteId::LuigiRun1RedHammerUp,
                flags: ANIM_FRAME_HAMMER_UP,
            },
            AnimationFrame {
                sid: SpriteId::LuigiIdleRedHammerDown,
                flags: ANIM_FRAME_HAMMER_DOWN,
            },
            AnimationFrame {
                sid: SpriteId::LuigiRun0RedHammerDown,
                flags: ANIM_FRAME_HAMMER_DOWN,
            },
            AnimationFrame {
                sid: SpriteId::LuigiIdleRedHammerDown,
                flags: ANIM_FRAME_HAMMER_DOWN,
            },
            AnimationFrame {
                sid: SpriteId::LuigiRun1RedHammerDown,
                flags: ANIM_FRAME_HAMMER_DOWN,
            },
        ],
        frame_delta_s: JUMP_MAN_RUN_HAMMERING_FRAME_DELTA_S,
    };

    pub static IDLE_EXPIRING_HAMMERING: AnimationFrames = AnimationFrames {
        frames: &[
            AnimationFrame {
                sid: SpriteId::LuigiIdleRedHammerUp,
                flags: ANIM_FRAME_HAMMER_UP,
            },
            AnimationFrame {
                sid: SpriteId::LuigiIdleYellowHammerUp,
                flags: ANIM_FRAME_HAMMER_UP,
            },
            AnimationFrame {
                sid: SpriteId::LuigiIdleRedHammerDown,
                flags: ANIM_FRAME_HAMMER_DOWN,
            },
            AnimationFrame {
                sid: SpriteId::LuigiIdleYellowHammerDown,
                flags: ANIM_FRAME_HAMMER_DOWN,
            },
            AnimationFrame {
                sid: SpriteId::LuigiIdleRedHammerUp,
                flags: ANIM_FRAME_HAMMER_UP,
            },
            AnimationFrame {
                sid: SpriteId::LuigiIdleYellowHammerUp,
                flags: ANIM_FRAME_HAMMER_UP,
            },
            AnimationFrame {
                sid: SpriteId::LuigiIdleRedHammerDown,
                flags: ANIM_FRAME_HAMMER_DOWN,
            },
            AnimationFrame {
                sid: SpriteId::LuigiIdleYellowHammerDown,
                flags: ANIM_FRAME_HAMMER_DOWN,
            },
        ],
        frame_delta_s: JUMP_MAN_HAMMER_SWING_DELTA_S / 2.0,
    };

    pub static RUN_EXPIRING_HAMMERING: AnimationFrames = AnimationFrames {
        frames: &[
            AnimationFrame {
                sid: SpriteId::LuigiIdleRedHammerUp,
                flags: ANIM_FRAME_HAMMER_UP,
            },
            AnimationFrame {
                sid: SpriteId::LuigiRun0RedHammerUp,
                flags: ANIM_FRAME_HAMMER_UP,
            },
            AnimationFrame {
                sid: SpriteId::LuigiIdleYellowHammerUp,
                flags: ANIM_FRAME_HAMMER_UP,
            },
            AnimationFrame {
                sid: SpriteId::LuigiRun1YellowHammerUp,
                flags: ANIM_FRAME_HAMMER_UP,
            },
            AnimationFrame {
                sid: SpriteId::LuigiIdleRedHammerDown,
                flags: ANIM_FRAME_HAMMER_DOWN,
            },
            AnimationFrame {
                sid: SpriteId::LuigiRun0RedHammerDown,
                flags: ANIM_FRAME_HAMMER_DOWN,
            },
            AnimationFrame {
                sid: SpriteId::LuigiIdleYellowHammerDown,
                flags: ANIM_FRAME_HAMMER_DOWN,
            },
            AnimationFrame {
                sid: SpriteId::LuigiRun1YellowHammerDown,
                flags: ANIM_FRAME_HAMMER_DOWN,
            },
        ],
        frame_delta_s: JUMP_MAN_RUN_HAMMERING_FRAME_DELTA_S,
    };
}

pub static JM_IDLE_ANIMATIONS: [&AnimationFrames; Character::COUNT] = [&mario::IDLE, &luigi::IDLE];
pub static JM_RUN_ANIMATIONS: [&AnimationFrames; Character::COUNT] = [&mario::RUN, &luigi::RUN];
pub static JM_JUMP_ANIMATIONS: [&AnimationFrames; Character::COUNT] = [&mario::JUMP, &luigi::JUMP];
pub static JM_CLIMBING_ANIMATIONS: [&AnimationFrames; Character::COUNT] =
    [&mario::CLIMBING, &luigi::CLIMBING];
pub static JM_CLIMB_IDLE_ANIMATIONS: [&AnimationFrames; Character::COUNT] =
    [&mario::CLIMB_IDLE, &luigi::CLIMB_IDLE];
pub static JM_CLIMB_OFF_ANIMATIONS: [&AnimationFrames; Character::COUNT] =
    [&mario::CLIMB_OFF, &luigi::CLIMB_OFF];
pub static JM_HIT_ANIMATIONS: [&AnimationFrames; Character::COUNT] = [&mario::HIT, &luigi::HIT];
pub static JM_DYING_ANIMATIONS: [&AnimationFrames; Character::COUNT] =
    [&mario::DYING, &luigi::DYING];
pub static JM_IDLE_HAMMERING_ANIMATIONS: [&AnimationFrames; Character::COUNT] =
    [&mario::IDLE_HAMMERING, &luigi::IDLE_HAMMERING];
pub static JM_RUN_HAMMERING_ANIMATIONS: [&AnimationFrames; Character::COUNT] =
    [&mario::RUN_HAMMERING, &luigi::RUN_HAMMERING];
pub static JM_IDLE_EXPIRING_HAMMERING_ANIMATIONS: [&AnimationFrames; Character::COUNT] = [
    &mario::IDLE_EXPIRING_HAMMERING,
    &luigi::IDLE_EXPIRING_HAMMERING,
];
pub static JM_RUN_EXPIRING_HAMMERING_ANIMATIONS: [&AnimationFrames; Character::COUNT] = [
    &mario::RUN_EXPIRING_HAMMERING,
    &luigi::RUN_EXPIRING_HAMMERING,
];

pub static COMMON_BARREL_ROLLING: AnimationFrames = AnimationFrames {
    frames: &[
        AnimationFrame {
            sid: SpriteId::CommonBarrel0,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::CommonBarrel1,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::CommonBarrel2,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::CommonBarrel3,
            flags: 0,
        },
    ],
    frame_delta_s: 0.1,
};

pub static COMMON_WILD_ROLLING: AnimationFrames = AnimationFrames {
    frames: &[
        AnimationFrame {
            sid: SpriteId::CommonBarrelWild0,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::CommonBarrelWild1,
            flags: 0,
        },
    ],
    frame_delta_s: 0.1,
};

pub static BLUE_BARREL_ROLLING: AnimationFrames = AnimationFrames {
    frames: &[
        AnimationFrame {
            sid: SpriteId::BlueBarrel0,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::BlueBarrel1,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::BlueBarrel2,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::BlueBarrel3,
            flags: 0,
        },
    ],
    frame_delta_s: 0.1,
};

pub static BLUE_WILD_ROLLING: AnimationFrames = AnimationFrames {
    frames: &[
        AnimationFrame {
            sid: SpriteId::BlueBarrelWild0,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::BlueBarrelWild1,
            flags: 0,
        },
    ],
    frame_delta_s: 0.1,
};

pub static RED_FIREFOX: AnimationFrames = AnimationFrames {
    frames: &[
        AnimationFrame {
            sid: SpriteId::RedFirefox0,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::RedFirefox1,
            flags: 0,
        },
    ],
    frame_delta_s: 0.2,
};

pub static BLUE_FIREFOX: AnimationFrames = AnimationFrames {
    frames: &[
        AnimationFrame {
            sid: SpriteId::BlueFirefox0,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::BlueFirefox1,
            flags: 0,
        },
    ],
    frame_delta_s: 0.2,
};

pub static RED_FIREBALL: AnimationFrames = AnimationFrames {
    frames: &[
        AnimationFrame {
            sid: SpriteId::RedFireball0,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::RedFireball1,
            flags: 0,
        },
    ],
    frame_delta_s: 0.2,
};

pub static BLUE_FIREBALL: AnimationFrames = AnimationFrames {
    frames: &[
        AnimationFrame {
            sid: SpriteId::BlueFireball0,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::BlueFireball1,
            flags: 0,
        },
    ],
    frame_delta_s: 0.2,
};

pub static MOB_NORMAL_ANIMATIONS: [&AnimationFrames; MobType::COUNT] =
    [&RED_FIREBALL, &RED_FIREFOX];

pub static MOB_VULNERABLE_ANIMATIONS: [&AnimationFrames; MobType::COUNT] =
    [&BLUE_FIREBALL, &BLUE_FIREFOX];

pub static HIT_ANIMATION: AnimationFrames = AnimationFrames {
    frames: &[
        AnimationFrame {
            sid: SpriteId::HammerBlowBig,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::HammerBlowSmall,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::HammerBlowBig,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::HammerBlowSmall,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::HammerBlowBig,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::HammerBlowSmall,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::HammerBlowTiny,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::HammerBlowTiny,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::HammerBlowPop,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::HammerBlowPop,
            flags: 0,
        },
    ],
    frame_delta_s: 0.15,
};

pub static CONVEYOR_LEFT_CAP_ANIMATION: AnimationFrames = AnimationFrames {
    frames: &[
        AnimationFrame {
            sid: SpriteId::ConveyorOrangeCapFlat,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::ConveyorOrangeCapDiagLeft,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::ConveyorOrangeCapDiagRight,
            flags: 0,
        },
    ],
    frame_delta_s: 0.15,
};

pub static CONVEYOR_RIGHT_CAP_ANIMATION: AnimationFrames = AnimationFrames {
    frames: &[
        AnimationFrame {
            sid: SpriteId::ConveyorOrangeCapDiagLeft,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::ConveyorOrangeCapFlat,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::ConveyorOrangeCapDiagRight,
            flags: 0,
        },
    ],
    frame_delta_s: 0.15,
};

pub static HOT_FLAMES_ANIMATION: AnimationFrames = AnimationFrames {
    frames: &[
        AnimationFrame {
            sid: SpriteId::HotFlame0,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::HotFlame1,
            flags: 0,
        },
    ],
    frame_delta_s: 0.3,
};

pub static COLD_FLAMES_ANIMATION: AnimationFrames = AnimationFrames {
    frames: &[
        AnimationFrame {
            sid: SpriteId::ColdFlame0,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::ColdFlame1,
            flags: 0,
        },
    ],
    frame_delta_s: 0.3,
};

pub static KONG_FROWNY: AnimationFrames = AnimationFrames {
    frames: &[AnimationFrame {
        sid: SpriteId::KongFrowny,
        flags: 0,
    }],
    frame_delta_s: INFINITE_DELTA_S,
};

pub static KONG_BEAT_CHEST: AnimationFrames = AnimationFrames {
    frames: &[
        AnimationFrame {
            sid: SpriteId::KongBeatChest,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::KongBeatChest,
            flags: ANIM_FRAME_FLIP_X,
        },
        AnimationFrame {
            sid: SpriteId::KongBeatChest,
            flags: 0,
        },
    ],
    frame_delta_s: 0.5,
};

pub static PAULINE_WIGGLE_ANIMATION: AnimationFrames = AnimationFrames {
    frames: &[
        AnimationFrame {
            sid: SpriteId::PaulineWiggle,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::PaulineIdle,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::PaulineWiggle,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::PaulineIdle,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::PaulineWiggle,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::PaulineIdle,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::PaulineWiggle,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::PaulineIdle,
            flags: 0,
        },
        AnimationFrame {
            sid: SpriteId::PaulineWiggle,
            flags: 0,
        },
    ],
    frame_delta_s: 0.15,
};
