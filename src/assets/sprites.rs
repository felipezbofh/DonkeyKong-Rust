use crate::assets::fallback::build_fallback_sheet;
use crate::backend::Renderer;
use crate::core::log::{log, LogLevel, FMT_BOLD, FMT_CLEAR};
use crate::core::math::{Rect, Vec2f, Vec2i};
use crate::core::paths::resolve_asset_path;
use std::fs;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum SpriteSheetId {
    JumpMan = 0,
    World,
    Kong,
    Title,
    Count,
}

impl SpriteSheetId {
    pub const COUNT: usize = Self::Count as usize;
    pub const ALL: [Self; Self::COUNT] =
        [Self::JumpMan, Self::World, Self::Kong, Self::Title];
}

pub enum LoadedSpriteSheet {
    Png(Vec<u8>),
    Rgba {
        width: u16,
        height: u16,
        bytes: Vec<u8>,
    },
}

pub const SS_NAMES: [&str; SpriteSheetId::COUNT] =
    ["jump_man.png", "world.png", "kong.png", "title.png"];

pub const SS_PATH: &str = "assets/sprites/";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum SpriteId {
    MarioIdle = 0,
    MarioRun0,
    MarioRun1,
    MarioClimbOff0,
    MarioClimbOff1,
    MarioClimbOff2,
    MarioClimbIdle,
    MarioClimbing,
    MarioJumping,
    MarioHit,
    MarioDying0,
    MarioDying1,
    MarioDying2,
    MarioIdleRedHammerUp,
    MarioIdleRedHammerDown,
    MarioRun0RedHammerUp,
    MarioRun0RedHammerDown,
    MarioRun1RedHammerUp,
    MarioRun1RedHammerDown,
    MarioIdleYellowHammerUp,
    MarioIdleYellowHammerDown,
    MarioRun0YellowHammerUp,
    MarioRun0YellowHammerDown,
    MarioRun1YellowHammerUp,
    MarioRun1YellowHammerDown,
    LuigiIdle,
    LuigiRun0,
    LuigiRun1,
    LuigiClimbOff0,
    LuigiClimbOff1,
    LuigiClimbOff2,
    LuigiClimbIdle,
    LuigiClimbing,
    LuigiJumping,
    LuigiHit,
    LuigiDying0,
    LuigiDying1,
    LuigiDying2,
    LuigiIdleRedHammerUp,
    LuigiIdleRedHammerDown,
    LuigiRun0RedHammerUp,
    LuigiRun0RedHammerDown,
    LuigiRun1RedHammerUp,
    LuigiRun1RedHammerDown,
    LuigiIdleYellowHammerUp,
    LuigiIdleYellowHammerDown,
    LuigiRun0YellowHammerUp,
    LuigiRun0YellowHammerDown,
    LuigiRun1YellowHammerUp,
    LuigiRun1YellowHammerDown,
    GirderRed,
    GirderOrange,
    GirderBlue,
    LadderCyan,
    LadderYellow,
    LadderWhite,
    CommonBarrel0,
    CommonBarrel1,
    CommonBarrel2,
    CommonBarrel3,
    CommonBarrelWild0,
    CommonBarrelWild1,
    BlueBarrel0,
    BlueBarrel1,
    BlueBarrel2,
    BlueBarrel3,
    BlueBarrelWild0,
    BlueBarrelWild1,
    HotFlame0,
    HotFlame1,
    ColdFlame0,
    ColdFlame1,
    OilCan,
    Rivet,
    BarrelStack,
    RedFireball0,
    RedFireball1,
    BlueFireball0,
    BlueFireball1,
    RedFirefox0,
    RedFirefox1,
    BlueFirefox0,
    BlueFirefox1,
    SpringClosed,
    SpringOpen,
    HammerPickup,
    ParasolPickup,
    HatPickup,
    BagPickup,
    ConveyorOrange,
    ConveyorOrangeCapFlat,
    ConveyorOrangeCapDiagLeft,
    ConveyorOrangeCapDiagRight,
    WireFence,
    HammerBlowTiny,
    HammerBlowSmall,
    HammerBlowBig,
    HammerBlowPop,
    HeartFull,
    HeartBroken,
    MarioLife,
    LuigiLife,
    WideLadderWhite,
    WideLadderYellow,
    WideLadderCyan,
    CementTub,
    PinkBonus,
    BlueBonus,
    OrangeBonus,
    RedPole,
    CyanPole,
    ElevatorBox,
    KongFrowny,
    KongBeatChest,
    KongSmiley,
    KongWithBarrel,
    KongRolling,
    KongClimb,
    KongClimbPauline0,
    KongClimbPauline1,
    KongStun0,
    KongStun1,
    KongStun2,
    Orangutan,
    PaulineIdle,
    PaulineWiggle,
    PaulineRescued,
    PaulineArse,
    HelpCyan,
    HelpBlue,
    HelpWhite,
    HelpFlippedCyan,
    HelpFlippedBlue,
    HelpFlippedWhite,
    Score100,
    Score200,
    Score300,
    Score500,
    Score800,
    BlueTitleDonkey,
    BlueTitleKong,
    RedTitleDonkey,
    RedTitleKong,
    CyanCopy,
    GoldCopy,
    BlackBox,
    Rub,
    End,
    Count,
}

