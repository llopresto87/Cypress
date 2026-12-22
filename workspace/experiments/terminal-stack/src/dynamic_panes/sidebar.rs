//! The reference's left sidebar: the active plant, its engineering destinations,
//! the plant root and a New console shortcut, collapsible to an icon rail.
//!
//! One custom-drawn widget with its own hit testing, so it never takes keyboard
//! focus: a click on it must not route keystrokes anywhere and must not disturb a
//! launch in progress (the failure fixed in commit 2a71b22). It draws from the
//! interface tokens at draw time. It performs no action itself: a click calls the
//! link installed by `run()`, which forwards to the existing inspector events and
//! their focus and ownership gates.
//!
//! The collection browser (the old inspector panel with every section, record
//! list and detail view) is unchanged and opens next to the sidebar when a
//! destination is chosen. Each destination groups the existing sections that
//! belong to it, so nothing the old navigation reached is lost.
use super::*;
use crate::icons::{self, Icon};
use crate::theme::tokens::tokens;
use fltk::{
    enums::{Color, Cursor},
    widget::Widget,
};
use inspector::Section;
use std::ffi::{CStr, CString};

/// The expanded width a new workspace starts with, and what a double-click on
/// the right edge goes back to. The reference (mockup 01) draws 246; long file
/// names in the drill-in page read better with a little more.
pub(super) const EXPANDED_WIDTH: i32 = 280;
/// Icon rail width at 1x, from the reference (mockup 03).
pub(super) const RAIL_WIDTH: i32 = 64;
/// The narrowest expanded width a drag may reach.
pub(super) const MIN_EXPANDED: i32 = 200;
/// Below this window width the sidebar starts collapsed to the rail.
pub(super) const COLLAPSE_BELOW: i32 = 1100;
/// Width of the draggable strip on the sidebar's right edge (the expanded
/// sidebar's own, and the edge handle laid over the drill-in page).
pub(super) const GRIP: i32 = 6;
const ICON: i32 = 18;

/// The widest expanded sidebar for a window: 45 percent of its width.
pub(super) fn max_expanded(window_width: i32) -> i32 {
    (window_width * 9 / 20).max(MIN_EXPANDED)
}

pub(super) fn clamp_width(width: i32, window_width: i32) -> i32 {
    width.clamp(MIN_EXPANDED, max_expanded(window_width))
}

/// The eleven destinations of the reference. Each groups the existing inspector
/// sections that belong to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Destination {
    Overview,
    Development,
    Specifications,
    Decisions,
    Design,
    Verification,
    KnowledgeGraph,
    ArchitectureApi,
    Runbooks,
    Sessions,
    AllDocuments,
}

impl Destination {
    pub(super) const ALL: [Destination; 11] = [
        Destination::Overview,
        Destination::Development,
        Destination::Specifications,
        Destination::Decisions,
        Destination::Design,
        Destination::Verification,
        Destination::KnowledgeGraph,
        Destination::ArchitectureApi,
        Destination::Runbooks,
        Destination::Sessions,
        Destination::AllDocuments,
    ];

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Development => "Development",
            Self::Specifications => "Specifications",
            Self::Decisions => "Decisions",
            Self::Design => "Design",
            Self::Verification => "Verification",
            Self::KnowledgeGraph => "Knowledge graph",
            Self::ArchitectureApi => "Architecture & API",
            Self::Runbooks => "Runbooks",
            Self::Sessions => "Sessions",
            Self::AllDocuments => "All documents",
        }
    }

    fn icon(self) -> Icon {
        match self {
            Self::Overview => Icon::Home,
            Self::Development => Icon::Development,
            Self::Specifications => Icon::Specification,
            Self::Decisions => Icon::Decisions,
            Self::Design => Icon::Design,
            Self::Verification => Icon::Verification,
            Self::KnowledgeGraph => Icon::KnowledgeGraph,
            Self::ArchitectureApi => Icon::Architecture,
            Self::Runbooks => Icon::Runbooks,
            Self::Sessions => Icon::Sessions,
            Self::AllDocuments => Icon::Folder,
        }
    }

    /// Static text: FLTK keeps the pointer it is given for a tooltip.
    fn tooltip(self) -> &'static CStr {
        match self {
            Self::Overview => c"Overview",
            Self::Development => c"Development",
            Self::Specifications => c"Specifications",
            Self::Decisions => c"Decisions",
            Self::Design => c"Design",
            Self::Verification => c"Verification",
            Self::KnowledgeGraph => c"Knowledge graph",
            Self::ArchitectureApi => c"Architecture & API",
            Self::Runbooks => c"Runbooks",
            Self::Sessions => c"Sessions",
            Self::AllDocuments => c"All documents",
        }
    }

    /// The section opened when the destination is chosen.
    pub(super) fn primary(self) -> Section {
        match self {
            Self::Overview => Section::Overview,
            Self::Development => Section::Development,
            Self::Specifications => Section::Specifications,
            Self::Decisions => Section::Decisions,
            Self::Design => Section::Design,
            Self::Verification => Section::Verification,
            Self::KnowledgeGraph => Section::KnowledgeGraph,
            Self::ArchitectureApi => Section::Architecture,
            Self::Runbooks => Section::Runbooks,
            Self::Sessions => Section::Sessions,
            Self::AllDocuments => Section::Documents,
        }
    }

    /// Every existing section the destination groups, primary first.
    pub(super) fn sections(self) -> &'static [Section] {
        match self {
            Self::Overview => &[Section::Overview],
            Self::Development => &[
                Section::Development,
                Section::DefaultPlan,
                Section::AuthoredPlanRows,
                Section::CycleReadiness,
                Section::RecordedBatchRows,
            ],
            Self::Specifications => &[Section::Specifications],
            Self::Decisions => &[Section::Decisions],
            Self::Design => &[Section::Design],
            Self::Verification => &[
                Section::Verification,
                Section::RecordedEvidence,
                Section::Evaluations,
            ],
            Self::KnowledgeGraph => &[Section::KnowledgeGraph],
            Self::ArchitectureApi => &[Section::Architecture, Section::Api, Section::Data],
            Self::Runbooks => &[Section::Runbooks],
            Self::Sessions => &[Section::Sessions, Section::RecordedUsage],
            Self::AllDocuments => &[Section::Documents, Section::Search],
        }
    }

    /// The label of a section's row on the destination's drill-in page. The page
    /// header already names the destination, so a section that would repeat it
    /// (the destination's own primary collection) is described by what it holds
    /// instead. This is the one place the wording lives.
    pub(super) fn section_label(self, section: Section) -> &'static str {
        match (self, section) {
            (Self::Development, Section::Development) => "Plan files",
            (Self::Verification, Section::Verification) => "Verification runbook",
            (Self::Sessions, Section::Sessions) => "Session records",
            (Self::AllDocuments, Section::Documents) => "Document list",
            _ => section.label(),
        }
    }

    /// The destination a section belongs to.
    pub(super) fn of(section: Section) -> Destination {
        Self::ALL
            .into_iter()
            .find(|destination| destination.sections().contains(&section))
            .expect("every inspector section belongs to a destination")
    }
}

/// What the sidebar shows about the plant of the focused console.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Plant {
    pub(super) name: String,
    /// The recorded HEAD branch, when the inspector has read it.
    pub(super) branch: Option<String>,
    /// Whether the folder is a recognised CYPRESS project graph.
    pub(super) graph: bool,
    /// The plant root, as the registration recorded it.
    pub(super) root: String,
}

impl Plant {
    /// The card's second line: "main · Project graph".
    pub(super) fn line(&self) -> String {
        let kind = if self.graph { "Project graph" } else { "Folder" };
        match &self.branch {
            Some(branch) => format!("{branch} · {kind}"),
            None => kind.to_owned(),
        }
    }

    /// The second line shortened to `fits`: a long branch gives way in the
    /// middle and the kind ("Project graph") always stays.
    pub(super) fn line_fitting(&self, fits: &dyn Fn(&str) -> bool) -> String {
        let line = self.line();
        let Some(branch) = &self.branch else {
            return line;
        };
        if fits(&line) {
            return line;
        }
        let kind = if self.graph { "Project graph" } else { "Folder" };
        let shortened = ellipsise_middle(branch, &|candidate| {
            fits(&format!("{candidate} · {kind}"))
        });
        format!("{shortened} · {kind}")
    }

    fn initial(&self) -> String {
        self.name
            .chars()
            .find(|ch| ch.is_alphanumeric())
            .map(|ch| ch.to_uppercase().collect())
            .unwrap_or_else(|| "?".into())
    }
}

