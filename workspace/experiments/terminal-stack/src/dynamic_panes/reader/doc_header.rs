//! The document inspector's header, as in the reference: a small-caps title with
//! copy-path and collapse buttons, the source line (plant / console) with its
//! caption, the open-document chip and the plant-relative path.
//!
//! One custom-drawn widget with its own hit testing; it never takes keyboard
//! focus. It draws from the interface tokens at draw time. It performs no
//! action itself: a click calls a link installed by the reader.
use crate::icons::{self, Icon};
use crate::theme;
use crate::theme::tokens::tokens;
use fltk::{
    app, draw,
    enums::{Align, Color, Event},
    prelude::*,
    widget::Widget,
};
use std::{cell::RefCell, rc::Rc};

const PAD: i32 = 6;
const BUTTON: i32 = 28;
const ICON: i32 = 16;
const STATUS_FONT: i32 = 14;

/// The header's row heights. The compact set is used when the panel is short (a
/// small window): one source line instead of two, a one-line path and a smaller
/// title, so the document text keeps its room.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Metrics {
    title_row: i32,
    source_block: i32,
    chip_block: i32,
    path_block: i32,
    title_line: i32,
    status_line: i32,
    title_font: i32,
    two_line_source: bool,
}

pub(super) const fn metrics(compact: bool) -> Metrics {
    if compact {
        Metrics {
            title_row: 36,
            source_block: 34,
            chip_block: 44,
            path_block: 22,
            title_line: 34,
            status_line: 20,
            title_font: 20,
            two_line_source: false,
        }
    } else {
        Metrics {
            title_row: 51,
            source_block: 62,
            chip_block: 48,
            path_block: 44,
            title_line: 44,
            status_line: 28,
            title_font: 26,
            two_line_source: true,
        }
    }
}

/// The identifier chip never grows past this width (a very wide inspector).
const MAX_CHIP_WIDTH: i32 = 640;

/// The panel is "short" below this height, and the header compacts.
pub(super) const COMPACT_BELOW: i32 = 640;

/// Height of the header with and without an open document (full size, no title).
pub(super) const HEIGHT_WITH_DOCUMENT: i32 = 51 + 62 + 48 + 44;
pub(super) const HEIGHT_EMPTY: i32 = 51;
/// The empty state's icon and two lines, under the title row.
const EMPTY_HINT_BLOCK: i32 = 104;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Hit {
    Copy,
    Collapse,
    CloseDocument,
    /// Missing reference only: re-read the project's records.
    Refresh,
    /// Missing reference only: browse the plant's records.
    Browse,
    /// Open the document's file with the system's default program (found
    /// reference only; it takes the slot Browse has for a missing one).
    OpenExternal,
}

impl Hit {
    fn tooltip(self) -> &'static std::ffi::CStr {
        match self {
            Hit::Copy => c"Copy the plant-relative path",
            Hit::Collapse => c"Close the document inspector (Esc). The document stays open.",
            Hit::CloseDocument => c"Close this document",
            Hit::Refresh => c"Refresh the project records and look again",
            Hit::Browse => c"Browse this plant's records",
            Hit::OpenExternal => c"Open this file with the default program",
        }
    }
}

/// What the empty state tells the user to do (design leaf Part 3, right bar).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Hint {
    /// A console is shown: a reference in it opens a document here.
    Reference,
    /// No console is shown (a new or emptied workspace, or every console
    /// minimized): there is nothing to click yet.
    OpenConsole,
}

