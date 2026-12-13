//! Literal search controls and bounded matches for the text shown in the Reader.

use crate::{theme, ReaderSurface};
use fltk::{
    app,
    button::Button,
    enums::{Align, CallbackTrigger, Event, Key, Shortcut},
    frame::Frame,
    group::Flex,
    input::Input,
    prelude::*,
};
use std::{ops::Range, rc::Rc};

const QUERY_BYTES: usize = 256;
const TEXT_BYTES: usize = 8 * 1024 * 1024;
const MATCH_LIMIT: usize = 2048;

#[derive(Clone, Copy)]
pub(in super::super) enum Direction {
    Previous,
    Next,
}

#[derive(Clone)]
pub(in super::super) enum Action {
    Toggle,
    Close,
    Scope,
    Edited(String),
    Submit(String, Direction),
}

pub(super) struct View {
    pub(super) row: Flex,
    input: Input,
    scope: Button,
    status: Frame,
    matches: Matches,
    whole_source: bool,
}

impl View {
    pub(super) fn new(send: Rc<dyn Fn(Action)>, watch_focus: Rc<dyn Fn()>) -> Self {
        let palette = theme::selected();
        let mut row = Flex::default().row();
        row.set_pad(4);
        let mut input = Input::default();
        palette.style_input(&mut input);
        input.set_maximum_size(QUERY_BYTES as i32);
        input.set_tooltip("Literal, case-sensitive text in the current Reader view");
        input.set_trigger(CallbackTrigger::Changed);
        let change = send.clone();
        input.set_callback(move |input| change(Action::Edited(input.value())));
        let mut scope = Button::default().with_label("This chunk");
        theme::outlined::style(&mut scope, theme::outlined::Face::Label);
        scope.set_tooltip("Search the whole Markdown source");
        row.fixed(&scope, 85);
        scope.hide();
        let toggle = send.clone();
        scope.set_callback(move |_| toggle(Action::Scope));
        let scope_focus = watch_focus.clone();
        let scope_keys = send.clone();
        scope.handle(move |button, event| {
            theme::outlined::hover(button, event);
            watch_keys(event, &scope_focus, &scope_keys)
        });
        let mut status = Frame::default();
        palette.style_frame(&mut status, theme::Role::Sidebar, 12);
        status.set_label_color(theme::Role::Muted.color());
        status.set_align(Align::Left | Align::Inside | Align::Clip);
        row.fixed(&status, 138);
        for (caption, icon, tooltip, direction) in [
            ("Prev", crate::icons::Icon::ChevronLeft, "Previous match", Direction::Previous),
            ("Next", crate::icons::Icon::ChevronRight, "Next match", Direction::Next),
        ] {
            let mut button = Button::default().with_label(caption);
            theme::outlined::style(&mut button, theme::outlined::Face::Icon(icon));
            button.set_tooltip(tooltip);
            row.fixed(&button, 32);
            let submit = send.clone();
            let query = input.clone();
            button.set_callback(move |_| submit(Action::Submit(query.value(), direction)));
            let watch = watch_focus.clone();
            let close = send.clone();
            button.handle(move |button, event| {
                theme::outlined::hover(button, event);
                watch_keys(event, &watch, &close)
            });
        }
        let mut close = Button::default().with_label("×");
        theme::outlined::style(&mut close, theme::outlined::Face::Icon(crate::icons::Icon::Close));
        close.set_tooltip("Close Find");
        row.fixed(&close, 32);
        let dismiss = send.clone();
        close.set_callback(move |_| dismiss(Action::Close));
        let close_focus = watch_focus.clone();
        let close_keys = send.clone();
        close.handle(move |button, event| {
            theme::outlined::hover(button, event);
            watch_keys(event, &close_focus, &close_keys)
        });
        super::super::text_edit_menu::install(&mut input, move |input, event| {
            if watch_keys(event, &watch_focus, &send) {
                return true;
            }
            if event == Event::KeyDown && matches!(app::event_key(), Key::Enter | Key::KPEnter) {
                let direction = if app::event_state().contains(Shortcut::Shift) {
                    Direction::Previous
                } else {
                    Direction::Next
                };
                send(Action::Submit(input.value(), direction));
                return true;
            }
            false
        });
        row.end();
        row.hide();
        Self {
            row,
            input,
            scope,
            status,
            matches: Matches::default(),
            whole_source: false,
        }
    }

    pub(super) fn open(&mut self, in_chunk: bool) {
        self.row.show();
        self.prompt(in_chunk);
        let _ = self.input.take_focus();
    }

