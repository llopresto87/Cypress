//! The drag handle on the document inspector's left edge.
//!
//! A thin custom-drawn strip between the consoles and the inspector. It never
//! takes keyboard focus and acts only on the pointer. A drag reports the
//! requested inspector width through a shared cell that the event loop reads,
//! so the layout is applied in one place.
use crate::theme;
use crate::theme::tokens::tokens;
use fltk::{
    app, draw,
    enums::{Cursor, Event},
    prelude::*,
    widget::Widget,
};
use std::{cell::Cell, rc::Rc};

pub(in crate::dynamic_panes) struct Grip {
    pub(in crate::dynamic_panes) widget: Widget,
}

/// The inspector width a pointer at window-x `pointer_x` asks for: the
/// inspector is right-aligned to the window, so the width is what lies to the
/// right of the pointer, plus half the grip.
pub(super) fn requested_width(window_width: i32, pointer_x: i32, grip_width: i32) -> i32 {
    window_width - pointer_x + grip_width / 2
}

impl Grip {
    /// `requested` receives the width a drag asks for; `done` is set when a
    /// drag ends, so the caller saves the layout once per drag.
    pub(in crate::dynamic_panes) fn new(
        requested: Rc<Cell<Option<i32>>>,
        done: Rc<Cell<bool>>,
        grip_width: i32,
    ) -> Self {
        let mut widget = Widget::default();
        let state = Rc::new(Cell::new((false, false)));
        let draw_state = state.clone();
        widget.draw(move |widget| {
            let (hover, dragging) = draw_state.get();
            let t = tokens();
            draw::set_draw_color(theme::color(t.sidebar));
            draw::draw_rectf(widget.x(), widget.y(), widget.w(), widget.h());
            // The inspector's one edge: a 2 px line on the grip's left side,
            // flush with the panel; the grip itself is only a few pixels and
            // shows nothing of its own until the pointer is over it.
            let lit = hover || dragging;
            draw::set_draw_color(theme::color(if lit { t.accent_border } else { t.border }));
            draw::draw_rectf(widget.x(), widget.y(), 2, widget.h());
        });
        widget.handle(move |widget, event| {
            let set_cursor = |resize: bool| {
                if let Some(mut window) = widget.window() {
                    window.set_cursor(if resize { Cursor::WE } else { Cursor::Default });
                }
            };
            match event {
                Event::Enter => {
                    state.set((true, state.get().1));
                    set_cursor(true);
                    widget.redraw();
                    true
                }
                Event::Leave => {
                    if !state.get().1 {
                        set_cursor(false);
                    }
                    state.set((false, state.get().1));
                    widget.redraw();
                    true
                }
                Event::Push => {
                    state.set((state.get().0, true));
                    widget.redraw();
                    true
                }
                Event::Drag => {
                    if state.get().1 {
                        if let Some(window) = widget.window() {
                            requested.set(Some(requested_width(
                                window.w(),
                                app::event_x(),
                                grip_width,
                            )));
                        }
                    }
                    true
                }
                Event::Released => {
                    if state.get().1 {
                        done.set(true);
                    }
                    state.set((state.get().0, false));
                    if !state.get().0 {
                        set_cursor(false);
                    }
                    widget.redraw();
                    true
                }
                _ => false,
            }
        });
        Self { widget }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_requested_width_is_what_lies_right_of_the_pointer() {
        assert_eq!(requested_width(1920, 1475, 6), 448);
        assert_eq!(requested_width(1920, 1920, 6), 3);
        assert_eq!(requested_width(1000, 400, 6), 603);
    }
}
