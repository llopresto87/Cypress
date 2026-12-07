//! The themed confirmation card that replaces FLTK's stock choice dialog: a
//! popover-coloured card centred over the main window with the question, a
//! "keep" button (focused by default) and the confirming button. It is modal and
//! runs its own short event loop, like the dialog it replaces, so a caller that
//! asked a blocking question keeps asking it the same way.
use crate::theme::{self, tokens::tokens};
use fltk::{
    app,
    button::Button,
    enums::{Align, Event, FrameType, Key},
    frame::Frame,
    prelude::*,
    window::Window,
};
use std::{cell::Cell, rc::Rc};

const WIDTH: i32 = 460;
const HEIGHT: i32 = 150;

/// Ask `question`; true only when the confirming button was pressed. Escape, the
/// keep button and closing the card all answer no.
pub(super) fn ask(question: &str, keep: &str, confirm: &str) -> bool {
    let t = tokens();
    let (x, y) = app::first_window()
        .map(|parent| {
            (
                parent.x() + (parent.w() - WIDTH) / 2,
                parent.y() + (parent.h() - HEIGHT) / 2,
            )
        })
        .unwrap_or((120, 120));
    let mut window = Window::new(x, y, WIDTH, HEIGHT, "");
    window.set_border(false);
    window.set_frame(FrameType::BorderBox);
    window.set_color(theme::color(t.popover));
    let mut text = Frame::new(20, 18, WIDTH - 40, HEIGHT - 80, None);
    text.set_label(question);
    text.set_frame(FrameType::NoBox);
    text.set_label_color(theme::Role::Text.color());
    text.set_label_font(theme::UI_FONT);
    text.set_label_size(14);
    text.set_align(Align::Left | Align::Top | Align::Inside | Align::Wrap);
    let mut keep_button = Button::new(WIDTH - 20 - 150 * 2 - 8, HEIGHT - 52, 150, 34, None);
    keep_button.set_label(keep);
    let mut confirm_button = Button::new(WIDTH - 20 - 150, HEIGHT - 52, 150, 34, None);
    confirm_button.set_label(confirm);
    window.end();
    theme::outlined::style(&mut keep_button, theme::outlined::Face::Label);
    theme::outlined::style(&mut confirm_button, theme::outlined::Face::Label);
    let answer = Rc::new(Cell::new(false));
    {
        let mut window = window.clone();
        keep_button.set_callback(move |_| window.hide());
    }
    {
        let answer = answer.clone();
        let mut window = window.clone();
        confirm_button.set_callback(move |_| {
            answer.set(true);
            window.hide();
        });
    }
    for button in [&mut keep_button, &mut confirm_button] {
        button.handle(|button, event| {
            theme::outlined::hover(button, event);
            false
        });
    }
    window.handle(|window, event| {
        if event == Event::KeyDown && app::event_key() == Key::Escape {
            window.hide();
            return true;
        }
        false
    });
    window.make_modal(true);
    window.show();
    let _ = keep_button.take_focus();
    while window.shown() {
        app::wait();
    }
    answer.get()
}