    pub(super) fn close(&mut self, surface: &mut ReaderSurface) {
        self.input.set_value("");
        self.row.hide();
        self.matches = Matches::default();
        self.whole_source = false;
        self.scope.set_label("This chunk");
        surface.text.unhighlight();
    }

    pub(super) fn set_whole_source_available(&mut self, available: bool) {
        if available {
            self.scope.show();
        } else {
            self.scope.hide();
            self.whole_source = false;
            self.scope.set_label("This chunk");
        }
        self.row.layout();
    }

    pub(super) fn whole_source(&self) -> bool {
        self.whole_source
    }

    pub(super) fn switch_scope(&mut self, surface: &mut ReaderSurface) {
        if !self.scope.visible_r() {
            return;
        }
        self.whole_source = !self.whole_source;
        self.scope.set_label(if self.whole_source {
            "Whole source"
        } else {
            "This chunk"
        });
        self.scope.set_tooltip(if self.whole_source {
            "Search this chunk only"
        } else {
            "Search the whole Markdown source"
        });
        self.matches = Matches::default();
        self.clear_source_match(surface);
    }

    pub(super) fn clear_source_match(&mut self, surface: &mut ReaderSurface) {
        self.matches = Matches::default();
        surface.text.unhighlight();
        if self.whole_source {
            self.set_status(
                "Enter text · source",
                "Literal, case-sensitive search across the source file",
            );
        } else {
            self.prompt(true);
        }
    }

    pub(super) fn source_query_valid(&mut self, query: &str, surface: &mut ReaderSurface) -> bool {
        if query.is_empty() {
            self.clear_source_match(surface);
        } else if query.len() > QUERY_BYTES || query.contains('\0') {
            self.source_match(
                surface,
                "Invalid query",
                "Enter 1–256 UTF-8 bytes of text",
                None,
            );
        } else {
            return true;
        }
        false
    }

    pub(super) fn fixture_source_match(
        &mut self,
        query: String,
        movement: Direction,
        text: &str,
    ) -> Option<Range<i32>> {
        if self.matches.query != query {
            self.matches = Matches::search(query, text, movement);
        } else {
            self.matches.step(movement);
        }
        self.matches.current().map(|(_, range)| range)
    }

    pub(super) fn show_fixture_source_match(
        &mut self,
        surface: &mut ReaderSurface,
        range: Range<i32>,
    ) {
        let label = format!(
            "{}/{} · source",
            self.matches.selected + 1,
            self.matches.ranges.len()
        );
        self.source_match(
            surface,
            &label,
            "Match in the synthetic source",
            Some(range),
        );
    }

    pub(super) fn source_match(
        &mut self,
        surface: &mut ReaderSurface,
        status: &str,
        detail: &str,
        range: Option<Range<i32>>,
    ) {
        self.set_status(status, detail);
        if let Some(range) = range {
            surface.text.highlight(range.start, range.end);
            surface.display.set_insert_position(range.start);
            surface.display.show_insert_position();
        } else {
            surface.text.unhighlight();
        }
    }

    fn set_status(&mut self, status: &str, detail: &str) {
        self.status.set_label(status);
        self.status.set_tooltip(detail);
    }

