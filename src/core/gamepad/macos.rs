use std::ffi::{c_char, c_void, CStr};
use std::ptr::{null, null_mut};

use crate::core::gamepad::{
    detect_profile, hat_to_dpad, map_raw_hid_buttons, normalize_axis, GamepadBackend,
    GamepadSnapshot,
};

type ObjcId = *mut c_void;
type ObjcSel = *mut c_void;
type CFTypeRef = *const c_void;
type CFAllocatorRef = *const c_void;
type CFStringRef = *const c_void;
type CFArrayRef = *const c_void;
type CFDictionaryRef = *const c_void;
type CFSetRef = *const c_void;
type CFRunLoopRef = *mut c_void;
type CFRunLoopMode = *const c_void;
type CFIndex = isize;
type IOReturn = i32;
type IOHIDManagerRef = *mut c_void;
type IOHIDDeviceRef = *mut c_void;
type IOHIDElementRef = *mut c_void;
type IOHIDValueRef = *mut c_void;

const K_CF_NUMBER_SINT32_TYPE: CFIndex = 3;
const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;
const K_IOHID_REQUEST_TYPE_LISTEN_EVENT: i32 = 1;
const K_IOHID_ACCESS_TYPE_GRANTED: i32 = 0;
const K_IOHID_ELEMENT_TYPE_INPUT_MISC: u32 = 1;
const K_IOHID_ELEMENT_TYPE_INPUT_BUTTON: u32 = 2;
const K_IOHID_ELEMENT_TYPE_INPUT_AXIS: u32 = 3;

#[repr(C)]
struct OpaqueCallbacks {
    _opaque: [usize; 6],
}

