//! The traffic lights at the app's own spot (`Chrome::traffic_lights`).
//!
//! Since macOS 26, AppKit puts the buttons back at (9, 9) and the titlebar container back to
//! its own height whenever it lays the titlebar out again, which it does on its own (a title
//! or appearance change, a zoom), not only on the resizes the shell sees. So `-layout` of
//! `NSTitlebarContainerView` and of `NSTitlebarView` (the buttons' own superview) runs AppKit's
//! and then puts the buttons back.
//!
//! The hook wraps the method on AppKit's own two classes and never gives a view a class of Rune's.
//! Kelvin 0.2.1 gave each of the two views a subclass of its own, and on macOS 26.1 the app aborted
//! when its window first became key, in the titlebar's material update (`-[NSTitlebarView
//! updateMaterialForSection:atIndex:]`, `Assertion failed: (imp != NULL), function
//! NSDP_getComputedPropertyValue`). Those two views were the only AppKit views whose class Rune changed.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ffi::{c_char, c_void, CStr};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Once;

use objc2::rc::Retained;
use objc2::runtime::{AnyClass, Bool, Sel};
use objc2::sel;
use objc2_app_kit::{NSView, NSWindow, NSWindowButton, NSWindowStyleMask};
use objc2_foundation::NSPoint;
use winit::window::Window;

use crate::platform::macos::ns_window;

unsafe extern "C" {
    fn class_getInstanceMethod(class: *const AnyClass, selector: Sel) -> *const c_void;
    fn method_getImplementation(method: *const c_void) -> *const c_void;
    fn method_setImplementation(method: *const c_void, imp: *const c_void) -> *const c_void;
    fn class_addMethod(class: *const AnyClass, selector: Sel, imp: *const c_void, types: *const c_char) -> Bool;
}

static CONTAINER_LAYOUT: AtomicUsize = AtomicUsize::new(0);
static TITLEBAR_LAYOUT: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    /// Each window's spot, by its `NSWindow` pointer, for the layout hook.
    static SPOTS: RefCell<HashMap<usize, (f64, f64)>> = RefCell::new(HashMap::new());
    /// Set while the hook places, so the frames it sets don't place again.
    static PLACING: Cell<bool> = const { Cell::new(false) };
}

/// Drops its window's spot when the window goes, so a later window at the same address
/// doesn't inherit it.
pub(crate) struct Spot(usize);

impl Spot {
    pub(crate) fn new(window: &Window) -> Spot {
        Spot(ns_window(window).map_or(0, |w| Retained::as_ptr(&w) as usize))
    }
}

impl Drop for Spot {
    fn drop(&mut self) {
        let _ = SPOTS.try_with(|s| s.borrow_mut().remove(&self.0));
    }
}

/// Electron's `trafficLightPosition`: the titlebar container grows to the buttons' height
/// plus twice `y`, and the buttons sit `x, y` from the top-left at AppKit's own pitch.
pub(crate) fn place(window: &Window, (x, y): (f32, f32)) {
    let Some(win) = ns_window(window) else { return };
    install();
    let spot = (f64::from(x), f64::from(y));
    SPOTS.with(|s| s.borrow_mut().insert(Retained::as_ptr(&win) as usize, spot));
    place_in(&win, spot);
}