/// Shortens a path in the middle so it fits `fits`, keeping its start (the home
/// or drive) and its tail (the folder name).
pub(super) fn ellipsise_middle(text: &str, fits: &dyn Fn(&str) -> bool) -> String {
    if fits(text) {
        return text.to_owned();
    }
    let chars: Vec<char> = text.chars().collect();
    // Keep a growing head and tail until the next step no longer fits.
    let mut best = String::from("…");
    for keep in 1..chars.len() / 2 + 1 {
        for (head, tail) in [(keep, keep), (keep, keep + 1), (keep + 1, keep)] {
            if head + tail >= chars.len() {
                continue;
            }
            let candidate: String = chars[..head]
                .iter()
                .chain(std::iter::once(&'…'))
                .chain(chars[chars.len() - tail..].iter())
                .collect();
            if fits(&candidate) {
                best = candidate;
            }
        }
    }
    best
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Rect {
    pub(super) x: i32,
    pub(super) y: i32,
    pub(super) w: i32,
    pub(super) h: i32,
}

impl Rect {
    pub(super) fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    pub(super) fn contains(self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }

    #[cfg(test)]
    fn bottom(self) -> i32 {
        self.y + self.h
    }
}

/// Everything the sidebar draws and hit-tests, in the widget's own coordinates.
#[derive(Clone, Debug, Default)]
pub(super) struct Layout {
    pub(super) rail: bool,
    pub(super) toggle: Option<Rect>,
    pub(super) header_label: Option<Rect>,
    /// The plant card when expanded, the avatar tile on the rail.
    pub(super) card: Option<Rect>,
    pub(super) group_label: Option<Rect>,
    /// The visible area of the destination rows; rows are clipped to it.
    pub(super) viewport: Rect,
    pub(super) rows: Vec<(Destination, Rect)>,
    pub(super) content_height: i32,
    pub(super) root_label: Option<Rect>,
    pub(super) root_path: Option<Rect>,
    pub(super) search: Option<Rect>,
    /// The Settings row (expanded) or gear tile (rail) at the very bottom.
    pub(super) settings: Option<Rect>,
    pub(super) grip: Option<Rect>,
}

impl Default for Rect {
    fn default() -> Self {
        Self::new(0, 0, 0, 0)
    }
}

// Reference geometry, measured from the SVGs with the sidebar's own top at 0.
const TOP_ROWS: i32 = 156;
const ROW_PITCH: i32 = 43;
const ROW_GAP: i32 = 5;
const MIN_ROW_PITCH: i32 = 32;
const RAIL_TOP_ROWS: i32 = 133;
const RAIL_PITCH: i32 = 48;
const MIN_RAIL_PITCH: i32 = 38;
const RAIL_TILE: i32 = 36;
const ROOT_BLOCK: i32 = 62;
const VIEWPORT_MIN: i32 = 48;
/// Where the rows start once the plant card and group label are dropped.
const COMPACT_TOP_ROWS: i32 = 46;
/// The compact rail's rows start under its small avatar tile.
const COMPACT_RAIL_TOP_ROWS: i32 = 90;

/// The full layout when every row fits; otherwise the compact one, which drops
/// the plant card and group label (the avatar tile on the rail) so the rows keep
/// their room. The window's minimum height leaves only about 244 px.
pub(super) fn layout(width: i32, height: i32, rail: bool, scroll: i32) -> Layout {
    let build = |compact| {
        if rail {
            rail_layout(width, height, scroll, compact)
        } else {
            expanded_layout(width, height, scroll, compact)
        }
    };
    let full = build(false);
    if full.content_height <= full.viewport.h {
        full
    } else {
        build(true)
    }
}

fn expanded_layout(w: i32, h: i32, scroll: i32, compact: bool) -> Layout {
    let count = Destination::ALL.len() as i32;
    let top_rows = if compact { COMPACT_TOP_ROWS } else { TOP_ROWS };
    // The owner removed the sidebar's own New console button (the toolbar and, later,
    // the Projects launcher create consoles), so the plant root takes the bottom
    // of the sidebar. `button_y` is the anchor the root block is measured from.
    let button_y = h - 70;
    // Plant root sits above the Settings row when the rows still fit with it.
    let mut show_root = true;
    let mut pitch = ROW_PITCH;
    let mut viewport_h;
    loop {
        let bottom = if show_root {
            button_y - ROOT_BLOCK
        } else {
            button_y
        };
        viewport_h = bottom - 8 - top_rows;
        if viewport_h >= count * pitch {
            break;
        }
        let fitted = viewport_h / count;
        if fitted >= MIN_ROW_PITCH {
            pitch = fitted;
            break;
        }
        if show_root {
            show_root = false;
            continue;
        }
        pitch = MIN_ROW_PITCH;
        viewport_h = viewport_h.max(VIEWPORT_MIN);
        break;
    }
    let content_height = count * pitch;
    let max_scroll = (content_height - viewport_h).max(0);
    let scroll = scroll.clamp(0, max_scroll);
    let viewport = Rect::new(0, top_rows, w, viewport_h.max(0));
    let rows = Destination::ALL
        .into_iter()
        .enumerate()
        .map(|(index, destination)| {
            let y = top_rows + index as i32 * pitch - scroll;
            (destination, Rect::new(8, y, w - 16, pitch - ROW_GAP))
        })
        .collect();
    Layout {
        rail: false,
        toggle: Some(Rect::new(w - 41, 8, 28, 28)),
        header_label: Some(Rect::new(18, 14, w - 70, 18)),
        card: (!compact).then(|| Rect::new(12, 45, w - 24, 67)),
        group_label: (!compact).then(|| Rect::new(18, 128, w - 36, 18)),
        viewport,
        rows,
        content_height,
        root_label: show_root.then(|| Rect::new(18, button_y - 52, w - 36, 16)),
        root_path: show_root.then(|| Rect::new(18, button_y - 32, w - 36, 20)),
        search: None,
        settings: Some(Rect::new(8, h - 42, w - 16, 34)),
        grip: Some(Rect::new(w - GRIP, 0, GRIP, h)),
    }
}

fn rail_layout(w: i32, h: i32, scroll: i32, compact: bool) -> Layout {
    let count = Destination::ALL.len() as i32;
    // The short rail keeps a smaller avatar tile under the toggle; the rows
    // start lower and compress or scroll as the height requires.
    let top_rows = if compact {
        COMPACT_RAIL_TOP_ROWS
    } else {
        RAIL_TOP_ROWS
    };
    let tile = (w - 28).min(RAIL_TILE);
    let x = (w - tile) / 2;
    let settings_y = h - 52;
    let plus_y = h - 100;
    let search_y = plus_y;
    let mut pitch = RAIL_PITCH;
    let mut viewport_h = plus_y - 8 - top_rows;
    if viewport_h < count * pitch {
        let fitted = viewport_h / count;
        if fitted >= MIN_RAIL_PITCH {
            pitch = fitted;
        } else {
            pitch = MIN_RAIL_PITCH;
            viewport_h = viewport_h.max(VIEWPORT_MIN);
        }
    }
    let content_height = count * pitch;
    let scroll = scroll.clamp(0, (content_height - viewport_h).max(0));
    let rows = Destination::ALL
        .into_iter()
        .enumerate()
        .map(|(index, destination)| {
            let y = top_rows + index as i32 * pitch - scroll;
            (destination, Rect::new(x, y, tile, tile.min(pitch - 2)))
        })
        .collect();
    Layout {
        rail: true,
        toggle: Some(Rect::new(x, 11, tile, tile)),
        header_label: None,
        card: Some(if compact {
            Rect::new(x + 2, 50, tile - 4, tile - 4)
        } else {
            Rect::new(x - 1, 71, tile + 2, tile + 2)
        }),
        group_label: None,
        viewport: Rect::new(0, top_rows, w, viewport_h.max(0)),
        rows,
        content_height,
        root_label: None,
        root_path: None,
        search: Some(Rect::new(x, search_y, tile, tile)),
        settings: Some(Rect::new(x, settings_y, tile, tile)),
        grip: None,
    }
}

impl Layout {
    fn hit(&self, x: i32, y: i32) -> Option<Hit> {
        if let Some(grip) = self.grip {
            if grip.contains(x, y) {
                return Some(Hit::Grip);
            }
        }
        if self.toggle.is_some_and(|rect| rect.contains(x, y)) {
            return Some(Hit::Toggle);
        }
        if self.search.is_some_and(|rect| rect.contains(x, y)) {
            return Some(Hit::Search);
        }
        if self.settings.is_some_and(|rect| rect.contains(x, y)) {
            return Some(Hit::Settings);
        }
        if self.viewport.contains(x, y) {
            return self
                .rows
                .iter()
                .find(|(_, rect)| rect.contains(x, y))
                .map(|(destination, _)| Hit::Destination(*destination));
        }
        None
    }

    fn rect_of(&self, hit: Hit) -> Option<Rect> {
        match hit {
            Hit::Toggle => self.toggle,
            Hit::Search => self.search,
            Hit::Settings => self.settings,
            Hit::Grip => self.grip,
            Hit::Destination(destination) => self
                .rows
                .iter()
                .find(|(candidate, _)| *candidate == destination)
                .map(|(_, rect)| *rect),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hit {
    Toggle,
    Destination(Destination),
    Search,
    Settings,
    Grip,
}

/// What a completed click asks `run()` to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Click {
    Destination(Destination),
    Search,
    /// The Settings row or gear.
    Settings,
    /// The collapsed state or the width changed.
    Layout,
    /// A drag ended or a collapse toggled: persist the layout.
    LayoutSettled,
    /// Escape on the destination list: give the keyboard back to the terminal.
    KeyboardExit,
    /// Up/Down on a drill-in page: select the next (+1) or previous (-1) section.
    DrillStep(i32),
    /// Tab or Shift+Tab on a drill-in page: the page's next control.
    PageStep(i32),
    /// Enter or Space on a drill-in page's header.
    PagePress,
    /// Escape or Left on a drill-in page: back to the destination list. Where
    /// Back cannot act (no console to go back to) Escape ends the session.
    DrillBack,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct State {
    /// What is shown now: the rail when true.
    pub(super) collapsed: bool,
    /// What the user chose last. Only this is saved: the automatic collapse of a
    /// narrow window is not a preference.
    pub(super) user_collapsed: bool,
    /// The current collapse came from a narrow window, not from the user.
    auto: bool,
    last_wide: Option<bool>,
    /// The expanded width the user chose, before clamping to the window.
    pub(super) width: i32,
    pub(super) window_width: i32,
    /// The project of the plant shown, for New console.
    pub(super) project: Option<ProjectId>,
    pub(super) plant: Option<Plant>,
    /// The selected console is a plain terminal: it belongs to no project, so
    /// the card says so and the destinations stay unavailable.
    pub(super) no_project: bool,
    /// The destination of the inspected section.
    pub(super) active: Destination,
    /// The collection browser is open next to the sidebar.
    pub(super) browser_open: bool,
    /// A plant is selected: destinations and New console are available.
    pub(super) enabled: bool,
    /// The Settings panel exists (a registered workspace) and is open.
    pub(super) settings_enabled: bool,
    pub(super) settings_open: bool,
    pub(super) scroll: i32,
    hover: Option<Hit>,
    pressed: Option<Hit>,
    dragging: bool,
    /// The row the keyboard is on during a keyboard session (Ctrl+Shift+E).
    /// `None` outside one. Only the chord starts a session: a mouse click on the
    /// sidebar never takes keyboard focus.
    keyboard: Option<Hit>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            collapsed: false,
            user_collapsed: false,
            auto: false,
            last_wide: None,
            width: EXPANDED_WIDTH,
            window_width: 1440,
            project: None,
            plant: None,
            no_project: false,
            active: Destination::Overview,
            browser_open: false,
            enabled: false,
            settings_enabled: false,
            settings_open: false,
            scroll: 0,
            hover: None,
            pressed: None,
            dragging: false,
            keyboard: None,
        }
    }
}

/// What a key does during a keyboard session on the sidebar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KeyOutcome {
    /// Move to the next (+1) or previous (-1) row of the destination list.
    Move(i32),
    /// First (false) or last (true) row.
    Edge(bool),
    /// Operate the row the keyboard is on.
    Activate,
    /// Leave the sidebar: focus goes back to the terminal.
    Exit,
    DrillStep(i32),
    PageStep(i32),
    PagePress,
    DrillBack,
    Ignore,
}

/// Pure: the key table. On the destination list Up/Down/Tab move, Enter or Space
/// opens, Escape returns to the terminal. On a drill-in page Up/Down select
/// sections, Tab goes to the page's next control, Enter or Space presses the
/// control of its header and Escape or Left goes back to the list.
fn key_outcome(key: Key, shift: bool, drill: bool) -> KeyOutcome {
    let forward = if shift { -1 } else { 1 };
    match (key, drill) {
        (Key::Escape, false) => KeyOutcome::Exit,
        (Key::Escape, true) | (Key::Left, true) | (Key::BackSpace, true) => KeyOutcome::DrillBack,
        (Key::Up, false) => KeyOutcome::Move(-1),
        (Key::Down, false) => KeyOutcome::Move(1),
        (Key::Tab, false) => KeyOutcome::Move(forward),
        (Key::Home, false) => KeyOutcome::Edge(false),
        (Key::End, false) => KeyOutcome::Edge(true),
        (Key::Up, true) => KeyOutcome::DrillStep(-1),
        (Key::Down, true) => KeyOutcome::DrillStep(1),
        (Key::Tab, true) => KeyOutcome::PageStep(forward),
        (Key::Enter | Key::KPEnter, false) => KeyOutcome::Activate,
        (_, false) if key == Key::from_char(' ') => KeyOutcome::Activate,
        (Key::Enter | Key::KPEnter, true) => KeyOutcome::PagePress,
        (_, true) if key == Key::from_char(' ') => KeyOutcome::PagePress,
        _ => KeyOutcome::Ignore,
    }
}

/// The rows the keyboard can land on, in reading order: the destinations, then
/// Search where the rail has it, then Settings.
fn keyboard_stops(layout: &Layout) -> Vec<Hit> {
    let mut stops: Vec<Hit> = layout
        .rows
        .iter()
        .map(|(destination, _)| Hit::Destination(*destination))
        .collect();
    if layout.search.is_some() {
        stops.push(Hit::Search);
    }
    if layout.settings.is_some() {
        stops.push(Hit::Settings);
    }
    stops
}

/// The stop `delta` places from `current`, wrapping; the first when `current` is
/// not among them.
fn step_keyboard(stops: &[Hit], current: Option<Hit>, delta: i32) -> Option<Hit> {
    if stops.is_empty() {
        return None;
    }
    let count = stops.len() as i32;
    let index = match current.and_then(|hit| stops.iter().position(|s| *s == hit)) {
        Some(index) => (index as i32 + delta).rem_euclid(count),
        None => 0,
    };
    stops.get(index as usize).copied()
}

impl State {
    /// The width the work row gives the sidebar.
    pub(super) fn current_width(&self) -> i32 {
        if self.collapsed {
            RAIL_WIDTH
        } else {
            clamp_width(self.width, self.window_width)
        }
    }

    /// The user collapses or expands the sidebar.
    pub(super) fn toggle(&mut self) {
        self.collapsed = !self.collapsed;
        self.user_collapsed = self.collapsed;
        self.auto = false;
    }

    /// Applies a saved layout. Each field is optional and a width is clamped.
    pub(super) fn restore(&mut self, collapsed: Option<bool>, width: Option<i32>) {
        if let Some(collapsed) = collapsed {
            self.collapsed = collapsed;
            self.user_collapsed = collapsed;
            self.auto = false;
        }
        if let Some(width) = width {
            self.width = width.max(MIN_EXPANDED);
        }
    }

    /// A double-click on the right edge: back to the starting width. Returns
    /// whether the width changed.
    pub(super) fn reset_width(&mut self) -> bool {
        self.dragging = false;
        std::mem::replace(&mut self.width, EXPANDED_WIDTH) != EXPANDED_WIDTH
    }

    /// The expanded width a drag asks for, `delta` pixels from `start`, kept in
    /// the window's range. Returns whether it changed the chosen width.
    pub(super) fn drag_width(&mut self, start: i32, delta: i32) -> bool {
        let width = clamp_width(start + delta, self.window_width);
        std::mem::replace(&mut self.width, width) != width
    }

    /// Follows the window width: it starts collapsed below `COLLAPSE_BELOW`, and
    /// an automatic collapse is undone when the window grows past it again. A
    /// choice the user made is never overridden going up.
    pub(super) fn sync_window(&mut self, window_width: i32) {
        self.window_width = window_width;
        let wide = window_width >= COLLAPSE_BELOW;
        match (self.last_wide.replace(wide), wide) {
            (None | Some(true), false) => {
                if !self.collapsed {
                    self.collapsed = true;
                    self.auto = true;
                }
            }
            (Some(false), true) => {
                if self.auto {
                    self.collapsed = false;
                    self.auto = false;
                }
            }
            _ => {}
        }
    }
}

pub(super) struct Links {
    /// Called with what a click completed on. Installed by `run()`.
    pub(super) activate: Box<dyn FnMut(Click)>,
}

pub(super) struct Sidebar {
    pub(super) widget: Widget,
    pub(super) state: Rc<RefCell<State>>,
    pub(super) links: Rc<RefCell<Links>>,
}

pub(super) fn colour(rgb: theme::Rgb) -> Color {
    theme::color(rgb)
}

pub(super) fn chrome_measure(text: &str, size: i32, bold: bool) -> i32 {
    draw::set_font(
        if bold {
            theme::fonts::chrome_bold_font()
        } else {
            theme::fonts::chrome_font()
        },
        size,
    );
    draw::measure(text, false).0
}

thread_local! {
    /// Tooltips FLTK keeps by pointer: one leaked string per distinct plant
    /// root, at most one per registered project.
    static ROOT_TIPS: RefCell<std::collections::HashMap<String, &'static CStr>> =
        RefCell::new(std::collections::HashMap::new());
}

/// A static tooltip carrying the full plant root. At most 64 are kept, which
/// is the registered-project limit; further roots fall back to a fixed text.
fn root_tip(root: &str) -> &'static CStr {
    ROOT_TIPS.with(|tips| {
        let mut tips = tips.borrow_mut();
        if let Some(tip) = tips.get(root) {
            return *tip;
        }
        if tips.len() >= 64 {
            return c"Plant root";
        }
        let clean: String = root.chars().filter(|ch| !ch.is_control()).collect();
        let tip: &'static CStr = match CString::new(clean) {
            Ok(text) => Box::leak(text.into_boxed_c_str()),
            Err(_) => c"Plant root",
        };
        tips.insert(root.to_owned(), tip);
        tip
    })
}

