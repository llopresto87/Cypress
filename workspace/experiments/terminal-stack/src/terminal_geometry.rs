//! Geometry shared by the pane grid, Alacritty and the operating-system PTY.

use portable_pty::PtySize;
use std::time::{Duration, Instant};

pub(crate) const CELL_WIDTH: i32 = 9;
pub(crate) const CELL_HEIGHT: i32 = 17;
/// The pane chrome around the terminal viewport. Derived from the pane header
/// module, the one home of the header height and the viewport offsets.
pub(crate) const FRAME_HORIZONTAL: i32 = 2 * crate::dynamic_panes::pane_header::VIEWPORT_INSET_X;
/// Follows the header bar's height in effect (Settings, Terminal bar height).
pub(crate) fn frame_vertical() -> i32 {
    crate::dynamic_panes::pane_header::viewport_top()
        + crate::dynamic_panes::pane_header::VIEWPORT_BOTTOM
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct TextSize(u8);

impl TextSize {
    pub(crate) const DEFAULT: Self = Self(14);

    pub(crate) fn from_points(points: u8) -> Option<Self> {
        matches!(points, 12 | 14 | 16 | 18 | 20).then_some(Self(points))
    }

    pub(crate) fn points(self) -> i32 {
        i32::from(self.0)
    }

    pub(crate) fn step(self, direction: i8) -> Option<Self> {
        let points = i16::from(self.0) + i16::from(direction) * 2;
        u8::try_from(points).ok().and_then(Self::from_points)
    }

    pub(crate) fn cell_width(self) -> i32 {
        (self.points() * CELL_WIDTH + 7) / 14
    }

    pub(crate) fn cell_height(self) -> i32 {
        (self.points() * CELL_HEIGHT + 7) / 14
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct TerminalSize {
    pub(crate) cols: u16,
    pub(crate) rows: u16,
    pub(crate) text: TextSize,
}

impl TerminalSize {
    pub(crate) const DEFAULT: Self = Self {
        cols: 80,
        rows: 24,
        text: TextSize::DEFAULT,
    };

    pub(crate) fn pane_dimensions(cols: i32, rows: i32, text: TextSize) -> (i32, i32) {
        (
            cols * text.cell_width() + FRAME_HORIZONTAL,
            rows * text.cell_height() + frame_vertical(),
        )
    }

    pub(crate) fn for_pane(width: i32, height: i32) -> Self {
        Self::for_text(width, height, TextSize::DEFAULT)
    }

    pub(crate) fn for_text(width: i32, height: i32, text: TextSize) -> Self {
        Self {
            cols: (width.saturating_sub(FRAME_HORIZONTAL) / text.cell_width()).clamp(2, 500) as u16,
            rows: (height.saturating_sub(frame_vertical()) / text.cell_height()).clamp(2, 300) as u16,
            text,
        }
    }

    pub(crate) fn new(cols: u16, rows: u16) -> Self {
        Self {
            cols: cols.clamp(2, 500),
            rows: rows.clamp(2, 300),
            text: TextSize::DEFAULT,
        }
    }

    pub(crate) fn pty(self) -> PtySize {
        PtySize {
            rows: self.rows,
            cols: self.cols,
            // Unix winsize's pixel fields describe the whole text grid. FLTK
            // lays out the grid in logical pixels, excluding gutters and header.
            pixel_width: self.cols * self.text.cell_width() as u16,
            pixel_height: self.rows * self.text.cell_height() as u16,
        }
    }
}

const RETRY_DELAYS: [Duration; 3] = [
    Duration::from_millis(50),
    Duration::from_millis(150),
    Duration::from_millis(500),
];

pub(crate) struct ResizeState {
    pub(crate) actual: TerminalSize,
    requested: TerminalSize,
    failures: usize,
    pub(crate) retry_at: Option<Instant>,
    pub(crate) error: Option<String>,
}

impl ResizeState {
    pub(crate) fn new(actual: TerminalSize) -> Self {
        Self {
            actual,
            requested: actual,
            failures: 0,
            retry_at: None,
            error: None,
        }
    }

    pub(crate) fn can_retry(&self) -> bool {
        self.failures > RETRY_DELAYS.len() && self.error.is_some()
    }

    pub(crate) fn request_retry(&mut self, now: Instant) -> bool {
        if !self.can_retry() {
            return false;
        }
        self.failures = 0;
        self.retry_at = Some(now);
        true
    }

    pub(crate) fn update(
        &mut self,
        size: TerminalSize,
        now: Instant,
        apply: impl FnOnce(PtySize) -> Result<(), String>,
    ) -> bool {
        if self.requested != size {
            self.requested = size;
            self.failures = 0;
            self.retry_at = None;
        }
        if size == self.actual {
            return self.error.take().is_some();
        }
        if self.failures > RETRY_DELAYS.len() || self.retry_at.is_some_and(|retry| now < retry) {
            return false;
        }
        match apply(size.pty()) {
            Ok(()) => *self = Self::new(size),
            Err(error) => {
                self.retry_at = RETRY_DELAYS.get(self.failures).map(|delay| now + *delay);
                self.failures += 1;
                self.error = Some(format!(
                    "PTY resize to {}×{} at {} pt failed. Using {}×{} at {} pt. {error}",
                    size.cols,
                    size.rows,
                    size.text.points(),
                    self.actual.cols,
                    self.actual.rows,
                    self.actual.text.points(),
                ));
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_text_size_updates_logical_pty_pixels() {
        let larger = TextSize::DEFAULT.step(1).unwrap();
        assert_eq!(larger.points(), 16);
        assert_eq!(larger.step(-1), Some(TextSize::DEFAULT));
        assert!(TextSize::from_points(13).is_none());
        assert_eq!(TextSize::from_points(20).unwrap().step(1), None);

        let default_size = TerminalSize::for_pane(361, 381);
        let larger_size = TerminalSize::for_text(361, 381, larger);
        assert!(larger_size.rows < default_size.rows && larger_size.cols < default_size.cols);
        assert_eq!(
            larger_size.pty().pixel_width,
            larger_size.cols * larger.cell_width() as u16,
        );
        let mut resize = ResizeState::new(default_size);
        assert!(resize.update(larger_size, Instant::now(), |_| Err("injected".into())));
        assert_eq!(resize.actual, default_size);
    }

    #[test]
    fn pane_geometry_excludes_chrome_and_populates_logical_grid_pixels() {
        // 20 rows of 17 px plus the pane chrome (header and margins) and one spare pixel.
        let width = 38 * TextSize::DEFAULT.cell_width() + FRAME_HORIZONTAL + 1;
        let size = TerminalSize::for_pane(width, 20 * 17 + frame_vertical() + 1);
        assert_eq!(size, TerminalSize::new(38, 20));
        assert_eq!(
            size.pty(),
            PtySize {
                cols: 38,
                rows: 20,
                pixel_width: 342,
                pixel_height: 340
            }
        );
        assert_eq!(TerminalSize::for_pane(-3, 0), TerminalSize::new(2, 2));
        assert_eq!(
            TerminalSize::for_pane(i32::MAX, i32::MAX),
            TerminalSize::new(500, 300)
        );
    }

    #[test]
    fn the_reported_grid_never_exceeds_the_pixels_the_pane_draws() {
        // The renderer draws `cols * cell_width` pixels inside the viewport
        // `width - FRAME_HORIZONTAL`. If cols ever rounded up, the program would
        // draw past the clip and its right edge would be cut off.
        for points in [12, 14, 16, 18, 20] {
            let text = TextSize::from_points(points).unwrap();
            let cell = text.cell_width();
            let cell_h = text.cell_height();
            for width in 0..2200 {
                let size = TerminalSize::for_text(width, 900, text);
                let viewport = (width - FRAME_HORIZONTAL).max(0);
                if (3..500).contains(&size.cols) {
                    assert!(i32::from(size.cols) * cell <= viewport, "{points} pt, {width} px");
                    assert!(viewport < (i32::from(size.cols) + 1) * cell, "{points} pt, {width} px");
                }
            }
            for height in 0..1200 {
                let size = TerminalSize::for_text(1200, height, text);
                let viewport = (height - frame_vertical()).max(0);
                if (3..300).contains(&size.rows) {
                    assert!(i32::from(size.rows) * cell_h <= viewport, "{points} pt, {height} px");
                    assert!(viewport < (i32::from(size.rows) + 1) * cell_h, "{points} pt, {height} px");
                }
            }
        }
    }

    #[test]
    fn pane_dimensions_and_for_text_are_inverse_at_every_text_size_and_boundary() {
        for points in [12, 14, 16, 18, 20] {
            let text = TextSize::from_points(points).unwrap();
            for (cols, rows) in [(2, 2), (16, 4), (80, 24), (119, 39), (157, 44)] {
                let (w, h) = TerminalSize::pane_dimensions(cols, rows, text);
                let exact = TerminalSize::for_text(w, h, text);
                assert_eq!((i32::from(exact.cols), i32::from(exact.rows)), (cols, rows));
                // One pixel short of the exact pane drops a column and a row; a
                // pixel less than a whole cell more adds none.
                let short = TerminalSize::for_text(w - 1, h - 1, text);
                assert_eq!(
                    (i32::from(short.cols), i32::from(short.rows)),
                    ((cols - 1).max(2), (rows - 1).max(2))
                );
                let spare = TerminalSize::for_text(
                    w + text.cell_width() - 1,
                    h + text.cell_height() - 1,
                    text,
                );
                assert_eq!(spare, exact);
            }
        }
    }

    #[test]
    fn a_layout_that_settles_after_a_change_commits_the_final_pane_width() {
        // A sidebar toggle, an inspector dock and a split each move the pane in
        // several steps. Whatever the intermediate widths, and even if the first
        // TIOCSWINSZ fails, the size the PTY ends on comes from the last width.
        let text = TextSize::DEFAULT;
        let mut state = ResizeState::new(TerminalSize::for_text(1086, 719, text));
        let mut applied = Vec::new();
        let mut now = Instant::now();
        let widths = [1086, 840, 399, 1086 - 180 + 66, 700];
        for (index, width) in widths.into_iter().enumerate() {
            let want = TerminalSize::for_text(width, 719, text);
            let fail_first = index == 1;
            state.update(want, now, |pty| {
                if fail_first {
                    Err("injected".into())
                } else {
                    applied.push(pty);
                    Ok(())
                }
            });
            now += Duration::from_millis(1);
        }
        let last = TerminalSize::for_text(700, 719, text);
        assert_eq!(state.actual, last);
        assert_eq!(applied.last().copied(), Some(last.pty()));
        assert!(state.error.is_none() && state.retry_at.is_none());
    }

    #[test]
    fn retries_are_delayed_bounded_and_do_not_commit_failed_geometry() {
        let initial = TerminalSize::DEFAULT;
        let target = TerminalSize::new(100, 30);
        let mut state = ResizeState::new(initial);
        let mut now = Instant::now();
        for delay in RETRY_DELAYS {
            assert!(state.update(target, now, |_| Err("injected TIOCSWINSZ error".into())));
            assert_eq!(state.actual, initial);
            assert!(state.error.as_deref().unwrap().contains("100×30"));
            let retry = now + delay;
            assert_eq!(state.retry_at, Some(retry));
            assert!(!state.update(target, now, |_| panic!("retry before deadline")));
            now = retry;
        }
        assert!(state.update(target, now, |_| Err("persistent error".into())));
        assert_eq!(state.retry_at, None);
        assert!(
            !state.update(target, now + Duration::from_secs(30), |_| panic!(
                "retry budget reset"
            ))
        );
        assert!(state.update(initial, now, |_| panic!(
            "reverting to actual needs no ioctl"
        )));
        assert!(state.error.is_none());
        let next = TerminalSize::new(90, 29);
        assert!(state.update(next, now, |requested| {
            assert_eq!(requested, next.pty());
            Ok(())
        }));
        assert_eq!(state.actual, next);
    }

    #[test]
    fn successful_delayed_retry_clears_the_diagnostic() {
        let mut state = ResizeState::new(TerminalSize::DEFAULT);
        let next = TerminalSize::new(10, 10);
        let now = Instant::now();
        assert!(state.update(next, now, |_| Err("transient error".into())));
        assert!(state.update(next, now + RETRY_DELAYS[0], |_| Ok(())));
        assert_eq!(state.actual, next);
        assert!(state.error.is_none());
        assert_eq!(state.retry_at, None);
    }
}