    fn scope(in_chunk: bool) -> &'static str {
        if in_chunk {
            "current chunk"
        } else {
            "current document view"
        }
    }

    fn prompt(&mut self, in_chunk: bool) {
        let label = if in_chunk {
            "Enter text · chunk"
        } else {
            "Enter text"
        };
        self.set_status(
            label,
            &format!(
                "Literal, case-sensitive search in the {}",
                Self::scope(in_chunk)
            ),
        );
    }

    pub(super) fn edit(&mut self, draft: &str, surface: &mut ReaderSurface, in_chunk: bool) {
        if draft != self.matches.query {
            self.matches = Matches::default();
            surface.text.unhighlight();
            self.prompt(in_chunk);
        }
    }

    pub(super) fn submit(
        &mut self,
        query: String,
        movement: Direction,
        surface: &mut ReaderSurface,
        in_chunk: bool,
    ) {
        if query.is_empty() || query.len() > QUERY_BYTES {
            self.matches = Matches::default();
            surface.text.unhighlight();
            if query.is_empty() {
                self.prompt(in_chunk);
            } else {
                self.set_status("Query too long", "Enter up to 256 UTF-8 bytes.");
            }
            return;
        }
        if self.matches.query != query {
            self.matches = Matches::search(query, &crate::reader_logical_text(surface), movement);
        } else {
            self.matches.step(movement);
        }
        self.show_match(surface, in_chunk);
    }

    pub(super) fn text_changed(&mut self, surface: &mut ReaderSurface, in_chunk: bool) {
        if !self.row.visible() || self.whole_source {
            return;
        }
        let query = self.input.value();
        if query.is_empty() || self.matches.query != query {
            self.edit(&query, surface, in_chunk);
            self.prompt(in_chunk);
            return;
        }
        self.matches = Matches::search(query, &crate::reader_logical_text(surface), Direction::Next);
        self.show_match(surface, in_chunk);
    }

    fn show_match(&mut self, surface: &mut ReaderSurface, in_chunk: bool) {
        let scope = Self::scope(in_chunk);
        let partial = if self.matches.incomplete { "+" } else { "" };
        let suffix = if in_chunk { " · chunk" } else { "" };
        if let Some((index, range)) = self.matches.current() {
            surface.text.highlight(range.start, range.end);
            surface.display.set_insert_position(range.start);
            surface.display.show_insert_position();
            let count = self.matches.ranges.len();
            self.set_status(
                &format!("{}/{}{partial}{suffix}", index + 1, count),
                &format!("Match {} of {count}{partial} in the {scope}", index + 1),
            );
        } else {
            surface.text.unhighlight();
            let (label, detail) = if self.matches.incomplete {
                ("No match · limited", "No matches within the scanned text")
            } else {
                ("No matches", "No matches")
            };
            self.set_status(
                &format!("{label}{suffix}"),
                &format!("{detail} in the {scope}"),
            );
        }
    }
}

#[derive(Default)]
struct Matches {
    query: String,
    ranges: Vec<Range<i32>>,
    selected: usize,
    incomplete: bool,
}

impl Matches {
    fn search(query: String, text: &str, direction: Direction) -> Self {
        let end = text.floor_char_boundary(text.len().min(TEXT_BYTES));
        let mut found = text[..end].match_indices(&query);
        let ranges: Vec<_> = found
            .by_ref()
            .take(MATCH_LIMIT)
            .map(|(start, matched)| start as i32..(start + matched.len()) as i32)
            .collect();
        let incomplete = found.next().is_some() || end < text.len();
        let selected = match direction {
            Direction::Previous => ranges.len().saturating_sub(1),
            Direction::Next => 0,
        };
        Self {
            query,
            ranges,
            selected,
            incomplete,
        }
    }

    fn step(&mut self, direction: Direction) {
        let count = self.ranges.len();
        if count != 0 {
            self.selected = match direction {
                Direction::Previous => (self.selected + count - 1) % count,
                Direction::Next => (self.selected + 1) % count,
            };
        }
    }

    fn current(&self) -> Option<(usize, Range<i32>)> {
        Some((self.selected, self.ranges.get(self.selected)?.clone()))
    }
}

fn watch_keys(event: Event, watch: &Rc<dyn Fn()>, send: &Rc<dyn Fn(Action)>) -> bool {
    if matches!(event, Event::Focus | Event::Unfocus) {
        watch();
    }
    if event == Event::KeyDown && app::event_key() == Key::Escape {
        send(Action::Close);
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reader_find_preserves_utf8_byte_ranges_and_wraps() {
        let text = "é 世界 first\n世界 second";
        let mut matches = Matches::search("世界".into(), text, Direction::Next);
        let first = matches.current().unwrap();
        assert_eq!(first, (0, 3..9));
        matches.step(Direction::Previous);
        let (index, range) = matches.current().unwrap();
        assert_eq!(index, 1);
        assert_eq!(&text[range.start as usize..range.end as usize], "世界");
        matches.step(Direction::Next);
        assert_eq!(matches.current(), Some(first));
        assert!(Matches::search("First".into(), text, Direction::Next)
            .current()
            .is_none());
    }

    #[test]
    fn reader_find_caps_matches_and_preserves_partial_status() {
        let text = "a ".repeat(MATCH_LIMIT + 1);
        let mut matches = Matches::search("a".into(), &text, Direction::Previous);
        assert!(matches.incomplete);
        assert_eq!(matches.ranges.len(), MATCH_LIMIT);
        assert_eq!(matches.current().unwrap().0, MATCH_LIMIT - 1);
        matches.step(Direction::Next);
        assert_eq!(matches.current().unwrap().0, 0);
        let text = format!("{}é", "x".repeat(TEXT_BYTES - 1));
        let matches = Matches::search("é".into(), &text, Direction::Next);
        assert!(matches.incomplete);
        assert!(matches.current().is_none());
    }
}
