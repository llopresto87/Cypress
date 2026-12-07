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

/// Width given to the inspector panel in the work row (0 when it fills the row).
pub(super) fn inspector_width(inspector_full: bool) -> i32 {
    if inspector_full {
        0
    } else {
        inspector::SIDEBAR_WIDTH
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

pub(super) fn launch_bounds(
    window: &Window,
    inspector: Option<&inspector::Inspector>,
    sidebar_width: i32,
) -> Bounds {
    let mut bounds = Bounds::of(window);
    // The left sidebar (or its rail) is always present beside the consoles.
    bounds.w -= sidebar_width;
    // At launch the old reader closes and the lifecycle row is visible.
    // The compact inspector overlay can hide the grid, but it does not reserve
    // width once the console is shown.
    if inspector
        .is_some_and(|inspector| inspector.placement(window.w()) == inspector::Placement::Sidebar)
    {
        bounds.w -= inspector::SIDEBAR_WIDTH;
    }
    bounds.h -= TOOLBAR_HEIGHT + LIFECYCLE_HEIGHT;
    bounds
}