impl Sidebar {
    /// Create the sidebar in the current group.
    pub(super) fn new() -> Self {
        let state = Rc::new(RefCell::new(State::default()));
        let links = Rc::new(RefCell::new(Links {
            activate: Box::new(|_| {}),
        }));
        let mut widget = Widget::default();
        let draw_state = state.clone();
        widget.draw(move |widget| {
            let state = draw_state.borrow().clone();
            paint(widget, &state);
        });
        let handle_state = state.clone();
        let handle_links = links.clone();
        widget.handle(move |widget, event| handle_event(widget, &handle_state, &handle_links, event));
        Self {
            widget,
            state,
            links,
        }
    }

    /// Applies a change and redraws when it altered anything. Returns whether it
    /// did, so a widget stacked above the sidebar can be redrawn with it (FLTK
    /// repaints only the damaged widget, which would paint over the one above).
    pub(super) fn set(&mut self, update: impl FnOnce(&mut State)) -> bool {
        let before = self.state.borrow().clone();
        update(&mut self.state.borrow_mut());
        let changed = *self.state.borrow() != before;
        if changed {
            self.widget.redraw();
        }
        changed
    }

    pub(super) fn width(&self) -> i32 {
        self.state.borrow().current_width()
    }

    /// Whether a keyboard session holds the keyboard here.
    pub(super) fn in_session(&self) -> bool {
        self.state.borrow().keyboard.is_some()
    }

    /// Starts a keyboard session (Ctrl+Shift+E): the keyboard goes to the
    /// destination list, on the active destination or the first row. Returns
    /// whether the sidebar took the keyboard; `run()` records its claim. A plain
    /// terminal's sidebar ("No project") starts one too, so the chord's keys
    /// reach no program, though only its enabled rows act. It refuses when it
    /// shows no console at all (nothing to navigate).
    pub(super) fn begin_keyboard(&mut self) -> bool {
        {
            let mut state = self.state.borrow_mut();
            if !state.enabled && !state.no_project {
                return false;
            }
            let layout = current_layout(&self.widget, &state);
            let stops = keyboard_stops(&layout);
            let start = Hit::Destination(state.active);
            state.keyboard = stops
                .contains(&start)
                .then_some(start)
                .or_else(|| stops.first().copied());
            if state.keyboard.is_none() {
                return false;
            }
        }
        // `take_focus` delivers `Focus` to the handler, which accepts it only
        // while a session is open, so no state borrow may be held here.
        let took = self.widget.take_focus().is_ok();
        if !took {
            self.state.borrow_mut().keyboard = None;
        }
        self.widget.redraw();
        took
    }

    /// The sidebar's targets in window logical px, from `current_layout` and
    /// `rect_of`, for the geometry dump (SPEC-0002 §6.11). A row scrolled out
    /// of the list's viewport is listed as not visible.
    #[cfg(feature = "geometry-dump")]
    pub(super) fn dump_controls(&self) -> (Widget, Vec<super::geometry_dump::Placed>) {
        let state = self.state.borrow();
        let layout = current_layout(&self.widget, &state);
        let (x, y) = (self.widget.x(), self.widget.y());
        let viewport = layout.viewport;
        let controls = [Hit::Toggle, Hit::Search, Hit::Settings, Hit::Grip]
            .into_iter()
            .chain(layout.rows.iter().map(|(destination, _)| Hit::Destination(*destination)))
            .filter_map(|hit| {
                let rect = layout.rect_of(hit)?;
                let shown = !matches!(hit, Hit::Destination(_))
                    || (rect.y + rect.h > viewport.y && rect.y < viewport.y + viewport.h);
                Some(super::geometry_dump::Placed {
                    id: format!("sidebar::Hit::{hit:?}"),
                    rect: [x + rect.x, y + rect.y, rect.w, rect.h],
                    visible: shown,
                    active: enabled(hit, &state),
                })
            })
            .collect();
        (self.widget.clone(), controls)
    }
}

/// Whether the window point (`x`, `y`) is on the enabled Search project row.
pub(super) fn search_at(widget: &Widget, state: &State, x: i32, y: i32) -> bool {
    widget.visible_r()
        && current_layout(widget, state).hit(x - widget.x(), y - widget.y()) == Some(Hit::Search)
        && enabled(Hit::Search, state)
}

fn current_layout(widget: &Widget, state: &State) -> Layout {
    layout(widget.w(), widget.h(), state.collapsed, state.scroll)
}

fn enabled(hit: Hit, state: &State) -> bool {
    match hit {
        Hit::Destination(_) | Hit::Search => state.enabled,
        Hit::Settings => state.settings_enabled,
        Hit::Toggle | Hit::Grip => true,
    }
}

fn tooltip_for(hit: Hit, state: &State) -> &'static CStr {
    match hit {
        Hit::Toggle if state.collapsed => c"Expand the plant navigation (Ctrl+Shift+F9)",
        Hit::Toggle => c"Collapse the plant navigation (Ctrl+Shift+F9)",
        Hit::Destination(destination) => destination.tooltip(),
        Hit::Search => c"Search in active plant",
        Hit::Settings => super::shortcuts::intern_c(super::shortcuts::with_chord(
            "Settings: theme, palette, text size, scrollback, shortcuts",
            super::pane_controls::Command::Settings,
        )),
        Hit::Grip => EDGE_TIP,
    }
}

