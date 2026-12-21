//! NSAccessibility for a window: AccessKit subclasses a view of Rune's own at run time to
//! answer for its children, focus and hit tests. The view is a subview of winit's content view
//! that covers it and takes no mouse events; winit's view and its class are not touched.

use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, Bool, ClassBuilder, Sel};
use objc2::{msg_send, msg_send_id, sel};
use objc2_app_kit::NSView;
use objc2_foundation::NSPoint;

use super::{Actions, Activation};
use crate::platform::macos::content_view;

const HOST_CLASS: &str = "RuneAccessibilityHost";

const SIZABLE: usize = 2 | 16;

unsafe extern "C" fn lets_mouse_through(_: &AnyObject, _: Sel, _: NSPoint) -> *mut AnyObject {
    std::ptr::null_mut()
}

unsafe extern "C" fn flipped(_: &AnyObject, _: Sel) -> Bool {
    Bool::YES
}

fn host_class() -> Option<&'static AnyClass> {
    if let Some(class) = AnyClass::get(HOST_CLASS) { return Some(class); }
    let mut builder = ClassBuilder::new(HOST_CLASS, AnyClass::get("NSView")?)?;
    // SAFETY: the signatures match -[NSView hitTest:] and -[NSView isFlipped].
    unsafe {
        builder.add_method(sel!(hitTest:), lets_mouse_through as unsafe extern "C" fn(_, _, _) -> _);
        builder.add_method(sel!(isFlipped), flipped as unsafe extern "C" fn(_, _) -> _);
    }
    Some(builder.register())
}

struct Host(Retained<NSView>);

impl Host {
    fn over(content: &NSView) -> Option<Self> {
        // SAFETY: reading a live view on the main thread.
        if !unsafe { content.isFlipped() } {
            eprintln!("rune: accessibility unavailable for a window: its content view is not flipped");
            return None;
        }
        let class = host_class()?;
        // SAFETY: a new view of Rune's class, added to a live view on the main thread.
        unsafe {
            let host: Retained<NSView> = msg_send_id![msg_send_id![class, alloc], initWithFrame: content.bounds()];
            let _: () = msg_send![&*host, setAutoresizingMask: SIZABLE];
            content.addSubview(&host);
            Some(Host(host))
        }
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        // SAFETY: the view is Rune's own and the adapter has already put its class back.
        unsafe { self.0.removeFromSuperview() }
    }
}

pub(super) struct Adapter(accesskit_macos::SubclassingAdapter, DisplayOptions, Host);

impl Adapter {
    pub(super) fn new(window: &winit::window::Window, activation: Activation, actions: Actions) -> Option<Self> {
        let content = content_view(window)?;
        let host = Host::over(&content)?;
        let options = DisplayOptions::watch(activation.0.clone());
        // SAFETY: the host is a valid NSView of Rune's own that nothing observes, and it
        // outlives the adapter (the adapter is dropped first).
        let adapter = unsafe { accesskit_macos::SubclassingAdapter::new(Retained::as_ptr(&host.0).cast_mut().cast(), activation, actions) };
        Some(Adapter(adapter, options, host))
    }

    pub(super) fn update(&mut self, update: accesskit::TreeUpdate) {
        if let Some(events) = self.0.update_if_active(|| update) { events.raise(); }
    }

    pub(super) fn focus(&mut self, focused: bool) {
        if let Some(events) = self.0.update_view_focus_state(focused) { events.raise(); }
    }
}

/// The workspace's accessibility display options (Increase Contrast, Reduce Motion, Reduce
/// Transparency) changed: the runtime reads them again at once, as Windows' `WM_SETTINGCHANGE`
/// does (`windows.rs`), rather than at the window's next activation.
struct DisplayOptions {
    center: Option<objc2::rc::Retained<AnyObject>>,
    token: Option<objc2::rc::Retained<AnyObject>>,
}

impl DisplayOptions {
    fn watch(shared: std::sync::Arc<super::Shared>) -> Self {
        use objc2::{class, msg_send, msg_send_id};
        let block = block2::RcBlock::new(move |_: *mut AnyObject| shared.push(|i| i.settings = true));
        // SAFETY: main thread (the adapter is made there); NSWorkspace's notification center
        // lives for the process; the token is removed in Drop.
        unsafe {
            let workspace: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
            let center: Option<objc2::rc::Retained<AnyObject>> = msg_send_id![workspace, notificationCenter];
            let Some(center) = center else { return DisplayOptions { center: None, token: None } };
            let name = objc2_foundation::NSString::from_str("NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification");
            let token: Option<objc2::rc::Retained<AnyObject>> = msg_send_id![&*center, addObserverForName: &*name,
                object: std::ptr::null::<AnyObject>(), queue: std::ptr::null::<AnyObject>(), usingBlock: &*block];
            DisplayOptions { center: Some(center), token }
        }
    }
}

impl Drop for DisplayOptions {
    fn drop(&mut self) {
        if let (Some(center), Some(token)) = (&self.center, &self.token) {
            // SAFETY: the token came from this center's addObserverForName.
            unsafe { let _: () = objc2::msg_send![&**center, removeObserver: &**token]; }
        }
    }
}