#[link(name = "GameController", kind = "framework")]
#[link(name = "IOKit", kind = "framework")]
#[link(name = "CoreFoundation", kind = "framework")]
#[link(name = "objc")]
extern "C" {
    fn objc_autoreleasePoolPush() -> *mut c_void;
    fn objc_autoreleasePoolPop(pool: *mut c_void);
    fn objc_getClass(name: *const c_char) -> ObjcId;
    fn sel_registerName(name: *const c_char) -> ObjcSel;
    fn objc_msgSend();
    #[cfg(target_arch = "x86_64")]
    fn objc_msgSend_fpret();

    static kCFTypeDictionaryKeyCallBacks: OpaqueCallbacks;
    static kCFTypeDictionaryValueCallBacks: OpaqueCallbacks;
    static kCFTypeArrayCallBacks: OpaqueCallbacks;
    static kCFRunLoopDefaultMode: CFRunLoopMode;

    fn CFRelease(cf: CFTypeRef);
    fn CFGetTypeID(cf: CFTypeRef) -> usize;
    fn CFNumberGetTypeID() -> usize;
    fn CFStringGetTypeID() -> usize;
    fn CFNumberCreate(alloc: CFAllocatorRef, the_type: CFIndex, val: *const c_void) -> CFTypeRef;
    fn CFNumberGetValue(num: CFTypeRef, the_type: CFIndex, out: *mut c_void) -> u8;
    fn CFStringCreateWithCString(
        alloc: CFAllocatorRef,
        c_str: *const c_char,
        encoding: u32,
    ) -> CFStringRef;
    fn CFStringGetCString(
        the_string: CFStringRef,
        buf: *mut c_char,
        buf_size: CFIndex,
        encoding: u32,
    ) -> u8;
    fn CFDictionaryCreate(
        alloc: CFAllocatorRef,
        keys: *const *const c_void,
        values: *const *const c_void,
        num_values: CFIndex,
        key_callbacks: *const OpaqueCallbacks,
        value_callbacks: *const OpaqueCallbacks,
    ) -> CFDictionaryRef;
    fn CFArrayCreate(
        alloc: CFAllocatorRef,
        values: *const *const c_void,
        num_values: CFIndex,
        callbacks: *const OpaqueCallbacks,
    ) -> CFArrayRef;
    fn CFArrayGetCount(array: CFArrayRef) -> CFIndex;
    fn CFArrayGetValueAtIndex(array: CFArrayRef, idx: CFIndex) -> *const c_void;
    fn CFSetGetCount(set: CFSetRef) -> CFIndex;
    fn CFSetGetValues(set: CFSetRef, values: *mut *const c_void);
    fn CFRunLoopGetCurrent() -> CFRunLoopRef;
    fn CFRunLoopRunInMode(mode: CFRunLoopMode, seconds: f64, return_after_handled: u8) -> i32;

    fn IOHIDCheckAccess(request_type: i32) -> i32;
    fn IOHIDManagerCreate(allocator: CFAllocatorRef, options: u32) -> IOHIDManagerRef;
    fn IOHIDManagerSetDeviceMatchingMultiple(manager: IOHIDManagerRef, multiple: CFArrayRef);
    fn IOHIDManagerScheduleWithRunLoop(
        manager: IOHIDManagerRef,
        run_loop: CFRunLoopRef,
        run_loop_mode: CFRunLoopMode,
    );
    fn IOHIDManagerOpen(manager: IOHIDManagerRef, options: u32) -> IOReturn;
    fn IOHIDManagerClose(manager: IOHIDManagerRef, options: u32) -> IOReturn;
    fn IOHIDManagerCopyDevices(manager: IOHIDManagerRef) -> CFSetRef;
    fn IOHIDDeviceGetProperty(device: IOHIDDeviceRef, key: CFStringRef) -> CFTypeRef;
    fn IOHIDDeviceCopyMatchingElements(
        device: IOHIDDeviceRef,
        matching: CFDictionaryRef,
        options: u32,
    ) -> CFArrayRef;
    fn IOHIDDeviceGetValue(
        device: IOHIDDeviceRef,
        element: IOHIDElementRef,
        p_value: *mut IOHIDValueRef,
    ) -> IOReturn;
    fn IOHIDElementGetType(element: IOHIDElementRef) -> u32;
    fn IOHIDElementGetUsagePage(element: IOHIDElementRef) -> u32;
    fn IOHIDElementGetUsage(element: IOHIDElementRef) -> u32;
    fn IOHIDElementGetLogicalMin(element: IOHIDElementRef) -> CFIndex;
    fn IOHIDElementGetLogicalMax(element: IOHIDElementRef) -> CFIndex;
    fn IOHIDValueGetIntegerValue(value: IOHIDValueRef) -> CFIndex;
}

unsafe fn sel(name: &[u8]) -> ObjcSel {
    debug_assert!(name.ends_with(&[0]));
    sel_registerName(name.as_ptr().cast())
}

unsafe fn cls(name: &[u8]) -> ObjcId {
    debug_assert!(name.ends_with(&[0]));
    objc_getClass(name.as_ptr().cast())
}

unsafe fn msg_id(obj: ObjcId, s: ObjcSel) -> ObjcId {
    if obj.is_null() {
        return null_mut();
    }
    let f: extern "C" fn(ObjcId, ObjcSel) -> ObjcId = std::mem::transmute(objc_msgSend as *const ());
    f(obj, s)
}

unsafe fn msg_usize(obj: ObjcId, s: ObjcSel) -> usize {
    if obj.is_null() {
        return 0;
    }
    let f: extern "C" fn(ObjcId, ObjcSel) -> usize = std::mem::transmute(objc_msgSend as *const ());
    f(obj, s)
}

unsafe fn msg_id_usize(obj: ObjcId, s: ObjcSel, arg: usize) -> ObjcId {
    if obj.is_null() {
        return null_mut();
    }
    let f: extern "C" fn(ObjcId, ObjcSel, usize) -> ObjcId =
        std::mem::transmute(objc_msgSend as *const ());
    f(obj, s, arg)
}

