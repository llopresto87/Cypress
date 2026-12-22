//! Work-area placement: which panels are shown, and how wide.
//!
//! Moved out of `dynamic_panes.rs` without behaviour change. The breakpoints
//! themselves live with the panels (`inspector::Inspector::placement`,
//! `reader::Reader::occupies_work_area`); this module holds the decisions that
//! combine them.
use super::*;

/// What the work row shows for one layout pass.
pub(super) struct Presentation {
    pub(super) inspector_full: bool,
    pub(super) reader_visible: bool,
    pub(super) reader_full: bool,
}

pub(super) fn presentation(
    inspector_placement: inspector::Placement,
    reviewing: bool,
    reader: Option<&reader::Reader>,
    window_width: i32,
) -> Presentation {
    let inspector_full = inspector_placement == inspector::Placement::WorkArea;
    let reader_visible =
        !reviewing && !inspector_full && reader.is_some_and(reader::Reader::panel_visible);
    let reader_full = reader_visible
        && reader.is_some_and(|reader| reader.occupies_work_area(window_width));
    Presentation {
        inspector_full,
        reader_visible,
        reader_full,
    }
}

/// Width given to the reader panel in the work row (0 when it fills the row).
/// It is the user's dragged width, kept between the minimum and half the window.
pub(super) fn reader_width(
    reader_full: bool,
    reader: Option<&reader::Reader>,
    window_width: i32,
) -> i32 {
    if reader_full {
        0
    } else {
        reader.map_or(reader::SIDE_WIDTH, |reader| reader.width_for(window_width))
    }
}

/// Space FLTK's `Flex` leaves between two shown children of the window's
/// column (top bar, work row, status bar): the work row sits 5 px below the top
/// bar and ends 5 px above the status bar. The work row itself (sidebar, console
/// host, inspector) has no gap, so the host starts at the sidebar's edge and the
/// inspector's edge line is flush with its panel. Measured on a running window;
/// see the test below.
pub(super) const WORK_GAP: i32 = 5;

/// The console host's size for a window of the given size, with the sidebar
/// column and the two bars around it. It is what a console started now keeps
/// once the launch form closes, so a new PTY opens at the size it will have.
pub(super) fn host_size(window: (i32, i32), sidebar_width: i32) -> (i32, i32) {
    (
        window.0 - sidebar_width,
        window.1 - top_bar::TOP_BAR_HEIGHT - status_bar::STATUS_BAR_HEIGHT - 2 * WORK_GAP,
    )
}

