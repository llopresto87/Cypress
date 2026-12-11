//! Interface icons for the redesigned chrome.
//!
//! Every icon is a handful of stroked paths on FLTK-friendly 24-unit grid, in the
//! same style as the visual reference (stroke 1.6, round caps and joins, drawn at
//! 20 px in the mockups). Thirty-one come from the reference's own geometry; the
//! gear, the warning triangle and the two batteries are drawn here. No icon pack is used, so there is
//! no third-party licence involved.
//!
//! FLTK's built-in SVG support rasterises them (no new dependency). An icon is
//! assembled with the requested colour substituted into the stroke, rasterised
//! once per (icon, size, colour) and kept in a small bounded cache; a theme or
//! size change simply asks for a different key. Everything here runs on the UI
//! thread, like all FLTK drawing.
//!
//! Consumed by the chrome phases that follow; nothing in the app draws them yet.
#![allow(dead_code)]

use crate::theme::Rgb;
use fltk::{image::SvgImage, prelude::*};
use std::{cell::RefCell, collections::HashMap};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Icon {
    Home,
    Development,
    Specification,
    Decisions,
    Design,
    Verification,
    KnowledgeGraph,
    Architecture,
    Runbooks,
    Sessions,
    Folder,
    /// An arrow leaving a box: open outside the app.
    External,
    /// A ribbon: the Bookmarks list.
    Bookmark,
    ChevronDown,
    ChevronRight,
    Search,
    Sun,
    /// A circle with its right half filled: the High contrast theme.
    Contrast,
    /// Left panel with a chevron pointing out: collapse the left sidebar.
    SidebarLeftCollapse,
    /// Left panel with a chevron pointing in: expand the left sidebar.
    SidebarLeftExpand,
    /// Right panel toggle.
    SidebarRight,
    /// The document inspector's own panel toggle (right panel with a chevron).
    InspectorToggle,
    Zoom,
    Close,
    Branch,
    Plus,
    /// A pane split control (two panes).
    Split,
    SplitRight,
    SplitBelow,
    Check,
    ExternalLink,
    Copy,
    Terminal,
    Document,
    Pin,
    /// The pin with its head filled: a pinned row.
    PinFilled,
    /// A horizontal bar: smaller (the text-size control).
    Minus,
    More,
    Gear,
    Warning,
    /// A circular arrow: reload.
    Refresh,
    ChevronLeft,
    /// Two chevrons pointing left: the previous table.
    ChevronsLeft,
    /// Two chevrons pointing right: the next table.
    ChevronsRight,
    /// A bar resting on the bottom edge: minimize a terminal to the dock.
    Minimize,
    /// A battery outline: battery saving, off.
    Battery,
    /// The battery with a lightning bolt inside: battery saving, on.
    BatterySaving,
}

impl Icon {
    pub(crate) const ALL: [Icon; 47] = [
        Icon::Home,
        Icon::Development,
        Icon::Specification,
        Icon::Decisions,
        Icon::Design,
        Icon::Verification,
        Icon::KnowledgeGraph,
        Icon::Architecture,
        Icon::Runbooks,
        Icon::Sessions,
        Icon::Folder,
        Icon::External,
        Icon::Bookmark,
        Icon::ChevronDown,
        Icon::ChevronRight,
        Icon::Search,
        Icon::Sun,
        Icon::Contrast,
        Icon::SidebarLeftCollapse,
        Icon::SidebarLeftExpand,
        Icon::SidebarRight,
        Icon::InspectorToggle,
        Icon::Zoom,
        Icon::Close,
        Icon::Branch,
        Icon::Plus,
        Icon::Split,
        Icon::SplitRight,
        Icon::SplitBelow,
        Icon::Check,
        Icon::ExternalLink,
        Icon::Copy,
        Icon::Terminal,
        Icon::Document,
        Icon::Pin,
        Icon::PinFilled,
        Icon::Minus,
        Icon::More,
        Icon::Gear,
        Icon::Warning,
        Icon::Refresh,
        Icon::ChevronLeft,
        Icon::ChevronsLeft,
        Icon::ChevronsRight,
        Icon::Minimize,
        Icon::Battery,
        Icon::BatterySaving,
    ];

