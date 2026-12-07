//! Xterm DECSET 1004 reporting state for one native PTY.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

#[derive(Default)]
pub(crate) struct Negotiation {
    // The low bit records the last observed mode. Toggling it also advances
    // the epoch so an earlier queued event cannot survive disable/re-enable.
    state: AtomicU64,
    overflow: AtomicBool,
}

impl Negotiation {
    pub(crate) fn update(&self, enabled: bool) {
        let state = self.state.load(Ordering::Acquire);
        if state & 1 != enabled as u64 {
            self.state.store(state.wrapping_add(1), Ordering::Release);
        }
    }

    pub(crate) fn current(&self) -> Option<u64> {
        let state = self.state.load(Ordering::Acquire);
        (state & 1 != 0).then_some(state)
    }

    pub(crate) fn note_overflow(&self) {
        self.overflow.store(true, Ordering::Release);
    }

    pub(crate) fn has_overflow(&self) -> bool {
        self.overflow.load(Ordering::Acquire)
    }

    pub(crate) fn take_overflow(&self) -> bool {
        self.overflow.swap(false, Ordering::AcqRel)
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Change {
    Gained,
    Lost,
}

impl Change {
    pub(crate) fn bytes(self) -> &'static [u8] {
        match self {
            Self::Gained => b"\x1b[I",
            Self::Lost => b"\x1b[O",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_and_renegotiated_focus_modes_retire_prior_reports() {
        let mode = Negotiation::default();
        assert_eq!(mode.current(), None);
        mode.update(true);
        let first = mode.current();
        mode.update(true);
        assert_eq!(mode.current(), first);
        mode.update(false);
        assert_eq!(mode.current(), None);
        mode.update(true);
        assert_ne!(mode.current(), first);
        assert_eq!(Change::Gained.bytes(), b"\x1b[I");
        assert_eq!(Change::Lost.bytes(), b"\x1b[O");
    }
}