impl SpriteId {
    pub const COUNT: usize = Self::Count as usize;
}

#[derive(Debug, Clone, Copy)]
pub struct SpriteMeta {
    pub ssid: SpriteSheetId,
    pub clip: Rect,
    pub offset: Vec2f,
}

const fn sp(ssid: SpriteSheetId, x: f32, y: f32, w: f32, h: f32) -> SpriteMeta {
    SpriteMeta {
        ssid,
        clip: Rect { x, y, w, h },
        offset: Vec2f { x: 0.0, y: 0.0 },
    }
}

const fn sp_off(
    ssid: SpriteSheetId,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    ox: f32,
    oy: f32,
) -> SpriteMeta {
    SpriteMeta {
        ssid,
        clip: Rect { x, y, w, h },
        offset: Vec2f { x: ox, y: oy },
    }
}

pub const SPRITES: [SpriteMeta; SpriteId::COUNT] = [
    // mario idle
    sp_off(SpriteSheetId::JumpMan, 2.0, 10.0, 14.0, 16.0, 0.0, 0.0),
    // mario run 0
    sp_off(SpriteSheetId::JumpMan, 16.0, 10.0, 17.0, 16.0, 0.0, 0.0),
    // mario run 1
    sp_off(SpriteSheetId::JumpMan, 34.0, 11.0, 17.0, 16.0, 0.0, 0.0),
    // mario climb off 0
    sp_off(SpriteSheetId::JumpMan, 52.0, 11.0, 17.0, 15.0, 0.0, 0.0),
    // mario climb off 1
    sp_off(SpriteSheetId::JumpMan, 70.0, 13.0, 17.0, 12.0, 0.0, -1.0),
    // mario climb off 2
    sp_off(SpriteSheetId::JumpMan, 88.0, 11.0, 18.0, 15.0, 0.0, -7.0),
    // mario climb idle
    sp_off(SpriteSheetId::JumpMan, 106.0, 11.0, 16.0, 15.0, 0.0, 0.0),
    // mario climbing 0
    sp_off(SpriteSheetId::JumpMan, 122.0, 10.0, 15.0, 16.0, 0.0, 0.0),
    // mario jumping
    sp_off(SpriteSheetId::JumpMan, 138.0, 11.0, 18.0, 15.0, 0.0, 0.0),
    // mario stopping
    sp_off(SpriteSheetId::JumpMan, 156.0, 10.0, 18.0, 16.0, 0.0, 0.0),
    // mario dying 0
    sp_off(SpriteSheetId::JumpMan, 175.0, 11.0, 18.0, 15.0, 0.0, 0.0),
    // mario dying 1
    sp_off(SpriteSheetId::JumpMan, 193.0, 10.0, 18.0, 16.0, 0.0, 0.0),
    // mario dying 2
    sp_off(SpriteSheetId::JumpMan, 211.0, 10.0, 18.0, 16.0, 0.0, 0.0),
    // mario move idle - red hammer up
    sp_off(SpriteSheetId::JumpMan, 229.0, 0.0, 12.0, 26.0, 0.0, -5.0),
    // mario move idle - red hammer down
    sp_off(SpriteSheetId::JumpMan, 243.0, 10.0, 30.0, 16.0, -9.0, 0.0),
    // mario move run 0 - red hammer up
    sp_off(SpriteSheetId::JumpMan, 275.0, 0.0, 13.0, 26.0, 0.0, -5.0),
    // mario move run 0 - red hammer down
    sp_off(SpriteSheetId::JumpMan, 290.0, 10.0, 32.0, 16.0, -9.0, 0.0),
    // mario move run 1 - red hammer up
    sp_off(SpriteSheetId::JumpMan, 323.0, 0.0, 15.0, 26.0, 0.0, -5.0),
    // mario move run 1 - red hammer down
    sp_off(SpriteSheetId::JumpMan, 340.0, 11.0, 32.0, 15.0, -9.0, 0.0),
    // mario move idle - yellow hammer up
    sp_off(SpriteSheetId::JumpMan, 374.0, 0.0, 12.0, 26.0, 0.0, -5.0),
    // mario move idle - yellow hammer down
    sp_off(SpriteSheetId::JumpMan, 388.0, 10.0, 30.0, 16.0, -9.0, 0.0),
    // mario move run 0 - yellow hammer up
    sp_off(SpriteSheetId::JumpMan, 420.0, 0.0, 13.0, 26.0, 0.0, -5.0),
    // mario move run 0 - yellow hammer down
    sp_off(SpriteSheetId::JumpMan, 435.0, 10.0, 32.0, 16.0, -9.0, 0.0),
    // mario move run 1 - yellow hammer up
    sp_off(SpriteSheetId::JumpMan, 468.0, 0.0, 15.0, 26.0, 0.0, -5.0),
    // mario move run 1 - yellow hammer down
    sp_off(SpriteSheetId::JumpMan, 485.0, 11.0, 32.0, 15.0, -9.0, 0.0),
    // luigi idle
    sp_off(SpriteSheetId::JumpMan, 2.0, 36.0, 14.0, 16.0, 0.0, 0.0),
    // luigi run 0
    sp_off(SpriteSheetId::JumpMan, 16.0, 36.0, 17.0, 16.0, 0.0, 0.0),
    // luigi run 1
    sp_off(SpriteSheetId::JumpMan, 34.0, 37.0, 17.0, 15.0, 0.0, 0.0),
    // luigi climb off 0
    sp_off(SpriteSheetId::JumpMan, 52.0, 37.0, 17.0, 15.0, 0.0, 0.0),
    // luigi climb off 1
    sp_off(SpriteSheetId::JumpMan, 70.0, 39.0, 17.0, 12.0, 0.0, -1.0),
    // luigi climb off 2
    sp_off(SpriteSheetId::JumpMan, 88.0, 37.0, 18.0, 15.0, 0.0, -7.0),
    // luigi climb idle
    sp_off(SpriteSheetId::JumpMan, 106.0, 37.0, 16.0, 15.0, 0.0, 0.0),
    // luigi climbing 0
    sp_off(SpriteSheetId::JumpMan, 122.0, 36.0, 15.0, 16.0, 0.0, 0.0),
    // luigi jumping
    sp_off(SpriteSheetId::JumpMan, 138.0, 37.0, 18.0, 15.0, 0.0, 0.0),
    // luigi stopping
    sp_off(SpriteSheetId::JumpMan, 156.0, 36.0, 18.0, 16.0, 0.0, 0.0),
    // luigi dying 0
    sp_off(SpriteSheetId::JumpMan, 175.0, 37.0, 18.0, 15.0, 0.0, 0.0),
    // luigi dying 1
    sp_off(SpriteSheetId::JumpMan, 193.0, 36.0, 18.0, 16.0, 0.0, 0.0),
    // luigi dying 2
    sp_off(SpriteSheetId::JumpMan, 211.0, 36.0, 18.0, 16.0, 0.0, 0.0),
    // luigi move idle - red hammer up
    sp_off(SpriteSheetId::JumpMan, 229.0, 26.0, 12.0, 26.0, 0.0, -5.0),
    // luigi move idle - red hammer down
    sp_off(SpriteSheetId::JumpMan, 243.0, 36.0, 30.0, 16.0, -9.0, 0.0),
    // luigi move run 0 - red hammer up
    sp_off(SpriteSheetId::JumpMan, 275.0, 26.0, 13.0, 26.0, 0.0, -5.0),
    // luigi move run 0 - red hammer down
    sp_off(SpriteSheetId::JumpMan, 290.0, 36.0, 32.0, 16.0, -9.0, 0.0),
    // luigi move run 1 - red hammer up
    sp_off(SpriteSheetId::JumpMan, 323.0, 26.0, 15.0, 26.0, 0.0, -5.0),
    // luigi move run 1 - red hammer down
    sp_off(SpriteSheetId::JumpMan, 340.0, 37.0, 32.0, 15.0, -9.0, 0.0),
    // luigi move idle - yellow hammer up
    sp_off(SpriteSheetId::JumpMan, 374.0, 26.0, 12.0, 26.0, 0.0, -5.0),
    // luigi move idle - yellow hammer down
    sp_off(SpriteSheetId::JumpMan, 388.0, 36.0, 30.0, 16.0, -9.0, 0.0),
    // luigi move run 0 - yellow hammer up
    sp_off(SpriteSheetId::JumpMan, 420.0, 26.0, 13.0, 26.0, 0.0, -5.0),
    // luigi move run 0 - yellow hammer down
    sp_off(SpriteSheetId::JumpMan, 435.0, 36.0, 32.0, 16.0, -9.0, 0.0),
    // luigi move run 1 - yellow hammer up
    sp_off(SpriteSheetId::JumpMan, 468.0, 26.0, 15.0, 26.0, 0.0, -5.0),
    // luigi move run 1 - yellow hammer down
    sp_off(SpriteSheetId::JumpMan, 485.0, 37.0, 32.0, 15.0, -9.0, 0.0),
    // girder red
    sp(SpriteSheetId::World, 0.0, 8.0, 8.0, 8.0),
    // girder orange
    sp(SpriteSheetId::World, 0.0, 0.0, 8.0, 8.0),
    // girder blue
    sp(SpriteSheetId::World, 0.0, 16.0, 8.0, 8.0),
    // ladder cyan
    sp(SpriteSheetId::World, 16.0, 0.0, 8.0, 8.0),
    // ladder yellow
    sp(SpriteSheetId::World, 16.0, 8.0, 8.0, 8.0),
    // ladder white
    sp(SpriteSheetId::World, 16.0, 16.0, 8.0, 8.0),
    // common barrel 0
    sp(SpriteSheetId::World, 26.0, 1.0, 12.0, 10.0),
    // common barrel 1
    sp(SpriteSheetId::World, 40.0, 1.0, 12.0, 10.0),
    // common barrel 2
    sp(SpriteSheetId::World, 54.0, 1.0, 12.0, 10.0),
    // common barrel 3
    sp(SpriteSheetId::World, 68.0, 1.0, 12.0, 10.0),
    // common wild barrel 0
    sp(SpriteSheetId::World, 82.0, 1.0, 16.0, 10.0),
    // common wild barrel 1
    sp(SpriteSheetId::World, 100.0, 1.0, 16.0, 10.0),
    // oil barrel 0
    sp(SpriteSheetId::World, 26.0, 13.0, 12.0, 10.0),
    // oil barrel 1
    sp(SpriteSheetId::World, 40.0, 13.0, 12.0, 10.0),
    // oil barrel 2
    sp(SpriteSheetId::World, 54.0, 13.0, 12.0, 10.0),
    // oil barrel 3
    sp(SpriteSheetId::World, 68.0, 13.0, 12.0, 10.0),
    // oil wild barrel 0
    sp(SpriteSheetId::World, 82.0, 13.0, 16.0, 10.0),
    // oil wild barrel 1
    sp(SpriteSheetId::World, 100.0, 13.0, 16.0, 10.0),
    // hot flame 0
    sp(SpriteSheetId::World, 119.0, 3.0, 16.0, 16.0),
    // hot flame 1
    sp(SpriteSheetId::World, 138.0, 3.0, 16.0, 16.0),
    // cold flame 0
    sp_off(SpriteSheetId::World, 156.0, 3.0, 16.0, 16.0, 1.0, 0.0),
    // cold flame 1
    sp_off(SpriteSheetId::World, 174.0, 3.0, 16.0, 16.0, 1.0, 0.0),
    // oil can
    sp(SpriteSheetId::World, 191.0, 3.0, 16.0, 16.0),
    // rivet
    sp(SpriteSheetId::World, 209.0, 9.0, 8.0, 9.0),
    // barrel stack
    sp(SpriteSheetId::World, 0.0, 27.0, 20.0, 32.0),
    // red fireball 0
    sp_off(SpriteSheetId::World, 24.0, 27.0, 16.0, 16.0, 0.0, 0.0),
    // red fireball 1
    sp_off(SpriteSheetId::World, 42.0, 27.0, 16.0, 16.0, 0.0, 0.0),
    // blue fireball 0
    sp_off(SpriteSheetId::World, 24.0, 45.0, 16.0, 16.0, 0.0, 0.0),
    // blue fireball 1
    sp_off(SpriteSheetId::World, 42.0, 45.0, 16.0, 16.0, 0.0, 0.0),
    // red firefox 0
    sp_off(SpriteSheetId::World, 59.0, 30.0, 15.0, 12.0, 0.0, 2.0),
    // red firefox 1
    sp_off(SpriteSheetId::World, 58.0, 75.0, 16.0, 12.0, 0.0, 2.0),
    // blue firefox 0
    sp_off(SpriteSheetId::World, 59.0, 49.0, 15.0, 12.0, 0.0, 2.0),
    // blue firefox 1
    sp_off(SpriteSheetId::World, 76.0, 75.0, 16.0, 12.0, 0.0, 2.0),
    // spring 0 (closed)
    sp(SpriteSheetId::World, 77.0, 28.0, 16.0, 11.0),
    // spring 1 (open)
    sp(SpriteSheetId::World, 95.0, 27.0, 12.0, 15.0),
    // hammer pickup
    sp(SpriteSheetId::World, 79.0, 45.0, 9.0, 10.0),
    // parasol pickup
    sp(SpriteSheetId::World, 130.0, 40.0, 16.0, 15.0),
    // hat pickup
    sp(SpriteSheetId::World, 110.0, 47.0, 15.0, 8.0),
    // bag pickup
    sp(SpriteSheetId::World, 94.0, 46.0, 9.0, 9.0),
    // orange conveyor block
    sp(SpriteSheetId::World, 0.0, 64.0, 8.0, 8.0),
    // orange conveyor cap flat
    sp(SpriteSheetId::World, 76.0, 61.0, 11.0, 10.0),
    // orange conveyor cap diag left
    sp(SpriteSheetId::World, 89.0, 61.0, 11.0, 10.0),
    // orange conveyor cap diag right
    sp(SpriteSheetId::World, 102.0, 61.0, 11.0, 10.0),
    // wire fence
    sp(SpriteSheetId::World, 136.0, 59.0, 32.0, 24.0),
    // hammer blow tiny
    sp(SpriteSheetId::World, 111.0, 29.0, 6.0, 6.0),
    // hammer blow small
    sp(SpriteSheetId::World, 120.0, 27.0, 10.0, 8.0),
    // hammer blow big
    sp(SpriteSheetId::World, 132.0, 23.0, 14.0, 12.0),
    // hammer blow pop
    sp(SpriteSheetId::World, 151.0, 22.0, 16.0, 14.0),
    // heart full
    sp(SpriteSheetId::World, 172.0, 24.0, 15.0, 13.0),
    // heart broken
    sp(SpriteSheetId::World, 189.0, 24.0, 16.0, 13.0),
    // mario life
    sp(SpriteSheetId::World, 153.0, 42.0, 7.0, 8.0),
    // luigi life
    sp(SpriteSheetId::World, 163.0, 42.0, 7.0, 8.0),
    // wide white ladder
    sp(SpriteSheetId::World, 2.0, 74.0, 10.0, 8.0),
    // wide yellow ladder
    sp(SpriteSheetId::World, 13.0, 74.0, 10.0, 8.0),
    // wide cyan ladder
    sp(SpriteSheetId::World, 24.0, 74.0, 10.0, 8.0),
    // cement tub
    sp(SpriteSheetId::World, 38.0, 75.0, 16.0, 8.0),
    // pink bonus
    sp(SpriteSheetId::World, 174.0, 42.0, 43.0, 19.0),
    // blue bonus
    sp(SpriteSheetId::World, 173.0, 65.0, 43.0, 19.0),
    // orange bonus
    sp(SpriteSheetId::World, 208.0, 20.0, 43.0, 19.0),
    // red pole
    sp(SpriteSheetId::World, 124.0, 61.0, 2.0, 32.0),
    // cyan pole
    sp(SpriteSheetId::World, 130.0, 61.0, 2.0, 32.0),
    // elevator box
    sp(SpriteSheetId::World, 100.0, 75.0, 16.0, 16.0),
    // kong frowny
    sp(SpriteSheetId::Kong, 0.0, 2.0, 40.0, 32.0),
    // kong beat chest
    sp(SpriteSheetId::Kong, 42.0, 2.0, 46.0, 32.0),
    // kong smiley
    sp(SpriteSheetId::Kong, 295.0, 4.0, 40.0, 32.0),
    // kong with barrel
    sp(SpriteSheetId::Kong, 425.0, 4.0, 40.0, 32.0),
    // kong rolling
    sp(SpriteSheetId::Kong, 380.0, 4.0, 43.0, 32.0),
    // kong climb
    sp(SpriteSheetId::Kong, 90.0, 2.0, 33.0, 36.0),
    // kong climb pauline 0
    sp(SpriteSheetId::Kong, 125.0, 2.0, 38.0, 36.0),
    // kong climb pauline 1
    sp(SpriteSheetId::Kong, 165.0, 4.0, 43.0, 32.0),
    // kong stun 0
    sp(SpriteSheetId::Kong, 338.0, 1.0, 40.0, 38.0),
    // kong stun 1
    sp(SpriteSheetId::Kong, 209.0, 1.0, 40.0, 38.0),
    // kong stun 2
    sp(SpriteSheetId::Kong, 252.0, 1.0, 40.0, 38.0),
    // orangutan
    sp(SpriteSheetId::Kong, 466.0, 4.0, 46.0, 32.0),
    // pauline idle
    sp(SpriteSheetId::World, 221.0, 42.0, 15.0, 22.0),
    // pauline wiggle
    sp(SpriteSheetId::World, 239.0, 42.0, 15.0, 22.0),
    // pauline rescued
    sp(SpriteSheetId::World, 221.0, 69.0, 16.0, 22.0),
    // pauline arse
    sp(SpriteSheetId::World, 239.0, 71.0, 16.0, 13.0),
    // help cyan
    sp(SpriteSheetId::World, 137.0, 88.0, 24.0, 8.0),
    // help blue
    sp(SpriteSheetId::World, 164.0, 88.0, 24.0, 8.0),
    // help white
    sp(SpriteSheetId::World, 190.0, 88.0, 24.0, 8.0),
    // help flipped cyan
    sp(SpriteSheetId::World, 2.0, 90.0, 24.0, 8.0),
    // help flipped blue
    sp(SpriteSheetId::World, 28.0, 90.0, 24.0, 8.0),
    // help flipped white
    sp(SpriteSheetId::World, 54.0, 90.0, 24.0, 8.0),
    // score 100
    sp(SpriteSheetId::World, 20.0, 64.0, 15.0, 7.0),
    // score 200
    sp(SpriteSheetId::World, 39.0, 64.0, 15.0, 7.0),
    // score 300
    sp(SpriteSheetId::World, 82.0, 91.0, 15.0, 7.0),
    // score 500
    sp(SpriteSheetId::World, 220.0, 2.0, 15.0, 7.0),
    // score 800
    sp(SpriteSheetId::World, 239.0, 2.0, 15.0, 7.0),
    // blue title donkey
    sp(SpriteSheetId::Title, 0.0, 42.0, 200.0, 40.0),
    // blue title kong
    sp(SpriteSheetId::Title, 204.0, 42.0, 174.0, 40.0),
    // red title donkey
    sp(SpriteSheetId::Title, 0.0, 0.0, 200.0, 40.0),
    // red title kong
    sp(SpriteSheetId::Title, 204.0, 0.0, 174.0, 40.0),
    // cyan copy
    sp(SpriteSheetId::Title, 380.0, 62.0, 9.0, 8.0),
    // gold copy
    sp(SpriteSheetId::Title, 380.0, 72.0, 9.0, 8.0),
    // black box
    sp(SpriteSheetId::World, 0.0, 102.0, 50.0, 16.0),
    // rub
    sp(SpriteSheetId::World, 54.0, 102.0, 14.0, 5.0),
    // end
    sp(SpriteSheetId::World, 70.0, 102.0, 14.0, 5.0),
];

