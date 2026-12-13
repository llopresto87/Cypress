use crate::theme::{self, Role};
use fltk::{
    app,
    button::Button,
    enums::{Align, Event, Key, Shortcut},
    frame::Frame,
    group::Flex,
    input::Input,
    prelude::*,
};

#[derive(Clone, Copy)]
pub(super) enum Command {
    Previous,
    Next,
    Done,
    Edit,
}

pub(super) struct Bar {
    pub(super) panel: Flex,
    pub(super) input: Input,
    pub(super) status: Frame,
}

impl Bar {
    pub(super) fn new(
        send: impl Fn(Command, Option<String>) + Clone + 'static,
        observe_window: impl Fn() + Clone + 'static,
    ) -> Self {
        let palette = theme::selected();
        let mut panel = Flex::default().row();
        panel.set_frame(fltk::enums::FrameType::FlatBox);
        panel.set_color(Role::Header.color());
        panel.set_margin(4);
        panel.set_pad(4);
        let mut label = Frame::default().with_label("Find terminal output");
        panel.fixed(&label, 130);
        palette.style_frame(&mut label, Role::Header, 12);
        let mut input = Input::default();
        input.set_maximum_size(129);
        palette.style_input(&mut input);
        input.set_tooltip("Literal, case-sensitive terminal text");
        let mut status = Frame::default();
        palette.style_frame(&mut status, Role::Header, 11);
        status.set_align(Align::Left | Align::Inside | Align::Clip);
        panel.fixed(&status, 205);
        for (name, action) in [
            ("Previous", Command::Previous),
            ("Next", Command::Next),
            ("Done", Command::Done),
        ] {
            let mut button = Button::default().with_label(name);
            palette.style_button(&mut button);
            panel.fixed(&button, 70);
            let dispatch = send.clone();
            let query = input.clone();
            button.set_callback(move |_| {
                let submitted = (!matches!(action, Command::Done)).then(|| query.value());
                dispatch(action, submitted);
            });
            let dispatch = send.clone();
            let observe = observe_window.clone();
            button.handle(move |_, event| {
                if matches!(event, Event::Focus | Event::Unfocus | Event::Hide) {
                    observe();
                }
                if event == Event::KeyDown && app::event_key() == Key::Escape {
                    dispatch(Command::Done, None);
                    return true;
                }
                false
            });
        }
        let dispatch = send.clone();
        input.set_trigger(fltk::enums::CallbackTrigger::Changed);
        input.set_callback(move |_| dispatch(Command::Edit, None));
        super::text_edit_menu::install(&mut input, move |input, event| {
            if matches!(event, Event::Focus | Event::Unfocus | Event::Hide) {
                observe_window();
            }
            if event != Event::KeyDown {
                return false;
            }
            match app::event_key() {
                Key::Escape => send(Command::Done, None),
                Key::Enter | Key::KPEnter if app::event_state().contains(Shortcut::Shift) => {
                    send(Command::Previous, Some(input.value()))
                }
                Key::Enter | Key::KPEnter => send(Command::Next, Some(input.value())),
                _ => return false,
            }
            true
        });
        panel.end();
        panel.hide();
        Self {
            panel,
            input,
            status,
        }
    }

    pub(super) fn clear(&mut self) {
        self.input.set_value("");
        self.status.set_label("Enter to search");
    }
}

use alacritty_terminal::{
    grid::{Dimensions, Scroll},
    index::{Column, Line, Point},
    term::{cell::Flags, point_to_viewport, Term},
};
use std::collections::VecDeque;

const QUERY_BYTES: usize = 128;
const MATCH_LIMIT: usize = 128;
const ROWS_PER_TURN: usize = 32;
const CODEPOINTS_PER_TURN: usize = 16_384;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Hit {
    start: Point,
    end: Point,
}

