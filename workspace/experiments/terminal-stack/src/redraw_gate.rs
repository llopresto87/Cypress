//! Coalescing of output-driven repaints.
//!
//! Terminal output can arrive faster than a pane can be painted, and every
//! pass of the event loop that parses output used to request a repaint. A
//! flood therefore ran the loop back to back, painting after every 16 chunks.
//! The gate lets the first change after a quiet moment paint at once (typing
//! echo and prompts keep their latency) and holds later output-driven repaints
//! to one per interval per pane, with a single trailing repaint so the last
//! frame is never lost. The interval is 16 ms, or one and a half times what
//! painting the pane has been costing when that is longer (`note_paint`).
//! Parsing is not delayed: the terminal state is always current, only the
//! number of paints changes. Repaints requested for any other
//! reason (resize, scrolling, selection, focus, blink) bypass the gate.

use crate::pane_layout::ConsoleId;
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

/// 60 frames per second at most, per pane.
pub(crate) const DEFAULT_INTERVAL: Duration = Duration::from_millis(16);

/// The longest a held repaint waits, whatever painting costs.
const LONGEST_INTERVAL: Duration = Duration::from_millis(100);

thread_local! {
    /// What a paint of each pane has been costing (a moving average).
    static PAINT_COST: std::cell::RefCell<HashMap<ConsoleId, Duration>> =
        std::cell::RefCell::new(HashMap::new());
}

/// A paint of `id` took `took`. The gate keeps a pane's output-driven
/// repaints at least one and a half times that far apart, so painting takes
/// at most two thirds of the UI thread (input, parsing and the other panes
/// keep the rest), and a pane that paints slowly, a full-screen program on a slow board, is
/// held below the display rate instead of piling frames onto a compositor
/// that has not shown the last one: on Wayland a frame drawn while the
/// previous one is still pending is committed as a whole-window copy.
pub(crate) fn note_paint(id: ConsoleId, took: Duration) {
    PAINT_COST.with(|cost| {
        let mut cost = cost.borrow_mut();
        let average = cost.get(&id).map_or(took, |old| (*old * 7 + took * 3) / 10);
        cost.insert(id, average);
    });
}