pub fn get_sprite_data(sid: SpriteId) -> &'static SpriteMeta {
    &SPRITES[sid as usize]
}

pub fn draw_sprite(
    renderer: &mut dyn Renderer,
    sid: SpriteId,
    position_px: Vec2f,
    flip_x: bool,
    flip_y: bool,
) {
    let meta = get_sprite_data(sid);
    let dest = Vec2f::new(position_px.x + meta.offset.x, position_px.y + meta.offset.y);
    renderer.draw_sprite_region(meta.ssid, meta.clip, dest, flip_x, flip_y);
}

pub fn draw_sprite_i(
    renderer: &mut dyn Renderer,
    sid: SpriteId,
    position_px: Vec2i,
    flip_x: bool,
    flip_y: bool,
) {
    draw_sprite(
        renderer,
        sid,
        Vec2f::new(position_px.x as f32, position_px.y as f32),
        flip_x,
        flip_y,
    );
}

pub fn draw_centered_sprite(
    renderer: &mut dyn Renderer,
    sid: SpriteId,
    center_position_px: Vec2f,
    flip_x: bool,
    flip_y: bool,
) {
    let meta = get_sprite_data(sid);
    let offset_x = if flip_x {
        -meta.offset.x
    } else {
        meta.offset.x
    };
    let offset_y = if flip_y {
        -meta.offset.y
    } else {
        meta.offset.y
    };
    let dest = Vec2f::new(
        ((center_position_px.x - meta.clip.w * 0.5) + offset_x).floor(),
        ((center_position_px.y - meta.clip.h * 0.5) + offset_y).floor(),
    );
    renderer.draw_sprite_region(meta.ssid, meta.clip, dest, flip_x, flip_y);
}