pub(super) struct Search {
    query: Vec<char>,
    prefix: Vec<usize>,
    matched: usize,
    positions: VecDeque<Point>,
    next_cell: Point,
    matches: VecDeque<Hit>,
    selected: Option<usize>,
    capped: bool,
    completed: bool,
}

impl Search {
    pub(super) fn new<T>(term: &Term<T>, query: &str) -> Result<Self, &'static str> {
        if query.is_empty() || query.len() > QUERY_BYTES || query.chars().any(char::is_control) {
            return Err("Enter 1–128 bytes of terminal text");
        }
        let query = query.chars().collect::<Vec<_>>();
        let mut prefix = vec![0; query.len()];
        for index in 1..query.len() {
            prefix[index] = prefix_length(&query, &prefix, prefix[index - 1], query[index]);
        }
        Ok(Self {
            positions: VecDeque::with_capacity(query.len()),
            query,
            prefix,
            matched: 0,
            next_cell: Point::new(term.topmost_line(), Column(0)),
            matches: VecDeque::new(),
            selected: None,
            capped: false,
            completed: false,
        })
    }

    pub(super) fn advance<T>(&mut self, term: &Term<T>) -> bool {
        if self.completed {
            return true;
        }
        let last = term.bottommost_line();
        let first = self.next_cell;
        let core_end = (first.line + (ROWS_PER_TURN - 1)).min(last);
        let palette = &crate::terminal_palette::current();
        let mut codepoints = 0;
        for row in first.line.0..=core_end.0 {
            let line = Line(row);
            let first_column = if line == first.line {
                first.column.0
            } else {
                0
            };
            for column in first_column..term.columns() {
                let point = Point::new(line, Column(column));
                if codepoints >= CODEPOINTS_PER_TURN {
                    // Resume at the next cell. A single rendered grapheme
                    // can overrun the budget by the engine's per-cell bound.
                    self.next_cell = point;
                    return false;
                }
                let cell = &term.grid()[point];
                codepoints += 1;
                let concealed = cell.flags.contains(Flags::HIDDEN)
                    || crate::render::foreground(cell, false, term.colors(), palette).to_rgb()
                        == crate::render::background(cell, false, term.colors(), palette).to_rgb();
                if concealed || cell.c.is_control() {
                    self.reset_match();
                } else if !cell
                    .flags
                    .intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER)
                {
                    let end = if cell.flags.contains(Flags::WIDE_CHAR)
                        && point.column < term.last_column()
                    {
                        Point::new(line, Column(column + 1))
                    } else {
                        point
                    };
                    self.push_cell(cell.c, point, end);
                    // The renderer skips extra marks attached to blank bases.
                    // All visible codepoints in a glyph share its cell span.
                    if cell.c != ' ' {
                        if let Some(extra) = cell.zerowidth() {
                            for &character in extra {
                                self.push_cell(character, point, end);
                            }
                            codepoints += extra.len();
                        }
                    }
                }
            }
            if !term.grid()[Point::new(line, term.last_column())]
                .flags
                .contains(Flags::WRAPLINE)
            {
                self.reset_match();
            }
        }
        self.completed = core_end == last;
        self.next_cell = Point::new(core_end + 1, Column(0));
        self.completed
    }

    fn reset_match(&mut self) {
        self.matched = 0;
        self.positions.clear();
    }

    fn push_cell(&mut self, character: char, point: Point, end: Point) {
        if self.positions.len() == self.query.len() {
            self.positions.pop_front();
        }
        self.positions.push_back(point);
        self.matched = prefix_length(&self.query, &self.prefix, self.matched, character);
        if self.matched == self.query.len() {
            let start = *self.positions.front().expect("a full match has a start");
            if self.matches.len() == MATCH_LIMIT {
                self.matches.pop_front();
                self.capped = true;
            }
            self.matches.push_back(Hit { start, end });
            self.reset_match();
        }
    }

    pub(super) fn step(&mut self, command: Command) -> Option<Hit> {
        if !self.completed || self.matches.is_empty() {
            return None;
        }
        let last = self.matches.len() - 1;
        let next = match (self.selected, command) {
            (None, _) | (Some(0), Command::Previous) => last,
            (Some(current), Command::Previous) => current - 1,
            (Some(current), Command::Next) if current == last => 0,
            (Some(current), _) => current + 1,
        };
        self.selected = Some(next);
        self.matches.get(next).copied()
    }

    pub(super) fn status(&self) -> String {
        if !self.completed {
            return "Searching retained output…".into();
        }
        let total = self.matches.len();
        match self.selected {
            None if total == 0 => "No visible matches".into(),
            None => format!("{total} matches"),
            Some(selected) if self.capped => format!("{} of latest {total} matches", selected + 1),
            Some(selected) => format!("{} of {total} matches", selected + 1),
        }
    }

    pub(super) fn completed(&self) -> bool {
        self.completed
    }
}

