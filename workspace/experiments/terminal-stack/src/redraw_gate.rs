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
//! A streaming Unix reader can leave a burst for a pass already due within
//! one frame (see wait_ui). Repaints requested for any other
//! reason (resize, scrolling, selection, focus, blink) bypass the gate.
//!
//! Power saving mode holds painting as a whole to a share of the UI thread
//! (`POWER_SAVING_SHARE`). It is off by default; the Settings switch turns it
//! on (`set_power_saving`) and `CYPRESS_WORKSPACE_POWER_SAVING` forces it on.
//! While it is on each flush of the window is timed (`note_flush`), and output repaints wait
//! until the time painting has taken is paid back at that share. Where paints
//! are cheap (a desktop, one pane streaming on a slow board) this holds
//! nothing, and output paints at the display rate; where they are dear (many
//! panes streaming, a full-screen program redrawing every cell on a Raspberry
//! Pi) the frame rate falls smoothly with the cost instead of the painting
//! taking the whole core. Every pane with
//! output due is released in the same pass, so it paints in one flush. A
//! pane that has been quiet for `QUIET` paints its first change at once
//! whatever the budget says: an echo or a prompt next to a busy pane keeps
//! its latency, and what it costs is paid back by the busy panes.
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

/// The share of the UI thread that painting may take while power saving mode
/// is on (see the module comment): the share measured to bring the heavy rows
/// of the Raspberry Pi matrix under half a core (workspace/DEVELOPMENT.md,
/// "CPU bar"). `CYPRESS_WORKSPACE_POWER_SAVING_SHARE`, a number above 0 and
/// below 1, overrides it for measuring.
pub(crate) const POWER_SAVING_SHARE: f64 = 0.4;

/// Whether `CYPRESS_WORKSPACE_POWER_SAVING` forces power saving mode on: set,
/// and not empty, `0`, `false`, `off` or `no`.
pub(crate) fn power_saving_forced() -> bool {
    forced_by(std::env::var("CYPRESS_WORKSPACE_POWER_SAVING").ok().as_deref())
}

fn forced_by(value: Option<&str>) -> bool {
    value.is_some_and(|value| {
        !matches!(value.trim().to_ascii_lowercase().as_str(), "" | "0" | "false" | "off" | "no")
    })
}

fn configured_share(value: Option<&str>) -> f64 {
    value
        .and_then(|value| value.trim().parse::<f64>().ok())
        .filter(|share| *share > 0.0 && *share < 1.0)
        .unwrap_or(POWER_SAVING_SHARE)
}

/// Output may paint this much before the budget is paid back, so a paint
/// that costs a little more than usual does not cost a frame.
const BUDGET_SLACK: Duration = Duration::from_millis(4);

/// A pane quiet this long paints its next change at once, budget or not.
const QUIET: Duration = Duration::from_millis(50);

/// A flush shorter than this drew nothing worth counting.
const EMPTY_FLUSH: Duration = Duration::from_micros(100);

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
    /// The share of the UI thread painting may take: 1 while power saving
    /// mode is off (nothing is held, nothing is timed).
    share: f64,
    /// The share used while power saving mode is on.
    saving_share: f64,
    /// When the painting done so far is paid back at `share`.
    paid_at: Option<Instant>,
}

impl RedrawGate {
    pub(crate) fn new() -> Self {
        let interval = std::env::var("CYPRESS_WORKSPACE_REDRAW_MS")
            .ok()
            .and_then(|value| value.parse::<u64>().ok())
            .map_or(DEFAULT_INTERVAL, Duration::from_millis);
        let saving_share = configured_share(
            std::env::var("CYPRESS_WORKSPACE_POWER_SAVING_SHARE").ok().as_deref(),
        );
        let mut gate = Self { saving_share, ..Self::with_interval(interval) };
        gate.set_power_saving(power_saving_forced());
        gate
    }

    pub(crate) fn with_interval(interval: Duration) -> Self {
        Self {
            interval,
            last: HashMap::new(),
            pending: HashMap::new(),
            frame_since: None,
            frame_hold: false,
            share: 1.0,
            saving_share: POWER_SAVING_SHARE,
            paid_at: None,
        }
    }

    /// Turns power saving mode on or off, at once. Off drops the painting debt,
    /// so held output is released on the next pass and nothing is timed again.
    pub(crate) fn set_power_saving(&mut self, on: bool) {
        self.share = if on { self.saving_share } else { 1.0 };
        if !on {
            self.paid_at = None;
        }
    }

