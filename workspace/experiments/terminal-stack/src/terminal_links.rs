//! Link affordance for recognized references in terminal output.
//!
//! The recognizer is not here. A span exists exactly where the click path
//! would open something, because `hit_test::reference_spans` runs the click
//! path's own bounded row scan and the caller passes the click path's own
//! acceptance (`reader::plant_reference` or `fixture_reference`). This module
//! only remembers the result per screen state, so an unchanged screen costs one
//! comparison per frame, and describes how the renderer styles the spans.
//!
//! Styling is a render-time overlay: it never touches the grid, the selection,
//! the copied text, scrollback, search highlights or colour-query replies.

use crate::hit_test::{reference_spans, LinkSpan};
use alacritty_terminal::{event::EventListener, grid::Dimensions, term::Term};

/// What identifies one scan: any change to these invalidates the cached spans.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Key {
    revision: u64,
    display_offset: usize,
    columns: usize,
    lines: usize,
    // A selected cell is drawn with different colours, which can change
    // whether its text is visible and therefore whether a token is complete.
    selection: Option<(
        alacritty_terminal::index::Point,
        alacritty_terminal::index::Point,
    )>,
    colors: ((u8, u8, u8), (u8, u8, u8)),
}

#[derive(Default)]
pub struct LinkCache {
    key: Option<Key>,
    spans: Vec<LinkSpan>,
    scans: u64,
}

impl LinkCache {
    /// Spans for the current screen. `revision` is the session's terminal
    /// revision, which advances whenever terminal output changes the grid.
    pub fn spans<T: EventListener>(
        &mut self,
        term: &Term<T>,
        revision: u64,
        include: impl Fn(&str) -> bool,
    ) -> &[LinkSpan] {
        let palette = crate::terminal_palette::current();
        let key = Key {
            revision,
            display_offset: term.grid().display_offset(),
            columns: term.columns(),
            lines: term.screen_lines(),
            selection: term
                .renderable_content()
                .selection
                .map(|range| (range.start, range.end)),
            colors: (palette.foreground, palette.background),
        };
        if self.key != Some(key) {
            self.spans = reference_spans(term, include);
            self.key = Some(key);
            self.scans += 1;
        }
        &self.spans
    }

    /// Number of full scans so far (for tests and measurement).
    #[cfg(test)]
    pub fn scans(&self) -> u64 {
        self.scans
    }
}

/// What the renderer needs for one frame.
#[derive(Clone, Copy)]
pub struct Overlay<'a> {
    /// Recognized references in display order (row, then column).
    pub spans: &'a [LinkSpan],
    /// The reference under the pointer, if any.
    pub hover: Option<LinkSpan>,
}

impl Overlay<'static> {
    pub const NONE: Overlay<'static> = Overlay {
        spans: &[],
        hover: None,
    };
}

/// What to do with the window cursor for one pointer event.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CursorAction {
    /// Show the pointing hand (re-asserted on every move over a reference).
    Hand,
    /// Put the ordinary arrow back: the pointer left a reference the terminal
    /// had marked with the hand.
    Default,
    /// Do nothing: some other widget (the sidebar's resize grip, a text field,
    /// the inspector) may own the cursor now.
    Keep,
}

/// FLTK has one cursor per window, and other widgets set it on their own
/// enter, move and leave events. A reference therefore gets the hand on every
/// move over it, not only when the hovered span changes, and the arrow comes
/// back only if the terminal set the hand itself.
pub(crate) fn cursor_action(over_reference: bool, hand_set_by_terminal: bool) -> CursorAction {
    match (over_reference, hand_set_by_terminal) {
        (true, _) => CursorAction::Hand,
        (false, true) => CursorAction::Default,
        (false, false) => CursorAction::Keep,
    }
}

/// Remembers whether the terminal panes set the hand last. One value per
/// window; the application has one window.
#[derive(Default)]
pub(crate) struct HandCursor {
    set_by_terminal: bool,
}

impl HandCursor {
    /// Apply the decision for one event through `set` (the real window setter,
    /// or a recorder in tests) and return what was done.
    pub(crate) fn update(
        &mut self,
        over_reference: bool,
        mut set: impl FnMut(fltk::enums::Cursor),
    ) -> CursorAction {
        let action = cursor_action(over_reference, self.set_by_terminal);
        match action {
            CursorAction::Hand => {
                set(fltk::enums::Cursor::Hand);
                self.set_by_terminal = true;
            }
            CursorAction::Default => {
                set(fltk::enums::Cursor::Default);
                self.set_by_terminal = false;
            }
            CursorAction::Keep => {}
        }
        action
    }
}