fn paint_cost(id: ConsoleId) -> Duration {
    PAINT_COST.with(|cost| cost.borrow().get(&id).copied().unwrap_or_default())
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Verdict {
    /// Repaint now.
    Now,
    /// Held; a repaint is owed in this long.
    Later(Duration),
}

pub(crate) struct RedrawGate {
    interval: Duration,
    last: HashMap<ConsoleId, Instant>,
    pending: HashMap<ConsoleId, ()>,
}

impl RedrawGate {
    pub(crate) fn new() -> Self {
        let interval = std::env::var("CYPRESS_WORKSPACE_REDRAW_MS")
            .ok()
            .and_then(|value| value.parse::<u64>().ok())
            .map_or(DEFAULT_INTERVAL, Duration::from_millis);
        Self::with_interval(interval)
    }

    pub(crate) fn with_interval(interval: Duration) -> Self {
        Self {
            interval,
            last: HashMap::new(),
            pending: HashMap::new(),
        }
    }

    /// The interval for `id`: the configured one, or one and a half times what
    /// painting the pane costs when that is longer (see `note_paint`).
    fn interval_for(&self, id: ConsoleId) -> Duration {
        self.interval.max((paint_cost(id) * 3 / 2).min(LONGEST_INTERVAL))
    }

    /// An output-driven change to `id`'s pane at `now`.
    pub(crate) fn request(&mut self, id: ConsoleId, now: Instant) -> Verdict {
        let interval = self.interval_for(id);
        match self.last.get(&id) {
            Some(&last) if now.saturating_duration_since(last) < interval => {
                self.pending.insert(id, ());
                Verdict::Later(interval - now.saturating_duration_since(last))
            }
            _ => {
                self.last.insert(id, now);
                self.pending.remove(&id);
                Verdict::Now
            }
        }
    }

    /// A repaint of `id` happens for another reason: the interval restarts.
    pub(crate) fn painted(&mut self, id: ConsoleId, now: Instant) {
        self.last.insert(id, now);
        self.pending.remove(&id);
    }

    /// Panes whose held repaint is due at `now`, and how long until the next
    /// one still held (None when nothing is owed).
    pub(crate) fn due(&mut self, now: Instant) -> (Vec<ConsoleId>, Option<Duration>) {
        let mut due = Vec::new();
        let mut wait: Option<Duration> = None;
        for &id in self.pending.keys() {
            let last = self.last.get(&id).copied().unwrap_or(now);
            let elapsed = now.saturating_duration_since(last);
            let interval = self.interval_for(id);
            if elapsed >= interval {
                due.push(id);
            } else {
                let remaining = interval - elapsed;
                wait = Some(wait.map_or(remaining, |w| w.min(remaining)));
            }
        }
        for id in &due {
            self.pending.remove(id);
            self.last.insert(*id, now);
        }
        (due, wait)
    }

    pub(crate) fn forget(&mut self, id: ConsoleId) {
        self.last.remove(&id);
        self.pending.remove(&id);
        PAINT_COST.with(|cost| cost.borrow_mut().remove(&id));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pane_layout::Layout;

    #[test]
    fn first_change_paints_at_once_then_holds_to_the_interval() {
        let mut layout = Layout::default();
        let id = layout.open_first().unwrap();
        let mut gate = RedrawGate::with_interval(Duration::from_millis(16));
        let t0 = Instant::now();
        assert_eq!(gate.request(id, t0), Verdict::Now);
        let held = gate.request(id, t0 + Duration::from_millis(5));
        assert_eq!(held, Verdict::Later(Duration::from_millis(11)));
        // Many more changes inside the interval stay one owed repaint.
        for ms in 6..15 {
            assert!(matches!(
                gate.request(id, t0 + Duration::from_millis(ms)),
                Verdict::Later(_)
            ));
        }
        let (due, wait) = gate.due(t0 + Duration::from_millis(10));
        assert!(due.is_empty());
        assert_eq!(wait, Some(Duration::from_millis(6)));
        let (due, wait) = gate.due(t0 + Duration::from_millis(16));
        assert_eq!(due, vec![id]);
        assert_eq!(wait, None);
        // Nothing owed after the trailing repaint.
        assert!(gate.due(t0 + Duration::from_millis(40)).0.is_empty());
    }

    #[test]
    fn a_quiet_pane_paints_immediately_and_other_paints_restart_the_interval() {
        let mut layout = Layout::default();
        let id = layout.open_first().unwrap();
        let mut gate = RedrawGate::with_interval(Duration::from_millis(16));
        let t0 = Instant::now();
        assert_eq!(gate.request(id, t0), Verdict::Now);
        assert_eq!(gate.request(id, t0 + Duration::from_millis(100)), Verdict::Now);
        gate.painted(id, t0 + Duration::from_millis(110));
        assert!(matches!(
            gate.request(id, t0 + Duration::from_millis(112)),
            Verdict::Later(_)
        ));
        gate.forget(id);
        assert_eq!(gate.request(id, t0 + Duration::from_millis(113)), Verdict::Now);
    }

    #[test]
    fn a_pane_that_paints_slowly_is_held_to_one_and_a_half_times_its_paint_time() {
        let mut layout = Layout::default();
        let id = layout.open_first().unwrap();
        let mut gate = RedrawGate::with_interval(Duration::from_millis(16));
        note_paint(id, Duration::from_millis(20));
        let t0 = Instant::now();
        assert_eq!(gate.request(id, t0), Verdict::Now);
        assert_eq!(
            gate.request(id, t0 + Duration::from_millis(20)),
            Verdict::Later(Duration::from_millis(10))
        );
        assert!(gate.due(t0 + Duration::from_millis(25)).0.is_empty());
        assert_eq!(gate.due(t0 + Duration::from_millis(30)).0, vec![id]);
        // However slow, never more than the longest interval.
        note_paint(id, Duration::from_secs(5));
        note_paint(id, Duration::from_secs(5));
        assert_eq!(gate.interval_for(id), LONGEST_INTERVAL);
        gate.forget(id);
        assert_eq!(gate.interval_for(id), Duration::from_millis(16));
    }

    #[test]
    fn panes_are_gated_independently() {
        let mut layout = Layout::default();
        let first = layout.open_first().unwrap();
        let (second, _) = layout.split(first, crate::pane_layout::Axis::Vertical).unwrap();
        let mut gate = RedrawGate::with_interval(Duration::from_millis(16));
        let t0 = Instant::now();
        assert_eq!(gate.request(first, t0), Verdict::Now);
        assert_eq!(gate.request(second, t0 + Duration::from_millis(1)), Verdict::Now);
    }
}
