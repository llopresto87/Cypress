//! Pane header drawing, its icon buttons, and the geometry that depends on it.
//!
//! The header follows the visual reference (mockups 01 to 04): a status dot,
//! `NN  Plant` title, a right-aligned harness label and icon buttons. All of its
//! geometry lives here: the viewport offsets, the terminal geometry margins and
//! the hit zones are derived from the same constants, so a header change cannot
//! desynchronise what is drawn from what is clickable or from the PTY size.
use super::*;
use crate::icons::{self, Icon};
use fltk::enums::Color;
use crate::theme::tokens::tokens;

/// The height of the filled header bar inside every console frame, chosen in
/// Settings › Interface and saved as `appearance.pane_bar_height` (SPEC-0002
/// §4.6). Half changes only vertical sizes: every width, text and icon size
/// stays as at Full, but for the title editor's text.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum BarHeight {
    #[default]
    Full,
    Half,
}

thread_local! {
    static CURRENT: std::cell::Cell<BarHeight> = const { std::cell::Cell::new(BarHeight::Full) };
}

impl BarHeight {
    pub(super) fn from_half(half: bool) -> Self {
        if half { BarHeight::Half } else { BarHeight::Full }
    }

    /// The height in effect. The run loop owns the choice and sets it here, on
    /// the UI thread, where all pane geometry is computed.
    pub(super) fn current() -> Self {
        CURRENT.with(std::cell::Cell::get)
    }

    pub(super) fn set_current(self) {
        CURRENT.with(|current| current.set(self));
    }

    /// The bar. The reference header is 45 px; 42 keeps the smallest pane
    /// within the layout's minimum-size rules.
    const fn px(self) -> i32 {
        match self {
            BarHeight::Full => 42,
            BarHeight::Half => 21,
        }
    }

    /// An icon button, [`BUTTON`] wide: square at Full, one pixel clear of
    /// the bar's edges at Half.
    const fn button(self) -> i32 {
        match self {
            BarHeight::Full => BUTTON,
            BarHeight::Half => 19,
        }
    }

    /// The title editor's pill: the whole bar at Half.
    const fn editor(self) -> i32 {
        match self {
            BarHeight::Full => 28,
            BarHeight::Half => 21,
        }
    }

    /// The editor widget's inset from the pill's top and bottom.
    const fn editor_inset(self) -> i32 {
        match self {
            BarHeight::Full => 3,
            BarHeight::Half => 1,
        }
    }

    /// The editor's text size: the title's own at Full; at Half the largest
    /// whose descenders fit inside the pill.
    pub(super) const fn editor_text(self) -> i32 {
        match self {
            BarHeight::Full => 15,
            BarHeight::Half => 13,
        }
    }
}

/// The header bar's height in effect.
fn bar_height() -> i32 {
    BarHeight::current().px()
}

/// A pane is a rounded card drawn inside its frame: frames abut (the tile that
/// divides them needs it), so each card keeps this margin on every side and two
/// neighbours are twice this far apart, the reference's 10 px gutter.
pub(super) const CARD_INSET: i32 = 5;
/// Radius of a card's corners.
const CARD_RADIUS: i32 = 6;
/// Gap between the header bar and the terminal viewport.
const HEADER_GAP: i32 = 8;
/// Distance from the top of a console frame to the terminal viewport.
pub(crate) fn viewport_top() -> i32 {
    CARD_INSET + 1 + bar_height() + HEADER_GAP
}
/// Horizontal inset of the terminal viewport inside its frame (each side): the
/// card margin, its border and the reference's text inset.
pub(crate) const VIEWPORT_INSET_X: i32 = CARD_INSET + 1 + 12;
/// Space left below the terminal viewport inside its frame.
pub(crate) const VIEWPORT_BOTTOM: i32 = CARD_INSET + 1 + 8;

/// Width of an icon button, and the edge of the icon drawn in it.
const BUTTON: i32 = 30;
const ICON: i32 = 17;
const BUTTON_GAP: i32 = 2;
const RIGHT_PAD: i32 = 10;
/// Left edge of the title text (after the status dot).
const TITLE_X: i32 = CARD_INSET + 26;
/// Space between the harness label and the buttons, and before the title text ends.
const LABEL_GAP: i32 = 12;
/// Below this header width the harness label is dropped.
const LABEL_MIN_WIDTH: i32 = 360;
/// Below this header width the Zoom button moves into the "more" menu.
const ZOOM_MIN_WIDTH: i32 = 220;
/// Below this header width the Minimize button moves into the "more" menu
/// first (it is the fifth button, and the title needs the room).
const MINIMIZE_MIN_WIDTH: i32 = 280;
/// The narrowest title the layout keeps before it truncates the status text.
const TITLE_MIN: i32 = 56;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum HeaderButton {
    More,
    Split,
    Minimize,
    Zoom,
    Close,
}

impl HeaderButton {
    /// Left to right, as drawn.
    pub(super) const ORDER: [HeaderButton; 5] = [
        HeaderButton::More,
        HeaderButton::Split,
        HeaderButton::Minimize,
        HeaderButton::Zoom,
        HeaderButton::Close,
    ];

    pub(super) fn icon(self) -> Icon {
        match self {
            HeaderButton::More => Icon::More,
            HeaderButton::Split => Icon::Split,
            HeaderButton::Minimize => Icon::Minimize,
            HeaderButton::Zoom => Icon::Zoom,
            HeaderButton::Close => Icon::Close,
        }
    }