thread_local! {
    static HAND: std::cell::RefCell<HandCursor> = std::cell::RefCell::new(HandCursor::default());
}

/// Update the window cursor for a pointer event over a terminal pane.
/// `over_reference` is whether the pointer is on a recognized reference now.
pub fn update_hand_cursor(frame: &impl fltk::prelude::WidgetExt, over_reference: bool) {
    if let Some(mut window) = frame.window() {
        HAND.with(|hand| {
            hand.borrow_mut()
                .update(over_reference, |cursor| window.set_cursor(cursor));
        });
    }
}

/// A colour a fraction `amount` of the way from `from` to `to`.
pub(crate) fn mix(from: (u8, u8, u8), to: (u8, u8, u8), amount: f32) -> (u8, u8, u8) {
    let channel = |a: u8, b: u8| {
        (f32::from(a) + (f32::from(b) - f32::from(a)) * amount)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    (
        channel(from.0, to.0),
        channel(from.1, to.1),
        channel(from.2, to.2),
    )
}

/// The filled highlight behind the hovered reference: the link colour tinted
/// into the terminal background, so the link colour on top of it keeps its
/// contrast in both palettes.
pub(crate) fn highlight_fill(background: (u8, u8, u8), link: (u8, u8, u8)) -> (u8, u8, u8) {
    // As strong as the palette allows while the link colour on top stays
    // legible: a light palette has less room than a dark one.
    let mut amount = 0.32;
    loop {
        let fill = mix(background, link, amount);
        if crate::terminal_palette::contrast(link, fill) >= 4.5 || amount <= 0.08 {
            return fill;
        }
        amount -= 0.02;
    }
}

/// Whether a span covers the cell at grid `line` and `column`.
pub(crate) fn covers(span: &LinkSpan, line: i32, column: usize) -> bool {
    span.line == line && span.start <= column && column < span.end
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hit_test::reference_spans;
    use alacritty_terminal::{
        event::VoidListener,
        grid::Dimensions,
        term::{Config, Term},
        vte::ansi::Processor,
    };

    struct Size(usize, usize);
    impl Dimensions for Size {
        fn total_lines(&self) -> usize {
            self.1
        }
        fn screen_lines(&self) -> usize {
            self.1
        }
        fn columns(&self) -> usize {
            self.0
        }
    }

    fn term(columns: usize, lines: usize, text: &str) -> Term<VoidListener> {
        let mut term = Term::new(Config::default(), &Size(columns, lines), VoidListener);
        let mut parser: Processor = Processor::new();
        parser.advance(&mut term, text.as_bytes());
        term
    }

    fn adr(token: &str) -> bool {
        let Some((kind, name)) = token.split_once('-') else {
            return false;
        };
        (kind.eq_ignore_ascii_case("adr") || kind.eq_ignore_ascii_case("spec"))
            && name
                .bytes()
                .next()
                .is_some_and(|b| b.is_ascii_alphanumeric())
            && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    }

    #[test]
    fn echoed_adr_001_is_a_span_the_click_path_would_open() {
        // Output on its own row, with the prompt on the next row: the row is
        // complete, as after `echo ADR-001`.
        // The command line, then its output on its own row, then the prompt. The
        // first terminal row never proves a hard start, so the output sits on
        // row 1, as it does after any command in a real session.
        let term = term(40, 4, "$ echo ADR-001\r\nADR-001\r\n$ ");
        let spans = reference_spans(&term, adr);
        assert_eq!(
            spans,
            vec![
                // The echoed command line also names it: that is a reference too.
                LinkSpan {
                    line: 0,
                    start: 7,
                    end: 14
                },
                LinkSpan {
                    line: 1,
                    start: 0,
                    end: 7
                }
            ]
        );
    }

    #[test]
    fn several_references_on_one_row_and_a_row_end() {
        let term = term(30, 4, "$\r\nsee ADR-0024 and SPEC-0012\r\n$ ");
        let spans = reference_spans(&term, adr);
        assert_eq!(
            spans,
            vec![
                LinkSpan {
                    line: 1,
                    start: 4,
                    end: 12
                },
                LinkSpan {
                    line: 1,
                    start: 17,
                    end: 26
                },
            ]
        );
        // A reference that fills the row to its last column is only complete
        // when the grid says the row did not wrap on.
        let term = term_exact_width();
        let spans = reference_spans(&term, adr);
        assert_eq!(spans.len(), 1);
        assert_eq!((spans[0].start, spans[0].end), (0, 7));
    }

    fn term_exact_width() -> Term<VoidListener> {
        // Seven columns exactly: the token ends at the row edge, then a hard
        // line break follows.
        term(7, 4, "$\r\nADR-001\r\n$")
    }

    #[test]
    fn text_the_recognizer_refuses_gets_no_span() {
        let term = term(40, 4, "ADR- xADR-001y notareference\r\n$ ");
        assert!(reference_spans(&term, adr).is_empty());
    }

    #[test]
    fn a_soft_wrapped_row_edge_is_not_a_span() {
        // The token starts mid-row and runs past the right edge: the row
        // soft-wraps, so neither half is a complete token.
        let term = term(10, 4, "abcdef ADR-0024 x\r\n$ ");
        assert!(reference_spans(&term, adr).is_empty());
    }

    #[test]
    fn the_cursor_row_is_not_a_complete_row() {
        // A token that fills the row to its last column, on the row the cursor
        // is still on: the next character might continue it, so it is not
        // complete yet.
        let term = term(7, 3, "$\r\nADR-001");
        assert!(reference_spans(&term, adr).is_empty());
    }

    #[test]
    fn spans_are_cached_until_the_screen_changes() {
        let term = term(40, 4, "$\r\nADR-001\r\n$ ");
        let mut cache = LinkCache::default();
        assert_eq!(cache.spans(&term, 1, adr).len(), 1);
        assert_eq!(cache.spans(&term, 1, adr).len(), 1);
        assert_eq!(cache.scans(), 1, "an unchanged screen is scanned once");
        assert_eq!(cache.spans(&term, 2, adr).len(), 1);
        assert_eq!(cache.scans(), 2, "a new terminal revision rescans");
    }

    #[test]
    fn highlight_keeps_link_legible_in_both_palettes() {
        use crate::terminal_palette::contrast;
        for preset in [
            crate::terminal_palette::Mode::Dark,
            crate::terminal_palette::Mode::Light,
            crate::terminal_palette::Mode::Reference,
        ] {
            let palette = crate::terminal_palette::resolve(
                preset,
                crate::theme::Theme::Dark,
                &crate::terminal_palette::Overrides::NONE,
            );
            let fill = highlight_fill(palette.background, palette.link);
            assert!(
                contrast(palette.link, fill) >= 4.5,
                "{preset:?}: link on its highlight is {:.2}:1",
                contrast(palette.link, fill)
            );
        }
    }

    #[test]
    fn mix_endpoints() {
        assert_eq!(mix((0, 0, 0), (200, 100, 50), 0.0), (0, 0, 0));
        assert_eq!(mix((0, 0, 0), (200, 100, 50), 1.0), (200, 100, 50));
    }

    #[test]
    fn the_cursor_decision_follows_who_set_the_hand() {
        use CursorAction::{Default, Hand, Keep};
        assert_eq!(cursor_action(true, false), Hand);
        assert_eq!(cursor_action(true, true), Hand, "re-asserted on every move");
        assert_eq!(cursor_action(false, true), Default);
        assert_eq!(cursor_action(false, false), Keep, "not ours to reset");
    }

    #[test]
    fn the_hand_is_reasserted_after_another_widget_resets_the_cursor() {
        use fltk::enums::Cursor;
        let mut hand = HandCursor::default();
        let mut calls: Vec<Cursor> = Vec::new();
        // Over a reference: the hand.
        hand.update(true, |c| calls.push(c));
        // The sidebar resets the window cursor on its own events; the terminal
        // does not know. The next move over the same reference sets it again.
        hand.update(true, |c| calls.push(c));
        assert_eq!(calls, vec![Cursor::Hand, Cursor::Hand]);
        // Off the reference: the arrow comes back once, because we set the hand.
        calls.clear();
        assert_eq!(hand.update(false, |c| calls.push(c)), CursorAction::Default);
        assert_eq!(calls, vec![Cursor::Default]);
        // Further moves over plain text leave the cursor to whoever owns it.
        assert_eq!(hand.update(false, |c| calls.push(c)), CursorAction::Keep);
        assert_eq!(calls, vec![Cursor::Default], "no further writes");
    }

    #[test]
    fn a_terminal_that_never_set_the_hand_never_touches_the_cursor() {
        // E.g. the pointer crosses plain terminal text while the sidebar's
        // resize cursor or a text field's I-beam is showing.
        let mut hand = HandCursor::default();
        let mut writes = 0;
        for _ in 0..5 {
            hand.update(false, |_| writes += 1);
        }
        assert_eq!(writes, 0);
    }
}
