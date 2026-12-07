//! Pane header drawing and the geometry that depends on it.
//!
//! Moved out of `dynamic_panes.rs` without behaviour change so that the header
//! and the terminal viewport offset it implies can change in one place.
use super::*;

/// Height of the filled header bar inside a console frame.
pub(super) const HEADER_BAR_HEIGHT: i32 = 24;
/// Distance from the top of a console frame to the terminal viewport.
pub(super) const VIEWPORT_TOP: i32 = 28;
/// Horizontal inset of the terminal viewport inside its frame (each side).
pub(super) const VIEWPORT_INSET_X: i32 = 6;
/// Space left below the terminal viewport inside its frame.
pub(super) const VIEWPORT_BOTTOM: i32 = 4;

pub(super) fn draw_console_header(
    bounds: Bounds,
    title: &str,
    project: &str,
    status: &str,
    selected: bool,
    input: bool,
) {
    let Bounds { x, y, w, h } = bounds;
    draw::set_draw_color(theme::Role::TerminalBackground.color());
    draw::draw_rectf(x, y, w, h);
    draw::set_draw_color(
        if selected {
            theme::Role::Accent
        } else {
            theme::Role::Header
        }
        .color(),
    );
    draw::draw_rectf(x + 1, y + 1, (w - 2).max(0), HEADER_BAR_HEIGHT);
    if selected {
        draw::set_draw_color(theme::Role::Focus.color());
        draw::draw_rectf(x + 1, y + 1, 3, HEADER_BAR_HEIGHT);
    }
    draw::set_draw_color(
        if input {
            theme::Role::Focus
        } else {
            theme::Role::Border
        }
        .color(),
    );
    draw::draw_rect(x, y, w, h);
    if input && w > 2 && h > 2 {
        // Two-tone ring: the outer line is the interface focus colour, the inner
        // line contrasts with the terminal background, so the ring reads on a dark
        // or a light terminal under either interface theme.
        draw::set_draw_color(theme::color(theme::focus_ring_inner(
            crate::terminal_palette::current().background,
        )));
        draw::draw_rect(x + 1, y + 1, w - 2, h - 2);
    }
    let title = title
        .rsplit_once(" · ")
        .and_then(|(_, suffix)| suffix.starts_with("Console ").then_some(suffix))
        .unwrap_or(title);
    let heading = if project.is_empty() {
        title.to_owned()
    } else {
        format!("{title} · {project}")
    };
    let available = (w - 18).max(0);
    let status_width = if status.is_empty() {
        0
    } else {
        draw::set_font(theme::UI_FONT, 12);
        draw::measure(status, false)
            .0
            .min(available.saturating_sub(40).max(0))
    };
    if status_width > 0 {
        draw::set_draw_color(theme::Role::Muted.color());
        let visible =
            reader::fit_heading(status, status_width, |value| draw::measure(value, false).0);
        draw::draw_text2(
            &visible,
            x + w - status_width - 9,
            y + 2,
            status_width,
            20,
            Align::Right | Align::Inside | Align::Clip,
        );
    }
    draw::set_draw_color(theme::Role::Text.color());
    draw::set_font(
        if selected {
            theme::UI_BOLD_FONT
        } else {
            theme::UI_FONT
        },
        12,
    );
    let heading_width = (available - status_width - if status_width > 0 { 8 } else { 0 }).max(0);
    let visible = reader::fit_heading(&heading, heading_width, |value| {
        draw::measure(value, false).0
    });
    draw::draw_text2(
        &visible,
        x + 9,
        y + 2,
        heading_width,
        20,
        Align::Left | Align::Inside | Align::Clip,
    );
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