    /// A short, stable name for tooltips, tests and accessible names.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Icon::Home => "Overview",
            Icon::Development => "Development",
            Icon::Specification => "Specifications",
            Icon::Decisions => "Decisions",
            Icon::Design => "Design",
            Icon::Verification => "Verification",
            Icon::KnowledgeGraph => "Knowledge graph",
            Icon::Architecture => "Architecture and API",
            Icon::Runbooks => "Runbooks",
            Icon::Sessions => "Sessions",
            Icon::Folder => "Folder",
            Icon::External => "Open with the default program",
            Icon::Bookmark => "Bookmarks",
            Icon::ChevronDown => "Expand",
            Icon::ChevronRight => "Open",
            Icon::Search => "Search",
            Icon::Sun => "Theme",
            Icon::Contrast => "High contrast",
            Icon::SidebarLeftCollapse => "Collapse navigation",
            Icon::SidebarLeftExpand => "Expand navigation",
            Icon::SidebarRight => "Toggle inspector",
            Icon::InspectorToggle => "Document inspector",
            Icon::Zoom => "Zoom",
            Icon::Close => "Close",
            Icon::Branch => "Branch",
            Icon::Plus => "New",
            Icon::Split => "Split",
            Icon::SplitRight => "Split right",
            Icon::SplitBelow => "Split below",
            Icon::Check => "Selected",
            Icon::ExternalLink => "Open document",
            Icon::Copy => "Copy",
            Icon::Terminal => "Terminal",
            Icon::Document => "Document",
            Icon::Pin => "Pin",
            Icon::PinFilled => "Pinned",
            Icon::Minus => "Smaller",
            Icon::More => "More",
            Icon::Gear => "Settings",
            Icon::Warning => "Warning",
            Icon::Refresh => "Refresh",
            Icon::ChevronLeft => "Previous",
            Icon::ChevronsLeft => "Previous table",
            Icon::ChevronsRight => "Next table",
            Icon::Minimize => "Minimize",
            Icon::Battery => "Battery saving off",
            Icon::BatterySaving => "Battery saving on",
        }
    }

    /// Path data on the 24-unit grid. Thirty-one are the reference's geometry;
    /// `Gear`, `Warning`, `Battery` and `BatterySaving` are drawn here.
    fn paths(self) -> &'static str {
        match self {
            Icon::Home => "M3 11l9-8 9 8 M6 9v11h12V9 M10 20v-6h4v6",
            Icon::Development => "M5 4h14v16H5z M9 8h6 M9 12h6 M9 16h4",
            Icon::Specification => "M6 3h8l4 4v14H6z M14 3v5h5 M9 12h6 M9 16h6",
            Icon::Decisions => "M6 5v14 M6 9h8a4 4 0 0 0 4-4 M6 15h8a4 4 0 0 1 4 4 M16 3l2 2 2-2 M16 21l2-2 2 2",
            Icon::Design => "M4 5h16v14H4z M4 10h16 M10 10v9",
            Icon::Verification => "M12 3l8 3v6c0 5-4 8-8 9-4-1-8-4-8-9V6z M8 12l3 3 5-6",
            Icon::KnowledgeGraph => "M6 6h4v4H6z M14 14h4v4h-4z M14 4h4v4h-4z M10 8l4-2 M10 9l5 5",
            Icon::Architecture => "M4 6h16v4H4z M4 14h7v4H4z M14 14h6v4h-6z M12 10v2 M7 12h10 M7 12v2 M17 12v2",
            Icon::Runbooks => "M4 5h7v15H4z M13 5h7v15h-7z M7 8h2 M16 8h2",
            Icon::Sessions => "M4 11a8 8 0 1 1 3 7 M4 5v6h6 M12 8v5l3 2",
            Icon::Folder => "M3 6h7l2 3h9v10H3z",
            Icon::External => "M14 4h6v6 M20 4l-9 9 M18 14v6H4V6h6",
            Icon::Bookmark => "M7 3h10v18l-5-4-5 4z",
            Icon::ChevronDown => "M6 9l6 6 6-6",
            Icon::ChevronRight => "M9 5l7 7-7 7",
            Icon::Search => "M10 4a6 6 0 1 0 0 12 6 6 0 0 0 0-12 M15 15l5 5",
            Icon::Contrast => "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18 M12 3v18",
            Icon::Sun => "M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8 M12 2v3 M12 19v3 M2 12h3 M19 12h3 M5 5l2 2 M17 17l2 2 M19 5l-2 2 M7 17l-2 2",
            Icon::SidebarLeftCollapse => "M5 4h14v16H5z M10 4v16 M16 9l-3 3 3 3",
            Icon::SidebarLeftExpand => "M5 4h14v16H5z M10 4v16 M13 9l3 3-3 3",
            Icon::SidebarRight => "M4 4h16v16H4z M15 4v16",
            Icon::InspectorToggle => "M4 4h16v16H4z M14 4v16 M8 9l3 3-3 3",
            Icon::Zoom => "M8 4H4v4 M16 4h4v4 M4 16v4h4 M20 16v4h-4",
            Icon::Close => "M6 6l12 12 M18 6L6 18",
            Icon::Branch => "M6 6v12 M6 12h6a6 6 0 0 0 6-6 M4 4h4v4H4z M4 16h4v4H4z M16 4h4v4h-4z",
            Icon::Plus => "M12 5v14 M5 12h14",
            Icon::Split => "M4 4h16v16H4z M12 4v16",
            Icon::SplitRight => "M4 4h16v16H4z M12 4v16 M4 12h16",
            Icon::SplitBelow => "M4 4h16v16H4z M4 12h16",
            Icon::Check => "M5 12l4 4L19 6",
            Icon::ExternalLink => "M13 4h7v7 M20 4l-9 9 M17 13v7H4V7h7",
            Icon::Copy => "M8 8h12v12H8z M16 8V4H4v12h4",
            Icon::Terminal => "M4 5h16v14H4z M7 9l3 3-3 3 M12 15h5",
            Icon::Document => "M6 3h8l4 4v14H6z M14 3v5h5",
            Icon::Pin => "M9 3h6 M10 3v7l-4 4h12l-4-4V3 M12 14v7",
            Icon::PinFilled => "M9 3h6 M10 3v7l-4 4h12l-4-4V3z M12 14v7",
            Icon::Minus => "M5 12h14",
            // Closed tiny circles: FLTK's SVG rasteriser drops zero-length
            // strokes, so dots drawn as `h.2` segments vanish.
            Icon::More => {
                "M5 12a1 1 0 1 0 2 0 1 1 0 1 0-2 0 M11 12a1 1 0 1 0 2 0 1 1 0 1 0-2 0 M17 12a1 1 0 1 0 2 0 1 1 0 1 0-2 0"
            }
            Icon::Gear => "M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6 M10.3 3h3.4l.5 2.3 1.7.9 2.2-.8 1.7 3-1.7 1.6v1.9l1.7 1.6-1.7 3-2.2-.8-1.7.9-.5 2.3h-3.4l-.5-2.3-1.7-.9-2.2.8-1.7-3 1.7-1.6v-1.9L4.6 8.4l1.7-3 2.2.8 1.7-.9z",
            Icon::Refresh => "M20 12a8 8 0 1 1-2.5-5.8 M20 4v5h-5",
            Icon::ChevronLeft => "M15 5l-7 7 7 7",
            Icon::ChevronsLeft => "M12 5l-7 7 7 7 M19 5l-7 7 7 7",
            Icon::ChevronsRight => "M12 5l7 7-7 7 M5 5l7 7-7 7",
            Icon::Minimize => "M5 18h14",
            // A body on its side with the terminal nub at the right.
            Icon::Battery => "M3 7h15v10H3z M21 10v4",
            Icon::BatterySaving => "M3 7h15v10H3z M21 10v4 M11.5 9l-3 3.5h4l-3 3.5",
            Icon::Warning => "M12 3l10 18H2z M12 10v5 M11.4 18a.6.6 0 1 0 1.2 0 .6.6 0 1 0-1.2 0",
        }
    }
}

