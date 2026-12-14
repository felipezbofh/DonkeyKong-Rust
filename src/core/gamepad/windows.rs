use std::ffi::{c_char, c_void, CStr};

use crate::core::gamepad::{
    detect_profile, hat_to_dpad, map_raw_hid_buttons, normalize_axis, GamepadBackend,
    GamepadSnapshot, ResolvedProfile, VENDOR_MICROSOFT,
};

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct XInputGamepad {
    buttons: u16,
    left_trigger: u8,
    right_trigger: u8,
    thumb_lx: i16,
    thumb_ly: i16,
    thumb_rx: i16,
    thumb_ry: i16,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct XInputState {
    packet_number: u32,
    gamepad: XInputGamepad,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct JoyInfoEx {
    size: u32,
    flags: u32,
    xpos: u32,
    ypos: u32,
    zpos: u32,
    rpos: u32,
    upos: u32,
    vpos: u32,
    buttons: u32,
    button_number: u32,
    pov: u32,
    reserved1: u32,
    reserved2: u32,
}

impl Default for JoyInfoEx {
    fn default() -> Self {
        Self {
            size: std::mem::size_of::<Self>() as u32,
            flags: 0x0000_00FF, // JOY_RETURNALL
            xpos: 0,
            ypos: 0,
            zpos: 0,
            rpos: 0,
            upos: 0,
            vpos: 0,
            buttons: 0,
            button_number: 0,
            pov: 0xFFFF,
            reserved1: 0,
            reserved2: 0,
        }
    }
}

#[repr(C)]
struct JoyCapsA {
    mid: u16,
    pid: u16,
    pname: [u8; 32],
    xmin: u32,
    xmax: u32,
    ymin: u32,
    ymax: u32,
    _rest: [u8; 352],
}

impl Default for JoyCapsA {
    fn default() -> Self {
        Self {
            mid: 0,
            pid: 0,
            pname: [0; 32],
            xmin: 0,
            xmax: 65535,
            ymin: 0,
            ymax: 65535,
            _rest: [0; 352],
        }
    }
}

type XInputGetStateFn = unsafe extern "system" fn(u32, *mut XInputState) -> u32;
type JoyGetPosExFn = unsafe extern "system" fn(u32, *mut JoyInfoEx) -> u32;
type JoyGetDevCapsAFn = unsafe extern "system" fn(usize, *mut JoyCapsA, u32) -> u32;

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryA(lp_lib_file_name: *const c_char) -> *mut c_void;
    fn GetProcAddress(h_module: *mut c_void, lp_proc_name: *const c_char) -> *mut c_void;
    fn FreeLibrary(h_lib_module: *mut c_void) -> i32;
}

pub struct WindowsGamepadBackend {
    xinput_mod: *mut c_void,
    xinput_get_state: Option<XInputGetStateFn>,
    winmm_mod: *mut c_void,
    joy_get_pos_ex: Option<JoyGetPosExFn>,
    joy_get_dev_caps_a: Option<JoyGetDevCapsAFn>,
}

impl WindowsGamepadBackend {
    pub fn new() -> Self {
        let mut xinput_mod = std::ptr::null_mut();
        for dll in [b"xinput1_4.dll\0".as_slice(), b"xinput1_3.dll\0", b"xinput9_1_0.dll\0"] {
            let h = unsafe { LoadLibraryA(dll.as_ptr().cast()) };
            if !h.is_null() {
                xinput_mod = h;
                break;
            }
        }
        let xinput_get_state = if !xinput_mod.is_null() {
            let p = unsafe { GetProcAddress(xinput_mod, b"XInputGetState\0".as_ptr().cast()) };
            if p.is_null() {
                None
            } else {
                Some(unsafe { std::mem::transmute(p) })
            }
        } else {
            None
        };

        let winmm_mod = unsafe { LoadLibraryA(b"winmm.dll\0".as_ptr().cast()) };
        let (joy_get_pos_ex, joy_get_dev_caps_a) = if !winmm_mod.is_null() {
            let p_pos = unsafe { GetProcAddress(winmm_mod, b"joyGetPosEx\0".as_ptr().cast()) };
            let p_caps = unsafe { GetProcAddress(winmm_mod, b"joyGetDevCapsA\0".as_ptr().cast()) };
            (
                if p_pos.is_null() {
                    None
                } else {
                    Some(unsafe { std::mem::transmute(p_pos) })
                },
                if p_caps.is_null() {
                    None
                } else {
                    Some(unsafe { std::mem::transmute(p_caps) })
                },
            )
        } else {
            (None, None)
        };

        Self {
            xinput_mod,
            xinput_get_state,
            winmm_mod,
            joy_get_pos_ex,
            joy_get_dev_caps_a,
        }
    }
}

impl Drop for WindowsGamepadBackend {
    fn drop(&mut self) {
        unsafe {
            if !self.xinput_mod.is_null() {
                FreeLibrary(self.xinput_mod);
            }
            if !self.winmm_mod.is_null() {
                FreeLibrary(self.winmm_mod);
            }
        }
    }
}

impl GamepadBackend for WindowsGamepadBackend {
    fn poll(&mut self) -> Vec<GamepadSnapshot> {
        let mut out = Vec::new();
        let mut have_xinput = false;

        if let Some(get_state) = self.xinput_get_state {
            for user in 0..4u32 {
                let mut state = XInputState::default();
                if unsafe { get_state(user, &mut state) } == 0 {
                    have_xinput = true;
                    let b = state.gamepad.buttons;
                    out.push(GamepadSnapshot {
                        name: format!("Xbox Controller {}", user + 1),
                        detected_profile: ResolvedProfile::Xbox,
                        left_stick_x: (state.gamepad.thumb_lx as f32 / 32767.0).clamp(-1.0, 1.0),
                        left_stick_y: (state.gamepad.thumb_ly as f32 / 32767.0).clamp(-1.0, 1.0),
                        dpad_up: (b & 0x0001) != 0,
                        dpad_down: (b & 0x0002) != 0,
                        dpad_left: (b & 0x0004) != 0,
                        dpad_right: (b & 0x0008) != 0,
                        start: (b & 0x0010) != 0,
                        select: (b & 0x0020) != 0,
                        l3: (b & 0x0040) != 0,
                        r3: (b & 0x0080) != 0,
                        l1: (b & 0x0100) != 0,
                        r1: (b & 0x0200) != 0,
                        l2: state.gamepad.left_trigger > 30,
                        r2: state.gamepad.right_trigger > 30,
                        south: (b & 0x1000) != 0,
                        east: (b & 0x2000) != 0,
                        west: (b & 0x4000) != 0,
                        north: (b & 0x8000) != 0,
                        home: false,
                    });
                }
            }
        }

        if let Some(joy_pos) = self.joy_get_pos_ex {
            for joy_id in 0..4u32 {
                let mut info = JoyInfoEx::default();
                if unsafe { joy_pos(joy_id, &mut info) } != 0 {
                    continue;
                }
                let mut caps = JoyCapsA::default();
                let (vid, pid, name) = if let Some(joy_caps) = self.joy_get_dev_caps_a {
                    if unsafe {
                        joy_caps(
                            joy_id as usize,
                            &mut caps,
                            std::mem::size_of::<JoyCapsA>() as u32,
                        )
                    } == 0
                    {
                        let end = caps
                            .pname
                            .iter()
                            .position(|&c| c == 0)
                            .unwrap_or(caps.pname.len());
                        let pname = CStr::from_bytes_with_nul(&[&caps.pname[..end], &[0]].concat())
                            .map(|s| s.to_string_lossy().into_owned())
                            .unwrap_or_else(|_| format!("Gamepad {}", joy_id + 1));
                        (caps.mid, caps.pid, pname)
                    } else {
                        (0, 0, format!("Gamepad {}", joy_id + 1))
                    }
                } else {
                    (0, 0, format!("Gamepad {}", joy_id + 1))
                };

                if have_xinput && vid == VENDOR_MICROSOFT {
                    continue;
                }

                let detected_profile = detect_profile(vid, pid, "HID", &name);
                let mut raw_btns = [false; 16];
                for (i, slot) in raw_btns.iter_mut().enumerate() {
                    *slot = (info.buttons & (1 << i)) != 0;
                }
                let mapped = map_raw_hid_buttons(detected_profile, vid, &raw_btns);
                let (u, d, l, r) = if info.pov >= 36000 {
                    (false, false, false, false)
                } else {
                    hat_to_dpad((info.pov / 4500) as i32, 0, 7)
                };

                out.push(GamepadSnapshot {
                    name,
                    detected_profile,
                    left_stick_x: normalize_axis(info.xpos as i32, caps.xmin as i32, caps.xmax as i32),
                    left_stick_y: -normalize_axis(
                        info.ypos as i32,
                        caps.ymin as i32,
                        caps.ymax as i32,
                    ),
                    dpad_up: u,
                    dpad_down: d,
                    dpad_left: l,
                    dpad_right: r,
                    south: mapped.south,
                    east: mapped.east,
                    west: mapped.west,
                    north: mapped.north,
                    l1: mapped.l1,
                    r1: mapped.r1,
                    l2: mapped.l2,
                    r2: mapped.r2,
                    start: mapped.start,
                    select: mapped.select,
                    home: mapped.home,
                    l3: mapped.l3,
                    r3: mapped.r3,
                });
            }
        }

        out
    }
}
