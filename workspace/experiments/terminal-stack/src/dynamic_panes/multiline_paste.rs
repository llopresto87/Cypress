use super::{stop_terminal::Confirmation, Focus, FocusStamp, Pane};
use crate::{pane_layout::ConsoleId, Session};
use std::{
    cell::RefCell,
    collections::HashMap,
    rc::{Rc, Weak},
};

pub(super) struct Pending {
    pub(super) serial: u64,
    pub(super) stamp: FocusStamp,
    pub(super) session: Weak<RefCell<Session>>,
    pub(super) revision: u64,
    pub(super) bracketed: bool,
    pub(super) rejection_epoch: u64,
    pub(super) breaks: usize,
    pub(super) text: String,
}

impl Pending {
    pub(super) fn session(&self, panes: &HashMap<ConsoleId, Pane>) -> Option<Rc<RefCell<Session>>> {
        let session = panes.get(&self.stamp.console)?.session.as_ref()?;
        self.session
            .ptr_eq(&Rc::downgrade(session))
            .then(|| session.clone())
    }

    pub(super) fn is_current(&self, focus: &Focus, session: &Session) -> bool {
        focus.owns(self.stamp)
            && !focus.review_blocks_input.get()
            && !focus.reader_blocks_input.get()
            && paste_context_matches(
                self.revision,
                session.terminal_revision,
                self.bracketed,
                session.bracketed_paste(),
            )
    }
}

fn paste_context_matches(
    expected_revision: u64,
    current_revision: u64,
    expected_bracketed: bool,
    current_bracketed: bool,
) -> bool {
    expected_revision == current_revision && expected_bracketed == current_bracketed
}

/// The terminal's state when a paste would be sent (SPEC-0002 §6.5), read
/// after its pending output is drained.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct SendContext {
    /// The program has bracketed paste on.
    pub(super) bracketed: bool,
    /// ICANON of the PTY's line discipline; `None` when it cannot be read.
    pub(super) canonical: Option<bool>,
    /// The text is the newest program copy the Workspace wrote.
    pub(super) program_copy: bool,
}

pub(super) fn confirmation_breaks(
    registered: bool,
    send: SendContext,
    snapshot: &Result<Option<String>, crate::terminal_paste::PasteError>,
) -> usize {
    // Today every registered multiline paste asks, whatever the send context.
    let _ = send;
    if !registered {
        return 0;
    }
    // A PTY application can switch bracketed mode independently of our
    // latest observation, including after any bounded output drain.
    snapshot
        .as_ref()
        .ok()
        .and_then(|text| text.as_deref())
        .and_then(|text| crate::terminal_paste::plain_line_breaks(text).ok())
        .unwrap_or(0)
}

pub(super) fn confirmation() -> Confirmation {
    Confirmation::with_labels(
        "Pasted line breaks may submit terminal input.",
        "Cancel",
        "Paste anyway",
    )
}

pub(super) fn question(breaks: usize) -> String {
    if breaks == 1 {
        "This paste has one line break. It may submit terminal input.".into()
    } else {
        format!("This paste has {breaks} line breaks. It may submit terminal input.")
    }
}

#[cfg(test)]
#[path = "multiline_paste_tests.rs"]
mod tests;