/// The stroke width, in 24-grid units, used by the reference.
const STROKE: &str = "1.6";

/// The icon as SVG text at `size` pixels with `colour` as its stroke.
pub(crate) fn svg_source(icon: Icon, size: i32, (red, green, blue): Rgb) -> String {
    // The filled pin paints its closed head in the stroke colour.
    let fill = if icon == Icon::PinFilled {
        format!("#{red:02x}{green:02x}{blue:02x}")
    } else {
        "none".to_owned()
    };
    // The contrast icon's right half is filled in the stroke colour.
    let half = if icon == Icon::Contrast {
        format!(
            "<path d=\"M12 3a9 9 0 0 1 0 18z\" fill=\"#{red:02x}{green:02x}{blue:02x}\"/>"
        )
    } else {
        String::new()
    };
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\" width=\"{size}\" height=\"{size}\">\
         <g fill=\"{fill}\" stroke=\"#{red:02x}{green:02x}{blue:02x}\" stroke-width=\"{STROKE}\" \
         stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"{}\"/>{half}</g></svg>",
        icon.paths()
    )
}

/// Cached rasters kept at once. A theme change asks for new keys; once the cap
/// is reached the cache is dropped and refilled, so memory stays bounded.
pub(crate) const CACHE_LIMIT: usize = 256;
/// Sizes outside this range are refused: nothing in the chrome needs them.
pub(crate) const SIZE_RANGE: std::ops::RangeInclusive<i32> = 8..=64;

