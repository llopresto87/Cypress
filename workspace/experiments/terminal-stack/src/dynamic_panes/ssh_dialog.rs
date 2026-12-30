//! Shared controls and typed events for the two folder lists.
use super::{
    launcher::{self, fill_round, measure, text, Placement, R},
    sidebar::ellipsise_middle,
    ssh, text_edit_menu,
};
use crate::{
    icons::{self, Icon},
    theme::{self, outlined, tokens::tokens},
};
use fltk::{
    app,
    button::Button,
    draw,
    enums::{Align, Event as UiEvent, FrameType, Key},
    frame::Frame,
    group::Group,
    input::Input,
    menu::Choice,
    prelude::*,
    window::Window,
};
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    rc::Rc,
};

#[derive(Clone, Debug)]
pub(super) enum Event {
    Add,
    Open(ssh::Target, Placement),
    TogglePin(ssh::Target),
    Rename(ssh::Target, String),
    Remove(ssh::Target),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Folder {
    Local(PathBuf),
    Ssh(ssh::Target),
}

impl PartialEq<&Path> for Folder {
    fn eq(&self, path: &&Path) -> bool {
        matches!(self, Self::Local(local) if local == path)
    }
}

impl Folder {
    pub(super) fn local(&self) -> Option<&PathBuf> {
        match self {
            Self::Local(path) => Some(path),
            Self::Ssh(_) => None,
        }
    }

