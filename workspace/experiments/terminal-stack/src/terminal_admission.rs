//! Capacity held until a registered PTY's owned resources finish.

use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    Arc,
};

pub(crate) const CAPACITY_NOTICE: &str =
    "Terminal capacity reached. Wait for cleanup or stop a running terminal.";
pub(crate) const QUARANTINE_NOTICE: &str =
    "A terminal child could not be confirmed stopped. Its launch slot remains reserved.";
pub(crate) const QUARANTINED_CAPACITY_NOTICE: &str =
    "Terminal capacity reached. Unconfirmed child cleanup occupies a launch slot.";

#[derive(Default)]
struct Usage {
    outstanding: AtomicUsize,
    quarantined: AtomicUsize,
}

pub(crate) struct Budget {
    capacity: usize,
    usage: Arc<Usage>,
}

impl Budget {
    pub(crate) fn new(capacity: usize) -> Self {
        Self {
            capacity,
            usage: Arc::default(),
        }
    }

    pub(crate) fn reserve(&self) -> Result<Lease, &'static str> {
        self.usage
            .outstanding
            .try_update(Ordering::AcqRel, Ordering::Acquire, |used| {
                (used < self.capacity).then_some(used + 1)
            })
            .map_err(|_| {
                if self.has_quarantined_slot() {
                    QUARANTINED_CAPACITY_NOTICE
                } else {
                    CAPACITY_NOTICE
                }
            })?;
        Ok(Lease {
            slot: Arc::new(Slot {
                usage: self.usage.clone(),
                quarantined: AtomicBool::new(false),
            }),
        })
    }

    pub(crate) fn has_quarantined_slot(&self) -> bool {
        self.usage.quarantined.load(Ordering::Acquire) != 0
    }
}

#[derive(Clone)]
pub(crate) struct Lease {
    slot: Arc<Slot>,
}

impl Lease {
    pub(crate) fn quarantine(&self) {
        if !self.slot.quarantined.swap(true, Ordering::AcqRel) {
            self.slot.usage.quarantined.fetch_add(1, Ordering::Release);
        }
    }
}

struct Slot {
    usage: Arc<Usage>,
    quarantined: AtomicBool,
}

impl Drop for Slot {
    fn drop(&mut self) {
        if !self.quarantined.load(Ordering::Acquire) {
            self.usage.outstanding.fetch_sub(1, Ordering::AcqRel);
        }
    }
}
