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

/// Height of the filled header bar inside a console frame.
///
/// The reference header is 45 px; 42 keeps the smallest pane within the layout's
/// minimum-size rules.
pub(super) const HEADER_BAR_HEIGHT: i32 = 42;
/// A pane is a rounded card drawn inside its frame: frames abut (the tile that
/// divides them needs it), so each card keeps this margin on every side and two
/// neighbours are twice this far apart, the reference's 10 px gutter.
pub(super) const CARD_INSET: i32 = 5;
/// Radius of a card's corners.
const CARD_RADIUS: i32 = 6;
/// Gap between the header bar and the terminal viewport.
const HEADER_GAP: i32 = 8;
/// Distance from the top of a console frame to the terminal viewport.
pub(crate) const VIEWPORT_TOP: i32 = CARD_INSET + 1 + HEADER_BAR_HEIGHT + HEADER_GAP;
/// Horizontal inset of the terminal viewport inside its frame (each side): the
/// card margin, its border and the reference's text inset.
pub(crate) const VIEWPORT_INSET_X: i32 = CARD_INSET + 1 + 12;
/// Space left below the terminal viewport inside its frame.
pub(crate) const VIEWPORT_BOTTOM: i32 = CARD_INSET + 1 + 8;

/// Edge of a square icon button, and of the icon drawn in it.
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
/// The narrowest title the layout keeps before it truncates the status text.
const TITLE_MIN: i32 = 56;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum HeaderButton {
    More,
    Split,
    Zoom,
    Close,
}

impl HeaderButton {
    /// Left to right, as drawn.
    pub(super) const ORDER: [HeaderButton; 4] = [
        HeaderButton::More,
        HeaderButton::Split,
        HeaderButton::Zoom,
        HeaderButton::Close,
    ];

    pub(super) fn icon(self) -> Icon {
        match self {
            HeaderButton::More => Icon::More,
            HeaderButton::Split => Icon::Split,
            HeaderButton::Zoom => Icon::Zoom,
            HeaderButton::Close => Icon::Close,
        }
    }

    /// The tooltip text, in the form `Tooltip::enter_area` takes.
    pub(super) fn tooltip(self) -> &'static std::ffi::CStr {
        match self {
            HeaderButton::More => c"More console actions",
            HeaderButton::Split => c"Split this console",
            HeaderButton::Zoom => c"Zoom this console (Ctrl+Shift+Z)",
            HeaderButton::Close => c"Close this console (Ctrl+Shift+W)",
        }
    }

    /// The accessible-style name, also the tooltip.
    pub(super) fn name(self) -> &'static str {
        match self {
            HeaderButton::More => "More console actions",
            HeaderButton::Split => "Split this console",
            HeaderButton::Zoom => "Zoom this console (Ctrl+Shift+Z)",
            HeaderButton::Close => "Close this console (Ctrl+Shift+W)",
        }
    }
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
    let buttons_wanted: Vec<HeaderButton> = HeaderButton::ORDER
        .into_iter()
        .filter(|button| !(zoom_in_menu && *button == HeaderButton::Zoom))
        .collect();
    let y = CARD_INSET + (HEADER_BAR_HEIGHT - BUTTON) / 2 + 1;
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
                h: BUTTON,
            },
        ));
        x += BUTTON + BUTTON_GAP;
    }
    let buttons_left = width - CARD_INSET - 1 - RIGHT_PAD - total;
    let harness = (harness_text > 0 && width >= LABEL_MIN_WIDTH).then(|| Rect {
        x: buttons_left - LABEL_GAP - harness_text,
        y: CARD_INSET + 1,
        w: harness_text,
        h: HEADER_BAR_HEIGHT,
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
            h: HEADER_BAR_HEIGHT,
        },
        zoom_in_menu,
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
    pub(super) input: bool,
    /// Buttons are drawn only on live console panes, not on placeholders.
    pub(super) buttons: bool,
    pub(super) hover: Option<HeaderButton>,
    pub(super) pressed: Option<HeaderButton>,
}

