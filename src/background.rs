//! `ARENAVM_BACKGROUND=1`: test runs play in a window that is never put on screen, without a Dock
//! icon, and never take the keyboard. `ARENAVM_BACKGROUND=behind` puts the window behind the others
//! instead, to be looked at; over a full-screen app that still shows, as a new window joins the space in
//! front. The window library always brings its window to the front and stops drawing one that is
//! covered, with no setting for either, so on macOS the calls it makes are replaced before it makes
//! them. Elsewhere, and without the variable, the window is left as it is.
//!
//! A run in the background also leaves the pointer alone, on every system: holding it disconnects the
//! real mouse from its pointer for the whole Mac, shown window or not. Every call that holds, hides or
//! moves the pointer is made here and nowhere else; a test below finds one made elsewhere.

use std::ffi::OsStr;
use std::time::{Duration, Instant};

/// A covered window is not held to the screen's refresh, so frames would run as fast as they can.
const FRAME: Duration = Duration::from_nanos(1_000_000_000 / 120);

fn wanted() -> bool {
    static WANTED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *WANTED.get_or_init(|| in_background(std::env::var_os("ARENAVM_BACKGROUND").as_deref()))
}

/// What `ARENAVM_BACKGROUND` holding `value` asks for.
fn in_background(value: Option<&OsStr>) -> bool {
    value.is_some_and(|v| v != "0")
}

/// Make `call`, which reaches the pointer, unless the run is in the background.
fn unless(background: bool, call: impl FnOnce()) {
    if !background {
        call();
    }
}

/// Whether the mouse is the run's to hold and to look about with.
pub fn may_take_pointer() -> bool {
    !wanted()
}

/// Whether the screen is the run's to fill.
pub fn may_take_screen() -> bool {
    !wanted()
}

/// Hold the pointer for mouse look, or let it go.
pub fn grab_pointer(grab: bool) {
    unless(wanted(), || {
        macroquad::input::set_cursor_grab(grab);
        crate::platform::pointer_held(grab);
    });
}

/// Show or hide the pointer.
pub fn show_pointer(show: bool) {
    unless(wanted(), || macroquad::input::show_mouse(show));
}

/// Call once a frame: in the background, waits out what is left of the frame's time.
pub fn pace(last: &mut Option<Instant>) {
    if !wanted() {
        return;
    }
    if let Some(left) = last.and_then(|at| FRAME.checked_sub(at.elapsed())) {
        std::thread::sleep(left);
    }
    *last = Some(Instant::now());
}

#[cfg(target_os = "macos")]
pub fn from_environment() {
    use std::ffi::{c_char, c_void, CString};
    type Id = *mut c_void;
    #[link(name = "objc")]
    extern "C" {
        fn objc_getClass(name: *const c_char) -> Id;
        fn sel_registerName(name: *const c_char) -> Id;
        fn class_replaceMethod(class: Id, name: Id, method: *const c_void, types: *const c_char) -> *const c_void;
        fn objc_msgSend();
    }
    // AppKit must be loaded for its classes to be found.
    #[link(name = "AppKit", kind = "framework")]
    extern "C" {}
    static SET_POLICY: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    // `NSApplicationActivationPolicyProhibited`. A mere accessory is still put in front when the app
    // in front started it, as a terminal does.
    const PROHIBITED: i64 = 2;
    const VISIBLE: u64 = 1 << 1;

    extern "C" fn stay_inactive(_: Id, _: Id, _: i8) {}
    extern "C" fn prohibited(this: Id, name: Id, _: i64) -> i8 {
        let Some(&original) = SET_POLICY.get().filter(|&&p| p != 0) else { return 0 };
        // SAFETY: the method this replaced, with its own signature.
        unsafe { std::mem::transmute::<usize, extern "C" fn(Id, Id, i64) -> i8>(original)(this, name, PROHIBITED) }
    }
    extern "C" fn to_the_back(this: Id, _: Id, sender: Id) {
        // SAFETY: `orderBack:` takes the window, its selector and a sender, and returns nothing.
        unsafe {
            let send = std::mem::transmute::<unsafe extern "C" fn(), extern "C" fn(Id, Id, Id)>(objc_msgSend);
            send(this, sel_registerName(c"orderBack:".as_ptr()), sender);
        }
    }
    extern "C" fn stay_unseen(_: Id, _: Id, _: Id) {}
    extern "C" fn always_visible(_: Id, _: Id) -> u64 {
        VISIBLE
    }

    if !wanted() {
        return;
    }
    let replace = |class: &str, name: &str, method: *const c_void, types: &str| {
        let [class, name, types] = [class, name, types].map(|s| CString::new(s).unwrap());
        // SAFETY: each method below has the signature its Objective-C type string gives.
        unsafe { class_replaceMethod(objc_getClass(class.as_ptr()), sel_registerName(name.as_ptr()), method, types.as_ptr()) }
    };
    let original = replace("NSApplication", "setActivationPolicy:", prohibited as *const c_void, "c@:q");
    let _ = SET_POLICY.set(original as usize);
    replace("NSApplication", "activateIgnoringOtherApps:", stay_inactive as *const c_void, "v@:c");
    let behind = std::env::var_os("ARENAVM_BACKGROUND").is_some_and(|v| v == "behind");
    let order = if behind { to_the_back } else { stay_unseen } as *const c_void;
    replace("NSWindow", "orderFront:", order, "v@:@");
    replace("NSWindow", "makeKeyAndOrderFront:", order, "v@:@");
    // Going full screen would show it, and take the screen.
    replace("NSWindow", "toggleFullScreen:", stay_unseen as *const c_void, "v@:@");
    replace("NSWindow", "occlusionState", always_visible as *const c_void, "Q@:");
}

#[cfg(not(target_os = "macos"))]
pub fn from_environment() {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{ffi::OsStr, fs, path::Path};

    #[test]
    fn a_background_run_is_any_value_but_none_and_nought() {
        assert!(!in_background(None));
        assert!(!in_background(Some(OsStr::new("0"))));
        for value in ["1", "behind", ""] {
            assert!(in_background(Some(OsStr::new(value))), "{value:?}");
        }
    }

    #[test]
    fn only_a_run_in_front_reaches_the_pointer() {
        let mut calls = 0;
        unless(true, || calls += 1);
        assert_eq!(calls, 0);
        unless(false, || calls += 1);
        assert_eq!(calls, 1);
    }

    /// The names by which the window library, or macOS itself, holds, hides or moves the pointer.
    const POINTER_CALLS: [&str; 7] =
        ["set_cursor_grab", "show_mouse", "CGWarp", "CGAssociate", "CGDisplay", "CGEvent", "NSCursor"];

    fn pointer_calls(folder: &Path, found: &mut Vec<String>) {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pointer_calls(&path, found);
            } else if !path.ends_with("src/background.rs") {
                let text = String::from_utf8_lossy(&fs::read(&path).unwrap()).into_owned();
                for (number, line) in text.lines().enumerate() {
                    if POINTER_CALLS.iter().any(|name| line.contains(name)) {
                        found.push(format!("{}:{}: {}", path.display(), number + 1, line.trim()));
                    }
                }
            }
        }
    }

    #[test]
    fn no_other_file_reaches_the_pointer() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut found = Vec::new();
        for folder in ["src", "macos"] {
            pointer_calls(&root.join(folder), &mut found);
        }
        assert!(found.is_empty(), "go through crate::background instead:\n{}", found.join("\n"));
    }
}
