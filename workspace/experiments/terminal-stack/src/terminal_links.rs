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

use crate::hit_test::{continues, reference_spans_with, Include, LinkSpan};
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
        self.spans_with(term, revision, &include)
    }

    /// `spans` for an `Include` (references, and the files of the project).
    pub fn spans_with<T: EventListener>(
        &mut self,
        term: &Term<T>,
        revision: u64,
        include: &impl Include,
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
            self.spans = reference_spans_with(term, include);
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

/// What the status bar says while the pointer is on a marked reference in a
/// program that owns the mouse: a plain click opens it and is also the
/// program's; Shift+click opens it alone.
pub const SHIFT_CLICK_HINT: &str =
    "Click to open \u{b7} Shift+click opens without sending the click to the program";

thread_local! {
    static SHIFT_HINT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Record whether the hint should show. The status bar reads it once per
/// event-loop turn; there is one pointer, so one value per window.
pub fn set_shift_hint(on: bool) {
    SHIFT_HINT.with(|hint| hint.set(on));
}

pub fn shift_hint_active() -> bool {
    SHIFT_HINT.with(std::cell::Cell::get)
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

/// The rows of the hovered reference: its own span, and for a reference that
/// wraps the spans before and after it that carry it on.
pub(crate) fn hover_segments(links: &Overlay<'_>, columns: usize) -> Vec<LinkSpan> {
    let Some(hover) = links.hover else {
        return Vec::new();
    };
    let Some(at) = links.spans.iter().position(|span| *span == hover) else {
        return vec![hover];
    };
    let spans = links.spans;
    let (mut first, mut last) = (at, at);
    while first > 0 && continues(&spans[first - 1], &spans[first], columns) {
        first -= 1;
    }
    while last + 1 < spans.len() && continues(&spans[last], &spans[last + 1], columns) {
        last += 1;
    }
    spans[first..=last].to_vec()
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
    fn a_token_that_wraps_is_one_span_per_row() {
        // The token starts mid-row and runs past the right edge: the rows are
        // joined, so the whole token is marked on both.
        let term = term(10, 4, "abcdef ADR-0024 x\r\n$ ");
        assert_eq!(
            reference_spans(&term, adr),
            vec![
                LinkSpan { line: 0, start: 7, end: 10 },
                LinkSpan { line: 1, start: 0, end: 5 },
            ]
        );
    }

    #[test]
    fn the_cursor_row_is_not_a_complete_row() {
        // A token that fills the row to its last column, on the row the cursor
        // is still on: the next character might continue it, so it is not
        // complete yet.
        let term = term(7, 3, "$\r\nADR-001");
        assert!(reference_spans(&term, adr).is_empty());
    }

    /// The bytes a full-screen TUI agent sends first: alternate screen, mouse
    /// tracking with SGR reporting.
    const TUI_ENTER: &str = "\x1b[?1049h\x1b[?1000h\x1b[?1006h\x1b[2J";

    /// A fake TUI screen: each line is drawn by absolute cursor positioning
    /// from row 2, and the cursor ends in an input box at the bottom, as in a
    /// real full-screen agent.
    fn tui_term(lines: &[&str], columns: usize) -> Term<VoidListener> {
        let mut text = String::from(TUI_ENTER);
        for (row, line) in lines.iter().enumerate() {
            text.push_str(&format!("\x1b[{};1H{line}", row + 2));
        }
        text.push_str(&format!("\x1b[{};3H", lines.len() + 4));
        term(columns, lines.len() + 5, &text)
    }

    /// The text of every recognized span, read back from the grid.
    fn span_texts(term: &Term<VoidListener>) -> Vec<String> {
        use alacritty_terminal::index::{Column, Line, Point};
        reference_spans(term, adr)
            .iter()
            .map(|span| {
                (span.start..span.end)
                    .map(|column| term.grid()[Point::new(Line(span.line), Column(column))].c)
                    .filter(|c| *c != '\0')
                    .collect()
            })
            .collect()
    }

    fn assert_marked(lines: &[&str], expected: &[&str]) {
        let term = tui_term(lines, 60);
        assert_eq!(span_texts(&term), expected, "lines: {lines:?}");
    }

    #[test]
    fn the_fake_tui_box_marks_each_identifier() {
        assert_marked(
            &[
                "\x1b[34m\u{250c}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2510}\x1b[0m",
                "\x1b[34m\u{2502}\x1b[0m Governing: \x1b[1;36mADR-001\x1b[0m \u{2014} Account state (\x1b[32mSPEC-0012\x1b[0m) \x1b[34m\u{2502}\x1b[0m",
            ],
            &["ADR-001", "SPEC-0012"],
        );
    }

    #[test]
    fn an_identifier_split_across_style_changes_is_still_one_span() {
        assert_marked(
            &["x \x1b[31mAD\x1b[1;32mR-0\x1b[4;33m01\x1b[0m y"],
            &["ADR-001"],
        );
    }

    #[test]
    fn tui_decoration_around_an_identifier_does_not_hide_it() {
        assert_marked(
            &[
                "\u{2502}ADR-001\u{2502}",
                "see **ADR-001** now",
                "see `ADR-0024` now",
                "see (ADR-001) now",
                "see [ADR-0024] now",
                "end ADR-001. next",
                "end ADR-001, next",
                "end ADR-001: next",
                "see _ADR-001_ now",
                "a\u{2014}ADR-001\u{2014}b",
                "\u{2022} ADR-001 \u{2192} SPEC-0012",
                "| ADR-001 | SPEC-0012 |",
            ],
            &[
                "ADR-001", "ADR-001", "ADR-0024", "ADR-001", "ADR-0024", "ADR-001", "ADR-001",
                "ADR-001", "ADR-001", "ADR-001", "ADR-001", "SPEC-0012", "ADR-001", "SPEC-0012",
            ],
        );
    }

    #[test]
    fn wide_cells_next_to_an_identifier_do_not_hide_it() {
        assert_marked(
            &[
                "\u{4e2d}ADR-001\u{6587} text",
                "\u{1f600}ADR-001\u{1f600} text",
                "\u{4e2d}\u{6587} SPEC-0012 \u{4e2d}",
            ],
            &["ADR-001", "ADR-001", "SPEC-0012"],
        );
    }

    #[test]
    fn what_the_recognizer_refuses_stays_unmarked_in_a_tui() {
        assert_marked(
            &["\u{2502} xADR-001y ADR- notAnADR-001 \u{2502}", "ADR- ADR_001 ADR-001\u{00e9}x"],
            &[],
        );
    }

    #[test]
    fn an_identifier_in_a_soft_wrapped_line_is_marked_when_the_wrap_is_at_a_space() {
        // 20 columns. The first line wraps after a space, so the next row
        // starts the token; the second ends a token at the last column and
        // wraps before a space. A wrap beside a known boundary completes it.
        let term = term(20, 7, "$\r\nalpha beta gamma ab ADR-0024 delta\r\nxxxxxxxxxx SPEC-0012 tail\r\n$ ");
        assert_eq!(span_texts(&term), ["ADR-0024", "SPEC-0012"]);
        // A token cut by the wrap itself is joined across the rows.
        let term = term_cut();
        assert_eq!(span_texts(&term), ["ADR-0", "024"]);
    }

    fn term_cut() -> Term<VoidListener> {
        term(10, 5, "$\r\nabcd ADR-0024 x\r\n$ ")
    }

    #[test]
    fn rows_below_the_cursor_complete_a_token_that_ends_at_the_last_column() {
        // Nothing can still be typed into a row the cursor is above.
        let term = term(
            9,
            6,
            "\x1b[?1049h\x1b[H\x1b[3;1H ADR-0024\x1b[5;1Hprompt\x1b[1;1H",
        );
        assert_eq!(span_texts(&term), ["ADR-0024"]);
    }

    #[test]
    fn a_blank_cell_that_matches_its_background_does_not_hide_a_neighbour() {
        // Foreground equal to background on a space (a TUI padding trick).
        let term = tui_term(&["\x1b[30;40m \x1b[0mADR-001\x1b[30;40m \x1b[0m"], 40);
        assert_eq!(span_texts(&term).concat(), "ADR-001");
    }

    #[test]
    fn a_scrolled_tui_still_marks_references_in_scrollback() {
        use alacritty_terminal::grid::Scroll;
        // The normal screen keeps history; scroll it back and the spans follow.
        let mut text = String::from("$\r\n");
        for n in 0..8 {
            text.push_str(&format!("**ADR-{n:03}** row\r\n"));
        }
        text.push_str("$ ");
        let mut t = term(30, 4, &text);
        t.scroll_display(Scroll::Top);
        let spans = reference_spans(&t, adr);
        assert!(spans.iter().all(|s| s.line < 0), "{spans:?}");
        assert!(!spans.is_empty());
    }

    /// What opencode printed in a real listing: identifiers in bold orange
    /// between box-drawing borders, ranges, parentheses, list lines and a
    /// slash form, with space padding.
    const OPENCODE_SHAPES: &[&str] = &[
        "\x1b[2m\u{2502}\x1b[0m \x1b[1;38;5;208mSPEC-0034\x1b[0m \x1b[2m\u{2502}\x1b[0m Private synthetic scheduler bridge \x1b[2m\u{2502}\x1b[0m active \u{2014} tester \x1b[2m\u{2502}\x1b[0m",
        "\x1b[2m\u{2502}\x1b[0m \x1b[1;38;5;208mSPEC-0030-0033\x1b[0m \x1b[2m\u{2502}\x1b[0m range \x1b[2m\u{2502}\x1b[0m",
        "(\x1b[1;38;5;208mSPEC-0023\x1b[0m through \x1b[1;38;5;208mSPEC-0034\x1b[0m)",
        "1. \x1b[1;38;5;208mSPEC-0040\x1b[0m \u{2014} Qwen4 snapshot buffer growth (blocked on evidence limits)",
        "(Increment 2 behind \x1b[1;38;5;208mSPEC-0004/0008\x1b[0m)",
    ];

    #[test]
    fn opencode_listing_shapes_are_marked_where_the_click_path_would_open() {
        let term = tui_term(OPENCODE_SHAPES, 80);
        // A range is one token the recognizer accepts whole; the slash form is
        // refused whole, so exactly the part it accepts is marked.
        assert_eq!(
            span_texts(&term),
            [
                "SPEC-0034",
                "SPEC-0030-0033",
                "SPEC-0023",
                "SPEC-0034",
                "SPEC-0040",
                "SPEC-0004"
            ]
        );
    }

    #[test]
    fn the_candidate_under_a_slash_form_is_the_accepted_part_only() {
        let term = tui_term(OPENCODE_SHAPES, 80);
        let row = 6; // the slash line: drawn at screen row 2 + 4, grid line 5
        let line = row - 1;
        let spans: Vec<_> = reference_spans(&term, adr)
            .into_iter()
            .filter(|s| s.line == line)
            .collect();
        assert_eq!(spans.len(), 1, "{spans:?}");
        let span = spans[0];
        let candidate = crate::hit_test::candidate_at(&term, line, span.start, 80).unwrap();
        assert_eq!(candidate.text, "SPEC-0004/0008");
        let piece = candidate.accepted_at(span.start, adr).unwrap();
        assert_eq!((piece.text.as_str(), piece.start, piece.end), ("SPEC-0004", span.start, span.end));
        // The refused remainder is not clickable.
        assert!(candidate.accepted_at(span.end + 1, adr).is_none());
    }

    /// Every row of the spans reads back as the reference, whole, and the rows
    /// are consecutive and join edge to edge.
    fn assert_one_wrapped_reference(term: &Term<VoidListener>, whole: &str, what: &str) {
        let spans = reference_spans(term, adr);
        assert_eq!(span_texts(term).concat(), whole, "{what}: {spans:?}");
        let columns = term.columns();
        for pair in spans.windows(2) {
            if pair[0].line + 1 == pair[1].line && pair[1].start == 0 {
                assert_eq!(pair[0].end, columns, "{what}: {spans:?}");
            }
        }
        assert!(spans.len() <= 2, "{what}: {spans:?}");
    }

    #[test]
    fn a_reference_wrapping_at_any_column_is_marked_whole_at_any_width() {
        for width in 8..=17usize {
            for pad in 0..width {
                let text = format!("$\r\n{}ADR-0024 tail\r\n$ ", " ".repeat(pad).replace(' ', "."));
                // Dots before the token would join it: use a delimiter that
                // is a word boundary and takes one cell.
                let text = text.replace('.', "|");
                let term = term(width, 8, &text);
                assert_one_wrapped_reference(&term, "ADR-0024", &format!("width {width} pad {pad}"));
            }
        }
    }

    #[test]
    fn wide_glyphs_before_and_after_a_wrapping_reference_do_not_break_it() {
        // Wide glyphs before the token move where the wrap falls and leave a
        // spacer cell at a row's end; one right after the token is trimmed.
        for width in 9..=14usize {
            for wide in 0..5usize {
                let text = format!(
                    "$\r\n{} ADR-0024\u{4e2d} tail\r\n$ ",
                    "\u{4e2d}".repeat(wide)
                );
                let term = term(width, 8, &text);
                assert_one_wrapped_reference(&term, "ADR-0024", &format!("width {width} wide {wide}"));
            }
        }
    }

    #[test]
    fn a_wide_glyph_that_did_not_fit_leaves_no_gap_inside_a_token() {
        // 7 columns: `abcdef` fills six, the wide glyph needs two and moves to
        // the next row, leaving a spacer. The spacer is the join, not text,
        // so the reference after the glyph is one whole mark.
        let term = term(7, 5, "$\r\nabcdef\u{4e2d} ADR-001 z\r\n$ ");
        assert_eq!(span_texts(&term).concat(), "ADR-001");
    }

    #[test]
    fn the_click_path_reads_a_wrapped_reference_from_either_row() {
        use crate::hit_test::{candidate_at, link_candidate_at};
        let term = term(10, 6, "$\r\nabcdef ADR-0024 x\r\n$ ");
        // ADR-0024 is on line 1 columns 7..10 and line 2 columns 0..5.
        for (line, column) in [(1, 7), (1, 9), (2, 0), (2, 4)] {
            let candidate = candidate_at(&term, line, column, 10).expect("on the reference");
            assert_eq!(candidate.text, "ADR-0024", "{line},{column}");
            let accepted = candidate.accepted_at(column, adr).expect("accepted");
            assert_eq!(accepted.text, "ADR-0024");
            let segment = candidate.segment_at(line, column).expect("a piece on this row");
            assert_eq!(segment.line, line);
            assert!(segment.start <= column && column < segment.end);
        }
        for (line, column) in [(1, 6), (2, 5), (2, 6), (0, 0)] {
            assert!(
                candidate_at(&term, line, column, 10).is_none_or(|found| found.text != "ADR-0024"),
                "{line},{column}"
            );
        }
        // Under mouse tracking a plain lookup finds nothing; Shift's does.
        let tracking = self::term(10, 6, "\x1b[?1000h$\r\nabcdef ADR-0024 x\r\n$ ");
        assert!(link_candidate_at(&tracking, 2, 2, 10).is_none());
        assert!(candidate_at(&tracking, 2, 2, 10).is_some());
    }

    #[test]
    fn a_wrapped_slash_form_marks_the_part_the_recognizer_accepts_across_rows() {
        // `SPEC-0004/0008` wraps inside SPEC-0004: the accepted part spans
        // both rows, the refused remainder is not marked.
        let term = term(12, 6, "$\r\n(Increment SPEC-0004/0008)\r\n$ ");
        assert_eq!(span_texts(&term).concat(), "SPEC-0004");
        let spans = reference_spans(&term, adr);
        assert_eq!(spans.len(), 2, "{spans:?}");
    }

    #[test]
    fn the_hover_covers_every_row_of_a_wrapped_reference() {
        let term = term(10, 6, "$\r\nabcdef ADR-0024 x\r\nSPEC-0012\r\n$ ");
        let spans = reference_spans(&term, adr);
        assert_eq!(spans.len(), 3, "{spans:?}");
        for hover in &spans[..2] {
            let overlay = Overlay {
                spans: &spans,
                hover: Some(*hover),
            };
            assert_eq!(hover_segments(&overlay, 10), spans[..2].to_vec());
        }
        let overlay = Overlay {
            spans: &spans,
            hover: Some(spans[2]),
        };
        assert_eq!(hover_segments(&overlay, 10), vec![spans[2]]);
        assert!(hover_segments(&Overlay::NONE, 10).is_empty());
    }

    #[test]
    fn a_wrapped_reference_in_the_scrollback_keeps_its_rows_together() {
        let mut text = String::from("abcdef ADR-0024 x\r\n");
        for _ in 0..10 {
            text.push_str("filler\r\n");
        }
        let mut t = term(10, 4, &text);
        t.scroll_display(alacritty_terminal::grid::Scroll::Top);
        let spans = reference_spans(&t, adr);
        assert_eq!(spans.len(), 2, "{spans:?}");
        assert_eq!(spans[1].line, spans[0].line + 1);
        assert!(spans[0].line < 0);
    }

    #[test]
    fn the_joined_scan_is_bounded() {
        // A token over 128 bytes is refused even when it wraps; a screenful
        // of one wrapped line, far longer than the cap, still marks a
        // reference inside it and costs a bounded run per piece.
        let long = format!("$\r\nADR-{} end\r\n$ ", "a".repeat(200));
        assert!(reference_spans(&term(20, 20, &long), adr).is_empty());
        let mut text = String::from("$\r\n");
        text.push_str(&"x ".repeat(100));
        text.push_str("ADR-0024 ");
        text.push_str(&"y ".repeat(100));
        let term = term(20, 20, &text);
        assert_eq!(span_texts(&term).concat(), "ADR-0024");
        let spans = reference_spans(&term, adr);
        assert!(spans.len() <= crate::hit_test::MAX_LINK_SPANS);
    }

    #[test]
    fn a_reference_at_column_zero_of_a_plain_shell_line_is_marked() {
        // Line start; line start with colour sequences in front; after a
        // prompt; the same line mid-screen. All name both references.
        let colour = "\x1b[1;36mADR-0024\x1b[0m and \x1b[32mSPEC-0012\x1b[0m";
        for (name, text, row) in [
            ("first row", "ADR-0024 and SPEC-0012\r\n$ ".to_string(), 0),
            ("first row, colours", format!("{colour}\r\n$ "), 0),
            ("after a prompt", "$\r\nADR-0024 and SPEC-0012\r\n$ ".to_string(), 1),
            ("after a prompt, colours", format!("$\r\n{colour}\r\n$ "), 1),
            ("echoed after a prompt", "$ ADR-0024 and SPEC-0012\r\n$ ".to_string(), 0),
        ] {
            let term = term(40, 4, &text);
            let spans = reference_spans(&term, adr);
            assert_eq!(spans.len(), 2, "{name}: {spans:?}");
            assert!(spans.iter().all(|span| span.line == row), "{name}: {spans:?}");
        }
        let term = term(40, 4, "SPEC-0012 ADR-0024\r\nADR-0024\r\n$ ");
        assert_eq!(span_texts(&term), ["SPEC-0012", "ADR-0024", "ADR-0024"]);
    }

    #[test]
    fn the_first_row_of_a_full_screen_program_still_proves_nothing() {
        // Alternate screen: a line scrolled off above may have wrapped into
        // this row, and no history keeps it, so a token at column 0 of the
        // first row is not known to start.
        let term = term(40, 4, "\x1b[?1049h\x1b[HADR-0024 and SPEC-0012\x1b[3;1H");
        assert_eq!(span_texts(&term), ["SPEC-0012"]);
    }

    #[test]
    fn the_oldest_row_of_the_main_screen_starts_a_token() {
        // Scrolled back to the oldest line of the history.
        let mut text = String::from("ADR-0024 first\r\n");
        for _ in 0..8 {
            text.push_str("filler\r\n");
        }
        let mut t = term(30, 4, &text);
        t.scroll_display(alacritty_terminal::grid::Scroll::Top);
        assert_eq!(span_texts(&t), ["ADR-0024"]);
    }

    #[test]
    fn the_shift_click_hint_is_a_single_window_wide_flag() {
        set_shift_hint(false);
        assert!(!shift_hint_active());
        set_shift_hint(true);
        assert!(shift_hint_active());
        set_shift_hint(false);
        assert!(!shift_hint_active());
        assert!(SHIFT_CLICK_HINT.starts_with("Click to open"));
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
