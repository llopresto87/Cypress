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
//!
//! On Wayland output repaints also wait while the window's last frame is
//! still with the compositor (`frame_pending`): FLTK commits a frame and asks
//! for a frame callback, and a window drawn before the callback arrives is not
//! shown any sooner, but committed whole when it does (a copy of the entire
//! window and full damage for the compositor) instead of the damaged
//! rectangles. Held repaints are released on the pass that the callback wakes,
//! so every pane with new output is painted in one flush and one commit, at
//! the compositor's pace (library-corpus/platform/fltk-wayland-driver.md,
//! "Throttling"; crates/fltk.md).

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
    /// Held until the window's last frame is done (the frame callback wakes
    /// the loop; no timer is needed).
    Frame,
}

pub(crate) struct RedrawGate {
    interval: Duration,
    last: HashMap<ConsoleId, Instant>,
    pending: HashMap<ConsoleId, ()>,
    /// Since when output has waited for the window's frame.
    frame_since: Option<Instant>,
    /// Output waits for the frame on this pass.
    frame_hold: bool,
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
            frame_since: None,
            frame_hold: false,
        }
    }

    /// Whether the window's last frame is still with the compositor, read on
    /// each pass of the loop before `due`. Output waits for the frame, but
    /// never longer than `LONGEST_INTERVAL` at a time: a compositor that stops
    /// answering (as one may for a hidden window), or a frame kept pending by
    /// other drawing, gets one pass of the drawing FLTK would have done without
    /// the wait, and the wait starts again.
    pub(crate) fn set_frame_pending(&mut self, pending: bool, now: Instant) {
        self.frame_hold = match self.frame_since {
            _ if !pending => {
                self.frame_since = None;
                false
            }
            Some(since) if now.saturating_duration_since(since) >= LONGEST_INTERVAL => {
                self.frame_since = Some(now);
                false
            }
            Some(_) => true,
            None => {
                self.frame_since = Some(now);
                true
            }
        };
    }

    fn frame_holds(&self, _now: Instant) -> bool {
        self.frame_hold
    }

    /// The interval for `id`: the configured one, or one and a half times what
    /// painting the pane costs when that is longer (see `note_paint`).
    fn interval_for(&self, id: ConsoleId) -> Duration {
        self.interval.max((paint_cost(id) * 3 / 2).min(LONGEST_INTERVAL))
    }

    /// An output-driven change to `id`'s pane at `now`.
    pub(crate) fn request(&mut self, id: ConsoleId, now: Instant) -> Verdict {
        if self.frame_holds(now) {
            self.pending.insert(id, ());
            return Verdict::Frame;
        }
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
        if self.frame_holds(now) {
            return (Vec::new(), None);
        }
        let mut due = Vec::new();
        let mut wait: Option<Duration> = None;
        for &id in self.pending.keys() {
            // A pane held before it ever painted is due at once.
            let elapsed = self
                .last
                .get(&id)
                .map_or(Duration::MAX, |last| now.saturating_duration_since(*last));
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

/// Whether `window`'s last frame is still with the compositor: on Wayland,
/// FLTK's `wld_window::frame_cb` is set from a commit until the compositor's
/// frame callback. Always false elsewhere, and false whenever the record
/// does not look like the one in the pinned FLTK (its first field is the
/// window itself), so a changed layout turns the wait off instead of
/// misreading it.
pub(crate) fn frame_pending(window: &impl fltk::prelude::WindowExt) -> bool {
    #[cfg(target_os = "linux")]
    {
        use fltk::prelude::{WidgetExt, WindowExt};
        use std::ffi::c_void;
        extern "C" {
            fn Fl_using_wayland() -> std::os::raw::c_int;
            fn Fl_Window_raw_handle(window: *const c_void) -> *mut c_void;
        }
        /// The head of FLTK 1.4's `struct wld_window` (Fl_Wayland_Window_Driver.H).
        #[repr(C)]
        struct WldWindowHead {
            fl_win: *const c_void,
            outputs: [*const c_void; 2],
            wl_surface: *const c_void,
            frame_cb: *const c_void,
        }
        if !window.shown() || unsafe { Fl_using_wayland() } == 0 {
            return false;
        }
        let widget = window.as_widget_ptr() as *const c_void;
        // SAFETY: FLTK's own fl_xid() of a shown window: on Wayland its
        // `wld_window`, owned by FLTK for as long as the window is shown, and
        // read here on the UI thread only.
        let head = unsafe { Fl_Window_raw_handle(widget) } as *const WldWindowHead;
        if head.is_null() {
            return false;
        }
        let head = unsafe { &*head };
        head.fl_win == widget && !head.frame_cb.is_null()
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = window;
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pane_layout::Layout;

    #[test]
    fn output_waits_for_the_frame_but_not_forever() {
        let mut layout = Layout::default();
        let id = layout.open_first().unwrap();
        let mut gate = RedrawGate::with_interval(Duration::from_millis(16));
        let t0 = Instant::now();
        // A quiet pane with no frame pending paints at once.
        gate.set_frame_pending(false, t0);
        assert_eq!(gate.request(id, t0), Verdict::Now);
        // The frame is with the compositor: later output waits for it, and
        // nothing comes due on a timer meanwhile.
        gate.set_frame_pending(true, t0 + Duration::from_millis(20));
        assert_eq!(gate.request(id, t0 + Duration::from_millis(21)), Verdict::Frame);
        assert_eq!(gate.due(t0 + Duration::from_millis(30)), (Vec::new(), None));
        // The frame callback's pass releases it.
        gate.set_frame_pending(false, t0 + Duration::from_millis(33));
        assert_eq!(gate.due(t0 + Duration::from_millis(33)).0, vec![id]);
        // A frame that never completes holds output at most LONGEST_INTERVAL
        // at a time: one pass paints, then the wait starts again.
        gate.set_frame_pending(true, t0 + Duration::from_millis(40));
        assert_eq!(gate.request(id, t0 + Duration::from_millis(60)), Verdict::Frame);
        gate.set_frame_pending(true, t0 + Duration::from_millis(139));
        assert_eq!(gate.due(t0 + Duration::from_millis(139)), (Vec::new(), None));
        gate.set_frame_pending(true, t0 + Duration::from_millis(140));
        assert_eq!(gate.due(t0 + Duration::from_millis(140)).0, vec![id]);
        gate.set_frame_pending(true, t0 + Duration::from_millis(160));
        assert_eq!(gate.request(id, t0 + Duration::from_millis(160)), Verdict::Frame);
    }

    #[test]
    fn output_held_for_a_frame_before_any_paint_is_released_by_the_next_pass() {
        let mut layout = Layout::default();
        let id = layout.open_first().unwrap();
        let mut gate = RedrawGate::with_interval(Duration::from_millis(16));
        let t0 = Instant::now();
        gate.set_frame_pending(true, t0);
        assert_eq!(gate.request(id, t0), Verdict::Frame);
        gate.set_frame_pending(false, t0 + Duration::from_millis(5));
        assert_eq!(gate.due(t0 + Duration::from_millis(5)), (vec![id], None));
        assert_eq!(gate.due(t0 + Duration::from_millis(40)), (Vec::new(), None));
    }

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