// Knuth–Morris–Pratt transition. Reset between unrelated visible runs so
// concealed text never participates in matching or changes match boundaries.
fn prefix_length(query: &[char], prefix: &[usize], mut matched: usize, character: char) -> usize {
    while matched > 0 && query[matched] != character {
        matched = prefix[matched - 1];
    }
    matched + usize::from(query[matched] == character)
}

impl Hit {
    pub(super) fn show<T: alacritty_terminal::event::EventListener>(self, term: &mut Term<T>) {
        let offset = term.grid().display_offset() as i32;
        let visible = point_to_viewport(offset as usize, self.start)
            .is_some_and(|point| point.line < term.screen_lines());
        if !visible {
            term.scroll_display(Scroll::Delta((-self.start.line.0).max(0) - offset));
        }
    }

    pub(super) fn outline<T>(
        self,
        term: &Term<T>,
        origin: (i32, i32),
        area: (i32, i32),
        cell: (i32, i32),
    ) {
        let (x, y) = origin;
        let (width, height) = area;
        let (cell_width, cell_height) = cell;
        if width <= 0 || height <= 0 {
            return;
        }
        let offset = term.grid().display_offset();
        let first = self.start.line.max(term.topmost_line());
        let last = self.end.line.min(term.bottommost_line());
        fltk::draw::set_draw_color(Role::Accent.color());
        for line in first.0..=last.0 {
            let line = Line(line);
            let start = if line == self.start.line {
                self.start.column
            } else {
                Column(0)
            };
            let end = if line == self.end.line {
                self.end.column
            } else {
                term.last_column()
            };
            let Some(point) = point_to_viewport(offset, Point::new(line, start)) else {
                continue;
            };
            let left = point.column.0 as i32 * cell_width;
            let top = point.line as i32 * cell_height;
            let right = ((end.0 as i32 + 1) * cell_width).min(width);
            let bottom = (top + cell_height).min(height);
            if left < right && top < bottom {
                fltk::draw::draw_rect(x + left, y + top, right - left, bottom - top);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alacritty_terminal::{
        event::VoidListener,
        term::{test::TermSize, Config},
        vte::ansi::Processor,
    };

    #[test]
    fn search_is_literal_case_sensitive_and_skips_concealed_cells() {
        let mut term = Term::new(Config::default(), &TermSize::new(32, 6), VoidListener);
        let mut parser: Processor = Processor::new();
        parser.advance(
            &mut term,
            b"wrong A+B\r\nright a+b\r\n\x1b[8ma+b\x1b[0m\r\n\x1b[31;41ma+b\x1b[0m",
        );
        let mut search = Search::new(&term, "a+b").unwrap();
        assert!(search.advance(&term));
        assert_eq!(search.matches.len(), 1);
        assert_eq!(
            search.step(Command::Next).unwrap().start,
            Point::new(Line(1), Column(6))
        );
        assert!(Search::new(&term, "a\0b").is_err());
        assert!(Search::new(&term, &"é".repeat(65)).is_err());
    }

    #[test]
    fn concealed_prefix_does_not_consume_or_change_visible_matches() {
        for prefix in [b"\x1b[8ma\x1b[0m", b"\x1b[8mb\x1b[0m", b"\x1b[8m \x1b[0m"] {
            let mut term = Term::new(Config::default(), &TermSize::new(8, 2), VoidListener);
            let mut parser: Processor = Processor::new();
            parser.advance(&mut term, prefix);
            parser.advance(&mut term, b"aa");
            let mut search = Search::new(&term, "aa").unwrap();
            assert!(search.advance(&term));
            assert_eq!(search.matches.len(), 1);
            let hit = search.step(Command::Next).unwrap();
            assert_eq!(hit.start, Point::new(Line(0), Column(1)));
            assert_eq!(hit.end, Point::new(Line(0), Column(2)));
        }
    }

    #[test]
    fn search_matches_displayed_decomposed_text_only() {
        let mut term = Term::new(Config::default(), &TermSize::new(8, 3), VoidListener);
        let mut parser: Processor = Processor::new();
        parser.advance(
            &mut term,
            "e\u{301}x \u{301} \x1b[8me\u{301}\x1b[0m".as_bytes(),
        );
        let mut search = Search::new(&term, "e\u{301}x").unwrap();
        assert!(search.advance(&term));
        assert_eq!(
            search.step(Command::Next),
            Some(Hit {
                start: Point::new(Line(0), Column(0)),
                end: Point::new(Line(0), Column(1))
            })
        );
        let mut mark = Search::new(&term, "\u{301}").unwrap();
        assert!(mark.advance(&term));
        assert_eq!(mark.matches.len(), 1);
        assert_eq!(mark.matches[0].start, Point::new(Line(0), Column(0)));
        assert_eq!(mark.matches[0].start, mark.matches[0].end);
    }

    #[test]
    fn densely_combined_cells_resume_within_a_row_without_losing_matches() {
        let mut term = Term::new(Config::default(), &TermSize::new(500, 2), VoidListener);
        for column in 0..term.columns() {
            let cell = &mut term.grid_mut()[Point::new(Line(0), Column(column))];
            cell.c = 'e';
            for _ in 0..crate::MAX_CELL_ZERO_WIDTH_CHARS {
                cell.push_zerowidth('\u{301}');
            }
        }
        let last = term.last_column();
        term.grid_mut()[Point::new(Line(0), last)].c = 'X';
        let mut search = Search::new(&term, "X\u{301}").unwrap();
        assert!(!search.advance(&term));
        assert_eq!(search.next_cell.line, Line(0));
        assert!(search.next_cell.column.0 > 0);
        while !search.advance(&term) {}
        assert_eq!(search.matches.len(), 1);
        assert_eq!(search.matches[0].start, Point::new(Line(0), last));
    }

    #[test]
    fn finds_soft_wrap_crossing_slice_without_mutating_selection() {
        let mut term = Term::new(Config::default(), &TermSize::new(8, 24), VoidListener);
        let mut parser: Processor = Processor::new();
        for row in 0..45 {
            if row == ROWS_PER_TURN - 1 {
                parser.advance(&mut term, b"123456ABCD\r\n");
            } else {
                parser.advance(&mut term, b"ordinary\r\n");
            }
        }
        let mut search = Search::new(&term, "ABCD").unwrap();
        assert!(!search.advance(&term));
        assert!(search.advance(&term));
        assert_eq!(search.matches.len(), 1);
        let hit = search.step(Command::Next).unwrap();
        assert_eq!(hit.end.line, hit.start.line + 1);
        assert!(term.selection.is_none());
        hit.show(&mut term);
        assert!(point_to_viewport(term.grid().display_offset(), hit.start).is_some());
        assert!(term.selection.is_none());
    }
}
