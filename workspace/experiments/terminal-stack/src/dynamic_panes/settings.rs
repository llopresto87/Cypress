//! The Settings panel: an anchored panel under the top bar, in the launcher's
//! design language, holding the interface theme, the terminal palette, the
//! terminal text size and the scrollback limit.
//!
//! Two independent axes:
//!
//! * the INTERFACE THEME (the chrome: Dark or Light, plus three editable colours:
//!   surface, text and accent, everything else derived);
//! * the TERMINAL PALETTE (a preset, plus editable foreground, background,
//!   cursor, selection and the sixteen ANSI colours).
//!
//! There are no theme files, named themes or import: a colour is a `#rrggbb`
//! value in a small field, a swatch, six preset chips and a Reset.
//!
//! The model (rows, geometry, hit testing, validation messages) is plain data and
//! functions, tested without a display. The view is one custom-drawn widget with
//! its own hit testing plus one real text input that is moved over whichever hex
//! field is being edited. Nothing here performs an action: a click or key sends
//! an [`Event`], and `run()` carries it out through the same ownership and launch
//! gates as every other appearance control, and persists it.
use super::overlay::{place_panel, Bounds, OutsidePress, Overlay};
use super::scrollback::Limit;
use super::*;
use crate::icons::{self, Icon};
use crate::terminal_palette::{self, Finding, Mode as PaletteMode, Overrides, Token};
use crate::theme::tokens::{self as theme_tokens, tokens};
use crate::theme::{
    check_overrides, format_hex, parse_hex, Rgb, Theme, UiOverrides, Warning,
};
use fltk::{enums::Color, input::Input, widget::Widget};

mod about_page;
mod shortcuts_page;
use shortcuts_page::Page;

pub(super) const PANEL_W: i32 = 580;
pub(super) const PANEL_H: i32 = 800;
const MARGIN: i32 = 12;
const PAD: i32 = 22;
const HEADER_H: i32 = 78;

const SECTION_H: i32 = 42;
const CHOICE_H: i32 = 64;
const COLOUR_H: i32 = 46;
const ANSI_H: i32 = 38;
const MESSAGE_H: i32 = 34;
const ADVANCED_H: i32 = 42;
const CONTROL_H: i32 = 58;
const GAP_H: i32 = 10;
/// The one-line note under the power saving switch.
const POWER_NOTE_H: i32 = 22;
const RESET_H: i32 = 46;
const RESET_ALL_H: i32 = 96;

fn sentence_case(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect())
}

/// An interface colour the user can edit. The rest of the chrome is derived.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Slot {
    Surface,
    Title,
    Outline,
    Text,
    Accent,
    Link,
}

impl Slot {
    const ALL: [Slot; 6] = [
        Slot::Surface,
        Slot::Title,
        Slot::Outline,
        Slot::Text,
        Slot::Accent,
        Slot::Link,
    ];

    fn label(self) -> &'static str {
        match self {
            Slot::Surface => "Background",
            Slot::Title => "Title bars",
            Slot::Outline => "Outlines",
            Slot::Text => "Text",
            Slot::Accent => "Accent",
            Slot::Link => "Link",
        }
    }

    /// What the colour changes, in a few words under its name.
    fn hint(self) -> &'static str {
        match self {
            Slot::Surface => "window, bars, panels",
            Slot::Title => "pane headers",
            Slot::Outline => "pane and panel borders",
            Slot::Text => "labels and text",
            Slot::Accent => "selection, highlights",
            Slot::Link => "links in documents",
        }
    }
}

/// Which group a validation message belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scope {
    Interface,
    Terminal,
    /// The text-size control.
    Text,
    /// The scrollback control.
    Scrollback,
    /// A shortcut row (a refused chord, a save failure).
    Shortcuts,
}

/// A colour row: an interface slot or a terminal token.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Field {
    Ui(Slot),
    Term(Token),
}

impl Field {
    fn scope(self) -> Scope {
        match self {
            Field::Ui(_) => Scope::Interface,
            Field::Term(_) => Scope::Terminal,
        }
    }

    fn label(self) -> String {
        match self {
            Field::Ui(slot) => slot.label().to_owned(),
            Field::Term(Token::Foreground) => "Text".to_owned(),
            Field::Term(Token::Background) => "Background".to_owned(),
            Field::Term(Token::Cursor) => "Cursor".to_owned(),
            Field::Term(Token::Link) => "Link".to_owned(),
            Field::Term(Token::SelectionBackground) => "Selection".to_owned(),
            Field::Term(Token::Ansi(index)) => {
                format!("{index:02} · {}", ANSI_NAMES[usize::from(index) % 16])
            }
        }
    }

    /// Preset chips: the same seven for every theme (three from the dark
    /// presets, three from the light ones, one high-contrast), so none is hidden
    /// by the active theme. The sixteen ANSI colours have none.
    fn chips(self) -> &'static [&'static str] {
        match self {
            Field::Ui(Slot::Surface) => &CHIPS_SURFACE,
            Field::Ui(Slot::Title) => &CHIPS_TITLE,
            Field::Ui(Slot::Outline) => &CHIPS_OUTLINE,
            Field::Ui(Slot::Text) => &CHIPS_TEXT,
            Field::Ui(Slot::Accent) => &CHIPS_ACCENT,
            Field::Ui(Slot::Link) => &CHIPS_LINK,
            Field::Term(Token::Foreground) => &CHIPS_FOREGROUND,
            Field::Term(Token::Background) => &CHIPS_BACKGROUND,
            Field::Term(Token::Cursor) => &CHIPS_CURSOR,
            Field::Term(Token::SelectionBackground) => &CHIPS_SELECTION,
            Field::Term(Token::Link) => &CHIPS_TERMINAL_LINK,
            Field::Term(Token::Ansi(_)) => &[],
        }
    }
}

/// The scrollback dropdown's labels in `Limit::presets()` order (Off, 250, 500,
/// 1,000, 2,000), one set per current choice with a check mark on it, and a last
/// set with no check.
const SCROLLBACK_MENU: [[&str; 5]; 6] = [
    ["✓ Off", "   250", "   500", "   1,000", "   2,000"],
    ["   Off", "✓ 250", "   500", "   1,000", "   2,000"],
    ["   Off", "   250", "✓ 500", "   1,000", "   2,000"],
    ["   Off", "   250", "   500", "✓ 1,000", "   2,000"],
    ["   Off", "   250", "   500", "   1,000", "✓ 2,000"],
    ["   Off", "   250", "   500", "   1,000", "   2,000"],
];

const ANSI_NAMES: [&str; 16] = [
    "Black",
    "Red",
    "Green",
    "Yellow",
    "Blue",
    "Magenta",
    "Cyan",
    "White",
    "Bright black",
    "Bright red",
    "Bright green",
    "Bright yellow",
    "Bright blue",
    "Bright magenta",
    "Bright cyan",
    "Bright white",
];

const CHIPS_SURFACE: [&str; 7] = [
    "#10171b", "#161a22", "#1a1614", "#eef3f2", "#f5f1e8", "#fafafa", "#000000",
];
const CHIPS_TITLE: [&str; 7] = [
    "#1b2623", "#1c2430", "#2a2420", "#dfe9e5", "#ebe6da", "#f2f2f2", "#000000",
];
const CHIPS_OUTLINE: [&str; 7] = [
    "#2a3a34", "#3a4658", "#4a4a4a", "#9bb3a8", "#c5cfcb", "#e0b36a", "#ffffff",
];
const CHIPS_TEXT: [&str; 7] = [
    "#d7e3e1", "#e8e8e8", "#f2f2f2", "#1f2b28", "#111111", "#24292f", "#ffffff",
];
const CHIPS_ACCENT: [&str; 7] = [
    "#85be9d", "#7aa7e6", "#e0b36a", "#256543", "#2f5fa8", "#a03a4a", "#1aebff",
];
const CHIPS_LINK: [&str; 7] = [
    "#a1cdb1", "#8ab4f8", "#e0b36a", "#1d623e", "#1a5fb4", "#7a3f99", "#3ff23f",
];
const CHIPS_FOREGROUND: [&str; 7] = [
    "#e1e7e3", "#d7e3e1", "#f2f2f2", "#202a25", "#111111", "#24292f", "#ffffff",
];
const CHIPS_BACKGROUND: [&str; 7] = [
    "#181c1b", "#0e1519", "#1e1e2e", "#f7f9f7", "#fdf6e3", "#ffffff", "#000000",
];
const CHIPS_CURSOR: [&str; 7] = [
    "#86bd9b", "#ffcc66", "#7aa7e6", "#386a4a", "#8a5a12", "#000000", "#1aebff",
];
const CHIPS_SELECTION: [&str; 7] = [
    "#3a5146", "#264c63", "#5a4a2a", "#2c5e40", "#2f5fa8", "#c8d8ff", "#0028d0",
];
const CHIPS_TERMINAL_LINK: [&str; 7] = [
    "#97d3ac", "#7aa7e6", "#e0b36a", "#29603e", "#2f5fa8", "#7a3f99", "#3ff23f",
];

/// What the panel asks `run()` to do. Validation already happened here, so each
/// event is something `run()` may apply.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Event {
    Dismiss,
    /// Choose the interface preset.
    Theme(Theme),
    /// Replace all interface colour overrides at once.
    UiColors(UiOverrides),
    /// Put the interface colours, the terminal colours, or both back to the presets.
    ResetColours(ResetKind),
    /// Choose the terminal palette preset.
    TerminalMode(PaletteMode),
    /// Set or clear one terminal colour.
    TerminalColor(Token, Option<Rgb>),
    /// A text size step: -1 smaller, +1 larger.
    TextStep(i8),
    /// Choose the scrollback limit.
    Scrollback(Limit),
    /// Hide (true) or keep (false) the document inspector when a terminal is clicked.
    HideInspector(bool),
    /// Resume (true) or not (false) a restored pane's coding session on start.
    ResumeSessions(bool),
    /// Power saving mode on (true) or off (false).
    PowerSaving(bool),
    /// Ask (true) or not (false) before an ordinary-mode multiline paste.
    PasteWarning(bool),
    /// Every terminal pane's header bar at Half (true) or Full (false) height.
    PaneBarHalf(bool),
    /// Change, reset or clear a keyboard shortcut (already checked against the
    /// rules here; `run()` applies it, asks before a reset of all, and saves).
    Shortcut(super::shortcuts::Edit),
}

/// Values `run()` owns and the panel only shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Values {
    pub(super) text_points: i32,
    pub(super) can_smaller: bool,
    pub(super) can_larger: bool,
    pub(super) scrollback: Limit,
    /// A scrollback change is being saved; the dropdown waits.
    pub(super) scrollback_busy: bool,
    /// The document inspector hides when a terminal is clicked.
    pub(super) hide_inspector: bool,
    /// Starting a restored pane resumes the coding session it had.
    pub(super) resume_sessions: bool,
    /// Power saving mode is on (the switch, or the environment, set it).
    pub(super) power_saving: bool,
    /// The multiline-paste warning is on (SPEC-0002 §6.5); off by default.
    pub(super) paste_warning: bool,
    /// The panes' header bars are at Half height (SPEC-0002 §4.6); Full by default.
    pub(super) pane_bar_half: bool,
}

impl Default for Values {
    fn default() -> Self {
        Self {
            text_points: 14,
            can_smaller: true,
            can_larger: true,
            scrollback: Limit::DEFAULT,
            scrollback_busy: false,
            hide_inspector: false,
            resume_sessions: true,
            power_saving: false,
            paste_warning: false,
            pane_bar_half: false,
        }
    }
}

// --- Model -----------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Section {
    Interface,
    Terminal,
    Text,
    Scrollback,
    Behaviour,
}

impl Section {
    fn title(self) -> &'static str {
        match self {
            Section::Interface => "INTERFACE THEME",
            Section::Terminal => "TERMINAL PALETTE",
            Section::Text => "TERMINAL TEXT",
            Section::Scrollback => "SCROLLBACK",
            Section::Behaviour => "BEHAVIOUR",
        }
    }

    fn caption(self) -> &'static str {
        match self {
            Section::Interface => "The window, bars, sidebar and panels.",
            Section::Terminal => "Colours inside every console. Separate from the interface.",
            Section::Text => "Size of the text in every console.",
            Section::Scrollback => "Lines of history kept for each console.",
            Section::Behaviour => "How the inspector, restored consoles, redrawing and pasting behave.",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Section(Section),
    ThemeRow(Theme),
    ModeRow(PaletteMode),
    Colour(Field),
    Message(Scope),
    Advanced,
    TextSize,
    Scrollback,
    HideInspector,
    ResumeSessions,
    PowerSaving,
    PasteWarning,
    /// The terminal bars' Full / Half switch, the Interface section's last row.
    PaneBarHeight,
    /// A "Reset colours" button (and, for `All`, the note about the startup switch).
    ResetRow(ResetKind),
    Gap,
    /// A heading on the Shortcuts page.
    ShortcutGroup(super::shortcuts::Group),
    /// A shortcut row: its index in the registry.
    Shortcut(usize),
    /// "Reset all shortcuts".
    ShortcutResetAll,
    /// A row of the About page.
    About(about_page::Line),
}

/// Which colours a reset puts back to the presets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ResetKind {
    Interface,
    Terminal,
    All,
}

impl ResetKind {
    fn label(self) -> &'static str {
        match self {
            ResetKind::Interface => "Reset interface colours",
            ResetKind::Terminal => "Reset terminal colours",
            ResetKind::All => "Reset all colours",
        }
    }
}