impl Hint {
    fn text(self) -> &'static str {
        match self {
            Self::Reference => "Click a SPEC or ADR reference in a terminal to read it here.",
            Self::OpenConsole => "Open a console to read its project's documents here.",
        }
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct State {
    /// "Plant / Console 01", "Plant / sidebar" or "Plant / Console closed".
    pub(super) source: String,
    pub(super) caption: String,
    /// The identifier chip ("SPEC-0012"); `None` when no document is open.
    pub(super) chip: Option<String>,
    /// The plant-relative path of the open document.
    pub(super) path: Option<String>,
    /// The reference did not resolve to a document: the chip is a warning and
    /// there is no path to copy.
    pub(super) missing: bool,
    /// No document is open: the header carries this empty-state hint.
    pub(super) hint: Option<Hint>,
    /// The source console has closed (the line is drawn as a notice).
    pub(super) console_closed: bool,
    /// The large document title (frontmatter title, else first heading, else
    /// the file name); drawn only with an open document.
    pub(super) title: Option<String>,
    /// How many lines the title takes (1 or 2), measured by the reader for the
    /// header's width; a title too long for one line wraps before it is cut.
    pub(super) title_lines: i32,
    /// `ID · Status` under the title, when the document declares a status.
    pub(super) status_line: Option<String>,
    /// The panel is short: the compact metrics apply.
    pub(super) compact: bool,
    hover: Option<Hit>,
    pressed: Option<Hit>,
}

impl State {
    pub(super) fn height(&self) -> i32 {
        let m = metrics(self.compact);
        if self.chip.is_some() {
            m.title_row + m.source_block + m.chip_block + m.path_block + self.title_block()
        } else if self.hint.is_some() {
            m.title_row + EMPTY_HINT_BLOCK
        } else {
            m.title_row
        }
    }