unsafe fn msg_bool(obj: ObjcId, s: ObjcSel) -> bool {
    if obj.is_null() {
        return false;
    }
    let f: extern "C" fn(ObjcId, ObjcSel) -> u8 = std::mem::transmute(objc_msgSend as *const ());
    f(obj, s) != 0
}

unsafe fn msg_bool_ptr(obj: ObjcId, s: ObjcSel, arg: *const c_void) -> bool {
    if obj.is_null() {
        return false;
    }
    let f: extern "C" fn(ObjcId, ObjcSel, *const c_void) -> u8 =
        std::mem::transmute(objc_msgSend as *const ());
    f(obj, s, arg) != 0
}

unsafe fn msg_cstr(obj: ObjcId, s: ObjcSel) -> *const c_char {
    if obj.is_null() {
        return null();
    }
    let f: extern "C" fn(ObjcId, ObjcSel) -> *const c_char =
        std::mem::transmute(objc_msgSend as *const ());
    f(obj, s)
}

unsafe fn msg_f32(obj: ObjcId, s: ObjcSel) -> f32 {
    if obj.is_null() {
        return 0.0;
    }
    #[cfg(target_arch = "x86_64")]
    let f: extern "C" fn(ObjcId, ObjcSel) -> f32 =
        std::mem::transmute(objc_msgSend_fpret as *const ());
    #[cfg(not(target_arch = "x86_64"))]
    let f: extern "C" fn(ObjcId, ObjcSel) -> f32 = std::mem::transmute(objc_msgSend as *const ());
    f(obj, s)
}

unsafe fn nsstring_to_string(ns: ObjcId) -> String {
    if ns.is_null() {
        return String::new();
    }
    let ptr = msg_cstr(ns, sel(b"UTF8String\0"));
    if ptr.is_null() {
        return String::new();
    }
    CStr::from_ptr(ptr).to_string_lossy().into_owned()
}

unsafe fn btn_pressed(obj: ObjcId, btn_sel: ObjcSel) -> bool {
    let btn = msg_id(obj, btn_sel);
    if btn.is_null() {
        return false;
    }
    msg_bool(btn, sel(b"isPressed\0"))
}

unsafe fn optional_btn_pressed(obj: ObjcId, btn_sel: ObjcSel) -> bool {
    if !msg_bool_ptr(obj, sel(b"respondsToSelector:\0"), btn_sel.cast()) {
        return false;
    }
    btn_pressed(obj, btn_sel)
}