    pub(super) fn path_line(&self, path: &str, room: i32) -> String {
        let measure = |s: &str| launcher::measure(s, 12, false);
        let Self::Ssh(target) = self else {
            return ellipsise_middle(&launcher::home_abbreviated(path), &|s| measure(s) <= room);
        };
        let program = match target.kind {
            ssh::Kind::Project => String::new(),
            ssh::Kind::Bookmark => format!(" · {}", target.program.label()),
        };
        let host_room = room - measure(&format!("SSH {program} · /…"));
        let host = ellipsise_middle(&target.destination, &|s| measure(s) <= host_room);
        let prefix = format!("SSH {host}{program} · ");
        let remaining = room - measure(&prefix);
        let folder = ellipsise_middle(&target.folder, &|s| measure(s) <= remaining);
        format!("{prefix}{folder}")
    }
}

/// A long alias can look like another after shortening. Show it unabridged
/// while the pointer is over the row. The validated destination is ASCII.
pub(super) fn hover_destination(key: &Folder, caption: R, ox: i32, oy: i32) {
    let Folder::Ssh(target) = key else { return };
    let value = format!("SSH {}", target.destination);
    let t = tokens();
    let mut area = caption;
    let mut lines = vec![value.as_str()];
    if measure(&value, 12, false) > caption.w {
        // Use the header above search for the longest hosts, leaving actions clear.
        area.y = 4;
        area.h = 64;
        let size = (caption.w / measure("W", 12, false).max(1)).max(1) as usize;
        lines = (0..value.len())
            .step_by(size)
            .map(|start| &value[start..(start + size).min(value.len())])
            .collect();
    }
    let line_h = area.h / lines.len() as i32;
    fill_round(area, ox, oy, 0, t.popover, None);
    for (index, line) in lines.into_iter().enumerate() {
        text(
            line,
            R {
                y: area.y + index as i32 * line_h,
                h: line_h,
                ..area
            },
            ox,
            oy,
            12,
            false,
            t.text,
            Align::Left | Align::Inside,
        );
    }
}

fn label(y: i32, width: i32, value: &str, bold: bool) -> Frame {
    let mut frame = Frame::new(24, y, width, 22, None);
    frame.set_label(&value.replace('@', "@@"));
    frame.set_label_font(if bold {
        theme::UI_BOLD_FONT
    } else {
        theme::UI_FONT
    });
    frame.set_label_size(14);
    frame.set_label_color(theme::color(if bold {
        tokens().text_strong
    } else {
        tokens().muted
    }));
    frame.set_align(Align::Left | Align::Inside | Align::Wrap);
    frame
}

fn input(y: i32, width: i32, caption: &str, hint: &str) -> Input {
    let t = tokens();
    let mut title = label(y, width, caption, true);
    let offset = launcher::measure(caption, 14, true) + 14;
    title.set_size(offset, 22);
    let mut help = label(y, width - offset, hint, false);
    help.set_pos(24 + offset, y);
    help.set_label_size(13);
    let mut border = Frame::new(24, y + 24, width, 34, None);
    let mut input = Input::new(33, y + 28, width - 18, 26, None);
    input.set_frame(FrameType::FlatBox);
    input.set_color(theme::color(t.input));
    input.set_text_color(theme::color(t.text));
    input.set_cursor_color(theme::color(t.text_strong));
    input.set_text_font(theme::UI_FONT);
    input.set_text_size(14);
    input.set_selection_color(theme::Role::SelectionBackground.color());
    let field = input.clone();
    border.draw(move |frame| {
        let t = tokens();
        let rect = R {
            x: frame.x(),
            y: frame.y(),
            w: frame.w(),
            h: frame.h(),
        };
        let outline = if field.has_focus() {
            t.accent_bright
        } else {
            t.border_input
        };
        launcher::paint_around(
            0,
            0,
            rect,
            R {
                x: field.x(),
                y: field.y(),
                w: field.w(),
                h: field.h(),
            },
            &|| {
                fill_round(rect, 0, 0, 5, t.input, Some(outline));
            },
        );
    });
    text_edit_menu::install(&mut input, move |_, event| {
        if matches!(event, UiEvent::Focus | UiEvent::Unfocus) {
            border.redraw();
        }
        false
    });
    input
}

/// Called inside Focus::with_modal_dialog. Nothing is saved or launched here.
pub(super) fn show(parent: &mut Window, kind: ssh::Kind) -> Option<ssh::Target> {
    let title = match kind {
        ssh::Kind::Project => "Add SSH project",
        ssh::Kind::Bookmark => "Add SSH bookmark",
    };
    let (w, h) = (520.min(parent.w()), 384.min(parent.h()));
    let width = w - 48;
    let current = Group::try_current();
    Group::set_current(None::<&Group>);
    let mut window = Window::new(
        parent.x() + (parent.w() - w) / 2,
        parent.y() + (parent.h() - h) / 2,
        w,
        h,
        title,
    );
    window.set_frame(FrameType::UpBox);
    window.set_color(theme::color(tokens().popover));
    window.set_border(false);
    let mut heading = label(20, width, title, true);
    heading.set_label_size(19);
    let mut destination = input(55, width, "SSH destination", "Host, user@host or SSH alias");
    let folder = input(
        126,
        width,
        "Remote folder",
        "Absolute path, for example /srv/atlas",
    );
    label(197, width, "Launch", true);
    let mut choice = Choice::new(24, 221, width, 34, None);
    outlined::style_choice_on(&mut choice, outlined::Backdrop::Popover);
    choice.set_text_size(14);
    for program in ssh::Program::ALL {
        choice.add_choice(program.label());
    }
    choice.set_value(0);
    choice.super_handle_first(false);
    choice.handle(|choice, event| {
        outlined::hover(choice, event);
        if event != UiEvent::KeyDown {
            return false;
        }
        let delta = match app::event_key() {
            Key::Down | Key::Right => 1,
            Key::Up | Key::Left => -1,
            _ => return false,
        };
        choice.set_value((choice.value() + delta).clamp(0, ssh::Program::ALL.len() as i32 - 1));
        choice.redraw();
        true
    });
    let mut guidance = label(
        262,
        width,
        "Uses your SSH client’s configured key and trusted hosts. Open to connect.",
        false,
    );
    guidance.set_size(width, 42);
    let mut cancel = Button::new(w - 356, h - 64, 160, 40, "Cancel");
    let mut save = Button::new(w - 184, h - 64, 160, 40, "Save");
    window.end();
    if let Some(current) = current {
        Group::set_current(Some(&current));
    }
    for (button, face) in [
        (&mut cancel, outlined::Face::Label),
        (&mut save, outlined::Face::Primary),
    ] {
        outlined::style_default(button, face, outlined::Backdrop::Popover);
        button.set_label_size(15);
        button.handle(|button, event| {
            outlined::hover(button, event);
            false
        });
    }
    cancel.set_callback({
        let mut window = window.clone();
        move |_| window.hide()
    });
    let result = Rc::new(RefCell::new(None));
    save.set_callback({
        let result = result.clone();
        let mut window = window.clone();
        let mut destination = destination.clone();
        let mut folder = folder.clone();
        move |_| {
            let target = ssh::Target {
                kind,
                destination: destination.value(),
                folder: folder.value(),
                program: ssh::Program::ALL[choice.value() as usize],
            };
            if let Err(message) = target.validate() {
                guidance.set_label_color(theme::color(tokens().warning));
                guidance.set_label(&message.replace('@', "@@"));
                let field = if target.valid_destination() {
                    &mut folder
                } else {
                    &mut destination
                };
                let _ = field.take_focus();
                return;
            }
            result.replace(Some(target));
            window.hide();
        }
    });
    window.super_handle_first(false);
    window.handle(move |window, event| {
        if event != UiEvent::KeyDown {
            return false;
        }
        match app::event_key() {
            Key::Escape => window.hide(),
            Key::Enter | Key::KPEnter if cancel.has_focus() => cancel.do_callback(),
            Key::Enter | Key::KPEnter => save.do_callback(),
            _ => return false,
        }
        true
    });
    window.make_modal(true);
    window.show();
    let _ = destination.take_focus();
    while window.shown() {
        app::wait();
    }
    Window::delete(window);
    result.take()
}

/// The search input owns keyboard events for both painted footer buttons.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Focus {
    #[default]
    Search,
    Local,
    Ssh,
}

