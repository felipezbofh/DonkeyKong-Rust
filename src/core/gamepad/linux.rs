use std::ffi::{c_char, CStr};
use std::fs;
use std::time::{Duration, Instant};

use crate::core::gamepad::{detect_profile, GamepadBackend, GamepadSnapshot, ResolvedProfile};

const MAX_JS_SLOTS: usize = 4;
const O_RDONLY: i32 = 0;
#[cfg(any(
    target_arch = "x86_64",
    target_arch = "x86",
    target_arch = "aarch64",
    target_arch = "arm",
    target_arch = "riscv64"
))]
const O_NONBLOCK: i32 = 0o4000;
#[cfg(target_arch = "mips")]
const O_NONBLOCK: i32 = 0o200;
#[cfg(not(any(
    target_arch = "x86_64",
    target_arch = "x86",
    target_arch = "aarch64",
    target_arch = "arm",
    target_arch = "riscv64",
    target_arch = "mips"
)))]
const O_NONBLOCK: i32 = 0o4000;

const JS_EVENT_BUTTON: u8 = 0x01;
const JS_EVENT_AXIS: u8 = 0x02;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct JsEvent {
    time: u32,
    value: i16,
    event_type: u8,
    number: u8,
}

extern "C" {
    fn open(path: *const c_char, oflag: i32, ...) -> i32;
    fn read(fd: i32, buf: *mut core::ffi::c_void, count: usize) -> isize;
    fn close(fd: i32) -> i32;
}

struct JsSlot {
    slot_idx: usize,
    fd: i32,
    vendor_id: u16,
    snapshot: GamepadSnapshot,
}

impl JsSlot {
    fn close_fd(&mut self) {
        if self.fd >= 0 {
            unsafe {
                close(self.fd);
            }
            self.fd = -1;
        }
    }
}

impl Drop for JsSlot {
    fn drop(&mut self) {
        self.close_fd();
    }
}

fn read_sysfs_hex(path: &str) -> u16 {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| u16::from_str_radix(s.trim().trim_start_matches("0x"), 16).ok())
        .unwrap_or(0)
}

fn open_slot(slot_idx: usize) -> Option<JsSlot> {
    let dev_path = format!("/dev/input/js{slot_idx}\0");
    let fd = unsafe { open(dev_path.as_ptr().cast(), O_RDONLY | O_NONBLOCK) };
    if fd < 0 {
        return None;
    }
    let sys_base = format!("/sys/class/input/js{slot_idx}/device");
    let name = fs::read_to_string(format!("{sys_base}/name"))
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| format!("Joystick {slot_idx}"));
    let vendor_id = read_sysfs_hex(&format!("{sys_base}/id/vendor"));
    let product_id = read_sysfs_hex(&format!("{sys_base}/id/product"));
    let detected_profile = detect_profile(vendor_id, product_id, "", &name);

    Some(JsSlot {
        slot_idx,
        fd,
        vendor_id,
        snapshot: GamepadSnapshot {
            name,
            detected_profile,
            ..Default::default()
        },
    })
}

fn apply_button(slot: &mut JsSlot, number: u8, down: bool) {
    let profile = slot.snapshot.detected_profile;
    let s = &mut slot.snapshot;
    match profile {
        ResolvedProfile::Ps5 => match number {
            0 => s.south = down,  // Cross
            1 => s.east = down,   // Circle
            2 => s.north = down,  // Triangle
            3 => s.west = down,   // Square
            4 => s.l1 = down,
            5 => s.r1 = down,
            6 => s.l2 = down,
            7 => s.r2 = down,
            8 => s.select = down, // Create
            9 => s.start = down,  // Options
            10 => s.home = down,  // PS
            11 => s.l3 = down,
            12 => s.r3 = down,
            _ => {}
        },
        ResolvedProfile::Xbox => match number {
            0 => s.south = down,  // A
            1 => s.east = down,   // B
            2 => s.west = down,   // X
            3 => s.north = down,  // Y
            4 => s.l1 = down,     // LB
            5 => s.r1 = down,     // RB
            6 => s.select = down, // View
            7 => s.start = down,  // Menu
            8 => s.home = down,   // Xbox
            9 => s.l3 = down,
            10 => s.r3 = down,
            _ => {}
        },
        ResolvedProfile::Generic => match number {
            0 => s.south = down,
            1 => s.east = down,
            2 => s.west = down,
            3 => s.north = down,
            4 => s.l1 = down,
            5 => s.r1 = down,
            6 => s.l2 = down,
            7 => s.r2 = down,
            8 => s.select = down,
            9 => s.start = down,
            10 => s.l3 = down,
            11 => s.r3 = down,
            _ => {}
        },
    }
    let _ = slot.vendor_id;
}

fn apply_axis(slot: &mut JsSlot, number: u8, value: i16) {
    let norm = (value as f32 / 32767.0).clamp(-1.0, 1.0);
    let s = &mut slot.snapshot;
    match number {
        0 => s.left_stick_x = norm,
        1 => s.left_stick_y = -norm, // Linux ABS_Y is -down/+down inverted relative to +Y = Up
        6 => {
            s.dpad_left = value < -16000;
            s.dpad_right = value > 16000;
        }
        7 => {
            s.dpad_up = value < -16000;
            s.dpad_down = value > 16000;
        }
        _ => {}
    }
}

pub struct LinuxGamepadBackend {
    slots: [Option<JsSlot>; MAX_JS_SLOTS],
    last_scan: Instant,
}

impl LinuxGamepadBackend {
    pub fn new() -> Self {
        let _ = CStr::from_bytes_with_nul(b"\0");
        Self {
            slots: [None, None, None, None],
            last_scan: Instant::now() - Duration::from_secs(5),
        }
    }
}

impl GamepadBackend for LinuxGamepadBackend {
    fn poll(&mut self) -> Vec<GamepadSnapshot> {
        if self.last_scan.elapsed() >= Duration::from_millis(500) {
            self.last_scan = Instant::now();
            for i in 0..MAX_JS_SLOTS {
                if self.slots[i].is_none() {
                    self.slots[i] = open_slot(i);
                }
            }
        }

        let mut out = Vec::new();
        for i in 0..MAX_JS_SLOTS {
            let mut disconnected = false;
            if let Some(slot) = self.slots[i].as_mut() {
                let mut ev = JsEvent::default();
                loop {
                    let n = unsafe {
                        read(
                            slot.fd,
                            (&mut ev as *mut JsEvent).cast(),
                            std::mem::size_of::<JsEvent>(),
                        )
                    };
                    if n == std::mem::size_of::<JsEvent>() as isize {
                        let kind = ev.event_type & !0x80;
                        match kind {
                            JS_EVENT_BUTTON => apply_button(slot, ev.number, ev.value != 0),
                            JS_EVENT_AXIS => apply_axis(slot, ev.number, ev.value),
                            _ => {}
                        }
                    } else if n == 0 {
                        disconnected = true;
                        break;
                    } else {
                        let errno = std::io::Error::last_os_error().raw_os_error().unwrap_or(0);
                        // EAGAIN / EWOULDBLOCK == 11 on Linux
                        if errno != 11 {
                            disconnected = true;
                        }
                        break;
                    }
                }
                if !disconnected {
                    let _ = slot.slot_idx;
                    out.push(slot.snapshot.clone());
                }
            }
            if disconnected {
                self.slots[i] = None;
            }
        }
        out
    }
}
