//! The reference's top bar: logo, Workspace and Projects tabs, the workspace
//! switcher, a search field, the plants and consoles counter and the icon
//! buttons of the right cluster (among them battery saving, which folds into
//! the overflow menu where the bar is narrow).
//!
//! One custom-drawn widget with its own hit testing, so it never takes keyboard
//! focus (a click on the bar must not route keystrokes anywhere, and must not
//! disturb a launch in progress). It draws from the interface tokens at draw
//! time, so a theme change needs only a redraw. It performs no action itself:
//! a click calls the link installed by `run()`, which forwards to the existing
//! controls and their focus and ownership gates.
//!
//! Window minimise, maximise and close stay with the operating system.
use super::menu_popup;
use super::*;
use crate::icons::{self, Icon};
use crate::theme::tokens::tokens;
use fltk::{enums::Color, widget::Widget};

/// Height of the Full bar at 1x logical pixels. The mockups use 58 at 1920 wide.
pub(super) const TOP_BAR_HEIGHT: i32 = 58;

/// The bar's height, chosen in Settings › Interface and saved as
/// `appearance.top_bar_height` (SPEC-0002 §4.6). A density setting, never
/// interface scaling: Half changes only vertical sizes; every width, gap,
/// breakpoint, text and icon size stays as at Full, so the same window width
/// shows the same controls at the same x (design leaf
/// `workspace-top-bar-half-height.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum BarHeight {
    #[default]
    Full,
    Half,
}

/// The vertical sizes of one height: the bar, its controls and the fixed
/// offsets drawn inside it. Controls are centred with `(bar - h) / 2`.
struct Sizes {
    bar: i32,
    /// Icon buttons (always [`BUTTON`] wide).
    button: i32,
    tab: i32,
    search: i32,
    /// Workspace chips, `+`, `×` and the folded switcher.
    chip: i32,
    /// The dividers run from this far below the top to this far above the bottom.
    divider_inset: i32,
    /// The tree mark's glyph, drawn centred in its [`MARK_WIDTH`] slot.
    mark: i32,
    /// The workspace name editor's vertical inset inside the shown chip.
    editor_inset: i32,
}

impl BarHeight {
    fn sizes(self) -> Sizes {
        match self {
            BarHeight::Full => Sizes {
                bar: TOP_BAR_HEIGHT,
                button: BUTTON,
                tab: 36,
                search: 32,
                chip: CHIP,
                divider_inset: 16,
                mark: MARK_WIDTH,
                editor_inset: 3,
            },
            // 28 usable rows over the 1 px border line: 26 for buttons, tabs
            // and search (1 above), 24 for chips (2 above, where the activity
            // dot is drawn), the mark at 20 so its strokes clear both edges.
            BarHeight::Half => Sizes {
                bar: 29,
                button: 26,
                tab: 26,
                search: 26,
                chip: 24,
                divider_inset: 6,
                mark: 20,
                editor_inset: 2,
            },
        }
    }

    /// The bar's height in logical px.
    pub(super) fn px(self) -> i32 {
        self.sizes().bar
    }

    /// How far the workspace name editor sits inside the shown chip, top and
    /// bottom: 22 px tall at Full, 20 at Half (room for descenders).
    pub(super) fn editor_inset(self) -> i32 {
        self.sizes().editor_inset
    }

    /// Where a menu opened from the bar (More, the folded switcher) puts its
    /// top: 6 px below a Full button's bottom, or the Half bar's bottom line,
    /// so it never covers the buttons.
    pub(super) fn menu_top(self) -> i32 {
        match self {
            BarHeight::Full => TOP_BAR_HEIGHT - 6,
            BarHeight::Half => self.px() - 1,
        }
    }

    /// The height in effect. The run loop owns the choice and sets it here;
    /// every layout that sits under the bar reads it.
    pub(super) fn current() -> Self {
        CURRENT.with(Cell::get)
    }

    pub(super) fn set_current(self) {
        CURRENT.with(|current| current.set(self));
    }
}

thread_local! {
    static CURRENT: Cell<BarHeight> = const { Cell::new(BarHeight::Full) };
}

/// The bar's height in effect, in logical px.
pub(super) fn height() -> i32 {
    BarHeight::current().px()
}

const PAD: i32 = 12;
const GAP: i32 = 6;
const BUTTON: i32 = 34;
const ICON: i32 = 18;
const SEARCH_MAX: i32 = 433;
/// Below this width the search hint text is hidden (it is never drawn at Half,
/// where it would be the bar's only text below WCAG AA).
const HINT_BREAKPOINT: i32 = 1100;
/// Below this width the search field collapses to an icon.
const SEARCH_ICON_BREAKPOINT: i32 = 900;
/// Below this width the wordmark and the counter text are dropped.
const COMPACT_BREAKPOINT: i32 = 1000;
const MARK_WIDTH: i32 = 28;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Item {
    Workspace,
    Projects,
    /// The Bookmarks panel: plain terminals reopened in folders without a plant.
    /// It is the first element to go as the bar narrows (the overflow menu
    /// keeps the way in).
    Bookmarks,
    Search,
    Theme,
    LeftSidebar,
    RightInspector,
    Settings,
    /// Battery saving (the power saving mode Settings also switches): a toggle,
    /// shown on while the environment forces the mode on. It folds into the
    /// overflow menu before the search field loses its icon.
    Battery,
    /// New console in the project of the selected console, or the Projects
    /// launcher when there is none.
    NewConsole,
    /// New plain terminal: the user's shell in the home folder, in no project.
    NewTerminal,
    /// The overflow menu: Next console, Arrange panes, Terminal references.
    More,
    /// A chip of the workspace switcher: show workspace N (from 0). The shown
    /// workspace's chip carries its name, and a click on it renames it.
    Space(u8),
    /// The switcher's "+": a new workspace.
    AddSpace,
    /// The × beside the shown workspace's chip while there is more than one: close
    /// it, after the confirmation card.
    CloseSpace,
    /// The switcher folded into one chip where the bar is narrow: a menu of the
    /// workspaces.
    SpaceMenu,
}

/// The chips' tooltips. Static text, one per workspace the chords reach.
const SPACE_TIPS: [&std::ffi::CStr; crate::pane_layout::MAX_WORKSPACES] = [
    c"Workspace 1 (Ctrl+Shift+1). Click the shown one to rename it",
    c"Workspace 2 (Ctrl+Shift+2). Click the shown one to rename it",
    c"Workspace 3 (Ctrl+Shift+3). Click the shown one to rename it",
    c"Workspace 4 (Ctrl+Shift+4). Click the shown one to rename it",
    c"Workspace 5 (Ctrl+Shift+5). Click the shown one to rename it",
    c"Workspace 6 (Ctrl+Shift+6). Click the shown one to rename it",
    c"Workspace 7 (Ctrl+Shift+7). Click the shown one to rename it",
    c"Workspace 8 (Ctrl+Shift+8). Click the shown one to rename it",
    c"Workspace 9 (Ctrl+Shift+9). Click the shown one to rename it",
];

impl Item {
    /// Static text: FLTK keeps the pointer it is given for a tooltip.
    pub(super) fn tooltip(self, mac: bool) -> &'static std::ffi::CStr {
        match (self, mac) {
            (Item::Workspace, _) => c"Workspace: return to the consoles",
            (Item::Projects, _) => shortcuts::tooltip(
                "Projects: open a project in a new console", PaneCommand::Projects,
            ),
            (Item::Bookmarks, _) => shortcuts::tooltip(
                "Bookmarks: reopen a plain terminal in a folder", PaneCommand::Bookmarks,
            ),
            (Item::Search, false) => c"Search in active plant (Ctrl+Shift+K)",
            (Item::Search, true) => c"Search in active plant (Cmd+Shift+K)",
            (Item::Theme, _) => match theme::Theme::current().next() {
                theme::Theme::Dark => c"Switch to the Dark interface",
                theme::Theme::Light => c"Switch to the Light interface",
                theme::Theme::HighContrast => c"Switch to the High contrast interface",
            },
            (Item::Settings, _) => shortcuts::tooltip(
                "Settings: theme, palette, text size, scrollback", PaneCommand::Settings,
            ),
            // The state-dependent text is `State::tooltip`'s; this is the fallback.
            (Item::Battery, _) => c"Battery saving",
            (Item::LeftSidebar, _) => {
                c"Show or hide the plant navigation (Ctrl+Shift+F9)"
            }
            (Item::RightInspector, _) => {
                shortcuts::tooltip("Show or hide the document inspector", PaneCommand::Inspector)
            }
            (Item::NewConsole, _) => shortcuts::tooltip(
                "New console in this project, or Projects when none is selected", PaneCommand::New,
            ),
            (Item::NewTerminal, _) => shortcuts::tooltip(
                "New terminal in your home folder, in no project", PaneCommand::NewTerminal,
            ),
            (Item::More, _) => c"More: next console, arrange panes, terminal references",
            (Item::Space(index), _) => SPACE_TIPS[usize::from(index).min(SPACE_TIPS.len() - 1)],
            (Item::AddSpace, _) => c"New workspace: another arrangement of terminals",
            (Item::CloseSpace, _) => shortcuts::tooltip(
                "Close this workspace (asks first)", PaneCommand::Workspace(WorkspaceCommand::Close),
            ),
            (Item::SpaceMenu, _) => c"Workspaces: show another one or add one (Ctrl+Shift+1 to 9)",
        }
    }
}

/// The search shortcut hint. Plain Ctrl+K stays with the terminal (readline).
pub(super) fn search_shortcut_label(mac: bool) -> &'static str {
    if mac {
        "Cmd+Shift+K"
    } else {
        "Ctrl+Shift+K"
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct State {
    pub(super) plants: usize,
    pub(super) consoles: usize,
    /// The Projects tab is the active one (the launch form is open).
    pub(super) projects_open: bool,
    /// The Bookmarks panel is open.
    pub(super) bookmarks_open: bool,
    pub(super) left_open: bool,
    pub(super) right_open: bool,
    pub(super) dark: bool,
    pub(super) search_enabled: bool,
    pub(super) right_enabled: bool,
    pub(super) left_enabled: bool,
    pub(super) theme_enabled: bool,
    /// Plain terminals can be opened (a registered-mode workspace).
    pub(super) terminal_enabled: bool,
    /// The Settings panel is open.
    pub(super) settings_open: bool,
    pub(super) settings_enabled: bool,
    /// Power saving mode is on (the value the Settings switch shows).
    pub(super) power_saving: bool,
    /// `CYPRESS_WORKSPACE_POWER_SAVING` forces the mode on: the button shows on
    /// and a click does nothing.
    pub(super) power_saving_forced: bool,
    /// At least one entry of the overflow menu can act now.
    pub(super) more_enabled: bool,
    /// Consoles with output waiting; a badge on the overflow button when above 0.
    pub(super) attention: usize,
    hover: Option<Item>,
    pressed: Option<Item>,
}

impl State {
    /// The tooltip of `item` in this state: the battery button says what it is
    /// and what a click does. Other items use their current shortcut.
    pub(super) fn tooltip(&self, item: Item, mac: bool) -> &'static std::ffi::CStr {
        match item {
            Item::Battery if self.power_saving_forced => {
                c"Battery saving: on (forced by the environment, CYPRESS_WORKSPACE_POWER_SAVING)"
            }
            Item::Battery if self.power_saving => c"Battery saving: on (click to turn off)",
            Item::Battery => c"Battery saving: off (click to turn on)",
            _ => item.tooltip(mac),
        }
    }
}