pub(super) fn launch_bounds(
    window: &Window,
    inspector: Option<&inspector::Inspector>,
    sidebar_width: i32,
) -> Bounds {
    let mut bounds = Bounds::of(window);
    // The left sidebar (or its rail), the top bar, the status bar and the gaps
    // between them are always present around the consoles.
    (bounds.w, bounds.h) = host_size((window.w(), window.h()), sidebar_width);
    // At launch the old reader closes. The sidebar's drill-in page sits over the
    // sidebar and the terminals' edge and reserves no width, so an embedded
    // inspector takes none off the grid.
    if inspector.is_some_and(|inspector| {
        !inspector.is_embedded()
            && inspector.placement(window.w()) == inspector::Placement::Sidebar
    }) {
        bounds.w -= inspector::SIDEBAR_WIDTH;
    }
    bounds
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terminal_geometry::FRAME_HORIZONTAL;

    #[test]
    fn host_size_matches_the_measured_window_layout() {
        // A 1337 x 811 window with the 246 px sidebar had its console host at
        // 1086 x 719 (x 251, y 57, ending 35 px above the window's bottom edge);
        // a 1440 x 900 window had 1189 x 808. The 34 px status bar (it was 30)
        // takes 4 px of that height, the 58 px top bar (it was 52) another 6,
        // and the work row's own gap is gone, which gives its 5 px to the width.
        assert_eq!(host_size((1337, 811), 246), (1091, 709));
        assert_eq!(host_size((1440, 900), 246), (1194, 798));
    }

    #[test]
    fn the_grid_a_pane_reports_never_outgrows_the_pane_for_any_window_sidebar_or_split() {
        // A program redraws to the PTY's column count; if that ever exceeded what
        // the pane draws, its right edge would run past the window. Whatever the
        // window, the sidebar (a rail up to a dragged width), the text size and
        // the number of equal panes the host is split into, the grid fits the
        // pane inside the frame, and one more column would not.
        for points in [12, 14, 16, 18, 20] {
            let text = crate::terminal_geometry::TextSize::from_points(points).unwrap();
            for window_w in (500..=2600).step_by(37) {
                for sidebar in [64, 200, 246, 280, 333, 481] {
                    let (host_w, host_h) = host_size((window_w, 900), sidebar);
                    for panes in 1..=6 {
                        let pane_w = host_w / panes;
                        let size = TerminalSize::for_text(pane_w, host_h, text);
                        let inner = pane_w - FRAME_HORIZONTAL;
                        let cols = i32::from(size.cols);
                        if (3..500).contains(&cols) {
                            assert!(
                                cols * text.cell_width() <= inner
                                    && inner < (cols + 1) * text.cell_width(),
                                "{points} pt, window {window_w}, sidebar {sidebar}, {panes} panes"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_old_launch_height_overstated_the_host_by_two_rows() {
        // The constants the toolbar and footer rows used to occupy (38 + 32)
        // gave 741 px where the host has 719, so a console opened with 41 rows
        // and settled at 39.
        let text = TextSize::DEFAULT;
        let stale = TerminalSize::for_text(1337 - 246, 811 - 70, text);
        let (w, h) = host_size((1337, 811), 246);
        let settled = TerminalSize::for_text(w, h, text);
        assert!(stale.rows > settled.rows, "{} vs {}", stale.rows, settled.rows);
    }

    #[test]
    #[ignore = "requires a display; run by the parent test in a child process"]
    fn flex_places_the_host_where_host_size_says() {
        const CHILD: &str = "CYPRESS_WORK_AREA_FLEX_CHILD";
        if std::env::var_os(CHILD).is_none() {
            let output = std::process::Command::new(std::env::current_exe().expect("test exe"))
                .args([
                    "--ignored",
                    "--exact",
                    "dynamic_panes::work_area::tests::flex_places_the_host_where_host_size_says",
                    "--nocapture",
                    "--test-threads=1",
                ])
                .env(CHILD, "1")
                .output()
                .expect("run the layout child");
            let log = String::from_utf8_lossy(&output.stderr);
            assert!(output.status.success(), "layout child failed:\n{log}");
            assert!(log.contains("work-area-flex-ok"), "layout child did not finish:\n{log}");
            return;
        }
        let _app = app::App::default();
        for (width, height, sidebar) in [(1337, 811, 246), (1100, 700, 246), (1440, 900, 66)] {
            let mut window = Window::new(0, 0, width, height, "Work area");
            let mut root = Flex::default_fill().column();
            let mut outer = Flex::default().column();
            let mut top = Frame::default();
            outer.fixed(&top, top_bar::TOP_BAR_HEIGHT);
            let mut work = Flex::default().row();
            work.set_pad(0);
            let mut side = Frame::default();
            work.fixed(&side, sidebar);
            let host = Frame::default();
            work.end();
            outer.end();
            let mut status = Frame::default();
            root.fixed(&status, status_bar::STATUS_BAR_HEIGHT);
            root.end();
            window.end();
            window.show();
            root.layout();
            let (w, h) = host_size((width, height), sidebar);
            assert_eq!(
                (host.x(), host.y(), host.w(), host.h()),
                (sidebar, top_bar::TOP_BAR_HEIGHT + WORK_GAP, w, h),
                "window {width}x{height}, sidebar {sidebar}"
            );
            // The grid the host gives a console fits its viewport, so the
            // last column ends inside the clip rectangle the renderer pushes.
            for points in [12, 14, 16, 18, 20] {
                let text = TextSize::from_points(points).unwrap();
                let size = TerminalSize::for_text(host.w(), host.h(), text);
                let clip_right =
                    host.x() + pane_header::VIEWPORT_INSET_X + host.w() - FRAME_HORIZONTAL;
                let right = host.x()
                    + pane_header::VIEWPORT_INSET_X
                    + i32::from(size.cols) * text.cell_width();
                assert!(right <= clip_right, "{points} pt overflows the clip");
                assert!(right > clip_right - text.cell_width(), "{points} pt drops a column");
            }
            top.hide();
            side.hide();
            status.hide();
            window.hide();
        }
        eprintln!("work-area-flex-ok");
    }
}