type Key = (Icon, i32, Rgb);

thread_local! {
    static CACHE: RefCell<HashMap<Key, SvgImage>> = RefCell::new(HashMap::new());
}

/// How many icons are cached on this thread (for tests and diagnostics).
pub(crate) fn cached() -> usize {
    CACHE.with(|cache| cache.borrow().len())
}

pub(crate) fn clear_cache() {
    CACHE.with(|cache| cache.borrow_mut().clear());
}

/// Runs `body` with the cached image, rasterising it first if needed. `None`
/// for a size outside [`SIZE_RANGE`] or if FLTK cannot parse the SVG.
pub(crate) fn with_image<R>(
    icon: Icon,
    size: i32,
    colour: Rgb,
    body: impl FnOnce(&mut SvgImage) -> R,
) -> Option<R> {
    if !SIZE_RANGE.contains(&size) {
        return None;
    }
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        let key = (icon, size, colour);
        if !cache.contains_key(&key) {
            let image = SvgImage::from_data(&svg_source(icon, size, colour)).ok()?;
            if cache.len() >= CACHE_LIMIT {
                cache.clear();
            }
            cache.insert(key, image);
        }
        cache.get_mut(&key).map(body)
    })
}

/// An owned copy for assigning to a widget (`widget.set_image(...)`).
pub(crate) fn image(icon: Icon, size: i32, colour: Rgb) -> Option<SvgImage> {
    with_image(icon, size, colour, |image| image.clone())
}