/// `Console 3` becomes `03`; anything else is shown as is.
fn heading(title: &str, project: &str) -> String {
    let title = title
        .rsplit_once(" · ")
        .and_then(|(_, suffix)| suffix.starts_with("Console ").then_some(suffix))
        .unwrap_or(title);
    let number = title
        .strip_prefix("Console ")
        .and_then(|rest| rest.trim().parse::<u32>().ok());
    match (number, project.is_empty()) {
        (Some(number), false) => format!("{number:02}  {project}"),
        // A title that already names the project is not followed by it again.
        (None, false) if title == project || title.contains(project) => title.to_owned(),
        (None, false) => format!("{title} · {project}"),
        (_, true) => title.to_owned(),
    }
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

pub(super) fn draw_console_header(bounds: Bounds, view: &HeaderView) {
    let Bounds { x, y, w, h } = bounds;
    let t = tokens();
    // The gutter between cards is the window surface.
    draw::set_draw_color(colour(t.window));
    draw::draw_rectf(x, y, w, h);
    // The card: the frame inset by the gutter, rounded.
    let (cx, cy, cw, ch) = (x + CARD_INSET, y + CARD_INSET, w - 2 * CARD_INSET, h - 2 * CARD_INSET);
    // The terminal body is the terminal palette's background, not an interface
    // colour: the two are separate settings, so a light interface can carry a dark
    // terminal. Default-background cells are not repainted by the grid, so this
    // fill is what the console shows behind its text.
    draw::set_draw_color(colour(crate::terminal_palette::current().background));
    draw::draw_rounded_rectf(cx, cy, cw, ch, CARD_RADIUS);
    draw::set_draw_color(colour(if view.selected {
        t.pane_header_active
    } else {
        t.pane_header
    }));
    draw::draw_rounded_rectf(cx + 1, cy + 1, (cw - 2).max(0), HEADER_BAR_HEIGHT, CARD_RADIUS - 1);
    draw::draw_rectf(cx + 1, cy + 1 + HEADER_BAR_HEIGHT / 2, (cw - 2).max(0), HEADER_BAR_HEIGHT / 2);
    draw::set_draw_color(colour(if view.selected {
        t.accent_border
    } else {
        t.border
    }));
    draw::draw_line(
        cx + 1,
        cy + 1 + HEADER_BAR_HEIGHT,
        cx + cw - 2,
        cy + 1 + HEADER_BAR_HEIGHT,
    );
    // One frame: a 2 px accent outline on the pane that is active or has the
    // keyboard, a 1 px border on the others.
    if view.input || view.selected {
        draw::set_draw_color(theme::Role::Focus.color());
        draw::draw_rounded_rect(cx, cy, cw, ch, CARD_RADIUS);
        draw::draw_rounded_rect(cx + 1, cy + 1, cw - 2, ch - 2, CARD_RADIUS - 1);
    } else {
        draw::set_draw_color(theme::Role::Border.color());
        draw::draw_rounded_rect(cx, cy, cw, ch, CARD_RADIUS);
    }

    let harness_width = measure_harness(view.harness);
    let layout = layout(w, harness_width);
    let middle = cy + 1 + HEADER_BAR_HEIGHT / 2;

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

    // Title, then status, in the text area.
    let heading = heading(view.title, view.project);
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
    if view.buttons {
        for (button, rect) in &layout.buttons {
            let hovered = view.hover == Some(*button);
            let pressed = view.pressed == Some(*button) && hovered;
            if pressed || hovered {
                draw::set_draw_color(colour(match (pressed, view.selected) {
                    (true, _) => t.accent_border,
                    (false, true) => t.accent_fill,
                    (false, false) => t.row_selected,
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
        frame.y() + VIEWPORT_TOP,
        frame.w() - 2 * VIEWPORT_INSET_X,
        frame.h() - VIEWPORT_TOP - VIEWPORT_BOTTOM,
        text.cell_width(),
        text.cell_height(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewport_offsets_are_derived_from_the_header_constants() {
        assert_eq!(VIEWPORT_TOP, CARD_INSET + 1 + HEADER_BAR_HEIGHT + HEADER_GAP);
        assert_eq!(VIEWPORT_INSET_X, CARD_INSET + 1 + 12);
    }

    #[test]
    fn a_wide_header_keeps_label_and_all_four_buttons_without_overlap() {
        let layout = layout(820, 80);
        assert_eq!(layout.buttons.len(), 4);
        assert!(!layout.zoom_in_menu);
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
        let narrow = layout(260, 80);
        assert!(narrow.harness.is_none(), "label is dropped below 280");
        assert_eq!(narrow.buttons.len(), 4, "zoom is still a button at 260");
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
        assert_eq!(layout.button_at(first.x + 1, HEADER_BAR_HEIGHT + 2), None);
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
        assert_eq!(heading("Console 1 · Console 1", "Application"), "01  Application");
        assert_eq!(heading("Console 12", "API service"), "12  API service");
        assert_eq!(heading("Console 3", ""), "Console 3");
        assert_eq!(heading("Fixture", "alpha"), "Fixture · alpha");
    }
}