    fn title_block(&self) -> i32 {
        let m = metrics(self.compact);
        let lines = self.title_lines.clamp(1, 2);
        // The second line is a little tighter than the first.
        let title = m.title_line + (lines - 1) * (m.title_line - 8);
        match (&self.title, &self.status_line) {
            (Some(_), Some(_)) => title + m.status_line,
            (Some(_), None) => title,
            _ => 0,
        }
    }
}

/// The title's lines in `room` pixels: one when it fits, else a first line that
/// breaks after the last word that fits and a second that takes the rest and
/// ends in an ellipsis only when the rest does not fit either.
pub(super) fn wrap_title(
    title: &str,
    room: i32,
    measure: &dyn Fn(&str) -> i32,
) -> Vec<String> {
    if measure(title) <= room {
        return vec![title.to_owned()];
    }
    let breaks: Vec<usize> = title.match_indices(' ').map(|(index, _)| index).collect();
    let first_end = breaks
        .iter()
        .rev()
        .copied()
        .find(|&index| index > 0 && measure(&title[..index]) <= room);
    let (first, rest) = match first_end {
        Some(index) => (title[..index].to_owned(), title[index + 1..].trim_start()),
        None => {
            let line = super::fit_heading(title, room, measure);
            return vec![line];
        }
    };
    vec![first, super::fit_heading(rest, room, measure)]
}

/// How many lines `title` takes in a header `width` wide.
pub(super) fn title_line_count(title: &str, width: i32, compact: bool) -> i32 {
    if compact {
        return 1;
    }
    draw::set_font(theme::fonts::chrome_bold_font(), metrics(false).title_font);
    let lines = wrap_title(title, width - PAD * 2 - 4, &|text| draw::measure(text, false).0);
    lines.len() as i32
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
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

pub(super) struct Layout {
    pub(super) copy: Rect,
    /// Left of `copy`; drawn and hit only for a missing reference.
    pub(super) browse: Rect,
    pub(super) collapse: Rect,
    pub(super) chip: Option<Rect>,
    pub(super) chip_close: Option<Rect>,
}

pub(super) fn layout(width: i32, has_document: bool, compact: bool) -> Layout {
    let m = metrics(compact);
    let top = (m.title_row - BUTTON) / 2;
    let collapse = Rect {
        x: width - PAD + 4 - BUTTON,
        y: top,
        w: BUTTON,
        h: BUTTON,
    };
    let copy = Rect {
        x: collapse.x - 4 - BUTTON,
        y: top,
        w: BUTTON,
        h: BUTTON,
    };
    let browse = Rect {
        x: copy.x - 4 - BUTTON,
        ..copy
    };
    let (chip, chip_close) = if has_document {
        let y = m.title_row + m.source_block + if compact { 4 } else { 6 };
        // The chip fills a normal panel but stops growing on a very wide one.
        let chip = Rect {
            x: 10,
            y,
            w: (width - 20).clamp(0, MAX_CHIP_WIDTH),
            h: 36,
        };
        let close = Rect {
            x: chip.x + chip.w - 34,
            y,
            w: 34,
            h: 36,
        };
        (Some(chip), Some(close))
    } else {
        (None, None)
    };
    Layout {
        copy,
        browse,
        collapse,
        chip,
        chip_close,
    }
}

impl Layout {
    pub(super) fn hit(&self, x: i32, y: i32) -> Option<Hit> {
        if self.copy.contains(x, y) {
            Some(Hit::Copy)
        } else if self.browse.contains(x, y) {
            Some(Hit::Browse)
        } else if self.collapse.contains(x, y) {
            Some(Hit::Collapse)
        } else if self.chip_close.is_some_and(|rect| rect.contains(x, y)) {
            Some(Hit::CloseDocument)
        } else {
            None
        }
    }

    fn rect(&self, hit: Hit) -> Option<Rect> {
        match hit {
            Hit::Copy | Hit::Refresh => Some(self.copy),
            Hit::Browse | Hit::OpenExternal => Some(self.browse),
            Hit::Collapse => Some(self.collapse),
            Hit::CloseDocument => self.chip_close,
        }
    }
}

pub(super) struct Links {
    pub(super) activate: Box<dyn FnMut(Hit)>,
}

pub(super) struct DocHeader {
    pub(super) widget: Widget,
    pub(super) state: Rc<RefCell<State>>,
    pub(super) links: Rc<RefCell<Links>>,
}

/// `base` moved `amount` of the way to `over`.
fn mix(base: theme::Rgb, over: theme::Rgb, amount: f32) -> theme::Rgb {
    let blend = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * amount).round() as u8;
    (blend(base.0, over.0), blend(base.1, over.1), blend(base.2, over.2))
}

fn colour(rgb: theme::Rgb) -> Color {
    theme::color(rgb)
}

impl DocHeader {
    pub(super) fn new() -> Self {
        let state = Rc::new(RefCell::new(State::default()));
        let links = Rc::new(RefCell::new(Links {
            activate: Box::new(|_| {}),
        }));
        let mut widget = Widget::default();
        let draw_state = state.clone();
        widget.draw(move |widget| paint(widget, &draw_state.borrow()));
        let handle_state = state.clone();
        let handle_links = links.clone();
        widget
            .handle(move |widget, event| handle_event(widget, &handle_state, &handle_links, event));
        Self {
            widget,
            state,
            links,
        }
    }