/// Draws the icon centred in the given rectangle. Call from a draw callback.
pub(crate) fn draw_in(icon: Icon, x: i32, y: i32, w: i32, h: i32, size: i32, colour: Rgb) {
    let _ = with_image(icon, size, colour, |image| {
        image.draw(x + (w - size) / 2, y + (h - size) / 2, size, size);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_is_listed_once_and_named() {
        let mut seen = std::collections::HashSet::new();
        for icon in Icon::ALL {
            assert!(seen.insert(icon), "{icon:?} listed twice");
            assert!(!icon.name().is_empty());
        }
        assert_eq!(Icon::ALL.len(), 47);
    }

    #[test]
    fn the_contrast_icon_fills_its_right_half_in_the_ink_colour() {
        let svg = svg_source(Icon::Contrast, 20, (0x12, 0x34, 0x56));
        assert!(svg.contains("M12 3a9 9 0 0 1 0 18z\" fill=\"#123456\""), "{svg}");
        // Every other icon is stroke only.
        assert!(!svg_source(Icon::Sun, 20, (1, 2, 3)).contains("0 0 1 0 18z"));
    }

    #[test]
    fn path_data_uses_only_svg_path_characters() {
        for icon in Icon::ALL {
            let paths = icon.paths();
            assert!(!paths.is_empty(), "{icon:?}");
            assert!(
                paths
                    .chars()
                    .all(|c| c.is_ascii_digit() || " .,-MmLlHhVvCcAaZz".contains(c)),
                "{icon:?}: {paths}"
            );
        }
    }

    #[test]
    fn the_colour_is_substituted_into_the_stroke_and_nothing_else_changes() {
        let a = svg_source(Icon::Check, 20, (0x85, 0xbe, 0x9d));
        let b = svg_source(Icon::Check, 20, (0x10, 0x17, 0x1b));
        assert!(a.contains("stroke=\"#85be9d\""));
        assert!(b.contains("stroke=\"#10171b\""));
        assert_eq!(a.replace("#85be9d", "#10171b"), b);
        assert!(a.contains("width=\"20\" height=\"20\""));
        assert!(a.contains("viewBox=\"0 0 24 24\""));
        // No placeholder is left unexpanded.
        assert!(!a.contains('{') && !a.contains('}'));
    }

    #[test]
    #[cfg_attr(
        target_os = "macos",
        ignore = "FLTK's SVG image code queries the screen driver, which Cocoa only allows on the main thread; libtest runs tests on worker threads"
    )]
    fn every_icon_is_valid_svg_that_fltk_accepts_at_several_sizes() {
        for icon in Icon::ALL {
            for size in [12, 16, 20, 24, 32] {
                let source = svg_source(icon, size, (0xd7, 0xe3, 0xe1));
                assert!(
                    SvgImage::from_data(&source).is_ok(),
                    "{icon:?} at {size}px did not parse: {source}"
                );
            }
        }
    }

    #[test]
    #[cfg_attr(
        target_os = "macos",
        ignore = "FLTK's SVG image code queries the screen driver, which Cocoa only allows on the main thread; libtest runs tests on worker threads"
    )]
    fn images_are_cached_per_icon_size_and_colour_and_the_cache_is_bounded() {
        clear_cache();
        let colour = (0x85, 0xbe, 0x9d);
        assert!(with_image(Icon::Home, 20, colour, |_| ()).is_some());
        assert!(with_image(Icon::Home, 20, colour, |_| ()).is_some());
        assert_eq!(cached(), 1, "a repeat request must reuse the raster");
        assert!(with_image(Icon::Home, 24, colour, |_| ()).is_some());
        assert!(with_image(Icon::Home, 20, (1, 2, 3), |_| ()).is_some());
        assert!(with_image(Icon::Plus, 20, colour, |_| ()).is_some());
        assert_eq!(cached(), 4);
        // Sizes outside the range are refused and cache nothing.
        assert!(with_image(Icon::Home, 7, colour, |_| ()).is_none());
        assert!(with_image(Icon::Home, 65, colour, |_| ()).is_none());
        assert!(with_image(Icon::Home, -1, colour, |_| ()).is_none());
        assert_eq!(cached(), 4);
        // Pushing far past the cap never grows it beyond the cap.
        for step in 0..(CACHE_LIMIT as u16 * 3) {
            let shade = (step as u8, (step >> 8) as u8, 7);
            let _ = with_image(Icon::Search, 16, shade, |_| ());
            assert!(cached() <= CACHE_LIMIT, "cache grew to {}", cached());
        }
        clear_cache();
        assert_eq!(cached(), 0);
    }

    #[test]
    #[cfg_attr(
        target_os = "macos",
        ignore = "FLTK's SVG image code queries the screen driver, which Cocoa only allows on the main thread; libtest runs tests on worker threads"
    )]
    fn a_widget_image_is_an_independent_copy_of_the_requested_size() {
        clear_cache();
        let image = image(Icon::Terminal, 20, (0xd7, 0xe3, 0xe1)).expect("valid icon");
        assert_eq!((image.data_w(), image.data_h()), (20, 20));
        clear_cache();
    }
}