unsafe fn read_gc_controller(ctrl: ObjcId) -> Option<GamepadSnapshot> {
    if ctrl.is_null() {
        return None;
    }
    let ext = msg_id(ctrl, sel(b"extendedGamepad\0"));
    let basic = if ext.is_null() {
        msg_id(ctrl, sel(b"gamepad\0"))
    } else {
        null_mut()
    };
    let micro = if ext.is_null() && basic.is_null() {
        msg_id(ctrl, sel(b"microGamepad\0"))
    } else {
        null_mut()
    };

    if ext.is_null() && basic.is_null() && micro.is_null() {
        return None;
    }

    let name = nsstring_to_string(msg_id(ctrl, sel(b"vendorName\0")));
    let cat_sel = sel(b"productCategory\0");
    let category = if msg_bool_ptr(ctrl, sel(b"respondsToSelector:\0"), cat_sel.cast()) {
        nsstring_to_string(msg_id(ctrl, cat_sel))
    } else {
        String::new()
    };
    let detected_profile = detect_profile(0, 0, &category, &name);

    let mut snap = GamepadSnapshot {
        name: if name.is_empty() {
            if category.is_empty() {
                "Controller".to_string()
            } else {
                category
            }
        } else {
            name
        },
        detected_profile,
        ..Default::default()
    };

    let s_dpad = sel(b"dpad\0");
    let s_up = sel(b"up\0");
    let s_down = sel(b"down\0");
    let s_left = sel(b"left\0");
    let s_right = sel(b"right\0");
    let s_a = sel(b"buttonA\0");
    let s_b = sel(b"buttonB\0");
    let s_x = sel(b"buttonX\0");
    let s_y = sel(b"buttonY\0");

    if !ext.is_null() {
        let dpad = msg_id(ext, s_dpad);
        snap.dpad_up = btn_pressed(dpad, s_up);
        snap.dpad_down = btn_pressed(dpad, s_down);
        snap.dpad_left = btn_pressed(dpad, s_left);
        snap.dpad_right = btn_pressed(dpad, s_right);

        let lstick = msg_id(ext, sel(b"leftThumbstick\0"));
        if !lstick.is_null() {
            let x_ax = msg_id(lstick, sel(b"xAxis\0"));
            let y_ax = msg_id(lstick, sel(b"yAxis\0"));
            let s_val = sel(b"value\0");
            snap.left_stick_x = msg_f32(x_ax, s_val);
            snap.left_stick_y = msg_f32(y_ax, s_val);
        }

        snap.south = btn_pressed(ext, s_a);
        snap.east = btn_pressed(ext, s_b);
        snap.west = btn_pressed(ext, s_x);
        snap.north = btn_pressed(ext, s_y);
        snap.l1 = btn_pressed(ext, sel(b"leftShoulder\0"));
        snap.r1 = btn_pressed(ext, sel(b"rightShoulder\0"));
        snap.l2 = btn_pressed(ext, sel(b"leftTrigger\0"));
        snap.r2 = btn_pressed(ext, sel(b"rightTrigger\0"));
        snap.start = optional_btn_pressed(ext, sel(b"buttonMenu\0"));
        snap.select = optional_btn_pressed(ext, sel(b"buttonOptions\0"));
        snap.home = optional_btn_pressed(ext, sel(b"buttonHome\0"));
        snap.l3 = optional_btn_pressed(ext, sel(b"leftThumbstickButton\0"));
        snap.r3 = optional_btn_pressed(ext, sel(b"rightThumbstickButton\0"));
    } else if !basic.is_null() {
        let dpad = msg_id(basic, s_dpad);
        snap.dpad_up = btn_pressed(dpad, s_up);
        snap.dpad_down = btn_pressed(dpad, s_down);
        snap.dpad_left = btn_pressed(dpad, s_left);
        snap.dpad_right = btn_pressed(dpad, s_right);
        snap.south = btn_pressed(basic, s_a);
        snap.east = btn_pressed(basic, s_b);
        snap.west = btn_pressed(basic, s_x);
        snap.north = btn_pressed(basic, s_y);
        snap.l1 = btn_pressed(basic, sel(b"leftShoulder\0"));
        snap.r1 = btn_pressed(basic, sel(b"rightShoulder\0"));
        snap.start = optional_btn_pressed(basic, sel(b"buttonMenu\0"));
    } else if !micro.is_null() {
        let dpad = msg_id(micro, s_dpad);
        snap.dpad_up = btn_pressed(dpad, s_up);
        snap.dpad_down = btn_pressed(dpad, s_down);
        snap.dpad_left = btn_pressed(dpad, s_left);
        snap.dpad_right = btn_pressed(dpad, s_right);
        snap.south = btn_pressed(micro, s_a);
        snap.west = btn_pressed(micro, s_x);
        snap.start = optional_btn_pressed(micro, sel(b"buttonMenu\0"));
    }

    Some(snap)
}

unsafe fn cf_matching_dict(usage_page: i32, usage: i32) -> CFDictionaryRef {
    let k_page = CFStringCreateWithCString(
        null(),
        b"DeviceUsagePage\0".as_ptr().cast(),
        K_CF_STRING_ENCODING_UTF8,
    );
    let k_usage = CFStringCreateWithCString(
        null(),
        b"DeviceUsage\0".as_ptr().cast(),
        K_CF_STRING_ENCODING_UTF8,
    );
    let v_page = CFNumberCreate(
        null(),
        K_CF_NUMBER_SINT32_TYPE,
        (&usage_page as *const i32).cast(),
    );
    let v_usage = CFNumberCreate(
        null(),
        K_CF_NUMBER_SINT32_TYPE,
        (&usage as *const i32).cast(),
    );
    let keys = [k_page, k_usage];
    let vals = [v_page, v_usage];
    let dict = CFDictionaryCreate(
        null(),
        keys.as_ptr(),
        vals.as_ptr(),
        2,
        &kCFTypeDictionaryKeyCallBacks,
        &kCFTypeDictionaryValueCallBacks,
    );
    CFRelease(k_page);
    CFRelease(k_usage);
    CFRelease(v_page);
    CFRelease(v_usage);
    dict
}