/// The text of the counter, with singular forms.
pub(super) fn counter_text(plants: usize, consoles: usize) -> String {
    let plant = if plants == 1 { "plant" } else { "plants" };
    let console = if consoles == 1 { "console" } else { "consoles" };
    format!("{plants} {plant} · {consoles} {console}")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Rect {
    pub(super) x: i32,
    pub(super) y: i32,
    pub(super) w: i32,
    pub(super) h: i32,
}

impl Rect {
    fn contains(self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

/// What the workspace switcher shows: each workspace's name and whether a
/// console in it rang the bell or exited while it was hidden, the shown one, and
/// whether another can be added. Kept apart from [`State`] so the per-turn
/// update compares it in place and allocates nothing while nothing changed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Switcher {
    pub(super) spaces: Vec<(String, bool)>,
    pub(super) current: usize,
    pub(super) can_add: bool,
    /// The workspace whose name is being edited in place: its chip grows so the
    /// editor fits inside it. Set by the name editor, kept across updates.
    pub(super) renaming: Option<usize>,
}

/// A number chip and the "+" chip: square at Full, 24 tall at Half.
const CHIP: i32 = 28;
const CHIP_GAP: i32 = 4;
/// The shown workspace's name is cut to this width in its chip.
const CHIP_NAME_MAX: i32 = 120;
/// While its name is edited the shown chip's name area is at least this wide,
/// and when the bar is tight, no narrower than [`RENAME_NAME_MIN`] if it can help.
pub(super) const RENAME_NAME_WIDTH: i32 = 160;
const RENAME_NAME_MIN: i32 = 80;
/// The folded switcher: the shown number and a chevron.
const CHIP_FOLDED: i32 = 40;
/// Space between the tabs and the switcher.
const SWITCHER_LEAD: i32 = 10;

/// The switcher's chips and their widths, in order. `room` is the width the
/// chips may take in all; the chip being renamed grows for the editor only as
/// far as it fits (never below [`RENAME_NAME_MIN`] of name area).
fn switcher_chips(switcher: &Switcher, measure: &Measure, room: i32) -> Vec<(Item, i32)> {
    let mut chips: Vec<(Item, i32)> = switcher
        .spaces
        .iter()
        .enumerate()
        .map(|(index, (name, _))| {
            let item = Item::Space(index as u8);
            if index == switcher.current {
                let number = (measure.text)(&format!("{}", index + 1), 13, true);
                let name = (measure.text)(name, 13, false).min(CHIP_NAME_MAX);
                (item, 10 + number + 8 + name + 12)
            } else {
                (item, CHIP)
            }
        })
        .collect();
    if switcher.can_add {
        chips.push((Item::AddSpace, CHIP));
    }
    // The × comes last, after "+", so nothing a slip could miss sits beside it.
    // The last workspace cannot close, so it has no ×.
    if switcher.spaces.len() > 1 {
        chips.push((Item::CloseSpace, CHIP));
    }
    // The chip being renamed grows so the editor fits inside it: its name area
    // becomes the editor width, or what the bar leaves, never narrower than the
    // name it already had nor (when the room allows) the editor minimum.
    if let Some(index) = switcher.renaming.filter(|index| *index == switcher.current) {
        let spare = room - chips_width(&chips);
        if let Some((_, width)) = chips.get_mut(index) {
            let area = *width - 30 - measure_number(measure, index);
            let wanted = area.max(RENAME_NAME_WIDTH);
            let fits = (area + spare.max(0)).max(RENAME_NAME_MIN.min(wanted));
            *width += wanted.min(fits) - area;
        }
    }
    chips
}

/// The width of a workspace number as the shown chip measures it.
fn measure_number(measure: &Measure, index: usize) -> i32 {
    (measure.text)(&format!("{}", index + 1), 13, true)
}

/// The space left around the × that closes the shown workspace: wide, so that a
/// click on the workspace's own chip or its neighbour does not land on it.
const CLOSE_GAP: i32 = 18;

/// The space between two neighbouring chips; the × is kept well apart.
fn chip_gap(before: Item, after: Item) -> i32 {
    if before == Item::CloseSpace || after == Item::CloseSpace {
        CLOSE_GAP
    } else {
        CHIP_GAP
    }
}

fn chips_width(chips: &[(Item, i32)]) -> i32 {
    chips.iter().map(|(_, w)| *w).sum::<i32>()
        + chips.windows(2).map(|pair| chip_gap(pair[0].0, pair[1].0)).sum::<i32>()
}

#[derive(Clone, Debug, Default)]
pub(super) struct Layout {
    pub(super) items: Vec<(Item, Rect)>,
    pub(super) mark: Option<Rect>,
    pub(super) wordmark: Option<Rect>,
    pub(super) divider_left: Option<i32>,
    pub(super) divider_right: Option<i32>,
    pub(super) counter: Option<Rect>,
    pub(super) search_hint: bool,
}

impl Layout {
    pub(super) fn rect(&self, item: Item) -> Option<Rect> {
        self.items
            .iter()
            .find(|(candidate, _)| *candidate == item)
            .map(|(_, rect)| *rect)
    }

    fn hit(&self, x: i32, y: i32) -> Option<Item> {
        self.items
            .iter()
            .find(|(_, rect)| rect.contains(x, y))
            .map(|(item, _)| *item)
    }
}

/// Text widths the layout needs. Real drawing measures with the chrome font;
/// tests use a fixed width per character.
pub(super) struct Measure<'a> {
    pub(super) text: &'a dyn Fn(&str, i32, bool) -> i32,
}

/// Pure layout for a bar `width` wide. Nothing overlaps at any width from the
/// window minimum up; elements are dropped in a fixed order as space runs out:
/// search hint, wordmark and counter text, then the search field collapses to an
/// icon.
// The bar without workspaces, as the tests lay it out.
#[cfg_attr(not(test), allow(dead_code))]
pub(super) fn layout(width: i32, counter: &str, measure: &Measure) -> Layout {
    layout_with(width, BarHeight::Full, counter, None, measure)
}

/// [`layout`] with the workspace switcher after the tabs. The switcher takes
/// its room from the search field and the Bookmarks pill, never from the tabs
/// or the right cluster: it is whole while the search keeps at least an icon,
/// folded into one chip when only that fits, and otherwise left to the overflow
/// menu, which lists the workspaces at every width.
pub(super) fn layout_with(
    width: i32,
    bar: BarHeight,
    counter: &str,
    switcher: Option<&Switcher>,
    measure: &Measure,
) -> Layout {
    let size = bar.sizes();
    let height = size.bar;
    let mut out = Layout::default();
    let compact = width < COMPACT_BREAKPOINT;
    let mut x = PAD;
    // Logo mark, then the wordmark when there is room for it.
    // The glyph is centred in a slot [`MARK_WIDTH`] wide at either height.
    out.mark = Some(Rect {
        x: x + (MARK_WIDTH - size.mark) / 2,
        y: (height - size.mark) / 2,
        w: size.mark,
        h: size.mark,
    });
    x += MARK_WIDTH + 10;
    if !compact {
        let word = (measure.text)("CYPRESS", 19, true) + 6 * 3;
        out.wordmark = Some(Rect {
            x,
            y: 0,
            w: word,
            h: height,
        });
        x += word + 14;
    }
    out.divider_left = Some(x);
    x += 1 + 12;
    // Tabs.
    let tab_y = (height - size.tab) / 2;
    let workspace_w = (measure.text)("Workspace", 15, true) + 28;
    out.items.push((
        Item::Workspace,
        Rect {
            x,
            y: tab_y,
            w: workspace_w,
            h: size.tab,
        },
    ));
    x += workspace_w + GAP;
    let projects_w = 14 + ICON + 6 + (measure.text)("Projects", 15, false) + 8 + 12 + 12;
    out.items.push((
        Item::Projects,
        Rect {
            x,
            y: tab_y,
            w: projects_w,
            h: size.tab,
        },
    ));
    x += projects_w;
    let left_end = x;

    // The wordmark and the counter as if they were showing, for the elements
    // that fold away as the bar narrows: judged this way, none of them comes
    // back below the width where the two appear and goes again above it.
    let counter_room = 10 + (12 + 8 + (measure.text)(counter, 13, false)) + 12;
    let hidden_chrome = if compact {
        (measure.text)("CYPRESS", 19, true) + 6 * 3 + 14 + counter_room
    } else {
        0
    };

    // Right cluster, from the right edge inwards.
    let mut right = width - PAD;
    let all_buttons = [
        Item::RightInspector,
        Item::LeftSidebar,
        Item::Theme,
        Item::Settings,
        Item::Battery,
        Item::More,
        Item::NewTerminal,
        Item::NewConsole,
    ];
    // Battery saving keeps its button only while the search field would still
    // have an icon's room beside it (with the counter showing); below that the
    // overflow menu is the way in. The other buttons stay at every width.
    let cluster_w = all_buttons.len() as i32 * (BUTTON + GAP);
    let counter_full = if compact { 0 } else { counter_room };
    let battery_fits = (width - PAD - cluster_w - counter_full - hidden_chrome - 16)
        - (left_end + 16)
        >= BUTTON;
    let buttons = all_buttons
        .into_iter()
        .filter(|item| battery_fits || *item != Item::Battery);
    // Reading order on screen: new console, new terminal, more, battery saving,
    // settings, theme, left, right. The two creation buttons are icons only at
    // every width and sit inside the right cluster, which the counter and the
    // search field are placed around, so the pair can never overlap either.
    let mut placed = Vec::new();
    for item in buttons {
        right -= BUTTON;
        placed.push((
            item,
            Rect {
                x: right,
                y: (height - size.button) / 2,
                w: BUTTON,
                h: size.button,
            },
        ));
        right -= GAP;
    }
    placed.reverse();
    out.items.extend(placed);
    out.divider_right = Some(right + GAP / 2);
    let mut right_edge = right;
    if !compact {
        let text = (measure.text)(counter, 13, false);
        let counter_w = 12 + 8 + text;
        right_edge -= 10;
        out.counter = Some(Rect {
            x: right_edge - counter_w,
            y: 0,
            w: counter_w,
            h: height,
        });
        right_edge -= counter_w + 12;
    }
    // The Bookmarks pill sits right of Projects and is dropped first: only when
    // the search field would still keep an icon's room after it. Below that the
    // overflow menu is the way in.
    // It is judged as if the wordmark and the counter were showing, so it does
    // not come back below the width where they appear and go again above it.
    let mut left_end = left_end;
    // The switcher ends where the search field still has an icon's room.
    let limit = right_edge - 16 - BUTTON - 16;
    let chips = switcher
        .map(|switcher| switcher_chips(switcher, measure, limit - (left_end + SWITCHER_LEAD)));
    // The pill makes way for the whole switcher first: it keeps its place only
    // when the switcher, lead and all, still fits after it.
    let reserve = chips
        .as_deref()
        .map_or(0, |chips| SWITCHER_LEAD + chips_width(chips));
    let bookmarks_w = 8 + ICON + 6 + (measure.text)("Bookmarks", 15, false) + 14;
    if (right_edge - hidden_chrome - 16) - (left_end + GAP + bookmarks_w + 16 + reserve.max(0)) >= BUTTON {
        out.items.push((
            Item::Bookmarks,
            Rect {
                x: left_end + GAP,
                y: tab_y,
                w: bookmarks_w,
                h: size.tab,
            },
        ));
        left_end += GAP + bookmarks_w;
    }
    if let (Some(switcher), Some(_)) = (switcher, chips) {
        let start = left_end + SWITCHER_LEAD;
        // The Bookmarks pill may have taken room: the grown chip is sized again.
        let chips = switcher_chips(switcher, measure, limit - start);
        let chip_y = (height - size.chip) / 2;
        if start + chips_width(&chips) <= limit {
            let mut x = start;
            let mut last = None;
            for (item, w) in chips {
                if let Some(before) = last {
                    x += chip_gap(before, item);
                }
                out.items.push((item, Rect { x, y: chip_y, w, h: size.chip }));
                x += w;
                last = Some(item);
            }
            left_end = x;
        } else if start + CHIP_FOLDED <= limit {
            out.items.push((
                Item::SpaceMenu,
                Rect { x: start, y: chip_y, w: CHIP_FOLDED, h: size.chip },
            ));
            left_end = start + CHIP_FOLDED;
        }
    }
    // Search sits between the tabs and the right cluster. Prefer the window
    // centre; clamp so it never touches either neighbour.
    let free_left = left_end + 16;
    let free_right = right_edge - 16;
    let available = (free_right - free_left).max(0);
    let collapsed = width < SEARCH_ICON_BREAKPOINT || available < 180;
    let search_w = if collapsed {
        BUTTON.min(available.max(BUTTON))
    } else {
        available.min(SEARCH_MAX)
    };
    if available >= BUTTON {
        let centred = width / 2 - search_w / 2;
        let sx = centred.clamp(free_left, (free_right - search_w).max(free_left));
        out.items.push((
            Item::Search,
            Rect {
                x: sx,
                y: (height - size.search) / 2,
                w: search_w,
                h: size.search,
            },
        ));
        out.search_hint =
            bar == BarHeight::Full && !collapsed && width >= HINT_BREAKPOINT && search_w >= 300;
    }
    out
}

pub(super) struct Links {
    /// Called with the item a click completed on. Installed by `run()`.
    pub(super) activate: Box<dyn FnMut(Item)>,
}

pub(super) struct TopBar {
    pub(super) widget: Widget,
    pub(super) state: Rc<RefCell<State>>,
    pub(super) switcher: Rc<RefCell<Switcher>>,
    pub(super) links: Rc<RefCell<Links>>,
}

fn mac() -> bool {
    cfg!(target_os = "macos")
}

fn chrome_measure(text: &str, size: i32, bold: bool) -> i32 {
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

fn colour(rgb: theme::Rgb) -> Color {
    theme::color(rgb)
}

impl TopBar {
    /// Create the bar in the current group. `activate` is replaced by `run()`
    /// once the controls it forwards to exist.
    pub(super) fn new(search_enabled: bool) -> Self {
        let state = Rc::new(RefCell::new(State {
            dark: theme::Theme::current() == theme::Theme::Dark,
            search_enabled,
            ..State::default()
        }));
        let links = Rc::new(RefCell::new(Links {
            activate: Box::new(|_| {}),
        }));
        let switcher = Rc::new(RefCell::new(Switcher::default()));
        let mut widget = Widget::default();
        let draw_state = state.clone();
        let draw_switcher = switcher.clone();
        widget.draw(move |widget| {
            let state = draw_state.borrow().clone();
            paint(widget, &state, &draw_switcher.borrow());
        });
        let handle_state = state.clone();
        let handle_switcher = switcher.clone();
        let handle_links = links.clone();
        let mut cursor_widget = widget.clone();
        widget.handle(move |widget, event| {
            handle_event(
                widget,
                &mut cursor_widget,
                &handle_state,
                &handle_switcher,
                &handle_links,
                event,
            )
        });
        Self {
            widget,
            state,
            switcher,
            links,
        }
    }

    /// Brings the switcher up to date with the window's workspaces, comparing
    /// in place: nothing is allocated and nothing redrawn while it is current.
    /// `attention` says whether a hidden workspace has a console to look at.
    pub(super) fn set_workspaces(
        &mut self,
        spaces: &crate::pane_layout::Workspaces,
        attention: impl Fn(usize) -> bool,
    ) {
        let current = {
            let switcher = self.switcher.borrow();
            switcher.current == spaces.current()
                && switcher.can_add == spaces.can_add()
                && switcher.spaces.len() == spaces.len()
                && spaces
                    .names()
                    .zip(&switcher.spaces)
                    .enumerate()
                    .all(|(index, (name, (shown, marked)))| {
                        name == shown && attention(index) == *marked
                    })
        };
        if !current {
            let renaming = self.switcher.borrow().renaming;
            *self.switcher.borrow_mut() = Switcher {
                spaces: spaces
                    .names()
                    .enumerate()
                    .map(|(index, name)| (name.to_owned(), attention(index)))
                    .collect(),
                current: spaces.current(),
                can_add: spaces.can_add(),
                renaming,
            };
            self.widget.redraw();
        }
    }

    /// Where the name editor goes, in window coordinates: the shown
    /// workspace's chip, else the folded switcher, else the Workspace tab.
    pub(super) fn workspace_rect(&self) -> Option<Rect> {
        let layout = current_layout(self.widget.w(), &self.state.borrow(), &self.switcher.borrow());
        let current = self.switcher.borrow().current as u8;
        layout
            .rect(Item::Space(current))
            .or_else(|| layout.rect(Item::SpaceMenu))
            .or_else(|| layout.rect(Item::Workspace))
            .map(|rect| Rect {
                x: self.widget.x() + rect.x,
                y: self.widget.y() + rect.y,
                w: rect.w,
                h: rect.h,
            })
    }

    /// The Projects tab's rectangle in window coordinates, where the launcher
    /// anchors its left edge. `None` only if the bar is too narrow to show it.
    pub(super) fn projects_rect(&self) -> Option<Rect> {
        let layout = current_layout(self.widget.w(), &self.state.borrow(), &self.switcher.borrow());
        layout.rect(Item::Projects).map(|rect| Rect {
            x: self.widget.x() + rect.x,
            y: self.widget.y() + rect.y,
            w: rect.w,
            h: rect.h,
        })
    }

    /// Where the Bookmarks panel anchors its left edge: its pill when the bar
    /// shows one, else the Projects tab (the panels sit in the same place).
    pub(super) fn bookmarks_rect(&self) -> Option<Rect> {
        let layout = current_layout(self.widget.w(), &self.state.borrow(), &self.switcher.borrow());
        layout
            .rect(Item::Bookmarks)
            .or_else(|| layout.rect(Item::Projects))
            .map(|rect| Rect {
                x: self.widget.x() + rect.x,
                y: self.widget.y() + rect.y,
                w: rect.w,
                h: rect.h,
            })
    }

    /// Puts `half` (else Full) in effect: the bar takes its new height and the
    /// column under it is laid out again in the same frame, so the work area
    /// gains or gives back the rows. Nothing happens while it is already so.
    pub(super) fn apply_height(&mut self, half: bool, column: &mut Flex) {
        let height = if half { BarHeight::Half } else { BarHeight::Full };
        if BarHeight::current() == height {
            return;
        }
        height.set_current();
        column.fixed(&self.widget, height.px());
        column.layout();
        self.widget.redraw();
    }

    /// The bar's items in window logical px, laid out by `current_layout` at
    /// the height in effect, for the geometry dump (SPEC-0002 §6.11).
    #[cfg(feature = "geometry-dump")]
    pub(super) fn dump_controls(&self) -> (Widget, Vec<super::geometry_dump::Placed>) {
        let (state, switcher) = (self.state.borrow(), self.switcher.borrow());
        let (x, y) = (self.widget.x(), self.widget.y());
        let controls = current_layout(self.widget.w(), &state, &switcher)
            .items
            .into_iter()
            .map(|(item, rect)| super::geometry_dump::Placed {
                id: format!("top_bar::Item::{item:?}"),
                rect: [x + rect.x, y + rect.y, rect.w, rect.h],
                visible: true,
                active: enabled(item, &state, &switcher),
            })
            .collect();
        (self.widget.clone(), controls)
    }

    pub(super) fn set(&mut self, update: impl FnOnce(&mut State)) {
        let before = self.state.borrow().clone();
        update(&mut self.state.borrow_mut());
        if *self.state.borrow() != before {
            self.widget.redraw();
        }
    }
}

fn current_layout(width: i32, state: &State, switcher: &Switcher) -> Layout {
    let counter = counter_text(state.plants, state.consoles);
    layout_with(
        width,
        BarHeight::current(),
        &counter,
        // A window without workspaces (a fixture) shows no switcher.
        (!switcher.spaces.is_empty()).then_some(switcher),
        &Measure {
            text: &chrome_measure,
        },
    )
}

fn handle_event(
    widget: &mut Widget,
    _cursor: &mut Widget,
    state: &Rc<RefCell<State>>,
    switcher: &Rc<RefCell<Switcher>>,
    links: &Rc<RefCell<Links>>,
    event: Event,
) -> bool {
    let at = |widget: &Widget| (app::event_x() - widget.x(), app::event_y() - widget.y());
    // Hover reaches a forced battery button too, so its tooltip can say why a
    // click does nothing; a press reaches only what can act.
    let hover_at = |widget: &Widget, state: &State| {
        let (x, y) = at(widget);
        current_layout(widget.w(), state, &switcher.borrow())
            .hit(x, y)
            .filter(|item| hoverable(*item, state, &switcher.borrow()))
    };
    let item_at = |widget: &Widget, state: &State| {
        hover_at(widget, state).filter(|item| enabled(*item, state, &switcher.borrow()))
    };
    match event {
        Event::Enter | Event::Move | Event::Drag => {
            // FLTK can deliver another event while `redraw` or the tooltip run, so
            // the state borrow ends before either is called.
            let next = hover_at(widget, &state.borrow());
            let layout_rect = next.and_then(|item| {
                current_layout(widget.w(), &state.borrow(), &switcher.borrow()).rect(item)
            });
            let changed = {
                let mut state = state.borrow_mut();
                let changed = state.hover != next;
                if changed {
                    state.hover = next;
                }
                changed
            };
            if changed {
                widget.redraw();
                if let (Some(item), Some(rect)) = (next, layout_rect) {
                    let tip = state.borrow().tooltip(item, mac());
                    fltk::misc::Tooltip::enter_area(widget, rect.x, rect.y, rect.w, rect.h, tip);
                }
            }
            true
        }
        Event::Leave => {
            let redraw = {
                let mut state = state.borrow_mut();
                state.hover.take().is_some() || state.pressed.take().is_some()
            };
            if redraw {
                widget.redraw();
            }
            true
        }
        // Consume the press so the click does not fall through, but never take
        // keyboard focus (`Event::Focus` is left unhandled).
        Event::Push => {
            let next = item_at(widget, &state.borrow());
            state.borrow_mut().pressed = next;
            widget.redraw();
            true
        }
        Event::Released => {
            let released = item_at(widget, &state.borrow());
            widget.redraw();
            finish_click(state, links, released);
            true
        }
        _ => false,
    }
}

/// A click activates an item only when the button is released on the item it
/// was pressed on. Releasing elsewhere, or after the pointer left the bar,
/// activates nothing.
fn finish_click(state: &Rc<RefCell<State>>, links: &Rc<RefCell<Links>>, released: Option<Item>) {
    let pressed = state.borrow_mut().pressed.take();
    if let (Some(pressed), Some(released)) = (pressed, released) {
        if pressed == released {
            (links.borrow_mut().activate)(pressed);
        }
    }
}

fn enabled(item: Item, state: &State, switcher: &Switcher) -> bool {
    match item {
        Item::AddSpace => switcher.can_add,
        Item::CloseSpace => switcher.spaces.len() > 1,
        Item::Search => state.search_enabled,
        Item::RightInspector => state.right_enabled,
        Item::LeftSidebar => state.left_enabled,
        Item::Theme => state.theme_enabled,
        Item::Settings => state.settings_enabled,
        Item::Battery => !state.power_saving_forced,
        Item::More => state.more_enabled,
        Item::NewTerminal => state.terminal_enabled,
        _ => true,
    }
}

/// Whether the pointer reaches `item`: everything that can act, and the battery
/// button while the environment forces the mode on (its tooltip says so).
fn hoverable(item: Item, state: &State, switcher: &Switcher) -> bool {
    item == Item::Battery || enabled(item, state, switcher)
}

fn paint(widget: &Widget, state: &State, switcher: &Switcher) {
    let t = tokens();
    let (x0, y0, w, h) = (widget.x(), widget.y(), widget.w(), widget.h());
    let layout = current_layout(w, state, switcher);
    let divider_inset = BarHeight::current().sizes().divider_inset;
    draw::push_clip(x0, y0, w, h);
    draw::set_draw_color(colour(t.header));
    draw::draw_rectf(x0, y0, w, h);
    draw::set_draw_color(colour(t.border));
    draw::draw_line(x0, y0 + h - 1, x0 + w, y0 + h - 1);

    // Logo mark: the reference's tree glyph, 2 px strokes.
    if let Some(mark) = layout.mark {
        draw::set_draw_color(colour(t.link));
        draw::set_line_style(draw::LineStyle::Solid, 2);
        let px = |dx: i32| x0 + mark.x + dx * mark.w / MARK_WIDTH;
        let py = |dy: i32| y0 + mark.y + dy * mark.h / MARK_WIDTH;
        // M0 25 L13 0 L26 25 / M5 18 H21 / M13 0 V30 (the reference's path,
        // translated to the mark's own box).
        draw::draw_line(px(1), py(25), px(14), py(0));
        draw::draw_line(px(14), py(0), px(27), py(25));
        draw::draw_line(px(6), py(18), px(22), py(18));
        draw::draw_line(px(14), py(0), px(14), py(28));
        draw::set_line_style(draw::LineStyle::Solid, 0);
    }
    if let Some(word) = layout.wordmark {
        draw::set_draw_color(colour(t.text_strong));
        draw::set_font(theme::fonts::chrome_bold_font(), 19);
        let mut cx = x0 + word.x;
        for glyph in "CYPRESS".chars() {
            let s = glyph.to_string();
            draw::draw_text2(&s, cx, y0, draw::measure(&s, false).0 + 4, h, Align::Left);
            cx += draw::measure(&s, false).0 + 3;
        }
    }
    for divider in [layout.divider_left, layout.divider_right]
        .into_iter()
        .flatten()
    {
        draw::set_draw_color(colour(t.border));
        draw::draw_line(x0 + divider, y0 + divider_inset, x0 + divider, y0 + h - divider_inset);
    }

    for (item, rect) in &layout.items {
        let Rect {
            x: rx,
            y: ry,
            w: rw,
            h: rh,
        } = *rect;
        let (rx, ry) = (x0 + rx, y0 + ry);
        let active = match item {
            Item::Workspace => !state.projects_open,
            Item::Projects => state.projects_open,
            Item::Bookmarks => state.bookmarks_open,
            Item::LeftSidebar => state.left_open,
            Item::RightInspector => state.right_open,
            Item::Settings => state.settings_open,
            Item::Battery => state.power_saving,
            _ => false,
        };
        let live = enabled(*item, state, switcher);
        let hovered = live && state.hover == Some(*item);
        let pressed = live && state.pressed == Some(*item);
        match item {
            Item::Space(_) | Item::AddSpace | Item::CloseSpace | Item::SpaceMenu => {
                paint_chip(*item, (rx, ry, rw, rh), switcher, hovered, pressed);
            }
            Item::Search => {
                draw::set_draw_color(colour(t.input));
                draw::draw_rounded_rectf(rx, ry, rw, rh, 6);
                draw::set_draw_color(colour(if hovered { t.border_input } else { t.border }));
                draw::draw_rounded_rect(rx, ry, rw, rh, 6);
                let muted = colour(if live { t.muted } else { t.faint });
                let collapsed = rw < 120;
                icons::draw_in(
                    Icon::Search,
                    rx + if collapsed { 0 } else { 6 },
                    ry,
                    if collapsed { rw } else { 28 },
                    rh,
                    ICON,
                    rgb_of(muted),
                );
                if !collapsed {
                    draw::set_draw_color(muted);
                    draw::set_font(theme::fonts::chrome_font(), 14);
                    draw::draw_text2(
                        "Search in active plant",
                        rx + 36,
                        ry,
                        rw - 36 - 100,
                        rh,
                        Align::Left | Align::Inside,
                    );
                    if layout.search_hint {
                        draw::set_draw_color(colour(t.faint));
                        draw::set_font(theme::fonts::chrome_font(), 12);
                        draw::draw_text2(
                            search_shortcut_label(mac()),
                            rx,
                            ry,
                            rw - 12,
                            rh,
                            Align::Right | Align::Inside,
                        );
                    }
                }
            }
            Item::Bookmarks => {
                if active {
                    draw::set_draw_color(colour(t.accent_fill));
                    draw::draw_rounded_rectf(rx, ry, rw, rh, 5);
                } else if hovered || pressed {
                    draw::set_draw_color(colour(if pressed { t.pressed_fill } else { t.hover_fill }));
                    draw::draw_rounded_rectf(rx, ry, rw, rh, 5);
                }
                let ink = colour(if active { t.link } else { t.text });
                icons::draw_in(
                    Icon::Bookmark,
                    rx + 8,
                    ry,
                    ICON + 6,
                    rh,
                    ICON,
                    rgb_of(colour(if active { t.link } else { t.muted })),
                );
                draw::set_draw_color(ink);
                draw::set_font(theme::fonts::chrome_font(), 15);
                draw::draw_text2(
                    "Bookmarks",
                    rx + 8 + ICON + 6,
                    ry,
                    rw,
                    rh,
                    Align::Left | Align::Inside,
                );
            }
            Item::Workspace | Item::Projects => {
                if active {
                    draw::set_draw_color(colour(t.accent_fill));
                    draw::draw_rounded_rectf(rx, ry, rw, rh, 5);
                } else if hovered || pressed {
                    draw::set_draw_color(colour(if pressed { t.pressed_fill } else { t.hover_fill }));
                    draw::draw_rounded_rectf(rx, ry, rw, rh, 5);
                }
                let ink = colour(if active { t.link } else { t.text });
                draw::set_draw_color(ink);
                let bold = matches!(item, Item::Workspace) && active;
                draw::set_font(
                    if bold {
                        theme::fonts::chrome_bold_font()
                    } else {
                        theme::fonts::chrome_font()
                    },
                    15,
                );
                if matches!(item, Item::Workspace) {
                    draw::draw_text2("Workspace", rx, ry, rw, rh, Align::Center);
                } else {
                    icons::draw_in(
                        Icon::Folder,
                        rx + 8,
                        ry,
                        ICON + 6,
                        rh,
                        ICON,
                        rgb_of(colour(if active { t.link } else { t.muted })),
                    );
                    draw::draw_text2(
                        "Projects",
                        rx + 14 + ICON + 6,
                        ry,
                        rw,
                        rh,
                        Align::Left | Align::Inside,
                    );
                    icons::draw_in(
                        Icon::ChevronDown,
                        rx + rw - 12 - 12,
                        ry,
                        14,
                        rh,
                        14,
                        rgb_of(colour(if active { t.link } else { t.muted })),
                    );
                }
            }
            Item::Theme
            | Item::LeftSidebar
            | Item::RightInspector
            | Item::Settings
            | Item::Battery
            | Item::NewConsole
            | Item::NewTerminal
            | Item::More => {
                if active {
                    draw::set_draw_color(colour(t.accent_fill));
                    draw::draw_rounded_rectf(rx, ry, rw, rh, 5);
                    draw::set_draw_color(colour(t.accent_border));
                    draw::draw_rounded_rect(rx, ry, rw, rh, 5);
                } else if hovered || pressed {
                    draw::set_draw_color(colour(if pressed { t.pressed_fill } else { t.hover_fill }));
                    draw::draw_rounded_rectf(rx, ry, rw, rh, 5);
                }
                let icon = match item {
                    Item::Theme => Icon::Sun,
                    Item::Settings => Icon::Gear,
                    Item::Battery if state.power_saving => Icon::BatterySaving,
                    Item::Battery => Icon::Battery,
                    Item::NewConsole => Icon::Plus,
                    Item::NewTerminal => Icon::Terminal,
                    Item::More => Icon::More,
                    Item::LeftSidebar => {
                        if state.left_open {
                            Icon::SidebarLeftCollapse
                        } else {
                            Icon::SidebarLeftExpand
                        }
                    }
                    _ => Icon::SidebarRight,
                };
                // A forced battery button still reads as on: the accent says
                // the mode's state; no hover answers, and its tooltip says why.
                let ink = if active && matches!(item, Item::Battery) {
                    t.link
                } else if !live {
                    t.faint
                } else if active {
                    t.link
                } else {
                    t.muted
                };
                icons::draw_in(icon, rx, ry, rw, rh, ICON, ink);
                // A badge when consoles have output waiting, so the overflow
                // button says so (a filled dot, not colour alone: it is a shape
                // the button otherwise lacks).
                if matches!(item, Item::More) && state.attention > 0 {
                    draw::set_draw_color(colour(t.warning));
                    draw::draw_pie(rx + rw - 12, ry + 4, 9, 9, 0.0, 360.0);
                    draw::set_draw_color(colour(t.header));
                    draw::set_line_style(draw::LineStyle::Solid, 1);
                    draw::draw_arc(rx + rw - 12, ry + 4, 9, 9, 0.0, 360.0);
                    draw::set_line_style(draw::LineStyle::Solid, 0);
                }
            }
        }
    }
    if let Some(counter) = layout.counter {
        let dot_x = x0 + counter.x + 4;
        draw::set_draw_color(colour(t.accent_bright));
        draw::draw_pie(dot_x, y0 + h / 2 - 4, 8, 8, 0.0, 360.0);
        draw::set_draw_color(colour(t.muted));
        draw::set_font(theme::fonts::chrome_font(), 13);
        draw::draw_text2(
            &counter_text(state.plants, state.consoles),
            x0 + counter.x + 12 + 8,
            y0,
            counter.w - 20,
            h,
            Align::Left | Align::Inside,
        );
    }
    draw::pop_clip();
}

/// One switcher chip: the shown workspace filled with the accent and named,
/// the others outlined with their number, the "+" and the folded menu as icons.
/// A hidden workspace with a console to look at carries the dock chips' dot.
fn paint_chip(
    item: Item,
    (x, y, w, h): (i32, i32, i32, i32),
    switcher: &Switcher,
    hovered: bool,
    pressed: bool,
) {
    let t = tokens();
    let shown = matches!(item, Item::Space(index) if usize::from(index) == switcher.current);
    let (fill, line) = if shown {
        (Some(t.accent_fill), t.accent_border)
    } else if pressed {
        (Some(t.pressed_fill), t.border)
    } else if hovered {
        (Some(t.hover_fill), t.border)
    } else {
        (None, t.border)
    };
    if let Some(fill) = fill {
        draw::set_draw_color(colour(fill));
        draw::draw_rounded_rectf(x, y, w, h, 5);
    }
    draw::set_draw_color(colour(line));
    draw::draw_rounded_rect(x, y, w, h, 5);
    let marked = match item {
        Item::Space(index) => {
            let index = usize::from(index);
            let number = format!("{}", index + 1);
            if shown {
                draw::set_font(theme::fonts::chrome_bold_font(), 13);
                draw::set_draw_color(colour(t.link));
                let number_w = draw::measure(&number, false).0;
                draw::draw_text2(&number, x + 10, y, number_w, h, Align::Left | Align::Inside);
                draw::set_font(theme::fonts::chrome_font(), 13);
                draw::set_draw_color(colour(t.text_strong));
                let name = switcher.spaces.get(index).map_or("", |(name, _)| name.as_str());
                let room = (w - 10 - number_w - 8 - 12).max(0);
                let fitted = super::reader::fit_heading(name, room, |value| draw::measure(value, false).0);
                draw::draw_text2(
                    &fitted,
                    x + 10 + number_w + 8,
                    y,
                    room,
                    h,
                    Align::Left | Align::Inside | Align::Clip,
                );
            } else {
                draw::set_font(theme::fonts::chrome_font(), 13);
                draw::set_draw_color(colour(if hovered { t.text_strong } else { t.text }));
                draw::draw_text2(&number, x, y, w, h, Align::Center);
            }
            !shown && switcher.spaces.get(index).is_some_and(|(_, marked)| *marked)
        }
        Item::AddSpace => {
            icons::draw_in(Icon::Plus, x, y, w, h, 16, if hovered { t.text_strong } else { t.muted });
            false
        }
        Item::CloseSpace => {
            icons::draw_in(Icon::Close, x, y, w, h, 14, if hovered { t.text_strong } else { t.muted });
            false
        }
        _ => {
            // Folded: the shown number and a chevron to the menu.
            draw::set_font(theme::fonts::chrome_bold_font(), 13);
            draw::set_draw_color(colour(t.link));
            draw::draw_text2(&format!("{}", switcher.current + 1), x + 8, y, 12, h, Align::Center);
            icons::draw_in(Icon::ChevronDown, x + w - 20, y, 14, h, 12, t.muted);
            switcher.spaces.iter().any(|(_, marked)| *marked)
        }
    };
    if marked {
        // The dock chips' activity dot, over the top-right corner.
        draw::set_draw_color(colour(t.header));
        draw::draw_pie(x + w - 11, y - 2, 11, 11, 0.0, 360.0);
        draw::set_draw_color(colour(t.warning));
        draw::draw_pie(x + w - 9, y, 7, 7, 0.0, 360.0);
    }
}

fn rgb_of(color: Color) -> theme::Rgb {
    color.to_rgb()
}

/// What the overflow menu can do right now. These are the commands the retired
/// toolbar row carried that the reference gives no button of its own; each keeps
/// its keyboard shortcut and its gates, because the menu queues the same commands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct MoreAvailability {
    /// "New terminal" can act (a registered-mode workspace). "New console" is
    /// always listed and always enabled: with no project it opens Projects.
    pub(super) new_terminal: bool,
    pub(super) next_console: bool,
    /// How many other consoles have output waiting for the user (the count the
    /// retired "Next · N" button showed).
    pub(super) attention: usize,
    /// `None` when the workspace has no arrangement feature.
    pub(super) arrange: Option<bool>,
    /// `None` when the workspace has no reader to open references in.
    pub(super) references: Option<bool>,
    /// Power saving mode is on.
    pub(super) power_saving: bool,
    /// The environment forces it on: the entry says so and cannot act.
    pub(super) power_saving_forced: bool,
}

impl MoreAvailability {
    /// Whether any entry can act, for the button's enabled state. New console
    /// is always available, so the menu is.
    pub(super) fn any(self) -> bool {
        self.new_console()
            || self.new_terminal
            || self.next_console
            || self.attention > 0
            || self.arrange == Some(true)
            || self.references == Some(true)
    }

    /// The "New console" entry is always enabled: it opens the Projects
    /// launcher when no project is selected.
    fn new_console(self) -> bool {
        true
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MoreChoice {
    NewConsole,
    NewTerminal,
    /// Open the Bookmarks panel (Ctrl+Shift+B).
    Bookmarks,
    NextConsole,
    /// Jump to the next console with output waiting (Ctrl+Shift+F5).
    NextAttention,
    ArrangePanes,
    TerminalReferences,
    /// Turn power saving mode on (`true`) or off: the battery button's toggle.
    PowerSaving(bool),
    /// Show workspace N (from 0).
    ShowWorkspace(u8),
    NewWorkspace,
    RenameWorkspace,
    CloseWorkspace,
}

/// The chord hints of the workspaces, in order.
pub(super) const WORKSPACE_CHORDS: [&str; crate::pane_layout::MAX_WORKSPACES] = [
    "Ctrl+Shift+1",
    "Ctrl+Shift+2",
    "Ctrl+Shift+3",
    "Ctrl+Shift+4",
    "Ctrl+Shift+5",
    "Ctrl+Shift+6",
    "Ctrl+Shift+7",
    "Ctrl+Shift+8",
    "Ctrl+Shift+9",
];

/// The label a workspace has in a menu: its number and name, and whether it is
/// the one shown or has a console to look at.
pub(super) fn workspace_label(index: usize, name: &str, shown: bool, marked: bool) -> String {
    let state = if shown {
        " (shown)"
    } else if marked {
        " \u{b7} needs attention"
    } else {
        ""
    };
    format!("{}  {name}{state}", index + 1)
}

/// The overflow menu's workspace section, which reaches every workspace
/// at any width (the switcher may be folded or gone): one entry per workspace
/// once there are two, then New, Rename and Close.
pub(super) fn workspace_entries(
    switcher: &Switcher,
) -> Vec<(MoreChoice, String, Option<&'static str>, bool)> {
    let mut entries = Vec::new();
    if switcher.spaces.len() > 1 {
        for (index, (name, marked)) in switcher.spaces.iter().enumerate() {
            let shown = index == switcher.current;
            entries.push((
                MoreChoice::ShowWorkspace(index as u8),
                workspace_label(index, name, shown, *marked),
                WORKSPACE_CHORDS.get(index).copied(),
                !shown,
            ));
        }
    }
    entries.push((MoreChoice::NewWorkspace, "New workspace".to_owned(), None, switcher.can_add));
    entries.push((MoreChoice::RenameWorkspace, "Rename workspace".to_owned(), None, true));
    entries.push((
        MoreChoice::CloseWorkspace,
        "Close workspace\u{2026}".to_owned(),
        shortcuts::display(PaneCommand::Workspace(WorkspaceCommand::Close)).map(shortcuts::intern),
        switcher.spaces.len() > 1,
    ));
    entries
}

fn menu_label(text: &str, command: PaneCommand) -> &'static str {
    match shortcuts::display(command) {
        Some(chord) => shortcuts::intern(format!("{text}  \u{b7}  {chord}")),
        None => shortcuts::intern(text.to_owned()),
    }
}

/// The attention entry's label: the count the retired "Next · N" button showed.
fn attention_label(pending: usize) -> &'static str {
    let text = match pending {
        0 => "Next console needing attention".to_owned(),
        1..=99 => format!("Next console needing attention ({pending})"),
        _ => "Next console needing attention (99+)".to_owned(),
    };
    menu_label(&text, PaneCommand::SelectAttention)
}

/// The entries in menu order, with their current shortcuts and enabled state.
pub(super) fn more_entries(
    availability: MoreAvailability,
) -> Vec<(MoreChoice, &'static str, bool)> {
    let mut entries = vec![
        (
            MoreChoice::NewConsole,
            menu_label("New console", PaneCommand::New),
            true,
        ),
        (
            MoreChoice::NewTerminal,
            menu_label("New terminal", PaneCommand::NewTerminal),
            availability.new_terminal,
        ),
        (
            MoreChoice::Bookmarks,
            menu_label("Bookmarks", PaneCommand::Bookmarks),
            availability.new_terminal,
        ),
        (
            MoreChoice::NextConsole,
            menu_label("Next console", PaneCommand::SelectOrder(Order::Later)),
            availability.next_console,
        ),
        (
            MoreChoice::NextAttention,
            attention_label(availability.attention),
            availability.attention > 0,
        ),
    ];
    if let Some(enabled) = availability.arrange {
        entries.push((
            MoreChoice::ArrangePanes,
            menu_label("Arrange panes", PaneCommand::ToggleArrange),
            enabled,
        ));
    }
    if let Some(enabled) = availability.references {
        entries.push((
            MoreChoice::TerminalReferences,
            "Terminal references  \u{b7}  Ctrl+Shift+F8",
            enabled,
        ));
    }
    // Battery saving is listed at every width, like Bookmarks: the button folds
    // away where the bar is narrow.
    entries.push(if availability.power_saving_forced {
        (
            MoreChoice::PowerSaving(true),
            "Battery saving: on (forced by the environment)",
            false,
        )
    } else if availability.power_saving {
        (MoreChoice::PowerSaving(false), "Turn battery saving off", true)
    } else {
        (MoreChoice::PowerSaving(true), "Turn battery saving on", true)
    });
    entries
}

/// Shows the menu and returns the chosen entry. Blocks in FLTK's popup loop, so
/// it runs from the main loop and never from inside an event handler.
pub(super) fn choose_more(
    availability: MoreAvailability,
    switcher: &Switcher,
    x: i32,
    y: i32,
) -> Option<MoreChoice> {
    let entries = more_entries(availability);
    let mut items: Vec<menu_popup::Entry> = entries
        .iter()
        .map(|(_, label, enabled)| {
            // The hint after the separator dot is a right-aligned column.
            match label.split_once("  \u{b7}  ") {
                Some((text, hint)) => {
                    let mut entry = menu_popup::Entry::new(text, *enabled);
                    entry.hint = Some(hint);
                    entry
                }
                None => menu_popup::Entry::new(label, *enabled),
            }
        })
        .collect();
    let mut choices: Vec<(MoreChoice, bool)> =
        entries.iter().map(|(choice, _, enabled)| (*choice, *enabled)).collect();
    // The workspaces follow, set apart by a separator (none in a fixture).
    if !switcher.spaces.is_empty() {
        if let Some(last) = items.last_mut() {
            last.divider_after = true;
        }
        for (choice, label, hint, enabled) in workspace_entries(switcher) {
            let mut entry = menu_popup::Entry::owned(label, enabled);
            entry.hint = hint;
            items.push(entry);
            choices.push((choice, enabled));
        }
    }
    let right = app::first_window().map(|window| window.w());
    let picked = menu_popup::popup(&items, x, y, 220, right)?;
    choices
        .get(picked)
        .filter(|(_, enabled)| *enabled)
        .map(|(choice, _)| *choice)
}

/// Applies a chosen entry by queueing the command its shortcut queues.
pub(super) fn apply_more(choice: MoreChoice, focus: &Rc<Focus>, send: app::Sender<Action>) {
    match choice {
        MoreChoice::NewConsole => PaneCommand::New.queue(focus, send, false),
        MoreChoice::NewTerminal => PaneCommand::NewTerminal.queue(focus, send, false),
        MoreChoice::Bookmarks => PaneCommand::Bookmarks.queue(focus, send, false),
        MoreChoice::NextConsole => {
            PaneCommand::SelectOrder(crate::pane_layout::Order::Later).queue(focus, send, false);
        }
        MoreChoice::NextAttention => PaneCommand::SelectAttention.queue(focus, send, false),
        MoreChoice::ArrangePanes => PaneCommand::ToggleArrange.queue(focus, send, false),
        MoreChoice::PowerSaving(on) => send.send(Action::PowerSaving(on)),
        MoreChoice::ShowWorkspace(index) => {
            PaneCommand::Workspace(WorkspaceCommand::Show(index)).queue(focus, send, false);
        }
        MoreChoice::NewWorkspace => {
            PaneCommand::Workspace(WorkspaceCommand::New).queue(focus, send, false);
        }
        MoreChoice::RenameWorkspace => {
            PaneCommand::Workspace(WorkspaceCommand::Rename).queue(focus, send, false);
        }
        MoreChoice::CloseWorkspace => {
            PaneCommand::Workspace(WorkspaceCommand::Close).queue(focus, send, false);
        }
        MoreChoice::TerminalReferences => {
            if let Some(stamp) = focus.selected.get().and_then(|id| focus.gate_reader(id)) {
                send.send(Action::Reader(
                    Some(stamp),
                    None,
                    None,
                    reader::Event::FindReferences,
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixed(text: &str, size: i32, bold: bool) -> i32 {
        text.chars().count() as i32 * (size * 6 / 10 + i32::from(bold))
    }

    fn lay(width: i32, plants: usize, consoles: usize) -> Layout {
        layout(
            width,
            &counter_text(plants, consoles),
            &Measure { text: &fixed },
        )
    }

    fn no_overlap(layout: &Layout, width: i32) {
        let mut rects: Vec<(String, Rect)> = layout
            .items
            .iter()
            .map(|(item, rect)| (format!("{item:?}"), *rect))
            .collect();
        for (name, rect) in [
            ("mark", layout.mark),
            ("wordmark", layout.wordmark),
            ("counter", layout.counter),
        ] {
            if let Some(rect) = rect {
                rects.push((name.into(), rect));
            }
        }
        for (name, rect) in &rects {
            assert!(
                rect.x >= 0 && rect.x + rect.w <= width,
                "{name} leaves the bar at width {width}: {rect:?}"
            );
        }
        for (i, (a_name, a)) in rects.iter().enumerate() {
            for (b_name, b) in &rects[i + 1..] {
                let apart = a.x + a.w <= b.x || b.x + b.w <= a.x;
                assert!(
                    apart,
                    "{a_name} {a:?} overlaps {b_name} {b:?} at width {width}"
                );
            }
        }
    }

    #[test]
    fn nothing_overlaps_from_the_window_minimum_up() {
        for width in (730..=3440).step_by(7) {
            no_overlap(&lay(width, 12, 24), width);
        }
        for width in [730, 900, 1000, 1100, 1920, 3440] {
            let l = lay(width, 3, 4);
            for item in [
                Item::Workspace,
                Item::Projects,
                Item::Theme,
                Item::LeftSidebar,
                Item::RightInspector,
            ] {
                assert!(l.rect(item).is_some(), "{item:?} missing at width {width}");
            }
        }
    }

    #[test]
    fn narrow_widths_drop_elements_in_a_fixed_order() {
        let wide = lay(1920, 3, 4);
        assert!(wide.wordmark.is_some() && wide.counter.is_some());
        assert!(wide.search_hint, "the hint shows when wide");
        let mid = lay(1050, 3, 4);
        assert!(!mid.search_hint, "the hint goes below 1100");
        assert!(mid.wordmark.is_some(), "the wordmark survives to 1000");
        let compact = lay(950, 3, 4);
        assert!(compact.wordmark.is_none() && compact.counter.is_none());
        assert!(compact.rect(Item::Search).is_some());
        let minimum = lay(730, 3, 4);
        let search = minimum.rect(Item::Search).expect("search stays reachable");
        assert!(search.w <= BUTTON, "the field is an icon at the minimum");
    }

    #[test]
    fn search_never_exceeds_its_maximum_and_prefers_the_centre() {
        let l = lay(3440, 3, 4);
        let search = l.rect(Item::Search).unwrap();
        assert_eq!(search.w, SEARCH_MAX);
        let centre = search.x + search.w / 2;
        assert!(
            (centre - 3440 / 2).abs() <= 1,
            "centred when free: {centre}"
        );
    }

    #[test]
    fn hit_testing_matches_the_layout() {
        let l = lay(1920, 3, 4);
        for (item, rect) in &l.items {
            assert_eq!(l.hit(rect.x + rect.w / 2, rect.y + rect.h / 2), Some(*item));
        }
        assert_eq!(l.hit(0, 0), None);
    }

    fn recorded() -> (
        Rc<RefCell<State>>,
        Rc<RefCell<Links>>,
        Rc<RefCell<Vec<Item>>>,
    ) {
        let calls = Rc::new(RefCell::new(Vec::new()));
        let seen = calls.clone();
        let links = Rc::new(RefCell::new(Links {
            activate: Box::new(move |item| seen.borrow_mut().push(item)),
        }));
        (Rc::new(RefCell::new(State::default())), links, calls)
    }

    #[test]
    fn a_click_activates_only_when_released_on_the_pressed_item() {
        let (state, links, calls) = recorded();
        state.borrow_mut().pressed = Some(Item::Theme);
        finish_click(&state, &links, Some(Item::Theme));
        assert_eq!(*calls.borrow(), [Item::Theme]);
        // Pressed on one item, released on another: nothing.
        state.borrow_mut().pressed = Some(Item::Theme);
        finish_click(&state, &links, Some(Item::Search));
        // Pressed, then released outside every item: nothing.
        state.borrow_mut().pressed = Some(Item::Projects);
        finish_click(&state, &links, None);
        // Released without a press (the press was elsewhere): nothing.
        finish_click(&state, &links, Some(Item::Workspace));
        assert_eq!(*calls.borrow(), [Item::Theme]);
        assert_eq!(state.borrow().pressed, None, "the press is always cleared");
    }

    /// The bar consumes pointer events but never takes keyboard focus, so a click
    /// cannot move the input focus off a terminal, change who owns the window, or
    /// cancel a launch in progress (the failure fixed in the launch-focus change).
    #[test]
    #[ignore = "requires a display: run under xvfb-run"]
    fn clicking_the_bar_never_moves_focus_or_ownership() {
        // FLTK is not safe to initialise from several display tests in one
        // process (an earlier test's windows leave state this one blocks on), so
        // the real work runs in a child copy of this test executable.
        const CHILD: &str = "CYPRESS_TOP_BAR_FOCUS_CHILD";
        if std::env::var_os(CHILD).is_none() {
            let output = std::process::Command::new(std::env::current_exe().expect("test exe"))
                .args([
                    "--ignored",
                    "--exact",
                    "dynamic_panes::top_bar::tests::clicking_the_bar_never_moves_focus_or_ownership",
                    "--nocapture",
                    "--test-threads=1",
                ])
                .env(CHILD, "1")
                .output()
                .expect("run the focus child");
            let log = String::from_utf8_lossy(&output.stderr);
            assert!(output.status.success(), "focus child failed:\n{log}");
            assert!(log.contains("top-bar-focus-ok"), "focus child did not finish:\n{log}");
            return;
        }
        let _app = app::App::default();
        let mut window = Window::new(0, 0, 640, 120, "Top bar focus");
        let mut field = fltk::input::Input::new(10, 70, 200, 24, None);
        let bar = TopBar::new(true);
        let mut widget = bar.widget.clone();
        widget.resize(0, 0, 640, TOP_BAR_HEIGHT);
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
        let (observer, _) = (focus.clone(), ());
        let activated = Rc::new(RefCell::new(0));
        let count = activated.clone();
        bar.links.borrow_mut().activate = Box::new(move |_| {
            observer.observe_window();
            *count.borrow_mut() += 1;
        });
        let before = app::focus().map(|w| w.as_widget_ptr());
        assert_eq!(before, Some(field.as_widget_ptr()));
        for event in [Event::Enter, Event::Push, Event::Released, Event::Leave] {
            let _ = app::handle(event, &window);
        }
        assert_eq!(
            app::focus().map(|w| w.as_widget_ptr()),
            before,
            "a click on the bar must leave the keyboard focus where it was"
        );
        assert!(widget.take_focus().is_err(), "the bar never accepts focus");
        assert!(focus.observe_window());
        assert_eq!(focus.ownership.epoch(), owner_epoch);
        window.hide();
        eprintln!("top-bar-focus-ok");
    }

    #[test]
    fn the_two_creation_buttons_sit_together_and_never_meet_the_counter_or_search() {
        for width in (730..=3440).step_by(11) {
            let l = lay(width, 3, 4);
            let console = l.rect(Item::NewConsole).expect("New console at every width");
            let terminal = l.rect(Item::NewTerminal).expect("New terminal at every width");
            // Icon buttons of the same size, side by side in reading order:
            // New console, then New terminal, then the overflow button.
            assert_eq!((console.w, terminal.w), (BUTTON, BUTTON));
            assert_eq!(console.y, terminal.y);
            assert_eq!(console.x + console.w + GAP, terminal.x, "adjacent at {width}");
            let more = l.rect(Item::More).unwrap();
            assert_eq!(terminal.x + terminal.w + GAP, more.x);
            for other in [l.counter, l.rect(Item::Search)].into_iter().flatten() {
                for pair in [console, terminal] {
                    assert!(
                        other.x + other.w <= pair.x || pair.x + pair.w <= other.x,
                        "a creation button overlaps at width {width}"
                    );
                }
            }
            no_overlap(&l, width);
        }
    }

    #[test]
    fn the_creation_buttons_have_tooltips_with_their_chords() {
        let console = Item::NewConsole.tooltip(false).to_str().unwrap();
        let terminal = Item::NewTerminal.tooltip(false).to_str().unwrap();
        assert!(console.starts_with("New console") && console.contains("Ctrl+Shift+N"));
        assert!(terminal.starts_with("New terminal") && terminal.contains("Ctrl+Shift+T"));
        assert!(terminal.contains("no project"));
    }

    #[test]
    fn tooltips_and_overflow_hints_follow_changes_at_the_same_attention_count() {
        std::thread::spawn(|| {
            let availability = MoreAvailability {
                attention: 3,
                arrange: Some(true),
                ..MoreAvailability::default()
            };
            let label = |choice| {
                more_entries(availability).into_iter().find(|row| row.0 == choice).unwrap().1
            };
            assert!(label(MoreChoice::NextAttention).ends_with("Ctrl+Shift+F5"));
            let ignored = shortcuts::install(&[
                ("console.new-terminal".into(), "Ctrl+Shift+J".into()),
                ("panel.bookmarks".into(), "None".into()),
                ("panel.settings".into(), "Shift+F2".into()),
                ("panel.projects".into(), "Ctrl+F3".into()),
                ("navigate.next".into(), "None".into()),
                ("navigate.attention".into(), "Shift+F4".into()),
                ("arrange.toggle".into(), "None".into()),
                ("workspace.close".into(), "Ctrl+F5".into()),
            ]);
            assert!(ignored.is_empty(), "{ignored:?}");
            let tip = |item: Item| item.tooltip(mac()).to_str().unwrap();
            assert!(tip(Item::NewTerminal).ends_with("(Ctrl+Shift+J)"));
            assert!(tip(Item::Settings).ends_with("(Shift+F2)"));
            assert!(tip(Item::Projects).ends_with("(Ctrl+F3)"));
            assert!(tip(Item::CloseSpace).ends_with("(Ctrl+F5)"));
            assert_eq!(tip(Item::Bookmarks), "Bookmarks: reopen a plain terminal in a folder");
            assert!(label(MoreChoice::NewTerminal).ends_with("Ctrl+Shift+J"));
            assert_eq!(label(MoreChoice::Bookmarks), "Bookmarks");
            assert_eq!(label(MoreChoice::NextConsole), "Next console");
            assert_eq!(label(MoreChoice::ArrangePanes), "Arrange panes");
            assert_eq!(
                label(MoreChoice::NextAttention),
                "Next console needing attention (3)  \u{b7}  Shift+F4"
            );
            let workspaces = workspace_entries(&switcher(2, 0));
            assert!(workspaces.iter().any(|row| {
                row.0 == MoreChoice::CloseWorkspace && row.2 == Some("Ctrl+F5")
            }));
            shortcuts::apply(shortcuts::Edit::ResetAll).unwrap();
            assert!(label(MoreChoice::NextAttention).ends_with("Ctrl+Shift+F5"));
        })
        .join()
        .unwrap();
    }

    #[test]
    fn a_click_on_each_creation_button_activates_exactly_that_item() {
        let (state, links, calls) = recorded();
        for item in [Item::NewConsole, Item::NewTerminal] {
            state.borrow_mut().pressed = Some(item);
            finish_click(&state, &links, Some(item));
        }
        // A terminal button that is not available (a fixture) never reports a hit.
        state.borrow_mut().terminal_enabled = false;
        assert!(!enabled(Item::NewTerminal, &state.borrow(), &Switcher::default()));
        assert!(enabled(Item::NewConsole, &state.borrow(), &Switcher::default()));
        state.borrow_mut().terminal_enabled = true;
        assert!(enabled(Item::NewTerminal, &state.borrow(), &Switcher::default()));
        assert_eq!(*calls.borrow(), [Item::NewConsole, Item::NewTerminal]);
    }

    #[test]
    fn the_overflow_menu_lists_both_creation_commands() {
        let entries = more_entries(MoreAvailability::default());
        let labels: Vec<&str> = entries.iter().map(|(_, label, _)| *label).collect();
        assert!(labels[0].starts_with("New console") && labels[0].contains("Ctrl+Shift+N"));
        assert!(labels[1].starts_with("New terminal") && labels[1].contains("Ctrl+Shift+T"));
        assert_eq!(entries[0].0, MoreChoice::NewConsole);
        assert_eq!(entries[1].0, MoreChoice::NewTerminal);
        // New console always acts (it opens Projects when nothing is selected);
        // New terminal follows the workspace mode.
        assert!(entries[0].2);
        assert!(!entries[1].2);
        let with_terminal = more_entries(MoreAvailability {
            new_terminal: true,
            ..MoreAvailability::default()
        });
        assert!(with_terminal[1].2);
        assert!(MoreAvailability::default().any());
    }

    #[test]
    fn battery_saving_sits_left_of_settings_and_folds_into_the_menu_once() {
        for width in [1440, 1920, 3440] {
            let l = lay(width, 12, 24);
            let battery = l.rect(Item::Battery).expect("the battery button when wide");
            let settings = l.rect(Item::Settings).unwrap();
            assert_eq!(battery.x + battery.w + GAP, settings.x, "left of Settings at {width}");
            assert_eq!(l.rect(Item::More).unwrap().x + BUTTON + GAP, battery.x);
        }
        let narrow = lay(730, 12, 24);
        assert!(narrow.rect(Item::Battery).is_none(), "folded at the minimum");
        assert!(narrow.rect(Item::Search).is_some(), "the search keeps its icon");
        // Once folded it stays folded as the bar narrows, and nothing overlaps.
        let mut shown = true;
        for width in (730..=3440).rev() {
            let l = lay(width, 12, 24);
            let has = l.rect(Item::Battery).is_some();
            assert!(shown || !has, "the battery button came back at {width}");
            shown = has;
            no_overlap(&l, width);
        }
    }

    #[test]
    fn a_battery_click_acts_unless_the_environment_forces_the_mode() {
        let (state, links, calls) = recorded();
        assert!(enabled(Item::Battery, &state.borrow(), &Switcher::default()));
        state.borrow_mut().pressed = Some(Item::Battery);
        finish_click(&state, &links, Some(Item::Battery));
        assert_eq!(*calls.borrow(), [Item::Battery]);
        assert!(Item::Battery.tooltip(false).to_str().is_ok());
        let tip = |state: &State| state.tooltip(Item::Battery, false).to_str().unwrap().to_owned();
        assert_eq!(tip(&state.borrow()), "Battery saving: off (click to turn on)");
        state.borrow_mut().power_saving = true;
        assert_eq!(tip(&state.borrow()), "Battery saving: on (click to turn off)");
        // Forced on: hovered for its tooltip, never pressed.
        state.borrow_mut().power_saving_forced = true;
        assert!(!enabled(Item::Battery, &state.borrow(), &Switcher::default()));
        assert!(hoverable(Item::Battery, &state.borrow(), &Switcher::default()));
        assert!(tip(&state.borrow()).contains("forced by the environment"));
    }

    #[test]
    fn the_overflow_menu_toggles_battery_saving_at_every_width() {
        let last = |availability| *more_entries(availability).last().unwrap();
        let off = last(MoreAvailability::default());
        assert_eq!((off.0, off.1, off.2), (MoreChoice::PowerSaving(true), "Turn battery saving on", true));
        let on = last(MoreAvailability {
            power_saving: true,
            ..MoreAvailability::default()
        });
        assert_eq!((on.0, on.2), (MoreChoice::PowerSaving(false), true));
        let forced = last(MoreAvailability {
            power_saving: true,
            power_saving_forced: true,
            ..MoreAvailability::default()
        });
        assert!(!forced.2 && forced.1.contains("forced"));
    }

    #[test]
    fn counter_text_uses_singular_forms() {
        assert_eq!(counter_text(1, 1), "1 plant · 1 console");
        assert_eq!(counter_text(3, 4), "3 plants · 4 consoles");
        assert_eq!(counter_text(0, 0), "0 plants · 0 consoles");
    }

    #[test]
    fn the_search_hint_never_claims_plain_ctrl_k() {
        assert_eq!(search_shortcut_label(false), "Ctrl+Shift+K");
        assert_eq!(search_shortcut_label(true), "Cmd+Shift+K");
        let tip = Item::Search.tooltip(false).to_str().unwrap();
        assert!(tip.contains("Ctrl+Shift+K") && !tip.contains("Ctrl K"));
        assert!(Item::Search
            .tooltip(true)
            .to_str()
            .unwrap()
            .contains("Cmd+Shift+K"));
    }

    #[test]
    fn the_bookmarks_pill_goes_before_projects_and_never_comes_back_below_its_width() {
        for width in [730, 900] {
            let l = lay(width, 3, 4);
            assert!(l.rect(Item::Bookmarks).is_none(), "no pill at {width}");
            assert!(l.rect(Item::Projects).is_some(), "Projects stays at {width}");
            assert!(l.rect(Item::Search).is_some(), "search stays at {width}");
        }
        let wide = lay(1280, 3, 4);
        let pill = wide.rect(Item::Bookmarks).expect("a pill at 1280");
        let projects = wide.rect(Item::Projects).unwrap();
        assert!(pill.x >= projects.x + projects.w, "right of Projects");
        assert_eq!(pill.y, projects.y);
        // Once the bar is too narrow for it the pill stays gone: it never
        // flickers back as the wordmark and the counter come and go.
        let mut shown = true;
        for width in (730..=3440).rev() {
            let has = lay(width, 12, 24).rect(Item::Bookmarks).is_some();
            assert!(shown || !has, "the pill came back at {width}");
            shown = has;
            no_overlap(&lay(width, 12, 24), width);
        }
        assert!(lay(3440, 12, 24).rect(Item::Bookmarks).is_some());
    }

    #[test]
    fn bookmarks_has_its_overflow_entry_its_tooltip_and_its_click() {
        let entries = more_entries(MoreAvailability {
            new_terminal: true,
            ..MoreAvailability::default()
        });
        let at = |choice| entries.iter().position(|entry| entry.0 == choice).unwrap();
        assert!(at(MoreChoice::NewTerminal) < at(MoreChoice::Bookmarks));
        assert!(entries[at(MoreChoice::Bookmarks)].1.ends_with("Ctrl+Shift+B"));
        assert!(entries[at(MoreChoice::Bookmarks)].2);
        // A plain terminal cannot open here (no registered mode): the entry follows.
        assert!(!more_entries(MoreAvailability::default())[at(MoreChoice::Bookmarks)].2);
        assert!(Item::Bookmarks.tooltip(false).to_str().unwrap().contains("Ctrl+Shift+B"));
        assert!(Item::Bookmarks.tooltip(true).to_str().unwrap().contains("Ctrl+Shift+B"));
        assert!(Item::Settings.tooltip(true).to_str().unwrap().contains("Ctrl+Shift+S"));
        let l = lay(1920, 3, 4);
        let rect = l.rect(Item::Bookmarks).unwrap();
        assert_eq!(l.hit(rect.x + rect.w / 2, rect.y + rect.h / 2), Some(Item::Bookmarks));
    }

    fn switcher(count: usize, current: usize) -> Switcher {
        Switcher {
            spaces: (0..count)
                .map(|index| (crate::pane_layout::default_workspace_name(index), index == 1))
                .collect(),
            current,
            can_add: count < crate::pane_layout::MAX_WORKSPACES,
            renaming: None,
        }
    }

    fn lay_with(width: i32, switcher: &Switcher) -> Layout {
        layout_with(width, BarHeight::Full, &counter_text(12, 24), Some(switcher), &Measure { text: &fixed })
    }

    #[test]
    fn the_switcher_never_overlaps_and_folds_before_it_goes() {
        for count in [1, 3, crate::pane_layout::MAX_WORKSPACES] {
            let switcher = switcher(count, count - 1);
            for width in (730..=3440).step_by(7) {
                let l = lay_with(width, &switcher);
                no_overlap(&l, width);
                let chips = l.items.iter().filter(|(item, _)| matches!(item, Item::Space(_))).count();
                let folded = l.rect(Item::SpaceMenu).is_some();
                assert!(chips == 0 || chips == count, "all chips or none at {width}");
                assert!(!(folded && chips > 0), "never both forms at {width}");
                // The switcher never takes the search away, and the right
                // cluster stays whole.
                if lay(width, 12, 24).rect(Item::Search).is_some() {
                    assert!(l.rect(Item::Search).is_some(), "search at {width}");
                }
                assert!(l.rect(Item::More).is_some());
                if chips > 0 {
                    // In order, after the tabs, before the search field.
                    let xs: Vec<i32> = (0..count)
                        .map(|index| l.rect(Item::Space(index as u8)).unwrap().x)
                        .collect();
                    assert!(xs.windows(2).all(|pair| pair[0] < pair[1]));
                    assert!(xs[0] > l.rect(Item::Projects).unwrap().x);
                    assert!(xs[count - 1] < l.rect(Item::Search).unwrap().x);
                    assert_eq!(l.rect(Item::AddSpace).is_some(), switcher.can_add);
                }
            }
        }
    }

    #[test]
    fn the_default_window_shows_the_whole_switcher_and_the_minimum_keeps_the_menu() {
        let one = switcher(1, 0);
        let wide = lay_with(1440, &one);
        let shown = wide.rect(Item::Space(0)).expect("the shown workspace's chip at 1440");
        assert!(shown.w > CHIP, "the shown chip carries the name");
        assert!(wide.rect(Item::AddSpace).is_some());
        let three = lay_with(1440, &switcher(3, 0));
        assert!(three.rect(Item::Space(2)).is_some(), "three workspaces at 1440");
        // At the window minimum the bar is full: the overflow menu always lists
        // the workspaces, and the folded chip shows where it fits.
        for width in [730, 800] {
            let narrow = lay_with(width, &one);
            assert!(narrow.rect(Item::Space(0)).is_none(), "no whole switcher at {width}");
        }
        assert!(workspace_entries(&one).iter().any(|entry| entry.0 == MoreChoice::NewWorkspace));
        let entries = workspace_entries(&switcher(3, 1));
        let shows: Vec<_> = entries
            .iter()
            .filter(|entry| matches!(entry.0, MoreChoice::ShowWorkspace(_)))
            .collect();
        assert_eq!(shows.len(), 3);
        assert!(!shows[1].3, "the shown one is inert");
        assert_eq!(shows[2].2, Some("Ctrl+Shift+3"));
        assert!(entries.iter().any(|entry| entry.0 == MoreChoice::CloseWorkspace && entry.3));
        assert!(
            workspace_entries(&one).iter().any(|entry| entry.0 == MoreChoice::CloseWorkspace && !entry.3),
            "the last workspace cannot close"
        );
    }

    #[test]
    fn the_bookmarks_pill_makes_way_for_the_whole_switcher() {
        let many = switcher(crate::pane_layout::MAX_WORKSPACES, 0);
        for width in (1000..=3440).step_by(13) {
            let l = lay_with(width, &many);
            if l.rect(Item::Bookmarks).is_some() {
                assert!(l.rect(Item::Space(0)).is_some(), "the pill only beside the switcher at {width}");
            }
        }
    }

    #[test]
    fn a_switcher_chip_hits_its_workspace() {
        let three = switcher(3, 0);
        let l = lay_with(1920, &three);
        for index in 0..3u8 {
            let rect = l.rect(Item::Space(index)).unwrap();
            assert_eq!(l.hit(rect.x + rect.w / 2, rect.y + rect.h / 2), Some(Item::Space(index)));
        }
        assert!(enabled(Item::AddSpace, &State::default(), &three));
        assert!(!enabled(Item::AddSpace, &State::default(), &switcher(9, 0)));
    }

    #[test]
    fn the_shown_workspace_has_a_close_button_only_while_there_are_two() {
        let two = switcher(2, 1);
        let l = lay_with(1920, &two);
        let shown = l.rect(Item::Space(1)).unwrap();
        let close = l.rect(Item::CloseSpace).expect("a × beside the shown chip");
        assert!(close.x >= shown.x + shown.w, "beside it, not over it");
        assert_eq!(l.hit(close.x + close.w / 2, close.y + close.h / 2), Some(Item::CloseSpace));
        assert!(enabled(Item::CloseSpace, &State::default(), &two));
        let one = switcher(1, 0);
        assert!(lay_with(1920, &one).rect(Item::CloseSpace).is_none(), "the last workspace cannot close");
        assert!(!enabled(Item::CloseSpace, &State::default(), &one));
    }
}
