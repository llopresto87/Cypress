use accesskit::{ActionHandler, ActivationHandler, TreeUpdate};
use accesskit_macos::SubclassingAdapter;
use fltk::{app, prelude::WindowExt, window::Window};
use objc2::rc::Retained;
use objc2_app_kit::NSWindow;

pub(super) struct Adapter {
    adapter: SubclassingAdapter,
    window: Retained<NSWindow>,
    was_key: bool,
}

impl Adapter {
    pub(super) fn with_action_handler(
        window: &Window,
        source: impl 'static + ActivationHandler,
        actions: impl 'static + ActionHandler,
    ) -> Self {
        assert!(app::is_ui_thread());
        let handle = window.raw_handle();
        // The FLTK window is shown and has a content view. On macOS its raw
        // handle identifies that NSWindow. Retaining it keeps focus queries
        // valid until this adapter drops on the same thread.
        let window = unsafe { Retained::retain(handle.cast::<NSWindow>()) }
            .expect("shown FLTK window has a native NSWindow");
        let adapter = unsafe { SubclassingAdapter::for_window(handle, source, actions) };
        let mut adapter = Self {
            adapter,
            window,
            was_key: false,
        };
        adapter.refresh_host_focus();
        adapter
    }

    pub(super) fn update_if_active(&mut self, update: impl FnOnce() -> TreeUpdate) {
        if let Some(events) = self.adapter.update_if_active(update) {
            events.raise();
        }
    }

    pub(super) fn refresh_host_focus(&mut self) {
        let is_key = self.window.isKeyWindow();
        if self.was_key == is_key {
            return;
        }
        self.was_key = is_key;
        if let Some(events) = self.adapter.update_view_focus_state(is_key) {
            events.raise();
        }
    }
}