    /// Update the drawn text; returns whether the header's height changed so
    /// the caller can re-lay out the panel.
    pub(super) fn set(&mut self, update: impl FnOnce(&mut State)) -> bool {
        let before = self.state.borrow().clone();
        update(&mut self.state.borrow_mut());
        let after = self.state.borrow().clone();
        if after != before {
            self.widget.redraw();
        }
        after.height() != before.height()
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
        let hit = layout(widget.w(), state.chip.is_some(), state.compact).hit(x, y);
        // A missing reference trades Copy for Refresh and adds Browse; with a
        // document found there is no Browse button.
        match hit {
            Some(Hit::Copy) if state.missing => Some(Hit::Refresh),
            Some(Hit::Browse) if !state.missing => (state.chip.is_some() && state.path.is_some()).then_some(Hit::OpenExternal),
            other => other,
        }
    };
    match event {
        Event::Enter | Event::Move | Event::Drag => {
            let next = hit_at(widget, &state.borrow());
            let rect = next.and_then(|hit| {
                {
                    let state = state.borrow();
                    layout(widget.w(), state.chip.is_some(), state.compact)
                }
                .rect(hit)
            });
            // The borrow ends before FLTK is called: `Tooltip::enter_area` and
            // `redraw` can dispatch events straight back into this handler.
            let changed = {
                let mut state = state.borrow_mut();
                let changed = state.hover != next;
                state.hover = next;
                changed
            };
            if changed {
                widget.redraw();
                if let (Some(hit), Some(rect)) = (next, rect) {
                    fltk::misc::Tooltip::enter_area(
                        widget,
                        rect.x,
                        rect.y,
                        rect.w,
                        rect.h,
                        hit.tooltip(),
                    );
                }
            }
            true
        }
        Event::Leave => {
            let changed = {
                let mut state = state.borrow_mut();
                state.hover.take().is_some() | state.pressed.take().is_some()
            };
            if changed {
                widget.redraw();
            }
            true
        }
        // Consume the press so it does not fall through; never take keyboard
        // focus (`Event::Focus` is left unhandled).
        Event::Push => {
            let next = hit_at(widget, &state.borrow());
            state.borrow_mut().pressed = next;
            widget.redraw();
            true
        }
        Event::Released => {
            let released = hit_at(widget, &state.borrow());
            let pressed = state.borrow_mut().pressed.take();
            widget.redraw();
            if let (Some(pressed), Some(released)) = (pressed, released) {
                if pressed == released {
                    (links.borrow_mut().activate)(pressed);
                }
            }
            true
        }
        _ => false,
    }
}

fn paint(widget: &Widget, state: &State) {
    let t = tokens();
    let (x0, y0, w, h) = (widget.x(), widget.y(), widget.w(), widget.h());
    let m = metrics(state.compact);
    let lay = layout(w, state.chip.is_some(), state.compact);
    draw::push_clip(x0, y0, w, h);
    draw::set_draw_color(colour(t.sidebar));
    draw::draw_rectf(x0, y0, w, h);

    // Title row: small caps, letter-spaced.
    draw::set_draw_color(colour(t.muted));
    draw::set_font(theme::fonts::chrome_bold_font(), 11);
    let mut cx = x0 + PAD;
    for glyph in "DOCUMENT INSPECTOR".chars() {
        let s = glyph.to_string();
        let advance = draw::measure(&s, false).0;
        draw::draw_text2(&s, cx, y0, advance + 4, m.title_row, Align::Left);
        cx += advance + 1;
    }
    for (hit, rect, icon) in [
        (if state.missing { Hit::Browse } else { Hit::OpenExternal }, lay.browse, if state.missing { Icon::Folder } else { Icon::External }),
        (if state.missing { Hit::Refresh } else { Hit::Copy }, lay.copy, if state.missing { Icon::Refresh } else { Icon::Copy }),
        (Hit::Collapse, lay.collapse, Icon::InspectorToggle),
    ] {
        // Nothing to copy until a document is open, and a missing reference
        // has no path: it offers Refresh and Browse instead.
        if hit == Hit::Copy && state.chip.is_none() {
            continue;
        }
        // Nothing to open until a document with a file is shown.
        if hit == Hit::OpenExternal && (state.chip.is_none() || state.path.is_none()) {
            continue;
        }
        let hovered = state.hover == Some(hit);
        let pressed = state.pressed == Some(hit);
        let (rx, ry) = (x0 + rect.x, y0 + rect.y);
        // Both are plain icon buttons; the × is always outlined so that the way
        // to dismiss the inspector is visible without hovering.
        if hovered || pressed {
            draw::set_draw_color(colour(t.hover_fill));
            draw::draw_rounded_rectf(rx, ry, rect.w, rect.h, 5);
            draw::set_draw_color(colour(if hovered { t.border_input } else { t.border }));
            draw::draw_rounded_rect(rx, ry, rect.w, rect.h, 5);
        }
        let ink = if hovered {
            t.text_strong
        } else {
            t.muted
        };
        icons::draw_in(icon, rx, ry, rect.w, rect.h, ICON, ink);
    }
    draw::set_draw_color(colour(t.border));
    draw::draw_line(x0, y0 + m.title_row - 1, x0 + w, y0 + m.title_row - 1);

    if let (Some(hint), None) = (state.hint, &state.chip) {
        let top = y0 + m.title_row + 18;
        icons::draw_in(Icon::Document, x0 + PAD - 4, top, 32, 32, 24, t.muted);
        draw::set_draw_color(colour(t.text_strong));
        draw::set_font(theme::fonts::chrome_bold_font(), 14);
        draw::draw_text2(
            "No document open",
            x0 + PAD + 36,
            top,
            w - PAD * 2 - 36,
            32,
            Align::Left | Align::Inside | Align::Clip,
        );
        draw::set_draw_color(colour(t.muted));
        draw::set_font(theme::fonts::chrome_font(), 13);
        draw::draw_text2(
            hint.text(),
            x0 + PAD,
            top + 38,
            w - PAD * 2,
            34,
            Align::Left | Align::Top | Align::Wrap | Align::Clip,
        );
    }

    if let Some(chip) = &state.chip {
        // Source line: terminal icon, "Plant / Console 01", caption below.
        let sy = y0 + m.title_row;
        let ink = if state.console_closed {
            t.warning
        } else {
            t.link
        };
        let lift = if m.two_line_source { 0 } else { 3 };
        icons::draw_in(
            if state.console_closed {
                Icon::Warning
            } else {
                Icon::Terminal
            },
            x0 + PAD - 4,
            sy + 8 - lift,
            24,
            24,
            ICON,
            ink,
        );
        draw::set_draw_color(colour(ink));
        draw::set_font(theme::fonts::chrome_bold_font(), 14);
        draw::draw_text2(
            &state.source,
            x0 + PAD + 26,
            sy + 6 - lift,
            w - PAD * 2 - 26,
            24,
            Align::Left | Align::Inside | Align::Clip,
        );
        // The caption (where the document was resolved from) has no room in the
        // compact header; the tooltip-free source line already names the console.
        if m.two_line_source {
            draw::set_draw_color(colour(t.muted));
            draw::set_font(theme::fonts::chrome_font(), 12);
            draw::draw_text2(
                &state.caption,
                x0 + PAD + 26,
                sy + 32,
                w - PAD * 2 - 26,
                20,
                Align::Left | Align::Inside | Align::Clip,
            );
        }
        draw::set_draw_color(colour(t.border));
        draw::draw_line(x0, sy + m.source_block - 1, x0 + w, sy + m.source_block - 1);

        // The open-document chip.
        if let (Some(rect), Some(close)) = (lay.chip, lay.chip_close) {
            let (rx, ry) = (x0 + rect.x, y0 + rect.y);
            // A reference that found nothing is a warning chip, not the accent.
            let (fill, border, mark) = if state.missing {
                (mix(t.sidebar, t.warning, 0.14), mix(t.sidebar, t.warning, 0.55), t.warning)
            } else {
                (t.accent_fill, t.accent_border, t.link)
            };
            draw::set_draw_color(colour(fill));
            draw::draw_rounded_rectf(rx, ry, rect.w, rect.h, 6);
            draw::set_draw_color(colour(border));
            draw::draw_rounded_rect(rx, ry, rect.w, rect.h, 6);
            icons::draw_in(
                if state.missing { Icon::Warning } else { Icon::Document },
                rx + 4,
                ry,
                28,
                rect.h,
                ICON,
                mark,
            );
            draw::set_draw_color(colour(t.text_strong));
            draw::set_font(theme::fonts::chrome_bold_font(), 14);
            // A name that does not fit ends in an ellipsis, never half a letter.
            let room = rect.w - 36 - 40;
            let chip_text = super::fit_heading(chip, room - 2, |text| {
                draw::measure(text, false).0
            });
            draw::draw_text2(
                &chip_text,
                rx + 36,
                ry,
                room,
                rect.h,
                Align::Left | Align::Inside | Align::Clip,
            );
            let hovered = state.hover == Some(Hit::CloseDocument);
            if hovered || state.pressed == Some(Hit::CloseDocument) {
                draw::set_draw_color(colour(t.hover_fill));
                draw::draw_rounded_rectf(
                    x0 + close.x + 2,
                    y0 + close.y + 4,
                    close.w - 4,
                    close.h - 8,
                    4,
                );
            }
            icons::draw_in(
                Icon::Close,
                x0 + close.x,
                y0 + close.y,
                close.w,
                close.h,
                14,
                if hovered { t.text } else { t.muted },
            );
        }

        // The document title, large, with its `ID · Status` line below.
        if let Some(title) = &state.title {
            let ty = y0 + m.title_row + m.source_block + m.chip_block + m.path_block;
            draw::set_draw_color(colour(t.text_strong));
            draw::set_font(theme::fonts::chrome_bold_font(), m.title_font);
            let lines = if state.compact {
                vec![super::fit_heading(title, w - PAD * 2 - 4, |text| draw::measure(text, false).0)]
            } else {
                wrap_title(title, w - PAD * 2 - 4, &|text| draw::measure(text, false).0)
            };
            for (index, line) in lines.iter().enumerate() {
                draw::draw_text2(
                    line,
                    x0 + PAD,
                    ty + index as i32 * (m.title_line - 8),
                    w - PAD * 2,
                    m.title_line,
                    Align::Left | Align::Inside | Align::Clip,
                );
            }
            let ty = ty + (lines.len() as i32 - 1) * (m.title_line - 8);
            if let Some(line) = &state.status_line {
                // The accent green in both themes (the link token is a pale tint
                // in the dark one and reads as grey there).
                draw::set_draw_color(colour(t.accent_bright));
                draw::set_font(theme::fonts::chrome_font(), STATUS_FONT);
                let line = super::fit_heading(line, w - PAD * 2 - 4, |text| {
                    draw::measure(text, false).0
                });
                draw::draw_text2(
                    &line,
                    x0 + PAD,
                    ty + m.title_line - if state.compact { 3 } else { 6 },
                    w - PAD * 2,
                    m.status_line,
                    Align::Left | Align::Inside | Align::Clip,
                );
            }
        }

        // The plant-relative path, small and monospaced, wrapping.
        if let Some(path) = &state.path {
            draw::set_draw_color(colour(t.muted));
            draw::set_font(fltk::enums::Font::Courier, 12);
            let room = w - PAD * 2 - 4;
            let mono_fits = |text: &str| {
                draw::set_font(fltk::enums::Font::Courier, 12);
                draw::measure(text, false).0 <= room
            };
            // One line when it fits. Otherwise the first line breaks after the
            // last folder separator that fits and the second keeps the file name,
            // dropping the middle of a path too long even for two lines.
            let lines: Vec<String> = if mono_fits(path) {
                vec![path.clone()]
            } else {
                let split = path
                    .match_indices('/')
                    .map(|(index, _)| index + 1)
                    .filter(|&end| end < path.len() && mono_fits(&path[..end]))
                    .last();
                match split.filter(|_| !state.compact) {
                    Some(end) => vec![
                        path[..end].to_owned(),
                        crate::dynamic_panes::sidebar::ellipsise_middle(&path[end..], &mono_fits),
                    ],
                    None => vec![crate::dynamic_panes::sidebar::ellipsise_middle(path, &mono_fits)],
                }
            };
            draw::set_font(fltk::enums::Font::Courier, 12);
            for (index, line) in lines.iter().enumerate() {
                draw::draw_text2(
                    line,
                    x0 + PAD,
                    y0 + m.title_row + m.source_block + m.chip_block + index as i32 * 16,
                    w - PAD * 2,
                    16,
                    Align::Left | Align::Top | Align::Inside | Align::Clip,
                );
            }
        }
    }
    draw::pop_clip();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_reference_has_a_browse_button_left_of_the_copy_slot() {
        let lay = layout(445, true, false);
        assert!(lay.browse.x + lay.browse.w <= lay.copy.x);
        assert_eq!(lay.browse.y, lay.copy.y);
        assert_eq!(lay.hit(lay.browse.x + 1, lay.browse.y + 1), Some(Hit::Browse));
        // The copy slot is Refresh when the reference is missing (resolved by the
        // event handler from the state), and both draw at their own rectangles.
        assert_eq!(lay.rect(Hit::Refresh), Some(lay.copy));
        assert_eq!(lay.rect(Hit::Browse), Some(lay.browse));
    }

    #[test]
    fn the_buttons_sit_inside_the_title_row_and_do_not_overlap() {
        for width in [320, 445, 900] {
            let lay = layout(width, false, false);
            for rect in [lay.copy, lay.collapse] {
                assert!(
                    rect.x >= 0 && rect.x + rect.w <= width,
                    "{rect:?} at {width}"
                );
                assert!(rect.y >= 0 && rect.y + rect.h <= metrics(false).title_row);
            }
            assert!(lay.copy.x + lay.copy.w <= lay.collapse.x);
            assert!(lay.chip.is_none() && lay.chip_close.is_none());
        }
    }

    #[test]
    fn the_chip_and_its_close_button_exist_only_with_a_document() {
        let lay = layout(445, true, false);
        let chip = lay.chip.expect("chip");
        let close = lay.chip_close.expect("close");
        assert!(close.x >= chip.x && close.x + close.w <= chip.x + chip.w);
        assert_eq!(lay.hit(close.x + 2, close.y + 2), Some(Hit::CloseDocument));
        assert_eq!(lay.hit(chip.x + 2, chip.y + 2), None);
        assert_eq!(lay.hit(lay.copy.x + 1, lay.copy.y + 1), Some(Hit::Copy));
        assert_eq!(
            lay.hit(lay.collapse.x + 1, lay.collapse.y + 1),
            Some(Hit::Collapse)
        );
    }

    #[test]
    fn the_header_is_taller_only_when_a_document_is_open() {
        let mut state = State::default();
        assert_eq!(state.height(), HEIGHT_EMPTY);
        state.chip = Some("SPEC-0012".into());
        assert_eq!(state.height(), HEIGHT_WITH_DOCUMENT);
        state.title = Some("Account settings".into());
        assert_eq!(
            state.height(),
            HEIGHT_WITH_DOCUMENT + metrics(false).title_line
        );
        state.status_line = Some("SPEC-0012 · Active".into());
        assert_eq!(
            state.height(),
            HEIGHT_WITH_DOCUMENT + metrics(false).title_line + metrics(false).status_line
        );
    }

    #[test]
    fn the_compact_header_is_shorter_and_keeps_its_parts_inside_it() {
        let full = State {
            chip: Some("SPEC-0012".into()),
            title: Some("Account settings".into()),
            status_line: Some("SPEC-0012 \u{b7} Active".into()),
            ..State::default()
        };
        let compact = State {
            compact: true,
            ..full.clone()
        };
        assert!(compact.height() < full.height() - 60);
        for width in [320, 445] {
            let lay = layout(width, true, true);
            let chip = lay.chip.expect("chip");
            let m = metrics(true);
            assert!(chip.y >= m.title_row + m.source_block);
            assert!(chip.y + chip.h <= m.title_row + m.source_block + m.chip_block);
            assert!(lay.copy.y + lay.copy.h <= m.title_row);
        }
    }
}
