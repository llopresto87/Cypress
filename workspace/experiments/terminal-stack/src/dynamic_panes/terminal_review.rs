//! Explicit, read-only terminal screen review for the native workspace.

mod screen;

use super::{theme, Action, Bounds, ConsoleId, Pane};
use crate::terminal_geometry::{CELL_HEIGHT, CELL_WIDTH};
use accesskit::{Action as AxAction, ActionRequest, Live, Node, NodeId, Rect, Role};
use fltk::{
    app,
    button::Button,
    enums::{Align, Event as NativeEvent, Font, Key, Shortcut},
    frame::Frame,
    group::Flex,
    prelude::*,
    text::{TextBuffer, TextDisplay, WrapMode},
};
use fltk_accesskit::Accessible;
use screen::Screen;
use std::{cell::Cell, rc::Rc};

pub(super) const NODE_START: u64 = 1 << 59;
pub(super) fn is_target(id: NodeId) -> bool {
    (NODE_START..NODE_START + MAX_IDS).contains(&id.0)
}
const SLOTS: u64 = 128;
const MAX_IDS: u64 = 1 << 58;

#[derive(Clone, Copy)]
pub(super) enum Event {
    Refresh(u64),
    Close(u64),
}

pub(super) type AxKey = (u64, Bounds, Option<usize>, bool);

struct Current {
    console: ConsoleId,
    screen: Screen,
    ended: bool,
}

pub(super) struct Review {
    pub(super) panel: Flex,
    title: Frame,
    status: Frame,
    display: TextDisplay,
    buffer: TextBuffer,
    refresh: Button,
    close: Button,
    revision: Rc<Cell<u64>>,
    current: Option<Current>,
}

impl Review {
    pub(super) fn new(send: app::Sender<Action>) -> Self {
        let palette = theme::selected();
        let mut panel = Flex::default().column();
        panel.set_frame(fltk::enums::FrameType::FlatBox);
        panel.set_color(theme::Role::Reader.color());
        panel.set_margin(8);
        panel.set_pad(5);
        let mut title = Frame::default();
        palette.style_frame(&mut title, theme::Role::Reader, 15);
        title.set_label_font(theme::UI_BOLD_FONT);
        title.set_align(Align::Left | Align::Inside);
        let mut status = Frame::default();
        palette.style_frame(&mut status, theme::Role::Reader, 12);
        status.set_label_color(theme::Role::Muted.color());
        status.set_align(Align::Left | Align::Inside | Align::Wrap);
        let mut display = TextDisplay::default();
        display.set_color(theme::Role::TerminalBackground.color());
        display.set_selection_color(theme::Role::SelectionBackground.color());
        display.set_text_color(theme::Role::TerminalText.color());
        display.set_text_font(Font::Courier);
        display.set_text_size(14);
        display.wrap_mode(WrapMode::None, 0);
        theme::style_display_scrollbars(&display, theme::Role::TerminalBackground);
        let buffer = TextBuffer::default();
        display.set_buffer(buffer.clone());
        let mut bar = Flex::default().row();
        bar.set_pad(4);
        let mut refresh = Button::default().with_label("Refresh snapshot");
        let mut close = Button::default().with_label("Back to console");
        palette.style_button(&mut refresh);
        palette.style_button(&mut close);
        bar.end();
        panel.fixed(&title, 28);
        panel.fixed(&status, 38);
        panel.fixed(&bar, 31);
        panel.end();
        panel.hide();

        let revision = Rc::new(Cell::new(0));
        let refresh_revision = revision.clone();
        refresh.set_callback(move |_| {
            send.send(Action::Review(Event::Refresh(refresh_revision.get())))
        });
        let close_revision = revision.clone();
        close.set_callback(move |_| send.send(Action::Review(Event::Close(close_revision.get()))));
        install_keys(&mut display, send, revision.clone(), true);
        install_keys(&mut refresh, send, revision.clone(), false);
        install_keys(&mut close, send, revision.clone(), false);
        Self {
            panel,
            title,
            status,
            display,
            buffer,
            refresh,
            close,
            revision,
            current: None,
        }
    }

    pub(super) fn console(&self) -> Option<ConsoleId> {
        self.current.as_ref().map(|current| current.console)
    }

    pub(super) fn accepts(&self, revision: u64) -> bool {
        self.current.is_some() && self.revision.get() == revision
    }

    pub(super) fn capture(&mut self, console: ConsoleId, pane: &Pane, caret: bool) -> bool {
        let Some(session) = &pane.session else {
            return false;
        };
        if !pane.frame.visible_r() && self.console() != Some(console) {
            return false;
        }
        let bounds = Bounds::of(&pane.frame);
        let session = session.borrow();
        let columns =
            ((bounds.w - crate::terminal_geometry::FRAME_HORIZONTAL) / CELL_WIDTH).max(0) as usize;
        let rows =
            ((bounds.h - crate::terminal_geometry::frame_vertical()) / CELL_HEIGHT).max(0) as usize;
        let ended = session.connection_closed || session.exit_status.is_some();
        let screen = Screen::capture(&session.term, columns, rows, caret && !ended);
        let mut label = if screen.truncated {
            "Partial snapshot · Refresh to capture the current terminal screen".to_owned()
        } else {
            "Snapshot · Refresh to capture the current terminal screen".to_owned()
        };
        if ended {
            label.push_str(" · Terminal ended");
        }
        self.revision.set(self.revision.get().saturating_add(1));
        self.title
            .set_label(&format!("Terminal screen · {}", pane.display_title()));
        self.status.set_label(&label);
        self.buffer.set_text(&screen.text());
        self.buffer.unselect();
        self.display.show_cursor(false);
        if let Some((start, end)) = screen.selected_bytes() {
            if start != end {
                self.buffer.select(start as i32, end as i32);
            } else {
                self.display.show_cursor(true);
            }
            self.display.set_insert_position(end as i32);
        } else {
            self.buffer.unselect();
            self.display.set_insert_position(0);
        }
        self.display.scroll(0, 0);
        self.current = Some(Current {
            console,
            screen,
            ended,
        });
        true
    }

