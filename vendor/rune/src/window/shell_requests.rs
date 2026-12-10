//! What handlers and updates ask of the window itself, carried out by `Host::shell`:
//! minimizing it and showing the title they set.
use super::*;

fn minimize_ignored(what: &str) {
    if cfg!(debug_assertions) { eprintln!("rune: minimize ignored: {what} can't minimize"); }
}

impl<S: 'static> Host<S> {
    /// `Tx::minimize` and `AppHandle::minimize`: miniaturize on macOS, `set_minimized`
    /// elsewhere. A hidden window, a panel or launcher, and a window that can't minimize
    /// ignore it.
    pub(super) fn minimize(&mut self) {
        #[cfg(target_os = "macos")]
        let launcher = self.launcher();
        let Some(w) = self.win.as_mut().filter(|_| self.life.shown()) else { return minimize_ignored("a hidden window") };
        #[cfg(target_os = "macos")]
        if w.native.panel.is_some() || launcher { return minimize_ignored("a panel"); }
        // Off macOS winit reports a minimize button on a borderless window too.
        if self.options.borderless || !w.window.enabled_buttons().contains(winit::window::WindowButtons::MINIMIZE) {
            return minimize_ignored("a window without a minimize button");
        }
        #[cfg(target_os = "macos")]
        { w.native.prime.stop(); }
        w.window.set_minimized(true);
    }

    /// `Tx::set_title`: shows a title set since the window last showed one, hidden or covered
    /// as it may be. A window created later opens with the current title (`try_create`).
    /// Beside it, `Tx::set_document_edited` and `Tx::set_represented_file` on macOS; both are
    /// no-ops elsewhere, taken and dropped here so they never wait for a window.
    pub(super) fn show_title(&mut self) {
        if let Some(title) = self.rt.window_title.take_change() && let Some(w) = &self.win { w.window.set_title(title); }
        #[cfg(target_os = "macos")]
        {
            use objc2::msg_send;
            use winit::platform::macos::WindowExtMacOS;
            // Taken only with a window to take them: a request latched before the window
            // exists applies once it does, not never.
            if self.win.is_some() {
                if let Some(edited) = self.rt.take_document_edited() && let Some(w) = &self.win { w.window.set_document_edited(edited); }
                if let Some(file) = self.rt.take_represented_file() && let Some(w) = &self.win && let Some(ns) = crate::platform::macos::ns_window(&w.window) {
                    match file {
                        Some(path) => unsafe { ns.setRepresentedFilename(&objc2_foundation::NSString::from_str(&path.to_string_lossy())) },
                        // SAFETY: AppKit runs on the main thread, where the shell runs; nil
                        // clears the represented filename, as `setRepresentedFilename:nil`.
                        None => unsafe { let _: () = msg_send![&*ns, setRepresentedFilename: std::ptr::null_mut::<objc2::runtime::AnyObject>()]; },
                    }
                }
            }
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = self.rt.take_document_edited();
            let _ = self.rt.take_represented_file();
        }
    }
}
