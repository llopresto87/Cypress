//! The program-copy policy of SPEC-0002 §6.6 (OSC 52, trust path): whether a
//! program's copy may be written to CLIPBOARD, and when.
//!
//! Pure, so it is tested in process (`program_copy_tests.rs`); the drain in
//! `dynamic_panes.rs` `run()` feeds it from `Session::take_clipboard_store`.
//!
//! RED stub (increment 63): the signatures of §6.6 with today's behaviour.
//! `decide` accepts every text, `RateWindow::offer` passes every copy through
//! at once, and nothing is ever deferred, so `due` and `deadline` return
//! `None`. Increment 64's GREEN gives them their rules.
#![allow(dead_code)] // RED stub: the drain that uses it is increment 64's

use std::time::Instant;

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

/// Whether `text`, copied by a program whose console is `in_use`, may reach
/// CLIPBOARD (A3 with A10, A4).
pub(crate) fn decide(text: &str, in_use: bool) -> Result<(), Refusal> {
    let _ = (text, in_use);
    Ok(())
}

/// At most one program write to CLIPBOARD per 250 ms for the whole app,
/// newest wins, each copy kept beside its source console `K` and the copy
/// epoch at deferral (A7, A12).
pub(crate) struct RateWindow<K> {
    pending: Option<(K, String)>,
}

impl<K> Default for RateWindow<K> {
    fn default() -> Self {
        Self { pending: None }
    }
}

impl<K> RateWindow<K> {
    /// A copy from `source` at `now`: returned when it may be written now,
    /// else held until the window ends.
    pub(crate) fn offer(
        &mut self,
        now: Instant,
        source: K,
        text: String,
        epoch: u64,
    ) -> Option<(K, String)> {
        let _ = (now, epoch);
        Some((source, text))
    }

    /// The held copy once its window has ended, `None` before then, when
    /// nothing is held, or once `epoch` has moved since it was held.
    pub(crate) fn due(&mut self, now: Instant, epoch: u64) -> Option<(K, String)> {
        let _ = (now, epoch);
        self.pending.take()
    }

    /// When a held copy falls due, for `run()`'s one-shot timeout.
    pub(crate) fn deadline(&self) -> Option<Instant> {
        None
    }
}