fn handle_event(
    widget: &mut Widget,
    state: &Rc<RefCell<State>>,
    links: &Rc<RefCell<Links>>,
    event: Event,
) -> bool {
    let at = |widget: &Widget| (app::event_x() - widget.x(), app::event_y() - widget.y());
    let hit_at = |widget: &Widget, state: &State| {
        let (x, y) = at(widget);
        current_layout(widget, state)
            .hit(x, y)
            .filter(|hit| enabled(*hit, state))
    };
    match event {
        Event::Enter | Event::Move => {
            // FLTK can deliver another event while `redraw`, the tooltip or the
            // cursor change run, so no state borrow may be held across them.
            let (next, rect, root_hover, changed, tip, resize_cursor) = {
                let mut state = state.borrow_mut();
                let layout = current_layout(widget, &state);
                let next = hit_at(widget, &state);
                let (x, y) = at(widget);
                // The plant root names itself on hover wherever it is shown: the
                // path line, the expanded card, and the rail's avatar tile.
                let root_hover = layout
                    .root_path
                    .into_iter()
                    .chain(layout.card)
                    .find(|rect| rect.contains(x, y))
                    .zip(state.plant.as_ref())
                    .map(|(rect, plant)| (rect, root_tip(&plant.root)));
                let rect = next.and_then(|hit| layout.rect_of(hit));
                let changed = state.hover != next;
                let tip = if changed {
                    next.map(|hit| tooltip_for(hit, &state))
                } else {
                    None
                };
                if changed {
                    state.hover = next;
                }
                let resize_cursor = next == Some(Hit::Grip) || state.dragging;
                (next, rect, root_hover, changed, tip, resize_cursor)
            };
            if changed {
                widget.redraw();
                if let (Some(rect), Some(tip)) = (rect, tip) {
                    fltk::misc::Tooltip::enter_area(widget, rect.x, rect.y, rect.w, rect.h, tip);
                }
            }
            if next.is_none() {
                if let Some((rect, tip)) = root_hover {
                    fltk::misc::Tooltip::enter_area(widget, rect.x, rect.y, rect.w, rect.h, tip);
                }
            }
            set_cursor(widget, resize_cursor);
            true
        }
        Event::Drag => {
            let mut changed = false;
            {
                let mut state = state.borrow_mut();
                if state.dragging {
                    let (x, _) = at(widget);
                    let window_width = state.window_width;
                    let width = clamp_width(x + widget.x(), window_width);
                    if width != state.width {
                        state.width = width;
                        changed = true;
                    }
                }
            }
            if changed {
                (links.borrow_mut().activate)(Click::Layout);
                widget.redraw();
            }
            true
        }
        Event::Leave => {
            let (redraw, dragging) = {
                let mut state = state.borrow_mut();
                let redraw = state.hover.take().is_some() || state.pressed.take().is_some();
                (redraw, state.dragging)
            };
            if redraw {
                widget.redraw();
            }
            if !dragging {
                set_cursor(widget, false);
            }
            true
        }
        // Consume the press so the click does not fall through, but never take
        // keyboard focus (`Event::Focus` is left unhandled).
        Event::Push => {
            let next = {
                let state = state.borrow();
                let (x, y) = at(widget);
                current_layout(widget, &state).hit(x, y)
            };
            let pressed_before = state.borrow().pressed;
            if next == Some(Hit::Grip) && app::event_clicks() {
                // A double-click on the edge puts the starting width back.
                let changed = state.borrow_mut().reset_width();
                if changed {
                    (links.borrow_mut().activate)(Click::Layout);
                }
                (links.borrow_mut().activate)(Click::LayoutSettled);
                widget.redraw();
                return true;
            }
            {
                let mut state = state.borrow_mut();
                state.pressed = next.filter(|hit| enabled(*hit, &state));
                state.dragging = state.pressed == Some(Hit::Grip) && !state.collapsed;
            }
            // A press on blank space changes nothing visible: no repaint.
            let pressed_now = state.borrow().pressed;
            if pressed_before != pressed_now {
                widget.redraw();
            }
            true
        }
        Event::Released => {
            let released = hit_at(widget, &state.borrow());
            let (pressed, was_dragging) = {
                let mut state = state.borrow_mut();
                let dragging = std::mem::take(&mut state.dragging);
                (state.pressed.take(), dragging)
            };
            if pressed.is_some() || was_dragging {
                widget.redraw();
            }
            if was_dragging {
                (links.borrow_mut().activate)(Click::LayoutSettled);
                return true;
            }
            if let (Some(pressed), Some(released)) = (pressed, released) {
                if pressed == released {
                    // A tooltip queued for the view being left (the plant root's
                    // on a collapse) is dismissed with it.
                    fltk::misc::Tooltip::enter_area(widget, 0, 0, 1, 1, c"");
                    finish_click(state, links, pressed);
                }
            }
            true
        }
        // The sidebar takes the keyboard only for a session the chord started.
        // A click never does, so a click on the sidebar cannot route keystrokes
        // to it (the rule the other chrome widgets follow).
        Event::Focus => state.borrow().keyboard.is_some(),
        Event::Unfocus => {
            let ended = state.borrow_mut().keyboard.take().is_some();
            if ended {
                widget.redraw();
            }
            true
        }
        Event::KeyUp if state.borrow().keyboard.is_some() => true,
        Event::KeyDown if state.borrow().keyboard.is_some() => {
            let key = app::event_key();
            // A workspace switch is the window's: it switches from here as a
            // chip click does (SPEC-0002
            // WORKSPACE_CHORD_SWITCHES_FROM_THE_READER_AND_THE_SIDEBAR).
            if PaneCommand::from_shortcut(key, app::event_state(), false, false)
                .is_some_and(PaneCommand::switches_workspace)
            {
                return false;
            }
            session_key(widget, state, links, key, app::is_event_shift())
        }
        Event::MouseWheel => {
            let (handled, scrolled) = {
                let mut state = state.borrow_mut();
                let layout = current_layout(widget, &state);
                let overflow = layout.content_height - layout.viewport.h;
                if overflow > 0 {
                    let scroll = (state.scroll + app::event_dy_value() * 24).clamp(0, overflow);
                    let scrolled = scroll != state.scroll;
                    if scrolled {
                        state.scroll = scroll;
                    }
                    (true, scrolled)
                } else {
                    (false, false)
                }
            };
            if scrolled {
                widget.redraw();
            }
            handled
        }
        _ => false,
    }
}

/// Ends a keyboard session: the row loses its ring. Escape on the destination
/// list does this and asks `run()` for the keyboard back (`Click::KeyboardExit`);
/// `run()` does it for Escape on a drill page whose Back cannot act (UIB-034).
pub(super) fn end_keyboard(widget: &mut Widget, state: &RefCell<State>) {
    state.borrow_mut().keyboard = None;
    widget.redraw();
}

/// One key during a keyboard session. Takes the key as a parameter so the whole
/// table can be driven without a real key event. Every key is consumed while the
/// session holds the keyboard, so none reaches a terminal; a workspace switch
/// never gets here (`handle_event` leaves it to the window).
fn session_key(
    widget: &mut Widget,
    state: &Rc<RefCell<State>>,
    links: &Rc<RefCell<Links>>,
    key: Key,
    shift: bool,
) -> bool {
    let drill = state.borrow().browser_open;
    let outcome = key_outcome(key, shift, drill);
    match outcome {
        KeyOutcome::Move(_) | KeyOutcome::Edge(_) => {
            {
                let mut state = state.borrow_mut();
                let layout = current_layout(widget, &state);
                let stops = keyboard_stops(&layout);
                let next = match outcome {
                    KeyOutcome::Edge(false) => stops.first().copied(),
                    KeyOutcome::Edge(true) => stops.last().copied(),
                    KeyOutcome::Move(delta) => step_keyboard(&stops, state.keyboard, delta),
                    _ => state.keyboard,
                };
                state.keyboard = next.or(state.keyboard);
            }
            widget.redraw();
        }
        KeyOutcome::Activate => {
            let current = state.borrow().keyboard.filter(|hit| enabled(*hit, &state.borrow()));
            match current {
                Some(Hit::Destination(destination)) => {
                    (links.borrow_mut().activate)(Click::Destination(destination));
                }
                Some(Hit::Search) => (links.borrow_mut().activate)(Click::Search),
                Some(Hit::Settings) => (links.borrow_mut().activate)(Click::Settings),
                _ => {}
            }
        }
        KeyOutcome::Exit => {
            end_keyboard(widget, state);
            (links.borrow_mut().activate)(Click::KeyboardExit);
        }
        KeyOutcome::DrillStep(delta) => (links.borrow_mut().activate)(Click::DrillStep(delta)),
        KeyOutcome::PageStep(delta) => (links.borrow_mut().activate)(Click::PageStep(delta)),
        KeyOutcome::PagePress => (links.borrow_mut().activate)(Click::PagePress),
        KeyOutcome::DrillBack => (links.borrow_mut().activate)(Click::DrillBack),
        KeyOutcome::Ignore => {}
    }
    true
}

const EDGE_TIP: &CStr = c"Drag to resize the sidebar \xc2\xb7 double-click for the starting width";

/// The sidebar's right edge while the drill-in page is open. The page and the
/// inspector panel sit over the sidebar's column and cover its own grip, so this
/// thin handle is laid over the column's right edge, above both, by `run()`. It
/// shares the sidebar's state and links: a drag changes the same chosen width
/// and reports the same `Layout` and `LayoutSettled` clicks, so the work row,
/// the terminals and the saved layout follow exactly as for the sidebar's grip.
/// It paints nothing at rest (the page and the panel show through) and a bar
/// while hovered or dragged.
pub(super) fn edge_handle(sidebar: &Sidebar) -> Widget {
    let mut widget = Widget::new(0, 0, 0, 0, None);
    let hot = Rc::new(Cell::new(false));
    // The pointer's x and the column width when a drag started.
    let anchor: Rc<Cell<Option<(i32, i32)>>> = Rc::new(Cell::new(None));
    let draw_hot = hot.clone();
    widget.draw(move |widget| {
        if draw_hot.get() {
            draw::set_draw_color(colour(tokens().accent_border));
            draw::draw_rectf(widget.x() + widget.w() - 3, widget.y(), 3, widget.h());
        }
    });
    let state = sidebar.state.clone();
    let links = sidebar.links.clone();
    widget.handle(move |widget, event| edge_event(widget, &state, &links, &hot, &anchor, event));
    widget.hide();
    widget
}

/// Repaints the handle's strip with whatever lies under it: the handle paints
/// nothing at rest, so its own redraw alone would leave the bar behind.
fn repaint_edge(widget: &Widget) {
    if let Some(mut window) = widget.window() {
        window.set_damage_area(
            fltk::enums::Damage::All,
            widget.x(),
            widget.y(),
            widget.w(),
            widget.h(),
        );
    }
}

fn edge_event(
    widget: &mut Widget,
    state: &Rc<RefCell<State>>,
    links: &Rc<RefCell<Links>>,
    hot: &Cell<bool>,
    anchor: &Cell<Option<(i32, i32)>>,
    event: Event,
) -> bool {
    // No state borrow is held across a call that can deliver another event
    // (the links, the cursor, the tooltip, a repaint).
    match event {
        Event::Enter | Event::Move => {
            if !hot.replace(true) {
                repaint_edge(widget);
                fltk::misc::Tooltip::enter_area(widget, 0, 0, widget.w(), widget.h(), EDGE_TIP);
            }
            set_cursor(widget, true);
            true
        }
        Event::Leave => {
            if anchor.get().is_none() {
                hot.set(false);
                repaint_edge(widget);
                set_cursor(widget, false);
            }
            true
        }
        // Every press is taken so none reaches the page or a terminal; focus
        // is never taken (`Event::Focus` stays unhandled).
        Event::Push => {
            if app::event_mouse_button() != app::MouseButton::Left {
                return true;
            }
            if app::event_clicks() {
                anchor.set(None);
                let changed = state.borrow_mut().reset_width();
                if changed {
                    (links.borrow_mut().activate)(Click::Layout);
                }
                (links.borrow_mut().activate)(Click::LayoutSettled);
                return true;
            }
            let start = {
                let state = state.borrow();
                clamp_width(state.width, state.window_width)
            };
            anchor.set(Some((app::event_x(), start)));
            true
        }
        Event::Drag => {
            if let Some((x, start)) = anchor.get() {
                let changed = state.borrow_mut().drag_width(start, app::event_x() - x);
                if changed {
                    (links.borrow_mut().activate)(Click::Layout);
                }
            }
            true
        }
        Event::Released => {
            if anchor.take().is_some() {
                (links.borrow_mut().activate)(Click::LayoutSettled);
                let (x, y) = (app::event_x(), app::event_y());
                let inside = x >= widget.x()
                    && x < widget.x() + widget.w()
                    && y >= widget.y()
                    && y < widget.y() + widget.h();
                if !inside {
                    hot.set(false);
                    set_cursor(widget, false);
                }
                repaint_edge(widget);
            }
            true
        }
        _ => false,
    }
}

fn set_cursor(widget: &Widget, resize: bool) {
    if let Some(mut window) = widget.window() {
        window.set_cursor(if resize { Cursor::WE } else { Cursor::Default });
    }
}

