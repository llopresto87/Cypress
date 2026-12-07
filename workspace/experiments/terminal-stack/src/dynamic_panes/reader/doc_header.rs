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

const PAD: i32 = 18;
const TITLE_ROW: i32 = 44;
const SOURCE_BLOCK: i32 = 62;
const CHIP_BLOCK: i32 = 48;
const PATH_BLOCK: i32 = 44;
const BUTTON: i32 = 28;
const ICON: i32 = 16;

/// Height of the header with and without an open document.
pub(super) const HEIGHT_WITH_DOCUMENT: i32 = TITLE_ROW + SOURCE_BLOCK + CHIP_BLOCK + PATH_BLOCK;
pub(super) const HEIGHT_EMPTY: i32 = TITLE_ROW;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Hit {
    Copy,
    Collapse,
    CloseDocument,
}

impl Hit {
    fn tooltip(self) -> &'static std::ffi::CStr {
        match self {
            Hit::Copy => c"Copy the plant-relative path",
            Hit::Collapse => c"Close the document inspector (Esc). The document stays open.",
            Hit::CloseDocument => c"Close this document",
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
    /// The source console has closed (the line is drawn as a notice).
    pub(super) console_closed: bool,
    hover: Option<Hit>,
    pressed: Option<Hit>,
}

impl State {
    pub(super) fn height(&self) -> i32 {
        if self.chip.is_some() {
            HEIGHT_WITH_DOCUMENT
        } else {
            HEIGHT_EMPTY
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
    fn contains(self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

pub(super) struct Layout {
    pub(super) copy: Rect,
    pub(super) collapse: Rect,
    pub(super) chip: Option<Rect>,
    pub(super) chip_close: Option<Rect>,
}

pub(super) fn layout(width: i32, has_document: bool) -> Layout {
    let top = (TITLE_ROW - BUTTON) / 2;
    let collapse = Rect { x: width - PAD + 4 - BUTTON, y: top, w: BUTTON, h: BUTTON };
    let copy = Rect { x: collapse.x - 4 - BUTTON, y: top, w: BUTTON, h: BUTTON };
    let (chip, chip_close) = if has_document {
        let y = TITLE_ROW + SOURCE_BLOCK + 6;
        let chip = Rect { x: 10, y, w: (width - 20).max(0), h: 36 };
        let close = Rect { x: chip.x + chip.w - 34, y, w: 34, h: 36 };
        (Some(chip), Some(close))
    } else {
        (None, None)
    };
    Layout { copy, collapse, chip, chip_close }
}

impl Layout {
    pub(super) fn hit(&self, x: i32, y: i32) -> Option<Hit> {
        if self.copy.contains(x, y) {
            Some(Hit::Copy)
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
            Hit::Copy => Some(self.copy),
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

fn colour(rgb: theme::Rgb) -> Color {
    theme::color(rgb)
}

impl DocHeader {
    pub(super) fn new() -> Self {
        let state = Rc::new(RefCell::new(State::default()));
        let links = Rc::new(RefCell::new(Links { activate: Box::new(|_| {}) }));
        let mut widget = Widget::default();
        let draw_state = state.clone();
        widget.draw(move |widget| paint(widget, &draw_state.borrow()));
        let handle_state = state.clone();
        let handle_links = links.clone();
        widget.handle(move |widget, event| handle_event(widget, &handle_state, &handle_links, event));
        Self { widget, state, links }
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
        layout(widget.w(), state.chip.is_some()).hit(x, y)
    };
    match event {
        Event::Enter | Event::Move | Event::Drag => {
            let next = hit_at(widget, &state.borrow());
            let rect = next.and_then(|hit| {
                layout(widget.w(), state.borrow().chip.is_some()).rect(hit)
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
                        widget, rect.x, rect.y, rect.w, rect.h, hit.tooltip(),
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
    let lay = layout(w, state.chip.is_some());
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
        draw::draw_text2(&s, cx, y0, advance + 4, TITLE_ROW, Align::Left);
        cx += advance + 1;
    }
    for (hit, rect, icon) in [
        (Hit::Copy, lay.copy, Icon::Copy),
        (Hit::Collapse, lay.collapse, Icon::Close),
    ] {
        let hovered = state.hover == Some(hit);
        let pressed = state.pressed == Some(hit);
        let (rx, ry) = (x0 + rect.x, y0 + rect.y);
        // Both are plain icon buttons; the × is always outlined so that the way
        // to dismiss the inspector is visible without hovering.
        if hit == Hit::Collapse || hovered || pressed {
            draw::set_draw_color(colour(t.pane_header));
            draw::draw_rounded_rectf(rx, ry, rect.w, rect.h, 5);
            draw::set_draw_color(colour(if hovered { t.border_input } else { t.border }));
            draw::draw_rounded_rect(rx, ry, rect.w, rect.h, 5);
        }
        let ink = if hovered { t.text_strong } else if hit == Hit::Collapse { t.text } else { t.muted };
        icons::draw_in(icon, rx, ry, rect.w, rect.h, ICON, ink);
    }
    draw::set_draw_color(colour(t.border));
    draw::draw_line(x0, y0 + TITLE_ROW - 1, x0 + w, y0 + TITLE_ROW - 1);

    if let Some(chip) = &state.chip {
        // Source line: terminal icon, "Plant / Console 01", caption below.
        let sy = y0 + TITLE_ROW;
        let ink = if state.console_closed { t.warning } else { t.link };
        icons::draw_in(
            if state.console_closed { Icon::Warning } else { Icon::Terminal },
            x0 + PAD - 4,
            sy + 8,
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
            sy + 6,
            w - PAD * 2 - 26,
            24,
            Align::Left | Align::Inside | Align::Clip,
        );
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
        draw::set_draw_color(colour(t.border));
        draw::draw_line(x0, sy + SOURCE_BLOCK - 1, x0 + w, sy + SOURCE_BLOCK - 1);

        // The open-document chip.
        if let (Some(rect), Some(close)) = (lay.chip, lay.chip_close) {
            let (rx, ry) = (x0 + rect.x, y0 + rect.y);
            draw::set_draw_color(colour(t.accent_fill));
            draw::draw_rounded_rectf(rx, ry, rect.w, rect.h, 6);
            draw::set_draw_color(colour(t.accent_border));
            draw::draw_rounded_rect(rx, ry, rect.w, rect.h, 6);
            icons::draw_in(Icon::Document, rx + 4, ry, 28, rect.h, ICON, t.link);
            draw::set_draw_color(colour(t.text_strong));
            draw::set_font(theme::fonts::chrome_bold_font(), 14);
            draw::draw_text2(
                chip,
                rx + 36,
                ry,
                rect.w - 36 - 40,
                rect.h,
                Align::Left | Align::Inside | Align::Clip,
            );
            let hovered = state.hover == Some(Hit::CloseDocument);
            if hovered || state.pressed == Some(Hit::CloseDocument) {
                draw::set_draw_color(colour(t.pane_header));
                draw::draw_rounded_rectf(x0 + close.x + 2, y0 + close.y + 4, close.w - 4, close.h - 8, 4);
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

        // The plant-relative path, small and monospaced, wrapping.
        if let Some(path) = &state.path {
            draw::set_draw_color(colour(t.muted));
            draw::set_font(fltk::enums::Font::Courier, 11);
            draw::draw_text2(
                path,
                x0 + PAD,
                y0 + TITLE_ROW + SOURCE_BLOCK + CHIP_BLOCK,
                w - PAD * 2,
                PATH_BLOCK,
                Align::Left | Align::Top | Align::Wrap | Align::Inside | Align::Clip,
            );
        }
    }
    draw::pop_clip();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_buttons_sit_inside_the_title_row_and_do_not_overlap() {
        for width in [320, 445, 900] {
            let lay = layout(width, false);
            for rect in [lay.copy, lay.collapse] {
                assert!(rect.x >= 0 && rect.x + rect.w <= width, "{rect:?} at {width}");
                assert!(rect.y >= 0 && rect.y + rect.h <= TITLE_ROW);
            }
            assert!(lay.copy.x + lay.copy.w <= lay.collapse.x);
            assert!(lay.chip.is_none() && lay.chip_close.is_none());
        }
    }

    #[test]
    fn the_chip_and_its_close_button_exist_only_with_a_document() {
        let lay = layout(445, true);
        let chip = lay.chip.expect("chip");
        let close = lay.chip_close.expect("close");
        assert!(close.x >= chip.x && close.x + close.w <= chip.x + chip.w);
        assert_eq!(lay.hit(close.x + 2, close.y + 2), Some(Hit::CloseDocument));
        assert_eq!(lay.hit(chip.x + 2, chip.y + 2), None);
        assert_eq!(lay.hit(lay.copy.x + 1, lay.copy.y + 1), Some(Hit::Copy));
        assert_eq!(lay.hit(lay.collapse.x + 1, lay.collapse.y + 1), Some(Hit::Collapse));
    }

    #[test]
    fn the_header_is_taller_only_when_a_document_is_open() {
        let mut state = State::default();
        assert_eq!(state.height(), HEIGHT_EMPTY);
        state.chip = Some("SPEC-0012".into());
        assert_eq!(state.height(), HEIGHT_WITH_DOCUMENT);
    }
}
