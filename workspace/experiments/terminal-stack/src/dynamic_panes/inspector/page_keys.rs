//! The keyboard on the sidebar's page: one ordered list of its controls, and
//! every move over it (SPEC-0002 SIDEBAR_PAGE_KEYS_REACH_AND_WORK_ITS_CONTROLS).
//!
//! The section and Resume Reader are drawn by the page's header, which takes no
//! focus: while the keyboard is on one of them the sidebar's own keyboard
//! session holds it. The others are this panel's widgets. No widget holds its
//! own neighbour: Tab asks here (`Event::Step`).
use super::{app, select_record_line, Inspector, Key, PaneCommand};
use fltk::{enums::Shortcut, prelude::*, widget::Widget};
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::dynamic_panes) enum Stop {
    Section,
    Resume,
    Refresh,
    Scope,
    Query,
    Submit,
    Records,
    PreviousPage,
    NextPage,
    GraphView,
    Supplement,
    Mappings,
}

/// The stops as the page draws them, top to bottom.
const ORDER: [Stop; 12] = [
    Stop::Section,
    Stop::Resume,
    Stop::Refresh,
    Stop::Scope,
    Stop::Query,
    Stop::Submit,
    Stop::Records,
    Stop::PreviousPage,
    Stop::NextPage,
    Stop::GraphView,
    Stop::Supplement,
    Stop::Mappings,
];

/// What `run()` does for the page's keyboard at the end of a turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::dynamic_panes) enum Settled {
    Keep,
    /// The panel took the keyboard back: its claim is recorded again.
    Panel,
    /// The control with the keyboard went away: the section takes it.
    Section,
}

/// A key of a panel control that is the page's, not the control's: Escape
/// closes, Tab steps. In a session the arrows a control has no use for go
/// nowhere (FLTK would walk them out of the page), and neither does the
/// inspector's chord, because the session keeps its own keys.
pub(super) fn page_key(
    stop: Stop,
    session: &Rc<Cell<Option<Stop>>>,
    send: &dyn Fn(super::Event),
) -> bool {
    let (key, state) = (app::event_key(), app::event_state());
    match key {
        Key::Escape => {
            send(super::Event::Close);
            true
        }
        Key::Tab if !state.intersects(Shortcut::Ctrl | Shortcut::Alt | Shortcut::Meta) => {
            send(super::Event::Step(if app::is_event_shift() { -1 } else { 1 }));
            true
        }
        _ if session.get().is_none() => false,
        Key::Up | Key::Down => stop != Stop::Records,
        Key::Left | Key::Right => stop != Stop::Query,
        _ => PaneCommand::from_shortcut(key, state, false, false) == Some(PaneCommand::Inspector),
    }
}

impl Inspector {
    /// The panel's widget of a stop; none for the two the page's header draws.
    fn stop_widget(&self, stop: Stop) -> Option<Widget> {
        Some(match stop {
            Stop::Section | Stop::Resume => return None,
            #[cfg(feature = "plant-link-check")]
            Stop::Refresh => self.refresh.as_base_widget(),
            #[cfg(not(feature = "plant-link-check"))]
            Stop::Refresh => return None,
            Stop::Scope => self.search_scope_choice.as_base_widget(),
            Stop::Query => self.search_input.as_base_widget(),
            Stop::Submit => self.search_submit.as_base_widget(),
            Stop::Records => self.records.as_base_widget(),
            Stop::PreviousPage => self.previous_page.as_base_widget(),
            Stop::NextPage => self.next_page.as_base_widget(),
            Stop::GraphView => self.graph_view.as_base_widget(),
            Stop::Supplement => self.detail_supplement.as_base_widget(),
            Stop::Mappings => self.contract_mappings.as_base_widget(),
        })
    }

    /// Whether the stop is shown and can act.
    fn takes(&self, stop: Stop) -> bool {
        match stop {
            Stop::Section => true,
            Stop::Resume => self.resume_serial().is_some_and(|serial| self.presents_resume(serial)),
            _ => self
                .stop_widget(stop)
                .is_some_and(|widget| widget.visible_r() && widget.active_r()),
        }
    }