fn finish_click(state: &Rc<RefCell<State>>, links: &Rc<RefCell<Links>>, hit: Hit) {
    match hit {
        Hit::Toggle => {
            state.borrow_mut().toggle();
            (links.borrow_mut().activate)(Click::Layout);
            (links.borrow_mut().activate)(Click::LayoutSettled);
        }
        Hit::Destination(destination) => (links.borrow_mut().activate)(Click::Destination(destination)),
        Hit::Search => (links.borrow_mut().activate)(Click::Search),
        Hit::Settings => (links.borrow_mut().activate)(Click::Settings),
        Hit::Grip => {}
    }
}

/// Draws small-caps style section text: bold, small, with letter spacing.
pub(super) fn spaced_label(text: &str, x: i32, y: i32, h: i32, ink: Color) {
    draw::set_draw_color(ink);
    draw::set_font(theme::fonts::chrome_bold_font(), 11);
    let mut cx = x;
    for glyph in text.chars() {
        let s = glyph.to_string();
        let width = draw::measure(&s, false).0;
        draw::draw_text2(&s, cx, y, width + 4, h, Align::Left | Align::Inside);
        cx += width + 2;
    }
}

fn paint(widget: &Widget, state: &State) {
    let t = tokens();
    let (x0, y0, w, h) = (widget.x(), widget.y(), widget.w(), widget.h());
    let layout = current_layout(widget, state);
    draw::push_clip(x0, y0, w, h);
    draw::set_draw_color(colour(t.sidebar));
    draw::draw_rectf(x0, y0, w, h);
    draw::set_draw_color(colour(t.border));
    draw::draw_line(x0 + w - 1, y0, x0 + w - 1, y0 + h);

    if let Some(toggle) = layout.toggle {
        let hovered = state.hover == Some(Hit::Toggle);
        if hovered || state.pressed == Some(Hit::Toggle) {
            draw::set_draw_color(colour(t.hover_fill));
            draw::draw_rounded_rectf(x0 + toggle.x, y0 + toggle.y, toggle.w, toggle.h, 5);
        }
        let icon = if state.collapsed {
            Icon::SidebarLeftExpand
        } else {
            Icon::SidebarLeftCollapse
        };
        icons::draw_in(
            icon,
            x0 + toggle.x,
            y0 + toggle.y,
            toggle.w,
            toggle.h,
            20,
            t.muted,
        );
    }
    if let Some(label) = layout.header_label {
        spaced_label("ACTIVE PLANT", x0 + label.x, y0 + label.y, label.h, colour(t.muted));
    }
    if let Some(card) = layout.card {
        if state.no_project {
            paint_no_project_card(x0, y0, card, layout.rail);
        } else {
            paint_card(x0, y0, card, &state.plant, layout.rail);
        }
    }
    if let Some(label) = layout.group_label {
        spaced_label("ENGINEERING", x0 + label.x, y0 + label.y, label.h, colour(t.muted));
    }

    // Destination rows, clipped to their viewport.
    draw::push_clip(
        x0 + layout.viewport.x,
        y0 + layout.viewport.y,
        layout.viewport.w,
        layout.viewport.h,
    );
    for (destination, rect) in &layout.rows {
        let active = state.enabled && state.active == *destination;
        let hovered = state.enabled && state.hover == Some(Hit::Destination(*destination));
        let pressed = state.enabled && state.pressed == Some(Hit::Destination(*destination));
        paint_row(x0, y0, *destination, *rect, state, layout.rail, active, hovered || pressed);
    }
    draw::pop_clip();
    // A faint scroll cue when the rows overflow their viewport.
    let overflow = layout.content_height - layout.viewport.h;
    if overflow > 0 {
        let track = layout.viewport.h.max(1);
        let thumb = (track * track / layout.content_height).max(16);
        let offset = (track - thumb) * state.scroll.clamp(0, overflow) / overflow;
        draw::set_draw_color(colour(t.scrollbar));
        draw::draw_rectf(x0 + w - 5, y0 + layout.viewport.y + offset, 3, thumb);
    }

    if let (Some(label), Some(path), Some(plant)) =
        (layout.root_label, layout.root_path, state.plant.as_ref())
    {
        spaced_label("PLANT ROOT", x0 + label.x, y0 + label.y, label.h, colour(t.muted));
        // The root is a path: the terminal's monospace face, as the reference sets it.
        let room = path.w;
        let shown = ellipsise_middle(&plant.root, &|text| {
            draw::set_font(fltk::enums::Font::Courier, 11);
            draw::measure(text, false).0 <= room
        });
        draw::set_font(fltk::enums::Font::Courier, 11);
        draw::set_draw_color(colour(t.muted));
        draw::draw_text2(
            &shown,
            x0 + path.x,
            y0 + path.y,
            path.w,
            path.h,
            Align::Left | Align::Inside,
        );
    }

    if let Some(search) = layout.search {
        let live = state.enabled;
        let hovered = live && state.hover == Some(Hit::Search);
        if hovered {
            draw::set_draw_color(colour(t.hover_fill));
            draw::draw_rounded_rectf(x0 + search.x, y0 + search.y, search.w, search.h, 6);
        }
        icons::draw_in(
            Icon::Search,
            x0 + search.x,
            y0 + search.y,
            search.w,
            search.h,
            20,
            if live { t.muted } else { t.faint },
        );
    }
    if let Some(settings) = layout.settings.filter(|_| state.settings_enabled) {
        paint_settings(x0, y0, settings, state, layout.rail);
    }
    // A visible handle while hovering or dragging the right edge.
    if let Some(grip) = layout.grip {
        if state.hover == Some(Hit::Grip) || state.dragging {
            draw::set_draw_color(colour(t.accent_border));
            draw::draw_rectf(x0 + grip.x + grip.w - 3, y0, 3, h);
        }
    }
    // The keyboard ring, only during a keyboard session; on an open page the
    // page draws it (`drill`).
    if let Some(ring) = state
        .keyboard
        .filter(|_| !state.browser_open)
        .and_then(|hit| layout.rect_of(hit))
    {
        paint_ring(x0, y0, ring);
    }
    draw::pop_clip();
}

/// The keyboard session's ring: a two-tone outline, so it reads on both
/// polarities and is not colour alone.
pub(super) fn paint_ring(x0: i32, y0: i32, ring: Rect) {
    let t = tokens();
    let (rx, ry) = (x0 + ring.x, y0 + ring.y);
    draw::set_draw_color(colour(t.text_strong));
    draw::draw_rounded_rect(rx - 1, ry - 1, ring.w + 2, ring.h + 2, 7);
    draw::set_draw_color(colour(t.link));
    draw::set_line_style(draw::LineStyle::Solid, 2);
    draw::draw_rounded_rect(rx + 1, ry + 1, ring.w - 2, ring.h - 2, 5);
    draw::set_line_style(draw::LineStyle::Solid, 0);
}

/// The Settings row at the bottom of the expanded sidebar (a divider, the gear and
/// the word) or the gear tile on the rail. Active while the panel is open, shown
/// by a fill and a bold label, not by colour alone.
fn paint_settings(x0: i32, y0: i32, rect: Rect, state: &State, rail: bool) {
    let t = tokens();
    let hovered = state.hover == Some(Hit::Settings);
    // One entry shows that the panel is open: the top bar's gear. This row is a
    // plain link, so two entries are never highlighted at once.
    let active = false;
    let (x, y) = (x0 + rect.x, y0 + rect.y);
    if !rail {
        draw::set_draw_color(colour(t.border));
        draw::draw_line(x + 4, y - 6, x + rect.w - 4, y - 6);
    }
    if active {
        draw::set_draw_color(colour(t.accent_fill));
        draw::draw_rounded_rectf(x, y, rect.w, rect.h, 6);
        draw::set_draw_color(colour(t.accent_border));
        draw::draw_rounded_rect(x, y, rect.w, rect.h, 6);
    } else if hovered {
        draw::set_draw_color(colour(t.hover_fill));
        draw::draw_rounded_rectf(x, y, rect.w, rect.h, 6);
    }
    let ink = if active { t.link } else { t.muted };
    if rail {
        icons::draw_in(Icon::Gear, x, y, rect.w, rect.h, 20, ink);
    } else {
        icons::draw_in(Icon::Gear, x + 8, y, 24, rect.h, 18, ink);
        draw::set_draw_color(colour(if active { t.text_strong } else { t.text }));
        draw::set_font(
            if active {
                theme::fonts::chrome_bold_font()
            } else {
                theme::fonts::chrome_font()
            },
            14,
        );
        draw::draw_text2(
            "Settings",
            x + 40,
            y,
            rect.w - 48,
            rect.h,
            Align::Left | Align::Inside,
        );
    }
}

/// The card of a plain terminal: a neutral outline, "No project" and why.
fn paint_no_project_card(x0: i32, y0: i32, card: Rect, rail: bool) {
    let t = tokens();
    let (x, y) = (x0 + card.x, y0 + card.y);
    draw::set_draw_color(colour(t.border));
    draw::draw_rounded_rect(x, y, card.w, card.h, 6);
    if rail {
        draw::set_draw_color(colour(t.faint));
        draw::set_font(theme::fonts::chrome_bold_font(), 18);
        draw::draw_text2("\u{2013}", x, y, card.w, card.h, Align::Center);
        return;
    }
    draw::set_draw_color(colour(t.muted));
    draw::set_font(theme::fonts::chrome_bold_font(), 16);
    draw::draw_text2(
        "No project",
        x + 14,
        y + 8,
        card.w - 24,
        22,
        Align::Left | Align::Inside,
    );
    draw::set_font(theme::fonts::chrome_font(), 12);
    draw::set_draw_color(colour(t.faint));
    draw::draw_text2(
        NO_PROJECT_CAPTION,
        x + 14,
        y + 34,
        card.w - 20,
        20,
        Align::Left | Align::Inside | Align::Clip,
    );
}

/// The card's caption for a plain terminal.
pub(super) const NO_PROJECT_CAPTION: &str = "This terminal is not in a project";