pub fn load_sprite_sheets() -> [LoadedSpriteSheet; SpriteSheetId::COUNT] {
    log(LogLevel::Info, "loading sprite sheets");
    let mut out: Vec<LoadedSpriteSheet> = Vec::with_capacity(SpriteSheetId::COUNT);
    for (ssid, name) in SpriteSheetId::ALL.into_iter().zip(SS_NAMES.into_iter()) {
        log(
            LogLevel::Info,
            &format!("loading sprite sheet '{FMT_BOLD}{name}{FMT_CLEAR}'."),
        );
        let full_path = resolve_asset_path(&format!("{SS_PATH}{name}"));
        match fs::read(&full_path) {
            Ok(bytes) => out.push(LoadedSpriteSheet::Png(bytes)),
            Err(_) => {
                log(
                    LogLevel::Warning,
                    &format!(
                        "failed to load sprite sheet '{FMT_BOLD}{name}{FMT_CLEAR}'; using procedural fallback sprites."
                    ),
                );
                let (width, height, bytes) = build_fallback_sheet(ssid);
                out.push(LoadedSpriteSheet::Rgba {
                    width,
                    height,
                    bytes,
                });
            }
        }
    }
    out.try_into()
        .unwrap_or_else(|_| unreachable!("sprite sheet count matches"))
}