unsafe fn hid_prop_i32(device: IOHIDDeviceRef, key: &[u8]) -> Option<i32> {
    let cf_key = CFStringCreateWithCString(null(), key.as_ptr().cast(), K_CF_STRING_ENCODING_UTF8);
    let val = IOHIDDeviceGetProperty(device, cf_key);
    CFRelease(cf_key);
    if val.is_null() || CFGetTypeID(val) != CFNumberGetTypeID() {
        return None;
    }
    let mut out = 0i32;
    if CFNumberGetValue(val, K_CF_NUMBER_SINT32_TYPE, (&mut out as *mut i32).cast()) != 0 {
        Some(out)
    } else {
        None
    }
}

unsafe fn hid_prop_string(device: IOHIDDeviceRef, key: &[u8]) -> String {
    let cf_key = CFStringCreateWithCString(null(), key.as_ptr().cast(), K_CF_STRING_ENCODING_UTF8);
    let val = IOHIDDeviceGetProperty(device, cf_key);
    CFRelease(cf_key);
    if val.is_null() || CFGetTypeID(val) != CFStringGetTypeID() {
        return String::new();
    }
    let mut buf = [0 as c_char; 256];
    if CFStringGetCString(val, buf.as_mut_ptr(), 256, K_CF_STRING_ENCODING_UTF8) != 0 {
        CStr::from_ptr(buf.as_ptr()).to_string_lossy().into_owned()
    } else {
        String::new()
    }
}

pub struct MacGamepadBackend {
    hid_manager: IOHIDManagerRef,
}

impl MacGamepadBackend {
    pub fn new() -> Self {
        let mut hid_manager = null_mut();
        unsafe {
            // Only open raw IOHIDManager when Input Monitoring permission is already granted;
            // GameController.framework covers standard controllers with zero TCC prompts.
            if IOHIDCheckAccess(K_IOHID_REQUEST_TYPE_LISTEN_EVENT) == K_IOHID_ACCESS_TYPE_GRANTED {
                let mgr = IOHIDManagerCreate(null(), 0);
                if !mgr.is_null() {
                    let dicts = [
                        cf_matching_dict(0x01, 0x04), // Joystick
                        cf_matching_dict(0x01, 0x05), // GamePad
                        cf_matching_dict(0x01, 0x08), // MultiAxisController
                    ];
                    let arr = CFArrayCreate(
                        null(),
                        dicts.as_ptr(),
                        dicts.len() as CFIndex,
                        &kCFTypeArrayCallBacks,
                    );
                    for d in dicts {
                        CFRelease(d);
                    }
                    IOHIDManagerSetDeviceMatchingMultiple(mgr, arr);
                    CFRelease(arr);
                    IOHIDManagerScheduleWithRunLoop(
                        mgr,
                        CFRunLoopGetCurrent(),
                        kCFRunLoopDefaultMode,
                    );
                    if IOHIDManagerOpen(mgr, 0) == 0 {
                        hid_manager = mgr;
                    } else {
                        CFRelease(mgr);
                    }
                }
            }
        }
        Self { hid_manager }
    }