pub(super) fn paint_card(x0: i32, y0: i32, card: Rect, plant: &Option<Plant>, rail: bool) {
    let t = tokens();
    let (x, y) = (x0 + card.x, y0 + card.y);
    match (plant, rail) {
        (Some(plant), true) => {
            draw::set_draw_color(colour(t.accent_fill));
            draw::draw_rounded_rectf(x, y, card.w, card.h, 6);
            draw::set_draw_color(colour(t.accent_border));
            draw::draw_rounded_rect(x, y, card.w, card.h, 6);
            draw::set_draw_color(colour(t.link));
            draw::set_font(theme::fonts::chrome_bold_font(), if card.h < 36 { 15 } else { 18 });
            draw::draw_text2(&plant.initial(), x, y, card.w, card.h, Align::Center);
        }
        (None, true) => {
            draw::set_draw_color(colour(t.border));
            draw::draw_rounded_rect(x, y, card.w, card.h, 6);
            draw::set_draw_color(colour(t.faint));
            draw::set_font(theme::fonts::chrome_bold_font(), 18);
            draw::draw_text2("–", x, y, card.w, card.h, Align::Center);
        }
        (Some(plant), false) => {
            draw::set_draw_color(colour(t.accent_fill));
            draw::draw_rounded_rectf(x, y, card.w, card.h, 6);
            draw::set_draw_color(colour(t.accent_border));
            draw::draw_rounded_rect(x, y, card.w, card.h, 6);
            draw::set_draw_color(colour(t.accent_bright));
            draw::draw_pie(x + 9, y + 18, 8, 8, 0.0, 360.0);
            draw::set_draw_color(colour(t.text_strong));
            draw::set_font(theme::fonts::chrome_bold_font(), 16);
            let name_room = card.w - 36;
            let name = ellipsise_middle(&plant.name, &|text| {
                chrome_measure(text, 16, true) <= name_room
            });
            draw::draw_text2(
                &name,
                x + 26,
                y + 8,
                card.w - 36,
                22,
                Align::Left | Align::Inside,
            );
            draw::set_draw_color(colour(t.link));
            draw::set_font(theme::fonts::chrome_font(), 12);
            let line_room = card.w - 22;
            let line = plant.line_fitting(&|text| chrome_measure(text, 12, false) <= line_room);
            draw::draw_text2(
                &line,
                x + 12,
                y + 34,
                card.w - 22,
                20,
                Align::Left | Align::Inside,
            );
        }
        (None, false) => {
            draw::set_draw_color(colour(t.border));
            draw::draw_rounded_rect(x, y, card.w, card.h, 6);
            // Both lines are essential text: `text`, then `muted` (never
            // `faint`, which is for decoration).
            draw::set_draw_color(colour(t.text));
            draw::set_font(theme::fonts::chrome_font(), 14);
            draw::draw_text2(
                "No console selected",
                x + 14,
                y + 10,
                card.w - 24,
                22,
                Align::Left | Align::Inside,
            );
            draw::set_font(theme::fonts::chrome_font(), 12);
            draw::set_draw_color(colour(t.muted));
            draw::draw_text2(
                "Open one from Projects",
                x + 14,
                y + 34,
                card.w - 24,
                20,
                Align::Left | Align::Inside,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_row(
    x0: i32,
    y0: i32,
    destination: Destination,
    rect: Rect,
    state: &State,
    rail: bool,
    active: bool,
    hot: bool,
) {
    let t = tokens();
    let (x, y) = (x0 + rect.x, y0 + rect.y);
    if active {
        draw::set_draw_color(colour(if rail { t.accent_fill } else { t.row_selected }));
        draw::draw_rounded_rectf(x, y, rect.w, rect.h, 5);
        if !rail {
            // A bar as well as a fill: the active row is not shown by colour alone.
            draw::set_draw_color(colour(t.on_selected(t.accent_bright)));
            draw::draw_rounded_rectf(x, y, 3, rect.h, 1);
        } else {
            draw::set_draw_color(colour(t.accent_border));
            draw::draw_rounded_rect(x, y, rect.w, rect.h, 5);
        }
    } else if hot {
        draw::set_draw_color(colour(t.hover_fill));
        draw::draw_rounded_rectf(x, y, rect.w, rect.h, 5);
    }
    let live = state.enabled;
    let icon_ink = if !live {
        t.faint
    } else if active {
        if rail { t.link } else { t.on_selected(t.link) }
    } else {
        t.muted
    };
    if rail {
        icons::draw_in(destination.icon(), x, y, rect.w, rect.h, 20, icon_ink);
        return;
    }
    icons::draw_in(destination.icon(), x + 8, y, 26, rect.h, ICON, icon_ink);
    let ink = if !live {
        t.faint
    } else if active {
        t.on_selected(t.text_strong)
    } else {
        t.text
    };
    draw::set_draw_color(colour(ink));
    draw::set_font(
        if active {
            theme::fonts::chrome_bold_font()
        } else {
            theme::fonts::chrome_font()
        },
        15,
    );
    draw::draw_text2(
        destination.label(),
        x + 41,
        y,
        rect.w - 46,
        rect.h,
        Align::Left | Align::Inside,
    );
}


#[cfg(test)]
mod tests {
    use super::*;

    /// The key table of a keyboard session: Up/Down/Tab move along the destination
    /// list, Enter or Space opens one, Escape returns to the terminal; on a
    /// drill-in page Up/Down select sections, Tab goes to the page's controls and
    /// Escape or Left goes back.
    #[test]
    fn the_keyboard_session_key_table() {
        let nav = |key, shift| key_outcome(key, shift, false);
        assert_eq!(nav(Key::Down, false), KeyOutcome::Move(1));
        assert_eq!(nav(Key::Up, false), KeyOutcome::Move(-1));
        assert_eq!(nav(Key::Tab, false), KeyOutcome::Move(1));
        assert_eq!(nav(Key::Tab, true), KeyOutcome::Move(-1));
        assert_eq!(nav(Key::Home, false), KeyOutcome::Edge(false));
        assert_eq!(nav(Key::End, false), KeyOutcome::Edge(true));
        assert_eq!(nav(Key::Enter, false), KeyOutcome::Activate);
        assert_eq!(nav(Key::from_char(' '), false), KeyOutcome::Activate);
        assert_eq!(nav(Key::Escape, false), KeyOutcome::Exit);
        assert_eq!(nav(Key::from_char('x'), false), KeyOutcome::Ignore);
        let drill = |key, shift| key_outcome(key, shift, true);
        assert_eq!(drill(Key::Down, false), KeyOutcome::DrillStep(1));
        assert_eq!(drill(Key::Up, false), KeyOutcome::DrillStep(-1));
        assert_eq!(drill(Key::Tab, true), KeyOutcome::PageStep(-1));
        assert_eq!(drill(Key::Escape, false), KeyOutcome::DrillBack);
        assert_eq!(drill(Key::Left, false), KeyOutcome::DrillBack);
        assert_eq!(drill(Key::Enter, false), KeyOutcome::PagePress);
    }

    #[test]
    fn the_keyboard_stops_are_every_destination_then_search_then_settings() {
        let expanded = super::layout(246, 987, false, 0);
        let stops = keyboard_stops(&expanded);
        let destinations: Vec<Hit> = Destination::ALL.iter().map(|d| Hit::Destination(*d)).collect();
        assert_eq!(&stops[..destinations.len()], destinations.as_slice());
        assert_eq!(stops.last(), Some(&Hit::Settings), "Settings is last");
        assert!(!stops.contains(&Hit::Search), "the expanded sidebar has no search tile");
        let rail = keyboard_stops(&super::layout(64, 987, true, 0));
        assert!(rail.contains(&Hit::Search) && rail.contains(&Hit::Settings));
        // Stepping wraps, and a row that is not in the list restarts at the top.
        assert_eq!(step_keyboard(&stops, stops.last().copied(), 1), stops.first().copied());
        assert_eq!(step_keyboard(&stops, stops.first().copied(), -1), stops.last().copied());
        assert_eq!(step_keyboard(&stops, Some(Hit::Grip), 1), stops.first().copied());
        assert_eq!(step_keyboard(&[], None, 1), None);
    }

    /// The sidebar takes keyboard focus only for a session the chord started, so
    /// a click never routes keystrokes to it; a session ends by Escape (the
    /// keyboard goes back to the terminal), by losing focus, and by Enter on a
    /// destination, which opens it. Needs a display, so the work runs in a child
    /// copy of this test executable (FLTK cannot be shared between display tests).
    #[test]
    #[ignore = "requires a display: run under xvfb-run"]
    fn a_keyboard_session_enters_and_leaves_the_destination_list() {
        const CHILD: &str = "CYPRESS_SIDEBAR_KEYS_CHILD";
        const NAME: &str =
            "dynamic_panes::sidebar::tests::a_keyboard_session_enters_and_leaves_the_destination_list";
        if std::env::var_os(CHILD).is_none() {
            let output = std::process::Command::new(std::env::current_exe().expect("test exe"))
                .args(["--ignored", "--exact", NAME, "--nocapture", "--test-threads=1"])
                .env(CHILD, "1")
                .output()
                .expect("run the sidebar keys child");
            let log = String::from_utf8_lossy(&output.stderr);
            assert!(output.status.success(), "sidebar keys child failed:\n{log}");
            assert!(log.contains("sidebar-keys-ok"), "sidebar keys child did not finish:\n{log}");
            return;
        }
        use fltk::{input::Input, window::Window};
        let _app = app::App::default();
        let mut window = Window::new(0, 0, 640, 700, "Sidebar keys");
        let mut terminal = Input::new(300, 10, 200, 24, None);
        let mut sidebar = Sidebar::new();
        sidebar.widget.resize(0, 40, 246, 640);
        window.end();
        window.show();
        for _ in 0..10 {
            let _ = app::wait_for(0.02);
        }
        sidebar.set(|state| {
            state.enabled = true;
            state.settings_enabled = true;
            state.active = Destination::Specifications;
        });
        let clicks: Rc<RefCell<Vec<Click>>> = Rc::new(RefCell::new(Vec::new()));
        let seen = clicks.clone();
        sidebar.links.borrow_mut().activate = Box::new(move |click| seen.borrow_mut().push(click));
        terminal.take_focus().expect("the stand-in terminal takes focus");
        let terminal_ptr = terminal.as_widget_ptr();
        assert_eq!(app::focus().map(|w| w.as_widget_ptr()), Some(terminal_ptr));

        // Without a session the sidebar refuses the keyboard: a click on it, or
        // an attempt to focus it, leaves the terminal where it was.
        assert!(!sidebar.widget.take_focus().is_ok() || app::focus().map(|w| w.as_widget_ptr()) == Some(terminal_ptr));
        assert_eq!(app::focus().map(|w| w.as_widget_ptr()), Some(terminal_ptr));

        // The chord's session takes it, on the active destination.
        assert!(sidebar.begin_keyboard());
        assert_eq!(app::focus().map(|w| w.as_widget_ptr()), Some(sidebar.widget.as_widget_ptr()));
        assert_eq!(
            sidebar.state.borrow().keyboard,
            Some(Hit::Destination(Destination::Specifications))
        );

        // Down moves, Enter opens it, and nothing reaches the terminal.
        let mut widget = sidebar.widget.clone();
        assert!(session_key(&mut widget, &sidebar.state, &sidebar.links, Key::Down, false));
        assert_eq!(
            sidebar.state.borrow().keyboard,
            Some(Hit::Destination(Destination::Decisions))
        );
        assert!(session_key(&mut widget, &sidebar.state, &sidebar.links, Key::Enter, false));
        assert_eq!(
            clicks.borrow().last(),
            Some(&Click::Destination(Destination::Decisions))
        );

        // On a drill-in page Escape goes back, not out.
        sidebar.set(|state| state.browser_open = true);
        assert!(session_key(&mut widget, &sidebar.state, &sidebar.links, Key::Escape, false));
        assert_eq!(clicks.borrow().last(), Some(&Click::DrillBack));
        assert!(sidebar.state.borrow().keyboard.is_some(), "the session stays on the list");
        assert!(session_key(&mut widget, &sidebar.state, &sidebar.links, Key::Down, false));
        assert_eq!(clicks.borrow().last(), Some(&Click::DrillStep(1)));

        // Back on the list, Escape ends the session and asks for the terminal.
        sidebar.set(|state| state.browser_open = false);
        assert!(session_key(&mut widget, &sidebar.state, &sidebar.links, Key::Escape, false));
        assert_eq!(clicks.borrow().last(), Some(&Click::KeyboardExit));
        assert_eq!(sidebar.state.borrow().keyboard, None);

        // Losing the focus also ends a session, so no ring is left behind.
        assert!(sidebar.begin_keyboard());
        terminal.take_focus().expect("the terminal takes focus back");
        assert_eq!(sidebar.state.borrow().keyboard, None);
        eprintln!("sidebar-keys-ok");
    }

    /// Needs a display and xdotool. A press on blank space of the destination
    /// list (around the plant card, below the last row, between the rail's icons)
    /// does nothing visible: no repaint, no click reported, no focus change.
    #[test]
    #[ignore = "requires a display and xdotool: run under xvfb-run"]
    fn a_click_on_blank_space_of_the_list_and_the_rail_does_nothing() {
        const CHILD: &str = "CYPRESS_SIDEBAR_BLANK_CHILD";
        const NAME: &str =
            "dynamic_panes::sidebar::tests::a_click_on_blank_space_of_the_list_and_the_rail_does_nothing";
        if std::env::var_os(CHILD).is_none() {
            let output = std::process::Command::new(std::env::current_exe().expect("test exe"))
                .args(["--ignored", "--exact", NAME, "--nocapture", "--test-threads=1"])
                .env(CHILD, "1")
                .output()
                .expect("run the blank-click child");
            let log = String::from_utf8_lossy(&output.stderr);
            assert!(output.status.success(), "blank-click child failed:\n{log}");
            assert!(log.contains("sidebar-blank-ok"), "child did not finish:\n{log}");
            return;
        }
        use crate::dynamic_panes::drill::support;
        let _app = app::App::default();
        // A tooltip popping up over the window is not what is being compared.
        fltk::misc::Tooltip::disable();
        let mut window = Window::new(0, 0, 400, 700, "Sidebar blank");
        let mut field = fltk::input::Input::new(300, 10, 90, 24, None);
        let mut sidebar = Sidebar::new();
        let mut widget = sidebar.widget.clone();
        window.add(&widget);
        window.end();
        window.show();
        sidebar.set(|state| {
            state.enabled = true;
            state.settings_enabled = true;
            state.plant = Some(Plant {
                name: "plant".into(),
                branch: Some("main".into()),
                graph: true,
                root: "/tmp/plant".into(),
            });
            state.active = Destination::Specifications;
        });
        let clicks: Rc<RefCell<Vec<Click>>> = Rc::new(RefCell::new(Vec::new()));
        let seen = clicks.clone();
        sidebar.links.borrow_mut().activate = Box::new(move |click| seen.borrow_mut().push(click));
        field.take_focus().expect("the field takes focus");
        let focused = app::focus().map(|w| w.as_widget_ptr());
        for rail in [false, true] {
            let width = if rail { RAIL_WIDTH } else { EXPANDED_WIDTH };
            sidebar.set(|state| state.collapsed = rail);
            widget.resize(0, 0, width, 700);
            window.redraw();
            support::pump();
            let layout = layout(width, 700, rail, 0);
            let state = sidebar.state.borrow().clone();
            let mut blanks = Vec::new();
            for y in (4..696).step_by(23) {
                for x in (4..width - 10).step_by(19) {
                    if layout.hit(x, y).is_none() && blanks.len() < 400 {
                        blanks.push((x, y));
                    }
                }
            }
            assert!(blanks.len() >= 5, "rail={rail}: too few blank points");
            // Spread over the list: first, a few between, the last.
            let step = (blanks.len() / 8).max(1);
            let picks: Vec<(i32, i32)> = blanks.iter().copied().step_by(step).collect();
            let _ = state;
            support::move_to(&window, picks[0].0, picks[0].1);
            let before = support::snapshot(&mut window);
            for (x, y) in picks {
                support::click_at(&window, x, y);
                let after = support::snapshot(&mut window);
                assert_eq!(
                    support::first_difference(&before, &after, window.w()),
                    None,
                    "rail={rail}: a click on blank space at {x},{y} repainted something"
                );
                assert_eq!(sidebar.state.borrow().active, Destination::Specifications);
            }
            assert!(clicks.borrow().is_empty(), "rail={rail}: blank space reported {:?}", clicks.borrow());
            assert_eq!(app::focus().map(|w| w.as_widget_ptr()), focused);
        }
        window.hide();
        eprintln!("sidebar-blank-ok");
    }

    #[test]
    fn every_inspector_section_belongs_to_exactly_one_destination() {
        let all = [
            Section::Overview,
            Section::Specifications,
            Section::Development,
            Section::DefaultPlan,
            Section::AuthoredPlanRows,
            Section::Decisions,
            Section::Design,
            Section::Verification,
            Section::RecordedEvidence,
            Section::RecordedBatchRows,
            Section::CycleReadiness,
            Section::RecordedUsage,
            Section::Evaluations,
            Section::Sessions,
            Section::Api,
            Section::Data,
            Section::KnowledgeGraph,
            Section::Architecture,
            Section::Runbooks,
            Section::Documents,
            Section::Search,
        ];
        for section in all {
            let owners: Vec<_> = Destination::ALL
                .into_iter()
                .filter(|destination| destination.sections().contains(&section))
                .collect();
            assert_eq!(owners.len(), 1, "{section:?} is owned by {owners:?}");
            assert_eq!(Destination::of(section), owners[0]);
        }
        // The groups cover the same sections, no more.
        let grouped: usize = Destination::ALL
            .into_iter()
            .map(|destination| destination.sections().len())
            .sum();
        assert_eq!(grouped, all.len());
    }

    #[test]
    fn a_destination_opens_its_own_primary_section() {
        for destination in Destination::ALL {
            assert_eq!(destination.sections()[0], destination.primary());
            assert_eq!(Destination::of(destination.primary()), destination);
        }
    }

    #[test]
    fn destination_labels_and_tooltips_agree() {
        for destination in Destination::ALL {
            assert_eq!(
                destination.tooltip().to_str().unwrap(),
                destination.label(),
                "{destination:?}"
            );
        }
    }

    fn fixed(text: &str) -> i32 {
        text.chars().count() as i32 * 7
    }

    #[test]
    fn long_paths_shorten_in_the_middle_and_keep_both_ends() {
        let fits = |width: i32| move |text: &str| fixed(text) <= width;
        let path = "/home/someone/projects/application-with-a-long-name";
        assert_eq!(ellipsise_middle(path, &fits(1000)), path);
        for width in [100, 140, 200, 260] {
            let shown = ellipsise_middle(path, &fits(width));
            assert!(fixed(&shown) <= width, "{shown:?} at {width}");
            assert!(shown.contains('…'), "{shown:?}");
            assert!(shown.starts_with('/'), "{shown:?}");
            assert!(shown.ends_with('e'), "{shown:?} keeps the folder name's end");
        }
        // Nothing fits: the ellipsis alone, never a panic.
        assert_eq!(ellipsise_middle(path, &fits(1)), "…");
        assert_eq!(ellipsise_middle("", &fits(1)), "");
    }

    #[test]
    fn the_width_is_clamped_to_the_window_and_the_minimum() {
        assert_eq!(clamp_width(100, 1440), MIN_EXPANDED);
        assert_eq!(clamp_width(246, 1440), 246);
        assert_eq!(clamp_width(9999, 1440), 648, "45 percent of the window");
        assert_eq!(clamp_width(9999, 3440), 1548);
        assert_eq!(clamp_width(EXPANDED_WIDTH, 3440), EXPANDED_WIDTH);
        // A tiny window still allows the minimum.
        assert_eq!(clamp_width(246, 400), MIN_EXPANDED);
        let mut state = State::default();
        state.window_width = 1440;
        assert_eq!(state.current_width(), EXPANDED_WIDTH);
        state.collapsed = true;
        assert_eq!(state.current_width(), RAIL_WIDTH);
    }

    fn no_overlap(layout: &Layout, label: &str) {
        let mut rects: Vec<(String, Rect)> = Vec::new();
        for (name, rect) in [
            ("toggle", layout.toggle),
            ("card", layout.card),
            ("search", layout.search),
            ("root_label", layout.root_label),
            ("root_path", layout.root_path),
            ("settings", layout.settings),
        ] {
            if let Some(rect) = rect {
                rects.push((name.into(), rect));
            }
        }
        for (i, (a_name, a)) in rects.iter().enumerate() {
            for (b_name, b) in &rects[i + 1..] {
                let apart = a.x + a.w <= b.x
                    || b.x + b.w <= a.x
                    || a.y + a.h <= b.y
                    || b.y + b.h <= a.y;
                assert!(apart, "{label}: {a_name} {a:?} overlaps {b_name} {b:?}");
            }
        }
        // Rows stay inside the viewport horizontally and never reach the
        // bottom block.
        let bottom = layout
            .root_label
            .map(|rect| rect.y)
            .unwrap_or(i32::MAX);
        assert!(layout.viewport.bottom() <= bottom, "{label}: viewport reaches the bottom block");
    }

    #[test]
    fn nothing_overlaps_at_any_sidebar_size_the_window_allows() {
        for height in (240..=1100).step_by(13) {
            for rail in [false, true] {
                for width in [if rail { RAIL_WIDTH } else { MIN_EXPANDED }, 246, 400, 700] {
                    if rail && width != RAIL_WIDTH {
                        continue;
                    }
                    let layout = layout(width, height, rail, 0);
                    no_overlap(&layout, &format!("{width}x{height} rail={rail}"));
                }
            }
        }
    }

    #[test]
    fn at_the_reference_size_the_rows_match_the_mockups() {
        // Mockup 01: the sidebar is 246 wide and 987 high; the first row is
        // at 215 - 59 = 156 and rows repeat every 43 px, 38 px tall.
        let layout = layout(246, 987, false, 0);
        assert_eq!(layout.rows.len(), 11);
        assert_eq!(layout.rows[0].1, Rect::new(8, 156, 230, 38));
        assert_eq!(layout.rows[1].1.y, 156 + 43);
        assert!(layout.root_label.is_some(), "the plant root fits at full height");
        assert_eq!(layout.content_height, 11 * 43);
        // The rail: mockup 03 has 36 px tiles every 48 px from 133.
        let rail = super::layout(64, 987, true, 0);
        assert_eq!(rail.rows[0].1, Rect::new(14, 133, 36, 36));
        assert_eq!(rail.rows[1].1.y, 133 + 48);
        assert!(rail.search.is_some());
    }

    #[test]
    fn the_rail_shrinks_its_avatar_rather_than_scroll_when_that_makes_every_icon_fit() {
        // 630 px high leaves too little under the full avatar tile for eleven
        // icons, but enough under the small one.
        let rail = layout(64, 630, true, 0);
        let small = rail.card.expect("the rail always shows the plant tile");
        assert!(small.h < RAIL_TILE, "the avatar shrinks first");
        assert!(rail.content_height <= rail.viewport.h, "every icon is visible");
        // With room for everything the avatar stays.
        assert!(layout(64, 987, true, 0).card.is_some());
        // The same holds for the expanded sidebar's plant card: it stays while
        // the rows fit under it, even compressed.
        assert!(layout(246, 700, false, 0).card.is_some());
    }

    #[test]
    fn short_windows_compress_then_drop_the_root_then_scroll() {
        let tall = layout(246, 987, false, 0);
        let medium = layout(246, 640, false, 0);
        let short = layout(246, 330, false, 0);
        let tiny = layout(246, 244, false, 0);
        // Compressed rows still all fit and are all reachable.
        assert!(medium.rows[1].1.y - medium.rows[0].1.y < 43);
        assert!(medium.content_height <= medium.viewport.h);
        // The root block goes before the rows scroll.
        assert!(tall.root_label.is_some());
        assert!(short.root_label.is_none() || short.content_height <= short.viewport.h);
        // At the smallest window the rows scroll, and the scroll is bounded.
        assert!(tiny.content_height > tiny.viewport.h);
        let scrolled = layout(246, 244, false, 10_000);
        let last = scrolled.rows.last().unwrap().1;
        assert!(
            last.bottom() <= scrolled.viewport.bottom() + ROW_GAP,
            "the last row can be scrolled fully into view: {last:?} vs {:?}",
            scrolled.viewport
        );
    }

    #[test]
    fn hit_testing_finds_each_target_and_nothing_in_the_gaps() {
        let layout = layout(246, 987, false, 0);
        let centre = |rect: Rect| (rect.x + rect.w / 2, rect.y + rect.h / 2);
        for (destination, rect) in &layout.rows {
            let (x, y) = centre(*rect);
            assert_eq!(layout.hit(x, y), Some(Hit::Destination(*destination)));
        }
        let (x, y) = centre(layout.toggle.unwrap());
        assert_eq!(layout.hit(x, y), Some(Hit::Toggle));
        // The gap between two rows is not a row.
        let gap = layout.rows[0].1.bottom() + 1;
        assert_eq!(layout.hit(100, gap), None);
        // The right edge is the resize grip.
        assert_eq!(layout.hit(246 - 2, 400), Some(Hit::Grip));
        // The rail has no grip.
        let rail = super::layout(64, 987, true, 0);
        assert_eq!(rail.hit(64 - 2, 400), None);
        let (x, y) = centre(rail.search.unwrap());
        assert_eq!(rail.hit(x, y), Some(Hit::Search));
        // The Settings row (expanded) and the gear tile (rail) sit at the very
        // bottom, answer their own clicks, and clear the plant root above them.
        let (x, y) = centre(layout.settings.unwrap());
        assert_eq!(layout.hit(x, y), Some(Hit::Settings));
        let (x, y) = centre(rail.settings.unwrap());
        assert_eq!(rail.hit(x, y), Some(Hit::Settings));
        let root = layout.root_path.unwrap();
        assert!(root.bottom() <= layout.settings.unwrap().y);
        assert!(rail.settings.unwrap().y > rail.search.unwrap().bottom());
    }

    #[test]
    fn the_settings_row_is_inert_until_the_panel_exists() {
        let mut state = State::default();
        assert!(!enabled(Hit::Settings, &state));
        state.settings_enabled = true;
        assert!(enabled(Hit::Settings, &state));
        // It never depends on a plant being selected.
        assert!(!state.enabled);
    }

    #[test]
    fn rows_outside_the_viewport_are_not_clickable() {
        // At the smallest window the rows overflow; a row scrolled out of
        // sight must not answer clicks aimed at the controls beneath it.
        let layout = layout(246, 244, false, 0);
        let below = layout.rows.last().unwrap().1;
        assert!(below.y >= layout.viewport.bottom());
        assert_ne!(
            layout.hit(below.x + 5, below.y + 5),
            Some(Hit::Destination(Destination::AllDocuments))
        );
    }

    #[test]
    fn a_narrow_window_starts_collapsed_and_a_wide_one_expands_again() {
        let mut state = State::default();
        state.sync_window(1440);
        assert!(!state.collapsed, "wide windows start expanded");
        // Shrinking below the breakpoint collapses automatically...
        state.sync_window(1000);
        assert!(state.collapsed);
        assert!(!state.user_collapsed, "an automatic collapse is not saved");
        // ...and growing back undoes only the automatic collapse.
        state.sync_window(1500);
        assert!(!state.collapsed);

        // Opening narrow starts on the rail.
        let mut narrow = State::default();
        narrow.sync_window(900);
        assert!(narrow.collapsed && !narrow.user_collapsed);
        // The user expands it by hand: it stays expanded while narrow...
        narrow.toggle();
        assert!(!narrow.collapsed && !narrow.user_collapsed);
        narrow.sync_window(850);
        assert!(!narrow.collapsed, "no new crossing, so no new automatic collapse");
        // ...and a new crossing downward collapses it again.
        narrow.sync_window(1300);
        narrow.sync_window(1000);
        assert!(narrow.collapsed);

        // A manual collapse survives growing the window.
        let mut manual = State::default();
        manual.sync_window(1440);
        manual.toggle();
        assert!(manual.collapsed && manual.user_collapsed);
        manual.sync_window(1000);
        manual.sync_window(1600);
        assert!(manual.collapsed, "a collapse the user chose is kept");
    }

    /// The page (nav or drill-in), the destination and its section belong to the
    /// sidebar state alone, and only Back or a deliberate destination pick moves
    /// them: collapsing, expanding, resizing and the pointer never do.
    #[test]
    fn collapse_expand_resize_and_pointer_events_keep_the_page() {
        let mut state = State::default();
        state.enabled = true;
        state.sync_window(1440);
        state.active = Destination::Development;
        state.browser_open = true;
        let page = |state: &State| (state.active, state.browser_open);
        let kept = page(&state);
        state.toggle();
        assert!(state.collapsed);
        assert_eq!(page(&state), kept, "collapsing keeps the page");
        state.toggle();
        assert!(!state.collapsed);
        assert_eq!(page(&state), kept, "expanding keeps the page");
        for width in [1000, 700, 1300, 1600, 900] {
            state.sync_window(width);
            assert_eq!(page(&state), kept, "a resize to {width} keeps the page");
        }
        state.restore(Some(true), Some(300));
        state.restore(Some(false), None);
        assert_eq!(page(&state), kept, "restoring a layout keeps the page");

        // Hover, leave and a press on blank space never touch it either.
        let layout = layout(state.current_width(), 700, false, 0);
        let blank = (200, layout.viewport.y + layout.viewport.h + 1);
        assert_eq!(layout.hit(blank.0, blank.1), None);
        state.hover = None;
        state.pressed = None;
        assert_eq!(page(&state), kept);

        // A destination pick (what the click handler reports) is the other way.
        assert_eq!(
            Destination::of(Destination::Verification.primary()),
            Destination::Verification
        );
    }

    #[test]
    fn a_saved_layout_is_restored_field_by_field_and_clamped() {
        let mut state = State::default();
        state.restore(Some(true), Some(320));
        assert!(state.collapsed && state.user_collapsed);
        assert_eq!(state.width, 320);
        state.restore(None, None);
        assert!(state.collapsed && state.width == 320, "missing fields change nothing");
        state.restore(Some(false), Some(10));
        assert!(!state.collapsed);
        assert_eq!(state.width, MIN_EXPANDED, "a tiny saved width is raised");
        // The width a window allows still caps what is shown.
        state.restore(None, Some(1500));
        state.window_width = 1000;
        assert_eq!(state.current_width(), 450);
    }

    #[test]
    fn a_drag_moves_the_edge_by_the_pointer_within_the_range_and_a_double_click_resets() {
        let mut state = State::default();
        state.sync_window(1440);
        let start = state.current_width();
        assert!(state.drag_width(start, 120));
        assert_eq!(state.current_width(), EXPANDED_WIDTH + 120);
        assert!(!state.drag_width(start, 120), "the same drag twice changes nothing");
        assert!(state.drag_width(start, -5000));
        assert_eq!(state.current_width(), MIN_EXPANDED);
        assert!(state.drag_width(start, 5000));
        assert_eq!(state.current_width(), 648);
        assert!(state.reset_width());
        assert_eq!(state.current_width(), EXPANDED_WIDTH);
        assert!(!state.reset_width(), "a reset at the starting width changes nothing");
        // The window caps a wide choice made in a wide window; growing the
        // window back shows it again.
        state.sync_window(3440);
        state.drag_width(EXPANDED_WIDTH, 1000);
        assert_eq!(state.current_width(), 1280);
        state.sync_window(1440);
        assert_eq!(state.current_width(), 648);
        state.sync_window(3440);
        assert_eq!(state.current_width(), 1280);
    }

    #[test]
    fn the_plant_card_line_names_the_branch_and_the_kind() {
        let mut plant = Plant {
            name: "Application".into(),
            branch: Some("main".into()),
            graph: true,
            root: "~/projects/application".into(),
        };
        assert_eq!(plant.line(), "main · Project graph");
        plant.branch = None;
        assert_eq!(plant.line(), "Project graph");
        plant.graph = false;
        assert_eq!(plant.line(), "Folder");
        assert_eq!(plant.initial(), "A");
        plant.name = "  ".into();
        assert_eq!(plant.initial(), "?");
        plant.name = "élan".into();
        assert_eq!(plant.initial(), "É");
    }

    /// Needs a display. Pressing and releasing on the sidebar must leave the
    /// keyboard focus where it was and must not move the window's ownership
    /// epoch (an epoch move cancels a launch in progress: the failure fixed in
    /// the launch-focus change). The sidebar never accepts focus.
    #[test]
    #[ignore = "requires a display: run under xvfb-run"]
    fn clicking_the_sidebar_never_moves_focus_or_ownership() {
        // FLTK is not safe to initialise from several display tests in one
        // process, so the real work runs in a child copy of this executable.
        const CHILD: &str = "CYPRESS_SIDEBAR_FOCUS_CHILD";
        if std::env::var_os(CHILD).is_none() {
            let output = std::process::Command::new(std::env::current_exe().expect("test exe"))
                .args([
                    "--ignored",
                    "--exact",
                    "dynamic_panes::sidebar::tests::clicking_the_sidebar_never_moves_focus_or_ownership",
                    "--nocapture",
                    "--test-threads=1",
                ])
                .env(CHILD, "1")
                .output()
                .expect("run the focus child");
            let log = String::from_utf8_lossy(&output.stderr);
            assert!(output.status.success(), "focus child failed:\n{log}");
            assert!(log.contains("sidebar-focus-ok"), "focus child did not finish:\n{log}");
            return;
        }
        let _app = app::App::default();
        let mut window = Window::new(0, 0, 640, 480, "Sidebar focus");
        let mut field = fltk::input::Input::new(300, 60, 200, 24, None);
        let sidebar = Sidebar::new();
        let mut widget = sidebar.widget.clone();
        widget.resize(0, 0, EXPANDED_WIDTH, 480);
        window.add(&widget);
        window.end();
        window.show();
        for _ in 0..10 {
            let _ = app::wait_for(0.02);
        }
        field.take_focus().expect("the field takes focus");
        let focus = Rc::new(Focus::default());
        focus.attach_window(&window);
        let owner_epoch = focus.ownership.epoch();
        assert!(focus.observe_window());
        let observer = focus.clone();
        let clicks = Rc::new(RefCell::new(0));
        let count = clicks.clone();
        sidebar.links.borrow_mut().activate = Box::new(move |_| {
            observer.observe_window();
            *count.borrow_mut() += 1;
        });
        let before = app::focus().map(|w| w.as_widget_ptr());
        assert_eq!(before, Some(field.as_widget_ptr()));
        for event in [
            Event::Enter,
            Event::Move,
            Event::Push,
            Event::Drag,
            Event::Released,
            Event::MouseWheel,
            Event::Leave,
        ] {
            let _ = app::handle(event, &window);
        }
        assert_eq!(
            app::focus().map(|w| w.as_widget_ptr()),
            before,
            "a click on the sidebar must leave the keyboard focus where it was"
        );
        assert!(widget.take_focus().is_err(), "the sidebar never accepts focus");
        assert!(focus.observe_window());
        assert_eq!(focus.ownership.epoch(), owner_epoch);
        window.hide();
        eprintln!("sidebar-focus-ok");
    }

    #[test]
    fn root_tooltips_are_bounded_and_reused() {
        // A control character never reaches FLTK's tooltip text. Checked first:
        // the cache is per thread and the loop below fills it.
        assert_eq!(root_tip("/tmp/a\nb").to_str().unwrap(), "/tmp/ab");
        let first = root_tip("/tmp/one");
        assert_eq!(first, root_tip("/tmp/one"), "the same root reuses its tip");
        assert_eq!(first.to_str().unwrap(), "/tmp/one");
        for i in 0..100 {
            let _ = root_tip(&format!("/tmp/many/{i}"));
        }
        ROOT_TIPS.with(|tips| assert!(tips.borrow().len() <= 64));
    }
}
