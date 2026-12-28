//! Rust side of the Objective-C shim in `macos/shim/lg_platform.m`.
use super::PadState;

/// Must match `LgPad` in the shim.
#[repr(C)]
#[derive(Default)]
struct LgPad {
    buttons: u16,
    lt: u8,
    rt: u8,
    lx: i16,
    ly: i16,
    rx: i16,
    ry: i16,
}

extern "C" {
    fn lg_pad_state(index: u32, out: *mut LgPad) -> i32;
    fn lg_window_focused() -> i32;
    fn lg_display_refresh_hz() -> i32;
    fn lg_set_window_pixels(width: u32, height: u32) -> i32;
    fn lg_option_held() -> i32;
    fn lg_caps_lock_on() -> i32;
    fn lg_take_fullscreen_change() -> i32;
    fn lg_set_pointer_held(held: i32);
    #[cfg(test)]
    fn lg_presentation(fullscreen: i32, held: i32) -> u64;
    #[cfg(test)]
    fn lg_hook_window_delegate(delegate: *mut std::ffi::c_void) -> i32;
}

/// Size the window content in framebuffer pixels, fitted to the screen. False when
/// no window was available (the caller then falls back to miniquad).
pub fn set_window_pixels(width: u32, height: u32) -> bool {
    // Plain integers; the shim reads and resizes NSApp's window on the main thread.
    unsafe { lg_set_window_pixels(width, height) == 1 }
}

/// Refresh rate of the game's screen in Hz, if AppKit reports one.
pub fn display_refresh_hz() -> Option<u32> {
    // No arguments; reads NSScreen state on the main thread that owns the window.
    let hz = unsafe { lg_display_refresh_hz() };
    (hz > 0).then_some(hz as u32)
}

pub fn pad_state(index: u32) -> Option<PadState> {
    let mut raw = LgPad::default();
    // `raw` is a valid, writable LgPad with the shim's exact C layout; the shim checks
    // the index and writes only on success. Called from the main (AppKit) thread.
    (unsafe { lg_pad_state(index, &mut raw) } == 1).then_some(PadState {
        buttons: raw.buttons,
        lt: raw.lt,
        rt: raw.rt,
        lx: raw.lx,
        ly: raw.ly,
        rx: raw.rx,
        ry: raw.ry,
    })
}

/// The window's new fullscreen state, if it changed since the last call.
pub fn take_fullscreen_change() -> Option<bool> {
    // No arguments; returns and clears an integer owned by the main thread.
    match unsafe { lg_take_fullscreen_change() } {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    }
}

/// Tell the shim the pointer is held or free: full screen puts the Dock away while it is held.
pub fn pointer_held(held: bool) {
    // A plain integer; the shim sets NSApp's options on the main thread that owns the window.
    unsafe { lg_set_pointer_held(held.into()) }
}

/// The presentation options asked of macOS, as the shim decides them.
#[cfg(test)]
fn presentation(fullscreen: bool, held: bool) -> u64 {
    // Plain integers in and out; reads no state.
    unsafe { lg_presentation(fullscreen.into(), held.into()) }
}

/// Give a window delegate the full screen method; true when it answers it.
#[cfg(test)]
unsafe fn hook_window_delegate(delegate: *mut std::ffi::c_void) -> bool {
    // SAFETY: the caller passes a live Objective-C object.
    unsafe { lg_hook_window_delegate(delegate) == 1 }
}

/// Whether the Option key is held right now (used at launch to open Setup).
pub fn option_held() -> bool {
    // No arguments; reads the global modifier state, valid before NSApp exists.
    unsafe { lg_option_held() == 1 }
}

/// Whether Caps Lock is on.
pub fn caps_lock_on() -> bool {
    // No arguments; reads the global modifier state.
    unsafe { lg_caps_lock_on() == 1 }
}

pub fn window_focused() -> bool {
    // No arguments; reads NSApp state on the main thread that owns the window.
    unsafe { lg_window_focused() == 1 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::{c_char, c_void};

    // `NSApplicationPresentationOptions`.
    const DEFAULT: u64 = 0;
    const AUTO_HIDE_DOCK: u64 = 1 << 0;
    const HIDE_DOCK: u64 = 1 << 1;
    const AUTO_HIDE_MENU_BAR: u64 = 1 << 2;
    const HIDE_MENU_BAR: u64 = 1 << 3;
    const FULL_SCREEN: u64 = 1 << 10;

    /// R-GEN-009 TC-1: what is asked for in each state.
    #[test]
    fn only_a_held_pointer_in_full_screen_puts_the_dock_and_menu_bar_away() {
        assert_eq!(presentation(true, true), FULL_SCREEN | HIDE_DOCK | HIDE_MENU_BAR);
        // A menu in full screen, and a window either way, are as macOS sets them.
        assert_eq!(presentation(true, false), FULL_SCREEN | AUTO_HIDE_DOCK | AUTO_HIDE_MENU_BAR);
        assert_eq!(presentation(false, true), DEFAULT);
        assert_eq!(presentation(false, false), DEFAULT);
    }

    /// R-GEN-009 TC-1: the window's delegate answers macOS with it. No window is made.
    #[test]
    fn the_window_delegate_answers_full_screen_with_it() {
        type Id = *mut c_void;
        #[link(name = "objc")]
        extern "C" {
            fn objc_getClass(name: *const c_char) -> Id;
            fn objc_allocateClassPair(superclass: Id, name: *const c_char, extra: usize) -> Id;
            fn objc_registerClassPair(class: Id);
            fn class_createInstance(class: Id, extra: usize) -> Id;
            fn sel_registerName(name: *const c_char) -> Id;
            fn objc_msgSend();
        }
        // SAFETY: a new class on NSObject, registered once, and an instance of it; the message has
        // the delegate method's signature (two objects and the options in, the options out).
        unsafe {
            let class = objc_allocateClassPair(objc_getClass(c"NSObject".as_ptr()), c"LgTestWindowDelegate".as_ptr(), 0);
            objc_registerClassPair(class);
            let delegate = class_createInstance(class, 0);
            assert!(hook_window_delegate(delegate));
            let selector = sel_registerName(c"window:willUseFullScreenPresentationOptions:".as_ptr());
            let send = std::mem::transmute::<unsafe extern "C" fn(), extern "C" fn(Id, Id, Id, u64) -> u64>(objc_msgSend);
            let ask = || send(delegate, selector, std::ptr::null_mut(), AUTO_HIDE_DOCK | AUTO_HIDE_MENU_BAR | FULL_SCREEN);
            pointer_held(true);
            assert_eq!(ask(), presentation(true, true));
            pointer_held(false);
            assert_eq!(ask(), presentation(true, false));
        }
    }
}