    unsafe fn poll_game_controller(&self, out: &mut Vec<GamepadSnapshot>) {
        let gc_cls = cls(b"GCController\0");
        if gc_cls.is_null() {
            return;
        }
        let array = msg_id(gc_cls, sel(b"controllers\0"));
        let count = msg_usize(array, sel(b"count\0"));
        let s_obj_at = sel(b"objectAtIndex:\0");
        for i in 0..count {
            let ctrl = msg_id_usize(array, s_obj_at, i);
            if let Some(snap) = read_gc_controller(ctrl) {
                out.push(snap);
            }
        }
    }

    unsafe fn poll_raw_hid(&self, out: &mut Vec<GamepadSnapshot>) {
        if self.hid_manager.is_null() {
            return;
        }
        CFRunLoopRunInMode(kCFRunLoopDefaultMode, 0.0, 1);
        let devices = IOHIDManagerCopyDevices(self.hid_manager);
        if devices.is_null() {
            return;
        }
        let gc_cls = cls(b"GCController\0");
        let s_supports = sel(b"supportsHIDDevice:\0");
        let has_supports_check =
            !gc_cls.is_null() && msg_bool_ptr(gc_cls, sel(b"respondsToSelector:\0"), s_supports.cast());

        let count = CFSetGetCount(devices);
        if count > 0 {
            let mut ptrs = vec![null(); count as usize];
            CFSetGetValues(devices, ptrs.as_mut_ptr());
            for dev_ptr in ptrs {
                let dev = dev_ptr as IOHIDDeviceRef;
                if dev.is_null() {
                    continue;
                }
                if has_supports_check && msg_bool_ptr(gc_cls, s_supports, dev) {
                    continue;
                }
                let vid = hid_prop_i32(dev, b"VendorID\0").unwrap_or(0) as u16;
                let pid = hid_prop_i32(dev, b"ProductID\0").unwrap_or(0) as u16;
                let name = hid_prop_string(dev, b"Product\0");
                let detected_profile = detect_profile(vid, pid, "HID", &name);

                let elems = IOHIDDeviceCopyMatchingElements(dev, null(), 0);
                if elems.is_null() {
                    continue;
                }
                let elem_count = CFArrayGetCount(elems);
                let mut raw_buttons = [false; 32];
                let mut max_btn_len = 0usize;
                let mut snap = GamepadSnapshot {
                    name: if name.is_empty() {
                        format!("HID {vid:04x}:{pid:04x}")
                    } else {
                        name
                    },
                    detected_profile,
                    ..Default::default()
                };

                for idx in 0..elem_count {
                    let elem = CFArrayGetValueAtIndex(elems, idx) as IOHIDElementRef;
                    if elem.is_null() {
                        continue;
                    }
                    let etype = IOHIDElementGetType(elem);
                    if etype != K_IOHID_ELEMENT_TYPE_INPUT_MISC
                        && etype != K_IOHID_ELEMENT_TYPE_INPUT_BUTTON
                        && etype != K_IOHID_ELEMENT_TYPE_INPUT_AXIS
                    {
                        continue;
                    }
                    let mut val_ref: IOHIDValueRef = null_mut();
                    if IOHIDDeviceGetValue(dev, elem, &mut val_ref) != 0 || val_ref.is_null() {
                        continue;
                    }
                    let v = IOHIDValueGetIntegerValue(val_ref) as i32;
                    let page = IOHIDElementGetUsagePage(elem);
                    let usage = IOHIDElementGetUsage(elem);
                    match (page, usage) {
                        (0x01, 0x30) => {
                            let lmin = IOHIDElementGetLogicalMin(elem) as i32;
                            let lmax = IOHIDElementGetLogicalMax(elem) as i32;
                            snap.left_stick_x = normalize_axis(v, lmin, lmax);
                        }
                        (0x01, 0x31) => {
                            let lmin = IOHIDElementGetLogicalMin(elem) as i32;
                            let lmax = IOHIDElementGetLogicalMax(elem) as i32;
                            // HID Y has min at top, max at bottom; negate into canonical +Y = Up.
                            snap.left_stick_y = -normalize_axis(v, lmin, lmax);
                        }
                        (0x01, 0x39) => {
                            let lmin = IOHIDElementGetLogicalMin(elem) as i32;
                            let lmax = IOHIDElementGetLogicalMax(elem) as i32;
                            let (u, d, l, r) = hat_to_dpad(v, lmin, lmax);
                            snap.dpad_up |= u;
                            snap.dpad_down |= d;
                            snap.dpad_left |= l;
                            snap.dpad_right |= r;
                        }
                        (0x01, 0x90) => snap.dpad_up |= v != 0,
                        (0x01, 0x91) => snap.dpad_down |= v != 0,
                        (0x01, 0x92) => snap.dpad_right |= v != 0,
                        (0x01, 0x93) => snap.dpad_left |= v != 0,
                        (0x09, u) if (1..=32).contains(&u) => {
                            let bi = (u - 1) as usize;
                            raw_buttons[bi] |= v != 0;
                            max_btn_len = max_btn_len.max(u as usize);
                        }
                        _ => {}
                    }
                }
                CFRelease(elems);

                let mapped = map_raw_hid_buttons(
                    detected_profile,
                    vid,
                    &raw_buttons[..max_btn_len],
                );
                snap.south = mapped.south;
                snap.east = mapped.east;
                snap.west = mapped.west;
                snap.north = mapped.north;
                snap.l1 = mapped.l1;
                snap.r1 = mapped.r1;
                snap.l2 = mapped.l2;
                snap.r2 = mapped.r2;
                snap.start = mapped.start;
                snap.select = mapped.select;
                snap.home = mapped.home;
                snap.l3 = mapped.l3;
                snap.r3 = mapped.r3;

                out.push(snap);
            }
        }
        CFRelease(devices);
    }
}

