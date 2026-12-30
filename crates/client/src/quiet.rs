//! Lets the automated modes run on a Mac somebody is using: no window appears, no Dock icon, and the keyboard focus stays put.
//! The window library always shows and activates its window, so the system calls it uses for that are replaced beforehand.
use std::ffi::{c_char, c_void};

type Ptr = *mut c_void;

#[link(name = "objc")]
#[link(name = "AppKit", kind = "framework")]
extern "C" {
    fn objc_getClass(name: *const c_char) -> Ptr;
    fn sel_registerName(name: *const c_char) -> Ptr;
    fn class_getInstanceMethod(class: Ptr, sel: Ptr) -> Ptr;
    fn method_setImplementation(method: Ptr, imp: *const c_void) -> *const c_void;
}

extern "C" fn nothing(_: Ptr, _: Ptr, _: Ptr) {}
/// The library reports failure only by ignoring this result, and an app that never sets a policy stays in the background.
extern "C" fn stay_hidden(_: Ptr, _: Ptr, _: isize) -> bool { true }

pub fn hide() {
    let put = |class: &std::ffi::CStr, sel: &std::ffi::CStr, imp: *const c_void| unsafe {
        let m = class_getInstanceMethod(objc_getClass(class.as_ptr()), sel_registerName(sel.as_ptr()));
        if !m.is_null() { method_setImplementation(m, imp); }
    };
    put(c"NSWindow", c"makeKeyAndOrderFront:", nothing as *const c_void);
    put(c"NSWindow", c"orderFront:", nothing as *const c_void);
    put(c"NSApplication", c"activateIgnoringOtherApps:", nothing as *const c_void);
    put(c"NSApplication", c"setActivationPolicy:", stay_hidden as *const c_void);
}