    pub(super) fn show(&mut self) {
        self.panel.show();
        let _ = self.display.take_focus();
    }

    pub(super) fn observe_exit(&mut self, pane: &Pane) {
        let Some(current) = &mut self.current else {
            return;
        };
        if !current.ended
            && pane.session.as_ref().is_some_and(|session| {
                let session = session.borrow();
                session.connection_closed || session.exit_status.is_some()
            })
        {
            current.ended = true;
            current.screen.clear_caret();
            self.display.show_cursor(false);
            self.status
                .set_label(&format!("{} · Terminal ended", self.status.label()));
        }
    }

    pub(super) fn ax_key(&self) -> Option<AxKey> {
        let review = self.current.as_ref()?;
        self.panel.visible_r().then(|| {
            (
                self.revision.get(),
                Bounds::of(&self.display),
                app::focus().map(|widget| widget.as_widget_ptr() as usize),
                review.ended,
            )
        })
    }

    pub(super) fn clear(&mut self) {
        self.revision.set(self.revision.get().saturating_add(1));
        self.current = None;
        self.buffer.unselect();
        self.buffer.set_text("");
        self.panel.hide();
    }

    fn base(&self) -> Option<NodeId> {
        self.current.as_ref()?;
        let offset = self.revision.get().checked_mul(SLOTS)?;
        (offset < MAX_IDS).then_some(NodeId(NODE_START + offset))
    }

    pub(super) fn ax_action(&mut self, request: &ActionRequest) -> bool {
        if !is_target(request.target) {
            return false;
        }
        if !self.panel.visible_r() {
            return true;
        }
        let Some(slot) = self
            .base()
            .and_then(|base| request.target.0.checked_sub(base.0))
        else {
            return true;
        };
        match (slot, request.action) {
            (2, AxAction::Focus) => {
                let _ = self.display.take_focus();
            }
            (3, AxAction::Click) => self.refresh.do_callback(),
            (4, AxAction::Click) => self.close.do_callback(),
            (3, AxAction::Focus) => {
                let _ = self.refresh.take_focus();
            }
            (4, AxAction::Focus) => {
                let _ = self.close.take_focus();
            }
            _ => {}
        }
        true
    }

    pub(super) fn ax_append(
        &self,
        nodes: &mut Vec<(NodeId, Node)>,
        focus: &mut NodeId,
    ) -> Option<NodeId> {
        let base = self.base()?;
        let current = self.current.as_ref()?;
        if !self.panel.visible_r() {
            return None;
        }
        let id = |slot| NodeId(base.0 + slot);
        let mut group = Node::new(Role::Group);
        group.set_label(self.title.label());
        group.set_children(vec![id(1), id(2), id(3), id(4)]);
        nodes.push((base, group));
        let mut status = Node::new(Role::Label);
        status.set_label(self.status.label());
        status.set_live(Live::Polite);
        nodes.push((id(1), status));
        let mut body = Node::new(Role::Terminal);
        body.set_label("Terminal screen snapshot");
        body.set_bounds(bounds(&self.display));
        body.set_read_only();
        body.set_value(current.screen.text());
        body.add_action(AxAction::Focus);
        current.screen.append_text_runs(&mut body, id(6), nodes);
        nodes.push((id(2), body));
        if self.display.has_focus() {
            *focus = id(2);
        }
        for (slot, button) in [(3, &self.refresh), (4, &self.close)] {
            let (_, node) = button.make_node(&[]);
            nodes.push((id(slot), node));
            if button.has_focus() {
                *focus = id(slot);
            }
        }
        Some(base)
    }
}

fn install_keys(
    widget: &mut impl WidgetBase,
    send: app::Sender<Action>,
    revision: Rc<Cell<u64>>,
    body: bool,
) {
    widget.handle(move |_, event| {
        if event == NativeEvent::KeyDown && app::event_key() == Key::Escape {
            send.send(Action::Review(Event::Close(revision.get())));
            return true;
        }
        if body && event == NativeEvent::Focus {
            return true;
        }
        (body
            && matches!(
                event,
                NativeEvent::Push | NativeEvent::Drag | NativeEvent::Released
            ))
            || (body
                && event == NativeEvent::KeyDown
                && app::event_state().intersects(Shortcut::Meta | Shortcut::Ctrl))
    });
}

fn bounds(widget: &impl WidgetExt) -> Rect {
    let Bounds { x, y, w, h } = Bounds::of(widget);
    Rect::new(
        x.into(),
        y.into(),
        f64::from(x) + f64::from(w),
        f64::from(y) + f64::from(h),
    )
}