impl Drop for MacGamepadBackend {
    fn drop(&mut self) {
        if !self.hid_manager.is_null() {
            unsafe {
                IOHIDManagerClose(self.hid_manager, 0);
                CFRelease(self.hid_manager);
            }
            self.hid_manager = null_mut();
        }
    }
}

impl GamepadBackend for MacGamepadBackend {
    fn poll(&mut self) -> Vec<GamepadSnapshot> {
        let mut out = Vec::new();
        unsafe {
            let pool = objc_autoreleasePoolPush();
            self.poll_game_controller(&mut out);
            self.poll_raw_hid(&mut out);
            objc_autoreleasePoolPop(pool);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apple_virtual_extended_gamepad_reads_buttons_and_axes() {
        unsafe {
            let pool = objc_autoreleasePoolPush();
            let gc_cls = cls(b"GCController\0");
            assert!(!gc_cls.is_null());
            let virtual_pad = msg_id(gc_cls, sel(b"controllerWithExtendedGamepad\0"));
            if !virtual_pad.is_null() {
                let ext = msg_id(virtual_pad, sel(b"extendedGamepad\0"));
                assert!(!ext.is_null());

                let set_val: extern "C" fn(ObjcId, ObjcSel, f32) =
                    std::mem::transmute(objc_msgSend as *const ());
                let set_xy: extern "C" fn(ObjcId, ObjcSel, f32, f32) =
                    std::mem::transmute(objc_msgSend as *const ());

                let btn_a = msg_id(ext, sel(b"buttonA\0"));
                let btn_menu = msg_id(ext, sel(b"buttonMenu\0"));
                let lstick = msg_id(ext, sel(b"leftThumbstick\0"));
                set_val(btn_a, sel(b"setValue:\0"), 1.0);
                set_val(btn_menu, sel(b"setValue:\0"), 1.0);
                set_xy(lstick, sel(b"setValueForXAxis:yAxis:\0"), -0.75, 0.85);

                let snap = read_gc_controller(virtual_pad).expect("snapshot");
                assert!(snap.south);
                assert!(snap.start);
                assert!((snap.left_stick_x + 0.75).abs() < 0.05);
                assert!((snap.left_stick_y - 0.85).abs() < 0.05);
            }
            objc_autoreleasePoolPop(pool);
        }
    }
}