    pub(super) fn focused_stop(&self) -> Option<Stop> {
        ORDER
            .into_iter()
            .find(|stop| self.stop_widget(*stop).is_some_and(|widget| widget.has_focus()))
    }

    fn take(&mut self, stop: Stop) -> bool {
        if stop == Stop::Records && self.records.value() < 1 {
            select_record_line(&mut self.records, 1, &self.record_tooltips.borrow());
        }
        self.stop_widget(stop).is_some_and(|mut widget| widget.take_focus().is_ok())
    }

    /// Tab (+1) or Shift+Tab (-1): the keyboard goes to the next stop that can
    /// act, wrapping. `on_header`: the sidebar's session holds it, on the
    /// section or Resume Reader. Returns where it is now.
    pub(in crate::dynamic_panes) fn step_keys(&mut self, on_header: bool, delta: i32) -> Stop {
        let session = on_header || self.page_keys.get().is_some();
        let from = if on_header {
            self.header_stop()
        } else {
            self.focused_stop().unwrap_or(Stop::Section)
        };
        let stops: Vec<Stop> = ORDER.into_iter().filter(|stop| self.takes(*stop)).collect();
        let next = step(&stops, from, delta);
        match next {
            Stop::Section => self.page_keys.set(None),
            Stop::Resume => self.page_keys.set(Some(next)),
            _ if self.take(next) => self.page_keys.set(session.then_some(next)),
            _ => return from,
        }
        next
    }

    /// The header's stop the sidebar's session is on.
    pub(in crate::dynamic_panes) fn header_stop(&self) -> Stop {
        match self.page_keys.get() {
            Some(Stop::Resume) => Stop::Resume,
            _ => Stop::Section,
        }
    }

    /// Whether the keyboard came to one of the panel's controls by key, from a
    /// page Ctrl+Shift+E reached: Escape then goes to the destinations.
    pub(in crate::dynamic_panes) fn in_key_session(&self) -> bool {
        self.page_keys.get().is_some()
    }

    /// The session's next place is the query (a Search project page opens there).
    pub(in crate::dynamic_panes) fn key_session_to_query(&mut self) {
        self.page_keys.set(Some(Stop::Query));
    }

    pub(in crate::dynamic_panes) fn end_key_session(&mut self) {
        self.page_keys.set(None);
    }

    /// Once a judged turn in which no console was selected: the session follows the keyboard inside the panel,
    /// ends when the user took the keyboard away, and is not lost with a
    /// control that hid or can no longer act (a reload): the section holds the
    /// keyboard until the control is back. `claimed`: the panel's claim stood.
    pub(in crate::dynamic_panes) fn settle_keys(&mut self, on_header: bool, claimed: bool) -> Settled {
        let Some(stop) = self.page_keys.get() else {
            return Settled::Keep;
        };
        if let Some(focused) = self.focused_stop() {
            self.page_keys.set(Some(focused));
        } else if on_header {
            if stop == Stop::Resume {
                if !self.takes(stop) {
                    self.page_keys.set(None);
                }
            } else if self.takes(stop) && self.take(stop) {
                return Settled::Panel;
            }
        } else if claimed && !self.takes(stop) {
            return Settled::Section;
        } else {
            self.page_keys.set(None);
        }
        Settled::Keep
    }

    /// After a page turn: the pressed button keeps the keyboard while it can
    /// act again; otherwise the list takes it.
    pub(super) fn keep_paging_keys(&mut self, amount: isize) {
        let button = if amount < 0 { Stop::PreviousPage } else { Stop::NextPage };
        if self.in_key_session() {
            self.page_keys.set(Some(button));
            if self.takes(button) && self.take(button) {
                return;
            }
        }
        if self.takes(Stop::Records) && self.take(Stop::Records) && self.in_key_session() {
            self.page_keys.set(Some(Stop::Records));
        }
    }
}

/// Pure: the stop `delta` places from `from`, wrapping; the first when `from`
/// is not among them.
fn step(stops: &[Stop], from: Stop, delta: i32) -> Stop {
    let count = stops.len() as i32;
    stops
        .iter()
        .position(|stop| *stop == from)
        .and_then(|at| stops.get((at as i32 + delta).rem_euclid(count) as usize))
        .or(stops.first())
        .copied()
        .unwrap_or(Stop::Section)
}