    /// The tooltip text, in the form `Tooltip::enter_area` takes.
    pub(super) fn tooltip(self) -> &'static std::ffi::CStr {
        match self {
            HeaderButton::More => shortcuts::tooltip("More console actions", PaneCommand::PaneMenu),
            HeaderButton::Split => c"Split or move this console",
            HeaderButton::Minimize => shortcuts::tooltip("Minimize", PaneCommand::Minimize),
            HeaderButton::Zoom => shortcuts::tooltip("Zoom this console", PaneCommand::Zoom),
            HeaderButton::Close => shortcuts::tooltip("Close this console", PaneCommand::Close),
        }
    }

    /// The accessible-style name, also the tooltip.
    pub(super) fn name(self) -> &'static str {
        self.tooltip().to_str().expect("header tooltips are UTF-8")
    }
}

/// What lies under a point of the header bar.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Spot {
    Button,
    /// The status dot's place.
    Dot,
    /// The title text itself: a press starts renaming.
    Title,
    Harness,
    /// The empty bar (beside the title, over the status text, before the
    /// buttons): a press may pick the pane up.
    Handle,
    Outside,
}

/// Room kept after the title's last letter before the bar is empty.
const TITLE_PAD: i32 = 8;

/// Pure: what a point (relative to the frame) of a header `width` wide is on.
/// `ink` is the title's drawn width, 0 until it has been drawn (the whole text
/// area then counts as the title).
pub(super) fn spot(layout: &HeaderLayout, width: i32, ink: i32, x: i32, y: i32) -> Spot {
    let bar = Rect {
        x: CARD_INSET + 1,
        y: CARD_INSET + 1,
        w: width - 2 * (CARD_INSET + 1),
        h: bar_height(),
    };
    if !bar.contains(x, y) {
        return Spot::Outside;
    }
    if layout.button_at(x, y).is_some() {
        return Spot::Button;
    }
    if layout.harness.is_some_and(|rect| rect.contains(x, y)) {
        return Spot::Harness;
    }
    if x < TITLE_X {
        return Spot::Dot;
    }
    if layout.text.contains(x, y) && (ink <= 0 || x < TITLE_X + ink + TITLE_PAD) {
        return Spot::Title;
    }
    Spot::Handle
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Rect {
    pub(super) x: i32,
    pub(super) y: i32,
    pub(super) w: i32,
    pub(super) h: i32,
}

impl Rect {
    pub(super) fn contains(self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

/// Where everything in a header of a given width goes, relative to the frame.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct HeaderLayout {
    pub(super) buttons: Vec<(HeaderButton, Rect)>,
    /// The harness label's right-aligned rectangle, when there is room for it.
    pub(super) harness: Option<Rect>,
    /// The text area (title then status) between the dot and the harness label or buttons.
    pub(super) text: Rect,
    /// Whether Zoom lives in the "more" menu instead of a button.
    pub(super) zoom_in_menu: bool,
    /// Whether Minimize lives in the "more" menu instead of a button.
    pub(super) minimize_in_menu: bool,
}

impl HeaderLayout {
    pub(super) fn button_at(&self, x: i32, y: i32) -> Option<HeaderButton> {
        self.buttons
            .iter()
            .find(|(_, rect)| rect.contains(x, y))
            .map(|(button, _)| *button)
    }

    pub(super) fn rect_of(&self, button: HeaderButton) -> Option<Rect> {
        self.buttons
            .iter()
            .find(|(candidate, _)| *candidate == button)
            .map(|(_, rect)| *rect)
    }
}

/// Pure layout: `width` is the frame width and `harness_text` the measured
/// width of the harness label (0 when there is none).
pub(super) fn layout(width: i32, harness_text: i32) -> HeaderLayout {
    let zoom_in_menu = width < ZOOM_MIN_WIDTH;
    let minimize_in_menu = width < MINIMIZE_MIN_WIDTH;
    let buttons_wanted: Vec<HeaderButton> = HeaderButton::ORDER
        .into_iter()
        .filter(|button| !(zoom_in_menu && *button == HeaderButton::Zoom))
        .filter(|button| !(minimize_in_menu && *button == HeaderButton::Minimize))
        .collect();
    let button_h = BarHeight::current().button();
    let y = CARD_INSET + (bar_height() - button_h) / 2 + 1;
    let total = buttons_wanted.len() as i32 * BUTTON + (buttons_wanted.len() as i32 - 1) * BUTTON_GAP;
    let mut x = width - CARD_INSET - 1 - RIGHT_PAD - total;
    let mut buttons = Vec::with_capacity(buttons_wanted.len());
    for button in buttons_wanted {
        buttons.push((
            button,
            Rect {
                x,
                y,
                w: BUTTON,
                h: button_h,
            },
        ));
        x += BUTTON + BUTTON_GAP;
    }
    let buttons_left = width - CARD_INSET - 1 - RIGHT_PAD - total;
    let harness = (harness_text > 0 && width >= LABEL_MIN_WIDTH).then(|| Rect {
        x: buttons_left - LABEL_GAP - harness_text,
        y: CARD_INSET + 1,
        w: harness_text,
        h: bar_height(),
    });
    let text_right = harness.map_or(buttons_left, |rect| rect.x) - LABEL_GAP;
    let harness = harness.filter(|_| text_right - TITLE_X >= TITLE_MIN);
    let text_right = harness.map_or(buttons_left - 6, |rect| rect.x - LABEL_GAP);
    HeaderLayout {
        buttons,
        harness,
        text: Rect {
            x: TITLE_X,
            y: CARD_INSET + 1,
            w: (text_right - TITLE_X).max(0),
            h: bar_height(),
        },
        zoom_in_menu,
        minimize_in_menu,
    }
}

/// The program a console actually runs, from its launch argument list.
///
/// On Unix a registered console starts through the app's own helper:
/// `[app, EXEC_ARG, socket, folder, device, inode, program, args...]`, so the
/// program is the seventh argument. Every other launch runs `argv[0]`.
pub(crate) fn launched_program(argv: &[std::ffi::OsString]) -> Option<&str> {
    // Windows has no helper: its registered consoles start the program directly.
    #[cfg(unix)]
    let helper = argv
        .get(1)
        .is_some_and(|arg| arg.as_os_str() == super::EXEC_ARG);
    #[cfg(not(unix))]
    let helper = false;
    argv.get(if helper { 6 } else { 0 })?.to_str()
}

/// The friendly harness name for a launched program, from its basename.
pub(crate) fn harness_label(program: &str) -> String {
    // Split on both separators: a Windows path must name its program on any host.
    let base = program
        .rsplit(['/', '\\'])
        .find(|part| !part.is_empty())
        .unwrap_or(program);
    let lower = base.to_ascii_lowercase();
    let stem = lower.strip_suffix(".exe").unwrap_or(&lower);
    let friendly = match stem {
        "claude" | "claude-code" => "Claude Code",
        "opencode" => "OpenCode",
        "codex" => "Codex",
        "prime-agent" => "Prime Agent",
        "gemini" => "Gemini CLI",
        "aider" => "Aider",
        "sh" | "bash" | "zsh" | "fish" | "dash" | "ash" | "ksh" | "tcsh" | "csh" | "cmd"
        | "powershell" | "pwsh" | "nu" => "Shell",
        _ => {
            let mut shown: String = base.chars().take(24).collect();
            if base.chars().count() > 24 {
                shown.push('…');
            }
            return shown;
        }
    };
    friendly.to_owned()
}

/// What the header shows for one pane.
pub(super) struct HeaderView<'a> {
    pub(super) title: &'a str,
    pub(super) project: &'a str,
    pub(super) status: &'a str,
    pub(super) harness: &'a str,
    pub(super) selected: bool,
    /// A program runs in the pane; the dot of an unselected pane is filled when it
    /// does and hollow when it is stopped.
    pub(super) running: bool,
    /// A stopped pane's placeholder: its body is black under High contrast.
    pub(super) placeholder: bool,
    pub(super) input: bool,
    /// A paste question asks about this pane: its ring is drawn in `warning`
    /// (design leaf workspace-paste-and-empty-states, Part 1).
    pub(super) asking: bool,
    /// Buttons are drawn only on live console panes, not on placeholders.
    pub(super) buttons: bool,
    pub(super) hover: Option<HeaderButton>,
    pub(super) pressed: Option<HeaderButton>,
    /// The user's own part of the title (already sanitised), empty when none.
    pub(super) custom: &'a str,
    /// A plain terminal: it shows no number and no project name.
    pub(super) plain: bool,
    /// The title is being edited: the header draws the generated parts around
    /// the editor's place and leaves the editable part to the editor widget.
    pub(super) editing: bool,
    /// Where the width of the title as drawn is noted, so the header's pointer
    /// handling can tell the title text from the empty bar around it.
    pub(super) ink: Option<&'a std::cell::Cell<i32>>,
}

/// The console number out of a pane title: `Console 3` and `... · Console 3`.
fn console_number(title: &str) -> (&str, Option<u32>) {
    let title = title
        .rsplit_once(" · ")
        .and_then(|(_, suffix)| suffix.starts_with("Console ").then_some(suffix))
        .unwrap_or(title);
    let number = title
        .strip_prefix("Console ")
        .and_then(|rest| rest.trim().parse::<u32>().ok());
    (title, number)
}

/// What the pane's title reads. A project console is `01  <project>`; with the
/// user's text, `01  <text> <project>`. A plain terminal has no number (it must
/// not look like a project console) and no project: `Terminal`, or the user's
/// text alone. The number and the project name are always generated, so the
/// user's text never hides them and a project rename or move still shows.
pub(super) fn heading(title: &str, project: &str, custom: &str, plain: bool) -> String {
    if plain {
        return if custom.is_empty() { "Terminal".to_owned() } else { custom.to_owned() };
    }
    let (title, number) = console_number(title);
    if custom.is_empty() {
        return match (number, project.is_empty()) {
            (Some(number), false) => format!("{number:02}  {project}"),
            // A title that already names the project is not followed by it again.
            (None, false) if title == project || title.contains(project) => title.to_owned(),
            (None, false) => format!("{title} · {project}"),
            (_, true) => title.to_owned(),
        };
    }
    match (number, project.is_empty()) {
        (Some(number), false) => format!("{number:02}  {custom} {project}"),
        (Some(number), true) => format!("{number:02}  {custom}"),
        (None, false) => format!("{custom} · {project}"),
        (None, true) => custom.to_owned(),
    }
}

/// The generated text before and after the user's part, for the editor: the
/// number, and the project name. Both are empty for a plain terminal.
pub(super) fn editable_parts(title: &str, project: &str, plain: bool) -> (String, String) {
    if plain {
        return (String::new(), String::new());
    }
    let (_, number) = console_number(title);
    match (number, project.is_empty()) {
        (Some(number), false) => (format!("{number:02}  "), project.to_owned()),
        (Some(number), true) => (format!("{number:02}  "), String::new()),
        (None, false) => (String::new(), format!("· {project}")),
        (None, true) => (String::new(), String::new()),
    }
}

/// The gap after the editor's pill.
const EDITOR_GAP: i32 = 6;
/// Side inset of the editor widget inside the pill that carries its outline.
const EDITOR_INSET_X: i32 = 5;

/// Pure: the pill the editor sits in, relative to the frame, between a prefix
/// and a suffix of the given widths, inside the header's text area.
pub(super) fn editor_pill(width: i32, harness_text: i32, prefix_w: i32, suffix_w: i32) -> Rect {
    let text = layout(width, harness_text).text;
    let height = BarHeight::current().editor();
    let after = if suffix_w > 0 { suffix_w + EDITOR_GAP } else { 0 };
    Rect {
        x: text.x + prefix_w,
        y: text.y + (bar_height() - height) / 2,
        w: (text.w - prefix_w - after).clamp(48, 380),
        h: height,
    }
}

/// The editor widget's rectangle inside its pill.
pub(super) fn editor_input(pill: Rect) -> Rect {
    let inset = BarHeight::current().editor_inset();
    Rect {
        x: pill.x + EDITOR_INSET_X,
        y: pill.y + inset,
        w: (pill.w - 2 * EDITOR_INSET_X).max(1),
        h: pill.h - 2 * inset,
    }
}

/// Width of the generated prefix and suffix in the title font.
pub(super) fn measure_parts(prefix: &str, suffix: &str) -> (i32, i32) {
    draw::set_font(theme::fonts::chrome_bold_font(), 15);
    let measure = |text: &str| if text.is_empty() { 0 } else { draw::measure(text, false).0 };
    (measure(prefix), measure(suffix))
}

fn colour(rgb: theme::Rgb) -> Color {
    theme::color(rgb)
}

pub(super) fn measure_harness(harness: &str) -> i32 {
    if harness.is_empty() {
        return 0;
    }
    draw::set_font(theme::fonts::chrome_font(), 13);
    draw::measure(harness, false).0
}

/// The terminal body is the terminal palette's background, not an interface
/// colour: the two are separate settings, so a light interface can carry a dark
/// terminal. Default-background cells are not repainted by the grid, so the
/// body fill is what the console shows behind its text.
fn card_body(_view: &HeaderView) -> theme::Rgb {
    crate::terminal_palette::current().background
}

/// The part of the card that shows nothing but the body colour: below the
/// header bar and its line, and clear of the rounded corners, the outline and
/// their antialiasing by two pixels. None when the card is too small to have one.
fn card_interior(bounds: Bounds) -> Option<(i32, i32, i32, i32)> {
    let Bounds { x, y, w, h } = bounds;
    let (cx, cy, cw, ch) = (x + CARD_INSET, y + CARD_INSET, w - 2 * CARD_INSET, h - 2 * CARD_INSET);
    let edge = CARD_RADIUS + 2;
    let (left, right) = (cx + edge, cx + cw - edge);
    let (top, bottom) = (cy + 1 + bar_height() + 2, cy + ch - edge);
    (right > left && bottom > top).then_some((left, top, right - left, bottom - top))
}

/// The pane's chrome: the gutter, the rounded card, the header bar and its
/// content. Every pixel is what drawing the chrome in one pass gives
/// (`draw_console_header_whole`, which the header fixture compares it with);
/// the card's interior is one flat fill instead of being covered three times
/// (the window colour, then the antialiased card path over the whole pane),
/// and the antialiased paths are drawn only under clips of the strips around
/// it, where their edges are.
pub(super) fn draw_console_header(bounds: Bounds, view: &HeaderView) {
    let Some((ix, iy, iw, ih)) = card_interior(bounds) else {
        draw_console_header_whole(bounds, view);
        return;
    };
    let Bounds { x, y, w, h } = bounds;
    draw::set_draw_color(colour(card_body(view)));
    draw::draw_rectf(ix, iy, iw, ih);
    // Above the interior (the header bar), below it, then left and right of
    // it: together with it they tile the frame without overlap.
    let strips = [
        (x, y, w, iy - y),
        (x, iy + ih, w, y + h - iy - ih),
        (x, iy, ix - x, ih),
        (ix + iw, iy, x + w - ix - iw, ih),
    ];
    for (sx, sy, sw, sh) in strips {
        if sw <= 0 || sh <= 0 {
            continue;
        }
        draw::push_clip(sx, sy, sw, sh);
        draw_chrome(bounds, view);
        draw::pop_clip();
    }
    // Drawn over the chrome as before, inside the header bar (or past the
    // frame's sides on a pane too narrow for its buttons), never on the interior.
    draw_header_content(bounds, view);
}

/// The chrome in one pass over the whole frame: the reference
/// `draw_console_header` must match pixel for pixel.
pub(super) fn draw_console_header_whole(bounds: Bounds, view: &HeaderView) {
    draw_chrome(bounds, view);
    draw_header_content(bounds, view);
}

/// The gutter, the card, the header bar's fill, its line and the outline.
fn draw_chrome(bounds: Bounds, view: &HeaderView) {
    let Bounds { x, y, w, h } = bounds;
    let t = tokens();
    // The gutter between cards is the window surface.
    draw::set_draw_color(colour(t.window));
    draw::draw_rectf(x, y, w, h);
    // The card: the frame inset by the gutter, rounded.
    let (cx, cy, cw, ch) = (x + CARD_INSET, y + CARD_INSET, w - 2 * CARD_INSET, h - 2 * CARD_INSET);
    draw::set_draw_color(colour(card_body(view)));
    draw::draw_rounded_rectf(cx, cy, cw, ch, CARD_RADIUS);
    draw::set_draw_color(colour(if view.selected {
        t.pane_header_active
    } else {
        t.pane_header
    }));
    let bar = bar_height();
    draw::draw_rounded_rectf(cx + 1, cy + 1, (cw - 2).max(0), bar, CARD_RADIUS - 1);
    draw::draw_rectf(cx + 1, cy + 1 + bar / 2, (cw - 2).max(0), bar - bar / 2);
    draw::set_draw_color(colour(if view.selected {
        t.accent_border
    } else {
        t.border
    }));
    draw::draw_line(
        cx + 1,
        cy + 1 + bar,
        cx + cw - 2,
        cy + 1 + bar,
    );
    // One frame: a 2 px accent outline on the pane that is active or has the
    // keyboard, in `warning` while a paste question asks about it, and a 1 px
    // border on the others.
    if view.asking {
        draw::set_draw_color(colour(t.warning));
        draw::draw_rounded_rect(cx, cy, cw, ch, CARD_RADIUS);
        draw::draw_rounded_rect(cx + 1, cy + 1, cw - 2, ch - 2, CARD_RADIUS - 1);
    } else if view.input || view.selected {
        draw::set_draw_color(theme::Role::Focus.color());
        draw::draw_rounded_rect(cx, cy, cw, ch, CARD_RADIUS);
        draw::draw_rounded_rect(cx + 1, cy + 1, cw - 2, ch - 2, CARD_RADIUS - 1);
    } else {
        draw::set_draw_color(theme::Role::Border.color());
        draw::draw_rounded_rect(cx, cy, cw, ch, CARD_RADIUS);
    }
}

/// What the header bar holds: the status dot, the title, the status, the
/// harness label and the buttons.
fn draw_header_content(bounds: Bounds, view: &HeaderView) {
    let Bounds { x, y, w, .. } = bounds;
    let t = tokens();
    let (cx, cy) = (x + CARD_INSET, y + CARD_INSET);
    let harness_width = measure_harness(view.harness);
    let layout = layout(w, harness_width);
    let middle = cy + 1 + bar_height() / 2;

    // Status dot: filled accent on the active pane, filled grey on another pane
    // whose program runs, a ring on a stopped one, so the state never rests on
    // colour alone.
    let dot = cx + 14;
    if view.selected {
        draw::set_draw_color(colour(t.accent_bright));
        draw::draw_pie(dot - 4, middle - 4, 9, 9, 0.0, 360.0);
    } else if view.running {
        draw::set_draw_color(colour(t.muted));
        draw::draw_pie(dot - 4, middle - 4, 9, 9, 0.0, 360.0);
    } else {
        draw::set_draw_color(colour(t.muted));
        draw::draw_arc(dot - 4, middle - 4, 9, 9, 0.0, 360.0);
    }

    if view.editing {
        draw_editing_title(x, y, w, harness_width, view);
        draw_buttons(x, y, &layout, view);
        return;
    }
    // Title, then status, in the text area.
    let heading = heading(view.title, view.project, view.custom, view.plain);
    draw::set_font(
        theme::fonts::chrome_bold_font(),
        15,
    );
    let text = layout.text;
    let status_budget = if view.status.is_empty() {
        0
    } else {
        draw::set_font(theme::fonts::chrome_font(), 13);
        draw::measure(view.status, false)
            .0
            .min((text.w - TITLE_MIN - LABEL_GAP).max(0))
    };
    let title_width = (text.w - status_budget - if status_budget > 0 { LABEL_GAP } else { 0 }).max(0);
    draw::set_font(
        theme::fonts::chrome_bold_font(),
        15,
    );
    draw::set_draw_color(colour(if view.selected {
        t.text_strong
    } else {
        t.text
    }));
    let visible = reader::fit_heading(&heading, title_width, |value| draw::measure(value, false).0);
    if let Some(ink) = view.ink {
        ink.set(draw::measure(&visible, false).0);
    }
    draw::draw_text2(
        &visible,
        x + text.x,
        y + text.y,
        title_width,
        text.h,
        Align::Left | Align::Inside | Align::Clip,
    );
    if status_budget > 0 {
        draw::set_font(theme::fonts::chrome_font(), 13);
        draw::set_draw_color(colour(t.muted));
        let shown = reader::fit_heading(view.status, status_budget, |value| {
            draw::measure(value, false).0
        });
        draw::draw_text2(
            &shown,
            x + text.x + title_width + LABEL_GAP,
            y + text.y,
            status_budget,
            text.h,
            Align::Left | Align::Inside | Align::Clip,
        );
    }
    if let Some(rect) = layout.harness {
        draw::set_font(theme::fonts::chrome_font(), 13);
        // Green only on the active pane; the others keep the muted label.
        draw::set_draw_color(colour(if view.selected { t.link } else { t.muted }));
        draw::draw_text2(
            view.harness,
            x + rect.x,
            y + rect.y,
            rect.w,
            rect.h,
            Align::Right | Align::Inside | Align::Clip,
        );
    }
    draw_buttons(x, y, &layout, view);
}

/// The header while its title is edited: the number and project name, muted,
/// around the pill the editor widget fills.
fn draw_editing_title(x: i32, y: i32, w: i32, harness_text: i32, view: &HeaderView) {
    let t = tokens();
    let (prefix, suffix) = editable_parts(view.title, view.project, view.plain);
    let (prefix_w, suffix_w) = measure_parts(&prefix, &suffix);
    let pill = editor_pill(w, harness_text, prefix_w, suffix_w);
    let text = layout(w, harness_text).text;
    draw::set_font(theme::fonts::chrome_bold_font(), 15);
    draw::set_draw_color(colour(t.muted));
    if prefix_w > 0 {
        draw::draw_text2(
            &prefix,
            x + text.x,
            y + text.y,
            prefix_w,
            text.h,
            Align::Left | Align::Inside | Align::Clip,
        );
    }
    let right = text.x + text.w;
    let suffix_x = pill.x + pill.w + EDITOR_GAP;
    if suffix_w > 0 && suffix_x < right {
        draw::draw_text2(
            &suffix,
            x + suffix_x,
            y + text.y,
            right - suffix_x,
            text.h,
            Align::Left | Align::Inside | Align::Clip,
        );
    }
    draw::set_draw_color(colour(t.input));
    draw::draw_rounded_rectf(x + pill.x, y + pill.y, pill.w, pill.h, 5);
    draw::set_draw_color(theme::Role::Focus.color());
    draw::draw_rounded_rect(x + pill.x, y + pill.y, pill.w, pill.h, 5);
}

fn draw_buttons(x: i32, y: i32, layout: &HeaderLayout, view: &HeaderView) {
    let t = tokens();
    if view.buttons {
        for (button, rect) in &layout.buttons {
            let hovered = view.hover == Some(*button);
            let pressed = view.pressed == Some(*button) && hovered;
            if pressed || hovered {
                draw::set_draw_color(colour(match (pressed, view.selected) {
                    (true, _) => t.accent_press,
                    (false, true) => t.accent_hover,
                    (false, false) => t.highlight_fill,
                }));
                draw::draw_rounded_rectf(x + rect.x, y + rect.y, rect.w, rect.h, 5);
            }
            let ink = match (*button, hovered) {
                (HeaderButton::Close, true) => t.danger,
                (_, true) => t.text_strong,
                _ => t.muted,
            };
            icons::draw_in(
                button.icon(),
                x + rect.x,
                y + rect.y,
                rect.w,
                rect.h,
                ICON,
                ink,
            );
        }
    }
}

pub(super) fn console_viewport(frame: &Frame, text: TextSize) -> Viewport {
    Viewport::new(
        frame.x() + VIEWPORT_INSET_X,
        frame.y() + viewport_top(),
        frame.w() - 2 * VIEWPORT_INSET_X,
        frame.h() - viewport_top() - VIEWPORT_BOTTOM,
        text.cell_width(),
        text.cell_height(),
    )
}

/// `draw_console_header` must give the very pixels of the chrome drawn in one
/// pass (`draw_console_header_whole`). Each case paints a header both ways
/// into its own surface, first filled with a colour the chrome never uses so a
/// pixel left unpainted shows, at the toolkit's scale and at twice it (a
/// Retina window's backing scale), and compares the two byte for byte.
pub(crate) fn offscreen_header_fixture() -> Result<(), Box<dyn std::error::Error>> {
    use fltk::{
        prelude::{ImageExt, SurfaceDevice},
        surface::ImageSurface,
    };
    let ink = std::cell::Cell::new(0);
    let view = |selected, input, running| HeaderView {
        title: "Console 3",
        project: "Plant",
        status: "running",
        harness: "claude",
        selected,
        running,
        placeholder: false,
        input,
        asking: false,
        buttons: true,
        hover: None,
        pressed: None,
        custom: "",
        plain: false,
        editing: false,
        ink: Some(&ink),
    };
    let views = [
        ("active with the keyboard", view(true, true, true)),
        ("running, not selected", view(false, false, true)),
        ("stopped", view(false, false, false)),
        ("asked about a paste", HeaderView { asking: true, ..view(true, false, true) }),
        ("keyboard, not selected", view(false, true, true)),
        ("hovered button", HeaderView { hover: Some(HeaderButton::Close), ..view(true, true, true) }),
        ("pressed button", HeaderView { hover: Some(HeaderButton::Split), pressed: Some(HeaderButton::Split), ..view(false, false, true) }),
        ("editing the title", HeaderView { editing: true, custom: "mine", ..view(true, true, true) }),
        ("placeholder", HeaderView { placeholder: true, buttons: true, status: "", harness: "", ..view(false, false, false) }),
        ("plain terminal", HeaderView { plain: true, project: "", ..view(false, false, true) }),
    ];
    let sizes = [(820, 420), (333, 257), (200, 120), (61, 70), (40, 40)];
    let scale = fltk::app::screen_scale(0);
    let mut compared = 0usize;
    for factor in [1.0f32, 2.0] {
        fltk::app::set_screen_scale(0, scale * factor);
        for ((name, header), height) in views
            .iter()
            .flat_map(|view| [(view, BarHeight::Full), (view, BarHeight::Half)])
        {
            height.set_current();
            for (w, h) in sizes {
                let paint = |whole: bool| -> Result<Vec<u8>, Box<dyn std::error::Error>> {
                    let surface = ImageSurface::new(w + 6, h + 5, factor > 1.0);
                    ImageSurface::push_current(&surface);
                    draw::set_draw_color(Color::from_rgb(255, 0, 255));
                    draw::draw_rectf(0, 0, w + 6, h + 5);
                    let bounds = Bounds { x: 3, y: 2, w, h };
                    if whole {
                        draw_console_header_whole(bounds, header);
                    } else {
                        draw_console_header(bounds, header);
                    }
                    let image = surface.image().ok_or("header fixture: no image");
                    ImageSurface::pop_current();
                    Ok(image?.to_rgb_data())
                };
                let reference = paint(true)?;
                let candidate = paint(false)?;
                if reference != candidate {
                    let at = reference.iter().zip(&candidate).position(|(a, b)| a != b);
                    fltk::app::set_screen_scale(0, scale);
                    panic!(
                        "{height:?} header differs from the one-pass chrome in case {name:?} at {w}x{h}, scale {factor}: byte {at:?} of {}",
                        reference.len()
                    );
                }
                compared += reference.len();
            }
        }
    }
    fltk::app::set_screen_scale(0, scale);
    BarHeight::Full.set_current();
    println!(
        "Offscreen pane header identical to the one-pass chrome: {} cases at both bar heights and scales 1 and 2, {} bytes",
        views.len() * sizes.len(),
        compared
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_names_and_tooltips_follow_remaps_and_clears() {
        std::thread::spawn(|| {
            let original = HeaderButton::Close.tooltip();
            let ignored = shortcuts::install(&[
                ("console.close".into(), "Ctrl+Shift+Z".into()),
                ("console.zoom".into(), "None".into()),
                ("console.minimize".into(), "Shift+F3".into()),
                ("console.menu".into(), "None".into()),
            ]);
            assert!(ignored.is_empty(), "{ignored:?}");
            assert_eq!(HeaderButton::Close.name(), "Close this console (Ctrl+Shift+Z)");
            assert_eq!(HeaderButton::Zoom.name(), "Zoom this console");
            assert_eq!(HeaderButton::Minimize.name(), "Minimize (Shift+F3)");
            assert_eq!(HeaderButton::More.name(), "More console actions");
            assert_eq!(original.to_str().unwrap(), "Close this console (Ctrl+Shift+W)");
        })
        .join()
        .unwrap();
    }

    /// Every rectangle the header draws or hit-tests lies inside the bar.
    #[test]
    fn half_the_bar_is_21_px_and_holds_every_part_of_the_header() {
        let mut tops = Vec::new();
        for (height, px) in [(BarHeight::Full, 42), (BarHeight::Half, 21)] {
            height.set_current();
            let (top, bottom) = (CARD_INSET + 1, CARD_INSET + 1 + px);
            let inside = |rect: Rect| rect.y >= top && rect.y + rect.h <= bottom;
            for width in [160, 260, 400, 820] {
                let layout = layout(width, 80);
                assert!(inside(layout.text) && layout.harness.is_none_or(inside), "{height:?} at {width}");
                for (button, rect) in &layout.buttons {
                    assert!(inside(*rect) && rect.h >= ICON, "{height:?} {button:?} at {width}: {rect:?}");
                    assert_eq!(spot(&layout, width, 0, rect.x, rect.y + rect.h - 1), Spot::Button);
                }
                let pill = editor_pill(width, 80, 30, 60);
                let input = editor_input(pill);
                assert!(inside(pill) && inside(input) && input.h >= 19, "{height:?} at {width}: {input:?}");
                assert_eq!(spot(&layout, width, 0, TITLE_X, bottom), Spot::Outside);
            }
            tops.push((viewport_top(), TerminalSize::for_text(820, 600, TextSize::DEFAULT).rows));
        }
        BarHeight::Full.set_current();
        assert_eq!(tops[0].0 - tops[1].0, 21, "the console starts 21 px higher at Half");
        assert!(tops[1].1 > tops[0].1, "Half gives the console more rows: {tops:?}");
    }

    #[test]
    fn viewport_offsets_are_derived_from_the_header_constants() {
        assert_eq!(viewport_top(), CARD_INSET + 1 + bar_height() + HEADER_GAP);
        assert_eq!(VIEWPORT_INSET_X, CARD_INSET + 1 + 12);
    }

    #[test]
    fn the_empty_bar_is_the_handle_and_the_title_dot_label_and_buttons_are_not() {
        let layout = layout(820, 80);
        let spot_at = |ink, x, y| spot(&layout, 820, ink, x, y);
        let middle = CARD_INSET + 1 + bar_height() / 2;
        assert_eq!(spot_at(100, CARD_INSET + 10, middle), Spot::Dot);
        assert_eq!(spot_at(100, TITLE_X + 40, middle), Spot::Title);
        assert_eq!(spot_at(100, TITLE_X + 100 + TITLE_PAD - 1, middle), Spot::Title);
        assert_eq!(spot_at(100, TITLE_X + 100 + TITLE_PAD, middle), Spot::Handle);
        assert_eq!(spot_at(100, TITLE_X + 300, middle), Spot::Handle);
        assert_eq!(spot_at(0, TITLE_X + 300, middle), Spot::Title, "undrawn: all text");
        let label = layout.harness.unwrap();
        assert_eq!(spot_at(100, label.x + 3, middle), Spot::Harness);
        let (_, button) = layout.buttons[1];
        assert_eq!(spot_at(100, button.x + 3, middle), Spot::Button);
        // The gap between the label and the first button is empty bar.
        let gap = layout.buttons[0].1.x - 3;
        assert_eq!(spot_at(100, gap, middle), Spot::Handle);
        // Below the bar (the terminal) and outside the card are never the header's.
        assert_eq!(spot_at(100, TITLE_X + 300, CARD_INSET + 1 + bar_height() + 2), Spot::Outside);
        assert_eq!(spot_at(100, 2, middle), Spot::Outside);
        assert_eq!(spot_at(100, 818, middle), Spot::Outside);
    }

    #[test]
    fn a_wide_header_keeps_label_and_all_four_buttons_without_overlap() {
        let layout = layout(820, 80);
        assert_eq!(layout.buttons.len(), 5);
        assert!(!layout.zoom_in_menu && !layout.minimize_in_menu);
        let label = layout.harness.expect("label fits");
        let first = layout.buttons[0].1;
        assert!(label.x + label.w < first.x, "label ends before the buttons");
        assert!(layout.text.x + layout.text.w <= label.x, "text ends before the label");
        for pair in layout.buttons.windows(2) {
            assert!(pair[0].1.x + pair[0].1.w <= pair[1].1.x, "buttons do not overlap");
        }
        let last = layout.buttons.last().unwrap().1;
        assert!(last.x + last.w <= 820 - 1, "the last button stays inside the frame");
    }

    #[test]
    fn narrowing_drops_the_label_first_then_moves_zoom_into_the_menu() {
        let wide = layout(400, 80);
        assert!(wide.harness.is_some());
        assert!(wide.rect_of(HeaderButton::Minimize).is_some());
        let narrow = layout(260, 80);
        assert!(narrow.harness.is_none(), "label is dropped below 280");
        assert_eq!(narrow.buttons.len(), 4, "zoom is still a button at 260");
        assert!(narrow.minimize_in_menu, "minimize moved into the menu first");
        assert!(narrow.rect_of(HeaderButton::Minimize).is_none());
        let narrower = layout(200, 80);
        assert!(narrower.zoom_in_menu);
        assert!(narrower.rect_of(HeaderButton::Zoom).is_none());
        assert!(narrower.rect_of(HeaderButton::More).is_some());
        assert!(narrower.rect_of(HeaderButton::Close).is_some());
    }

    #[test]
    fn nothing_overlaps_down_to_the_minimum_pane_width() {
        for width in 160..=900 {
            let layout = layout(width, 80);
            let mut right = width;
            for (_, rect) in layout.buttons.iter().rev() {
                assert!(rect.x + rect.w <= right, "buttons overlap at width {width}");
                right = rect.x;
            }
            assert!(layout.text.x + layout.text.w <= right, "text overlaps at width {width}");
            if let Some(label) = layout.harness {
                assert!(
                    layout.text.x + layout.text.w <= label.x,
                    "text overlaps label at width {width}"
                );
                assert!(label.x + label.w <= right, "label overlaps buttons at {width}");
            }
            assert!(
                layout.buttons.iter().all(|(_, rect)| rect.x >= TITLE_X),
                "a button would cover the dot or the title start at width {width}"
            );
        }
    }

    #[test]
    fn hit_testing_finds_each_button_and_nothing_between() {
        let layout = layout(600, 70);
        for (button, rect) in &layout.buttons {
            assert_eq!(layout.button_at(rect.x + 1, rect.y + 1), Some(*button));
            assert_eq!(layout.button_at(rect.x + rect.w - 1, rect.y + rect.h - 1), Some(*button));
        }
        let (_, first) = layout.buttons[0];
        assert_eq!(layout.button_at(first.x - 1, first.y + 1), None);
        assert_eq!(layout.button_at(first.x + 1, bar_height() + 2), None);
    }

    #[test]
    fn harness_names_follow_the_launched_program() {
        for (program, label) in [
            ("/usr/local/bin/claude", "Claude Code"),
            ("claude", "Claude Code"),
            ("/opt/opencode/bin/opencode", "OpenCode"),
            ("/bin/sh", "Shell"),
            ("/usr/bin/zsh", "Shell"),
            ("C:\\Windows\\System32\\cmd.exe", "Shell"),
            ("/usr/bin/codex", "Codex"),
            ("/usr/bin/htop", "htop"),
        ] {
            assert_eq!(harness_label(program), label, "{program}");
        }
        assert_eq!(harness_label(&"x".repeat(40)).chars().count(), 25);
    }

    #[cfg(unix)]
    #[test]
    fn the_program_comes_from_the_helper_argument_list_when_there_is_one() {
        use std::ffi::OsString;
        let os = |items: &[&str]| items.iter().map(OsString::from).collect::<Vec<_>>();
        let helper = os(&[
            "/app/cypress-workspace",
            super::super::EXEC_ARG,
            "/tmp/socket",
            "/plant",
            "1",
            "2",
            "/usr/bin/claude",
            "--flag",
        ]);
        assert_eq!(launched_program(&helper), Some("/usr/bin/claude"));
        assert_eq!(
            launched_program(&os(&["/bin/zsh", "-l"])),
            Some("/bin/zsh"),
            "a direct launch runs argv[0]"
        );
        assert_eq!(launched_program(&[]), None);
        assert_eq!(
            launched_program(&os(&["/app", super::super::EXEC_ARG, "short"])),
            None,
            "a truncated helper list names no program"
        );
    }

    #[test]
    fn the_heading_numbers_consoles_and_names_the_plant() {
        assert_eq!(heading("Console 1 · Console 1", "Application", "", false), "01  Application");
        assert_eq!(heading("Console 12", "API service", "", false), "12  API service");
        assert_eq!(heading("Console 3", "", "", false), "Console 3");
        assert_eq!(heading("Fixture", "alpha", "", false), "Fixture · alpha");
    }

    #[test]
    fn the_users_text_sits_between_the_number_and_the_project_name() {
        assert_eq!(heading("Console 1", "Application", "fix login", false), "01  fix login Application");
        assert_eq!(heading("alpha · Console 7", "alpha", "Überprüfung ✓", false), "07  Überprüfung ✓ alpha");
        assert_eq!(heading("Console 4", "", "notes", false), "04  notes");
        assert_eq!(heading("Fixture", "alpha", "mine", false), "mine · alpha");
        assert_eq!(heading("Fixture", "", "mine", false), "mine");
        // A project rename still shows: the name is always generated.
        assert_eq!(heading("Console 1", "Renamed", "fix login", false), "01  fix login Renamed");
    }

    #[test]
    fn a_plain_terminal_shows_no_number_and_no_project() {
        assert_eq!(heading("Console 2", "Terminal", "", true), "Terminal");
        assert_eq!(heading("Console 9", "Terminal", "build box", true), "build box");
        assert_eq!(editable_parts("Console 2", "Terminal", true), (String::new(), String::new()));
    }

    #[test]
    fn the_editor_wraps_the_generated_parts() {
        assert_eq!(
            editable_parts("alpha · Console 3", "alpha", false),
            ("03  ".to_owned(), "alpha".to_owned())
        );
        assert_eq!(editable_parts("Console 5", "", false), ("05  ".to_owned(), String::new()));
    }

    #[test]
    fn the_editor_pill_stays_inside_the_text_area() {
        for width in 160..=900 {
            let text = layout(width, 80).text;
            let pill = editor_pill(width, 80, 30, 60);
            assert!(pill.x >= text.x && pill.w >= 48, "width {width}");
            if text.w >= 30 + 60 + EDITOR_GAP + 48 {
                assert!(pill.x + pill.w + EDITOR_GAP + 60 <= text.x + text.w, "width {width}");
            }
            let input = editor_input(pill);
            assert!(input.x > pill.x && input.y > pill.y && input.h > 0);
            assert!(pill.y + pill.h <= bar_height() + CARD_INSET + 1);
        }
    }
}