impl Item {
    fn height(self) -> i32 {
        match self {
            Item::Section(_) => SECTION_H,
            Item::ThemeRow(_) | Item::ModeRow(_) => CHOICE_H,
            Item::Colour(Field::Term(Token::Ansi(_))) => ANSI_H,
            Item::Colour(_) => COLOUR_H,
            Item::Message(_) => MESSAGE_H,
            Item::Advanced => ADVANCED_H,
            Item::ResetRow(ResetKind::All) => RESET_ALL_H,
            Item::ResetRow(_) => RESET_H,
            Item::TextSize | Item::Scrollback | Item::HideInspector | Item::ResumeSessions => {
                CONTROL_H
            }
            Item::PowerSaving | Item::PasteWarning | Item::PaneBarHeight => CONTROL_H + POWER_NOTE_H,
            Item::Gap => GAP_H,
            Item::ShortcutGroup(_) => shortcuts_page::GROUP_H,
            Item::Shortcut(_) => shortcuts_page::SHORTCUT_H,
            Item::ShortcutResetAll => RESET_H,
            Item::About(line) => about_page::height(line),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Row {
    item: Item,
    top: i32,
    h: i32,
}

/// A validation note under a group of colours.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Message {
    pub(super) scope: Scope,
    /// A warning was applied; otherwise the change was not applied.
    pub(super) applied: bool,
    pub(super) text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hit {
    Close,
    Theme(Theme),
    Mode(PaletteMode),
    Hex(Field),
    Chip(Field, usize),
    Reset(Field),
    ResetColours(ResetKind),
    Advanced,
    TextSmaller,
    TextLarger,
    Scrollback,
    /// The On (true) or Off (false) segment of the hide-inspector toggle.
    HideInspector(bool),
    /// The On (true) or Off (false) segment of the resume-sessions toggle.
    ResumeSessions(bool),
    /// The On (true) or Off (false) segment of the power saving toggle.
    PowerSaving(bool),
    /// The On (true) or Off (false) segment of the paste warning toggle.
    PasteWarning(bool),
    /// The Half (true) or Full (false) segment of the terminal bar height switch.
    PaneBarHalf(bool),
    /// A page tab in the header.
    Page(Page),
    /// A shortcut row: start recording its new chord.
    ShortcutRow(usize),
    ShortcutReset(usize),
    ShortcutClear(usize),
    ShortcutResetAll,
    /// The About page's repository row: open it in the browser.
    AboutRepository,
    /// The About page's Copy button.
    AboutCopy,
}

/// Something the keyboard can land on, in reading order. Every control the
/// pointer can operate has a stop, so the whole panel works without a mouse:
/// Up/Down or Tab move between stops, Enter or Space operates one, Left/Right
/// adjusts the text size, Escape closes the panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stop {
    Theme(Theme),
    Mode(PaletteMode),
    /// A colour's hex field (Enter edits it).
    Hex(Field),
    /// A colour's Reset link, present only while the colour is overridden.
    Reset(Field),
    ResetColours(ResetKind),
    Advanced,
    TextSize,
    Scrollback,
    HideInspector,
    ResumeSessions,
    PowerSaving,
    PasteWarning,
    PaneBarHeight,
    /// A page tab in the header.
    Page(Page),
    /// A shortcut row (Enter records), its Reset and its Clear.
    Shortcut(usize),
    ShortcutReset(usize),
    ShortcutClear(usize),
    ShortcutResetAll,
    /// The repository link row and the Copy button on the About page.
    AboutRepository,
    AboutCopy,
}

/// The stops for the rows shown now, in row order.
fn stops(state: &State) -> Vec<Stop> {
    let mut out: Vec<Stop> = Page::ALL.into_iter().map(Stop::Page).collect();
    for row in state.rows() {
        match row.item {
            Item::ThemeRow(theme) => out.push(Stop::Theme(theme)),
            Item::ModeRow(mode) => out.push(Stop::Mode(mode)),
            Item::Colour(field) => {
                out.push(Stop::Hex(field));
                if field_overridden(field) {
                    out.push(Stop::Reset(field));
                }
            }
            Item::Advanced => out.push(Stop::Advanced),
            Item::ResetRow(kind) => out.push(Stop::ResetColours(kind)),
            Item::TextSize => out.push(Stop::TextSize),
            Item::Scrollback => out.push(Stop::Scrollback),
            Item::HideInspector => out.push(Stop::HideInspector),
            Item::ResumeSessions => out.push(Stop::ResumeSessions),
            Item::PowerSaving => out.push(Stop::PowerSaving),
            Item::PasteWarning => out.push(Stop::PasteWarning),
            Item::PaneBarHeight => out.push(Stop::PaneBarHeight),
            Item::Shortcut(_) | Item::ShortcutResetAll => shortcuts_page::push_stops(row.item, &mut out),
            Item::About(_) => about_page::push_stops(row.item, &mut out),
            Item::Section(_) | Item::Message(_) | Item::Gap | Item::ShortcutGroup(_) => {}
        }
    }
    out
}

/// The stop `delta` places from `current` (wrapping); the first stop when there
/// is no current one and the direction is forward, the last when backward.
fn step_stop(stops: &[Stop], current: Option<Stop>, delta: i32) -> Option<Stop> {
    if stops.is_empty() {
        return None;
    }
    let count = stops.len() as i32;
    let index = match current.and_then(|stop| stops.iter().position(|s| *s == stop)) {
        Some(index) => (index as i32 + delta).rem_euclid(count),
        None if delta >= 0 => 0,
        None => count - 1,
    };
    stops.get(index as usize).copied()
}

/// Where a stop sits inside its row, for the focus ring and for scrolling it
/// into view.
fn stop_rect(item: Item, rect: R, stop: Stop) -> Option<R> {
    match (item, stop) {
        (Item::ThemeRow(theme), Stop::Theme(wanted)) if theme == wanted => Some(rect),
        (Item::ModeRow(mode), Stop::Mode(wanted)) if mode == wanted => Some(rect),
        (Item::Colour(field), Stop::Hex(wanted)) if field == wanted => {
            let geo = colour_geometry(rect);
            Some(geo.hex)
        }
        (Item::Colour(field), Stop::Reset(wanted)) if field == wanted => {
            Some(colour_geometry(rect).reset)
        }
        (Item::Advanced, Stop::Advanced) => Some(rect),
        (Item::ResetRow(kind), Stop::ResetColours(wanted)) if kind == wanted => {
            Some(reset_button_geometry(kind, rect))
        }
        (Item::TextSize, Stop::TextSize) => Some(rect),
        (Item::HideInspector, Stop::HideInspector)
        | (Item::ResumeSessions, Stop::ResumeSessions) => {
            let (off, on) = toggle_geometry(rect);
            Some(R { x: off.x, y: off.y, w: on.x + on.w - off.x, h: off.h })
        }
        (Item::PowerSaving, Stop::PowerSaving)
        | (Item::PasteWarning, Stop::PasteWarning)
        | (Item::PaneBarHeight, Stop::PaneBarHeight) => {
            let (off, on) = toggle_geometry(control_part(rect));
            Some(R { x: off.x, y: off.y, w: on.x + on.w - off.x, h: off.h })
        }
        (Item::Scrollback, Stop::Scrollback) => Some(dropdown_geometry(rect)),
        (Item::Shortcut(_) | Item::ShortcutResetAll, _) => shortcuts_page::stop_rect(item, rect, stop),
        (Item::About(_), _) => about_page::stop_rect(item, rect, stop),
        _ => None,
    }
}

struct State {
    values: Values,
    advanced: bool,
    scroll: i32,
    hover: Option<Hit>,
    pressed: Option<Hit>,
    editing: Option<Field>,
    message: Option<Message>,
    /// The stop the keyboard is on. `None` until a key moves it, and again after
    /// a click, so the ring only shows while the keyboard is in use.
    focus: Option<Stop>,
    page: Page,
    /// The shortcut whose new chord the recorder is listening for.
    recording: Option<&'static str>,
    /// The shortcut a Shortcuts-page note is about.
    note_under: Option<&'static str>,
}

impl State {
    fn new() -> Self {
        Self {
            values: Values::default(),
            advanced: false,
            scroll: 0,
            hover: None,
            pressed: None,
            editing: None,
            message: None,
            focus: None,
            page: Page::General,
            recording: None,
            note_under: None,
        }
    }

    fn rows(&self) -> Vec<Row> {
        if self.page == Page::About {
            return about_page::rows();
        }
        if self.page == Page::Shortcuts {
            let note = self.message.as_ref().is_some_and(|m| m.scope == Scope::Shortcuts);
            return shortcuts_page::rows(self.note_under, note);
        }
        rows(
            self.advanced,
            self.message.as_ref().map(|message| message.scope),
        )
    }
}

fn rows(advanced: bool, message: Option<Scope>) -> Vec<Row> {
    let mut items: Vec<Item> = vec![
        Item::Section(Section::Interface),
    ];
    items.extend(Theme::ALL.map(Item::ThemeRow));
    for slot in Slot::ALL {
        items.push(Item::Colour(Field::Ui(slot)));
    }
    if message == Some(Scope::Interface) {
        items.push(Item::Message(Scope::Interface));
    }
    items.push(Item::ResetRow(ResetKind::Interface));
    // Not a colour, so after the run the reset closes; the resets leave it.
    items.push(Item::PaneBarHeight);
    items.push(Item::Gap);
    items.push(Item::Section(Section::Terminal));
    for mode in PaletteMode::ALL {
        items.push(Item::ModeRow(mode));
    }
    for token in [
        Token::Foreground,
        Token::Background,
        Token::Cursor,
        Token::SelectionBackground,
        Token::Link,
    ] {
        items.push(Item::Colour(Field::Term(token)));
    }
    if message == Some(Scope::Terminal) {
        items.push(Item::Message(Scope::Terminal));
    }
    items.push(Item::ResetRow(ResetKind::Terminal));
    items.push(Item::Advanced);
    if advanced {
        for index in 0..16u8 {
            items.push(Item::Colour(Field::Term(Token::Ansi(index))));
        }
    }
    items.push(Item::Gap);
    items.push(Item::Section(Section::Text));
    items.push(Item::TextSize);
    if message == Some(Scope::Text) {
        items.push(Item::Message(Scope::Text));
    }
    items.push(Item::Gap);
    items.push(Item::Section(Section::Scrollback));
    items.push(Item::Scrollback);
    if message == Some(Scope::Scrollback) {
        items.push(Item::Message(Scope::Scrollback));
    }
    items.push(Item::Gap);
    items.push(Item::Section(Section::Behaviour));
    items.push(Item::HideInspector);
    items.push(Item::ResumeSessions);
    items.push(Item::PowerSaving);
    items.push(Item::PasteWarning);
    items.push(Item::Gap);
    items.push(Item::ResetRow(ResetKind::All));
    // Room under the last row, so a scroll to the end (or a re-scroll after a
    // menu pick) never leaves it against the panel's edge.
    for _ in 0..3 {
        items.push(Item::Gap);
    }
    let mut top = 0;
    items
        .into_iter()
        .map(|item| {
            let row = Row {
                item,
                top,
                h: item.height(),
            };
            top += row.h;
            row
        })
        .collect()
}

fn content_height(rows: &[Row]) -> i32 {
    rows.last().map_or(0, |row| row.top + row.h)
}

fn viewport_height(panel_h: i32) -> i32 {
    (panel_h - HEADER_H).max(0)
}

fn clamp_scroll(scroll: i32, content: i32, viewport: i32) -> i32 {
    scroll.clamp(0, (content - viewport).max(0))
}

/// Panel-local geometry of a coloured row's parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ColourGeometry {
    label: R,
    swatch: R,
    hex: R,
    chips: [R; 7],
    reset: R,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct R {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

impl R {
    fn contains(self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

const CHIP: i32 = 20;
const CHIP_GAP: i32 = 5;

/// The seven preset chips need this much row width; a narrower panel (never
/// reached at the 730 px window minimum) drops them rather than overlapping the
/// Reset control.
fn chips_fit(row_width: i32) -> bool {
    row_width >= 500
}

fn colour_geometry(row: R) -> ColourGeometry {
    let cy = row.y + row.h / 2;
    let swatch = R {
        x: row.x + 150,
        y: cy - 14,
        w: 28,
        h: 28,
    };
    let hex = R {
        x: swatch.x + swatch.w + 8,
        y: cy - 15,
        w: 94,
        h: 30,
    };
    let chip_x = hex.x + hex.w + 14;
    let chips = std::array::from_fn(|index| R {
        x: chip_x + index as i32 * (CHIP + CHIP_GAP),
        y: cy - CHIP / 2,
        w: CHIP,
        h: CHIP,
    });
    let reset = R {
        x: row.x + row.w - 54,
        y: cy - 14,
        w: 54,
        h: 28,
    };
    ColourGeometry {
        label: R {
            x: row.x + 8,
            y: row.y,
            w: 138,
            h: row.h,
        },
        swatch,
        hex,
        chips,
        reset,
    }
}

/// The three controls of a text size row, right aligned.
fn text_size_geometry(row: R) -> (R, R, R) {
    let h = 34;
    let y = row.y + (row.h - h) / 2;
    let larger = R {
        x: row.x + row.w - 56,
        y,
        w: 56,
        h,
    };
    let points = R {
        x: larger.x - 84,
        y,
        w: 84,
        h,
    };
    let smaller = R {
        x: points.x - 56,
        y,
        w: 56,
        h,
    };
    (smaller, points, larger)
}

/// The Off and On segments of the hide-inspector toggle, right aligned.
fn toggle_geometry(row: R) -> (R, R) {
    let h = 34;
    let y = row.y + (row.h - h) / 2;
    let on = R { x: row.x + row.w - 64, y, w: 64, h };
    let off = R { x: on.x - 64, y, w: 64, h };
    (off, on)
}

/// The part of a power saving row that holds the switch; the note is below it.
fn control_part(row: R) -> R {
    R { h: CONTROL_H, ..row }
}

/// The reset button of a reset row: left aligned; the `All` row keeps its note
/// below it.
fn reset_button_geometry(kind: ResetKind, row: R) -> R {
    let y = match kind {
        ResetKind::All => row.y + 6,
        _ => row.y + (row.h - 32) / 2,
    };
    R { x: row.x + 8, y, w: 200, h: 32 }
}

fn dropdown_geometry(row: R) -> R {
    let h = 34;
    R {
        x: row.x + row.w - 170,
        y: row.y + (row.h - h) / 2,
        w: 170,
        h,
    }
}

fn close_rect(w: i32) -> R {
    R {
        x: w - 52,
        y: 22,
        w: 30,
        h: 30,
    }
}

/// The rectangle of `row` in panel-local coordinates for the current scroll.
fn row_rect(row: Row, w: i32, scroll: i32) -> R {
    R {
        x: PAD,
        y: HEADER_H + row.top - scroll,
        w: w - 2 * PAD,
        h: row.h,
    }
}

fn visible(rect: R, panel_h: i32) -> bool {
    rect.y + rect.h > HEADER_H && rect.y < panel_h
}

fn hit_test(state: &State, w: i32, h: i32, x: i32, y: i32) -> Option<Hit> {
    if close_rect(w).contains(x, y) {
        return Some(Hit::Close);
    }
    if let Some(tab) = shortcuts_page::tab_hit(w, x, y) {
        return Some(tab);
    }
    if y < HEADER_H || y >= h {
        return None;
    }
    for row in state.rows() {
        let rect = row_rect(row, w, state.scroll);
        if !rect.contains(x, y) || !visible(rect, h) {
            continue;
        }
        return match row.item {
            Item::ThemeRow(theme) => Some(Hit::Theme(theme)),
            Item::ModeRow(mode) => Some(Hit::Mode(mode)),
            Item::Colour(field) => {
                let geo = colour_geometry(rect);
                if geo.reset.contains(x, y) && field_overridden(field) {
                    Some(Hit::Reset(field))
                } else if geo.hex.contains(x, y) || geo.swatch.contains(x, y) {
                    Some(Hit::Hex(field))
                } else if chips_fit(rect.w) {
                    field
                        .chips()
                        .iter()
                        .enumerate()
                        .find(|(index, _)| geo.chips[*index].contains(x, y))
                        .map(|(index, _)| Hit::Chip(field, index))
                } else {
                    None
                }
            }
            Item::Advanced => Some(Hit::Advanced),
            Item::ResetRow(kind) => reset_button_geometry(kind, rect)
                .contains(x, y)
                .then_some(Hit::ResetColours(kind)),
            Item::TextSize => {
                let (smaller, _, larger) = text_size_geometry(rect);
                if smaller.contains(x, y) && state.values.can_smaller {
                    Some(Hit::TextSmaller)
                } else if larger.contains(x, y) && state.values.can_larger {
                    Some(Hit::TextLarger)
                } else {
                    None
                }
            }
            Item::HideInspector | Item::ResumeSessions => {
                let hit = if row.item == Item::ResumeSessions { Hit::ResumeSessions } else { Hit::HideInspector };
                let (off, on) = toggle_geometry(rect);
                if on.contains(x, y) {
                    Some(hit(true))
                } else if off.contains(x, y) {
                    Some(hit(false))
                } else {
                    None
                }
            }
            Item::PowerSaving | Item::PasteWarning | Item::PaneBarHeight => {
                let hit = match row.item {
                    Item::PasteWarning => Hit::PasteWarning,
                    Item::PaneBarHeight => Hit::PaneBarHalf,
                    _ => Hit::PowerSaving,
                };
                let (off, on) = toggle_geometry(control_part(rect));
                if on.contains(x, y) {
                    Some(hit(true))
                } else if off.contains(x, y) {
                    Some(hit(false))
                } else {
                    None
                }
            }
            Item::Scrollback => {
                if dropdown_geometry(rect).contains(x, y) && !state.values.scrollback_busy {
                    Some(Hit::Scrollback)
                } else {
                    None
                }
            }
            Item::Shortcut(_) | Item::ShortcutResetAll => shortcuts_page::hit(row.item, rect, x, y),
            Item::About(_) => about_page::hit(row.item, rect, x, y),
            _ => None,
        };
    }
    None
}

// --- Values and validation ---------------------------------------------------

/// The colour a row shows right now (the effective value).
fn field_value(field: Field) -> Rgb {
    match field {
        Field::Ui(Slot::Surface) => tokens().window,
        Field::Ui(Slot::Title) => tokens().pane_header,
        Field::Ui(Slot::Outline) => tokens().border,
        Field::Ui(Slot::Text) => tokens().text,
        Field::Ui(Slot::Accent) => tokens().accent_bright,
        Field::Ui(Slot::Link) => tokens().link,
        Field::Term(Token::Foreground) => terminal_palette::current().foreground,
        Field::Term(Token::Background) => terminal_palette::current().background,
        Field::Term(Token::Cursor) => terminal_palette::current().cursor,
        Field::Term(Token::SelectionBackground) => terminal_palette::current().selection_background,
        Field::Term(Token::Link) => terminal_palette::current().link,
        Field::Term(Token::Ansi(index)) => {
            terminal_palette::current().ansi[usize::from(index) % 16]
        }
    }
}

fn field_overridden(field: Field) -> bool {
    match field {
        Field::Ui(slot) => {
            let overrides = theme_tokens::ui_overrides();
            match slot {
                Slot::Surface => overrides.surface.is_some(),
                Slot::Title => overrides.title.is_some(),
                Slot::Outline => overrides.outline.is_some(),
                Slot::Text => overrides.text.is_some(),
                Slot::Accent => overrides.accent.is_some(),
                Slot::Link => overrides.link.is_some(),
            }
        }
        Field::Term(token) => terminal_palette::overrides().get(token).is_some(),
    }
}

/// `text` as a colour, with or without the `#`: six digits (`#rrggbb`), three
/// (`#rgb`, each digit doubled), or one or two (a grey: `0` and `00` are black,
/// `f` and `ff` white). One digit repeated four or five times (`0000`) is that
/// grey too. Case and surrounding space do not matter. Other four and five digit
/// forms are ambiguous (an alpha form?), so they are explained, not guessed.
pub(super) fn parse_typed_hex(text: &str) -> Option<Rgb> {
    let text = text.trim();
    let digits = text.strip_prefix('#').unwrap_or(text);
    if !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let first = digits.as_bytes().first().copied();
    if matches!(digits.len(), 4 | 5) && digits.bytes().all(|byte| Some(byte) == first) {
        return parse_typed_hex(&digits[..1]);
    }
    let doubled = |digits: &str| -> String { digits.chars().flat_map(|c| [c, c]).collect() };
    let six = match digits.len() {
        6 => digits.to_owned(),
        3 => doubled(digits),
        2 => digits.repeat(3),
        1 => doubled(digits).repeat(3),
        _ => return None,
    };
    parse_hex(&format!("#{six}"))
}

pub(super) fn ui_with(mut overrides: UiOverrides, slot: Slot, value: Option<Rgb>) -> UiOverrides {
    match slot {
        Slot::Surface => overrides.surface = value,
        Slot::Title => overrides.title = value,
        Slot::Outline => overrides.outline = value,
        Slot::Text => overrides.text = value,
        Slot::Accent => overrides.accent = value,
        Slot::Link => overrides.link = value,
    }
    overrides
}

/// The quiet advisory under a colour that was applied. Never a refusal.
fn describe_warning(warning: Warning) -> String {
    match warning {
        Warning::TextBelowRecommended(ratio) => {
            format!("Low contrast {ratio:.1}:1 for text on its worst surface (applied).")
        }
        Warning::AccentOnWindow(ratio) => {
            format!("Low contrast {ratio:.1}:1 for the accent on the window (applied).")
        }
        Warning::LinkOnSidebar(ratio) => {
            format!("Low contrast {ratio:.1}:1 for links on the sidebar (applied).")
        }
    }
}

/// What a proposed change to an interface colour does: it is always applied,
/// with an advisory when it reads poorly.
pub(super) struct UiVerdict {
    pub(super) overrides: UiOverrides,
    pub(super) note: Option<Message>,
}

pub(super) fn judge_ui(
    theme: Theme,
    current: UiOverrides,
    slot: Slot,
    value: Option<Rgb>,
) -> UiVerdict {
    let proposed = ui_with(current, slot, value);
    if value.is_none() {
        // A reset is always applied.
        return UiVerdict { overrides: proposed, note: None };
    }
    let note = check_overrides(theme, proposed)
        .warnings
        .first()
        .map(|warning| Message {
            scope: Scope::Interface,
            applied: true,
            text: describe_warning(*warning),
        });
    UiVerdict { overrides: proposed, note }
}

/// What a proposed change to a terminal colour does.
pub(super) enum TerminalVerdict {
    Apply(Option<Message>),
    Reject(Message),
}

pub(super) fn judge_terminal(
    mode: PaletteMode,
    interface: Theme,
    current: &Overrides,
    token: Token,
    value: Option<Rgb>,
) -> TerminalVerdict {
    let Some(value) = value else {
        return TerminalVerdict::Apply(None);
    };
    let findings = terminal_palette::check_override(mode, interface, current, token, value);
    if let Some(Finding::Rejected(reason)) = findings
        .iter()
        .find(|finding| matches!(finding, Finding::Rejected(_)))
    {
        return TerminalVerdict::Reject(Message {
            scope: Scope::Terminal,
            applied: false,
            text: format!("Not applied: {reason}."),
        });
    }
    let warning = findings.iter().find_map(|finding| match finding {
        Finding::Warning(reason) => Some(reason.clone()),
        Finding::Rejected(_) => None,
    });
    TerminalVerdict::Apply(warning.map(|text| Message {
        scope: Scope::Terminal,
        applied: true,
        text: format!("{text}."),
    }))
}

fn invalid_hex_message(scope: Scope) -> Message {
    Message {
        scope,
        applied: false,
        text: "Not applied: use 6 or 3 hex digits, for example #000000 or #0c0 (the # is optional).".to_owned(),
    }
}

// --- View ------------------------------------------------------------------

fn colour(rgb: Rgb) -> Color {
    theme::color(rgb)
}

fn text(label: &str, rect: R, ox: i32, oy: i32, size: i32, bold: bool, rgb: Rgb, align: Align) {
    draw::set_draw_color(colour(rgb));
    draw::set_font(
        if bold {
            theme::fonts::chrome_bold_font()
        } else {
            theme::fonts::chrome_font()
        },
        size,
    );
    draw::draw_text2(label, ox + rect.x, oy + rect.y, rect.w, rect.h, align);
}

fn fill_round(rect: R, ox: i32, oy: i32, radius: i32, fill: Rgb, line: Option<Rgb>) {
    draw::set_draw_color(colour(fill));
    draw::draw_rounded_rectf(ox + rect.x, oy + rect.y, rect.w, rect.h, radius);
    if let Some(line) = line {
        draw::set_draw_color(colour(line));
        draw::draw_rounded_rect(ox + rect.x, oy + rect.y, rect.w, rect.h, radius);
    }
}

/// Run `paint` once for each band of `outer` around `hole`, so nothing is painted
/// inside `hole` (where the real text input sits).
fn paint_around(ox: i32, oy: i32, outer: R, hole: R, paint: &dyn Fn()) {
    let bands = [
        R {
            x: outer.x,
            y: outer.y,
            w: outer.w,
            h: hole.y - outer.y,
        },
        R {
            x: outer.x,
            y: hole.y + hole.h,
            w: outer.w,
            h: outer.y + outer.h - (hole.y + hole.h),
        },
        R {
            x: outer.x,
            y: hole.y,
            w: hole.x - outer.x,
            h: hole.h,
        },
        R {
            x: hole.x + hole.w,
            y: hole.y,
            w: outer.x + outer.w - (hole.x + hole.w),
            h: hole.h,
        },
    ];
    for band in bands {
        if band.w > 0 && band.h > 0 {
            draw::push_clip(ox + band.x, oy + band.y, band.w, band.h);
            paint();
            draw::pop_clip();
        }
    }
}

/// Where the hex editor sits when `field` is being edited, panel-local.
fn editor_rect(state: &State, w: i32, field: Field) -> Option<R> {
    state
        .rows()
        .into_iter()
        .find(|row| row.item == Item::Colour(field))
        .map(|row| {
            let hex = colour_geometry(row_rect(row, w, state.scroll)).hex;
            // Inside the field's frame, where its text sits when not editing.
            R {
                x: hex.x + 8,
                y: hex.y + 3,
                w: (hex.w - 12).max(1),
                h: (hex.h - 6).max(1),
            }
        })
}

fn paint(widget: &Widget, state: &State) {
    let (ox, oy, w, h) = (widget.x(), widget.y(), widget.w(), widget.h());
    let hole = state
        .editing
        .and_then(|field| editor_rect(state, w, field))
        .filter(|rect| rect.y >= HEADER_H && rect.y + rect.h <= h);
    match hole {
        Some(hole) => paint_around(ox, oy, R { x: 0, y: 0, w, h }, hole, &|| {
            paint_all(ox, oy, w, h, state)
        }),
        None => paint_all(ox, oy, w, h, state),
    }
}

fn paint_all(ox: i32, oy: i32, w: i32, h: i32, state: &State) {
    let t = tokens();
    // The canvas paints its whole surface inside the panel's border, so a redraw
    // of the canvas alone (a hover, a popup menu closing) is complete.
    draw::set_draw_color(colour(t.popover));
    draw::draw_rounded_rectf(ox + 1, oy + 1, w - 2, h - 2, 9);

    // Header.
    text(
        "Settings",
        R {
            x: PAD + 2,
            y: 16,
            w: w - 120,
            h: 28,
        },
        ox,
        oy,
        22,
        true,
        t.text_strong,
        Align::Left | Align::Inside,
    );
    shortcuts_page::paint_tabs(w, ox, oy, state);
    text(
        state.page.subtitle(),
        R {
            x: PAD + 2,
            y: 44,
            w: w - 120,
            h: 20,
        },
        ox,
        oy,
        13,
        false,
        t.muted,
        Align::Left | Align::Inside,
    );
    let close = close_rect(w);
    if state.hover == Some(Hit::Close) {
        fill_round(close, ox, oy, 6, t.accent_fill, None);
    }
    icons::draw_in(
        Icon::Close,
        ox + close.x,
        oy + close.y,
        close.w,
        close.h,
        16,
        t.muted,
    );

    // The scrolling body, clipped below the header and two rows above the panel's
    // last painted row: the rounded surface fill does not reliably repaint that
    // row, so text drawn there during a scroll stayed behind as a strip of glyph
    // tops once the content moved on.
    draw::push_clip(ox + 1, oy + HEADER_H, w - 2, h - HEADER_H - 2);
    for row in state.rows() {
        let rect = row_rect(row, w, state.scroll);
        if !visible(rect, h) {
            continue;
        }
        paint_row(row.item, rect, ox, oy, state);
        if let Some(ring) = state.focus.and_then(|stop| stop_rect(row.item, rect, stop)) {
            if !matches!(row.item, Item::ResetRow(_)) {
                paint_focus_ring(ring, ox, oy);
            }
        }
    }
    draw::pop_clip();

    // The line under the header, drawn after the body so it is always on top.
    draw::set_draw_color(colour(t.border));
    draw::draw_line(ox + 1, oy + HEADER_H - 1, ox + w - 2, oy + HEADER_H - 1);

    // A scroll indicator, only when the content does not fit.
    let rows = state.rows();
    let content = content_height(&rows);
    let viewport = viewport_height(h);
    if content > viewport && viewport > 0 {
        let track_h = viewport - 12;
        let bar_h = (track_h * viewport / content).max(28);
        let travel = (track_h - bar_h).max(0);
        let max_scroll = (content - viewport).max(1);
        let bar_y = HEADER_H + 6 + travel * state.scroll / max_scroll;
        fill_round(
            R {
                x: w - 8,
                y: bar_y,
                w: 4,
                h: bar_h,
            },
            ox,
            oy,
            2,
            t.scrollbar,
            None,
        );
    }
}

/// The keyboard focus ring: a two-pixel outline in the link colour with a thin
/// outer line in the strong text colour, so it reads on both polarities and is
/// not colour alone (the line weight and the double edge mark it too).
fn paint_focus_ring(rect: R, ox: i32, oy: i32) {
    let t = tokens();
    let (x, y) = (ox + rect.x, oy + rect.y);
    draw::set_draw_color(colour(t.text_strong));
    draw::draw_rounded_rect(x - 3, y - 3, rect.w + 6, rect.h + 6, 8);
    draw::set_draw_color(colour(t.link));
    draw::set_line_style(draw::LineStyle::Solid, 2);
    draw::draw_rounded_rect(x - 1, y - 1, rect.w + 2, rect.h + 2, 7);
    draw::set_line_style(draw::LineStyle::Solid, 0);
}

fn paint_row(item: Item, rect: R, ox: i32, oy: i32, state: &State) {
    let t = tokens();
    match item {
        Item::Section(section) => {
            let label = R {
                x: rect.x + 2,
                y: rect.y + 8,
                w: rect.w,
                h: 16,
            };
            spaced_label(
                section.title(),
                ox + label.x,
                oy + label.y,
                label.h,
                t.muted,
            );
            text(
                section.caption(),
                R {
                    x: rect.x + 2,
                    y: rect.y + 24,
                    w: rect.w,
                    h: 16,
                },
                ox,
                oy,
                11,
                false,
                t.muted,
                Align::Left | Align::Inside,
            );
        }
        Item::ThemeRow(theme) => {
            let selected = Theme::current() == theme;
            let hover = state.hover == Some(Hit::Theme(theme));
            let pressed = hover && state.pressed == Some(Hit::Theme(theme));
            paint_choice_frame(rect, ox, oy, selected, hover, pressed);
            paint_theme_preview(theme, rect, ox, oy);
            paint_choice_label(
                theme.title(),
                match theme {
                    Theme::Dark => "The Cypress default palette.",
                    Theme::Light => "A light interface.",
                    Theme::HighContrast => "Black surfaces, white text.",
                },
                rect,
                ox,
                oy,
                selected,
                134,
                (theme == Theme::HighContrast).then_some(Icon::Contrast),
            );
        }
        Item::ModeRow(mode) => {
            let selected = terminal_palette::mode() == mode;
            let hover = state.hover == Some(Hit::Mode(mode));
            let pressed = hover && state.pressed == Some(Hit::Mode(mode));
            paint_choice_frame(rect, ox, oy, selected, hover, pressed);
            paint_mode_preview(mode, rect, ox, oy);
            paint_choice_label(
                mode.title(),
                match mode {
                    PaletteMode::MatchInterface => "Follows the interface theme.",
                    PaletteMode::Dark => "Dark terminal.",
                    PaletteMode::Light => "Light terminal.",
                    PaletteMode::Reference => "The Cypress default terminal colours.",
                },
                rect,
                ox,
                oy,
                selected,
                158,
                None,
            );
        }
        Item::Colour(field) => paint_colour_row(field, rect, ox, oy, state),
        Item::ResetRow(kind) => paint_reset_row(kind, rect, ox, oy, state),
        Item::Message(scope) => {
            if let Some(message) = state.message.as_ref().filter(|m| m.scope == scope) {
                let colour_of = if message.applied { t.warning } else { t.danger };
                icons::draw_in(
                    Icon::Warning,
                    ox + rect.x + 2,
                    oy + rect.y + 8,
                    18,
                    18,
                    14,
                    colour_of,
                );
                text(
                    &message.text,
                    R {
                        x: rect.x + 26,
                        y: rect.y + 4,
                        w: rect.w - 28,
                        h: rect.h - 6,
                    },
                    ox,
                    oy,
                    12,
                    false,
                    colour_of,
                    Align::Left | Align::Inside | Align::Wrap,
                );
            }
        }
        Item::Advanced => {
            let hover = state.hover == Some(Hit::Advanced);
            if hover {
                fill_round(
                    R {
                        x: rect.x,
                        y: rect.y + 4,
                        w: rect.w,
                        h: rect.h - 8,
                    },
                    ox,
                    oy,
                    7,
                    t.highlight_fill,
                    None,
                );
            }
            icons::draw_in(
                if state.advanced {
                    Icon::ChevronDown
                } else {
                    Icon::ChevronRight
                },
                ox + rect.x + 4,
                oy + rect.y,
                22,
                rect.h,
                16,
                t.text,
            );
            text(
                "Advanced colours (the sixteen ANSI colours)",
                R {
                    x: rect.x + 32,
                    y: rect.y,
                    w: rect.w - 32,
                    h: rect.h,
                },
                ox,
                oy,
                13,
                true,
                t.text,
                Align::Left | Align::Inside,
            );
        }
        Item::TextSize => paint_text_size(rect, ox, oy, state),
        Item::Scrollback => paint_scrollback(rect, ox, oy, state),
        Item::HideInspector => paint_toggle(
            rect,
            ox,
            oy,
            state,
            "Hide the document inspector when a terminal is clicked",
            state.values.hide_inspector,
            Hit::HideInspector,
        ),
        Item::ResumeSessions => paint_toggle(
            rect,
            ox,
            oy,
            state,
            "Resume coding sessions when starting a restored pane",
            state.values.resume_sessions,
            Hit::ResumeSessions,
        ),
        Item::PowerSaving => paint_noted_toggle(
            rect,
            ox,
            oy,
            state,
            "Power saving mode",
            "Lowers the redraw rate under heavy output to use less CPU, for example on a Raspberry Pi",
            state.values.power_saving,
            Hit::PowerSaving,
            ON_OFF,
        ),
        Item::PasteWarning => paint_noted_toggle(
            rect,
            ox,
            oy,
            state,
            "Ask before pasting text with line breaks",
            "Off by default. When on, a paste that can run lines as commands waits for Paste anyway.",
            state.values.paste_warning,
            Hit::PasteWarning,
            ON_OFF,
        ),
        Item::PaneBarHeight => paint_noted_toggle(
            rect,
            ox,
            oy,
            state,
            "Terminal bar height",
            "Half halves the bar on top of every terminal and gives the terminal the rows.",
            state.values.pane_bar_half,
            Hit::PaneBarHalf,
            ("Full", "Half"),
        ),
        Item::ShortcutGroup(_) | Item::Shortcut(_) | Item::ShortcutResetAll => {
            shortcuts_page::paint_row(item, rect, ox, oy, state)
        }
        Item::About(line) => about_page::paint_row(line, rect, ox, oy, state),
        Item::Gap => {}
    }
}

/// Small-caps style section text: bold, small, spaced.
fn spaced_label(label: &str, x: i32, y: i32, h: i32, ink: Rgb) {
    draw::set_draw_color(colour(ink));
    draw::set_font(theme::fonts::chrome_bold_font(), 11);
    let mut cx = x;
    for glyph in label.chars() {
        let s = glyph.to_string();
        let width = draw::measure(&s, false).0;
        draw::draw_text2(&s, cx, y, width + 4, h, Align::Left | Align::Inside);
        cx += width + 2;
    }
}

/// A selectable row's frame. The selected state is a fill, an outline AND a left
/// bar AND the check and word in `paint_choice_label`, so it never relies on
/// colour alone.
fn paint_choice_frame(rect: R, ox: i32, oy: i32, selected: bool, hover: bool, pressed: bool) {
    let t = tokens();
    let frame = R {
        x: rect.x,
        y: rect.y + 4,
        w: rect.w,
        h: rect.h - 8,
    };
    if selected {
        fill_round(frame, ox, oy, 6, t.row_selected, Some(t.accent_border));
        fill_round(
            R {
                x: frame.x,
                y: frame.y + 8,
                w: 3,
                h: frame.h - 16,
            },
            ox,
            oy,
            1,
            t.accent_bright,
            None,
        );
    } else if pressed {
        fill_round(frame, ox, oy, 6, t.pressed_fill, None);
    } else if hover {
        fill_round(frame, ox, oy, 6, t.hover_fill, None);
    }
    // An unselected row is flat: no box of its own.
}

fn paint_choice_label(
    title: &str,
    caption: &str,
    rect: R,
    ox: i32,
    oy: i32,
    selected: bool,
    preview_w: i32,
    icon: Option<Icon>,
) {
    let t = tokens();
    let mut left = rect.x + 14 + preview_w + 14;
    // On a solid selected fill (High contrast) the ink is the theme's own.
    let on = |normal: Rgb| if selected { t.on_selected(normal) } else { normal };
    if let Some(icon) = icon {
        icons::draw_in(icon, ox + left, oy + rect.y + 12, 18, 20, 16, on(t.text_strong));
        left += 24;
    }
    let room = rect.w - (left - rect.x) - 110;
    text(
        title,
        R {
            x: left,
            y: rect.y + 12,
            w: room,
            h: 20,
        },
        ox,
        oy,
        14,
        true,
        on(t.text_strong),
        Align::Left | Align::Inside,
    );
    text(
        caption,
        R {
            x: left,
            y: rect.y + 32,
            w: room,
            h: 18,
        },
        ox,
        oy,
        12,
        false,
        // The chosen row's fill is the accent: muted text drops under 4.5:1 there.
        if selected { on(t.text) } else { t.muted },
        Align::Left | Align::Inside,
    );
    if selected {
        icons::draw_in(
            Icon::Check,
            ox + rect.x + rect.w - 98,
            oy + rect.y + 4,
            20,
            rect.h - 8,
            16,
            on(t.accent_bright),
        );
        text(
            "Selected",
            R {
                x: rect.x + rect.w - 76,
                y: rect.y + 4,
                w: 66,
                h: rect.h - 8,
            },
            ox,
            oy,
            12,
            true,
            on(t.accent_bright),
            Align::Left | Align::Inside,
        );
    }
}

/// A miniature of the chrome in `theme`'s preset: window, header bar, a sidebar
/// strip, an accent pill and two text lines.
fn paint_theme_preview(theme: Theme, rect: R, ox: i32, oy: i32) {
    let p = theme.preset_tokens();
    let area = R {
        x: rect.x + 14,
        y: rect.y + 10,
        w: 134,
        h: rect.h - 20,
    };
    fill_round(area, ox, oy, 6, p.window, Some(p.border));
    // Header bar and the sidebar strip.
    draw::set_draw_color(colour(p.header));
    draw::draw_rectf(ox + area.x + 2, oy + area.y + 2, area.w - 4, 8);
    draw::set_draw_color(colour(p.sidebar));
    draw::draw_rectf(ox + area.x + 2, oy + area.y + 10, 30, area.h - 12);
    // Accent pill, active row and text lines.
    fill_round(
        R {
            x: area.x + 6,
            y: area.y + 4,
            w: 20,
            h: 4,
        },
        ox,
        oy,
        2,
        p.accent_bright,
        None,
    );
    draw::set_draw_color(colour(p.accent_fill));
    draw::draw_rectf(ox + area.x + 4, oy + area.y + 16, 26, 5);
    draw::set_draw_color(colour(p.text));
    draw::draw_rectf(ox + area.x + 40, oy + area.y + 16, 62, 3);
    draw::set_draw_color(colour(p.muted));
    draw::draw_rectf(ox + area.x + 40, oy + area.y + 24, 80, 3);
}

/// A miniature of the terminal in `mode`'s preset (without the user's colour
/// edits): its background, a prompt line and eight ANSI dots.
fn paint_mode_preview(mode: PaletteMode, rect: R, ox: i32, oy: i32) {
    let palette = terminal_palette::resolve(mode, Theme::current(), &Overrides::NONE);
    let area = R {
        x: rect.x + 14,
        y: rect.y + 10,
        w: 158,
        h: rect.h - 20,
    };
    fill_round(area, ox, oy, 6, palette.background, Some(tokens().border));
    draw::set_draw_color(colour(palette.foreground));
    draw::set_font(fltk::enums::Font::Courier, 11);
    draw::draw_text2(
        "~ $ ls",
        ox + area.x + 8,
        oy + area.y + 3,
        area.w - 16,
        16,
        Align::Left | Align::Inside,
    );
    for (slot, index) in [1usize, 2, 3, 4, 5, 6, 9, 10].into_iter().enumerate() {
        let cx = area.x + 10 + slot as i32 * 18;
        let cy = area.y + area.h - 14;
        draw::set_draw_color(colour(palette.ansi[index]));
        draw::draw_pie(ox + cx, oy + cy, 10, 10, 0.0, 360.0);
    }
    // The cursor block after the prompt.
    draw::set_draw_color(colour(palette.cursor));
    draw::draw_rectf(ox + area.x + 52, oy + area.y + 6, 6, 11);
}

fn paint_colour_row(field: Field, rect: R, ox: i32, oy: i32, state: &State) {
    let t = tokens();
    let geo = colour_geometry(rect);
    if let Field::Ui(slot) = field {
        let name = R { x: geo.label.x, y: geo.label.y + 6, w: geo.label.w, h: 18 };
        let hint = R { x: geo.label.x, y: geo.label.y + 24, w: geo.label.w, h: 14 };
        text(slot.label(), name, ox, oy, 13, false, t.text, Align::Left | Align::Inside);
        text(slot.hint(), hint, ox, oy, 10, false, t.muted, Align::Left | Align::Inside);
    } else {
        text(
            &field.label(),
            geo.label,
            ox,
            oy,
            13,
            false,
            t.text,
            Align::Left | Align::Inside,
        );
    }
    let value = field_value(field);
    fill_round(geo.swatch, ox, oy, 6, value, Some(t.border_input));
    let editing = state.editing == Some(field);
    let hex_hover = state.hover == Some(Hit::Hex(field));
    // While editing, the real input sits inside the field's frame and paints its
    // own text.
    {
        fill_round(
            geo.hex,
            ox,
            oy,
            5,
            t.input,
            Some(if editing {
                t.accent_bright
            } else if hex_hover {
                t.accent_border
            } else {
                t.border
            }),
        );
    }
    if !editing {
        text(
            &format_hex(value),
            R {
                x: geo.hex.x + 10,
                y: geo.hex.y,
                w: geo.hex.w - 14,
                h: geo.hex.h,
            },
            ox,
            oy,
            13,
            false,
            t.text_strong,
            Align::Left | Align::Inside,
        );
    }
    let chips: &[&str] = if chips_fit(rect.w) {
        field.chips()
    } else {
        &[]
    };
    for (index, chip) in chips.iter().enumerate() {
        let Some(rgb) = parse_hex(chip) else { continue };
        let rect = geo.chips[index];
        let hover = state.hover == Some(Hit::Chip(field, index));
        let chosen = value == rgb;
        fill_round(
            R {
                x: rect.x - 1,
                y: rect.y - 1,
                w: rect.w + 2,
                h: rect.h + 2,
            },
            ox,
            oy,
            5,
            if hover || chosen {
                t.accent_bright
            } else {
                t.border_input
            },
            None,
        );
        fill_round(rect, ox, oy, 4, rgb, None);
        if chosen {
            // A check on the chosen chip: the state is not colour alone.
            let ink = if theme_tokens::contrast_ratio(rgb, (0, 0, 0))
                > theme_tokens::contrast_ratio(rgb, (255, 255, 255))
            {
                (0, 0, 0)
            } else {
                (255, 255, 255)
            };
            icons::draw_in(
                Icon::Check,
                ox + rect.x,
                oy + rect.y,
                rect.w,
                rect.h,
                12,
                ink,
            );
        }
    }
    if field_overridden(field) {
        let hover = state.hover == Some(Hit::Reset(field));
        if hover {
            fill_round(geo.reset, ox, oy, 6, t.accent_fill, None);
        }
        text(
            "Reset",
            geo.reset,
            ox,
            oy,
            12,
            true,
            t.link,
            Align::Center | Align::Inside,
        );
    }
}

/// The colour reset buttons. They are drawn in a fixed black-on-white pair, not
/// from any colour role, so they stay legible whatever colours were chosen.
const RESET_INK: Rgb = (0, 0, 0);
const RESET_FILL: Rgb = (255, 255, 255);
const RESET_FILL_HOT: Rgb = (255, 238, 140);

fn paint_reset_row(kind: ResetKind, rect: R, ox: i32, oy: i32, state: &State) {
    let button = reset_button_geometry(kind, rect);
    let hot = state.hover == Some(Hit::ResetColours(kind));
    fill_round(button, ox, oy, 6, if hot { RESET_FILL_HOT } else { RESET_FILL }, Some(RESET_INK));
    text(
        kind.label(),
        button,
        ox,
        oy,
        13,
        true,
        RESET_INK,
        Align::Center | Align::Inside,
    );
    if state.focus == Some(Stop::ResetColours(kind)) {
        // The ring is fixed as well: a heavy black inset line inside the button.
        draw::set_draw_color(colour(RESET_INK));
        draw::set_line_style(draw::LineStyle::Solid, 3);
        draw::draw_rounded_rect(ox + button.x + 2, oy + button.y + 2, button.w - 4, button.h - 4, 4);
        draw::set_line_style(draw::LineStyle::Solid, 0);
    }
    if kind == ResetKind::All {
        let note = R { x: rect.x + 8, y: rect.y + 44, w: rect.w - 16, h: 46 };
        fill_round(note, ox, oy, 6, RESET_FILL, Some(RESET_INK));
        text(
            "Unreadable colours? Reset all colours, or start the app with the environment variable CYPRESS_WORKSPACE_RESET_COLORS=1 to ignore and clear the saved ones.",
            R { x: note.x + 10, y: note.y + 2, w: note.w - 20, h: note.h - 4 },
            ox,
            oy,
            11,
            false,
            RESET_INK,
            Align::Left | Align::Inside | Align::Wrap,
        );
    }
}

fn paint_segment(rect: R, ox: i32, oy: i32, label: &str, active: bool, hover: bool, pressed: bool, strong: bool) {
    paint_segment_face(rect, ox, oy, Face::Label(label), active, hover, pressed, strong);
}

/// What a segment shows: its words, or an icon (the text-size control).
enum Face<'a> {
    Label(&'a str),
    Icon(Icon),
}

fn paint_segment_face(rect: R, ox: i32, oy: i32, face: Face, active: bool, hover: bool, pressed: bool, strong: bool) {
    let t = tokens();
    // A segment that can be clicked answers the pointer whether or not it is the
    // chosen one.
    if pressed {
        fill_round(rect, ox, oy, 5, t.accent_press, None);
    } else if hover {
        fill_round(rect, ox, oy, 5, if active { t.accent_hover } else { t.highlight_fill }, None);
    }
    let ink = if active {
        t.text_strong
    } else if hover {
        t.text
    } else {
        t.muted
    };
    match face {
        Face::Label(label) => text(
            label,
            rect,
            ox,
            oy,
            if strong { 14 } else { 13 },
            strong,
            ink,
            Align::Center | Align::Inside,
        ),
        Face::Icon(icon) => icons::draw_in(icon, ox + rect.x, oy + rect.y, rect.w, rect.h, 16, ink),
    }
}

fn paint_text_size(rect: R, ox: i32, oy: i32, state: &State) {
    let t = tokens();
    text(
        "Size",
        R {
            x: rect.x + 8,
            y: rect.y,
            w: 200,
            h: rect.h,
        },
        ox,
        oy,
        13,
        false,
        t.text,
        Align::Left | Align::Inside,
    );
    let (smaller, points, larger) = text_size_geometry(rect);
    let whole = R {
        x: smaller.x,
        y: smaller.y,
        w: larger.x + larger.w - smaller.x,
        h: smaller.h,
    };
    fill_round(whole, ox, oy, 5, t.input, Some(t.border));
    for edge in [points.x, larger.x] {
        draw::set_draw_color(colour(t.border));
        draw::draw_line(
            ox + edge,
            oy + whole.y + 6,
            ox + edge,
            oy + whole.y + whole.h - 6,
        );
    }
    let values = state.values;
    paint_segment_face(
        smaller,
        ox,
        oy,
        Face::Icon(Icon::Minus),
        values.can_smaller,
        state.hover == Some(Hit::TextSmaller),
        state.pressed == Some(Hit::TextSmaller) && state.hover == Some(Hit::TextSmaller),
        true,
    );
    text(
        &format!("{} pt", values.text_points),
        points,
        ox,
        oy,
        13,
        true,
        t.text_strong,
        Align::Center | Align::Inside,
    );
    paint_segment_face(
        larger,
        ox,
        oy,
        Face::Icon(Icon::Plus),
        values.can_larger,
        state.hover == Some(Hit::TextLarger),
        state.pressed == Some(Hit::TextLarger) && state.hover == Some(Hit::TextLarger),
        true,
    );
}

/// An Off/On toggle row: `label` on the left, `value` chosen, `hit` naming
/// each segment.
fn paint_toggle(
    rect: R,
    ox: i32,
    oy: i32,
    state: &State,
    label: &str,
    value: bool,
    hit: fn(bool) -> Hit,
) {
    let t = tokens();
    let (off, on) = toggle_geometry(rect);
    text(
        label,
        R {
            x: rect.x + 8,
            y: rect.y,
            w: off.x - rect.x - 16,
            h: rect.h,
        },
        ox,
        oy,
        13,
        false,
        t.text,
        Align::Left | Align::Inside,
    );
    let whole = R {
        x: off.x,
        y: off.y,
        w: on.x + on.w - off.x,
        h: off.h,
    };
    fill_round(whole, ox, oy, 5, t.input, Some(t.border));
    let chosen = if value { on } else { off };
    fill_round(
        R {
            x: chosen.x + 3,
            y: chosen.y + 3,
            w: chosen.w - 6,
            h: chosen.h - 6,
        },
        ox,
        oy,
        6,
        t.highlight_fill,
        None,
    );
    draw::set_draw_color(colour(t.border));
    draw::draw_line(ox + on.x, oy + whole.y + 6, ox + on.x, oy + whole.y + whole.h - 6);
    for (segment, label, segment_value) in [(off, "Off", false), (on, "On", true)] {
        paint_segment(
            segment,
            ox,
            oy,
            label,
            value == segment_value,
            state.hover == Some(hit(segment_value)),
            state.pressed == Some(hit(segment_value)) && state.hover == Some(hit(segment_value)),
            true,
        );
    }
}

/// The segment labels of an Off/On switch.
const ON_OFF: (&str, &str) = ("Off", "On");

/// A two-segment switch like the hide-inspector one, with a one-line note under
/// it: Power saving mode, the paste warning and the terminal bar height. `labels`
/// names the left (false) and right (true) segments.
#[allow(clippy::too_many_arguments)]
fn paint_noted_toggle(
    rect: R,
    ox: i32,
    oy: i32,
    state: &State,
    label: &str,
    note: &str,
    value: bool,
    hit: fn(bool) -> Hit,
    (off_label, on_label): (&str, &str),
) {
    let t = tokens();
    let top = control_part(rect);
    let (off, on) = toggle_geometry(top);
    text(
        label,
        R { x: rect.x + 8, y: top.y, w: off.x - rect.x - 16, h: top.h },
        ox,
        oy,
        13,
        false,
        t.text,
        Align::Left | Align::Inside,
    );
    text(
        note,
        R { x: rect.x + 8, y: top.y + top.h - 8, w: rect.w - 16, h: POWER_NOTE_H },
        ox,
        oy,
        11,
        false,
        t.muted,
        Align::Left | Align::Inside,
    );
    let whole = R { x: off.x, y: off.y, w: on.x + on.w - off.x, h: off.h };
    fill_round(whole, ox, oy, 5, t.input, Some(t.border));
    let chosen = if value { on } else { off };
    fill_round(
        R { x: chosen.x + 3, y: chosen.y + 3, w: chosen.w - 6, h: chosen.h - 6 },
        ox,
        oy,
        6,
        t.highlight_fill,
        None,
    );
    draw::set_draw_color(colour(t.border));
    draw::draw_line(ox + on.x, oy + whole.y + 6, ox + on.x, oy + whole.y + whole.h - 6);
    for (segment, label, segment_value) in [(off, off_label, false), (on, on_label, true)] {
        paint_segment(
            segment,
            ox,
            oy,
            label,
            value == segment_value,
            state.hover == Some(hit(segment_value)),
            state.pressed == Some(hit(segment_value)) && state.hover == Some(hit(segment_value)),
            true,
        );
    }
}

fn paint_scrollback(rect: R, ox: i32, oy: i32, state: &State) {
    let t = tokens();
    text(
        "History per console",
        R {
            x: rect.x + 8,
            y: rect.y,
            w: 220,
            h: rect.h,
        },
        ox,
        oy,
        13,
        false,
        t.text,
        Align::Left | Align::Inside,
    );
    let drop = dropdown_geometry(rect);
    let hover = state.hover == Some(Hit::Scrollback);
    let busy = state.values.scrollback_busy;
    fill_round(
        drop,
        ox,
        oy,
        5,
        if hover { t.hover_fill } else { t.input },
        Some(if hover {
            t.accent_border
        } else {
            t.border
        }),
    );
    // The history icon: scrollback is what the terminal remembers.
    icons::draw_in(
        Icon::Sessions,
        ox + drop.x + 8,
        oy + drop.y,
        22,
        drop.h,
        14,
        if busy { t.faint } else { t.muted },
    );
    let label = if busy {
        "Saving…".to_owned()
    } else {
        state.values.scrollback.label().to_owned()
    };
    text(
        &label,
        R {
            x: drop.x + 34,
            y: drop.y,
            w: drop.w - 60,
            h: drop.h,
        },
        ox,
        oy,
        13,
        false,
        t.text_strong,
        Align::Left | Align::Inside,
    );
    icons::draw_in(
        Icon::ChevronDown,
        ox + drop.x + drop.w - 28,
        oy + drop.y,
        22,
        drop.h,
        14,
        t.muted,
    );
}

// --- Shared behaviour --------------------------------------------------------

struct Shared {
    state: RefCell<State>,
    send: app::Sender<Action>,
    editor: RefCell<Option<Input>>,
}

impl Shared {
    fn emit(&self, event: Event) {
        self.send.send(Action::Settings(event));
    }

    /// A press on a power saving segment: the event goes out only when the
    /// choice differs from what is shown.
    fn choose_power_saving(&self, value: bool) {
        if self.state.borrow().values.power_saving != value {
            self.emit(Event::PowerSaving(value));
        }
    }

    fn set_message(&self, message: Option<Message>) {
        self.state.borrow_mut().message = message;
    }

    /// Apply a colour change from a chip, a typed value or a Reset.
    fn apply_colour(&self, field: Field, value: Option<Rgb>) {
        match field {
            Field::Ui(slot) => {
                let theme = Theme::current();
                let verdict = judge_ui(theme, theme_tokens::ui_overrides(), slot, value);
                self.set_message(verdict.note);
                self.emit(Event::UiColors(verdict.overrides));
            }
            Field::Term(token) => {
                match judge_terminal(
                    terminal_palette::mode(),
                    Theme::current(),
                    &terminal_palette::overrides(),
                    token,
                    value,
                ) {
                    TerminalVerdict::Apply(note) => {
                        self.set_message(note);
                        self.emit(Event::TerminalColor(token, value));
                    }
                    TerminalVerdict::Reject(message) => self.set_message(Some(message)),
                }
            }
        }
    }

    /// Finish editing a hex field: apply a valid value, explain an invalid one.
    /// The input is hidden by the caller (`stop_editing`).
    fn commit_edit(&self, typed: &str, field: Field) {
        if typed.trim().is_empty() {
            return;
        }
        match parse_typed_hex(typed) {
            Some(rgb) if rgb == field_value(field) => {}
            Some(rgb) => self.apply_colour(field, Some(rgb)),
            None => self.set_message(Some(invalid_hex_message(field.scope()))),
        }
    }

    /// Leave the editor. `commit` applies what was typed; otherwise it is
    /// discarded. Returns the field that was being edited.
    fn stop_editing(&self, canvas: &Widget, commit: bool) {
        let field = self.state.borrow_mut().editing.take();
        let Some(field) = field else { return };
        let editor = self.editor.borrow().clone();
        let typed = editor.as_ref().map(Input::value).unwrap_or_default();
        if let Some(mut editor) = editor {
            editor.hide();
        }
        if commit {
            self.commit_edit(&typed, field);
        }
        let mut canvas = canvas.clone();
        let _ = canvas.take_focus();
        canvas.redraw();
    }

    fn start_editing(&self, canvas: &Widget, field: Field) {
        let (rect, current) = {
            let mut state = self.state.borrow_mut();
            let Some(rect) = editor_rect(&state, canvas.w(), field) else {
                return;
            };
            state.editing = Some(field);
            state.message = None;
            (rect, format_hex(field_value(field)))
        };
        let editor = self.editor.borrow().clone();
        if let Some(mut editor) = editor {
            editor.resize(canvas.x() + rect.x, canvas.y() + rect.y, rect.w, rect.h);
            editor.set_value(&current);
            editor.show();
            let _ = editor.take_focus();
            editor.set_position(editor.value().len() as i32).ok();
            editor.set_mark(0).ok();
            editor.redraw();
        }
        canvas.clone().redraw();
    }

    /// Carry out a completed click on `hit`.
    fn activate(&self, hit: Hit, canvas: &Widget, anchor: (i32, i32)) {
        match hit {
            Hit::Close => self.emit(Event::Dismiss),
            Hit::Theme(theme) => {
                if Theme::current() != theme {
                    // Choosing a theme shows that theme's own colours: the four
                    // interface colours that were changed are cleared.
                    let edited = !theme_tokens::ui_overrides().is_default();
                    self.set_message(edited.then(|| Message {
                        scope: Scope::Interface,
                        applied: true,
                        text: format!("Interface colours reset to the {} preset.", sentence_case(theme.name())),
                    }));
                    self.emit(Event::Theme(theme));
                }
            }
            Hit::Mode(mode) => {
                if terminal_palette::mode() != mode {
                    self.set_message(None);
                    self.emit(Event::TerminalMode(mode));
                }
            }
            Hit::Hex(field) => self.start_editing(canvas, field),
            Hit::Chip(field, index) => {
                if let Some(rgb) = field.chips().get(index).and_then(|chip| parse_hex(chip)) {
                    self.apply_colour(field, Some(rgb));
                }
            }
            Hit::Reset(field) => {
                self.set_message(None);
                self.apply_colour(field, None);
            }
            Hit::ResetColours(kind) => {
                self.set_message(None);
                self.emit(Event::ResetColours(kind));
            }
            Hit::Advanced => {
                let mut state = self.state.borrow_mut();
                state.advanced = !state.advanced;
                let content = content_height(&state.rows());
                let viewport = viewport_height(canvas.h());
                state.scroll = clamp_scroll(state.scroll, content, viewport);
            }
            Hit::HideInspector(value) => {
                if self.state.borrow().values.hide_inspector != value {
                    self.emit(Event::HideInspector(value));
                }
            }
            Hit::ResumeSessions(value) => {
                if self.state.borrow().values.resume_sessions != value {
                    self.emit(Event::ResumeSessions(value));
                }
            }
            Hit::PowerSaving(value) => self.choose_power_saving(value),
            Hit::PasteWarning(value) => {
                if self.state.borrow().values.paste_warning != value {
                    self.emit(Event::PasteWarning(value));
                }
            }
            Hit::PaneBarHalf(value) => {
                if self.state.borrow().values.pane_bar_half != value {
                    self.emit(Event::PaneBarHalf(value));
                }
            }
            Hit::Page(page) => self.show_page(canvas, page),
            Hit::ShortcutRow(index) => self.start_recording(index),
            Hit::ShortcutReset(index) => {
                self.edit_row(index, super::shortcuts::Edit::Reset(super::shortcuts::SPECS[index].id))
            }
            Hit::ShortcutClear(index) => {
                self.edit_row(index, super::shortcuts::Edit::Clear(super::shortcuts::SPECS[index].id))
            }
            Hit::AboutRepository => about_page::open_repository(),
            Hit::AboutCopy => about_page::copy_report(),
            Hit::ShortcutResetAll => {
                self.stop_recording();
                self.state.borrow_mut().note_under = None;
                self.emit(Event::Shortcut(super::shortcuts::Edit::ResetAll));
            }
            Hit::TextSmaller => self.emit(Event::TextStep(-1)),
            Hit::TextLarger => self.emit(Event::TextStep(1)),
            Hit::Scrollback => {
                let current = self.state.borrow().values.scrollback;
                let presets = Limit::presets();
                // Menu labels must be static; the current limit carries a check.
                let labels: &'static [&'static str; 5] =
                    match presets.iter().position(|limit| *limit == current) {
                        Some(0) => &SCROLLBACK_MENU[0],
                        Some(1) => &SCROLLBACK_MENU[1],
                        Some(2) => &SCROLLBACK_MENU[2],
                        Some(3) => &SCROLLBACK_MENU[3],
                        Some(_) => &SCROLLBACK_MENU[4],
                        None => &SCROLLBACK_MENU[5],
                    };
                let entries: Vec<menu_popup::Entry> = labels
                    .iter()
                    .map(|label| menu_popup::Entry::new(label, true))
                    .collect();
                let at = (canvas.x() + anchor.0, canvas.y() + anchor.1);
                let limit = app::first_window().map(|window| window.w());
                let chosen = menu_popup::popup(&entries, at.0, at.1, 200, limit);
                if let Some(limit) = chosen.and_then(|index| presets.get(index).copied()) {
                    if limit != current {
                        self.emit(Event::Scrollback(limit));
                    }
                }
            }
        }
        canvas.clone().redraw();
    }
}

/// The scroll offset that brings the content span `top..bottom` fully into a
/// viewport `viewport` tall, moving as little as possible.
fn scroll_to_show(scroll: i32, top: i32, bottom: i32, viewport: i32, content: i32) -> i32 {
    const MARGIN: i32 = 8;
    let next = if top - MARGIN < scroll {
        top - MARGIN
    } else if bottom + MARGIN > scroll + viewport {
        bottom + MARGIN - viewport
    } else {
        scroll
    };
    clamp_scroll(next, content, viewport)
}

/// Keyboard operation of the panel: the stops, and what each key does to them.
impl Shared {
    /// Move the keyboard to the next or previous stop and scroll it into view.
    fn move_focus(&self, canvas: &mut Widget, delta: i32) {
        // An open hex editor would no longer sit over its field.
        if self.state.borrow().editing.is_some() {
            self.stop_editing(canvas, false);
        }
        let changed = {
            let mut state = self.state.borrow_mut();
            let list = stops(&state);
            let next = step_stop(&list, state.focus, delta);
            if next == state.focus {
                false
            } else {
                state.focus = next;
                if let Some(stop) = next {
                    let width = canvas.w();
                    let viewport = viewport_height(canvas.h());
                    let rows = state.rows();
                    let content = content_height(&rows);
                    for row in rows {
                        if let Some(rect) = stop_rect(row.item, row_rect(row, width, 0), stop) {
                            let top = rect.y - HEADER_H;
                            state.scroll = scroll_to_show(
                                state.scroll,
                                top,
                                top + rect.h,
                                viewport,
                                content,
                            );
                            break;
                        }
                    }
                }
                true
            }
        };
        if changed {
            canvas.redraw();
        }
    }

    /// Operate the stop the keyboard is on, exactly as a click on it would.
    fn activate_focus(&self, canvas: &mut Widget) {
        let (stop, anchor) = {
            let state = self.state.borrow();
            let Some(stop) = state.focus else { return };
            let anchor = popup_anchor(&state, canvas.w(), canvas.h(), Hit::Scrollback);
            (stop, anchor)
        };
        let hit = match stop {
            Stop::Theme(theme) => Hit::Theme(theme),
            Stop::Mode(mode) => Hit::Mode(mode),
            Stop::Hex(field) => Hit::Hex(field),
            Stop::Reset(field) => Hit::Reset(field),
            Stop::ResetColours(kind) => Hit::ResetColours(kind),
            Stop::Advanced => Hit::Advanced,
            Stop::Scrollback => Hit::Scrollback,
            Stop::HideInspector => {
                let now = self.state.borrow().values.hide_inspector;
                Hit::HideInspector(!now)
            }
            Stop::ResumeSessions => {
                let now = self.state.borrow().values.resume_sessions;
                Hit::ResumeSessions(!now)
            }
            Stop::PowerSaving => {
                let now = self.state.borrow().values.power_saving;
                Hit::PowerSaving(!now)
            }
            Stop::PasteWarning => {
                let now = self.state.borrow().values.paste_warning;
                Hit::PasteWarning(!now)
            }
            Stop::PaneBarHeight => {
                let now = self.state.borrow().values.pane_bar_half;
                Hit::PaneBarHalf(!now)
            }
            // The text size is stepped with Left and Right.
            Stop::TextSize => return,
            other => match shortcuts_page::stop_hit(other).or_else(|| about_page::stop_hit(other)) {
                Some(hit) => hit,
                None => return,
            },
        };
        self.activate(hit, canvas, anchor);
        // A reset or a toggle can remove the stop it was on.
        let mut state = self.state.borrow_mut();
        let list = stops(&state);
        if state.focus.is_some_and(|stop| !list.contains(&stop)) {
            state.focus = list.first().copied();
        }
    }

    /// Left and Right step the text size while it has the keyboard.
    fn adjust_focus(&self, delta: i32) {
        let (on_text, can) = {
            let state = self.state.borrow();
            (
                state.focus == Some(Stop::TextSize),
                if delta < 0 {
                    state.values.can_smaller
                } else {
                    state.values.can_larger
                },
            )
        };
        if on_text && can {
            self.emit(Event::TextStep(delta as i8));
        }
    }
}

fn tooltip(hit: Hit) -> Option<&'static std::ffi::CStr> {
    match hit {
        Hit::Close => Some(c"Close · Escape"),
        Hit::Reset(_) => Some(c"Back to the preset colour"),
        Hit::ResetColours(_) => Some(c"Put the colours back to the preset"),
        Hit::Hex(_) => Some(c"Type a colour like #1a2b3c or #1ac (3 or 6 digits), then press Enter"),
        Hit::Chip(..) => Some(c"Use this colour"),
        Hit::TextSmaller => Some(c"Smaller terminal text"),
        Hit::TextLarger => Some(c"Larger terminal text"),
        Hit::HideInspector(_) => Some(c"Whether clicking a terminal hides the document inspector"),
        Hit::ResumeSessions(_) => Some(
            c"Whether Start console on a restored pane takes up the Claude Code, OpenCode, Codex or Prime Agent session that ran in it",
        ),
        Hit::PowerSaving(_) => Some(c"Lower the redraw rate under heavy output to use less CPU"),
        Hit::PasteWarning(_) => Some(c"Whether a paste whose line breaks would act as Enter waits for Paste anyway"),
        Hit::PaneBarHalf(_) => Some(c"Full or half height for the bar on top of every terminal"),
        _ => shortcuts_page::tooltip(hit).or_else(|| about_page::tooltip(hit)),
    }
}

/// Where a popup menu for `hit` appears: under the control, panel-local.
fn popup_anchor(state: &State, w: i32, h: i32, hit: Hit) -> (i32, i32) {
    if hit == Hit::Scrollback {
        for row in state.rows() {
            if row.item == Item::Scrollback {
                let drop = dropdown_geometry(row_rect(row, w, state.scroll));
                return (drop.x, (drop.y + drop.h + 2).min(h - 4));
            }
        }
    }
    (w / 2, h / 2)
}

fn handle_canvas(widget: &mut Widget, shared: &Rc<Shared>, event: fltk::enums::Event) -> bool {
    let at = |widget: &Widget| (app::event_x() - widget.x(), app::event_y() - widget.y());
    match event {
        fltk::enums::Event::Enter | fltk::enums::Event::Move | fltk::enums::Event::Drag => {
            let (x, y) = at(widget);
            // FLTK can deliver another event while `redraw` or the tooltip run, so
            // no state borrow may be held across them.
            let (changed, next) = {
                let mut state = shared.state.borrow_mut();
                let next = hit_test(&state, widget.w(), widget.h(), x, y);
                let changed = state.hover != next;
                if changed {
                    state.hover = next;
                }
                (changed, next)
            };
            if changed {
                widget.redraw();
                if let Some(tip) = next.and_then(tooltip) {
                    fltk::misc::Tooltip::enter_area(widget, 0, 0, widget.w(), widget.h(), tip);
                }
            }
            true
        }
        fltk::enums::Event::Leave => {
            let changed = shared.state.borrow_mut().hover.take().is_some();
            if changed {
                widget.redraw();
            }
            true
        }
        fltk::enums::Event::Push => {
            // A press anywhere ends a recording; the press then acts as usual.
            if shared.state.borrow().recording.is_some() {
                shared.stop_recording();
            }
            // A press on the panel while a hex field is being edited commits it.
            let editing = shared.state.borrow().editing.is_some();
            if editing {
                shared.stop_editing(widget, true);
            }
            let (x, y) = at(widget);
            let hit = {
                let state = shared.state.borrow();
                hit_test(&state, widget.w(), widget.h(), x, y)
            };
            {
                let mut state = shared.state.borrow_mut();
                state.pressed = hit;
                // The pointer is in use: the keyboard ring goes away.
                state.focus = None;
            }
            let _ = widget.take_focus();
            widget.redraw();
            true
        }
        fltk::enums::Event::Released => {
            let (x, y) = at(widget);
            let (released, pressed) = {
                let mut state = shared.state.borrow_mut();
                (
                    hit_test(&state, widget.w(), widget.h(), x, y),
                    state.pressed.take(),
                )
            };
            if let (Some(pressed), Some(released)) = (pressed, released) {
                if pressed == released {
                    let anchor = {
                        let state = shared.state.borrow();
                        popup_anchor(&state, widget.w(), widget.h(), released)
                    };
                    shared.activate(released, widget, anchor);
                }
            }
            widget.redraw();
            true
        }
        fltk::enums::Event::MouseWheel => {
            let step = match app::event_dy() {
                fltk::app::MouseWheel::Down => 48,
                fltk::app::MouseWheel::Up => -48,
                _ => 0,
            };
            scroll_by(widget, shared, step);
            true
        }
        // The canvas holds the keyboard while the panel is open, so no key
        // can reach a terminal underneath.
        fltk::enums::Event::Focus => true,
        fltk::enums::Event::Unfocus => {
            if shared.state.borrow().recording.is_some() {
                shared.stop_recording();
                widget.redraw();
            }
            true
        }
        // The recorder takes every key while it listens, Escape included.
        fltk::enums::Event::KeyDown if shared.state.borrow().recording.is_some() => {
            shared.record_key(app::event_key(), app::event_state());
            widget.redraw();
            true
        }
        fltk::enums::Event::KeyDown => {
            let (key, state) = (app::event_key(), app::event_state());
            if let Some(action) = launcher::panel_shortcut(PaneCommand::Settings, key, state) {
                shared.send.send(action);
                return true;
            }
            let shift = state.contains(Shortcut::Shift);
            match key_action(key, shift, viewport_height(widget.h())) {
                KeyAction::Dismiss => shared.emit(Event::Dismiss),
                KeyAction::Scroll(delta) => scroll_by(widget, shared, delta),
                KeyAction::Move(delta) => shared.move_focus(widget, delta),
                KeyAction::Activate => shared.activate_focus(widget),
                KeyAction::Adjust(delta) => shared.adjust_focus(delta),
                KeyAction::Ignore => {}
            }
            // Every key is consumed while the panel holds the keyboard.
            true
        }
        fltk::enums::Event::KeyUp => true,
        _ => false,
    }
}

/// What a key does while the panel holds the keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KeyAction {
    Dismiss,
    Scroll(i32),
    /// Move to the next (+1) or previous (-1) stop.
    Move(i32),
    /// Operate the stop the keyboard is on.
    Activate,
    /// Left (-1) or Right (+1): step the text size when it has the keyboard.
    Adjust(i32),
    Ignore,
}

fn key_action(key: Key, shift: bool, viewport: i32) -> KeyAction {
    match key {
        Key::Escape => KeyAction::Dismiss,
        Key::Up => KeyAction::Move(-1),
        Key::Down => KeyAction::Move(1),
        Key::Tab => KeyAction::Move(if shift { -1 } else { 1 }),
        Key::Enter | Key::KPEnter => KeyAction::Activate,
        _ if key == Key::from_char(' ') => KeyAction::Activate,
        Key::Left => KeyAction::Adjust(-1),
        Key::Right => KeyAction::Adjust(1),
        Key::PageUp => KeyAction::Scroll(-(viewport - 48)),
        Key::PageDown => KeyAction::Scroll(viewport - 48),
        Key::Home => KeyAction::Scroll(-100_000),
        Key::End => KeyAction::Scroll(100_000),
        _ => KeyAction::Ignore,
    }
}

fn scroll_by(widget: &mut Widget, shared: &Rc<Shared>, delta: i32) {
    let editing = shared.state.borrow().editing.is_some();
    if editing {
        // The editor would no longer sit over its field.
        shared.stop_editing(widget, false);
    }
    let changed = {
        let mut state = shared.state.borrow_mut();
        let content = content_height(&state.rows());
        let viewport = viewport_height(widget.h());
        let next = clamp_scroll(state.scroll + delta, content, viewport);
        let changed = next != state.scroll;
        state.scroll = next;
        changed
    };
    if changed {
        widget.redraw();
    }
}

// --- The panel -------------------------------------------------------------

pub(super) struct Settings {
    overlay: Overlay,
    shared: Rc<Shared>,
    canvas: Widget,
    editor: Input,
    window: Cell<(i32, i32)>,
    /// The tokens the widgets were last styled with.
    styled: Cell<theme_tokens::Tokens>,
}

impl Settings {
    /// Create the panel as the topmost child of `window`, hidden.
    pub(super) fn new(window: &mut fltk::window::Window, send: app::Sender<Action>) -> Self {
        let shared = Rc::new(Shared {
            state: RefCell::new(State::new()),
            send,
            editor: RefCell::new(None),
        });
        let dismiss: Rc<dyn Fn()> = Rc::new({
            let shared = shared.clone();
            move || shared.emit(Event::Dismiss)
        });
        let overlay = Overlay::new(window, dismiss, OutsidePress::PassesAdmitted);
        overlay.panel.begin();
        let mut canvas = Widget::new(0, 0, PANEL_W, PANEL_H, None);
        let mut editor = Input::new(0, 0, 90, 28, None);
        overlay.panel.end();
        editor.hide();
        *shared.editor.borrow_mut() = Some(editor.clone());

        canvas.draw({
            let shared = shared.clone();
            move |widget| {
                let state = shared.state.borrow();
                paint(widget, &state);
            }
        });
        canvas.handle({
            let shared = shared.clone();
            move |widget, event| handle_canvas(widget, &shared, event)
        });

        editor.set_frame(fltk::enums::FrameType::FlatBox);
        editor.set_text_size(13);
        super::text_edit_menu::install(&mut editor, {
            let shared = shared.clone();
            let canvas = canvas.clone();
            move |_, event| match event {
                fltk::enums::Event::KeyDown => match app::event_key() {
                    Key::Enter | Key::KPEnter => {
                        shared.stop_editing(&canvas, true);
                        true
                    }
                    // Escape ends the edit only, never the panel.
                    Key::Escape => {
                        shared.stop_editing(&canvas, false);
                        true
                    }
                    Key::Tab => true,
                    _ => false,
                },
                // Clicking elsewhere commits what was typed.
                fltk::enums::Event::Unfocus => {
                    if shared.state.borrow().editing.is_some() {
                        shared.stop_editing(&canvas, true);
                    }
                    false
                }
                _ => false,
            }
        });

        let mut settings = Self {
            overlay,
            shared,
            canvas,
            editor,
            window: Cell::new((0, 0)),
            styled: Cell::new(tokens()),
        };
        settings.restyle();
        settings
    }

    /// Restyle the real widgets when the interface theme or its colours changed.
    pub(super) fn sync_theme(&mut self) {
        if self.styled.get() != tokens() {
            self.restyle();
        }
    }

    fn restyle(&mut self) {
        let t = tokens();
        self.styled.set(t);
        self.editor.set_color(colour(t.input));
        self.editor.set_text_color(colour(t.text_strong));
        self.editor.set_cursor_color(colour(t.accent_bright));
        self.editor.set_selection_color(colour(t.accent_border));
        self.editor.set_text_font(theme::fonts::chrome_font());
        self.canvas.redraw();
    }

    pub(super) fn repaint_over(&mut self, damaged: &[(i32, i32, i32, i32)]) {
        self.overlay.repaint_over(damaged)
    }

    pub(super) fn is_open(&self) -> bool {
        self.overlay.is_open()
    }

    /// The panel's close button, page tabs and rows in window logical px, from
    /// `rows()` and `row_rect`, for the geometry dump (SPEC-0002 §6.11); none
    /// while the panel is closed. A row scrolled out of the body is listed as
    /// not visible.
    #[cfg(feature = "geometry-dump")]
    pub(super) fn dump_controls(&self) -> (Widget, Vec<super::geometry_dump::Placed>) {
        use super::geometry_dump::Placed;
        if !self.is_open() {
            return (self.canvas.clone(), Vec::new());
        }
        let (ox, oy, w, h) = (self.canvas.x(), self.canvas.y(), self.canvas.w(), self.canvas.h());
        let at = |r: R| [ox + r.x, oy + r.y, r.w, r.h];
        let state = self.shared.state.borrow();
        let mut controls = vec![Placed {
            id: "settings::Hit::Close".into(),
            rect: at(close_rect(w)),
            visible: true,
            active: true,
        }];
        controls.extend(shortcuts_page::tab_rects(w).into_iter().map(|(page, rect)| Placed {
            id: format!("settings::Hit::Page({page:?})"),
            rect: at(rect),
            visible: true,
            active: true,
        }));
        controls.extend(state.rows().into_iter().map(|row| {
            let rect = row_rect(row, w, state.scroll);
            Placed {
                id: format!("settings::Item::{:?}", row.item),
                rect: at(rect),
                visible: visible(rect, h),
                active: true,
            }
        }));
        (self.canvas.clone(), controls)
    }

    fn bounds(window: (i32, i32), top: i32) -> (Bounds, Bounds) {
        // Right aligned under the top bar, where the gear and theme buttons are.
        let anchor_x = window.0 - PANEL_W - MARGIN;
        // The panel ends above the status bar, which it must not cover.
        let above_status = (window.0, window.1 - super::status_bar::STATUS_BAR_HEIGHT);
        let panel = place_panel(above_status, anchor_x, top + 4, (PANEL_W, PANEL_H), MARGIN);
        let area = Bounds {
            x: 0,
            y: top,
            w: window.0,
            h: (window.1 - top).max(1),
        };
        (area, panel)
    }

    fn layout_children(&mut self, panel: Bounds) {
        self.canvas.resize(panel.x, panel.y, panel.w, panel.h);
        let editing = self.shared.state.borrow().editing;
        if let Some(field) = editing {
            let rect = {
                let state = self.shared.state.borrow();
                editor_rect(&state, panel.w, field)
            };
            if let Some(rect) = rect {
                self.editor
                    .resize(panel.x + rect.x, panel.y + rect.y, rect.w, rect.h);
            }
        }
    }

    /// Show the panel with `values`, focused so no key reaches a terminal.
    pub(super) fn open(&mut self, window: (i32, i32), top: i32, values: Values) {
        {
            let mut state = self.shared.state.borrow_mut();
            state.values = values;
            state.scroll = 0;
            state.hover = None;
            state.pressed = None;
            state.editing = None;
            state.message = None;
            state.focus = None;
            state.note_under = None;
        }
        self.shared.stop_recording();
        self.editor.hide();
        self.window.set(window);
        let (area, panel) = Self::bounds(window, top);
        self.overlay.show(area, panel);
        self.layout_children(panel);
        self.restyle();
        let _ = self.canvas.take_focus();
        self.canvas.redraw();
    }

    /// Follow a window resize while open.
    pub(super) fn relayout(&mut self, window: (i32, i32), top: i32) {
        if !self.is_open() || self.window.get() == window {
            return;
        }
        self.window.set(window);
        let (area, panel) = Self::bounds(window, top);
        self.overlay.place(area, panel);
        self.layout_children(panel);
        let mut state = self.shared.state.borrow_mut();
        let content = content_height(&state.rows());
        state.scroll = clamp_scroll(state.scroll, content, viewport_height(panel.h));
    }

    /// New values from `run()` (a text size or scrollback change took effect).
    pub(super) fn set_values(&mut self, values: Values) {
        if self.shared.state.borrow().values == values {
            return;
        }
        self.shared.state.borrow_mut().values = values;
        self.canvas.redraw();
    }

    /// Show a note under a group of colours (`run()` uses this for a save
    /// failure or a colour edit reset by a theme change).
    pub(super) fn set_message(&mut self, message: Option<Message>) {
        if self.shared.state.borrow().message == message {
            return;
        }
        self.shared.set_message(message);
        let mut state = self.shared.state.borrow_mut();
        let content = content_height(&state.rows());
        state.scroll = clamp_scroll(state.scroll, content, viewport_height(self.canvas.h()));
        drop(state);
        self.canvas.redraw();
    }

    /// Give the keyboard back to the panel. A hex field being edited ended when
    /// it lost the keyboard, so the canvas is always the one that takes it.
    pub(super) fn focus_canvas(&mut self) {
        if self.is_open() {
            let _ = self.canvas.take_focus();
        }
    }

    /// Hide the panel. The caller gives the keyboard back to the console.
    pub(super) fn close(&mut self) {
        {
            let mut state = self.shared.state.borrow_mut();
            state.editing = None;
            state.message = None;
        }
        self.shared.stop_recording();
        self.editor.hide();
        self.overlay.hide();
    }

    /// The shortcut table changed (or an edit was refused, or could not be
    /// saved): show `note` under the row it is about, or clear the old one, and
    /// repaint. The keyboard stays with the panel.
    pub(super) fn shortcuts_changed(&mut self, note: Option<String>) {
        {
            let mut state = self.shared.state.borrow_mut();
            match note {
                Some(text) => {
                    state.message = Some(Message { scope: Scope::Shortcuts, applied: false, text })
                }
                None => {
                    if state.message.as_ref().is_some_and(|m| m.scope == Scope::Shortcuts) {
                        state.message = None;
                    }
                }
            }
            let list = stops(&state);
            if state.focus.is_some_and(|stop| !list.contains(&stop)) {
                // A Reset that vanished with its override: back to its row.
                state.focus = match state.focus {
                    Some(Stop::ShortcutReset(index) | Stop::ShortcutClear(index)) => {
                        Some(Stop::Shortcut(index))
                    }
                    _ => list.first().copied(),
                };
            }
            let content = content_height(&state.rows());
            state.scroll = clamp_scroll(state.scroll, content, viewport_height(self.canvas.h()));
        }
        self.focus_canvas();
        self.canvas.redraw();
    }

    #[cfg(test)]
    pub(super) fn editor_widget(&self) -> Input {
        self.editor.clone()
    }

    #[cfg(test)]
    pub(super) fn canvas_widget(&self) -> Widget {
        self.canvas.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state_with(advanced: bool, message: Option<Scope>) -> State {
        let mut state = State::new();
        state.advanced = advanced;
        state.message = message.map(|scope| Message {
            scope,
            applied: false,
            text: "x".into(),
        });
        state
    }

    #[test]
    fn a_note_sits_under_the_control_that_was_used() {
        for (scope, control) in [
            (Scope::Text, Item::TextSize),
            (Scope::Scrollback, Item::Scrollback),
        ] {
            let list = rows(false, Some(scope));
            let at = list.iter().position(|row| row.item == control).unwrap();
            assert_eq!(list[at + 1].item, Item::Message(scope));
        }
        assert!(!rows(false, Some(Scope::Text))
            .iter()
            .any(|row| row.item == Item::Message(Scope::Interface)));
    }

    #[test]
    fn the_chips_are_the_same_for_every_theme_and_the_defaults_are_chips() {
        use crate::terminal_palette::{with_test_state, Mode, Overrides};
        let dark = with_test_state(Mode::Dark, Overrides::NONE, || {
            Field::Term(Token::Background).chips()
        });
        let light = with_test_state(Mode::Light, Overrides::NONE, || {
            Field::Term(Token::Background).chips()
        });
        assert_eq!(dark, light, "no chip is hidden by the terminal mode");
        // The presets' own colours are among the chips.
        let has = |chips: &[&str], rgb| chips.iter().any(|chip| parse_hex(chip) == Some(rgb));
        assert!(has(&CHIPS_BACKGROUND, crate::terminal_palette::LIGHT.background));
        assert!(has(&CHIPS_BACKGROUND, (0, 0, 0)));
        assert!(has(&CHIPS_ACCENT, crate::theme::tokens::LIGHT_TOKENS.accent_bright));
        assert!(has(&CHIPS_ACCENT, crate::theme::tokens::DARK_TOKENS.accent_bright));
        assert!(has(&CHIPS_ACCENT, crate::theme::tokens::HIGH_CONTRAST_TOKENS.accent_bright));
        assert!(has(&CHIPS_LINK, crate::theme::tokens::HIGH_CONTRAST_TOKENS.link));
        assert!(has(&CHIPS_SURFACE, (0, 0, 0)));
    }

    #[test]
    fn the_rows_follow_a_fixed_order_and_grow_with_advanced_colours() {
        let collapsed = rows(false, None);
        let expanded = rows(true, None);
        assert_eq!(expanded.len() - collapsed.len(), 16);
        let titles: Vec<&str> = collapsed
            .iter()
            .filter_map(|row| match row.item {
                Item::Section(section) => Some(section.title()),
                _ => None,
            })
            .collect();
        assert_eq!(
            titles,
            [
                "INTERFACE THEME",
                "TERMINAL PALETTE",
                "TERMINAL TEXT",
                "SCROLLBACK",
                "BEHAVIOUR"
            ]
        );
        // The terminal bar height closes the Interface section, once.
        let bar: Vec<usize> = (0..collapsed.len()).filter(|&i| collapsed[i].item == Item::PaneBarHeight).collect();
        assert_eq!(bar.len(), 1);
        assert_eq!(collapsed[bar[0] - 1].item, Item::ResetRow(ResetKind::Interface));
        // Tops are cumulative with no overlap.
        for pair in expanded.windows(2) {
            assert_eq!(pair[0].top + pair[0].h, pair[1].top);
        }
        // A message adds exactly one row, in its own group.
        let with_message = rows(false, Some(Scope::Terminal));
        assert_eq!(with_message.len(), collapsed.len() + 1);
        assert!(with_message
            .iter()
            .any(|row| row.item == Item::Message(Scope::Terminal)));
    }

    #[test]
    fn every_setting_the_footer_had_is_reachable_here() {
        let items: Vec<Item> = rows(false, None).iter().map(|row| row.item).collect();
        assert!(items.contains(&Item::ThemeRow(Theme::Dark)));
        assert!(items.contains(&Item::ThemeRow(Theme::Light)));
        assert!(items.contains(&Item::ThemeRow(Theme::HighContrast)));
        assert!(items.contains(&Item::TextSize));
        assert!(items.contains(&Item::Scrollback));
        for mode in PaletteMode::ALL {
            assert!(items.contains(&Item::ModeRow(mode)));
        }
        for slot in Slot::ALL {
            assert!(items.contains(&Item::Colour(Field::Ui(slot))));
        }
    }

    #[test]
    fn nothing_in_a_colour_row_overlaps_from_the_narrowest_panel_up() {
        for width in [PANEL_W - 140, PANEL_W - 60, PANEL_W, PANEL_W + 100] {
            let row = R {
                x: PAD,
                y: 100,
                w: width - 2 * PAD,
                h: COLOUR_H,
            };
            let geo = colour_geometry(row);
            let mut parts = vec![geo.label, geo.swatch, geo.hex, geo.reset];
            if chips_fit(row.w) {
                parts.extend(geo.chips);
            }
            for (i, a) in parts.iter().enumerate() {
                assert!(a.x >= row.x && a.x + a.w <= row.x + row.w, "{width}: {a:?}");
                for b in &parts[i + 1..] {
                    let apart = a.x + a.w <= b.x
                        || b.x + b.w <= a.x
                        || a.y + a.h <= b.y
                        || b.y + b.h <= a.y;
                    assert!(apart, "{width}: {a:?} overlaps {b:?}");
                }
            }
        }
    }

    #[test]
    fn the_text_size_and_dropdown_controls_fit_their_rows() {
        let row = R {
            x: PAD,
            y: 300,
            w: PANEL_W - 2 * PAD,
            h: CONTROL_H,
        };
        let (smaller, points, larger) = text_size_geometry(row);
        assert!(smaller.x + smaller.w <= points.x && points.x + points.w <= larger.x);
        assert!(larger.x + larger.w <= row.x + row.w);
        assert!(smaller.x > row.x + 120, "the label keeps its room");
        let drop = dropdown_geometry(row);
        assert!(drop.x + drop.w <= row.x + row.w && drop.x > row.x + 120);
    }

    #[test]
    fn the_hide_inspector_toggle_hits_its_segments_and_has_a_stop() {
        let (w, h) = (PANEL_W, PANEL_H);
        let mut state = state_with(false, None);
        state.scroll = clamp_scroll(i32::MAX, content_height(&state.rows()), viewport_height(h));
        let row = state
            .rows()
            .into_iter()
            .find(|row| row.item == Item::HideInspector)
            .map(|row| row_rect(row, w, state.scroll))
            .unwrap();
        let (off, on) = toggle_geometry(row);
        assert!(off.x + off.w <= on.x && on.x + on.w <= row.x + row.w);
        assert!(off.x > row.x + 330, "the label keeps its room");
        let mid = |r: R| (r.x + r.w / 2, r.y + r.h / 2);
        let (x, y) = mid(on);
        assert_eq!(hit_test(&state, w, h, x, y), Some(Hit::HideInspector(true)));
        let (x, y) = mid(off);
        assert_eq!(hit_test(&state, w, h, x, y), Some(Hit::HideInspector(false)));
        assert!(stops(&state).contains(&Stop::HideInspector));
        assert!(!Values::default().hide_inspector, "the default is Off");
    }

    #[test]
    fn the_resume_sessions_toggle_sits_under_the_inspector_one_and_defaults_on() {
        let (w, h) = (PANEL_W, PANEL_H);
        let mut state = state_with(false, None);
        state.scroll = clamp_scroll(i32::MAX, content_height(&state.rows()), viewport_height(h));
        let rows = state.rows();
        let at = |item| rows.iter().position(|row| row.item == item).unwrap();
        assert_eq!(at(Item::ResumeSessions), at(Item::HideInspector) + 1);
        let row = row_rect(rows[at(Item::ResumeSessions)], w, state.scroll);
        let (off, on) = toggle_geometry(row);
        let mid = |r: R| (r.x + r.w / 2, r.y + r.h / 2);
        let (x, y) = mid(on);
        assert_eq!(hit_test(&state, w, h, x, y), Some(Hit::ResumeSessions(true)));
        let (x, y) = mid(off);
        assert_eq!(hit_test(&state, w, h, x, y), Some(Hit::ResumeSessions(false)));
        let list = stops(&state);
        let position = |stop| list.iter().position(|s| *s == stop).unwrap();
        assert_eq!(position(Stop::ResumeSessions), position(Stop::HideInspector) + 1);
        assert!(Values::default().resume_sessions, "the default is On");
    }

    #[test]
    fn the_power_saving_switch_is_off_by_default_hits_its_segments_and_has_a_stop() {
        let (w, h) = (PANEL_W, PANEL_H);
        let mut state = state_with(false, None);
        state.scroll = clamp_scroll(i32::MAX, content_height(&state.rows()), viewport_height(h));
        let row = state
            .rows()
            .into_iter()
            .find(|row| row.item == Item::PowerSaving)
            .map(|row| row_rect(row, w, state.scroll))
            .unwrap();
        let (off, on) = toggle_geometry(control_part(row));
        let mid = |r: R| (r.x + r.w / 2, r.y + r.h / 2);
        let (x, y) = mid(on);
        assert_eq!(hit_test(&state, w, h, x, y), Some(Hit::PowerSaving(true)));
        let (x, y) = mid(off);
        assert_eq!(hit_test(&state, w, h, x, y), Some(Hit::PowerSaving(false)));
        assert!(stops(&state).contains(&Stop::PowerSaving));
        assert!(!Values::default().power_saving, "the default is Off");
    }

    #[test]
    fn choosing_a_power_saving_segment_sends_the_event_only_for_a_change() {
        let (send, receive) = app::channel::<Action>();
        let shared = Shared {
            state: RefCell::new(state_with(false, None)),
            send,
            editor: RefCell::new(None),
        };
        // Off is shown: choosing Off sends nothing, choosing On sends On.
        shared.choose_power_saving(false);
        assert!(receive.recv().is_none());
        shared.choose_power_saving(true);
        assert!(matches!(
            receive.recv(),
            Some(Action::Settings(Event::PowerSaving(true)))
        ));
        // On is shown: choosing On sends nothing, choosing Off sends Off.
        shared.state.borrow_mut().values.power_saving = true;
        shared.choose_power_saving(true);
        assert!(receive.recv().is_none());
        shared.choose_power_saving(false);
        assert!(matches!(
            receive.recv(),
            Some(Action::Settings(Event::PowerSaving(false)))
        ));
    }

    #[test]
    fn hit_testing_finds_each_control() {
        let (w, h) = (PANEL_W, PANEL_H);
        let state = state_with(true, None);
        let centre = |rect: R| (rect.x + rect.w / 2, rect.y + rect.h / 2);
        // Scroll to the top, so every early row is on screen.
        let find = |item: Item| {
            state
                .rows()
                .into_iter()
                .find(|row| row.item == item)
                .map(|row| row_rect(row, w, state.scroll))
                .unwrap()
        };
        let (x, y) = centre(close_rect(w));
        assert_eq!(hit_test(&state, w, h, x, y), Some(Hit::Close));
        let (x, y) = centre(find(Item::ThemeRow(Theme::Light)));
        assert_eq!(hit_test(&state, w, h, x, y), Some(Hit::Theme(Theme::Light)));
        let row = find(Item::ModeRow(PaletteMode::Reference));
        if visible(row, h) && centre(row).1 < h {
            let (x, y) = centre(row);
            assert_eq!(
                hit_test(&state, w, h, x, y),
                Some(Hit::Mode(PaletteMode::Reference))
            );
        }
        let field = Field::Ui(Slot::Accent);
        let geo = colour_geometry(find(Item::Colour(field)));
        let (x, y) = centre(geo.hex);
        assert_eq!(hit_test(&state, w, h, x, y), Some(Hit::Hex(field)));
        let (x, y) = centre(geo.swatch);
        assert_eq!(hit_test(&state, w, h, x, y), Some(Hit::Hex(field)));
        let (x, y) = centre(geo.chips[3]);
        assert_eq!(hit_test(&state, w, h, x, y), Some(Hit::Chip(field, 3)));
        // The header is not a control, and a click above the body hits nothing.
        assert_eq!(hit_test(&state, w, h, 40, 40), None);
        assert_eq!(hit_test(&state, w, h, 40, HEADER_H - 2), None);
    }

    #[test]
    fn the_third_theme_card_and_the_reset_buttons_are_hit_and_keyboard_reachable() {
        let mut state = State::new();
        state.scroll = 0;
        let (w, h) = (PANEL_W, 4000);
        let find = |item: Item| {
            state
                .rows()
                .into_iter()
                .find(|row| row.item == item)
                .map(|row| row_rect(row, w, 0))
                .unwrap()
        };
        let centre = |r: R| (r.x + r.w / 2, r.y + r.h / 2);
        let (x, y) = centre(find(Item::ThemeRow(Theme::HighContrast)));
        assert_eq!(hit_test(&state, w, h, x, y), Some(Hit::Theme(Theme::HighContrast)));
        // The three theme cards are in cycle order, one under another.
        let tops: Vec<i32> = Theme::ALL
            .iter()
            .map(|theme| find(Item::ThemeRow(*theme)).y)
            .collect();
        assert!(tops.windows(2).all(|pair| pair[0] < pair[1]), "{tops:?}");
        for kind in [ResetKind::Interface, ResetKind::Terminal, ResetKind::All] {
            let button = reset_button_geometry(kind, find(Item::ResetRow(kind)));
            let (x, y) = centre(button);
            assert_eq!(hit_test(&state, w, h, x, y), Some(Hit::ResetColours(kind)));
            // Beside the button is not the button.
            assert_eq!(hit_test(&state, w, h, button.x + button.w + 20, y), None);
            assert!(stops(&state).contains(&Stop::ResetColours(kind)), "{kind:?}");
        }
        // Tab order: interface reset follows the interface colours, terminal reset
        // follows the terminal colours, and "all" comes last.
        let list = stops(&state);
        let at = |stop| list.iter().position(|s| *s == stop).unwrap();
        assert!(at(Stop::Hex(Field::Ui(Slot::Link))) < at(Stop::ResetColours(ResetKind::Interface)));
        assert!(at(Stop::ResetColours(ResetKind::Interface)) < at(Stop::Mode(PaletteMode::Dark)));
        assert!(at(Stop::Hex(Field::Term(Token::Link))) < at(Stop::ResetColours(ResetKind::Terminal)));
        assert_eq!(list.last(), Some(&Stop::ResetColours(ResetKind::All)));
        assert_eq!(
            step_stop(&list, list.last().copied(), 1),
            list.first().copied(),
            "Tab wraps"
        );
    }

    #[test]
    fn the_reset_buttons_use_a_fixed_black_on_white_pair_not_the_edited_roles() {
        assert_eq!(RESET_INK, (0, 0, 0));
        assert_eq!(RESET_FILL, (255, 255, 255));
        assert!(theme_tokens::contrast_ratio(RESET_INK, RESET_FILL) >= 21.0 - 0.01);
        assert!(theme_tokens::contrast_ratio(RESET_INK, RESET_FILL_HOT) >= 12.0);
    }

    #[test]
    fn every_colour_role_has_a_row_in_both_groups() {
        let rows = rows(false, None);
        for slot in Slot::ALL {
            assert!(rows.iter().any(|row| row.item == Item::Colour(Field::Ui(slot))));
        }
        for token in [
            Token::Foreground,
            Token::Background,
            Token::Cursor,
            Token::SelectionBackground,
            Token::Link,
        ] {
            assert!(rows.iter().any(|row| row.item == Item::Colour(Field::Term(token))));
        }
        let expanded = super::rows(true, None);
        for index in 0..16u8 {
            assert!(expanded
                .iter()
                .any(|row| row.item == Item::Colour(Field::Term(Token::Ansi(index)))));
        }
    }

    #[test]
    fn scrolling_stays_inside_the_content() {
        let content = content_height(&rows(true, Some(Scope::Interface)));
        let viewport = viewport_height(PANEL_H);
        assert_eq!(clamp_scroll(-50, content, viewport), 0);
        assert_eq!(clamp_scroll(10_000, content, viewport), content - viewport);
        assert_eq!(clamp_scroll(7, 100, 500), 0, "short content never scrolls");
    }

    #[test]
    fn typed_colours_accept_one_to_three_or_six_digits_with_or_without_a_hash() {
        assert_eq!(parse_typed_hex("#1a2b3c"), Some((0x1a, 0x2b, 0x3c)));
        assert_eq!(parse_typed_hex("  1A2B3C "), Some((0x1a, 0x2b, 0x3c)));
        assert_eq!(parse_typed_hex("#1ac"), Some((0x11, 0xaa, 0xcc)));
        assert_eq!(parse_typed_hex("FfF"), Some((255, 255, 255)));
        // Pure black in every spelling a person would type, a newline included.
        for black in [
            "#000000", "000000", "#000", "000", "0", "00", "#0", "#00", " 000000 ", "\t#000\n", "0000", "#0000", "00000",
            "000000\n", "#000000\r\n",
        ] {
            assert_eq!(parse_typed_hex(black), Some((0, 0, 0)), "{black:?}");
        }
        assert_eq!(parse_typed_hex("f"), Some((255, 255, 255)));
        assert_eq!(parse_typed_hex("80"), Some((128, 128, 128)));
        // Four and five digits are ambiguous: refused with the explanation.
        for bad in [
            "", "#", "0001", "#1234", "0000f", "#12345", "#1234567", "red", "#gggggg", "12345g",
            "#12 456", "0 0 0", "0x1a2b3c", "##123", "#1234", "rgb(1,2,3)",
        ] {
            assert_eq!(parse_typed_hex(bad), None, "{bad:?}");
        }
        let note = invalid_hex_message(Scope::Interface).text;
        assert!(note.contains("#000000") && note.contains("6 or 3"), "{note}");
    }

    #[test]
    fn every_preset_chip_is_a_valid_distinct_colour() {
        for field in [
            Field::Ui(Slot::Surface),
            Field::Ui(Slot::Text),
            Field::Ui(Slot::Accent),
            Field::Ui(Slot::Link),
            Field::Term(Token::Foreground),
            Field::Term(Token::Background),
            Field::Term(Token::Cursor),
            Field::Term(Token::SelectionBackground),
            Field::Term(Token::Link),
        ] {
            let chips = field.chips();
            assert_eq!(chips.len(), 7, "{field:?}");
            let parsed: Vec<Rgb> = chips.iter().map(|chip| parse_hex(chip).unwrap()).collect();
            for (i, a) in parsed.iter().enumerate() {
                assert!(!parsed[i + 1..].contains(a), "{field:?} repeats {a:?}");
            }
        }
        assert!(Field::Term(Token::Ansi(4)).chips().is_empty());
    }

    #[test]
    fn an_unreadable_interface_text_colour_is_applied_with_an_advisory() {
        // Text the same colour as the surface is applied all the same; the panel
        // only says how it reads.
        for theme in Theme::ALL {
            let surface = theme.preset_tokens().window;
            let verdict = judge_ui(theme, UiOverrides::default(), Slot::Text, Some(surface));
            assert_eq!(verdict.overrides.text, Some(surface), "{theme:?}");
            let note = verdict.note.expect("an advisory");
            assert!(note.applied && note.scope == Scope::Interface);
            assert!(note.text.starts_with("Low contrast 1.0:1"), "{}", note.text);
            assert!(note.text.ends_with("(applied)."), "{}", note.text);
        }
        // A good colour applies without a note, and a reset always applies.
        let good = (0xf0, 0xf5, 0xf2);
        let verdict = judge_ui(Theme::Dark, UiOverrides::default(), Slot::Text, Some(good));
        assert_eq!(verdict.overrides.text, Some(good));
        assert!(verdict.note.is_none());
        let bad = UiOverrides {
            text: Some(Theme::Dark.preset_tokens().window),
            ..UiOverrides::default()
        };
        let verdict = judge_ui(Theme::Dark, bad, Slot::Text, None);
        assert!(verdict.overrides.is_default() && verdict.note.is_none());
    }

    #[test]
    fn black_text_on_black_and_every_role_are_accepted_in_every_theme() {
        let black = (0, 0, 0);
        for theme in Theme::ALL {
            for slot in Slot::ALL {
                let verdict = judge_ui(theme, UiOverrides::default(), slot, Some(black));
                let ui = ui_with(UiOverrides::default(), slot, Some(black));
                assert_eq!(verdict.overrides, ui, "{theme:?} {slot:?}");
            }
        }
    }

    #[test]
    fn a_middling_interface_text_colour_applies_with_an_advisory() {
        // About 3.5:1 against the dark surfaces: applied, with the quiet line.
        let gray = (0x7c, 0x8a, 0x8e);
        let verdict = judge_ui(Theme::Dark, UiOverrides::default(), Slot::Text, Some(gray));
        assert_eq!(verdict.overrides.text, Some(gray));
        let note = verdict.note.expect("a warning");
        assert!(note.applied && note.text.starts_with("Low contrast "), "{}", note.text);
    }

    #[test]
    fn terminal_colours_are_applied_with_advisories_never_refused() {
        let none = Overrides::NONE;
        // Default text on a background of its own colour: applied, with a note.
        let fg = terminal_palette::resolve(PaletteMode::Dark, Theme::Dark, &none).foreground;
        match judge_terminal(
            PaletteMode::Dark,
            Theme::Dark,
            &none,
            Token::Background,
            Some(fg),
        ) {
            TerminalVerdict::Apply(Some(message)) => {
                assert!(message.applied && message.scope == Scope::Terminal);
                assert!(message.text.starts_with("Low contrast 1.0:1"), "{}", message.text);
            }
            _ => panic!("an unreadable terminal text colour must apply with an advisory"),
        }
        // A reset is always applied, and a good colour applies without a note.
        assert!(matches!(
            judge_terminal(PaletteMode::Dark, Theme::Dark, &none, Token::Cursor, None),
            TerminalVerdict::Apply(None)
        ));
        assert!(matches!(
            judge_terminal(
                PaletteMode::Dark,
                Theme::Dark,
                &none,
                Token::Cursor,
                Some((0xff, 0xcc, 0x66))
            ),
            TerminalVerdict::Apply(None)
        ));
    }

    #[test]
    fn a_light_interface_with_a_dark_terminal_and_the_reverse_are_both_valid() {
        let none = Overrides::NONE;
        for (interface, mode) in [
            (Theme::Light, PaletteMode::Dark),
            (Theme::Dark, PaletteMode::Light),
        ] {
            let palette = terminal_palette::resolve(mode, interface, &none);
            assert!(terminal_palette::contrast(palette.foreground, palette.background) >= 4.5);
            // Editing a colour is judged against the chosen mode, not the interface.
            assert!(matches!(
                judge_terminal(mode, interface, &none, Token::Cursor, Some(palette.cursor)),
                TerminalVerdict::Apply(_)
            ));
        }
    }

    #[test]
    fn ui_overrides_replace_one_slot_and_keep_the_others() {
        let start = UiOverrides {
            surface: Some((1, 2, 3)),
            text: None,
            accent: Some((9, 9, 9)),
            link: Some((7, 7, 7)),
            title: None,
            outline: None,
        };
        let next = ui_with(start, Slot::Text, Some((4, 5, 6)));
        assert_eq!(next.surface, Some((1, 2, 3)));
        assert_eq!(next.text, Some((4, 5, 6)));
        assert_eq!(next.accent, Some((9, 9, 9)));
        assert_eq!(next.link, Some((7, 7, 7)));
        assert!(ui_with(next, Slot::Surface, None).surface.is_none());
    }

    #[test]
    fn the_invalid_colour_note_names_the_expected_form() {
        let note = invalid_hex_message(Scope::Terminal);
        assert!(!note.applied && note.text.contains("#000000") && note.text.contains("#0c0"));
    }

    #[test]
    fn keys_map_to_the_keyboard_model_and_nothing_else_acts() {
        let key = |k, shift| key_action(k, shift, 700);
        assert_eq!(key(Key::Escape, false), KeyAction::Dismiss);
        // Up/Down and Tab move between stops; the panel scrolls to follow them.
        assert_eq!(key(Key::Down, false), KeyAction::Move(1));
        assert_eq!(key(Key::Up, false), KeyAction::Move(-1));
        assert_eq!(key(Key::Tab, false), KeyAction::Move(1));
        assert_eq!(key(Key::Tab, true), KeyAction::Move(-1));
        // Enter and Space operate the stop; Left/Right step the text size.
        assert_eq!(key(Key::Enter, false), KeyAction::Activate);
        assert_eq!(key(Key::from_char(' '), false), KeyAction::Activate);
        assert_eq!(key(Key::Left, false), KeyAction::Adjust(-1));
        assert_eq!(key(Key::Right, false), KeyAction::Adjust(1));
        // Paging and the ends still scroll.
        assert_eq!(key(Key::PageDown, false), KeyAction::Scroll(652));
        assert_eq!(key(Key::Home, false), KeyAction::Scroll(-100_000));
        assert_eq!(key(Key::from_char('s'), true), KeyAction::Ignore);
        assert_eq!(key(Key::from_char('x'), false), KeyAction::Ignore);
    }

    /// Every control the pointer can operate has a keyboard stop, so nothing in
    /// the panel needs a mouse: the interface themes, every terminal palette mode,
    /// each colour's hex field, the Advanced toggle (and with it the 16 ANSI
    /// colours), the text size and the scrollback limit. Escape closes the panel.
    #[test]
    fn every_pointer_control_has_a_keyboard_stop() {
        let mut state = State::new();
        let shown = stops(&state);
        for theme in Theme::ALL {
            assert!(shown.contains(&Stop::Theme(theme)), "{theme:?}");
        }
        for mode in [
            PaletteMode::MatchInterface,
            PaletteMode::Dark,
            PaletteMode::Light,
            PaletteMode::Reference,
        ] {
            assert!(shown.contains(&Stop::Mode(mode)), "{mode:?}");
        }
        for slot in Slot::ALL {
            assert!(shown.contains(&Stop::Hex(Field::Ui(slot))), "{slot:?}");
        }
        for token in [
            Token::Foreground,
            Token::Background,
            Token::Cursor,
            Token::SelectionBackground,
        ] {
            assert!(shown.contains(&Stop::Hex(Field::Term(token))), "{token:?}");
        }
        for stop in [Stop::Advanced, Stop::TextSize, Stop::Scrollback] {
            assert!(shown.contains(&stop), "{stop:?}");
        }
        assert!(
            !shown.iter().any(|s| matches!(s, Stop::Hex(Field::Term(Token::Ansi(_))))),
            "the 16 ANSI colours stay behind the Advanced toggle"
        );
        state.advanced = true;
        let expanded = stops(&state);
        for index in 0..16 {
            assert!(
                expanded.contains(&Stop::Hex(Field::Term(Token::Ansi(index)))),
                "ANSI {index}"
            );
        }
        // Reading order: the interface group comes before the terminal group,
        // and the text size and scrollback come last.
        let position = |stop| expanded.iter().position(|s| *s == stop).unwrap();
        assert!(position(Stop::Theme(Theme::Dark)) < position(Stop::Mode(PaletteMode::Dark)));
        assert!(position(Stop::Mode(PaletteMode::Dark)) < position(Stop::TextSize));
        assert!(position(Stop::TextSize) < position(Stop::Scrollback));
    }

    #[test]
    fn stepping_wraps_and_starts_at_either_end() {
        let list = [Stop::Advanced, Stop::TextSize, Stop::Scrollback];
        assert_eq!(step_stop(&list, None, 1), Some(Stop::Advanced));
        assert_eq!(step_stop(&list, None, -1), Some(Stop::Scrollback));
        assert_eq!(step_stop(&list, Some(Stop::Advanced), 1), Some(Stop::TextSize));
        assert_eq!(step_stop(&list, Some(Stop::Scrollback), 1), Some(Stop::Advanced));
        assert_eq!(step_stop(&list, Some(Stop::Advanced), -1), Some(Stop::Scrollback));
        assert_eq!(step_stop(&[], None, 1), None);
        // A stop that vanished (a reset removed its Reset link) restarts cleanly.
        assert_eq!(step_stop(&list, Some(Stop::Reset(Field::Ui(Slot::Accent))), 1), Some(Stop::Advanced));
    }

    #[test]
    fn a_stop_is_scrolled_into_view_with_the_least_movement() {
        // Viewport 400 tall over 1,000 of content.
        assert_eq!(scroll_to_show(0, 100, 150, 400, 1000), 0, "already visible");
        assert_eq!(scroll_to_show(0, 500, 560, 400, 1000), 168, "below: bring up");
        assert_eq!(scroll_to_show(300, 100, 150, 400, 1000), 92, "above: bring down");
        assert_eq!(scroll_to_show(0, 950, 1000, 400, 1000), 600, "clamped to the end");
    }

    #[test]
    fn the_focus_ring_sits_on_the_stop_it_names() {
        let row_rect = R { x: PAD, y: 100, w: 400, h: COLOUR_H };
        let field = Field::Ui(Slot::Surface);
        let hex = stop_rect(Item::Colour(field), row_rect, Stop::Hex(field)).unwrap();
        assert_eq!(hex, colour_geometry(row_rect).hex);
        assert_eq!(stop_rect(Item::Colour(field), row_rect, Stop::Advanced), None);
        assert_eq!(
            stop_rect(Item::ThemeRow(Theme::Dark), row_rect, Stop::Theme(Theme::Light)),
            None,
            "only the row it names"
        );
        assert_eq!(
            stop_rect(Item::ThemeRow(Theme::Dark), row_rect, Stop::Theme(Theme::Dark)),
            Some(row_rect)
        );
    }

    #[test]
    fn the_scrollback_menu_labels_match_the_limits_and_carry_one_check() {
        let presets = Limit::presets();
        for (set, limit) in SCROLLBACK_MENU.iter().zip(presets) {
            assert_eq!(set.iter().filter(|label| label.starts_with('✓')).count(), 1);
            let checked = set.iter().position(|label| label.starts_with('✓')).unwrap();
            assert_eq!(presets[checked], limit);
            for (label, preset) in set.iter().zip(presets) {
                assert!(
                    label.trim_start_matches(['✓', ' ']) == preset.label(),
                    "{label:?} vs {:?}",
                    preset.label()
                );
            }
        }
        assert!(SCROLLBACK_MENU[5]
            .iter()
            .all(|label| !label.starts_with('✓')));
    }

    // --- Display tests: each runs alone in a child copy of the test executable.

    fn run_in_child(test: &str, marker: &str) -> bool {
        const CHILD: &str = "CYPRESS_SETTINGS_DISPLAY_CHILD";
        if std::env::var_os(CHILD).is_some() {
            return false;
        }
        let output = std::process::Command::new(std::env::current_exe().expect("test exe"))
            .args([
                "--ignored",
                "--exact",
                test,
                "--nocapture",
                "--test-threads=1",
            ])
            .env(CHILD, "1")
            .output()
            .expect("run the display child");
        let log = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "child failed:\n{log}");
        assert!(log.contains(marker), "child did not finish:\n{log}");
        true
    }

    /// Settings in a window that also holds a terminal stand-in: an input that
    /// has the keyboard and counts the presses that reach it.
    fn fixture() -> (
        fltk::window::Window,
        Settings,
        fltk::input::Input,
        Rc<Cell<u32>>,
        app::Receiver<Action>,
    ) {
        use fltk::{input::Input, prelude::*, window::Window};
        let _app = app::App::default();
        let (send, receive) = app::channel::<Action>();
        let mut window = Window::new(0, 0, 1800, 1000, "Settings focus");
        let mut terminal = Input::new(0, 0, 500, 60, None);
        window.end();
        let presses = Rc::new(Cell::new(0_u32));
        let counter = presses.clone();
        terminal.handle(move |_, event| {
            if event == fltk::enums::Event::Push {
                counter.set(counter.get() + 1);
            }
            false
        });
        let settings = Settings::new(&mut window, send);
        window.show();
        for _ in 0..10 {
            let _ = app::wait_for(0.02);
        }
        let _ = terminal.take_focus();
        (window, settings, terminal, presses, receive)
    }

    #[test]
    #[ignore = "requires a display: run under xvfb-run"]
    fn opening_and_closing_never_move_ownership_or_leak_focus_to_a_terminal() {
        let test = "dynamic_panes::settings::tests::opening_and_closing_never_move_ownership_or_leak_focus_to_a_terminal";
        if run_in_child(test, "settings-focus-ok") {
            return;
        }
        let (window, mut settings, terminal, _presses, _receive) = fixture();
        let focus = Rc::new(Focus::default());
        focus.attach_window(&window);
        // A launch is in flight: terminal input is gated and the owner epoch is
        // what the launch started under. Opening Settings must not disturb it.
        focus.launch.set(Some(LaunchTarget::First));
        let epoch = focus.ownership.epoch();
        assert!(focus.observe_window());
        assert_eq!(
            app::focus().map(|w| w.as_widget_ptr()),
            Some(terminal.as_widget_ptr())
        );

        settings.open((1800, 1000), 52, Values::default());
        assert!(settings.is_open());
        // The panel's canvas holds the keyboard, so no key reaches the terminal.
        assert_eq!(
            app::focus().map(|w| w.as_widget_ptr()),
            Some(settings.canvas_widget().as_widget_ptr())
        );
        assert_ne!(
            app::focus().map(|w| w.as_widget_ptr()),
            Some(terminal.as_widget_ptr())
        );
        assert!(focus.observe_window(), "the window never looks inactive");
        assert_eq!(
            focus.ownership.epoch(),
            epoch,
            "a launch in flight survives"
        );

        settings.close();
        assert!(!settings.is_open());
        assert!(focus.observe_window());
        assert_eq!(focus.ownership.epoch(), epoch);
        focus.launch.set(None);
        eprintln!("settings-focus-ok");
    }

    #[test]
    #[ignore = "requires a display: run under xvfb-run"]
    fn an_outside_press_dismisses_and_never_reaches_the_widgets_below() {
        let test = "dynamic_panes::settings::tests::an_outside_press_dismisses_and_never_reaches_the_widgets_below";
        if run_in_child(test, "settings-outside-ok") {
            return;
        }
        let (window, mut settings, _terminal, presses, receive) = fixture();
        // The overlay covers the window and the panel sits against the right
        // edge, so a press near the origin is inside the overlay, outside the
        // panel, and over the terminal stand-in.
        settings.open((1800, 1000), 0, Values::default());
        let _ = app::handle(fltk::enums::Event::Push, &window);
        match receive.recv() {
            Some(Action::Settings(Event::Dismiss)) => {}
            other => panic!("expected a dismissal, got {}", other.is_some()),
        }
        assert_eq!(presses.get(), 0, "the press never reached the widget below");
        eprintln!("settings-outside-ok");
    }

    #[test]
    #[ignore = "requires a display: run under xvfb-run"]
    fn the_hex_editor_commits_a_valid_colour_and_explains_an_invalid_one() {
        let test = "dynamic_panes::settings::tests::the_hex_editor_commits_a_valid_colour_and_explains_an_invalid_one";
        if run_in_child(test, "settings-editor-ok") {
            return;
        }
        let (_window, mut settings, terminal, _presses, receive) = fixture();
        theme::Theme::Dark.apply();
        theme::set_ui_overrides(UiOverrides::default());
        settings.open((1800, 1000), 52, Values::default());
        let canvas = settings.canvas_widget();
        let editor = settings.editor_widget();
        let field = Field::Ui(Slot::Accent);

        // Editing puts the real input over the field and gives it the keyboard.
        settings.shared.start_editing(&canvas, field);
        assert!(editor.visible());
        assert_eq!(
            app::focus().map(|w| w.as_widget_ptr()),
            Some(editor.as_widget_ptr())
        );
        // Escape discards: nothing is sent, the keyboard returns to the panel.
        editor.clone().set_value("#123456");
        settings.shared.stop_editing(&canvas, false);
        assert!(!editor.visible());
        assert!(receive.recv().is_none(), "a cancelled edit sends nothing");
        assert_eq!(
            app::focus().map(|w| w.as_widget_ptr()),
            Some(canvas.as_widget_ptr())
        );
        assert_ne!(
            app::focus().map(|w| w.as_widget_ptr()),
            Some(terminal.as_widget_ptr())
        );

        // A valid colour is sent as one interface override.
        settings.shared.start_editing(&canvas, field);
        editor.clone().set_value("#7aa7e6");
        settings.shared.stop_editing(&canvas, true);
        match receive.recv() {
            Some(Action::Settings(Event::UiColors(colors))) => {
                assert_eq!(colors.accent, Some((0x7a, 0xa7, 0xe6)));
                assert!(colors.surface.is_none() && colors.text.is_none());
            }
            other => panic!("expected an override, got {}", other.is_some()),
        }

        // An invalid one sends nothing and leaves a note naming the form.
        settings.shared.start_editing(&canvas, field);
        editor.clone().set_value("blue");
        settings.shared.stop_editing(&canvas, true);
        assert!(receive.recv().is_none());
        let note = settings
            .shared
            .state
            .borrow()
            .message
            .clone()
            .expect("a note");
        assert!(
            !note.applied && note.text.contains("#000000"),
            "{}",
            note.text
        );

        // Six bare digits are accepted; a text colour that reads poorly is still
        // applied, with an advisory.
        settings
            .shared
            .start_editing(&canvas, Field::Ui(Slot::Text));
        editor.clone().set_value("10171b");
        settings.shared.stop_editing(&canvas, true);
        match receive.recv() {
            Some(Action::Settings(Event::UiColors(colors))) => {
                assert_eq!(colors.text, Some((0x10, 0x17, 0x1b)));
            }
            other => panic!("expected an override, got {}", other.is_some()),
        }
        let note = settings
            .shared
            .state
            .borrow()
            .message
            .clone()
            .expect("a note");
        assert!(note.applied && note.text.contains("Low contrast"), "{}", note.text);
        eprintln!("settings-editor-ok");
    }

    /// Reads the pixel at window position (`x`, `y`) of a captured window.
    fn pixel(image: &fltk::image::RgbImage, x: i32, y: i32) -> Rgb {
        let width = image.data_w();
        let data = image.to_rgb_data();
        let at = ((y * width + x) * 3) as usize;
        (data[at], data[at + 1], data[at + 2])
    }

    fn settle() {
        for _ in 0..12 {
            let _ = app::wait_for(0.02);
        }
    }

    #[test]
    #[ignore = "requires a display: run under xvfb-run"]
    fn the_panel_paints_the_interface_tokens_in_both_themes() {
        let test =
            "dynamic_panes::settings::tests::the_panel_paints_the_interface_tokens_in_both_themes";
        if run_in_child(test, "settings-render-ok") {
            return;
        }
        let (mut window, mut settings, _terminal, _presses, _receive) = fixture();
        theme::set_ui_overrides(UiOverrides::default());
        for theme in Theme::ALL {
            theme.apply();
            settings.open((1800, 1000), 52, Values::default());
            settings.sync_theme();
            settle();
            let t = tokens();
            let panel = settings.overlay.bounds();
            let shot = fltk::draw::capture_window(&mut window).expect("capture the window");
            // The surface, inside the panel's border, away from any control.
            assert_eq!(
                pixel(&shot, panel.x + panel.w / 2, panel.y + 6),
                t.popover,
                "{theme:?}: the panel surface"
            );
            // The selected theme row is filled; the other row is not.
            let rows = rows(false, None);
            let row_at = |item: Item| {
                let row = rows.iter().find(|row| row.item == item).copied().unwrap();
                row_rect(row, panel.w, 0)
            };
            let selected = row_at(Item::ThemeRow(theme));
            let other = row_at(Item::ThemeRow(theme.next()));
            assert_eq!(
                pixel(
                    &shot,
                    panel.x + selected.x + selected.w / 2,
                    panel.y + selected.y + 8
                ),
                t.row_selected,
                "{theme:?}: the selected row is filled"
            );
            assert_eq!(
                pixel(
                    &shot,
                    panel.x + other.x + other.w / 2,
                    panel.y + other.y + 8
                ),
                t.popover,
                "{theme:?}: the unselected row is flat on the panel"
            );
            settings.close();
            settle();
        }
        eprintln!("settings-render-ok");
    }
}
