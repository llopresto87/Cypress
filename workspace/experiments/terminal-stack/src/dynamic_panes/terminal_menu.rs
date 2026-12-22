//! Clipboard commands for the terminal grid. Running the popup in the outer
//! loop avoids re-entering the pane's handler while a session is borrowed.
use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Edit {
    Copy,
    Paste,
}

pub(super) fn secondary_click(button: i32, state: Shortcut) -> bool {
    button == 3 || (cfg!(target_os = "macos") && button == 1 && state.contains(Shortcut::Ctrl))
}

pub(super) fn menu_key(key: Key, state: Shortcut) -> bool {
    key == Key::Menu
        && !state.intersects(Shortcut::Meta | Shortcut::Ctrl | Shortcut::Shift | Shortcut::Alt)
}

pub(super) fn shortcut(key: Key, state: Shortcut) -> Option<Edit> {
    if clipboard_copy_shortcut(key, state) {
        Some(Edit::Copy)
    } else if clipboard_paste_shortcut(key, state) {
        Some(Edit::Paste)
    } else {
        None
    }
}

pub(super) fn can_paste(session: &Session) -> bool {
    !session.input_stop.is_stopped()
        && !session.user_stop_requested
        && !session.connection_closed
        && session.exit_status.is_none()
        && session.failure.is_none()
        && session.writer.is_some()
}

impl Edit {
    pub(super) fn apply(
        self,
        frame: &mut Frame,
        id: ConsoleId,
        focus: &Focus,
        session: &mut Session,
    ) {
        match self {
            Self::Copy => focus.paste.request_copy(id, session),
            Self::Paste => {
                if !can_paste(session) || focus.paste.request_paste(id, session) {
                    return;
                }
            }
        }
        frame.redraw();
    }
}

fn entries(selected: bool, writable: bool) -> [menu_popup::Entry; 2] {
    let mac = cfg!(target_os = "macos");
    let mut copy = menu_popup::Entry::new("Copy", selected);
    let mut paste = menu_popup::Entry::new("Paste", writable);
    copy.hint = Some(if mac { "Cmd+C" } else { "Ctrl+Shift+C" });
    paste.hint = Some(if mac { "Cmd+V" } else { "Shift+Insert" });
    [copy, paste]
}

pub(super) fn show(pane: &mut Pane, id: ConsoleId, focus: &Focus, x: i32, y: i32) {
    let Some(session) = &pane.session else { return };
    let frame = &mut pane.frame;
    if !focus.can_claim_native_input(id)
        || !frame.has_focus()
        || !frame.visible_r()
        || !frame.active_r()
    {
        return;
    }
    let items = {
        let session = session.borrow();
        entries(
            session.term.renderable_content().selection.is_some(),
            can_paste(&session),
        )
    };
    let right = frame.top_window().map(|w| w.w());
    let picked = focus.with_popup_menu(|| menu_popup::popup(&items, x, y, 168, right));
    // The popup pumps native events. Restore only a lost focus, never take
    // it back from another field or replay an edit into a different pane.
    if !focus.can_claim_native_input(id) || !frame.visible_r() || !frame.active_r() {
        return;
    }
    if app::focus().is_none() {
        let _ = frame.take_focus();
    }
    if !frame.has_focus() || !focus.accepts_input(id) {
        return;
    }
    let edit = match picked {
        Some(0) if items[0].enabled => Edit::Copy,
        Some(1) if items[1].enabled => Edit::Paste,
        _ => return,
    };
    edit.apply(frame, id, focus, &mut session.borrow_mut());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_secondary_clicks_and_unmodified_menu_key() {
        let none = Shortcut::empty();
        assert!(secondary_click(3, none));
        assert!(secondary_click(3, Shortcut::Shift));
        assert!(!secondary_click(1, none));
        assert!(!secondary_click(2, none));
        assert_eq!(
            secondary_click(1, Shortcut::Ctrl),
            cfg!(target_os = "macos")
        );
        assert!(menu_key(Key::Menu, none));
        assert!(!menu_key(Key::Menu, Shortcut::Shift));
        assert!(!menu_key(Key::F10, Shortcut::Shift));
    }

    #[test]
    fn selection_and_input_availability_are_independent() {
        for selected in [true, false] {
            for writable in [true, false] {
                let [copy, paste] = entries(selected, writable);
                assert_eq!((copy.enabled, paste.enabled), (selected, writable));
            }
        }
        for k in ['c', 'v'] {
            assert_eq!(shortcut(Key::from_char(k), Shortcut::Ctrl), None);
        }
        assert_eq!(
            shortcut(Key::from_char('v'), Shortcut::Ctrl | Shortcut::Shift),
            cfg!(target_os = "linux").then_some(Edit::Paste)
        );
    }
}