fn place_in(win: &NSWindow, (x, y): (f64, f64)) {
    if win.styleMask().contains(NSWindowStyleMask::FullScreen) {
        return;
    }
    let buttons = [NSWindowButton::NSWindowCloseButton, NSWindowButton::NSWindowMiniaturizeButton, NSWindowButton::NSWindowZoomButton]
        .map(|b| win.standardWindowButton(b));
    let [Some(close), Some(mini), Some(zoom)] = buttons else { return };
    // SAFETY: AppKit's own view hierarchy, on the main thread.
    let Some(parent) = (unsafe { close.superview() }) else { return };
    let Some(container) = (unsafe { parent.superview() }) else { return };
    if PLACING.with(|p| p.replace(true)) {
        return;
    }
    // A right-to-left app's titlebar lays out from the right (`labels::set_direction`), as AppKit
    // lays out a right-to-left localization's: `x` in from the right edge, Close outermost (on macOS
    // 27 a native window's Close sits at 687-701 of 720 points, against 19-33 left to right). AppKit's
    // own `windowTitlebarLayoutDirection` follows the localization and has no setter, so Rune places
    // them, as it does the spot.
    let rtl = crate::labels::rtl();
    let pitch = (mini.frame().origin.x - close.frame().origin.x).abs();
    let mut frame = container.frame();
    frame.size.height = close.frame().size.height + 2.0 * y;
    frame.origin.y = win.frame().size.height - frame.size.height;
    let width = parent.frame().size.width;
    unsafe {
        container.setFrame(frame);
        for (i, b) in [close, mini, zoom].iter().enumerate() {
            let at = x + i as f64 * pitch;
            let at = if rtl { width - at - b.frame().size.width } else { at };
            b.setFrameOrigin(NSPoint::new(at, y));
        }
    }
    PLACING.with(|p| p.set(false));
}

unsafe extern "C" fn container_layout(view: &NSView, cmd: Sel) {
    // SAFETY: the slot holds the implementation that `swizzle_layout` replaced, for this class.
    unsafe { layout_then_place(view, cmd, &CONTAINER_LAYOUT) }
}

unsafe extern "C" fn titlebar_layout(view: &NSView, cmd: Sel) {
    // SAFETY: the slot holds the implementation that `swizzle_layout` replaced, for this class.
    unsafe { layout_then_place(view, cmd, &TITLEBAR_LAYOUT) }
}

/// Runs AppKit's `-layout`, then puts the buttons back where the window's spot says.
unsafe fn layout_then_place(view: &NSView, cmd: Sel, original: &AtomicUsize) {
    // SAFETY: stored by `swizzle_layout` before this function was installed as the method.
    let original: unsafe extern "C" fn(&NSView, Sel) = unsafe { std::mem::transmute(original.load(Ordering::Relaxed)) };
    // SAFETY: AppKit's own `-layout` for this view.
    unsafe { original(view, cmd) };
    if PLACING.with(Cell::get) {
        return;
    }
    let Some(win) = view.window() else { return };
    let Some(spot) = SPOTS.with(|s| s.borrow().get(&(Retained::as_ptr(&win) as usize)).copied()) else { return };
    place_in(&win, spot);
}

/// Wraps `-layout` of AppKit's two titlebar classes, once per process. A class that is missing on
/// some macOS keeps its own layout: the buttons then sit where `place` last put them.
fn install() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        swizzle_layout(c"NSTitlebarContainerView", container_layout, &CONTAINER_LAYOUT);
        swizzle_layout(c"NSTitlebarView", titlebar_layout, &TITLEBAR_LAYOUT);
    });
}

fn swizzle_layout(name: &CStr, wrapper: unsafe extern "C" fn(&NSView, Sel), original: &AtomicUsize) {
    let Ok(name) = name.to_str() else { return };
    let Some(class) = AnyClass::get(name) else { return };
    let selector = sel!(layout);
    // SAFETY: the Objective-C runtime on the main thread. `wrapper` has the signature of
    // -[NSView layout]. A class without a `-layout` of its own gets one that calls the inherited
    // method; a class that has one gets it replaced.
    unsafe {
        let method = class_getInstanceMethod(class, selector);
        if method.is_null() {
            return;
        }
        original.store(method_getImplementation(method) as usize, Ordering::Relaxed);
        if !class_addMethod(class, selector, wrapper as *const c_void, c"v@:".as_ptr()).as_bool() {
            method_setImplementation(method, wrapper as *const c_void);
        }
    }
}