    /// A flush of the window started at `started` and took `took`: painting
    /// owes `took / share` of the UI thread's time from then (or from when
    /// the earlier painting is paid back, if later), at most
    /// `LONGEST_INTERVAL` ahead of the flush's end.
    pub(crate) fn note_flush(&mut self, started: Instant, took: Duration) {
        if took < EMPTY_FLUSH || self.share >= 1.0 {
            return;
        }
        let from = self.paid_at.map_or(started, |paid| paid.max(started));
        let owed = from + took.div_f64(self.share);
        self.paid_at = Some(owed.min(started + took + LONGEST_INTERVAL));
    }

    /// Whether flushes are to be timed: only in power saving mode.
    pub(crate) fn counts_flushes(&self) -> bool {
        self.share < 1.0
    }

    /// How long output must still wait for the painting budget.
    fn budget_wait(&self, now: Instant) -> Option<Duration> {
        self.paid_at
            .and_then(|paid| paid.checked_duration_since(now + BUDGET_SLACK))
            .filter(|wait| !wait.is_zero())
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

    /// Avoid adding another frame to a possible keyboard echo. This is a
    /// one-shot hint, never a timer. Respect compositor and power limits.
    pub(crate) fn after_key(&mut self, id: ConsoleId, now: Instant, sent: Instant) -> Verdict {
        if now.saturating_duration_since(sent) <= DEFAULT_INTERVAL
            && !self.frame_holds(now)
            && self.budget_wait(now).is_none()
        {
            self.painted(id, now);
            Verdict::Now
        } else {
            self.request(id, now)
        }
    }

    /// An output-driven change to `id`'s pane at `now`.
    pub(crate) fn request(&mut self, id: ConsoleId, now: Instant) -> Verdict {
        if self.frame_holds(now) {
            self.pending.insert(id, ());
            return Verdict::Frame;
        }
        let interval = self.interval_for(id);
        let elapsed = self
            .last
            .get(&id)
            .map_or(Duration::MAX, |last| now.saturating_duration_since(*last));
        // A trailing paint must clear both holds. Waking at the shorter
        // interval just schedules a second timeout for the remaining debt.
        let interval_wait = interval.saturating_sub(elapsed);
        if !interval_wait.is_zero() || elapsed < QUIET {
            let wait = interval_wait.max(self.budget_wait(now).unwrap_or_default());
            if !wait.is_zero() {
                self.pending.insert(id, ());
                return Verdict::Later(wait);
            }
        }
        self.last.insert(id, now);
        self.pending.remove(&id);
        Verdict::Now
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
        let budget = self.budget_wait(now);
        for &id in self.pending.keys() {
            // A pane held before it ever painted is due at once.
            let elapsed = self
                .last
                .get(&id)
                .map_or(Duration::MAX, |last| now.saturating_duration_since(*last));
            let interval = self.interval_for(id);
            let remaining = interval.saturating_sub(elapsed).max(budget.unwrap_or_default());
            if remaining.is_zero() {
                due.push(id);
            } else {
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
    fn painting_is_held_to_its_share_of_the_thread_and_a_quiet_pane_is_not() {
        let mut layout = Layout::default();
        let busy = layout.open_first().unwrap();
        let (quiet, _) = layout.split(busy, crate::pane_layout::Axis::Vertical).unwrap();
        let mut gate = RedrawGate::with_interval(Duration::from_millis(16));
        gate.set_power_saving(true);
        assert_eq!(gate.share, 0.4);
        let t0 = Instant::now();
        let ms = |n: u64| t0 + Duration::from_millis(n);
        // Cheap flushes never hold output: 6 ms of painting every 16 ms is
        // under the share.
        assert_eq!(gate.request(busy, t0), Verdict::Now);
        gate.note_flush(t0, Duration::from_millis(6));
        assert_eq!(gate.request(busy, ms(16)), Verdict::Now);
        // A 20 ms flush is paid back 50 ms after it started (less the slack).
        gate.note_flush(ms(16), Duration::from_millis(20));
        assert_eq!(gate.request(busy, ms(40)), Verdict::Later(Duration::from_millis(22)));
        let (due, wait) = gate.due(ms(50));
        assert!(due.is_empty());
        assert_eq!(wait, Some(Duration::from_millis(12)));
        // A pane quiet for a while paints its echo at once all the same.
        assert_eq!(gate.request(quiet, ms(50)), Verdict::Now);
        // Once paid back, the held pane is released.
        assert_eq!(gate.due(ms(62)).0, vec![busy]);
        // Flushes that draw nothing cost nothing, and a share of 1 holds nothing.
        gate.note_flush(ms(70), Duration::from_micros(50));
        assert_eq!(gate.budget_wait(ms(70)), None);
        gate.set_power_saving(false);
        gate.note_flush(ms(80), Duration::from_millis(500));
        assert_eq!(gate.budget_wait(ms(81)), None);
    }

    #[test]
    fn only_a_recent_echo_can_skip_an_interval_and_never_a_frame_hold_or_debt() {
        let id = Layout::default().open_first().unwrap();
        let mut gate = RedrawGate::with_interval(Duration::from_millis(16));
        let t0 = Instant::now();
        let ms = |n| t0 + Duration::from_millis(n);
        gate.painted(id, ms(20));
        assert_eq!(gate.after_key(id, ms(21), t0), Verdict::Later(Duration::from_millis(15)));
        assert_eq!(gate.after_key(id, ms(22), ms(21)), Verdict::Now);
        assert_eq!(gate.request(id, ms(23)), Verdict::Later(Duration::from_millis(15)));
        gate.set_frame_pending(true, ms(24));
        assert_eq!(gate.after_key(id, ms(24), ms(23)), Verdict::Frame);
        gate.set_frame_pending(false, ms(25));
        gate.set_power_saving(true);
        gate.note_flush(ms(25), Duration::from_millis(12));
        assert!(matches!(gate.after_key(id, ms(37), ms(36)), Verdict::Later(_)));
    }

    #[test]
    fn one_timeout_covers_the_interval_and_the_painting_debt() {
        let id = Layout::default().open_first().unwrap();
        let mut gate = RedrawGate::with_interval(Duration::from_millis(16));
        gate.set_power_saving(true);
        let t0 = Instant::now();
        let ms = |n| t0 + Duration::from_millis(n);
        assert_eq!(gate.request(id, t0), Verdict::Now);
        // 12 ms / 0.4 - 4 ms slack = 26 ms. At 16 ms nothing could paint.
        gate.note_flush(t0, Duration::from_millis(12));
        assert_eq!(gate.request(id, ms(13)), Verdict::Later(Duration::from_millis(13)));
        assert_eq!(gate.due(ms(14)), (vec![], Some(Duration::from_millis(12))));
        assert_eq!(gate.due(ms(26)), (vec![id], None));
        // A shorter debt cannot pull the next interval forward.
        // Debt still runs to 30 ms, so 6 ms / 0.4 added there is
        // paid at 45 ms (41 ms with slack), before the 42 ms paint.
        gate.note_flush(ms(26), Duration::from_millis(6));
        assert_eq!(gate.request(id, ms(34)), Verdict::Later(Duration::from_millis(8)));
        assert_eq!(gate.due(ms(42)), (vec![id], None));
    }

    #[test]
    fn power_saving_is_off_until_switched_on_and_costs_nothing_off() {
        let mut gate = RedrawGate::with_interval(Duration::from_millis(16));
        assert!(!gate.counts_flushes(), "off by default: flushes are not timed");
        gate.set_power_saving(true);
        assert!(gate.counts_flushes());
        let t0 = Instant::now();
        gate.note_flush(t0, Duration::from_millis(20));
        assert!(gate.budget_wait(t0 + Duration::from_millis(1)).is_some());
        // Switching off drops the debt at once.
        gate.set_power_saving(false);
        assert!(!gate.counts_flushes());
        assert_eq!(gate.budget_wait(t0 + Duration::from_millis(1)), None);
    }

    #[test]
    fn the_environment_forces_power_saving_on_and_the_share_can_be_overridden() {
        assert!(!forced_by(None));
        for off in ["", "0", "false", "OFF", " no "] {
            assert!(!forced_by(Some(off)), "{off:?}");
        }
        for on in ["1", "true", "on", "yes"] {
            assert!(forced_by(Some(on)), "{on:?}");
        }
        assert_eq!(configured_share(None), POWER_SAVING_SHARE);
        assert_eq!(configured_share(Some("0.3")), 0.3);
        for bad in ["1", "1.5", "0", "-1", "x"] {
            assert_eq!(configured_share(Some(bad)), POWER_SAVING_SHARE, "{bad}");
        }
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
