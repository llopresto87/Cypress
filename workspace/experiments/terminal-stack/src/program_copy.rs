//! The program-copy policy of SPEC-0002 §6.6 (OSC 52, trust path): whether a
//! program's copy may be written to CLIPBOARD, and when.
//!
//! Pure, so it is tested in process (`program_copy_tests.rs`); the drain in
//! `dynamic_panes.rs` `run()` feeds it from `Session::take_clipboard_store`
//! and writes what it allows through `terminal_paste::copy`.

use crate::terminal_paste::{self, PasteError};
use std::time::{Duration, Instant};

/// The shortest time between two program writes to CLIPBOARD, for the whole
/// app: the clipboard is one resource (A7).
const WRITE_INTERVAL: Duration = Duration::from_millis(250);

/// The pane notice of an accepted program copy (Declared values). It holds
/// no clipboard text, and only a later accepted copy or the user's own action
/// in that pane replaces it (A8, A11).
pub(crate) const COPIED_NOTICE: &str = "The program copied text to the clipboard.";

/// Whether `notice` is one a program copy puts in a pane's notice slot.
pub(crate) fn is_notice(notice: &str) -> bool {
    notice == COPIED_NOTICE
        || [Refusal::NotInUse, Refusal::Controls, Refusal::TooLarge]
            .iter()
            .any(|refusal| refusal.notice() == notice)
}

/// The newest kept OSC 52 copy of one session (`EventSink`'s own slot).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Store {
    pub(crate) text: String,
    /// Received while the pane was on screen and not in the receive that
    /// showed it again (§6.6 `seen`).
    pub(crate) seen: bool,
}

/// Why a program copy was refused; each has its pane notice (Declared values).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
    NotInUse,
    Controls,
    TooLarge,
}

impl Refusal {
    pub(crate) fn notice(self) -> &'static str {
        match self {
            Self::NotInUse => {
                "A program copy was refused because this pane was not in use. The clipboard is unchanged."
            }
            Self::Controls => {
                "A program copy was refused because it held control characters. The clipboard is unchanged."
            }
            Self::TooLarge => {
                "A program copy was refused because it was too large. The clipboard is unchanged."
            }
        }
    }
}

/// Whether `text`, copied by a program whose console is `in_use`, may reach
/// CLIPBOARD (A3 with A10): only text the Workspace would itself paste (A4).
pub(crate) fn decide(text: &str, in_use: bool) -> Result<(), Refusal> {
    if !in_use {
        return Err(Refusal::NotInUse);
    }
    terminal_paste::plain_line_breaks(text)
        .map(|_| ())
        .map_err(|error| match error {
            PasteError::TooLarge => Refusal::TooLarge,
            _ => Refusal::Controls,
        })
}

/// A copy held back by the window, with the console that wrote it and the
/// copy epoch when it was held (A12).
struct Pending<K> {
    source: K,
    text: String,
    epoch: u64,
}

/// At most one program write to CLIPBOARD per 250 ms for the whole app,
/// newest wins, each copy kept beside its source console `K` and the copy
/// epoch at deferral (A7, A12).
pub(crate) struct RateWindow<K> {
    last_write: Option<Instant>,
    pending: Option<Pending<K>>,
}

impl<K> Default for RateWindow<K> {
    fn default() -> Self {
        Self { last_write: None, pending: None }
    }
}

impl<K> RateWindow<K> {
    /// A copy from `source` at `now`: returned when it may be written now,
    /// else held, replacing any older held copy, until the window ends.
    pub(crate) fn offer(
        &mut self,
        now: Instant,
        source: K,
        text: String,
        epoch: u64,
    ) -> Option<(K, String)> {
        if self.last_write.is_some_and(|last| now < last + WRITE_INTERVAL) {
            self.pending = Some(Pending { source, text, epoch });
            return None;
        }
        self.last_write = Some(now);
        self.pending = None;
        Some((source, text))
    }

    /// The held copy once its window has ended, `None` before then, when
    /// nothing is held, or once `epoch` has moved since it was held: a user
    /// copy cancelled it, and it is dropped.
    pub(crate) fn due(&mut self, now: Instant, epoch: u64) -> Option<(K, String)> {
        if self.pending.as_ref().is_some_and(|pending| pending.epoch != epoch) {
            self.pending = None;
        }
        if self.deadline().is_none_or(|deadline| now < deadline) {
            return None;
        }
        self.last_write = Some(now);
        self.pending.take().map(|pending| (pending.source, pending.text))
    }

    /// How long `run()`'s one-shot timeout must wait, when one has to be
    /// added: a copy is held and no timeout is outstanding. The timeout's
    /// callback clears `armed`, so one that fires before the deadline (the
    /// toolkit keeps its own clock) is added again rather than stranding the
    /// copy.
    pub(crate) fn wake_wait(&self, now: Instant, armed: &std::cell::Cell<bool>) -> Option<Duration> {
        let due = self.deadline()?;
        if armed.replace(true) {
            return None;
        }
        Some(due.saturating_duration_since(now).max(Duration::from_millis(1)))
    }

    /// When a held copy falls due, for `run()`'s one-shot timeout.
    pub(crate) fn deadline(&self) -> Option<Instant> {
        self.pending.as_ref().and(self.last_write).map(|last| last + WRITE_INTERVAL)
    }
}
