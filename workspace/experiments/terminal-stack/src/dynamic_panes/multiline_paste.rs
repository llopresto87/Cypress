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

pub(super) fn confirmation_breaks(
    registered: bool,
    bracketed: bool,
    snapshot: &Result<Option<String>, crate::terminal_paste::PasteError>,
) -> usize {
    // With bracketed paste on, the application receives the whole paste
    // between the markers, so its line breaks are text and cannot submit.
    if !registered || bracketed {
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
mod tests {
    use super::*;

    #[test]
    fn bracketed_paste_needs_no_confirmation_and_plain_multiline_does() {
        let multi: Result<Option<String>, crate::terminal_paste::PasteError> =
            Ok(Some("one\ntwo".into()));
        // Bracketed on: the line breaks are text, so nothing to confirm.
        assert_eq!(confirmation_breaks(true, true, &multi), 0);
        // Bracketed off: each plain line break may submit, so it is counted.
        assert_eq!(confirmation_breaks(true, false, &multi), 1);
        // A pane we do not register never asks.
        assert_eq!(confirmation_breaks(false, false, &multi), 0);
        // A single line never asks.
        let single: Result<Option<String>, crate::terminal_paste::PasteError> =
            Ok(Some("one".into()));
        assert_eq!(confirmation_breaks(true, false, &single), 0);
    }

    #[test]
    fn changed_terminal_context_cannot_submit_captured_snapshot() {
        assert!(paste_context_matches(3, 3, false, false));
        assert!(paste_context_matches(3, 3, true, true));
        assert!(!paste_context_matches(3, 4, false, false));
        assert!(!paste_context_matches(3, 3, true, false));
    }

    #[test]
    #[ignore = "requires PTY access outside the macOS build sandbox"]
    fn multiline_requires_confirmation_even_with_a_queued_bracketed_disable() {
        let scratch = super::super::SyntheticProjects::create().unwrap();
        let mut command = portable_pty::CommandBuilder::new("/bin/sleep");
        command.arg("15");
        let mut session = Session::open_command_in(
            command,
            scratch.working_directory(false).unwrap(),
            true,
            crate::TerminalSize::new(80, 24),
        )
        .unwrap();
        let (sender, output) = std::sync::mpsc::sync_channel(2);
        session.output = Some(output);
        sender.send(b"\x1b[?2004h".to_vec()).unwrap();
        assert!(session.receive());
        let revision = session.terminal_revision;
        let bracketed = session.bracketed_paste();
        assert!(bracketed);
        sender.send(b"\x1b[?2004l".to_vec()).unwrap();

        // Staging must request consent without consuming queued terminal
        // output or trusting the cached bracketed state.
        assert_eq!(confirmation_breaks(true, false, &Ok(Some("one\ntwo".into()))), 1);
        assert!(session.bracketed_paste());
        assert_eq!(session.terminal_revision, revision);

        // The confirmation path reads pending output before revalidation.
        assert!(session.receive());
        assert!(!session.bracketed_paste());
        assert!(!paste_context_matches(
            revision,
            session.terminal_revision,
            bracketed,
            session.bracketed_paste()
        ));
    }
}
