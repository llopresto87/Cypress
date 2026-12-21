use super::{stop_terminal::Confirmation, Focus, Pane};
use crate::{pane_layout::ConsoleId, Session};
use std::{
    cell::RefCell,
    collections::HashMap,
    rc::{Rc, Weak},
};

/// A held paste question (SPEC-0002 §6.5 `held_question`): the captured text
/// waits here until the user answers or the pane changes or ends.
pub(super) struct Pending {
    pub(super) serial: u64,
    /// The pane asked about.
    pub(super) console: ConsoleId,
    /// `Focus.selection_epoch` when the paste was captured: it moves only when
    /// the selected console's id changes, so a press in the pane itself, a
    /// window deactivation or a launch refused while the question shows leave
    /// it as it was (R73.1).
    pub(super) selection: u64,
    pub(super) session: Weak<RefCell<Session>>,
    pub(super) rejection_epoch: u64,
    pub(super) breaks: usize,
    pub(super) text: String,
}

impl Pending {
    pub(super) fn session(&self, panes: &HashMap<ConsoleId, Pane>) -> Option<Rc<RefCell<Session>>> {
        let session = panes.get(&self.console)?.session.as_ref()?;
        self.session
            .ptr_eq(&Rc::downgrade(session))
            .then(|| session.clone())
    }

    /// Whether the question still belongs on screen (SPEC-0002 §6.5
    /// `held_question`): its pane is still the selected console, the selection
    /// has not moved away and back since the capture, and its program runs.
    /// Only a change of the selected console's id or the session's end
    /// withdraws it; a press in its own pane, a window deactivation, program
    /// output, redraws, mode changes, focus reports and resizes never do. A
    /// launch, the reader gate and the review are refused while it shows
    /// (`confirming_dialog`), so they need no test here. The mode is read again
    /// when Paste anyway sends (P3).
    pub(super) fn is_current(&self, focus: &Focus, session: &Session) -> bool {
        focus.selected.get() == Some(self.console)
            && focus.selection_epoch.get() == self.selection
            && session.exit_status.is_none()
            && !session.connection_closed
    }
}

/// The terminal's state when a paste would be sent (SPEC-0002 §6.5), read
/// after its pending output is drained.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct SendContext {
    /// The program has bracketed paste on.
    pub(super) bracketed: bool,
    /// The multiline-paste warning (Settings › Behaviour) is on.
    pub(super) warning: bool,
}

/// How many line breaks the paste question asks about; 0 sends at once.
/// W: the warning off never asks. P1: a bracketed paste is sent at once.
/// P2: an ordinary-mode paste with a line break, in a registered workspace,
/// asks. Every paste still goes through `terminal_paste::encode` when sent.
pub(super) fn confirmation_breaks(
    registered: bool,
    send: SendContext,
    snapshot: &Result<Option<String>, crate::terminal_paste::PasteError>,
) -> usize {
    if !send.warning || send.bracketed || !registered {
        return 0;
    }
    snapshot
        .as_ref()
        .ok()
        .and_then(|text| text.as_deref())
        .and_then(|text| crate::terminal_paste::plain_line_breaks(text).ok())
        .unwrap_or(0)
}

/// The pane notice when the app withdraws a question because the user moved
/// to another pane. It never says "press Ctrl+C": that can quit an agent.
pub(super) const WITHDRAWN_NOTICE: &str = "Paste not sent: you left this pane before answering.";

/// The pane notice when Paste anyway finds the console's input held, paused
/// or backpressured (SPEC-0002 §6.5 `held_input`). Like the withdrawn notice
/// it never says "press Ctrl+C".
pub(super) const PASTE_INPUT_HELD_NOTICE: &str =
    "Paste not sent: this console is not taking input. Try the paste again.";

/// The pane notice when Paste anyway sends nothing (SPEC-0002 §6.5
/// `paste_anyway_not_sent`), first match wins: an ended session says nothing;
/// a question no longer current says it was withdrawn; paused or
/// backpressured input says the console is not taking input; otherwise the
/// paste is sent.
pub(super) fn paste_anyway_notice(
    current: bool,
    input_held: bool,
    session_running: bool,
) -> Option<&'static str> {
    if !session_running {
        None
    } else if !current {
        Some(WITHDRAWN_NOTICE)
    } else if input_held {
        Some(PASTE_INPUT_HELD_NOTICE)
    } else {
        None
    }
}

pub(super) fn confirmation() -> Confirmation {
    Confirmation::caution(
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