impl Focus {
    pub(super) fn step(&mut self) {
        use Focus::*;
        *self = match (
            *self,
            app::event_state().contains(fltk::enums::Shortcut::Shift),
        ) {
            (Search, false) | (Ssh, true) => Local,
            (Local, false) | (Search, true) => Ssh,
            _ => Search,
        };
    }
}

const ADD_SSH: &str = "Add SSH…";

pub(super) fn ssh_width() -> i32 {
    measure(ADD_SSH, 14, true) + 40
}

pub(super) fn footer(area: R, width: i32) -> [R; 2] {
    [
        R {
            w: area.w - width - 10,
            ..area
        },
        R {
            x: area.x + area.w - width,
            w: width,
            ..area
        },
    ]
}

pub(super) fn paint_footer(
    origin: (i32, i32),
    buttons: [R; 2],
    local: &str,
    focus: Focus,
    hover: Focus,
    pressed: Focus,
) {
    let (ox, oy) = origin;
    let t = tokens();
    for (rect, label, action) in [
        (buttons[0], local, Focus::Local),
        (buttons[1], ADD_SSH, Focus::Ssh),
    ] {
        let fill = if hover != action {
            t.highlight_fill
        } else if pressed == action {
            t.accent_press
        } else {
            t.accent_hover
        };
        fill_round(rect, ox, oy, 8, fill, Some(t.accent_border));
        if focus == action {
            draw::set_draw_color(theme::color(t.accent_bright));
            draw::draw_rounded_rect(ox + rect.x + 2, oy + rect.y + 2, rect.w - 4, rect.h - 4, 6);
        }
        let decorate = action == Focus::Local && measure(label, 14, true) + 80 <= rect.w;
        if decorate {
            icons::draw_in(
                Icon::Plus,
                ox + rect.x + 6,
                oy + rect.y,
                30,
                rect.h,
                18,
                t.link,
            );
            icons::draw_in(
                Icon::ChevronRight,
                ox + rect.x + rect.w - 36,
                oy + rect.y,
                28,
                rect.h,
                16,
                t.link,
            );
        }
        let pad = if decorate { 40 } else { 10 };
        let inner = R {
            x: rect.x + pad,
            w: rect.w - pad * 2,
            ..rect
        };
        let align = if decorate { Align::Left } else { Align::Center };
        text(
            &launcher::ellipsise_end(label, 14, true, inner.w),
            inner,
            ox,
            oy,
            14,
            true,
            t.link,
            align | Align::Inside,
        );
    }
}

pub(super) fn rename(target: ssh::Target, input: &Input) -> Event {
    let mut name = super::registration::clean_name(&input.value());
    if name.is_empty() {
        name = ssh::Row::new(target.clone()).name;
    }
    Event::Rename(target, name)
}

/// Both lists borrow their search input for inline renaming.
#[derive(Default)]
pub(super) struct NameField(RefCell<Option<(Input, Frame)>>);

impl NameField {
    pub(super) fn attach(&self, input: &Input, hint: &Frame) {
        self.0.replace(Some((input.clone(), hint.clone())));
    }

    pub(super) fn begin(&self, name: &str) {
        let field = self.0.borrow().clone();
        if let Some((mut input, mut hint)) = field {
            input.set_value(name);
            hint.hide();
            let _ = input.take_focus();
            let _ = input.set_position(name.len() as i32);
            let _ = input.set_mark(0);
        }
    }

    pub(super) fn end(&self) {
        let field = self.0.borrow().clone();
        if let Some((mut input, mut hint)) = field {
            input.set_value("");
            hint.show();
            let _ = input.take_focus();
        }
    }
}
